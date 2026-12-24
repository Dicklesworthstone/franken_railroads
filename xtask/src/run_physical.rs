//! Execute a generated constant-speed meet through the deterministic kernel.
mod crews;
pub(crate) mod duties;
pub(crate) mod equipment;
mod freight;
pub(crate) mod fuel;
mod operating;
mod power;
mod sheet;
pub(crate) mod source;
mod traffic;
pub(crate) mod work;

use crate::gen_topology::write_report;
use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKindRegistry, RailroadId, UnitId},
    quantity::{Kg, Mm},
    time::{ScenarioEpoch, Tick, TickInterval, UtcMillis},
};
use frr_gen::{
    GeneratedTopology, generate_topology,
    movement::{
        corridor::{Corridor, Passage, ServiceTimetable, Train},
        verify::verify_service_timetable,
    },
};
use frr_kernel::{
    entity::{Car, Consist, EntityRoster},
    movement::{
        MovementReplay, MovementScript, ReplayGuards, ReplayOptions, RunStep, TrackResource,
        TrainRun,
    },
};
use frr_net_schema::LinkId;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

const USAGE: &str = "cargo xtask run-physical --card <shortline-mini/v1|shortline/v1> --seed <u64> [--freight <scenario.json>] [--equipment <envelope.json>] [--crew <crew.json>] [--crew-pay <rates.json>] [--power <fleet.json>] [--fuel <fuel.json>] [--possessions <work.json>] [--operation <owner|trackage|haulage>] [--max-events <u64>] [--checkpoint <file>] [--resume <file>] [--report <file>] [--train-sheet <file>] [--traffic-window <start_ms>..<end_ms>]...";

struct Options<'a> {
    card: &'a str,
    seed: u64,
    freight: Option<&'a str>,
    equipment: Option<&'a str>,
    crew: Option<&'a str>,
    crew_pay: Option<&'a str>,
    power: Option<&'a str>,
    fuel: Option<&'a str>,
    possessions: Option<&'a str>,
    operation: operating::Operation,
    max_events: u64,
    checkpoint: Option<&'a str>,
    resume: Option<&'a str>,
    report: Option<&'a str>,
    train_sheet: Option<&'a str>,
    traffic_windows: Vec<TickInterval>,
}

/// Recognize symlinks and (on Unix) hard links to the same source.
pub(crate) fn same_file(a: &Path, b: &Path) -> bool {
    // A pair of not-yet-created outputs can have the same leaf beneath
    // different spellings of one directory, including a symlinked parent.
    let parent = |p: &Path| {
        let dir = p.parent()?;
        std::fs::canonicalize(if dir.as_os_str().is_empty() {
            Path::new(".")
        } else {
            dir
        })
        .ok()
    };
    if a == b
        || (a.file_name().is_some()
            && a.file_name() == b.file_name()
            && parent(a).zip(parent(b)).is_some_and(|(a, b)| a == b))
        || std::fs::canonicalize(a)
            .ok()
            .zip(std::fs::canonicalize(b).ok())
            .is_some_and(|(a, b)| a == b)
    {
        return true;
    }
    #[cfg(unix)]
    if let (Ok(a), Ok(b)) = (a.metadata(), b.metadata()) {
        use std::os::unix::fs::MetadataExt;
        return (a.dev(), a.ino()) == (b.dev(), b.ino());
    }
    false
}

fn parse(args: &[String]) -> Result<Options<'_>, String> {
    let (mut card, mut seed, mut max_events) = (None, None, None);
    let (mut checkpoint, mut resume, mut report) = (None, None, None);
    let mut freight = None;
    let mut operation = None;
    let mut equipment = None;
    let mut crew = None;
    let mut crew_pay = None;
    let mut power = None;
    let mut fuel = None;
    let mut possessions = None;
    let mut train_sheet = None;
    let mut traffic_windows = Vec::new();
    let mut args = args.iter().map(String::as_str);
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .filter(|value| !value.is_empty() && !value.starts_with("--"))
            .ok_or_else(|| format!("missing value for {flag}"))?;
        match flag {
            "--card" if card.is_none() => card = Some(value),
            "--seed" if seed.is_none() => {
                seed = Some(
                    value
                        .parse::<u64>()
                        .map_err(|_| "expected an unsigned 64-bit seed")?,
                )
            }
            "--max-events" if max_events.is_none() => {
                max_events = Some(
                    value
                        .parse::<u64>()
                        .map_err(|_| "expected an unsigned 64-bit event budget")?,
                )
            }
            "--freight" if freight.is_none() => freight = Some(value),
            "--crew" if crew.is_none() => crew = Some(value),
            "--crew-pay" if crew_pay.is_none() => crew_pay = Some(value),
            "--power" if power.is_none() => power = Some(value),
            "--fuel" if fuel.is_none() => fuel = Some(value),
            "--possessions" if possessions.is_none() => possessions = Some(value),
            "--equipment" if equipment.is_none() => equipment = Some(value),
            "--operation" if operation.is_none() => {
                operation = Some(operating::Operation::parse(value)?)
            }
            "--checkpoint" if checkpoint.is_none() => checkpoint = Some(value),
            "--resume" if resume.is_none() => resume = Some(value),
            "--report" if report.is_none() => report = Some(value),
            "--train-sheet" if train_sheet.is_none() => train_sheet = Some(value),
            "--traffic-window" => traffic::add_window(&mut traffic_windows, value)?,
            _ => return Err(format!("unknown or repeated option {flag}")),
        }
    }
    if let (Some(checkpoint), Some(report)) = (checkpoint, report)
        && same_file(Path::new(checkpoint), Path::new(report))
    {
        return Err("checkpoint and JSON report must use different files".into());
    }
    // A saved cut can be replayed under several rate cards. Protect it
    // before any output is published, even when the names differ.
    if let Some(saved) = resume
        && [checkpoint, report]
            .into_iter()
            .flatten()
            .any(|output| same_file(Path::new(saved), Path::new(output)))
    {
        return Err("resume input and checkpoint or JSON report must use different files".into());
    }
    if let Some(sheet) = train_sheet
        && [checkpoint, resume, report]
            .into_iter()
            .flatten()
            .any(|other| same_file(Path::new(sheet), Path::new(other)))
    {
        return Err("train sheet must be separate from checkpoint, resume and JSON report".into());
    }
    if power.is_some() && freight.is_none() {
        return Err("--power requires --freight with a force-checked locomotive complement".into());
    }
    if fuel.is_some() && power.is_none() {
        return Err("--fuel requires --power and --freight".into());
    }
    if crew_pay.is_some() && crew.is_none() {
        return Err("--crew-pay requires --crew with execute_duties enabled".into());
    }
    let mut seen = Vec::new();
    for (kind, input) in [
        ("freight", freight),
        ("equipment", equipment),
        ("crew", crew),
        ("crew pay", crew_pay),
        ("power", power),
        ("fuel", fuel),
        ("possessions", possessions),
    ] {
        let Some(input) = input else { continue };
        let input = Path::new(input);
        if seen.iter().any(|&previous| same_file(input, previous))
            || resume.is_some_and(|file| same_file(input, Path::new(file)))
        {
            return Err(format!(
                "{kind} input duplicates another scenario or resume file"
            ));
        }
        seen.push(input);
        for output in [checkpoint, report, train_sheet].into_iter().flatten() {
            if same_file(input, Path::new(output)) {
                return Err(format!("{kind} input and output must use different files"));
            }
        }
    }
    Ok(Options {
        freight,
        equipment,
        crew,
        crew_pay,
        power,
        fuel,
        possessions,
        operation: operation.unwrap_or(operating::Operation::Owner),
        card: card.ok_or("--card is required")?,
        seed: seed.ok_or("--seed is required")?,
        max_events: max_events.unwrap_or(u64::MAX),
        checkpoint,
        resume,
        report,
        train_sheet,
        traffic_windows,
    })
}

fn key(kind: u8, serial: u64) -> Result<EntityKey, String> {
    let kinds = EntityKindRegistry::built_in().map_err(|e| e.to_string())?;
    EntityKey::new_checked(kinds.kind(kind).map_err(|e| e.to_string())?, serial)
        .map_err(|e| e.to_string())
}

fn consist_fixture(east: EntityKey, west: EntityKey) -> Result<EntityRoster, String> {
    let mut cars = Vec::new();
    let mut consists = Vec::new();
    let mut serial = 1;
    for (train, count, load) in [(east, 10, 30_000), (west, 18, 20_000)] {
        let mut members = Vec::new();
        for _ in 0..count {
            let car = key(3, serial)?;
            serial += 1;
            cars.push(Car {
                key: car,
                tare: Kg::new(30_000),
                load: Kg::new(load),
                length: Mm::new(25_000),
            });
            members.push(car);
        }
        consists.push(Consist {
            train,
            cars: members,
        });
    }
    EntityRoster::new(cars, consists, []).map_err(|e| e.to_string())
}

fn train_run(
    train: EntityKey,
    path: &[Passage],
    units: &BTreeMap<LinkId, UnitId>,
) -> Result<TrainRun, String> {
    let steps = path
        .iter()
        .map(|passage| {
            let unit = *units
                .get(&passage.span.link().link)
                .ok_or("scheduled passage has no physical resource")?;
            Ok(RunStep {
                unit,
                from: passage.from,
                to: passage.to,
                enter: passage.enter,
                exit: passage.exit,
                clear: passage.clear,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(TrainRun {
        train,
        railroad: RailroadId::new_checked(1),
        steps,
    })
}

struct RunInputs {
    roster: EntityRoster,
    specs: [Train; 2],
    timetable: ServiceTimetable,
    admission: Option<freight::Admission>,
}

fn fixed_meet(
    topology: &GeneratedTopology,
    east: EntityKey,
    west: EntityKey,
) -> Result<RunInputs, String> {
    let roster = consist_fixture(east, west)?;
    let east_train = Train {
        length: roster.train_length(east).map_err(|e| e.to_string())?,
        ready: Tick::ZERO,
        speed_mm_per_s: 15_000,
    };
    let west_train = Train {
        length: roster.train_length(west).map_err(|e| e.to_string())?,
        ready: Tick::ZERO,
        speed_mm_per_s: 12_000,
    };
    let timetable = Corridor::from_generated(topology)
        .map_err(|e| e.to_string())?
        .schedule_services(east_train, west_train)
        .map_err(|e| e.to_string())?;
    verify_service_timetable(topology, east_train, west_train, &timetable)
        .map_err(|e| e.to_string())?;
    Ok(RunInputs {
        roster,
        specs: [east_train, west_train],
        timetable,
        admission: None,
    })
}

/// Immutable file contents. A batch shares these across its admitted worlds.
/// No worker needs a path, and a later file change cannot affect a later seed.
pub(crate) struct ReplayInputs {
    pub operation: source::Operation,
    pub freight: Option<Vec<u8>>,
    pub equipment: Option<Vec<u8>>,
    pub crew: Option<Vec<u8>>,
    pub crew_pay: Option<duties::RateCard>,
    pub power: Option<Vec<u8>>,
    pub fuel: Option<Vec<u8>>,
    pub possessions: Option<Vec<u8>>,
}

pub(crate) struct Prepared {
    pub topology: GeneratedTopology,
    pub replay: MovementReplay,
    timetable: ServiceTimetable,
    trains: Vec<Value>,
    masses: [(EntityKey, Kg); 2],
    rights_report: Value,
    equipment_report: Option<Value>,
    crew_digest: Option<frr_core::Digest>,
    power_report: Option<Value>,
    pub meter: Option<fuel::Meter>,
    pub work: Option<work::Program>,
}

impl Prepared {
    /// Only the two scheduled legs and crew pairs plus fixed-size digests
    /// survive retirement. Full fleet and car lists belong to the serial run.
    pub(crate) fn assignments(&self) -> Value {
        let crews = self
            .replay
            .crew_coverage()
            .iter()
            .map(|row| {
                json!({
                    "train": format!("{:016x}", row.train.raw()),
                    "engineer": row.engineer.serial().to_string(),
                    "conductor": row.conductor.serial().to_string(),
                })
            })
            .collect::<Vec<_>>();
        json!({
            "admission": self.rights_report,
            "equipment_scenario": self.equipment_report.as_ref().map(|r| &r["scenario_digest"]),
            "power_plan": self.power_report.as_ref().map(|r| &r["plan_digest"]),
            "crew": crews,
        })
    }
}

/// Both front ends take exactly the same route from checked consists to the
/// kernel. Batch callers enter here only on the first admitted slice.
pub(crate) fn prepare(
    card: &str,
    seed: u64,
    inputs: &ReplayInputs,
    saved: Option<&[u8]>,
) -> Result<Prepared, String> {
    let topology = generate_topology(card, seed).map_err(|e| e.to_string())?;
    let east = key(2, 1)?;
    let west = key(2, 2)?;
    let RunInputs {
        roster,
        specs,
        timetable,
        admission,
    } = match inputs.freight.as_deref() {
        Some(bytes) => freight::from_bytes(bytes, &topology, east, west)?,
        None => fixed_meet(&topology, east, west)?,
    };

    let epoch = source::elapsed_epoch();
    let mut trains = Vec::new();
    let mut masses = [(east, Kg::ZERO), (west, Kg::ZERO)];
    for (index, (train, gross)) in masses.iter_mut().enumerate() {
        let train = *train;
        let spec = specs[index];
        let (car_count, mass) = match &admission {
            Some(freight) => {
                let departure = &freight.departures[index];
                (
                    departure.cars.len(),
                    departure
                        .car_mass
                        .checked_add(departure.locomotive_mass)
                        .map_err(|e| e.to_string())?,
                )
            }
            None => (
                roster.consist(train).ok_or("missing consist")?.cars.len(),
                roster.train_mass(train).map_err(|e| e.to_string())?,
            ),
        };
        *gross = mass;
        let mut row = json!({
            "train": format!("{:016x}", train.raw()), "cars": car_count,
            "gross_kg": mass.get().to_string(), "length_mm": spec.length.get().to_string(),
            "speed_mm_per_s": spec.speed_mm_per_s.to_string(),
        });
        if let Some(freight) = &admission {
            row["ruling_grade_ppm"] = json!(freight.ruling_grades_ppm[index]);
            if let Some(digest) = freight.profile {
                row["rail_profile_digest"] = json!(digest);
            }
            let path = if index == 0 {
                timetable.east()
            } else {
                timetable.west()
            };
            let arrival = path.last().ok_or("empty freight traversal")?;
            row["planned_head_arrival_ms"] = json!(arrival.exit.get());
            row["planned_tail_clear_ms"] = json!(arrival.clear.get());
        }
        trains.push(row);
    }
    let mut script = source::route(
        &topology,
        roster,
        &timetable,
        admission
            .as_ref()
            .map_or_else(|| topology.digest(), |a| a.input),
        epoch,
    )?;
    let (possessions, mut work) = match inputs.possessions.as_deref() {
        Some(bytes) => {
            let (plans, program) = work::bind(bytes, &mut script, &mut trains)?;
            (plans, Some(program))
        }
        None => (Vec::new(), None),
    };
    let (operating_plan, rights_report) = source::admit(&topology, &mut script, inputs.operation)?;
    let powered = inputs
        .power
        .as_deref()
        .map(|bytes| power::from_bytes(bytes, &script, admission.as_ref()))
        .transpose()?;
    let equipment = inputs
        .equipment
        .as_deref()
        .map(|bytes| {
            equipment::from_bytes(
                bytes,
                &script,
                &specs,
                admission.as_ref(),
                powered.as_ref().map(|p| &p.plan),
            )
        })
        .transpose()?;
    let (equipment, equipment_report) = equipment.unzip();
    let crews = inputs
        .crew
        .as_deref()
        .map(|bytes| crews::from_bytes(bytes, &script, work.as_ref().map(|p| &p.requested)))
        .transpose()?;
    let (crews, crew_digest, executed) = match crews {
        Some((plan, digest, execute)) => (Some(plan), Some(digest), execute),
        None => (None, None, false),
    };
    if inputs.crew_pay.is_some() && !executed {
        return Err("--crew-pay requires --crew with execute_duties enabled".into());
    }
    if let (Some(program), Some(crews)) = (&mut work, &crews) {
        program.record_calls(crews)?;
    }
    let (power, power_report) = powered.map_or((None, None), |p| (Some(p.plan), Some(p.report)));
    let (fuel, meter) = inputs
        .fuel
        .as_deref()
        .map(|bytes| fuel::bind(bytes, &script, power.as_ref(), admission.as_ref()))
        .transpose()?
        .unzip();
    let guards = ReplayGuards {
        equipment,
        crews,
        power,
        fuel,
    };
    let (switches, departures) =
        admission.map_or((Vec::new(), None), |a| (a.switches, Some(a.departures)));
    let replay_options = ReplayOptions {
        possessions,
        handoffs: Vec::new(),
        switches,
        departures,
        operating_plan: Some(operating_plan),
    };
    let replay = match (saved, executed) {
        (Some(bytes), true) => MovementReplay::restore_with_crew_duties(
            script,
            replay_options,
            guards,
            bytes,
            ContentHash::hash(bytes),
        ),
        (None, true) => MovementReplay::with_crew_duties(script, replay_options, guards),
        (Some(bytes), false) => MovementReplay::restore_with_guards(
            script,
            replay_options,
            guards,
            bytes,
            ContentHash::hash(bytes),
        ),
        (None, false) => MovementReplay::with_guards(script, replay_options, guards),
    }
    .map_err(|e| e.to_string())?;
    Ok(Prepared {
        topology,
        replay,
        timetable,
        trains,
        masses,
        rights_report,
        equipment_report,
        crew_digest,
        power_report,
        meter,
        work,
    })
}

fn execute(options: &Options<'_>) -> Result<Value, String> {
    let read = |kind: &str, path: Option<&str>| {
        path.map(|p| std::fs::read(p).map_err(|e| format!("read {kind} {p}: {e}")))
            .transpose()
    };
    let inputs = ReplayInputs {
        operation: options.operation,
        freight: read("freight scenario", options.freight)?,
        equipment: read("equipment scenario", options.equipment)?,
        crew: read("crew card", options.crew)?,
        crew_pay: options
            .crew_pay
            .map(|p| duties::read(Path::new(p)))
            .transpose()?,
        power: read("power scenario", options.power)?,
        fuel: read("fuel card", options.fuel)?,
        possessions: read("possession card", options.possessions)?,
    };
    let saved = read("checkpoint", options.resume)?;
    let Prepared {
        topology,
        mut replay,
        timetable,
        trains,
        masses,
        rights_report,
        equipment_report,
        crew_digest,
        mut power_report,
        meter,
        work,
    } = prepare(options.card, options.seed, &inputs, saved.as_deref())?;
    let model = if options.freight.is_some() {
        "synthetic ruling-grade steady speeds with admitted departure consists"
    } else {
        "synthetic constant-speed meet with off-corridor terminal staging"
    };
    let east = key(2, 1)?;
    let west = key(2, 2)?;
    let result = replay
        .run_until_with_context(Tick::new(i64::MAX), options.max_events)
        .map_err(|e| format!("seed={} {e}", options.seed))?;
    let fuel_report = meter.map(|m| m.report(&replay, &result)).transpose()?;
    let duties = duties::actual(&replay, &result, inputs.crew_pay.as_ref())?;
    let traffic = if options.traffic_windows.is_empty() {
        None
    } else {
        Some(traffic::report(
            &topology,
            &replay,
            &result,
            &masses,
            &options.traffic_windows,
        )?)
    };
    let checkpoint = replay.checkpoint();
    if let Some(path) = options.checkpoint {
        write_report(Path::new(path), checkpoint.bytes())
            .map_err(|e| format!("write checkpoint {path}: {e}"))?;
    }
    let usage: Vec<_> = replay
        .usage()
        .map(|(event, movement)| {
            json!({
                "train": format!("{:016x}", movement.train.raw()),
                "unit": movement.unit.get(),
                "railroad": movement.railroad.get(),
                "tick_ms": event.t.get(),
                "distance_mm": movement.mm.to_string(),
                "gross_kg": movement.gross_kg.to_string(),
            })
        })
        .collect();
    let arrivals: Vec<_> = replay
        .arrivals()
        .map(|arrival| {
            json!({
                "car": arrival.car.serial().to_string(),
                "train": format!("{:016x}", arrival.train.raw()),
                "terminal_anchor": format!("{:032x}", arrival.at.get()),
                "tick_ms": arrival.committed_by.t.get(),
                "committed_by": arrival.committed_by,
            })
        })
        .collect();
    let mut report = json!({
        "schema": "frr.physical-replay/v1",
        "model": model,
        "admission": rights_report,
        "input_digest": replay.script_digest(),
        "card": topology.card, "seed": topology.seed.to_string(),
        "topology_digest": topology.digest(),
        "status": if result.pending == 0 { "completed" } else { "paused" },
        "events": result.events, "pending": result.pending,
        "frontier_tick_ms": result.frontier.map(|key| key.t.get()),
        "cars": result.cars, "trace": result.trace,
        "checkpoint_digest": checkpoint.digest(),
        "schedule_kind": if timetable.meet().is_some() { "passing_meet" } else { "terminal_sequence" },
        "siding": timetable.meet().map(|meet| format!("{:032x}", meet.siding.get())),
        "siding_train": timetable.meet().map(|meet| format!("{:016x}",
            (if meet.east_uses_siding { east } else { west }).raw())),
        "trains": trains,
        "totals": {
            "gross_mass_distance_kg_mm": result.kg_mm.get().to_string(),
            "train_distance_mm": result.distance_mm.to_string(),
            "car_distance_mm": result.car_mm.get().to_string(),
        },
        "usage": usage,
        "car_arrivals": arrivals,
    });
    if let Some(traffic) = traffic {
        report["traffic"] = traffic;
    }
    if let Some(equipment) = equipment_report {
        report["equipment"] = equipment;
    }
    if let Some(digest) = crew_digest {
        let plan = crews::report(&replay, digest);
        report["crew"] = match &duties {
            None => plan,
            Some(d) => json!({"plan":plan,"actual":d}),
        };
    }
    if let Some(power) = &mut power_report {
        let states = replay
            .power_state()
            .map_err(|e| e.to_string())?
            .ok_or("power-enabled replay lost its locomotive state")?;
        power["fleet"] = json!(
            states
                .into_iter()
                .map(|unit| json!({
                    "locomotive": unit.locomotive.serial().to_string(),
                    "at_anchor": format!("{:032x}", unit.at.get()),
                    "available_ms": unit.available_at.get(),
                    "train": unit.train.map(|train| format!("{:016x}", train.raw())),
                    "last_train": unit.last_train.map(|train| format!("{:016x}", train.raw())),
                }))
                .collect::<Vec<_>>()
        );
    }
    if let Some(power) = power_report {
        report["power"] = power;
    }
    if let Some(fuel) = fuel_report {
        report["fuel"] = fuel;
    }
    if let Some(work) = work {
        // The original meet determines the paths, including any siding.
        // After a uniform hold the trains may no longer meet there.
        report["original_schedule_kind"] = report["schedule_kind"].clone();
        report["schedule_kind"] = json!("protected_routes");
        report["maintenance"] = work.report(&replay);
    }
    if let Some(path) = options.train_sheet {
        let mut bytes = serde_json::to_vec(&sheet::project(
            &replay,
            &result,
            &report,
            duties.as_ref(),
            inputs.crew_pay.as_ref(),
        )?)
        .map_err(|e| e.to_string())?;
        bytes.push(b'\n');
        write_report(Path::new(path), &bytes)
            .map_err(|e| format!("write train sheet {path}: {e}"))?;
    }
    Ok(report)
}

pub fn run(args: &[String]) -> ExitCode {
    if matches!(args, [flag] if flag == "--help" || flag == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let options = match parse(args) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("{error}\nUsage: {USAGE}");
            return ExitCode::from(crate::EXIT_USAGE);
        }
    };
    let result = execute(&options).and_then(|report| {
        let mut bytes = serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?;
        bytes.push(b'\n');
        match options.report {
            Some(path) => write_report(Path::new(path), &bytes),
            None => io::stdout().lock().write_all(&bytes),
        }
        .map_err(|e| e.to_string())
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("run-physical: {error}");
            ExitCode::FAILURE
        }
    }
}
