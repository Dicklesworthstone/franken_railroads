use super::super::{desk::Manifest, tests::inspect_tour};
use super::*;
use frr_gen::generated::InfraTableHeader;
use frr_net_schema::TrackSlot;
use frr_plan::check::equipment::EquipmentIssue;

#[test]
fn clearance_profile_every_route_interval() {
    for seed in [0, 42, 103] {
        inspect_tour(seed, |t, s, answer| {
            let plan = Manifest::plan(t, s, answer.operating.resources).unwrap();
            assert_eq!(plan.routes.len(), 13);
            let mut industry = BTreeSet::new();
            let mut seen_bridge = 0;
            let mut curves = 0;
            for (i, receipt) in plan.routes.iter().enumerate() {
                let path = s.service_path(t, i).unwrap();
                let a = inputs(t, s, i, &plan.dispatch, Source::Plan(&plan.supply)).unwrap();
                assert_eq!(receipt.admissions().len(), path.intervals.len());
                assert_eq!(a.route[0].occupied.start, t.services[i].value.window.start);
                assert_eq!(
                    a.route.last().unwrap().occupied.end,
                    t.services[i].value.window.end
                );
                assert_eq!(a.vehicles.len(), (13 - i).max(2));
                for ((visit, span), entry) in path
                    .intervals
                    .iter()
                    .zip(&a.route)
                    .zip(receipt.admissions())
                {
                    assert!(visit.section.clearance.supports_route(span.span, s.card));
                    assert_eq!(entry.span, visit.section.span);
                    assert!(
                        entry
                            .conditions
                            .iter()
                            .any(|c| matches!(c, MovementCondition::MaximumSpeedMmS(_)))
                    );
                    if let TrackSlot::Industry(key) = span.span.track() {
                        industry.insert(key);
                    }
                    if span.span == s.routes.bridge.carried().unwrap() {
                        let RatingForm::Dated(table) = &span.rating.form else {
                            panic!("no dated structure")
                        };
                        assert_eq!(table.resolved().occupied(), visit.occupied);
                        assert_eq!(
                            table.resolved().dated().rating.interval,
                            s.routes.bridge.interval
                        );
                        seen_bridge += 1;
                    }
                    if let Curve::Arc {
                        signed_radius_mm, ..
                    } = span.clearance.as_ref().unwrap().curve
                    {
                        assert_eq!(signed_radius_mm, 450_000);
                        curves += 1;
                    }
                }
                a.recheck(receipt).unwrap();
            }
            assert_eq!((industry.len(), seen_bridge, curves), (12, 1, 1));
            let service = plan.operate(s, answer, s.classified(t).unwrap()).unwrap();
            assert_eq!(service.deliveries.trips.len(), 12);
            eprintln!(
                "seed {seed} admitted and rechecked 13 services with twelve distinct industry tracks, one curve and one level bridge"
            );
        });
    }
}

#[test]
fn line_speed_uses_the_topology_card_and_invalidates_stale_entry() {
    inspect_tour(42, |t, s, answer| {
        let plan = Manifest::plan(t, s, answer.operating.resources).unwrap();
        let mut a = inputs(t, s, 0, &plan.dispatch, Source::Plan(&plan.supply)).unwrap();
        let receipt = &plan.routes[0];
        a.recheck(receipt).unwrap();
        let first = &mut a.route[0];
        let full = t
            .network
            .graph
            .spans()
            .iter()
            .find(|p| p.link() == first.span.link() && p.track() == first.span.track())
            .unwrap();
        let hash = Digest::hash(&full.canonical_bytes());
        let pos = t
            .infra
            .rows
            .iter()
            .position(|r| r.value.span == hash)
            .unwrap();
        let limit = t.infra.rows[pos].value.speed_mm_per_s;
        assert_eq!(first.restriction_revision, 1);
        assert_eq!(
            first.restrictions,
            [DatedRestriction {
                valid: first.occupied,
                limit: Restriction::Condition(MovementCondition::MaximumSpeedMmS(limit)),
            }]
        );
        let mut other = t.infra.clone();
        assert!(other.header.matches_topology_card("gen:shortline/v1"));
        assert!(!other.header.matches_topology_card("gen:shortline-mini/v1"));
        assert!(!other.header.matches_topology_card("gen:shortline/v0"));
        other.header.schema_version += 1;
        assert_eq!(
            line_speed(&other, full).unwrap_err(),
            "wrong Shortline infrastructure basis"
        );
        other.header = InfraTableHeader::synthetic(s.card);
        assert_eq!(
            line_speed(&other, full).unwrap_err(),
            "wrong Shortline infrastructure basis"
        );
        other.header = t.infra.header;
        other.rows[pos].schema_version += 1;
        assert_eq!(
            line_speed(&other, full).unwrap_err(),
            "invalid Shortline speed restriction"
        );
        other.rows[pos].schema_version = t.infra.rows[pos].schema_version;
        other.rows[pos].value.speed_mm_per_s = limit + 1;
        first.restrictions[0].limit = Restriction::Condition(MovementCondition::MaximumSpeedMmS(
            line_speed(&other, full).unwrap(),
        ));
        let fault = receipt
            .recheck_at_entry(
                0,
                first.occupied.start,
                a.consist,
                &a.vehicles,
                first,
                a.card,
                speed().unwrap(),
                &BTreeSet::new(),
            )
            .unwrap_err();
        assert_eq!(fault.issue, EquipmentIssue::StaleBasis);
        other.rows.push(t.infra.rows[pos].clone());
        assert_eq!(
            line_speed(&other, full).unwrap_err(),
            "ambiguous Shortline speed restriction"
        );
        eprintln!(
            "Shortline span {hash:?}: {limit} mm/s accepted; wrong card, schema, changed speed and duplicate refused"
        );
    });
}

#[test]
fn clearance_and_rating_fail_on_the_governing_interval() {
    inspect_tour(42, |t, s, answer| {
        let plan = Manifest::plan(t, s, answer.operating.resources).unwrap();
        let make = |i| inputs(t, s, i, &plan.dispatch, Source::Plan(&plan.supply)).unwrap();
        let check = |a: &Inputs| {
            check_equipment_route(a.consist, &a.vehicles, &a.route, a.card).unwrap_err()
        };
        let mut first = make(0);
        let industry = first
            .route
            .iter()
            .position(|p| matches!(p.span.track(), TrackSlot::Industry(_)))
            .unwrap();
        first.route[industry].clearance = None;
        let missing = check(&first);
        assert_eq!(missing.issue, EquipmentIssue::ClearanceUnknown);
        assert_eq!(missing.span.as_deref(), Some(&first.route[industry].span));
        let mut second = make(1);
        let bridge = s.routes.bridge.carried().unwrap();
        let mut crossing = second
            .route
            .iter()
            .find(|p| p.span == bridge)
            .unwrap()
            .clone();
        let rated = second.vehicles[1].axles.len();
        for axle in &mut second.vehicles[1].axles {
            axle.mass_kg = 32_500;
        }
        assert_eq!(rated, 4);
        second.route = vec![crossing.clone()];
        let failed = check(&second);
        assert_eq!(failed.issue, EquipmentIssue::StructureRefused);
        assert_eq!(failed.position, Some(1));
        assert_eq!(failed.span.as_deref(), Some(&bridge));
        crossing.occupied.start = frr_core::time::Tick::new(crossing.occupied.start.get() + 1);
        second.route[0] = crossing;
        assert_eq!(check(&second).issue, EquipmentIssue::StaleBasis);
        eprintln!(
            "missing industry clearance, 130 t loaded car and shifted crossing each refused on the actual interval"
        );
    });
}

#[test]
fn sweep_checks_cant_and_preserves_the_issued_vehicle_basis() {
    inspect_tour(42, |t, s, answer| {
        let plan = Manifest::plan(t, s, answer.operating.resources).unwrap();
        let make = || inputs(t, s, 0, &plan.dispatch, Source::Plan(&plan.supply)).unwrap();
        let mut a = make();
        let i = a
            .route
            .iter()
            .position(|p| matches!(p.clearance.as_ref().unwrap().curve, Curve::Arc { .. }))
            .unwrap();
        let curve = a.route[i].clearance.as_mut().unwrap();
        for p in &mut curve.outline {
            p.x_mm = p.x_mm.signum() * 1_800;
        }
        let blocked = check_equipment_route(a.consist, &a.vehicles, &a.route, a.card).unwrap_err();
        assert_eq!(blocked.span.as_deref(), Some(&a.route[i].span));
        assert!(matches!(
            blocked.issue,
            EquipmentIssue::ClearanceExceeded { .. }
        ));
        a.route[i].clearance.as_mut().unwrap().curve = Curve::Tangent;
        a.issue().unwrap();
        let mut a = make();
        a.vehicles[1].lading_revision += 1;
        assert!(
            a.recheck(&plan.routes[0])
                .unwrap_err()
                .contains("StaleBasis")
        );
        let mut a = make();
        a.vehicles.swap(1, 2);
        assert!(a.recheck(&plan.routes[0]).is_err());
        assert!(make().recheck(&plan.routes[1]).is_err());
        let mut plan = plan;
        plan.routes.swap(0, 1);
        assert!(plan.operate(s, answer, s.classified(t).unwrap()).is_err());
        eprintln!(
            "tangent clearance alone would pass, while swept clearance and stale load, car order or receipt are refused"
        );
    });
}

#[test]
fn axle_profiles_cannot_drop_an_asymmetric_or_odd_axle() {
    let points = [(0, 0), (100, 0), (80, 200)];
    let build = |axles: &[u32]| VehicleProfile::symmetric(18_000, 14_220, axles, &points);
    assert!(build(&[1_000, 2_780, 15_220, 17_000]).is_ok());
    assert!(build(&[1_000, 2_780, 15_220, 17_001]).is_err());
    assert!(build(&[1_000, 9_000, 17_000]).is_err());
    assert!(VehicleProfile::symmetric(18_000, 14_221, &[1000, 17_000], &points).is_err());
    eprintln!(
        "the physical vehicle compiler preserved all authored axle offsets and both truck centres"
    );
}
