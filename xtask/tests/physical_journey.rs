//! Follow real onward custody, departure, recovery and terminal arrival.
use frr_core::ContentHash;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/physical-journey.json");
const FINISH: i64 = 50_000_000;

fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "physical-journey-{name}-{}.json",
        std::process::id()
    ))
}
fn input(name: &str, value: &Value) -> PathBuf {
    let p = path(name);
    fs::write(&p, serde_json::to_vec(value).unwrap()).unwrap();
    p
}
fn fixture() -> Value {
    serde_json::from_slice(FIXTURE).unwrap()
}
fn run(p: &Path, until: i64, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(p)
        .args(["--until-ms", &until.to_string()])
        .args(extra)
        .output()
        .unwrap()
}
fn parsed(result: Output) -> Value {
    assert!(
        result.status.success(),
        "journey execution failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    serde_json::from_slice(&result.stdout).unwrap()
}
fn refused(result: Output, reason: &str) {
    assert!(
        !result.status.success(),
        "{reason}: unsupported physical execution was accepted"
    );
    assert!(
        result.stdout.is_empty(),
        "{reason}: refusal emitted a successful observer report"
    );
}
fn execution<'a>(report: &'a Value, car: &str, revision: u64) -> &'a Value {
    report["onward"]["executions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car && row["revision"] == revision)
        .unwrap_or_else(|| panic!("no execution for car {car} revision {revision}: {report}"))
}
fn destination<'a>(report: &'a Value, car: &str) -> &'a Value {
    report["onward"]["destination_arrivals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car)
        .unwrap_or_else(|| panic!("no destination arrival for car {car}: {report}"))
}
fn active<'a>(report: &'a Value, car: &str) -> &'a Value {
    report["active"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car)
        .unwrap()
}
fn delivered<'a>(report: &'a Value, car: &str) -> &'a Value {
    report["delivered_reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car)
        .unwrap()
}
fn tick(event: &Value) -> i64 {
    event["t"].as_i64().unwrap()
}
fn contains_car(value: &Value, car: &str) -> bool {
    value.as_array().unwrap().iter().any(|item| item == car)
}
fn location<'a>(report: &'a Value, car: &str) -> &'a Value {
    &report["onward"]["car_locations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car)
        .unwrap()["location"]
}
fn no_future_facts(report: &Value, until: i64) {
    for row in report["onward"]["executions"].as_array().unwrap() {
        assert!(row["activated_ms"].as_i64().unwrap() <= until);
        for field in ["departure_event", "arrival_event"] {
            if !row[field].is_null() {
                assert!(tick(&row[field]) <= until, "{field} leaked beyond {until}");
            }
        }
    }
    for row in report["onward"]["destination_arrivals"].as_array().unwrap() {
        assert!(row["arrived_ms"].as_i64().unwrap() <= until);
    }
    for row in report["onward"]["committed_transfers"].as_array().unwrap() {
        assert!(row["at_ms"].as_i64().unwrap() <= until);
    }
    for row in report["onward"]["car_departures"].as_array().unwrap() {
        assert!(tick(&row["committed_by"]) <= until);
    }
    for row in report["onward"]["dispatch"].as_array().unwrap() {
        assert!(row["requested_departure_ms"].as_i64().unwrap() <= until);
        if !row["departure_event"].is_null() {
            assert!(tick(&row["departure_event"]) <= until);
        }
    }
    for row in report["delivered_reports"].as_array().unwrap() {
        assert!(row["delivered_ms"].as_i64().unwrap() <= until);
    }
}

#[test]
fn actual_onward_carriage_preserves_original_miss_and_recovers_to_destination() {
    let scenario = fixture();
    let p = input("whole-journey", &scenario);
    let whole = parsed(run(&p, FINISH, &[]));
    assert_eq!(
        whole["scope"],
        "synthetic_physical_onward_carriage_and_delivered_recovery"
    );
    assert_eq!(whole["reality"], "no-claim");
    assert_eq!(whole["status"], "completed");
    assert_eq!(whole["eligible_at_cutoff"], 1);
    assert_eq!(whole["missed"], 1);
    assert_eq!(whole["replacements"], 1);
    assert_eq!(whole["boarded"], 2);
    assert_eq!(whole["connections_made"], 2);
    assert_eq!(whole["onward"]["connections_made"], 2);

    let original = execution(&whole, "1", 0);
    let missed = execution(&whole, "2", 0);
    let recovered = execution(&whole, "2", 1);
    assert_eq!(original["train"], "3");
    assert_eq!(original["leg"], 1);
    assert_eq!(original["status"], "arrived");
    assert_eq!(original["made_connection"], true);
    assert_eq!(missed["status"], "missed");
    assert_eq!(missed["made_connection"], false);
    assert!(missed["departure_event"].is_null() && missed["arrival_event"].is_null());
    assert_eq!(recovered["train"], "4");
    assert_eq!(recovered["leg"], 0);
    assert_eq!(recovered["status"], "arrived");
    assert_eq!(recovered["made_connection"], true);
    assert_ne!(missed["run"], recovered["run"]);
    assert_ne!(missed["itinerary_digest"], recovered["itinerary_digest"]);
    assert_eq!(whole["onward"]["executions"].as_array().unwrap().len(), 3);

    let cutoff = scenario["timetable"]["services"][1]["cutoff_ms"]
        .as_i64()
        .unwrap();
    let before = parsed(run(&p, cutoff - 1, &[]));
    assert_eq!(before["eligible_at_cutoff"], 0);
    assert_eq!(before["boarded"], 0);
    assert_eq!(before["connections_made"], 0);
    assert_eq!(execution(&before, "1", 0)["status"], "awaiting_boarding");
    assert!(
        before["onward"]["car_departures"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    no_future_facts(&before, cutoff - 1);

    let closed = parsed(run(&p, cutoff, &[]));
    assert_eq!(closed["eligible_at_cutoff"], 1);
    assert_eq!(closed["missed"], 1);
    assert_eq!(
        closed["boarded"], 0,
        "eligibility at the close is not actual carriage"
    );
    assert_eq!(
        execution(&closed, "1", 0)["status"],
        "eligible_awaiting_departure"
    );
    assert_eq!(execution(&closed, "2", 0)["status"], "missed");
    assert!(
        closed["onward"]["destination_arrivals"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    let departure = tick(&original["departure_event"]);
    assert_eq!(
        departure,
        scenario["timetable"]["services"][1]["depart_ms"]
            .as_i64()
            .unwrap()
    );
    let waiting = parsed(run(&p, departure - 1, &[]));
    assert_eq!(waiting["boarded"], 0);
    assert_eq!(
        execution(&waiting, "1", 0)["status"],
        "eligible_awaiting_departure"
    );
    let departed = parsed(run(&p, departure, &[]));
    assert_eq!(departed["boarded"], 1);
    assert_eq!(execution(&departed, "1", 0)["status"], "departed");
    assert!(execution(&departed, "1", 0)["arrival_event"].is_null());
    assert!(
        departed["onward"]["destination_arrivals"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    let arrival = tick(&original["arrival_event"]);
    assert!(arrival > departure);
    let before_arrival = parsed(run(&p, arrival - 1, &[]));
    assert_eq!(execution(&before_arrival, "1", 0)["status"], "departed");
    assert!(
        before_arrival["onward"]["destination_arrivals"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let arrived = parsed(run(&p, arrival, &[]));
    assert_eq!(execution(&arrived, "1", 0)["status"], "arrived");
    assert_eq!(destination(&arrived, "1")["arrived_ms"], arrival);

    assert_eq!(whole["history"].as_array().unwrap().len(), 1);
    assert_eq!(whole["history"][0]["car"], "2");
    assert_eq!(whole["history"][0]["revision"], 0);
    assert_eq!(
        whole["history"][0]["itinerary_digest"],
        missed["itinerary_digest"]
    );
    assert_eq!(
        active(&whole, "2")["itinerary_digest"],
        recovered["itinerary_digest"]
    );
    assert_eq!(active(&whole, "2")["promise"], "7");
    assert_eq!(active(&whole, "2")["promised_delivery_ms"], 34_800_000);
    assert_eq!(active(&whole, "2")["planned_delivery_ms"], 38_400_000);
    assert_eq!(destination(&whole, "2")["promise"], "7");
    assert_eq!(destination(&whole, "2")["promised_delivery_ms"], 34_800_000);
    for car in ["1", "2"] {
        let arrived = destination(&whole, car);
        let actual = arrived["arrived_ms"].as_i64().unwrap();
        let promised = arrived["promised_delivery_ms"].as_i64().unwrap();
        assert_eq!(
            arrived["arrival_lateness_ms"],
            (actual - promised).max(0).to_string()
        );
        assert_eq!(
            arrived["committed_by"],
            execution(&whole, car, u64::from(car == "2"))["arrival_event"]
        );
    }
    assert_eq!(
        whole["onward"]["destination_arrivals"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(location(&whole, "1")["train"], "3");
    assert_eq!(location(&whole, "2")["train"], "4");
    assert_eq!(
        whole["onward"]["scope"], "finite_physical_onward_carriage_and_terminal_arrival",
        "terminal arrival must not be relabeled customer delivery"
    );

    let raw = whole["onward"]["car_departures"].as_array().unwrap();
    assert_eq!(
        raw.len(),
        4,
        "two genuine parked cars and two transferred cars depart"
    );
    for (car, train) in [("1", "3"), ("2", "4"), ("30", "3"), ("21", "4")] {
        assert_eq!(
            raw.iter()
                .filter(|row| row["car"] == car && row["train"] == train)
                .count(),
            1,
            "car {car} must depart on its actual conserved train exactly once"
        );
    }
    for (car, train, revision) in [("1", "3", 0), ("2", "4", 1)] {
        let moves = whole["onward"]["committed_transfers"].as_array().unwrap();
        let setouts: Vec<_> = moves
            .iter()
            .filter(|row| contains_car(&row["set_out"], car))
            .collect();
        let pickups: Vec<_> = moves
            .iter()
            .filter(|row| contains_car(&row["pick_up"], car))
            .collect();
        assert_eq!(setouts.len(), 1);
        assert_eq!(pickups.len(), 1);
        assert_eq!(setouts[0]["train"], "1");
        assert_eq!(pickups[0]["train"], train);
        let setout = setouts[0]["at_ms"].as_i64().unwrap();
        let pickup = pickups[0]["at_ms"].as_i64().unwrap();
        assert!(setout < pickup);
        assert!(pickup < tick(&execution(&whole, car, revision)["departure_event"]));
    }
    no_future_facts(&whole, FINISH);
}

#[test]
fn replacement_actuation_waits_for_the_delivered_report_and_keeps_the_old_attempt() {
    let scenario = fixture();
    let p = input("recovery-clock", &scenario);
    let whole = parsed(run(&p, FINISH, &[]));
    let delivered_at = delivered(&whole, "2")["delivered_ms"].as_i64().unwrap();
    let before = parsed(run(&p, delivered_at - 1, &[]));
    assert_eq!(before["replacements"], 0);
    assert_eq!(active(&before, "2")["revision"], 0);
    assert!(before["delivered_reports"].as_array().unwrap().is_empty());
    assert!(
        before["onward"]["executions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["revision"] == 0),
        "private future planning cannot leak a replacement before report delivery"
    );
    assert!(
        before["onward"]["committed_transfers"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| !contains_car(&row["pick_up"], "2")),
        "recovery pickup must not precede adoption"
    );
    assert_eq!(location(&before, "2")["external_custodian"], 1);
    no_future_facts(&before, delivered_at - 1);

    let adopted = parsed(run(&p, delivered_at, &[]));
    assert_eq!(adopted["replacements"], 1);
    assert_eq!(active(&adopted, "2")["revision"], 1);
    assert_eq!(execution(&adopted, "2", 1)["activated_ms"], delivered_at);
    assert_eq!(execution(&adopted, "2", 1)["status"], "awaiting_boarding");
    assert_eq!(execution(&adopted, "2", 1)["made_connection"], false);
    assert_eq!(execution(&adopted, "2", 0)["status"], "missed");
    assert_eq!(adopted["history"].as_array().unwrap().len(), 1);
    assert_eq!(adopted["missed"], 1);
    no_future_facts(&adopted, delivered_at);
}

#[test]
fn additional_terminal_server_moves_both_cars_on_the_original_physical_train() {
    let mut scenario = fixture();
    scenario["physical"]["yards"][1]["servers"] = json!(2);
    let report = parsed(run(&input("two-servers", &scenario), FINISH, &[]));
    assert_eq!(report["eligible_at_cutoff"], 2);
    assert_eq!(report["missed"], 0);
    assert_eq!(report["replacements"], 0);
    assert_eq!(report["boarded"], 2);
    assert_eq!(report["onward"]["executions"].as_array().unwrap().len(), 2);
    assert!(report["history"].as_array().unwrap().is_empty());
    assert!(report["delivered_reports"].as_array().unwrap().is_empty());
    assert!(
        report["physical"]["terminal_completions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["queue_ms"] == "0")
    );
    for car in ["1", "2"] {
        assert_eq!(execution(&report, car, 0)["train"], "3");
        assert_eq!(execution(&report, car, 0)["status"], "arrived");
        assert_eq!(execution(&report, car, 0)["made_connection"], true);
        assert_eq!(location(&report, car)["train"], "3");
    }
    assert_eq!(
        execution(&report, "1", 0)["departure_event"],
        execution(&report, "2", 0)["departure_event"],
        "both actual members share the same committed first entry"
    );
}

#[test]
fn departure_hold_delays_connection_credit_without_rewriting_cutoff_eligibility() {
    let scenario = fixture();
    let normal = parsed(run(&input("hold-normal", &scenario), FINISH, &[]));
    let normal_departure = tick(&execution(&normal, "1", 0)["departure_event"]);
    let mut held = scenario;
    held["physical"]["onward"][0]["departure_delay_ms"] = json!(120_000);
    let p = input("hold-delayed", &held);
    let complete = parsed(run(&p, FINISH, &[]));
    let held_departure = tick(&execution(&complete, "1", 0)["departure_event"]);
    assert_eq!(held_departure, normal_departure + 120_000);
    assert_eq!(complete["eligible_at_cutoff"], normal["eligible_at_cutoff"]);
    assert_eq!(complete["missed"], normal["missed"]);
    assert_eq!(
        complete["physical"]["car_arrivals"],
        normal["physical"]["car_arrivals"]
    );

    for until in [normal_departure, held_departure - 1] {
        let waiting = parsed(run(&p, until, &[]));
        assert_eq!(waiting["boarded"], 0);
        assert_eq!(waiting["eligible_at_cutoff"], 1);
        assert_eq!(
            execution(&waiting, "1", 0)["status"],
            "eligible_awaiting_departure"
        );
        assert_eq!(execution(&waiting, "1", 0)["made_connection"], false);
        assert_eq!(
            location(&waiting, "1")["train"],
            "3",
            "pickup alone is not departure"
        );
        no_future_facts(&waiting, until);
    }
    let departed = parsed(run(&p, held_departure, &[]));
    assert_eq!(departed["boarded"], 1);
    assert_eq!(execution(&departed, "1", 0)["status"], "departed");
}

#[test]
fn force_checked_onward_speed_changes_actual_arrival_while_preserving_custody() {
    let scenario = fixture();
    let fast = parsed(run(&input("speed-fast", &scenario), FINISH, &[]));
    let mut slower = scenario;
    slower["physical"]["onward"][0]["speed_limit_mm_s"] = json!(8_000);
    // Keep the separate recovery service clear of the deliberately slower run.
    slower["physical"]["onward"][1]["departure_delay_ms"] = json!(6_000_000);
    let slow = parsed(run(&input("speed-slow", &slower), FINISH, &[]));
    assert_eq!(
        execution(&slow, "1", 0)["departure_event"],
        execution(&fast, "1", 0)["departure_event"]
    );
    assert!(
        tick(&execution(&slow, "1", 0)["arrival_event"])
            > tick(&execution(&fast, "1", 0)["arrival_event"]),
        "actual speed-constrained route timing must reach terminal arrival"
    );
    assert_eq!(
        slow["physical"]["car_arrivals"],
        fast["physical"]["car_arrivals"]
    );
    assert_eq!(slow["eligible_at_cutoff"], fast["eligible_at_cutoff"]);
    assert_eq!(slow["boarded"], 2);
    assert_eq!(location(&slow, "1")["train"], "3");
    assert_eq!(location(&slow, "2")["train"], "4");
    assert_eq!(destination(&slow, "2")["promised_delivery_ms"], 34_800_000);
    assert!(
        destination(&slow, "2")["arrival_lateness_ms"]
            .as_str()
            .unwrap()
            .parse::<i64>()
            .unwrap()
            > 0,
        "late physical arrival must preserve the original promise"
    );
}

#[test]
fn congested_onward_dispatch_waits_causally_and_resumes_exactly() {
    let mut scenario: Value = serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/congested-journey.json"
    ))
    .unwrap();
    // The 20,629,843 mm path is clear in under 44 minutes at 8,000 mm/s,
    // before the recovery's departure an hour later. At 2,000 mm/s the
    // express still occupies shared track when the recovery catches it.
    // The caller supplies no artificial recovery delay.
    let p = input("congested-automatic-hold", &scenario);
    let whole = parsed(run(&p, FINISH, &[]));
    assert_eq!(whole["status"], "completed");
    assert_eq!(whole["connections_made"], 2);
    assert_eq!(execution(&whole, "2", 0)["status"], "missed");
    assert_eq!(execution(&whole, "2", 1)["status"], "arrived");
    let requested = scenario["timetable"]["services"][2]["depart_ms"]
        .as_i64()
        .unwrap();
    let departure = tick(&execution(&whole, "2", 1)["departure_event"]);
    assert!(
        departure > requested,
        "recovery must wait for conflicting track or turnout clearance"
    );
    // The binding 7,713,410 mm track clears at 40,793,973. The faster
    // train reaches its entrance 788,159 ms after departure, so this is
    // the first admissible departure, including the express's 64 m tail.
    assert_eq!(departure, 40_793_973 - 788_159);
    let dispatch = |report: &Value| {
        report["onward"]["dispatch"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["train"] == "4")
            .cloned()
    };
    assert_eq!(
        dispatch(&whole).unwrap()["traffic_wait_ms"],
        (departure - requested).to_string()
    );

    // A speed control removes the actual overlap, without changing either
    // booked departure or manufacturing a traffic wait for every train.
    let mut clear_scenario = scenario.clone();
    clear_scenario["physical"]["onward"][0]["speed_limit_mm_s"] = json!(8_000);
    let clear = parsed(run(
        &input("congested-clear-control", &clear_scenario),
        FINISH,
        &[],
    ));
    assert_eq!(
        tick(&execution(&clear, "2", 1)["departure_event"]),
        requested
    );
    assert_eq!(dispatch(&clear).unwrap()["traffic_wait_ms"], "0");
    assert!(tick(&execution(&clear, "1", 0)["arrival_event"]) < requested);
    assert_eq!(clear["connections_made"], whole["connections_made"]);
    assert_eq!(
        clear["physical"]["car_arrivals"],
        whole["physical"]["car_arrivals"]
    );
    assert_eq!(clear["eligible_at_cutoff"], whole["eligible_at_cutoff"]);
    assert!(
        destination(&clear, "2")["arrived_ms"].as_i64().unwrap()
            < destination(&whole, "2")["arrived_ms"].as_i64().unwrap(),
        "removing the track conflict must improve actual destination arrival"
    );
    assert!(
        dispatch(&parsed(run(&p, requested - 1, &[]))).is_none(),
        "future queue admission must stay private"
    );
    for until in [requested, departure - 1] {
        let held = parsed(run(&p, until, &[]));
        let row = dispatch(&held).unwrap();
        assert_eq!(row["status"], "held_for_traffic");
        assert_eq!(row["traffic_wait_ms"], (until - requested).to_string());
        assert!(row["departure_event"].is_null());
        assert_eq!(
            execution(&held, "2", 1)["status"],
            "eligible_awaiting_departure"
        );
        assert_eq!(location(&held, "2")["train"], "4");
        no_future_facts(&held, until);
    }
    let started = parsed(run(&p, departure, &[]));
    assert_eq!(dispatch(&started).unwrap()["status"], "departed");
    assert_eq!(execution(&started, "2", 1)["status"], "departed");
    no_future_facts(&started, departure);
    assert_eq!(destination(&whole, "2")["promised_delivery_ms"], 34_800_000);
    assert!(
        destination(&whole, "2")["arrival_lateness_ms"]
            .as_str()
            .unwrap()
            .parse::<u64>()
            .unwrap()
            > 0,
        "traffic delay must reach actual arrival against the original promise"
    );

    let cp = path("congested-wait-checkpoint");
    let paused = parsed(run(
        &p,
        departure - 1,
        &["--checkpoint", cp.to_str().unwrap()],
    ));
    no_future_facts(&paused, departure - 1);
    assert_eq!(
        parsed(run(&p, FINISH, &["--resume", cp.to_str().unwrap()])),
        whole,
        "restoring during a traffic hold must preserve exact execution and history"
    );

    // Equal requested departures have a stable dated-service tie-break. JSON
    // ordering must not decide which train reserves the route first.
    scenario["physical"]["onward"][0]["departure_delay_ms"] = json!(3_600_000);
    let first = parsed(run(&input("congested-tie-first", &scenario), FINISH, &[]));
    scenario["physical"]["onward"]
        .as_array_mut()
        .unwrap()
        .reverse();
    let permuted = parsed(run(
        &input("congested-tie-permuted", &scenario),
        FINISH,
        &[],
    ));
    for field in [
        "dispatch",
        "car_departures",
        "destination_arrivals",
        "committed_transfers",
        "movement_trace",
    ] {
        assert_eq!(
            first["onward"][field], permuted["onward"][field],
            "service input order changed {field}"
        );
    }
}

#[test]
fn combined_checkpoints_resume_across_transfer_departure_recovery_and_arrival() {
    let scenario = fixture();
    let p = input("checkpoint-boundaries", &scenario);
    let whole = parsed(run(&p, FINISH, &[]));
    let incoming = tick(&whole["physical"]["terminal_completions"][0]["arrived_by"]);
    let completed = tick(&whole["physical"]["terminal_completions"][0]["finished_by"]);
    let delivered_at = delivered(&whole, "2")["delivered_ms"].as_i64().unwrap();
    let first_departure = tick(&execution(&whole, "1", 0)["departure_event"]);
    let later_departure = tick(&execution(&whole, "2", 1)["departure_event"]);
    let first_arrival = tick(&execution(&whole, "1", 0)["arrival_event"]);
    let later_arrival = tick(&execution(&whole, "2", 1)["arrival_event"]);
    let mut boundaries = BTreeSet::from([
        25_800_000,
        incoming - 1,
        incoming,
        completed,
        30_000_000,
        first_departure - 1,
        first_departure,
        delivered_at - 1,
        delivered_at,
        33_600_000,
        later_departure,
        first_arrival - 1,
        first_arrival,
        later_arrival - 1,
        later_arrival,
        FINISH,
    ]);
    for transfer in whole["onward"]["committed_transfers"].as_array().unwrap() {
        boundaries.insert(transfer["at_ms"].as_i64().unwrap());
    }
    for until in boundaries {
        let cp = path(&format!("checkpoint-{until}"));
        let paused = parsed(run(&p, until, &["--checkpoint", cp.to_str().unwrap()]));
        no_future_facts(&paused, until);
        let resumed = parsed(run(&p, FINISH, &["--resume", cp.to_str().unwrap()]));
        assert_eq!(
            resumed, whole,
            "onward custody, occurrence, actual arrival or original miss changed after {until}"
        );
    }
}

#[test]
fn rehashed_onward_snapshots_and_changed_sources_are_rejected() {
    let scenario = fixture();
    let p = input("snapshot-source", &scenario);
    let cp = path("snapshot-complete");
    let whole = parsed(run(&p, FINISH, &["--checkpoint", cp.to_str().unwrap()]));
    let saved: Value = serde_json::from_slice(&fs::read(&cp).unwrap()).unwrap();
    assert_eq!(saved["schema"], "frr.boarding-recovery-snapshot/v3");
    for (field, digest) in [
        ("movement", "movement_digest"),
        ("recovery_boarding", "recovery_boarding_digest"),
    ] {
        let mut forged = saved.clone();
        let mut bytes: Vec<u8> = serde_json::from_value(forged["onward"][field].clone()).unwrap();
        if field == "movement" {
            let tag = b"frr-kernel/origin-departure/v1\0";
            let index = bytes
                .windows(tag.len())
                .rposition(|part| part == tag)
                .unwrap()
                + tag.len();
            bytes[index + 24..index + 32].copy_from_slice(&0_u64.to_be_bytes());
        } else {
            bytes[0] ^= 1;
        }
        forged["onward"][field] = json!(bytes);
        forged["onward"][digest] = json!(ContentHash::hash(&bytes));
        let bad = input(&format!("snapshot-forged-{field}"), &forged);
        refused(
            run(&p, FINISH, &["--resume", bad.to_str().unwrap()]),
            "new envelope hash cannot authorize different committed onward state",
        );
    }
    let mut changed = scenario;
    changed["physical"]["onward"][0]["departure_delay_ms"] = json!(1_000);
    refused(
        run(
            &input("snapshot-changed-source", &changed),
            FINISH,
            &["--resume", cp.to_str().unwrap()],
        ),
        "changed force/timing source cannot resume an old onward checkpoint",
    );
    assert_eq!(
        parsed(run(&p, FINISH, &["--resume", cp.to_str().unwrap()])),
        whole,
        "same-horizon restore must not duplicate transfer, departure, arrival or recovery"
    );
}

#[test]
fn a_waiting_onward_formation_departs_only_with_its_committed_customer_pickup() {
    let mut scenario = fixture();
    scenario["physical"]["onward"][0]["cars"] = json!([]);
    let p = input("customer-formed-journey", &scenario);
    let whole = parsed(run(&p, FINISH, &[]));
    assert_eq!(whole["connections_made"], 2);
    assert_eq!(whole["missed"], 1);
    assert_eq!(whole["replacements"], 1);
    assert_eq!(execution(&whole, "1", 0)["train"], "3");
    assert_eq!(execution(&whole, "1", 0)["status"], "arrived");
    assert_eq!(execution(&whole, "2", 1)["train"], "4");
    assert_eq!(execution(&whole, "2", 1)["status"], "arrived");

    let departures = whole["onward"]["car_departures"].as_array().unwrap();
    let members: BTreeSet<_> = departures
        .iter()
        .map(|row| (row["car"].as_str().unwrap(), row["train"].as_str().unwrap()))
        .collect();
    assert_eq!(
        departures.len(),
        3,
        "no duplicate departure or invented seed car"
    );
    assert_eq!(
        members,
        BTreeSet::from([("1", "3"), ("2", "4"), ("21", "4")])
    );

    let transfers = whole["onward"]["committed_transfers"].as_array().unwrap();
    let pickup: Vec<_> = transfers
        .iter()
        .filter(|row| row["train"] == "3" && contains_car(&row["pick_up"], "1"))
        .collect();
    assert_eq!(pickup.len(), 1);
    assert_eq!(pickup[0]["pick_up"], json!(["1"]));
    let setout: Vec<_> = transfers
        .iter()
        .filter(|row| contains_car(&row["set_out"], "1"))
        .collect();
    assert_eq!(setout.len(), 1);
    assert_eq!(setout[0]["train"], "1");
    let picked_up = pickup[0]["at_ms"].as_i64().unwrap();
    let departure = tick(&execution(&whole, "1", 0)["departure_event"]);
    assert!(setout[0]["at_ms"].as_i64().unwrap() < picked_up);
    assert!(picked_up < departure);
    assert!(tick(&execution(&whole, "1", 0)["arrival_event"]) > departure);

    let checkpoint = path("customer-formation-before-pickup");
    let before = parsed(run(
        &p,
        picked_up - 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    ));
    assert_eq!(location(&before, "1")["external_custodian"], 1);
    assert!(
        before["onward"]["car_departures"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["train"] != "3"),
        "a waiting formation cannot depart before its pickup"
    );
    no_future_facts(&before, picked_up - 1);
    let picked = parsed(run(&p, picked_up, &[]));
    assert_eq!(location(&picked, "1")["train"], "3");
    assert!(
        picked["onward"]["car_departures"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["train"] != "3"),
        "pickup alone is not an actual departure"
    );
    assert_eq!(
        parsed(run(&p, FINISH, &["--resume", checkpoint.to_str().unwrap()],)),
        whole,
        "restoring a waiting formation changed its actual members or recovery"
    );
    eprintln!(
        "an initially empty onward service forms from its conserved customer car without a seed, early departure or replay drift"
    );
}

#[test]
fn invalid_custody_duplicates_carrier_and_destination_are_refused() {
    let original = fixture();
    for (name, pointer, value) in [
        (
            "already-on-inbound",
            "/physical/onward/0/cars",
            json!([30, 1]),
        ),
        ("double-parked-car", "/physical/onward/1/cars", json!([30])),
        ("duplicate-train", "/physical/onward/1/train", json!(3)),
        (
            "wrong-service-date",
            "/physical/onward/0/service_day",
            json!(1),
        ),
        ("wrong-carrier", "/timetable/services/1/carrier", json!(202)),
        (
            "unknown-destination",
            "/physical/yards/2/terminal/customer",
            json!(999),
        ),
    ] {
        let mut changed = original.clone();
        *changed.pointer_mut(pointer).unwrap() = value;
        refused(run(&input(name, &changed), FINISH, &[]), name);
    }
    let mut changed = original;
    changed["boardings"][0]["available_ms"] = json!(0);
    refused(
        run(&input("invented-work-completion", &changed), FINISH, &[]),
        "authored readiness cannot replace genuine terminal work in physical mode",
    );
}

#[test]
fn unavailable_recovery_capacity_leaves_the_missed_car_in_actual_terminal_custody() {
    let mut scenario = fixture();
    // The second new release reserves the remaining recovery slot before this
    // later report arrives; physical execution must honor unchanged planning.
    scenario["boardings"][1]["report_lag_ms"] = json!(2_000_000);
    let report = parsed(run(&input("recovery-full", &scenario), FINISH, &[]));
    assert_eq!(report["replacements"], 0);
    assert_eq!(report["missed"], 1);
    assert_eq!(report["boarded"], 1);
    assert_eq!(active(&report, "2")["revision"], 0);
    assert_eq!(execution(&report, "2", 0)["status"], "missed");
    assert_eq!(execution(&report, "2", 0)["made_connection"], false);
    assert!(execution(&report, "2", 0)["departure_event"].is_null());
    assert_eq!(location(&report, "2")["external_custodian"], 1);
    assert!(report["history"].as_array().unwrap().is_empty());
    assert_eq!(
        report["onward"]["destination_arrivals"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(
        report["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|event| event["kind"] == "miss_report"
                && event["car"] == "2"
                && event["status"] == "unchanged")
    );
    assert!(
        report["onward"]["car_departures"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["car"] != "2"),
        "a rejected replacement must not silently load the missed car"
    );
}

#[test]
fn terminal_service_tracks_every_released_car_across_recovery_and_resume() {
    let mut scenario = fixture();
    let baseline = parsed(run(&input("performance-baseline", &scenario), FINISH, &[]));
    let first_arrival = destination(&baseline, "1")["arrived_ms"].as_i64().unwrap();
    let second_arrival = destination(&baseline, "2")["arrived_ms"].as_i64().unwrap();
    assert!(second_arrival > first_arrival + 2);
    // Give both cars the same shipment and promise. One arrives exactly at
    // the deadline and the second takes a replacement. Count both cars once.
    for request in scenario["batches"][0]["requests"].as_array_mut().unwrap() {
        request["release"]["shipment"] = json!(7);
        request["release"]["promise"] = json!(4);
        request["promised_delivery_ms"] = json!(first_arrival);
    }
    let p = input("performance", &scenario);
    let released = scenario["batches"][0]["at_ms"].as_i64().unwrap();
    let early = parsed(run(&p, released - 1, &[]));
    assert_eq!(early["terminal_service"]["released_cars"], 0);
    let released_report = parsed(run(&p, released, &[]));
    assert_eq!(released_report["terminal_service"]["released_cars"], 2);
    assert_eq!(
        released_report["terminal_service"]["counts"]["awaiting_arrival"],
        2
    );
    for car in released_report["terminal_service"]["cars"]
        .as_array()
        .unwrap()
    {
        assert_eq!(car["current_revision"], 0);
        assert!(car["arrival_event"].is_null());
        assert!(car["actual_lateness_ms"].is_null());
    }
    let checkpoint = path("service-checkpoint");
    let paused = parsed(run(
        &p,
        first_arrival + 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    ));
    let service = &paused["terminal_service"];
    let rows = service["cars"].as_array().unwrap();
    assert_eq!(rows[0]["status"], "arrived_on_time");
    assert_eq!(
        rows[0]["arrival_event"],
        destination(&paused, "1")["committed_by"]
    );
    assert_eq!(rows[0]["actual_lateness_ms"], "0");
    assert_eq!(rows[1]["car"], "2");
    assert_eq!(rows[1]["status"], "overdue_without_arrival");
    assert_eq!(rows[1]["overdue_as_of_ms"], "1");
    assert!(rows[1]["actual_lateness_ms"].is_null());

    let whole = parsed(run(&p, FINISH, &[]));
    let resumed = parsed(run(&p, FINISH, &["--resume", checkpoint.to_str().unwrap()]));
    assert_eq!(whole["terminal_service"], resumed["terminal_service"]);
    let service = &whole["terminal_service"];
    assert_eq!(service["released_cars"], 4);
    assert_eq!(
        service["counts"],
        json!({
            "arrived_on_time": 1, "arrived_late": 1, "awaiting_arrival": 0,
            "overdue_without_arrival": 0, "outside_execution": 2
        })
    );
    let rows = service["cars"].as_array().unwrap();
    assert_eq!(rows[1]["current_revision"], 1);
    assert_eq!(rows[1]["original_planned_delivery_ms"], 34_800_000);
    assert_eq!(rows[1]["current_planned_delivery_ms"], 38_400_000);
    assert_eq!(rows[1]["promised_delivery_ms"], first_arrival);
    assert_eq!(
        rows[1]["actual_lateness_ms"],
        (second_arrival - first_arrival).to_string()
    );
    for unobserved in &rows[2..] {
        assert_eq!(unobserved["status"], "outside_execution");
        assert!(unobserved["arrival_event"].is_null());
        assert!(unobserved["actual_lateness_ms"].is_null());
        assert!(unobserved["overdue_as_of_ms"].is_null());
    }
}

#[test]
fn planning_without_physical_final_legs_leaves_terminal_performance_unknown() {
    let source: Value = serde_json::from_str(include_str!(
        "../../fixtures/shortline/executed-connection.json"
    ))
    .unwrap();
    let scenario = input("service-no-execution", &source);
    let report = parsed(run(&scenario, FINISH, &[]));
    let service = &report["terminal_service"];
    let expected: usize = source["batches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|batch| batch["requests"].as_array().unwrap().len())
        .sum();
    assert_eq!(service["released_cars"], expected);
    assert_eq!(service["counts"]["outside_execution"], expected);
    for row in service["cars"].as_array().unwrap() {
        assert!(row["actual_lateness_ms"].is_null());
        assert!(row["overdue_as_of_ms"].is_null());
    }
}
