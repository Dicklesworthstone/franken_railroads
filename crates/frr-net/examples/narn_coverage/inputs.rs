//! Offline inputs only. The two NARN acquisitions have no historic moment,
//! no published coverage dates and no joint publisher bundle. The original
//! capture index and all ordered members must agree before interpretation.
use super::Result;
use frr_core::{
    lane::LicenceLane,
    time::{CivilDate, UtcMillis},
};
use frr_ingest::{
    BlobRef, BlobStore, CommittedSnapshots, SchemaVersion, Snapshot, SnapshotId, narn,
};
use frr_net::schema::ReleaseId;
use frr_src::custody::{
    AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
    UpstreamMeta,
};
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use std::{collections::BTreeMap, fs::File, io::Read, path::Path};

pub const PREFIX: &str = "4baaafd9a31545ee095d7e7bc7aacc686c27f4fb7f7138c1b7935ed7e28985e7";
const SIZE: usize = 8_349_891;

fn regular(path: &Path) -> Result<File> {
    if !path.symlink_metadata()?.is_file() || path.canonicalize()? != path {
        return Err("expected a regular archive member without links".into());
    }
    Ok(File::open(path)?)
}

fn verify(bytes: &[u8], expected: &str) -> Result<()> {
    if format!("{:x}", Sha256::digest(bytes)) != expected {
        return Err("archive digest mismatch".into());
    }
    Ok(())
}

#[derive(Default)]
struct Raw(BTreeMap<BlobRef, Vec<u8>>);
impl BlobStore for Raw {
    fn read(&self, id: &BlobRef) -> Option<Vec<u8>> {
        self.0.get(id).cloned()
    }
}
impl Raw {
    fn load(&mut self, root: &Path, row: &Value) -> Result<Vec<BlobRef>> {
        let mut refs = Vec::new();
        for member in row["blobs"].as_array().ok_or("missing blobs")? {
            let sha = member["sha256"].as_str().ok_or("missing address")?;
            if sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err("invalid blob address".into());
            }
            let len = member["bytes"].as_u64().ok_or("missing size")?;
            let path = root.join("store/open/raw").join(sha);
            let file = regular(&path)?;
            let mut buf = Vec::new();
            file.take(len.checked_add(1).ok_or("length")?)
                .read_to_end(&mut buf)?;
            if buf.len() as u64 != len {
                return Err("wrong member size".into());
            }
            verify(&buf, sha)?;
            let key = BlobRef::for_bytes(&buf);
            refs.push(key);
            self.0.insert(key, buf);
        }
        if refs.is_empty() {
            return Err("empty acquisition".into());
        }
        Ok(refs)
    }
}

pub struct Layer {
    pub id: ReleaseId,
    pub notice: SnapshotId,
    pub count: u64,
    pub pages: usize,
    pub retrieved: i64,
}
pub struct Pair {
    pub store: CommittedSnapshots,
    pub lines: Layer,
    pub nodes: Layer,
}

struct Capture<'a> {
    root: &'a Path,
    rows: Vec<&'a str>,
}
impl Capture<'_> {
    fn row(&self, line: usize, schema: &SchemaVersion, role: &str) -> Result<Value> {
        let row: Value =
            serde_json::from_str(self.rows.get(line - 1).ok_or("missing acquisition")?)?;
        if row["role"] != role || row["src"] != schema.source.as_str() {
            return Err("unexpected capture source or role".into());
        }
        Ok(row)
    }

    fn layer(
        &self,
        store: &mut CommittedSnapshots,
        schema: SchemaVersion,
        notice_line: usize,
        data_line: usize,
        pins: &str,
    ) -> Result<Layer> {
        let terms = self.row(notice_line, &schema, "LicenceEvidence")?;
        let row = self.row(data_line, &schema, "Data")?;
        if !terms["disposition"]["Captured"].is_object()
            || row["disposition"] != "CapturedUnpinned"
            || !row["observed_coverage"].is_null()
            || !row["published"].is_null()
        {
            return Err("changed acquisition disposition".into());
        }
        let pins: Value = serde_json::from_str(pins)?;
        let edit = edition(&row, &pins)?;
        let retrieved = row["retrieved_at"].as_i64().ok_or("missing retrieval")?;
        let count = row["upstream"]["ArcGis"]["object_ids"]
            .as_u64()
            .ok_or("missing ID count")?;
        let time = terms["retrieved_at"]
            .as_i64()
            .ok_or("missing notice clock")?;
        let day = CivilDate::from_unix_day(time.div_euclid(86_400_000))?;
        let mut raw = Raw::default();
        let source = schema.source.clone();
        let origin = |line, record: &Value| Retrieval::Archive {
            origin: format!(
                "NARN diagnostic {PREFIX} line {line} {}",
                record["target_id"]
            ),
        };
        let notice = Snapshot::seal(AcquisitionManifest {
            source: source.clone(),
            entry_version: 1,
            schema: SchemaVersion {
                source: source.clone(),
                major: 0,
                minor: 1,
            },
            retrieved_at: UtcMillis::new(time),
            retrieval: origin(notice_line, &terms),
            raw: raw.load(self.root, &terms)?,
            upstream: UpstreamMeta::Absent,
            published: None,
            data_period: DataPeriod { from: day, to: day },
            licence_evidence: LicenceEvidenceRef::IsEvidence,
            lane: LicenceLane::Open,
            acquisition: AcquisitionDisposition::CompleteUnpinned,
        });
        let notice = store.commit(notice, &raw).map_err(|_| "notice custody")?;
        let members = raw.load(self.root, &row)?;
        if members.len() < 3 {
            return Err("incomplete layer".into());
        }
        let pages = members.len() - 2;
        let layer: Value = serde_json::from_slice(&raw.0[&members[0]])?;
        if layer["editingInfo"]["dataLastEditDate"] != edit {
            return Err("wrong edition".into());
        }
        // HYPOTHESIS. Same diagnostic edition as the registered excerpts
        // of these exact acquisitions. Neither the edit clock nor this
        // working label supplies evidence of a valid-time interval.
        let edition = CivilDate::new(2026, 10, 20)?;
        let stamp = UtcMillis::new(edit);
        let data = Snapshot::seal(AcquisitionManifest {
            source: source.clone(),
            entry_version: 1,
            schema,
            retrieved_at: UtcMillis::new(retrieved),
            retrieval: origin(data_line, &row),
            raw: members,
            upstream: UpstreamMeta::ArcGisEditDate(stamp),
            published: None,
            data_period: DataPeriod {
                from: edition,
                to: edition,
            },
            licence_evidence: LicenceEvidenceRef::Captured(notice),
            lane: LicenceLane::Open,
            acquisition: AcquisitionDisposition::CompleteUnpinned,
        });
        let snapshot = store.commit(data, &raw).map_err(|_| "data custody")?;
        Ok(Layer {
            id: ReleaseId {
                source,
                snapshot,
                published: None,
                data_edit: Some(stamp),
            },
            notice,
            count,
            pages,
            retrieved,
        })
    }
}

fn edition(row: &Value, pins: &Value) -> Result<i64> {
    let upstream = &row["upstream"]["ArcGis"];
    let edit = upstream["data_last_edit_before"]
        .as_i64()
        .ok_or("missing initial edit clock")?;
    let target = row["target_id"].as_str().ok_or("missing target")?;
    let digest = row["blobs"][0]["sha256"].as_str().ok_or("missing layer")?;
    if upstream["data_last_edit_after"] != edit
        || upstream["supports_historic_moment"] != false
        || row["retrieved_at"].as_i64().is_none_or(|t| t < edit)
        || pins["source"] != row["src"]
        || pins["schema"] != "1.0"
        || pins["origin"] != format!("week0 excerpt {target} {digest}")
        || pins["retrieved_at_ms"] != row["retrieved_at"]
        || pins["arcgis_edit_ms"] != edit
        || pins["from"] != "2026-10-20"
        || pins["to"] != pins["from"]
    {
        return Err("capture disagrees with registered layer, clock or diagnostic edition".into());
    }
    Ok(edit)
}
const LINES: &str = include_str!("../../../../fixtures/ingest/SRC-NA-001/1.0/snapshots.json");
const NODES: &str = include_str!("../../../../fixtures/ingest/SRC-NA-002/1.0/snapshots.json");

pub fn open(root: &Path) -> Result<Pair> {
    if !root.symlink_metadata()?.is_dir() {
        return Err("expected an archive directory".into());
    }
    let root = root.canonicalize()?;
    let mut bytes = vec![0; SIZE];
    regular(&root.join("week0_manifest.jsonl"))?.read_exact(&mut bytes)?;
    verify(&bytes, PREFIX)?;
    let capture = Capture {
        root: &root,
        rows: std::str::from_utf8(&bytes)?.lines().collect(),
    };
    let mut store = CommittedSnapshots::default();
    let lines = capture.layer(&mut store, narn::lines_schema(), 2007, 2476, LINES)?;
    let nodes = capture.layer(&mut store, narn::nodes_schema(), 6562, 2782, NODES)?;
    Ok(Pair {
        store,
        lines,
        nodes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn edition_is_bound_to_the_original_capture() {
        let layer = include_bytes!("../../../../fixtures/ingest/SRC-NA-001/1.0/layer.json");
        let pins: Value = serde_json::from_str(LINES).unwrap();
        let hash = pins["origin"]
            .as_str()
            .unwrap()
            .split_whitespace()
            .last()
            .unwrap();
        verify(layer, hash).unwrap();
        assert!(verify(&layer[1..], hash).is_err());
        let edit = pins["arcgis_edit_ms"].as_i64().unwrap();
        let row = json!({"src":"SRC-NA-001","target_id":"na001-lines-data",
            "retrieved_at":pins["retrieved_at_ms"],"blobs":[{"sha256":hash}],
            "upstream":{"ArcGis":{"data_last_edit_before":edit,"data_last_edit_after":edit,
                "supports_historic_moment":false}}});
        assert_eq!(edition(&row, &pins).unwrap(), edit);
        let wrong_layer: Value = serde_json::from_str(NODES).unwrap();
        assert!(edition(&row, &wrong_layer).is_err());
        for (field, wrong) in [
            ("/upstream/ArcGis/data_last_edit_after", json!(edit + 1)),
            ("/upstream/ArcGis/supports_historic_moment", json!(true)),
            ("/retrieved_at", json!(edit - 1)),
            ("/blobs/0/sha256", json!("foreign")),
        ] {
            let mut bad = row.clone();
            *bad.pointer_mut(field).unwrap() = wrong;
            assert!(edition(&bad, &pins).is_err(), "{field}");
        }
        println!(
            "Original layer hash and clock checked, shortened layer, swapped registrations and four drift cases refused"
        );
    }
}
