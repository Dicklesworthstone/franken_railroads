//! BDX-0020. Only production reducers and hand-worked reporting populations.
//! The files under fixtures/gauge/recipes are shared with future consumers.
#[path = "recipe_known_answers/attrapi.rs"]
mod attrapi;
mod common;
#[path = "recipe_known_answers/pack.rs"]
mod pack;
#[path = "recipe_known_answers/statcan.rs"]
mod statcan;
#[path = "recipe_known_answers/up.rs"]
mod up;

use frr_claim::{
    claim::{
        ROW_DOUBLE_COUNT, ROW_INCOMPATIBLE_QUANTITY_BASIS, ROW_INVALID_SUPPORT_OPERATION,
        ROW_MEAN_WITHOUT_LIKE_POPULATION, lookup_row_by_name,
    },
    nl::NlRule,
    reduce::{Containment, CountedObject, DisjointnessWitness, recipe_digest, reduce_extensive},
    scope::{
        About, ComponentRef, EligibilityRuleRef, EventRuleRef, PeriodRef, Plane, PopulationRef,
    },
    value::ClaimValue,
};
use frr_core::{quantity::Rational, refusal::RefusalCode};
use pack::*;
use serde::de::DeserializeOwned;
use std::collections::BTreeSet;

fn field<T: DeserializeOwned>(text: &str, k: &str) -> T {
    let t: toml::Table = toml::from_str(text).unwrap();
    t[k].clone().try_into().unwrap()
}

fn exact(n: i64) -> Rational {
    Rational::from_integer(n.into())
}

#[test]
fn fixture_audit() {
    let addresses = ALL.map(Files::audit);
    assert_eq!(BTreeSet::from(addresses).len(), ALL.len());
    for (files, src) in [
        (UP, "SRC-US-041"),
        (TONNES, "SRC-CA-005"),
        (CARS, "SRC-CA-005"),
        (MONTH, "SRC-MX-003"),
    ] {
        assert_eq!(files.segment().source.unwrap().as_str(), src);
    }
    assert_ne!(CARS.segment().series, TONNES.segment().series);
    assert_eq!(UP.body().start_events.len(), 3);
    assert_eq!(UP.body().end_events.len(), 4);
    assert_eq!(UP.body().exclusions.len(), 4);
    assert_eq!(UP.body().counted, CountedObject::CarVisit);
    assert_eq!(
        MONTH.body().eligible,
        EligibilityRuleRef::from_digest(hash("ATTRAPI.all-tonne-km.local-remitido-tonnes"))
    );
    assert!(ANNUAL.segment().predecessor.is_none() && MONTH.segment().predecessor.is_none());
}

#[test]
fn up_dwell_known_answer() {
    let t = UP.rows::<up::Event>();
    let observed = up::report(&t);
    let worked = UP.contributions;
    let expected = UP.expected;
    let eligible: Vec<String> = field(worked, "eligible");
    let hours: Vec<i64> = field(worked, "hours");
    let excluded: Vec<String> = field(worked, "excluded");
    let time = field(worked, "inventory_at_minute");
    assert_eq!(
        observed.visits,
        eligible
            .into_iter()
            .zip(hours.into_iter().map(exact))
            .collect::<Vec<_>>()
    );
    assert_eq!(observed.visits.len(), field::<usize>(expected, "visits"));
    assert_eq!(observed.hours, exact(field(expected, "car_hours")));
    assert_eq!(observed.dwell, ratio(field(expected, "dwell_hours")));
    let without: Vec<_> = t
        .iter()
        .filter(|e| !excluded.contains(&e.car))
        .cloned()
        .collect();
    assert_eq!(
        up::inventory(&t, time),
        field::<usize>(expected, "inventory")
    );
    assert_eq!(
        up::inventory(&without, time),
        field::<usize>(expected, "without_run_through")
    );
    assert_eq!(up::report(&without).dwell, observed.dwell);
    eprintln!(
        "UP {observed:?} physical inventory at Mon 10:30 = {}",
        up::inventory(&t, time)
    );
}

#[test]
fn up_dwell_constructive_end() {
    let trace = UP.rows();
    let report = up::report(&trace);
    let (_, duration) = report.visits.iter().find(|(car, _)| car == "C2").unwrap();
    assert_eq!(*duration, exact(field(UP.expected, "reported_c2_hours")));
    assert_eq!(
        report.physical["C2"],
        exact(field(UP.expected, "physical_c2_hours"))
    );
    assert!(report.physical["C2"] > *duration);
    assert_eq!(up::inventory(&trace, 6600), 1);
    assert_eq!(up::inventory(&trace, 6960), 0);
    eprintln!(
        "C2 reported {duration:?}, physically present {:?}",
        report.physical["C2"]
    );
}

#[test]
fn up_definition_segment() {
    let before = up::definition("2019-12-04").unwrap_err();
    let after = up::definition("2019-12-11").unwrap();
    assert_eq!(after, up::definition("2019-12-18").unwrap());
    assert_eq!(UP.segment().definition_version, "UP-2019-12-02");
    assert_eq!(
        after.start(),
        frr_core::time::CivilDate::new(2019, 12, 2).unwrap()
    );
    assert_eq!(after.predecessor, Some(before));
    check_rc(
        &up::stitch(before, &after).unwrap_err(),
        field(UP.expected, "splice"),
        "Splice without continuity",
    );
    assert_eq!(
        UP.segment().period_mapping.unwrap(),
        field::<String>(UP.expected, "period_mapping")
    );
    assert_eq!(UP.segment().period_mapping.as_deref(), Some("unresolved"));
    eprintln!(
        "two publisher segments {before} -> {}, Wednesday label has no commitment deadline",
        after.recipe
    );
}

#[test]
fn statcan_total_known_answer() {
    for f in [TONNES, CARS] {
        let measure: String = field(f.expected, "measure");
        let series = statcan::select(Some(&measure)).unwrap();
        assert_eq!(series.name, f.name);
        let cells = statcan::publish(series);
        let parts = statcan::components(&cells);
        let order: Vec<String> = field(f.contributions, "components");
        let values: Vec<i64> = field(f.contributions, "amounts");
        assert_eq!(order.len(), values.len());
        assert_eq!(parts.len(), values.len());
        for ((name, value), part) in order.into_iter().zip(values).zip(parts) {
            assert_eq!(&cells[&name].part, &part);
            assert_eq!(part.value.value, exact(value));
        }
        let ids: BTreeSet<_> = cells.values().map(|cell| cell.leaf.id()).collect();
        assert_eq!(ids.len(), f.rows::<serde_json::Value>().len());
        for cell in cells.values() {
            cell.leaf.verify_id().unwrap();
            assert_eq!(cell.leaf.plane(), Plane::Record);
            assert_eq!(
                cell.leaf.clocks().valid(),
                &frr_claim::clock::Validity::Unknown
            );
            assert!(cell.leaf.clocks().publication().is_none());
            assert_eq!(
                cell.leaf.clocks().record().first_known_at(),
                frr_core::time::UtcMillis::new(1_798_156_800_000)
            );
            assert_eq!(cell.leaf.scope().support(), &cell.part.support);
        }
        let us = &cells["us-connections"];
        assert_eq!(
            us.leaf.value(),
            &ClaimValue::Exact(field(f.expected, "us_connections"))
        );
        let total = statcan::total(f, &cells);
        assert_eq!(total.value, exact(field(f.expected, "total")));
        eprintln!(
            "{} reports {total:?} from {} additive cells, {} native vectors",
            f.name,
            3,
            ids.len()
        );
    }
}

#[test]
fn statcan_double_count_refused() {
    let c = statcan::publish(TONNES);
    let original = c.values().map(|v| v.leaf.canonical()).collect::<Vec<_>>();
    let subtotal = statcan::total(TONNES, &c);
    let receipt = c["intermodal-received"].part.value.value;
    assert_eq!(
        receipt,
        exact(field(TONNES.expected, "intermodal_received"))
    );
    assert_eq!(
        subtotal.value.checked_add(receipt).unwrap(),
        exact(field(TONNES.expected, "refused_sum"))
    );
    let err = statcan::planted(&c, true).unwrap_err();
    check_rc(
        &err,
        field(TONNES.expected, "double_count"),
        ROW_DOUBLE_COUNT,
    );
    assert_eq!(
        original,
        c.values().map(|v| v.leaf.canonical()).collect::<Vec<_>>()
    );
    assert_eq!(statcan::total(TONNES, &c), subtotal);
}

#[test]
fn statcan_measure_binding() {
    let t = statcan::publish(TONNES);
    let c = statcan::publish(CARS);
    let mixed = [
        t["non-intermodal-loaded"].part.clone(),
        c["intermodal-loaded"].part.clone(),
    ];
    let err =
        reduce_extensive(&mixed, &DisjointnessWitness::Unproved { recipe: None }).unwrap_err();
    let code = field(TONNES.expected, "mixed_measure");
    assert_eq!(code, field::<u16>(CARS.expected, "mixed_measure"));
    check_rc(&err, code, ROW_INCOMPATIBLE_QUANTITY_BASIS);
    let unbound = statcan::select(None).expect_err("the table is not a measure");
    assert!(unbound.code().is_none() && unbound.cv6_note().is_some());
    assert_eq!(
        field::<String>(TONNES.expected, "unbound_measure"),
        "unregistered"
    );
    let item = &t["intermodal-received"];
    let err = statcan::gateway(item, None, "border-A").unwrap_err();
    check_rc(
        &err,
        field(TONNES.expected, "unsupported_gateway"),
        "Unsupported gateway attribution",
    );
}

#[test]
fn attrapi_record_known_answer() {
    let rows = attrapi::annual();
    assert_eq!(rows.len(), 2);
    let tonnes: [i64; 2] = field(ANNUAL.contributions, "tonnes");
    let distances: [i64; 2] = field(ANNUAL.contributions, "tonne_km");
    assert_eq!(field::<String>(ANNUAL.expected, "about"), "record");
    for (i, exact_key, display_key, places) in [
        (0, "distance", "printed", 1),
        (1, "rounded_distance", "rounded_printed", 0),
    ] {
        let (r, printed) = &rows[i];
        assert_eq!(r.about, About::Record);
        assert_eq!((r.tonnes, r.tonne_km), (tonnes[i], distances[i]));
        assert_eq!(r.km, ratio(field(ANNUAL.expected, exact_key)));
        assert_eq!(printed, &field::<String>(ANNUAL.expected, display_key));
        assert_eq!(&attrapi::print_distance(r.km, places), printed);
        let err = attrapi::physical_haul(ANNUAL, r).unwrap_err();
        check_rc(
            &err,
            field(ANNUAL.expected, "physical_mean"),
            ROW_MEAN_WITHOUT_LIKE_POPULATION,
        );
        eprintln!("SICT annual table {i} gives {r:?}, printed {printed} km");
    }
    assert_eq!(
        attrapi::print_distance(rows[0].0.km, 2),
        field::<String>(ANNUAL.expected, "two_places")
    );
}

#[test]
fn attrapi_perimeters() {
    let m = attrapi::monthly(false);
    assert_eq!(
        m.net,
        field::<Vec<String>>(MONTH.contributions, "tonnes_perimeter")
    );
    assert_eq!(
        m.all,
        field::<Vec<String>>(MONTH.contributions, "tonne_km_perimeter")
    );
    assert_eq!(
        m.paired_tonne_km,
        exact(field(MONTH.contributions, "paired_tonne_km"))
    );
    assert_eq!(m.published.about, About::Record);
    assert_eq!(
        m.published.tonnes,
        field::<i64>(MONTH.expected, "net_tonnes")
    );
    assert_eq!(
        m.published.tonne_km,
        field::<i64>(MONTH.expected, "tonne_km")
    );
    assert_eq!(m.published.km, ratio(field(MONTH.expected, "record")));
    assert_eq!(m.like, ratio(field(MONTH.expected, "like_population")));
    eprintln!(
        "record {:?}, like-population mean {:?}",
        m.published, m.like
    );
}

#[test]
fn attrapi_tonne_km_only_plant() {
    let a = attrapi::monthly(false);
    let b = attrapi::monthly(true);
    assert_eq!(
        b.published.tonne_km - a.published.tonne_km,
        field::<i64>(MONTH.contributions, "extra_tonne_km")
    );
    assert_eq!(b.published.tonnes, a.published.tonnes);
    assert_eq!(
        b.published.km,
        ratio(field(MONTH.expected, "planted_record"))
    );
    assert_eq!(b.like, a.like);
    assert_eq!(b.like, ratio(field(MONTH.expected, "like_population")));
    // A supplied O-D attribution must reach the output. An unreported
    // pair in the same release is still unknown, even after aggregation.
    let mut with_od = MONTH.rows::<attrapi::Movement>();
    with_od[0].od = Some("C-D".to_owned());
    let observed = attrapi::from_trace(with_od, true);
    assert_eq!(observed.od.get("C-D"), Some(&300_000));
    assert_eq!(observed.od.get("A-B"), None);
    for sample in [a, b] {
        let err = attrapi::physical_haul(MONTH, &sample.published).unwrap_err();
        check_rc(
            &err,
            field(MONTH.expected, "mean_from_totals"),
            ROW_MEAN_WITHOUT_LIKE_POPULATION,
        );
        assert_eq!(field::<String>(MONTH.expected, "absent_od"), "uncovered");
        assert_eq!(
            sample.od.get("A-B"),
            None,
            "a missing O-D is not a zero observation"
        );
    }
}

#[test]
fn recipe_version_change() {
    let body = UP.body();
    let original = UP.segment();
    let pin = original.recipe;
    let mut seen = BTreeSet::from([pin]);
    macro_rules! change {
        ($key:ident, $value:expr) => {{
            let mut next = body.clone();
            next.$key = $value;
            let addr = recipe_digest(&next);
            assert!(
                seen.insert(addr),
                "unchanged address for {}",
                stringify!($key)
            );
            assert_eq!(original.recipe, pin);
        }};
    }
    let h = hash("different reporting rule");
    change!(reporter_perimeter, PopulationRef::from_digest(h));
    change!(eligible, EligibilityRuleRef::from_digest(h));
    change!(start_events, BTreeSet::from([EventRuleRef::from_digest(h)]));
    change!(end_events, BTreeSet::new());
    change!(exclusions, vec![]);
    change!(
        containments,
        vec![Containment {
            component: ComponentRef::from_digest(h),
            within: ComponentRef::from_digest(hash("within"))
        }]
    );
    change!(numerator, None);
    change!(denominator, None);
    change!(calendar, PeriodRef::from_digest(h));
    change!(counted, CountedObject::Shipment);
    change!(dedup_key, None);
    let mut same = body.clone();
    same.exclusions.reverse();
    same.start_events = body.start_events.iter().rev().copied().collect();
    same.end_events = body.end_events.iter().rev().copied().collect();
    assert_eq!(recipe_digest(&same), pin);
    eprintln!(
        "{} changed fields, original segment pin {pin} retained",
        seen.len() - 1
    );
}

fn records() -> Vec<u8> {
    let u = up::report(&UP.rows());
    let stat = [TONNES, CARS].map(|f| {
        let cells = statcan::publish(f);
        let vectors = cells
            .iter()
            .map(|(k, v)| (k.to_owned(), v.leaf.id(), v.part.value.value))
            .collect::<Vec<_>>();
        (statcan::total(f, &cells).value, vectors)
    });
    let annual = attrapi::annual()
        .into_iter()
        .map(|(r, display)| (r.km, display))
        .collect::<Vec<_>>();
    let month = [false, true].map(|p| {
        let m = attrapi::monthly(p);
        (
            m.published.tonnes,
            m.published.tonne_km,
            m.published.km,
            m.like,
        )
    });
    serde_json::to_vec(&(
        ALL.map(|f| f.segment().recipe),
        u.hours,
        u.dwell,
        u.visits,
        u.physical,
        up::inventory(&UP.rows(), 3510),
        stat,
        annual,
        month,
    ))
    .unwrap()
}

#[test]
fn determinism() {
    let first = records();
    assert_eq!(first, records());
    eprintln!(
        "BDX-0020 records {} {}",
        frr_core::ContentHash::hash(&first),
        String::from_utf8(first).unwrap()
    );
}

#[test]
fn code_boundaries() {
    let cells = statcan::publish(TONNES);
    let cell = &cells["intermodal-received"];
    let wrong = Some((cells["us-connections"].leaf.id(), "border-A"));
    let err = statcan::gateway(cell, wrong, "border-A").unwrap_err();
    check_rc(
        &err,
        field(TONNES.expected, "unsupported_gateway"),
        "Unsupported gateway attribution",
    );
    statcan::gateway(cell, Some((cell.leaf.id(), "border-A")), "border-A").unwrap();
    let code = field::<u16>(TONNES.expected, "unsupported_operator");
    let op = lookup_row_by_name("Unsupported shared-track attribution").unwrap();
    assert_eq!(RefusalCode::from_registered(code), Some(op.code));
    assert_ne!(err.code, op.code);
    assert_eq!(
        statcan::operator(cell, false).unwrap_err(),
        vec![(NlRule::Nl12, code)]
    );
    statcan::operator(cell, true).unwrap();
    eprintln!(
        "{} gateway and {} shared-track remain separate",
        err.code, op.code
    );
}

#[test]
fn containment_152_vs_151() {
    let cells = statcan::publish(TONNES);
    let overlap = statcan::planted(&cells, true).unwrap_err();
    check_rc(
        &overlap,
        field(TONNES.expected, "double_count"),
        ROW_DOUBLE_COUNT,
    );
    let unknown = statcan::planted(&cells, false).unwrap_err();
    check_rc(
        &unknown,
        field(TONNES.expected, "unproved"),
        ROW_INVALID_SUPPORT_OPERATION,
    );
    let parts = statcan::components(&cells);
    let mut no_edges = TONNES.body();
    no_edges.containments.clear();
    let good = reduce_extensive(
        &parts,
        &certified(&no_edges, &parts, "three disjoint Part II buckets"),
    )
    .unwrap();
    assert_eq!(good.value, exact(field(TONNES.expected, "total")));
}
