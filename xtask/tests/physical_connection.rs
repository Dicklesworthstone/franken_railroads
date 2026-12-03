//! Exercise actual movement, terminal capacity, cutoff execution and delayed recovery.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/physical-connection.json");
const ARRIVAL: i64 = 28_226_135;
const READY: i64 = ARRIVAL + 1_800_000;
const DELIVERY: i64 = READY + 900_000;
const FINISH: i64 = 32_700_000;

fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "physical-connection-{name}-{}.json",
        std::process::id()
    ))
}
fn input(name: &str, value: &Value) -> PathBuf {
    let p = path(name);
    fs::write(&p, serde_json::to_vec(value).unwrap()).unwrap();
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
fn parsed(result: Output) -> Value {
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    serde_json::from_slice(&result.stdout).unwrap()
}
fn active<'a>(report: &'a Value, car: &str) -> &'a Value {
    report["active"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car)
        .unwrap()
}
fn refused(result: Output, reason: &str) {
    assert!(
        !result.status.success(),
        "{reason}: unsupported physical evidence was accepted"
    );
    assert!(
        result.stdout.is_empty(),
        "{reason}: refusal emitted a successful report"
    );
}

#[test]
fn physical_arrival_and_single_server_queue_cause_delayed_recovery() {
    let v: Value = serde_json::from_slice(FIXTURE).unwrap();
    let p = input("full-path", &v);
    let before_arrival = parsed(run(&p, ARRIVAL - 1, &[]));
    assert!(
        before_arrival["physical"]["car_arrivals"]
            .as_array()
            .unwrap()
            .is_empty(),
        "head arrival cannot stand in for terminal tail clearance"
    );
    assert!(
        before_arrival["physical"]["terminal_completions"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let pending = parsed(run(&p, DELIVERY - 1, &[]));
    assert_eq!(pending["eligible_at_cutoff"], 1);
    assert_eq!(
        pending["boarded"], 0,
        "no onward departure has been executed"
    );
    assert_eq!(
        pending["missed"], 1,
        "the second car's actual work crosses the cutoff"
    );
    assert_eq!(
        pending["replacements"], 0,
        "truth must wait for delivered reports"
    );
    assert_eq!(active(&pending, "2")["revision"], 0);
    let done = parsed(run(&p, FINISH, &[]));
    assert_eq!(done["reality"], "no-claim");
    assert_eq!(done["replacements"], 1);
    assert_eq!(done["delivered_reports"][0]["arrived_ms"], ARRIVAL);
    assert_eq!(done["delivered_reports"][0]["ready_ms"], READY);
    assert_eq!(done["delivered_reports"][0]["delivered_ms"], DELIVERY);
    let completions = done["physical"]["terminal_completions"].as_array().unwrap();
    assert_eq!(completions.len(), 2);
    assert_eq!(completions[0]["queue_ms"], "0");
    assert_eq!(completions[1]["queue_ms"], "900000");
    assert_eq!(
        completions[0]["arrived_by"], completions[1]["arrived_by"],
        "same train arrival must preserve per-car terminal queue effects"
    );
    assert_eq!(active(&done, "1")["revision"], 0);
    assert_eq!(active(&done, "2")["revision"], 1);
    assert_eq!(active(&done, "2")["promise"], "7");
    assert_eq!(active(&done, "2")["promised_delivery_ms"], 34_800_000);
    assert_eq!(active(&done, "2")["planned_delivery_ms"], 38_400_000);
    assert_eq!(done["history"].as_array().unwrap().len(), 1);
    assert!(
        done["utilization"]
            .as_array()
            .unwrap()
            .iter()
            .any(|u| u["service"] == "junction-recovery" && u["booked_cars"] == 2),
        "the car released before miss delivery keeps its recovery slot"
    );
}

#[test]
fn another_terminal_server_prevents_the_congestion_miss() {
    let mut v: Value = serde_json::from_slice(FIXTURE).unwrap();
    v["physical"]["yards"][1]["servers"] = json!(2);
    let r = parsed(run(&input("two-servers", &v), FINISH, &[]));
    assert_eq!(r["eligible_at_cutoff"], 2);
    assert_eq!(
        r["boarded"], 0,
        "eligible cars have no executed onward train"
    );
    assert_eq!(r["missed"], 0);
    assert_eq!(r["replacements"], 0);
    assert!(
        r["physical"]["terminal_completions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["queue_ms"] == "0" && c["work_ms"] == "900000")
    );
    assert!(r["delivered_reports"].as_array().unwrap().is_empty());
}

#[test]
fn composed_checkpoints_resume_across_movement_work_cutoff_and_delivery() {
    let v: Value = serde_json::from_slice(FIXTURE).unwrap();
    let p = input("boundaries", &v);
    let whole = parsed(run(&p, FINISH, &[]));
    for until in [
        25_800_000,
        ARRIVAL - 1,
        ARRIVAL,
        ARRIVAL + 900_000,
        30_000_000,
        READY,
        DELIVERY - 1,
        DELIVERY,
        FINISH,
    ] {
        let cp = path(&format!("boundary-{until}"));
        parsed(run(&p, until, &["--checkpoint", cp.to_str().unwrap()]));
        assert_eq!(
            parsed(run(&p, FINISH, &["--resume", cp.to_str().unwrap()])),
            whole,
            "physical, terminal, boarding, planning and history diverged after {until}"
        );
    }
}

#[test]
fn physical_bindings_refuse_wrong_train_yard_occurrence_and_carrier() {
    let original: Value = serde_json::from_slice(FIXTURE).unwrap();
    for (name, pointer, value) in [
        ("wrong-train", "/physical/bindings/0/train", json!("west")),
        ("wrong-day", "/physical/bindings/0/service_day", json!(1)),
        ("missing-car", "/physical/jobs/1/car", json!(999)),
        ("zero-servers", "/physical/yards/1/servers", json!(0)),
        ("zero-work", "/physical/jobs/1/duration_ms", json!(0)),
    ] {
        let mut changed = original.clone();
        *changed.pointer_mut(pointer).unwrap() = value;
        refused(run(&input(name, &changed), FINISH, &[]), name);
    }
    let mut changed = original.clone();
    changed["timetable"]["services"][0]["carrier"] = json!(777);
    for connection in changed["timetable"]["connections"].as_array_mut().unwrap() {
        connection["handoff"]["from_carrier"] = json!(777);
    }
    refused(
        run(&input("wrong-physical-carrier", &changed), FINISH, &[]),
        "planned carrier differs from physical operator",
    );
    changed = original.clone();
    changed["physical"]["yards"][1]["yard"] = json!(99);
    for job in changed["physical"]["jobs"].as_array_mut().unwrap() {
        job["yard"] = json!(99);
    }
    refused(
        run(&input("wrong-planning-yard", &changed), FINISH, &[]),
        "actual terminal does not map to the booked planning yard",
    );
    changed = original.clone();
    changed["boardings"][0]["arrived_ms"] = json!(0);
    refused(
        run(&input("forged-arrival", &changed), FINISH, &[]),
        "authored physical override",
    );
    changed = original;
    changed["physical"]["freight"]["east"]["cars"]
        .as_array_mut()
        .unwrap()
        .retain(|c| *c != 2);
    refused(
        run(&input("not-carried", &changed), FINISH, &[]),
        "car not carried on bound train",
    );
}

#[test]
fn changed_source_and_tampered_component_checkpoints_are_rejected() {
    let v: Value = serde_json::from_slice(FIXTURE).unwrap();
    let p = input("snapshot-source", &v);
    let cp = path("snapshot");
    parsed(run(&p, READY, &["--checkpoint", cp.to_str().unwrap()]));
    let saved: Value = serde_json::from_slice(&fs::read(&cp).unwrap()).unwrap();
    for field in ["movement", "terminal"] {
        let mut forged = saved.clone();
        let byte = forged["physical"][field][0].as_u64().unwrap();
        forged["physical"][field][0] = json!(byte ^ 1);
        let bad = input(&format!("forged-{field}"), &forged);
        refused(run(&p, FINISH, &["--resume", bad.to_str().unwrap()]), field);
    }
    let mut changed = v;
    changed["physical"]["yards"][1]["servers"] = json!(2);
    refused(
        run(
            &input("changed-source", &changed),
            FINISH,
            &["--resume", cp.to_str().unwrap()],
        ),
        "changed source cannot authorize an old component snapshot",
    );
    let final_cp = path("final-snapshot");
    let final_report = parsed(run(
        &p,
        FINISH,
        &[
            "--resume",
            cp.to_str().unwrap(),
            "--checkpoint",
            final_cp.to_str().unwrap(),
        ],
    ));
    assert_eq!(
        parsed(run(&p, FINISH, &["--resume", final_cp.to_str().unwrap()])),
        final_report,
        "same-horizon resume must not duplicate work or recovery"
    );
}

#[test]
fn physical_speed_changes_propagate_into_arrival_and_handling_times() {
    let original: Value = serde_json::from_slice(FIXTURE).unwrap();
    let fast = parsed(run(&input("fast", &original), 40_000_000, &[]));
    let mut slow = original;
    slow["physical"]["freight"]["east"]["speed_limit_mm_s"] = json!(8000);
    let slow = parsed(run(&input("slow", &slow), 40_000_000, &[]));
    let time = |report: &Value| {
        report["physical"]["terminal_completions"][0]["finished_by"]["t"]
            .as_i64()
            .unwrap()
    };
    assert!(
        time(&slow) > time(&fast),
        "physical running time must change downstream work completion"
    );
    assert_ne!(
        slow["physical"]["input_digest"],
        fast["physical"]["input_digest"]
    );
    assert_ne!(slow["boarding_trace"], fast["boarding_trace"]);
}

#[test]
fn actual_work_finishing_at_cutoff_cannot_be_backdated_before_close() {
    use frr_core::key::EventKey;
    let mut v: Value = serde_json::from_slice(FIXTURE).unwrap();
    v["physical"]["jobs"][0]["duration_ms"] = json!(30_000_000 - ARRIVAL);
    let r = parsed(run(&input("causal-equality", &v), 30_000_000, &[]));
    let completion: EventKey =
        serde_json::from_value(r["physical"]["terminal_completions"][0]["finished_by"].clone())
            .unwrap();
    let ready: EventKey =
        serde_json::from_value(r["committed_readiness"][0]["event"].clone()).unwrap();
    let closed: EventKey =
        serde_json::from_value(r["boarding_outcomes"][0]["close_event"].clone()).unwrap();
    assert_eq!(completion.t.get(), 30_000_000);
    assert_eq!(
        ready.t, completion.t,
        "causal ordering must not shift the physical timestamp"
    );
    assert!(
        completion < ready,
        "readiness must be strictly after its actual work completion"
    );
    assert!(
        closed < ready,
        "work completing at the existing close cannot precede that close"
    );
    assert_eq!(
        r["boarding_outcomes"][0]["status"], "missed",
        "authored before_close must not override physical causality"
    );
}

#[test]
fn observer_counts_do_not_reveal_future_physical_miss_reports() {
    let mut v: Value = serde_json::from_slice(FIXTURE).unwrap();
    let one = parsed(run(&input("hidden-one", &v), ARRIVAL - 1, &[]));
    v["physical"]["yards"][1]["servers"] = json!(2);
    let two = parsed(run(&input("hidden-two", &v), ARRIVAL - 1, &[]));
    assert_eq!(
        one["pending_planning_events"], 2,
        "only the two scheduled release batches are visible before any physical arrival"
    );
    assert_eq!(
        one["pending_planning_events"], two["pending_planning_events"],
        "the privately computed eventual miss count must not escape through metadata"
    );
    assert_eq!(
        one["active"], two["active"],
        "no future terminal outcome may change bookings"
    );
}

#[test]
fn two_carrying_blocks_on_one_train_share_the_physical_service_binding() {
    let mut v: Value = serde_json::from_slice(FIXTURE).unwrap();
    v["timetable"]["services"].as_array_mut().unwrap().remove(0);
    v["timetable"]["trains"] = json!([{
        "name": "mill-local", "symbol": 10, "section": 1, "carrier": 1,
        "stops": [
            {"yard":1,"arrive_ms":25_800_000,"depart_ms":25_800_000},
            {"yard":2,"arrive_ms":29_400_000,"depart_ms":29_400_000}
        ],
        "blocks": [
            {"name":"mill-local","block":31,"board_at_stop":0,"set_out_at_stop":1,"cutoff_ms":25_200_000},
            {"name":"mill-late","block":32,"board_at_stop":0,"set_out_at_stop":1,"cutoff_ms":25_600_000}
        ]
    }]);
    let connections = v["timetable"]["connections"].as_array_mut().unwrap();
    let other: Vec<_> = connections
        .iter()
        .cloned()
        .map(|mut c| {
            c["inbound"] = json!("mill-late");
            c
        })
        .collect();
    connections.extend(other);
    v["batches"][0]["requests"][1]["release"]["ready_ms"] = json!(25_500_000);
    let r = parsed(run(&input("two-blocks", &v), DELIVERY - 1, &[]));
    assert_eq!(active(&r, "1")["legs"][0]["block"], 31);
    assert_eq!(active(&r, "2")["legs"][0]["block"], 32);
    assert_eq!(
        r["physical"]["terminal_completions"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(r["eligible_at_cutoff"], 1);
    assert_eq!(
        r["boarded"], 0,
        "cutoff eligibility alone is not physical carriage"
    );
    assert_eq!(r["connections_made"], 0);
    assert_eq!(r["missed"], 1);
}
