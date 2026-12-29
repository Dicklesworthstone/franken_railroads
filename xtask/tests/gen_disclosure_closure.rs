//! BD-0083. Check the actual bead graph with the same parser and
//! forbidden sets as rule 34. The crate closure is gen_truth_mirror's
//! existing normal/build dependency check.
use std::{path::Path, process::Command};

#[test]
fn closure_rule_34_bd0083() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let command = Command::new("python3")
        .current_dir(root)
        .args(["-IB", "e2e/lib/gen_disclosure_draws.py", "closure"])
        .output()
        .unwrap();
    eprint!("{}", String::from_utf8_lossy(&command.stderr));
    assert!(command.status.success());
    let actual: serde_json::Value = serde_json::from_slice(&command.stdout).unwrap();
    eprintln!("BD-0083 predecessors and isolated negative controls {actual}");
    assert_eq!(actual["forbidden"], serde_json::json!([]));
    let closure = actual["predecessors"].as_array().unwrap();
    assert!(closure.contains(&serde_json::json!(82)) && closure.contains(&serde_json::json!(328)));
    assert_eq!(
        actual["blocked_controls"],
        serde_json::json!(["WP-07", "BD-0036", "BD-0305"])
    );
}
