//! BD-0273. Decisions are taken on delivered facts. Scoring may open the
//! sealed campaign, but a mask cannot consult those answers.
use frr_core::{
    key::{EntityKey, EntityKindRegistry},
    time::{Tick, TickInterval},
};
use xtask::family_freeze::{
    menus::{
        Call, KINDS, MAX_CALLS, MAX_TERMINALS, MENUS, Offer, Order, Quote, ReportedEmpty,
        car_order, crew_call, rfq, trajectory_bound,
    },
    micro,
};

fn key(code: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(code).unwrap(), serial).unwrap()
}

fn rate() -> Offer {
    Offer {
        list: 10_500,
        c3: 10_000,
        floor: 9800,
        ceiling: 12_000,
        tariff_served: false,
    }
}

fn report(n: u64, distance_mm: u64, t: Option<i64>) -> ReportedEmpty {
    ReportedEmpty {
        car: key(3, n),
        distance_mm,
        spot_finish: t.map(Tick::new),
    }
}

#[test]
fn budget_product_8388608() {
    assert_eq!(MAX_CALLS, [2, 6, 7]);
    assert_eq!(trajectory_bound(MAX_CALLS), Ok(8_388_608));
    assert_eq!(trajectory_bound([1, 1, 2]), Ok(64));
    assert_eq!(MAX_TERMINALS, 10_000_000);
    for extra in [[3, 0, 0], [0, 7, 0], [0, 0, 8], [usize::MAX, 0, 0]] {
        assert!(trajectory_bound(extra).is_err());
    }
    eprintln!("2 RFQs x 6 orders x 7 calls give 16 * 4096 * 128, before pruning");
}

#[test]
fn action_set_bounds() {
    assert_eq!(KINDS, ["commercial.rfq/1", "car.order/1", "crew.call/1"]);
    assert_eq!(MENUS.map(|m| m.len()), [4, 4, 2]);
    assert_eq!(rfq(rate()).unwrap().len(), 4);
    let roster = |n| [key(8, n), key(8, n + 1)];
    let board = [roster(9), roster(3), roster(1)];
    assert_eq!(
        crew_call(&board).unwrap(),
        [Call::Assign(board[0]), Call::Assign(board[1])]
    );
    assert_eq!(crew_call(&board[..1]).unwrap(), [Call::Assign(board[0])]);
    assert_eq!(crew_call(&[]).unwrap(), [Call::HoldAndRaiseHosRisk]);
    assert!(crew_call(&[board[0], board[0]]).is_err());
    assert!(crew_call(&[[key(8, 1); 2]]).is_err());
    let car = |n| Order::Fill(key(3, n));
    let mut reports = [
        report(4, 4, Some(20)),
        report(5, 0, None),
        report(2, 1, Some(40)),
        report(3, 3, Some(20)),
        report(1, 1, Some(30)),
        report(6, 0, Some(50)),
        report(7, 0, Some(9)),
        report(8, 0, Some(11)),
    ];
    let at = Tick::new(10);
    let window = TickInterval::new(Tick::new(20), Tick::new(50)).unwrap();
    let menu = |cars: &[ReportedEmpty]| car_order(at, window, cars).unwrap();
    assert_eq!(menu(&reports), [car(1), car(2), car(3), car(4)]);
    reports.reverse();
    assert_eq!(menu(&reports), [car(1), car(2), car(3), car(4)]);
    assert_eq!(menu(&reports[..3]), [Order::Decline]);
    assert_eq!(menu(&reports[3..5]), [car(1), car(3)]);
    assert_eq!(menu(&[]), [Order::Decline]);
    assert!(car_order(at, window, &[reports[0]; 2]).is_err());
    assert!(car_order(at, TickInterval { start: at, end: at }, &reports).is_err());
    eprintln!(
        "stable ties and deduplication after witness and half-open window checks, two board turns intact"
    );
}

#[test]
fn decline_only_unserved_lane() {
    let mut terms = rate();
    let mut expected = vec![
        Quote::List(10_500),
        Quote::MarkedC3(11_000),
        Quote::Ceiling(12_000),
        Quote::Decline,
    ];
    assert_eq!(rfq(terms).unwrap(), expected);
    terms.tariff_served = true;
    expected.pop();
    assert_eq!(rfq(terms).unwrap(), expected);
    for (c3, marked) in [
        (0, 9800),
        (10_005, 11_006),
        (10_015, 11_016),
        (u64::MAX, 12_000),
    ] {
        terms.c3 = c3;
        assert_eq!(rfq(terms).unwrap()[1], Quote::MarkedC3(marked));
    }
    terms.floor = terms.list + 1;
    assert!(rfq(terms).is_err());
    eprintln!(
        "§11101(a) served fixture forbids decline, one half-even rounding then approved band"
    );
}

#[test]
fn micro_fixture_committed_64() {
    let bytes = include_bytes!("../../fixtures/shortline/mini-micro-v1.json");
    let capture = include_bytes!("../../fixtures/shortline/mini-micro-v1-capture.md");
    let answer = micro::check(bytes, capture).unwrap();
    assert_eq!((answer.trajectories, answer.accepted), (64, 24));
    assert_eq!(
        (
            answer.optimum_cents,
            answer.f02_cents,
            answer.gap_denominator_cents
        ),
        (2650, 500, 2150)
    );
    assert!(micro::check(&bytes[1..], capture).is_err());
    assert!(micro::check(bytes, &capture[1..]).is_err());
    eprintln!("64 recorded trajectories, 24 accepted, 40 missed contracts, {answer:?}");
}

use frr_core::Digest;
use serde_json::{Value, json};
use std::{path::Path, sync::OnceLock};
use xtask::family_freeze::{
    meter::{self, Status},
    panel::{self, Request},
    registration::{self as reg, Bundle, Failure},
};

const AT: u64 = 1_798_416_000_000;
fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn request() -> Request {
    Request {
        campaign: Digest::hash(b"test-only-discovery-campaign"),
        selection_family: Digest::hash(b"fixture"),
        index: 1,
        evaluator: Digest::hash(b"test-only-evaluator"),
        rotation: 7,
    }
}

fn enrollment(pool: u8) -> panel::Enrollment {
    panel::seal(request(), &[[23; 32], [pool; 32]].concat()[..]).unwrap()
}

// Never register these public test inputs in the family directory.
fn bundle() -> &'static Bundle {
    static B: OnceLock<Bundle> = OnceLock::new();
    B.get_or_init(|| {
        reg::prepare(root(), &enrollment(47), &"a".repeat(40), "TestOnly", AT).unwrap()
    })
}

fn pin() -> Digest {
    Digest::hash(&bundle().manifest)
}
fn registered() -> reg::Registration {
    reg::verify(root(), bundle(), pin(), None).unwrap()
}

#[test]
fn freeze_registered() {
    let mut b = Bundle {
        manifest: b"{}".to_vec(),
        receipt: bundle().receipt.clone(),
        resolution: bundle().resolution.clone(),
    };
    assert!(matches!(
        reg::verify(root(), &b, pin(), None),
        Err(Failure::Unregistered)
    ));
    for time in [AT - 1, AT] {
        assert!(matches!(
            reg::verify(root(), bundle(), pin(), Some(time)),
            Err(Failure::EarlyIntake)
        ));
    }
    let active = reg::verify(root(), bundle(), pin(), Some(AT + 1)).unwrap();
    assert_eq!(active.registered_at_ms(), AT);
    b.manifest = bundle().manifest.clone();
    b.resolution.push(b' ');
    assert!(matches!(
        reg::verify(root(), &b, pin(), None),
        Err(Failure::Rewrite)
    ));
    let original = enrollment(47);
    let expected = original.commitments().address_commitment;
    let (_store, panel) = active.authorize(original, AT + 1).unwrap();
    assert_eq!(panel.address_commitment(), expected);
    assert!(panel.roster().is_none() && panel.intake().is_none());
    assert!(matches!(
        active.authorize(enrollment(48), AT + 1),
        Err(Failure::Rewrite)
    ));
    for bad in [
        vec![0; 64],
        vec![4; 63],
        vec![9; 64],
        vec![5; 65],
        [[0; 32], [5; 32]].concat(),
        [[4; 32], [0; 32]].concat(),
        [&[4; 32][..], &[5; 31]].concat(),
        [&[4; 32][..], &[5; 33]].concat(),
    ] {
        assert!(panel::seal(request(), bad.as_slice()).is_err());
    }
    eprintln!(
        "verified replay of all 32 sealed addresses, absent and changed manifests, early intake and pool replacement"
    );
}

#[test]
fn defer_masked() {
    let definition = registered();
    let r = definition.record();
    assert_eq!(r["arms"], json!(["F-02", "SL1-M1-CAND@1", "F-03"]));
    assert_eq!(r["defer"], false);
    for arm in r["arms"].as_array().unwrap() {
        for (kind, menu) in KINDS.into_iter().zip(MENUS) {
            assert_eq!(r["menus"][kind], json!(menu), "{arm} {kind}");
            assert!(!menu.contains(&"defer"));
        }
    }
    assert_eq!(r["empty_crew"], json!(["hold", "crew.hos_risk/1"]));
    assert_eq!(r["empty_order"], "decline");
    eprintln!("one legal mask across all enumerated turns and arms, with explicit empty choices");
}

#[test]
fn cap_unresolved_enrolled() {
    let cap = registered().record()["cap_ms"].as_u64().unwrap();
    assert_eq!(cap, 3_600_000);
    let gap = Some((2650, 500));
    for ms in [cap, cap + 1, u64::MAX] {
        let outcome = meter::adjudicate(ms, true, vec![], gap, 0);
        assert_eq!(outcome.status, Status::Unresolved);
        assert!(outcome.cap_reached && outcome.enrolled);
        assert_eq!(outcome.gap_denominator_cents, None);
    }
    let prior = meter::adjudicate(cap - 1, true, vec![], gap, 2149);
    assert_eq!(prior.status, Status::Exact);
    assert_eq!(prior.gap_denominator_cents, Some(2150));
    for (exact, values, envelope) in [
        (false, gap, 0),
        (true, None, 0),
        (true, gap, 2150),
        (true, Some((1, 1)), 0),
        (true, Some((i128::MAX, i128::MIN)), 0),
    ] {
        assert!(
            meter::adjudicate(1, exact, vec![], values, envelope)
                .gap_denominator_cents
                .is_none()
        );
    }
    let failed = meter::adjudicate(1, true, vec!["contract.pull".into()], gap, 0);
    assert!(failed.enrolled && failed.gap_denominator_cents.is_none());
    assert_eq!(failed.failed_f02_atoms, ["contract.pull"]);
    assert!(meter::AddressClock::start(&frr_bench::Allocation::Unpinned).is_err());
    assert!(meter::AddressClock::start(&frr_bench::Allocation::Cores(vec![2, 3])).is_err());
    eprintln!("a partial optimum, failed F-02, overflow or unresolved margin earns no exact gap");
}

// Independently rebuild both public commitments an author could update
// after widening the menu. The CV-7 envelope is outside the instance.
fn recommit_menu(record: &mut Value) {
    fn digest(domain: &[u8], mut value: Value) -> Value {
        value.sort_all_objects();
        let mut bytes = domain.to_vec();
        serde_json::to_writer(&mut bytes, &value).unwrap();
        json!(Digest::hash(&bytes))
    }
    let mut mask = json!({});
    for field in [
        "enumerated",
        "menus",
        "max_calls",
        "owner",
        "arms",
        "defer",
        "enumerated_defaults",
        "non_enumerated",
        "default_answers",
        "rfq_markup",
        "markup_basis",
        "quote_rule",
        "time_to_place_rule",
        "empty_order",
        "empty_crew",
        "crew_rule",
    ] {
        mask[field] = record.get(field).unwrap().clone();
    }
    record["mask_rules"] = digest(b"frr.mini.mask/v1\0", mask);
    let mut instance = record.as_object().unwrap().clone();
    for field in [
        "bead",
        "kind",
        "date",
        "commit",
        "lane",
        "runner",
        "run_dir_digest",
        "summary",
        "tests",
        "artifacts",
        "registered_at_ms",
        "instance_digest",
    ] {
        instance.remove(field).unwrap();
    }
    record["instance_digest"] = digest(b"frr.mini.instance/v1\0", Value::Object(instance));
}

#[test]
fn change_needs_new_version() {
    let registration = registered();
    let r = registration.record();
    registration.admit(r).unwrap();
    // Each proposed value leaves the other part of the pairing
    // unchanged. Both must be protected by the same version check.
    let mut changed_rule = r.clone();
    changed_rule["comparison_rule"] = json!("unpaired");
    assert_eq!(registration.admit(&changed_rule), Err(Failure::Rewrite));
    let mut changed_pair = r.clone();
    changed_pair["comparison"]["mini_world"] = r["comparison"]["shortline_world"].clone();
    assert_eq!(registration.admit(&changed_pair), Err(Failure::Rewrite));
    for k in r.as_object().unwrap().keys() {
        let mut proposed = r.clone();
        proposed.as_object_mut().unwrap().remove(k);
        assert_eq!(registration.admit(&proposed), Err(Failure::Rewrite), "{k}");
    }
    let mut edited = r.clone();
    recommit_menu(&mut edited);
    assert_eq!(
        &edited, r,
        "the original v1 commitments must reproduce first"
    );
    let calls = edited["menus"]["crew.call/1"].as_array_mut().unwrap();
    assert_eq!(
        calls.as_slice(),
        [json!("first-eligible"), json!("second-eligible")]
    );
    calls.push(json!("third-eligible"));
    recommit_menu(&mut edited);
    assert_ne!(edited["mask_rules"], r["mask_rules"]);
    assert_ne!(edited["instance_digest"], r["instance_digest"]);
    assert_eq!(edited["family"], r["family"]);
    assert_eq!(registration.admit(&edited), Err(Failure::Rewrite));
    let mut changed = serde_json::to_vec_pretty(&edited).unwrap();
    changed.push(b'\n');
    let b = Bundle {
        manifest: bundle().manifest.clone(),
        resolution: bundle().resolution.clone(),
        receipt: changed,
    };
    let Err(refusal) = reg::verify(root(), &b, pin(), None) else {
        panic!("same-version edit passed")
    };
    assert_eq!(refusal.report()["refusal_code"], 630);
    assert_eq!(refusal.exit(), 6);
    assert_eq!(refusal.report()["retry"], "never");
    eprintln!("RC-630 on deleted fields and a wider, rehashed crew menu under v1");
}

#[test]
fn hazard_card_inherited_digest() {
    let registration = registered();
    let r = registration.record();
    assert_eq!(r["hazard_card"], r["comparison"]["shortline_hazard_digest"]);
    assert_ne!(
        r["comparison"]["mini_world"],
        r["comparison"]["shortline_world"]
    );
    let mut changed = r.clone();
    changed["hazard_card"] = json!(Digest::hash(b"substitute"));
    assert_eq!(registration.admit(&changed), Err(Failure::Rewrite));
    let output = String::from_utf8(bundle().receipt.clone()).unwrap();
    for private in [
        "seed",
        "lambda0",
        "theta",
        "philox_world",
        "private_shippers",
    ] {
        assert!(!output.contains(private), "{private}");
    }
    eprintln!("paired evaluator rejected a substituted law, receipt carries opaque bindings");
}

#[test]
fn world_card_digest_bound() {
    let mut doc: Value = serde_json::from_slice(&bundle().manifest).unwrap();
    let real = panel::world_card().unwrap();
    assert_eq!(doc["bindings"]["world_card_digest"], json!(real));
    let fake = json!(Digest::hash(b"imaginary mini world"));
    doc["bindings"]["world_card_digest"] = fake.clone();
    doc["bindings"]["comparison"]["mini_card"] = fake;
    let changed = Bundle {
        manifest: serde_json::to_vec(&doc).unwrap(),
        receipt: bundle().receipt.clone(),
        resolution: bundle().resolution.clone(),
    };
    for trust in [pin(), Digest::hash(&changed.manifest)] {
        assert!(matches!(
            reg::verify(root(), &changed, trust, None),
            Err(Failure::Rewrite)
        ));
    }
    eprintln!("compared against independent generated v1 world card, including rewritten pairing");
}

#[test]
fn freeze_record_fields() {
    let registration = registered();
    let r = registration.record();
    assert_eq!(r["family"], "gen:shortline-mini/v1");
    let manifest: Value = serde_json::from_slice(&bundle().manifest).unwrap();
    let pair = &manifest["bindings"]["comparison"];
    assert!(pair.is_object());
    assert_eq!(&r["comparison"], pair);
    assert_eq!(r["comparison_rule"], "paired F-02");
    assert_eq!(pair["mini_card"], r["world_card_digest"]);
    assert_eq!(pair["shortline_card"], r["regimes"]["parent_card"]);
    eprintln!("the public v1 receipt retains both evaluator worlds and the paired F-02 rule");
    for key in [
        "instance_digest",
        "world_card_digest",
        "address_commitment",
        "campaign_commitment",
        "hazard_card",
        "mask_rules",
        "scorer",
        "counting_rule",
        "micro_fixture",
        "capture_record",
    ] {
        assert!(r[key].as_str().unwrap().parse::<Digest>().is_ok(), "{key}");
    }
    assert_eq!(r["address_count"], 32);
    assert_eq!(r["horizon_ms"], 604_800_000);
    assert_eq!(r["h_ext_ms"], 2_419_200_000_u64);
    assert_eq!(r["management_close"], json!(["treasury.close/1"]));
    assert_eq!(
        r["terminal_rule"],
        json!({"kind":"Continuation","policy":"F-02-handover@v","tail":true,
        "carry_obligations":true,"same_draws":true})
    );
    assert_eq!(r["enumerated"], json!(KINDS));
    assert_eq!(
        r["menus"]["commercial.rfq/1"],
        json!([
            "list",
            "marked-c3-in-band",
            "band-ceiling",
            "decline-if-unserved"
        ])
    );
    assert_eq!(
        r["menus"]["car.order/1"],
        json!(["nearest-1", "nearest-2", "earliest-1", "earliest-2"])
    );
    assert_eq!(
        r["menus"]["crew.call/1"],
        json!(["first-eligible", "second-eligible"])
    );
    assert_eq!(r["beta"], json!([2, 25]));
    assert_eq!(r["budget"], 8_388_608);
    assert_eq!(r["cap_ms"], meter::CAP_MS);
    assert_eq!(r["rfq_markup"], json!({"numerator":1,"denominator":10}));
    let rule = r["time_to_place_rule"].as_str().unwrap();
    for word in ["reported", "published", "Spot", "ManeuverWitness"] {
        assert!(rule.contains(word));
    }
    assert_eq!(r["kind"], "digest");
    let resolution = std::str::from_utf8(&bundle().resolution).unwrap();
    let header = xtask::ledger::front_matter(resolution).unwrap();
    assert!(xtask::ledger::event_problems(&header).is_empty());
    assert!(resolution.contains(&format!(
        "sha256:{}",
        xtask::ledger::sha256_hex(&bundle().receipt)
    )));
    assert!(resolution.contains(&reg::paths(AT).unwrap()[0]));
    assert!(resolution.contains(r["instance_digest"].as_str().unwrap()));
    eprintln!(
        "CV-7 fields and resolution citation, 7-day close, 28-day handover and terminal rule"
    );
}

#[test]
fn or1_c09_readings_stated() {
    let registration = registered();
    let r = registration.record();
    assert_eq!(r["acceptance_reading"], "full-inherited-set");
    assert_eq!(r["non_enumerated"], "mask-fixed-to-default");
    assert_eq!(r["owner"], "Agent(0)");
    let answers = r["default_answers"].as_object().unwrap();
    assert_eq!(answers.len(), 21);
    for (kind, answer) in answers {
        assert!(!KINDS.contains(&kind.as_str()));
        let dh = answer.as_str().unwrap();
        assert!(dh.starts_with("DH-") && dh.ends_with("@1"));
    }
    for (k, dh) in [
        (
            "commercial.contract_expiry/1",
            "DH-commercial-tariff-list@1",
        ),
        ("commercial.bill_audit/1", "DH-commercial-tariff-list@1"),
        ("car.empty_surplus/1", "DH-car-nearest-empty@1"),
        ("car.itinerary/1", "DH-car-nearest-empty@1"),
        ("treasury.close/1", "DH-treasury-hold@1"),
        ("crew.hos_risk/1", "DH-crew-firstout@1"),
    ] {
        assert_eq!(answers[k], dh);
    }
    let req = r["requirements"].as_array().unwrap();
    for atom in [
        "cons.cars",
        "cons.tons",
        "cons.money",
        "cons.fuel",
        "cons.crews",
        "cons.locomotives",
        "rule.hos",
        "rule.authority",
        "rule.brake_tests",
        "rule.authorized_speed",
        "rule.inspection",
        "rule.car_serviceability",
        "legal.common_carrier",
        "contract.*",
        "safety.hazard_noninferior",
    ] {
        assert!(req.contains(&json!(atom)), "{atom}");
    }
    let margins = r["margins"].as_object().unwrap();
    assert_eq!(margins.len(), 5);
    for endpoint in [
        "derailment",
        "train-to-train-conflict",
        "fatigue-error",
        "grade-crossing",
        "hazmat-release",
    ] {
        assert_eq!(margins[endpoint]["margin"], json!([1, 20]));
        assert_eq!(margins[endpoint]["normalization"], "Both");
        assert_eq!(
            margins[endpoint]["baseline"],
            if matches!(endpoint, "train-to-train-conflict" | "hazmat-release") {
                "ZeroStructural"
            } else {
                "Relative"
            }
        );
    }
    assert_eq!(
        margins["hazmat-release"]["link"],
        json!(["Consequence", "derailment"])
    );
    eprintln!("OR1-C09 covers all 24 turns, 12 Agent(0) desks and all five mandatory endpoints");
}
