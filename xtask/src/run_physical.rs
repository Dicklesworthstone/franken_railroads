//! Execute a generated constant-speed meet through the deterministic kernel.
mod crews;
mod equipment;
mod freight;
mod operating;
mod power;

use crate::gen_topology::write_report;
use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKindRegistry, RailroadId, UnitId},
    quantity::{Kg, Mm},
    time::{ScenarioEpoch, Tick, UtcMillis},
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

const USAGE: &str = "cargo xtask run-physical --card <shortline-mini/v1|shortline/v1> --seed <u64> [--freight <scenario.json>] [--equipment <envelope.json>] [--crew <crew.json>] [--power <fleet.json>] [--operation <owner|trackage|haulage>] [--max-events <u64>] [--checkpoint <file>] [--resume <file>] [--report <file>]";

struct Options<'a> {
    card: &'a str,
    seed: u64,
    freight: Option<&'a str>,
    equipment: Option<&'a str>,
    crew: Option<&'a str>,
    power: Option<&'a str>,
    operation: operating::Operation,
    max_events: u64,
    checkpoint: Option<&'a str>,
    resume: Option<&'a str>,
    report: Option<&'a str>,
}

fn parse(args: &[String]) -> Result<Options<'_>, String> {
    let (mut card, mut seed, mut max_events) = (None, None, None);
    let (mut checkpoint, mut resume, mut report) = (None, None, None);
    let mut freight = None;
    let mut operation = None;
    let mut equipment = None;
    let mut crew = None;
    let mut power = None;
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
            "--power" if power.is_none() => power = Some(value),
            "--equipment" if equipment.is_none() => equipment = Some(value),
            "--operation" if operation.is_none() => {
                operation = Some(operating::Operation::parse(value)?)
            }
            "--checkpoint" if checkpoint.is_none() => checkpoint = Some(value),
            "--resume" if resume.is_none() => resume = Some(value),
            "--report" if report.is_none() => report = Some(value),
            _ => return Err(format!("unknown or repeated option {flag}")),
        }
    }
    if let (Some(checkpoint), Some(report)) = (checkpoint, report)
        && Path::new(checkpoint) == Path::new(report)
    {
        return Err("checkpoint and JSON report must use different files".into());
    }
    if power.is_some() && freight.is_none() {
        return Err("--power requires --freight with a force-checked locomotive complement".into());
    }
    for (kind, input) in [
        ("freight", freight),
        ("equipment", equipment),
        ("crew", crew),
        ("power", power),
    ] {
        let Some(input) = input else { continue };
        for output in [checkpoint, report].into_iter().flatten() {
            if Path::new(output) == Path::new(input)
                || std::fs::canonicalize(input)
                    .ok()
                    .zip(std::fs::canonicalize(output).ok())
                    .is_some_and(|(a, b)| a == b)
            {
                return Err(format!("{kind} input and output must use different files"));
            }
        }
    }
    Ok(Options {
        freight,
        equipment,
        crew,
        power,
        operation: operation.unwrap_or(operating::Operation::Owner),
        card: card.ok_or("--card is required")?,
        seed: seed.ok_or("--seed is required")?,
        max_events: max_events.unwrap_or(u64::MAX),
        checkpoint,
        resume,
        report,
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

fn execute(options: &Options<'_>) -> Result<Value, String> {
    let topology = generate_topology(options.card, options.seed).map_err(|e| e.to_string())?;
    let east = key(2, 1)?;
    let west = key(2, 2)?;
    let RunInputs {
        roster,
        specs,
        timetable,
        admission,
    } = match options.freight {
        Some(path) => freight::load(path, &topology, east, west)?,
        None => fixed_meet(&topology, east, west)?,
    };

    let edges: BTreeMap<_, _> = topology
        .graph
        .edges()
        .iter()
        .map(|&(link, from, to)| (link, (from, to)))
        .collect();
    let mut units = BTreeMap::new();
    let mut resources = Vec::new();
    for (i, &span) in topology.graph.spans().iter().enumerate() {
        let number = u32::try_from(i + 1).map_err(|_| "too many track resources")?;
        let unit = UnitId::new_checked(number);
        let (from, to) = *edges
            .get(&span.link().link)
            .ok_or("span has no physical edge")?;
        units.insert(span.link().link, unit);
        resources.push(TrackResource {
            unit,
            span,
            from,
            to,
        });
    }
    let mut runs = vec![
        train_run(east, timetable.east(), &units)?,
        train_run(west, timetable.west(), &units)?,
    ];
    let epoch = ScenarioEpoch::new(
        UtcMillis::new(0),
        ContentHash::hash(b"frr.synthetic.elapsed-time/v1"),
    );
    let (operating_plan, rights_report) = operating::build(
        topology.digest(),
        epoch.id(),
        &resources,
        &mut runs,
        options.operation,
    )?;
    let mut trains = Vec::new();
    for (index, train) in [east, west].into_iter().enumerate() {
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
        let mut row = json!({
            "train": format!("{:016x}", train.raw()), "cars": car_count,
            "gross_kg": mass.get().to_string(), "length_mm": spec.length.get().to_string(),
            "speed_mm_per_s": spec.speed_mm_per_s.to_string(),
        });
        if admission.is_some() {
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
    let script = MovementScript {
        input: admission
            .as_ref()
            .map_or_else(|| topology.digest(), |a| a.input),
        epoch,
        resources,
        roster,
        runs,
    };
    let powered = options
        .power
        .map(|path| power::load(path, &script, admission.as_ref()))
        .transpose()?;
    let equipment = options
        .equipment
        .map(|path| {
            equipment::load(
                path,
                &script,
                &specs,
                admission.as_ref(),
                powered.as_ref().map(|p| &p.plan),
            )
        })
        .transpose()?;
    let (equipment, equipment_report) = equipment.unzip();
    let crews = options
        .crew
        .map(|path| crews::load(path, &script))
        .transpose()?;
    let (crews, crew_digest) = crews.unzip();
    let (power, mut power_report) =
        powered.map_or((None, None), |p| (Some(p.plan), Some(p.report)));
    let guards = ReplayGuards {
        equipment,
        crews,
        power,
    };
    let saved = options
        .resume
        .map(|path| std::fs::read(path).map_err(|e| format!("read checkpoint {path}: {e}")))
        .transpose()?;
    let model = if admission.is_some() {
        "synthetic ruling-grade steady speeds with admitted departure consists"
    } else {
        "synthetic constant-speed meet with off-corridor terminal staging"
    };
    let (switches, departures) =
        admission.map_or((Vec::new(), None), |a| (a.switches, Some(a.departures)));
    let replay_options = ReplayOptions {
        switches,
        departures,
        operating_plan: Some(operating_plan),
    };
    let mut replay = match saved {
        Some(bytes) => MovementReplay::restore_with_guards(
            script,
            replay_options,
            guards,
            &bytes,
            ContentHash::hash(&bytes),
        ),
        None => MovementReplay::with_guards(script, replay_options, guards),
    }
    .map_err(|e| e.to_string())?;
    let result = replay.run(options.max_events).map_err(|e| e.to_string())?;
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
    if let Some(equipment) = equipment_report {
        report["equipment"] = equipment;
    }
    if let Some(digest) = crew_digest {
        report["crew"] = crews::report(&replay, digest);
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
