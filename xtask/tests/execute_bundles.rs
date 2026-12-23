//! The checked-in mask-zero scenario must work through the public command.
//! This also exercises the registry, scenario parser and JSON serializer.
use serde_json::{Value, json};
use std::{path::Path, process::Command};

#[test]
fn original_calendar_keeps_receipts_and_executes_only_assigned_cars() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/shortline/execute-bundles.json");
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["execute-bundles", "--scenario"])
        .arg(&path)
        .output()
        .expect("launch execute-bundles");
    assert!(
        output.status.success() && output.stderr.is_empty(),
        "{output:?}"
    );
    let report: Value = serde_json::from_slice(&output.stdout).expect("one JSON report");
    assert_eq!(report["schema"], "frr.execute-bundles/v1");
    assert_eq!(
        report["case"],
        json!({"mask":0,"lag_ms":0,"wait_ms":0,"denial":"none"})
    );
    assert_eq!(
        report["source_sha256"],
        "18d803261fdaa649d9a50fdac19718db6a0c707f8cd0a519a906f1fe5197ab5e"
    );
    assert_eq!(report["decision"]["timing"]["distinct_fills"], 2);
    assert_eq!(report["delivered"], json!([100, 102, 103]));
    assert_eq!(report["backlog"], json!({"101":"unfilled"}));
    assert_eq!(report["refusals"], json!([]));
    assert_eq!(report["staged"], false);
    let trains = report["trains"].as_array().unwrap();
    assert_eq!(trains.len(), 4);
    for (actual, (name, car)) in trains.iter().zip([
        ("empty-feeder", 2),
        ("mill-loaded", 2),
        ("mill-late-loaded", 4),
        ("follow-on", 4),
    ]) {
        eprintln!(
            "{} car {} from {} to {} at {}",
            name, car, actual["from"], actual["to"], actual["depart_ms"]
        );
        assert_eq!(actual["service"], name);
        assert_eq!(actual["cars"], json!([car]));
        assert_eq!(actual["limit"], 1);
        assert_eq!(actual["completed"], true);
    }
    assert_eq!(report["follow_on"]["status"], "delivered");
    assert_eq!(report["obligations"]["unpaid"], 1800);
}
