use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/yard-track-allocation.json");

fn run(scenario: &Value, case: &str) -> Output {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "yard-allocation-{case}-{}.json",
        std::process::id()
    ));
    fs::write(&path, serde_json::to_vec(scenario).unwrap()).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["assign-yard-tracks", "--scenario"])
        .arg(path)
        .output()
        .unwrap();
    eprintln!(
        "[assign-yard-tracks {case}] exit={:?}, stderr={}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn report(output: Output, expected_code: i32) -> Value {
    assert_eq!(
        output.status.code(),
        Some(expected_code),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn four_blocks_share_two_tracks_and_global_choice_avoids_the_greedy_trap() {
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    let first = report(run(&scenario, "optimum"), 0);
    assert_eq!(first["status"], "optimal");
    assert_eq!(first["reality"], "no-claim");
    assert_eq!(first["allocation"]["total_cost"], "9");
    assert_eq!(first["cost_unit"], "yard preference points");
    assert_eq!(first["search"]["complete"], true);
    let assignments = first["allocation"]["assignments"].as_array().unwrap();
    assert_eq!(
        assignments
            .iter()
            .map(|a| a["track"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [2, 1, 1, 2]
    );
    assert_eq!(assignments[0]["track_name"], "South bowl");
    assert_eq!(assignments[0]["block_name"], "Mill outbound");
    assert_eq!(assignments[0]["from_ms"], 14_400_000);
    assert_eq!(assignments[2]["from_ms"], 43_200_000);
    assert_eq!(first["allocation"]["peak_length"][0]["used_mm"], 90_000);
    assert_eq!(first["allocation"]["peak_length"][1]["used_mm"], 60_000);
    scenario["jobs"].as_array_mut().unwrap().reverse();
    for job in scenario["jobs"].as_array_mut().unwrap() {
        job["options"].as_array_mut().unwrap().reverse();
    }
    scenario["tracks"].as_array_mut().unwrap().reverse();
    scenario["blocks"].as_array_mut().unwrap().reverse();
    let permuted = report(run(&scenario, "permuted"), 0);
    assert_eq!(permuted["allocation"], first["allocation"]);
    assert_eq!(permuted["search"], first["search"]);
    assert_ne!(permuted["input_digest"], first["input_digest"]);
}

#[test]
fn impossible_assignments_and_missing_track_evidence_are_distinct() {
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    scenario["jobs"][0]["options"]
        .as_array_mut()
        .unwrap()
        .truncate(1);
    let impossible = report(run(&scenario, "infeasible"), 3);
    assert_eq!(impossible["status"], "infeasible");
    assert_eq!(impossible["search"]["complete"], true);
    assert!(impossible["allocation"].is_null());
    assert!(
        impossible["last_rejection"]["finding"]
            .as_str()
            .unwrap()
            .contains("IncompatibleCuts")
    );

    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    scenario["jobs"][0]["options"][1]["track"] = json!(99);
    let invalid = run(&scenario, "missing-track");
    assert_eq!(invalid.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("UnknownTrack"));
    assert!(invalid.stdout.is_empty());
}

#[test]
fn budget_exhaustion_preserves_only_complete_feasible_incumbents() {
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    scenario["max_search_nodes"] = json!(1);
    let unknown = report(run(&scenario, "budget-empty"), 4);
    assert_eq!(unknown["status"], "budget_exhausted");
    assert_eq!(unknown["search"]["complete"], false);
    assert_eq!(unknown["search"]["checked_nodes"], 1);
    assert!(unknown["allocation"].is_null());

    // A second evening allocation has equal cost. The first complete plan
    // fits, but the supplied budget does not finish checking the alternatives.
    scenario["jobs"][2]["options"][1]["cost"] = json!(2);
    scenario["max_search_nodes"] = json!(7);
    let incumbent = report(run(&scenario, "budget-incumbent"), 4);
    assert_eq!(incumbent["status"], "budget_exhausted");
    assert_eq!(incumbent["search"]["complete"], false);
    assert_eq!(incumbent["search"]["checked_nodes"], 7);
    assert_eq!(incumbent["allocation"]["total_cost"], "9");
    assert_eq!(
        incumbent["allocation"]["assignments"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
}

#[test]
fn standing_commitments_keep_their_track_and_release_before_same_tick_placement() {
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    let mut fixed = scenario["jobs"][1].clone();
    fixed["id"] = json!(90);
    fixed["name"] = json!("Existing river cut");
    fixed["options"][0]["cost"] = json!(100);
    let first = scenario["jobs"][0].clone();
    scenario["jobs"] = json!([first]);
    scenario["fixed"] = json!([fixed]);
    let occupied = report(run(&scenario, "fixed"), 0);
    assert_eq!(occupied["fixed_assignments"][0]["track"], 1);
    assert_eq!(occupied["allocation"]["assignments"][0]["track"], 2);
    assert_eq!(occupied["allocation"]["total_cost"], "7");

    scenario["fixed"][0]["from_ms"] = json!(0);
    scenario["fixed"][0]["to_ms"] = json!(14_400_000);
    let released = report(run(&scenario, "fixed-released"), 0);
    assert_eq!(released["fixed_assignments"][0]["to_ms"], 14_400_000);
    assert_eq!(released["allocation"]["assignments"][0]["track"], 1);
    assert_eq!(released["allocation"]["total_cost"], "0");
}

#[test]
fn rehandling_consumes_lead_and_crew_time_and_cannot_miss_its_cutoff() {
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    scenario["switch_rates"] = json!([
        {"lead":1, "per_move_ms":5},
        {"lead":2, "per_move_ms":5}
    ]);
    scenario["jobs"] = json!([
        {
            "id":1, "name":"Rehandle mill cut", "block":1,
            "from_ms":0, "to_ms":20, "cutoff_ms":10,
            "purpose":{"kind":"rehandle", "moves":2},
            "options":[
                {"id":1, "track":1, "lead":1, "enter":"b", "access":"a",
                 "cost":0, "work":{"start_ms":0, "crew":1}}
            ]
        },
        {
            "id":2, "name":"Second sorting pass", "block":2,
            "from_ms":0, "to_ms":20, "cutoff_ms":6,
            "purpose":{"kind":"stage", "pass":2},
            "options":[
                {"id":1, "track":2, "lead":1, "enter":"b", "access":"a",
                 "cost":0, "work":{"start_ms":0, "crew":1}},
                {"id":2, "track":2, "lead":2, "enter":"b", "access":"a",
                 "cost":3, "work":{"start_ms":0, "crew":2}}
            ]
        }
    ]);
    let allocation = report(run(&scenario, "work"), 0);
    assert_eq!(allocation["allocation"]["total_cost"], "3");
    assert_eq!(allocation["allocation"]["assignments"][1]["option_id"], 2);
    assert_eq!(
        allocation["allocation"]["switching_work"],
        json!([
            {"block":1, "lead":1, "crew":1, "moves":2, "start_ms":0, "finish_ms":10},
            {"block":2, "lead":2, "crew":2, "moves":1, "start_ms":0, "finish_ms":5}
        ])
    );
    scenario["jobs"][1]["cutoff_ms"] = json!(4);
    let late = report(run(&scenario, "work-late"), 3);
    assert_eq!(late["status"], "infeasible");
    assert!(late["allocation"].is_null());
    assert!(
        late["last_rejection"]["finding"]
            .as_str()
            .unwrap()
            .contains("WorkOutsideWindow")
    );
}
