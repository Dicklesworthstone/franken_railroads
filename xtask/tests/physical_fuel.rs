//! Exercise actual runs, bounded slices, stocks, rejected entries and resume.
use frr_core::Digest;
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FREIGHT: &str = "fixtures/shortline/retimed-freight.json";
const POWER: &str = "fixtures/shortline/power-pool.json";
const FUEL: &str = "fixtures/shortline/replay-fuel.json";
const HOUR: u64 = 3_600_000;
const RATE: u64 = 300_001;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn fixture(file: &str) -> Value {
    serde_json::from_slice(&fs::read(root().join(file)).unwrap()).unwrap()
}

fn scratch() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "physical-fuel-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&path).unwrap();
    path
}

fn card(value: &Value) -> PathBuf {
    let path = scratch().join("test.json");
    serde_json::to_writer(File::create_new(&path).unwrap(), value).unwrap();
    path
}

fn cmd(batch: bool, seed: &str) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_xtask"));
    c.current_dir(root()).args([
        if batch {
            "run-physical-batch"
        } else {
            "run-physical"
        },
        "--card",
        "shortline-mini/v1",
        if batch { "--seeds" } else { "--seed" },
        seed,
    ]);
    c
}

fn metered(batch: bool, seed: &str, fuel: impl AsRef<Path>) -> Command {
    let mut c = cmd(batch, seed);
    c.args(["--freight", FREIGHT, "--power", POWER, "--fuel"])
        .arg(fuel.as_ref());
    c
}

fn invoke(cmd: &mut Command, code: i32) -> Output {
    let out = cmd.output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(code),
        "{cmd:?}\n{}\n{}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    out
}

fn report(cmd: &mut Command, code: i32) -> Value {
    let out = invoke(cmd, code);
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{cmd:?} {e}"))
}

fn reject(cmd: &mut Command, code: i32, expected: &str) -> String {
    let out = invoke(cmd, code);
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(
        out.stdout.is_empty() && err.contains(expected),
        "{cmd:?} expected {expected}, saw {err}"
    );
    eprintln!("refused {}", err.lines().next().unwrap());
    err
}

fn ml(value: &Value) -> u64 {
    value.as_str().unwrap().parse().unwrap()
}

fn tank<'a>(fuel: &'a Value, locomotive: &str) -> &'a Value {
    fuel["tanks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["locomotive"] == locomotive)
        .unwrap()
}

fn matches_serial(row: &Value, serial: &Value) {
    let compact = &row["physical"];
    for key in [
        "status",
        "events",
        "pending",
        "frontier_tick_ms",
        "seed",
        "input_digest",
        "topology_digest",
        "trace",
        "checkpoint_digest",
        "totals",
        "cars",
    ] {
        assert!(serial.get(key).is_some());
        assert_eq!(compact[key], serial[key], "seed {} {key}", serial["seed"]);
    }
    assert_eq!(compact["fuel"], serial["fuel"]["summary"]);
    assert!(compact["fuel"].get("events").is_none() && compact["fuel"].get("tanks").is_none());
    assert_eq!(row["checkpoint"]["digest"], serial["checkpoint_digest"]);
}

// Reconstruct each interval from the train's checked speed, distance and
// actual head exit. Only the three authored ticks may split that interval.
fn check_journal(serial: &Value) {
    let fuel = &serial["fuel"];
    let events = fuel["events"].as_array().unwrap();
    let summary = &fuel["summary"];
    assert_eq!(fuel["pending"], false);
    assert_eq!(summary["denominator"], HOUR);
    assert_eq!(summary["event_count"], events.len());
    assert_eq!(
        summary["last_commit"],
        events.last().unwrap()["committed_by"]
    );
    assert_eq!(events[0]["kind"], "acquired");
    assert_eq!(events[0]["supply"], "31");
    assert_eq!(events[0]["committed_by"]["t"], 100);
    assert_eq!(events[1]["kind"], "refuelled");
    assert_eq!(events[1]["locomotive"], "102");
    assert_eq!(events[1]["committed_by"]["t"], 500);
    assert_eq!(events[0]["millilitres"], "400000");
    assert_eq!(events[1]["millilitres"], "350000");
    assert_eq!(summary["acquired_ml"], "400000");
    assert_eq!(summary["refuelled_ml"], "350000");
    assert_eq!(summary["pad_ml"], "400000");
    assert_eq!(fuel["pads"][0]["millilitres"], "150000");
    assert_eq!(fuel["pads"][1]["millilitres"], "250000");
    assert_eq!(
        fuel["pads"][0]["terminal_anchor"],
        serial["power"]["west_terminal_anchor"]
    );
    assert_eq!(
        fuel["pads"][1]["terminal_anchor"],
        serial["power"]["east_terminal_anchor"]
    );
    assert_eq!(fuel["tanks"].as_array().unwrap().len(), 5);
    for (id, stock) in [("90", 0), ("102", 550000), ("202", 200000)] {
        let tank = tank(fuel, id);
        assert_eq!(ml(&tank["millilitres"]), stock);
        assert_eq!(tank["remainder"], "0");
    }
    let (mut total, mut residue, mut rows) = (0, 0, 2);
    for (i, id) in ["101", "201"].into_iter().enumerate() {
        let train = &serial["trains"][i];
        let speed = ml(&train["speed_mm_per_s"]);
        let mut observed = events
            .iter()
            .filter(|e| e["kind"] == "consumed" && e["locomotive"] == id);
        let (mut used, mut carry) = (0, 0);
        for leg in serial["usage"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|u| u["train"] == train["train"])
        {
            let end = leg["tick_ms"].as_u64().unwrap();
            let mut start = end - (ml(&leg["distance_mm"]) * 1000).div_ceil(speed);
            for boundary in [1001, 12003, 17009, end] {
                if boundary <= start || boundary > end {
                    continue;
                }
                let actual = observed.next().expect("missing meter or exit");
                assert_eq!(actual["unit"], leg["unit"]);
                assert_eq!(actual["train"], (i + 1).to_string());
                assert_eq!(actual["notch"], 8);
                assert_eq!(actual["ml_per_hour"], RATE.to_string());
                assert_eq!(actual["from_ms"], start);
                assert_eq!(actual["to_ms"], boundary);
                assert_eq!(actual["committed_by"]["t"], boundary);
                let numerator = (boundary - start) * RATE + carry;
                assert_eq!(ml(&actual["millilitres"]), numerator / HOUR);
                used += numerator / HOUR;
                carry = numerator % HOUR;
                start = boundary;
                rows += 1;
            }
        }
        assert!(used > 0 && observed.next().is_none());
        let tank = tank(fuel, id);
        assert_eq!(ml(&tank["millilitres"]) + used, 2_000_000);
        assert_eq!(ml(&tank["remainder"]), carry);
        assert_eq!(tank["remainder_denominator"], HOUR);
        total += used;
        residue += carry;
    }
    assert_eq!(rows, events.len(), "extra burn or stock change");
    assert_eq!(ml(&summary["consumed_ml"]), total);
    assert_eq!(ml(&summary["sum_remainders"]), residue);
    assert_eq!(ml(&summary["tank_ml"]) + total, 4_750_000);
    assert!(residue > 0);
}

#[test]
fn metered_worlds_match_committed_intervals() {
    let batch = report(
        metered(true, "42,7", FUEL).args([
            "--compute",
            "scoped-cpu",
            "--workers",
            "2",
            "--slice-events",
            "3",
            "--max-events",
            "1000",
        ]),
        0,
    );
    let fuel_digest = &batch["scenario"]["fuel"];
    assert_eq!(
        *fuel_digest,
        json!(Digest::hash(&fs::read(root().join(FUEL)).unwrap()))
    );
    assert_eq!(batch["successful_manifest"], true);
    assert!(batch["aggregate"].is_string());
    assert_eq!(batch["worlds"].as_array().unwrap().len(), 2);
    let mut plain = fixture(FUEL);
    plain["meter_at_ms"] = json!([]);
    let unsplit = card(&plain);
    for (i, seed) in ["7", "42"].into_iter().enumerate() {
        let serial = report(&mut metered(false, seed, FUEL), 0);
        let once = report(&mut metered(false, seed, &unsplit), 0);
        matches_serial(&batch["worlds"][i], &serial);
        matches_serial(&batch["checkpoints"][i], &serial);
        check_journal(&serial);
        for key in ["tanks", "pads"] {
            assert_eq!(serial["fuel"][key], once["fuel"][key]);
        }
        assert_eq!(serial["usage"], once["usage"]);
        assert_ne!(serial["input_digest"], once["input_digest"]);
        assert_ne!(serial["trace"], once["trace"]);
        assert_eq!(
            serial["events"].as_u64().unwrap(),
            once["events"].as_u64().unwrap() + 3
        );
        eprintln!(
            "seed {seed} movements={} commits={} trace={} interval and stock checks {:?}",
            serial["usage"].as_array().unwrap().len(),
            serial["events"],
            serial["trace"],
            serial["fuel"]["summary"]
        );
    }
}

#[test]
fn partial_meter_resumes_with_the_same_rate_and_restores_carry() {
    let dir = scratch();
    let sliced = report(
        metered(true, "42", FUEL)
            .args([
                "--max-events",
                "6",
                "--slice-events",
                "2",
                "--checkpoint-dir",
            ])
            .arg(&dir),
        4,
    );
    assert_eq!(sliced["status"], "cancelled");
    assert_eq!(sliced["successful_manifest"], false);
    assert!(sliced["aggregate"].is_null());
    let cut = dir.join("seed-42.checkpoint");
    let duplicate = dir.join("serial.checkpoint");
    let paused = report(
        metered(false, "42", FUEL)
            .args(["--max-events", "6", "--checkpoint"])
            .arg(&duplicate),
        0,
    );
    assert_eq!(fs::read(&cut).unwrap(), fs::read(&duplicate).unwrap());
    matches_serial(&sliced["checkpoints"][0], &paused);
    assert_eq!(paused["fuel"]["pending"], true);
    assert!(ml(&paused["fuel"]["summary"]["sum_remainders"]) > 0);
    let prefix = paused["fuel"]["events"].as_array().unwrap();
    let full = report(&mut metered(false, "42", FUEL), 0);
    assert!(
        full["fuel"]["events"]
            .as_array()
            .unwrap()
            .starts_with(prefix)
    );
    let resumed = report(metered(false, "42", FUEL).arg("--resume").arg(&cut), 0);
    assert_eq!(
        full, resumed,
        "restored meter must include the original prefix once"
    );
    let mut changed = fixture(FUEL);
    changed["rates"]["ml_per_hour"][8] = json!(RATE + 1);
    let path = card(&changed);
    reject(
        metered(false, "42", &path).arg("--resume").arg(&cut),
        1,
        "run-physical",
    );
    let other = report(&mut metered(true, "42", &path), 0);
    assert_ne!(
        other["worlds"][0]["input_root"],
        sliced["checkpoints"][0]["input_root"]
    );
    assert_ne!(
        other["worlds"][0]["physical"]["input_digest"],
        full["input_digest"]
    );
    eprintln!(
        "partial meter at {} ms resumed with {} existing rows, different rates refused",
        paused["frontier_tick_ms"],
        prefix.len()
    );
}

#[test]
fn insufficient_stock_stops_before_entry_and_retains_previous_slice() {
    // Neither service has stock. A later pad receipt cannot fund the first
    // movement. The departure exchange is the only safe event.
    let mut dry = fixture(FUEL);
    for i in [1, 3] {
        dry["tanks"][i]["opening_ml"] = json!(0);
    }
    dry["refuels"][0]["locomotive"] = json!(101);
    let path = card(&dry);
    let dir = scratch();
    let failed = report(
        metered(true, "42", &path)
            .args([
                "--max-events",
                "1000",
                "--slice-events",
                "1",
                "--checkpoint-dir",
            ])
            .arg(&dir),
        3,
    );
    assert_eq!(failed["status"], "failed");
    assert_eq!(failed["worlds"], json!([]));
    assert!(failed["aggregate"].is_null());
    assert_eq!(failed["successful_manifest"], false);
    assert_eq!(failed["errors"][0]["seed"], "42");
    let cause = failed["errors"][0]["error"].as_str().unwrap();
    for text in [
        "TankShortage locomotive=",
        "train=",
        "unit=",
        "available_ml=0",
        "required_ml=",
        "at_ms=0",
        "phase=Movement",
        "origin=",
        "oseq=",
    ] {
        assert!(cause.contains(text), "missing {text} in {cause}");
    }
    let safe = &failed["checkpoints"][0];
    assert_eq!(safe["error"], cause);
    assert_eq!(safe["physical"]["frontier_tick_ms"], -1);
    let prior = report(metered(false, "42", &path).args(["--max-events", "1"]), 0);
    matches_serial(safe, &prior);
    assert_eq!(prior["fuel"]["events"], json!([]));
    assert_eq!(prior["fuel"]["summary"]["consumed_ml"], "0");
    assert_eq!(prior["fuel"]["summary"]["pad_ml"], "350000");
    let refused = reject(
        metered(false, "42", &path)
            .arg("--resume")
            .arg(dir.join("seed-42.checkpoint")),
        1,
        cause,
    );
    assert!(refused.contains("seed=42"));
}

#[test]
fn take_fuel_only_for_powered_units_at_the_force_checked_notch() {
    let mut freight = fixture(FREIGHT);
    freight["west"]["locomotives"] = json!(2);
    freight["west"]["notch"] = json!(7);
    let mut fleet = fixture(POWER);
    fleet["assignments"] = json!({
        "eastbound":[{"locomotive":101, "powered":true}],
        "westbound":[{"locomotive":201, "powered":true},{"locomotive":202, "powered":false}]
    });
    let serial = report(
        cmd(false, "42")
            .arg("--freight")
            .arg(card(&freight))
            .arg("--power")
            .arg(card(&fleet))
            .args(["--fuel", FUEL]),
        0,
    );
    assert_eq!(
        serial["power"]["assignments"][1]["units"][1]["powered"],
        false
    );
    let fuel = &serial["fuel"];
    assert_eq!(tank(fuel, "202")["millilitres"], "200000");
    assert_eq!(tank(fuel, "202")["remainder"], "0");
    let mut seen = [false; 2];
    for event in fuel["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "consumed")
    {
        let (index, notch, rate) = match event["locomotive"].as_str().unwrap() {
            "101" => (0, 8, RATE),
            "201" => (1, 7, 252000),
            id => panic!("isolated or spare {id} burned fuel"),
        };
        seen[index] = true;
        assert_eq!(event["notch"], notch);
        assert_eq!(ml(&event["ml_per_hour"]), rate);
    }
    assert_eq!(seen, [true, true]);
    eprintln!("unit 202 hauled in isolation, the two powered units used distinct admitted notches");
}

#[test]
fn strict_fleet_and_timing_rejections() {
    for (pointer, value, expected) in [
        (
            "/tanks/1/locomotive",
            json!(103),
            "exact named locomotive fleet",
        ),
        ("/pads/0/yard", json!(9), "unknown yard"),
        ("/supplies/0/pad", json!(999), "unknown pad"),
        (
            "/refuels/0/locomotive",
            json!(555),
            "unknown stock location",
        ),
        ("/refuels/0/locomotive", json!(202), "RefuelLocation"),
        ("/refuels/0/at_ms", json!(20), "PadShortage"),
        ("/refuels/0/at_ms", json!(-1), "cannot precede"),
        ("/tanks/1/opening_ml", json!(5000001), "capacity"),
        ("/rates/version", json!(0), "positive version"),
    ] {
        let mut input = fixture(FUEL);
        *input.pointer_mut(pointer).unwrap() = value;
        reject(&mut metered(false, "42", card(&input)), 1, expected);
    }
    let mut input = fixture(FUEL);
    input["notches"] = json!([1, 1]);
    reject(&mut metered(false, "42", card(&input)), 1, "unknown field");
    // At least one of the two named units enters at zero. Try to
    // refuel that very unit at its origin while the train holds it.
    let serial = report(&mut metered(false, "42", FUEL), 0);
    let mut input = fixture(FUEL);
    let east = serial["power"]["assignments"][0]["departure_ms"] == 0;
    input["refuels"][0]["locomotive"] = json!(if east { 101 } else { 201 });
    input["refuels"][0]["pad"] = json!(if east { 11 } else { 12 });
    input["refuels"][0]["millilitres"] = json!(1);
    reject(&mut metered(false, "42", card(&input)), 1, "LocomotiveHeld");
}

#[test]
fn fuel_inputs_are_distinct_charged_and_optional() {
    let copy = card(&fixture(FUEL));
    for batch in [false, true] {
        reject(
            cmd(batch, "42").args(["--fuel", FUEL]),
            2,
            "--fuel requires --power",
        );
        reject(
            cmd(batch, "42").args(["--power", POWER, "--fuel", FUEL]),
            2,
            "--power requires --freight",
        );
        reject(&mut metered(batch, "42", POWER), 2, "fuel input duplicates");
        reject(
            metered(batch, "42", FUEL).args(["--fuel", FUEL]),
            2,
            "--fuel",
        );
        reject(
            metered(batch, "42", &copy).arg("--report").arg(&copy),
            2,
            "different files",
        );
        #[cfg(unix)]
        {
            let link = scratch().join("fuel");
            fs::hard_link(&copy, &link).unwrap();
            reject(
                metered(batch, "42", &copy).arg("--report").arg(link),
                2,
                "different files",
            );
        }
    }
    assert_eq!(
        fixture(FUEL),
        serde_json::from_slice::<Value>(&fs::read(&copy).unwrap()).unwrap()
    );
    reject(
        metered(false, "42", &copy).arg("--checkpoint").arg(&copy),
        2,
        "different files",
    );
    let large = scratch().join("large.json");
    File::create_new(&large)
        .unwrap()
        .write_all(&vec![b' '; 1_048_577])
        .unwrap();
    reject(&mut metered(true, "42", large), 3, "fuel input exceeds");
    let files = [POWER, FREIGHT, FUEL];
    let total: u64 = files
        .iter()
        .map(|file| fs::metadata(root().join(file)).unwrap().len())
        .sum();
    let projection = 40 * 1_048_576 + 32 * total;
    let refused = report(
        metered(true, "42", FUEL)
            .arg("--working-bytes")
            .arg((projection - 1).to_string()),
        4,
    );
    assert_eq!(refused["runner_calls"], 0);
    let accepted = report(&mut metered(true, "42", FUEL), 0);
    assert_eq!(accepted["scenario"]["bytes"], total);
    assert_eq!(
        accepted["byte_accounts"]["world_working_projection"],
        projection
    );

    let mut baseline = cmd(true, "42");
    let off = report(baseline.args(["--power", POWER, "--freight", FREIGHT]), 0);
    let serial = report(
        cmd(false, "42").args(["--power", POWER, "--freight", FREIGHT]),
        0,
    );
    assert!(serial.get("fuel").is_none() && off["scenario"].get("fuel").is_none());
    assert!(off["worlds"][0]["physical"].get("fuel").is_none());
    assert_eq!(serial["trace"], off["worlds"][0]["physical"]["trace"]);
    assert_ne!(
        off["worlds"][0]["input_root"],
        accepted["worlds"][0]["input_root"]
    );
    // Compute the previous source framing independently so that omitting
    // fuel cannot silently add a fifth null slot to an existing job.
    let mut v2 = b"frr.physical-batch/source/v2\0".to_vec();
    v2.extend(17_u64.to_be_bytes());
    v2.extend(b"shortline-mini/v1");
    v2.extend(42_u64.to_be_bytes());
    v2.push(1);
    v2.extend(Digest::hash(&fs::read(root().join(FREIGHT)).unwrap()).to_bytes());
    v2.extend([0, 0, 1]);
    v2.extend(Digest::hash(&fs::read(root().join(POWER)).unwrap()).to_bytes());
    v2.extend(b"owner");
    assert_eq!(off["worlds"][0]["input_root"], json!(Digest::hash(&v2)));
    eprintln!(
        "{total} bytes in three roles charged before replay, refused aliases, original v2 job remains fuel-free"
    );
}
