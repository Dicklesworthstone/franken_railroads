//! Executed crew duty must follow physical movement and preserve an employee's
//! actual prior tour when that employee works a second train. Inputs are synthetic.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/actual-crew-journey.json");
const FINISH: i64 = 70_000_000;
const SECUREMENT: i64 = 600_000;
const HANDOVER: i64 = 300_000;
const REST: i64 = 7_200_000;
static NEXT: AtomicU64 = AtomicU64::new(0);

fn path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "freight-crew-duties-{name}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn fixture() -> Value {
    serde_json::from_slice(FIXTURE).unwrap()
}

fn input(name: &str, scenario: &Value) -> PathBuf {
    let p = path(name);
    fs::write(&p, serde_json::to_vec(scenario).unwrap()).unwrap();
    p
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

fn parsed(output: Output) -> Value {
    assert!(
        output.status.success(),
        "actual crew execution failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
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
    if report["onward"]["crews"].is_null() {
        &report["physical"]["crews"]
    } else {
        &report["onward"]["crews"]
    }
}

fn duties(report: &Value) -> &[Value] {
    crews(report)["actual_duties"]
        .as_array()
        .expect("execution-enabled report must expose actual duty journals")
}

fn journal(report: &Value, train: u64, employee: u64) -> Option<&Value> {
    duties(report)
        .iter()
        .find(|row| row["train"] == entity(2, train) && row["employee"] == entity(8, employee))
}

fn coverage(report: &Value, train: u64) -> &Value {
    let serial = train.to_string();
    crews(report)["coverage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["train"].as_str() == Some(serial.as_str()))
        .unwrap()
}

fn closed(journal: &Value) -> &[Value] {
    journal["closed"].as_array().unwrap()
}

fn no_future_duties(report: &Value, until: i64) {
    for row in duties(report) {
        let reported = tick(&row["reported_by"]["t"]);
        assert!(
            reported <= until,
            "unreported assignment became factual: {row}"
        );
        assert_eq!(tick(&row["history"]["through"]), reported);
        for record in row["history"]["records"].as_array().unwrap() {
            assert!(tick(&record["from"]) < tick(&record["to"]));
            assert!(tick(&record["to"]) <= reported, "future history: {row}");
        }
        let mut through = reported;
        for activity in closed(row) {
            let record = &activity["record"];
            let from = tick(&record["from"]);
            let to = tick(&record["to"]);
            assert_eq!(from, through, "actual activity gap or overlap: {row}");
            assert!(from < to && to <= until, "future or empty activity: {row}");
            assert_eq!(tick(&activity["opened_by"]["t"]), from);
            assert_eq!(tick(&activity["closed_by"]["t"]), to);
            through = to;
        }
        if !row["open"].is_null() {
            assert_eq!(tick(&row["open"]["from"]), through);
            assert_eq!(tick(&row["open"]["opened_by"]["t"]), through);
            assert!(through <= until);
            assert!(
                row["released_by"].is_null(),
                "released duty remains open: {row}"
            );
        } else {
            assert_eq!(tick(&row["released_by"]["t"]), through);
        }
    }
    let audits = crews(report)["actual_duty_audits"]
        .as_array()
        .expect("execution-enabled report must expose independent actual-duty audits");
    assert_eq!(audits.len(), duties(report).len());
    for audit in audits {
        let row = duties(report)
            .iter()
            .find(|row| {
                row["employee"] == audit["employee"]
                    && row["train"] == audit["train"]
                    && row["assignment"] == audit["assignment"]
            })
            .expect("audit must identify a committed assignment");
        let cut = row["released_by"]["t"].as_i64().unwrap_or(until);
        assert_eq!(tick(&audit["report"]["through"]), cut);
        assert!(cut <= until);
        assert!(audit["report"]["start"].get("Ok").is_some(), "{audit}");
        assert_eq!(audit["report"]["violations"], json!([]), "{audit}");
        assert_eq!(audit["report"]["incomplete_history"], json!([]), "{audit}");
    }
    for row in crews(report)["coverage"].as_array().unwrap() {
        if let Some(reported) = row["actual_report_ms"].as_i64() {
            assert!(reported <= until, "future report event: {row}");
            assert_eq!(tick(&row["report_event"]["t"]), reported);
        } else {
            assert!(row["report_event"].is_null());
        }
        if let Some(released) = row["release_ms"].as_i64() {
            assert!(
                released <= until,
                "scheduled release became an actual fact: {row}"
            );
            assert_eq!(tick(&row["release_event"]["t"]), released);
        } else {
            assert!(row["release_event"].is_null());
        }
    }
}

#[test]
fn actual_duties_preserve_completed_activity_and_rest_before_employee_reuse() {
    let full = parsed(run(&input("reused-pair", &fixture()), FINISH, &[]));
    assert_eq!(full["status"], "completed");
    assert_eq!(full["connections_made"], 2);
    assert_eq!(full["missed"], 1);
    assert_eq!(duties(&full).len(), 8);
    assert_eq!(
        full["onward"]["crews"]["release_basis"],
        "committed_crew_duty_release"
    );
    for (train, employees) in [
        (1, [101, 102]),
        (2, [201, 202]),
        (3, [301, 302]),
        (4, [101, 102]),
    ] {
        let crew = coverage(&full, train);
        assert_eq!(crew["status"], "released");
        let departed = tick(&crew["operate_from_ms"]);
        let cleared = tick(&crew["operate_until_ms"]);
        for employee in employees {
            let row = journal(&full, train, employee).unwrap();
            let activities: Vec<_> = closed(row)
                .iter()
                .map(|activity| activity["record"]["activity"].as_str().unwrap())
                .collect();
            assert_eq!(
                activities,
                [
                    "other_mandatory_service",
                    "operating",
                    "securement",
                    "administrative_handover"
                ]
            );
            assert_eq!(tick(&row["reported_by"]["t"]), tick(&crew["report_ms"]));
            assert_eq!(tick(&closed(row)[0]["record"]["to"]), departed);
            assert_eq!(tick(&closed(row)[1]["record"]["to"]), cleared);
            assert_eq!(tick(&closed(row)[2]["record"]["to"]), cleared + SECUREMENT);
            assert_eq!(
                tick(&row["released_by"]["t"]),
                cleared + SECUREMENT + HANDOVER
            );
            assert_eq!(row["released_by"]["t"], crew["release_ms"]);
            assert!(row["open"].is_null());
        }
    }
    for employee in [101, 102] {
        let inbound = journal(&full, 1, employee).unwrap();
        let recovery = journal(&full, 4, employee).unwrap();
        assert_ne!(inbound["assignment"], recovery["assignment"]);
        assert_eq!(inbound["release_terminal"], recovery["report_terminal"]);
        assert_eq!(recovery["report_terminal"], 2);
        assert_eq!(inbound["history"]["from"], recovery["history"]["from"]);
        assert_eq!(inbound["history"]["basis"], recovery["history"]["basis"]);
        let history = recovery["history"]["records"].as_array().unwrap();
        for activity in closed(inbound) {
            assert!(
                history.contains(&activity["record"]),
                "prior duty was discarded: {recovery}"
            );
        }
        let rest = history.last().unwrap();
        assert_eq!(rest["activity"], "rest");
        assert_eq!(rest["from"], inbound["released_by"]["t"]);
        assert_eq!(rest["to"], recovery["reported_by"]["t"]);
        assert!(tick(&rest["to"]) - tick(&rest["from"]) >= REST);
    }
    no_future_duties(&full, FINISH);
    eprintln!(
        "eight actual assignments retain physical clearance, securement and handover; employees 101/102 preserve their first tour and qualifying rest before train 4"
    );
}

#[test]
fn actual_crew_transitions_are_exact_at_horizons_and_survive_checkpoint_resume() {
    let p = input("exact-transitions", &fixture());
    let full = parsed(run(&p, FINISH, &[]));
    let crew = coverage(&full, 1);
    let reported = tick(&crew["report_ms"]);
    let departed = tick(&crew["operate_from_ms"]);
    let cleared = tick(&crew["operate_until_ms"]);
    let handover = cleared + SECUREMENT;
    let released = handover + HANDOVER;
    let cuts = [
        (reported - 1, None, 0),
        (reported, Some("other_mandatory_service"), 0),
        (departed - 1, Some("other_mandatory_service"), 0),
        (departed, Some("operating"), 1),
        (cleared - 1, Some("operating"), 1),
        (cleared, Some("securement"), 2),
        (handover - 1, Some("securement"), 2),
        (handover, Some("administrative_handover"), 3),
        (released - 1, Some("administrative_handover"), 3),
        (released, None, 4),
    ];
    let mut previous: Option<PathBuf> = None;
    for (until, activity, count) in cuts {
        let checkpoint = path("transition.snapshot");
        let mut args = vec!["--checkpoint", checkpoint.to_str().unwrap()];
        if let Some(previous) = &previous {
            args.extend(["--resume", previous.to_str().unwrap()]);
        }
        let prefix = parsed(run(&p, until, &args));
        for employee in [101, 102] {
            if until < reported {
                assert!(
                    journal(&prefix, 1, employee).is_none(),
                    "future report leaked"
                );
                continue;
            }
            let row = journal(&prefix, 1, employee).unwrap();
            assert_eq!(
                closed(row).len(),
                count,
                "wrong actual prefix at {until}: {row}"
            );
            assert_eq!(row["open"]["activity"].as_str(), activity);
            assert_eq!(row["released_by"].is_null(), until < released);
        }
        let crew = coverage(&prefix, 1);
        assert_eq!(crew["actual_report_ms"].is_null(), until < reported);
        assert_eq!(crew["release_ms"].is_null(), until < released);
        let status = if until < reported {
            "called"
        } else if until < departed {
            "awaiting_departure"
        } else if until < cleared {
            "operating"
        } else if until < handover {
            "securing"
        } else if until < released {
            "administrative_handover"
        } else {
            "released"
        };
        assert_eq!(crew["status"], status, "wrong actual status at {until}");
        no_future_duties(&prefix, until);
        previous = Some(checkpoint);
    }
    let resumed = parsed(run(
        &p,
        FINISH,
        &["--resume", previous.as_ref().unwrap().to_str().unwrap()],
    ));
    assert_eq!(
        resumed, full,
        "split actual duty execution changed committed history or freight"
    );
    eprintln!(
        "report, departure, rear-clear, handover and release each appear exactly at their event tick; ten checkpoint cuts reproduce uninterrupted execution"
    );
}

#[test]
fn waiting_for_power_is_actual_mandatory_duty_for_the_original_called_crew() {
    let mut scenario = fixture();
    let powered: Value = serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/power-held-journey.json"
    ))
    .unwrap();
    scenario["physical"]["power"] = powered["physical"]["power"].clone();
    scenario["physical"]["power"]["units"][2]["available_ms"] = json!(37_000_000);
    scenario["physical"]["power"]["assignments"] = json!([
        {"train":1,"units":[{"locomotive":101,"powered":true}]},
        {"train":2,"units":[{"locomotive":102,"powered":true}]},
        {"train":3,"units":[{"locomotive":103,"powered":true}]},
        {"train":4,"units":[{"locomotive":101,"powered":true}]}
    ]);
    let p = input("actual-power-wait", &scenario);
    let held = parsed(run(&p, 36_500_000, &[]));
    let crew = coverage(&held, 3);
    assert_eq!(crew["engineer"], "301");
    assert_eq!(crew["conductor"], "302");
    assert_eq!(tick(&crew["called_ms"]), 31_500_000);
    assert_eq!(tick(&crew["report_ms"]), 35_100_000);
    assert!(crew["operate_from_ms"].is_null());
    for employee in [301, 302] {
        let row = journal(&held, 3, employee).unwrap();
        assert_eq!(tick(&row["reported_by"]["t"]), 35_100_000);
        assert_eq!(row["open"]["activity"], "other_mandatory_service");
        assert_eq!(tick(&row["open"]["from"]), 35_100_000);
        assert!(closed(row).is_empty());
        assert!(row["released_by"].is_null());
    }
    no_future_duties(&held, 36_500_000);
    let full = parsed(run(&p, FINISH, &[]));
    assert_eq!(tick(&coverage(&full, 3)["operate_from_ms"]), 37_000_000);
    for employee in [301, 302] {
        let row = journal(&full, 3, employee).unwrap();
        let preparation = &closed(row)[0]["record"];
        assert_eq!(preparation["activity"], "other_mandatory_service");
        assert_eq!(tick(&preparation["from"]), 35_100_000);
        assert_eq!(tick(&preparation["to"]), 37_000_000);
        assert_eq!(
            tick(&preparation["to"]) - tick(&preparation["from"]),
            1_900_000
        );
        assert_eq!(
            row["reported_by"],
            journal(&held, 3, employee).unwrap()["reported_by"]
        );
    }
    no_future_duties(&full, FINISH);
    eprintln!(
        "employees 301/302 stay reported while power is unavailable; the full 1900000 milliseconds before departure remain actual mandatory duty"
    );
}

#[test]
fn future_actual_crew_loss_preserves_reported_duty_but_never_commits_operation() {
    let mut scenario = fixture();
    scenario["physical"]["yards"][1]["servers"] = json!(2);
    scenario["physical"]["onward"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["train"] == 3);
    scenario["physical"]["crew"]["calls"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["train"] != 4);
    let control = parsed(run(&input("actual-loss-control", &scenario), FINISH, &[]));
    let departure = tick(&coverage(&control, 3)["operate_from_ms"]);
    let mut truth = scenario["physical"]["crew"]["roster"].clone();
    let employees = truth["employees"].as_array_mut().unwrap();
    for (original, replacement) in [(301, 401), (302, 402)] {
        let mut spare = employees
            .iter()
            .find(|row| row["employee"] == original)
            .unwrap()
            .clone();
        spare["employee"] = json!(replacement);
        spare["board_rank"] = json!(replacement);
        spare["mark_off"] = json!([]);
        employees.push(spare);
    }
    let engineer = employees
        .iter_mut()
        .find(|row| row["employee"] == 301)
        .unwrap();
    engineer["mark_off"] = json!([{"start":departure,"end":departure+1}]);
    scenario["physical"]["crew"]["actual_roster"] = truth;
    let p = input("actual-loss", &scenario);
    let checkpoint = path("before-entry-loss.snapshot");
    let before = parsed(run(
        &p,
        departure - 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    ));
    for employee in [301, 302] {
        let row = journal(&before, 3, employee).unwrap();
        assert!(closed(row).is_empty());
        assert_eq!(row["open"]["activity"], "other_mandatory_service");
        assert!(row["released_by"].is_null());
    }
    assert!(journal(&before, 3, 401).is_none());
    assert!(journal(&before, 3, 402).is_none());
    no_future_duties(&before, departure - 1);
    let snapshot = fs::read(&checkpoint).unwrap();
    let resume = ["--resume", checkpoint.to_str().unwrap()];
    assert_eq!(parsed(run(&p, departure - 1, &resume)), before);
    for extra in [&[][..], &resume[..]] {
        let output = run(&p, departure, extra);
        assert!(
            !output.status.success(),
            "unavailable issued engineer operated the train"
        );
        assert!(
            output.stdout.is_empty(),
            "entry refusal published future duty"
        );
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            error.contains("crew entry") && error.contains("Unavailable"),
            "{error}"
        );
    }
    assert_eq!(fs::read(&checkpoint).unwrap(), snapshot);
    eprintln!(
        "future mark-off preserves the earlier report and mandatory duty; fresh and resumed entry both refuse without selecting truth-only spare crews"
    );
}

#[test]
fn preparation_overrun_commits_due_audit_before_entry_and_resumes() {
    const ROLLING_LIMIT: i64 = 20_000_000;
    const SLACK: i64 = 100_000;
    let mut scenario = fixture();
    scenario["physical"]["onward"] = json!([]);
    scenario["physical"]["crew"]["calls"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["train"] == 1 || row["train"] == 2);
    scenario["physical"]["crew"]
        .as_object_mut()
        .unwrap()
        .remove("wait_for_crew");
    scenario["physical"]["crew"]["roster"]["regimes"][0]["rolling"]["max_duty_ms"] =
        json!(ROLLING_LIMIT);
    let control = parsed(run(&input("due-control", &scenario), FINISH, &[]));
    let call_at = tick(&coverage(&control, 1)["called_ms"]);
    let reported = tick(&coverage(&control, 1)["report_ms"]);
    let departure = tick(&coverage(&control, 1)["operate_from_ms"]);
    let due = reported + SLACK + 1;
    let until = due + 137;
    assert!(reported < due && until < departure - 1);

    // Actual exposure differs from the proposed roster. Qualifying rest before
    // the call resets the tour, while prior work still counts in the rolling window.
    let mut truth = scenario["physical"]["crew"]["roster"].clone();
    let prior_end = call_at - REST;
    let prior_start = prior_end - (ROLLING_LIMIT - SLACK);
    let engineer = truth["employees"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["employee"] == 101)
        .unwrap();
    engineer["history"] = json!({
        "basis":"declared_rested", "from_ms":prior_start, "through_ms":call_at,
        "records":[
            {"from":prior_start,"to":prior_end,"activity":"other_mandatory_service"},
            {"from":prior_end,"to":call_at,"activity":"rest"}
        ]
    });
    scenario["physical"]["crew"]["actual_roster"] = truth;
    let p = input("preparation-overrun", &scenario);
    let pending = path("before-due.snapshot");
    let before = parsed(run(
        &p,
        due - 1,
        &["--checkpoint", pending.to_str().unwrap()],
    ));
    no_future_duties(&before, due - 1);
    assert!(
        crews(&before)["committed_duty_audits"]
            .as_array()
            .unwrap()
            .iter()
            .all(|audit| audit["report"]["violations"] == json!([]))
    );
    let after = parsed(run(&p, until, &[]));
    let checkpoint = path("after-due.snapshot");
    assert_eq!(
        parsed(run(
            &p,
            until,
            &[
                "--resume",
                pending.to_str().unwrap(),
                "--checkpoint",
                checkpoint.to_str().unwrap(),
            ],
        )),
        after,
        "restoring the pending alarm changed the committed audit or freight prefix"
    );
    assert_eq!(tick(&crews(&after)["as_of_ms"]), until);
    let committed = crews(&after)["committed_duty_audits"]
        .as_array()
        .unwrap()
        .iter()
        .find(|audit| {
            audit["employee"] == entity(8, 101)
                && audit["train"] == entity(2, 1)
                && audit["checked_by"]["t"] == due
        })
        .expect("the first illegal preparation millisecond must commit a due audit");
    assert_eq!(committed["checked_by"]["target"], entity(2, 1));
    assert_eq!(
        committed["checked_by"]["phase"],
        json!(frr_kernel::Phase::Crew)
    );
    assert_eq!(tick(&committed["report"]["through"]), due);
    assert!(committed["report"]["start"].get("Ok").is_some());
    assert_eq!(committed["report"]["incomplete_history"], json!([]));
    assert_eq!(
        committed["report"]["violations"],
        json!([{
            "clause":"rolling_duty", "at":due,
            "used_ms":ROLLING_LIMIT+1, "limit_ms":ROLLING_LIMIT
        }])
    );
    let queried = crews(&after)["actual_duty_audits"]
        .as_array()
        .unwrap()
        .iter()
        .find(|audit| audit["employee"] == entity(8, 101))
        .unwrap();
    assert!(queried["checked_by"].is_null());
    assert_eq!(tick(&queried["report"]["through"]), until);
    assert_eq!(
        queried["report"]["violations"],
        committed["report"]["violations"]
    );
    assert_eq!(duties(&after), duties(&before), "an audit invented work");
    let preparing = journal(&after, 1, 101).unwrap();
    assert!(closed(preparing).is_empty());
    assert_eq!(preparing["open"]["activity"], "other_mandatory_service");
    assert_eq!(coverage(&after, 1)["status"], "awaiting_departure");
    for field in [
        "operate_from_ms",
        "operate_until_ms",
        "release_ms",
        "departure_event",
    ] {
        assert!(coverage(&after, 1)[field].is_null(), "future {field}");
    }

    let snapshot = fs::read(&checkpoint).unwrap();
    let resume = ["--resume", checkpoint.to_str().unwrap()];
    for extra in [&[][..], &resume[..]] {
        let refused = run(&p, departure, extra);
        assert!(
            !refused.status.success(),
            "over-limit crew entered the train"
        );
        assert!(refused.stdout.is_empty(), "refusal published future duty");
        let error = String::from_utf8_lossy(&refused.stderr);
        assert!(
            error.contains("crew entry") && error.contains("RollingDuty"),
            "{error}"
        );
    }
    assert_eq!(fs::read(&checkpoint).unwrap(), snapshot);
    eprintln!(
        "rolling exposure first violates during preparation; the exact alarm is committed before the queried horizon, survives resume, and both later entries refuse"
    );
}

#[test]
fn incoming_only_actual_duties_resume_and_bind_execution_mode_to_checkpoint() {
    let mut scenario = fixture();
    scenario["physical"]["onward"] = json!([]);
    scenario["physical"]["crew"]["calls"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["train"] == 1 || row["train"] == 2);
    scenario["physical"]["crew"]
        .as_object_mut()
        .unwrap()
        .remove("wait_for_crew");
    let p = input("incoming-only", &scenario);
    let full = parsed(run(&p, FINISH, &[]));
    assert!(full["onward"]["crews"].is_null());
    assert_eq!(
        full["physical"]["crews"]["release_basis"],
        "committed_crew_duty_release"
    );
    assert_eq!(duties(&full).len(), 4);
    for (train, employees) in [(1, [101, 102]), (2, [201, 202])] {
        assert_eq!(coverage(&full, train)["status"], "released");
        for employee in employees {
            let row = journal(&full, train, employee).unwrap();
            assert_eq!(closed(row).len(), 4);
            assert_eq!(
                row["released_by"]["t"],
                coverage(&full, train)["release_ms"]
            );
        }
    }
    no_future_duties(&full, FINISH);
    let until = tick(&coverage(&full, 1)["release_ms"]) - 1;
    let checkpoint = path("incoming-handover.snapshot");
    let paused = parsed(run(
        &p,
        until,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    ));
    assert_eq!(coverage(&paused, 1)["status"], "administrative_handover");
    assert!(coverage(&paused, 1)["release_ms"].is_null());
    no_future_duties(&paused, until);
    let resume = ["--resume", checkpoint.to_str().unwrap()];
    assert_eq!(parsed(run(&p, FINISH, &resume)), full);

    scenario["physical"]["crew"]["execute_duties"] = json!(false);
    let disabled = input("incoming-admission-only", &scenario);
    let legacy = parsed(run(&disabled, FINISH, &[]));
    assert!(legacy["physical"]["crews"].get("actual_duties").is_none());
    let refused = run(&disabled, FINISH, &resume);
    assert!(
        !refused.status.success(),
        "execution-disabled replay accepted an actual-duty checkpoint"
    );
    assert!(refused.stdout.is_empty());
    let error = String::from_utf8_lossy(&refused.stderr);
    assert!(error.to_ascii_lowercase().contains("checkpoint"), "{error}");
    eprintln!(
        "incoming-only journals execute and resume under physical.crews; a checkpoint cannot silently switch duty execution off"
    );
}
