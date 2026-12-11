//! Returning employees remain unavailable through waiting and road travel.
//! The synthetic regime treats these activities as limbo, never as rest.
use super::*;

const MIDDLE: u64 = 3002;

fn returning_fixture() -> Value {
    serde_json::from_slice(include_bytes!(
        "../../../fixtures/shortline/returning-relief-chain-journey.json"
    ))
    .unwrap()
}

fn returns(report: &Value) -> &[Value] {
    crews(report)["release_transports"]
        .as_array()
        .expect("committed return transport list")
}

fn returned(report: &Value, assignment: u64) -> Option<&Value> {
    returns(report)
        .iter()
        .find(|row| row["assignment"] == json!([assignment, 1]))
}

fn no_future_returns(report: &Value, until: i64) {
    no_future_duties(report, until);
    for travel in returns(report) {
        let depart = tick(&travel["departed_by"]["t"]);
        assert!(depart <= until, "future return departure: {travel}");
        if let Some(arrive) = travel["arrived_by"]["t"].as_i64() {
            assert!(depart < arrive && arrive <= until);
        }
    }
}

#[test]
fn returning_chain_keeps_train_work_separate_from_final_release_and_restores_each_boundary() {
    let scenario = returning_fixture();
    let source = input("returning-chain", &scenario);
    let full = run(&source, FINISH, &[]);
    assert_eq!(full["status"], "completed");
    assert_eq!(reliefs(&full).len(), 2);
    assert_eq!(returns(&full).len(), 3);
    let positioning = crews(&full)["transports"].as_array().unwrap();
    assert_eq!(positioning.len(), 1);
    assert_eq!(positioning[0]["assignment"], json!([MIDDLE, 1]));
    assert_eq!(positioning[0]["origin"], 6);
    assert_eq!(positioning[0]["destination"], 5);

    let mut cuts = Vec::new();
    let mut boundaries = Vec::new();
    for (assignment, engineer, conductor, origin, destination, wait, duration) in [
        (OUTGOING, 301, 302, 5, 2, 300_000, 900_000),
        (MIDDLE, 601, 602, 4, 6, 300_000, 6_000_000),
        (INCOMING, 501, 502, 3, 4, 0, 900_000),
    ] {
        let travel = returned(&full, assignment).unwrap();
        assert_eq!(travel["train"], entity(2, 3));
        assert_eq!(travel["engineer"], entity(8, engineer));
        assert_eq!(travel["conductor"], entity(8, conductor));
        assert_eq!(travel["origin"], origin);
        assert_eq!(travel["destination"], destination);
        let depart = tick(&travel["departed_by"]["t"]);
        let arrive = tick(&travel["arrived_by"]["t"]);
        let ready = depart - wait;
        assert_eq!(arrive - depart, duration);
        assert!(arrive < FINISH);
        if assignment != INCOMING {
            let handover = reliefs(&full)
                .iter()
                .find(|row| row["outgoing"] == json!([assignment, 1]))
                .unwrap();
            assert_eq!(ready, tick(&handover["committed_by"]["t"]));
        }
        for employee in [engineer, conductor] {
            let journal = duty(&full, assignment, employee).unwrap();
            assert_eq!(journal["release_terminal"], destination);
            assert_eq!(journal["released_by"], travel["arrived_by"]);
            let records = journal["closed"].as_array().unwrap();
            assert!(
                records
                    .iter()
                    .all(|row| row["record"]["activity"] != "rest")
            );
            let deadhead = records.last().unwrap();
            assert_eq!(deadhead["record"]["activity"], "deadhead_toward_release");
            assert_eq!(deadhead["opened_by"], travel["departed_by"]);
            assert_eq!(deadhead["closed_by"], travel["arrived_by"]);
            assert_eq!(tick(&deadhead["record"]["from"]), depart);
            assert_eq!(tick(&deadhead["record"]["to"]), arrive);
            let waiting: Vec<_> = records
                .iter()
                .filter(|row| row["record"]["activity"] == "awaiting_transport")
                .collect();
            assert_eq!(waiting.len(), usize::from(wait != 0));
            if wait != 0 {
                assert_eq!(tick(&waiting[0]["record"]["from"]), ready);
                assert_eq!(tick(&waiting[0]["record"]["to"]), depart);
                assert_eq!(waiting[0]["closed_by"], travel["departed_by"]);
            }
        }
        boundaries.push((assignment, engineer, conductor, ready, depart, arrive));
        cuts.extend([
            ready - 1,
            ready,
            ready + 1,
            depart - 1,
            depart,
            arrive - 1,
            arrive,
        ]);
    }
    let middle = duty(&full, MIDDLE, 601).unwrap();
    assert_eq!(middle["report_terminal"], 6);
    assert_eq!(middle["reported_by"], positioning[0]["departed_by"]);
    let elapsed = tick(&middle["released_by"]["t"]) - tick(&middle["reported_by"]["t"]);
    let cap = tick(&scenario["physical"]["crew"]["roster"]["regimes"][0]["max_tour_duty_ms"]);
    assert!(
        elapsed > cap,
        "return limbo must not consume the operating duty cap"
    );
    no_future_returns(&full, FINISH);

    let control: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/shortline/automatic-relief-chain-journey.json"
    ))
    .unwrap();
    let control = run(&input("returning-chain-control", &control), FINISH, &[]);
    for field in ["totals", "destination_arrivals", "car_locations"] {
        assert_eq!(full["onward"][field], control["onward"][field], "{field}");
    }
    assert_eq!(unit(&full), unit(&control));
    for field in ["connections_made", "missed"] {
        assert_eq!(full[field], control[field]);
    }

    cuts.sort_unstable();
    cuts.dedup();
    let mut previous: Option<PathBuf> = None;
    for until in cuts {
        let checkpoint = path("returning-chain.snapshot");
        let mut args = vec!["--checkpoint", checkpoint.to_str().unwrap()];
        if let Some(previous) = &previous {
            args.extend(["--resume", previous.to_str().unwrap()]);
        }
        let prefix = run(&source, until, &args);
        for &(assignment, engineer, conductor, ready, depart, arrive) in &boundaries {
            let travel = returned(&prefix, assignment);
            assert_eq!(travel.is_some(), until >= depart);
            if let Some(travel) = travel {
                assert_eq!(travel["arrived_by"].is_null(), until < arrive);
            }
            if until < ready {
                continue;
            }
            for employee in [engineer, conductor] {
                let journal = duty(&prefix, assignment, employee).unwrap();
                assert_eq!(journal["released_by"].is_null(), until < arrive);
                if until < arrive {
                    let activity = if until < depart {
                        "awaiting_transport"
                    } else {
                        "deadhead_toward_release"
                    };
                    assert_eq!(journal["open"]["activity"], activity);
                    assert!(coverage(&prefix, assignment)["release_ms"].is_null());
                    assert!(coverage(&prefix, assignment)["release_event"].is_null());
                }
            }
            let status = if until < depart {
                "awaiting_transport"
            } else if until < arrive {
                "travelling_toward_release"
            } else {
                "released"
            };
            assert_eq!(coverage(&prefix, assignment)["status"], status);
        }
        no_future_returns(&prefix, until);
        previous = Some(checkpoint);
    }
    let resumed = run(
        &source,
        FINISH,
        &["--resume", previous.unwrap().to_str().unwrap()],
    );
    assert_eq!(
        resumed, full,
        "return boundaries changed on checkpoint restore"
    );
    eprintln!(
        "three crews finish train work before final release; middle positioning still arrives at the physical relief point, limbo is not rest or charged duty, and every wait/departure/arrival cut restores the same freight and crew facts"
    );
}

fn incoming_only() -> Value {
    let mut scenario: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/shortline/actual-crew-journey.json"
    ))
    .unwrap();
    scenario["physical"]["onward"] = json!([]);
    scenario["physical"]["crew"]["calls"]
        .as_array_mut()
        .unwrap()
        .retain(|call| call["train"] == 1 || call["train"] == 2);
    scenario["physical"]["crew"]
        .as_object_mut()
        .unwrap()
        .remove("wait_for_crew");
    scenario
}

fn physical_duty(report: &Value, employee: u64) -> &Value {
    report["physical"]["crews"]["actual_duties"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["train"] == entity(2, 1) && row["employee"] == entity(8, employee))
        .unwrap()
}

#[test]
fn ordinary_final_route_return_executes_without_relief_and_omits_empty_waiting() {
    let mut scenario = incoming_only();
    let control = run(&input("ordinary-return-control", &scenario), FINISH, &[]);
    let ready = tick(&physical_duty(&control, 101)["released_by"]["t"]);
    scenario["physical"]["crew"]["calls"][0]["release_transport"] =
        json!({"to_terminal":1,"duration_ms":900000});
    let source = input("ordinary-return", &scenario);
    let full = run(&source, FINISH, &[]);
    assert!(full["onward"]["crews"].is_null());
    let actual = &full["physical"]["crews"];
    assert_eq!(actual["reliefs"], json!([]));
    assert_eq!(actual["release_transports"].as_array().unwrap().len(), 1);
    let travel = &actual["release_transports"][0];
    assert_eq!(travel["origin"], 2);
    assert_eq!(travel["destination"], 1);
    assert_eq!(tick(&travel["departed_by"]["t"]), ready);
    assert_eq!(tick(&travel["arrived_by"]["t"]), ready + 900_000);
    for employee in [101, 102] {
        let journal = physical_duty(&full, employee);
        assert_eq!(journal["released_by"], travel["arrived_by"]);
        assert_eq!(journal["release_terminal"], 1);
        assert!(journal["closed"].as_array().unwrap().iter().all(|row| {
            row["record"]["activity"] != "awaiting_transport" && row["record"]["activity"] != "rest"
        }));
    }
    let checkpoint = path("ordinary-return.snapshot");
    let prefix = run(
        &source,
        ready,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    );
    assert!(prefix["physical"]["crews"]["release_transports"][0]["arrived_by"].is_null());
    for employee in [101, 102] {
        let journal = physical_duty(&prefix, employee);
        assert!(journal["released_by"].is_null());
        assert_eq!(journal["open"]["activity"], "deadhead_toward_release");
    }
    let resumed = run(&source, FINISH, &["--resume", checkpoint.to_str().unwrap()]);
    assert_eq!(resumed, full);
    for audit in actual["actual_duty_audits"].as_array().unwrap() {
        assert_eq!(audit["report"]["violations"], json!([]));
        assert_eq!(audit["report"]["incomplete_history"], json!([]));
    }
    for field in ["connections_made", "missed"] {
        assert_eq!(full[field], control[field]);
    }
    eprintln!(
        "an ordinary route completion starts a zero-wait return at the train-work boundary; physical-only execution resumes with no premature release or empty waiting record"
    );
}

#[test]
fn return_tail_reserves_employees_and_rejects_invalid_unused_candidates() {
    let scenario = returning_fixture();
    let full = run(&input("return-reservation-control", &scenario), FINISH, &[]);
    let travel = returned(&full, MIDDLE).unwrap();
    let depart = tick(&travel["departed_by"]["t"]);
    let arrive = tick(&travel["arrived_by"]["t"]);
    let mut unavailable = scenario;
    unavailable["physical"]["crew"]["roster"]["employees"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["employee"] == 601)
        .unwrap()["mark_off"] = json!([{"start":depart,"end":arrive}]);
    let checkpoint = path("return-reservation-refusal.snapshot");
    let error = refused(
        command(
            &input("return-reservation-refusal", &unavailable),
            FINISH,
            &["--checkpoint", checkpoint.to_str().unwrap()],
        ),
        "mark-off solely during return blocks the complete selected duty",
    );
    assert!(error.to_ascii_lowercase().contains("crew"), "{error}");
    assert!(!checkpoint.exists());

    for (name, destination, wait, duration) in [
        ("zero-return-terminal", 0, 0, 900_000),
        ("same-return-terminal", 4, 0, 900_000),
        ("zero-return-duration", 6, 0, 0),
        ("return-wait-overflow", 6, u64::MAX, 900_000),
        ("return-travel-overflow", 6, 0, u64::MAX),
    ] {
        let mut scenario = returning_fixture();
        scenario["physical"]["crew"]["roster"]["regimes"][0]["max_tour_duty_ms"] =
            json!(28_800_000);
        scenario["physical"]["crew"]["relief_candidates"][0]["outgoing_transport"] =
            json!({"to_terminal":destination,"wait_ms":wait,"duration_ms":duration});
        refused(command(&input(name, &scenario), FINISH, &[]), name);
    }
    let mut disabled = incoming_only();
    disabled["physical"]["crew"]["calls"][0]["release_transport"] =
        json!({"to_terminal":1,"duration_ms":900000});
    disabled["physical"]["crew"]["execute_duties"] = json!(false);
    let error = refused(
        command(&input("return-without-execution", &disabled), FINISH, &[]),
        "return transport requires factual duty execution",
    );
    assert!(error.contains("execute_duties"), "{error}");
    eprintln!(
        "return-tail availability participates in whole-chain reservation; invalid destinations, zero travel and both clock overflows refuse even unused candidates, and guard-only calls cannot claim returns"
    );
}

#[test]
fn a_changed_return_assumption_cannot_reinterpret_a_committed_handover() {
    let mut scenario = returning_fixture();
    let source = input("return-checkpoint-binding", &scenario);
    let full = run(&source, FINISH, &[]);
    let handover = tick(&reliefs(&full)[0]["committed_by"]["t"]);
    let checkpoint = path("return-checkpoint-binding.snapshot");
    run(
        &source,
        handover,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    );
    let before = fs::read(&checkpoint).unwrap();
    scenario["physical"]["crew"]["relief_candidates"][1]["outgoing_transport"]["duration_ms"] =
        json!(900_001);
    let changed = input("changed-return-assumption", &scenario);
    run(&changed, FINISH, &[]);
    let error = refused(
        command(
            &changed,
            FINISH,
            &["--resume", checkpoint.to_str().unwrap()],
        ),
        "changed return duration must not reuse committed handover facts",
    );
    assert!(error.to_ascii_lowercase().contains("checkpoint"), "{error}");
    assert_eq!(fs::read(&checkpoint).unwrap(), before);
    eprintln!(
        "a valid new return duration executes independently but refuses a prior checkpoint without modifying its bytes"
    );
}
