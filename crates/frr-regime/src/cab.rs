//! Read-only Cab access to a dated, local register (§26.10). The caller
//! supplies content-addressed blob reads. No path or raw text comes back in
//! the result. Reading this archive never grants operational authority.
use std::collections::{BTreeMap, BTreeSet};

use frr_core::{Blake3, ids::EvidenceCutId, key::SnapshotId, time::CivilDate};
use frr_src::custody::{AcquisitionDisposition, AcquisitionManifest, Snapshot};
use serde::{Deserialize, Serialize};

use crate::{
    DocketAction, DocketActionId, DocketKind, DocketRef, DocketStatus, Jurisdiction, LawStatus,
    LawVersion, LawVersionId, PremiseRef, ProvisionRef, RegimePathId, Register, Row, RowId,
    SnapshotIndex, SourceRef, load_rows, operative,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum RegimeBasis {
    Recorded,
    Hypothetical { branch: RegimePathId },
}

/// Where elicited weights are supplied, preserve the exact ratio and its
/// premise. An absent weight is neither zero nor an equiprobable default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum BranchWeight {
    Estimated {
        numerator: u32,
        denominator: u32,
        premise: PremiseRef,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardBranch {
    pub basis: RegimeBasis,
    pub instruments: Vec<LawVersionId>,
    pub weight: Option<BranchWeight>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CardUse {
    Current,
    Historical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegimeCard {
    pub card: String,
    pub usage: CardUse,
    pub effective: CivilDate,
    /// A historical card must be read against its own archived register.
    pub cut: EvidenceCutId,
    pub branches: Vec<CardBranch>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinnedManifest {
    pub id: SnapshotId,
    pub manifest: AcquisitionManifest,
}

/// The information cut is the archive's, never inferred from today's clock.
/// The archive contains the latest verification of each row plus any earlier
/// readings of that same version. An amendment is a separate law version.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegisterArchive {
    pub synthetic: bool,
    pub as_of: CivilDate,
    pub cut: EvidenceCutId,
    pub snapshots: Vec<PinnedManifest>,
    pub laws: Vec<LawVersion>,
    pub actions: Vec<DocketAction>,
    #[serde(default)]
    pub previous_verifications: Vec<LawVersion>,
    /// Canonical action digests whose effects have been reviewed at this cut.
    /// A newly recorded or corrected action cannot inherit an older review.
    #[serde(default)]
    pub reviewed_actions: Vec<Blake3>,
    #[serde(default)]
    pub cards: Vec<RegimeCard>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterReadError {
    InvalidArchive,
    UnknownRow,
    UnknownCard,
    UnreadableSnapshot,
    BasisNotCurrent,
}

#[derive(Debug, Clone, Serialize)]
pub struct Verification {
    pub verified_on: CivilDate,
    pub row_digest: Blake3,
    pub snapshots: Vec<SnapshotId>,
}

#[derive(Debug, Serialize)]
pub struct DocketView<'a> {
    pub id: DocketActionId,
    pub docket: &'a DocketRef,
    pub date: CivilDate,
    pub kind: DocketKind,
    pub status: &'a DocketStatus,
    pub reviewed: bool,
    pub verification: Verification,
}

#[derive(Debug, Serialize)]
pub struct LawView<'a> {
    pub id: LawVersionId,
    pub jurisdiction: Jurisdiction,
    pub provision: &'a ProvisionRef,
    pub status: &'a LawStatus,
    pub valid: frr_claim::ValidWindow,
    pub actions: Vec<DocketView<'a>>,
    /// Ordered by date and then by action id, including the exact record
    /// digest, so a late correction of an older action changes the cursor.
    pub docket_cursor: Vec<Blake3>,
    pub verification_history: Vec<Verification>,
}

#[derive(Debug, Serialize)]
pub struct BranchView<'a> {
    pub card: &'a str,
    pub usage: CardUse,
    pub effective: CivilDate,
    pub branches: &'a [CardBranch],
    pub unresolved_actions: Vec<DocketActionId>,
}

#[derive(Debug)]
pub struct CabRegister {
    synthetic: bool,
    as_of: CivilDate,
    cut: EvidenceCutId,
    rows: Register,
    previous: BTreeMap<(LawVersionId, CivilDate), (LawVersion, Verification)>,
    reviewed: BTreeSet<Blake3>,
    cards: BTreeMap<String, RegimeCard>,
}

impl RegisterArchive {
    pub fn open(self) -> Result<CabRegister, RegisterReadError> {
        use RegisterReadError::InvalidArchive;
        let mut snapshots = BTreeMap::new();
        for pinned in self.snapshots {
            let manifest = pinned.manifest;
            if manifest.source != manifest.schema.source
                || !matches!(
                    manifest.acquisition,
                    AcquisitionDisposition::Complete { .. }
                        | AcquisitionDisposition::CompleteUnpinned
                )
            {
                return Err(InvalidArchive);
            }
            let snapshot = Snapshot::seal(manifest);
            if snapshot.id() != pinned.id || snapshots.insert(pinned.id, snapshot).is_some() {
                return Err(InvalidArchive);
            }
        }
        let index = SnapshotIndex::from_snapshots(snapshots.values());
        let rows = load_rows(
            &index,
            self.laws
                .into_iter()
                .map(Row::Law)
                .chain(self.actions.into_iter().map(Row::Docket)),
        )
        .map_err(|_| InvalidArchive)?;
        let mut previous = BTreeMap::new();
        for row in self.previous_verifications {
            let current = rows.law(row.id).ok_or(InvalidArchive)?;
            let mut same = current.clone();
            same.verified_on = row.verified_on;
            same.sources.clone_from(&row.sources);
            if row != same || row.verified_on >= current.verified_on {
                return Err(InvalidArchive);
            }
            let prior = load_rows(&index, [Row::Law(row.clone())]).map_err(|_| InvalidArchive)?;
            let verification = verification(&prior, &row);
            if previous
                .insert((row.id, row.verified_on), (row, verification))
                .is_some()
            {
                return Err(InvalidArchive);
            }
        }
        let reviewed: BTreeSet<_> = self.reviewed_actions.into_iter().collect();
        let mut known = BTreeSet::new();
        for action in rows.actions() {
            if action.targets.is_empty() || action.targets.iter().any(|&id| rows.law(id).is_none())
            {
                return Err(InvalidArchive);
            }
            known.insert(action.digest());
        }
        if !reviewed.is_subset(&known) {
            return Err(InvalidArchive);
        }
        let mut cards = BTreeMap::new();
        for card in self.cards {
            if card.card.is_empty() || card.card.trim() != card.card
                || card.branches.is_empty()
                || card.branches.iter().any(|branch| {
                    branch.instruments.is_empty()
                    || branch.instruments.iter().any(|&id| rows.law(id).is_none())
                    || matches!(&branch.weight,Some(BranchWeight::Estimated{numerator,denominator,..})
                        if *denominator == 0 || numerator > denominator)
                })
                || cards.insert(card.card.clone(), card).is_some()
            {
                return Err(InvalidArchive);
            }
        }
        Ok(CabRegister {
            synthetic: self.synthetic,
            as_of: self.as_of,
            cut: self.cut,
            rows,
            previous,
            reviewed,
            cards,
        })
    }
}

fn verification(rows: &Register, law: &LawVersion) -> Verification {
    Verification {
        verified_on: law.verified_on,
        row_digest: law.digest(),
        snapshots: rows.snapshots(RowId::Law(law.id)).to_vec(),
    }
}

fn verify_sources(
    sources: &[SourceRef],
    seen: &mut BTreeSet<Blake3>,
    read: &mut impl FnMut(Blake3) -> Option<Vec<u8>>,
) -> Result<(), RegisterReadError> {
    for source in sources {
        if seen.insert(source.digest)
            && !read(source.digest).is_some_and(|b| Blake3::hash(&b) == source.digest)
        {
            return Err(RegisterReadError::UnreadableSnapshot);
        }
    }
    Ok(())
}

fn fresh(day: CivilDate, today: CivilDate) -> bool {
    (0..=90).contains(&(today.days_since_unix_epoch() - day.days_since_unix_epoch()))
}

impl CabRegister {
    pub fn synthetic(&self) -> bool {
        self.synthetic
    }

    pub fn as_of(&self) -> CivilDate {
        self.as_of
    }

    pub fn cut(&self) -> EvidenceCutId {
        self.cut
    }

    pub fn rows(&self) -> &Register {
        &self.rows
    }

    pub fn show(
        &self,
        id: LawVersionId,
        mut read: impl FnMut(Blake3) -> Option<Vec<u8>>,
    ) -> Result<LawView<'_>, RegisterReadError> {
        let law = self.rows.law(id).ok_or(RegisterReadError::UnknownRow)?;
        let mut seen = BTreeSet::new();
        verify_sources(&law.sources, &mut seen, &mut read)?;
        let mut history = vec![];
        for (prior, verified) in self.previous.values().filter(|(row, _)| row.id == id) {
            verify_sources(&prior.sources, &mut seen, &mut read)?;
            history.push(verified.clone());
        }
        history.push(verification(&self.rows, law));
        let mut actions = vec![];
        for action in self.rows.actions_on(id) {
            verify_sources(&action.sources, &mut seen, &mut read)?;
            let digest = action.digest();
            actions.push(DocketView {
                id: action.id,
                docket: &action.docket,
                date: action.date,
                kind: action.kind,
                status: &action.status,
                reviewed: self.reviewed.contains(&digest),
                verification: Verification {
                    verified_on: action.verified_on,
                    row_digest: digest,
                    snapshots: self.rows.snapshots(RowId::Docket(action.id)).to_vec(),
                },
            });
        }
        actions.sort_by_key(|a| (a.date, a.id));
        let docket_cursor = actions.iter().map(|a| a.verification.row_digest).collect();
        Ok(LawView {
            id,
            jurisdiction: law.jurisdiction,
            provision: &law.provision,
            status: &law.status,
            valid: law.valid,
            actions,
            docket_cursor,
            verification_history: history,
        })
    }

    /// A hypothetical path exempts only the check of operation at the
    /// performance date. It cannot supply a missing source, review or cut.
    pub fn branch(
        &self,
        card: &str,
        mut read: impl FnMut(Blake3) -> Option<Vec<u8>>,
    ) -> Result<BranchView<'_>, RegisterReadError> {
        use RegisterReadError::BasisNotCurrent;
        let card = self.cards.get(card).ok_or(RegisterReadError::UnknownCard)?;
        if card.cut != self.cut {
            return Err(BasisNotCurrent);
        }
        let mut seen = BTreeSet::new();
        let mut unresolved = BTreeSet::new();
        for branch in &card.branches {
            for &id in &branch.instruments {
                let law = self.rows.law(id).ok_or(RegisterReadError::InvalidArchive)?;
                verify_sources(&law.sources, &mut seen, &mut read)?;
                if card.usage == CardUse::Current
                    && (!fresh(law.verified_on, self.as_of)
                        || (branch.basis == RegimeBasis::Recorded
                            && !operative(law, card.effective)))
                {
                    return Err(BasisNotCurrent);
                }
                for action in self.rows.actions_on(id) {
                    verify_sources(&action.sources, &mut seen, &mut read)?;
                    if !self.reviewed.contains(&action.digest())
                        || law.verified_on < action.date
                        || !fresh(action.verified_on, self.as_of)
                    {
                        unresolved.insert(action.id);
                    }
                }
            }
        }
        if card.usage == CardUse::Current && !unresolved.is_empty() {
            return Err(BasisNotCurrent);
        }
        Ok(BranchView {
            card: &card.card,
            usage: card.usage,
            effective: card.effective,
            branches: &card.branches,
            unresolved_actions: unresolved.into_iter().collect(),
        })
    }
}
