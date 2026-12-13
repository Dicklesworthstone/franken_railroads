//! A locomotive reaches its next freight duty only by executing its car-free train.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/positioning-journey.json");
const FINISH: i64 = 70_000_000;

fn path(label: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "freight-positioning-{label}-{}-{}.json",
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
    let output = command(input, until, extra);
    assert!(
        output.status.success(),
        "positioning journey failed at {until}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn refused(output: Output, category: &str) -> String {
    assert!(
        !output.status.success(),
        "{category}: invalid journey succeeded"
    );
    assert!(
        output.stdout.is_empty(),
        "a refused journey published a report"
    );
    let error = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        error.to_ascii_lowercase().contains(category),
        "expected {category} refusal, got {error}"
    );
    error
}

fn tick(value: &Value) -> i64 {
    value
        .as_i64()
        .unwrap_or_else(|| panic!("not a tick: {value}"))
}

fn quantity(value: &Value) -> u128 {
    value.as_str().unwrap().parse().unwrap()
}

fn row_for_train<'a>(rows: &'a Value, train: &str) -> &'a Value {
    let matching = rows
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["train"] == train)
        .collect::<Vec<_>>();
    assert_eq!(matching.len(), 1, "one row for train {train}: {rows}");
    matching[0]
}

fn crew<'a>(report: &'a Value, train: &str) -> &'a Value {
    row_for_train(&report["onward"]["crews"]["coverage"], train)
}

fn dispatch<'a>(report: &'a Value, train: &str) -> &'a Value {
    row_for_train(&report["onward"]["dispatch"], train)
}

fn positioning(report: &Value) -> &Value {
    row_for_train(&report["onward"]["locomotive_positioning"], "5")
}

fn unit(report: &Value) -> &Value {
    report["onward"]["power"]["fleet"]
        .as_array()
        .unwrap()
        .iter()
        .find(|unit| unit["locomotive"] == "103")
        .unwrap()
}

fn locomotive_mut(scenario: &mut Value) -> &mut Value {
    scenario["physical"]["power"]["units"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|unit| unit["id"] == 103)
        .unwrap()
}

fn service_mut(scenario: &mut Value) -> &mut Value {
    scenario["physical"]["onward"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|service| service["train"] == 5)
        .unwrap()
}

fn remove_positioning(scenario: &mut Value) {
    scenario["physical"]["onward"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["train"] != 5);
    for rows in ["duties", "assignments"] {
        scenario["physical"]["power"][rows]
            .as_array_mut()
            .unwrap()
            .retain(|row| row["train"] != 5);
    }
    scenario["physical"]["crew"]["calls"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["train"] != 5);
}

fn arrival(report: &Value) -> i64 {
    let rows = report["onward"]["destination_arrivals"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["car"], "1");
    tick(&rows[0]["arrived_ms"])
}

fn no_car_on_engine_train(report: &Value) {
    for field in [
        "executions",
        "car_departures",
        "terminal_completions",
        "committed_transfers",
    ] {
        assert!(
            report["onward"][field]
                .as_array()
                .unwrap()
                .iter()
                .all(|row| row["train"] != "5"),
            "positioning invented freight activity in {field}"
        );
    }
}

fn no_future_facts(report: &Value, until: i64) {
    for row in report["onward"]["locomotive_positioning"]
        .as_array()
        .unwrap()
    {
        for field in ["departure_event", "arrival_event"] {
            if !row[field].is_null() {
                assert!(tick(&row[field]["t"]) <= until, "future {field}: {row}");
            }
        }
    }
    for row in report["onward"]["crews"]["coverage"].as_array().unwrap() {
        assert!(tick(&row["called_ms"]) <= until);
        for field in ["departure_event", "clearance_event"] {
            if !row[field].is_null() {
                assert!(tick(&row[field]["t"]) <= until);
            }
        }
    }
    for row in report["onward"]["dispatch"].as_array().unwrap() {
        let observed = if row["departure_event"].is_null() {
            until
        } else {
            tick(&row["departure_event"]["t"])
        };
        let requested = tick(&row["requested_departure_ms"]);
        assert!(requested <= observed && observed <= until);
        let waited: u128 = ["crew_wait_ms", "power_wait_ms", "traffic_wait_ms"]
            .into_iter()
            .map(|field| quantity(&row[field]))
            .sum();
        assert_eq!(waited, (observed - requested) as u128);
    }
    no_car_on_engine_train(report);
}

fn roundtrip(input: &Path, until: i64, full: &Value) -> Value {
    let checkpoint = path("checkpoint");
    let prefix = run(
        input,
        until,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    );
    no_future_facts(&prefix, until);
    assert_eq!(
        run(input, until, &["--resume", checkpoint.to_str().unwrap()]),
        prefix
    );
    assert_eq!(
        run(input, FINISH, &["--resume", checkpoint.to_str().unwrap()]),
        *full,
        "positioning continuation changed locomotive custody or freight arrival after {until}"
    );
    prefix
}

#[test]
fn car_free_positioning_moves_the_named_engine_then_enables_haulage_and_restores_every_boundary() {
    let scenario = fixture();
    let input = input("physical-engine-return", &scenario);
    let full = run(&input, FINISH, &[]);
    assert_eq!(full["status"], "completed");
    assert_eq!(full["connections_made"], 1);
    assert_eq!(full["missed"], 0);
    assert_eq!(positioning(&full)["status"], "arrived");
    assert_eq!(dispatch(&full, "5")["kind"], "locomotive_positioning");
    assert_eq!(crew(&full, "5")["engineer"], "801");
    assert_eq!(crew(&full, "5")["conductor"], "802");
    assert_eq!(crew(&full, "5")["operating_carrier"], 1);
    assert_eq!(
        positioning(&full)["departure_event"],
        crew(&full, "5")["departure_event"]
    );
    assert_eq!(
        positioning(&full)["arrival_event"],
        crew(&full, "5")["clearance_event"]
    );
    assert_eq!(unit(&full)["last_train"], "3");
    assert!(unit(&full)["train"].is_null());
    assert_eq!(
        arrival(&full),
        tick(&crew(&full, "3")["clearance_event"]["t"])
    );
    let handoffs = full["onward"]["interchange"]["custody_transfers"]
        .as_array()
        .unwrap();
    assert_eq!(handoffs.len(), 1);
    assert_eq!(handoffs[0]["car"], "1");
    assert_eq!(handoffs[0]["to_carrier"], 2);
    no_car_on_engine_train(&full);

    let depart = tick(&positioning(&full)["departure_event"]["t"]);
    let clear = tick(&positioning(&full)["arrival_event"]["t"]);
    let freight_depart = tick(&crew(&full, "3")["departure_event"]["t"]);
    assert!(depart < clear && clear + 600_000 <= freight_depart);
    let before = roundtrip(&input, depart - 1, &full);
    assert!(unit(&before)["train"].is_null());
    assert!(unit(&before)["last_train"].is_null());
    assert_eq!(
        unit(&before)["at_anchor"],
        positioning(&full)["origin_anchor"]
    );
    let moving = roundtrip(&input, depart, &full);
    assert_eq!(unit(&moving)["train"], "5");
    assert_eq!(positioning(&moving)["status"], "departed");
    assert!(positioning(&moving)["arrival_event"].is_null());
    let approaching = roundtrip(&input, clear - 1, &full);
    assert_eq!(unit(&approaching)["train"], "5");
    assert_eq!(
        unit(&approaching)["at_anchor"],
        positioning(&full)["origin_anchor"]
    );
    let arrived = roundtrip(&input, clear, &full);
    assert_eq!(positioning(&arrived)["status"], "arrived");
    assert!(unit(&arrived)["train"].is_null());
    assert_eq!(unit(&arrived)["last_train"], "5");
    assert_eq!(
        unit(&arrived)["at_anchor"],
        positioning(&full)["destination_anchor"]
    );
    assert_eq!(unit(&arrived)["status"], "unavailable");
    assert_eq!(unit(&arrived)["available_ms"], clear + 600_000);
    let turning = roundtrip(&input, clear + 599_999, &full);
    assert_eq!(unit(&turning)["status"], "unavailable");
    assert!(unit(&turning)["train"].is_null());
    let hauling = roundtrip(&input, freight_depart, &full);
    assert_eq!(unit(&hauling)["train"], "3");
    assert_eq!(crew(&hauling, "3")["operating_carrier"], 1);
    eprintln!(
        "car-free train 5 moves host engine 103 to its real terminal, waits through turnaround, then hauls tenant car 1 on train 3; every departure/arrival/turnaround checkpoint resumes identically"
    );
}

#[test]
fn removing_the_positioning_movement_cannot_teleport_power_or_hide_its_distance() {
    let scenario = fixture();
    let full = run(&input("with-positioning", &scenario), FINISH, &[]);
    let mut absent = scenario.clone();
    remove_positioning(&mut absent);
    refused(
        command(&input("missing-positioning", &absent), FINISH, &[]),
        "power",
    );
    // A unit already at the destination needs no transfer. This valid control
    // keeps every freight train and car unchanged and isolates the engine move.
    locomotive_mut(&mut absent)["yard"] = json!(2);
    let control = run(&input("already-positioned", &absent), FINISH, &[]);
    assert_eq!(control["connections_made"], 1);
    assert_eq!(arrival(&control), arrival(&full));
    let total = &full["onward"]["totals"];
    let base = &control["onward"]["totals"];
    assert_eq!(total["car_distance_mm"], base["car_distance_mm"]);
    let distance = quantity(&total["train_distance_mm"]) - quantity(&base["train_distance_mm"]);
    assert!(distance > 0, "real positioning must consume track distance");
    assert_eq!(
        quantity(&total["gross_mass_distance_kg_mm"])
            - quantity(&base["gross_mass_distance_kg_mm"]),
        180_000 * distance,
        "only the actual 180,000 kg locomotive contributes to positioning mass-distance"
    );
    no_car_on_engine_train(&full);
    eprintln!(
        "deleting the engine movement strands its named freight duty; moving the initial pool location restores the control, whose car-distance is identical and locomotive distance is lower"
    );
}

#[test]
fn delayed_positioning_and_turnaround_delay_the_actual_freight_car() {
    let mut scenario = fixture();
    let baseline = run(&input("timely-engine", &scenario), FINISH, &[]);
    locomotive_mut(&mut scenario)["available_ms"] = json!(44_000_000);
    scenario["physical"]["power"]["duties"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|duty| duty["train"] == 5)
        .unwrap()["turnaround_ms"] = json!(3_000_000);
    let input = input("late-return-and-turnaround", &scenario);
    let full = run(&input, FINISH, &[]);
    assert_eq!(
        tick(&positioning(&full)["departure_event"]["t"]),
        44_000_000
    );
    assert_eq!(dispatch(&full, "5")["power_wait_ms"], "10000000");
    let clear = tick(&positioning(&full)["arrival_event"]["t"]);
    let available = clear + 3_000_000;
    let departed = tick(&crew(&full, "3")["departure_event"]["t"]);
    assert!(departed >= available);
    assert!(quantity(&dispatch(&full, "3")["power_wait_ms"]) > 0);
    assert_eq!(full["connections_made"], 1);
    assert_eq!(full["missed"], 0);
    assert!(arrival(&full) > arrival(&baseline));
    assert_eq!(
        full["onward"]["destination_arrivals"][0]["promised_delivery_ms"],
        baseline["onward"]["destination_arrivals"][0]["promised_delivery_ms"]
    );
    assert_eq!(
        arrival(&full) - arrival(&baseline),
        departed - tick(&crew(&baseline, "3")["departure_event"]["t"]),
        "the same car's route must move later with its locomotive supply"
    );
    let waiting = roundtrip(&input, 43_000_000, &full);
    assert_eq!(positioning(&waiting)["status"], "held_for_power");
    assert!(positioning(&waiting)["departure_event"].is_null());
    assert!(unit(&waiting)["last_train"].is_null());
    let turning = roundtrip(&input, available - 1, &full);
    assert_eq!(unit(&turning)["last_train"], "5");
    assert_eq!(unit(&turning)["status"], "unavailable");
    assert_eq!(dispatch(&turning, "3")["status"], "held_for_power");
    assert!(crew(&turning, "3")["departure_event"].is_null());
    eprintln!(
        "a late host engine and its post-arrival turnaround delay actual haulage while preserving the original freight promise and checkpoint history"
    );
}

#[test]
fn positioning_rejects_freight_capacity_and_car_membership() {
    for case in ["freight-capacity", "car-membership"] {
        let mut scenario = fixture();
        if case == "freight-capacity" {
            scenario["capacities"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|row| row["service"] == "host-engine-transfer")
                .unwrap()["cars"] = json!(1);
        } else {
            service_mut(&mut scenario)["cars"] = json!([30]);
        }
        let checkpoint = path(case);
        refused(
            command(
                &input(case, &scenario),
                FINISH,
                &["--checkpoint", checkpoint.to_str().unwrap()],
            ),
            "positioning",
        );
        assert!(!checkpoint.exists());
    }
    eprintln!(
        "a declared positioning movement cannot sell freight slots or masquerade as a car-carrying train"
    );
}

fn owner_only(scenario: &mut Value) {
    for service in scenario["timetable"]["services"].as_array_mut().unwrap() {
        service["carrier"] = json!(1);
    }
    for connection in scenario["timetable"]["connections"].as_array_mut().unwrap() {
        connection.as_object_mut().unwrap().remove("handoff");
    }
    scenario["physical"]["handoffs"] = json!([]);
    for service in scenario["physical"]["onward"].as_array_mut().unwrap() {
        service["operation"] = json!("owner");
    }
    for car in scenario["physical"]["freight"]["cars"]
        .as_array_mut()
        .unwrap()
    {
        if car.get("external_custodian").is_some() {
            car["external_custodian"] = json!(1);
        }
    }
}

#[test]
fn owner_positioning_still_requires_both_named_resource_cards() {
    let mut scenario = fixture();
    owner_only(&mut scenario);
    let valid = run(&input("owner-control", &scenario), FINISH, &[]);
    assert_eq!(valid["connections_made"], 1);
    assert_eq!(positioning(&valid)["status"], "arrived");
    for missing in ["crew", "power"] {
        let mut missing_card = scenario.clone();
        missing_card["physical"]
            .as_object_mut()
            .unwrap()
            .remove(missing);
        refused(
            command(&input(missing, &missing_card), FINISH, &[]),
            "positioning",
        );
    }
    eprintln!(
        "even owner operation cannot manufacture a light engine without both its real crew and named power"
    );
}

#[test]
fn positioning_rechecks_its_named_crew_at_entry_and_binds_checkpoint_inputs() {
    let mut scenario = fixture();
    let employees = scenario["physical"]["crew"]["roster"]["employees"]
        .as_array_mut()
        .unwrap();
    let mut spare = employees
        .iter()
        .find(|row| row["employee"] == 801)
        .unwrap()
        .clone();
    let issued_rank = spare["board_rank"].as_u64().unwrap();
    spare["employee"] = json!(901);
    // Preserve the issued engineer's first-out position while keeping a fully
    // eligible spare available to expose substitution at actual entry.
    spare["board_rank"] = json!(issued_rank + 1);
    employees.push(spare);
    let control = run(&input("crew-control", &scenario), FINISH, &[]);
    assert_eq!(crew(&control, "5")["engineer"], "801");
    let departure = tick(&positioning(&control)["departure_event"]["t"]);
    let mut actual = scenario["physical"]["crew"]["roster"].clone();
    actual["employees"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["employee"] == 801)
        .unwrap()["operating_carriers"] = json!([2]);
    scenario["physical"]["crew"]["actual_roster"] = actual;
    let input = input("unauthorized-positioning-crew", &scenario);
    let checkpoint = path("before-entry-refusal");
    let before = run(
        &input,
        departure - 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    );
    assert_eq!(crew(&before, "5")["engineer"], "801");
    assert!(unit(&before)["train"].is_null());
    let bytes = fs::read(&checkpoint).unwrap();
    let error = refused(
        command(
            &input,
            departure,
            &[
                "--resume",
                checkpoint.to_str().unwrap(),
                "--checkpoint",
                checkpoint.to_str().unwrap(),
            ],
        ),
        "crew",
    );
    assert!(
        error
            .to_ascii_lowercase()
            .replace('_', "")
            .contains("operatingcarrier")
    );
    assert_eq!(fs::read(&checkpoint).unwrap(), bytes);
    assert_eq!(
        run(
            &input,
            departure - 1,
            &["--resume", checkpoint.to_str().unwrap()]
        ),
        before
    );

    service_mut(&mut scenario)["departure_delay_ms"] = json!(1);
    let changed = self::input("changed-positioning-source", &scenario);
    refused(
        command(
            &changed,
            departure - 1,
            &[
                "--resume",
                checkpoint.to_str().unwrap(),
                "--checkpoint",
                checkpoint.to_str().unwrap(),
            ],
        ),
        "checkpoint",
    );
    assert_eq!(fs::read(&checkpoint).unwrap(), bytes);
    eprintln!(
        "the issued positioning engineer is rechecked at entry without spare substitution; refusal and changed-source continuation preserve the previous checkpoint"
    );
}
