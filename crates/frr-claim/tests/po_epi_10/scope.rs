//! Case 5 uses the producers' four worked examples without copying their recipes.
use super::{desk::*, worked::*};
use crate::common::h;
use frr_claim::*;
use frr_core::{
    ContentHash,
    ids::{AnchorRef, WorldId},
    lane::LicenceLane,
    time::{SimCursor, UtcMillis, witness::RecordStamp},
};

fn retry(
    ev: &mut FixtureEvidence,
    req: Request,
    lane: LicenceLane,
    sim: Option<SimCursor>,
) -> Request {
    let origin = ev.resolved_cut(req.cut).unwrap();
    let q = origin.as_of();
    let changed = AsOf::new(q.anchor(), q.cutoff(), q.information().clone(), sim);
    let eligible = ev.resolved_cut_eligible(req.cut).unwrap();
    ev.insert_cut_manifest(
        q.anchor(),
        q.cutoff(),
        lane,
        origin.roles(),
        CutInputManifest {
            materialized_anchor: q.anchor(),
            eligible: origin.eligible(),
            dependencies: vec![],
        },
    );
    let (resolved, key) = resolve(&changed, lane, origin.roles(), ev).unwrap();
    assert_ne!(key, req.cut);
    ev.insert_resolved_cut(key, resolved, eligible, q.cutoff());
    Request { cut: key, ..req }
}

fn worked_use(name: &str, ev: &mut FixtureEvidence, value: Claim<i64>) {
    let self_id = value.id();
    let original = value.canonical();
    let p = value.provenance();
    let used = ev.read_set_members(p.used_inputs()).unwrap();
    let origin = ev.resolved_cut(p.cut()).unwrap();
    let eligible = ev.resolved_cut_eligible(p.cut()).unwrap();
    assert!(used.is_subset(&eligible));
    assert!(p.sources().iter().all(|x| used.contains(&x.digest())));
    assert_eq!(
        ev.producer_access_proof(p.producer_access())
            .unwrap()
            .read_set(),
        p.producer_access()
    );
    register(ev, &value, None);
    let mut service = UseService::new_cached();
    let use_at = Request::from_claim(
        ev,
        &value,
        View {
            head: origin.as_of().anchor(),
            ..View::standard()
        },
    );
    let first = compare(ev, &mut service, self_id, &use_at.at(0)).unwrap();
    assert_eq!(
        first,
        compare(ev, &mut service, self_id, &use_at.at(0)).unwrap()
    );
    let hits = service.cache().unwrap().hits();
    assert_eq!(hits, 1);
    let sc = use_at.scope;
    let support = *sc.support();
    let retargeted = Support::new(
        SpatialSupport::Aggregate(AggregateRef::from_digest(h(125))),
        support.target_period(),
        support.population(),
    );
    let scopes = [
        (
            "source support",
            ScopeKey::new(sc.estimand(), retargeted, sc.vintage(), *sc.role()),
        ),
        (
            "vintage",
            ScopeKey::new(
                sc.estimand(),
                support,
                VintageRef::from_digest(h(126)),
                *sc.role(),
            ),
        ),
        (
            "target convention",
            ScopeKey::new(
                EstimandRef::from_digest(h(127)),
                support,
                sc.vintage(),
                *sc.role(),
            ),
        ),
    ];
    for (kind, scope) in scopes {
        let bad = Request { scope, ..use_at };
        let err = compare(ev, &mut service, self_id, &bad.at(0)).unwrap_err();
        assert_eq!(err.code.raw(), 151, "{name} {kind}");
    }
    let sim = origin.as_of().simulation();
    let restricted = retry(ev, use_at, LicenceLane::ShareAlike, sim);
    let err = compare(ev, &mut service, self_id, &restricted.at(0)).unwrap_err();
    assert_eq!(err.code.raw(), 306, "{name} lane");
    if let Some(mut wrong) = sim {
        wrong.world = WorldId::new(999);
        let other = retry(ev, use_at, origin.lane_ceiling(), Some(wrong));
        let denied = compare(ev, &mut service, self_id, &other.at(0))
            .expect_err("a KPI cannot be spent in another world");
        assert_eq!(denied.code.raw(), 250);
    }
    assert_eq!(service.cache().unwrap().hits(), hits);
    assert_eq!(
        first,
        compare(ev, &mut service, self_id, &use_at.at(0)).unwrap()
    );
    assert_eq!(original, value.canonical());
    eprintln!(
        "case 5 {name}, {} used inputs, distinct support, vintage, target, lane and applicable world enforced",
        used.len()
    );
}

pub fn all_four() {
    macro_rules! apply {
        ($label:literal,$builder:ident,$field:ident) => {{
            let mut ev = FixtureEvidence::new();
            let spec = serde_json::from_str(include_str!(concat!(
                "../../../../fixtures/gauge/worked_claims/",
                $label,
                ".json"
            )))
            .unwrap();
            let stamp = RecordStamp::new_checked(
                UtcMillis::new(1_750_000_000_000),
                AnchorRef::from_digest(ContentHash::hash(concat!("worked:", $label).as_bytes())),
            );
            let bundle = $builder(&spec, stamp, &mut ev).unwrap();
            worked_use($label, &mut ev, bundle.$field);
        }};
    }
    apply!("county_gtm", build_county_gtm, county_gtm);
    apply!("segment_density", build_segment_density, density_claim);
    apply!("siding_length", build_siding_length, class_ii_claim);
    apply!("kernel_kpi", build_kernel_kpi, truth_kpi);
}
