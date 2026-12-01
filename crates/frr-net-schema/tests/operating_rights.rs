use std::collections::BTreeSet;

use frr_core::{
    ContentHash,
    ids::ScenarioEpochId,
    key::RailroadId,
    quantity::Mm,
    time::{Tick, TickInterval},
};
use frr_net_schema::{GeometryVersionId, LinkVersionRef, SpanRef, TrackSlot, rights::*};

fn railroad(id: u32) -> RailroadId {
    RailroadId::new_checked(id)
}
fn window(start: i64, end: i64) -> TickInterval {
    TickInterval::new(Tick::new(start), Tick::new(end)).unwrap()
}
fn endpoints(origin: u128, destination: u128) -> EndpointPair {
    EndpointPair {
        origin: FacilityId::new(origin),
        destination: FacilityId::new(destination),
    }
}

// Recorded fixture IDs are decoded, not derived from geometry or content.
fn span(link: u128) -> DirectedSpan {
    let mut bytes = b"frr.net.span.v1\0".to_vec();
    bytes.extend_from_slice(&link.to_be_bytes());
    bytes.extend_from_slice(&[2; 32]);
    bytes.push(0); // linear measure
    bytes.extend_from_slice(&0_u64.to_be_bytes());
    bytes.extend_from_slice(&1_000_u64.to_be_bytes());
    bytes.extend_from_slice(&[1, 1]); // Main(1)
    DirectedSpan {
        span: SpanRef::from_bytes(&bytes).unwrap(),
        direction: TravelDirection::Increasing,
    }
}

fn permission_spec() -> PermissionSpec {
    PermissionSpec {
        id: RightId::new(1),
        kind: OperatingRightKind::DirectOperation,
        operating_carrier: railroad(7),
        commercial_carrier: None,
        route: vec![span(1), span(2), span(3)],
        actions: BTreeSet::from([
            OperatingAction::Transit,
            OperatingAction::Pickup,
            OperatingAction::Setout,
        ]),
        traffic: BTreeSet::from(["grain".to_owned()]),
        valid: window(-10, 100),
        endpoint_constraints: vec![
            EndpointConstraint {
                basis: EndpointBasis::OperatingLeg,
                endpoints: endpoints(1, 2),
            },
            EndpointConstraint {
                basis: EndpointBasis::Shipment,
                endpoints: endpoints(10, 20),
            },
        ],
        evidence: ScenarioRightsEvidence {
            declaration: ContentHash::from_bytes([3; 32]),
            epoch: ScenarioEpochId::from_bytes(&[4; 32]).unwrap(),
        },
    }
}
fn leg_spec() -> LegSpec {
    LegSpec {
        id: OperatingLegId::new(9),
        operating_carrier: railroad(7),
        commercial_carrier: None,
        route: vec![span(1), span(2), span(3)],
        action: OperatingAction::Transit,
        traffic: "grain".into(),
        window: window(0, 30),
        leg_endpoints: Some(endpoints(1, 2)),
        shipment_endpoints: Some(endpoints(10, 20)),
    }
}
fn leg(spec: LegSpec, permission: PermissionSpec) -> OperatingLeg {
    OperatingLeg::new(spec, OperatingPermission::new(permission).unwrap()).unwrap()
}
fn request(leg: &OperatingLeg) -> AdmissionRequest<'_> {
    let spec = leg.spec();
    AdmissionRequest {
        position: 0,
        route: &spec.route,
        operating_carrier: spec.operating_carrier,
        commercial_carrier: spec.commercial_carrier,
        action: spec.action,
        traffic: &spec.traffic,
        window: spec.window,
        epoch: leg.permission().spec().evidence.epoch,
        leg_endpoints: spec.leg_endpoints,
        shipment_endpoints: spec.shipment_endpoints,
    }
}

#[test]
fn same_track_supports_tenant_trackage_and_host_haulage_with_the_same_contract() {
    let mut trackage = permission_spec();
    trackage.kind = OperatingRightKind::Trackage {
        scope: TrScope::Overhead,
    };
    trackage.commercial_carrier = Some(railroad(7));
    let mut tenant_spec = leg_spec();
    tenant_spec.commercial_carrier = Some(railroad(7));
    let tenant = leg(tenant_spec.clone(), trackage);
    let admitted_tenant = tenant.admit(request(&tenant)).unwrap();

    let mut haulage = permission_spec();
    haulage.kind = OperatingRightKind::Haulage;
    haulage.operating_carrier = railroad(11);
    haulage.commercial_carrier = Some(railroad(7));
    let mut host_spec = tenant_spec;
    host_spec.operating_carrier = railroad(11);
    let host = leg(host_spec, haulage);
    let admitted_host = host.admit(request(&host)).unwrap();
    assert_eq!(
        tenant.spec().route,
        host.spec().route,
        "physical geometry is unchanged"
    );
    assert_eq!(admitted_tenant.operating_carrier, railroad(7));
    assert_eq!(admitted_host.operating_carrier, railroad(11));
    assert_eq!(
        admitted_tenant.commercial_carrier,
        admitted_host.commercial_carrier
    );
    let mut confused = request(&host);
    confused.operating_carrier = railroad(7);
    let finding = host.admit(confused).unwrap_err();
    assert_eq!(finding.predicate, RightsPredicate::OperatingCarrier);
    assert_eq!(finding.capable_carrier, Some(railroad(11)));
    assert_ne!(
        tenant.digest(),
        host.digest(),
        "cost-owner swap changes replay input"
    );
}

#[test]
fn overhead_transit_passes_but_local_service_needs_local_scope() {
    for action in [OperatingAction::Pickup, OperatingAction::Setout] {
        let mut permission = permission_spec();
        permission.kind = OperatingRightKind::Trackage {
            scope: TrScope::Overhead,
        };
        let transit = leg(leg_spec(), permission.clone());
        assert!(transit.admit(request(&transit)).is_ok());
        let mut spec = leg_spec();
        spec.action = action;
        let overhead = leg(spec.clone(), permission.clone());
        let finding = overhead.admit(request(&overhead)).unwrap_err();
        assert_eq!(
            (finding.predicate, finding.state),
            (RightsPredicate::LocalScope, PermissionState::OutsideScope)
        );
        permission.kind = OperatingRightKind::Trackage {
            scope: TrScope::Unspecified,
        };
        let unknown = leg(spec.clone(), permission.clone());
        assert_eq!(
            unknown.admit(request(&unknown)).unwrap_err().state,
            PermissionState::Unresolved
        );
        permission.kind = OperatingRightKind::Trackage {
            scope: TrScope::Local,
        };
        let local = leg(spec, permission);
        assert!(local.admit(request(&local)).is_ok());
    }
}

#[test]
fn continuation_cannot_skip_a_middle_span_reverse_or_change_geometry_or_track() {
    let issued = leg(leg_spec(), permission_spec());
    let mut current = request(&issued);
    current.position = 1;
    current.route = &issued.spec().route[1..2];
    current.window = window(10, 30);
    assert!(
        issued.admit(current).is_ok(),
        "ordered middle continuation is admitted"
    );

    let skipped = [span(3)];
    current.route = &skipped;
    assert_eq!(
        issued.admit(current).unwrap_err().predicate,
        RightsPredicate::Span
    );
    let mut changed = [span(2)];
    changed[0].direction = TravelDirection::Decreasing;
    current.route = &changed;
    assert_eq!(
        issued.admit(current).unwrap_err().predicate,
        RightsPredicate::Direction
    );
    let mut geometry = [span(2)];
    let reference = geometry[0].span.link();
    geometry[0].span = SpanRef::linear(
        LinkVersionRef {
            geometry_version: GeometryVersionId::new(ContentHash::from_bytes([8; 32])),
            ..reference
        },
        Mm::ZERO,
        Mm::new(1_000),
        TrackSlot::Main(1),
    )
    .unwrap();
    current.route = &geometry;
    assert_eq!(
        issued.admit(current).unwrap_err().predicate,
        RightsPredicate::Span
    );
    let other_track = [DirectedSpan {
        span: SpanRef::linear(reference, Mm::ZERO, Mm::new(1_000), TrackSlot::Main(2)).unwrap(),
        ..span(2)
    }];
    current.route = &other_track;
    assert_eq!(
        issued.admit(current).unwrap_err().predicate,
        RightsPredicate::Span
    );

    current.position = usize::MAX;
    assert_eq!(
        issued.admit(current).unwrap_err().predicate,
        RightsPredicate::Continuation
    );
    let mut broken_permission = permission_spec();
    broken_permission.route.swap(1, 2);
    let broken = leg(leg_spec(), broken_permission);
    let mut first = request(&broken);
    first.route = &broken.spec().route[..1];
    assert!(
        broken.admit(first).is_err(),
        "grant of the first unit cannot hide a broken later permission"
    );
}

#[test]
fn whole_leg_interval_is_required_and_expiry_is_half_open_at_actual_entry() {
    let mut permission = permission_spec();
    permission.valid = window(0, 20);
    let crosses_expiry = leg(leg_spec(), permission.clone());
    let mut first = request(&crosses_expiry);
    first.route = &crosses_expiry.spec().route[..1];
    first.window = window(0, 5);
    assert_eq!(
        crosses_expiry.admit(first).unwrap_err().predicate,
        RightsPredicate::Validity,
        "first entry inside validity does not authorize a leg crossing expiry"
    );

    let mut old_spec = leg_spec();
    old_spec.window = window(0, 20);
    let old = leg(old_spec, permission.clone());
    assert!(
        old.admit(request(&old)).is_ok(),
        "[0,20) is wholly supported"
    );
    let mut before = request(&old);
    before.window = window(19, 20);
    assert!(old.admit(before).is_ok());
    before.window = window(20, 21);
    assert_eq!(
        old.admit(before).unwrap_err().predicate,
        RightsPredicate::Validity
    );
    before.window = window(20, 20);
    assert!(
        old.admit(before).is_err(),
        "empty windows cannot bypass the expiry check"
    );

    permission.id = RightId::new(2);
    permission.valid = window(20, 40);
    let mut successor_spec = leg_spec();
    successor_spec.window = window(20, 30);
    let successor = leg(successor_spec, permission);
    assert!(
        successor.admit(request(&successor)).is_ok(),
        "only the successor admits entry at tick 20"
    );
}

#[test]
fn signed_extreme_ticks_require_no_overflowing_duration_arithmetic() {
    let mut permission = permission_spec();
    permission.valid = window(i64::MIN, i64::MAX);
    let mut spec = leg_spec();
    spec.window = permission.valid;
    let issued = leg(spec, permission);
    assert!(issued.admit(request(&issued)).is_ok());
    assert_eq!(
        OperatingLeg::from_bytes(&issued.canonical_bytes()).unwrap(),
        issued
    );
}

#[test]
fn leg_and_shipment_endpoints_are_bound_independently_and_not_inferred_from_track() {
    let issued = leg(leg_spec(), permission_spec());
    assert!(
        issued.admit(request(&issued)).is_ok(),
        "leg (1,2) and shipment (10,20) have independent evidence"
    );
    let mut substituted = request(&issued);
    substituted.shipment_endpoints = Some(endpoints(10, 21));
    let finding = issued.admit(substituted).unwrap_err();
    assert_eq!(finding.predicate, RightsPredicate::ShipmentEndpoints);
    assert_eq!(finding.state, PermissionState::OutsideScope);
    assert_eq!(finding.leg, OperatingLegId::new(9));
    substituted.shipment_endpoints = None;
    assert_eq!(
        issued.admit(substituted).unwrap_err().state,
        PermissionState::Unresolved
    );

    let mut changed_spec = leg_spec();
    changed_spec.shipment_endpoints = Some(endpoints(10, 21));
    let changed = leg(changed_spec, permission_spec());
    assert_eq!(
        changed.admit(request(&changed)).unwrap_err().predicate,
        RightsPredicate::EndpointRelation(EndpointBasis::Shipment)
    );
    let mut unmapped_spec = leg_spec();
    unmapped_spec.shipment_endpoints = None;
    let unmapped = leg(unmapped_spec, permission_spec());
    let finding = unmapped.admit(request(&unmapped)).unwrap_err();
    assert_eq!(
        (finding.predicate, finding.state),
        (
            RightsPredicate::EndpointMapping(EndpointBasis::Shipment),
            PermissionState::Unresolved
        )
    );
}

#[test]
fn action_traffic_epoch_and_commercial_carrier_are_actual_request_inputs() {
    let issued = leg(leg_spec(), permission_spec());
    let mut changed = request(&issued);
    changed.action = OperatingAction::Setout;
    assert_eq!(
        issued.admit(changed).unwrap_err().predicate,
        RightsPredicate::Action
    );
    changed = request(&issued);
    changed.traffic = "coal";
    assert_eq!(
        issued.admit(changed).unwrap_err().predicate,
        RightsPredicate::Traffic
    );
    changed = request(&issued);
    changed.epoch = ScenarioEpochId::from_bytes(&[6; 32]).unwrap();
    assert_eq!(
        issued.admit(changed).unwrap_err().predicate,
        RightsPredicate::Epoch
    );
    changed = request(&issued);
    changed.commercial_carrier = Some(railroad(99));
    assert_eq!(
        issued.admit(changed).unwrap_err().predicate,
        RightsPredicate::CommercialCarrier
    );
}

#[test]
fn capable_carrier_is_only_reported_when_request_substitution_can_fix_the_leg() {
    let issued = leg(leg_spec(), permission_spec());
    let mut wrong_request = request(&issued);
    wrong_request.operating_carrier = railroad(99);
    let finding = issued.admit(wrong_request).unwrap_err();
    assert_eq!(finding.capable_carrier, Some(railroad(7)));
    wrong_request.operating_carrier = finding.capable_carrier.unwrap();
    assert!(issued.admit(wrong_request).is_ok());

    let mut wrong_spec = leg_spec();
    wrong_spec.operating_carrier = railroad(99);
    let wrong_leg = leg(wrong_spec, permission_spec());
    let finding = wrong_leg.admit(request(&wrong_leg)).unwrap_err();
    assert_eq!(finding.predicate, RightsPredicate::OperatingCarrier);
    assert_eq!(
        finding.capable_carrier, None,
        "a wrong issued leg needs reissuance"
    );
    let mut still_wrong = request(&wrong_leg);
    still_wrong.operating_carrier = railroad(7);
    assert!(wrong_leg.admit(still_wrong).is_err());

    let mut expired = request(&issued);
    expired.operating_carrier = railroad(99);
    expired.window = window(100, 101);
    assert_eq!(issued.admit(expired).unwrap_err().capable_carrier, None);
}

#[test]
fn permission_and_leg_round_trip_every_kind_and_preserve_ordered_repeated_spans() {
    for kind in [
        OperatingRightKind::DirectOperation,
        OperatingRightKind::Trackage {
            scope: TrScope::Overhead,
        },
        OperatingRightKind::Trackage {
            scope: TrScope::Local,
        },
        OperatingRightKind::Trackage {
            scope: TrScope::Unspecified,
        },
        OperatingRightKind::Haulage,
    ] {
        let mut permission = permission_spec();
        permission.kind = kind;
        permission.commercial_carrier = Some(railroad(22));
        permission.actions.insert(OperatingAction::Interchange);
        permission.traffic.insert("coal".into());
        permission.route.push(span(1));
        permission.route[3].direction = TravelDirection::Decreasing;
        let mut spec = leg_spec();
        spec.commercial_carrier = permission.commercial_carrier;
        spec.route = permission.route.clone();
        let issued = leg(spec, permission);
        let permission = issued.permission();
        assert_eq!(
            OperatingPermission::from_bytes(&permission.canonical_bytes()).unwrap(),
            *permission
        );
        let decoded = OperatingLeg::from_bytes(&issued.canonical_bytes()).unwrap();
        assert_eq!(decoded, issued);
        assert_eq!(decoded.digest(), issued.digest());
        assert!(decoded.admit(request(&decoded)).is_ok());
    }
}

#[test]
fn canonical_binding_includes_evidence_epoch_endpoints_window_and_carriers() {
    let original = leg(leg_spec(), permission_spec());
    let base = original.digest();
    let mut permission = permission_spec();
    permission.evidence.declaration = ContentHash::from_bytes([99; 32]);
    assert_ne!(leg(leg_spec(), permission).digest(), base);
    let mut permission = permission_spec();
    permission.evidence.epoch = ScenarioEpochId::from_bytes(&[99; 32]).unwrap();
    assert_ne!(leg(leg_spec(), permission).digest(), base);
    let mut spec = leg_spec();
    spec.shipment_endpoints = Some(endpoints(10, 21));
    assert_ne!(leg(spec, permission_spec()).digest(), base);
    let mut spec = leg_spec();
    spec.window = window(0, 31);
    assert_ne!(leg(spec, permission_spec()).digest(), base);
    let mut spec = leg_spec();
    spec.operating_carrier = railroad(8);
    assert_ne!(leg(spec, permission_spec()).digest(), base);
    let mut reordered = permission_spec();
    reordered.endpoint_constraints.reverse();
    assert_eq!(
        leg(leg_spec(), reordered).digest(),
        base,
        "constraint collection is a canonical set by endpoint basis"
    );
}

#[test]
fn malformed_and_noncanonical_encodings_are_rejected() {
    let permission = OperatingPermission::new(permission_spec()).unwrap();
    let bytes = permission.canonical_bytes();
    for n in 0..bytes.len() {
        assert!(OperatingPermission::from_bytes(&bytes[..n]).is_err());
    }
    let mut trailing = bytes.clone();
    trailing.push(0);
    assert!(OperatingPermission::from_bytes(&trailing).is_err());
    let mut unordered = bytes.clone();
    let constraints_start = unordered.len() - 64 - 66;
    let first = unordered[constraints_start..constraints_start + 33].to_vec();
    let second = unordered[constraints_start + 33..constraints_start + 66].to_vec();
    unordered[constraints_start..constraints_start + 33].copy_from_slice(&second);
    unordered[constraints_start + 33..constraints_start + 66].copy_from_slice(&first);
    assert!(
        OperatingPermission::from_bytes(&unordered).is_err(),
        "decode cannot silently sort noncanonical wire data"
    );
    let mut huge_count = bytes;
    let count_start = b"frr.net.operating-permission.v1\0".len() + 16 + 1 + 4 + 1;
    huge_count[count_start..count_start + 8].copy_from_slice(&u64::MAX.to_be_bytes());
    assert!(
        OperatingPermission::from_bytes(&huge_count).is_err(),
        "length bounded before allocation"
    );
    let issued = leg(leg_spec(), permission_spec());
    let bytes = issued.canonical_bytes();
    for n in 0..bytes.len() {
        assert!(OperatingLeg::from_bytes(&bytes[..n]).is_err());
    }
}

#[test]
fn known_answer_permission_bytes_are_platform_independent() {
    let mut spec = permission_spec();
    spec.route = vec![span(1)];
    spec.actions = BTreeSet::from([OperatingAction::Transit]);
    spec.valid = window(-10, 10);
    spec.endpoint_constraints.clear();
    let permission = OperatingPermission::new(spec).unwrap();
    let mut expected = b"frr.net.operating-permission.v1\0".to_vec();
    // Fixed manually specified wire vector, not encoded by production helpers.
    let hex = concat!(
        "00000000000000000000000000000001", // right
        "00",
        "00000007",
        "00",                               // kind, actual operator, no contract carrier
        "0000000000000001",                 // one directed span
        "00000000000000000000000000000001", // link
        "0202020202020202020202020202020202020202020202020202020202020202", // geometry
        "00",
        "0000000000000000",
        "00000000000003e8",
        "0101",
        "00", // span and direction
        "0000000000000001",
        "00", // one action: transit
        "0000000000000001",
        "0000000000000005",
        "677261696e", // traffic: grain
        "fffffffffffffff6",
        "000000000000000a", // [-10,10)
        "0000000000000000", // no endpoint restrictions
        "0303030303030303030303030303030303030303030303030303030303030303", // declaration
        "0404040404040404040404040404040404040404040404040404040404040404", // epoch
    );
    for offset in (0..hex.len()).step_by(2) {
        expected.push(u8::from_str_radix(&hex[offset..offset + 2], 16).unwrap());
    }
    assert_eq!(permission.canonical_bytes(), expected);
    assert_eq!(
        OperatingPermission::from_bytes(&expected).unwrap(),
        permission
    );
}

#[test]
fn invalid_structures_do_not_create_implicit_permissions() {
    let mut spec = permission_spec();
    spec.route.clear();
    assert_eq!(
        OperatingPermission::new(spec).unwrap_err(),
        RightsError::InvalidRoute
    );
    let mut spec = permission_spec();
    spec.valid = window(1, 1);
    assert_eq!(
        OperatingPermission::new(spec).unwrap_err(),
        RightsError::InvalidInterval
    );
    let mut spec = permission_spec();
    spec.kind = OperatingRightKind::Haulage;
    assert_eq!(
        OperatingPermission::new(spec).unwrap_err(),
        RightsError::InvalidCarrierBinding
    );
    let mut spec = permission_spec();
    spec.endpoint_constraints.push(spec.endpoint_constraints[0]);
    assert_eq!(
        OperatingPermission::new(spec).unwrap_err(),
        RightsError::DuplicateEndpointBasis
    );
    let mut spec = permission_spec();
    spec.traffic = BTreeSet::from([String::new()]);
    assert_eq!(
        OperatingPermission::new(spec).unwrap_err(),
        RightsError::InvalidTraffic
    );
}
