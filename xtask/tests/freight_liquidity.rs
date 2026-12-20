//! The supplier is paid between the express and recovery receipts. Both
//! railroads close with the same cash, only one needs funding in between.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const INPUT: &str = include_str!("../../fixtures/shortline/commercial-journey.json");
const DEBIT: i64 = 33_000_000;
const END: i64 = 100_000_000;

fn path(tag: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("cash-floor-{tag}-{}.json", std::process::id()))
}

fn save(tag: &str, source: &Value) -> PathBuf {
    let file = path(tag);
    fs::write(&file, serde_json::to_vec(source).unwrap()).unwrap();
    file
}

fn invoke(verb: &str, file: &Path, until: i64, flags: &[&str]) -> Output {
    let option = if verb == "compare-freight" {
        "--baseline"
    } else {
        "--scenario"
    };
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([verb, option])
        .arg(file)
        .args(["--until-ms", &until.to_string()])
        .args(flags)
        .output()
        .unwrap()
}

fn parsed(out: Output) -> Value {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

fn paired(file: &Path, until: i64) -> Value {
    parsed(invoke(
        "compare-freight",
        file,
        until,
        &["--add-server-at-yard", "2"],
    ))
}

#[test]
fn equal_closes_hide_a_recovered_freight_shortfall() {
    let mut source: Value = serde_json::from_str(INPUT).unwrap();
    let program = &mut source["commercial"];
    program["cash_floor_cents"] = json!(2000);
    program["collections"] = json!([{
        "leg":"1:17:8:2:linehaul","cents":100_000,"pay_after_ms":60_000,"apply_after_ms":30_000
    }]);
    program["management"]["settlements"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "kind":"cash_moved","transfer":"supplier","party":"vendor","at_ms":DEBIT,"cents":-60_000
        }));
    let base = save("one", &source);
    source["physical"]["yards"][1]["servers"] = json!(2);
    let expanded = save("two", &source);
    let full = paired(&base, END);
    let report = &full["commercial"];
    let received = |side: &str| {
        report[side]["collections"][0]["received_ms"]
            .as_i64()
            .unwrap()
    };
    let recovery = received("baseline");
    assert!(received("candidate") < DEBIT && DEBIT < recovery);
    assert_eq!(
        report["closing_cash_cents"],
        json!({
            "baseline":"130000","candidate":"130000","candidate_minus_baseline":"0"
        })
    );
    assert_eq!(
        report["extra_opening_cents"],
        json!({
            "baseline":"52000","candidate":"0","candidate_minus_baseline":"-52000"
        })
    );
    for (side, input) in [("baseline", &base), ("candidate", &expanded)] {
        let direct = parsed(invoke("run-freight", input, END, &[]));
        let cash = &report[side]["liquidity"];
        eprintln!("{side} standalone and paired liquidity {cash}");
        assert_eq!(cash, &direct["commercial"]["liquidity"]);
        assert_eq!(cash["through_ms"], END);
        assert_eq!(cash["floor_cents"], 2000);
        assert_eq!(cash["payments_first"], cash["receipts_first"]);
        for p in direct["commercial"]["management"]["periods"]
            .as_array()
            .unwrap()
        {
            assert_eq!(p["closing_cash_cents"], 130_000);
        }
    }
    let low = &report["baseline"]["liquidity"]["payments_first"];
    assert_eq!(
        low["minimum"],
        json!({"cash_cents":"-50000","at_ms":DEBIT,"transfers":["supplier"]})
    );
    assert_eq!(low["first_breach"], low["minimum"]);
    assert_eq!(low["first_recovery_ms"], recovery);
    assert_eq!(
        report["candidate"]["liquidity"]["payments_first"]["minimum"]["cash_cents"],
        "10000"
    );
    for t in [DEBIT - 1, DEBIT, recovery - 1, recovery, END] {
        let at = paired(&base, t);
        let c = &at["commercial"];
        let baseline = &c["baseline"]["liquidity"];
        let bound = &baseline["payments_first"];
        eprintln!(
            "at {t} closing cash {}, additional opening funds {}",
            c["closing_cash_cents"], c["extra_opening_cents"]
        );
        assert_eq!(
            baseline["status"],
            if t < DEBIT { "held" } else { "breached" }
        );
        assert_eq!(c["candidate"]["liquidity"]["status"], "held");
        assert_eq!(bound["first_breach"].is_object(), t >= DEBIT);
        assert_eq!(
            bound["first_recovery_ms"],
            json!((t >= recovery).then_some(recovery))
        );
        assert_eq!(
            c["extra_opening_cents"]["baseline"],
            if t < DEBIT { "0" } else { "52000" }
        );
    }
    let cp = path("checkpoint");
    let checkpoint = cp.to_str().unwrap();
    let prefix = parsed(invoke(
        "run-freight",
        &base,
        DEBIT,
        &["--checkpoint", checkpoint],
    ));
    assert_eq!(prefix["commercial"]["liquidity"]["status"], "breached");
    let resumed = parsed(invoke("run-freight", &base, END, &["--resume", checkpoint]));
    assert_eq!(resumed, parsed(invoke("run-freight", &base, END, &[])));
}

#[test]
fn coincident_manual_transfers_expose_both_orders() {
    let mut source: Value = serde_json::from_str(INPUT).unwrap();
    source["commercial"]["cash_floor_cents"] = json!(2000);
    source["commercial"]["management"]["settlements"] = json!([
        {"kind":"cash_moved","transfer":"z-pay","party":"shop","at_ms":100,"cents":-9000},
        {"kind":"cash_moved","transfer":"a-credit","party":"mill","at_ms":100,"cents":4000}
    ]);
    let base = save("tie", &source);
    let before = paired(&base, 99);
    let after = paired(&base, 100);
    for side in ["baseline", "candidate"] {
        assert_eq!(before["commercial"][side]["liquidity"]["status"], "held");
        let cash = &after["commercial"][side]["liquidity"];
        eprintln!("{side} tied transfers {cash}");
        assert_eq!(cash["status"], "order_unresolved");
        assert_eq!(cash["payments_first"]["first_recovery_ms"], 100);
        assert_eq!(
            cash["payments_first"]["first_breach"]["transfers"],
            json!(["a-credit", "z-pay"])
        );
        assert_eq!(cash["receipts_first"]["first_breach"], Value::Null);
        assert_eq!(cash["receipts_first"]["extra_opening_cents"], "0");
        assert_eq!(after["commercial"]["closing_cash_cents"][side], "5000");
        assert_eq!(after["commercial"]["extra_opening_cents"][side], "1000");
    }
    assert_eq!(
        after["commercial"]["extra_opening_cents"]["candidate_minus_baseline"],
        "0"
    );
}

#[test]
fn absent_floor_is_opt_out_and_changed_floor_refuses_comparison() {
    let mut source: Value = serde_json::from_str(INPUT).unwrap();
    let plain = save("legacy", &source);
    let solo = parsed(invoke("run-freight", &plain, END, &[]));
    assert!(solo["commercial"].get("liquidity").is_none());
    let original = paired(&plain, END);
    assert!(original["commercial"].get("extra_opening_cents").is_none());
    for side in ["baseline", "candidate"] {
        assert!(original["commercial"][side].get("liquidity").is_none());
    }
    source["commercial"]["cash_floor_cents"] = json!(0);
    let base = save("zero", &source);
    let with_floor = parsed(invoke("run-freight", &base, END, &[]));
    assert_eq!(
        with_floor["commercial"]["management"],
        solo["commercial"]["management"]
    );
    assert_eq!(with_floor["commercial"]["liquidity"]["status"], "held");
    source["commercial"]["cash_floor_cents"] = json!(1);
    for file in [plain, save("one-cent", &source)] {
        let out = invoke(
            "compare-freight",
            &base,
            END,
            &["--candidate", file.to_str().unwrap()],
        );
        let error = String::from_utf8_lossy(&out.stderr);
        eprintln!("unequal reserve policy refused: {error}");
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        assert!(
            error.contains("identical commercial demand and terms"),
            "{error}"
        );
    }
    source["commercial"]["cash_floor_cents"] = json!(0.5);
    let invalid = invoke("run-freight", &save("fractional", &source), END, &[]);
    assert_eq!(invalid.status.code(), Some(2));
    assert!(invalid.stdout.is_empty());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("expected i64"));
}
