//! Only facts selected by a card enter its accumulator. Revision keys are
//! distinct from group keys. Replace and cancel undo the old contribution,
//! including when a correction changes the reporting group.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Reduction {
    /// One current row per key, in canonical key order.
    LatestRows,
    /// Integer sufficient statistics, with exact count and signed sum per group.
    GroupTotals,
    /// Already projected rows, in canonical key order. The operator may
    /// neither re-encode them nor add fields or change record boundaries.
    VerbatimRows,
}

#[derive(Clone, Debug, Serialize)]
pub enum Contribution {
    Row(Vec<u8>),
    Value { group: Digest, value: i64 },
}

#[derive(Clone, Debug, Serialize)]
pub enum Change {
    Insert(Contribution),
    Correct(Contribution),
    Cancel,
}

/// Issued by the trusted event projection, in commit order. Corrections
/// refer to the original observed instant, even when committed much later.
#[derive(Clone, Debug, Serialize)]
pub struct FactDelta {
    pub schema: SchemaId,
    pub scope: Digest,
    pub key: Digest,
    pub observed_ms: i64,
    pub change: Change,
    pub reads: Taint,
}

/// Commit ordered net changes without expanding row bytes and identifiers
/// into JSON. A run of observations typically shares its schema, scope and
/// licence, so canonicalize those once per run. Every entry still commits
/// its own header, key, observation time and tagged operation.
pub(super) fn frame_digest(
    parent: Digest,
    through_ms: i64,
    frame: &[FactDelta],
) -> Result<Digest, RenderError> {
    let mut hash = blake3::Hasher::new();
    hash.update(b"frr.report.prefix/v1\0");
    hash.update(parent.as_bytes());
    hash.update(&through_ms.to_be_bytes());
    hash.update(&(frame.len() as u64).to_be_bytes());
    let mut previous = None;
    let mut header = UNSET;
    for f in frame {
        let feed = (&f.schema, f.scope, &f.reads);
        if previous != Some(feed) {
            header = commitment("frr.report.feed/v1", feed)?;
            previous = Some(feed);
        }
        hash.update(header.as_bytes());
        hash.update(f.key.as_bytes());
        hash.update(&f.observed_ms.to_be_bytes());
        let contribution = match &f.change {
            Change::Insert(value) => {
                hash.update(&[0]);
                value
            }
            Change::Correct(value) => {
                hash.update(&[1]);
                value
            }
            Change::Cancel => {
                hash.update(&[2]);
                continue;
            }
        };
        match contribution {
            Contribution::Row(bytes) => {
                hash.update(&[0]);
                frame_bytes(&mut hash, bytes);
            }
            Contribution::Value { group, value } => {
                hash.update(&[1]);
                hash.update(group.as_bytes());
                hash.update(&value.to_be_bytes());
            }
        }
    }
    Ok(Digest::from_bytes(hash.finalize().into()))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupTotal {
    pub group: Digest,
    pub count: u64,
    pub sum: i128,
}

#[derive(Clone, Default)]
pub(super) struct Accumulator {
    live: BTreeMap<Digest, (i64, Contribution)>,
    totals: BTreeMap<Digest, GroupTotal>,
    pub reads: Taint,
}

impl Accumulator {
    // Within a frame each key has exactly one net update. Preflight all
    // operators before changing any, so invalid frames can be retried.
    pub fn check(&self, f: &FactDelta, reduction: Reduction) -> Result<(), RenderError> {
        let existing = self.live.get(&f.key);
        if existing.is_some_and(|(ms, _)| *ms != f.observed_ms) {
            return Err(RenderError::OutOfScope);
        }
        let present = existing.is_some();
        let contribution = match &f.change {
            Change::Insert(c) if !present => c,
            Change::Correct(c) if present => c,
            Change::Cancel if present => return Ok(()),
            _ => return Err(RenderError::OutOfScope),
        };
        match (reduction, contribution) {
            (Reduction::LatestRows | Reduction::VerbatimRows, Contribution::Row(_))
            | (Reduction::GroupTotals, Contribution::Value { .. }) => Ok(()),
            _ => Err(RenderError::OutOfScope),
        }
    }

    pub fn apply(&mut self, f: &FactDelta) {
        self.reads = self.reads.join(&f.reads);
        if let Some((_, Contribution::Value { group, value })) = self.live.remove(&f.key) {
            let total = self
                .totals
                .get_mut(&group)
                .expect("outstanding group contribution");
            total.sum -= i128::from(value);
            total.count -= 1;
            if total.count == 0 {
                self.totals.remove(&group);
            }
        }
        if let Change::Insert(c) | Change::Correct(c) = &f.change {
            if let Contribution::Value { group, value } = c {
                let total = self.totals.entry(*group).or_insert(GroupTotal {
                    group: *group,
                    count: 0,
                    sum: 0,
                });
                // At most usize::MAX live i64 contributions fit a process.
                total.sum += i128::from(*value);
                total.count += 1;
            }
            self.live.insert(f.key, (f.observed_ms, c.clone()));
        }
    }

    pub fn project(&self, reduction: Reduction) -> Result<Vec<Vec<u8>>, RenderError> {
        match reduction {
            Reduction::LatestRows | Reduction::VerbatimRows => self
                .live
                .values()
                .map(|(_, v)| match v {
                    Contribution::Row(bytes) => Ok(bytes.clone()),
                    _ => Err(RenderError::OutOfScope),
                })
                .collect(),
            Reduction::GroupTotals => self
                .totals
                .values()
                .map(|v| serde_json::to_vec(v).map_err(|_| RenderError::OutOfScope))
                .collect(),
        }
    }
}
