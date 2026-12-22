//! One crew board supplies empty positioning and loaded freight. The public
//! command must retain actual duty, location, rest, earned pay and replay identity.
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/empty-crew-journey.json");
const FINISH: i64 = 100_000_000;

fn path(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "freight-empty-crews-{name}-{}-{}.json",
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
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(file)
        .args(["--until-ms", &until.to_string()])
        .args(extra)
        .output()
        .unwrap();
    eprintln!(
        "scenario={} until={until} exit={:?} stderr={}",
        file.display(),
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn parsed(output: Output) -> Value {
    assert!(
        output.status.success(),
        "crew pay execution failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn refused(output: Output, reason: &str) {
    assert!(!output.status.success(), "invalid crew pay was accepted");
    assert_eq!(output.status.code(), Some(2));
    assert!(
        output.stdout.is_empty(),
        "refusal published a successful report"
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains(reason), "expected {reason} in {error}");
}

fn integer(value: &Value) -> i64 {
    value
        .as_i64()
        .unwrap_or_else(|| panic!("missing exact integer: {value}"))
}

fn serial(value: &Value) -> u64 {
    serde_json::from_value::<frr_core::key::EntityKey>(value.clone())
        .unwrap()
        .serial()
}

fn empty_crews(report: &Value) -> &Value {
    &report["empty_resources"]["crews"]
}

fn loaded_crews(report: &Value) -> &Value {
    if report["onward"]["crews"].is_null() {
        &report["physical"]["crews"]
    } else {
        &report["onward"]["crews"]
    }
}

fn duties(report: &Value) -> Vec<&Value> {
    [empty_crews(report), loaded_crews(report)]
        .into_iter()
        .filter_map(|phase| phase["actual_duties"].as_array())
        .flat_map(|rows| rows.iter())
        .collect()
}

fn duty(report: &Value, train: u64, employee: u64) -> &Value {
    duties(report)
        .into_iter()
        .find(|row| serial(&row["train"]) == train && serial(&row["employee"]) == employee)
        .expect("expected employee actually worked on this train")
}

fn fixture_cents(milliseconds: i64) -> i64 {
    let whole = milliseconds / 1000;
    let remainder = milliseconds % 1000;
    whole + i64::from(remainder > 500 || (remainder == 500 && whole % 2 != 0))
}

/// Price only these journals' closed work, never the earlier history carried
/// into a reused employee's later journal. The rates are authored fixture data.
fn assert_exact_pay(report: &Value) {
    let mut expected = Vec::new();
    for duty in duties(report) {
        if duty["released_by"].is_null() {
            continue;
        }
        let mut quantities = BTreeMap::<String, i64>::new();
        for activity in duty["closed"].as_array().unwrap() {
            let record = &activity["record"];
            *quantities
                .entry(record["activity"].as_str().unwrap().to_owned())
                .or_default() += integer(&record["to"]) - integer(&record["from"]);
        }
        let prefix = format!(
            "crew:{}:{}:{}",
            serial(&duty["employee"]),
            integer(&duty["assignment"][0]),
            integer(&duty["assignment"][1])
        );
        let mut line = |kind: String, quantity_ms: i64, cents: i64| {
            expected.push(json!({
                "duty": {
                    "employee": duty["employee"],
                    "train": duty["train"],
                    "assignment": duty["assignment"][0],
                    "assignment_version": duty["assignment"][1],
                },
                "rate_id": "synthetic-crew",
                "rate_version": 1,
                "kind": kind,
                "quantity_ms": quantity_ms,
                "cents": cents,
                "earned_at": duty["released_by"]["t"],
                "earned_by": duty["released_by"],
                "leg": format!("{prefix}:{kind}"),
            }));
        };
        line("start".into(), 0, 100);
        for (activity, quantity_ms) in quantities {
            if activity != "rest" {
                line(
                    format!("activity:{activity}"),
                    quantity_ms,
                    fixture_cents(quantity_ms),
                );
            }
        }
    }
    expected.sort_by(|a, b| a["leg"].as_str().cmp(&b["leg"].as_str()));
    let pay = &report["commercial"]["crew_pay"];
    let mut actual = pay["charges"].as_array().unwrap().clone();
    actual.sort_by(|a, b| a["leg"].as_str().cmp(&b["leg"].as_str()));
    assert_eq!(
        actual, expected,
        "empty and loaded actual work must be paid exactly once"
    );
    let total: i64 = actual.iter().map(|charge| integer(&charge["cents"])).sum();
    assert_eq!(pay["recognized_cents"], total);
    assert_eq!(report["commercial"]["recognized_crew_cost_cents"], total);
    let identities: BTreeSet<_> = actual
        .iter()
        .map(|charge| charge["leg"].as_str().unwrap())
        .collect();
    assert_eq!(
        identities.len(),
        actual.len(),
        "a carried duty was charged twice"
    );
}

#[test]
fn empty_crews_continue_into_loaded_work_without_erasing_history_or_double_pay() {
    let scenario = fixture();
    let file = input("whole-crew-chain", &scenario);
    let whole = parsed(run(&file, FINISH, &[]));
    assert_eq!(whole["status"], "completed");
    assert_eq!(
        empty_crews(&whole)["actual_duties"]
            .as_array()
            .unwrap()
            .len(),
        6
    );
    assert_eq!(
        loaded_crews(&whole)["actual_duties"]
            .as_array()
            .unwrap()
            .len(),
        8
    );
    assert_eq!(duties(&whole).len(), 14);
    assert_exact_pay(&whole);
    let start_charges = whole["commercial"]["crew_pay"]["charges"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["kind"] == "start")
        .count();
    assert_eq!(start_charges, 14);
    assert_eq!(whole["commercial"]["crew_pay"]["pricing_gaps"], json!([]));
    assert_eq!(whole["commercial"]["crew_pay"]["pending_duties"], json!([]));
    for employee in [701, 702] {
        let empty = duty(&whole, 52, employee);
        let loaded = duty(&whole, 1, employee);
        assert_eq!(empty["release_terminal"], 1);
        assert_eq!(loaded["report_terminal"], 1);
        assert_eq!(loaded["history"]["basis"], empty["history"]["basis"]);
        let release = integer(&empty["released_by"]["t"]);
        let call = loaded_crews(&whole)["coverage"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["train"] == "1")
            .unwrap();
        assert!(integer(&call["called_ms"]) - release >= 7_200_000);
        let mut history = empty["history"]["records"].as_array().unwrap().clone();
        history.extend(
            empty["closed"]
                .as_array()
                .unwrap()
                .iter()
                .map(|row| row["record"].clone()),
        );
        let carried = loaded["history"]["records"].as_array().unwrap();
        assert!(
            carried.starts_with(&history),
            "empty duty history disappeared on loaded call"
        );
        assert!(
            carried
                .iter()
                .any(|row| { row["activity"] == "rest" && integer(&row["from"]) == release })
        );
    }
    let first_release = empty_crews(&whole)["actual_duties"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| integer(&row["released_by"]["t"]))
        .min()
        .unwrap();
    let last_release = empty_crews(&whole)["actual_duties"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| integer(&row["released_by"]["t"]))
        .max()
        .unwrap();
    let before = parsed(run(&file, first_release - 1, &[]));
    assert_eq!(before["commercial"]["crew_pay"]["charges"], json!([]));
    assert!(
        !duties(&before).is_empty(),
        "early work should be open, not absent"
    );
    assert!(
        loaded_crews(&before).is_null(),
        "future rebased crew state leaked before release"
    );
    assert_exact_pay(&before);
    let checkpoint = path("before-crew-handoff");
    let prefix = parsed(run(
        &file,
        last_release - 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    ));
    assert!(loaded_crews(&prefix).is_null());
    assert_exact_pay(&prefix);
    for row in duties(&prefix) {
        if !row["released_by"].is_null() {
            assert!(integer(&row["released_by"]["t"]) < last_release);
        }
    }
    let resumed = parsed(run(
        &file,
        FINISH,
        &["--resume", checkpoint.to_str().unwrap()],
    ));
    assert_eq!(
        resumed, whole,
        "crew handoff changed across checkpoint resume"
    );
    eprintln!(
        "six empty and eight loaded duties retain actual history and rest, recognize each wage once at release, hide future crew state, and resume exactly"
    );
}

fn returning_pair() -> Value {
    let mut scenario = fixture();
    scenario["physical"]["crew"]["calls"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|call| call["train"] == 50)
        .unwrap()["release_transport"] =
        json!({"to_terminal": 2, "wait_ms": 600_000, "duration_ms": 300_000});
    scenario
}

fn coverage(phase: &Value, train: u64) -> &Value {
    let train = train.to_string();
    phase["coverage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["train"] == train)
        .unwrap()
}

#[test]
fn first_eligible_return() {
    let mut scenario = returning_pair();
    let source = input("return-board", &scenario);
    let full = parsed(run(&source, FINISH, &[]));
    let control = parsed(run(&input("no-road", &fixture()), FINISH, &[]));
    let release = integer(&duty(&control, 50, 501)["released_by"]["t"]) + 900_000;
    let checkpoint = path("returning");
    let before = parsed(run(
        &source,
        release - 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    ));
    let at = parsed(run(&source, release, &[]));
    let resumed = parsed(run(
        &source,
        FINISH,
        &["--resume", checkpoint.to_str().unwrap()],
    ));
    assert_eq!(resumed, full);
    let call = coverage(empty_crews(&full), 50);
    let next = coverage(loaded_crews(&full), 2);
    assert_eq!(next["engineer"], "201");
    assert_eq!(next["conductor"], "202");
    for employee in [501, 502] {
        let open = duty(&before, 50, employee);
        assert!(open["released_by"].is_null());
        assert_eq!(open["open"]["activity"], "deadhead_toward_release");
        let done = duty(&at, 50, employee);
        assert_eq!(done, duty(&full, 50, employee));
        assert_eq!(done["release_terminal"], 2);
        assert_eq!(done["released_by"]["t"], release);
        assert_eq!(done["reported_by"]["t"], call["report_ms"]);
        let handover = done["closed"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["record"]["activity"] == "administrative_handover")
            .unwrap();
        assert_eq!(handover["record"]["to"], release - 900_000);
        let rest = integer(&next["called_ms"]) - release;
        assert!(
            rest >= 7_200_000,
            "returning employee {employee} was not an eligible competitor"
        );
        eprintln!(
            "employee={employee} call={} report={} handover={} terminal=2 release={} rest_to_next_call_ms={rest} next_turn=201/202",
            call["called_ms"], done["reported_by"], handover["closed_by"], done["released_by"]
        );
    }
    for report in [&before, &at, &full] {
        assert_exact_pay(report);
    }
    assert_eq!(duties(&full).len(), 14);
    for pointer in ["/physical/crew/roster/employees", "/physical/crew/calls"] {
        scenario
            .pointer_mut(pointer)
            .unwrap()
            .as_array_mut()
            .unwrap()
            .reverse();
    }
    let permuted = parsed(run(&input("permuted-return", &scenario), FINISH, &[]));
    for (a, b) in [
        (empty_crews(&full), empty_crews(&permuted)),
        (loaded_crews(&full), loaded_crews(&permuted)),
    ] {
        for row in a["coverage"].as_array().unwrap() {
            let train = row["train"].as_str().unwrap().parse().unwrap();
            assert_eq!(row, coverage(b, train), "changed committed call {train}");
        }
    }
    assert_eq!(
        permuted["commercial"]["crew_pay"]["charges"],
        full["commercial"]["crew_pay"]["charges"]
    );
    assert_exact_pay(&permuted);
}

#[test]
fn rest_hold_identifies_crew_and_candidate_reason() {
    let mut scenario = fixture();
    scenario["physical"]["crew"]["roster"]["regimes"][0]["minimum_rest_ms"] = json!(72_000_000);
    let checkpoint = path("rest-hold");
    let output = run(
        &input("rest-hold", &scenario),
        FINISH,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        error.contains("CrewHold") && error.contains("Unavailable"),
        "{error}"
    );
    refused(output, "crew");
    assert!(!checkpoint.exists());
}

#[test]
fn empty_crew_waiting_transport_and_independent_evidence_use_the_same_board() {
    let mut scenario = fixture();
    let control = parsed(run(&input("crew-evidence-control", &scenario), FINISH, &[]));
    scenario["physical"]["crew"]["wait_for_crew"] =
        json!({"retry_ms": 60_000, "max_wait_ms": 14_400_000});
    let waiting = parsed(run(&input("joint-crew-wait", &scenario), FINISH, &[]));
    assert_eq!(duties(&waiting).len(), 14);
    for employee in [701, 702] {
        assert_eq!(duty(&waiting, 52, employee)["release_terminal"], 1);
        assert_eq!(duty(&waiting, 1, employee)["report_terminal"], 1);
    }
    assert_exact_pay(&waiting);

    let transported = returning_pair();
    let journey = parsed(run(
        &input("empty-crew-return-road", &transported),
        FINISH,
        &[],
    ));
    for employee in [501, 502] {
        let returned = duty(&journey, 50, employee);
        assert_eq!(returned["release_terminal"], 2);
        assert_eq!(
            returned["closed"].as_array().unwrap().last().unwrap()["record"]["activity"],
            "deadhead_toward_release"
        );
        assert!(
            integer(&returned["released_by"]["t"])
                > integer(&duty(&control, 50, employee)["released_by"]["t"])
        );
    }
    let west = loaded_crews(&journey)["coverage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["train"] == "2")
        .unwrap();
    assert_eq!(
        west["engineer"], "201",
        "a returning crew jumped an untouched board turn"
    );
    assert_eq!(west["conductor"], "202");
    assert_exact_pay(&journey);

    let mut no_rest = fixture();
    no_rest["physical"]["crew"]["roster"]["regimes"][0]["minimum_rest_ms"] = json!(72_000_000);
    refused(
        run(&input("empty-history-cannot-reset", &no_rest), FINISH, &[]),
        "crew",
    );

    let release = integer(&duty(&control, 52, 701)["released_by"]["t"]);
    let mut unauthored = fixture();
    for employee in unauthored["physical"]["crew"]["roster"]["employees"]
        .as_array_mut()
        .unwrap()
    {
        if [Some(701), Some(702)].contains(&employee["employee"].as_u64()) {
            employee["rest_windows"] = json!([{"start": -86_400_000, "end": release}]);
        }
    }
    refused(
        run(&input("empty-unproved-rest", &unauthored), FINISH, &[]),
        "crew",
    );

    let mut changed_truth = fixture();
    changed_truth["physical"]["crew"]["actual_roster"] =
        changed_truth["physical"]["crew"]["roster"].clone();
    let loaded_report = integer(&duty(&control, 1, 701)["reported_by"]["t"]);
    for employee in changed_truth["physical"]["crew"]["actual_roster"]["employees"]
        .as_array_mut()
        .unwrap()
    {
        if [Some(701), Some(702)].contains(&employee["employee"].as_u64()) {
            employee["certificates"][0]["valid"]["end"] = json!(loaded_report);
        }
    }
    refused(
        run(
            &input("crew-truth-stays-independent", &changed_truth),
            FINISH,
            &[],
        ),
        "crew",
    );

    for (name, pointer, value) in [
        (
            "duplicate-empty-call",
            "/physical/crew/calls/1/train",
            json!(50),
        ),
        (
            "unknown-loaded-call",
            "/physical/crew/calls/6/train",
            json!(99),
        ),
        (
            "unexecuted-empty-duty",
            "/physical/crew/execute_duties",
            json!(false),
        ),
    ] {
        let mut invalid = fixture();
        *invalid.pointer_mut(pointer).unwrap() = value;
        refused(run(&input(name, &invalid), FINISH, &[]), "crew");
    }
    eprintln!(
        "fixed and waiting dispatch share the carried board; actual road return preserves first-out order and pay; rest, truth qualifications and declared identities cannot reset"
    );
}
