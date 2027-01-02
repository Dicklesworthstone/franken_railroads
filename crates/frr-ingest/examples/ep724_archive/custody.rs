//! Read the exact Week-0 acquisitions underlying the four-filing test.
//! The manifest is append-only. Pin the prefix through the last input, so
//! later acquisitions cannot replace one member of the comparison.
use super::Result;
use frr_core::time::{CivilDate, UtcMillis};
use frr_ingest::{
    BlobRef, BlobStore, CommittedSnapshots, SchemaVersion, Snapshot, SnapshotId, SrcId,
    agtransport, ep724, portal,
    xwalk::{Mirror, Plan},
};
use frr_src::{
    LicenceLane,
    custody::{
        AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
        UpstreamMeta,
    },
};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::Read,
    path::Path,
};

pub const PREFIX: &str = "fd5ade23c7fa2645170435696312f1bfd3d46bafa267ca29c3ca8e5c5b48440f";
const BYTES: usize = 2_343_071;
// One-based Week-0 (licence evidence, data) rows for SRC-US-041..049.
// In particular, line 3 is the original acquisition of 11-18-26.xlsx.
// A second acquisition of identical contents has a different clock.
const ROWS: [(usize, usize); 9] = [
    (1, 3),
    (1674, 1796),
    (661, 220),
    (663, 239),
    (665, 272),
    (668, 289),
    (670, 293),
    (672, 307),
    (674, 344),
];

#[derive(Deserialize)]
struct Row {
    src: String,
    role: String,
    target_id: String,
    retrieved_at: i64,
    observed_coverage: Option<String>,
    upstream: Value,
    disposition: Value,
    blobs: Vec<Blob>,
}

#[derive(Deserialize)]
struct Blob {
    sha256: String,
    media_type: String,
    bytes: u64,
}

fn checked(bytes: &[u8], expected: &str) -> Result<()> {
    if format!("{:x}", Sha256::digest(bytes)) != expected {
        return Err("Week-0 SHA-256 mismatch".into());
    }
    Ok(())
}

fn regular(path: &Path) -> Result<File> {
    if !fs::symlink_metadata(path)?.is_file() || path.canonicalize()? != path {
        return Err("expected a regular archive file with no links".into());
    }
    Ok(File::open(path)?)
}

impl Blob {
    fn read(&self, archive: &Path) -> Result<Vec<u8>> {
        if self.sha256.len() != 64 || !self.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("invalid archive address".into());
        }
        let path = archive.join("store/open/raw").join(&self.sha256);
        let mut bytes = Vec::new();
        regular(&path)?
            .take(self.bytes.checked_add(1).ok_or("length")?)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 != self.bytes {
            return Err(format!("wrong size for {}", self.sha256).into());
        }
        checked(&bytes, &self.sha256)?;
        Ok(bytes)
    }
}

struct Body(BlobRef, Vec<u8>);
impl BlobStore for Body {
    fn read(&self, id: &BlobRef) -> Option<Vec<u8>> {
        (*id == self.0).then(|| self.1.clone())
    }
}

fn day(s: &str) -> Result<CivilDate> {
    let parts: Vec<_> = s.split('-').collect();
    let [year, month, day] = parts.as_slice() else {
        return Err("invalid observed coverage".into());
    };
    Ok(CivilDate::new(year.parse()?, month.parse()?, day.parse()?)?)
}

impl Row {
    fn validate(&self, source: &str, role: &str) -> Result<()> {
        if self.src != source || self.role != role || !self.disposition["Captured"].is_object() {
            return Err(format!("missing captured {source} {role}").into());
        }
        Ok(())
    }

    fn coverage(&self) -> Result<DataPeriod> {
        let range = self
            .observed_coverage
            .as_deref()
            .and_then(|s| s.split_whitespace().next())
            .and_then(|s| s.split_once(".."))
            .ok_or("missing clock basis")?;
        let (first, last) = (day(range.0)?, day(range.1)?);
        let shift = |d: CivilDate, n| d.checked_add_days(n);
        // Convert the manifest's observed axis into inclusive support.
        // The workbook also carries the previous-month item. The actual
        // periods of its cells remain those computed by the legacy parser.
        let (from, to) = match self.src.as_str() {
            ep724::SOURCE => (
                ep724::period(ep724::PeriodBasis::PreviousMonth, first)
                    .map_err(|_| "monthly support")?
                    .days
                    .start,
                shift(last, -4)?,
            ),
            portal::SOURCE => (first, shift(last, 6)?),
            _ => (shift(first, -6)?, last),
        };
        Ok(DataPeriod { from, to })
    }

    fn clock(&self) -> Result<(UpstreamMeta, AcquisitionDisposition)> {
        let pinned = &self.disposition["Captured"]["pinned_cut"];
        let (meta, at) = match self.src.as_str() {
            ep724::SOURCE => {
                let value = self.upstream["Http"]["last_modified"]
                    .as_str()
                    .ok_or("workbook clock")?;
                return Ok((
                    UpstreamMeta::LastModified(value.into()),
                    AcquisitionDisposition::CompleteUnpinned,
                ));
            }
            portal::SOURCE => {
                let value = &self.upstream["Opendatasoft"];
                let before = value["data_processed_before"]
                    .as_str()
                    .ok_or("portal clock")?;
                if value["data_processed_after"] != before
                    || pinned != &format!("data_processed={before}")
                {
                    return Err("mixed portal clock".into());
                }
                let meta = UpstreamMeta::LastModified(format!("data_processed={before}"));
                let at = portal::processed(&meta).ok_or("portal time")?;
                (meta, at)
            }
            _ => {
                let value = &self.upstream["Socrata"];
                let seconds = value["rows_updated_at_before"]
                    .as_i64()
                    .ok_or("Socrata clock")?;
                if value["rows_updated_at_after"] != seconds
                    || pinned != &format!("rowsUpdatedAt={seconds}")
                {
                    return Err("mixed Socrata clock".into());
                }
                let at = UtcMillis::new(seconds.checked_mul(1000).ok_or("Socrata time")?);
                (UpstreamMeta::SocrataRowsUpdatedAt(at), at)
            }
        };
        Ok((meta, AcquisitionDisposition::Complete { pinned_cut: at }))
    }

    fn expected_rows(&self) -> Result<u64> {
        let metadata = if self.src == portal::SOURCE {
            "Opendatasoft"
        } else {
            "Socrata"
        };
        let m = &self.upstream[metadata];
        let rows = m["metadata_rows"]
            .as_u64()
            .ok_or("missing expected row count")?;
        if rows == 0 || m["observed_rows"] != rows {
            return Err("incomplete source capture".into());
        }
        Ok(rows)
    }

    fn seal(
        &self,
        archive: &Path,
        index: usize,
        store: &mut CommittedSnapshots,
        licence: LicenceEvidenceRef,
    ) -> Result<SnapshotId> {
        let source = SrcId::new(self.src.clone()).map_err(|_| "source")?;
        let evidence = licence == LicenceEvidenceRef::IsEvidence;
        let (schema, period, (upstream, acquisition)) = if evidence {
            // Scope the captured notice only to its observed day. No
            // backdated licence clearance is inferred for a data release.
            let at = CivilDate::from_unix_day(self.retrieved_at.div_euclid(86_400_000))?;
            (
                SchemaVersion {
                    source: source.clone(),
                    major: 0,
                    minor: 1,
                },
                DataPeriod { from: at, to: at },
                (
                    UpstreamMeta::Absent,
                    AcquisitionDisposition::CompleteUnpinned,
                ),
            )
        } else {
            let schema = match self.src.as_str() {
                ep724::SOURCE => ep724::consolidated_schema(),
                portal::SOURCE => portal::Layout::Railroad.schema(),
                name => agtransport::dataset(name).ok_or("dataset")?.schema(),
            };
            (schema, self.coverage()?, self.clock()?)
        };
        // Verify the whole acquisition, including HTTP or dataset metadata.
        // Only the data-bearing member is visible to the single-file parser.
        let mut selected = None;
        for blob in &self.blobs {
            let bytes = blob.read(archive)?;
            let wanted = if evidence {
                blob.media_type != "message/http"
            } else if self.src == ep724::SOURCE {
                blob.media_type
                    == "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
            } else {
                blob.media_type == "text/csv"
            };
            if wanted && selected.replace(bytes).is_some() {
                return Err("multiple matching blobs".into());
            }
        }
        let raw = selected.ok_or("missing body")?;
        let body = Body(BlobRef::for_bytes(&raw), raw);
        let snapshot = Snapshot::seal(AcquisitionManifest {
            source,
            entry_version: 1,
            schema,
            retrieved_at: UtcMillis::new(self.retrieved_at),
            retrieval: Retrieval::Archive {
                origin: format!("week0:{PREFIX}:{index}:{}", self.target_id),
            },
            raw: vec![body.0],
            upstream,
            published: None,
            data_period: period,
            licence_evidence: licence,
            lane: LicenceLane::Open,
            acquisition,
        });
        store.commit(snapshot, &body).map_err(|e| e.detail.into())
    }
}

pub struct Archive {
    pub store: CommittedSnapshots,
    pub plan: Plan,
    pub rows: BTreeMap<Mirror, u64>,
    pub evidence: BTreeMap<String, SnapshotId>,
}

pub fn open(root: &Path) -> Result<Archive> {
    let mut bytes = vec![0; BYTES];
    regular(&root.join("week0_manifest.jsonl"))?.read_exact(&mut bytes)?;
    checked(&bytes, PREFIX)?;
    let lines = std::str::from_utf8(&bytes)?.lines().collect::<Vec<_>>();
    let get = |index: usize| -> Result<Row> {
        Ok(serde_json::from_str(
            lines.get(index - 1).ok_or("missing manifest line")?,
        )?)
    };
    let mut store = CommittedSnapshots::default();
    let mut ids = BTreeMap::new();
    let mut rows = BTreeMap::new();
    let mut evidence = BTreeMap::new();
    let mut primary = None;
    for (i, (licence, body)) in ROWS.into_iter().enumerate() {
        let id = format!("SRC-US-{:03}", i + 41);
        let terms = get(licence)?;
        let input = get(body)?;
        terms.validate(&id, "LicenceEvidence")?;
        input.validate(&id, "Data")?;
        let notice = terms.seal(root, licence, &mut store, LicenceEvidenceRef::IsEvidence)?;
        let data = input.seal(root, body, &mut store, LicenceEvidenceRef::Captured(notice))?;
        evidence.insert(id.clone(), notice);
        if id == ep724::SOURCE {
            primary = Some(data);
        } else {
            let mirror = Mirror::new(&id).map_err(|_| "unexpected mirror")?;
            let columns = agtransport::dataset(&id).map_or(1, |d| d.values.len() as u64);
            rows.insert(
                mirror,
                input.expected_rows()?.checked_mul(columns).ok_or("rows")?,
            );
            ids.insert(mirror, data);
        }
    }
    let plan = Plan::new(primary.ok_or("missing primary")?, ids);
    Ok(Archive {
        store,
        plan,
        rows,
        evidence,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn manifest_clock_and_population_have_to_agree() {
        let mut r: Row = serde_json::from_value(json!({
            "src":"SRC-US-043","role":"Data","target_id":"us043-9z94-b4fw-data",
            "retrieved_at":1796015601508_i64,
            "observed_coverage":"2014-10-17..2026-11-13 (Week Ending Date)",
            "blobs":[],
            "disposition":{"Captured":{"pinned_cut":"rowsUpdatedAt=1795098168"}},
            "upstream":{"Socrata":{"metadata_rows":49344,"observed_rows":49344,
                "rows_updated_at_after":1795098168,"rows_updated_at_before":1795098168}}
        }))
        .unwrap();
        r.validate("SRC-US-043", "Data").unwrap();
        assert!(r.validate("SRC-US-043", "LicenceEvidence").is_err());
        assert!(r.validate("SRC-US-044", "Data").is_err());
        assert_eq!(r.expected_rows().unwrap(), 49344);
        let t = UtcMillis::new(1_795_098_168_000);
        assert_eq!(
            r.clock().unwrap(),
            (
                UpstreamMeta::SocrataRowsUpdatedAt(t),
                AcquisitionDisposition::Complete { pinned_cut: t }
            )
        );
        assert_eq!(
            r.coverage().unwrap(),
            DataPeriod {
                from: day("2014-10-11").unwrap(),
                to: day("2026-11-13").unwrap()
            }
        );
        r.upstream["Socrata"]["observed_rows"] = json!(49343);
        assert!(r.expected_rows().is_err());
        r.upstream["Socrata"]["rows_updated_at_after"] = json!(1795098169);
        assert!(r.clock().is_err());
        r.disposition = json!({"Superseded":{}});
        assert!(r.validate("SRC-US-043", "Data").is_err());
        println!(
            "Checked dwell acquisition metadata. Refused wrong role, source, row count, cut and superseded record"
        );
    }

    #[test]
    fn raw_sha_and_prefix_must_match() {
        let input = b"abc";
        let known = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        checked(input, known).unwrap();
        assert!(checked(b"abd", known).is_err());
        assert!(checked(input, PREFIX).is_err());
        let blob = Blob {
            sha256: "../header".into(),
            bytes: 3,
            media_type: "text/csv".into(),
        };
        assert_eq!(
            blob.read(Path::new(".")).unwrap_err().to_string(),
            "invalid archive address"
        );
        println!("One changed byte, a foreign manifest and a non-address are rejected");
    }
}
