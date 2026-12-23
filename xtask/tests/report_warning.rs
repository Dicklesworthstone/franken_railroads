//! BDX-0062. Pass only the selected rule and the delivered observation
//! between the offline comparison and the stdin-only desk process.
use serde_json::{Value, json};
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

fn desk(instruction: &Value, car_3: &str, action: &str) -> Vec<u8> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["decide-order", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let input = json!({"rule":instruction["rule"], "observation":{"cursor_ms":0,"car_3":car_3}});
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&serde_json::to_vec(&input).unwrap())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success() && output.stderr.is_empty(),
        "{output:?}"
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&output.stdout).unwrap(),
        json!({"key":"shortline/order/101/opening", "policy_version":1, "cursor_ms":0, "action":action})
    );
    eprintln!(
        "desk {} at opening {car_3} selected {action}",
        instruction["signal"]
    );
    output.stdout
}

#[test]
fn paid_warning_selects_only_executable_opening_rules() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/shortline/car-orders.json");
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["report-warning", "--scenario"])
        .arg(path)
        .output()
        .unwrap();
    assert!(
        output.status.success() && output.stderr.is_empty(),
        "{:?}",
        output.stderr
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let c = &report["calibration"];
    let purchased = &c["partitions"][3]["result"]["recommendation"];
    let immediate = json!({"if_reported":"submit_now", "if_missing":"submit_now"});
    let ordinary = json!({"if_reported":"submit_now", "if_missing":"defer_once"});
    assert_eq!(
        purchased,
        &json!([
            {"signal":"ordinary", "mask":6, "rule":ordinary},
            {"signal":"warning", "mask":5, "rule":immediate}
        ])
    );
    desk(&purchased[0], "yard2", "submit_now");
    desk(&purchased[0], "unreported", "defer_once");
    desk(&purchased[1], "yard1", "submit_now");

    // Under noise the ordinary message can also precede a two-tick lag.
    // At 15 units the 80% quote loses 0.3. A 90% service clears that fee.
    let expensive = &c["warnings"][3]["result"];
    assert_eq!(expensive["buy"], false);
    assert_eq!(
        expensive["recommendation"],
        json!([{"signal":"none", "mask":5, "rule":immediate}])
    );
    desk(&expensive["recommendation"][0], "yard1", "submit_now");
    let affordable = &c["warnings"][4]["result"];
    assert_eq!(affordable["buy"], true);
    assert_eq!(&affordable["recommendation"], purchased);
    let rule = &affordable["recommendation"][0];
    let next_tick = desk(rule, "unreported", "defer_once");
    let delayed = desk(rule, "unreported", "defer_once");
    assert_eq!(next_tick, delayed);
}
