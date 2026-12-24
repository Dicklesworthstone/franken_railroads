//! Compare the public traffic query with a separate count of the actual
//! train-sheet events. No planned passage time enters these expectations.
use serde_json::Value;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

const MINI: &str = "shortline-mini/v1";
const DAY: i64 = 86_400_000;

fn command(card: &str, seed: &str) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_xtask"));
    c.current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .args(["run-physical", "--card", card, "--seed", seed]);
    c
}

fn scratch() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "traffic-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&path).unwrap();
    path
}

fn run(c: &mut Command) -> Value {
    let output = c.output().unwrap();
    assert!(
        output.status.success(),
        "{c:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn query(c: &mut Command, bounds: &[i64]) -> (Value, Value) {
    let path = scratch().join("sheet.json");
    c.arg("--train-sheet").arg(&path);
    for pair in bounds.windows(2) {
        c.arg("--traffic-window")
            .arg(format!("{}..{}", pair[0], pair[1]));
    }
    let report = run(c);
    let sheet = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    check(&report, &sheet, bounds);
    (report, sheet)
}

fn n(v: &Value) -> u128 {
    v.as_str().unwrap().parse().unwrap()
}

fn time(event: &Value) -> i64 {
    event["key"]["t"].as_str().unwrap().parse().unwrap()
}

fn check(report: &Value, sheet: &Value, bounds: &[i64]) {
    let traffic = &report["traffic"];
    let units = sheet["units"].as_array().unwrap();
    let commits = sheet["commits"].as_array().unwrap();
    let cut = report["frontier_tick_ms"].as_i64().unwrap();
    let usage = report["usage"].as_array().unwrap();
    let windows = traffic["windows"].as_array().unwrap();
    assert_eq!(windows.len(), bounds.len() - 1);
    assert_eq!(
        n(&traffic["track_length_mm"]),
        units.iter().map(|u| n(&u["length_mm"])).sum::<u128>()
    );
    let mut total = 0;
    for (w, pair) in windows.iter().zip(bounds.windows(2)) {
        let (a, b) = (pair[0], pair[1]);
        assert_eq!(w["start_ms"], a);
        assert_eq!(w["end_ms"], b);
        let rows = w["spans"].as_array().unwrap();
        assert_eq!(rows.len(), units.len());
        let mut links = BTreeSet::new();
        let mut time_sum = 0_u128;
        let mut distance_sum = 0;
        for unit in units {
            let row = rows.iter().find(|r| r["unit"] == unit["unit"]).unwrap();
            assert!(links.insert(row["link"].as_str().unwrap()));
            assert_eq!(row["length_mm"], unit["length_mm"]);
            let mut occupied = 0;
            let mut gross = 0;
            let mut entries = 0;
            // Every track is exclusive. Integrate from each entry to
            // the next rear clear, clipping to this window and cut.
            for (i, e) in commits.iter().enumerate() {
                let act = &e["action"];
                if act["kind"] != "enter" || act["unit"] != unit["unit"] {
                    continue;
                }
                let start = time(e);
                if (a..b).contains(&start) {
                    entries += 1;
                    let train = sheet["trains"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|t| t["train"] == act["train"])
                        .unwrap();
                    gross += n(&train["gross_kg"]);
                }
                let end = commits[i + 1..]
                    .iter()
                    .find(|next| {
                        let action = &next["action"];
                        action["kind"] == "rear_clear" && action["unit"] == unit["unit"]
                    })
                    .map_or(cut, time);
                occupied += (end.min(b) - start.max(a)).max(0) as u128;
            }
            let exits: Vec<_> = usage
                .iter()
                .filter(|e| {
                    e["unit"] == unit["unit"] && (a..b).contains(&e["tick_ms"].as_i64().unwrap())
                })
                .collect();
            let kg_mm = exits
                .iter()
                .map(|u| n(&u["gross_kg"]) * n(&u["distance_mm"]))
                .sum::<u128>();
            assert_eq!(row["entries"], entries, "{row} in {pair:?}");
            assert_eq!(n(&row["entered_gross_kg"]), gross);
            assert_eq!(n(&row["occupied_ms"]), occupied, "{row} in {pair:?}");
            assert_eq!(row["head_exits"], exits.len());
            assert_eq!(n(&row["gross_mass_distance_kg_mm"]), kg_mm);
            time_sum += occupied;
            distance_sum += kg_mm;
        }
        assert_eq!(n(&w["train_span_ms"]), time_sum);
        assert_eq!(n(&w["gross_mass_distance_kg_mm"]), distance_sum);
        total += distance_sum;
        eprintln!(
            "{} {} [{a},{b}) {} train-span ms {time_sum}, kg.mm {distance_sum}",
            report["card"], report["seed"], w["status"]
        );
    }
    assert_eq!(total, n(&report["totals"]["gross_mass_distance_kg_mm"]));
}

#[test]
fn traffic_matches_train_sheet() {
    for (card, seed, miles, kg_mm) in [
        (MINI, "42", 16, "39980256000000"),
        ("shortline/v1", "7", 60, "146196960000000"),
    ] {
        let legacy = run(&mut command(card, seed));
        assert!(legacy.get("traffic").is_none());
        let (mut observed, _) = query(&mut command(card, seed), &[0, 300_000, DAY]);
        assert_eq!(observed["totals"]["gross_mass_distance_kg_mm"], kg_mm);
        let traffic = observed.as_object_mut().unwrap().remove("traffic").unwrap();
        assert_eq!(observed, legacy, "query changed the underlying report");
        assert_eq!(n(&traffic["route_length_mm"]), miles * 1_609_344_u128);
        assert!(n(&traffic["track_length_mm"]) > n(&traffic["route_length_mm"]));
        for window in traffic["windows"].as_array().unwrap() {
            assert_eq!(window["status"], "complete");
            let spans = window["spans"].as_array().unwrap();
            assert!(spans.iter().any(|s| s["kind"] == "customer_spur"
                && s["entries"] == 0
                && s["occupied_ms"] == "0"));
        }
    }
}

#[test]
fn head_exit_cut_keeps_the_rear_and_resume_preserves_the_partition() {
    let (_, sheet) = query(&mut command(MINI, "42"), &[0, DAY]);
    let events = sheet["commits"].as_array().unwrap();
    let head = events
        .iter()
        .position(|e| e["action"]["kind"] == "head_exit")
        .unwrap();
    let at = time(&events[head]);
    let unit = &events[head]["action"]["unit"];
    let clear = events
        .iter()
        .find(|e| e["action"]["kind"] == "rear_clear" && e["action"]["unit"] == *unit)
        .unwrap();
    let end = time(clear);
    assert!(at > 0 && end > at);
    let bounds = [0, at, end, DAY];
    let full = query(&mut command(MINI, "42"), &bounds).0;
    let saved = scratch().join("cut");
    let cut = query(
        command(MINI, "42")
            .arg("--max-events")
            .arg((head + 1).to_string())
            .arg("--checkpoint")
            .arg(&saved),
        &bounds,
    )
    .0;
    let windows = cut["traffic"]["windows"].as_array().unwrap();
    assert_eq!(windows[0]["status"], "complete");
    assert_eq!(windows[1]["status"], "partial");
    assert_eq!(windows[2]["status"], "unobserved");
    assert_eq!(windows[0]["gross_mass_distance_kg_mm"], "0");
    assert_ne!(windows[1]["gross_mass_distance_kg_mm"], "0");
    assert_eq!(windows[1]["train_span_ms"], "0");
    let after = &full["traffic"]["windows"][1];
    let held = after["spans"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["unit"] == *unit)
        .unwrap();
    assert_eq!(n(&held["occupied_ms"]), (end - at) as u128);
    assert_eq!(held["entries"], 0);
    let resumed = query(command(MINI, "42").arg("--resume").arg(&saved), &bounds).0;
    assert_eq!(full, resumed);
    // A different question about the same saved cut cannot change its trace.
    let regrouped = query(command(MINI, "42").arg("--resume").arg(&saved), &[0, DAY]).0;
    assert_eq!(regrouped["trace"], full["trace"]);
    assert_eq!(regrouped["checkpoint_digest"], full["checkpoint_digest"]);
}

#[test]
fn actual_possession_release_and_picked_up_cars_drive_the_counts() {
    let mut c = command(MINI, "42");
    c.args([
        "--freight",
        "fixtures/shortline/retimed-freight.json",
        "--possessions",
        "fixtures/shortline/replay-work.json",
    ]);
    let (report, _) = query(&mut c, &[0, 300_000, DAY]);
    assert_eq!(report["trains"][0]["cars"], 10);
    let windows = &report["traffic"]["windows"];
    assert!(
        windows[0]["spans"]
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["entries"] == 0)
    );
    assert_eq!(windows[0]["train_span_ms"], "0");
    assert_ne!(windows[1]["train_span_ms"], "0");
    let entered: u128 = windows[1]["spans"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| n(&s["entered_gross_kg"]))
        .sum();
    let crossed: u128 = report["usage"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| n(&s["gross_kg"]))
        .sum();
    assert_eq!(entered, crossed);
}

#[test]
fn a_cut_inside_one_tick_never_counts_the_pending_train() {
    for count in 0..=2_u64 {
        let report = run(command(MINI, "42")
            .args(["--traffic-window", "0..1", "--max-events"])
            .arg(count.to_string()));
        let window = &report["traffic"]["windows"][0];
        let entries = window["spans"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["entries"].as_u64().unwrap())
            .sum::<u64>();
        eprintln!("cut at commit {count} has {entries} entries and no elapsed occupation");
        assert_eq!(report["events"], count);
        assert_eq!(
            report["frontier_tick_ms"].as_i64(),
            (count > 0).then_some(0)
        );
        assert_eq!(
            window["status"],
            if count == 0 { "unobserved" } else { "partial" }
        );
        assert_eq!(window["train_span_ms"], "0");
        assert_eq!(window["gross_mass_distance_kg_mm"], "0");
        assert_eq!(entries, count);
    }
}

#[test]
fn omitted_time_does_not_remove_a_train_already_on_track() {
    let report =
        run(command(MINI, "42").args(["--traffic-window", "0..1", "--traffic-window", "5..8"]));
    let windows = report["traffic"]["windows"].as_array().unwrap();
    assert_eq!(windows.len(), 2);
    assert_eq!(windows[0]["train_span_ms"], "2");
    assert_eq!(windows[1]["train_span_ms"], "6");
    assert!(
        windows[1]["spans"]
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["entries"] == 0)
    );
    eprintln!("two trains continue to occupy their own tracks across a four-ms sampling gap");
}

#[test]
fn malformed_overlap_and_backwards_queries_fail_before_output() {
    for window in [
        "",
        "-2..3",
        "1..1",
        "12..8",
        "3..",
        "2.5..5",
        "1..3..4",
        "7..9",
        "1..2",
        "9..9223372036854775808",
    ] {
        let output = command(MINI, "42")
            .args(["--traffic-window", "5..8", "--traffic-window", window])
            .output()
            .unwrap();
        eprintln!(
            "invalid window {window:?} -> {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("--traffic-window"));
    }
}
