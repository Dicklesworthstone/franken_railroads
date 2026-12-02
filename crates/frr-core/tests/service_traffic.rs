use frr_core::{
    key::{
        BlockId, EntityKey, EntityKind, EntityKindRegistry, EventKey, GrantId, HandoffAttemptId,
        HandoffLineageId, LawVersionId, LeadId, Phase, ShipmentId, ShipperSiteId, TrackEnd,
        TrackId,
    },
    service::*,
    time::Tick,
};

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    let kind = EntityKind::new_checked(kind, registry).unwrap();
    EntityKey::new_checked(kind, serial).unwrap()
}

macro_rules! variants {
    ($ty:ty; $($value:expr),+ $(,)?) => {{
        let variants = [$($value),+];
        for (index, value) in variants.into_iter().enumerate() {
            let bytes = value.to_bytes();
            assert_eq!(usize::from(bytes[0]), index, "{} variant {value:?}", stringify!($ty));
            assert_eq!(<$ty>::from_bytes(&bytes), Ok(value));
            let mut trailing = bytes;
            trailing.push(0);
            assert!(<$ty>::from_bytes(&trailing).is_err());
        }
        assert!(<$ty>::from_bytes(&[255]).is_err());
    }}
}

#[test]
fn variant_order_golden() {
    use CarPhaseKind::*;
    variants!(CarPhaseKind; EmptyAvailable, EmptyAssigned, EmptyInTransit, Placed, Loading,
        ReleasedLoaded, InTerminal, OnTrain, InterchangePending, Unloading, ReleasedEmpty, Stored, Conditioning);
    use WaitCause::*;
    variants!(WaitCause; AwaitingClassification, AwaitingBlock { connection: ConnId::new(50), missed: true },
        AwaitingCrew, AwaitingPower, AwaitingLocal, CustomerTrackFull, InterchangeRefused,
        BadOrdered, Outage, HeldByPlan, CustomsHold { hold: CustomsHoldId::new(6) });
    let at = Tick::new(150);
    let hold = CustomsHoldId::new(56);
    variants!(HandoffRefusal; HandoffRefusal::ReceivingCapacity, HandoffRefusal::Eligibility,
        HandoffRefusal::Embargo, HandoffRefusal::CustomsHeld { hold });
    variants!(HandoffState; HandoffState::Offered { attempt: HandoffAttemptId::new_checked(44),
        lineages: vec![HandoffLineageId::new_checked(10), HandoffLineageId::new_checked(11)], cutoff: at },
        HandoffState::Acknowledged { reservation: Some(GrantId::new_checked(44)), cutoff: at },
        HandoffState::Delivered { at }, HandoffState::Received { at },
        HandoffState::Refused { cause: HandoffRefusal::CustomsHeld { hold }, at }, HandoffState::Expired { at });
    variants!(CustodyOn; CustodyOn::PhysicalDelivery, CustodyOn::ConfirmedReceipt, CustodyOn::DeliveryWithDocumentation);
    variants!(MechanicalDisposition; MechanicalDisposition::InService, MechanicalDisposition::Held, MechanicalDisposition::RepairOnly, MechanicalDisposition::Unresolved);
    variants!(PlacementKind; PlacementKind::Actual, PlacementKind::Constructive);
    variants!(ConstructiveCause; ConstructiveCause::CustomerCannotReceive, ConstructiveCause::CustomerInstruction, ConstructiveCause::Registered(11));
    variants!(AssignmentPurpose; AssignmentPurpose::Classify, AssignmentPurpose::Assemble, AssignmentPurpose::Stage { pass: 1 }, AssignmentPurpose::Rehandle { moves: 4 });
    variants!(TrackFormulation; TrackFormulation::Dated, TrackFormulation::OneBlockPerTrackConcurrent);
    variants!(CustomsAuthority; CustomsAuthority::Cbsa, CustomsAuthority::UsCbp, CustomsAuthority::UsCensus, CustomsAuthority::MxCustoms);
    variants!(CustomsStep; CustomsStep::AdvanceInfo, CustomsStep::ExportFiling, CustomsStep::ArrivalReport, CustomsStep::Release);
    variants!(CustomsDisposition; CustomsDisposition::Held, CustomsDisposition::Referred, CustomsDisposition::Released, CustomsDisposition::EligibleOnward);
}

fn evidence() -> EvidenceRef {
    EvidenceRef {
        id: EvidenceId::new(9),
        version: 2,
    }
}

#[test]
fn border_events_keep_car_rosters_and_shipment_revisions() {
    let filing = BorderFilingId::new(9);
    let shipment = ShipmentId::new_checked(75);
    let cars = vec![key(3, 6), key(3, 2)];
    variants!(BorderInputBody;
        BorderInputBody::FilingReceived { filing, shipment, shipment_rev: 7, cars: cars.clone(),
            step: CustomsStep::ExportFiling, presented: Some(evidence()) },
        BorderInputBody::PhysicalArrival { crossing: BorderCrossingId::new(53), train: key(2, 5), cars: cars.clone() },
        BorderInputBody::Disposition { id: BorderDispositionId::new(8), filing, shipment_rev: 8, cars,
            kind: CustomsDisposition::EligibleOnward, supersedes: Some(BorderDispositionId::new(7)) },
        BorderInputBody::FiscalDocument { shipment, shipment_rev: 10, evidence: evidence() });
}

fn assignment(
    from: i64,
    to: i64,
    cutoff: Option<i64>,
) -> Result<BlockTrackAssignment, ServiceError> {
    BlockTrackAssignment::new(
        BlockId::new_checked(1),
        TrackId::new_checked(2),
        Tick::new(from),
        Tick::new(to),
        AssignmentPurpose::Classify,
        TrackEnd::B,
        LeadId::new_checked(3),
        cutoff.map(Tick::new),
    )
}

#[test]
fn block_track_rejects_empty_interval_and_checks_cutoff_on_decode() {
    for (from, to, cutoff) in [
        (20, 20, None),
        (20, 15, None),
        (10, 20, Some(9)),
        (10, 20, Some(20)),
    ] {
        assert!(assignment(from, to, cutoff).is_err());
    }
    let value = assignment(10, 20, Some(10)).unwrap();
    let mut bytes = value.to_bytes();
    assert_eq!(BlockTrackAssignment::from_bytes(&bytes), Ok(value));
    let cutoff_start = bytes.len() - 8;
    bytes[cutoff_start..].copy_from_slice(&20_i64.to_be_bytes());
    assert!(BlockTrackAssignment::from_bytes(&bytes).is_err());
    let mut bytes = assignment(10, 20, None).unwrap().to_bytes();
    bytes[16..24].copy_from_slice(&10_i64.to_be_bytes());
    assert!(BlockTrackAssignment::from_bytes(&bytes).is_err());
}

#[test]
fn repair_only_keeps_case_evidence_and_superseded_event_independent_of_placement() {
    let car = key(3, 9);
    let at = EventKey {
        t: Tick::new(100),
        round: 0,
        phase: Phase::Exogenous,
        origin: key(1, 1),
        target: car,
        oseq: 7,
    };
    let record = MechanicalDispositionRecord {
        car,
        disposition: MechanicalDisposition::RepairOnly,
        case: MechanicalCaseRef {
            id: MechanicalCaseId::new(16),
            version: 4,
        },
        rule: LawVersionId::new_checked(27),
        at,
        evidence: evidence(),
        supersedes: Some(EventKey {
            t: Tick::new(66),
            ..at
        }),
    };
    assert_eq!(
        MechanicalDispositionRecord::from_bytes(&record.to_bytes()),
        Ok(record)
    );
    let notice = PlacementNotice {
        id: PlacementNoticeId::new(2),
        car,
        customer: ShipperSiteId::new_checked(3),
        attempt: ServiceWindowId::new(11),
        physical_at: TrackId::new_checked(99),
        cause: ConstructiveCause::CustomerCannotReceive,
        at: at.t,
        evidence: evidence(),
        rule: DemurrageRuleRef {
            id: DemurrageRuleId::new(31),
            version: 8,
        },
    };
    assert_eq!(PlacementNotice::from_bytes(&notice.to_bytes()), Ok(notice));
}
