//! BD-0088. Dated US operating clauses shared by the duty and signal checks.
//! These are the recorded readings of the named instruments. Installation,
//! eligibility at an information cut and any operating approval are separate.
pub mod ptc;
pub mod rail;
mod sources;
pub mod spec;

use crate::{
    ClauseEntry, ClauseError, ClauseRef, ClauseRegistry, ClauseSource, Jurisdiction, LawRef,
    LawStatus, LawVersion, LawVersionId, LegalInstrumentKind as Instrument, LimitBasis,
    PinnedManifest, ProvisionRef, Register, RegisterArchive, Row, RowId, RowLoadError,
    SnapshotIndex, SourceRef, TextPolicy, load_rows,
};
use frr_claim::{TimeBound, ValidWindow};
use frr_core::{
    Digest,
    ids::{ClaimId, EvidenceCutId},
    key::SnapshotId,
    time::CivilDate,
};
use serde::{Deserialize, Serialize};
use sources::{DOCUMENTS, Document, FRA, REPORT, SIGNAL, STATUTE, date};
use std::collections::BTreeMap;

pub fn capture_day() -> CivilDate {
    date((2027, 1, 1))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Standing {
    Fact,
    Hypothesis,
    Open,
}

/// No generic law loader knows which instruments implement a duty regime.
/// Apply the foreign HOS restriction at enrollment, before admitting any row.
pub fn load_hos_rows(
    index: &SnapshotIndex,
    laws: impl IntoIterator<Item = (LawVersion, Standing)>,
) -> Result<Register, RowLoadError> {
    let mut rows = Vec::new();
    for (law, standing) in laws {
        if matches!(law.jurisdiction, Jurisdiction::Ca | Jurisdiction::Mx)
            && standing != Standing::Fact
        {
            return Err(RowLoadError::ForeignHosWithoutFact {
                row: RowId::Law(law.id),
                jurisdiction: law.jurisdiction,
            });
        }
        rows.push(Row::Law(law));
    }
    load_rows(index, rows)
}

/// Standing is a property of a citation. It cannot revive a superseded
/// version or open a window early.
pub fn in_effect(law: &LawVersion, standing: Standing, at: CivilDate) -> bool {
    if cfg!(feature = "mut-label-decides-operation") && standing == Standing::Fact {
        eprintln!("MUTANT_ACTIVATED: mut-label-decides-operation (FACT used as operating status)");
        return true;
    }
    crate::operative(law, at)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct LimboReadings {
    pub default: &'static str,
    pub sensitivity: &'static str,
}

pub const ID52: &str = "77 FR 12408 §V.D.1";
pub const LITERAL: &str = "49 USC 21103(c)(1) literal";

/// Computational basis behind the printed reference. A change in display
/// spelling must never switch how a crew's limbo time is measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimboBasis {
    FraTourElapsed,
    LiteralOnDuty,
}

pub fn default_limbo() -> LimboBasis {
    if cfg!(feature = "mut-literal-limbo-default") {
        eprintln!(
            "MUTANT_ACTIVATED: mut-literal-limbo-default (switch the default to the literal sensitivity)"
        );
        LimboBasis::LiteralOnDuty
    } else {
        LimboBasis::FraTourElapsed
    }
}

pub fn limbo_readings() -> LimboReadings {
    match default_limbo() {
        LimboBasis::FraTourElapsed => LimboReadings {
            default: ID52,
            sensitivity: LITERAL,
        },
        LimboBasis::LiteralOnDuty => LimboReadings {
            default: LITERAL,
            sensitivity: ID52,
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsRule {
    A1,
    A2,
    A3,
    A4,
    B,
    C1,
    C2,
    C3,
    C4,
    D,
    E,
    Interpretation,
    ExcessReport,
    Block,
    Control,
}
use UsRule::*;

pub const HOS: [UsRule; 11] = [A1, A2, A3, A4, B, C1, C2, C3, C4, D, E];
pub const ALL: [UsRule; 15] = [
    A1,
    A2,
    A3,
    A4,
    B,
    C1,
    C2,
    C3,
    C4,
    D,
    E,
    Interpretation,
    ExcessReport,
    Block,
    Control,
];

impl UsRule {
    // These numbers are version keys in the seed, never a parser for a legal citation.
    fn definition(
        self,
    ) -> (
        u32,
        &'static str,
        &'static str,
        &'static Document,
        Option<usize>,
    ) {
        match self {
            A1 => (2110301, "US-A1", "49 USC 21103(a)(1)", &STATUTE, Some(1)),
            A2 => (2110302, "US-A2", "49 USC 21103(a)(2)", &STATUTE, Some(2)),
            A3 => (2110303, "US-A3", "49 USC 21103(a)(3)", &STATUTE, Some(3)),
            A4 => (2110304, "US-A4", "49 USC 21103(a)(4)", &STATUTE, Some(4)),
            B => (2110305, "US-B", "49 USC 21103(b)", &STATUTE, Some(5)),
            C1 => (2110306, "US-C1", "49 USC 21103(c)(1)", &STATUTE, Some(7)),
            C2 => (2110307, "US-C2", "49 USC 21103(c)(2)", &STATUTE, Some(8)),
            C3 => (2110308, "US-C3", "49 USC 21103(c)(3)", &STATUTE, Some(9)),
            C4 => (2110309, "US-C4", "49 USC 21103(c)(4)", &STATUTE, Some(10)),
            D => (2110310, "US-D", "49 USC 21103(d)", &STATUTE, Some(11)),
            E => (2110311, "US-E", "49 USC 21103(e)", &STATUTE, Some(12)),
            Interpretation => (7712408, "FRA-2012", "77 FR 12408", &FRA, None),
            ExcessReport => (22819, "US-REPORT", "49 CFR 228.19", &REPORT, None),
            Block => (236032, "PTC-C2", "49 CFR 236.0(c)(2)", &SIGNAL, Some(0)),
            Control => (236042, "PTC-D2", "49 CFR 236.0(d)(2)", &SIGNAL, Some(1)),
        }
    }

    pub fn id(self) -> LawVersionId {
        LawVersionId::new_checked(self.definition().0)
    }
    pub fn code(self) -> &'static str {
        self.definition().1
    }
    pub fn from_code(code: &str) -> Option<Self> {
        ALL.into_iter().find(|row| row.code() == code)
    }
    pub fn from_id(id: LawVersionId) -> Option<Self> {
        ALL.into_iter().find(|row| row.id() == id)
    }

    /// Every provision required to interpret this clause, including the separately dated
    /// interpretation and monthly reporting rule where applicable.
    pub fn rows(self) -> Vec<LawVersionId> {
        let mut rows = vec![self.id()];
        if matches!(self, A1 | A3 | A4 | B | C1 | C2 | C4 | E) {
            rows.push(Interpretation.id());
        }
        if self == C3 {
            rows.push(ExcessReport.id());
        }
        rows
    }

    pub fn start(self) -> CivilDate {
        date(match self {
            Block => (2012, 1, 17),
            Control => (2015, 12, 31),
            Interpretation => (2012, 5, 29),
            ExcessReport => (2025, 10, 1),
            // The statute is modeled from the D5 reading. Do not infer an
            // enactment date or reconstruct earlier versions from a later text.
            _ => (2026, 11, 27),
        })
    }

    fn instrument(self) -> Instrument {
        match self {
            Interpretation if cfg!(feature = "mut-merged-interpretation") => {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-merged-interpretation (interpretation collapsed to statute)"
                );
                Instrument::Statute
            }
            Interpretation => Instrument::Interpretation,
            Block | Control | ExcessReport => Instrument::Rule,
            _ => Instrument::Statute,
        }
    }

    fn version(self) -> LawVersion {
        let (_, code, cite, doc, _) = self.definition();
        let digest = doc.digest();
        let valid = ValidWindow::new(
            TimeBound::Exact(self.start().start_of_day().expect("seed day")),
            TimeBound::Unbounded {
                witness: ClaimId::from_digest(digest),
            },
        )
        .expect("open-ended seed interval");
        LawVersion {
            id: self.id(),
            jurisdiction: Jurisdiction::Us,
            instrument: self.instrument(),
            citation: cite.into(),
            provision: ProvisionRef::new(code).expect("seed provision"),
            status: LawStatus::InForce,
            valid,
            sources: vec![SourceRef {
                url: doc.url.into(),
                retrieved: capture_day(),
                digest,
            }],
            verified_on: capture_day(),
            text_policy: TextPolicy::PublicDomain,
            limits: if matches!(self, Block | Control) {
                vec![LimitBasis::ApprovalOrCertification]
            } else {
                vec![]
            },
        }
    }

    pub fn citation(self) -> LawRef {
        LawRef {
            law: self.id(),
            clause: ClauseRef::new(self.code()).expect("seed clause"),
            snapshot: self.definition().3.snapshot().id(),
        }
    }

    fn clause(self) -> ClauseSource {
        let (_, _, _, doc, part) = self.definition();
        let LawRef {
            law,
            clause,
            snapshot,
        } = self.citation();
        let mut start = 0;
        let mut text = doc.text;
        if let Some(i) = part {
            for _ in 0..i {
                let (first, rest) = text.split_once("\n\n").expect("pinned paragraph boundary");
                start += first.len() + 2;
                text = rest;
            }
            text = text
                .split("\n\n")
                .next()
                .expect("pinned paragraph")
                .trim_end();
        }
        ClauseSource {
            entry: ClauseEntry {
                law,
                clause,
                snapshot,
                text_digest: Digest::hash(text.as_bytes()),
                successor: None,
            },
            blob: doc.digest(),
            start: start as u64,
            end: (start + text.len()) as u64,
        }
    }
}

/// Safe projection after the Cab has checked both the law and its bytes.
/// `read_on` dates the project's earlier reading. `retrieved` dates the
/// bytes actually held. The two dates must never be substituted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Provenance {
    pub clause: &'static str,
    pub instrument: Instrument,
    pub label: Standing,
    pub source: &'static str,
    pub read_on: Option<CivilDate>,
    pub retrieved: CivilDate,
    pub response: Digest,
    pub text: Digest,
    pub snapshot: SnapshotId,
    pub valid_from: CivilDate,
    pub limbo: Option<LimboReadings>,
    pub signal: Option<ptc::Thresholds>,
}

pub(crate) fn provenance(law: &LawVersion, pins: &[SnapshotId]) -> Option<Provenance> {
    let rule = UsRule::from_id(law.id)?;
    let doc = rule.definition().3;
    let snapshot = doc.snapshot().id();
    if law != &rule.version()
        || !pins.contains(&snapshot)
        || Digest::hash(doc.text.as_bytes()) != doc.digest()
    {
        return None;
    }
    Some(Provenance {
        clause: rule.code(),
        instrument: law.instrument,
        label: Standing::Fact,
        source: doc.source,
        read_on: doc.read_on.map(date),
        retrieved: law.sources[0].retrieved,
        response: doc.response.parse().expect("recorded response digest"),
        text: doc.digest(),
        snapshot,
        valid_from: rule.start(),
        limbo: (rule == C1).then(limbo_readings),
        signal: ptc::thresholds(rule),
    })
}

#[derive(Debug)]
pub enum UsLoadError {
    Text(&'static str),
    Rows(RowLoadError),
    Clause(ClauseError),
}

/// A closed set of pinned inputs. No caller-provided status, replacement
/// text, or absent authority is silently used as a seed.
#[derive(Debug)]
pub struct UsBook {
    register: Register,
    clauses: ClauseRegistry,
    snapshots: Vec<PinnedManifest>,
}

impl UsBook {
    pub fn load() -> Result<Self, UsLoadError> {
        for doc in DOCUMENTS {
            if doc.digest() != Digest::hash(doc.text.as_bytes()) {
                return Err(UsLoadError::Text(doc.source));
            }
        }
        let held = DOCUMENTS.map(Document::snapshot);
        let index = SnapshotIndex::from_snapshots(&held);
        let register = load_hos_rows(&index, ALL.map(|rule| (rule.version(), Standing::Fact)))
            .map_err(UsLoadError::Rows)?;
        let blobs = Self::blobs();
        let clauses = ClauseRegistry::default()
            .revision(&register, &index, ALL.map(UsRule::clause), [], |h| {
                blobs.get(&h).cloned()
            })
            .map_err(UsLoadError::Clause)?;
        let snapshots = held
            .iter()
            .map(|snap| PinnedManifest {
                id: snap.id(),
                manifest: snap.manifest().clone(),
            })
            .collect();
        Ok(Self {
            register,
            clauses,
            snapshots,
        })
    }

    pub fn rows(&self) -> &Register {
        &self.register
    }

    pub fn last_retrieval(&self) -> frr_core::time::UtcMillis {
        self.snapshots
            .iter()
            .map(|s| s.manifest.retrieved_at)
            .max()
            .expect("four pinned documents")
    }
    pub fn clauses(&self) -> &ClauseRegistry {
        &self.clauses
    }

    pub fn blobs() -> BTreeMap<Digest, Vec<u8>> {
        DOCUMENTS
            .map(|d| (d.digest(), d.text.as_bytes().to_vec()))
            .into()
    }

    /// The caller supplies the information cut. The archive does not
    /// authorize it. RuleBook::new rechecks the read set and witnesses.
    pub fn archive(&self, cut: EvidenceCutId, synthetic: bool) -> RegisterArchive {
        RegisterArchive {
            as_of: capture_day(),
            cut,
            synthetic,
            snapshots: self.snapshots.clone(),
            laws: self.register.laws().cloned().collect(),
            actions: vec![],
            cards: vec![],
            previous_verifications: vec![],
            reviewed_actions: vec![],
        }
    }

    pub fn operating(&self, rule: UsRule, at: CivilDate) -> bool {
        rule.rows().into_iter().all(|id| {
            self.register
                .law(id)
                .is_some_and(|l| in_effect(l, Standing::Fact, at))
        })
    }
}
