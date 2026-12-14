//! Physical customer work earns detention at completion, before empty-stock reporting.
use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FINISH: i64 = 100_000_000;
const UNLOADING: i64 = 1_200_000;
const BASIS: &str = "committed_physical_placement_and_unloading_completion";

fn path(label: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "detention-{label}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn run(label: &str, scenario: &Value, until: i64, extra: &[&str]) -> Output {
    let input = path(label);
    fs::write(&input, serde_json::to_vec(scenario).unwrap()).unwrap();
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(input)
        .args(["--until-ms", &until.to_string()])
        .args(extra)
        .output()
        .unwrap()
}

fn parsed(output: Output) -> Value {
    assert!(
        output.status.success(),
        "physical detention command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn terms() -> Value {
    json!({"serving_class":"class_iii", "notice_ms":0,
        "free_hours":0, "first_days":4, "first_cents":5000, "later_cents":10000})
}

fn fixture() -> Value {
    let mut value: Value = serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/customer-cycle-journey.json"
    ))
    .unwrap();
    value["commercial"]["offers"][0]["rate"]["demurrage"] = terms();
    value["commercial"]["management"]["settlements"] = json!([]);
    value["commercial"]["management"]["close_ms"] = json!([]);
    value
}

fn direct() -> Value {
    let mut value = fixture();
    value["commercial"]["offers"][0]["rfq"]["lane"]["destination"] = json!(2);
    value["commercial"]["supply"]["instructions"][0]["destination"] = json!(2);
    value["batches"] = json!([]);
    value["physical"]["onward"] = json!([]);
    value["timetable"]["connections"] = json!([]);
    value["timetable"]["services"]
        .as_array_mut()
        .unwrap()
        .truncate(1);
    value["capacities"].as_array_mut().unwrap().truncate(1);
    value["capacities"][0]["cars"] = json!(2);
    value["unloading"]["sites"][0]["yard"] = json!(2);
    value
}

fn car<'a>(report: &'a Value, serial: &str) -> &'a Value {
    report["unloading"]["cars"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == serial)
        .unwrap_or_else(|| panic!("missing physical car {serial}: {report}"))
}

fn released<'a>(report: &'a Value, serial: &str) -> &'a Value {
    report["commercial"]["released_cars"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == serial)
        .unwrap_or_else(|| panic!("missing commercial car {serial}: {report}"))
}

fn tick(row: &Value, field: &str) -> i64 {
    row[field]["t"]
        .as_i64()
        .unwrap_or_else(|| panic!("missing committed {field}: {row}"))
}

fn charges(report: &Value, detention: bool) -> Vec<Value> {
    report["commercial"]["charges"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| (row["line"]["code"] == "demurrage") == detention)
        .cloned()
        .collect()
}

fn charged<'a>(report: &'a Value, serial: u64) -> &'a Value {
    report["commercial"]["charges"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == serial && row["line"]["code"] == "demurrage")
        .unwrap_or_else(|| panic!("missing detention charge for car {serial}: {report}"))
}

fn period(report: &Value, through: i64) -> &Value {
    report["commercial"]["management"]["periods"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["through_ms"] == through)
        .unwrap_or_else(|| panic!("missing management period {through}: {report}"))
}

fn open_item<'a>(period: &'a Value, leg: &str) -> &'a Value {
    period["open_items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["leg"] == leg)
        .unwrap_or_else(|| panic!("missing open item {leg}: {period}"))
}

#[test]
fn physical_completion_earns_detention_without_waiting_for_the_empty_report() {
    let scenario = direct();
    let whole = parsed(run("complete", &scenario, FINISH, &[]));
    let first = tick(car(&whole, "1"), "completed_event");
    let second = tick(car(&whole, "2"), "completed_event");
    assert!(second > first);
    assert_eq!(
        tick(car(&whole, "2"), "started_event"),
        first,
        "the second car must actually queue for the occupied customer spot"
    );
    let before = parsed(run("before-completion", &scenario, first - 1, &[]));
    assert_eq!(charges(&before, false).len(), 4);
    assert!(charges(&before, true).is_empty());
    assert_eq!(before["commercial"]["recognized_cents"], 272_000);
    assert_eq!(before["commercial"]["pending"], true);
    for serial in ["1", "2"] {
        assert_eq!(released(&before, serial)["detention"]["basis"], BASIS);
        assert!(released(&before, serial)["detention"]["episode"].is_null());
    }
    let completed = parsed(run("at-completion", &scenario, first, &[]));
    assert_eq!(charges(&completed, false), charges(&before, false));
    assert_eq!(charges(&completed, true).len(), 1);
    assert_eq!(charged(&completed, 1)["earned_ms"], first);
    assert_eq!(completed["commercial"]["recognized_cents"], 277_000);
    assert_eq!(car(&completed, "1")["status"], "empty_unreported");
    assert!(
        completed["unloading"]["inventory"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(car(&completed, "1")["reported_event"].is_null());
    assert_eq!(
        released(&completed, "1")["detention"]["episode"],
        json!({"placed_ms":tick(car(&whole, "1"), "placed_event"), "released_ms":first})
    );
    let both = parsed(run("both-completed", &scenario, second, &[]));
    assert_eq!(charges(&both, true).len(), 2);
    assert_eq!(both["commercial"]["recognized_cents"], 282_000);
    assert_eq!(both["commercial"]["pending"], false);
    assert_eq!(both["unloading"]["pending"], true);
    assert_eq!(
        both["commercial"]["charges"],
        whole["commercial"]["charges"]
    );
    for serial in [1, 2] {
        let row = charged(&whole, serial);
        let physical = car(&whole, &serial.to_string());
        assert_eq!(row["earned_ms"], physical["completed_event"]["t"]);
        assert_eq!(row["line"]["amount_cents"], 5_000);
        assert_eq!(
            row["line"]["basis"],
            json!({"kind":"detention", "elapsed_ms":UNLOADING, "days":1})
        );
    }
    let mut held = scenario;
    held["capacities"][0]["cars"] = json!(0);
    let stopped = parsed(run("capacity-held", &held, FINISH, &[]));
    assert_eq!(stopped["commercial"]["charges"], json!([]));
    assert_eq!(stopped["commercial"]["pending"], true);
    for serial in ["1", "2"] {
        assert!(released(&stopped, serial)["detention"]["episode"].is_null());
        assert_eq!(car(&stopped, serial)["status"], "awaiting_destination");
    }
    eprintln!(
        "detention is earned once at committed completion, independently of empty reporting and capacity-held demand"
    );
}

#[test]
fn waiting_spotting_and_report_latency_do_not_extend_the_customer_detention_clock() {
    let scenario = direct();
    let control = parsed(run("clock-control", &scenario, FINISH, &[]));
    let mut slower_spotting = scenario.clone();
    for job in slower_spotting["unloading"]["jobs"].as_array_mut().unwrap() {
        job["spot_ms"] = json!(3_600_000);
    }
    let slow = parsed(run("slow-spotting", &slower_spotting, FINISH, &[]));
    for serial in [1, 2] {
        let name = serial.to_string();
        let physical = car(&slow, &name);
        assert!(tick(physical, "completed_event") > tick(car(&control, &name), "completed_event"));
        assert_eq!(
            physical["arrival_event"],
            car(&control, &name)["arrival_event"]
        );
        assert_eq!(
            charged(&slow, serial)["line"],
            charged(&control, serial)["line"]
        );
        assert_eq!(
            charged(&slow, serial)["charge"],
            charged(&control, serial)["charge"]
        );
        assert_eq!(
            charged(&slow, serial)["earned_ms"],
            physical["completed_event"]["t"]
        );
        assert_eq!(
            tick(physical, "completed_event") - tick(physical, "placed_event"),
            UNLOADING
        );
    }
    assert!(tick(car(&slow, "2"), "started_event") > tick(car(&slow, "2"), "setout_event") + 1);
    let mut late_report = scenario;
    for job in late_report["unloading"]["jobs"].as_array_mut().unwrap() {
        job["report_lag_ms"] = json!(172_800_000);
    }
    let before_reports = parsed(run("two-day-report-delay", &late_report, FINISH, &[]));
    assert!(
        before_reports["unloading"]["inventory"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(before_reports["commercial"]["pending"], false);
    assert_eq!(before_reports["unloading"]["pending"], true);
    assert_eq!(
        before_reports["commercial"]["charges"],
        control["commercial"]["charges"]
    );
    let reported = parsed(run(
        "reported-two-days-later",
        &late_report,
        300_000_000,
        &[],
    ));
    assert_eq!(reported["unloading"]["reported_empty_cars"], 2);
    assert_eq!(
        reported["commercial"]["charges"],
        control["commercial"]["charges"]
    );
    eprintln!(
        "customer queue, one-hour spotting and two-day report delay do not enter the placement-to-completion charge clock"
    );
}

#[test]
fn financial_prefixes_resume_identically_before_and_after_customer_completion() {
    let scenario = fixture();
    let whole = parsed(run("through-financial-whole", &scenario, FINISH, &[]));
    assert_eq!(charges(&whole, true).len(), 2);
    for until in [
        tick(car(&whole, "1"), "placed_event"),
        tick(car(&whole, "1"), "completed_event"),
    ] {
        let checkpoint = path("financial-prefix");
        let prefix = parsed(run(
            "financial-prefix",
            &scenario,
            until,
            &["--checkpoint", checkpoint.to_str().unwrap()],
        ));
        let saved = fs::read(&checkpoint).unwrap();
        let resume = ["--resume", checkpoint.to_str().unwrap()];
        assert_eq!(
            parsed(run("same-financial-prefix", &scenario, until, &resume)),
            prefix
        );
        let resumed = parsed(run("financial-resumed", &scenario, FINISH, &resume));
        assert_eq!(
            resumed, whole,
            "resume changed charges, evidence or management history"
        );
        assert_eq!(
            fs::read(&checkpoint).unwrap(),
            saved,
            "resume rewrote its source checkpoint"
        );
    }
    eprintln!(
        "through freight replays identical charges and accounting from unloading and empty-unreported checkpoints"
    );
}

#[test]
fn completion_recognition_respects_closed_periods_and_cash_requires_real_settlement() {
    let mut scenario = direct();
    let timing = parsed(run("management-timing", &scenario, FINISH, &[]));
    let first = tick(car(&timing, "1"), "completed_event");
    let second = tick(car(&timing, "2"), "completed_event");
    let first_leg = charged(&timing, 1)["leg"].as_str().unwrap();
    let second_leg = charged(&timing, 2)["leg"].as_str().unwrap();
    scenario["commercial"]["management"]["close_ms"] = json!([first - 1, first, second]);
    let whole = parsed(run("closed-periods", &scenario, FINISH, &[]));
    let before = parsed(run("closed-before", &scenario, first - 1, &[]));
    assert_eq!(period(&before, first - 1), period(&whole, first - 1));
    assert!(
        period(&whole, first - 1)["open_items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["family"] != "demurrage")
    );
    let at_first = parsed(run("closed-at", &scenario, first, &[]));
    assert_eq!(period(&at_first, first), period(&whole, first));
    let first_item = open_item(period(&whole, first), first_leg);
    assert_eq!(first_item["recognized_at_ms"], first);
    assert_eq!(first_item["recognized_cents"], 5_000);
    assert_eq!(first_item["closing_cents"], 5_000);
    let carried = open_item(period(&whole, second), first_leg);
    assert_eq!(carried["opening_cents"], 5_000);
    assert_eq!(carried["recognized_cents"], 0);
    assert_eq!(
        open_item(period(&whole, second), second_leg)["recognized_cents"],
        5_000
    );
    for p in whole["commercial"]["management"]["periods"]
        .as_array()
        .unwrap()
    {
        assert_eq!(p["closing_cash_cents"], 10_000);
        assert_eq!(p["receipts_cents"], 0);
        assert_eq!(p["payments_cents"], 0);
    }
    let paid_at = second + 1;
    let applied_at = paid_at + 1;
    scenario["commercial"]["management"]["settlements"] = json!([
        {"kind":"cash_moved", "transfer":"detention-payment", "party":"17", "at_ms":paid_at, "cents":5000},
        {"kind":"cash_applied", "id":"detention-application", "transfer":"detention-payment",
         "leg":first_leg, "at_ms":applied_at, "cents":5000}
    ]);
    let transferred = parsed(run("detention-receipt", &scenario, paid_at, &[]));
    let receipt = period(&transferred, paid_at);
    assert_eq!(receipt["closing_cash_cents"], 15_000);
    assert_eq!(receipt["receipts_cents"], 5_000);
    assert_eq!(receipt["unapplied"][0]["remaining_cents"], 5_000);
    assert_eq!(open_item(receipt, first_leg)["closing_cents"], 5_000);
    let applied = parsed(run("detention-applied", &scenario, applied_at, &[]));
    let settled = period(&applied, applied_at);
    assert_eq!(settled["closing_cash_cents"], 15_000);
    assert_eq!(settled["unapplied"], json!([]));
    assert_eq!(open_item(settled, first_leg)["cash_applied_cents"], 5_000);
    assert_eq!(open_item(settled, first_leg)["closing_cents"], 0);
    assert_eq!(
        applied["commercial"]["charges"],
        whole["commercial"]["charges"]
    );
    for through in [first - 1, first, second] {
        assert_eq!(period(&applied, through), period(&whole, through));
    }
    eprintln!(
        "actual completion earns a receivable in its inclusive close; later cash and application preserve earlier periods"
    );
}

#[test]
fn physical_unloading_without_a_quoted_detention_term_never_adds_financial_work() {
    let mut scenario = direct();
    scenario["commercial"]["offers"][0]["rate"]["demurrage"] = Value::Null;
    let whole = parsed(run("no-detention-term", &scenario, FINISH, &[]));
    assert_eq!(charges(&whole, false).len(), 4);
    assert!(charges(&whole, true).is_empty());
    assert_eq!(whole["commercial"]["recognized_cents"], 272_000);
    assert_eq!(whole["commercial"]["pricing_gaps"], json!([]));
    for serial in ["1", "2"] {
        assert_eq!(released(&whole, serial)["detention"]["basis"], BASIS);
        assert_eq!(
            released(&whole, serial)["detention"]["episode"]["released_ms"],
            car(&whole, serial)["completed_event"]["t"]
        );
    }
    let arrival = tick(car(&whole, "1"), "arrival_event");
    let delivered = parsed(run("no-term-at-arrival", &scenario, arrival, &[]));
    assert_eq!(delivered["commercial"]["pending"], false);
    assert_eq!(delivered["unloading"]["pending"], true);
    assert_eq!(
        delivered["commercial"]["charges"],
        whole["commercial"]["charges"]
    );
    eprintln!(
        "unquoted physical work retains its evidence without creating a charge or pending financial obligation"
    );
}

#[test]
fn missing_detention_authority_stays_a_scoped_gap_and_preserves_freight_revenue() {
    for (field, value, reason) in [
        ("notice_ms", Value::Null, "missing_prior_notice"),
        ("serving_class", Value::Null, "missing_serving_class"),
        (
            "serving_class",
            json!("class_i"),
            "class_i_invoice_required",
        ),
    ] {
        let mut scenario = direct();
        scenario["commercial"]["offers"][0]["rate"]["demurrage"][field] = value;
        let whole = parsed(run(reason, &scenario, FINISH, &[]));
        assert_eq!(charges(&whole, false).len(), 4);
        assert!(
            charges(&whole, true).is_empty(),
            "missing {field} became a zero-valued detention charge"
        );
        assert_eq!(whole["commercial"]["recognized_cents"], 272_000);
        let gaps = whole["commercial"]["pricing_gaps"].as_array().unwrap();
        assert_eq!(gaps.len(), 2);
        for gap in gaps {
            assert_eq!(gap["gap"]["code"], "demurrage");
            assert_eq!(gap["gap"]["reason"], reason);
        }
        let first = tick(car(&whole, "1"), "completed_event");
        let before = parsed(run(
            "authority-before-completion",
            &scenario,
            first - 1,
            &[],
        ));
        assert_eq!(before["commercial"]["pricing_gaps"], json!([]));
        assert_eq!(charges(&before, false), charges(&whole, false));
        assert_eq!(before["commercial"]["pending"], true);
        assert_eq!(whole["commercial"]["pending"], false);
    }
    eprintln!(
        "missing prior notice, unknown class and unsupported Class I evidence remain scoped gaps after actual completion"
    );
}

#[test]
fn authored_detention_cannot_override_physical_work_and_unconfigured_legacy_cars_keep_their_evidence()
 {
    let mut legacy: Value = serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/commercial-journey.json"
    ))
    .unwrap();
    legacy["commercial"]["management"]["settlements"] = json!([]);
    legacy["commercial"]["management"]["close_ms"] = json!([]);
    legacy["commercial"]["offers"][0]["rate"]["demurrage"] = terms();
    let timing = parsed(run("legacy-arrival", &legacy, FINISH, &[]));
    let placed = tick(released(&timing, "1"), "arrival") + 300_000;
    legacy["commercial"]["loads"][0]["detention"] =
        json!({"placed_ms":placed, "released_ms":placed + UNLOADING});
    let authored = parsed(run("legacy-authored", &legacy, FINISH, &[]));
    assert_eq!(charges(&authored, true).len(), 1);
    assert_eq!(charged(&authored, 1)["earned_ms"], placed + UNLOADING);
    assert!(released(&authored, "1").get("detention").is_none());

    let mut conflicting = legacy.clone();
    conflicting["unloading"] = fixture()["unloading"].clone();
    let checkpoint = path("refused-checkpoint");
    let output = run(
        "conflicting-evidence",
        &conflicting,
        0,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    );
    assert!(
        !output.status.success(),
        "accepted two competing detention histories before the car was released"
    );
    assert!(
        output.stdout.is_empty(),
        "refusal published partial financial results"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("authored detention conflicts with physical unloading"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!checkpoint.exists(), "refusal wrote a checkpoint");

    let mut mixed = legacy;
    mixed["unloading"] = fixture()["unloading"].clone();
    mixed["unloading"]["jobs"]
        .as_array_mut()
        .unwrap()
        .retain(|job| job["car"] == 2);
    mixed["unloading"]["inventory"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["car"] == 2);
    let report = parsed(run("mixed-evidence", &mixed, FINISH, &[]));
    assert_eq!(charges(&report, true).len(), 2);
    assert_eq!(charged(&report, 1), charged(&authored, 1));
    assert!(released(&report, "1").get("detention").is_none());
    assert_eq!(released(&report, "2")["detention"]["basis"], BASIS);
    assert_eq!(
        charged(&report, 2)["earned_ms"],
        car(&report, "2")["completed_event"]["t"]
    );
    eprintln!(
        "conflicting physical/authored detention is refused before release; other cars retain their explicit legacy evidence"
    );
}
