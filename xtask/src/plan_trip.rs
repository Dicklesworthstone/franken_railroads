//! Shortline operating-plan scenario adapter for the dated itinerary producer (BD-0097.3).
mod weekly;
pub(crate) use weekly::DatedGraph;

use frr_core::{
    Digest,
    ids::EvidenceCutId,
    key::{BlockId, EntityKey, EntityKindRegistry, RailroadId, ShipmentId, YardId},
    service::{PlanId, ServiceDate, ServiceRun, ServiceSymbol, WeekTime},
    time::{
        CivilDate, LocalResolution, LocalTime, OperatingCalendar, PinnedZoneRules, ScenarioEpoch,
        Tick, UtcMillis, ZoneRules, ZoneRulesId,
    },
};
use frr_plan::{
    check::{
        connections::{AmbiguityRule, PickupStop, expand_pickups},
        itinerary::{CarryingLeg, CheckInput, ReleasedCar},
    },
    schema::{PlanVersionRef, ServicePromiseId},
};
use frr_plan_solve::itinerary::{CheckedTrip, Gap, SearchFault, earliest_itinerary};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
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
pub(crate) struct Timetable {
    plan: u32,
    version: u32,
    services: Vec<Service>,
    connections: Vec<Connection>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    weekly: Option<weekly::Weekly>,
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
pub(crate) struct Release {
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
        let block = BlockId::new_checked(row.block);
        let pattern = row.pattern();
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

impl Service {
    fn pattern(&self) -> [PickupStop; 2] {
        let weekly =
            |ms: i64| WeekTime::new(ms.rem_euclid(WEEK) as u32).expect("reduced modulo week");
        let block = BlockId::new_checked(self.block);
        [
            PickupStop {
                departure: weekly(self.depart_ms),
                pickups: vec![block],
                cutoffs: vec![(block, weekly(self.cutoff_ms))],
            },
            PickupStop {
                departure: weekly(self.arrive_ms),
                pickups: vec![],
                cutoffs: vec![],
            },
        ]
    }
}

pub(crate) fn occurrence(run: ServiceRun) -> Value {
    json!({"symbol": run.service.get(), "service_day": run.date.get(), "section": run.section})
}
pub(crate) fn gap_report(gap: Gap) -> Value {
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

impl Timetable {
    pub(crate) fn expand(&self) -> Result<(PlanVersionRef, DatedGraph), String> {
        let digest = Digest::hash(&serde_json::to_vec(self).map_err(|e| e.to_string())?);
        let plan = PlanVersionRef {
            plan: PlanId::new(self.plan),
            version: self.version,
            digest,
        };
        let dated = weekly::graph(self, &Calendar::synthetic_utc(), plan)?;
        Ok((plan, dated))
    }

    pub(crate) fn service_names(&self) -> impl Iterator<Item = &str> {
        self.services.iter().map(|service| service.name.as_str())
    }

    pub(crate) fn checked_legs(&self, dated: &DatedGraph, trip: &CheckedTrip) -> Vec<Value> {
        trip.trip
            .legs
            .iter()
            .zip(&trip.witnesses)
            .map(|(leg, witness)| {
                let service = &self.services[dated.source[witness.movement]];
                json!({
                    "name": service.name,
                    "run": occurrence(leg.run),
                    "from": leg.yard.get(),
                    "to": service.to,
                    "carrier": service.carrier,
                    "block": leg.block.get(),
                    "board_at_stop": leg.board_at_stop,
                    "cutoff_ms": leg.cutoff.get(),
                    "depart_ms": leg.planned_depart.get(),
                    "arrive_ms": leg.planned_arrive.get(),
                    "handoff": leg.handoff.map(|id| id.get()),
                })
            })
            .collect()
    }
}

impl Release {
    pub(crate) fn car_facts(&self) -> Result<ReleasedCar, String> {
        let kind = EntityKindRegistry::built_in()
            .and_then(|r| r.kind(3))
            .map_err(|e| e.to_string())?;
        Ok(ReleasedCar {
            car: EntityKey::new_checked(kind, self.car).map_err(|e| e.to_string())?,
            shipment: ShipmentId::new_checked(self.shipment),
            origin: YardId::new(self.origin),
            destination: YardId::new(self.destination),
            ready: Tick::new(self.ready_ms),
            promise: ServicePromiseId(self.promise),
        })
    }
}

fn plan_trip(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    let scenario: Scenario = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let table = &scenario.timetable;
    let (plan, dated) = table.expand()?;
    let row = scenario.release;
    let release = row.car_facts()?;
    let cut = EvidenceCutId::from_digest(Digest::hash(bytes));
    let input = CheckInput {
        cut,
        plan,
        release,
        movements: &dated.movements,
        transfers: &dated.transfers,
        carried: &[],
        ready_orders: &[],
        local: None,
    };
    let mut report = json!({"schema": "frr.plan-trip/v1", "reality": "no-claim", "input_digest": cut,
        "timetable_digest": plan.digest, "plan": table.plan, "version": table.version,
        "car": row.car.to_string(), "shipment": row.shipment.to_string(), "promise": row.promise.to_string()});
    match earliest_itinerary(&input, Tick::new(scenario.built_at_ms), 0) {
        Ok(found) => {
            let legs = table.checked_legs(&dated, &found);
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
