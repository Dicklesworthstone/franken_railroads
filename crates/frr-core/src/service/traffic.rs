//! Physical phase, mechanical disposition and placement remain separate facts.

use super::{ServiceError, Wire, wire};
use crate::{
    Digest,
    key::{
        BlockId, EntityKey, EventKey, GrantId, HandoffAttemptId, HandoffLineageId, LawVersionId,
        LeadId, ShipmentId, ShipperSiteId, TrackEnd, TrackId,
    },
    money::Jurisdiction,
    rng::RangeSpec,
    time::Tick,
};

scalar!(ConnId, u32);
scalar!(CustomsHoldId, u32);
scalar!(PlacementNoticeId, u32);
scalar!(ServiceWindowId, u32);
scalar!(MechanicalCaseId, u32);
scalar!(EvidenceId, u32);
scalar!(DemurrageRuleId, u32);

macro_rules! versioned_ref {
    ($name:ident, $id:ty) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name {
            pub id: $id,
            pub version: u32,
        }
        fields!($name { id, version });
    };
}
versioned_ref!(MechanicalCaseRef, MechanicalCaseId);
versioned_ref!(EvidenceRef, EvidenceId);
versioned_ref!(DemurrageRuleRef, DemurrageRuleId);

tagged_enum!(CarPhaseKind {
    0 => EmptyAvailable, 1 => EmptyAssigned, 2 => EmptyInTransit, 3 => Placed,
    4 => Loading, 5 => ReleasedLoaded, 6 => InTerminal, 7 => OnTrain,
    8 => InterchangePending, 9 => Unloading, 10 => ReleasedEmpty, 11 => Stored,
    12 => Conditioning,
});
tagged_enum!(WaitCause {
    0 => AwaitingClassification, 1 => AwaitingBlock { connection: ConnId, missed: bool },
    2 => AwaitingCrew, 3 => AwaitingPower, 4 => AwaitingLocal, 5 => CustomerTrackFull,
    6 => InterchangeRefused, 7 => BadOrdered, 8 => Outage, 9 => HeldByPlan,
    10 => CustomsHold { hold: CustomsHoldId },
});
tagged_enum!(PlacementKind { 0 => Actual, 1 => Constructive });

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ConstructiveCause {
    CustomerCannotReceive,
    CustomerInstruction,
    Registered(u16),
}
impl Wire for ConstructiveCause {
    fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::CustomerCannotReceive => out.push(0),
            Self::CustomerInstruction => out.push(1),
            Self::Registered(code) => {
                out.push(2);
                code.write(out);
            }
        }
    }
    fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
        match u8::read(input)? {
            0 => Ok(Self::CustomerCannotReceive),
            1 => Ok(Self::CustomerInstruction),
            2 => Ok(Self::Registered(u16::read(input)?)),
            tag => Err(ServiceError::InvalidTag("ConstructiveCause", tag)),
        }
    }
}
codec!(ConstructiveCause);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacementNotice {
    pub id: PlacementNoticeId,
    pub car: EntityKey,
    pub customer: ShipperSiteId,
    pub attempt: ServiceWindowId,
    pub physical_at: TrackId,
    pub cause: ConstructiveCause,
    pub at: Tick,
    pub evidence: EvidenceRef,
    pub rule: DemurrageRuleRef,
}
fields!(PlacementNotice {
    id,
    car,
    customer,
    attempt,
    physical_at,
    cause,
    at,
    evidence,
    rule
});

tagged_enum!(MechanicalDisposition { 0 => InService, 1 => Held, 2 => RepairOnly, 3 => Unresolved });
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MechanicalDispositionRecord {
    pub car: EntityKey,
    pub disposition: MechanicalDisposition,
    pub case: MechanicalCaseRef,
    pub rule: LawVersionId,
    pub at: EventKey,
    pub evidence: EvidenceRef,
    pub supersedes: Option<EventKey>,
}
fields!(MechanicalDispositionRecord {
    car,
    disposition,
    case,
    rule,
    at,
    evidence,
    supersedes
});

tagged_enum!(HandoffRefusal {
    0 => ReceivingCapacity, 1 => Eligibility, 2 => Embargo, 3 => CustomsHeld { hold: CustomsHoldId }
});
tagged_enum!(HandoffState {
    0 => Offered { attempt: HandoffAttemptId, lineages: Vec<HandoffLineageId>, cutoff: Tick },
    1 => Acknowledged { reservation: Option<GrantId>, cutoff: Tick },
    2 => Delivered { at: Tick }, 3 => Received { at: Tick },
    4 => Refused { cause: HandoffRefusal, at: Tick }, 5 => Expired { at: Tick },
});
tagged_enum!(CustodyOn { 0 => PhysicalDelivery, 1 => ConfirmedReceipt, 2 => DeliveryWithDocumentation });

tagged_enum!(AssignmentPurpose {
    0 => Classify, 1 => Assemble, 2 => Stage { pass: u8 }, 3 => Rehandle { moves: u16 },
});
tagged_enum!(TrackFormulation { 0 => Dated, 1 => OneBlockPerTrackConcurrent });

/// A dated use of one yard track. Both planning and replay check its cutoff
/// against the half-open occupancy interval.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockTrackAssignment {
    pub block: BlockId,
    pub track: TrackId,
    from: Tick,
    to: Tick,
    pub purpose: AssignmentPurpose,
    pub access: TrackEnd,
    pub lead: LeadId,
    cutoff: Option<Tick>,
}
impl BlockTrackAssignment {
    #[allow(clippy::too_many_arguments)] // Field order follows the plan's dated record.
    pub fn new(
        block: BlockId,
        track: TrackId,
        from: Tick,
        to: Tick,
        purpose: AssignmentPurpose,
        access: TrackEnd,
        lead: LeadId,
        cutoff: Option<Tick>,
    ) -> Result<Self, ServiceError> {
        if from >= to {
            return Err(ServiceError::InvalidField("block track interval"));
        }
        if cutoff.is_some_and(|c| c < from || c >= to) {
            return Err(ServiceError::InvalidField("block track cutoff"));
        }
        Ok(Self {
            block,
            track,
            from,
            to,
            purpose,
            access,
            lead,
            cutoff,
        })
    }
    pub const fn from(&self) -> Tick {
        self.from
    }
    pub const fn to(&self) -> Tick {
        self.to
    }
    pub const fn cutoff(&self) -> Option<Tick> {
        self.cutoff
    }
}
impl Wire for BlockTrackAssignment {
    fn write(&self, out: &mut Vec<u8>) {
        self.block.write(out);
        self.track.write(out);
        self.from.write(out);
        self.to.write(out);
        self.purpose.write(out);
        self.access.write(out);
        self.lead.write(out);
        self.cutoff.write(out);
    }
    fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
        Self::new(
            BlockId::read(input)?,
            TrackId::read(input)?,
            Tick::read(input)?,
            Tick::read(input)?,
            AssignmentPurpose::read(input)?,
            TrackEnd::read(input)?,
            LeadId::read(input)?,
            Option::read(input)?,
        )
    }
}
codec!(BlockTrackAssignment);

// A border facility can be crossed without an inter-carrier handoff.
scalar!(BorderCrossingId, u32);
scalar!(BorderFilingId, u32);
scalar!(BorderDispositionId, u32);
tagged_enum!(CustomsAuthority { 0 => Cbsa, 1 => UsCbp, 2 => UsCensus, 3 => MxCustoms });
tagged_enum!(CustomsStep { 0 => AdvanceInfo, 1 => ExportFiling, 2 => ArrivalReport, 3 => Release });
tagged_enum!(CustomsDisposition { 0 => Held, 1 => Referred, 2 => Released, 3 => EligibleOnward });
tagged_enum!(BorderInputBody {
    0 => FilingReceived { filing: BorderFilingId, shipment: ShipmentId, shipment_rev: u32,
        cars: Vec<EntityKey>, step: CustomsStep, presented: Option<EvidenceRef> },
    1 => PhysicalArrival { crossing: BorderCrossingId, train: EntityKey, cars: Vec<EntityKey> },
    2 => Disposition { id: BorderDispositionId, filing: BorderFilingId, shipment_rev: u32,
        cars: Vec<EntityKey>, kind: CustomsDisposition, supersedes: Option<BorderDispositionId> },
    3 => FiscalDocument { shipment: ShipmentId, shipment_rev: u32, evidence: EvidenceRef }
});

/// One filing, arrival or ruling as it was delivered (§16.9). `anchor` is the evidence of its delivery.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BorderInput {
    pub body: BorderInputBody,
    pub issued_at: Tick,
    pub issuer: CustomsAuthority,
    pub jurisdiction: Jurisdiction,
    pub anchor: EvidenceRef,
}
fields!(BorderInput {
    body,
    issued_at,
    issuer,
    jurisdiction,
    anchor
});

/// One car held at a crossing under one jurisdiction. The kernel opens and closes holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomsHold {
    pub id: CustomsHoldId,
    pub car: EntityKey,
    pub crossing: BorderCrossingId,
    pub jurisdiction: Jurisdiction,
    pub shipment_rev: u32,
    pub opened_by: EventKey,
    pub disposition: Option<BorderDispositionId>,
    /// A forecast. It never releases the car.
    pub expected_end: Option<Tick>,
}
fields!(CustomsHold {
    id,
    car,
    crossing,
    jurisdiction,
    shipment_rev,
    opened_by,
    disposition,
    expected_end
});

// The content address of a customs release profile. Rule Book owns the profile's rows.
scalar!(RuleProfileRef, Digest);

// The plan names `ParamRef` without defining it. This is the `(id, version)` shape §15.3 gives every `*Ref`.
scalar!(ParamId, u32);
versioned_ref!(ParamRef, ParamId);

/// A scenario's border inputs with their arrival ticks, and the ranges their delays are drawn from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BorderScript {
    pub inputs: Vec<(Tick, BorderInput)>,
    pub timing: Vec<(ParamRef, RangeSpec)>,
    /// With `None`, only the rules keyed by law apply. It never means that a car is released by default.
    pub release_profile: Option<RuleProfileRef>,
}
fields!(BorderScript {
    inputs,
    timing,
    release_profile
});
