//! Execute checked carrier interchanges through real terminal custody and carriage.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/cross-carrier-journey.json");
const FINISH: i64 = 60_000_000;
const CLOSE: i64 = 40_000_000;
const DOCUMENTS: i64 = 31_000_000;
const RECEIPT: i64 = 32_000_000;

fn path(label: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "freight-interchange-{label}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn fixture() -> Value {
    serde_json::from_slice(FIXTURE).unwrap()
}

fn input(label: &str, scenario: &Value) -> PathBuf {
    let file = path(label);
    fs::write(&file, serde_json::to_vec(scenario).unwrap()).unwrap();
    file
}

fn command(input: &Path, until: i64, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(input)
        .args(["--until-ms", &until.to_string()])
        .args(extra)
        .output()
        .unwrap()
}

fn run(input: &Path, until: i64, extra: &[&str]) -> Value {
    let result = command(input, until, extra);
    assert!(
        result.status.success(),
        "physical interchange failed at {until}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    serde_json::from_slice(&result.stdout).unwrap()
}

fn tick(event: &Value) -> i64 {
    event["t"].as_i64().unwrap()
}

fn custody<'a>(report: &'a Value, scope: &str) -> &'a [Value] {
    report[scope]["interchange"]["custody_transfers"]
        .as_array()
        .unwrap()
}

fn only_custody<'a>(report: &'a Value, scope: &str) -> &'a Value {
    let rows = custody(report, scope);
    assert_eq!(
        rows.len(),
        1,
        "one committed interchange for car 1: {rows:?}"
    );
    assert_eq!(rows[0]["car"], "1");
    &rows[0]
}

fn execution(report: &Value, revision: u64, leg: u64) -> &Value {
    let rows: Vec<_> = report["onward"]["executions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["car"] == "1" && row["revision"] == revision && row["leg"] == leg)
        .collect();
    assert_eq!(
        rows.len(),
        1,
        "car 1 revision {revision}, leg {leg}: {report}"
    );
    rows[0]
}

fn active(report: &Value) -> &Value {
    let rows = report["active"].as_array().unwrap();
    assert_eq!(rows.len(), 1, "only the observed car has a freight release");
    assert_eq!(rows[0]["car"], "1");
    &rows[0]
}

fn location(report: &Value) -> &Value {
    &report["onward"]["car_locations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == "1")
        .unwrap()["location"]
}

fn completion<'a>(report: &'a Value, scope: &str, train: &str) -> &'a Value {
    report[scope]["terminal_completions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == "1" && row["train"] == train)
        .unwrap()
}

fn switch_count(report: &Value, train: &str, action: &str) -> usize {
    report["onward"]["committed_transfers"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["train"] == train)
        .flat_map(|row| row[action].as_array().unwrap())
        .filter(|car| *car == "1")
        .count()
}

fn operating<'a>(report: &'a Value, train: &str) -> &'a Value {
    let rows: Vec<_> = report["onward"]["operating"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["train"] == train)
        .collect();
    assert_eq!(
        rows.len(),
        1,
        "one actual operating assignment for train {train}"
    );
    rows[0]
}

fn no_future_facts(report: &Value, until: i64) {
    for scope in ["physical", "onward"] {
        for event in report[scope]["interchange"]["events"].as_array().unwrap() {
            assert!(
                tick(&event["committed_by"]) <= until,
                "future {scope} interchange event: {event}"
            );
        }
        for row in custody(report, scope) {
            for field in ["committed_by", "set_out_by", "arrived_by", "delivered_by"] {
                assert!(tick(&row[field]) <= until, "future {scope} {field}: {row}");
            }
        }
        for row in report[scope]["terminal_completions"].as_array().unwrap() {
            for field in ["arrived_by", "started_by", "finished_by"] {
                assert!(tick(&row[field]) <= until, "future handling {field}: {row}");
            }
        }
    }
    for row in report["physical"]["car_arrivals"].as_array().unwrap() {
        assert!(tick(&row["committed_by"]) <= until);
    }
    for row in report["onward"]["executions"].as_array().unwrap() {
        assert!(row["activated_ms"].as_i64().unwrap() <= until);
        for field in ["departure_event", "arrival_event"] {
            if !row[field].is_null() {
                assert!(tick(&row[field]) <= until, "future carriage {field}: {row}");
            }
        }
    }
    for row in report["onward"]["committed_transfers"].as_array().unwrap() {
        assert!(tick(&row["committed_by"]) <= until);
    }
    for row in report["onward"]["operating"].as_array().unwrap() {
        assert!(tick(&row["departure_event"]) <= until);
    }
    for row in report["delivered_reports"].as_array().unwrap() {
        assert!(row["delivered_ms"].as_i64().unwrap() <= until);
    }
}

fn checkpoint_roundtrip(input: &Path, until: i64, whole: &Value) -> Value {
    let checkpoint = path("checkpoint");
    let prefix = run(
        input,
        until,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    );
    no_future_facts(&prefix, until);
    assert_eq!(
        run(input, until, &["--resume", checkpoint.to_str().unwrap()]),
        prefix,
        "same-horizon restore changed a committed interchange prefix at {until}"
    );
    assert_eq!(
        run(input, FINISH, &["--resume", checkpoint.to_str().unwrap()]),
        *whole,
        "continuation duplicated or changed custody, recovery or carriage after {until}"
    );
    prefix
}

#[test]
fn all_custody_triggers_release_only_at_their_committed_protocol_boundary() {
    let mut boundaries = Vec::new();
    for trigger in [
        "physical_delivery",
        "delivery_with_documentation",
        "confirmed_receipt",
    ] {
        let mut scenario = fixture();
        scenario["physical"]["handoffs"][0]["custody_on"] = json!(trigger);
        let input = input(trigger, &scenario);
        let whole = run(&input, FINISH, &[]);
        assert_eq!(whole["status"], "completed");
        assert_eq!(whole["reality"], "no-claim");
        assert_eq!(whole["connections_made"], 1);
        assert_eq!(whole["boarded"], 1);
        assert_eq!(whole["missed"], 0);
        assert_eq!(whole["replacements"], 0);
        assert!(whole["delivered_reports"].as_array().unwrap().is_empty());

        let transfer = only_custody(&whole, "onward");
        assert_eq!(only_custody(&whole, "physical"), transfer);
        assert_eq!(transfer["inbound_train"], "1");
        assert_eq!(transfer["from_carrier"], 1);
        assert_eq!(transfer["to_carrier"], 2);
        assert_eq!(transfer["interchange"], 15);
        assert_eq!(transfer["attempt"], "101");
        assert_eq!(transfer["lineage"], "1001");
        assert_eq!(transfer["yard"], 2);
        assert_eq!(transfer["rule_version"], 1);
        assert_eq!(transfer["custody_on"], trigger);
        let work = completion(&whole, "physical", "1");
        assert_eq!(transfer["arrived_by"], work["arrived_by"]);
        let actual_arrival = whole["physical"]["car_arrivals"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["car"] == "1" && row["train"] == "1")
            .unwrap();
        assert_eq!(
            transfer["terminal_anchor"],
            actual_arrival["terminal_anchor"]
        );
        let finish = tick(&work["finished_by"]);
        let setout = finish.max(28_000_000) + 1;
        let delivery = setout + 1;
        assert_eq!(tick(&transfer["set_out_by"]), setout);
        assert_eq!(tick(&transfer["delivered_by"]), delivery);
        assert!(
            delivery < DOCUMENTS,
            "delivery must precede both later protocol triggers"
        );
        let expected = match trigger {
            "physical_delivery" => delivery,
            "delivery_with_documentation" => DOCUMENTS,
            "confirmed_receipt" => RECEIPT,
            _ => unreachable!(),
        };
        assert_eq!(tick(&transfer["committed_by"]), expected);
        let events = whole["onward"]["interchange"]["events"].as_array().unwrap();
        for (kind, at) in [
            ("offered", 27_000_000),
            ("acknowledged", 28_000_000),
            ("delivered", delivery),
            ("documentation", DOCUMENTS),
            ("received", RECEIPT),
        ] {
            let observed = events
                .iter()
                .filter(|event| event["kind"] == kind)
                .collect::<Vec<_>>();
            assert_eq!(observed.len(), 1, "one real {kind} event");
            assert_eq!(tick(&observed[0]["committed_by"]), at);
            assert_eq!(observed[0]["applied"], true);
        }
        let qualifying_kind = match trigger {
            "physical_delivery" => "delivered",
            "delivery_with_documentation" => "documentation",
            "confirmed_receipt" => "received",
            _ => unreachable!(),
        };
        let qualifying = events
            .iter()
            .find(|event| event["kind"] == qualifying_kind)
            .unwrap();
        assert_eq!(transfer["committed_by"], qualifying["committed_by"]);
        boundaries.push(expected);

        let carried = execution(&whole, 0, 1);
        assert_eq!(carried["train"], "3");
        assert_eq!(carried["status"], "arrived");
        assert_eq!(carried["made_connection"], true);
        assert_eq!(location(&whole), &json!({"train":"3"}));
        assert_eq!(active(&whole)["legs"][0]["carrier"], 1);
        assert_eq!(active(&whole)["legs"][1]["carrier"], 2);
        assert_eq!(active(&whole)["legs"][0]["handoff"], 15);
        let right = operating(&whole, "3");
        assert_eq!(right["operating_carrier"], 2);
        assert_eq!(right["commercial_carrier"], 2);
        assert_eq!(right["right_kind"], "trackage");
        assert!(!right["permission_digest"].is_null());
        assert_eq!(right["departure_event"], carried["departure_event"]);
        let destinations = whole["onward"]["destination_arrivals"].as_array().unwrap();
        assert_eq!(destinations.len(), 1);
        assert_eq!(destinations[0]["committed_by"], carried["arrival_event"]);
        assert_eq!(switch_count(&whole, "1", "set_out"), 1);
        assert_eq!(switch_count(&whole, "3", "pick_up"), 1);
        assert_eq!(switch_count(&whole, "4", "pick_up"), 0);

        let before = checkpoint_roundtrip(&input, expected - 1, &whole);
        for scope in ["physical", "onward"] {
            assert!(custody(&before, scope).is_empty());
        }
        assert_ne!(location(&before), &json!({"external_custodian":2}));
        assert_ne!(location(&before), &json!({"train":"3"}));
        assert_eq!(before["boarded"], 0);
        let transferred = checkpoint_roundtrip(&input, expected, &whole);
        assert_eq!(only_custody(&transferred, "onward"), transfer);
        assert_eq!(location(&transferred), &json!({"external_custodian":2}));
        assert_eq!(transferred["boarded"], 0);
        assert_eq!(switch_count(&transferred, "3", "pick_up"), 0);
        assert!(
            transferred["onward"]["operating"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        no_future_facts(&whole, FINISH);
    }
    assert!(boundaries[0] < boundaries[1] && boundaries[1] < boundaries[2]);
    eprintln!(
        "three distinct real custody boundaries gate carrier-2 transit, arrival, and exact checkpoint continuation"
    );
}

#[test]
fn missing_documents_or_receipt_leave_real_delivery_held_without_fabricated_readiness() {
    for (trigger, missing) in [
        ("delivery_with_documentation", "documentation"),
        ("confirmed_receipt", "received_ms"),
        ("delivery_with_documentation", "wrong-document-version"),
    ] {
        let mut scenario = fixture();
        scenario["physical"]["handoffs"][0]["custody_on"] = json!(trigger);
        let member = &mut scenario["physical"]["handoffs"][0]["members"][0];
        match missing {
            "documentation" => member["documentation"] = json!([]),
            "received_ms" => member["received_ms"] = Value::Null,
            "wrong-document-version" => {
                member["documentation"][0]["evidence"]["version"] = json!(2);
            }
            _ => unreachable!(),
        }
        let input = input(missing, &scenario);
        let whole = run(&input, FINISH, &[]);
        assert_eq!(whole["missed"], 1);
        assert_eq!(whole["boarded"], 0);
        assert_eq!(whole["replacements"], 0);
        assert_eq!(active(&whole)["revision"], 0);
        assert!(whole["delivered_reports"].as_array().unwrap().is_empty());
        assert!(whole["history"].as_array().unwrap().is_empty());
        assert_eq!(completion(&whole, "physical", "1")["work_ms"], "900000");
        for scope in ["physical", "onward"] {
            assert!(custody(&whole, scope).is_empty());
            assert!(
                whole[scope]["interchange"]["events"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|event| event["kind"] == "delivered"
                        && event["car"] == "1"
                        && event["applied"] == true),
                "missing qualifying evidence must still retain the genuine physical delivery"
            );
        }
        assert_eq!(location(&whole), &json!({"external_custodian":1}));
        assert_eq!(switch_count(&whole, "1", "set_out"), 1);
        assert_eq!(switch_count(&whole, "3", "pick_up"), 0);
        assert_eq!(switch_count(&whole, "4", "pick_up"), 0);
        assert!(
            whole["onward"]["car_departures"]
                .as_array()
                .unwrap()
                .iter()
                .all(|row| row["car"] != "1")
        );
        assert!(
            whole["onward"]["destination_arrivals"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        let missed = execution(&whole, 0, 1);
        assert_eq!(missed["status"], "missed");
        assert!(missed["departure_event"].is_null() && missed["arrival_event"].is_null());
        checkpoint_roundtrip(&input, CLOSE, &whole);
    }
    eprintln!(
        "missing qualifying evidence leaves the delivered car with its original custodian and creates no fabricated ready report"
    );
}

#[test]
fn same_tick_documents_miss_receiver_then_recover_without_repeating_the_interchange() {
    let mut scenario = fixture();
    scenario["physical"]["handoffs"][0]["members"][0]["documentation"][0]["at_ms"] = json!(CLOSE);
    assert_eq!(scenario["boardings"][0]["same_tick"], "before_close");
    let input = input("same-tick-documents", &scenario);
    let whole = run(&input, FINISH, &[]);
    assert_eq!(whole["missed"], 1);
    assert_eq!(whole["replacements"], 1);
    assert_eq!(whole["boarded"], 1);
    assert_eq!(whole["connections_made"], 1);
    let transfer = only_custody(&whole, "onward");
    assert_eq!(tick(&transfer["committed_by"]), CLOSE);
    assert_eq!(only_custody(&whole, "physical"), transfer);
    let missed = execution(&whole, 0, 1);
    assert_eq!(missed["train"], "3");
    assert_eq!(missed["status"], "missed");
    assert!(missed["departure_event"].is_null() && missed["arrival_event"].is_null());
    let replacement = execution(&whole, 1, 0);
    assert_eq!(replacement["train"], "4");
    assert_eq!(replacement["status"], "arrived");
    assert_eq!(replacement["made_connection"], true);
    assert_eq!(location(&whole), &json!({"train":"4"}));
    let reports = whole["delivered_reports"].as_array().unwrap();
    assert_eq!(reports.len(), 1);
    let report = &reports[0];
    assert_eq!(report["car"], "1");
    assert_eq!(report["ready_ms"], CLOSE);
    assert_eq!(report["observed_ms"], CLOSE);
    assert_eq!(report["arrived_ms"], transfer["arrived_by"]["t"]);
    let delivered = report["delivered_ms"].as_i64().unwrap();
    assert_eq!(delivered, CLOSE + 900_000);
    assert_eq!(replacement["activated_ms"], delivered);
    assert_eq!(active(&whole)["revision"], 1);
    assert_eq!(active(&whole)["promise"], "4");
    assert_eq!(active(&whole)["promised_delivery_ms"], 44_800_000);
    assert_eq!(active(&whole)["planned_delivery_ms"], 49_800_000);
    assert_eq!(whole["history"].as_array().unwrap().len(), 1);
    assert_eq!(
        whole["history"][0]["itinerary_digest"],
        missed["itinerary_digest"]
    );
    assert_eq!(switch_count(&whole, "1", "set_out"), 1);
    assert_eq!(switch_count(&whole, "3", "pick_up"), 0);
    assert_eq!(switch_count(&whole, "4", "pick_up"), 1);
    assert_eq!(operating(&whole, "4")["operating_carrier"], 2);
    assert_eq!(operating(&whole, "4")["right_kind"], "trackage");

    let before_custody = checkpoint_roundtrip(&input, CLOSE - 1, &whole);
    assert!(custody(&before_custody, "onward").is_empty());
    let at_close = checkpoint_roundtrip(&input, CLOSE, &whole);
    assert_eq!(
        at_close["missed"], 1,
        "a real Yard-phase custody cause cannot be moved before the same-tick boarding close"
    );
    assert_eq!(only_custody(&at_close, "onward"), transfer);
    let before_report = checkpoint_roundtrip(&input, delivered - 1, &whole);
    assert_eq!(before_report["replacements"], 0);
    assert_eq!(active(&before_report)["revision"], 0);
    assert!(
        before_report["delivered_reports"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(
        before_report["onward"]["executions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["revision"] == 0)
    );
    assert_eq!(switch_count(&before_report, "4", "pick_up"), 0);
    assert_eq!(location(&before_report), &json!({"external_custodian":2}));
    let adopted = checkpoint_roundtrip(&input, delivered, &whole);
    assert_eq!(adopted["replacements"], 1);
    assert_eq!(active(&adopted)["revision"], 1);
    assert_eq!(execution(&adopted, 1, 0)["status"], "awaiting_boarding");
    assert_eq!(only_custody(&adopted, "onward"), transfer);
    eprintln!(
        "same-tick documents miss despite before_close input; delivered recovery reuses the single real interchange on train 4"
    );
}

#[test]
fn later_stage_interchange_binds_the_actual_intermediate_visit_and_preserves_prefixes() {
    let mut scenario: Value = serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/multileg-journey.json"
    ))
    .unwrap();
    scenario["batches"][0]["requests"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["release"]["car"] == 1);
    scenario["boardings"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["car"] == 1);
    scenario["physical"]["jobs"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["car"] == 1);
    let baseline = run(&input("later-owner-baseline", &scenario), FINISH, &[]);
    let work = completion(&baseline, "onward", "3");
    let offer = tick(&work["finished_by"]) + 100_000;
    let acknowledgement = offer + 100_000;
    let documents = acknowledgement + 1_000_000;
    let receipt = documents + 1_000_000;
    let close = (receipt + 2_000_000).max(38_000_000);
    let arrival = close + 4_800_000;
    scenario["timetable"]["services"][2]["carrier"] = json!(2);
    scenario["timetable"]["services"][2]["cutoff_ms"] = json!(close);
    scenario["timetable"]["services"][2]["depart_ms"] = json!(close + 600_000);
    scenario["timetable"]["services"][2]["arrive_ms"] = json!(arrival);
    scenario["timetable"]["connections"][1]["handoff"] = json!({
        "interchange":15, "from_carrier":1, "to_carrier":2,
        "eligible_ms":acknowledgement
    });
    scenario["batches"][0]["requests"][0]["promised_delivery_ms"] = json!(arrival);
    scenario["physical"]["freight"]["cars"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["id"] == 21)
        .unwrap()["external_custodian"] = json!(2);
    scenario["physical"]["onward"][1]["operation"] = json!("trackage");
    scenario["physical"]["handoffs"] = json!([{
        "attempt":202, "interchange":15, "rule_version":1,
        "custody_on":"delivery_with_documentation", "from_carrier":1, "to_carrier":2,
        "yard":3, "offered_ms":offer, "acknowledged_ms":acknowledgement,
        "cutoff_ms":acknowledgement + 500_000, "capacity_cars":1,
        "members":[{
            "car":1, "inbound_train":3, "lineage":1002,
            "required_documents":[{"id":1,"version":1}],
            "documentation":[{"at_ms":documents,"evidence":{"id":1,"version":1}}],
            "received_ms":receipt
        }]
    }]);
    let input = input("later-terminal", &scenario);
    let whole = run(&input, FINISH, &[]);
    assert_eq!(whole["connections_made"], 2);
    assert_eq!(whole["missed"], 0);
    assert_eq!(whole["replacements"], 0);
    assert!(custody(&whole, "physical").is_empty());
    let transfer = only_custody(&whole, "onward");
    assert_eq!(transfer["inbound_train"], "3");
    assert_eq!(transfer["yard"], 3);
    assert_eq!(transfer["lineage"], "1002");
    assert_eq!(tick(&transfer["committed_by"]), documents);
    assert_eq!(
        transfer["arrived_by"],
        execution(&whole, 0, 1)["arrival_event"]
    );
    assert_eq!(
        transfer["arrived_by"],
        completion(&whole, "onward", "3")["arrived_by"]
    );
    assert_eq!(completion(&whole, "onward", "3"), work);
    assert_eq!(
        whole["physical"]["car_arrivals"],
        baseline["physical"]["car_arrivals"]
    );
    for field in ["train", "status", "departure_event", "arrival_event"] {
        assert_eq!(
            execution(&whole, 0, 1)[field],
            execution(&baseline, 0, 1)[field],
            "later custody rewrote the completed first carrying leg: {field}"
        );
    }
    assert_eq!(execution(&whole, 0, 2)["train"], "4");
    assert_eq!(execution(&whole, 0, 2)["status"], "arrived");
    assert_eq!(location(&whole), &json!({"train":"4"}));
    assert_eq!(active(&whole)["legs"][1]["handoff"], 15);
    assert_eq!(active(&whole)["legs"][1]["carrier"], 1);
    assert_eq!(active(&whole)["legs"][2]["carrier"], 2);
    assert_eq!(operating(&whole, "3")["operating_carrier"], 1);
    assert_eq!(operating(&whole, "3")["right_kind"], "owner");
    assert_eq!(operating(&whole, "4")["operating_carrier"], 2);
    assert_eq!(operating(&whole, "4")["commercial_carrier"], 2);
    assert_eq!(operating(&whole, "4")["right_kind"], "trackage");
    for train in ["1", "3"] {
        assert_eq!(switch_count(&whole, train, "set_out"), 1);
    }
    for train in ["3", "4"] {
        assert_eq!(switch_count(&whole, train, "pick_up"), 1);
    }
    let before = checkpoint_roundtrip(&input, documents - 1, &whole);
    assert!(custody(&before, "onward").is_empty());
    assert_eq!(
        execution(&before, 0, 1)["arrival_event"],
        transfer["arrived_by"]
    );
    assert_eq!(location(&before), &json!({"external_custodian":1}));
    let after = checkpoint_roundtrip(&input, documents, &whole);
    assert_eq!(only_custody(&after, "onward"), transfer);
    assert!(custody(&after, "physical").is_empty());
    assert_eq!(location(&after), &json!({"external_custodian":2}));
    eprintln!(
        "a later terminal uses the actual intermediate arrival/work, freezes old event keys, and departs under the receiving carrier's own rights"
    );
}

#[test]
fn undeclared_or_conflicting_carrier_inputs_cannot_execute_an_interchange() {
    for (label, mutation) in [
        ("missing-operation", 0),
        ("wrong-operation", 1),
        ("haulage-without-host-resource-cards", 2),
        ("foreign-parked-custody", 3),
        ("declared-custody-on-inbound-car", 4),
        ("transit-permission-without-interchange-agreement", 5),
    ] {
        let mut scenario = fixture();
        match mutation {
            0 => {
                scenario["physical"]["onward"][0]
                    .as_object_mut()
                    .unwrap()
                    .remove("operation");
            }
            1 => {
                scenario["physical"]["onward"][0]["operation"] = json!("owner");
            }
            2 => {
                scenario["physical"]["onward"][0]["operation"] = json!("haulage");
            }
            3 | 4 => {
                let car = if mutation == 3 { 30 } else { 1 };
                let custodian = if mutation == 3 { 1 } else { 2 };
                scenario["physical"]["freight"]["cars"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|row| row["id"] == car)
                    .unwrap()["external_custodian"] = json!(custodian);
            }
            5 => {
                scenario["physical"]["handoffs"] = json!([]);
            }
            _ => unreachable!(),
        }
        let result = command(&input(label, &scenario), FINISH, &[]);
        assert!(
            !result.status.success(),
            "{label} executed without an admitted carrier/custodian"
        );
        assert!(
            result.stdout.is_empty(),
            "{label} emitted a successful observer report"
        );
        assert!(
            !result.stderr.is_empty(),
            "{label} supplied no refusal reason"
        );
    }
    eprintln!(
        "explicit operation and conserved initial custody remain prerequisites even when a commercial handoff is declared"
    );
}
