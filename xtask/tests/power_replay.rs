//! Exercise FIFO locomotive assignment through real physical entry/release,
//! equipment identity, and canonical checkpoint/restore.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const FREIGHT: &str = include_str!("../../fixtures/shortline/retimed-freight.json");
const POWER: &str = include_str!("../../fixtures/shortline/power-pool.json");
const EQUIPMENT: &str = include_str!("../../fixtures/shortline/replay-equipment.json");
const CYCLE: &str = include_str!("../../fixtures/shortline/one-engine-cycle.json");
const ONE_ENGINE: &str = include_str!("../../fixtures/shortline/one-engine-pool.json");
const CREWS: &str = include_str!("../../fixtures/shortline/replay-crews.json");

fn dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("power-replay-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}
fn inputs(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root = dir(name);
    let freight = root.join("freight.json");
    let power = root.join("power.json");
    fs::write(&freight, FREIGHT).unwrap();
    fs::write(&power, POWER).unwrap();
    (root, freight, power)
}
fn run(freight: &Path, power: &Path, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([
            "run-physical",
            "--card",
            "shortline-mini/v1",
            "--seed",
            "42",
            "--freight",
        ])
        .arg(freight)
        .arg("--power")
        .arg(power)
        .args(extra)
        .output()
        .unwrap()
}
fn success(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}
fn unit<'a>(report: &'a Value, id: &str) -> &'a Value {
    report["power"]["fleet"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["locomotive"] == id)
        .unwrap()
}

#[test]
fn fifo_power_is_reserved_at_departure_released_after_rear_clear_and_resumed() {
    let (root, freight, power) = inputs("custody");
    let full = success(run(&freight, &power, &[]));
    assert_eq!(full["status"], "completed");
    let assignments = full["power"]["assignments"].as_array().unwrap();
    assert_eq!(
        assignments[0]["units"],
        json!([{"locomotive":"101","powered":true}]),
        "the older held unit must be skipped and the longest-available serviceable unit chosen"
    );
    assert_eq!(
        assignments[1]["units"],
        json!([{"locomotive":"201","powered":true}])
    );
    assert_eq!(
        unit(&full, "101")["at_anchor"],
        full["power"]["east_terminal_anchor"]
    );
    assert_eq!(
        unit(&full, "201")["at_anchor"],
        full["power"]["west_terminal_anchor"]
    );
    for assignment in assignments {
        let id = assignment["units"][0]["locomotive"].as_str().unwrap();
        assert_eq!(unit(&full, id)["train"], Value::Null);
        assert_eq!(unit(&full, id)["last_train"], assignment["train"]);
        assert_eq!(
            unit(&full, id)["available_ms"],
            assignment["available_after_turnaround_ms"]
        );
        assert_eq!(
            unit(&full, id)["available_ms"].as_i64().unwrap(),
            assignment["rear_clear_ms"].as_i64().unwrap() + 600_000
        );
    }
    assert_eq!(unit(&full, "90")["last_train"], Value::Null);
    assert_eq!(unit(&full, "102")["available_ms"], -3_600_000);

    let saved = root.join("first-entry.snapshot");
    let paused = success(run(
        &freight,
        &power,
        &["--max-events", "2", "--checkpoint", saved.to_str().unwrap()],
    ));
    assert_eq!(paused["events"], 2);
    assert_eq!(
        paused["power"]["fleet"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|u| !u["train"].is_null())
            .count(),
        1,
        "one committed entry must reserve exactly its own locomotive"
    );
    assert!(paused["usage"].as_array().unwrap().is_empty());
    assert_eq!(
        success(run(
            &freight,
            &power,
            &["--resume", saved.to_str().unwrap()]
        )),
        full
    );

    let mut changed: Value = serde_json::from_str(POWER).unwrap();
    changed["units"][1]["available_ms"] = json!(-7_200_001);
    fs::write(&power, serde_json::to_vec(&changed).unwrap()).unwrap();
    assert!(
        !run(&freight, &power, &["--resume", saved.to_str().unwrap()])
            .status
            .success(),
        "a changed fleet basis must not resume an earlier checkpoint"
    );
}

#[test]
fn equipment_compatibility_uses_the_same_individual_locomotives() {
    let (root, freight, power) = inputs("equipment");
    let envelope = root.join("equipment.json");
    fs::write(&envelope, EQUIPMENT).unwrap();
    let full = success(run(
        &freight,
        &power,
        &[
            "--equipment",
            envelope.to_str().unwrap(),
            "--operation",
            "haulage",
        ],
    ));
    for (physical, equipment) in full["power"]["assignments"]
        .as_array()
        .unwrap()
        .iter()
        .zip(full["equipment"]["trains"].as_array().unwrap())
    {
        assert_eq!(physical["train"], equipment["train"]);
        let ids: Vec<_> = physical["units"]
            .as_array()
            .unwrap()
            .iter()
            .map(|u| u["locomotive"].clone())
            .collect();
        assert_eq!(
            equipment["locomotive_ids"],
            json!(ids),
            "route approval cannot use invented locomotive identities"
        );
    }
    let cut = root.join("equipment-power.snapshot");
    success(run(
        &freight,
        &power,
        &[
            "--equipment",
            envelope.to_str().unwrap(),
            "--operation",
            "haulage",
            "--max-events",
            "3",
            "--checkpoint",
            cut.to_str().unwrap(),
        ],
    ));
    assert_eq!(
        success(run(
            &freight,
            &power,
            &[
                "--equipment",
                envelope.to_str().unwrap(),
                "--operation",
                "haulage",
                "--resume",
                cut.to_str().unwrap()
            ]
        )),
        full
    );
}

#[test]
fn incomplete_foreign_or_double_booked_power_never_starts_a_replay() {
    let (root, freight, power) = inputs("refusals");
    let original: Value = serde_json::from_str(POWER).unwrap();
    for case in 0..4 {
        let mut input = original.clone();
        match case {
            0 => {
                for unit in input["units"].as_array_mut().unwrap() {
                    if unit["terminal"] == "west" {
                        unit["serviceable"] = json!(false);
                    }
                }
            }
            1 => {
                for unit in input["units"].as_array_mut().unwrap() {
                    unit["carrier"] = json!(2);
                }
            }
            2 => {
                input["assignments"] = json!({
                    "eastbound":[{"locomotive":101,"powered":true}],
                    "westbound":[{"locomotive":101,"powered":true}]
                })
            }
            _ => input["unit_length_mm"] = json!(23000),
        }
        fs::write(&power, serde_json::to_vec(&input).unwrap()).unwrap();
        let snapshot = root.join(format!("refused-{case}.snapshot"));
        let output = run(
            &freight,
            &power,
            &[
                "--max-events",
                "0",
                "--checkpoint",
                snapshot.to_str().unwrap(),
            ],
        );
        assert!(
            !output.status.success(),
            "invalid power case {case} was accepted"
        );
        assert!(String::from_utf8_lossy(&output.stderr).contains("power"));
        assert!(
            !snapshot.exists(),
            "invalid power must not create executable state"
        );
    }
}

#[test]
fn fleet_order_is_not_dispatch_priority_and_input_cannot_be_overwritten() {
    let (_, freight, power) = inputs("order");
    let original = success(run(&freight, &power, &[]));
    let mut input: Value = serde_json::from_str(POWER).unwrap();
    input["units"].as_array_mut().unwrap().reverse();
    let bytes = serde_json::to_vec(&input).unwrap();
    fs::write(&power, &bytes).unwrap();
    let reordered = success(run(&freight, &power, &[]));
    for field in ["assignments", "fleet", "plan_digest"] {
        assert_eq!(original["power"][field], reordered["power"][field]);
    }
    assert_eq!(original["input_digest"], reordered["input_digest"]);
    assert_eq!(original["trace"], reordered["trace"]);
    assert_eq!(
        original["checkpoint_digest"],
        reordered["checkpoint_digest"]
    );
    let fail = run(&freight, &power, &["--report", power.to_str().unwrap()]);
    assert_eq!(fail.status.code(), Some(2));
    assert_eq!(fs::read(&power).unwrap(), bytes);
}

#[test]
fn one_engine_returns_on_a_later_train_after_its_actual_release() {
    let (root, freight, power) = inputs("cycle");
    fs::write(&freight, CYCLE).unwrap();
    fs::write(&power, ONE_ENGINE).unwrap();
    let full = success(run(&freight, &power, &[]));
    let assignments = full["power"]["assignments"].as_array().unwrap();
    assert_eq!(full["schedule_kind"], "terminal_sequence");
    assert_eq!(full["siding"], Value::Null);
    assert_eq!(full["siding_train"], Value::Null);
    assert_eq!(assignments[0]["units"][0]["locomotive"], "101");
    assert_eq!(assignments[1]["units"][0]["locomotive"], "101");
    assert!(
        assignments[0]["available_after_turnaround_ms"]
            .as_i64()
            .unwrap()
            <= assignments[1]["departure_ms"].as_i64().unwrap()
    );
    assert_eq!(
        unit(&full, "101")["at_anchor"],
        full["power"]["west_terminal_anchor"]
    );
    assert_eq!(unit(&full, "101")["last_train"], assignments[1]["train"]);
    assert_eq!(full["status"], "completed");

    // Pause after exactly the first train's movement events. Its released
    // engine and turnaround clock must survive restart before train two.
    let east = assignments[0]["train"].clone();
    let first_steps = full["usage"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["train"] == east)
        .count();
    let budget = (first_steps * 3).to_string();
    let snapshot = root.join("between-trains.snapshot");
    let paused = success(run(
        &freight,
        &power,
        &[
            "--max-events",
            &budget,
            "--checkpoint",
            snapshot.to_str().unwrap(),
        ],
    ));
    assert_eq!(unit(&paused, "101")["train"], Value::Null);
    assert_eq!(
        unit(&paused, "101")["at_anchor"],
        full["power"]["east_terminal_anchor"]
    );
    assert_eq!(unit(&paused, "101")["last_train"], east);
    assert_eq!(
        success(run(
            &freight,
            &power,
            &["--resume", snapshot.to_str().unwrap()]
        )),
        full
    );
}

#[test]
fn crew_equipment_and_individual_power_guards_compose_and_resume_together() {
    let (root, freight, power) = inputs("all-guards");
    let equipment = root.join("equipment.json");
    let crew = root.join("crew.json");
    fs::write(&equipment, EQUIPMENT).unwrap();
    fs::write(&crew, CREWS).unwrap();
    let ep = equipment.to_str().unwrap();
    let cp = crew.to_str().unwrap();
    let full = success(run(
        &freight,
        &power,
        &["--equipment", ep, "--crew", cp, "--operation", "haulage"],
    ));
    assert_eq!(full["status"], "completed");
    assert_eq!(full["crew"]["coverage"].as_array().unwrap().len(), 2);
    assert_eq!(
        full["equipment"]["trains"][0]["locomotive_ids"],
        json!(["101"])
    );
    assert_eq!(
        full["power"]["assignments"][0]["units"][0]["locomotive"],
        "101"
    );
    let snapshot = root.join("all-guards.snapshot");
    success(run(
        &freight,
        &power,
        &[
            "--equipment",
            ep,
            "--crew",
            cp,
            "--operation",
            "haulage",
            "--max-events",
            "2",
            "--checkpoint",
            snapshot.to_str().unwrap(),
        ],
    ));
    assert_eq!(
        success(run(
            &freight,
            &power,
            &[
                "--equipment",
                ep,
                "--crew",
                cp,
                "--operation",
                "haulage",
                "--resume",
                snapshot.to_str().unwrap()
            ]
        )),
        full
    );

    // Power and equipment approval must never bypass a truth-side crew hold.
    let mut input: Value = serde_json::from_str(CREWS).unwrap();
    let mut truth = input["roster"].clone();
    truth["employees"][0]["mark_off"] = json!([{"start":-86_400_000,"end":86_400_000}]);
    input["actual_roster"] = truth;
    fs::write(&crew, serde_json::to_vec(&input).unwrap()).unwrap();
    let refused = root.join("crew-refused.snapshot");
    let output = run(
        &freight,
        &power,
        &[
            "--equipment",
            ep,
            "--crew",
            cp,
            "--checkpoint",
            refused.to_str().unwrap(),
        ],
    );
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .to_ascii_lowercase()
            .contains("crew")
    );
    assert!(!refused.exists());
}
