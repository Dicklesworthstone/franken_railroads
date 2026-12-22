//! BDX-0104. Execute the physical CLI. Compare its report, sheet and retained
//! checkpoints with an independent count of committed work and integer cents.
use frr_core::{Digest, key::EventKey};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

const CARD: &str = "fixtures/shortline/replay-crews.json";
const PAY: &str = "fixtures/shortline/replay-crew-pay.json";
const WORK: &str = "fixtures/shortline/replay-work.json";
const STAGES: [&str; 4] = [
    "other_mandatory_service",
    "operating",
    "securement",
    "administrative_handover",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn scratch() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "physical-duties-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    dir
}

fn file(path: impl AsRef<Path>) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn input(v: &Value) -> PathBuf {
    let path = scratch().join("input.json");
    // Same byte pin as jq -cS, including its newline.
    writeln!(File::create_new(&path).unwrap(), "{v}").unwrap();
    path
}

fn card() -> Value {
    let mut card = file(root().join(CARD));
    card["execute_duties"] = json!(true);
    card
}

fn base(batch: bool, seed: &str) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_xtask"));
    cmd.current_dir(root()).args([
        if batch {
            "run-physical-batch"
        } else {
            "run-physical"
        },
        "--card",
        "shortline-mini/v1",
        if batch { "--seeds" } else { "--seed" },
        seed,
    ]);
    cmd
}

fn meet(batch: bool, seed: &str, roster: &Path, pay: Option<&Path>, work: bool) -> Command {
    let mut cmd = base(batch, seed);
    cmd.args([
        "--operation",
        "haulage",
        "--freight",
        "fixtures/shortline/retimed-freight.json",
        "--equipment",
        "fixtures/shortline/replay-equipment.json",
        "--power",
        "fixtures/shortline/power-pool.json",
        "--fuel",
        "fixtures/shortline/replay-fuel.json",
        "--crew",
    ])
    .arg(roster);
    if let Some(p) = pay {
        cmd.arg("--crew-pay").arg(p);
    }
    if work {
        cmd.args(["--possessions", WORK]);
    }
    cmd
}

fn run(cmd: &mut Command, code: i32) -> Value {
    let out = cmd.output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(code),
        "{cmd:?} {}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

fn refuse(cmd: &mut Command, code: i32, why: &str) {
    let out = cmd.output().unwrap();
    let err = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.code(), Some(code), "{cmd:?} {err}");
    assert!(
        out.stdout.is_empty() && err.contains(why),
        "{cmd:?} expected {why}, got {err}"
    );
    eprintln!("refused {}", err.lines().next().unwrap());
}

fn export(cmd: &mut Command) -> (Value, Value) {
    let path = scratch().join("sheet.json");
    let report = run(cmd.arg("--train-sheet").arg(&path), 0);
    let sheet = file(path);
    for key in [
        "input_digest",
        "trace",
        "checkpoint_digest",
        "seed",
        "pending",
        "events",
        "status",
    ] {
        assert_eq!(report[key], sheet[key], "{key}");
    }
    (report, sheet)
}

fn rows(v: &Value) -> &[Value] {
    v.as_array().unwrap()
}
fn number(v: &Value) -> i64 {
    v.as_i64().unwrap()
}
fn decimal(v: &Value) -> i64 {
    v.as_str().unwrap().parse().unwrap()
}
fn key(k: &Value) -> Value {
    let mut wire = k.clone();
    wire["t"] = json!(decimal(&k["t"]));
    wire["oseq"] = json!(decimal(&k["oseq"]));
    wire
}

// Test the native event prefix, including the boundary between events with
// equal clock time. The journals, pending list and release rows must agree
// without inspecting a single scheduled end time.
fn cut_matches(report: &Value, sheet: &Value) {
    let actual = &report["crew"]["actual"];
    let summary = &actual["summary"];
    let pricing = &actual["pricing"];
    let pay = &summary["pay"];
    let events = rows(&sheet["commits"]);
    assert_eq!(sheet["schema"], "frr.train-sheet/v2");
    assert_eq!(
        sheet["crew_card_digest"],
        report["crew"]["plan"]["card_digest"]
    );
    assert_eq!(sheet["crew_pay"]["digest"], pay["rates_digest"]);
    assert_eq!(summary["operating_carrier"], 1);
    assert_eq!(summary["expected"], 4);
    assert_eq!(
        sheet["frontier"],
        events.last().map_or(Value::Null, |r| r["key"].clone())
    );
    assert_eq!(
        summary["as_of"],
        events.last().map_or(Value::Null, |r| key(&r["key"]))
    );
    let mut times = [0_i64; 4];
    let mut employees = 0;
    let mut released = 0;
    let mut known = 0_i64;
    let mut checks = 0;
    let mut last = None;
    for e in events {
        let k: EventKey = serde_json::from_value(key(&e["key"])).unwrap();
        assert!(last.is_none_or(|p| p < k));
        last = Some(k);
        if e["action"]["kind"] == "crew" {
            let a = &e["action"];
            assert_eq!(e["key"]["phase"], 6);
            assert_eq!(a["train"], e["key"]["target"]);
            assert_eq!(
                a["checks"],
                json!({"count":2,"with_violation":0,"incomplete":0})
            );
            if a["stage"] == "other_mandatory_service" {
                employees += 2;
            }
            if a["stage"] == "released" {
                released += 2;
                assert_eq!(rows(&a["pay"]).len(), 2);
            } else {
                assert_eq!(a["pay"], json!([]));
            }
            checks += employees;
        }
    }
    assert_eq!(summary["reported"], employees);
    assert_eq!(summary["released"], released);
    assert_eq!(summary["open"], employees - released);
    assert_eq!(summary["unreported"], 4 - employees);
    assert_eq!(summary["transition_checks"], checks);
    assert_eq!(rows(&actual["transition_audits"]).len(), checks as usize);
    for audit in rows(&actual["transition_audits"]) {
        assert!(
            events
                .iter()
                .any(|e| e["action"]["kind"] == "crew" && key(&e["key"]) == audit["checked_by"])
        );
    }
    assert_eq!(rows(&actual["journals"]).len(), employees as usize);
    for journal in rows(&actual["journals"]) {
        let changes: Vec<_> = events
            .iter()
            .filter(|e| e["action"]["kind"] == "crew" && e["action"]["train"] == journal["train"])
            .collect();
        let first = changes[0];
        let latest = changes.last().unwrap();
        let done = latest["action"]["stage"] == "released";
        assert_eq!(journal["reported_by"], key(&first["key"]));
        assert_eq!(
            journal["released_by"],
            if done {
                key(&latest["key"])
            } else {
                Value::Null
            }
        );
        assert_eq!(rows(&journal["closed"]).len(), changes.len() - 1);
        let raw = u64::from_str_radix(journal["employee"].as_str().unwrap(), 16).unwrap();
        assert_eq!(raw >> 48, 0x0800, "employee kind and zero reserved byte");
        let emp = raw & ((1_u64 << 48) - 1);
        let (start, rates) = match emp {
            101 | 201 => (300, [5400, 7200, 6000, 4800]),
            102 | 202 => (200, [4200, 5400, 5400, 3600]),
            _ => panic!("unexpected employee {emp}"),
        };
        let mut amounts = json!({"start":start.to_string()});
        let mut cost = start;
        for (i, c) in rows(&journal["closed"]).iter().enumerate() {
            let start = &changes[i]["key"];
            let end = &changes[i + 1]["key"];
            assert_eq!(c["opened_by"], key(start));
            assert_eq!(c["closed_by"], key(end));
            assert_eq!(c["record"]["activity"], STAGES[i]);
            assert_eq!(changes[i]["action"]["stage"], STAGES[i]);
            assert_eq!(c["record"]["from"], decimal(&start["t"]));
            assert_eq!(c["record"]["to"], decimal(&end["t"]));
            let ms = decimal(&end["t"]) - decimal(&start["t"]);
            assert!(ms > 0);
            times[i] += ms;
            let product = ms * rates[i];
            let (q, r) = (product / 3_600_000, product % 3_600_000);
            let cents = q + i64::from(r > 1_800_000 || r == 1_800_000 && q % 2 == 1);
            cost += cents;
            amounts[format!("activity:{}", STAGES[i])] = json!(cents.to_string());
        }
        let pending = rows(&pricing["pending"])
            .iter()
            .filter(|p| p["employee"] == journal["employee"])
            .count();
        assert_eq!(pending, usize::from(!done));
        let charges: Vec<_> = rows(&pricing["charges"])
            .iter()
            .filter(|c| c["duty"]["employee"] == journal["employee"])
            .collect();
        if done {
            known += cost;
            assert!(journal["open"].is_null());
            assert_eq!(changes.len(), 5);
            assert_eq!(charges.len(), 5);
            for c in charges {
                assert_eq!(c["earned_by"], journal["released_by"]);
                assert_eq!(c["duty"]["train"], journal["train"]);
                assert_eq!(c["cents"].to_string(), amounts[c["kind"].as_str().unwrap()]);
            }
            let employee = emp.to_string();
            let item = rows(&latest["action"]["pay"])
                .iter()
                .find(|p| p["employee"] == employee)
                .unwrap();
            assert_eq!(item["cost_cents"], cost.to_string());
            assert_eq!(item["components"], amounts);
        } else {
            assert!(charges.is_empty());
            assert_eq!(
                journal["open"],
                json!({
                    "activity":STAGES[changes.len()-1],"from":decimal(&latest["key"]["t"]),
                    "opened_by":key(&latest["key"])
                })
            );
        }
    }
    for (i, stage) in STAGES.iter().enumerate() {
        assert_eq!(
            summary["closed_ms_by_activity"][*stage],
            times[i].to_string()
        );
    }
    assert_eq!(
        summary["closed_employee_ms"],
        times.iter().sum::<i64>().to_string()
    );
    assert_eq!(pay["known_component_cents"], known.to_string());
    assert_eq!(
        pay["complete_cost_cents"],
        json!((released == 4).then(|| known.to_string()))
    );
    assert_eq!(pay["pricing_gaps"], 0);
    assert_eq!(pay["pending_duties"], employees - released);
    assert_eq!(pay["components"], released * 5);
}

fn matches_serial(row: &Value, serial: &Value) {
    let physical = &row["physical"];
    for key in [
        "seed",
        "topology_digest",
        "trace",
        "checkpoint_digest",
        "events",
        "input_digest",
        "pending",
        "frontier_tick_ms",
        "totals",
    ] {
        assert_eq!(
            physical[key], serial[key],
            "{key} mismatch for {}",
            serial["seed"]
        );
    }
    let crew = &physical["crew_duties"];
    assert_eq!(crew, &serial["crew"]["actual"]["summary"]);
    assert!(serde_json::to_vec(crew).unwrap().len() < 2048);
    assert_eq!(physical["fuel"], serial["fuel"]["summary"]);
    assert_eq!(physical["maintenance"], serial["maintenance"]["summary"]);
}

fn emit(pair: &Value) {
    // Allow capture from a remote worker without writing into the checkout.
    if std::env::args().any(|a| a == "--nocapture") {
        let bytes = serde_json::to_vec(pair).unwrap();
        println!(
            "FRR_CREW_BYTES={} DIGEST={}",
            bytes.len(),
            json!(Digest::hash(&bytes))
        );
        for (n, chunk) in bytes.chunks(800).enumerate() {
            println!("FRR_CREW_{n:04}={}", std::str::from_utf8(chunk).unwrap());
        }
    }
}

#[test]
fn committed_duties_explain_the_wait_across_every_protected_cut() {
    let roster = input(&card());
    let meet = |batch, seed, work| meet(batch, seed, &roster, Some(Path::new(PAY)), work);
    let mut pair = Value::Null;
    let mut verified = 0;
    let mut restores = 0;
    let batch = run(
        meet(true, "42,7", true).args([
            "--max-events",
            "1000",
            "--slice-events",
            "3",
            "--compute",
            "scoped-cpu",
            "--workers",
            "2",
        ]),
        0,
    );
    assert_eq!(batch["successful_manifest"], true);
    assert_eq!(rows(&batch["worlds"]).len(), 2);
    assert_eq!(
        batch["scenario"]["crew_pay"],
        json!(Digest::hash(&fs::read(root().join(PAY)).unwrap()))
    );
    for (i, seed) in ["7", "42"].into_iter().enumerate() {
        let (plain, control) = export(&mut meet(false, seed, false));
        let (full, protected) = export(&mut meet(false, seed, true));
        cut_matches(&plain, &control);
        cut_matches(&full, &protected);
        matches_serial(&batch["worlds"][i], &full);
        matches_serial(&batch["checkpoints"][i], &full);
        assert_eq!(
            plain["fuel"]["summary"]["consumed_ml"],
            full["fuel"]["summary"]["consumed_ml"]
        );
        assert_eq!(plain["totals"], full["totals"]);
        let before = &plain["crew"]["actual"]["summary"];
        let after = &full["crew"]["actual"]["summary"];
        assert_eq!(after["pay"]["rates_digest"], batch["scenario"]["crew_pay"]);
        let cost = |summary: &Value| decimal(&summary["pay"]["complete_cost_cents"]);
        let time = |summary: &Value| decimal(&summary["closed_employee_ms"]);
        let holds: i64 = rows(&full["maintenance"]["summary"]["plan"]["trains"])
            .iter()
            .map(|train| number(&train["hold_ms"]))
            .sum();
        assert_eq!(time(after) - time(before), 2 * holds);
        for activity in &STAGES[1..] {
            assert_eq!(
                after["closed_ms_by_activity"][*activity],
                before["closed_ms_by_activity"][*activity]
            );
        }
        assert_eq!(after["transition_checks"], 38);
        eprintln!(
            "seed {seed}, control / protected: {} / {} employee-ms, {} / {} cents, both {} mL, traces {} / {}",
            time(before),
            time(after),
            cost(before),
            cost(after),
            full["fuel"]["summary"]["consumed_ml"],
            plain["trace"],
            full["trace"]
        );
        if seed != "42" {
            continue;
        }
        assert_eq!(plain["events"], 61);
        assert_eq!(full["events"], 67);
        assert_eq!(holds, 600_000);
        assert_eq!(time(after) - time(before), 1_200_000);
        assert_eq!(cost(after) - cost(before), 1600);
        assert_eq!(full["fuel"]["summary"]["consumed_ml"], "339285");
        pair = json!({"control":control,"protected":protected});
        emit(&pair);
        let events = rows(&protected["commits"]);
        for n in 0..=events.len() {
            let path = scratch().join("saved");
            let (paused, sheet) = export(
                meet(false, seed, true)
                    .arg("--max-events")
                    .arg(n.to_string())
                    .arg("--checkpoint")
                    .arg(&path),
            );
            assert_eq!(rows(&sheet["commits"]), &events[..n], "cut {n}");
            assert_eq!(sheet["pending"], events.len() - n);
            assert_eq!(paused["crew"]["plan"], full["crew"]["plan"]);
            cut_matches(&paused, &sheet);
            verified += 1;
            let stage = |e: &Value| e["action"]["kind"] == "crew";
            // Restore from both sides of every transition, including
            // same-tick movement, interior cuts, and the last release.
            if (n > 0 && stage(&events[n - 1])) || events.get(n).is_some_and(stage) || n == 12 {
                let (resumed, replayed) = export(meet(false, seed, true).arg("--resume").arg(path));
                assert_eq!(resumed, full, "report resumed from {n}");
                assert_eq!(replayed, protected, "sheet resumed from {n}");
                restores += 1;
            }
        }
    }
    assert!(pair.is_object());
    assert_eq!(verified, 68);
    assert!(restores >= 11);
    eprintln!(
        "checked all {verified} protected cuts and {restores} restores, both seeds and retained batch worlds"
    );
}

#[test]
fn bundled_duties_match_native_and_guard_only_still_exports_v1() {
    let roster = input(&card());
    let current = file(root().join("fixtures/shortline/crew-sheet-example.json"));
    let legacy = file(root().join("fixtures/shortline/train-sheet-example.json"));
    for (work, name) in [(false, "control"), (true, "protected")] {
        let (old, sheet) = export(&mut meet(false, "42", Path::new(CARD), None, work));
        assert_eq!(sheet, legacy[name]);
        assert!(old["crew"].get("actual").is_none());
        let (report, sheet) = export(&mut meet(false, "42", &roster, Some(Path::new(PAY)), work));
        assert_eq!(sheet, current[name]);
        assert_eq!(number(&old["events"]) + 10, number(&report["events"]));
        assert_eq!(old["crew"]["coverage"], report["crew"]["plan"]["coverage"]);
        assert_ne!(old["input_digest"], report["input_digest"]);
        eprintln!(
            "{name}: legacy {} keys and executed {} keys match their bundled exports",
            old["events"], report["events"]
        );
    }
}

#[test]
fn release_reprices_the_same_checkpoint_without_inventing_money() {
    let roster = input(&card());
    let cmd = || meet(false, "42", &roster, None, true);
    let saved = scratch().join("complete");
    let (initial, sheet) = export(cmd().arg("--checkpoint").arg(&saved));
    assert!(initial["crew"]["actual"]["summary"]["pay"].is_null());
    assert!(initial["crew"]["actual"]["pricing"].is_null());
    assert!(sheet["crew_pay"].is_null());
    let reprice = |path: &Path| {
        let (report, s) = export(
            cmd()
                .arg("--crew-pay")
                .arg(path)
                .arg("--resume")
                .arg(&saved),
        );
        for k in [
            "checkpoint_digest",
            "trace",
            "events",
            "input_digest",
            "totals",
            "fuel",
            "usage",
        ] {
            assert_eq!(report[k], initial[k], "{k} changed on reprice");
        }
        for k in ["journals", "transition_audits"] {
            assert_eq!(report["crew"]["actual"][k], initial["crew"]["actual"][k]);
        }
        assert_eq!(
            s["crew_pay"]["digest"],
            json!(Digest::hash(&fs::read(root().join(path)).unwrap()))
        );
        (report["crew"]["actual"].clone(), s)
    };
    let rates = file(root().join(PAY));
    let (normal, _) = reprice(Path::new(PAY));
    let mut edited = rates.clone();
    edited["rates"][0]["id"] = json!("Overnight engineer");
    edited["rates"][0]["start_cents"] = json!(305);
    let edited = input(&edited);
    let (new, _) = reprice(&edited);
    let cost = |v: &Value| decimal(&v["summary"]["pay"]["complete_cost_cents"]);
    assert_eq!(cost(&new), cost(&normal) + 5);
    let mut gap = rates.clone();
    gap["rates"].as_array_mut().unwrap().pop();
    gap["rates"][0]["id"] = json!("independent");
    gap["rates"][0]["activities"].as_array_mut().unwrap().pop();
    gap["rates"][1]["start_cents"] = json!(u64::MAX);
    let (partial, s) = reprice(&input(&gap));
    let reasons = rows(&partial["pricing"]["gaps"])
        .iter()
        .map(|g| g["reason"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        reasons,
        ["missing_activity_rate", "overflow", "missing_rate"]
    );
    assert_eq!(partial["summary"]["pay"]["pending_duties"], 0);
    assert_eq!(partial["summary"]["pay"]["pricing_gaps"], 3);
    assert!(partial["summary"]["pay"]["complete_cost_cents"].is_null());
    assert!(decimal(&partial["summary"]["pay"]["known_component_cents"]) > 0);
    assert_eq!(
        rows(&s["commits"])
            .iter()
            .flat_map(|e| e["action"]["pay"].as_array().into_iter().flatten())
            .filter(|p| p["cost_cents"].is_null())
            .count(),
        3
    );
    let mut free = rates;
    for r in free["rates"].as_array_mut().unwrap() {
        r["start_cents"] = json!(0);
        for a in r["activities"].as_array_mut().unwrap() {
            a["cents_per_hour"] = json!(0);
        }
    }
    let (zero, _) = reprice(&input(&free));
    assert_eq!(cost(&zero), 0);
    assert_eq!(
        zero["pricing"],
        json!({"charges":[],"gaps":[],"pending":[]})
    );
    eprintln!(
        "release reprice +5 cents, then 3 independent gaps, then explicit $0.00 on the same checkpoint"
    );
}

#[test]
fn batch_pins_rate_bytes_and_preserves_the_exact_pause() {
    let roster = input(&card());
    let batch = |p: &Path, mode: &str| {
        run(
            meet(true, "42,7", &roster, Some(p), true).args([
                "--compute",
                mode,
                "--slice-events",
                "4",
                "--max-events",
                "1000",
            ]),
            0,
        )
    };
    let original = batch(Path::new(PAY), "drained");
    let equivalent = batch(Path::new(PAY), "scoped-cpu");
    let changed = batch(&input(&file(root().join(PAY))), "drained");
    assert_ne!(
        original["scenario"]["crew_pay"],
        changed["scenario"]["crew_pay"]
    );
    assert_ne!(original["aggregate"], changed["aggregate"]);
    assert_eq!(original["aggregate"], equivalent["aggregate"]);
    for i in 0..2 {
        let a = &original["worlds"][i];
        let b = &changed["worlds"][i];
        assert_ne!(a["input_root"], b["input_root"]);
        assert_eq!(
            a["physical"]["checkpoint_digest"],
            b["physical"]["checkpoint_digest"]
        );
        assert_eq!(
            a["physical"]["crew_duties"]["pay"]["complete_cost_cents"],
            b["physical"]["crew_duties"]["pay"]["complete_cost_cents"]
        );
        assert_eq!(a["physical"], equivalent["worlds"][i]["physical"]);
    }
    for n in ["1", "12", "15", "16", "66"] {
        let dir = scratch();
        let cut = run(
            meet(true, "42", &roster, Some(Path::new(PAY)), true)
                .args(["--max-events", n, "--slice-events", "2", "--checkpoint-dir"])
                .arg(&dir),
            4,
        );
        let serial = || meet(false, "42", &roster, Some(Path::new(PAY)), true);
        let paused = run(serial().args(["--max-events", n]), 0);
        matches_serial(&cut["checkpoints"][0], &paused);
        let restored = run(
            serial().arg("--resume").arg(dir.join("seed-42.checkpoint")),
            0,
        );
        matches_serial(&original["worlds"][1], &restored);
        assert!(cut["aggregate"].is_null());
    }
    eprintln!("2 seeds, both executors, byte-only repricing, 5 paused batch checkpoints restored");
}

#[test]
fn refused_entry_keeps_only_the_last_safe_duty_cut() {
    let mut c = card();
    let mut truth = c["roster"].clone();
    truth["employees"][0]["mark_off"] = json!([{"start":-86_400_000,"end":86_400_000}]);
    c["actual_roster"] = truth;
    let path = input(&c);
    let cmd = |batch| meet(batch, "42", &path, Some(Path::new(PAY)), true);
    let dir = scratch();
    let result = run(
        cmd(true)
            .args([
                "--slice-events",
                "1",
                "--max-events",
                "100",
                "--checkpoint-dir",
            ])
            .arg(&dir),
        3,
    );
    assert_eq!(result["status"], "failed");
    assert!(result["aggregate"].is_null());
    assert_eq!(result["worlds"], json!([]));
    assert!(
        result["errors"][0]["error"]
            .as_str()
            .unwrap()
            .contains("crew entry")
    );
    let checkpoint = dir.join("seed-42.checkpoint");
    let bytes = fs::read(&checkpoint).unwrap();
    let paused = run(cmd(false).args(["--max-events", "14"]), 0);
    matches_serial(&result["checkpoints"][0], &paused);
    assert_eq!(paused["crew"]["actual"]["summary"]["open"], 4);
    assert_eq!(
        paused["crew"]["actual"]["summary"]["closed_employee_ms"],
        "0"
    );
    assert_eq!(paused["crew"]["actual"]["pricing"]["charges"], json!([]));
    assert!(paused["crew"]["actual"]["summary"]["pay"]["complete_cost_cents"].is_null());
    for resume in [false, true] {
        let mut c = cmd(false);
        if resume {
            c.arg("--resume").arg(&checkpoint);
        }
        let out = dir.join(format!("sheet-{resume}.json"));
        refuse(c.arg("--train-sheet").arg(&out), 1, "crew entry");
        assert!(!out.exists());
    }
    assert_eq!(fs::read(checkpoint).unwrap(), bytes);
    eprintln!(
        "4 open employees at work release, fresh and restored entry both refused, previous checkpoint unchanged"
    );
}

#[test]
fn repricing_cannot_replace_its_resume_cut_or_publish_a_partial_sheet() {
    let roster = input(&card());
    let cmd = || meet(false, "42", &roster, Some(Path::new(PAY)), true);
    let dir = scratch();
    let saved = dir.join("before-operating");
    let alias = dir.join("same-inode");
    let sheet = dir.join("sheet.json");
    let next = dir.join("after-operating");
    let paused = run(
        cmd()
            .args(["--max-events", "16", "--checkpoint"])
            .arg(&saved),
        0,
    );
    let bytes = fs::read(&saved).unwrap();
    fs::hard_link(&saved, &alias).unwrap();
    for flag in ["--report", "--checkpoint"] {
        for output in [&saved, &alias] {
            refuse(
                cmd()
                    .arg("--resume")
                    .arg(&saved)
                    .arg(flag)
                    .arg(output)
                    .arg("--train-sheet")
                    .arg(&sheet),
                2,
                "resume input",
            );
            assert!(!sheet.exists());
            assert_eq!(fs::read(output).unwrap(), bytes);
        }
    }
    let advanced = run(
        cmd()
            .arg("--resume")
            .arg(&saved)
            .args(["--max-events", "1", "--checkpoint"])
            .arg(&next)
            .arg("--train-sheet")
            .arg(&sheet),
        0,
    );
    assert_eq!(paused["events"], 16);
    assert_eq!(advanced["events"], 17);
    assert_eq!(advanced["frontier_tick_ms"], paused["frontier_tick_ms"]);
    assert_ne!(advanced["checkpoint_digest"], paused["checkpoint_digest"]);
    cut_matches(&advanced, &file(&sheet));
    assert_eq!(fs::read(&saved).unwrap(), bytes);
    assert_eq!(run(cmd().arg("--resume").arg(next), 0), run(&mut cmd(), 0));
    eprintln!("4 resume collisions refused before publication, distinct same-tick cut replayed");
}

#[test]
fn changed_assignment_or_corrupt_prefix_never_publishes_a_duty() {
    let mut c = card();
    let original = input(&c);
    let path = scratch().join("saved");
    let cmd = |roster: &Path| meet(false, "42", roster, None, true);
    let report = run(
        cmd(&original)
            .args(["--max-events", "17", "--checkpoint"])
            .arg(&path),
        0,
    );
    assert_eq!(report["events"], 17);
    let mut bytes = fs::read(&path).unwrap();
    bytes[0] ^= 1;
    let broken = scratch().join("bad");
    fs::write(&broken, &bytes).unwrap();
    c["version"] = json!(2);
    let changed = input(&c);
    for (roster, snapshot) in [
        (&original, &broken),
        (&changed, &path),
        (&root().join(CARD), &path),
    ] {
        let out = scratch().join("never");
        refuse(
            cmd(roster)
                .arg("--resume")
                .arg(snapshot)
                .arg("--train-sheet")
                .arg(&out),
            1,
            "physical movement replay",
        );
        assert!(!out.exists());
    }
    eprintln!("corrupt checkpoint, changed version and duty execution downgrade all refused");
}

#[test]
fn due_alarm_is_a_commit_inside_an_open_activity() {
    let mut c = card();
    c["roster"]["regimes"][0]["rolling"]["max_duty_ms"] = json!(20_000_000);
    let mut truth = c["roster"].clone();
    // Previous work leaves 100 s of rolling allowance. The proposed roster
    // lacks it. The independent alarm fires 1 ms after the allowance expires.
    truth["employees"][0]["history"] = json!({
        "basis":"declared_rested","from_ms":-31_600_000,"through_ms":-4_500_000,
        "records":[
            {"from":-31_600_000,"to":-11_700_000,"activity":"other_mandatory_service"},
            {"from":-11_700_000,"to":-4_500_000,"activity":"rest"}
        ]
    });
    c["actual_roster"] = truth;
    let roster = input(&c);
    let cmd = || meet(false, "42", &roster, Some(Path::new(PAY)), true);
    let saved = scratch().join("before-due");
    let (before, _) = export(
        cmd()
            .args(["--max-events", "2", "--checkpoint"])
            .arg(&saved),
    );
    let (after, sheet) = export(cmd().args(["--max-events", "3"]));
    let resumed = export(cmd().args(["--max-events", "1", "--resume"]).arg(&saved));
    assert_eq!(resumed, (after.clone(), sheet.clone()));
    let alarm = &sheet["commits"][2];
    assert_eq!(alarm["action"]["stage"], "audit");
    assert_eq!(alarm["key"]["t"], "-799999");
    assert_eq!(alarm["action"]["checks"]["with_violation"], 1);
    assert_eq!(alarm["action"]["pay"], json!([]));
    let actual = &after["crew"]["actual"];
    assert_eq!(actual["journals"], before["crew"]["actual"]["journals"]);
    assert_eq!(actual["summary"]["closed_employee_ms"], "0");
    assert_eq!(actual["summary"]["pay"]["pending_duties"], 4);
    assert_eq!(actual["summary"]["pay"]["known_component_cents"], "0");
    assert!(actual["summary"]["pay"]["complete_cost_cents"].is_null());
    let bytes = fs::read(&saved).unwrap();
    for restore in [false, true] {
        let mut run = cmd();
        if restore {
            run.arg("--resume").arg(&saved);
        }
        let out = scratch().join("after-alarm.json");
        refuse(run.arg("--train-sheet").arg(&out), 1, "RollingDuty");
        assert!(!out.exists());
        assert_eq!(fs::read(&saved).unwrap(), bytes);
    }
    eprintln!("alarm kept preparation open and unpaid, fresh and restored entry both refused");
}

#[test]
fn rate_files_require_executed_crews_safe_inputs_and_unambiguous_pins() {
    let roster = input(&card());
    let dir = scratch();
    let hard = dir.join("also-rates");
    let rates = dir.join("rates");
    let big = dir.join("oversize");
    fs::copy(root().join(PAY), &rates).unwrap();
    fs::hard_link(&rates, &hard).unwrap();
    File::create_new(&big)
        .unwrap()
        .set_len((1 << 20) + 1)
        .unwrap();
    let mut mismatched = file(root().join(PAY));
    mismatched["rates"][2]["employee"] = json!(999);
    mismatched["rates"][2]["start_cents"] = json!(1);
    let conflict = input(&mismatched);
    let mut duplicate = file(root().join(PAY));
    duplicate["rates"][2]["employee"] = json!(102);
    let duplicate = input(&duplicate);
    for batch in [false, true] {
        let cmd = |path: &Path| meet(batch, "42", &roster, Some(path), true);
        let code = if batch { 3 } else { 1 };
        refuse(
            base(batch, "42").args(["--crew-pay", PAY]),
            2,
            "requires --crew",
        );
        refuse(cmd(&rates).arg("--report").arg(&hard), 2, "different files");
        refuse(
            base(batch, "42")
                .arg("--crew")
                .arg(&hard)
                .arg("--crew-pay")
                .arg(&rates),
            2,
            "duplicates",
        );
        refuse(cmd(&rates).args(["--crew-pay", PAY]), 2, "repeated");
        refuse(&mut cmd(&dir), code, "regular file");
        refuse(&mut cmd(&big), code, "exceeds");
        refuse(&mut cmd(&conflict), code, "ConflictingRateIdentity");
        refuse(&mut cmd(&duplicate), code, "ConflictingRate");
        #[cfg(unix)]
        {
            let link = dir.join(format!("link-{batch}"));
            std::os::unix::fs::symlink(&rates, &link).unwrap();
            refuse(&mut cmd(&link), code, "regular file");
        }
    }
    for flag in ["--train-sheet", "--checkpoint", "--resume"] {
        refuse(
            meet(false, "42", &roster, Some(&rates), true)
                .arg(flag)
                .arg(&hard),
            2,
            if flag == "--resume" {
                "duplicates"
            } else {
                "different files"
            },
        );
    }
    let legacy = |batch| meet(batch, "42", Path::new(CARD), Some(Path::new(PAY)), true);
    refuse(&mut legacy(false), 1, "execute_duties");
    let denied = run(&mut legacy(true), 3);
    assert!(
        denied["errors"][0]["error"]
            .as_str()
            .unwrap()
            .contains("execute_duties")
    );
    assert_eq!(denied["checkpoints"], json!([]));
    assert_eq!(
        fs::read(rates).unwrap(),
        fs::read(root().join(PAY)).unwrap()
    );
    eprintln!(
        "input aliases, output collisions, unsafe cards, unused identity conflicts and guard-only pricing denied"
    );
}
