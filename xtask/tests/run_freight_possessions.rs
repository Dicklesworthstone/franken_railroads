//! Maintenance owns real track capacity through completion and clearance.
//! Public-command tests join that protection to freight, actual duty/pay,
//! remote empty supply and checkpoint recovery on the synthetic shortline.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/possession-journey.json");
const FINISH: i64 = 100_000_000;
const GRANT: i64 = 25_000_000;
const WORK_START: i64 = 25_100_000;
const WORK_COMPLETE: i64 = 26_100_000;
const WINDOW_END: i64 = 26_200_000;
const RELEASE: i64 = 26_400_000;

fn path(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "freight-possession-{name}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn fixture() -> Value {
    serde_json::from_slice(FIXTURE).unwrap()
}

fn input(name: &str, scenario: &Value) -> PathBuf {
    let file = path(name);
    fs::write(&file, serde_json::to_vec(scenario).unwrap()).unwrap();
    file
}

fn run(file: &Path, until: i64, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(file)
        .args(["--until-ms", &until.to_string()])
        .args(extra)
        .output()
        .unwrap()
}

fn parsed(output: Output) -> Value {
    assert!(
        output.status.success(),
        "possession execution failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn refused(output: Output, reason: &str) {
    assert!(!output.status.success(), "invalid possession was accepted");
    assert!(
        output.stdout.is_empty(),
        "refusal published a success report"
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        error.to_ascii_lowercase().contains(reason),
        "expected {reason} in {error}"
    );
}

fn integer(value: &Value) -> i64 {
    value
        .as_i64()
        .or_else(|| value.as_str().and_then(|s| s.parse().ok()))
        .unwrap_or_else(|| panic!("missing exact integer: {value}"))
}

fn serial(value: &Value) -> u64 {
    serde_json::from_value::<frr_core::key::EntityKey>(value.clone())
        .unwrap()
        .serial()
}

fn maintenance(report: &Value) -> &Value {
    if report["onward"]["maintenance"].is_null() {
        &report["physical"]["maintenance"]
    } else {
        &report["onward"]["maintenance"]
    }
}

fn events(report: &Value) -> &[Value] {
    maintenance(report)["events"].as_array().unwrap()
}

fn crews(report: &Value) -> &Value {
    if report["onward"]["crews"].is_null() {
        &report["physical"]["crews"]
    } else {
        &report["onward"]["crews"]
    }
}

fn crew(report: &Value, train: u64) -> &Value {
    let train = train.to_string();
    crews(report)["coverage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["train"].as_str() == Some(train.as_str()))
        .unwrap()
}

fn journal(report: &Value, train: u64, employee: u64) -> &Value {
    crews(report)["actual_duties"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| serial(&row["train"]) == train && serial(&row["employee"]) == employee)
        .unwrap()
}

fn mandatory_pay(report: &Value, employee: u64) -> &Value {
    report["commercial"]["crew_pay"]["charges"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| {
            serial(&row["duty"]["train"]) == 1
                && serial(&row["duty"]["employee"]) == employee
                && row["kind"] == "activity:other_mandatory_service"
        })
        .unwrap()
}

fn incoming_arrival(report: &Value, car: &str) -> i64 {
    let row = report["physical"]["car_arrivals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["train"] == "1" && row["car"] == car)
        .unwrap();
    integer(&row["committed_by"]["t"])
}

fn messages<'a>(report: &'a Value, kind: &str) -> Vec<&'a Value> {
    report["commercial"]["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["message"]["kind"] == kind)
        .collect()
}

fn loaded_release(report: &Value, car: &str) -> i64 {
    let row = report["commercial"]["released_cars"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car)
        .unwrap();
    integer(&row["released_ms"])
}

#[test]
fn maintenance_holds_freight_and_pays_the_original_waiting_crew() {
    let scenario = fixture();
    let mut unobstructed = scenario.clone();
    unobstructed["physical"]["possessions"] = json!([]);
    let control = parsed(run(&input("control", &unobstructed), FINISH, &[]));
    let held = parsed(run(&input("protected", &scenario), FINISH, &[]));
    let resources = maintenance(&held)["resources"].as_array().unwrap();
    assert!(maintenance(&control).is_null());
    let topology = frr_gen::generate_topology(
        scenario["physical"]["card"].as_str().unwrap(),
        scenario["physical"]["seed"].as_u64().unwrap(),
    )
    .unwrap();
    assert_eq!(resources.len(), topology.graph.spans().len());
    for (index, (row, expected)) in resources.iter().zip(topology.graph.spans()).enumerate() {
        assert_eq!(row["unit"], json!(index + 1));
        let bytes: Vec<u8> = serde_json::from_value(row["span"].clone()).unwrap();
        let span = frr_net_schema::SpanRef::from_bytes(&bytes).unwrap();
        assert_eq!(&span, expected);
        assert_eq!(span.canonical_bytes(), bytes);
        assert_eq!(row["start_mm"].as_u64(), Some(span.start().offset().get()));
        assert_eq!(row["end_mm"].as_u64(), Some(span.end().offset().get()));
        assert_eq!(row["length_mm"].as_u64(), Some(span.length().get()));
        let (_, from, to) = topology
            .graph
            .edges()
            .iter()
            .find(|(link, _, _)| *link == expected.link().link)
            .unwrap();
        for (field, anchor) in [("from", from), ("to", to)] {
            let encoded = row[field].as_str().unwrap();
            let value = u128::from_str_radix(encoded, 16).unwrap();
            assert_eq!(value, anchor.get());
            assert_eq!(encoded, format!("{value:032x}"));
        }
    }
    let stages: Vec<_> = events(&held)
        .iter()
        .map(|row| row["stage"].as_str().unwrap())
        .collect();
    assert_eq!(
        stages,
        [
            "proposed",
            "granted",
            "work_started",
            "work_completed",
            "overrun",
            "released"
        ]
    );
    for row in events(&held) {
        assert_eq!(integer(&row["id"]), 1);
        assert!(!row["units"].as_array().unwrap().is_empty());
        assert_eq!(
            row["window"],
            scenario["physical"]["possessions"][0]["window"]
        );
        assert_eq!(integer(&row["grant_at_ms"]), GRANT);
        assert_eq!(integer(&row["work_start_ms"]), WORK_START);
        assert_eq!(integer(&row["work_complete_ms"]), WORK_COMPLETE);
        assert_eq!(integer(&row["release_at_ms"]), RELEASE);
    }
    let before = crew(&control, 1);
    let after = crew(&held, 1);
    let departure = integer(&after["departure_event"]["t"]);
    let delay = departure - integer(&before["departure_event"]["t"]);
    assert!(delay > 0, "the possession must affect an actual route");
    assert!(
        departure >= RELEASE,
        "completion alone did not release the track"
    );
    assert_eq!(
        after["requested_departure_ms"],
        before["requested_departure_ms"]
    );
    assert_eq!(after["actual_report_ms"], before["actual_report_ms"]);
    assert_eq!(after["engineer"], before["engineer"]);
    assert_eq!(after["conductor"], before["conductor"]);
    assert_eq!(
        incoming_arrival(&held, "1") - incoming_arrival(&control, "1"),
        delay,
        "the admitted hold must reach physical car arrival"
    );
    for row in crews(&held)["coverage"].as_array().unwrap() {
        let enter = integer(&row["operate_from_ms"]);
        let clear = integer(&row["operate_until_ms"]);
        assert!(
            clear <= GRANT || enter >= RELEASE,
            "train occupation overlaps whole-network possession: {row}"
        );
    }
    for employee in [101, 102] {
        let actual = journal(&held, 1, employee);
        assert_eq!(
            actual["reported_by"]["t"],
            journal(&control, 1, employee)["reported_by"]["t"]
        );
        let old_pay = mandatory_pay(&control, employee);
        let new_pay = mandatory_pay(&held, employee);
        assert_eq!(
            integer(&new_pay["quantity_ms"]) - integer(&old_pay["quantity_ms"]),
            delay,
            "every held millisecond remains mandatory actual duty"
        );
        assert_eq!(
            delay % 1000,
            0,
            "fixture uses whole-second maintenance delays"
        );
        assert_eq!(
            integer(&new_pay["cents"]) - integer(&old_pay["cents"]),
            delay / 1000,
            "the pinned 3600 cents/hour rate must price the actual wait"
        );
        assert_eq!(new_pay["earned_by"], actual["released_by"]);
    }
    assert_eq!(held["commercial"]["crew_pay"]["pricing_gaps"], json!([]));
    for period in held["commercial"]["management"]["periods"]
        .as_array()
        .unwrap()
    {
        assert_eq!(period["closing_cash_cents"], 10_000);
        assert_eq!(period["payments_cents"], 0);
    }
    eprintln!(
        "actual possession including clearance/overrun delays conserved freight and earns waiting-crew pay without inventing cash payments"
    );
}

#[test]
fn possession_facts_are_exact_at_horizons_and_active_holds_resume() {
    let scenario = fixture();
    let file = input("boundaries", &scenario);
    let full = parsed(run(&file, FINISH, &[]));
    let cuts = [
        (GRANT - 1, 0),
        (GRANT, 2),
        (WORK_START - 1, 2),
        (WORK_START, 3),
        (WORK_COMPLETE - 1, 3),
        (WORK_COMPLETE, 4),
        (WINDOW_END, 5),
        (RELEASE - 1, 5),
        (RELEASE, 6),
    ];
    let mut active_checkpoint = None;
    for (until, count) in cuts {
        let checkpoint = path("active.snapshot");
        let name = checkpoint.to_str().unwrap();
        let prefix = parsed(run(&file, until, &["--checkpoint", name]));
        assert_eq!(events(&prefix), &events(&full)[..count]);
        assert!(
            events(&prefix)
                .iter()
                .all(|row| integer(&row["committed_by"]["t"]) <= until)
        );
        if until < RELEASE {
            assert!(crew(&prefix, 1)["departure_event"].is_null());
            for employee in [101, 102] {
                let duty = journal(&prefix, 1, employee);
                assert!(duty["released_by"].is_null());
                assert_eq!(duty["open"]["activity"], "other_mandatory_service");
            }
        }
        if until == WORK_START || until == RELEASE - 1 {
            assert_eq!(
                parsed(run(&file, FINISH, &["--resume", name])),
                full,
                "restoring an active maintenance holder changed the journey"
            );
            active_checkpoint = Some(checkpoint);
        }
    }
    let checkpoint = active_checkpoint.unwrap();
    let saved = fs::read(&checkpoint).unwrap();
    let mut changed = scenario;
    changed["physical"]["possessions"][0]["window"]["end"] = json!(WINDOW_END + 1);
    refused(
        run(
            &input("changed-window", &changed),
            FINISH,
            &["--resume", checkpoint.to_str().unwrap()],
        ),
        "different scenario",
    );
    assert_eq!(fs::read(checkpoint).unwrap(), saved);
    eprintln!(
        "each possession stage appears at its exact commit, active and overrun snapshots preserve resource protection, and changed windows cannot resume old history"
    );
}

#[test]
fn maintenance_delays_remote_empty_supply_before_loading() {
    let mut scenario: Value = serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/physical-empty-supply.json"
    ))
    .unwrap();
    let control = parsed(run(&input("empty-control", &scenario), FINISH, &[]));
    scenario["physical"]["possessions"] = json!([{
        "id": 1, "tracks": "all",
        "window": {"start": 4_000_000, "end": 4_400_000},
        "setup_ms": 100_000, "work_ms": 400_000, "clearance_ms": 200_000
    }]);
    let file = input("empty-possession", &scenario);
    let held = parsed(run(&file, FINISH, &[]));
    assert_eq!(
        messages(&held, "empty_allocation"),
        messages(&control, "empty_allocation")
    );
    let departures = messages(&held, "empty_departure_report");
    let arrivals = messages(&held, "empty_arrival_report");
    assert_eq!(departures.len(), 1);
    assert_eq!(arrivals.len(), 1);
    assert!(integer(&departures[0]["at_ms"]) >= 4_700_000);
    assert!(integer(&departures[0]["message"]["traffic_hold_ms"]) > 0);
    assert!(
        integer(&arrivals[0]["at_ms"])
            > integer(&messages(&control, "empty_arrival_report")[0]["at_ms"])
    );
    assert_eq!(loaded_release(&held, "1"), loaded_release(&control, "1"));
    assert!(loaded_release(&held, "2") > loaded_release(&control, "2"));
    let setout = integer(&arrivals[0]["at_ms"]);
    let before = parsed(run(&file, setout - 1, &[]));
    assert!(messages(&before, "empty_arrival_report").is_empty());
    assert!(
        messages(&before, "placed")
            .iter()
            .all(|row| row["message"]["car"] != "2")
    );
    eprintln!(
        "maintenance protects the empty phase too: the same allocated remote car arrives and loads later while local stock and earlier allocation remain unchanged"
    );
}

#[test]
fn malformed_or_overlapping_possessions_cannot_publish_a_journey() {
    for (pointer, value) in [
        ("/tracks", json!([])),
        ("/tracks", json!([4_000_000_000_u32])),
        ("/work_ms", json!(0)),
        ("/window/end", json!(GRANT)),
        ("/clearance_ms", json!(u64::MAX)),
    ] {
        let mut scenario = fixture();
        *scenario["physical"]["possessions"][0]
            .pointer_mut(pointer)
            .unwrap() = value;
        refused(
            run(&input("malformed", &scenario), FINISH, &[]),
            "possession",
        );
    }
    for duplicate_identity in [false, true] {
        let mut scenario = fixture();
        let mut conflict = scenario["physical"]["possessions"][0].clone();
        if !duplicate_identity {
            conflict["id"] = json!(2);
        }
        scenario["physical"]["possessions"]
            .as_array_mut()
            .unwrap()
            .push(conflict);
        refused(
            run(&input("conflict", &scenario), FINISH, &[]),
            "possession",
        );
    }
    eprintln!(
        "invalid resources, empty work, nonpositive windows, time overflow, duplicate identity and incompatible work holders refuse without publishing success"
    );
}

#[test]
fn adjacent_possessions_release_and_reacquire_without_a_train_entry_gap() {
    let mut scenario = fixture();
    scenario["physical"]["possessions"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id": 2, "tracks": "all",
            "window": {"start": RELEASE, "end": RELEASE + 100_000},
            "work_ms": 100_000
        }));
    let file = input("adjacent", &scenario);
    let full = parsed(run(&file, FINISH, &[]));
    let at = parsed(run(&file, RELEASE, &[]));
    assert!(crew(&at, 1)["departure_event"].is_null());
    assert!(
        integer(&crew(&full, 1)["departure_event"]["t"]) >= RELEASE + 100_000,
        "same-tick possession exchange admitted a train between holders"
    );
    for id in [1, 2] {
        assert_eq!(
            events(&full)
                .iter()
                .filter(|row| integer(&row["id"]) == id && row["stage"] == "released")
                .count(),
            1
        );
    }
    let first_release = events(&at)
        .iter()
        .find(|row| integer(&row["id"]) == 1 && row["stage"] == "released")
        .unwrap();
    let second_grant = events(&at)
        .iter()
        .find(|row| integer(&row["id"]) == 2 && row["stage"] == "granted")
        .unwrap();
    assert_eq!(
        first_release["committed_by"]["t"],
        second_grant["committed_by"]["t"]
    );
    let mut reversed = scenario;
    reversed["physical"]["possessions"]
        .as_array_mut()
        .unwrap()
        .reverse();
    let reordered = parsed(run(&input("reversed", &reversed), FINISH, &[]));
    assert_eq!(events(&reordered), events(&full));
    assert_eq!(
        reordered["commercial"]["crew_pay"]["charges"],
        full["commercial"]["crew_pay"]["charges"]
    );
    eprintln!(
        "adjacent work holders exchange protection at release-before-entry and declaration order does not change actual maintenance or wages"
    );
}
