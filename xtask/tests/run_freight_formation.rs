//! Services form from actual customer cars and consume resources only when
//! they have freight to carry. Every result comes through the command boundary.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const INPUT: &str = include_str!("../../fixtures/shortline/formed-freight-journey.json");
const FINISH: i64 = 100_000_000;

fn path(label: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "freight-formation-{label}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn input(v: &Value) -> PathBuf {
    let p = path("scenario");
    fs::write(&p, serde_json::to_vec(v).unwrap()).unwrap();
    p
}

fn command(p: &Path, until: i64, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(p)
        .args(["--until-ms", &until.to_string()])
        .args(extra)
        .output()
        .unwrap()
}

fn run(p: &Path, until: i64, extra: &[&str]) -> Value {
    let r = command(p, until, extra);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    serde_json::from_slice(&r.stdout).unwrap()
}

fn fixture() -> Value {
    serde_json::from_str(INPUT).unwrap()
}

fn departures(v: &Value, train: &str) -> Vec<Value> {
    v["onward"]["car_departures"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["train"] == train)
        .cloned()
        .collect()
}

#[test]
fn customer_cars_form_both_the_express_and_the_recovery_service() {
    let v = fixture();
    let p = input(&v);
    let end = run(&p, FINISH, &[]);
    assert_eq!(end["commercial"]["recognized_cents"], 272_000);
    assert_eq!(end["replacements"], 1);
    let first = departures(&end, "3");
    let second = departures(&end, "4");
    assert_eq!(first.len(), 1);
    assert_eq!(second.len(), 1);
    assert_eq!(first[0]["car"], "1");
    assert_eq!(second[0]["car"], "2");
    for (train, car) in [("3", "1"), ("4", "2")] {
        let pickups: Vec<_> = end["onward"]["committed_transfers"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| {
                r["train"] == train && r["pick_up"].as_array().unwrap().contains(&json!(car))
            })
            .collect();
        assert_eq!(pickups.len(), 1);
        let departure = departures(&end, train).remove(0);
        assert!(
            pickups[0]["at_ms"].as_i64().unwrap()
                < departure["committed_by"]["t"].as_i64().unwrap()
        );
    }
    assert_eq!(end["terminal_service"]["counts"]["arrived_on_time"], 1);
    assert_eq!(end["terminal_service"]["counts"]["arrived_late"], 1);
    let at = first[0]["committed_by"]["t"].as_i64().unwrap();
    let cp = path("before-first-departure");
    let name = cp.to_str().unwrap();
    let prefix = run(&p, at - 1, &["--checkpoint", name]);
    assert!(departures(&prefix, "3").is_empty());
    assert!(
        prefix["onward"]["executions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|e| e["departure_event"].is_null())
    );
    assert_eq!(run(&p, FINISH, &["--resume", name]), end);
}

#[test]
fn a_service_with_no_freight_has_no_departure_and_does_not_run_as_a_light_engine() {
    let mut v = fixture();
    v["physical"]["yards"][1]["servers"] = json!(2);
    let p = input(&v);
    let end = run(&p, FINISH, &[]);
    assert_eq!(end["replacements"], 0);
    assert_eq!(departures(&end, "3").len(), 2);
    assert!(departures(&end, "4").is_empty());
    for name in ["dispatch", "operating", "locomotive_positioning"] {
        if let Some(rows) = end["onward"][name].as_array() {
            assert!(
                rows.iter().all(|r| r["train"] != "4"),
                "{name} fabricated a movement"
            );
        }
    }
    assert_eq!(end["commercial"]["recognized_cents"], 272_000);
    assert_eq!(end["terminal_service"]["counts"]["arrived_on_time"], 2);
}

#[test]
fn missed_original_can_stay_unformed_while_the_replacement_carries_both_cars() {
    let mut v = fixture();
    v["commercial"]["supply"]["handling_ms"] = json!(1_900_000);
    let p = input(&v);
    let end = run(&p, FINISH, &[]);
    assert!(departures(&end, "3").is_empty());
    assert_eq!(departures(&end, "4").len(), 2);
    assert_eq!(end["replacements"], 2);
    let original: Vec<_> = end["onward"]["executions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["train"] == "3")
        .collect();
    assert_eq!(original.len(), 2);
    assert!(original.iter().all(|e| e["status"] == "missed"
        && e["departure_event"].is_null()
        && e["arrival_event"].is_null()));
    assert_eq!(end["commercial"]["recognized_cents"], 272_000);
    let cp = path("closed-empty-express");
    let name = cp.to_str().unwrap();
    let prefix = run(&p, 30_000_000, &["--checkpoint", name]);
    assert_eq!(prefix["commercial"]["recognized_cents"], 0);
    assert!(
        prefix["onward"]["car_departures"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(run(&p, FINISH, &["--resume", name]), end);
}

#[test]
fn unformed_services_and_loading_shortfalls_do_not_create_equipment_or_revenue() {
    let mut v = fixture();
    v["commercial"]["supply"]["pool"]["moves"] = json!([]);
    v["commercial"]["supply"]["move_reports"] = json!([]);
    v["commercial"]["supply"]["pool"]["cars"][1]["yard"] = json!(4);
    v["commercial"]["supply"]["inventory"][1]["yard"] = json!(4);
    v["commercial"]["management"]["settlements"] = json!([]);
    let p = input(&v);
    let end = run(&p, FINISH, &[]);
    assert_eq!(end["commercial"]["recognized_cents"], 0);
    assert_eq!(end["commercial"]["released_cars"], json!([]));
    assert_eq!(end["onward"]["car_departures"], json!([]));
    assert_eq!(end["onward"]["dispatch"], json!([]));
    assert_eq!(end["onward"]["operating"], json!([]));
    assert_eq!(end["onward"]["executions"], json!([]));
}

#[test]
fn an_unused_formation_never_calls_crew_reserves_power_or_earns_pay() {
    let payroll: Value = serde_json::from_str(include_str!(
        "../../fixtures/shortline/crew-pay-journey.json"
    ))
    .unwrap();
    let equipment: Value = serde_json::from_str(include_str!(
        "../../fixtures/shortline/equipment-journey.json"
    ))
    .unwrap();
    for waiting in [false, true] {
        let mut v = fixture();
        v["physical"]["yards"][1]["servers"] = json!(2);
        v["physical"]["crew"] = payroll["physical"]["crew"].clone();
        // Keep an independent junction crew available so both fixed calls and
        // waiting dispatch exercise the dormant service, not a crew shortage.
        for employee in v["physical"]["crew"]["roster"]["employees"]
            .as_array_mut()
            .unwrap()
        {
            if employee["employee"].as_u64().unwrap() >= 301 {
                employee["mark_off"] = json!([]);
            }
        }
        v["commercial"]["crew_pay"] = payroll["commercial"]["crew_pay"].clone();
        v["physical"]["power"] = equipment["physical"]["power"].clone();
        v["physical"]["equipment"] = equipment["physical"]["equipment"].clone();
        v["physical"]["equipment"]["entry"] = json!([{"train":4,"lading_revisions":{}}]);
        v["physical"]["power"]["wait_for_power"] = json!(waiting);
        if !waiting {
            v["physical"]["crew"]
                .as_object_mut()
                .unwrap()
                .remove("wait_for_crew");
        }
        let p = input(&v);
        let end = run(&p, FINISH, &[]);
        assert_eq!(departures(&end, "3").len(), 2);
        assert!(departures(&end, "4").is_empty());
        for rows in [
            &end["onward"]["crews"]["coverage"],
            &end["onward"]["equipment"]["trains"],
        ] {
            assert!(
                rows.as_array()
                    .expect("actual resource rows")
                    .iter()
                    .all(|r| r["train"] != "4"),
                "idle formation consumed a resource: {rows}"
            );
            assert!(rows.as_array().unwrap().iter().any(|r| r["train"] == "3"));
        }
        assert!(
            end["onward"]["power"]["fleet"]
                .as_array()
                .unwrap()
                .iter()
                .all(|u| u["train"] != "4" && u["last_train"] != "4")
        );
        assert!(
            end["onward"]["power"]["fleet"]
                .as_array()
                .unwrap()
                .iter()
                .any(|u| u["last_train"] == "3")
        );
        let charges = end["commercial"]["crew_pay"]["charges"].as_array().unwrap();
        assert!(!charges.is_empty());
        assert!(charges.iter().all(|c| {
            c["duty"]["train"]
                .as_str()
                .is_some_and(|train| train != "0200000000000004")
        }));
        assert!(
            charges
                .iter()
                .any(|c| c["duty"]["train"] == "0200000000000003")
        );
        assert_eq!(end["commercial"]["recognized_cents"], 272_000);
        let cp = path("resource-checkpoint");
        let name = cp.to_str().unwrap();
        run(&p, 33_000_000, &["--checkpoint", name]);
        assert_eq!(run(&p, FINISH, &["--resume", name]), end);
        for (field, rows) in [
            ("crew", "calls"),
            ("power", "duties"),
            ("equipment", "entry"),
        ] {
            let mut invalid = v.clone();
            invalid["physical"][field][rows]
                .as_array_mut()
                .unwrap()
                .last_mut()
                .unwrap()["train"] = json!(999);
            let invalid = input(&invalid);
            let r = command(&invalid, FINISH, &[]);
            assert!(
                !r.status.success(),
                "unknown {field} train was silently discarded"
            );
            assert!(r.stdout.is_empty());
        }
        for (field, rows) in [
            ("crew", "calls"),
            ("power", "duties"),
            ("equipment", "entry"),
        ] {
            let mut invalid = v.clone();
            let entries = invalid["physical"][field][rows].as_array_mut().unwrap();
            entries.push(entries.last().unwrap().clone());
            let r = command(&input(&invalid), FINISH, &[]);
            assert!(
                !r.status.success(),
                "duplicate dormant {field} row was ignored"
            );
            assert!(r.stdout.is_empty());
        }
        let mut invalid = v.clone();
        invalid["physical"]["crew"]["calls"][3]["terms"]["securement_ms"] = json!(0);
        let r = command(&input(&invalid), FINISH, &[]);
        assert!(
            !r.status.success(),
            "invalid dormant call terms were ignored"
        );
        assert!(r.stdout.is_empty());
        let mut invalid = v;
        invalid["physical"]["power"]["assignments"] = json!([
            {"train":1,"units":[{"locomotive":101,"powered":true}]},
            {"train":2,"units":[{"locomotive":102,"powered":true}]},
            {"train":3,"units":[{"locomotive":101,"powered":true}]},
            {"train":4,"units":[{"locomotive":103,"powered":true}]}
        ]);
        let named = run(&input(&invalid), FINISH, &[]);
        assert!(departures(&named, "4").is_empty());
        invalid["physical"]["power"]["assignments"][3]["units"][0]["locomotive"] = json!(999);
        let r = command(&input(&invalid), FINISH, &[]);
        assert!(
            !r.status.success(),
            "unknown dormant locomotive was ignored"
        );
        assert!(r.stdout.is_empty());
        assert!(String::from_utf8_lossy(&r.stderr).contains("unknown or repeated locomotive"));
    }
}

#[test]
fn formation_and_recovery_do_not_depend_on_scenario_table_order() {
    let v = fixture();
    let original = run(&input(&v), FINISH, &[]);
    let mut swapped = v;
    for pointer in [
        "/physical/onward",
        "/physical/freight/cars",
        "/physical/yards",
        "/commercial/supply/pool/cars",
        "/commercial/supply/inventory",
    ] {
        swapped
            .pointer_mut(pointer)
            .unwrap()
            .as_array_mut()
            .unwrap()
            .reverse();
    }
    let replayed = run(&input(&swapped), FINISH, &[]);
    for key in [
        "car_departures",
        "car_locations",
        "committed_transfers",
        "operating",
    ] {
        assert_eq!(original["onward"][key], replayed["onward"][key], "{key}");
    }
    assert_eq!(
        original["commercial"]["charges"],
        replayed["commercial"]["charges"]
    );
    assert_eq!(original["terminal_service"], replayed["terminal_service"]);
}
