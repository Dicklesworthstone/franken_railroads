//! Terms addressed before issuance. No outcome, release, or future anchor
//! is part of the forecast request.
use super::super::{
    ArtifactOrPrincipalRef, CanonicalQuantity, Claim, ClaimRefusal, ContentHash, EvidenceRead,
    ForecastRef, ForecastTarget, IssuedForm, ResolutionContractRef, RolePlanRef, ScorePlanRef,
    ScoreRule, SeriesSegmentRef, UtcMillis,
};
use super::Acquisition;
use crate::{
    Additivity, CategoryRef, ClaimValue, SourceSliceRef, VintageRef,
    encode::{put_hash, put_option, put_slice, put_u8, put_u32, put_unit_ref, put_utc_millis},
    score::Outcome,
};
use frr_core::ids::{ClaimId, UnitRef};
use std::collections::{BTreeMap, BTreeSet};

/// The store supplies the authenticated service identity and the *whole*
/// committed snapshot indexed by target and contract. In particular the
/// caller of close cannot choose a release, a clock, or a different cut.
/// Revision snapshots are indexed by the publisher's distinct vintage.
pub trait ResolutionRead {
    type Quantity: CanonicalQuantity;
    fn service(&self) -> ArtifactOrPrincipalRef;
    fn evidence(&self) -> &dyn EvidenceRead;
    fn contract(&self, id: ResolutionContractRef) -> Option<&ResolutionContract>;
    fn acquisition(
        &self,
        target: ForecastTarget,
        contract: ResolutionContractRef,
        revision: Option<VintageRef>,
    ) -> Option<&Acquisition>;
    fn claim(&self, id: ClaimId) -> Option<&Claim<Self::Quantity>>;
    fn rule(&self, id: ScorePlanRef) -> Option<&ScoreRule>;
    fn law(&self, _forecast: ForecastRef) -> Option<&IssuedForm<Self::Quantity>> {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VintageRule {
    FirstEligible,
    Mature(VintageRef),
    ArrivalOrder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackKind {
    Primary,
    Fallback,
    /// A late forecast needs a separate slot and its own witnessed cutoff.
    Diagnostic {
        cutoff: UtcMillis,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutcomeSpace {
    Quantity,
    Event {
        absent: CategoryRef,
        present: CategoryRef,
    },
    /// Index in the predeclared order, never the numeric representation of
    /// a category's digest.
    Classes(Vec<CategoryRef>),
}

impl OutcomeSpace {
    pub(super) fn observed<Q: CanonicalQuantity>(
        &self,
        value: &ClaimValue<Q>,
    ) -> Result<Outcome<Q>, ClaimRefusal> {
        let bad =
            || ClaimRefusal::pending_cv6("outcome incompatible with registered observation space");
        match (self, value) {
            (Self::Quantity, ClaimValue::Exact(y)) => Ok(Outcome::Quantity(y.clone())),
            (Self::Event { absent, present }, ClaimValue::Category(y))
                if y == absent || y == present =>
            {
                Ok(Outcome::Event(y == present))
            }
            (Self::Classes(order), ClaimValue::Category(y)) => order
                .iter()
                .position(|v| v == y)
                .map(Outcome::Class)
                .ok_or_else(bad),
            _ => Err(bad()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RescorePlan {
    pub vintage: VintageRef,
    pub track: ContentHash,
    pub deadline: UtcMillis,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolutionContract {
    pub service: ArtifactOrPrincipalRef,
    pub publisher: ContentHash,
    pub unit: UnitRef,
    pub basis: Additivity,
    pub monitor_plan: RolePlanRef,
    pub monitor_slice: SourceSliceRef,
    pub period_end: UtcMillis,
    pub deadline: UtcMillis,
    /// Number of expected parts of the frozen support and minimum covered
    /// parts. For a full-week rule both are seven.
    pub expected: u32,
    pub minimum: u32,
    pub vintage: VintageRule,
    pub track: TrackKind,
    pub observation: OutcomeSpace,
    pub rescore: Option<RescorePlan>,
    pub crosswalk: Option<ContentHash>,
}

impl ResolutionContract {
    pub fn contract_ref(&self) -> ResolutionContractRef {
        let mut out = b"frr.forecast.resolution-contract/1".to_vec();
        self.service.encode_canonical(&mut out);
        put_hash(&mut out, self.publisher);
        put_unit_ref(&mut out, self.unit);
        self.basis.encode_canonical(&mut out);
        self.monitor_plan.encode_canonical(&mut out);
        self.monitor_slice.encode_canonical(&mut out);
        put_utc_millis(&mut out, self.period_end);
        put_utc_millis(&mut out, self.deadline);
        put_u32(&mut out, self.expected);
        put_u32(&mut out, self.minimum);
        match self.vintage {
            VintageRule::FirstEligible => put_u8(&mut out, 0),
            VintageRule::Mature(v) => {
                put_u8(&mut out, 1);
                v.encode_canonical(&mut out);
            }
            VintageRule::ArrivalOrder => put_u8(&mut out, 2),
        }
        match self.track {
            TrackKind::Primary => put_u8(&mut out, 0),
            TrackKind::Fallback => put_u8(&mut out, 1),
            TrackKind::Diagnostic { cutoff } => {
                put_u8(&mut out, 2);
                put_utc_millis(&mut out, cutoff);
            }
        }
        match &self.observation {
            OutcomeSpace::Quantity => put_u8(&mut out, 0),
            OutcomeSpace::Event { absent, present } => {
                put_u8(&mut out, 1);
                absent.encode_canonical(&mut out);
                present.encode_canonical(&mut out);
            }
            OutcomeSpace::Classes(order) => {
                put_u8(&mut out, 2);
                put_slice(&mut out, order, |o, v| v.encode_canonical(o));
            }
        }
        put_option(&mut out, self.rescore.as_ref(), |o, policy| {
            policy.vintage.encode_canonical(o);
            put_hash(o, policy.track);
            put_utc_millis(o, policy.deadline);
        });
        put_option(&mut out, self.crosswalk.as_ref(), |o, v| put_hash(o, *v));
        ResolutionContractRef::from_digest(ContentHash::hash(&out))
    }

    pub(super) fn validate(
        &self,
        start: UtcMillis,
        track: ContentHash,
    ) -> Result<(), ClaimRefusal> {
        let valid_space = match &self.observation {
            OutcomeSpace::Quantity => true,
            OutcomeSpace::Event { absent, present } => absent != present,
            OutcomeSpace::Classes(order) => {
                order.len() >= 2 && order.iter().collect::<BTreeSet<_>>().len() == order.len()
            }
        };
        let valid_order = match self.track {
            TrackKind::Diagnostic { cutoff } => cutoff <= self.period_end,
            _ => self.vintage != VintageRule::ArrivalOrder,
        };
        if !valid_order
            || !valid_space
            || self.period_end <= start
            || self.deadline < self.period_end
            || self.minimum == 0
            || self.minimum > self.expected
            || self
                .rescore
                .is_some_and(|p| p.deadline <= self.deadline || p.track == track)
        {
            return Err(ClaimRefusal::pending_cv6(
                "invalid deadline, observation, track or coverage contract",
            ));
        }
        Ok(())
    }

    /// Start the successor's own segment unless both witnessed definitions
    /// and every actual common-key value match under the enrolled recipe.
    /// Existing roster items are immutable in either case.
    pub fn successor_target(
        &self,
        mut target: ForecastTarget,
        previous: &SegmentArtifact,
        next: &SegmentArtifact,
        applied: Option<AppliedCrosswalk>,
    ) -> ForecastTarget {
        if previous.definition == next.definition && previous.basis == next.basis {
            return target;
        }
        let mut common = previous
            .rows
            .iter()
            .filter_map(|(key, left)| next.rows.get(key).map(|right| left == right))
            .peekable();
        if applied.is_some_and(|a| {
            Some(a.recipe) == self.crosswalk
                && a.before == previous.artifact
                && a.after == next.artifact
                && a.before != a.after
        }) && previous.basis == next.basis
            && common.peek().is_some()
            && common.all(|equal| equal)
        {
            return target;
        }
        let mut bytes = b"frr.forecast.segment/1".to_vec();
        target.series_segment.encode_canonical(&mut bytes);
        put_hash(&mut bytes, next.definition);
        put_hash(&mut bytes, next.basis);
        target.series_segment = SeriesSegmentRef::from_digest(ContentHash::hash(&bytes));
        target
    }
}

/// The two artifacts on which the predeclared recipe actually ran.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AppliedCrosswalk {
    pub recipe: ContentHash,
    pub before: ContentHash,
    pub after: ContentHash,
}

/// Projection of a witnessed artifact under a reporting-population recipe.
/// Keys include the actual period and perimeter. Values are canonical row
/// digests. Unmatched rows cannot serve as witnesses of equality.
pub struct SegmentArtifact {
    pub artifact: ContentHash,
    pub definition: ContentHash,
    pub basis: ContentHash,
    pub rows: BTreeMap<ContentHash, ContentHash>,
}
