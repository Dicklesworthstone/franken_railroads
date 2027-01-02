//! Pinned inspection clauses used by the M1 Section Gang machine. The
//! capture can support a simulation of the recorded reading. It does not
//! reconstruct historical versions, designate track, or establish a waiver.
use super::{sources::RAIL, *};
use frr_core::time::UtcMillis;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailClause {
    Coverage,
    Designation,
    Interval,
    Plug,
    Equipment,
    Invalid,
    Remedies,
    Operator,
    Definitions,
}

use RailClause::*;

pub const CLAUSES: [RailClause; 9] = [
    Coverage,
    Designation,
    Interval,
    Plug,
    Equipment,
    Invalid,
    Remedies,
    Operator,
    Definitions,
];

impl RailClause {
    fn labels(self) -> (&'static str, &'static str) {
        match self {
            Coverage => ("US-213237-A", "(a)"),
            Designation => ("US-213237-B", "(b)"),
            Interval => ("US-213237-C", "(c)"),
            Plug => ("US-213237-PLUG", "(c)(1)-(3)"),
            Equipment => ("US-213237-F", "(f)"),
            Invalid => ("US-213237-G", "(g)"),
            Remedies => ("US-213237-H", "(h)"),
            Operator => ("US-213237-I", "(i)"),
            Definitions => ("US-213237-J", "(j)"),
        }
    }

    pub fn id(self) -> LawVersionId {
        LawVersionId::new_checked(match self {
            Coverage => 21323701,
            Designation => 21323702,
            Interval => 21323703,
            Plug => 21323731,
            Equipment => 21323706,
            Invalid => 21323707,
            Remedies => 21323708,
            Operator => 21323709,
            Definitions => 21323710,
        })
    }

    fn law(self) -> LawVersion {
        let (code, paragraph) = self.labels();
        let digest = RAIL.digest();
        // Earliest supported modeling date, not a guessed enactment date.
        let start = date(RAIL.read_on.expect("first documented reading"));
        LawVersion {
            id: self.id(),
            jurisdiction: Jurisdiction::Us,
            instrument: Instrument::Rule,
            citation: format!("49 CFR 213.237{paragraph}"),
            provision: ProvisionRef::new(code).expect("provision label"),
            status: LawStatus::InForce,
            valid: ValidWindow::new(
                TimeBound::Exact(start.start_of_day().expect("reading date")),
                TimeBound::Unbounded {
                    witness: ClaimId::from_digest(digest),
                },
            )
            .expect("open-ended reading"),
            sources: vec![SourceRef {
                url: RAIL.url.into(),
                retrieved: capture_day(),
                digest,
            }],
            verified_on: capture_day(),
            text_policy: TextPolicy::PublicDomain,
            limits: vec![],
        }
    }
}

#[derive(Debug)]
pub struct RailRules {
    rows: Register,
    clauses: ClauseRegistry,
    snapshot: SnapshotId,
    retrieved: UtcMillis,
}

impl RailRules {
    pub fn load() -> Result<Self, UsLoadError> {
        let digest = RAIL.digest();
        if Digest::hash(RAIL.text.as_bytes()) != digest {
            return Err(UsLoadError::Text(RAIL.source));
        }
        let held = RAIL.snapshot();
        let index = SnapshotIndex::from_snapshots(std::slice::from_ref(&held));
        let rows =
            load_rows(&index, CLAUSES.map(|c| Row::Law(c.law()))).map_err(UsLoadError::Rows)?;
        let snapshot = held.id();
        let mut start = 0;
        let mut paragraphs = RAIL.text.trim_end().split("\n\n");
        let mut sources = Vec::new();
        for c in CLAUSES {
            let paragraph = paragraphs.next().ok_or(UsLoadError::Text(RAIL.source))?;
            let end = start + paragraph.len();
            sources.push(ClauseSource {
                entry: ClauseEntry {
                    law: c.id(),
                    clause: ClauseRef::new(c.labels().0).expect("clause label"),
                    snapshot,
                    text_digest: Digest::hash(paragraph.as_bytes()),
                    successor: None,
                },
                blob: digest,
                start: start as u64,
                end: end as u64,
            });
            start = end + 2;
        }
        if paragraphs.next().is_some() {
            return Err(UsLoadError::Text(RAIL.source));
        }
        let clauses = ClauseRegistry::default()
            .revision(&rows, &index, sources, [], |hash| {
                (hash == digest).then(|| RAIL.text.as_bytes().to_vec())
            })
            .map_err(UsLoadError::Clause)?;
        Ok(Self {
            rows,
            clauses,
            snapshot,
            retrieved: held.manifest().retrieved_at,
        })
    }
    pub fn citation(&self, c: RailClause) -> LawRef {
        LawRef {
            law: c.id(),
            clause: ClauseRef::new(c.labels().0).expect("clause label"),
            snapshot: self.snapshot,
        }
    }
    pub fn rows(&self) -> &Register {
        &self.rows
    }
    pub fn clauses(&self) -> &ClauseRegistry {
        &self.clauses
    }
    pub fn retrieved(&self) -> UtcMillis {
        self.retrieved
    }
    pub fn digest(&self) -> Digest {
        RAIL.digest()
    }
    pub fn operating(&self, day: CivilDate, as_of: UtcMillis) -> bool {
        as_of >= self.retrieved
            && CLAUSES.iter().all(|&c| {
                self.rows
                    .law(c.id())
                    .is_some_and(|law| crate::operative(law, day))
                    && self.clauses.pinned(&self.citation(c)).is_some()
            })
    }
}
