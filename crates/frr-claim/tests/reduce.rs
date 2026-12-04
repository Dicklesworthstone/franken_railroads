//! Support-and-arithmetic reducer and reporting-population recipe tests:
//! EP 724 train speed (`200/7`), cross-border shipment (`25,000 t-km` / `100 t`),
//! `RC-150` mixed basis, `RC-151` nonpositive denominator & unproved overlap,
//! `RC-152` double count & declared containment, `RC-153` unlike-population
//! ratio, UP disjunctive event sets, and ISA-stable recipe digest
//! (BD-0019.4 tests 13–20; plan §8.3, §10.2).

use std::collections::BTreeSet;

use frr_claim::claim::{
    ROW_DOUBLE_COUNT, ROW_INCOMPATIBLE_QUANTITY_BASIS, ROW_INVALID_SUPPORT_OPERATION,
    ROW_MEAN_WITHOUT_LIKE_POPULATION, lookup_row_by_name,
};
use frr_claim::reduce::{
    Containment, Contribution, CountedKey, CountedObject, DisjointnessWitness, Quantity,
    RecipeBody, recipe_digest, reduce_extensive, reduce_ratio,
};
use frr_claim::scope::{
    AggregateRef, ComponentRef, DedupKeyRef, EligibilityRuleRef, EventRuleRef, ExclusionRuleRef,
    MeasureRef, PeriodRef, PopulationRef, SpatialSupport, Support, WitnessRef,
};
use frr_core::digest::ContentHash;
use frr_core::ids::{ClaimId, UnitRef};
use frr_core::quantity::Rational;

fn h(seed: u8) -> ContentHash {
    ContentHash::from_bytes([seed; 32])
}

fn claim_id(seed: u8) -> ClaimId {
    ClaimId::from_digest(h(seed))
}

fn unit(seed: u8) -> UnitRef {
    UnitRef::from_digest(h(seed))
}

fn support(agg_seed: u8, period_seed: u8, pop_seed: u8) -> Support {
    Support::new(
        SpatialSupport::Aggregate(AggregateRef::new(h(agg_seed), 1)),
        PeriodRef::new(h(period_seed), 1),
        PopulationRef::new(h(pop_seed), 1),
    )
}

fn assert_row(code: frr_core::refusal::RefusalCode, expected_row_name: &str) {
    let row = lookup_row_by_name(expected_row_name).expect("named row in catalogue");
    assert_eq!(
        code, row.code,
        "expected refusal row {expected_row_name:?} ({}), got {code}",
        row.code
    );
}

fn base_recipe(num_m: Option<MeasureRef>, den_m: Option<MeasureRef>) -> RecipeBody {
    RecipeBody {
        reporter_perimeter: PopulationRef::new(h(1), 1),
        eligible: EligibilityRuleRef::new(h(2), 1),
        start_events: BTreeSet::new(),
        end_events: BTreeSet::new(),
        exclusions: vec![ExclusionRuleRef::new(h(3), 1)],
        containments: vec![],
        numerator: num_m,
        denominator: den_m,
        calendar: PeriodRef::new(h(4), 1),
        counted: CountedObject::TrainRun,
        dedup_key: Some(DedupKeyRef::new(h(5), 1)),
    }
}

/// Test 13 (BD-0019.4): EP 724 train speed (49 CFR §1250.2(a)(1)) over
/// (100 train-mi, 2 h) and (100 train-mi, 5 h) equals exact `200/7` mph.
/// Kills `mut-reduce-mean-of-ratios` (`35`) and
/// `mut-reduce-time-weighted-harmonic` (`700/29`). Withheld hours yield
/// `RC-151` while preserving the published speed as a native-scope Claim.
#[test]
fn train_speed_known_answer() {
    let u_train_mi = unit(13);
    let u_hours = unit(14);
    let m_train_mi = MeasureRef::new(h(13), 1);
    let m_hours = MeasureRef::new(h(14), 1);
    let recipe = base_recipe(Some(m_train_mi), Some(m_hours));
    let sup = support(15, 16, 17);

    let num = vec![
        Contribution {
            claim: claim_id(1),
            value: Quantity::new(Rational::from_integer(100), u_train_mi, m_train_mi),
            support: sup,
            counted_key: Some(CountedKey(h(101))),
            component: None,
        },
        Contribution {
            claim: claim_id(2),
            value: Quantity::new(Rational::from_integer(100), u_train_mi, m_train_mi),
            support: sup,
            counted_key: Some(CountedKey(h(102))),
            component: None,
        },
    ];
    let den = vec![
        Contribution {
            claim: claim_id(3),
            value: Quantity::new(Rational::from_integer(2), u_hours, m_hours),
            support: sup,
            counted_key: Some(CountedKey(h(103))),
            component: None,
        },
        Contribution {
            claim: claim_id(4),
            value: Quantity::new(Rational::from_integer(5), u_hours, m_hours),
            support: sup,
            counted_key: Some(CountedKey(h(104))),
            component: None,
        },
    ];

    let speed = reduce_ratio(&num, &den, &recipe).expect("EP 724 speed pools cleanly");
    let expected = Rational::new(200, 7).expect("200/7");
    let arithmetic_mean = Rational::from_integer(35);
    let harmonic_mean = Rational::new(700, 29).expect("700/29");

    println!("[test 13] EP 724 speed = {}/{}", speed.num, speed.den);
    assert_eq!(
        speed, expected,
        "must divide summed miles by summed hours once (200/7)"
    );
    assert_ne!(speed, arithmetic_mean, "arithmetic mean 35 mph is invalid");
    assert_ne!(
        speed, harmonic_mean,
        "time-weighted harmonic mean 700/29 is invalid"
    );

    // Withheld eligible hours -> RC-151 evidence gap while published speed stays native.
    let withheld_err =
        reduce_ratio(&num, &[], &recipe).expect_err("withheld hours must refuse RC-151");
    assert_row(withheld_err.code, ROW_INVALID_SUPPORT_OPERATION);
}

/// Test 14 (BD-0019.4): Cross-border 100 t shipment (80 km CA, 120 km US, 50 km MX):
/// workload = 8,000 + 12,000 + 5,000 = 25,000 t-km on disjoint 3-leg support;
/// unique cargo = 100 t on manifest; withheld linkage refuses unique tonnes
/// (`RC-151`) while leg totals stay valid; duplicate `counted_key` refuses
/// `RC-152`; equal-units inference refuses `RC-151`.
#[test]
fn cross_border_known_answer() {
    let u_tkm = unit(20);
    let u_tonnes = unit(21);
    let m_workload = MeasureRef::new(h(20), 1);
    let m_cargo = MeasureRef::new(h(21), 1);

    let leg_ca = Contribution {
        claim: claim_id(20),
        value: Quantity::new(Rational::from_integer(8_000), u_tkm, m_workload),
        support: support(20, 40, 50),
        counted_key: Some(CountedKey(h(201))),
        component: None,
    };
    let leg_us = Contribution {
        claim: claim_id(21),
        value: Quantity::new(Rational::from_integer(12_000), u_tkm, m_workload),
        support: support(21, 40, 50),
        counted_key: Some(CountedKey(h(202))),
        component: None,
    };
    let leg_mx = Contribution {
        claim: claim_id(22),
        value: Quantity::new(Rational::from_integer(5_000), u_tkm, m_workload),
        support: support(22, 40, 50),
        counted_key: Some(CountedKey(h(203))),
        component: None,
    };

    let disjoint_legs = DisjointnessWitness::Certified {
        witness: WitnessRef::new(h(204), 1),
        disjoint_claims: BTreeSet::from([leg_ca.claim, leg_us.claim, leg_mx.claim]),
        recipe: None,
    };
    let total_workload = reduce_extensive(
        &[leg_ca.clone(), leg_us.clone(), leg_mx.clone()],
        &disjoint_legs,
    )
    .expect("disjoint 3-leg workload sums to 25,000 t-km");
    assert_eq!(total_workload.value, Rational::from_integer(25_000));

    // Unique cargo from sealed shipment manifest = 100 t.
    let manifest_cargo = Contribution {
        claim: claim_id(23),
        value: Quantity::new(Rational::from_integer(100), u_tonnes, m_cargo),
        support: support(23, 40, 51),
        counted_key: Some(CountedKey(h(205))),
        component: None,
    };
    let manifest_witness = DisjointnessWitness::Certified {
        witness: WitnessRef::new(h(206), 1),
        disjoint_claims: BTreeSet::from([manifest_cargo.claim]),
        recipe: None,
    };
    let unique_cargo =
        reduce_extensive(&[manifest_cargo], &manifest_witness).expect("sealed manifest cargo");
    assert_eq!(unique_cargo.value, Rational::from_integer(100));

    // Withheld shipment linkage: 3 carrier-leg tonnes without disjointness -> RC-151.
    let leg_tonnes = [
        Contribution {
            claim: claim_id(24),
            value: Quantity::new(Rational::from_integer(100), u_tonnes, m_cargo),
            support: support(20, 40, 50),
            counted_key: None,
            component: None,
        },
        Contribution {
            claim: claim_id(25),
            value: Quantity::new(Rational::from_integer(100), u_tonnes, m_cargo),
            support: support(21, 40, 50),
            counted_key: None,
            component: None,
        },
    ];
    let err_withheld =
        reduce_extensive(&leg_tonnes, &DisjointnessWitness::Unproved { recipe: None })
            .expect_err("withheld linkage must refuse unique-tonnes rollup (RC-151)");
    assert_row(err_withheld.code, ROW_INVALID_SUPPORT_OPERATION);

    // One receipt counted twice under same counted_key -> RC-152 Double count.
    let dup_key = CountedKey(h(209));
    let dup_a = Contribution {
        claim: claim_id(26),
        value: Quantity::new(Rational::from_integer(100), u_tonnes, m_cargo),
        support: support(20, 40, 50),
        counted_key: Some(dup_key),
        component: None,
    };
    let dup_b = Contribution {
        claim: claim_id(27),
        value: Quantity::new(Rational::from_integer(100), u_tonnes, m_cargo),
        support: support(21, 40, 50),
        counted_key: Some(dup_key),
        component: None,
    };
    let err_dup = reduce_extensive(
        &[dup_a.clone(), dup_b.clone()],
        &DisjointnessWitness::Certified {
            witness: WitnessRef::new(h(210), 1),
            disjoint_claims: BTreeSet::from([dup_a.claim, dup_b.claim]),
            recipe: None,
        },
    )
    .expect_err("duplicate counted_key must refuse RC-152");
    assert_row(err_dup.code, ROW_DOUBLE_COUNT);

    // Inferring unique cargo from equal units -> RC-151.
    let err_inferred = reduce_extensive(&leg_tonnes, &DisjointnessWitness::InferredFromEqualUnits)
        .expect_err("equal-units inference must refuse RC-151");
    assert_row(err_inferred.code, ROW_INVALID_SUPPORT_OPERATION);
    println!("[test 14] cross-border workload=25000 t-km, cargo=100 t, all 3 plants refused");
}

/// Test 15 (BD-0019.4): summing tonnes with t-km refuses `RC-150`
/// ("Incompatible quantity basis").
#[test]
fn mixed_basis_150() {
    let c_tonnes = Contribution {
        claim: claim_id(30),
        value: Quantity::new(
            Rational::from_integer(100),
            unit(30),
            MeasureRef::new(h(30), 1),
        ),
        support: support(30, 31, 32),
        counted_key: None,
        component: None,
    };
    let c_tkm = Contribution {
        claim: claim_id(31),
        value: Quantity::new(
            Rational::from_integer(8_000),
            unit(31),
            MeasureRef::new(h(31), 1),
        ),
        support: support(30, 31, 32),
        counted_key: None,
        component: None,
    };

    let err = reduce_extensive(
        &[c_tonnes.clone(), c_tkm.clone()],
        &DisjointnessWitness::Certified {
            witness: WitnessRef::new(h(32), 1),
            disjoint_claims: BTreeSet::from([c_tonnes.claim, c_tkm.claim]),
            recipe: None,
        },
    )
    .expect_err("mixing tonnes and t-km must refuse RC-150");
    println!("[test 15] mixed basis refusal={}", err.code);
    assert_row(err.code, ROW_INCOMPATIBLE_QUANTITY_BASIS);
}

/// Test 16 (BD-0019.4): pooled denominator 0 (or negative) refuses `RC-151`.
#[test]
fn ratio_nonpositive_denominator() {
    let u_n = unit(40);
    let u_d = unit(41);
    let m_n = MeasureRef::new(h(40), 1);
    let m_d = MeasureRef::new(h(41), 1);
    let recipe = base_recipe(Some(m_n), Some(m_d));
    let sup = support(42, 43, 44);

    let num = vec![Contribution {
        claim: claim_id(40),
        value: Quantity::new(Rational::from_integer(100), u_n, m_n),
        support: sup,
        counted_key: None,
        component: None,
    }];
    let den_zero = vec![Contribution {
        claim: claim_id(41),
        value: Quantity::new(Rational::ZERO, u_d, m_d),
        support: sup,
        counted_key: None,
        component: None,
    }];
    let den_neg = vec![Contribution {
        claim: claim_id(42),
        value: Quantity::new(Rational::from_integer(-5), u_d, m_d),
        support: sup,
        counted_key: None,
        component: None,
    }];

    let err_zero = reduce_ratio(&num, &den_zero, &recipe).expect_err("0 denominator refuses");
    let err_neg = reduce_ratio(&num, &den_neg, &recipe).expect_err("negative denominator refuses");
    println!("[test 16] zero={} neg={}", err_zero.code, err_neg.code);
    assert_row(err_zero.code, ROW_INVALID_SUPPORT_OPERATION);
    assert_row(err_neg.code, ROW_INVALID_SUPPORT_OPERATION);
}

/// Test 17 (BD-0019.4): `recipe_digest` is ISA-stable across `aarch64` and
/// `x86_64`, and changing any single field changes the digest.
#[test]
fn recipe_digest_stable() {
    let mut base = base_recipe(
        Some(MeasureRef::new(h(60), 1)),
        Some(MeasureRef::new(h(61), 1)),
    );
    base.start_events.insert(EventRuleRef::new(h(62), 1));
    base.end_events.insert(EventRuleRef::new(h(63), 1));
    base.containments.push(Containment {
        component: ComponentRef::new(h(64), 1),
        within: ComponentRef::new(h(65), 1),
    });

    let d_base = recipe_digest(&base);
    let d_again = recipe_digest(&base);
    assert_eq!(d_base, d_again);
    println!("[test 17] base recipe_digest={d_base}");
    assert_eq!(
        format!("{d_base}"),
        "39fec8a1f170ec1eba5d042b2923f2a39d6036088aa02a999b6f9f51b5559b37",
        "recipe_digest must stay byte-identical on aarch64 and x86_64"
    );

    // Mutate every field and confirm digest changes.
    let mut mutations: Vec<(&str, RecipeBody)> = Vec::new();
    {
        let mut r = base.clone();
        r.reporter_perimeter = PopulationRef::new(h(70), 1);
        mutations.push(("reporter_perimeter", r));
    }
    {
        let mut r = base.clone();
        r.eligible = EligibilityRuleRef::new(h(71), 1);
        mutations.push(("eligible", r));
    }
    {
        let mut r = base.clone();
        r.start_events.insert(EventRuleRef::new(h(72), 1));
        mutations.push(("start_events", r));
    }
    {
        let mut r = base.clone();
        r.end_events.insert(EventRuleRef::new(h(73), 1));
        mutations.push(("end_events", r));
    }
    {
        let mut r = base.clone();
        r.exclusions.push(ExclusionRuleRef::new(h(74), 1));
        mutations.push(("exclusions", r));
    }
    {
        let mut r = base.clone();
        r.containments.clear();
        mutations.push(("containments", r));
    }
    {
        let mut r = base.clone();
        r.numerator = None;
        mutations.push(("numerator", r));
    }
    {
        let mut r = base.clone();
        r.denominator = None;
        mutations.push(("denominator", r));
    }
    {
        let mut r = base.clone();
        r.calendar = PeriodRef::new(h(75), 1);
        mutations.push(("calendar", r));
    }
    {
        let mut r = base.clone();
        r.counted = CountedObject::CarVisit;
        mutations.push(("counted", r));
    }
    {
        let mut r = base.clone();
        r.dedup_key = None;
        mutations.push(("dedup_key", r));
    }

    for (field, mutated) in mutations {
        let d_mut = recipe_digest(&mutated);
        assert_ne!(d_base, d_mut, "mutating {field} must change recipe_digest");
    }
}

/// Test 18 (BD-0019.4): UP's 3 start events and 4 end events encode
/// order-independently; removing one end event changes the digest; empty sets
/// differ from non-empty; synthetic visit opened by customer release and closed
/// by constructive placement counts as 1 visit.
#[test]
fn recipe_event_sets() {
    let ev_train_arrival = EventRuleRef::new(h(180), 1);
    let ev_customer_release = EventRuleRef::new(h(181), 1);
    let ev_interchange_receipt = EventRuleRef::new(h(182), 1);

    let ev_train_departure = EventRuleRef::new(h(183), 1);
    let ev_customer_placement_actual = EventRuleRef::new(h(184), 1);
    let ev_customer_placement_constructive = EventRuleRef::new(h(185), 1);
    let ev_interchange_offering_or_delivery = EventRuleRef::new(h(186), 1);

    let mut up_a = base_recipe(
        Some(MeasureRef::new(h(187), 1)),
        Some(MeasureRef::new(h(188), 1)),
    );
    up_a.counted = CountedObject::CarVisit;
    for e in [
        ev_train_arrival,
        ev_customer_release,
        ev_interchange_receipt,
    ] {
        up_a.start_events.insert(e);
    }
    for e in [
        ev_train_departure,
        ev_customer_placement_actual,
        ev_customer_placement_constructive,
        ev_interchange_offering_or_delivery,
    ] {
        up_a.end_events.insert(e);
    }

    // Insert the exact same events in reverse order -> identical digest.
    let mut up_b = base_recipe(
        Some(MeasureRef::new(h(187), 1)),
        Some(MeasureRef::new(h(188), 1)),
    );
    up_b.counted = CountedObject::CarVisit;
    for e in [
        ev_interchange_receipt,
        ev_customer_release,
        ev_train_arrival,
    ] {
        up_b.start_events.insert(e);
    }
    for e in [
        ev_interchange_offering_or_delivery,
        ev_customer_placement_constructive,
        ev_customer_placement_actual,
        ev_train_departure,
    ] {
        up_b.end_events.insert(e);
    }

    let d_a = recipe_digest(&up_a);
    let d_b = recipe_digest(&up_b);
    assert_eq!(d_a, d_b, "listing order must not affect recipe_digest");

    // Removing one end event changes digest.
    let mut up_less = up_a.clone();
    up_less
        .end_events
        .remove(&ev_customer_placement_constructive);
    assert_ne!(d_a, recipe_digest(&up_less));

    // Empty sets mean "not applicable" and differ from non-empty.
    let mut up_empty = up_a.clone();
    up_empty.start_events.clear();
    up_empty.end_events.clear();
    assert_ne!(d_a, recipe_digest(&up_empty));
    assert_eq!(
        up_empty
            .count_disjunctive_visits(&[ev_customer_release, ev_customer_placement_constructive,]),
        0
    );

    // Synthetic visit opened by customer release and closed by constructive placement = 1 visit.
    let visits =
        up_a.count_disjunctive_visits(&[ev_customer_release, ev_customer_placement_constructive]);
    println!("[test 18] UP dwell digest={d_a} visits={visits}");
    assert_eq!(
        format!("{d_a}"),
        "c1be9be85c5271811d278f5d27614faaf3e8746da0577300321e3dd20e01a284",
        "UP dwell recipe_digest must stay byte-identical on aarch64 and x86_64"
    );
    assert_eq!(visits, 1);
}

/// Test 19 (BD-0019.4): declared containment → `RC-152` (kills
/// `mut-reduce-ignore-containment`); containment removed & no disjointness
/// witness → `RC-151`; certified disjointness witness on disjoint parts → Ok.
#[test]
fn overlap_151_vs_152() {
    let u_tonnes = unit(190);
    let m_tonnes = MeasureRef::new(h(190), 1);
    let comp_cofc_tofc = ComponentRef::new(h(191), 1);
    let comp_us_conn = ComponentRef::new(h(192), 1);

    let mut statcan_recipe = base_recipe(None, None);
    statcan_recipe.containments.push(Containment {
        component: comp_cofc_tofc,
        within: comp_us_conn,
    });

    let c_cofc = Contribution {
        claim: claim_id(191),
        value: Quantity::new(Rational::from_integer(500), u_tonnes, m_tonnes),
        support: support(191, 195, 196),
        counted_key: None,
        component: Some(comp_cofc_tofc),
    };
    let c_us = Contribution {
        claim: claim_id(192),
        value: Quantity::new(Rational::from_integer(2_000), u_tonnes, m_tonnes),
        support: support(192, 195, 196),
        counted_key: None,
        component: Some(comp_us_conn),
    };

    // 1. With recipe's declared containment -> RC-152 Double count.
    let err_152 = reduce_extensive(
        &[c_cofc.clone(), c_us.clone()],
        &DisjointnessWitness::Unproved {
            recipe: Some(statcan_recipe),
        },
    )
    .expect_err("recipe-declared containment must refuse RC-152");
    println!("[test 19] containment refusal={}", err_152.code);
    assert_row(err_152.code, ROW_DOUBLE_COUNT);

    // 2. With containment removed and no disjointness witness -> RC-151 Unproved overlap.
    let err_151 = reduce_extensive(
        &[c_cofc.clone(), c_us.clone()],
        &DisjointnessWitness::Unproved { recipe: None },
    )
    .expect_err("unproved overlap without containment must refuse RC-151");
    println!("[test 19] unproved overlap refusal={}", err_151.code);
    assert_row(err_151.code, ROW_INVALID_SUPPORT_OPERATION);

    // 3. With valid disjointness witness for genuinely disjoint parts -> accepted.
    let comp_non_intermodal = ComponentRef::new(h(193), 1);
    let comp_intermodal_loaded = ComponentRef::new(h(194), 1);
    let d1 = Contribution {
        claim: claim_id(193),
        value: Quantity::new(Rational::from_integer(3_000), u_tonnes, m_tonnes),
        support: support(193, 195, 196),
        counted_key: None,
        component: Some(comp_non_intermodal),
    };
    let d2 = Contribution {
        claim: claim_id(194),
        value: Quantity::new(Rational::from_integer(1_200), u_tonnes, m_tonnes),
        support: support(194, 195, 196),
        counted_key: None,
        component: Some(comp_intermodal_loaded),
    };
    let sum = reduce_extensive(
        &[d1.clone(), d2.clone()],
        &DisjointnessWitness::Certified {
            witness: WitnessRef::new(h(195), 1),
            disjoint_claims: BTreeSet::from([d1.claim, d2.claim]),
            recipe: None,
        },
    )
    .expect("certified disjoint contributions must sum");
    assert_eq!(sum.value, Rational::from_integer(4_200));
}

/// Test 20 (BD-0019.4): ATTRAPI tonne-km ÷ tonnes ratio whose numerator covers
/// all movement types and whose denominator covers only local and *remitido*
/// movements refuses with `RC-153` ("Mean without a like-population denominator").
#[test]
fn ratio_population_mismatch_153() {
    let u_tkm = unit(200);
    let u_tonnes = unit(201);
    let m_tkm = MeasureRef::new(h(200), 1);
    let m_tonnes = MeasureRef::new(h(201), 1);
    let recipe = base_recipe(Some(m_tkm), Some(m_tonnes));

    let pop_all_movements = 202;
    let pop_local_remitido = 203;

    let num = vec![Contribution {
        claim: claim_id(200),
        value: Quantity::new(Rational::from_integer(94_111_600_000), u_tkm, m_tkm),
        support: support(204, 205, pop_all_movements),
        counted_key: None,
        component: None,
    }];
    let den = vec![Contribution {
        claim: claim_id(201),
        value: Quantity::new(Rational::from_integer(128_936_200), u_tonnes, m_tonnes),
        support: support(204, 205, pop_local_remitido),
        counted_key: None,
        component: None,
    }];

    let err = reduce_ratio(&num, &den, &recipe)
        .expect_err("unlike numerator/denominator populations must refuse RC-153");
    println!("[test 20] unlike-population refusal={}", err.code);
    assert_row(err.code, ROW_MEAN_WITHOUT_LIKE_POPULATION);
}

/// Regression: `reduce_ratio` refuses numerator/denominator spatial support
/// mismatch (`RC-151`, e.g., partial-region denominator) and `reduce_extensive`
/// refuses pooling contributions from incompatible populations (`RC-151`).
#[test]
fn spatial_mismatch_in_ratio_and_population_mismatch_in_extensive_refuse_151() {
    let u_mi = unit(210);
    let u_hr = unit(211);
    let m_mi = MeasureRef::new(h(210), 1);
    let m_hr = MeasureRef::new(h(211), 1);
    let recipe = base_recipe(Some(m_mi), Some(m_hr));

    let num = vec![
        Contribution {
            claim: claim_id(210),
            value: Quantity::new(Rational::from_integer(100), u_mi, m_mi),
            support: support(210, 215, 216),
            counted_key: None,
            component: None,
        },
        Contribution {
            claim: claim_id(211),
            value: Quantity::new(Rational::from_integer(100), u_mi, m_mi),
            support: support(211, 215, 216),
            counted_key: None,
            component: None,
        },
    ];
    let partial_den = vec![Contribution {
        claim: claim_id(212),
        value: Quantity::new(Rational::from_integer(2), u_hr, m_hr),
        support: support(210, 215, 216), // missing spatial support 211!
        counted_key: None,
        component: None,
    }];
    let err_space = reduce_ratio(&num, &partial_den, &recipe)
        .expect_err("ratio with partial spatial denominator must refuse RC-151");
    assert_row(err_space.code, ROW_INVALID_SUPPORT_OPERATION);

    let p_a = Contribution {
        claim: claim_id(213),
        value: Quantity::new(Rational::from_integer(50), u_mi, m_mi),
        support: support(210, 215, 216),
        counted_key: None,
        component: None,
    };
    let p_b = Contribution {
        claim: claim_id(214),
        value: Quantity::new(Rational::from_integer(75), u_mi, m_mi),
        support: support(211, 215, 217), // different population 217!
        counted_key: None,
        component: None,
    };
    let err_pop = reduce_extensive(
        &[p_a.clone(), p_b.clone()],
        &DisjointnessWitness::Certified {
            witness: WitnessRef::new(h(218), 1),
            disjoint_claims: BTreeSet::from([p_a.claim, p_b.claim]),
            recipe: None,
        },
    )
    .expect_err("extensive sum across incompatible populations must refuse RC-151");
    assert_row(err_pop.code, ROW_INVALID_SUPPORT_OPERATION);
}
