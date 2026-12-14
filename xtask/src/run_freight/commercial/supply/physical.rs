//! Execute the optimizer's named direct empty moves before the loaded phase.
//!
//! All empty routes share track/turnout reservations and one conserved kernel
//! roster. Loading consumes committed terminal setouts, never a planned arrival.
//! This bounded phase uses scenario-declared locomotive complements; named
//! crew/power circulation and multi-leg empty transfers remain separate work.

use super::*;
use crate::run_freight::physical::{self as loaded, NamedTerminal, Terminal};
use crate::run_physical::source;
use frr_core::{
    key::{UnitId, YardId},
    quantity::{Kg, Mm},
};
use frr_gen::{
    generate_topology,
    movement::freight::{FreightTrain, schedule_freight_route},
    performance::{Makeup, RailCondition},
};
use frr_kernel::{
    entity::{Car, CarLocation, Consist, EntityRoster, SwitchWork},
    movement::{
        DepartureConsist, MovementReplay, MovementScript, ReplayOptions, RunStep, ScheduledSwitch,
        TrackResource, TrainRun,
    },
};
use frr_plan_solve::empty::{
    EmptyInput,
    orders::{BoundOrders, OrderAllocation},
    roster::EmptyCarEnding,
};

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct Program {
    /// Additional pool yards, on the loaded phase's exact generated network.
    #[serde(default)]
    yards: Vec<Yard>,
    moves: Vec<Move>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Yard {
    yard: u32,
    terminal: Terminal,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Move {
    movement: u64,
    train: u64,
    ready_ms: Tick,
    locomotives: u32,
    powered: u32,
    locomotive_length_mm: u64,
    speed_limit_mm_s: u32,
    notch: u8,
    rail: Rail,
    ruling_grade_ppm: i32,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Rail {
    Dry,
    Wet,
    LowAdhesion,
}
impl From<Rail> for RailCondition {
    fn from(value: Rail) -> Self {
        match value {
            Rail::Dry => Self::Dry,
            Rail::Wet => Self::Wet,
            Rail::LowAdhesion => Self::LowAdhesion,
        }
    }
}

pub(super) struct Executed {
    pub reports: Vec<MoveReport>,
    pub events: Vec<(Tick, Value)>,
    pub cleared: Option<Tick>,
    pub source: Option<Digest>,
}

impl Program {
    pub(super) fn execute(
        &self,
        bound: &BoundOrders,
        allocation: &OrderAllocation,
        graph: &EmptyInput,
        physical: &loaded::Scenario,
        epoch: ScenarioEpoch,
    ) -> Result<Executed, String> {
        // This independently checks the order/allocation join before consuming
        // any movement manifest. The named plan has already passed flow checks.
        bound
            .resolve(allocation)
            .map_err(|e| format!("physical empty allocation: {e:?}"))?;
        let (card, seed, mut yards) = physical.geography();
        let (car_rows, before, mut trains) = physical.empty_supply_input()?;
        let topology = generate_topology(card, seed).map_err(|e| e.to_string())?;
        for row in &self.yards {
            if yards.insert(row.yard, row.terminal).is_some() {
                return Err("physical empty yard repeats a loaded yard mapping".into());
            }
        }
        let mut anchors = BTreeMap::new();
        let mut seen_anchors = BTreeSet::new();
        for (yard, terminal) in yards {
            let anchor = match terminal {
                Terminal::Named(NamedTerminal::Yard) => topology.yard,
                Terminal::Named(NamedTerminal::Interchange) => topology.interchange,
                Terminal::Customer { customer } => *customer
                    .checked_sub(1)
                    .and_then(|index| topology.customers.get(index))
                    .ok_or("physical empty yard has an unknown customer terminal")?,
            };
            if !seen_anchors.insert(anchor) {
                return Err("physical empty yards must map to distinct anchors".into());
            }
            anchors.insert(YardId::new(yard), anchor);
        }
        for yard in &graph.yards {
            if !anchors.contains_key(&yard.yard) {
                return Err(format!(
                    "physical empty yard {} has no anchor",
                    yard.yard.get()
                ));
            }
        }
        let slots: BTreeMap<_, _> = graph.moves.iter().map(|m| (m.id, m)).collect();
        let mut cards = BTreeMap::new();
        for movement in &self.moves {
            let train = loaded::key(2, movement.train)?;
            if !slots.contains_key(&movement.movement)
                || cards.insert(movement.movement, movement).is_some()
            {
                return Err("duplicate or unknown physical empty movement".into());
            }
            if !trains.insert(train) {
                return Err(
                    "physical empty train identity is repeated or used by loaded freight".into(),
                );
            }
            if movement.locomotives == 0 || movement.locomotive_length_mm == 0 {
                return Err(
                    "physical empty movement requires a positive locomotive complement".into(),
                );
            }
        }
        let named = allocation.named();
        let mut assigned = BTreeSet::new();
        let mut loading_moves = BTreeSet::new();
        for journey in &named.journeys {
            if journey.legs.len() > 1 {
                return Err("physical empty supply currently requires direct car journeys".into());
            }
            if let Some(leg) = journey.legs.first() {
                if journey.origin != leg.from {
                    return Err("physical empty departure differs from the car's origin".into());
                }
                assigned.insert(journey.car);
                if matches!(journey.ending, EmptyCarEnding::Delivered { .. }) {
                    loading_moves.insert(leg.movement);
                }
            }
        }
        let mut consists = Vec::new();
        let mut queue = Vec::new();
        for (&id, manifest) in &named.movements {
            if manifest.is_empty() {
                continue;
            }
            let movement = *cards
                .get(&id)
                .ok_or("used empty movement has no physical card")?;
            let slot = slots[&id];
            let planned = bound.tick_at(slot.depart).map_err(|e| format!("{e:?}"))?;
            if movement.ready_ms < planned {
                return Err("physical empty readiness precedes its planned departure".into());
            }
            let train = loaded::key(2, movement.train)?;
            consists.push(Consist {
                train,
                cars: manifest.clone(),
            });
            queue.push((movement.ready_ms, id, movement, slot, train));
        }
        queue.sort_by_key(|(at, id, _, _, _)| (*at, *id));
        consists.sort_by_key(|consist| consist.train);
        let required: BTreeSet<_> = named.journeys.iter().map(|j| j.car).collect();
        let model = ShortlinePerformance::load().map_err(|e| e.to_string())?;
        let tare = model.vehicle_mass_kg(VehicleClass::EmptyCar);
        let mut fleet = BTreeMap::new();
        for row in car_rows {
            let serial = row["id"]
                .as_u64()
                .ok_or("invalid physical empty car identity")?;
            let car = loaded::key(3, serial)?;
            if !required.contains(&car) {
                continue;
            }
            if row["loaded"].as_bool() != Some(false)
                || (!row["external_custodian"].is_null()
                    && row["external_custodian"].as_u64() != Some(1))
            {
                return Err("physical empty pool car must be empty in carrier 1 custody".into());
            }
            let length = row["length_mm"]
                .as_u64()
                .ok_or("invalid physical empty car length")?;
            if fleet
                .insert(
                    car,
                    Car {
                        key: car,
                        tare,
                        load: Kg::ZERO,
                        length: Mm::new(length),
                    },
                )
                .is_some()
            {
                return Err("duplicate physical empty car".into());
            }
        }
        if fleet.keys().copied().collect::<BTreeSet<_>>() != required {
            return Err("physical empty supply is missing a named pool car".into());
        }
        let owner = RailroadId::new_checked(1);
        let external = required
            .difference(&assigned)
            .map(|&car| (car, owner))
            .collect::<Vec<_>>();
        let roster = EntityRoster::new(fleet.into_values(), consists, external)
            .map_err(|e| e.to_string())?;
        if queue.is_empty() {
            return Ok(Executed {
                reports: Vec::new(),
                events: Vec::new(),
                cleared: None,
                source: None,
            });
        }
        let edges: BTreeMap<_, _> = topology
            .graph
            .edges()
            .iter()
            .map(|&(link, from, to)| (link, (from, to)))
            .collect();
        let mut units = BTreeMap::new();
        let mut resources = Vec::new();
        for (index, &span) in topology.graph.spans().iter().enumerate() {
            let unit = UnitId::new_checked(
                u32::try_from(index + 1).map_err(|_| "too many empty route resources")?,
            );
            let (from, to) = *edges
                .get(&span.link().link)
                .ok_or("empty route span has no edge")?;
            units.insert(span.link().link, unit);
            resources.push(TrackResource {
                unit,
                span,
                from,
                to,
            });
        }
        let possessions = physical.possession_plan(&resources)?;
        let mut calendar = crate::run_freight::maintenance::calendar(&resources, &possessions)?;
        let mut runs = Vec::new();
        let mut departures = Vec::new();
        let mut switches = Vec::new();
        let mut results = Vec::new();
        let mut binding = b"frr.run-freight/physical-empty-supply/v1\0".to_vec();
        binding.extend_from_slice(bound.binding_digest().as_bytes());
        binding.extend_from_slice(named.receipt.model.as_bytes());
        binding.extend_from_slice(named.receipt.witness.as_bytes());
        binding.extend_from_slice(roster.digest().as_bytes());
        for (ready, id, movement, slot, train) in queue {
            let consist = roster.consist(train).ok_or("missing named empty consist")?;
            let car_mass = roster.train_mass(train).map_err(|e| e.to_string())?;
            let car_length = roster.train_length(train).map_err(|e| e.to_string())?;
            let locomotive_length = movement
                .locomotive_length_mm
                .checked_mul(u64::from(movement.locomotives))
                .ok_or("empty locomotive length overflow")?;
            let locomotive_mass = model
                .vehicle_mass_kg(VehicleClass::Locomotive)
                .get()
                .checked_mul(u64::from(movement.locomotives))
                .ok_or("empty locomotive mass overflow")?;
            let from = anchors[&slot.from];
            let to = anchors[&slot.to];
            let route = schedule_freight_route(
                &topology,
                &model,
                from,
                to,
                FreightTrain {
                    makeup: Makeup {
                        loaded_cars: 0,
                        empty_cars: u32::try_from(consist.cars.len())
                            .map_err(|_| "too many empty cars")?,
                        locomotives: movement.locomotives,
                        powered_locomotives: movement.powered,
                    },
                    length: car_length
                        .checked_add(Mm::new(locomotive_length))
                        .map_err(|e| e.to_string())?,
                    ready,
                    speed_limit_mm_s: movement.speed_limit_mm_s,
                    notch: movement.notch,
                    rail: movement.rail.into(),
                    ruling_grade_ppm: movement.ruling_grade_ppm,
                },
            )
            .map_err(|e| format!("physical empty route: {e}"))?;
            if car_mass
                .checked_add(Kg::new(locomotive_mass))
                .map_err(|e| e.to_string())?
                != route.setup.gross_mass
            {
                return Err("empty force-model mass differs from the conserved manifest".into());
            }
            let admitted = calendar
                .admit(&route.passages, ready)
                .map_err(|e| e.to_string())?;
            let arrival = admitted
                .passages
                .last()
                .ok_or("empty physical route")?
                .clear;
            let setout = arrival
                .checked_add(DurationMs::new(1))
                .map_err(|e| e.to_string())?;
            if setout >= before {
                return Err(
                    "physical empty supply must clear and set out before the loaded phase begins"
                        .into(),
                );
            }
            binding.extend_from_slice(&id.to_be_bytes());
            binding.extend_from_slice(route.input.as_bytes());
            binding.extend_from_slice(admitted.input.as_bytes());
            runs.push(TrainRun {
                train,
                railroad: owner,
                steps: admitted
                    .passages
                    .iter()
                    .map(|p| {
                        Ok(RunStep {
                            unit: *units
                                .get(&p.span.link().link)
                                .ok_or("empty passage has no track resource")?,
                            from: p.from,
                            to: p.to,
                            enter: p.enter,
                            exit: p.exit,
                            clear: p.clear,
                        })
                    })
                    .collect::<Result<Vec<_>, String>>()?,
            });
            departures.push(DepartureConsist {
                train,
                cars: consist.cars.clone(),
                car_mass,
                car_length,
                locomotive_mass: Kg::new(locomotive_mass),
                locomotive_length: Mm::new(locomotive_length),
                speed_mm_per_s: route.setup.train.speed_mm_per_s,
            });
            switches.push(ScheduledSwitch {
                at: setout,
                work: SwitchWork {
                    train,
                    after: None,
                    set_out: consist.cars.clone(),
                    pick_up: Vec::new(),
                    custodian: owner,
                },
            });
            results.push((id, train, slot.from, slot.to, ready, admitted.delay_ms));
        }
        let declarations = runs
            .iter()
            .map(|run| (run.train, source::Operation::Owner))
            .collect::<Vec<_>>();
        let operating =
            source::declared_plan(&topology, epoch, &resources, &mut runs, &declarations)?;
        let mut replay = MovementReplay::with_options(
            MovementScript {
                input: Digest::hash(&binding),
                epoch,
                resources,
                roster,
                runs,
            },
            ReplayOptions {
                possessions,
                switches,
                handoffs: Vec::new(),
                departures: Some(departures),
                operating_plan: Some(operating),
            },
        )
        .map_err(|e| format!("physical empty replay admission: {e}"))?;
        replay
            .run(u64::MAX)
            .map_err(|e| format!("physical empty replay: {e}"))?;
        let departure_facts: BTreeMap<_, _> =
            replay.departures().map(|d| ((d.train, d.car), d)).collect();
        let arrival_facts: BTreeMap<_, _> =
            replay.arrivals().map(|a| ((a.train, a.car), a)).collect();
        let mut reports = Vec::new();
        let mut events = Vec::new();
        for (id, train, from, to, requested, delay) in results {
            let manifest = &named.movements[&id];
            let cut = replay
                .committed_switches()
                .find(|cut| cut.work.train == train)
                .ok_or("physical empty movement has no committed terminal setout")?;
            if cut.at != anchors[&to]
                || cut.work.set_out != *manifest
                || !cut.work.pick_up.is_empty()
                || cut.work.custodian != owner
            {
                return Err(
                    "physical empty setout differs from its allocated manifest or destination"
                        .into(),
                );
            }
            let mut departure = None;
            let mut arrival = None;
            for &car in manifest {
                let d = departure_facts
                    .get(&(train, car))
                    .ok_or("named empty car did not physically depart")?;
                let a = arrival_facts
                    .get(&(train, car))
                    .ok_or("named empty car did not physically arrive")?;
                if d.at != anchors[&from]
                    || a.at != anchors[&to]
                    || d.committed_by >= a.committed_by
                    || a.committed_by >= cut.committed_by
                    || replay.roster().location(car) != Some(CarLocation::External(owner))
                    || replay
                        .roster()
                        .car(car)
                        .is_none_or(|row| row.load != Kg::ZERO)
                    || departure.is_some_and(|prior| prior != d.committed_by)
                    || arrival.is_some_and(|prior| prior != a.committed_by)
                {
                    return Err(
                        "physical empty car has inconsistent custody, payload or boundaries".into(),
                    );
                }
                departure = Some(d.committed_by);
                arrival = Some(a.committed_by);
            }
            let departure = departure.ok_or("empty physical manifest")?;
            let arrival = arrival.ok_or("empty physical manifest")?;
            let cars = manifest
                .iter()
                .map(|car| car.serial().to_string())
                .collect::<Vec<_>>();
            events.push((
                departure.t,
                json!({
                    "kind":"empty_departure_report", "basis":"physical_replay",
                    "movement":id, "train":train.serial().to_string(), "cars":cars,
                    "from":from.get(), "to":to.get(), "source":replay.script_digest(),
                    "committed_by":departure, "requested_ms":requested, "traffic_hold_ms":delay,
                }),
            ));
            events.push((
                cut.committed_by.t,
                json!({
                    "kind":"empty_arrival_report", "basis":"physical_replay",
                    "movement":id, "train":train.serial().to_string(), "cars":cars,
                    "from":from.get(), "to":to.get(), "source":replay.script_digest(),
                    "arrival_by":arrival, "setout_by":cut.committed_by,
                }),
            ));
            if loading_moves.contains(&id) {
                reports.push(MoveReport {
                    movement: id,
                    departed: departure.t,
                    arrived: cut.committed_by.t,
                });
            }
        }
        reports.sort_by_key(|report| report.movement);
        events.sort_by_key(|(at, _)| *at);
        let cleared = events.last().map(|(at, _)| *at);
        Ok(Executed {
            reports,
            events,
            cleared,
            source: Some(replay.script_digest()),
        })
    }
}
