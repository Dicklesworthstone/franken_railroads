//! Exercise matched demand, physical arrival deltas and incomplete observations.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/shortline/physical-journey.json")
}
fn candidate(name: &str, change: impl FnOnce(&mut Value)) -> PathBuf {
    modified(&fixture(), name, change)
}
fn modified(source: &Path, name: &str, change: impl FnOnce(&mut Value)) -> PathBuf {
    let mut scenario: Value = serde_json::from_slice(&fs::read(source).unwrap()).unwrap();
    change(&mut scenario);
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("compare-{name}-{}.json", std::process::id()));
    fs::write(&path, serde_json::to_vec(&scenario).unwrap()).unwrap();
    path
}
fn run(left: &Path, right: &Path, until: i64) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["compare-freight", "--baseline"])
        .arg(left)
        .arg("--candidate")
        .arg(right)
        .args(["--until-ms", &until.to_string()])
        .output()
        .unwrap()
}
fn report(left: &Path, right: &Path, until: i64) -> Value {
    parsed(run(left, right, until))
}
fn parsed(out: Output) -> Value {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn extra_handling_server_advances_the_recovered_car_and_preserves_unknowns() {
    let right = candidate("two-servers", |s| {
        s["physical"]["yards"][1]["servers"] = json!(2);
        s["batches"][0]["requests"]
            .as_array_mut()
            .unwrap()
            .reverse();
    });
    let whole = report(&fixture(), &right, 50_000_000);
    assert_eq!(whole["released_cars"], 4);
    assert_eq!(whole["both_arrived"], 2);
    assert_eq!(whole["without_paired_arrival"], 2);
    assert!(whole.get("commercial").is_none());
    assert!(whole.get("intervention").is_none());
    let car = &whole["cars"][1];
    assert_eq!(car["car"], "2");
    let a = car["baseline"]["arrival_event"]["t"].as_i64().unwrap();
    let b = car["candidate"]["arrival_event"]["t"].as_i64().unwrap();
    assert!(
        b < a,
        "parallel handling should eliminate car 2's missed express"
    );
    assert_eq!(car["candidate_minus_baseline_ms"], (b - a).to_string());
    assert!(whole["cars"][2]["candidate_minus_baseline_ms"].is_null());

    let partial = report(&fixture(), &right, b);
    let car = &partial["cars"][1];
    assert!(car["baseline"]["arrival_event"].is_null());
    assert_eq!(car["candidate"]["arrival_event"]["t"], b);
    assert!(car["candidate_minus_baseline_ms"].is_null());
    let early = report(&fixture(), &right, 0);
    assert_eq!(early["released_cars"], 0);
    assert!(early["paired_total_delta_ms"].is_null());
    let same = report(&fixture(), &fixture(), 50_000_000);
    assert_eq!(same["unchanged_arrival"], 2);
    assert_eq!(same["paired_total_delta_ms"], "0");
}

fn extra_server(source: &Path, until: i64, flags: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["compare-freight", "--baseline"])
        .arg(source)
        .args(["--until-ms", &until.to_string()])
        .args(flags)
        .output()
        .unwrap()
}

fn direct(source: &Path, until: i64) -> Value {
    parsed(
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["run-freight", "--scenario"])
            .arg(source)
            .args(["--until-ms", &until.to_string()])
            .output()
            .unwrap(),
    )
}

const ADD_SERVER: &[&str] = &["--add-server-at-yard", "2"];

#[test]
fn earlier_delivery_advances_receivables_before_cash() {
    let base = fixture().with_file_name("commercial-journey.json");
    let two = modified(&base, "commercial-two", |v| {
        assert_eq!(v["physical"]["yards"][1]["yard"], 2);
        v["physical"]["yards"][1]["servers"] = json!(2);
    });
    // The scheduled and partial closes test both a new earning and the
    // disappearance of its timing advantage. Gross cash has its own clock.
    for (until, revenue, extra, cash, due, unapplied) in [
        (0, 0, 0, 10_000, 0, 0),
        (32_000_000, 136_000, 136_000, 10_000, 136_000, 0),
        (50_000_000, 272_000, 0, 90_000, 212_000, 20_000),
        (60_000_000, 272_000, 0, 90_000, 192_000, 0),
    ] {
        let mut change = parsed(extra_server(&base, until, ADD_SERVER));
        assert_eq!(
            change
                .as_object_mut()
                .unwrap()
                .remove("intervention")
                .unwrap(),
            json!({"kind":"add_handling_server","yard":2,"baseline_servers":1,"candidate_servers":2})
        );
        assert_eq!(change, report(&base, &two, until));
        let c = &change["commercial"];
        eprintln!(
            "t={until} recognized={} due={} cash={} unapplied={}",
            c["recognized_cents"],
            c["receivables_cents"],
            c["closing_cash_cents"],
            c["unapplied_receipts_cents"]
        );
        for (field, opening, diff) in [
            ("recognized_cents", revenue, extra),
            ("receivables_cents", due, extra),
            ("closing_cash_cents", cash, 0),
            ("unapplied_receipts_cents", unapplied, 0),
            ("payables_cents", 0, 0),
        ] {
            assert_eq!(
                c[field],
                json!({"baseline":opening.to_string(),
                "candidate":(opening+diff).to_string(),"candidate_minus_baseline":diff.to_string()}),
                "{field} at {until}"
            );
        }
        assert_eq!(c["operating_cost_scope"], json!([]));
        assert_eq!(
            c["recognized_operating_cost_cents"],
            json!({
            "baseline":null,"candidate":null,"candidate_minus_baseline":null})
        );
        assert!(
            c["revenue_less_recorded_operating_cost_cents"]["candidate_minus_baseline"].is_null()
        );
        if until == 0 {
            assert_eq!(change["cars"], json!([]));
            continue;
        }
        for (side, path) in [("baseline", &base), ("candidate", &two)] {
            let solo = direct(path, until);
            assert_eq!(change[side]["input_digest"], solo["input_digest"]);
            let bills = &solo["commercial"];
            let close = bills["management"]["periods"]
                .as_array()
                .unwrap()
                .last()
                .unwrap();
            assert_eq!(
                c["recognized_cents"][side],
                bills["recognized_cents"].to_string()
            );
            assert_eq!(
                c["closing_cash_cents"][side],
                close["closing_cash_cents"].to_string()
            );
            let rows = change["cars"].as_array().unwrap();
            assert_eq!(rows.len(), 4);
            for (index, row) in rows.iter().enumerate() {
                assert_eq!(
                    row[side]["arrival_event"],
                    solo["terminal_service"]["cars"][index]["arrival_event"]
                );
                if index >= 2 {
                    assert!(
                        row.get("commercial").is_none(),
                        "ordinary freight was billed"
                    );
                    continue;
                }
                let charges: Vec<_> = bills["charges"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|line| line["car"] == index + 1)
                    .collect();
                let sum: u64 = charges
                    .iter()
                    .map(|line| line["line"]["amount_cents"].as_u64().unwrap())
                    .sum();
                let legs: Vec<_> = charges.iter().map(|line| &line["leg"]).collect();
                assert_eq!(row["commercial"]["recognized_cents"][side], sum.to_string());
                assert_eq!(row["commercial"][format!("{side}_legs")], json!(legs));
            }
        }
        if extra != 0 {
            let car = &change["cars"][1];
            assert_eq!(car["car"], "2");
            assert!(car["baseline"]["arrival_event"].is_null());
            assert!(car["candidate"]["arrival_event"].is_object());
            assert_eq!(
                car["commercial"]["recognized_cents"]["candidate_minus_baseline"],
                "136000"
            );
            let reverse = report(&two, &base, until);
            assert_eq!(
                reverse["commercial"]["recognized_cents"]["candidate_minus_baseline"],
                "-136000"
            );
        }
    }
}

#[test]
fn expenses_keep_obligations_separate_from_payments_and_consumption() {
    let base = fixture().with_file_name("fuel-journey.json");
    // Purchase booked, cash moved, then the transfer is applied one tick later.
    for (until, cash, due, unapplied) in [
        (79_999_999, "1000000", "200000", "0"),
        (80_000_000, "800000", "200000", "200000"),
        (80_000_001, "800000", "0", "0"),
    ] {
        let result = report(&base, &base, until);
        let c = &result["commercial"];
        eprintln!(
            "t={until} payables={} fuel={}",
            c["payables_cents"], c["recognized_modeled_fuel_cost_cents"]
        );
        assert_eq!(c["receivables_cents"]["baseline"], "272000");
        assert_eq!(c["payables_cents"]["baseline"], due);
        assert_eq!(c["unapplied_payments_cents"]["candidate"], unapplied);
        assert_eq!(c["unapplied_receipts_cents"]["candidate"], "0");
        assert_eq!(c["closing_cash_cents"]["candidate"], cash);
        assert_eq!(
            c["recognized_operating_cost_cents"],
            c["recognized_modeled_fuel_cost_cents"]
        );
        let burned = c["recognized_operating_cost_cents"]["baseline"]
            .as_str()
            .unwrap()
            .parse::<i64>()
            .unwrap();
        assert!(burned > 0 && burned < 200_000);
        assert_eq!(
            c["revenue_less_recorded_operating_cost_cents"]["baseline"],
            (272_000 - burned).to_string()
        );
    }
    for name in ["crew-pay-journey.json", "terminal-handling-journey.json"] {
        let file = fixture().with_file_name(name);
        let result = report(&file, &file, 100_000_000);
        let c = &result["commercial"];
        let standalone = direct(&file, 100_000_000);
        let wages = standalone["commercial"]["recognized_crew_cost_cents"]
            .as_i64()
            .unwrap();
        assert!(wages > 0);
        let cost = if name == "crew-pay-journey.json" {
            assert_eq!(c["operating_cost_scope"], json!(["actual_crew_pay"]));
            wages
        } else {
            assert_eq!(
                c["operating_cost_scope"],
                json!(["actual_crew_pay", "contracted_terminal_handling"])
            );
            assert_eq!(
                c["recognized_terminal_handling_cost_cents"]["baseline"],
                "3800"
            );
            wages + 3800
        };
        eprintln!("{name} paid duties and contracted work cost {cost}, outstanding in full");
        assert_eq!(
            c["recognized_operating_cost_cents"]["baseline"],
            cost.to_string()
        );
        assert_eq!(c["payables_cents"]["candidate"], cost.to_string());
        assert_eq!(
            c["revenue_less_recorded_operating_cost_cents"]["baseline"],
            (272_000 - cost).to_string()
        );
        assert_eq!(
            c["revenue_less_recorded_operating_cost_cents"]["candidate_minus_baseline"],
            "0"
        );
    }
}

#[test]
fn a_faster_terminal_can_owe_more_before_the_second_serial_job_finishes() {
    let source = fixture().with_file_name("commercial-journey.json");
    let input = modified(&source, "handling", |v| {
        let terms: Value = serde_json::from_slice(
            &fs::read(fixture().with_file_name("terminal-handling-journey.json")).unwrap(),
        )
        .unwrap();
        v["commercial"]["terminal_handling"] = terms["commercial"]["terminal_handling"].clone();
    });
    let full = direct(&input, 50_000_000);
    let first = full["commercial"]["terminal_handling"]["jobs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|j| j["completed"]["t"].as_i64().unwrap())
        .min()
        .unwrap();
    let comparison = parsed(extra_server(&input, first, ADD_SERVER));
    let c = &comparison["commercial"];
    let cost = &c["recognized_terminal_handling_cost_cents"];
    eprintln!(
        "first completion at {first}, handling={cost}, payables={}",
        c["payables_cents"]
    );
    assert_eq!(
        cost,
        &json!({"baseline":"1900","candidate":"3800","candidate_minus_baseline":"1900"})
    );
    assert_eq!(c["payables_cents"], *cost);
    assert_eq!(c["baseline"]["pending_jobs"].as_array().unwrap().len(), 1);
    assert_eq!(c["candidate"]["pending_jobs"], json!([]));
    assert_eq!(
        c["revenue_less_recorded_operating_cost_cents"],
        json!({
            "baseline":null, "candidate":"-3800", "candidate_minus_baseline":null
        })
    );
    assert_eq!(c["closing_cash_cents"]["candidate_minus_baseline"], "0");
}

#[test]
fn unpriced_fuel_does_not_fall_back_to_a_payroll_only_margin() {
    let paid = fixture().with_file_name("terminal-handling-journey.json");
    let duties: Value = serde_json::from_slice(&fs::read(paid).unwrap()).unwrap();
    let missing = modified(
        &fixture().with_file_name("fuel-journey.json"),
        "basis",
        |v| {
            v["physical"]["crew"] = duties["physical"]["crew"].clone();
            for key in ["crew_pay", "terminal_handling"] {
                v["commercial"][key] = duties["commercial"][key].clone();
            }
            v["commercial"]["fuel"]["supplies"][0]["total_cents"] = Value::Null;
            // An unpriced purchase has no leg against which to apply payment.
            v["commercial"]["management"]["settlements"] = json!([]);
        },
    );
    let observed = report(&missing, &missing, 100_000_000);
    let c = &observed["commercial"];
    eprintln!("unpriced purchase, gaps={}", c["baseline"]["fuel_gaps"]);
    assert!(!c["baseline"]["fuel_gaps"].as_array().unwrap().is_empty());
    assert_eq!(
        c["recognized_crew_cost_cents"]["candidate_minus_baseline"],
        "0"
    );
    assert_eq!(
        c["recognized_terminal_handling_cost_cents"]["baseline"],
        "3800"
    );
    for field in [
        "recognized_modeled_fuel_cost_cents",
        "recognized_operating_cost_cents",
        "revenue_less_recorded_operating_cost_cents",
    ] {
        assert_eq!(
            c[field],
            json!({"baseline":null,"candidate":null,"candidate_minus_baseline":null})
        );
    }
}

#[test]
fn invalid_server_changes_and_changed_terms_publish_nothing() {
    let base = fixture().with_file_name("commercial-journey.json");
    let full = modified(&base, "max-servers", |v| {
        v["physical"]["yards"][1]["servers"] = json!(u16::MAX)
    });
    let repriced = modified(&base, "repriced", |v| {
        v["commercial"]["offers"][0]["rate"]["linehaul"]["cents"] = json!(1600)
    });
    let repeated = [
        "--candidate",
        base.to_str().unwrap(),
        "--add-server-at-yard",
        "2",
    ];
    for (out, reason) in [
        (
            extra_server(&base, 0, &["--add-server-at-yard", "99"]),
            "unknown physical yard 99",
        ),
        (
            extra_server(&base, 0, &["--add-server-at-yard", "-1"]),
            "invalid --add-server-at-yard",
        ),
        (extra_server(&full, 0, ADD_SERVER), "server count overflow"),
        (
            extra_server(&base, 0, &repeated),
            "unknown or repeated option",
        ),
        (
            run(&base, &repriced, 32_000_000),
            "identical commercial demand and terms",
        ),
    ] {
        let err = String::from_utf8_lossy(&out.stderr);
        eprintln!("expected '{reason}', received {err}");
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        assert!(err.contains(reason), "{err}");
    }
}

#[test]
fn changed_demand_or_geography_refuses_a_comparison() {
    for (name, field, changed) in [
        (
            "deadline",
            "/batches/0/requests/0/promised_delivery_ms",
            json!(0),
        ),
        ("origin", "/batches/0/requests/0/release/origin", json!(99)),
        (
            "promise",
            "/batches/0/requests/0/release/promise",
            json!(99),
        ),
        ("ready", "/batches/0/requests/0/release/ready_ms", json!(0)),
        ("priority", "/batches/0/requests/0/priority", json!(3)),
        ("world", "/physical/seed", json!(999999)),
    ] {
        let right = candidate(name, |s| *s.pointer_mut(field).unwrap() = changed);
        let out = run(&fixture(), &right, 50_000_000);
        assert_eq!(out.status.code(), Some(2), "{name}");
        assert!(
            out.stdout.is_empty(),
            "{name} published a mismatched comparison"
        );
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("comparison"),
            "{name}"
        );
    }
}
