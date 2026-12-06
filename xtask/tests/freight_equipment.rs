//! Loaded equipment, named power and entry-time truth across recovered journeys.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/equipment-journey.json");
const CREWED: &[u8] = include_bytes!("../../fixtures/shortline/crewed-journey.json");
const FINISH: i64 = 50_000_000;

fn fixture() -> Value {
    serde_json::from_slice(FIXTURE).unwrap()
}
fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "freight-equipment-{name}-{}.json",
        std::process::id()
    ))
}
fn write(name: &str, value: &Value) -> PathBuf {
    let path = path(name);
    fs::write(&path, serde_json::to_vec(value).unwrap()).unwrap();
    path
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
        "equipment journey failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}
fn equipment(report: &Value) -> &Value {
    if report["onward"]["equipment"].is_null() {
        &report["physical"]["equipment"]
    } else {
        &report["onward"]["equipment"]
    }
}
fn train<'a>(report: &'a Value, id: &str) -> &'a Value {
    equipment(report)["trains"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["train"] == id)
        .unwrap()
}
fn rejected(output: Output, reason: &str) {
    assert!(
        !output.status.success(),
        "expected equipment refusal: {reason}"
    );
    assert!(
        output.stdout.is_empty(),
        "refused equipment published a successful observer report"
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains(reason), "expected {reason}, got {error}");
}

#[test]
fn complete_journey_checks_post_transfer_consists_with_the_same_named_power_and_crews() {
    let mut input = fixture();
    let crewed: Value = serde_json::from_slice(CREWED).unwrap();
    input["physical"]["crew"] = crewed["physical"]["crew"].clone();
    let full = parsed(run(&write("complete", &input), FINISH, &[]));
    assert_eq!(full["status"], "completed");
    assert_eq!(full["connections_made"], 2);
    assert_eq!(equipment(&full)["trains"].as_array().unwrap().len(), 4);
    assert_eq!(
        train(&full, "1")["cars"],
        json!(["1", "2", "3", "4", "5", "6", "7", "8", "18", "19"])
    );
    assert_eq!(train(&full, "3")["cars"], json!(["30", "1"]));
    assert_eq!(train(&full, "4")["cars"], json!(["21", "2"]));
    assert_eq!(train(&full, "1")["locomotive_ids"], json!(["101"]));
    assert_eq!(train(&full, "3")["locomotive_ids"], json!(["101"]));
    assert_eq!(train(&full, "4")["locomotive_ids"], json!(["103"]));
    assert_eq!(
        full["onward"]["crews"]["coverage"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    for row in equipment(&full)["trains"].as_array().unwrap() {
        assert!(
            row["entered_spans"].as_u64().unwrap() > 0,
            "each reported consist must have a physical entry"
        );
        assert_eq!(
            row["entries"].as_array().unwrap().len() as u64,
            row["entered_spans"].as_u64().unwrap()
        );
    }
}

#[test]
fn equipment_observations_hide_future_pickups_and_resume_the_exact_checked_prefix() {
    let input = write("resume", &fixture());
    let full = parsed(run(&input, FINISH, &[]));
    let first = train(&full, "3")["entries"][0]["committed_by"]["t"]
        .as_i64()
        .unwrap();
    let checkpoint = path("resume-snapshot");
    let paused = parsed(run(
        &input,
        first - 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    ));
    assert!(
        equipment(&paused)["trains"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["train"] != "3" && row["train"] != "4")
    );
    for row in equipment(&paused)["trains"].as_array().unwrap() {
        assert!(
            row["entries"]
                .as_array()
                .unwrap()
                .iter()
                .all(|entry| entry["committed_by"]["t"].as_i64().unwrap() < first)
        );
    }
    assert_eq!(
        parsed(run(
            &input,
            FINISH,
            &["--resume", checkpoint.to_str().unwrap()]
        )),
        full
    );
    let mut changed = fixture();
    changed["physical"]["equipment"]["route"]["rating"]["revision"] = json!(2);
    rejected(
        run(
            &write("changed-resume", &changed),
            FINISH,
            &["--resume", checkpoint.to_str().unwrap()],
        ),
        "checkpoint",
    );
}

#[test]
fn lading_changed_after_inbound_arrival_is_rechecked_at_onward_entry_after_restore() {
    let control = parsed(run(&write("truth-control", &fixture()), FINISH, &[]));
    let first = train(&control, "3")["entries"][0]["committed_by"]["t"]
        .as_i64()
        .unwrap();
    let mut input = fixture();
    input["physical"]["equipment"]["entry"] = json!([{ "train":3, "lading_revisions":{"1":2} }]);
    let input = write("changed-lading", &input);
    let checkpoint = path("truth-snapshot");
    let before = parsed(run(
        &input,
        first - 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    ));
    assert_eq!(train(&before, "1")["consist_revision"], 1);
    assert!(
        equipment(&before)["trains"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["train"] != "3")
    );
    rejected(
        run(&input, first, &["--resume", checkpoint.to_str().unwrap()]),
        "RC-731",
    );
}

#[test]
fn changed_structure_and_restriction_revisions_do_not_reuse_the_issued_route_receipt() {
    let control = parsed(run(&write("revision-control", &fixture()), FINISH, &[]));
    let first = train(&control, "3")["entries"][0]["committed_by"]["t"]
        .as_i64()
        .unwrap();
    for field in ["rating", "restrictions"] {
        let mut input = fixture();
        let mut route = input["physical"]["equipment"]["route"].clone();
        if field == "rating" {
            route["rating"]["revision"] = json!(2);
        } else {
            route["restriction_revision"] = json!(2);
        }
        input["physical"]["equipment"]["entry"] = json!([{ "train":3, "route":route }]);
        let input = write(&format!("changed-{field}"), &input);
        parsed(run(&input, first - 1, &[]));
        rejected(run(&input, first, &[]), "RC-731");
    }
}

#[test]
fn clearance_speed_and_expired_support_refuse_the_proposed_physical_journey() {
    let mut low = fixture();
    low["physical"]["equipment"]["route"]["clearance"]["free_outline_mm"] =
        json!([[-2000, 0], [2000, 0], [2000, 4450], [-2000, 4450]]);
    rejected(
        run(&write("low-clearance", &low), 0, &[]),
        "ClearanceExceeded",
    );
    let mut speed = fixture();
    speed["physical"]["equipment"]["route"]["rating"]["always"] =
        json!([{ "speed_limit_mm_s": 1000 }]);
    rejected(run(&write("low-speed", &speed), 0, &[]), "RequestedSpeed");
    let mut expired = fixture();
    expired["physical"]["equipment"]["route"]["rating"]["valid_ms"] = json!([0, 30600000]);
    rejected(
        run(&write("expired-support", &expired), 0, &[]),
        "RatingExpired",
    );
}

#[test]
fn physical_only_sources_also_enforce_the_actual_selected_siding() {
    let mut input = fixture();
    input["physical"].as_object_mut().unwrap().remove("onward");
    input["physical"]["power"]["duties"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["train"].as_u64().unwrap() <= 2);
    let full = parsed(run(&write("physical-only", &input), FINISH, &[]));
    assert_eq!(
        full["physical"]["equipment"]["trains"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    input["physical"]["equipment"]["siding"] = input["physical"]["equipment"]["route"].clone();
    input["physical"]["equipment"]["siding"]["clearance"]["free_outline_mm"] =
        json!([[-2000, 0], [2000, 0], [2000, 3900], [-2000, 3900]]);
    rejected(
        run(&write("physical-siding", &input), 0, &[]),
        "ClearanceExceeded",
    );
}

#[test]
fn unknown_or_misbound_entry_facts_are_not_silently_ignored() {
    let mut input = fixture();
    input["physical"]["equipment"]["entry"] = json!([{ "train":999, "lading_revisions":{} }]);
    rejected(
        run(&write("foreign-train", &input), 0, &[]),
        "unknown physical train",
    );
    input["physical"]["equipment"]["entry"] = json!([{ "train":3, "lading_revisions":{"2":2} }]);
    rejected(
        run(&write("foreign-car", &input), 0, &[]),
        "outside that train's departure consist",
    );
}

#[test]
fn heterogeneous_named_locomotives_keep_their_actual_geometry_and_order() {
    let mut input = fixture();
    input["physical"]["freight"]["east"]["locomotive_length_mm"] = json!(20000);
    input["physical"]["power"]["units"][0]["length_mm"] = json!(20000);
    input["physical"]["power"]["units"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id":104, "carrier":1, "yard":2, "available_ms":0,
            "serviceable":true, "mass_kg":180000, "length_mm":24000,
        }));
    input["physical"]["onward"][0]["locomotives"] = json!(2);
    input["physical"]["onward"][0]["powered"] = json!(2);
    let duty = input["physical"]["power"]["duties"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["train"] == 3)
        .unwrap();
    duty["locomotives"] = json!(2);
    duty["powered"] = json!(2);
    input["physical"]["power"]["assignments"] = json!([
        {"train":1,"units":[{"locomotive":101,"powered":true}]},
        {"train":2,"units":[{"locomotive":102,"powered":true}]},
        {"train":3,"units":[{"locomotive":104,"powered":true},{"locomotive":101,"powered":true}]},
        {"train":4,"units":[{"locomotive":103,"powered":true}]}
    ]);
    let full = parsed(run(&write("heterogeneous-power", &input), FINISH, &[]));
    assert_eq!(full["connections_made"], 2);
    assert_eq!(train(&full, "3")["locomotive_ids"], json!(["104", "101"]));
    assert_eq!(train(&full, "3")["cars"], json!(["30", "1"]));
}

#[test]
fn power_wait_rebinds_equipment_through_final_rear_clearance_and_checkpoint_resume() {
    const FINISH_HELD: i64 = 70_000_000;
    const POWER_READY: i64 = 50_000_000;
    let mut control: Value = serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/power-held-journey.json"
    ))
    .unwrap();
    control["physical"]["equipment"] = fixture()["physical"]["equipment"].clone();
    let free = parsed(run(&write("power-free", &control), FINISH_HELD, &[]));
    let mut delayed = control.clone();
    delayed["physical"]["power"]["units"][2]["available_ms"] = json!(POWER_READY);
    let input = write("power-held", &delayed);
    let full = parsed(run(&input, FINISH_HELD, &[]));
    assert_eq!(full["status"], "completed");
    assert_eq!(full["connections_made"], 2);
    let entered = train(&full, "4")["entries"][0]["committed_by"]["t"]
        .as_i64()
        .unwrap();
    assert_eq!(entered, POWER_READY);
    assert!(
        entered
            > train(&free, "4")["entries"][0]["committed_by"]["t"]
                .as_i64()
                .unwrap()
    );
    let dispatch = full["onward"]["dispatch"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["train"] == "4")
        .unwrap();
    assert_eq!(dispatch["departure_event"]["t"], entered);
    assert_eq!(
        dispatch["power_wait_ms"],
        (POWER_READY - 34_200_000).to_string()
    );
    assert_eq!(train(&full, "4")["cars"], json!(["21", "2"]));
    assert_eq!(train(&full, "4")["locomotive_ids"], json!(["103"]));

    let checkpoint = path("power-held-snapshot");
    let paused = parsed(run(
        &input,
        entered - 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    ));
    assert!(
        equipment(&paused)["trains"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["train"] != "4")
    );
    let started = parsed(run(&input, entered, &[]));
    assert_eq!(train(&started, "4")["entered_spans"], 1);
    assert_eq!(
        parsed(run(
            &input,
            FINISH_HELD,
            &["--resume", checkpoint.to_str().unwrap()]
        )),
        full
    );

    // arrivals::encode records CarArrival only at final RearClear; onward
    // destination_arrivals forwards that exact committed event. The boundary
    // below therefore includes the whole train, not merely its head exit.
    let rear_clear = |report: &Value| {
        report["onward"]["destination_arrivals"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                assert_eq!(row["arrived_ms"], row["committed_by"]["t"]);
                row["committed_by"]["t"].as_i64().unwrap()
            })
            .max()
            .unwrap()
    };
    let end = rear_clear(&full);
    assert!(end > entered);
    assert!(rear_clear(&free) < entered);
    delayed["physical"]["equipment"]["route"]["rating"]["valid_ms"] = json!([0, end]);
    let exact = parsed(run(
        &write("power-rating-exact-clear", &delayed),
        FINISH_HELD,
        &[],
    ));
    assert_eq!(rear_clear(&exact), end);
    assert_eq!(exact["connections_made"], 2);
    // A rating must cover [entry, rear-clear). A single millisecond less is
    // inadequate even when the requested observation horizon is before entry.
    delayed["physical"]["equipment"]["route"]["rating"]["valid_ms"] = json!([0, end - 1]);
    rejected(
        run(&write("power-rating-short-clear", &delayed), 0, &[]),
        "RatingExpired",
    );
    control["physical"]["equipment"]["route"]["rating"]["valid_ms"] = json!([0, end - 1]);
    assert_eq!(
        parsed(run(
            &write("power-rating-earlier-control", &control),
            FINISH_HELD,
            &[]
        ))["status"],
        "completed"
    );
}
