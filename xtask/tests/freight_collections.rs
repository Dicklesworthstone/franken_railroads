//! Follow the same shipper instruction through the express and recovery trips.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const INPUT: &str = include_str!("../../fixtures/shortline/commercial-journey.json");
const LEG: &str = "1:17:8:2:linehaul";

fn scenario() -> Value {
    let mut input: Value = serde_json::from_str(INPUT).unwrap();
    // Leave the dated mill receipt and both applications for car 1 in place.
    input["commercial"]["collections"] = json!([{
        "leg":LEG,"cents":100_000,"pay_after_ms":60_000,"apply_after_ms":30_000
    }]);
    input
}

fn path(tag: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("collections-{tag}-{}.json", std::process::id()))
}

fn save(tag: &str, input: &Value) -> PathBuf {
    let file = path(tag);
    fs::write(&file, serde_json::to_vec(input).unwrap()).unwrap();
    file
}

fn run(input: &Path, until: i64, flags: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(input)
        .args(["--until-ms", &until.to_string()])
        .args(flags)
        .output()
        .unwrap()
}

fn compare(input: &Path, until: i64, flags: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["compare-freight", "--baseline"])
        .arg(input)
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

fn last(report: &Value) -> &Value {
    report["commercial"]["management"]["periods"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
}

fn balance(close: &Value, leg: &str) -> i64 {
    close["open_items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["leg"] == leg)
        .unwrap()["closing_cents"]
        .as_i64()
        .unwrap()
}

#[test]
fn collections_follow_delivery_across_closes_and_replay() {
    let mut source = scenario();
    let base = save("recovery", &source);
    let paired = |t| parsed(compare(&base, t, &["--add-server-at-yard", "2"]));
    let whole = paired(100_000_000);
    let c = &whole["commercial"];
    let earned = |arm: &str| c[arm]["collections"][0]["earned_ms"].as_i64().unwrap();
    let early = earned("candidate");
    let late = earned("baseline");
    eprintln!("car 2 earned on express at {early}, after recovery at {late}");
    assert!(early + 90_000 < late);
    assert_eq!(
        c["closing_cash_cents"],
        json!({"baseline":"190000","candidate":"190000","candidate_minus_baseline":"0"})
    );
    assert_eq!(c["receivables_cents"]["baseline"], "92000");
    assert_eq!(c["receivables_cents"]["candidate_minus_baseline"], "0");
    for (t, cash, due, unapplied) in [
        (early + 59_999, "0", "136000", "0"),
        (early + 60_000, "100000", "136000", "100000"),
        (early + 89_999, "100000", "136000", "100000"),
        (early + 90_000, "100000", "36000", "0"),
        (late + 90_000, "0", "0", "0"),
    ] {
        let comparison = paired(t);
        let arm = &comparison["commercial"];
        eprintln!(
            "at {t} cash {} due {} unapplied {}",
            arm["closing_cash_cents"], arm["receivables_cents"], arm["unapplied_receipts_cents"]
        );
        for (key, delta) in [
            ("closing_cash_cents", cash),
            ("receivables_cents", due),
            ("unapplied_receipts_cents", unapplied),
        ] {
            assert_eq!(arm[key]["candidate_minus_baseline"], delta, "{key} at {t}");
        }
        if t < late {
            assert_eq!(arm["baseline"]["collections"], json!([]));
        }
    }

    let received = late + 60_000;
    let applied = received + 30_000;
    source["commercial"]["management"]["close_ms"] = json!([received, applied]);
    let input = save("closes", &source);
    let at = |t| parsed(run(&input, t, &[]));
    assert_eq!(at(late - 1)["commercial"]["collections"], json!([]));
    let delivery = at(late);
    let bill = delivery["commercial"]["charges"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["leg"] == LEG)
        .unwrap();
    assert_eq!(bill["revision"], 1);
    assert_eq!(bill["arrival"]["t"], late);
    assert_eq!(bill["charge"], c["baseline"]["collections"][0]["charge"]);
    let before = at(received - 1);
    assert_eq!(last(&before)["closing_cash_cents"], 10_000);
    assert_eq!(last(&before)["settlements"], json!([]));
    assert_eq!(
        before["commercial"]["collections"][0]["received_ms"],
        Value::Null
    );
    let cp = path("checkpoint");
    let name = cp.to_str().unwrap();
    let prefix = parsed(run(&input, received, &["--checkpoint", name]));
    let receipt = last(&prefix);
    assert_eq!(receipt["scheduled_close"], true);
    assert_eq!(
        receipt["settlements"],
        json!([{
            "kind":"cash_moved","transfer":format!("receipt:{LEG}"),"party":"17","at_ms":received,"cents":100_000
        }])
    );
    assert_eq!(receipt["unapplied"][0]["remaining_cents"], 100_000);
    assert_eq!(balance(receipt, LEG), 135_000);
    assert_eq!(
        prefix["commercial"]["collections"][0]["applied_ms"],
        Value::Null
    );
    let after = at(applied);
    assert_eq!(after["commercial"]["management"]["periods"][0], *receipt);
    let application = last(&after);
    assert_eq!(
        application["settlements"],
        json!([{
            "kind":"cash_applied","id":format!("apply:{LEG}"),"transfer":format!("receipt:{LEG}"),
            "leg":LEG,"at_ms":applied,"cents":100_000
        }])
    );
    assert_eq!(application["closing_cash_cents"], 110_000);
    assert_eq!(application["unapplied"], json!([]));
    assert_eq!(balance(application, LEG), 35_000);
    assert_eq!(balance(application, "1:17:8:2:fuel"), 1_000);
    let resumed = parsed(run(&input, 100_000_000, &["--resume", name]));
    assert_eq!(resumed, at(100_000_000));
    assert_eq!(last(&resumed)["closing_cash_cents"], 190_000);
    assert_eq!(
        resumed["commercial"]["collections"],
        c["baseline"]["collections"]
    );
    eprintln!(
        "checkpoint between receipt {received} and application {applied} matches uninterrupted recovery with both receipts"
    );
}

fn refused(out: Output, reason: &str) {
    let err = String::from_utf8_lossy(&out.stderr);
    eprintln!("expected refusal {reason}, observed {err}");
    assert_eq!(out.status.code(), Some(2), "{err}");
    assert!(out.stdout.is_empty());
    assert!(err.contains(reason), "{err}");
}

#[test]
fn switching_is_paid_only_on_completion_and_can_settle_on_the_same_tick() {
    let mut source = scenario();
    let commercial = &mut source["commercial"];
    commercial["management"] = json!({"opening_cash_cents":10_000});
    commercial["offers"][0]["rate"]["accessorials"] =
        json!([{"kind":"switching","units":1,"cents_per_unit":1200}]);
    commercial["collections"] = json!([{
        "leg":"1:17:8:1:switching","cents":1200,"pay_after_ms":0,"apply_after_ms":0
    }]);
    let missing = parsed(run(&save("unperformed", &source), 100_000_000, &[]));
    assert_eq!(missing["commercial"]["collections"], json!([]));
    assert_eq!(
        missing["commercial"]["pricing_gaps"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(last(&missing)["closing_cash_cents"], 10_000);
    let done = 36_000_000;
    source["commercial"]["loads"][0]["work"] = json!([{"kind":"switching","units":1,"at_ms":done}]);
    let input = save("switch", &source);
    let before = parsed(run(&input, done - 1, &[]));
    assert_eq!(before["commercial"]["collections"], json!([]));
    assert_eq!(last(&before)["settlements"], json!([]));
    let at = parsed(run(&input, done, &[]));
    let action = &at["commercial"]["collections"][0];
    eprintln!("switching after arrival with missing second-car work {action}");
    for key in ["earned_ms", "received_ms", "applied_ms"] {
        assert_eq!(action[key], done);
    }
    assert_eq!(
        at["commercial"]["pricing_gaps"].as_array().unwrap().len(),
        1
    );
    assert_eq!(last(&at)["closing_cash_cents"], 11_200);
    assert_eq!(last(&at)["unapplied"], json!([]));
    assert_eq!(balance(last(&at), "1:17:8:1:switching"), 0);
}

#[test]
fn payment_alone_keeps_the_report_pending() {
    let mut source = scenario();
    source["commercial"]["management"] = json!({"opening_cash_cents":10_000});
    source["commercial"]["collections"][0]["pay_after_ms"] = json!(100_000_000);
    let input = save("delayed", &source);
    let report = parsed(run(&input, 100_000_000, &[]));
    let action = &report["commercial"]["collections"][0];
    let t = action["earned_ms"].as_i64().unwrap() + 100_000_000;
    eprintln!("only payment remains at the long cut, receipt at {t}");
    assert_eq!(report["commercial"]["pending"], true);
    assert_eq!(report["status"], "paused");
    assert_eq!(action["transfer"], Value::Null);
    assert_eq!(last(&report)["settlements"], json!([]));
    let moved = parsed(run(&input, t, &[]));
    assert_eq!(moved["commercial"]["pending"], true);
    assert_eq!(last(&moved)["closing_cash_cents"], 110_000);
    assert_eq!(last(&moved)["unapplied"][0]["remaining_cents"], 100_000);
    let done = parsed(run(&input, t + 30_000, &[]));
    assert_eq!(done["commercial"]["pending"], false);
    assert_eq!(last(&done)["unapplied"], json!([]));
}

#[test]
fn invalid_payment_preserves_the_checkpoint_and_cannot_change_between_arms() {
    let mut source = scenario();
    let original = save("original", &source);
    source["commercial"]["collections"][0]["cents"] = json!(135_001);
    let input = save("excess", &source);
    let cp = path("last-good");
    let name = cp.to_str().unwrap();
    let save_prefix = |t| run(&input, t, &["--checkpoint", name]);
    parsed(save_prefix(32_000_000));
    let bytes = fs::read(&cp).unwrap();
    refused(save_prefix(100_000_000), "collection exceeds earned amount");
    assert_eq!(fs::read(&cp).unwrap(), bytes);
    refused(
        run(&original, 100_000_000, &["--resume", name]),
        "different scenario",
    );
    refused(
        compare(&original, 0, &["--candidate", input.to_str().unwrap()]),
        "identical commercial demand and terms",
    );
    source["commercial"]["collections"][0]["leg"] = json!("1:17:8:2:storage");
    refused(
        run(&save("unquoted", &source), 0, &[]),
        "collection needs a quoted leg",
    );
    source["commercial"]["collections"][0]["leg"] = json!("1:17:8:1:linehaul");
    refused(
        run(&save("conflict", &source), 0, &[]),
        "manual settlement conflicts",
    );
}

#[test]
fn manual_only_scenarios_preserve_the_original_output() {
    let mut input: Value = serde_json::from_str(INPUT).unwrap();
    let manual = save("manual", &input);
    let original = parsed(run(&manual, 100_000_000, &[]));
    input["commercial"]["collections"] = json!([]);
    let empty = save("empty", &input);
    let control = parsed(run(&empty, 100_000_000, &[]));
    assert_eq!(original["commercial"], control["commercial"]);
    assert!(original["commercial"].get("collections").is_none());
    assert_eq!(last(&original)["closing_cash_cents"], 90_000);
    let paired = parsed(compare(
        &manual,
        32_000_000,
        &["--candidate", empty.to_str().unwrap()],
    ));
    for side in ["baseline", "candidate"] {
        assert!(paired["commercial"][side].get("collections").is_none());
    }
    eprintln!("unchanged dated settlements, including both applications for car 1");
}

#[test]
fn demurrage_collection_follows_the_spot_queue_before_the_empty_report() {
    let mut source: Value = serde_json::from_str(include_str!(
        "../../fixtures/shortline/customer-cycle-journey.json"
    ))
    .unwrap();
    // Both cars make the express. Only the destination spot count changes.
    source["physical"]["yards"][1]["servers"] = json!(2);
    source["commercial"]["collections"] = json!([
        {"leg":"1:17:8:2:demurrage","cents":2500,"pay_after_ms":60_000,"apply_after_ms":0},
        {"leg":"1:17:8:2:fuel","cents":1000,"pay_after_ms":0,"apply_after_ms":0}
    ]);
    let input = save("spot", &source);
    let paired = |t| parsed(compare(&input, t, &["--add-spot-at-site", "19"]));
    let full = paired(100_000_000);
    assert_eq!(full["unchanged_arrival"], 2);
    let job = &full["cars"][1]["unloading"];
    let mut times = Vec::new();
    for side in ["candidate", "baseline"] {
        let completion = job[side]["completed_event"]["t"].as_i64().unwrap();
        let trace = &full["commercial"][side]["collections"];
        assert_eq!(trace.as_array().unwrap().len(), 2);
        assert_eq!(trace[0]["leg"], "1:17:8:2:fuel");
        assert_eq!(trace[0]["earned_ms"], job[side]["arrival_event"]["t"]);
        assert_eq!(trace[1]["leg"], "1:17:8:2:demurrage");
        assert_eq!(trace[1]["earned_ms"], completion);
        assert_eq!(trace[1]["received_ms"], completion + 60_000);
        times.push(completion + 60_000);
    }
    assert!(times[0] < times[1]);
    eprintln!(
        "same train, payment with 2 spots at {}, with 1 at {}",
        times[0], times[1]
    );
    for (t, delta) in [(times[0] - 1, "0"), (times[0], "2500"), (times[1], "0")] {
        let report = paired(t);
        assert_eq!(
            report["commercial"]["closing_cash_cents"]["candidate_minus_baseline"],
            delta
        );
        if t == times[0] {
            let customer = &report["cars"][1]["unloading"];
            assert!(customer["candidate"]["reported_event"].is_null());
            assert!(customer["baseline"]["completed_event"].is_null());
            assert_eq!(
                report["commercial"]["baseline"]["collections"]
                    .as_array()
                    .unwrap()
                    .len(),
                1
            );
        }
    }
}
