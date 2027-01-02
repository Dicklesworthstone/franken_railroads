//! Local, read-only BNSF excerpt registration. See the offline extractor
//! in fixtures/ingest/ep724. These snapshots are test inputs only.
use super::{Clock, Days, Fault, Frame, Mirror, Plan, Receipt, compare, hash};
use crate::{
    BlobRef, BlobStore, CommittedSnapshots, Snapshot, SnapshotId, SrcId, agtransport, ep724, portal,
};
use frr_core::{
    Digest,
    time::{CivilDate, UtcMillis},
};
use frr_src::{
    LicenceLane,
    custody::{
        AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
        UpstreamMeta,
    },
};
use serde::Deserialize;
use std::collections::BTreeMap;

pub const SPEC: &str = "week0-bnsf-2026-11-18";
pub const MISSING_YARD: &str = "week0-bnsf-2026-11-18-missing-yard";

const PINS: &str = include_str!("../../../../fixtures/ingest/ep724/snapshots.json");
macro_rules! excerpt {
    ($file:literal) => {
        include_bytes!(concat!("../../../../fixtures/ingest/ep724/", $file)).as_slice()
    };
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Cut {
    Modified(String),
    Updated(i64),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AcquisitionPin {
    source: String,
    origin: String,
    retrieved_at_ms: i64,
    upstream: Cut,
    first: String,
    last: String,
    blob: BlobRef,
    snapshot: SnapshotId,
}

struct Raw<'a>(&'a [u8]);
impl BlobStore for Raw<'_> {
    fn read(&self, blob: &BlobRef) -> Option<Vec<u8>> {
        (*blob == BlobRef::for_bytes(self.0)).then(|| self.0.to_vec())
    }
}

fn register(
    store: &mut CommittedSnapshots,
    pin: AcquisitionPin,
    idx: usize,
    bytes: &[u8],
    plant: bool,
) -> Result<SnapshotId, Fault> {
    if pin.source != format!("SRC-US-{:03}", 41 + idx) || pin.blob != BlobRef::for_bytes(bytes) {
        return Err(Fault::Source);
    }
    let source = SrcId::new(&pin.source).map_err(|_| Fault::Source)?;
    let schema = match pin.source.as_str() {
        ep724::SOURCE => ep724::consolidated_schema(),
        portal::SOURCE => portal::Layout::Railroad.schema(),
        s => agtransport::dataset(s).ok_or(Fault::Source)?.schema(),
    };
    let mut manifest = AcquisitionManifest {
        source,
        entry_version: 1,
        schema,
        retrieved_at: UtcMillis::new(pin.retrieved_at_ms),
        retrieval: Retrieval::Archive { origin: pin.origin },
        raw: vec![pin.blob],
        upstream: match pin.upstream {
            Cut::Updated(ms) => UpstreamMeta::SocrataRowsUpdatedAt(UtcMillis::new(ms)),
            Cut::Modified(cut) => UpstreamMeta::LastModified(cut),
        },
        published: None,
        data_period: DataPeriod {
            from: portal::iso_date(&pin.first).ok_or(Fault::Source)?,
            to: portal::iso_date(&pin.last).ok_or(Fault::Source)?,
        },
        licence_evidence: LicenceEvidenceRef::IsEvidence,
        lane: LicenceLane::Open,
        acquisition: AcquisitionDisposition::CompleteUnpinned,
    };
    let snapshot = Snapshot::seal(manifest.clone());
    if snapshot.id() != pin.snapshot {
        return Err(Fault::Source);
    }
    if !plant {
        return store
            .commit(snapshot, &Raw(bytes))
            .map_err(|_| Fault::Source);
    }
    // A different acquisition, with its own identity, for the red E2E.
    let copy: String = std::str::from_utf8(bytes)
        .map_err(|_| Fault::Source)?
        .split_inclusive('\n')
        .filter(|l| !l.contains(",BNSF,\"Barstow, CA\","))
        .collect();
    if copy.lines().count() != 41 {
        return Err(Fault::Source);
    }
    manifest.retrieval = Retrieval::Archive {
        origin: format!("synthetic missing yard from {}", pin.blob.content_hash()),
    };
    manifest.raw = vec![BlobRef::for_bytes(copy.as_bytes())];
    store
        .commit(Snapshot::seal(manifest), &Raw(copy.as_bytes()))
        .map_err(|_| Fault::Source)
}

pub struct Trial {
    pub frame: Frame,
    pub store: CommittedSnapshots,
    pub inventory: Digest,
    pub planted: bool,
}

impl Trial {
    pub fn freeze(spec: &str) -> Result<Self, Fault> {
        let planted = match spec {
            SPEC => false,
            MISSING_YARD => true,
            _ => return Err(Fault::Frame),
        };
        let files = [
            excerpt!("SRC-US-041.xlsx"),
            excerpt!("SRC-US-042.csv"),
            excerpt!("SRC-US-043.csv"),
            excerpt!("SRC-US-044.csv"),
            excerpt!("SRC-US-045.csv"),
            excerpt!("SRC-US-046.csv"),
            excerpt!("SRC-US-047.csv"),
            excerpt!("SRC-US-048.csv"),
            excerpt!("SRC-US-049.csv"),
        ];
        let pins: [AcquisitionPin; 9] = serde_json::from_str(PINS).map_err(|_| Fault::Source)?;
        let mut store = CommittedSnapshots::default();
        let mut ids = BTreeMap::new();
        for (i, (pin, bytes)) in pins.into_iter().zip(files).enumerate() {
            let key = pin.source.clone();
            let s = register(&mut store, pin, i, bytes, planted && key == "SRC-US-043")?;
            ids.insert(key, s);
        }
        let inventory = hash("frr.ep724.fixture-set/v1", &ids)?;
        let primary = ids.remove(ep724::SOURCE).ok_or(Fault::Source)?;
        let mirrors = ids
            .into_iter()
            .map(|(s, id)| Ok((Mirror::new(&s)?, id)))
            .collect::<Result<_, Fault>>()?;
        let mut plan = Plan::new(primary, mirrors);
        for i in 0_i64..4 {
            let date = |n: i64| {
                CivilDate::new(2026, 10, 17)
                    .unwrap()
                    .checked_add_days(n + i * 7)
                    .map_err(|_| Fault::Frame)
            };
            plan.portal_calendar.insert(
                Days {
                    start: date(0)?,
                    end: date(7)?,
                },
                Clock {
                    filing: date(11)?,
                    explained: true,
                },
            );
        }
        let frame = Frame::freeze(&store, plan)?;
        Ok(Self {
            frame,
            store,
            inventory,
            planted,
        })
    }

    pub fn run(&self, source: Mirror) -> Result<Receipt, Fault> {
        let &id = self.frame.mirrors().get(&source).ok_or(Fault::Frame)?;
        compare(Some(&self.frame), &self.store, source, id)
    }
}

mod controls;
pub use controls::{Control, Transition, transition};
