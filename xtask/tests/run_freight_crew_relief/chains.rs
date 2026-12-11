//! A complete delivered-roster plan can require more than one relief. This
//! synthetic 6,000,000 ms duty cap admits the three short duties,
//! including the middle pair's road transport, but neither single split.
use super::*;

const MIDDLE: u64 = 3002;

fn chain_fixture() -> Value {
    serde_json::from_slice(include_bytes!(
        "../../../fixtures/shortline/automatic-relief-chain-journey.json"
    ))
    .unwrap()
}

fn chain_transports(report: &Value) -> &[Value] {
    crews(report)["transports"]
        .as_array()
        .expect("committed middle-crew transport list")
}

fn no_future_chain_facts(report: &Value, until: i64) {
    no_future_duties(report, until);
    for transport in chain_transports(report) {
        assert!(tick(&transport["departed_by"]["t"]) <= until);
        if !transport["arrived_by"].is_null() {
            assert!(tick(&transport["arrived_by"]["t"]) <= until);
            assert!(tick(&transport["departed_by"]["t"]) < tick(&transport["arrived_by"]["t"]));
        }
    }
}

#[test]
fn automatic_chain_completes_a_journey_no_single_relief_can_cover() {
    let scenario = chain_fixture();
    for stop in [None, Some(2), Some(4)] {
        let mut shorter = scenario.clone();
        shorter["physical"]["crew"]["relief_candidates"]
            .as_array_mut()
            .unwrap()
            .retain(|row| stop.is_some_and(|step| row["after_step"] == step));
        let error = refused(
            command(&input("incomplete-chain", &shorter), FINISH, &[]),
            "the whole duty and each single relief exceed the synthetic cap",
        );
        assert!(error.to_ascii_lowercase().contains("crew"), "{error}");
    }

    let full = run(&input("complete-automatic-chain", &scenario), FINISH, &[]);
    assert_eq!(full["status"], "completed");
    assert_eq!(full["connections_made"], 1);
    assert_eq!(full["missed"], 0);
    assert_eq!(reliefs(&full).len(), 2);
    for (index, step, outgoing, incoming, engineer, conductor) in [
        (0, 2, OUTGOING, MIDDLE, 601, 602),
        (1, 4, MIDDLE, INCOMING, 501, 502),
    ] {
        let handover = &reliefs(&full)[index];
        assert_eq!(handover["train"], entity(2, 3));
        assert_eq!(handover["after_step"], step);
        assert_eq!(handover["outgoing"], json!([outgoing, 1]));
        assert_eq!(handover["incoming"], json!([incoming, 1]));
        assert_eq!(handover["incoming_engineer"], entity(8, engineer));
        assert_eq!(handover["incoming_conductor"], entity(8, conductor));
    }
    assert_eq!(coverage(&full, OUTGOING)["first_step"], 0);
    assert_eq!(coverage(&full, OUTGOING)["last_step"], 2);
    assert_eq!(coverage(&full, MIDDLE)["first_step"], 3);
    assert_eq!(coverage(&full, MIDDLE)["last_step"], 4);
    assert_eq!(coverage(&full, INCOMING)["first_step"], 5);
    assert_eq!(coverage(&full, INCOMING)["last_step"], 6);
    assert_eq!(crews(&full)["actual_duties"].as_array().unwrap().len(), 10);
    let cap = tick(&scenario["physical"]["crew"]["roster"]["regimes"][0]["max_tour_duty_ms"]);
    for journal in crews(&full)["actual_duties"].as_array().unwrap() {
        let elapsed = tick(&journal["released_by"]["t"]) - tick(&journal["reported_by"]["t"]);
        assert!(elapsed > 0 && elapsed <= cap, "duty exceeds cap: {journal}");
    }
    for employee in [601, 602] {
        let journal = duty(&full, MIDDLE, employee).unwrap();
        assert_eq!(journal["report_terminal"], 6);
        assert_eq!(journal["release_terminal"], 4);
        assert_eq!(
            journal["closed"][0]["record"]["activity"],
            "deadhead_to_assignment"
        );
        assert_eq!(journal["released_by"], reliefs(&full)[1]["committed_by"]);
    }
    assert_eq!(chain_transports(&full).len(), 1);
    let travel = &chain_transports(&full)[0];
    assert_eq!(travel["assignment"], json!([MIDDLE, 1]));
    assert_eq!(travel["origin"], 6);
    assert_eq!(travel["destination"], 5);
    assert_eq!(
        tick(&travel["arrived_by"]["t"]) - tick(&travel["departed_by"]["t"]),
        300_000
    );
    assert_eq!(
        tick(&reliefs(&full)[0]["committed_by"]["t"])
            - tick(&travel["arrived_by"]["t"]),
        900_000
    );
    assert_eq!(car_location(&full), &json!({"train": "3"}));
    assert_eq!(unit(&full)["last_train"], "3");
    assert!(unit(&full)["train"].is_null());
    no_future_chain_facts(&full, FINISH);

    let mut explicit = scenario;
    explicit["physical"]["crew"]["reliefs"] =
        explicit["physical"]["crew"]["relief_candidates"].clone();
    explicit["physical"]["crew"]["relief_candidates"] = json!([]);
    let control = run(&input("explicit-chain-control", &explicit), FINISH, &[]);
    assert_eq!(reliefs(&full), reliefs(&control));
    assert_eq!(chain_transports(&full), chain_transports(&control));
    assert_eq!(crews(&full)["coverage"], crews(&control)["coverage"]);
    assert_eq!(full["onward"]["totals"], control["onward"]["totals"]);
    assert_eq!(
        full["onward"]["destination_arrivals"],
        control["onward"]["destination_arrivals"]
    );
    assert_eq!(unit(&full), unit(&control));
    no_future_chain_facts(&control, FINISH);
    eprintln!(
        "whole and single-relief duties fail; the complete step 2/step 4 chain lawfully transports 601/602, hands over to 501/502, and matches explicit freight and power execution"
    );
}

#[test]
fn automatic_chain_restores_both_handovers_and_ignores_candidate_declaration_order() {
    let scenario = chain_fixture();
    let source = input("chain-checkpoint", &scenario);
    let full = run(&source, FINISH, &[]);
    let handovers: Vec<_> = reliefs(&full)
        .iter()
        .map(|row| tick(&row["committed_by"]["t"]))
        .collect();
    assert_eq!(handovers.len(), 2);
    assert!(handovers[0] < handovers[1]);
    let travel = &chain_transports(&full)[0];
    let mut cuts = vec![
        tick(&travel["departed_by"]["t"]),
        tick(&travel["arrived_by"]["t"]),
    ];
    for &at in &handovers {
        cuts.extend([at - 1, at, at + 1]);
    }
    cuts.sort_unstable();
    cuts.dedup();
    let mut previous: Option<PathBuf> = None;
    for until in cuts {
        let checkpoint = path("chain.snapshot");
        let mut args = vec!["--checkpoint", checkpoint.to_str().unwrap()];
        if let Some(previous) = &previous {
            args.extend(["--resume", previous.to_str().unwrap()]);
        }
        let prefix = run(&source, until, &args);
        assert_eq!(
            reliefs(&prefix).len(),
            handovers.iter().filter(|&&at| at <= until).count()
        );
        assert_eq!(car_location(&prefix), &json!({"train": "3"}));
        assert_eq!(unit(&prefix)["train"], "3");
        no_future_chain_facts(&prefix, until);
        previous = Some(checkpoint);
    }
    let resumed = run(
        &source,
        FINISH,
        &["--resume", previous.unwrap().to_str().unwrap()],
    );
    assert_eq!(resumed, full, "selected chain changed across restore");

    let mut reordered = scenario;
    reordered["physical"]["crew"]["relief_candidates"]
        .as_array_mut()
        .unwrap()
        .reverse();
    let reversed = run(&input("reordered-chain", &reordered), FINISH, &[]);
    assert_eq!(reliefs(&reversed), reliefs(&full));
    assert_eq!(chain_transports(&reversed), chain_transports(&full));
    assert_eq!(crews(&reversed)["coverage"], crews(&full)["coverage"]);
    assert_eq!(reversed["onward"]["totals"], full["onward"]["totals"]);
    assert_eq!(
        reversed["onward"]["destination_arrivals"],
        full["onward"]["destination_arrivals"]
    );
    eprintln!(
        "both automatic handovers and the middle transport restore the identical committed journey; declaration order does not alter the selected chain"
    );
}

#[test]
fn an_unstaffed_later_stop_cannot_publish_a_partial_chain() {
    let mut scenario = chain_fixture();
    scenario["physical"]["crew"]["roster"]["employees"]
        .as_array_mut()
        .unwrap()
        .retain(|employee| employee["employee"] != 502);
    let checkpoint = path("unstaffed-late-chain.snapshot");
    assert!(!checkpoint.exists());
    let error = refused(
        command(
            &input("unstaffed-late-chain", &scenario),
            FINISH,
            &["--checkpoint", checkpoint.to_str().unwrap()],
        ),
        "a staffed early stop cannot compensate for the missing later conductor",
    );
    assert!(error.to_ascii_lowercase().contains("crew"), "{error}");
    assert!(
        !checkpoint.exists(),
        "an incomplete crew chain published a partial checkpoint"
    );
    eprintln!(
        "a complete first relief and an incomplete final pair refuse the entire journey without a result or partial checkpoint"
    );
}

#[test]
fn actual_spares_cannot_replace_the_selected_second_relief_pair() {
    let mut scenario = chain_fixture();
    let full = run(&input("chain-truth-control", &scenario), FINISH, &[]);
    let at = tick(&reliefs(&full)[1]["committed_by"]["t"]);
    let mut actual = scenario["physical"]["crew"]["roster"].clone();
    let employees = actual["employees"].as_array_mut().unwrap();
    for (old, new) in [(501, 701), (502, 702)] {
        let mut employee = employees
            .iter()
            .find(|row| row["employee"] == old)
            .unwrap()
            .clone();
        employee["employee"] = json!(new);
        employee["board_rank"] = json!(new);
        employees.push(employee);
    }
    employees
        .iter_mut()
        .find(|row| row["employee"] == 501)
        .unwrap()["mark_off"] = json!([{"start":at,"end":at+1}]);
    scenario["physical"]["crew"]["actual_roster"] = actual;
    let source = input("chain-truth-only-late-spares", &scenario);
    let checkpoint = path("chain-truth.snapshot");
    let prefix = run(
        &source,
        at - 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    );
    assert_eq!(reliefs(&prefix).len(), 1);
    assert_eq!(reliefs(&prefix)[0]["after_step"], 2);
    assert_eq!(coverage(&prefix, INCOMING)["engineer"], "501");
    assert_eq!(coverage(&prefix, INCOMING)["conductor"], "502");
    assert!(duty(&prefix, INCOMING, 701).is_none());
    assert!(duty(&prefix, INCOMING, 702).is_none());
    for employee in [601, 602] {
        assert!(duty(&prefix, MIDDLE, employee).unwrap()["released_by"].is_null());
    }
    assert_eq!(car_location(&prefix), &json!({"train": "3"}));
    assert_eq!(unit(&prefix)["train"], "3");
    no_future_chain_facts(&prefix, at - 1);
    let before = fs::read(&checkpoint).unwrap();
    let error = refused(
        command(&source, at, &["--resume", checkpoint.to_str().unwrap()]),
        "actual loss of the pinned final engineer refuses the second handover",
    );
    assert!(error.to_ascii_lowercase().contains("crew"), "{error}");
    assert_eq!(fs::read(&checkpoint).unwrap(), before);
    eprintln!(
        "the first handover commits, actual-only late spares cannot influence the delivered choice, and failure of the selected second pair preserves the checkpoint before outgoing release"
    );
}
