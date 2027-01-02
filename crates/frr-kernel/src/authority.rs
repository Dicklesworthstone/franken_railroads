//! Atomic physical reservations for the simulation kernel (BD-0108.1).
//!
//! This layer accounts for finite slots, standing clearance, conflicting
//! resources and shared traffic-direction claims. The caller supplies admitted
//! resource specifications and actual head-entry and tail-clearance events.
//! The legal module checks the operating leg and current control evidence
//! against this same ledger at reservation and again at actual head entry.
mod control;
mod resources;
mod restrictions;
mod view;
mod wire;

use crate::Tick;
pub use crate::passage::TrainKey;
pub use control::*;
use frr_claim::EvidenceColour;
use frr_core::key::RailroadId;
use frr_mow::{MovementClassSet, RestrictionCause, SlowOrderId, WindowId};
use frr_net_schema::{ControlState, SpanRef, TwinVersion as TwinVersionRef};
pub use resources::*;
pub use restrictions::*;
pub use view::*;

use frr_core::{
    ContentHash,
    key::{EntityKey, GrantId, SegId, UnitId},
    quantity::Mm,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Direction {
    Forward,
    Reverse,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitSpec {
    pub id: UnitId,
    pub capacity: u32,
    /// Aggregate clear length when any admitted train stands on this resource.
    /// Through-only blocks may be shorter than their traversing trains.
    pub clear_length: Mm,
    pub segment: Option<SegId>,
    /// Symmetric physical exclusions. Construction normalizes both directions.
    pub conflicts: Vec<UnitId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentSpec {
    pub id: SegId,
    pub forward_exit: UnitId,
    pub reverse_exit: UnitId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitClaim {
    pub unit: UnitId,
    pub standing: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DirectionClaim {
    pub segment: SegId,
    pub direction: Direction,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reservation {
    pub train: EntityKey,
    pub length: Mm,
    /// Head-entry and rear-release order. Each unit occurs once.
    pub route: Vec<UnitClaim>,
    pub directions: Vec<DirectionClaim>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthorityError {
    InvalidSpec,
    UnknownUnit(UnitId),
    UnknownSegment(SegId),
    InvalidReservation,
    Capacity(UnitId),
    Clearance(UnitId),
    Conflict { unit: UnitId, other: UnitId },
    OpposingDirection(SegId),
    MissingExit { segment: SegId, unit: UnitId },
    UnknownGrant(GrantId),
    WrongTrain,
    EntryOrder(UnitId),
    TailOrder(UnitId),
    HeadNotBeyond(UnitId),
    AlreadyEntered,
    InvalidPossession,
    DuplicatePossession(EntityKey),
    UnknownPossession(EntityKey),
    PossessionOccupied(UnitId),
    PossessionConflict { unit: UnitId, possession: EntityKey },
    CounterExhausted,
    InvalidSnapshot,
    SpecMismatch,
}
impl std::fmt::Display for AuthorityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "physical authority: {self:?}")
    }
}
impl std::error::Error for AuthorityError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimState {
    Reserved,
    Occupied,
    Released,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Grant {
    request: Reservation,
    entered: usize,
    cleared: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Hold {
    length: Mm,
    standing: bool,
}

/// A unit is bound to physical slices of a particular network, independent
/// of its display label. Clear length can be shorter than track length.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorityUnit {
    pub id: UnitId,
    pub length_mm: u64,
    pub tracks: u8,
    pub control: ControlState,
    pub method: MethodOfOperation,
    pub method_colour: EvidenceColour,
    pub capacity: u8,
    pub aspect_class: AspectClass,
    pub dispatcher: RailroadId,
    pub ptc: PtcTerritory,
    pub timing_segment: SegId,
    pub coverage: ResourceCoverage,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceCoverage {
    pub spans: Vec<SpanRef>,
    pub valid: VersionRange,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitWorkWindow {
    pub units: BTreeSet<UnitId>,
    pub from: Tick,
    pub to: Tick,
    pub source: WindowId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitRestriction {
    pub source: SlowOrderId,
    pub revision: ContentHash,
    pub network_version: TwinVersionRef,
    pub coverage: Vec<(UnitId, SpanRef)>,
    pub applies_to: MovementClassSet,
    pub max_mm_s: u32,
    pub from: Tick,
    pub to: Option<Tick>,
    pub cause: RestrictionCause,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrafficSegment {
    pub units: Vec<UnitId>,
    pub direction_lock: Option<SegmentDirectionClaims>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteLock {
    pub interlocking: IlId,
    pub conflict_set: BTreeSet<UnitId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClearanceReservation {
    pub unit: UnitId,
    pub for_train: TrainKey,
    pub grant: GrantId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegmentDirectionClaims {
    pub direction: Direction,
    pub holders: BTreeSet<GrantId>,
}

/// A single-writer state machine. Reserving a path checks every requested
/// resource before publishing any change, including the next grant counter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhysicalAuthority {
    specs: BTreeMap<UnitId, UnitSpec>,
    segment_specs: BTreeMap<SegId, SegmentSpec>,
    binding: ContentHash,
    next_grant: u64,
    grants: BTreeMap<GrantId, Grant>,
    holds: BTreeMap<UnitId, BTreeMap<GrantId, Hold>>,
    directions: BTreeMap<SegId, SegmentDirectionClaims>,
    // Work occupies every claimed unit exclusively, regardless of its train
    // capacity. These are real possession identities, never synthetic trains.
    possessions: BTreeMap<EntityKey, Vec<UnitId>>,
    possession_holds: BTreeMap<UnitId, EntityKey>,
}

impl PhysicalAuthority {
    pub fn new(units: Vec<UnitSpec>, segments: Vec<SegmentSpec>) -> Result<Self, AuthorityError> {
        let mut specs = BTreeMap::new();
        for mut spec in units {
            spec.conflicts.sort_unstable();
            spec.conflicts.dedup();
            if specs.insert(spec.id, spec).is_some() {
                return Err(AuthorityError::InvalidSpec);
            }
        }
        let conflicts: Vec<_> = specs
            .values()
            .flat_map(|u| u.conflicts.iter().map(move |&v| (u.id, v)))
            .collect();
        for (a, b) in conflicts {
            if a == b || !specs.contains_key(&b) {
                return Err(AuthorityError::InvalidSpec);
            }
            let reverse = &mut specs.get_mut(&b).expect("checked resource").conflicts;
            if let Err(at) = reverse.binary_search(&a) {
                reverse.insert(at, a);
            }
        }
        let mut segment_specs = BTreeMap::new();
        for spec in segments {
            if spec.forward_exit == spec.reverse_exit
                || !specs.contains_key(&spec.forward_exit)
                || !specs.contains_key(&spec.reverse_exit)
                || segment_specs.insert(spec.id, spec).is_some()
            {
                return Err(AuthorityError::InvalidSpec);
            }
        }
        for spec in specs.values() {
            if let Some(segment) = spec.segment
                && !segment_specs.contains_key(&segment)
            {
                return Err(AuthorityError::UnknownSegment(segment));
            }
        }
        let binding = wire::spec_digest(&specs, &segment_specs);
        Ok(Self {
            specs,
            segment_specs,
            binding,
            next_grant: 1,
            grants: BTreeMap::new(),
            holds: BTreeMap::new(),
            directions: BTreeMap::new(),
            possessions: BTreeMap::new(),
            possession_holds: BTreeMap::new(),
        })
    }

    pub fn specification_digest(&self) -> ContentHash {
        self.binding
    }

    /// Claim a complete protected work scope against the live train and work
    /// reservations. Either every unit is clear or nothing changes. A caller
    /// using additional approach locks must check those in the same transaction.
    /// Replay interventions and Section Gang's WorkWindow are distinct
    /// registered owners. A desk proposal alone never reaches this call.
    pub fn grant_possession(
        &mut self,
        possession: EntityKey,
        units: &[UnitId],
    ) -> Result<(), AuthorityError> {
        if (possession.kind().code() != 4
            && WindowId::from_bytes(&WindowId(possession).to_bytes()).is_none())
            || units.is_empty()
        {
            return Err(AuthorityError::InvalidPossession);
        }
        if self.possessions.contains_key(&possession) {
            return Err(AuthorityError::DuplicatePossession(possession));
        }
        let mut units = units.to_vec();
        units.sort_unstable();
        if units.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(AuthorityError::InvalidPossession);
        }
        for &unit in &units {
            let spec = self
                .specs
                .get(&unit)
                .ok_or(AuthorityError::UnknownUnit(unit))?;
            for protected in std::iter::once(unit).chain(spec.conflicts.iter().copied()) {
                if self
                    .holds
                    .get(&protected)
                    .is_some_and(|holds| !holds.is_empty())
                {
                    return Err(AuthorityError::PossessionOccupied(protected));
                }
                if let Some(&possession) = self.possession_holds.get(&protected) {
                    return Err(AuthorityError::PossessionConflict {
                        unit: protected,
                        possession,
                    });
                }
            }
        }
        for &unit in &units {
            self.possession_holds.insert(unit, possession);
        }
        self.possessions.insert(possession, units);
        Ok(())
    }

    /// Only this possession's own release removes its protection. A requested
    /// window ending, or another possession's release, has no effect here.
    pub fn release_possession(&mut self, possession: EntityKey) -> Result<(), AuthorityError> {
        let units = self
            .possessions
            .get(&possession)
            .ok_or(AuthorityError::UnknownPossession(possession))?;
        if units
            .iter()
            .any(|unit| self.possession_holds.get(unit) != Some(&possession))
        {
            return Err(AuthorityError::InvalidSnapshot);
        }
        let units = self
            .possessions
            .remove(&possession)
            .expect("checked possession");
        for unit in units {
            self.possession_holds.remove(&unit);
        }
        Ok(())
    }

    pub fn possession_units(&self, possession: EntityKey) -> Option<&[UnitId]> {
        self.possessions.get(&possession).map(Vec::as_slice)
    }

    pub fn possession_holder(&self, unit: UnitId) -> Option<EntityKey> {
        self.possession_holds.get(&unit).copied()
    }

    /// Admit the whole route, direction claims and receiving capacity together.
    /// A successful grant is monotonically numbered within this state lineage.
    pub fn reserve(&mut self, request: Reservation) -> Result<GrantId, AuthorityError> {
        let (id, next, grant) = self.prepare(request)?;
        self.acquire(id, &grant);
        self.grants.insert(id, grant);
        self.next_grant = next;
        Ok(id)
    }

    /// A preview borrows the current counter. No candidate owns that ID
    /// until reserve rechecks it against the accumulating transaction.
    pub(crate) fn preview(&self, request: Reservation) -> Result<GrantId, AuthorityError> {
        self.prepare(request).map(|(id, _, _)| id)
    }

    fn prepare(&self, mut request: Reservation) -> Result<(GrantId, u64, Grant), AuthorityError> {
        request.directions.sort_unstable();
        self.validate_request(&request)?;
        let next = self
            .next_grant
            .checked_add(1)
            .ok_or(AuthorityError::CounterExhausted)?;
        let id = GrantId::new_checked(self.next_grant);
        let grant = Grant {
            request,
            entered: 0,
            cleared: 0,
        };
        self.check_resources(&grant, None)?;
        Ok((id, next, grant))
    }

    /// Recheck live physical protection before the train's head enters a unit.
    pub fn enter(
        &mut self,
        id: GrantId,
        unit: UnitId,
        train: EntityKey,
    ) -> Result<(), AuthorityError> {
        let grant = self.owned(id, train)?;
        if grant.request.route.get(grant.entered).map(|c| c.unit) != Some(unit) {
            return Err(AuthorityError::EntryOrder(unit));
        }
        self.check_resources(grant, Some(id))?;
        self.grants.get_mut(&id).expect("owned grant").entered += 1;
        Ok(())
    }

    /// Only the owning train's ordered rear-clearance event frees a unit.
    /// Before a nonfinal unit is freed, its head must have entered the next.
    pub fn tail_clear(
        &mut self,
        id: GrantId,
        unit: UnitId,
        train: EntityKey,
    ) -> Result<(), AuthorityError> {
        let grant = self.owned(id, train)?;
        if grant.cleared >= grant.entered || grant.request.route[grant.cleared].unit != unit {
            return Err(AuthorityError::TailOrder(unit));
        }
        if grant.cleared + 1 < grant.request.route.len() && grant.entered < grant.cleared + 2 {
            return Err(AuthorityError::HeadNotBeyond(unit));
        }
        let cleared = grant.cleared + 1;
        let finished = cleared == grant.request.route.len();
        let release_segment = self.specs[&unit].segment.filter(|segment| {
            !grant.request.route[cleared..]
                .iter()
                .any(|c| self.specs[&c.unit].segment == Some(*segment))
        });
        self.release_hold(id, unit);
        if let Some(segment) = release_segment {
            self.release_direction(id, segment);
        }
        if finished {
            self.grants.remove(&id);
        } else {
            self.grants.get_mut(&id).expect("owned grant").cleared = cleared;
        }
        Ok(())
    }

    /// Cancel an entirely unused grant. An occupied grant requires real tail
    /// releases even when a time allowance or external approval has expired.
    pub fn cancel_unused(&mut self, id: GrantId, train: EntityKey) -> Result<(), AuthorityError> {
        let grant = self.owned(id, train)?;
        if grant.entered != 0 {
            return Err(AuthorityError::AlreadyEntered);
        }
        let grant = self.grants.remove(&id).expect("owned grant");
        for claim in &grant.request.route {
            self.release_hold(id, claim.unit);
        }
        for claim in &grant.request.directions {
            self.release_direction(id, claim.segment);
        }
        Ok(())
    }

    pub fn claim_state(&self, id: GrantId, unit: UnitId) -> Result<ClaimState, AuthorityError> {
        let grant = self
            .grants
            .get(&id)
            .ok_or(AuthorityError::UnknownGrant(id))?;
        let index = grant
            .request
            .route
            .iter()
            .position(|c| c.unit == unit)
            .ok_or(AuthorityError::UnknownUnit(unit))?;
        Ok(if index < grant.cleared {
            ClaimState::Released
        } else if index < grant.entered {
            ClaimState::Occupied
        } else {
            ClaimState::Reserved
        })
    }

    pub fn holders(&self, unit: UnitId) -> impl Iterator<Item = GrantId> + '_ {
        self.holds
            .get(&unit)
            .into_iter()
            .flat_map(|h| h.keys().copied())
    }

    pub fn segment_holders(&self, segment: SegId) -> impl Iterator<Item = GrantId> + '_ {
        self.directions
            .get(&segment)
            .into_iter()
            .flat_map(|h| h.holders.iter().copied())
    }

    fn owned(&self, id: GrantId, train: EntityKey) -> Result<&Grant, AuthorityError> {
        let grant = self
            .grants
            .get(&id)
            .ok_or(AuthorityError::UnknownGrant(id))?;
        if grant.request.train != train {
            return Err(AuthorityError::WrongTrain);
        }
        Ok(grant)
    }

    fn validate_request(&self, request: &Reservation) -> Result<(), AuthorityError> {
        if request.train.kind().code() != 2
            || request.length == Mm::ZERO
            || request.route.is_empty()
            || request.route.len() > u32::MAX as usize
            || request.directions.len() > u32::MAX as usize
        {
            return Err(AuthorityError::InvalidReservation);
        }
        let mut visited = BTreeMap::new();
        let mut last_by_segment = BTreeMap::new();
        for (i, claim) in request.route.iter().enumerate() {
            let spec = self
                .specs
                .get(&claim.unit)
                .ok_or(AuthorityError::UnknownUnit(claim.unit))?;
            if visited.insert(claim.unit, (i, claim.standing)).is_some() {
                return Err(AuthorityError::InvalidReservation);
            }
            if let Some(segment) = spec.segment {
                last_by_segment.insert(segment, i);
            }
        }
        let mut admitted = BTreeSet::new();
        for claim in &request.directions {
            let spec = self
                .segment_specs
                .get(&claim.segment)
                .ok_or(AuthorityError::UnknownSegment(claim.segment))?;
            if !admitted.insert(claim.segment) {
                return Err(AuthorityError::InvalidReservation);
            }
            let &last = last_by_segment
                .get(&claim.segment)
                .ok_or(AuthorityError::InvalidReservation)?;
            let exit = match claim.direction {
                Direction::Forward => spec.forward_exit,
                Direction::Reverse => spec.reverse_exit,
            };
            if !visited
                .get(&exit)
                .is_some_and(|&(i, standing)| standing && i >= last)
            {
                return Err(AuthorityError::MissingExit {
                    segment: claim.segment,
                    unit: exit,
                });
            }
        }
        if admitted.len() != last_by_segment.len() {
            return Err(AuthorityError::InvalidReservation);
        }
        Ok(())
    }

    fn live_segments(&self, grant: &Grant) -> BTreeSet<SegId> {
        grant.request.route[grant.cleared..]
            .iter()
            .filter_map(|c| self.specs[&c.unit].segment)
            .collect()
    }

    fn check_resources(&self, grant: &Grant, own: Option<GrantId>) -> Result<(), AuthorityError> {
        for claim in &grant.request.route[grant.cleared..] {
            let spec = &self.specs[&claim.unit];
            for unit in std::iter::once(claim.unit).chain(spec.conflicts.iter().copied()) {
                if let Some(&possession) = self.possession_holds.get(&unit) {
                    return Err(AuthorityError::PossessionConflict { unit, possession });
                }
            }
            let held = self.holds.get(&claim.unit);
            if let Some(id) = own
                && !held.is_some_and(|h| h.contains_key(&id))
            {
                return Err(AuthorityError::InvalidSnapshot);
            }
            let mut count = 0_u64;
            let mut required = u128::from(grant.request.length.get());
            let mut standing = claim.standing;
            for (id, hold) in held.into_iter().flat_map(|h| h.iter()) {
                if Some(*id) != own {
                    count += 1;
                    required += u128::from(hold.length.get());
                    standing |= hold.standing;
                }
            }
            if count >= u64::from(spec.capacity) {
                return Err(AuthorityError::Capacity(claim.unit));
            }
            if standing && required > u128::from(spec.clear_length.get()) {
                return Err(AuthorityError::Clearance(claim.unit));
            }
            for &other in &spec.conflicts {
                if self
                    .holds
                    .get(&other)
                    .is_some_and(|h| h.keys().any(|id| Some(*id) != own))
                {
                    return Err(AuthorityError::Conflict {
                        unit: claim.unit,
                        other,
                    });
                }
            }
        }
        let live = self.live_segments(grant);
        for claim in grant
            .request
            .directions
            .iter()
            .filter(|c| live.contains(&c.segment))
        {
            if let Some(held) = self.directions.get(&claim.segment) {
                if held.direction != claim.direction {
                    return Err(AuthorityError::OpposingDirection(claim.segment));
                }
                if let Some(id) = own
                    && !held.holders.contains(&id)
                {
                    return Err(AuthorityError::InvalidSnapshot);
                }
            } else if own.is_some() {
                return Err(AuthorityError::InvalidSnapshot);
            }
        }
        Ok(())
    }

    fn acquire(&mut self, id: GrantId, grant: &Grant) {
        for claim in &grant.request.route[grant.cleared..] {
            self.holds.entry(claim.unit).or_default().insert(
                id,
                Hold {
                    length: grant.request.length,
                    standing: claim.standing,
                },
            );
        }
        let live = self.live_segments(grant);
        for claim in grant
            .request
            .directions
            .iter()
            .filter(|c| live.contains(&c.segment))
        {
            self.directions
                .entry(claim.segment)
                .or_insert_with(|| SegmentDirectionClaims {
                    direction: claim.direction,
                    holders: BTreeSet::new(),
                })
                .holders
                .insert(id);
        }
    }

    fn release_hold(&mut self, id: GrantId, unit: UnitId) {
        if let Some(held) = self.holds.get_mut(&unit) {
            held.remove(&id);
            if held.is_empty() {
                self.holds.remove(&unit);
            }
        }
    }

    fn release_direction(&mut self, id: GrantId, segment: SegId) {
        if let Some(held) = self.directions.get_mut(&segment) {
            held.holders.remove(&id);
            if held.holders.is_empty() {
                self.directions.remove(&segment);
            }
        }
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        wire::encode(self)
    }

    pub fn from_bytes(
        bytes: &[u8],
        units: Vec<UnitSpec>,
        segments: Vec<SegmentSpec>,
    ) -> Result<Self, AuthorityError> {
        wire::decode(bytes, Self::new(units, segments)?)
    }
}
