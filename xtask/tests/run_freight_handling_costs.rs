//! Contracted terminal services earn payables from actual completed work.
//! Exercise the public command across physical queueing, composed replay,
//! period closes, cash settlement and checkpoint continuation.
use frr_core::ids::{YardId, ZoneId};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FINISH: i64 = 100_000_000;

fn path(label: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "terminal-handling-{label}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn run(label: &str, scenario: &Value, until: i64, extra: &[&str]) -> Output {
    run_bytes(label, &serde_json::to_vec(scenario).unwrap(), until, extra)
}

fn run_bytes(label: &str, bytes: &[u8], until: i64, extra: &[&str]) -> Output {
    let input = path(label);
    fs::write(&input, bytes).unwrap();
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
        "terminal handling command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn refused(output: Output, reason: &str) {
    assert!(
        !output.status.success(),
        "invalid terminal terms were accepted"
    );
    assert!(
        output.stdout.is_empty(),
        "refusal published a successful report"
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains(reason), "expected {reason} in {error}");
}

fn contract() -> Value {
    json!({
        "yard":2, "payer":1, "payee":"terminal:2",
        "id":"junction-services", "version":1,
        "per_job_cents":1000, "cents_per_hour":3600, "rounding":"half_even"
    })
}

fn fixture() -> Value {
    let mut scenario: Value = serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/commercial-journey.json"
    ))
    .unwrap();
    scenario["commercial"]["management"]["settlements"] = json!([]);
    scenario["commercial"]["management"]["close_ms"] = json!([]);
    scenario["commercial"]["terminal_handling"] = json!({"contracts":[contract()]});
    scenario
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

fn terminal(report: &Value) -> &Value {
    &report["commercial"]["terminal_handling"]
}

fn jobs(report: &Value) -> &[Value] {
    terminal(report)["jobs"].as_array().unwrap()
}

fn charges(report: &Value) -> &[Value] {
    terminal(report)["charges"].as_array().unwrap()
}

fn job(report: &Value, car: u64, train: u64) -> &Value {
    jobs(report)
        .iter()
        .find(|row| serial(&row["car"]) == car && serial(&row["train"]) == train)
        .unwrap_or_else(|| panic!("missing actual job for car {car}, train {train}: {report}"))
}

fn charge<'a>(report: &'a Value, car: u64, train: u64, kind: &str) -> &'a Value {
    charges(report)
        .iter()
        .find(|row| {
            serial(&row["handling"]["car"]) == car
                && serial(&row["handling"]["train"]) == train
                && row["kind"] == kind
        })
        .unwrap_or_else(|| panic!("missing {kind} charge for car {car}, train {train}: {report}"))
}

fn tick(row: &Value, field: &str) -> i64 {
    integer(&row[field]["t"])
}

fn assert_completed_source(actual: &Value, physical: &Value) {
    assert_eq!(
        serial(&actual["car"]).to_string(),
        physical["car"].as_str().unwrap()
    );
    assert_eq!(
        serial(&actual["train"]).to_string(),
        physical["train"].as_str().unwrap()
    );
    // The physical view uses the scenario number. The ledger must also
    // authenticate the kind tag, not merely the low bits of the ID.
    let number = serde_json::from_value::<u32>(physical["yard"].clone()).unwrap();
    assert_eq!(actual["yard"], json!(YardId::new(number)));
    assert_eq!(actual["server"], physical["server"]);
    assert_eq!(actual["arrival"], physical["arrived_by"]);
    assert_eq!(actual["started"], physical["started_by"]);
    assert_eq!(actual["completed"], physical["finished_by"]);
    assert_eq!(
        integer(&actual["work_ms"]),
        physical["work_ms"]
            .as_str()
            .unwrap()
            .parse::<i64>()
            .unwrap()
    );
}

fn assert_earned_from_job(report: &Value, car: u64, train: u64) {
    let actual = job(report, car, train);
    for component in ["job", "work"] {
        let line = charge(report, car, train, component);
        assert_eq!(
            line["source"], *actual,
            "price must retain its actual work evidence"
        );
        assert_eq!(line["earned_by"], actual["completed"]);
        assert_eq!(line["earned_at"], actual["completed"]["t"]);
        assert_eq!(
            line["handling"],
            json!({
                "yard":actual["yard"], "arrival":actual["arrival"],
                "car":actual["car"], "train":actual["train"]
            })
        );
    }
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
        .unwrap_or_else(|| panic!("missing payable {leg}: {period}"))
}

#[test]
fn actual_completion_only() {
    let input = include_bytes!("../../fixtures/shortline/terminal-handling-journey.json");
    let full = parsed(run_bytes("readme", input, FINISH, &[]));
    assert_eq!(jobs(&full).len(), 2);
    assert_eq!(charges(&full).len(), 4);
    let mut legs = BTreeSet::new();
    let mut total = 0;
    for car in [1, 2] {
        let actual = job(&full, car, 1);
        let completion = tick(actual, "completed");
        assert_eq!(completion - tick(actual, "started"), 900_000);
        let id = car.to_string();
        let physical = full["physical"]["terminal_completions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["car"] == id)
            .unwrap();
        assert_completed_source(actual, physical);
        assert_earned_from_job(&full, car, 1);
        let checkpoint = path("published-prefix");
        let saved = checkpoint.to_str().unwrap();
        let before = parsed(run_bytes(
            "before",
            input,
            completion - 1,
            &["--checkpoint", saved],
        ));
        assert_eq!(terminal(&before)["recognized_cents"], total);
        assert!(job(&before, car, 1)["completed"].is_null());
        let at = parsed(run_bytes("at", input, completion, &["--resume", saved]));
        assert_eq!(at, parsed(run_bytes("direct", input, completion, &[])));
        assert_eq!(
            parsed(run_bytes("end", input, FINISH, &["--resume", saved])),
            full
        );
        for (kind, expected) in [("job", 1000), ("work", 900)] {
            let line = charge(&at, car, 1, kind);
            assert_eq!(line, charge(&full, car, 1, kind));
            assert_eq!(line["cents"], expected);
            let leg = line["leg"].as_str().unwrap();
            assert!(legs.insert(leg.to_owned()));
            let item = open_item(period(&full, FINISH), leg);
            assert_eq!(item["party"], "junction-terminal-services");
            assert_eq!(item["closing_cents"], -expected);
            eprintln!(
                "completed={} kind={kind} leg={leg} expected_cents=-{expected} observed={}",
                actual["completed"], item["closing_cents"]
            );
            total -= integer(&item["closing_cents"]);
        }
        assert_eq!(terminal(&at)["recognized_cents"], total);
    }
    assert_eq!(total, 3800);
    let commercial = &full["commercial"];
    assert_eq!(
        commercial["recognized_operating_cost_cents"],
        total + integer(&commercial["recognized_crew_cost_cents"])
    );
    let mut tagged: Value = serde_json::from_slice(input).unwrap();
    let rows = tagged["commercial"]["terminal_handling"]["contracts"]
        .as_array_mut()
        .unwrap();
    rows[0]["yard"] = json!(YardId::new(2));
    assert_eq!(
        terminal(&parsed(run("tagged", &tagged, FINISH, &[]))),
        terminal(&full)
    );
    let mut duplicate = tagged["commercial"]["terminal_handling"]["contracts"][0].clone();
    duplicate["yard"] = json!(2);
    tagged["commercial"]["terminal_handling"]["contracts"]
        .as_array_mut()
        .unwrap()
        .push(duplicate);
    assert_eq!(
        terminal(&parsed(run("both", &tagged, FINISH, &[]))),
        terminal(&full)
    );
}

#[test]
fn reject_bad_contract_identity() {
    let cases = [
        ("negative", json!(-1)),
        ("overflow", json!(4_294_967_296_u64)),
        ("float", json!(2.0)),
        ("fraction", json!(2.5)),
        ("wrong-kind", json!(ZoneId::new(2))),
        ("short-tag", json!("0d02")),
        ("quoted", json!("2")),
        ("null", Value::Null),
        ("unmapped-tag", json!(YardId::new(999))),
    ];
    eprintln!(
        "checking {} invalid yard inputs plus unknown contract field",
        cases.len()
    );
    for (label, yard) in cases {
        let mut scenario = fixture();
        scenario["commercial"]["terminal_handling"]["contracts"][0]["yard"] = yard;
        let checkpoint = path(label);
        let result = run(
            label,
            &scenario,
            FINISH,
            &["--checkpoint", checkpoint.to_str().unwrap()],
        );
        eprintln!(
            "{label} exit={:?} stderr={}",
            result.status.code(),
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(result.status.code(), Some(2));
        refused(
            result,
            if label == "unmapped-tag" {
                "no physical yard mapping"
            } else {
                "ScenarioYard"
            },
        );
        assert!(!checkpoint.exists(), "{label}");
    }
    let mut unknown = fixture();
    unknown["commercial"]["terminal_handling"]["contracts"][0]["yard_id"] = json!(2);
    let checkpoint = path("unknown-field");
    refused(
        run(
            "unknown",
            &unknown,
            FINISH,
            &["--checkpoint", checkpoint.to_str().unwrap()],
        ),
        "unknown field",
    );
    assert!(!checkpoint.exists());
}

#[test]
fn only_completed_work_earns_cost_and_incoming_jobs_are_not_counted_twice() {
    let scenario = fixture();
    let full = parsed(run("full", &scenario, FINISH, &[]));
    assert_eq!(jobs(&full).len(), 2);
    assert_eq!(charges(&full).len(), 4);
    assert_eq!(
        full["physical"]["terminal_completions"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(full["onward"]["terminal_completions"], json!([]));
    assert_eq!(terminal(&full)["recognized_cents"], 3_800);
    assert_eq!(
        full["commercial"]["recognized_terminal_handling_cost_cents"],
        3_800
    );
    assert_eq!(full["commercial"]["recognized_operating_cost_cents"], 3_800);
    assert_eq!(full["commercial"]["recognized_cents"], 272_000);
    assert_eq!(
        full["commercial"]["revenue_less_recorded_operating_cost_cents"],
        268_200
    );
    for field in [
        "pricing_gaps",
        "pending_jobs",
        "uncontracted_jobs",
        "excluded_jobs",
    ] {
        assert_eq!(terminal(&full)[field], json!([]), "{field}");
    }
    for car in [1, 2] {
        let id = car.to_string();
        let physical = full["physical"]["terminal_completions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["car"] == id)
            .unwrap();
        assert_completed_source(job(&full, car, 1), physical);
        assert_earned_from_job(&full, car, 1);
        for (kind, quantity_ms, cents) in [("job", 0, 1_000), ("work", 900_000, 900)] {
            let line = charge(&full, car, 1, kind);
            assert_eq!(line["quantity_ms"], quantity_ms);
            assert_eq!(line["cents"], cents);
            assert_eq!(line["contract_id"], "junction-services");
            assert_eq!(line["contract_version"], 1);
            assert_eq!(line["payer"], 1);
            assert_eq!(line["payee"], "terminal:2");
        }
    }

    let first_start = tick(job(&full, 1, 1), "started");
    let first_finish = tick(job(&full, 1, 1), "completed");
    let last_finish = tick(job(&full, 2, 1), "completed");
    assert!(first_start < first_finish && first_finish < last_finish);
    let future = parsed(run("future", &scenario, first_start - 1, &[]));
    assert!(jobs(&future).is_empty());
    assert!(charges(&future).is_empty());
    assert_eq!(terminal(&future)["pending_jobs"], json!([]));
    let started = parsed(run("started", &scenario, first_start, &[]));
    assert_eq!(jobs(&started).len(), 1);
    assert!(job(&started, 1, 1)["completed"].is_null());
    assert_eq!(job(&started, 1, 1)["work_ms"], 0);
    assert!(charges(&started).is_empty());
    assert_eq!(
        terminal(&started)["pending_jobs"].as_array().unwrap().len(),
        1
    );
    assert_eq!(terminal(&started)["pending"], true);
    assert_eq!(terminal(&started)["complete_for_started_work"], false);
    assert!(started["commercial"]["revenue_less_recorded_operating_cost_cents"].is_null());
    let before = parsed(run("before-completion", &scenario, first_finish - 1, &[]));
    assert!(charges(&before).is_empty());
    let at = parsed(run("first-completion", &scenario, first_finish, &[]));
    assert_eq!(charges(&at).len(), 2);
    assert_eq!(terminal(&at)["recognized_cents"], 1_900);
    assert_eq!(terminal(&at)["pending_jobs"].as_array().unwrap().len(), 1);
    for line in charges(&at) {
        assert!(
            charges(&full).contains(line),
            "later work repriced a closed job"
        );
        assert_eq!(line["earned_at"], first_finish);
    }
    let completed = parsed(run("last-completion", &scenario, last_finish, &[]));
    assert_eq!(charges(&completed), charges(&full));
    assert_eq!(terminal(&completed)["pending"], false);
    assert_eq!(terminal(&completed)["complete_for_started_work"], true);
    eprintln!(
        "incoming work is retained through onward replay once; only inclusive actual completion earns cost and unfinished work remains pending"
    );
}

#[test]
fn queue_capacity_changes_completion_but_only_work_time_enters_the_hourly_charge() {
    let mut scenario = fixture();
    let single = parsed(run("one-server", &scenario, FINISH, &[]));
    scenario["physical"]["yards"][1]["servers"] = json!(2);
    let parallel = parsed(run("two-servers", &scenario, FINISH, &[]));
    assert!(tick(job(&parallel, 2, 1), "started") < tick(job(&single, 2, 1), "started"));
    assert!(tick(job(&parallel, 2, 1), "completed") < tick(job(&single, 2, 1), "completed"));
    for car in [1, 2] {
        assert_eq!(
            job(&parallel, car, 1)["arrival"],
            job(&single, car, 1)["arrival"]
        );
        assert_earned_from_job(&parallel, car, 1);
        for kind in ["job", "work"] {
            for field in ["handling", "leg", "quantity_ms", "cents"] {
                assert_eq!(
                    charge(&parallel, car, 1, kind)[field],
                    charge(&single, car, 1, kind)[field],
                    "queue time changed {field} for car {car}"
                );
            }
        }
    }
    assert_eq!(terminal(&single)["recognized_cents"], 3_800);
    assert_eq!(terminal(&parallel)["recognized_cents"], 3_800);

    let mut fractional = fixture();
    fractional["physical"]["jobs"][0]["duration_ms"] = json!(900_500);
    fractional["physical"]["jobs"][1]["duration_ms"] = json!(901_500);
    let rounded = parsed(run("fractional-work", &fractional, FINISH, &[]));
    for (car, quantity, cents) in [(1, 900_500, 900), (2, 901_500, 902)] {
        assert_eq!(charge(&rounded, car, 1, "work")["quantity_ms"], quantity);
        assert_eq!(charge(&rounded, car, 1, "work")["cents"], cents);
        assert_earned_from_job(&rounded, car, 1);
    }
    assert_eq!(terminal(&rounded)["recognized_cents"], 3_802);
    eprintln!(
        "a second server reduces waiting without charging queue time; actual half-cent work quantities round once per job with ties to even"
    );
}

#[test]
fn deferred_onward_terminal_work_is_included_once_after_its_actual_completion() {
    let mut scenario = fixture();
    scenario["physical"]["jobs"]
        .as_array_mut()
        .unwrap()
        .push(json!({"car":1, "train":3, "yard":3, "duration_ms":600_000}));
    let mut customer = contract();
    customer["yard"] = json!(3);
    customer["payee"] = json!("terminal:3");
    customer["id"] = json!("customer-services");
    customer["per_job_cents"] = json!(2_000);
    scenario["commercial"]["terminal_handling"]["contracts"]
        .as_array_mut()
        .unwrap()
        .push(customer);
    let full = parsed(run("onward-work", &scenario, FINISH, &[]));
    assert_eq!(jobs(&full).len(), 3);
    assert_eq!(charges(&full).len(), 6);
    assert_eq!(
        full["physical"]["terminal_completions"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let onward = full["onward"]["terminal_completions"].as_array().unwrap();
    assert_eq!(onward.len(), 1);
    assert_completed_source(job(&full, 1, 3), &onward[0]);
    assert_earned_from_job(&full, 1, 3);
    assert_eq!(charge(&full, 1, 3, "job")["cents"], 2_000);
    assert_eq!(charge(&full, 1, 3, "work")["cents"], 600);
    assert_eq!(charge(&full, 1, 3, "work")["quantity_ms"], 600_000);
    assert_eq!(
        charge(&full, 1, 3, "work")["contract_id"],
        "customer-services"
    );
    assert_eq!(charge(&full, 1, 3, "work")["payee"], "terminal:3");
    assert_eq!(terminal(&full)["recognized_cents"], 6_400);
    let legs: BTreeSet<_> = charges(&full)
        .iter()
        .map(|row| row["leg"].as_str().unwrap())
        .collect();
    assert_eq!(
        legs.len(),
        6,
        "the same car's separate terminal visits need separate legs"
    );
    let completion = tick(job(&full, 1, 3), "completed");
    let before = parsed(run("onward-pending", &scenario, completion - 1, &[]));
    assert_eq!(terminal(&before)["recognized_cents"], 3_800);
    assert_eq!(
        terminal(&before)["pending_jobs"].as_array().unwrap().len(),
        1
    );
    assert!(job(&before, 1, 3)["completed"].is_null());
    assert_eq!(job(&before, 1, 3)["work_ms"], 0);
    let at = parsed(run("onward-completed", &scenario, completion, &[]));
    assert_eq!(charges(&at), charges(&full));
    assert_eq!(terminal(&at)["pending"], false);
    eprintln!(
        "actual deferred customer work adds a distinct completion-earned payable while inbound jobs remain present exactly once"
    );
}

#[test]
fn uncontracted_foreign_and_explicitly_free_work_have_distinct_scopes() {
    let mut scenario = fixture();
    scenario["commercial"]["terminal_handling"]["contracts"] = json!([]);
    let uncontracted = parsed(run("uncontracted", &scenario, FINISH, &[]));
    assert_eq!(jobs(&uncontracted).len(), 2);
    assert!(charges(&uncontracted).is_empty());
    assert_eq!(
        terminal(&uncontracted)["uncontracted_jobs"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(terminal(&uncontracted)["excluded_jobs"], json!([]));
    assert_eq!(terminal(&uncontracted)["pricing_gaps"], json!([]));
    assert_eq!(terminal(&uncontracted)["pending"], false);
    assert_eq!(terminal(&uncontracted)["complete_for_started_work"], true);
    assert_eq!(terminal(&uncontracted)["recognized_cents"], 0);
    assert_eq!(
        uncontracted["commercial"]["revenue_less_recorded_operating_cost_cents"],
        272_000
    );
    let started = parsed(run(
        "uncontracted-started",
        &scenario,
        tick(job(&uncontracted, 1, 1), "started"),
        &[],
    ));
    assert_eq!(jobs(&started).len(), 1);
    assert!(job(&started, 1, 1)["completed"].is_null());
    assert_eq!(
        terminal(&started)["uncontracted_jobs"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(terminal(&started)["pending_jobs"], json!([]));
    assert_eq!(terminal(&started)["pending"], false);
    assert_eq!(terminal(&started)["complete_for_started_work"], true);

    let mut scenario = fixture();
    scenario["commercial"]["terminal_handling"]["contracts"][0]["payer"] = json!(202);
    let foreign = parsed(run("foreign-payer", &scenario, FINISH, &[]));
    assert_eq!(jobs(&foreign).len(), 2);
    assert!(charges(&foreign).is_empty());
    assert_eq!(
        terminal(&foreign)["excluded_jobs"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(terminal(&foreign)["uncontracted_jobs"], json!([]));
    assert_eq!(terminal(&foreign)["pending"], false);
    assert_eq!(terminal(&foreign)["complete_for_started_work"], true);
    assert_eq!(foreign["commercial"]["recognized_operating_cost_cents"], 0);
    assert_eq!(foreign["commercial"]["recognized_cents"], 272_000);
    let started = parsed(run(
        "foreign-started",
        &scenario,
        tick(job(&foreign, 1, 1), "started"),
        &[],
    ));
    assert_eq!(jobs(&started).len(), 1);
    assert!(job(&started, 1, 1)["completed"].is_null());
    assert_eq!(
        terminal(&started)["excluded_jobs"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(terminal(&started)["pending_jobs"], json!([]));
    assert_eq!(terminal(&started)["pending"], false);
    assert_eq!(terminal(&started)["complete_for_started_work"], true);

    let mut scenario = fixture();
    scenario["commercial"]["terminal_handling"]["contracts"][0]["per_job_cents"] = json!(0);
    scenario["commercial"]["terminal_handling"]["contracts"][0]["cents_per_hour"] = json!(0);
    let free = parsed(run("explicit-free", &scenario, FINISH, &[]));
    assert!(charges(&free).is_empty());
    assert_eq!(terminal(&free)["uncontracted_jobs"], json!([]));
    assert_eq!(terminal(&free)["excluded_jobs"], json!([]));
    assert_eq!(terminal(&free)["complete_for_started_work"], true);
    assert_eq!(terminal(&free)["recognized_cents"], 0);
    eprintln!(
        "absent terms remain statistics, another payer's terms stay excluded, and explicit zero rates create no invented payable"
    );
}

#[test]
fn recorded_operating_costs_add_terminal_payables_to_actual_crew_pay() {
    let mut scenario: Value = serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/terminal-handling-journey.json"
    ))
    .unwrap();
    scenario["commercial"]["management"]["close_ms"] = json!([]);
    scenario["commercial"]["management"]["settlements"] = json!([]);
    let terms = scenario["commercial"]
        .as_object_mut()
        .unwrap()
        .remove("terminal_handling")
        .expect("runnable example must author the purchased terminal services");
    let crew_only = parsed(run("crew-only", &scenario, FINISH, &[]));
    scenario["commercial"]["terminal_handling"] = terms;
    let combined = parsed(run("crew-and-terminal", &scenario, FINISH, &[]));
    let wages = integer(&crew_only["commercial"]["recognized_crew_cost_cents"]);
    assert!(wages > 0, "fixture must execute real crew duties");
    assert_eq!(combined["commercial"]["recognized_crew_cost_cents"], wages);
    assert_eq!(
        combined["commercial"]["crew_pay"],
        crew_only["commercial"]["crew_pay"]
    );
    assert_eq!(
        combined["commercial"]["revenue_less_crew_cost_cents"],
        crew_only["commercial"]["revenue_less_crew_cost_cents"]
    );
    assert_eq!(jobs(&combined).len(), 2);
    assert_eq!(
        combined["commercial"]["recognized_terminal_handling_cost_cents"],
        3_800
    );
    assert_eq!(
        combined["commercial"]["recognized_operating_cost_cents"],
        wages + 3_800
    );
    assert_eq!(
        integer(&combined["commercial"]["revenue_less_recorded_operating_cost_cents"]),
        integer(&combined["commercial"]["recognized_cents"]) - wages - 3_800
    );
    let closed = period(&combined, FINISH);
    assert_eq!(closed["closing_cash_cents"], 10_000);
    let terminal_payables: i64 = closed["open_items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["family"] == "terminal_handling")
        .map(|row| integer(&row["closing_cents"]))
        .sum();
    assert_eq!(terminal_payables, -3_800);
    eprintln!(
        "purchased terminal services add to actual crew costs without repricing duties or moving cash"
    );
}

#[test]
fn cash_is_separate() {
    let mut scenario = fixture();
    let whole = parsed(run("partial-basis", &scenario, FINISH, &[]));
    let last = tick(job(&whole, 2, 1), "completed");
    let leg = charge(&whole, 1, 1, "job")["leg"].as_str().unwrap();
    let paid = last + 1;
    scenario["commercial"]["management"]["close_ms"] = json!([last, paid]);
    scenario["commercial"]["management"]["settlements"] = json!([
        {"kind":"cash_moved","transfer":"partial","party":"terminal:2","at_ms":paid,"cents":-800},
        {"kind":"cash_applied","id":"allocate","transfer":"partial","leg":leg,"at_ms":paid+1,"cents":600}
    ]);
    let after = parsed(run("partial-settlement", &scenario, FINISH, &[]));
    let at = parsed(run("partial-paid", &scenario, paid, &[]));
    for t in [last, paid] {
        assert_eq!(period(&at, t), period(&after, t));
    }
    assert_eq!(period(&after, last)["closing_cash_cents"], 10_000);
    assert_eq!(period(&after, paid)["closing_cash_cents"], 9_200);
    assert_eq!(open_item(period(&after, paid), leg)["closing_cents"], -1000);
    let close = period(&after, FINISH);
    assert_eq!(close["closing_cash_cents"], 9_200);
    assert_eq!(open_item(close, leg)["closing_cents"], -400);
    assert_eq!(close["unapplied"][0]["remaining_cents"], -200);
    assert_eq!(charges(&after), charges(&whole));
    eprintln!("supplier leg={leg} paid=-800 applied=-600 payable=-400 unapplied=-200 cash=9200");
}

#[test]
fn terminal_payables_close_at_completion_and_settle_only_with_explicit_cash() {
    let mut scenario = fixture();
    let timing = parsed(run("settlement-timing", &scenario, FINISH, &[]));
    let first = tick(job(&timing, 1, 1), "completed");
    let last = tick(job(&timing, 2, 1), "completed");
    let leg = charge(&timing, 1, 1, "job")["leg"].as_str().unwrap();
    scenario["commercial"]["management"]["close_ms"] = json!([first - 1, first, last]);
    let whole = parsed(run("dated-payables", &scenario, FINISH, &[]));
    let before = parsed(run("before-close", &scenario, first - 1, &[]));
    assert_eq!(period(&before, first - 1), period(&whole, first - 1));
    assert!(
        period(&whole, first - 1)["open_items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["family"] != "terminal_handling")
    );
    let at_first = parsed(run("at-close", &scenario, first, &[]));
    assert_eq!(period(&at_first, first), period(&whole, first));
    let payable = open_item(period(&whole, first), leg);
    assert_eq!(payable["recognized_at_ms"], first);
    assert_eq!(payable["recognized_cents"], -1_000);
    assert_eq!(payable["closing_cents"], -1_000);
    assert_eq!(payable["party"], "terminal:2");
    assert_eq!(payable["family"], "terminal_handling");
    let carried = open_item(period(&whole, last), leg);
    assert_eq!(carried["opening_cents"], -1_000);
    assert_eq!(carried["recognized_cents"], 0);
    for row in whole["commercial"]["management"]["periods"]
        .as_array()
        .unwrap()
    {
        assert_eq!(row["closing_cash_cents"], 10_000);
        assert_eq!(row["receipts_cents"], 0);
        assert_eq!(row["payments_cents"], 0);
    }

    let paid_at = last + 1;
    scenario["commercial"]["management"]["settlements"] = json!([
        {"kind":"cash_moved", "transfer":"terminal-payment", "party":"terminal:2",
         "at_ms":paid_at, "cents":-1000},
        {"kind":"cash_applied", "id":"terminal-application", "transfer":"terminal-payment",
         "leg":leg, "at_ms":paid_at + 1, "cents":1000}
    ]);
    let transferred = parsed(run("terminal-transfer", &scenario, paid_at, &[]));
    let transfer_period = period(&transferred, paid_at);
    assert_eq!(transfer_period["closing_cash_cents"], 9_000);
    assert_eq!(transfer_period["payments_cents"], 1_000);
    assert_eq!(transfer_period["unapplied"][0]["remaining_cents"], -1_000);
    assert_eq!(open_item(transfer_period, leg)["closing_cents"], -1_000);
    let paid = parsed(run("terminal-paid", &scenario, FINISH, &[]));
    let paid_period = period(&paid, FINISH);
    assert_eq!(paid_period["closing_cash_cents"], 9_000);
    assert_eq!(paid_period["unapplied"], json!([]));
    assert_eq!(open_item(paid_period, leg)["cash_applied_cents"], -1_000);
    assert_eq!(open_item(paid_period, leg)["closing_cents"], 0);
    assert_eq!(charges(&paid), charges(&whole));
    for through in [first - 1, first, last] {
        assert_eq!(period(&paid, through), period(&whole, through));
    }

    let checkpoint = path("checkpoint");
    let name = checkpoint.to_str().unwrap();
    let prefix = parsed(run(
        "save-pending",
        &scenario,
        first - 1,
        &["--checkpoint", name],
    ));
    assert_eq!(
        terminal(&prefix)["pending_jobs"].as_array().unwrap().len(),
        1
    );
    let saved = fs::read(&checkpoint).unwrap();
    let resumed = parsed(run(
        "resume-settlement",
        &scenario,
        FINISH,
        &["--resume", name],
    ));
    assert_eq!(
        resumed, paid,
        "resume changed earned costs, cash or closed periods"
    );
    assert_eq!(
        fs::read(&checkpoint).unwrap(),
        saved,
        "resume rewrote its source checkpoint"
    );
    scenario["commercial"]["terminal_handling"]["contracts"][0]["version"] = json!(2);
    refused(
        run("changed-contract", &scenario, FINISH, &["--resume", name]),
        "different scenario",
    );
    eprintln!(
        "completion recognizes negative payables in inclusive closes; dated payment and application preserve history and checkpoint replay"
    );
}

#[test]
fn invalid_terminal_contracts_refuse_before_work_or_checkpoint_publication() {
    let mut unknown_yard = fixture();
    unknown_yard["commercial"]["terminal_handling"]["contracts"][0]["yard"] = json!(999);
    let mut conflicting_yard = fixture();
    let mut other = contract();
    other["id"] = json!("competing-services");
    other["per_job_cents"] = json!(5_000);
    conflicting_yard["commercial"]["terminal_handling"]["contracts"]
        .as_array_mut()
        .unwrap()
        .push(other);
    let mut conflicting_identity = fixture();
    let mut other_yard = contract();
    other_yard["yard"] = json!(3);
    conflicting_identity["commercial"]["terminal_handling"]["contracts"]
        .as_array_mut()
        .unwrap()
        .push(other_yard);
    let mut no_physical = fixture();
    no_physical.as_object_mut().unwrap().remove("physical");
    no_physical["boardings"] = json!([]);
    no_physical["batches"] = json!([]);

    for (label, scenario, reason) in [
        (
            "unknown-yard",
            unknown_yard,
            "terminal handling contract has no physical yard mapping",
        ),
        ("conflicting-yard", conflicting_yard, "ConflictingContract"),
        (
            "conflicting-identity",
            conflicting_identity,
            "ConflictingContractIdentity",
        ),
        ("no-physical", no_physical, "terminal handling"),
    ] {
        let checkpoint = path(label);
        refused(
            run(
                label,
                &scenario,
                0,
                &["--checkpoint", checkpoint.to_str().unwrap()],
            ),
            reason,
        );
        assert!(
            !checkpoint.exists(),
            "{label} wrote a successful checkpoint"
        );
    }
    eprintln!(
        "unknown yards, contradictory service scopes and absent physical execution are refused before work or snapshot publication"
    );
}
