//! Compare the viewer's input with actual run-physical reports and checkpoint cuts.
use frr_core::key::EventKey;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn scratch() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "sheet-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    dir
}
fn cli(seed: &str) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_xtask"));
    c.current_dir(root()).args([
        "run-physical",
        "--card",
        "shortline-mini/v1",
        "--seed",
        seed,
    ]);
    c
}
fn freight(work: bool) -> Command {
    let mut c = cli("42");
    c.args([
        "--operation",
        "haulage",
        "--freight",
        "fixtures/shortline/retimed-freight.json",
        "--crew",
        "fixtures/shortline/replay-crews.json",
        "--power",
        "fixtures/shortline/power-pool.json",
        "--equipment",
        "fixtures/shortline/replay-equipment.json",
        "--fuel",
        "fixtures/shortline/replay-fuel.json",
    ]);
    if work {
        c.args(["--possessions", "fixtures/shortline/replay-work.json"]);
    }
    c
}
fn invoke(c: &mut Command) -> Vec<u8> {
    let out = c.output().unwrap();
    assert!(
        out.status.success(),
        "{c:?} {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}
fn file(path: impl AsRef<Path>) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn export(c: &mut Command) -> (Value, Value) {
    let folder = scratch();
    let report = folder.join("report.json");
    let sheet = folder.join("sheet.json");
    let out = invoke(
        c.arg("--train-sheet")
            .arg(&sheet)
            .arg("--report")
            .arg(&report),
    );
    assert!(out.is_empty());
    let (sheet, report) = (file(sheet), file(report));
    check(&sheet, &report);
    (sheet, report)
}
fn event(k: &Value) -> EventKey {
    let mut wire = k.clone();
    wire["t"] = json!(k["t"].as_str().unwrap().parse::<i64>().unwrap());
    wire["oseq"] = json!(k["oseq"].as_str().unwrap().parse::<u64>().unwrap());
    serde_json::from_value(wire).unwrap()
}
fn check(sheet: &Value, report: &Value) {
    assert_eq!(sheet["schema"], "frr.train-sheet/v1");
    for name in [
        "card",
        "seed",
        "topology_digest",
        "input_digest",
        "trace",
        "checkpoint_digest",
        "status",
        "pending",
        "events",
    ] {
        assert_eq!(sheet[name], report[name], "{name}");
    }
    let rows = sheet["commits"].as_array().unwrap();
    assert_eq!(sheet["events"], rows.len());
    assert!(
        rows.windows(2)
            .all(|pair| event(&pair[0]["key"]) < event(&pair[1]["key"]))
    );
    assert_eq!(
        sheet["frontier"],
        rows.last().map_or(Value::Null, |row| row["key"].clone())
    );
    assert_eq!(
        report["frontier_tick_ms"],
        json!(rows.last().map(|row| event(&row["key"]).t.get()))
    );
    let mut usage = report["usage"].as_array().unwrap().iter();
    let mut stock = report["fuel"]["events"].as_array().into_iter().flatten();
    let mut stages = report["maintenance"]["events"]
        .as_array()
        .into_iter()
        .flatten();
    for row in rows {
        let key = event(&row["key"]);
        let act = &row["action"];
        if act["kind"] == "head_exit" {
            let u = usage.next().unwrap();
            assert_eq!(act["train"], u["train"]);
            assert_eq!(act["unit"], u["unit"]);
            assert_eq!(key.t.get(), u["tick_ms"]);
            let section = sheet["units"]
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["unit"] == u["unit"])
                .unwrap();
            assert_eq!(section["length_mm"], u["distance_mm"]);
        } else if act["kind"] == "work" {
            let e = stages.next().unwrap();
            assert_eq!(e["committed_by"], json!(key));
            assert_eq!(act["stage"], e["stage"]);
            assert_eq!(act["units"], e["units"]);
            assert_eq!(act["id"], e["id"].to_string());
        }
        for change in row["fuel"].as_array().unwrap() {
            let e = stock.next().unwrap();
            assert_eq!(e["committed_by"], json!(key));
            for f in [
                "kind",
                "millilitres",
                "locomotive",
                "unit",
                "pad",
                "notch",
                "ml_per_hour",
            ] {
                assert_eq!(e[f], change[f], "{f}");
            }
            if e["kind"] == "consumed" {
                assert_eq!(e["from_ms"].to_string(), change["from_ms"]);
                assert_eq!(e["to_ms"].to_string(), change["to_ms"]);
            }
        }
    }
    assert!(usage.next().is_none() && stock.next().is_none() && stages.next().is_none());
}

#[test]
fn replay_train_sheet_matches_actual_commits() {
    let (control, plain) = export(&mut freight(false));
    let (protected, full) = export(&mut freight(true));
    let ordinary: Value = serde_json::from_slice(&invoke(&mut freight(true))).unwrap();
    assert_eq!(ordinary, full, "sheet export changed normal execution");
    assert_eq!(plain["events"], 51);
    assert_eq!(full["events"], 57);
    assert_eq!(plain["totals"], full["totals"]);
    assert_eq!(control["units"], protected["units"]);
    assert_eq!(control["trains"], protected["trains"]);
    // Opt-in reproducible copy of what the two real binaries emitted for
    // packaging. The independent example comparison below never rewrites it.
    if std::env::args().any(|a| a == "--nocapture") {
        let bytes = serde_json::to_vec(&json!({"control":control,"protected":protected})).unwrap();
        for (n, chunk) in bytes.chunks(800).enumerate() {
            println!("FRR_SHEET_{n:04}={}", std::str::from_utf8(chunk).unwrap());
        }
    }
    let rows = protected["commits"].as_array().unwrap();
    assert_eq!(rows[0]["action"]["pick_up"], json!(["18", "19"]));
    assert_eq!(rows[0]["key"]["t"], "-1");
    assert_eq!(rows[9]["action"]["stage"], "overrun");
    assert_eq!(rows[11]["action"]["stage"], "released");
    assert_eq!(rows[12]["action"]["kind"], "enter");
    assert_eq!(rows[11]["key"]["t"], rows[12]["key"]["t"]);
    let meters = |s: &Value, empty: bool| {
        s["commits"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| {
                r["action"]["kind"] == "meter" && r["fuel"].as_array().unwrap().is_empty() == empty
            })
            .count()
    };
    assert_eq!(meters(&protected, true), 3);
    assert_eq!(meters(&control, false), 3);
    for kind in ["enter", "head_exit", "rear_clear"] {
        assert_eq!(
            rows.iter()
                .filter(|row| row["action"]["kind"] == kind)
                .count(),
            15
        );
    }
    for n in 0..=rows.len() {
        let checkpoint = scratch().join("snapshot");
        let (cut, _) = export(
            freight(true)
                .arg("--max-events")
                .arg(n.to_string())
                .arg("--checkpoint")
                .arg(&checkpoint),
        );
        assert_eq!(cut["pending"], rows.len() - n);
        assert_eq!(
            cut["commits"].as_array().unwrap(),
            &rows[..n],
            "future or missing event at {n}"
        );
        if matches!(n, 0 | 10 | 12 | 13 | 21 | 57) {
            let (resumed, result) = export(freight(true).arg("--resume").arg(checkpoint));
            assert_eq!(resumed, protected, "sheet changed on resume from {n}");
            assert_eq!(result, full);
        }
    }
    eprintln!(
        "58/58 cuts matched, 6/6 restores, 15 head exits, all stock rows and three idle meters. Trace {}",
        protected["trace"]
    );
}

#[test]
fn bundled_pair_matches_fresh_native_exports() {
    let shipped = file(root().join("fixtures/shortline/train-sheet-example.json"));
    assert_eq!(
        shipped,
        json!({"control":export(&mut freight(false)).0,"protected":export(&mut freight(true)).0})
    );
    eprintln!("both bundled sheets agree on every field with seed 42");
}

#[test]
fn unsigned_seed_is_lossless_without_optional_inputs() {
    let (sheet, _) = export(&mut cli("18446744073709551615"));
    assert_eq!(sheet["seed"], "18446744073709551615");
    assert_eq!(sheet["fuel_enabled"], false);
    assert!(
        sheet["commits"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["fuel"] == json!([]))
    );
    eprintln!("maximum u64 seed without fuel, crews or power");
}

fn reject(c: &mut Command, reason: &str) {
    let out = c.output().unwrap();
    let err = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.code(), Some(2), "{c:?} {err}");
    assert!(out.stdout.is_empty() && err.contains(reason), "{c:?} {err}");
    eprintln!("refused {}", err.lines().next().unwrap());
}

#[test]
fn refuses_sheet_aliases_before_writing_any_outputs() {
    let dir = scratch();
    let dest = dir.join("a");
    let saved = dir.join("b");
    let child = dir.join("child");
    fs::create_dir(&child).unwrap();
    for opt in ["--report", "--resume", "--checkpoint", "--train-sheet"] {
        let why = if opt == "--train-sheet" {
            "repeated"
        } else {
            "separate"
        };
        reject(
            cli("42")
                .arg(opt)
                .arg(&dest)
                .arg("--train-sheet")
                .arg(child.join("../a")),
            why,
        );
        assert!(!dest.exists());
    }
    fs::write(&dest, b"keep").unwrap();
    fs::hard_link(&dest, &saved).unwrap();
    for flag in [
        "--crew",
        "--fuel",
        "--equipment",
        "--power",
        "--freight",
        "--possessions",
    ] {
        let mut c = cli("42");
        if flag == "--fuel" || flag == "--power" {
            c.args(["--freight", "fixtures/shortline/retimed-freight.json"]);
        }
        if flag == "--fuel" {
            c.args(["--power", "fixtures/shortline/power-pool.json"]);
        }
        reject(
            c.arg(flag).arg(&saved).arg("--train-sheet").arg(&dest),
            "different files",
        );
    }
    assert_eq!(fs::read(dest).unwrap(), b"keep");
    assert_eq!(fs::read(saved).unwrap(), b"keep");
}
