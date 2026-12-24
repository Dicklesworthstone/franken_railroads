//! Immutable forecast admission, post-commit clock attachment and registered
//! close against the acquisition cut. No host clock or store I/O.
mod clock;
mod close;
mod issuance;
mod slot;
pub use clock::*;
pub use close::*;
pub use slot::*;

use crate::{
    CanonicalQuantity, Claim, ClaimRefusal, EvidenceRead,
    encode::{put_claim_id, put_cut_id, put_hash, put_option, put_utc_millis},
    scope::{
        ArtifactOrPrincipalRef, EstimandRef, ForecastFamilyRef, HorizonRef, MonitorPlanRef,
        ReadSetRef, ResolutionContractRef, RolePlanRef, ScorePlanRef, SeriesSegmentRef, Support,
    },
    score::{IssuedForm, ScoreRule},
};
use frr_core::{
    digest::ContentHash,
    ids::{ClaimId, EvidenceCutId},
    time::{UtcMillis, witness::ClockWitness},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub struct ForecastSlotRef(ContentHash);

/// The outcome's vintage and role do not exist at issuance.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForecastTarget {
    pub estimand: EstimandRef,
    pub support: Support,
    pub series_segment: SeriesSegmentRef,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForecastTerms {
    pub target: ForecastTarget,
    pub horizon: HorizonRef,
    pub author: ArtifactOrPrincipalRef,
    pub family: ForecastFamilyRef,
    pub baseline: Option<ForecastSlotRef>,
    pub resolution: ResolutionContractRef,
    pub score: ScorePlanRef,
    pub monitoring: MonitorPlanRef,
}

impl ForecastTerms {
    fn encode(self, out: &mut Vec<u8>) {
        self.target.estimand.encode_canonical(out);
        self.target.support.encode_canonical(out);
        self.target.series_segment.encode_canonical(out);
        self.horizon.encode_canonical(out);
        self.author.encode_canonical(out);
        self.family.encode_canonical(out);
        put_option(out, self.baseline.as_ref(), |o, s| put_hash(o, s.0));
        self.resolution.encode_canonical(out);
        self.score.encode_canonical(out);
        self.monitoring.encode_canonical(out);
    }
}

/// Trusted, frozen enrollment. The calendar resolver supplies the start
/// instant for target.support.target_period() before admission opens.
#[derive(Clone, Copy, Debug)]
pub struct RosterItem {
    pub campaign: ContentHash,
    pub arm: ContentHash,
    pub track: ContentHash,
    pub origin: UtcMillis,
    pub period_start: UtcMillis,
    pub terms: ForecastTerms,
    pub role_plan: RolePlanRef,
}

impl RosterItem {
    pub fn slot(self) -> ForecastSlotRef {
        let mut out = b"frr.forecast.slot/1".to_vec();
        for hash in [self.campaign, self.arm, self.track] {
            put_hash(&mut out, hash);
        }
        put_utc_millis(&mut out, self.origin);
        put_utc_millis(&mut out, self.period_start);
        self.terms.encode(&mut out);
        self.role_plan.encode_canonical(&mut out);
        ForecastSlotRef(ContentHash::hash(&out))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForecastRequest {
    pub slot: ForecastSlotRef,
    pub terms: ForecastTerms,
    pub claim: ClaimId,
    pub artifact: ContentHash,
    /// The transitive information-bearing read set at the issued cut.
    pub dependencies: ReadSetRef,
    pub role_plan: RolePlanRef,
    pub input_cutoff: EvidenceCutId,
}

fn refuse(code: u16, name: &'static str, why: &str) -> ClaimRefusal {
    ClaimRefusal::registered_by_code(code, name, why, "frr-claim::forecast::admit")
}

fn bad_cut() -> ClaimRefusal {
    refuse(
        250,
        "Information cut ineligible",
        "forecast dependencies, role or cutoff are ineligible",
    )
}

fn integrity() -> ClaimRefusal {
    refuse(
        525,
        "Digest failure",
        "forecast prediction, claim or fitted artifact is missing or mismatched",
    )
}

impl ForecastRequest {
    /// Decode an untrusted wire object. Presence of a stamp, including a
    /// null stamp, is a distinct refusal. Other unknown fields fail closed.
    pub fn decode<'de>(input: impl serde::Deserializer<'de>) -> Result<Self, ClaimRefusal> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Wire {
            Clean(ForecastRequest),
            Stamped {
                #[serde(rename = "committed_at", alias = "stamp", alias = "record_stamp")]
                _stamp: serde::de::IgnoredAny,
                #[serde(flatten)]
                request: ForecastRequest,
            },
        }
        match Wire::deserialize(input).map_err(|e| ClaimRefusal::pending_cv6(e.to_string()))? {
            Wire::Clean(r) => Ok(r),
            Wire::Stamped { request, .. } if cfg!(feature = "mut-epi13-caller-stamp") => {
                eprintln!("MUTANT_ACTIVATED: mut-epi13-caller-stamp (accept stamped request)");
                Ok(request)
            }
            Wire::Stamped { .. } => Err(refuse(
                542,
                "Caller-supplied stamp",
                "only the ledger may stamp a forecast",
            )),
        }
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = b"frr.forecast.request/1".to_vec();
        put_hash(&mut out, self.slot.0);
        self.terms.encode(&mut out);
        put_claim_id(&mut out, self.claim);
        put_hash(&mut out, self.artifact);
        self.dependencies.encode_canonical(&mut out);
        self.role_plan.encode_canonical(&mut out);
        put_cut_id(&mut out, self.input_cutoff);
        out
    }
}

/// Read from the pinned evidence snapshot, never from caller timestamps.
/// Inline values live in the claim. A referenced law must already be
/// resolved, and the rule must hash to the plan frozen in the roster.
pub struct ForecastInputs<'a, Q> {
    pub claim: &'a Claim<Q>,
    pub artifact: &'a [u8],
    pub law: Option<&'a IssuedForm<Q>>,
    pub rule: &'a ScoreRule,
    pub evidence: &'a dyn EvidenceRead,
}

impl<Q: CanonicalQuantity> ForecastInputs<'_, Q> {
    fn resolve(&self, r: &ForecastRequest, item: &RosterItem) -> Result<Vec<u8>, ClaimRefusal> {
        let c = self.claim;
        let ev = self.evidence;
        if c.id() != r.claim
            || ContentHash::hash(self.artifact) != r.artifact
            || ev.claim(r.claim).map_err(|_| integrity())?.body() != c.canonical().body()
        {
            return Err(integrity());
        }
        c.verify_id()?;
        if c.scope().estimand() != item.terms.target.estimand
            || *c.scope().support() != item.terms.target.support
        {
            return Err(ClaimRefusal::pending_cv6(
                "forecast target differs from the enrolled estimand or support",
            ));
        }
        let cut = ev.resolved_cut(r.input_cutoff).map_err(|_| bad_cut())?;
        let role = Some(r.role_plan);
        if c.provenance().cut() != r.input_cutoff
            || r.role_plan != item.role_plan
            || cut.roles() != role
            || cut.as_of().cutoff() > item.origin
            || cut.verify_id(r.input_cutoff).is_err()
        {
            return Err(bad_cut());
        }
        // Revalidate the pinned closure, including anchor, principal visibility,
        // release bounds and transitive dependencies, through the §6.3 resolver.
        let (checked, _) =
            crate::resolve(cut.as_of(), cut.lane_ceiling(), role, ev).map_err(|_| bad_cut())?;
        let members = |key| ev.read_set_members(key).ok_or_else(bad_cut);
        let closure = members(r.dependencies)?;
        let eligible = ev
            .resolved_cut_eligible(r.input_cutoff)
            .ok_or_else(bad_cut)?;
        if checked != cut
            || members(cut.eligible())? != eligible
            || !closure.is_subset(&eligible)
            || !members(c.provenance().used_inputs())?.is_subset(&closure)
        {
            return Err(bad_cut());
        }
        issuance::bind(r, c, self.law, self.rule).map(|(prediction, _)| prediction)
    }
}

pub struct ForecastLedger<S, C> {
    slots: S,
    clock: C,
    profile: ClockWitness,
    roster: BTreeMap<ForecastSlotRef, RosterItem>,
}

/// Snapshot of the linked registration. Only the resolution service can
/// decide whether two eligible registrations have the same realized outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComparatorStatus {
    Standalone,
    Unfilled(ForecastSlotRef),
    Ineligible(ForecastRef, Eligibility),
    Eligible(ForecastRef),
}

impl<S: SlotAppend, C: ClockWitnessPort> ForecastLedger<S, C> {
    pub fn new(
        roster: impl IntoIterator<Item = RosterItem>,
        slots: S,
        profile: ClockWitness,
        clock: C,
    ) -> Self {
        Self {
            slots,
            clock,
            profile,
            roster: roster.into_iter().map(|i| (i.slot(), i)).collect(),
        }
    }

    pub fn into_parts(self) -> (S, C) {
        (self.slots, self.clock)
    }
    pub fn registration(&self, slot: ForecastSlotRef) -> Option<&ForecastRegistration> {
        self.slots.read_slot(slot)
    }

    pub fn admit<Q: CanonicalQuantity>(
        &mut self,
        r: ForecastRequest,
        inputs: &ForecastInputs<'_, Q>,
    ) -> Result<ForecastRef, ClaimRefusal> {
        let item = self
            .roster
            .get(&r.slot)
            .ok_or_else(|| ClaimRefusal::pending_cv6("unknown forecast roster slot"))?;
        // An exact retry need not fetch prediction bytes again. A stale
        // compare-and-append must re-read the winner before attaching.
        let anchor = match self.slots.read_slot(r.slot) {
            Some(old) if old.record.request == r => old.forecast.anchor,
            Some(_) if !cfg!(feature = "mut-epi13-last-write-wins") => return Err(conflict()),
            _ => {
                if item.terms != r.terms {
                    return Err(ClaimRefusal::pending_cv6(
                        "forecast terms or comparator differ from frozen roster",
                    ));
                }
                let prediction = inputs.resolve(&r, item)?;
                let record = SlotRecord::new(r, prediction, self.profile.revision());
                match self.slots.compare_and_append(None, record) {
                    Ok(reference) => reference.anchor,
                    Err(SlotFault::StaleExpected { current }) => current,
                    Err(fault) => return Err(fault.refusal()),
                }
            }
        };
        let anchor = ForecastRef {
            slot: r.slot,
            anchor,
        };
        let entry = self.slots.read_slot(r.slot).ok_or_else(integrity)?;
        if entry.record.request != r {
            return Err(conflict());
        }
        if entry.forecast != anchor || entry.record.profile != self.profile.revision() {
            return Err(integrity());
        }
        if entry.witness.is_some() {
            return Ok(anchor);
        }
        let witness = clock::capture(&mut self.clock, &self.profile, entry)?;
        self.slots.attach(witness).map_err(SlotFault::refusal)?;
        Ok(anchor)
    }

    pub fn eligibility(&self, forecast: ForecastRef) -> Eligibility {
        let Some(entry) = self.slots.read_slot(forecast.slot) else {
            return Eligibility::NoWitness;
        };
        let Some(item) = self.roster.get(&forecast.slot) else {
            return Eligibility::NoWitness;
        };
        let request = entry.record.request();
        if entry.forecast != forecast
            || request.slot != forecast.slot
            || request.terms != item.terms
            || request.role_plan != item.role_plan
            || entry.record.profile != self.profile.revision()
        {
            return Eligibility::NoWitness;
        }
        entry.witness.as_ref().map_or(Eligibility::NoWitness, |w| {
            w.eligibility(forecast, item.period_start)
        })
    }

    /// Look up only the comparator named before issuance, even if a fallback
    /// has already arrived. Each registration needs its own clock evidence.
    pub fn comparator(&self, candidate: ForecastRef) -> Result<ComparatorStatus, ClaimRefusal> {
        self.require_prospective(candidate)?;
        let item = self.roster.get(&candidate.slot).ok_or_else(integrity)?;
        let Some(slot) = item.terms.baseline else {
            return Ok(ComparatorStatus::Standalone);
        };
        let other = self.roster.get(&slot).ok_or_else(|| {
            ClaimRefusal::pending_cv6("linked comparator missing from frozen roster")
        })?;
        if other.campaign != item.campaign
            || other.origin != item.origin
            || other.period_start != item.period_start
            || other.terms.target != item.terms.target
            || other.terms.horizon != item.terms.horizon
            || other.terms.resolution != item.terms.resolution
            || other.terms.score != item.terms.score
            || other.terms.baseline.is_some()
        {
            return Err(ClaimRefusal::pending_cv6(
                "incompatible comparator roster terms",
            ));
        }
        let Some(entry) = self.registration(slot) else {
            return Ok(ComparatorStatus::Unfilled(slot));
        };
        if entry.forecast.slot != slot {
            return Err(integrity());
        }
        Ok(match self.eligibility(entry.forecast) {
            Eligibility::Eligible => ComparatorStatus::Eligible(entry.forecast),
            reason => ComparatorStatus::Ineligible(entry.forecast, reason),
        })
    }

    pub fn require_prospective(&self, forecast: ForecastRef) -> Result<(), ClaimRefusal> {
        if self.eligibility(forecast) == Eligibility::Eligible {
            Ok(())
        } else {
            Err(refuse(
                861,
                "Late or unwitnessed commitment",
                "no eligible pre-period reading at this forecast anchor",
            ))
        }
    }
}
