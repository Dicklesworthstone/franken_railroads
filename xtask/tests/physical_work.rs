//! Track protection, crew calls and movement evidence from real executables.
use frr_core::{Digest, key::EventKey};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

const DIR: &str = "fixtures/shortline";
const WORK: &str = "fixtures/shortline/replay-work.json";
const FILES: [(&str, &str); 5] = [
    ("freight", "retimed-freight.json"),
    ("equipment", "replay-equipment.json"),
    ("crew", "replay-crews.json"),
    ("power", "power-pool.json"),
    ("fuel", "replay-fuel.json"),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}
fn scratch() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "track-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    dir
}
fn input(file: &str) -> Value {
    serde_json::from_slice(&fs::read(root().join(DIR).join(file)).unwrap()).unwrap()
}
fn save(card: &Value) -> PathBuf {
    let path = scratch().join("input.json");
    serde_json::to_writer(File::create_new(&path).unwrap(), card).unwrap();
    path
}
fn command(batch: bool, seeds: &str) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_xtask"));
    c.current_dir(root()).args([
        if batch {
            "run-physical-batch"
        } else {
            "run-physical"
        },
        "--card",
        "shortline-mini/v1",
        if batch { "--seeds" } else { "--seed" },
        seeds,
    ]);
    c
}
fn guarded(batch: bool, seeds: &str) -> Command {
    let mut c = command(batch, seeds);
    c.args(["--operation", "haulage"]);
    for (flag, path) in FILES {
        c.arg(format!("--{flag}")).arg(format!("{DIR}/{path}"));
    }
    c
}
fn report(c: &mut Command, code: i32) -> Value {
    let out = c.output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(code),
        "{c:?} {} {}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}
fn refused(c: &mut Command, code: i32, expected: &str) {
    let out = c.output().unwrap();
    let err = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.code(), Some(code), "{c:?} {err}");
    assert!(
        out.stdout.is_empty() && err.to_lowercase().contains(&expected.to_lowercase()),
        "{c:?} expected {expected}, got {err}"
    );
    eprintln!("refused {}", err.lines().next().unwrap());
}
fn key(row: &Value) -> EventKey {
    serde_json::from_value(row["committed_by"].clone()).unwrap()
}
fn t(v: &Value) -> i64 {
    v.as_i64().unwrap()
}
fn matches_serial(row: &Value, serial: &Value) {
    let physical = &row["physical"];
    for name in [
        "seed",
        "status",
        "events",
        "pending",
        "input_digest",
        "frontier_tick_ms",
        "trace",
        "checkpoint_digest",
        "totals",
    ] {
        assert!(physical.get(name).is_some());
        assert_eq!(
            physical[name], serial[name],
            "different {name} on {}",
            serial["seed"]
        );
    }
    for role in ["fuel", "maintenance"] {
        assert_eq!(physical[role], serial[role]["summary"]);
        assert!(physical[role].get("events").is_none());
    }
    assert_eq!(row["assignments"]["admission"], serial["admission"]);
    assert_eq!(
        row["assignments"]["power_plan"],
        serial["power"]["plan_digest"]
    );
}

const STAGES: [(&str, i64); 6] = [
    ("proposed", 0),
    ("granted", 0),
    ("work_started", 60_000),
    ("overrun", 225_000),
    ("work_completed", 240_000),
    ("released", 300_000),
];

fn assert_work(serial: &Value, count: usize) {
    let work = &serial["maintenance"];
    let events = work["events"].as_array().unwrap();
    let summary = &work["summary"];
    let units = work["resources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| &r["unit"])
        .collect::<Vec<_>>();
    assert!(!units.is_empty());
    assert_eq!(events.len(), count);
    assert_eq!(summary["event_count"], count);
    assert_eq!(
        summary["last_commit"],
        events
            .last()
            .map_or(Value::Null, |e| e["committed_by"].clone())
    );
    assert_eq!(summary["active"], u8::from((2..6).contains(&count)));
    for (field, at) in [
        ("granted", 2),
        ("started", 3),
        ("overruns", 4),
        ("finished_work", 5),
        ("released", 6),
    ] {
        assert_eq!(summary[field], u8::from(count >= at));
    }
    for (event, (expected, ms)) in events.iter().zip(STAGES) {
        assert_eq!(event["id"], 17);
        assert_eq!(event["stage"], expected);
        assert_eq!(key(event).t.get(), ms);
        assert_eq!(event["units"], json!(units));
    }
    assert!(events.windows(2).all(|w| key(&w[0]) < key(&w[1])));
    for row in work["departures"].as_array().unwrap() {
        assert_eq!(count, 6);
        assert!(key(row) > key(&events[5]));
        assert!(key(row).t.get() >= 300_000);
    }
}

fn compare(before: &Value, after: &Value) {
    assert_work(after, 6);
    assert!(before.get("maintenance").is_none());
    assert_eq!(after["original_schedule_kind"], before["schedule_kind"]);
    assert_eq!(t(&after["events"]), t(&before["events"]) + 6);
    assert_ne!(before["input_digest"], after["input_digest"]);
    assert_eq!(before["totals"], after["totals"]);
    assert_eq!(after["admission"]["operation"], "haulage");
    assert_eq!(before["fuel"]["tanks"], after["fuel"]["tanks"]);
    assert_eq!(before["fuel"]["pads"], after["fuel"]["pads"]);
    let work = &after["maintenance"];
    let planned = &work["summary"]["plan"];
    let departures = work["departures"].as_array().unwrap();
    assert_eq!(departures.len(), 2);
    assert!(departures.iter().any(|d| key(d).t.get() == 300_000));
    for i in 0..2 {
        let plan = &planned["trains"][i];
        let call = &planned["crew_calls"][i];
        let hold = t(&plan["hold_ms"]);
        let train = &after["trains"][i]["train"];
        let actual = departures.iter().find(|d| d["train"] == *train).unwrap();
        assert_eq!(plan["train"], *train);
        assert_eq!(plan["entry_ms"], key(actual).t.get());
        assert_eq!(
            plan["original"]["entry_ms"],
            before["power"]["assignments"][i]["departure_ms"]
        );
        for field in ["entry_ms", "head_arrival_ms", "tail_clear_ms"] {
            assert_eq!(t(&plan[field]), t(&plan["original"][field]) + hold);
        }
        assert_eq!(
            after["trains"][i]["planned_head_arrival_ms"],
            plan["head_arrival_ms"]
        );
        assert_eq!(
            after["trains"][i]["planned_tail_clear_ms"],
            plan["tail_clear_ms"]
        );
        assert_eq!(
            after["power"]["assignments"][i]["departure_ms"],
            plan["entry_ms"]
        );
        assert_eq!(
            after["power"]["assignments"][i]["rear_clear_ms"],
            plan["tail_clear_ms"]
        );
        assert_eq!(
            after["crew"]["coverage"][i]["operate_from_ms"],
            plan["entry_ms"]
        );
        assert_eq!(
            after["crew"]["coverage"][i]["operate_until_ms"],
            plan["tail_clear_ms"]
        );
        assert_eq!(
            t(&call["report_ms"]),
            t(&plan["original"]["entry_ms"]) - 900_000
        );
        assert_eq!(t(&call["called_ms"]), t(&call["report_ms"]) - 3_600_000);
        let leg = &after["admission"]["legs"][i];
        assert_eq!(leg["commercial_carrier"], 2);
        assert_eq!(leg["operating_carrier"], 1);
        if hold > 0 {
            assert_ne!(
                leg["evidence_digest"],
                before["admission"]["legs"][i]["evidence_digest"]
            );
        }
        for section in ["car_arrivals", "usage"] {
            let rows = |run: &Value| {
                run[section]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|e| e["train"] == *train)
                    .map(|row| (row["unit"].clone(), row["car"].clone(), t(&row["tick_ms"])))
                    .collect::<Vec<_>>()
            };
            let baseline = rows(before);
            let actual = rows(after);
            assert_eq!(baseline.len(), actual.len());
            assert!(!actual.is_empty());
            for ((u, c, old), (new_unit, new_car, new)) in baseline.into_iter().zip(actual) {
                assert_eq!((new_unit, new_car, new), (u, c, old + hold));
            }
        }
    }
}

#[test]
fn guarded_worlds_hold_until_release_across_a_live_checkpoint() {
    let batch = report(
        guarded(true, "42,7").args([
            "--possessions",
            WORK,
            "--max-events",
            "1000",
            "--slice-events",
            "3",
            "--workers",
            "2",
            "--compute",
            "scoped-cpu",
        ]),
        0,
    );
    assert_eq!(batch["successful_manifest"], true);
    assert_eq!(batch["worlds"].as_array().unwrap().len(), 2);
    let directory = scratch();
    // Pickup, proposal and grant, receipt and transfer, three fuel readings,
    // work start, then the overrun. No train has moved by this boundary.
    for (i, seed) in ["7", "42"].into_iter().enumerate() {
        // A capped job may cancel queued siblings. Export each cut in its own job.
        let cut = report(
            guarded(true, seed)
                .args([
                    "--possessions",
                    WORK,
                    "--max-events",
                    "10",
                    "--slice-events",
                    "2",
                    "--workers",
                    "1",
                    "--checkpoint-dir",
                ])
                .arg(&directory),
            4,
        );
        assert!(cut["aggregate"].is_null());
        assert_eq!(cut["successful_manifest"], false);
        let original = report(&mut guarded(false, seed), 0);
        let full = report(guarded(false, seed).args(["--possessions", WORK]), 0);
        let paused = report(
            guarded(false, seed).args(["--possessions", WORK, "--max-events", "10"]),
            0,
        );
        assert_eq!(paused["frontier_tick_ms"], 225000);
        assert_eq!(paused["usage"], json!([]));
        assert_eq!(paused["maintenance"]["departures"], json!([]));
        assert_eq!(paused["fuel"]["summary"]["consumed_ml"], "0");
        assert_work(&paused, 4);
        matches_serial(&cut["checkpoints"][0], &paused);
        let resumed = report(
            guarded(false, seed)
                .args(["--possessions", WORK, "--resume"])
                .arg(directory.join(format!("seed-{seed}.checkpoint"))),
            0,
        );
        assert_eq!(resumed, full);
        matches_serial(&batch["worlds"][i], &full);
        compare(&original, &full);
        eprintln!(
            "seed {seed} overrun checkpoint={} commits={} restored trace={} maintenance={} fuel={}",
            paused["checkpoint_digest"],
            full["events"],
            full["trace"],
            full["maintenance"]["summary"],
            full["fuel"]["summary"]
        );
    }
}

#[test]
fn work_prefix_stops_between_stages_and_refuses_changed_protection() {
    let dir = scratch();
    let file = dir.join("active.checkpoint");
    // No pickup, crew or fuel events on this simple generated pair. Work
    // stages occupy the first six keys and release precedes first entry.
    for limit in 0..=7 {
        let mut serial = command(false, "42");
        serial.args([
            "--operation",
            "trackage",
            "--possessions",
            WORK,
            "--max-events",
            &limit.to_string(),
        ]);
        if limit == 5 {
            serial.arg("--checkpoint").arg(&file);
        }
        let paused = report(&mut serial, 0);
        assert_work(&paused, limit.min(6));
        assert_eq!(
            paused["maintenance"]["departures"]
                .as_array()
                .unwrap()
                .len(),
            usize::from(limit == 7)
        );
        for leg in paused["admission"]["legs"].as_array().unwrap() {
            assert_eq!(leg["operating_carrier"], 2);
        }
        if limit > 0 {
            let sliced = report(
                command(true, "42").args([
                    "--operation",
                    "trackage",
                    "--possessions",
                    WORK,
                    "--slice-events",
                    "1",
                    "--max-events",
                    &limit.to_string(),
                ]),
                4,
            );
            let cut = &sliced["checkpoints"][0]["physical"];
            assert_eq!(cut["checkpoint_digest"], paused["checkpoint_digest"]);
            assert_eq!(cut["maintenance"], paused["maintenance"]["summary"]);
            assert!(sliced["aggregate"].is_null());
        }
    }
    let mut changed = input("replay-work.json");
    changed["possessions"][0]["window"]["end"] = json!(225001);
    refused(
        command(false, "42")
            .args(["--operation", "trackage", "--possessions"])
            .arg(save(&changed))
            .arg("--resume")
            .arg(&file),
        1,
        "run-physical",
    );
    refused(
        command(false, "42")
            .args(["--operation", "trackage", "--resume"])
            .arg(&file),
        1,
        "run-physical",
    );
    eprintln!(
        "all six stages, empty prefix, same-tick release and entry, trackage, changed deadline and omitted program"
    );
}

#[test]
fn fixed_crew_report_can_exhaust_duty_while_later_power_becomes_available() {
    let mut work = input("replay-work.json");
    work["possessions"][0]["work_ms"] = json!(30_000_000);
    let delayed = save(&work);
    let denied = report(guarded(true, "42").arg("--possessions").arg(&delayed), 3);
    assert_eq!(denied["successful_manifest"], false);
    assert!(denied["aggregate"].is_null());
    assert!(
        denied["errors"][0]["error"]
            .as_str()
            .unwrap()
            .to_lowercase()
            .contains("crew"),
        "{denied}"
    );
    let run = report(command(false, "42").arg("--possessions").arg(delayed), 0);
    assert_eq!(run["status"], "completed");
    let mut power = input("power-pool.json");
    for i in [1, 2] {
        power["units"][i]["available_ms"] = json!(300000);
    }
    let path = save(&power);
    let with_fleet = || {
        let mut c = command(false, "42");
        c.arg("--freight")
            .arg(format!("{DIR}/retimed-freight.json"))
            .arg("--power")
            .arg(&path);
        c
    };
    refused(&mut with_fleet(), 1, "eligible complement");
    let held = report(with_fleet().args(["--possessions", WORK]), 0);
    assert_eq!(held["power"]["assignments"][0]["departure_ms"], 300000);
    assert_eq!(
        held["power"]["assignments"][0]["units"][0]["locomotive"],
        "101"
    );
    eprintln!(
        "hold crosses the declared crew limit, a separately delayed power pool becomes eligible at release"
    );
}

#[test]
fn explicit_units_and_adjacent_windows_share_the_same_calendar() {
    let base = report(command(false, "42").args(["--possessions", WORK]), 0);
    let units = base["maintenance"]["resources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["unit"].clone())
        .rev()
        .collect::<Vec<_>>();
    let mut explicit = input("replay-work.json");
    explicit["possessions"][0]["tracks"] = json!(units);
    let same = report(
        command(false, "42")
            .arg("--possessions")
            .arg(save(&explicit)),
        0,
    );
    for field in [
        "trace",
        "input_digest",
        "checkpoint_digest",
        "usage",
        "car_arrivals",
    ] {
        assert_eq!(same[field], base[field]);
    }
    let unit = &base["usage"][0]["unit"];
    let mut adjacent = explicit.clone();
    let extension =
        json!({"id":18,"tracks":[unit],"window":{"start":300000,"end":330000},"work_ms":30000});
    adjacent["possessions"]
        .as_array_mut()
        .unwrap()
        .push(extension);
    let extra = report(
        command(false, "42")
            .arg("--possessions")
            .arg(save(&adjacent)),
        0,
    );
    let work = &extra["maintenance"];
    assert_eq!(work["summary"]["released"], 2);
    assert_eq!(work["summary"]["overruns"], 1);
    assert_eq!(work["summary"]["event_count"], 11);
    assert_eq!(
        work["events"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["id"] == 18)
            .unwrap()["units"],
        json!([unit])
    );
    let train = &base["usage"][0]["train"];
    let before = t(&base["usage"][0]["tick_ms"]);
    let after = extra["usage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["train"] == *train && r["unit"] == *unit)
        .unwrap();
    assert!(t(&after["tick_ms"]) >= before + 30000);
    adjacent["possessions"][1]["window"]["start"] = json!(299999);
    refused(
        command(false, "42")
            .arg("--possessions")
            .arg(save(&adjacent)),
        1,
        "Conflict",
    );
    eprintln!(
        "all versus reversed exact unit list, a second selected unit and one millisecond overlap"
    );
}

#[test]
fn malformed_programs_and_path_aliases_fail_before_publication() {
    for (name, change, expected) in [
        ("tracks", json!([]), "track units"),
        ("tracks", json!([1234567]), "track units"),
        ("tracks", json!([1, 1]), "track units"),
        ("tracks", json!([0]), "positive"),
        ("id", json!(0), "positive"),
        ("work_ms", json!(0), "positive"),
        ("work_ms", json!(u64::MAX), "time overflow"),
        ("track", json!(2), "unknown field"),
    ] {
        let mut program = input("replay-work.json");
        program["possessions"][0][name] = change;
        let failed = report(
            command(true, "42").arg("--possessions").arg(save(&program)),
            3,
        );
        assert_eq!(failed["successful_manifest"], false);
        assert_eq!(failed["checkpoints"], json!([]));
        assert!(
            failed["errors"][0]["error"]
                .as_str()
                .unwrap()
                .contains(expected),
            "{failed}"
        );
    }
    let copy = save(&input("replay-work.json"));
    for batch in [true, false] {
        refused(
            command(batch, "42")
                .arg("--possessions")
                .arg(&copy)
                .arg("--report")
                .arg(&copy),
            2,
            "different files",
        );
        refused(
            command(batch, "42")
                .arg("--possessions")
                .arg(&copy)
                .arg("--crew")
                .arg(&copy),
            2,
            "duplicates",
        );
    }
    let bytes = fs::read(root().join(WORK)).unwrap();
    let projection = 40 * 1_048_576 + 32 * bytes.len();
    let under = report(
        command(true, "42").args([
            "--possessions",
            WORK,
            "--working-bytes",
            &(projection - 1).to_string(),
        ]),
        4,
    );
    assert_eq!(under["runner_calls"], 0);
    let batch = report(command(true, "42").args(["--possessions", WORK]), 0);
    assert_eq!(
        batch["byte_accounts"]["world_working_projection"],
        projection
    );
    assert_eq!(
        batch["scenario"]["possessions"],
        json!(Digest::hash(&bytes))
    );
    let no_work = report(&mut guarded(true, "42"), 0);
    assert!(no_work["scenario"].get("possessions").is_none());
    let mut v3 = b"frr.physical-batch/source/v3\0".to_vec();
    v3.extend(17_u64.to_be_bytes());
    v3.extend(b"shortline-mini/v1");
    v3.extend(42_u64.to_be_bytes());
    for (_, name) in FILES {
        v3.push(1);
        v3.extend(Digest::hash(&fs::read(root().join(DIR).join(name)).unwrap()).to_bytes());
    }
    v3.extend(b"haulage");
    assert_eq!(no_work["worlds"][0]["input_root"], json!(Digest::hash(&v3)));
    let empty = report(
        guarded(true, "42")
            .arg("--possessions")
            .arg(save(&json!({"possessions":[]}))),
        0,
    );
    assert_ne!(
        no_work["worlds"][0]["input_root"],
        empty["worlds"][0]["input_root"]
    );
    assert_eq!(no_work["aggregate"], empty["aggregate"]);
    eprintln!(
        "wrong shapes, quantities, aliases, declared input bytes, prior v3 framing, empty schedule leaves movement unchanged"
    );
}
