//! Shortline operating-plan scenario adapter for the dated itinerary producer (BD-0097.3).
use frr_core::{
    Digest,
    ids::EvidenceCutId,
    key::{BlockId, EntityKey, EntityKindRegistry, InterchangeId, RailroadId, ShipmentId, YardId},
    quantity::DurationMs,
    service::{PlanId, ServiceDate, ServiceRun, ServiceSymbol, WeekTime},
    time::{
        CivilDate, LocalResolution, LocalTime, OperatingCalendar, PinnedZoneRules, ScenarioEpoch,
        Tick, UtcMillis, ZoneRules, ZoneRulesId,
    },
};
use frr_plan::{
    check::{
        connections::{AmbiguityRule, PickupStop, expand_pickups},
        itinerary::{CarryingLeg, CheckInput, Handoff, ReleasedCar, Transfer},
    },
    schema::{PlanVersionRef, ServicePromiseId},
};
use frr_plan_solve::itinerary::{Gap, SearchFault, earliest_itinerary};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Write},
    process::ExitCode,
};

const USAGE: &str = "cargo xtask plan-trip --scenario <scenario.json>";
const DAY: i64 = 86_400_000;
const WEEK: i64 = 7 * DAY;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    timetable: Timetable,
    release: Release,
    built_at_ms: i64,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Timetable {
    plan: u32,
    version: u32,
    services: Vec<Service>,
    connections: Vec<Connection>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Service {
    name: String,
    symbol: u32,
    section: u8,
    carrier: u32,
    block: u32,
    from: u32,
    to: u32,
    cutoff_ms: i64,
    depart_ms: i64,
    arrive_ms: i64,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Connection {
    inbound: String,
    outbound: String,
    standard_ms: u64,
    handoff: Option<Interchange>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Interchange {
    interchange: u32,
    from_carrier: u32,
    to_carrier: u32,
    eligible_ms: i64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Release {
    car: u64,
    shipment: u64,
    promise: u64,
    origin: u32,
    destination: u32,
    ready_ms: i64,
}

struct Calendar {
    origin: CivilDate,
    rules: PinnedZoneRules,
    calendar: OperatingCalendar,
    epoch: ScenarioEpoch,
}
impl Calendar {
    fn synthetic_utc() -> Self {
        let zone = ZoneRulesId::new("Shortline/UTC").expect("valid fixed zone identifier");
        let table = ZoneRules::new(
            zone.clone(),
            UtcMillis::new(i64::MIN),
            UtcMillis::new(i64::MAX),
            0,
            vec![],
        )
        .expect("fixed zero offset");
        let rules =
            PinnedZoneRules::new(Digest::hash(b"frr.plan-trip/synthetic-utc/v1"), vec![table])
                .expect("one fixed zone");
        let midnight = LocalTime::new(0, 0, 0, 0).expect("midnight");
        let calendar = OperatingCalendar::new(
            zone,
            rules.revision(),
            midnight,
            LocalResolution::RequireOffset,
        );
        let origin = CivilDate::new(2026, 11, 30).expect("fixed Monday origin");
        let epoch = ScenarioEpoch::new(
            origin.start_of_day().expect("fixed epoch"),
            calendar.digest(),
        );
        Self {
            origin,
            rules,
            calendar,
            epoch,
        }
    }

    fn movement(&self, row: &Service, plan: PlanVersionRef) -> Result<CarryingLeg, String> {
        if row.cutoff_ms > row.depart_ms || row.depart_ms > row.arrive_ms {
            return Err("expected cutoff <= departure <= arrival".into());
        }
        let day = i32::try_from(row.depart_ms.div_euclid(DAY))
            .map_err(|_| "service date out of range")?;
        let run = ServiceRun {
            plan: plan.plan,
            version: plan.version,
            service: ServiceSymbol::new(row.symbol),
            date: ServiceDate::new(day),
            section: row.section,
        };
        let weekly =
            |ms: i64| WeekTime::new(ms.rem_euclid(WEEK) as u32).expect("reduced modulo week");
        let block = BlockId::new_checked(row.block);
        let pattern = [
            PickupStop {
                departure: weekly(row.depart_ms),
                pickups: vec![block],
                cutoffs: vec![(block, weekly(row.cutoff_ms))],
            },
            PickupStop {
                departure: weekly(row.arrive_ms),
                pickups: vec![],
                cutoffs: vec![],
            },
        ];
        let stops = expand_pickups(
            run,
            &pattern,
            self.origin,
            self.epoch,
            &self.rules,
            &self.calendar,
            AmbiguityRule::Refuse,
        )
        .map_err(|e| format!("dated boarding timetable: {e:?}"))?;
        let [board, set_out]: [_; 2] = stops.try_into().expect("expanded two-stop pattern");
        if board.cutoff(block) != Some(Tick::new(row.cutoff_ms))
            || board.departure() != Tick::new(row.depart_ms)
            || set_out.departure() != Tick::new(row.arrive_ms)
        {
            return Err("dated expansion does not reproduce the supplied times".into());
        }
        Ok(CarryingLeg {
            plan,
            board,
            set_out,
            from: YardId::new(row.from),
            to: YardId::new(row.to),
            carrier: RailroadId::new_checked(row.carrier),
            block,
            arrival: Tick::new(row.arrive_ms),
        })
    }
}

fn occurrence(run: ServiceRun) -> Value {
    json!({"symbol": run.service.get(), "service_day": run.date.get(), "section": run.section})
}
fn gap_report(gap: Gap) -> Value {
    match gap {
        Gap::MissingConnection { yard, after } => {
            json!({"reason": "missing_connection", "yard": yard.get(), "after": after.map(occurrence)})
        }
        Gap::MissedBoarding {
            run,
            stop,
            block,
            cutoff,
        } => json!({"reason": "missed_boarding", "run": occurrence(run), "stop": stop,
                "block": block.get(), "cutoff_ms": cutoff.get()}),
        Gap::MissingHandoff { inbound, outbound } => {
            json!({"reason": "missing_handoff", "inbound": occurrence(inbound), "outbound": occurrence(outbound)})
        }
    }
}

fn plan_trip(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    let scenario: Scenario = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let table = &scenario.timetable;
    let digest = Digest::hash(&serde_json::to_vec(table).map_err(|e| e.to_string())?);
    let plan = PlanVersionRef {
        plan: PlanId::new(table.plan),
        version: table.version,
        digest,
    };
    let calendar = Calendar::synthetic_utc();
    let mut names = BTreeMap::new();
    let mut runs = BTreeSet::new();
    let mut movements = Vec::with_capacity(table.services.len());
    for service in &table.services {
        if service.name.trim().is_empty()
            || names
                .insert(service.name.as_str(), movements.len())
                .is_some()
        {
            return Err(format!("empty or repeated service name {:?}", service.name));
        }
        let movement = calendar
            .movement(service, plan)
            .map_err(|e| format!("service {}: {e}", service.name))?;
        if !runs.insert(movement.board.run()) {
            return Err(format!(
                "duplicate dated service occurrence at {}",
                service.name
            ));
        }
        movements.push(movement);
    }
    let resolve = |name: &str| {
        names
            .get(name)
            .copied()
            .ok_or_else(|| format!("unknown service {name:?}"))
    };
    let mut transfers = Vec::new();
    for connection in &table.connections {
        let inbound = resolve(&connection.inbound)?;
        let outbound = resolve(&connection.outbound)?;
        if movements[inbound].to != movements[outbound].from {
            return Err(format!(
                "connection {} to {} crosses yards",
                connection.inbound, connection.outbound
            ));
        }
        let standard = DurationMs::new(connection.standard_ms);
        movements[inbound]
            .arrival
            .checked_add(standard)
            .map_err(|_| "transfer readiness overflows the clock")?;
        let handoff = connection.handoff.as_ref().map(|h| Handoff {
            interchange: InterchangeId::new_checked(h.interchange),
            from: RailroadId::new_checked(h.from_carrier),
            to: RailroadId::new_checked(h.to_carrier),
            eligible_at: Tick::new(h.eligible_ms),
        });
        transfers.push(Transfer {
            inbound,
            outbound,
            standard,
            handoff,
        });
    }
    let row = scenario.release;
    let kind = EntityKindRegistry::built_in()
        .and_then(|r| r.kind(3))
        .map_err(|e| e.to_string())?;
    let release = ReleasedCar {
        car: EntityKey::new_checked(kind, row.car).map_err(|e| e.to_string())?,
        shipment: ShipmentId::new_checked(row.shipment),
        origin: YardId::new(row.origin),
        destination: YardId::new(row.destination),
        ready: Tick::new(row.ready_ms),
        promise: ServicePromiseId(row.promise),
    };
    let cut = EvidenceCutId::from_digest(Digest::hash(bytes));
    let input = CheckInput {
        cut,
        plan,
        release,
        movements: &movements,
        transfers: &transfers,
        carried: &[],
        ready_orders: &[],
        local: None,
    };
    let mut report = json!({"schema": "frr.plan-trip/v1", "reality": "no-claim", "input_digest": cut,
        "timetable_digest": plan.digest, "plan": table.plan, "version": table.version,
        "car": row.car.to_string(), "shipment": row.shipment.to_string(), "promise": row.promise.to_string()});
    match earliest_itinerary(&input, Tick::new(scenario.built_at_ms), 0) {
        Ok(found) => {
            let legs: Vec<_> = found.trip.legs.iter().zip(&found.witnesses).map(|(leg, witness)| {
                let service = &table.services[witness.movement];
                json!({"name": service.name, "run": occurrence(leg.run), "from": leg.yard.get(), "to": service.to,
                    "carrier": service.carrier, "block": leg.block.get(), "board_at_stop": leg.board_at_stop,
                    "cutoff_ms": leg.cutoff.get(), "depart_ms": leg.planned_depart.get(),
                    "arrive_ms": leg.planned_arrive.get(), "handoff": leg.handoff.map(|id| id.get())})
            }).collect();
            report["status"] = json!("planned");
            report["legs"] = json!(legs);
            report["planned_delivery_ms"] = json!(found.trip.planned_delivery.get());
            report["itinerary_digest"] = json!(found.receipt.itinerary);
            Ok((report, ExitCode::SUCCESS))
        }
        Err(SearchFault::NoItinerary {
            first_gap,
            reachable_movements,
        }) => {
            report["status"] = json!("no_itinerary");
            report["first_gap"] = gap_report(first_gap);
            report["reachable_movements"] = json!(reachable_movements);
            Ok((report, ExitCode::from(3)))
        }
        Err(SearchFault::Checker(fault)) => {
            report["status"] = json!("checker_failure");
            report["fault"] = json!(format!("{fault:?}"));
            Ok((report, ExitCode::FAILURE))
        }
        Err(fault @ SearchFault::AmbiguousMovement { .. }) => {
            Err(format!("ambiguous timetable: {fault:?}"))
        }
    }
}

pub fn run(args: &[String]) -> ExitCode {
    if matches!(args, [flag] if flag == "--help" || flag == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let [flag, path] = args else {
        eprintln!("{USAGE}");
        return ExitCode::from(crate::EXIT_USAGE);
    };
    if flag != "--scenario" {
        eprintln!("{USAGE}");
        return ExitCode::from(crate::EXIT_USAGE);
    }
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("plan-trip: read {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let (report, status) = match plan_trip(&bytes) {
        Ok(result) => result,
        Err(e) => {
            eprintln!("plan-trip: {e}");
            return ExitCode::from(crate::EXIT_USAGE);
        }
    };
    let mut stdout = io::stdout().lock();
    if let Err(e) = serde_json::to_writer_pretty(&mut stdout, &report)
        .map_err(io::Error::other)
        .and_then(|()| writeln!(stdout))
    {
        eprintln!("plan-trip: write report: {e}");
        return ExitCode::FAILURE;
    }
    status
}
