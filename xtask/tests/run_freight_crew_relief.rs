//! A real en-route handover keeps the physical train, freight and locomotives
//! intact while replacing the employees responsible for subsequent movement.
//! The duty limits and pre-positioned employees are scenario-authored synthetic facts.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

#[path = "run_freight_crew_relief/automatic.rs"]
mod automatic;

#[path = "run_freight_crew_relief/chains.rs"]
mod chains;

#[path = "run_freight_crew_relief/release_transport.rs"]
mod release_transport;

#[path = "run_freight_crew_relief/transport.rs"]
mod transport;

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/relief-journey.json");
const FINISH: i64 = 60_000_000;
const OUTGOING: u64 = 3;
const INCOMING: u64 = 3001;
static NEXT: AtomicU64 = AtomicU64::new(0);

fn path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "freight-crew-relief-{name}-{}-{}.json",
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

fn command(input: &Path, until: i64, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(input)
        .args(["--until-ms", &until.to_string()])
        .args(extra)
        .output()
        .unwrap()
}

fn run(input: &Path, until: i64, extra: &[&str]) -> Value {
    let output = command(input, until, extra);
    assert!(
        output.status.success(),
        "crew relief failed at {until}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn refused(output: Output, context: &str) -> String {
    assert!(
        !output.status.success(),
        "{context}: invalid journey passed"
    );
    assert!(
        output.stdout.is_empty(),
        "{context}: refusal published a result"
    );
    let error = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        !error.trim().is_empty(),
        "{context}: missing refusal reason"
    );
    eprintln!("{context}: {error}");
    error
}

fn tick(value: &Value) -> i64 {
    value
        .as_i64()
        .unwrap_or_else(|| panic!("missing exact tick: {value}"))
}

fn entity(kind: u8, serial: u64) -> Value {
    let registry = frr_core::key::EntityKindRegistry::built_in().unwrap();
    json!(frr_core::key::EntityKey::new_checked(registry.kind(kind).unwrap(), serial).unwrap())
}

fn crews(report: &Value) -> &Value {
    &report["onward"]["crews"]
}

fn reliefs(report: &Value) -> &[Value] {
    crews(report)["reliefs"]
        .as_array()
        .expect("actual relief event list")
}

fn duty(report: &Value, assignment: u64, employee: u64) -> Option<&Value> {
    crews(report)["actual_duties"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| {
            row["train"] == entity(2, 3)
                && row["assignment"] == json!([assignment, 1])
                && row["employee"] == entity(8, employee)
        })
}

fn coverage(report: &Value, assignment: u64) -> &Value {
    crews(report)["coverage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["train"] == "3" && row["assignment"] == assignment)
        .unwrap_or_else(|| panic!("missing assignment {assignment}: {}", crews(report)))
}

fn unit(report: &Value) -> &Value {
    report["onward"]["power"]["fleet"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["locomotive"] == "103")
        .unwrap()
}

fn car_location(report: &Value) -> &Value {
    &report["onward"]["car_locations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == "1")
        .unwrap()["location"]
}

fn activity_start(journal: &Value, activity: &str) -> i64 {
    tick(
        &journal["closed"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["record"]["activity"] == activity)
            .unwrap()["record"]["from"],
    )
}

fn no_future_duties(report: &Value, until: i64) {
    for row in crews(report)["actual_duties"].as_array().unwrap() {
        assert!(tick(&row["reported_by"]["t"]) <= until);
        for closed in row["closed"].as_array().unwrap() {
            let from = tick(&closed["record"]["from"]);
            let to = tick(&closed["record"]["to"]);
            assert!(
                from < to && to <= until,
                "future or empty activity: {closed}"
            );
            assert_eq!(tick(&closed["opened_by"]["t"]), from);
            assert_eq!(tick(&closed["closed_by"]["t"]), to);
        }
        if let Some(release) = row["released_by"]["t"].as_i64() {
            assert!(release <= until);
            assert!(row["open"].is_null());
        }
        if let Some(from) = row["open"]["from"].as_i64() {
            assert!(from <= until);
            assert!(row["released_by"].is_null());
        }
    }
    for event in reliefs(report) {
        assert!(
            tick(&event["committed_by"]["t"]) <= until,
            "future relief: {event}"
        );
    }
    for audit in crews(report)["actual_duty_audits"].as_array().unwrap() {
        assert!(tick(&audit["report"]["through"]) <= until);
        assert!(audit["report"]["start"].get("Ok").is_some(), "{audit}");
        assert_eq!(audit["report"]["violations"], json!([]), "{audit}");
        assert_eq!(audit["report"]["incomplete_history"], json!([]), "{audit}");
    }
}

#[test]
fn relief_keeps_the_train_power_and_freight_through_exact_handover_and_checkpoint_cuts() {
    let scenario = fixture();
    let input = input("journey", &scenario);
    let full = run(&input, FINISH, &[]);
    assert_eq!(full["status"], "completed");
    assert_eq!(full["connections_made"], 1);
    assert_eq!(full["missed"], 0);
    assert_eq!(crews(&full)["actual_duties"].as_array().unwrap().len(), 8);
    assert_eq!(reliefs(&full).len(), 1);
    let handover = &reliefs(&full)[0];
    assert_eq!(handover["train"], entity(2, 3));
    assert_eq!(handover["after_step"], 4);
    assert_eq!(handover["outgoing"], json!([OUTGOING, 1]));
    assert_eq!(handover["incoming"], json!([INCOMING, 1]));
    for (field, employee) in [
        ("outgoing_engineer", 301),
        ("outgoing_conductor", 302),
        ("incoming_engineer", 501),
        ("incoming_conductor", 502),
    ] {
        assert_eq!(handover[field], entity(8, employee));
    }
    assert_eq!(handover["committed_by"]["phase"], 6);
    let at = tick(&handover["committed_by"]["t"]);
    let stopped = activity_start(duty(&full, OUTGOING, 301).unwrap(), "securement");
    assert_eq!(
        at - stopped,
        900_000,
        "outgoing securement and handover consume duty"
    );
    assert_eq!(coverage(&full, OUTGOING)["first_step"], 0);
    assert_eq!(coverage(&full, OUTGOING)["last_step"], 4);
    assert_eq!(coverage(&full, INCOMING)["first_step"], 5);
    assert_eq!(coverage(&full, INCOMING)["last_step"], 6);
    assert_eq!(
        tick(&coverage(&full, OUTGOING)["operate_until_ms"]),
        stopped
    );
    assert_eq!(tick(&coverage(&full, INCOMING)["operate_from_ms"]), at);
    assert_eq!(
        tick(&coverage(&full, INCOMING)["departure_event"]["t"]),
        at + 1
    );
    let incoming = coverage(&full, INCOMING);
    let wait = |field: &str| incoming[field].as_str().unwrap().parse::<i64>().unwrap();
    assert_eq!(wait("departure_wait_ms"), 1);
    assert_eq!(
        wait("crew_wait_ms") + wait("power_wait_ms") + wait("traffic_wait_ms"),
        wait("departure_wait_ms"),
        "incoming duty must retain its own wait basis"
    );
    for employee in [301, 302] {
        let journal = duty(&full, OUTGOING, employee).unwrap();
        assert_eq!(journal["released_by"], handover["committed_by"]);
        assert_eq!(journal["release_terminal"], 4);
    }
    for employee in [501, 502] {
        let journal = duty(&full, INCOMING, employee).unwrap();
        assert_eq!(journal["report_terminal"], 4);
        let operating = journal["closed"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["record"]["activity"] == "operating")
            .unwrap();
        assert_eq!(operating["opened_by"], handover["committed_by"]);
    }
    let arrival = full["onward"]["destination_arrivals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == "1")
        .unwrap();
    assert_eq!(arrival["committed_by"]["target"], entity(2, 3));
    assert!(tick(&arrival["arrived_ms"]) > at);
    assert_eq!(unit(&full)["last_train"], "3");
    assert!(unit(&full)["train"].is_null());
    no_future_duties(&full, FINISH);

    let mut previous: Option<PathBuf> = None;
    let mut transfers = None;
    for until in [stopped - 1, stopped, at - 1, at, at + 1] {
        let checkpoint = path("handover.snapshot");
        let mut args = vec!["--checkpoint", checkpoint.to_str().unwrap()];
        if let Some(previous) = &previous {
            args.extend(["--resume", previous.to_str().unwrap()]);
        }
        let prefix = run(&input, until, &args);
        assert_eq!(car_location(&prefix), &json!({"train":"3"}));
        assert_eq!(unit(&prefix)["train"], "3");
        assert_eq!(unit(&prefix)["status"], "on_train");
        assert!(
            prefix["onward"]["destination_arrivals"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        if let Some(transfers) = &transfers {
            assert_eq!(
                &prefix["onward"]["committed_transfers"], transfers,
                "crew relief must not split or transfer the freight consist"
            );
        } else {
            transfers = Some(prefix["onward"]["committed_transfers"].clone());
        }
        assert_eq!(reliefs(&prefix).len(), usize::from(until >= at));
        for employee in [301, 302] {
            let journal = duty(&prefix, OUTGOING, employee).unwrap();
            assert_eq!(journal["released_by"].is_null(), until < at);
            if until < at {
                let expected = if until < stopped {
                    "operating"
                } else if until == stopped {
                    "securement"
                } else {
                    "administrative_handover"
                };
                assert_eq!(journal["open"]["activity"], expected);
            }
        }
        for employee in [501, 502] {
            let journal = duty(&prefix, INCOMING, employee);
            if until < stopped {
                assert!(journal.is_none(), "incoming report must not leak early");
            } else {
                assert_eq!(
                    journal.unwrap()["open"]["activity"],
                    if until < at {
                        "other_mandatory_service"
                    } else {
                        "operating"
                    }
                );
            }
        }
        if until == at {
            assert!(
                coverage(&prefix, INCOMING)["departure_event"].is_null(),
                "handover must commit before the next physical entry"
            );
            assert!(
                coverage(&prefix, OUTGOING)["clearance_event"].is_null(),
                "a stopped head and completed crew handover do not clear the approach tail"
            );
        }
        no_future_duties(&prefix, until);
        previous = Some(checkpoint);
    }
    let resumed = run(
        &input,
        FINISH,
        &["--resume", previous.as_ref().unwrap().to_str().unwrap()],
    );
    assert_eq!(
        resumed, full,
        "relief checkpoint continuation changed the journey"
    );
    eprintln!(
        "one physical train retains car1 and locomotive103 across a real stop, outgoing release and incoming takeover; all handover cuts resume identically"
    );
}

#[test]
fn relief_makes_an_otherwise_infeasible_duty_possible_without_changing_freight_distance() {
    let scenario = fixture();
    let full = run(&input("legal-relief", &scenario), FINISH, &[]);
    let mut whole = scenario.clone();
    whole["physical"]["crew"]["reliefs"] = json!([]);
    let error = refused(
        command(&input("no-relief", &whole), FINISH, &[]),
        "whole-run duty exceeds cap",
    );
    assert!(error.to_ascii_lowercase().contains("crew"), "{error}");

    whole["physical"]["crew"]["roster"]["regimes"][0]["max_tour_duty_ms"] = json!(28_800_000);
    let high_cap = run(&input("whole-run-control", &whole), FINISH, &[]);
    assert_eq!(
        full["onward"]["totals"], high_cap["onward"]["totals"],
        "relief must not add a second physical train or drop freight distance"
    );
    let relieved = full["onward"]["destination_arrivals"].as_array().unwrap();
    let control = high_cap["onward"]["destination_arrivals"]
        .as_array()
        .unwrap();
    assert_eq!(relieved.len(), 1);
    assert_eq!(control.len(), 1);
    assert_eq!(relieved[0]["arrived_ms"], control[0]["arrived_ms"]);
    assert_eq!(relieved[0]["committed_by"], control[0]["committed_by"]);
    assert_eq!(unit(&full), unit(&high_cap));
    eprintln!(
        "8.2Mms cap refuses the whole duty but admits both relief segments; a permissive whole-duty control moves the same freight with the same train and power"
    );
}

#[test]
fn unavailable_incoming_employee_refuses_handover_without_releasing_the_outgoing_pair() {
    let mut scenario = fixture();
    let control = run(&input("handover-control", &scenario), FINISH, &[]);
    let at = tick(&reliefs(&control)[0]["committed_by"]["t"]);
    let mut actual = scenario["physical"]["crew"]["roster"].clone();
    let employees = actual["employees"].as_array_mut().unwrap();
    for (original, spare) in [(501, 601), (502, 602)] {
        let mut employee = employees
            .iter()
            .find(|row| row["employee"] == original)
            .unwrap()
            .clone();
        employee["employee"] = json!(spare);
        employee["board_rank"] = json!(spare);
        employees.push(employee);
    }
    employees
        .iter_mut()
        .find(|row| row["employee"] == 501)
        .unwrap()["mark_off"] = json!([{"start":at,"end":at+1}]);
    scenario["physical"]["crew"]["actual_roster"] = actual;
    let input = input("unavailable-incoming", &scenario);
    let checkpoint = path("before-refused-handover.snapshot");
    let held = run(
        &input,
        at - 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    );
    assert!(reliefs(&held).is_empty());
    assert_eq!(car_location(&held), &json!({"train":"3"}));
    assert_eq!(unit(&held)["train"], "3");
    for employee in [301, 302] {
        let journal = duty(&held, OUTGOING, employee).unwrap();
        assert!(journal["released_by"].is_null());
        assert_eq!(journal["open"]["activity"], "administrative_handover");
    }
    for employee in [501, 502] {
        let journal = duty(&held, INCOMING, employee).unwrap();
        assert_eq!(journal["open"]["activity"], "other_mandatory_service");
    }
    for employee in [601, 602] {
        assert!(
            duty(&held, INCOMING, employee).is_none(),
            "truth-only spare substituted into call"
        );
    }
    no_future_duties(&held, at - 1);
    let before = fs::read(&checkpoint).unwrap();
    let resume = ["--resume", checkpoint.to_str().unwrap()];
    assert_eq!(run(&input, at - 1, &resume), held);
    for extra in [&[][..], &resume[..]] {
        let error = refused(
            command(&input, at, extra),
            "actual incoming crew lost at handover",
        );
        assert!(error.to_ascii_lowercase().contains("crew"), "{error}");
    }
    assert_eq!(fs::read(&checkpoint).unwrap(), before);
    eprintln!(
        "factual incoming loss preserves the earlier preparation and outgoing handover prefix; fresh and resumed takeovers refuse atomically without spare substitution"
    );
}

#[test]
fn relief_requires_a_real_stop_and_a_crew_at_its_terminal_and_binds_checkpoint_inputs() {
    for (name, edit) in [
        ("no-dwell", 0),
        ("dwell-ends-at-handover", 1),
        ("wrong-terminal", 2),
    ] {
        let mut scenario = fixture();
        match edit {
            0 => scenario["physical"]["onward"][0]["dwells"] = json!([]),
            1 => scenario["physical"]["onward"][0]["dwells"][0]["duration_ms"] = json!(900_000),
            2 => {
                scenario["physical"]["crew"]["roster"]["employees"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|row| row["employee"] == 501)
                    .unwrap()["terminal"] = json!(2);
            }
            _ => unreachable!(),
        }
        let error = refused(command(&input(name, &scenario), FINISH, &[]), name);
        assert!(
            error.to_ascii_lowercase().contains("crew")
                || error.to_ascii_lowercase().contains("relief"),
            "{error}"
        );
    }
    let mut scenario = fixture();
    let original = input("checkpoint-inputs", &scenario);
    let full = run(&original, FINISH, &[]);
    let at = tick(&reliefs(&full)[0]["committed_by"]["t"]);
    let checkpoint = path("binding.snapshot");
    run(
        &original,
        at - 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    );
    scenario["physical"]["crew"]["reliefs"][0]["incoming_assignment"] = json!(3002);
    let changed = input("changed-call-identity", &scenario);
    run(&changed, FINISH, &[]);
    let error = refused(
        command(
            &changed,
            FINISH,
            &["--resume", checkpoint.to_str().unwrap()],
        ),
        "changed incoming call identity",
    );
    assert!(error.to_ascii_lowercase().contains("checkpoint"), "{error}");
    eprintln!(
        "missing stop, zero post-handover margin and unreachable incoming employee fail; a valid replacement call identity cannot reinterpret an existing checkpoint"
    );
}
