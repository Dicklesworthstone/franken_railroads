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
    #[serde(with = "frr_src::custody::archive")]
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub us_rule: Option<crate::us::Provenance>,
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
    pub(crate) snapshots: BTreeMap<SnapshotId, Snapshot>,
    pub(crate) index: SnapshotIndex,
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
            if !row.same_provision(current) || row.verified_on >= current.verified_on {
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
            snapshots,
            index,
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

pub(crate) fn fresh(day: CivilDate, today: CivilDate) -> bool {
    (0..=90).contains(&(today.days_since_unix_epoch() - day.days_since_unix_epoch()))
}

impl LawVersion {
    pub(crate) fn same_provision(&self, prior: &Self) -> bool {
        let mut refreshed = prior.clone();
        refreshed.verified_on = self.verified_on;
        refreshed.sources.clone_from(&self.sources);
        *self == refreshed
    }
}

impl CabRegister {
    pub(crate) fn reviewed(&self, action: &DocketAction) -> bool {
        self.reviewed.contains(&action.digest())
    }

    pub(crate) fn scenarios(&self) -> impl Iterator<Item = (&RegimeCard, &CardBranch)> {
        self.cards
            .values()
            .filter(|card| card.cut == self.cut)
            .flat_map(|card| {
                card.branches
                    .iter()
                    .filter(|b| matches!(b.basis, RegimeBasis::Hypothetical { .. }))
                    .map(move |branch| (card, branch))
            })
    }

    pub(crate) fn pending_actions(
        &self,
        id: LawVersionId,
        today: CivilDate,
    ) -> impl Iterator<Item = DocketActionId> + '_ {
        self.rows
            .actions_on(id)
            .filter(move |action| {
                !self.reviewed(action)
                    || self
                        .rows
                        .law(id)
                        .is_none_or(|law| law.verified_on < action.date)
                    || action.verified_on < action.date
                    || !fresh(action.verified_on, today)
            })
            .map(|a| a.id)
    }

    pub(crate) fn check_review(
        &self,
        id: LawVersionId,
        today: CivilDate,
    ) -> Result<&LawVersion, crate::RegRefusal> {
        let refuse = |why| crate::RegRefusal::new(Some(id), why);
        let law = self
            .rows
            .law(id)
            .ok_or_else(|| refuse("dispositive instrument"))?;
        if !fresh(law.verified_on, today) || law.verified_on > self.as_of {
            return Err(refuse("verified_on"));
        }
        if self.pending_actions(id, today).next().is_some() {
            return Err(refuse("docket review"));
        }
        Ok(law)
    }

    pub(crate) fn check_law(
        &self,
        id: LawVersionId,
        at: CivilDate,
        basis: &RegimeBasis,
        today: CivilDate,
    ) -> Result<(), crate::RegRefusal> {
        let law = self.check_review(id, today)?;
        if *basis == RegimeBasis::Recorded && !operative(law, at) {
            return Err(crate::RegRefusal::new(Some(id), "operative law"));
        }
        Ok(())
    }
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
                reviewed: self.reviewed(action),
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
            us_rule: crate::us::provenance(law, self.rows.snapshots(RowId::Law(id))),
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
                for action in self.rows.actions_on(id) {
                    verify_sources(&action.sources, &mut seen, &mut read)?;
                }
                match card.usage {
                    CardUse::Current => self
                        .check_law(id, card.effective, &branch.basis, self.as_of)
                        .map_err(|_| BasisNotCurrent)?,
                    CardUse::Historical => unresolved.extend(self.pending_actions(id, self.as_of)),
                }
            }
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
