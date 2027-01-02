//! Bind a reviewed rule table and register to an explicit Gauge cut (§26.3).
//! Evidence ids are content addresses. Their sort order never implies chronology.

use std::collections::{BTreeMap, BTreeSet};

use frr_claim::{EvidenceRead, TimeBound};
use frr_core::{
    Blake3,
    ids::EvidenceCutId,
    key::PartyId,
    refusal::{self, RcRow, RefusalCode},
    time::CivilDate,
};
use serde::{Deserialize, Serialize};

use crate::{
    Applicability, CabRegister, CarrierClass, ConditionRef, DocketActionId, LawVersion,
    LawVersionId, MovementRef, PredicateReceiptRef, PremiseRef, ProvisionRef, RegimeBasis,
    RegimePathId, RegionRef, SourceRef, operative,
    receipt::{cut_evidence, premise},
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplicabilityScope {
    pub action: Blake3,
    pub movement: Option<MovementRef>,
    pub parties: Vec<PartyId>,
    pub territory: Vec<RegionRef>,
    pub effective: CivilDate,
    pub carrier_class: Option<CarrierClass>,
}

impl ApplicabilityScope {
    pub(crate) fn normalized(&self) -> Self {
        let mut scope = self.clone();
        scope.parties.sort_unstable();
        scope.parties.dedup();
        scope.territory.sort_unstable();
        scope.territory.dedup();
        scope
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegimeVersion {
    pub instruments: Vec<LawVersionId>,
    pub actions: Vec<DocketActionId>,
    pub cut: EvidenceCutId,
    pub scope: ApplicabilityScope,
    pub basis: RegimeBasis,
}

/// A provision slot can have several dated alternatives. Every slot is
/// required. No priority is inferred from law id, input order, or docket date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstrumentRole {
    Authority,
    Approval,
    PriceBasis,
}

/// Restrictions on one alternative. Empty sets mean unrestricted in the
/// reviewed instrument. Empty sets on the requested action supply no evidence.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstrumentTerms {
    pub movement: Option<MovementRef>,
    pub parties: BTreeSet<PartyId>,
    pub territory: BTreeSet<RegionRef>,
    pub carrier_class: Option<CarrierClass>,
    pub conditions: BTreeSet<ConditionRef>,
    pub price_basis: Option<Blake3>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requirement {
    pub role: InstrumentRole,
    pub alternatives: BTreeMap<LawVersionId, InstrumentTerms>,
}

/// Canonical action -> required provisions -> alternatives. Tables are
/// supplied by the register owner, never by a caller resolving a scope.
pub type ActionRules = BTreeMap<Blake3, BTreeMap<ProvisionRef, Requirement>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisterRevision(pub Blake3);

/// Binds every recorded event and whether that exact event has been reviewed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocketCursor(pub Blake3);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegRefusal {
    pub row: Option<LawVersionId>,
    pub missing: Vec<PremiseRef>,
}

impl RegRefusal {
    pub(crate) fn new(row: Option<LawVersionId>, reason: &str) -> Self {
        Self {
            row,
            missing: vec![premise(reason)],
        }
    }

    pub fn refusal(&self) -> &'static RcRow {
        RefusalCode::from_registered(258)
            .and_then(refusal::row)
            .expect("BDX-0010 registers G-REG-1")
    }
}

/// Historical replay discloses gaps as of the principal's archive. There is
/// no freshness comparison to the machine's present day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoricalUse {
    pub applicability: Applicability,
    pub unresolved_actions: Vec<DocketActionId>,
}

#[derive(Debug)]
pub struct RuleBook {
    current: EvidenceCutId,
    editions: BTreeMap<EvidenceCutId, Edition>,
    pub(crate) drafts: BTreeMap<Blake3, crate::preflight::FrozenDraft>,
}

#[derive(Debug)]
pub(crate) struct Edition {
    pub register: CabRegister,
    pub rules: ActionRules,
    pub revision: RegisterRevision,
    pub cursor: DocketCursor,
    pub unwitnessed: BTreeSet<LawVersionId>,
    pub(crate) eligible: BTreeSet<Blake3>,
}

fn supported(eligible: &BTreeSet<Blake3>, sources: &[SourceRef], verified: CivilDate) -> bool {
    sources
        .iter()
        .all(|s| eligible.contains(&s.digest) && s.retrieved <= verified)
}

impl Edition {
    fn bind(
        register: CabRegister,
        rules: ActionRules,
        evidence: &dyn EvidenceRead,
    ) -> Result<Self, RegRefusal> {
        let cut = cut_evidence(register.cut(), evidence);
        let (Some((anchor, time)), Some(eligible)) = (cut.anchor_time, cut.available) else {
            return Err(RegRefusal::new(None, "cut"));
        };
        if time.get().div_euclid(86_400_000) < register.as_of().days_since_unix_epoch() {
            return Err(RegRefusal::new(None, "register date"));
        }
        // Freeze the witness result now. Later delivery or correction cannot
        // alter a replay, even if it uses the very same source blob.
        let mut unwitnessed = BTreeSet::new();
        for law in register.rows().laws() {
            if law.verified_on > register.as_of()
                || !supported(&eligible, &law.sources, law.verified_on)
            {
                return Err(RegRefusal::new(Some(law.id), "law source at cut"));
            }
            for bound in [law.valid.start(), law.valid.end()] {
                if let TimeBound::Unbounded { witness } = bound
                    && evidence.unbounded_witness_anchor(witness) != Some(anchor)
                {
                    unwitnessed.insert(law.id);
                }
            }
        }
        for action in register.rows().actions() {
            if action.date > action.verified_on
                || action.verified_on > register.as_of()
                || !supported(&eligible, &action.sources, action.verified_on)
            {
                return Err(RegRefusal::new(
                    action.targets.first().copied(),
                    "docket source at cut",
                ));
            }
        }
        let cursor = register.docket_cursor();
        let revision = crate::encode::revision(&register, &rules, cursor, &unwitnessed);
        Ok(Self {
            register,
            rules,
            revision,
            cursor,
            unwitnessed,
            eligible,
        })
    }
}

impl RuleBook {
    pub fn new(
        register: CabRegister,
        rules: ActionRules,
        evidence: &dyn EvidenceRead,
    ) -> Result<Self, RegRefusal> {
        let current = register.cut();
        let edition = Edition::bind(register, rules, evidence)?;
        Ok(Self {
            current,
            editions: BTreeMap::from([(current, edition)]),
            drafts: BTreeMap::new(),
        })
    }

    /// Install an authorized successor without replacing any previous cut.
    /// Verification may be refreshed. A changed provision needs a new id.
    pub fn advance(
        &mut self,
        register: CabRegister,
        rules: ActionRules,
        evidence: &dyn EvidenceRead,
    ) -> Result<(), RegRefusal> {
        let cut = register.cut();
        if self.editions.contains_key(&cut) || register.as_of() < self.current().register.as_of() {
            return Err(RegRefusal::new(None, "successor cut"));
        }
        for law in register.rows().laws() {
            for prior in self
                .editions
                .values()
                .filter_map(|e| e.register.rows().law(law.id))
            {
                if !law.same_provision(prior) || law.verified_on < prior.verified_on {
                    return Err(RegRefusal::new(Some(law.id), "successor law version"));
                }
            }
        }
        let next = Edition::bind(register, rules, evidence)?;
        self.editions.insert(cut, next);
        self.current = cut;
        Ok(())
    }

    pub(crate) fn current(&self) -> &Edition {
        &self.editions[&self.current]
    }

    pub fn current_cut(&self) -> EvidenceCutId {
        self.current
    }

    pub fn revision(&self) -> RegisterRevision {
        self.current().revision
    }

    pub fn docket_cursor(&self) -> DocketCursor {
        self.current().cursor
    }

    pub fn resolve(
        &self,
        scope: &ApplicabilityScope,
        at: CivilDate,
        cut: EvidenceCutId,
    ) -> (RegimeVersion, Applicability) {
        self.resolve_basis(scope, at, cut, RegimeBasis::Recorded)
    }

    pub fn resolve_hypothetical(
        &self,
        scope: &ApplicabilityScope,
        at: CivilDate,
        cut: EvidenceCutId,
        branch: RegimePathId,
    ) -> (RegimeVersion, Applicability) {
        self.resolve_basis(scope, at, cut, RegimeBasis::Hypothetical { branch })
    }

    fn resolve_basis(
        &self,
        scope: &ApplicabilityScope,
        at: CivilDate,
        cut: EvidenceCutId,
        basis: RegimeBasis,
    ) -> (RegimeVersion, Applicability) {
        let Some(edition) = self.editions.get(&cut) else {
            let version = RegimeVersion {
                instruments: vec![],
                actions: vec![],
                cut,
                scope: scope.normalized(),
                basis,
            };
            return (
                version,
                Applicability::Unresolved {
                    missing: vec![premise("cut")],
                },
            );
        };
        let result = edition.assess(scope, at, basis);
        (result.version, result.applicability)
    }

    pub fn check_current_use(
        &self,
        version: &RegimeVersion,
        today: CivilDate,
        docket_cursor: &DocketCursor,
    ) -> Result<(), RegRefusal> {
        let current = self.current();
        if version.cut != self.current || today < current.register.as_of() {
            return Err(RegRefusal::new(None, "current cut"));
        }
        if *docket_cursor != current.cursor {
            return Err(RegRefusal::new(None, "docket cursor"));
        }
        let expected = current.assess(
            &version.scope,
            version.scope.effective,
            version.basis.clone(),
        );
        if expected.version != *version
            || !matches!(expected.applicability, Applicability::Applies { .. })
        {
            return Err(RegRefusal::new(
                version.instruments.first().copied(),
                "operative bundle",
            ));
        }
        for &id in &version.instruments {
            current
                .register
                .check_law(id, version.scope.effective, &version.basis, today)?;
        }
        Ok(())
    }

    pub fn historical(
        &self,
        version: &RegimeVersion,
        archived_cut: EvidenceCutId,
    ) -> Result<HistoricalUse, RegRefusal> {
        let edition = self
            .editions
            .get(&archived_cut)
            .filter(|_| version.cut == archived_cut)
            .ok_or_else(|| RegRefusal::new(None, "archived cut"))?;
        let result = edition.assess(
            &version.scope,
            version.scope.effective,
            version.basis.clone(),
        );
        if result.version != *version {
            return Err(RegRefusal::new(None, "archived bundle"));
        }
        let unresolved_actions = version
            .instruments
            .iter()
            .flat_map(|&id| {
                edition
                    .register
                    .pending_actions(id, edition.register.as_of())
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        Ok(HistoricalUse {
            applicability: result.applicability,
            unresolved_actions,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Selection {
    pub role: InstrumentRole,
    pub law: LawVersionId,
    pub terms: InstrumentTerms,
}

pub(crate) struct Assessment {
    pub version: RegimeVersion,
    pub applicability: Applicability,
    pub selected: BTreeMap<ProvisionRef, Selection>,
    /// A conclusively stayed, expired or otherwise inactive slot is distinct
    /// from one whose authority cannot yet be established.
    pub inactive: BTreeSet<LawVersionId>,
    pub missing: BTreeSet<PremiseRef>,
    pub outside: bool,
}

enum Match {
    Covers,
    Outside,
    Missing(&'static str),
}

impl InstrumentTerms {
    fn coverage(&self, scope: &ApplicabilityScope, role: InstrumentRole) -> Match {
        let exclusion = |name| {
            if role == InstrumentRole::Approval {
                Match::Missing(name)
            } else {
                Match::Outside
            }
        };
        if !self.parties.is_empty()
            && !scope.parties.is_empty()
            && scope.parties.iter().all(|p| !self.parties.contains(p))
        {
            return exclusion("parties");
        }
        if !self.territory.is_empty()
            && !scope.territory.is_empty()
            && scope.territory.iter().all(|r| !self.territory.contains(r))
        {
            return exclusion("territory");
        }
        if let (Some(required), Some(requested)) = (self.carrier_class, scope.carrier_class)
            && required != requested
        {
            return exclusion("carrier class");
        }
        if self.movement.is_some() && self.movement != scope.movement {
            return Match::Missing("movement");
        }
        if !self.parties.is_empty()
            && (scope.parties.is_empty() || scope.parties.iter().any(|p| !self.parties.contains(p)))
        {
            return Match::Missing("parties");
        }
        if !self.territory.is_empty()
            && (scope.territory.is_empty()
                || scope.territory.iter().any(|r| !self.territory.contains(r)))
        {
            return Match::Missing("territory");
        }
        if self.carrier_class.is_some() && scope.carrier_class.is_none() {
            return Match::Missing("carrier class");
        }
        Match::Covers
    }
}

// An uncertain interval can overlap another alternative. Only a definite
// exclusion permits ignoring it when deciding whether that alternative wins.
fn possible_window(law: &LawVersion, at: CivilDate) -> bool {
    let Ok(t) = at.start_of_day() else {
        return true;
    };
    let before = match law.valid.start() {
        TimeBound::Exact(lo)
        | TimeBound::NotBefore(lo)
        | TimeBound::Between { not_before: lo, .. } => t < lo,
        _ => false,
    };
    let after = match law.valid.end() {
        TimeBound::Exact(hi)
        | TimeBound::NotAfter(hi)
        | TimeBound::Between { not_after: hi, .. } => t >= hi,
        _ => false,
    };
    !before && !after
}

impl Edition {
    fn choose(
        &self,
        slot: &ProvisionRef,
        requirement: &Requirement,
        path: Option<&BTreeSet<LawVersionId>>,
        result: &mut Assessment,
    ) {
        let scope = &result.version.scope;
        let mut choices = Vec::new();
        let mut inactive = BTreeSet::new();
        let mut excluded = false;
        let mut gaps = BTreeSet::new();
        for (&id, terms) in &requirement.alternatives {
            if path.is_some_and(|ids| !ids.contains(&id)) {
                continue;
            }
            let Some(law) = self.register.rows().law(id) else {
                gaps.insert(premise("dispositive instrument"));
                continue;
            };
            if requirement.role == InstrumentRole::Approval
                && terms.movement.is_none()
                && terms.parties.is_empty()
                && terms.territory.is_empty()
                && terms.carrier_class.is_none()
            {
                gaps.insert(premise("approval scope"));
                continue;
            }
            match terms.coverage(scope, requirement.role) {
                Match::Outside => {
                    excluded = true;
                    continue;
                }
                Match::Missing(name) => {
                    gaps.insert(premise(name));
                    continue;
                }
                Match::Covers => {}
            }
            if self.unwitnessed.contains(&id) {
                gaps.insert(premise("valid window witness"));
                continue;
            }
            if result.version.basis == RegimeBasis::Recorded && !operative(law, scope.effective) {
                if !crate::row::within(&law.valid, scope.effective)
                    && possible_window(law, scope.effective)
                {
                    gaps.insert(premise("valid window"));
                } else {
                    inactive.insert(id);
                }
                continue;
            }
            if terms
                .conditions
                .iter()
                .any(|c| !self.eligible.contains(&c.0))
            {
                gaps.insert(premise("conditions"));
            }
            if (requirement.role == InstrumentRole::PriceBasis && terms.price_basis.is_none())
                || terms
                    .price_basis
                    .is_some_and(|h| !self.eligible.contains(&h))
            {
                gaps.insert(premise("price basis"));
            }
            choices.push((law, terms));
        }
        let unresolved = !gaps.is_empty();
        result.missing.extend(gaps);
        match choices.as_slice() {
            [] if !inactive.is_empty() => result.inactive.extend(inactive),
            [] if excluded => result.outside = true,
            [] if !unresolved => {
                result.missing.insert(premise("dispositive instrument"));
            }
            [] => {}
            [(law, terms)] => {
                if cfg!(feature = "mut-bare-inforce-check")
                    && !matches!(law.status, crate::LawStatus::InForce)
                {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-bare-inforce-check (rejecting operative non-InForce row)"
                    );
                    result.missing.insert(premise("dispositive instrument"));
                    return;
                }
                result.selected.insert(
                    slot.clone(),
                    Selection {
                        role: requirement.role,
                        law: law.id,
                        terms: (*terms).clone(),
                    },
                );
            }
            _ => {
                result.missing.insert(premise("conflict"));
            }
        }
    }

    pub(crate) fn assess(
        &self,
        scope: &ApplicabilityScope,
        at: CivilDate,
        basis: RegimeBasis,
    ) -> Assessment {
        let mut result = Assessment {
            version: RegimeVersion {
                instruments: vec![],
                actions: vec![],
                cut: self.register.cut(),
                scope: scope.normalized(),
                basis,
            },
            applicability: Applicability::OutsideScope,
            selected: BTreeMap::new(),
            inactive: BTreeSet::new(),
            missing: BTreeSet::new(),
            outside: false,
        };
        // There is no single date at which to select a bundle. In particular,
        // selecting on scope.effective here would let an unresolved citation
        // pass a subsequent current-use check against that date alone.
        if at != scope.effective || at.start_of_day().is_err() {
            let date = premise("effective date");
            result.missing.insert(date.clone());
            result.applicability = Applicability::Unresolved {
                missing: vec![date],
            };
            return result;
        }
        let path = if matches!(result.version.basis, RegimeBasis::Hypothetical { .. }) {
            let paths: BTreeSet<BTreeSet<_>> = self
                .register
                .scenarios()
                .filter(|(card, branch)| {
                    card.effective == at && branch.basis == result.version.basis
                })
                .map(|(_, branch)| branch.instruments.iter().copied().collect())
                .collect();
            if paths.len() != 1 {
                result.missing.insert(premise("hypothetical branch"));
            }
            Some(paths.into_iter().next().unwrap_or_default())
        } else {
            None
        };
        if let Some(required) = self.rules.get(&scope.action).filter(|r| !r.is_empty()) {
            for (slot, requirement) in required {
                self.choose(slot, requirement, path.as_ref(), &mut result);
            }
        } else {
            result.missing.insert(premise("dispositive instrument"));
        }
        let ids: BTreeSet<_> = result.selected.values().map(|s| s.law).collect();
        let version = &mut result.version;
        version.instruments = ids.iter().copied().collect();
        version.actions = self
            .register
            .rows()
            .actions()
            .filter(|a| a.targets.iter().any(|id| ids.contains(id)))
            .map(|a| a.id)
            .collect();
        if path.is_some_and(|named| named != ids) {
            result.missing.insert(premise("hypothetical branch"));
        }
        let mut required = result.missing.clone();
        if !result.inactive.is_empty() {
            required.insert(premise("dispositive instrument"));
        }
        result.applicability = if !required.is_empty() {
            Applicability::Unresolved {
                missing: required.into_iter().collect(),
            }
        } else if result.outside {
            Applicability::OutsideScope
        } else {
            Applicability::Applies {
                proof: self.proof(version),
            }
        };
        result
    }

    fn proof(&self, version: &RegimeVersion) -> PredicateReceiptRef {
        let mut bytes = b"frr.regime.predicate.v1\0".to_vec();
        bytes.extend_from_slice(self.revision.0.as_bytes());
        bytes.extend_from_slice(&version.canonical_bytes());
        PredicateReceiptRef(Blake3::hash(&bytes))
    }
}
