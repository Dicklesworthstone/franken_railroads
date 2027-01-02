//! Loading rows into a register, each bound to the Waybill snapshots it was read from.

use std::collections::BTreeMap;
use std::fmt;

use frr_core::digest::ContentHash;
use frr_core::key::{LawVersionId, SnapshotId};
use frr_core::time::CivilDate;
use frr_src::custody::{SnapshotIndex, SourceRef};

use crate::row::{DocketAction, DocketActionId, LawVersion, operative};

/// One row to load.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Row {
    Law(LawVersion),
    Docket(DocketAction),
}

/// A row's identity, for errors and for the snapshot binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RowId {
    Law(LawVersionId),
    Docket(DocketActionId),
}

impl Row {
    pub const fn id(&self) -> RowId {
        match self {
            Self::Law(law) => RowId::Law(law.id),
            Self::Docket(action) => RowId::Docket(action.id),
        }
    }

    pub fn sources(&self) -> &[SourceRef] {
        match self {
            Self::Law(law) => &law.sources,
            Self::Docket(action) => &action.sources,
        }
    }
}

/// Why a set of rows did not load. Nothing is loaded when any row fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowLoadError {
    /// A source's bytes are in no snapshot of the index.
    UnresolvedSource { row: RowId, digest: ContentHash },
    /// The row cites nothing, so nothing traces it to bytes.
    NoSource { row: RowId },
    /// Two rows share an id.
    Duplicate { row: RowId },
    /// A Canadian or Mexican HOS provision requires a factual basis.
    ForeignHosWithoutFact {
        row: RowId,
        jurisdiction: crate::Jurisdiction,
    },
}

impl fmt::Display for RowLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnresolvedSource { row, digest } => {
                write!(
                    f,
                    "{row:?} cites bytes {digest} that no Waybill snapshot holds"
                )
            }
            Self::NoSource { row } => write!(f, "{row:?} cites no source"),
            Self::Duplicate { row } => write!(f, "{row:?} appears twice"),
            Self::ForeignHosWithoutFact { row, jurisdiction } => {
                write!(f, "{row:?} requires a FACT HOS source for {jurisdiction:?}")
            }
        }
    }
}

impl std::error::Error for RowLoadError {}

/// The loaded rows. Every version is kept: a successor is a new row beside the one it follows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Register {
    laws: BTreeMap<LawVersionId, LawVersion>,
    actions: BTreeMap<DocketActionId, DocketAction>,
    snapshots: BTreeMap<RowId, Vec<SnapshotId>>,
}

/// Load `rows`, refusing any row that cites bytes no snapshot in `index` holds (§26.3, BD-0087.1).
pub fn load_rows(
    index: &SnapshotIndex,
    rows: impl IntoIterator<Item = Row>,
) -> Result<Register, RowLoadError> {
    let mut register = Register::default();
    for row in rows {
        let id = row.id();
        if register.snapshots.contains_key(&id) {
            return Err(RowLoadError::Duplicate { row: id });
        }
        if row.sources().is_empty() {
            return Err(RowLoadError::NoSource { row: id });
        }
        let mut held = Vec::new();
        for source in row.sources() {
            let holders = index.snapshots_of(&source.digest);
            if holders.is_empty() && !mutant_warns_instead(id, &source.digest) {
                return Err(RowLoadError::UnresolvedSource {
                    row: id,
                    digest: source.digest,
                });
            }
            held.extend_from_slice(holders);
        }
        held.sort_unstable();
        held.dedup();
        register.snapshots.insert(id, held);
        match row {
            Row::Law(law) => {
                mutant_edit_in_place(&mut register, &law);
                register.laws.insert(law.id, law);
            }
            Row::Docket(action) => {
                register.actions.insert(action.id, action);
            }
        }
    }
    Ok(register)
}

impl Register {
    pub fn law(&self, id: LawVersionId) -> Option<&LawVersion> {
        self.laws.get(&id)
    }

    pub fn action(&self, id: DocketActionId) -> Option<&DocketAction> {
        self.actions.get(&id)
    }

    /// Every law version, in id order.
    pub fn laws(&self) -> impl Iterator<Item = &LawVersion> {
        self.laws.values()
    }

    /// Every docket action, in id order.
    pub fn actions(&self) -> impl Iterator<Item = &DocketAction> {
        self.actions.values()
    }

    /// The docket actions about one version: the branches a scenario may open, never a change to it.
    pub fn actions_on(&self, law: LawVersionId) -> impl Iterator<Item = &DocketAction> {
        self.actions
            .values()
            .filter(move |action| action.targets.contains(&law))
    }

    /// The snapshots a loaded row was read from, in id order.
    pub fn snapshots(&self, row: RowId) -> &[SnapshotId] {
        self.snapshots.get(&row).map_or(&[], Vec::as_slice)
    }

    /// `operative` for a loaded version; `None` when the register has no such version. The register's
    /// docket actions play no part.
    pub fn operative(&self, id: LawVersionId, at: CivilDate) -> Option<bool> {
        let law = self.laws.get(&id)?;
        Some(operative(law, at) && !mutant_reads_docket(self, id))
    }
}

#[cfg(not(feature = "mut-loader-warns-not-refuses"))]
const fn mutant_warns_instead(_: RowId, _: &ContentHash) -> bool {
    false
}

#[cfg(feature = "mut-loader-warns-not-refuses")]
fn mutant_warns_instead(row: RowId, digest: &ContentHash) -> bool {
    eprintln!(
        "MUTANT_ACTIVATED: mut-loader-warns-not-refuses (warning: {row:?} cites {digest} in no snapshot)"
    );
    true
}

#[cfg(not(feature = "mut-stay-edits-in-place"))]
fn mutant_edit_in_place(_: &mut Register, _: &LawVersion) {}

#[cfg(feature = "mut-stay-edits-in-place")]
fn mutant_edit_in_place(register: &mut Register, law: &LawVersion) {
    let earlier: Vec<LawVersionId> = register
        .laws
        .values()
        .filter(|old| {
            (old.jurisdiction, &old.citation, &old.provision)
                == (law.jurisdiction, &law.citation, &law.provision)
        })
        .map(|old| old.id)
        .collect();
    for id in earlier {
        eprintln!(
            "MUTANT_ACTIVATED: mut-stay-edits-in-place ({id:?} replaced by {:?})",
            law.id
        );
        register.laws.remove(&id);
    }
}

#[cfg(not(feature = "mut-operative-reads-docket"))]
const fn mutant_reads_docket(_: &Register, _: LawVersionId) -> bool {
    false
}

#[cfg(feature = "mut-operative-reads-docket")]
fn mutant_reads_docket(register: &Register, id: LawVersionId) -> bool {
    use crate::row::DocketKind;
    let pending_repeal = register.actions_on(id).any(|action| {
        matches!(
            action.kind,
            DocketKind::ProposedRepeal | DocketKind::ProposedRule
        )
    });
    if pending_repeal {
        eprintln!("MUTANT_ACTIVATED: mut-operative-reads-docket ({id:?} read as not operative)");
    }
    pending_repeal
}
