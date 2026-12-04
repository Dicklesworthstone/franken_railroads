//! Finite locomotive custody across incoming and recovered physical services.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/powered-journey.json");
const FINISH: i64 = 50_000_000;

fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("freight-power-{name}-{}.json", std::process::id()))
}
fn write(name: &str, input: &Value) -> PathBuf {
    let result = path(name);
    fs::write(&result, serde_json::to_vec(input).unwrap()).unwrap();
    result
}
fn fixture() -> Value {
    serde_json::from_slice(FIXTURE).unwrap()
}
fn run(input: &Path, until: i64, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(input)
        .args(["--until-ms", &until.to_string()])
        .args(extra)
        .output()
        .unwrap()
}
fn parsed(output: Output) -> Value {
    assert!(
        output.status.success(),
        "physical fleet execution failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}
fn unit<'a>(report: &'a Value, id: &str) -> &'a Value {
    let power = if report["onward"]["power"].is_null() {
        &report["physical"]["power"]
    } else {
        &report["onward"]["power"]
    };
    power["fleet"]
        .as_array()
        .expect("the observer must expose committed locomotive custody")
        .iter()
        .find(|row| row["locomotive"] == id)
        .unwrap()
}
fn first_arrival(report: &Value) -> i64 {
    report["physical"]["car_arrivals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["train"] == "1" && row["car"] == "1")
        .unwrap()["committed_by"]["t"]
        .as_i64()
        .unwrap()
}
fn explicit(input: &mut Value) {
    input["physical"]["power"]["assignments"] = json!([
        {"train":1,"units":[{"locomotive":101,"powered":true}]},
        {"train":2,"units":[{"locomotive":102,"powered":true}]},
        {"train":3,"units":[{"locomotive":101,"powered":true}]},
        {"train":4,"units":[{"locomotive":103,"powered":true}]}
    ]);
}
fn rejected(output: Output, reason: &str) {
    assert!(
        !output.status.success(),
        "{reason}: invalid fleet was accepted"
    );
    assert!(
        output.stdout.is_empty(),
        "{reason}: published an execution report"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("power"),
        "{reason}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn incoming_locomotive_is_reused_after_actual_release_and_turnaround() {
    let input = write("reuse", &fixture());
    let full = parsed(run(&input, FINISH, &[]));
    assert_eq!(full["status"], "completed");
    assert_eq!(full["connections_made"], 2);
    assert_eq!(unit(&full, "101")["last_train"], "3");
    assert_eq!(unit(&full, "102")["last_train"], "2");
    assert_eq!(unit(&full, "103")["last_train"], "4");

    let arrival = first_arrival(&full);
    let before = parsed(run(&input, arrival - 1, &[]));
    let held = unit(&before, "101");
    assert_eq!(held["train"], "1");
    assert_eq!(held["last_train"], Value::Null);
    assert_eq!(held["status"], "on_train");

    let released = parsed(run(&input, arrival, &[]));
    let idle = unit(&released, "101");
    assert_eq!(idle["train"], Value::Null);
    assert_eq!(idle["last_train"], "1");
    assert_eq!(idle["status"], "unavailable");
    assert_eq!(idle["available_ms"], arrival + 600_000);
    assert_ne!(idle["at_anchor"], held["at_anchor"]);

    let ready = parsed(run(&input, arrival + 600_000, &[]));
    assert_eq!(unit(&ready, "101")["status"], "available");
    assert_eq!(unit(&ready, "101")["last_train"], "1");
    assert_eq!(unit(&ready, "101")["train"], Value::Null);
    let departed = parsed(run(&input, 30_600_000, &[]));
    assert_eq!(unit(&departed, "101")["train"], "3");
    assert_eq!(unit(&departed, "101")["last_train"], "1");
}

#[test]
fn fleet_turnaround_checkpoint_resumes_and_rejects_changed_inputs() {
    let mut scenario = fixture();
    let input = write("resume", &scenario);
    let full = parsed(run(&input, FINISH, &[]));
    let checkpoint = path("turnaround.snapshot");
    let paused = parsed(run(
        &input,
        first_arrival(&full) + 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    ));
    assert_eq!(unit(&paused, "101")["status"], "unavailable");
    assert_eq!(
        parsed(run(
            &input,
            FINISH,
            &["--resume", checkpoint.to_str().unwrap()]
        )),
        full
    );
    scenario["physical"]["power"]["duties"][0]["turnaround_ms"] = json!(600_001);
    fs::write(&input, serde_json::to_vec(&scenario).unwrap()).unwrap();
    let refused = run(&input, FINISH, &["--resume", checkpoint.to_str().unwrap()]);
    assert!(
        !refused.status.success(),
        "changed fleet duty resumed an old checkpoint"
    );
    assert!(refused.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains("checkpoint"),
        "{}",
        String::from_utf8_lossy(&refused.stderr)
    );
}

#[test]
fn overlapping_use_wrong_terminal_and_incomplete_fleet_are_refused() {
    for case in [
        "overlap",
        "wrong-terminal",
        "turnaround",
        "shortage",
        "missing-duty",
    ] {
        let mut scenario = fixture();
        explicit(&mut scenario);
        match case {
            "overlap" => {
                scenario["physical"]["power"]["assignments"][1]["units"][0]["locomotive"] =
                    json!(101)
            }
            "wrong-terminal" => {
                scenario["physical"]["power"]["assignments"][2]["units"][0]["locomotive"] =
                    json!(102)
            }
            "turnaround" => {
                scenario["physical"]["power"]["duties"][0]["turnaround_ms"] = json!(10_000_000)
            }
            "shortage" => {
                scenario["physical"]["power"]
                    .as_object_mut()
                    .unwrap()
                    .remove("assignments");
                scenario["physical"]["power"]["units"][2]["serviceable"] = json!(false);
            }
            _ => {
                scenario["physical"]["power"]["duties"]
                    .as_array_mut()
                    .unwrap()
                    .pop();
            }
        }
        let input = write(case, &scenario);
        let checkpoint = path(&format!("refused-{case}.snapshot"));
        rejected(
            run(
                &input,
                FINISH,
                &["--checkpoint", checkpoint.to_str().unwrap()],
            ),
            case,
        );
        assert!(
            !checkpoint.exists(),
            "{case}: invalid fleet created a checkpoint"
        );
    }
}

#[test]
fn force_checked_power_count_mass_and_length_cannot_be_redeclared() {
    for (field, value) in [
        ("powered", 0),
        ("locomotives", 2),
        ("mass_kg", 179_999),
        ("length_mm", 22_001),
    ] {
        let mut scenario = fixture();
        let table = if matches!(field, "powered" | "locomotives") {
            "duties"
        } else {
            "units"
        };
        scenario["physical"]["power"][table][0][field] = json!(value);
        rejected(run(&write(field, &scenario), FINISH, &[]), field);
    }
}

#[test]
fn incoming_only_fleet_and_explicit_assignments_use_the_same_physical_guard() {
    let mut scenario = fixture();
    let fifo = parsed(run(&write("fifo", &scenario), FINISH, &[]));
    explicit(&mut scenario);
    let named = parsed(run(&write("explicit", &scenario), FINISH, &[]));
    assert_eq!(fifo["onward"]["power"], named["onward"]["power"]);
    assert_eq!(
        fifo["onward"]["destination_arrivals"],
        named["onward"]["destination_arrivals"]
    );

    scenario["physical"]
        .as_object_mut()
        .unwrap()
        .remove("onward");
    scenario["physical"]["power"]["units"]
        .as_array_mut()
        .unwrap()
        .truncate(2);
    scenario["physical"]["power"]["duties"]
        .as_array_mut()
        .unwrap()
        .truncate(2);
    scenario["physical"]["power"]["assignments"]
        .as_array_mut()
        .unwrap()
        .truncate(2);
    let incoming = parsed(run(&write("incoming-only", &scenario), FINISH, &[]));
    assert!(!incoming["physical"]["power"].is_null());
    assert_eq!(unit(&incoming, "101")["last_train"], "1");
    assert_eq!(unit(&incoming, "102")["last_train"], "2");
}

#[test]
fn mixed_locomotive_masses_cannot_cancel_into_the_force_model_total() {
    let mut scenario = fixture();
    // The two units still total 360,000 kg, but the 90,000 kg powered unit
    // cannot borrow the isolated unit's weight for the pinned adhesion law.
    scenario["physical"]["freight"]["east"]["locomotives"] = json!(2);
    scenario["physical"]["power"]["duties"][0]["locomotives"] = json!(2);
    scenario["physical"]["power"]["units"][0]["mass_kg"] = json!(90_000);
    scenario["physical"]["power"]["units"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id":104,"carrier":1,"yard":1,"available_ms":0,"serviceable":true,
            "mass_kg":270_000,"length_mm":22000
        }));
    scenario["physical"]["power"]["units"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id":105,"carrier":1,"yard":2,"available_ms":29_000_000,"serviceable":true,
            "mass_kg":180_000,"length_mm":22000
        }));
    explicit(&mut scenario);
    scenario["physical"]["power"]["assignments"][2]["units"][0]["locomotive"] = json!(105);
    scenario["physical"]["power"]["assignments"][0]["units"]
        .as_array_mut()
        .unwrap()
        .push(json!({"locomotive":104,"powered":false}));
    let output = run(&write("mixed-mass", &scenario), FINISH, &[]);
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("unit mass differs"),
        "mixed masses must be rejected at the force-model boundary: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    rejected(output, "mixed masses");
}

#[test]
fn unserviceable_spare_never_appears_as_available_power() {
    let mut scenario = fixture();
    scenario["physical"]["power"]["units"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id":90,"carrier":1,"yard":2,"available_ms":0,"serviceable":false,
            "mass_kg":180_000,"length_mm":22000
        }));
    let full = parsed(run(&write("unserviceable-spare", &scenario), FINISH, &[]));
    assert_eq!(full["connections_made"], 2);
    assert_eq!(unit(&full, "90")["status"], "unserviceable");
    assert_eq!(unit(&full, "90")["serviceable"], false);
    assert_eq!(unit(&full, "90")["last_train"], Value::Null);
}

#[test]
fn crew_and_power_guards_share_the_congested_journey_and_checkpoint() {
    let mut scenario: Value = serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/crewed-journey.json"
    ))
    .unwrap();
    scenario["physical"]["power"] = fixture()["physical"]["power"].clone();
    let input = write("combined-guards", &scenario);
    let full = parsed(run(&input, FINISH, &[]));
    assert_eq!(full["connections_made"], 2);
    assert_eq!(unit(&full, "101")["last_train"], "3");
    let crews = full["onward"]["crews"]["coverage"].as_array().unwrap();
    assert_eq!(crews.len(), 4);
    let recovery = crews.iter().find(|row| row["train"] == "4").unwrap();
    assert!(
        recovery["traffic_wait_ms"]
            .as_str()
            .unwrap()
            .parse::<i64>()
            .unwrap()
            > 0
    );
    let checkpoint = path("combined-guards.snapshot");
    let paused = parsed(run(
        &input,
        34_200_000,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    ));
    assert_eq!(unit(&paused, "103")["train"], Value::Null);
    assert_eq!(
        parsed(run(
            &input,
            FINISH,
            &["--resume", checkpoint.to_str().unwrap()]
        )),
        full
    );
}
