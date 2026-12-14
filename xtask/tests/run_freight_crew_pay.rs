//! Real freight execution earns synthetic crew pay only at committed release.
//! These checks join duty evidence, deterministic pricing, dated payables,
//! settlement cash and checkpoint replay through the public command.
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/crew-pay-journey.json");
const FINISH: i64 = 100_000_000;

fn path(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "freight-crew-pay-{name}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn fixture() -> Value {
    serde_json::from_slice(FIXTURE).unwrap()
}

fn input(name: &str, scenario: &Value) -> PathBuf {
    let file = path(name);
    fs::write(&file, serde_json::to_vec(scenario).unwrap()).unwrap();
    file
}

fn run(file: &Path, until: i64, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(file)
        .args(["--until-ms", &until.to_string()])
        .args(extra)
        .output()
        .unwrap()
}

fn parsed(output: Output) -> Value {
    assert!(
        output.status.success(),
        "crew pay execution failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn refused(output: Output, reason: &str) {
    assert!(!output.status.success(), "invalid crew pay was accepted");
    assert!(
        output.stdout.is_empty(),
        "refusal published a successful report"
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains(reason), "expected {reason} in {error}");
}

fn integer(value: &Value) -> i64 {
    value
        .as_i64()
        .unwrap_or_else(|| panic!("missing exact integer: {value}"))
}

fn serial(value: &Value) -> u64 {
    serde_json::from_value::<frr_core::key::EntityKey>(value.clone())
        .unwrap()
        .serial()
}

fn crews(report: &Value) -> &Value {
    if report["onward"]["crews"].is_null() {
        &report["physical"]["crews"]
    } else {
        &report["onward"]["crews"]
    }
}

fn duties(report: &Value) -> &[Value] {
    crews(report)["actual_duties"].as_array().unwrap()
}

fn payroll(report: &Value) -> &Value {
    &report["commercial"]["crew_pay"]
}

fn charges(report: &Value) -> &[Value] {
    payroll(report)["charges"].as_array().unwrap()
}

fn own_duty(report: &Value, duty: &Value) -> bool {
    let train = serial(&duty["train"]).to_string();
    let coverage = crews(report)["coverage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["train"].as_str() == Some(train.as_str()))
        .expect("actual duty must identify an operating assignment");
    coverage["operating_carrier"] == payroll(report)["carrier"]
}

fn duty_id(duty: &Value) -> Value {
    json!({
        "employee": duty["employee"],
        "train": duty["train"],
        "assignment": duty["assignment"][0],
        "assignment_version": duty["assignment"][1],
    })
}

// This fixture's 3600 cents/hour is exactly one cent per second. Round each
// actual activity total to nearest cent, with ties going to the even cent.
fn fixture_cents(milliseconds: i64) -> i64 {
    let whole = milliseconds / 1000;
    let remainder = milliseconds % 1000;
    whole + i64::from(remainder > 500 || (remainder == 500 && whole % 2 != 0))
}

fn expected_charges(report: &Value) -> Vec<Value> {
    let mut expected = Vec::new();
    for duty in duties(report) {
        if !own_duty(report, duty) || duty["released_by"].is_null() {
            continue;
        }
        let mut quantities = BTreeMap::<String, i64>::new();
        for activity in duty["closed"].as_array().unwrap() {
            let record = &activity["record"];
            let quantity = quantities
                .entry(record["activity"].as_str().unwrap().to_owned())
                .or_default();
            *quantity += integer(&record["to"]) - integer(&record["from"]);
        }
        let prefix = format!(
            "crew:{}:{}:{}",
            serial(&duty["employee"]),
            integer(&duty["assignment"][0]),
            integer(&duty["assignment"][1])
        );
        let mut line = |kind: String, quantity_ms: i64, cents: i64| {
            expected.push(json!({
                "duty": duty_id(duty),
                "rate_id": "synthetic-crew",
                "rate_version": 1,
                "kind": kind,
                "quantity_ms": quantity_ms,
                "cents": cents,
                "earned_at": duty["released_by"]["t"],
                "earned_by": duty["released_by"],
                "leg": format!("{prefix}:{kind}"),
            }));
        };
        line("start".into(), 0, 100);
        for (activity, quantity_ms) in quantities {
            if activity != "rest" {
                line(
                    format!("activity:{activity}"),
                    quantity_ms,
                    fixture_cents(quantity_ms),
                );
            }
        }
    }
    expected.sort_by(|a, b| a["leg"].as_str().cmp(&b["leg"].as_str()));
    expected
}

fn assert_exact_cost(report: &Value) -> i64 {
    let expected = expected_charges(report);
    let mut actual = charges(report).to_vec();
    actual.sort_by(|a, b| a["leg"].as_str().cmp(&b["leg"].as_str()));
    assert_eq!(
        actual, expected,
        "pay must use current closed duties once, with their actual release event"
    );
    let cost = charges(report)
        .iter()
        .map(|row| integer(&row["cents"]))
        .sum();
    assert_eq!(payroll(report)["recognized_cents"], cost);
    assert_eq!(report["commercial"]["recognized_crew_cost_cents"], cost);
    cost
}

#[test]
fn released_work_is_priced_once_despite_prior_history_and_composed_replay() {
    let report = parsed(run(&input("complete", &fixture()), FINISH, &[]));
    assert_eq!(report["status"], "completed");
    assert_eq!(duties(&report).len(), 8);
    assert_eq!(
        charges(&report).len(),
        40,
        "one start and four activities per duty"
    );
    assert_eq!(payroll(&report)["pricing_gaps"], json!([]));
    assert_eq!(payroll(&report)["pending_duties"], json!([]));
    assert_eq!(payroll(&report)["complete_for_reported_duties"], true);

    for employee in [101, 102] {
        let tours = duties(&report)
            .iter()
            .filter(|row| serial(&row["employee"]) == employee)
            .collect::<Vec<_>>();
        assert_eq!(tours.len(), 2, "fixture must actually reuse the employee");
        let recovery = tours.iter().find(|row| serial(&row["train"]) == 4).unwrap();
        let history = recovery["history"]["records"].as_array().unwrap();
        assert!(history.iter().any(|row| row["activity"] == "operating"));
        assert!(history.iter().any(|row| row["activity"] == "rest"));
    }
    assert!(report["physical"].is_object());
    let trains: BTreeSet<_> = report["onward"]["crews"]["actual_duties"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| serial(&row["train"]))
        .collect();
    assert_eq!(
        trains,
        BTreeSet::from([1, 2, 3, 4]),
        "the composed replay must price both inbound and onward work"
    );
    let cost = assert_exact_cost(&report);
    assert!(
        cost > 800,
        "actual time must add to the eight start payments"
    );
    let legs: BTreeSet<_> = charges(&report)
        .iter()
        .map(|row| row["leg"].as_str().unwrap())
        .collect();
    assert_eq!(
        legs.len(),
        charges(&report).len(),
        "no duplicated economic leg"
    );

    let commercial = &report["commercial"];
    assert_eq!(commercial["recognized_cents"], 272_000);
    assert_eq!(commercial["revenue_less_crew_cost_cents"], 272_000 - cost);
    let periods = commercial["management"]["periods"].as_array().unwrap();
    for period in periods {
        assert_eq!(period["closing_cash_cents"], 10_000);
        assert_eq!(period["receipts_cents"], 0);
        assert_eq!(period["payments_cents"], 0);
    }
    let payables = periods.last().unwrap()["open_items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["family"] == "crew_pay")
        .collect::<Vec<_>>();
    assert_eq!(payables.len(), 40);
    for charge in charges(&report) {
        let payable = payables
            .iter()
            .find(|row| row["leg"] == charge["leg"])
            .unwrap();
        assert_eq!(payable["recognized_at_ms"], charge["earned_at"]);
        assert_eq!(
            payable["party"],
            format!("crew:{}", serial(&charge["duty"]["employee"]))
        );
        assert_eq!(
            integer(&payable["closing_cents"]),
            -integer(&charge["cents"])
        );
    }
    eprintln!(
        "eight released duties create forty unique payables; prior history is excluded, both freight phases are priced once, and cash remains unchanged"
    );
}

#[test]
fn pay_appears_at_final_release_and_never_for_future_or_open_work() {
    let file = input("release-boundary", &fixture());
    let full = parsed(run(&file, FINISH, &[]));
    let reported = duties(&full)
        .iter()
        .map(|row| integer(&row["reported_by"]["t"]))
        .min()
        .unwrap();
    let released = duties(&full)
        .iter()
        .map(|row| integer(&row["released_by"]["t"]))
        .min()
        .unwrap();
    let future = parsed(run(&file, reported - 1, &[]));
    assert_eq!(payroll(&future)["charges"], json!([]));
    assert_eq!(payroll(&future)["pending_duties"], json!([]));
    assert_eq!(payroll(&future)["recognized_cents"], 0);

    let before = parsed(run(&file, released - 1, &[]));
    assert!(!duties(&before).is_empty());
    assert_eq!(payroll(&before)["charges"], json!([]));
    assert_eq!(payroll(&before)["recognized_cents"], 0);
    assert!(
        !payroll(&before)["pending_duties"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(payroll(&before)["complete_for_reported_duties"], false);
    assert!(before["commercial"]["revenue_less_crew_cost_cents"].is_null());
    let at = parsed(run(&file, released, &[]));
    assert!(assert_exact_cost(&at) > 0);
    for charge in charges(&at) {
        assert_eq!(integer(&charge["earned_at"]), released);
        assert_eq!(charge["earned_by"]["t"], charge["earned_at"]);
        assert!(
            charges(&full).contains(charge),
            "later work repriced an old duty"
        );
    }
    eprintln!(
        "unreported and open duties earn no payable; all completed components appear together at the exact release tick"
    );
}

#[test]
fn missing_rates_remain_visible_and_explicit_unpaid_activity_is_distinct() {
    let mut scenario = fixture();
    let full = parsed(run(&input("rate-control", &scenario), FINISH, &[]));
    let original = assert_exact_cost(&full);
    scenario["commercial"]["crew_pay"]["rates"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["employee"] != 101);
    let missing = parsed(run(&input("missing-employee", &scenario), FINISH, &[]));
    let gaps = payroll(&missing)["pricing_gaps"].as_array().unwrap();
    assert_eq!(
        gaps.len(),
        2,
        "both duties of the unrated reused employee need gaps"
    );
    for gap in gaps {
        assert_eq!(serial(&gap["duty"]["employee"]), 101);
        assert_eq!(gap["reason"], "missing_rate");
    }
    assert!(
        charges(&missing)
            .iter()
            .all(|row| serial(&row["duty"]["employee"]) != 101)
    );
    let excluded: i64 = charges(&full)
        .iter()
        .filter(|row| serial(&row["duty"]["employee"]) == 101)
        .map(|row| integer(&row["cents"]))
        .sum();
    assert_eq!(payroll(&missing)["recognized_cents"], original - excluded);
    assert_eq!(payroll(&missing)["complete_for_reported_duties"], false);
    assert!(missing["commercial"]["revenue_less_crew_cost_cents"].is_null());

    let mut scenario = fixture();
    for rate in scenario["commercial"]["crew_pay"]["rates"]
        .as_array_mut()
        .unwrap()
    {
        rate["activities"]
            .as_array_mut()
            .unwrap()
            .retain(|row| row["activity"] != "operating");
    }
    let missing = parsed(run(&input("missing-activity", &scenario), FINISH, &[]));
    let gaps = payroll(&missing)["pricing_gaps"].as_array().unwrap();
    assert_eq!(gaps.len(), 8);
    assert!(
        gaps.iter()
            .all(|row| row["reason"] == "missing_activity_rate"
                && row["kind"] == "activity:operating")
    );
    assert_eq!(charges(&missing).len(), 32);
    assert!(missing["commercial"]["revenue_less_crew_cost_cents"].is_null());
    for rate in scenario["commercial"]["crew_pay"]["rates"]
        .as_array_mut()
        .unwrap()
    {
        rate["activities"]
            .as_array_mut()
            .unwrap()
            .push(json!({"activity":"operating", "cents_per_hour":0}));
    }
    let unpaid = parsed(run(&input("explicit-unpaid", &scenario), FINISH, &[]));
    assert_eq!(payroll(&unpaid)["pricing_gaps"], json!([]));
    assert_eq!(payroll(&unpaid)["complete_for_reported_duties"], true);
    assert_eq!(
        payroll(&unpaid)["recognized_cents"],
        payroll(&missing)["recognized_cents"]
    );
    assert_eq!(charges(&unpaid).len(), 32);
    assert!(unpaid["commercial"]["revenue_less_crew_cost_cents"].is_i64());
    eprintln!(
        "missing employee and activity prices expose specific incomplete duties; an authored zero rate removes the gap without inventing a payable"
    );
}

#[test]
fn wage_payment_moves_cash_only_on_transfer_and_application_clears_the_payable() {
    let mut scenario = fixture();
    let control = parsed(run(&input("payment-control", &scenario), FINISH, &[]));
    let cost = assert_exact_cost(&control);
    let charge = charges(&control)
        .iter()
        .find(|row| {
            serial(&row["duty"]["employee"]) == 101
                && serial(&row["duty"]["train"]) == 1
                && row["kind"] == "activity:operating"
        })
        .unwrap();
    let amount = integer(&charge["cents"]);
    let leg = charge["leg"].as_str().unwrap();
    scenario["commercial"]["management"]["settlements"] = json!([
        {"kind":"cash_moved", "transfer":"crew-payment", "party":"crew:101",
         "at_ms":80_000_000, "cents":-amount},
        {"kind":"cash_applied", "id":"crew-application", "transfer":"crew-payment",
         "leg":leg, "at_ms":80_000_001, "cents":amount}
    ]);
    let file = input("dated-payment", &scenario);
    let before = parsed(run(&file, 79_999_999, &[]));
    assert_eq!(
        before["commercial"]["management"]["periods"][1]["closing_cash_cents"],
        10_000
    );
    let transferred = parsed(run(&file, 80_000_000, &[]));
    let last = transferred["commercial"]["management"]["periods"]
        .as_array()
        .unwrap()
        .last()
        .unwrap();
    assert_eq!(last["closing_cash_cents"], 10_000 - amount);
    assert_eq!(last["unapplied"][0]["remaining_cents"], -amount);
    let still_owed = last["open_items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["leg"] == leg)
        .unwrap();
    assert_eq!(still_owed["closing_cents"], -amount);

    let paid = parsed(run(&file, FINISH, &[]));
    assert_eq!(
        charges(&paid),
        charges(&control),
        "payment cannot change earned wages"
    );
    let periods = paid["commercial"]["management"]["periods"]
        .as_array()
        .unwrap();
    assert_eq!(
        periods[0],
        control["commercial"]["management"]["periods"][0]
    );
    let last = periods.last().unwrap();
    assert_eq!(last["closing_cash_cents"], 10_000 - amount);
    assert_eq!(last["payments_cents"], amount);
    assert_eq!(last["unapplied"], json!([]));
    let rows = last["open_items"].as_array().unwrap();
    let settled = rows.iter().find(|row| row["leg"] == leg).unwrap();
    assert_eq!(settled["cash_applied_cents"], -amount);
    assert_eq!(settled["closing_cents"], 0);
    let owed: i64 = rows
        .iter()
        .filter(|row| row["family"] == "crew_pay")
        .map(|row| integer(&row["closing_cents"]))
        .sum();
    assert_eq!(owed, -(cost - amount));
    eprintln!(
        "dated cash movement and its later application remain separate; settling one wage leg leaves other payables and the earlier close intact"
    );
}

#[test]
fn payroll_checkpoint_replays_exactly_and_refuses_changed_rate_history() {
    let mut scenario = fixture();
    let file = input("checkpoint", &scenario);
    let full = parsed(run(&file, FINISH, &[]));
    let released = duties(&full)
        .iter()
        .map(|row| integer(&row["released_by"]["t"]))
        .min()
        .unwrap();
    let checkpoint = path("crew.snapshot");
    let name = checkpoint.to_str().unwrap();
    let before = parsed(run(&file, released - 1, &["--checkpoint", name]));
    assert_eq!(payroll(&before)["recognized_cents"], 0);
    let resumed = parsed(run(&file, FINISH, &["--resume", name]));
    assert_eq!(
        resumed, full,
        "checkpoint split changed duty pricing or settlements"
    );

    for rate in scenario["commercial"]["crew_pay"]["rates"]
        .as_array_mut()
        .unwrap()
    {
        rate["version"] = json!(2);
        rate["start_cents"] = json!(200);
    }
    let changed = input("changed-rate", &scenario);
    refused(
        run(&changed, FINISH, &["--resume", name]),
        "different scenario",
    );
    eprintln!(
        "resumed execution reproduces all charges and statements; a different rate version cannot reprice a saved scenario"
    );
}

#[test]
fn planned_crew_coverage_cannot_become_actual_payroll() {
    let mut scenario = fixture();
    scenario["physical"]["crew"]["execute_duties"] = json!(false);
    refused(
        run(&input("plans-are-not-duty", &scenario), FINISH, &[]),
        "crew pay requires executed physical crew duties",
    );
    scenario.as_object_mut().unwrap().remove("physical");
    scenario["boardings"] = json!([]);
    scenario["batches"] = json!([]);
    refused(
        run(&input("no-physical-duty", &scenario), FINISH, &[]),
        "crew pay requires executed physical crew duties",
    );
    eprintln!("projected or absent crew duty evidence cannot create earned wages");
}

#[test]
fn tenant_operating_crews_are_not_the_host_railroads_payroll() {
    let mut scenario: Value = serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/haulage-journey.json"
    ))
    .unwrap();
    scenario["commercial"] = fixture()["commercial"].clone();
    scenario["commercial"]["loads"]
        .as_array_mut()
        .unwrap()
        .truncate(1);
    scenario["commercial"]["loads"][0]["promised_delivery_ms"] = json!(44_800_000);
    scenario["commercial"]["offers"][0]["terms"]["service_window"]["end"] = json!(60_000_000);
    scenario["batches"] = json!([]);
    scenario["physical"]["crew"]["execute_duties"] = json!(true);
    for service in scenario["physical"]["onward"].as_array_mut().unwrap() {
        service["operation"] = json!("trackage");
    }
    let template = scenario["commercial"]["crew_pay"]["rates"][0].clone();
    let rates = scenario["physical"]["crew"]["roster"]["employees"]
        .as_array()
        .unwrap()
        .iter()
        .map(|employee| {
            let mut rate = template.clone();
            rate["employee"] = employee["employee"].clone();
            rate
        })
        .collect::<Vec<_>>();
    scenario["commercial"]["crew_pay"]["rates"] = json!(rates);
    let report = parsed(run(&input("carrier-scope", &scenario), FINISH, &[]));
    assert_eq!(payroll(&report)["carrier"], 1);
    let (own, foreign): (Vec<_>, Vec<_>) = duties(&report)
        .iter()
        .partition(|row| own_duty(&report, row));
    assert!(
        !own.is_empty() && !foreign.is_empty(),
        "fixture must execute both carriers' crews"
    );
    assert!(foreign.iter().all(|row| !row["released_by"].is_null()));
    assert_eq!(payroll(&report)["pricing_gaps"], json!([]));
    assert_eq!(payroll(&report)["pending_duties"], json!([]));
    assert!(assert_exact_cost(&report) > 0);
    for duty in foreign {
        assert!(
            charges(&report)
                .iter()
                .all(|charge| charge["duty"] != duty_id(duty))
        );
    }
    assert_eq!(
        charges(&report)
            .iter()
            .filter(|row| row["kind"] == "start")
            .count(),
        own.len()
    );
    eprintln!(
        "host payroll includes its own executed assignments and excludes the tenant's trackage-rights crews even when every employee has a rate"
    );
}
