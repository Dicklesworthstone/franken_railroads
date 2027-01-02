//! Read-only inputs to the candidate and entry checks. A train's operational
//! facts are independent of the permission supplied with its issued leg.
use super::*;
use crate::{
    EventKey,
    legal::{OccupiedInterval, SharedTrack, TimingRow},
};
use frr_crew::DutyDeadlines;
use frr_net_schema::{
    AuthorityRegime,
    rights::{DirectedSpan, EndpointPair, OperatingAction, OperatingLeg},
};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Purpose {
    Run,
    EnterSiding,
    HoldMain,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorityRequest {
    pub train: TrainKey,
    pub units: Vec<UnitId>,
    pub purpose: Purpose,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RequestId(pub ContentHash);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnitState {
    pub occupants: Vec<TrainKey>,
    pub intervals: Vec<OccupiedInterval>,
    pub reservation: Option<ClearanceReservation>,
    pub route_lock: Option<GrantId>,
    pub max_mm_s: Option<u32>,
    pub in_window: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathStep {
    pub unit: UnitId,
    /// Direction on the traffic segment is independent of GIS digitization.
    pub direction: Direction,
    pub path: Vec<DirectedSpan>,
    pub stand_clear: bool,
    pub dispatcher: RailroadId,
    pub authority: AuthorityRegime,
    pub signal_clear: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnforcementLimit {
    /// Exclusive position in the issued unit path. This is not a UnitId.
    pub through: usize,
    pub expires: Tick,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CutResources {
    /// Downstream space and lead are real claims on the ordered route.
    pub receiving: Option<UnitId>,
    pub lead: Option<UnitId>,
    pub crew: BTreeSet<EntityKey>,
    pub engine: Option<EntityKey>,
}

impl CutResources {
    pub(crate) fn equipment(&self) -> impl Iterator<Item = EntityKey> + '_ {
        self.crew.iter().copied().chain(self.engine)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatingMove {
    pub leg: OperatingLeg,
    pub operating_carrier: RailroadId,
    pub commercial_carrier: Option<RailroadId>,
    pub action: OperatingAction,
    pub traffic: String,
    pub leg_endpoints: Option<EndpointPair>,
    pub shipment_endpoints: Option<EndpointPair>,
    pub path: Vec<PathStep>,
    pub class: MovementClassSet,
    pub length_mm: u64,
    /// Planned rear release for this move, inclusive of receiving time.
    pub clear_by: Tick,
    pub cut: Option<CutResources>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrainAtUnit {
    pub movement: Arc<OperatingMove>,
    /// Active grants in path order, including reserved protected lengths.
    pub intervals: Vec<OccupiedInterval>,
    pub head: Option<UnitId>,
    pub tail: Option<UnitId>,
    pub stopped: bool,
    /// Next unit and next directed span in the pinned leg.
    pub next: usize,
    pub position: usize,
    pub limit: Option<EnforcementLimit>,
    pub grant: Option<GrantId>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Conditions {
    pub(crate) shared: BTreeMap<UnitId, SharedTrack>,
    pub(crate) timing: BTreeMap<(TrainKey, UnitId), TimingRow>,
    pub(crate) secured: BTreeSet<EntityKey>,
    pub(crate) windows: BTreeMap<WindowId, UnitWorkWindow>,
    pub(crate) orders: BTreeMap<(SlowOrderId, ContentHash), UnitRestriction>,
}
impl Conditions {
    pub fn shared(&self, id: UnitId) -> Option<&SharedTrack> {
        self.shared.get(&id)
    }
    pub fn secured(&self, cut: EntityKey) -> bool {
        self.secured.contains(&cut)
    }
    pub fn windows(&self) -> impl Iterator<Item = &UnitWorkWindow> {
        self.windows.values()
    }
    pub fn orders(&self) -> impl Iterator<Item = &UnitRestriction> {
        self.orders.values()
    }
    pub fn minimum(
        &self,
        id: UnitId,
        at: Tick,
        class: MovementClassSet,
        path: &[DirectedSpan],
    ) -> Option<u32> {
        self.orders()
            .filter(|r| r.matches(id, at, class, path))
            .map(|r| r.max_mm_s)
            .min()
    }
}

/// The same decision procedure accepts an admitted actor snapshot or a
/// committed truth view. No query reaches into another view for missing facts.
pub trait AuthorityView {
    fn at(&self) -> EventKey;
    fn rule_binding(&self) -> ContentHash;
    fn unit(&self, u: UnitId) -> UnitState;
    fn train(&self, t: TrainKey) -> Option<TrainAtUnit>;
    fn movement_duty(&self, request: &AuthorityRequest) -> Option<DutyDeadlines>;
    fn physical(&self) -> &PhysicalAuthority;
    fn conditions(&self) -> &Conditions;
    fn equipment_holder(&self, id: EntityKey) -> Option<GrantId>;
}

impl PhysicalAuthority {
    pub(crate) fn train_for(&self, id: GrantId) -> Option<TrainKey> {
        TrainKey::try_from(self.grants.get(&id)?.request.train).ok()
    }
    /// Standing holds survive head entry until the actual rear release.
    pub(crate) fn observe(
        &self,
        id: UnitId,
        rules: &AuthorityRules,
        conditions: &Conditions,
        t: Tick,
    ) -> UnitState {
        let mut s = UnitState {
            in_window: self.possession_holder(id).is_some()
                || conditions
                    .windows()
                    .any(|w| w.active(t) && w.units.contains(&id)),
            ..UnitState::default()
        };
        for (&grant, hold) in self.holds.get(&id).into_iter().flatten() {
            let train = TrainKey::try_from(self.grants[&grant].request.train)
                .expect("validated reservation");
            if self.claim_state(grant, id) == Ok(ClaimState::Occupied) {
                s.occupants.push(train);
            }
            if hold.standing {
                s.reservation.get_or_insert(ClearanceReservation {
                    unit: id,
                    for_train: train,
                    grant,
                });
            }
        }
        s.occupants.sort_unstable();
        if let Some(shared) = conditions.shared(id) {
            s.intervals.extend(shared.standing());
            for grant in self.holders(id) {
                if let Some(p) = self.train_for(grant).and_then(|k| shared.position(k.key())) {
                    s.intervals.push(p)
                }
            }
            s.intervals.sort_by_key(|p| (p.from_mm, p.to_mm, p.holder));
        }
        if rules.locks.contains_key(&id) {
            s.route_lock = std::iter::once(id)
                .chain(rules.conflicts(id))
                .flat_map(|u| self.holders(u))
                .min();
        }
        if let Some(track) = rules.track(id) {
            s.max_mm_s = conditions
                .orders()
                .filter(|r| r.whole(&track.unit, t))
                .map(|r| r.max_mm_s)
                .min();
        }
        s
    }
}
