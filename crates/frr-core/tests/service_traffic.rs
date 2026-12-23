use frr_core::{
    Digest,
    key::{
        BlockId, EntityKey, EntityKind, EntityKindRegistry, EventKey, GrantId, HandoffAttemptId,
        HandoffLineageId, LawVersionId, LeadId, Phase, ShipmentId, ShipperSiteId, TrackEnd,
        TrackId,
    },
    money::Jurisdiction,
    rng::RangeSpec,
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
fn block_track_rejects_empty_interval() {
    let refused = Err(ServiceError::InvalidField("block track interval"));
    for (from, to) in [(20, 20), (20, 15)] {
        assert_eq!(assignment(from, to, None), refused, "{from}..{to}");
    }
    let mut bytes = assignment(10, 20, None).unwrap().to_bytes();
    bytes[16..24].copy_from_slice(&10_i64.to_be_bytes());
    assert_eq!(BlockTrackAssignment::from_bytes(&bytes), refused);
}

#[test]
fn block_track_cutoff_inside_interval() {
    let refused = Err(ServiceError::InvalidField("block track cutoff"));
    for cutoff in [9, 20] {
        assert_eq!(assignment(10, 20, Some(cutoff)), refused, "{cutoff}");
    }
    let value = assignment(10, 20, Some(10)).unwrap();
    let mut bytes = value.to_bytes();
    assert_eq!(BlockTrackAssignment::from_bytes(&bytes), Ok(value));
    let cutoff_start = bytes.len() - 8;
    bytes[cutoff_start..].copy_from_slice(&20_i64.to_be_bytes());
    assert_eq!(BlockTrackAssignment::from_bytes(&bytes), refused);
}

fn event(target: EntityKey) -> EventKey {
    EventKey {
        t: Tick::new(100),
        round: 0,
        phase: Phase::Exogenous,
        origin: key(1, 1),
        target,
        oseq: 7,
    }
}

fn border_input() -> BorderInput {
    BorderInput {
        body: BorderInputBody::FiscalDocument {
            shipment: ShipmentId::new_checked(75),
            shipment_rev: 10,
            evidence: evidence(),
        },
        issued_at: Tick::new(150),
        issuer: CustomsAuthority::MxCustoms,
        jurisdiction: Jurisdiction::Mx,
        anchor: EvidenceRef {
            id: EvidenceId::new(31),
            version: 4,
        },
    }
}

fn customs_hold() -> CustomsHold {
    let car = key(3, 6);
    CustomsHold {
        id: CustomsHoldId::new(56),
        car,
        crossing: BorderCrossingId::new(53),
        jurisdiction: Jurisdiction::Ca,
        shipment_rev: 7,
        opened_by: event(car),
        disposition: Some(BorderDispositionId::new(8)),
        expected_end: Some(Tick::new(900)),
    }
}

fn param(id: u32, version: u32) -> ParamRef {
    ParamRef {
        id: ParamId::new(id),
        version,
    }
}

/// Encodes, decodes and encodes again. A value cut short anywhere, or with a byte too many, is refused.
macro_rules! round_trips {
    ($($ty:ident: $value:expr),+ $(,)?) => {$(
        let value: $ty = $value;
        let bytes = value.to_bytes();
        let back = <$ty>::from_bytes(&bytes).unwrap();
        assert_eq!(back, value, stringify!($ty));
        assert_eq!(back.to_bytes(), bytes, stringify!($ty));
        for cut in 0..bytes.len() {
            assert!(<$ty>::from_bytes(&bytes[..cut]).is_err(), "{} cut to {cut}", stringify!($ty));
        }
        let longer = [&bytes[..], &[0]].concat();
        assert_eq!(<$ty>::from_bytes(&longer), Err(ServiceError::TrailingBytes));
        eprintln!("{} round-trips in {} bytes", stringify!($ty), bytes.len());
    )+}
}

/// One value of each type. `variant_order_golden` and the border test above take every variant of the enums.
#[test]
fn round_trip_additions() {
    let car = key(3, 9);
    let profile = RuleProfileRef::new(Digest::hash(b"release profile"));
    round_trips! {
        CarPhaseKind: CarPhaseKind::Conditioning,
        WaitCause: WaitCause::CustomsHold { hold: CustomsHoldId::new(6) },
        PlacementKind: PlacementKind::Constructive,
        ConstructiveCause: ConstructiveCause::Registered(11),
        PlacementNotice: placement_notice(car),
        MechanicalDisposition: MechanicalDisposition::RepairOnly,
        MechanicalDispositionRecord: repair_only(car),
        HandoffState: HandoffState::Acknowledged { reservation: None, cutoff: Tick::new(5) },
        HandoffRefusal: HandoffRefusal::CustomsHeld { hold: CustomsHoldId::new(6) },
        CustodyOn: CustodyOn::ConfirmedReceipt,
        BorderCrossingId: BorderCrossingId::new(53),
        BorderFilingId: BorderFilingId::new(9),
        BorderDispositionId: BorderDispositionId::new(8),
        CustomsHoldId: CustomsHoldId::new(56),
        CustomsAuthority: CustomsAuthority::UsCensus,
        CustomsStep: CustomsStep::Release,
        CustomsDisposition: CustomsDisposition::Referred,
        BorderInput: border_input(),
        BorderInputBody: border_input().body,
        CustomsHold: customs_hold(),
        CustomsHold: CustomsHold { disposition: None, expected_end: None, ..customs_hold() },
        ParamId: ParamId::new(12),
        ParamRef: param(12, 3),
        RuleProfileRef: profile,
        BorderScript: BorderScript {
            inputs: vec![(Tick::new(160), border_input()), (Tick::new(160), border_input())],
            timing: vec![
                (param(1, 1), RangeSpec::Uniform { lo: -5, hi: 5 }),
                (param(2, 1), RangeSpec::LogUniform { lo: 1, hi: 900 }),
                (param(3, 9), RangeSpec::Discrete(vec![30, -1, 30])),
            ],
            release_profile: Some(profile),
        },
        BorderScript: BorderScript { inputs: vec![], timing: vec![], release_profile: None },
        AssignmentPurpose: AssignmentPurpose::Rehandle { moves: 4 },
        TrackFormulation: TrackFormulation::OneBlockPerTrackConcurrent,
        BlockTrackAssignment: assignment(10, 20, Some(19)).unwrap(),
    }
}

/// The bytes are written out by hand, so a field moved in a struct or its codec shows.
#[test]
fn border_values_have_pinned_bytes() {
    let input = [
        // body: FiscalDocument, shipment, shipment_rev, evidence
        &[3_u8][..],
        &75_u64.to_be_bytes(),
        &10_u32.to_be_bytes(),
        &9_u32.to_be_bytes(),
        &2_u32.to_be_bytes(),
        // issued_at, issuer MxCustoms, jurisdiction Mx, anchor
        &150_i64.to_be_bytes(),
        &[3],
        &[2],
        &31_u32.to_be_bytes(),
        &4_u32.to_be_bytes(),
    ]
    .concat();
    assert_eq!(border_input().to_bytes(), input);

    let hold = customs_hold();
    let expected = [
        // id, car, crossing, jurisdiction Ca, shipment_rev, opened_by
        &56_u32.to_be_bytes()[..],
        &hold.car.to_bytes(),
        &53_u32.to_be_bytes(),
        &[1],
        &7_u32.to_be_bytes(),
        &hold.opened_by.to_bytes(),
        // disposition and expected_end, both present
        &[1],
        &8_u32.to_be_bytes(),
        &[1],
        &900_i64.to_be_bytes(),
    ]
    .concat();
    assert_eq!(hold.to_bytes(), expected);

    let profile = Digest::hash(b"release profile");
    let script = BorderScript {
        inputs: vec![(Tick::new(160), border_input())],
        timing: vec![(param(12, 3), RangeSpec::Discrete(vec![-1]))],
        release_profile: Some(RuleProfileRef::new(profile)),
    };
    let expected = [
        &1_u64.to_be_bytes()[..],
        &160_i64.to_be_bytes(),
        &input,
        // one range: param, Discrete with one value
        &1_u64.to_be_bytes(),
        &12_u32.to_be_bytes(),
        &3_u32.to_be_bytes(),
        &[2],
        &1_u64.to_be_bytes(),
        &(-1_i64).to_be_bytes(),
        &[1],
        profile.as_bytes(),
    ]
    .concat();
    assert_eq!(script.to_bytes(), expected);
}

#[test]
fn border_values_refuse_unknown_tags() {
    let mut bytes = border_input().to_bytes();
    let jurisdiction = bytes.len() - 9;
    assert_eq!(bytes[jurisdiction], 2);
    bytes[jurisdiction] = 3;
    assert_eq!(
        BorderInput::from_bytes(&bytes),
        Err(ServiceError::InvalidTag("Jurisdiction", 3))
    );
    // No inputs, one range for param 0, and a range kind that doesn't exist.
    let script = [
        &0_u64.to_be_bytes()[..],
        &1_u64.to_be_bytes(),
        &[0; 8],
        &[3],
        &[0; 17],
    ]
    .concat();
    assert_eq!(
        BorderScript::from_bytes(&script),
        Err(ServiceError::InvalidTag("RangeSpec", 3))
    );
}

fn repair_only(car: EntityKey) -> MechanicalDispositionRecord {
    let at = event(car);
    MechanicalDispositionRecord {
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
    }
}

fn placement_notice(car: EntityKey) -> PlacementNotice {
    PlacementNotice {
        id: PlacementNoticeId::new(2),
        car,
        customer: ShipperSiteId::new_checked(3),
        attempt: ServiceWindowId::new(11),
        physical_at: TrackId::new_checked(99),
        cause: ConstructiveCause::CustomerCannotReceive,
        at: Tick::new(100),
        evidence: evidence(),
        rule: DemurrageRuleRef {
            id: DemurrageRuleId::new(31),
            version: 8,
        },
    }
}

#[test]
fn repair_only_keeps_custody_fields() {
    let car = key(3, 9);
    let record = repair_only(car);
    let back = MechanicalDispositionRecord::from_bytes(&record.to_bytes()).unwrap();
    assert_eq!(back.disposition, MechanicalDisposition::RepairOnly);
    assert_eq!((back.case, back.rule), (record.case, record.rule));
    assert_eq!(back.evidence, record.evidence);
    assert_eq!(back.supersedes, record.supersedes);
    // A placement notice for the same car is a separate fact, with its own evidence and rule.
    let notice = placement_notice(car);
    assert_eq!(PlacementNotice::from_bytes(&notice.to_bytes()), Ok(notice));
}
