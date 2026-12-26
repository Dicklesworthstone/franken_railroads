//! The entire §17.4 event vocabulary. The discriminant is the first byte
//! of a yard trace event. Keep its declaration and the payload list together.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JobId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CutId(pub EntityKey);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BrakeTestId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BrakeReadinessId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalWorkPlanId(pub u64);

pub type BrakeTestReceiptRef = BrakeTestId;
pub type BrakeReadinessRef = BrakeReadinessId;
pub type LocalWorkPlanRef = LocalWorkPlanId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JobToken {
    pub job: JobId,
    pub revision: u32,
    pub step: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubcutBatch {
    pub cut: CutId,
    pub token: JobToken,
    pub next: u16,
    pub commit_points: SmallVec<[(u16, Tick); 8]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CutAccess {
    pub track: TrackId,
    pub end: TrackEnd,
    pub cut: CutId,
    pub expected_order: Blake3,
}

macro_rules! events {
    ($($name:ident { $($field:ident: $ty:ty),+ $(,)? }),+ $(,)?) => {
        #[derive(Clone, Debug, PartialEq, Eq)]
        #[expect(clippy::large_enum_variant, reason = "§17.4 requires inline placement buffers of 128 and 32 entries in the step contract")]
        pub enum YardEvent {
            $($name { $($field: $ty),+ }),+
        }

        #[repr(u8)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum YardEventKind { $($name),+ }

        impl YardEventKind {
            pub const ALL: &'static [Self] = &[$(Self::$name),+];
            pub const fn name(self) -> &'static str {
                match self { $(Self::$name => stringify!($name)),+ }
            }
        }

        impl YardEvent {
            pub const fn kind(&self) -> YardEventKind {
                match self { $(Self::$name { .. } => YardEventKind::$name),+ }
            }
            pub const fn canonical_index(&self) -> u8 {
                self.kind() as u8
            }
        }
    };
}

events! {
    InboundOffered { train: EntityKey },
    ReceivingAssigned { train: EntityKey, track: TrackId },
    ReceivingFull { train: EntityKey },
    InspectDone { train: EntityKey, done: JobToken },
    SortStart { cut: CutId },
    SortDone { cut: CutId, done: JobToken, placed: SmallVec<[(EntityKey, TrackId); 128]> },
    SubcutDone { cut: CutId, done: JobToken, placed: SmallVec<[(EntityKey, TrackId); 32]> },
    TrackFull { track: TrackId },
    Overflow { car: EntityKey, to: TrackId, rule: OverflowRule },
    PullStart { from: SmallVec<[CutAccess; 8]>, to: TrackId, enter: TrackEnd },
    AssembleDone { outbound: ServiceRun, done: JobToken },
    BoardingClosed { outbound: ServiceRun, stop: u16, block: BlockId },
    AirTestDone { outbound: ServiceRun, done: JobToken, tested: ConsistRevision, result: BrakeTestReceiptRef },
    TrainReady { outbound: ServiceRun, checked: ConsistRevision, release: BrakeReadinessRef },
    LocalDepart { job: JobId, plan: LocalWorkPlanRef },
    Spot { car: EntityKey, customer: ShipperSiteId, done: JobToken, step: u16 },
    Pull { car: EntityKey, customer: ShipperSiteId, done: JobToken, step: u16 },
    PlacementNoticeIssued { notice: PlacementNoticeId },
    InterchangeOffered { cut: CutId, to: RailroadId, attempt: HandoffAttemptId, lineages: SmallVec<[HandoffLineageId; 32]> },
    InterchangeAcknowledged { attempt: HandoffAttemptId, reservation: Option<GrantId>, cutoff: Tick },
    InterchangeRefused { attempt: HandoffAttemptId, cause: HandoffRefusal },
    InterchangeExpired { attempt: HandoffAttemptId },
    InterchangeDelivered { cut: CutId, to: RailroadId, attempt: HandoffAttemptId },
    InterchangeReceived { cut: CutId, from: RailroadId, attempt: HandoffAttemptId },
    InterchangeDocumentation { attempt: HandoffAttemptId, car: EntityKey, lineage: HandoffLineageId, evidence: EvidenceRef },
}

pub trait YardInputs {
    fn car(&self, k: EntityKey) -> Option<CarFacts>;
    fn train_consist(&self, run: ServiceRun) -> Option<ConsistRevision>;
    fn receiving_grant(&self, train: EntityKey, track: TrackId) -> Option<GrantId>;
    /// The adapter resolves only a work plan admitted by the maneuver checker.
    /// Adapters without local service cannot dispatch an unchecked plan.
    fn checked_local_plan(&self, _job: JobId) -> Option<LocalWorkPlanRef> {
        None
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarFacts {
    pub length_mm: u64,
    pub gross_kg: u64,
    pub block: Option<BlockId>,
    pub mechanical: MechanicalDisposition,
    pub customs: Option<CustomsHoldId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct YardOutputs {
    pub state: YardStateDelta,
    pub cars: SmallVec<[(EntityKey, CarMove); 16]>,
    pub schedule: SmallVec<[(Tick, Phase, EntityKey, YardEvent); 4]>,
    pub obs: SmallVec<[YardObs; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarMove {
    ToTrack(TrackId),
    ToTrain(EntityKey),
    ToCustomer(ShipperSiteId),
    ToInterchange(RailroadId),
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct YardStateDelta {
    pub writes: SmallVec<[YardWrite; 8]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum YardWrite {
    Track {
        track: TrackId,
        cars: u16,
        used_mm: u64,
    },
    Job {
        job: JobId,
        token: Option<JobToken>,
    },
    Queue {
        stage: Stage,
        len: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum YardObs {
    /// A report adapter can expose this as the yard.inbound/1 decision point.
    InboundOffered {
        train: EntityKey,
    },
    Received {
        train: EntityKey,
        track: TrackId,
        grant: GrantId,
    },
    Held {
        train: EntityKey,
        cause: String,
    },
    InspectionScheduled {
        train: EntityKey,
        done: JobToken,
        server: u8,
        start: Tick,
        finish: Tick,
        draw: frr_core::rng::DrawKey,
    },
    Inspected {
        train: EntityKey,
        done: JobToken,
    },
    Sorted {
        car: EntityKey,
        track: TrackId,
        modeled: Tick,
        committed: EventKey,
    },
    Overflowed {
        car: EntityKey,
        to: TrackId,
        rule: OverflowRule,
        cause: OverflowCause,
    },
    TrackFull {
        track: TrackId,
    },
    BoardingClosed {
        outbound: ServiceRun,
        stop: u16,
        block: BlockId,
    },
    Assembled {
        outbound: ServiceRun,
        done: JobToken,
    },
    Tested {
        record: BrakeTestId,
        done: JobToken,
    },
    Ready {
        outbound: ServiceRun,
        release: BrakeReadinessRef,
    },
    LocalStarted {
        job: JobId,
        plan: LocalWorkPlanRef,
    },
    /// Both physical completions and unsuccessful attempts count in service
    /// accounting. A customer exception is recorded separately from a notice.
    IndustryAttempt {
        at: EventKey,
        plan: LocalWorkPlanRef,
        step: u16,
        done: JobToken,
        action: YardEventKind,
        car: EntityKey,
        customer: ShipperSiteId,
        attempt: ServiceWindowId,
        track: TrackId,
        held: Option<WaitCause>,
        interswitch: Option<CarPhaseKind>,
    },
    PlacementNoticeIssued {
        notice: PlacementNoticeId,
    },
    Handoff {
        attempt: HandoffAttemptId,
        state: HandoffState,
    },
    Documented {
        attempt: HandoffAttemptId,
        car: EntityKey,
        lineage: HandoffLineageId,
        evidence: EvidenceRef,
    },
    /// The kernel checks current custody and commits its interval and usage.
    CustodyDue {
        attempt: HandoffAttemptId,
        car: EntityKey,
        lineage: HandoffLineageId,
        from: RailroadId,
        to: RailroadId,
        on: CustodyOn,
        at: EventKey,
    },
    /// Private disposition only, never an actor report.
    Superseded {
        done: JobToken,
    },
    /// Private disposition only, never an actor report.
    AlreadyCommitted {
        done: JobToken,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum YardFault {
    UnknownTrack(TrackId),
    OverCapacity { track: TrackId, by_mm: u64 },
    MissingReservation { train: EntityKey },
    UnissuedToken { token: JobToken },
    WrongPhase(Phase),
    UnresolvedPlan(LocalWorkPlanRef),
    InvalidStep { plan: LocalWorkPlanRef, step: u16 },
    InvalidNotice(PlacementNoticeId),
    InvalidHandoff(HandoffAttemptId),
    CustomsHeld { car: EntityKey, hold: CustomsHoldId },
    InvalidConsist { train: EntityKey },
    InvalidCar { car: EntityKey },
    BlockedCut { track: TrackId, blocking: EntityKey },
    InvalidOrder(CutId),
    LeadUnavailable(LeadId),
    ServerUnavailable(ServerRole),
    MissingClaim(TrackId),
    StaleOverflow(TrackId),
    BoardingClosed(BlockId),
    MissingBrakeEvidence,
    InvalidTiming,
    LimitExceeded,
    InvalidState,
}

#[cfg(test)]
mod tests;
