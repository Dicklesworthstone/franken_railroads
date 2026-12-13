//! Transport is part of the duty chosen by the caller and of the factual
//! journey; a planned arrival alone cannot establish crew presence at relief.
use super::*;

fn transport_fixture() -> Value {
    serde_json::from_slice(include_bytes!(
        "../../../fixtures/shortline/transported-relief-journey.json"
    ))
    .unwrap()
}

fn transports(report: &Value) -> &[Value] {
    crews(report)["transports"]
        .as_array()
        .expect("committed crew transport list")
}

fn no_future_transport(report: &Value, until: i64) {
    no_future_duties(report, until);
    for transport in transports(report) {
        assert!(tick(&transport["departed_by"]["t"]) <= until);
        if !transport["arrived_by"].is_null() {
            assert!(tick(&transport["arrived_by"]["t"]) <= until);
            assert!(tick(&transport["departed_by"]["t"]) < tick(&transport["arrived_by"]["t"]));
        }
    }
}

#[test]
fn transported_automatic_relief_preserves_the_journey_and_resumes_each_travel_boundary() {
    let scenario = transport_fixture();
    let source = input("transported-automatic-relief", &scenario);
    let full = run(&source, FINISH, &[]);
    assert_eq!(full["status"], "completed");
    assert_eq!(full["connections_made"], 1);
    assert_eq!(full["missed"], 0);
    assert_eq!(transports(&full).len(), 1);
    assert_eq!(reliefs(&full).len(), 1);
    let travel = &transports(&full)[0];
    assert_eq!(travel["train"], entity(2, 3));
    assert_eq!(travel["assignment"], json!([INCOMING, 1]));
    assert_eq!(travel["origin"], 6);
    assert_eq!(travel["destination"], 4);
    assert_eq!(travel["engineer"], entity(8, 501));
    assert_eq!(travel["conductor"], entity(8, 502));
    assert_eq!(reliefs(&full)[0]["after_step"], 4);
    let depart = tick(&travel["departed_by"]["t"]);
    let arrive = tick(&travel["arrived_by"]["t"]);
    let handover = tick(&reliefs(&full)[0]["committed_by"]["t"]);
    assert_eq!(arrive - depart, 600_000);
    assert_eq!(handover - arrive, 900_000);
    for employee in [501, 502] {
        let journal = duty(&full, INCOMING, employee).unwrap();
        assert_eq!(journal["report_terminal"], 6);
        assert_eq!(journal["reported_by"], travel["departed_by"]);
        let deadhead = &journal["closed"][0];
        assert_eq!(deadhead["record"]["activity"], "deadhead_to_assignment");
        assert_eq!(deadhead["opened_by"], travel["departed_by"]);
        assert_eq!(deadhead["closed_by"], travel["arrived_by"]);
        assert_eq!(tick(&deadhead["record"]["from"]), depart);
        assert_eq!(tick(&deadhead["record"]["to"]), arrive);
        assert_eq!(
            journal["closed"][1]["record"]["activity"],
            "other_mandatory_service"
        );
        assert_eq!(
            journal["closed"][2]["opened_by"],
            reliefs(&full)[0]["committed_by"]
        );
    }
    no_future_transport(&full, FINISH);

    let mut previous: Option<PathBuf> = None;
    for until in [
        depart - 1,
        depart,
        arrive - 1,
        arrive,
        handover - 1,
        handover,
        handover + 1,
    ] {
        let checkpoint = path("transport-prefix.snapshot");
        let mut args = vec!["--checkpoint", checkpoint.to_str().unwrap()];
        if let Some(previous) = &previous {
            args.extend(["--resume", previous.to_str().unwrap()]);
        }
        let prefix = run(&source, until, &args);
        assert_eq!(transports(&prefix).len(), usize::from(until >= depart));
        assert_eq!(reliefs(&prefix).len(), usize::from(until >= handover));
        assert_eq!(car_location(&prefix), &json!({"train":"3"}));
        assert_eq!(unit(&prefix)["train"], "3");
        for employee in [501, 502] {
            let journal = duty(&prefix, INCOMING, employee);
            if until < depart {
                assert!(
                    journal.is_none(),
                    "scheduled travel became a premature report"
                );
            } else {
                assert_eq!(
                    transports(&prefix)[0]["arrived_by"].is_null(),
                    until < arrive
                );
                let activity = if until < arrive {
                    "deadhead_to_assignment"
                } else if until < handover {
                    "other_mandatory_service"
                } else {
                    "operating"
                };
                assert_eq!(journal.unwrap()["open"]["activity"], activity);
            }
        }
        no_future_transport(&prefix, until);
        previous = Some(checkpoint);
    }
    let resumed = run(
        &source,
        FINISH,
        &["--resume", previous.unwrap().to_str().unwrap()],
    );
    assert_eq!(
        resumed, full,
        "transport checkpoint changed actual execution"
    );

    let stationed: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/shortline/automatic-relief-journey.json"
    ))
    .unwrap();
    let control = run(&input("stationed-relief-control", &stationed), FINISH, &[]);
    assert!(crews(&control).get("transports").is_none());
    assert_eq!(full["onward"]["totals"], control["onward"]["totals"]);
    assert_eq!(
        full["onward"]["destination_arrivals"],
        control["onward"]["destination_arrivals"]
    );
    assert_eq!(unit(&full), unit(&control));
    eprintln!(
        "automatic selection skips an unstaffed earlier point, transports the exact pair from depot6 to relief4 on duty, commits arrival before takeover, retains car1/train3/power103, and restores all seven travel/handover cuts"
    );
}

#[test]
fn transported_relief_selection_charges_travel_and_never_teleports_employees() {
    let scenario = transport_fixture();
    let full = run(&input("transport-duty-control", &scenario), FINISH, &[]);
    let journal = duty(&full, INCOMING, 501).unwrap();
    let actual_duty = tick(&journal["released_by"]["t"]) - tick(&journal["reported_by"]["t"]);
    let cap = scenario["physical"]["crew"]["roster"]["regimes"][0]["max_tour_duty_ms"]
        .as_i64()
        .unwrap();
    let exact_duration = 600_000 + cap - actual_duty;
    assert!(exact_duration > 600_000);
    let mut exact = scenario.clone();
    exact["physical"]["crew"]["relief_candidates"][0]["transport"]["duration_ms"] =
        json!(exact_duration);
    let boundary = run(&input("transport-exact-duty-cap", &exact), FINISH, &[]);
    no_future_transport(&boundary, FINISH);
    let mut too_long = exact;
    too_long["physical"]["crew"]["relief_candidates"][0]["transport"]["duration_ms"] =
        json!(exact_duration + 1);
    let error = refused(
        command(&input("transport-over-duty-cap", &too_long), FINISH, &[]),
        "one extra travel millisecond exceeds the complete duty cap",
    );
    assert!(error.to_ascii_lowercase().contains("crew"), "{error}");

    let mut no_transport = scenario;
    no_transport["physical"]["crew"]["relief_candidates"][0]
        .as_object_mut()
        .unwrap()
        .remove("transport");
    refused(
        command(
            &input("depot-without-transport", &no_transport),
            FINISH,
            &[],
        ),
        "employees at depot6 cannot appear at terminal4 without travel",
    );
    eprintln!(
        "incoming full-duty selection includes all travel through exact cap; one extra millisecond or removing the required positioning refuses the journey"
    );
}

#[test]
fn actual_transport_departure_refuses_the_selected_pair_without_publishing_future_arrival() {
    let mut scenario = transport_fixture();
    let control = run(&input("transport-truth-control", &scenario), FINISH, &[]);
    let depart = tick(&transports(&control)[0]["departed_by"]["t"]);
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
        .unwrap()["mark_off"] = json!([{"start":depart,"end":depart+1}]);
    scenario["physical"]["crew"]["actual_roster"] = actual;
    let source = input("transport-actual-markoff", &scenario);
    let checkpoint = path("transport-refusal.snapshot");
    let prefix = run(
        &source,
        depart - 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    );
    assert!(transports(&prefix).is_empty());
    assert!(reliefs(&prefix).is_empty());
    for employee in [501, 502, 601, 602] {
        assert!(duty(&prefix, INCOMING, employee).is_none());
    }
    let before = fs::read(&checkpoint).unwrap();
    for resume in [false, true] {
        let extra = if resume {
            vec!["--resume", checkpoint.to_str().unwrap()]
        } else {
            Vec::new()
        };
        let error = refused(
            command(&source, depart, &extra),
            "unavailable actual transport pair",
        );
        assert!(error.to_ascii_lowercase().contains("crew"), "{error}");
    }
    assert_eq!(fs::read(&checkpoint).unwrap(), before);
    eprintln!(
        "actual loss blocks departure before duty/transport facts open, including after checkpoint restore; available truth-only spares cannot replace the called pair"
    );
}

#[test]
fn transport_validates_inputs_and_binds_the_selected_travel_assumption() {
    for (name, origin, duration) in [
        ("zero-origin", 0, 600000),
        ("same-terminal", 4, 600000),
        ("zero-travel", 6, 0),
    ] {
        let mut scenario = transport_fixture();
        scenario["physical"]["crew"]["relief_candidates"][0]["transport"] =
            json!({"from_terminal":origin,"duration_ms":duration});
        refused(command(&input(name, &scenario), FINISH, &[]), name);
    }
    let mut scenario = transport_fixture();
    let source = input("transport-input-binding", &scenario);
    let control = run(&source, FINISH, &[]);
    let depart = tick(&transports(&control)[0]["departed_by"]["t"]);
    let checkpoint = path("transport-input.snapshot");
    run(
        &source,
        depart,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    );
    scenario["physical"]["crew"]["relief_candidates"][0]["transport"]["duration_ms"] =
        json!(600001);
    let changed = input("changed-transport-duration", &scenario);
    run(&changed, FINISH, &[]);
    let error = refused(
        command(
            &changed,
            FINISH,
            &["--resume", checkpoint.to_str().unwrap()],
        ),
        "changed declared travel duration",
    );
    assert!(error.to_ascii_lowercase().contains("checkpoint"), "{error}");
    eprintln!(
        "transport rejects invalid terminals and zero travel, and a changed valid travel duration cannot reinterpret an existing departure checkpoint"
    );
}
