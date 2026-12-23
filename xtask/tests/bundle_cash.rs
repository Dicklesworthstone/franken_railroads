//! Protected comparison command. The shipped scenario runs all investments
//! for one submission rule through the production physical dispatcher.
use serde_json::{Value, json};
use std::{path::Path, process::Command};

// The shipped cell clears every supported invoice. Order 100 includes a
// switch, and 101 owes the first day of detention on any completed unload.
fn check_balances(arm: &Value) -> (i64, i64) {
    let journal = &arm["journal"];
    let delivered = journal["delivered"].as_array().unwrap();
    let unserved = journal["unperformed"].as_object().unwrap();
    let allocation = &arm["allocation"];
    let mut receipts = 0;
    let mut payable = 0;
    for (id, amount) in [(100, 12_100), (101, 15_535), (102, 24_000), (103, 9_500)] {
        let done = delivered.contains(&json!(id));
        let key = id.to_string();
        assert_ne!(done, unserved.contains_key(&key), "order {id}");
        let row = &allocation["orders"][&key];
        let income = if done { amount } else { 0_i64 };
        let fee = if done { 0_i64 } else { 1_800 };
        assert_eq!(row["earned"], income, "earned by order {id}");
        assert_eq!(row["receipts"], income, "collected for order {id}");
        assert_eq!(row["payables"], fee, "backlog fee for order {id}");
        receipts += income;
        payable += fee;
    }
    for customer in ["81", "82", "83"] {
        assert!(
            allocation["customers"][customer].is_object(),
            "customer {customer}"
        );
    }
    let paid: i64 = journal["flows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| &f["event"])
        .filter(|e| e["kind"] == "cash_moved")
        .map(|e| -e["cents"].as_i64().unwrap().min(0))
        .sum();
    let cash = receipts - paid;
    let net = cash - payable;
    assert_eq!(allocation["closing_cash"], 240_000 + cash);
    assert_eq!(allocation["total"]["payables"], payable);
    assert_eq!(allocation["total"]["receivables"], 0);
    assert_eq!(allocation["total"]["unapplied"], 0);
    assert_eq!(arm["net_cents"], net);
    (cash, net)
}

#[test]
fn shipped_cell_compares_every_investment_to_the_same_day() {
    let scenario =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/shortline/bundle-cash.json");
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["bundle-cash", "--scenario"])
        .arg(scenario)
        .output()
        .expect("launch bundle-cash");
    assert!(
        out.status.success() && out.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: Value = serde_json::from_slice(&out.stdout).expect("one comparison");
    assert_eq!(v["schema"], "frr.bundle-cash/v1");
    assert_eq!(v["scope"], "evaluator_only");
    assert_eq!(v["comparison"]["status"], "complete");
    let arms = v["arms"].as_array().unwrap();
    assert_eq!(arms.len(), 16);
    assert_eq!(arms[0]["journal"]["delivered"], json!([100, 102, 103]));
    let (base_cash, base_net) = check_balances(&arms[0]);
    for (mask, arm) in arms.iter().enumerate() {
        let change = &v["comparison"]["deltas"][mask];
        let (cash, net) = check_balances(arm);
        assert_eq!(change["cash_cents"], cash - base_cash, "mask {mask}");
        assert_eq!(change["net_cents"], net - base_net, "mask {mask}");
        assert_eq!(arm["source"]["case"]["mask"], mask);
        assert_eq!(arm["source"]["rule_encoding"], 0);
        assert_eq!(arm["allocation"]["orders"].as_object().unwrap().len(), 4);
        assert_eq!(arm["allocation"]["customers"].as_object().unwrap().len(), 3);
        assert_eq!(arm["management"]["periods"].as_array().unwrap().len(), 2);
        assert_eq!(
            arm["management"]["periods"][1]["closing_cash_cents"],
            arm["allocation"]["closing_cash"]
        );
        if matches!(mask, 5 | 6 | 9 | 10) {
            assert_eq!(change["gained"], json!([101]));
            assert_eq!(change["displaced"], json!([]));
            assert_eq!(change["volume"], 1);
        }
        eprintln!(
            "mask={mask} cash={} net={} delivered={}",
            change["cash_cents"], change["net_cents"], arm["journal"]["delivered"]
        );
    }
}
