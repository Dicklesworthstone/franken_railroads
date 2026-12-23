//! BDX-0064. A bounded experimental operating day for the Shortline desk.
//! The investor sees the preparation bill even if the promised resource
//! later fails. Only the evaluator can inspect the complete execution.
mod booking;
mod calendar;
pub(crate) mod cash;
mod guards;
mod ledger;
mod returning;
mod route;
#[cfg(test)]
mod tests;

use super::{
    BTreeMap, BTreeSet, BoardingDisposition, BoardingReplay, CheckedTrip, DatedGraph, Digest,
    EntityKey, EvidenceCutId, ExitCode, Section, Tick, Timetable, Value, crews, fuel, json,
    maintenance, physical, power, returned,
};
use crate::{
    assign_car_orders::Inventory,
    dispatch_freight::{Capacity, capacity_table, run_scenario_command},
    run_physical::source,
};
use calendar::{Calendar, Duty, World};
use frr_core::{
    key::{EventKey, RailroadId, YardId},
    quantity::{DurationMs, Kg, Mm},
    service::MechanicalDisposition,
};
use frr_gen::performance::{ShortlinePerformance, VehicleClass};
use frr_kernel::{
    entity::{Car, CarLocation, EntityRoster},
    movement::MovementReplay,
};
use frr_plan_solve::{
    booking::{SectionUse, sections},
    car_order::{EmptyCar, StockState},
};
use route::Ride;
use serde::{Deserialize, Serialize};

const SOURCE: &str = include_str!("../../../fixtures/shortline/car-orders.json");
const FIXTURE: &str = include_str!("../../../fixtures/shortline/execute-bundles.json");
const STAGE: &str = "preposition";
const FEEDER: &str = "empty-feeder";
const EARLY: &str = "mill-loaded";
const LATE: &str = "mill-late-loaded";
const RETURN: &str = "follow-on";
const NOTCH: u8 = 8;
const INVESTMENTS: [(&str, u8); 4] = [(FEEDER, 1), (STAGE, 2), (EARLY, 4), (LATE, 8)];

fn digest(v: impl Serialize) -> Result<Digest, String> {
    serde_json::to_vec(&v)
        .map(|b| Digest::hash(&b))
        .map_err(|e| e.to_string())
}
fn add(at: Tick, ms: u64) -> Result<Tick, String> {
    at.checked_add(DurationMs::new(ms))
        .map_err(|e| e.to_string())
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Denial {
    None,
    StageTrack,
    FeederPower,
    EarlyPower,
    EarlyCrew,
    LateCrew,
    LateFuel,
    LateTrack,
    TerminalClosed,
    FinishAtCutoff,
    LateReport,
    ReturnPower,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Arm {
    mask: u8,
    lag_ms: u8,
    wait_ms: u8,
    denial: Denial,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Default)]
#[serde(rename_all = "snake_case")]
enum Boundary {
    BeforeReport,
    AfterReservation,
    AfterFeeder,
    #[default]
    Complete,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RunRequest {
    world: World,
    case: Arm,
    #[serde(default)]
    through: Boundary,
    resume: Option<Value>,
}

struct Day<'a> {
    world: &'a World,
    case: Arm,
    input: Digest,
    model: ShortlinePerformance,
    payload: Kg,
    published: DatedGraph,
    places: BTreeMap<String, u32>,
    calendar: Calendar,
    inventory: BTreeMap<EntityKey, EmptyCar>,
    roster: EntityRoster,
    stock: BTreeMap<EntityKey, YardId>,
    available: BTreeMap<EntityKey, Tick>,
    ready: BTreeMap<EntityKey, EventKey>,
    staged: bool,
    ledger: ledger::Journal<'a>,
    decision: Value,
    orders: Vec<booking::Reservation>,
    usage: BTreeMap<Section, SectionUse>,
    reservations: Vec<Value>,
    loading: Vec<Value>,
    boardings: Vec<Value>,
    trains: Vec<Value>,
    deliveries: Vec<Value>,
    delivered: BTreeSet<u64>,
    refusals: Vec<Value>,
    backlog: BTreeMap<u64, String>,
    follow: Value,
}

impl<'a> Day<'a> {
    fn new(world: &'a World, case: Arm) -> Result<Self, String> {
        world.validate()?;
        if case.mask > 15 || case.lag_ms > 2 || case.wait_ms > 1 {
            return Err("invalid bundle arm".into());
        }
        if case.denial == Denial::StageTrack && case.mask & 2 == 0 {
            return Err("denial has no scheduled preposition".into());
        }
        let baseline: Value = serde_json::from_str(SOURCE).map_err(|e| e.to_string())?;
        let table: Timetable =
            serde_json::from_value(baseline["timetable"].clone()).map_err(|e| e.to_string())?;
        let (_, published) = table.expand()?;
        let capacities: Vec<Capacity> =
            serde_json::from_value(baseline["capacities"].clone()).map_err(|e| e.to_string())?;
        let source = capacity_table(&table, &published, &capacities)?;
        let mut places = BTreeMap::new();
        for issued in source.issued {
            let service = source
                .names
                .get(&issued.section)
                .ok_or("unmapped section")?;
            if places
                .insert((*service).to_owned(), issued.capacity)
                .is_some()
            {
                return Err("expected one dated section per service".into());
            }
        }
        let calendar = Calendar::new(world, &baseline)?;
        let model = ShortlinePerformance::load().map_err(|e| e.to_string())?;
        let tare = model.vehicle_mass_kg(VehicleClass::EmptyCar);
        let gross = model.vehicle_mass_kg(VehicleClass::LoadedCar);
        let payload = Kg::new(
            gross
                .get()
                .checked_sub(tare.get())
                .ok_or("invalid vehicle masses")?,
        );
        let rows: Vec<Inventory> =
            serde_json::from_value(baseline["inventory"].clone()).map_err(|e| e.to_string())?;
        let mut stock = BTreeMap::new();
        let mut available = BTreeMap::new();
        let mut inventory = BTreeMap::new();
        let mut cars = Vec::new();
        for row in rows {
            let facts = row.facts()?;
            let key = facts.car;
            cars.push(Car {
                key,
                tare,
                load: Kg::ZERO,
                length: Mm::new(18000),
            });
            stock.insert(key, facts.yard);
            available.insert(key, world.prepare_ms);
            inventory.insert(key, facts);
        }
        let roster = EntityRoster::new(cars, [], inventory.keys().map(|&key| (key, world.owner())))
            .map_err(|e| e.to_string())?;
        let input = digest((world, case, calendar.topology.digest(), roster.digest()))?;
        Ok(Self {
            world,
            case,
            input,
            model,
            payload,
            published,
            places,
            calendar,
            inventory,
            roster,
            stock,
            available,
            ready: BTreeMap::new(),
            staged: false,
            ledger: ledger::Journal::open(&world.prices_usd_cents),
            decision: Value::Null,
            orders: Vec::new(),
            usage: BTreeMap::new(),
            reservations: Vec::new(),
            loading: Vec::new(),
            boardings: Vec::new(),
            trains: Vec::new(),
            deliveries: Vec::new(),
            delivered: BTreeSet::new(),
            refusals: Vec::new(),
            backlog: BTreeMap::new(),
            follow: json!({"status":"not_yet_released"}),
        })
    }

    fn capacity(&self, service: &str) -> Result<u32, String> {
        let limit = self.world.duty(service)?.car_limit;
        let issued = match service {
            STAGE => u32::from(self.case.mask & 2 != 0),
            RETURN => limit,
            _ => {
                let &(_, bit) = INVESTMENTS
                    .iter()
                    .find(|(s, _)| *s == service)
                    .ok_or("unknown investment")?;
                self.places
                    .get(service)
                    .ok_or("no published capacity")?
                    .checked_add(u32::from(self.case.mask & bit != 0))
                    .ok_or("issued capacity overflow")?
            }
        };
        if issued > limit {
            return Err("issued places exceed the dated consist limit".into());
        }
        Ok(issued)
    }

    fn refuse(&mut self, service: &str, reason: &str, evidence: Value) {
        self.refusals
            .push(json!({"service":service,"reason":reason,"evidence":evidence}));
    }

    fn prepare(&mut self) -> Result<(), String> {
        for (service, bit) in INVESTMENTS.into_iter().chain([(RETURN, 0)]) {
            if bit != 0 && self.case.mask & bit == 0 {
                continue;
            }
            let (_, leg) = self.calendar.service(service)?;
            let duty = self.world.duty(service)?;
            self.ledger.commit(service,self.world.prepare_ms,json!({"unit":duty.locomotive,
                "engineer":duty.engineer,"conductor":duty.conductor,"train":duty.train,
                "capacity":self.capacity(service)?,"depart_ms":leg.board.departure(),"arrive_ms":leg.arrival}))?;
        }
        if self.case.mask & 2 != 0 {
            let ride = Ride {
                car: physical::key(3, 3)?,
                order: None,
            };
            self.staged = self.operate(STAGE, &[ride])?.is_some();
            if self.staged && self.available[&ride.car] >= self.world.opening_ms {
                return Err("preposition missed opening".into());
            }
        }
        let (_, leg) = self.calendar.service(STAGE)?;
        let section = sections(leg).next().ok_or("missing preparation section")?;
        let issued = self.capacity(STAGE)?;
        self.usage.insert(
            section,
            SectionUse {
                capacity: issued,
                booked: issued,
            },
        );
        Ok(())
    }

    fn view(&self, boundary: Boundary) -> Result<Value, String> {
        let cars=self.roster.cars().map(|c|{
            let yard=self.stock.get(&c.key).map(|y|y.get());
            let (owner,train)=match self.roster.location(c.key) {
                Some(CarLocation::External(owner)) if yard.is_some()=>(Some(owner.get()),None),
                Some(CarLocation::Train(t)) if yard.is_none()=>(None,Some(t.serial())),
                _=>return Err("inconsistent stock and roster custody".to_owned()),
            };
            Ok(json!({"car":c.key.serial(),"yard":yard,"train":train,"custodian":owner,"load_kg":c.load.get()}))
        }).collect::<Result<Vec<_>,String>>()?;
        Ok(
            json!({"schema":"frr.execute-bundles/v1","reality":"no-claim","scope":"evaluator_only",
            "world":self.world.id,"source_sha256":self.world.source_sha256,"seed":self.world.seed,
            "input":self.input,"case":self.case,"through":boundary,"opening_ms":self.world.opening_ms,
            "horizon_ms":self.world.horizon_ms,"roster":self.roster.digest(),"cars":cars,
            "topology":self.calendar.topology.digest(),"track_calendar":self.calendar.traffic.digest(),
            "staged":self.staged,"decision":self.decision,"accounts":self.world.accounts,
            "reservations":self.reservations,"boardings":self.boardings,"loading":self.loading,
            "trains":self.trains,"deliveries":self.deliveries,"delivered":self.delivered,
            "backlog":self.backlog,"refusals":self.refusals,"follow_on":self.follow,
            "obligations":self.ledger.view()}),
        )
    }
}

fn execute(request: &RunRequest) -> Result<Value, String> {
    let mut day = Day::new(&request.world, request.case)?;
    let resume = request
        .resume
        .as_ref()
        .map(|s| {
            let stage: Boundary = serde_json::from_value(s["through"].clone())
                .map_err(|_| "bad checkpoint cursor")?;
            if stage >= request.through {
                return Err("checkpoint must advance");
            }
            Ok(stage)
        })
        .transpose()?;
    // Rebuild the prefix into a fresh, private day. Compare it in its
    // entirety before any suffix action. Never import a reported balance,
    // repeat a debit, or grant capacity on the strength of a saved count.
    for boundary in [
        Boundary::BeforeReport,
        Boundary::AfterReservation,
        Boundary::AfterFeeder,
        Boundary::Complete,
    ] {
        match boundary {
            Boundary::BeforeReport => day.prepare()?,
            Boundary::AfterReservation => day.book()?,
            Boundary::AfterFeeder => day.position()?,
            Boundary::Complete => {
                day.load()?;
                day.complete()?;
            }
        }
        if resume == Some(boundary) && request.resume.as_ref() != Some(&day.view(boundary)?) {
            return Err("stale or altered bundle checkpoint".into());
        }
        if request.through == boundary {
            return day.view(boundary);
        }
    }
    Err("invalid bundle cursor".into())
}

fn evaluate(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    let request: RunRequest =
        serde_json::from_slice(bytes).map_err(|e| format!("bundle scenario: {e}"))?;
    Ok((execute(&request)?, ExitCode::SUCCESS))
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    run_scenario_command("execute-bundles", args, evaluate)
}
