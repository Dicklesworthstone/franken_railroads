//! The delivered roster chooses one complete plan; actual facts can refuse
//! execution but cannot choose a different point or substitute employees.
use super::*;

fn automatic_fixture() -> Value {
    serde_json::from_slice(include_bytes!(
        "../../../fixtures/shortline/automatic-relief-journey.json"
    ))
    .unwrap()
}

fn add_pair(scenario: &mut Value, terminal: u32, engineer: u64, conductor: u64) {
    let employees = scenario["physical"]["crew"]["roster"]["employees"]
        .as_array_mut()
        .unwrap();
    for (old, new) in [(501, engineer), (502, conductor)] {
        let mut employee = employees
            .iter()
            .find(|employee| employee["employee"] == old)
            .unwrap()
            .clone();
        employee["employee"] = json!(new);
        employee["terminal"] = json!(terminal);
        employee["board_rank"] = json!(new);
        employees.push(employee);
    }
}

#[test]
fn automatic_relief_skips_an_unstaffed_point_and_restores_the_selected_handover() {
    let scenario = automatic_fixture();
    let source = input("automatic", &scenario);
    let full = run(&source, FINISH, &[]);
    assert_eq!(full["status"], "completed");
    assert_eq!(full["connections_made"], 1);
    assert_eq!(full["missed"], 0);
    assert_eq!(reliefs(&full).len(), 1);
    let selected = &reliefs(&full)[0];
    assert_eq!(selected["after_step"], 4);
    assert_eq!(selected["incoming"], json!([3001, 1]));
    assert_eq!(selected["incoming_engineer"], entity(8, 501));
    assert_eq!(selected["incoming_conductor"], entity(8, 502));
    assert!(
        crews(&full)["coverage"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["assignment"] != 3002),
        "failed earlier candidate must not reserve or report a crew"
    );
    assert_eq!(unit(&full)["last_train"], "3");
    no_future_duties(&full, FINISH);

    let at = tick(&selected["committed_by"]["t"]);
    let mut previous: Option<PathBuf> = None;
    for until in [at - 1, at, at + 1] {
        let checkpoint = path("automatic.snapshot");
        let mut args = vec!["--checkpoint", checkpoint.to_str().unwrap()];
        if let Some(previous) = &previous {
            args.extend(["--resume", previous.to_str().unwrap()]);
        }
        let prefix = run(&source, until, &args);
        assert_eq!(reliefs(&prefix).len(), usize::from(until >= at));
        assert_eq!(car_location(&prefix), &json!({"train":"3"}));
        assert_eq!(unit(&prefix)["train"], "3");
        no_future_duties(&prefix, until);
        previous = Some(checkpoint);
    }
    let resumed = run(
        &source,
        FINISH,
        &["--resume", previous.unwrap().to_str().unwrap()],
    );
    assert_eq!(resumed, full, "automatic choice changed across restore");

    let mut reversed = scenario;
    reversed["physical"]["crew"]["relief_candidates"]
        .as_array_mut()
        .unwrap()
        .reverse();
    let reordered = run(&input("reordered-candidates", &reversed), FINISH, &[]);
    assert_eq!(reliefs(&reordered), reliefs(&full));
    assert_eq!(crews(&reordered)["coverage"], crews(&full)["coverage"]);
    assert_eq!(reordered["onward"]["totals"], full["onward"]["totals"]);
    eprintln!(
        "automatic relief skips unstaffed terminal5, pins employees501/502 at step4, preserves the freight and power, and resumes identically through handover"
    );
}

#[test]
fn automatic_relief_uses_the_first_feasible_point_and_prefers_a_complete_whole_duty() {
    let mut scenario = automatic_fixture();
    add_pair(&mut scenario, 5, 601, 602);
    let restricted_cap = scenario["physical"]["crew"]["roster"]["regimes"][0]["max_tour_duty_ms"]
        .as_i64()
        .unwrap();
    let capped = run(&input("earlier-staffed-over-duty", &scenario), FINISH, &[]);
    assert_eq!(reliefs(&capped).len(), 1);
    assert_eq!(
        reliefs(&capped)[0]["after_step"], 4,
        "staffing the earlier point does not make its longer incoming duty legal"
    );
    assert!(
        crews(&capped)["coverage"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| {
                row["assignment"] != 3002
                    && row["engineer"] != "601"
                    && row["conductor"] != "602"
            }),
        "an infeasible early chain must not reserve either incoming employee"
    );
    assert!(duty(&capped, 3002, 601).is_none());
    assert!(duty(&capped, 3002, 602).is_none());
    no_future_duties(&capped, FINISH);

    // The earlier incoming segment needs about 9.76 million milliseconds,
    // above the fixture's 9.2 million limit. A ten-million limit covers that
    // segment while still requiring relief for the roughly 13.95-million duty.
    scenario["physical"]["crew"]["roster"]["regimes"][0]["max_tour_duty_ms"] = json!(10_000_000);
    let early_cap = scenario["physical"]["crew"]["roster"]["regimes"][0]["max_tour_duty_ms"]
        .as_i64()
        .unwrap();
    let early = run(&input("earlier-staffed-point", &scenario), FINISH, &[]);
    assert_eq!(reliefs(&early).len(), 1);
    assert_eq!(reliefs(&early)[0]["after_step"], 2);
    assert_eq!(reliefs(&early)[0]["incoming"], json!([3002, 1]));
    assert_eq!(reliefs(&early)[0]["incoming_engineer"], entity(8, 601));
    assert_eq!(reliefs(&early)[0]["incoming_conductor"], entity(8, 602));
    for employee in [601, 602] {
        let journal = duty(&early, 3002, employee).unwrap();
        let duration = tick(&journal["released_by"]["t"]) - tick(&journal["reported_by"]["t"]);
        assert!(
            restricted_cap < duration && duration <= early_cap,
            "incoming employee {employee} duty {duration} must exceed {restricted_cap} and fit {early_cap}"
        );
    }
    no_future_duties(&early, FINISH);

    scenario["physical"]["crew"]["roster"]["regimes"][0]["max_tour_duty_ms"] = json!(28_800_000);
    let whole = run(&input("automatic-whole-control", &scenario), FINISH, &[]);
    assert!(
        reliefs(&whole).is_empty(),
        "a feasible whole duty needs no relief"
    );
    assert_eq!(crews(&whole)["actual_duties"].as_array().unwrap().len(), 6);
    let whole_call = coverage(&whole, OUTGOING);
    let whole_duration =
        tick(&whole_call["release_event"]["t"]) - tick(&whole_call["report_event"]["t"]);
    assert!(
        whole_duration > early_cap,
        "whole duty {whole_duration} must remain infeasible at the early-relief cap {early_cap}"
    );
    assert_eq!(whole["onward"]["totals"], early["onward"]["totals"]);
    assert_eq!(
        whole["onward"]["destination_arrivals"], early["onward"]["destination_arrivals"],
        "crew choice must not alter the already admitted physical schedule"
    );
    no_future_duties(&whole, FINISH);
    eprintln!(
        "a staffed but over-duty step2 loses to step4; a lawful step2 wins in route order; a lawful whole-job control makes no unnecessary relief and retains the same physical arrival"
    );
}

#[test]
fn automatic_relief_never_searches_the_actual_roster_or_invents_an_unavailable_pair() {
    let mut scenario = automatic_fixture();
    let full = run(&input("automatic-truth-control", &scenario), FINISH, &[]);
    let at = tick(&reliefs(&full)[0]["committed_by"]["t"]);
    let delivered = scenario["physical"]["crew"]["roster"].clone();
    add_pair(&mut scenario, 5, 601, 602);
    let mut actual = scenario["physical"]["crew"]["roster"].clone();
    scenario["physical"]["crew"]["roster"] = delivered;
    actual["employees"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["employee"] == 501)
        .unwrap()["mark_off"] = json!([{"start":at,"end":at+1}]);
    scenario["physical"]["crew"]["actual_roster"] = actual;
    let source = input("automatic-truth-only-spares", &scenario);
    let checkpoint = path("automatic-truth.snapshot");
    let prefix = run(
        &source,
        at - 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    );
    assert_eq!(coverage(&prefix, 3001)["engineer"], "501");
    assert!(reliefs(&prefix).is_empty());
    assert!(duty(&prefix, 3002, 601).is_none());
    let before = fs::read(&checkpoint).unwrap();
    let error = refused(
        command(&source, at, &["--resume", checkpoint.to_str().unwrap()]),
        "selected incoming employee unavailable in actual facts",
    );
    assert!(error.to_ascii_lowercase().contains("crew"), "{error}");
    assert_eq!(fs::read(&checkpoint).unwrap(), before);

    let mut uncovered = automatic_fixture();
    uncovered["physical"]["crew"]["roster"]["employees"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["employee"] != 502);
    let error = refused(
        command(&input("no-complete-relief", &uncovered), FINISH, &[]),
        "no complete relief pair",
    );
    assert!(error.to_ascii_lowercase().contains("crew"), "{error}");
    eprintln!(
        "truth-only earlier crews cannot influence the selected point, actual loss refuses the pinned pair, and an incomplete delivered crew cannot produce a completed journey"
    );
}

#[test]
fn automatic_relief_rejects_ambiguous_candidates_and_binds_unselected_inputs() {
    for name in [
        "duplicate-stop",
        "overlapping-explicit",
        "guard-only",
        "wait-policy",
    ] {
        let mut scenario = automatic_fixture();
        let chosen = scenario["physical"]["crew"]["relief_candidates"][0].clone();
        match name {
            "duplicate-stop" => scenario["physical"]["crew"]["relief_candidates"]
                .as_array_mut()
                .unwrap()
                .push(chosen),
            "overlapping-explicit" => scenario["physical"]["crew"]["reliefs"] = json!([chosen]),
            "guard-only" => scenario["physical"]["crew"]["execute_duties"] = json!(false),
            "wait-policy" => {
                scenario["physical"]["crew"]["wait_for_crew"] =
                    json!({"retry_ms":1000,"max_wait_ms":1000});
            }
            _ => unreachable!(),
        }
        refused(command(&input(name, &scenario), FINISH, &[]), name);
    }
    let mut scenario = automatic_fixture();
    let source = input("automatic-binding", &scenario);
    let checkpoint = path("automatic-binding.snapshot");
    run(
        &source,
        40_000_000,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    );
    scenario["physical"]["crew"]["relief_candidates"][1]["incoming_assignment"] = json!(3012);
    let changed = input("changed-unselected-candidate", &scenario);
    let error = refused(
        command(
            &changed,
            FINISH,
            &["--resume", checkpoint.to_str().unwrap()],
        ),
        "unselected candidate is part of the authored input",
    );
    assert!(error.to_ascii_lowercase().contains("checkpoint"), "{error}");
    eprintln!(
        "ambiguous stop ownership and incompatible modes are rejected; even an unused candidate remains bound by the scenario checkpoint"
    );
}
