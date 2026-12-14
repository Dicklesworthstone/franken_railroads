//! Execute the optimizer's named empty journeys before the loaded phase.
//!
//! All empty routes share track/turnout reservations and one conserved kernel
//! roster. Loading consumes committed terminal setouts, never a planned arrival.
//! Named power is shared with the later loaded phase, including actual
//! location and turnaround. Changing trains requires
//! committed arrival, setout and finite terminal work before a real pickup.

use super::*;
use crate::run_freight::{
    crews, fuel, onward,
    physical::{self as loaded, NamedTerminal, Terminal},
    power,
    resources::EmptyPhase,
};
use crate::run_physical::source;
use frr_core::{
    key::{EventKey, UnitId, YardId},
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
        CrewDutyProgram, DepartureConsist, MovementReplay, MovementScript, ReplayGuards,
        ReplayOptions, RunStep, ScheduledSwitch, TrackResource, TrainRun,
        connection::YardAnchorBinding,
    },
    terminal::{TerminalCalendar, TerminalCompletion, TerminalJob, TerminalReplay, TerminalSpec},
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
    /// Shared finite handling pools for cars that change empty trains.
    #[serde(default)]
    transfer_yards: Vec<TransferYard>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct TransferYard {
    yard: u32,
    servers: u16,
    handling_ms: u64,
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
    pub resources: Option<EmptyPhase>,
}

impl Program {
    pub(super) fn execute(
        &self,
        bound: &BoundOrders,
        allocation: &OrderAllocation,
        graph: &EmptyInput,
        physical: &loaded::Scenario,
        epoch: ScenarioEpoch,
        fuel_period_ends: &[Tick],
    ) -> Result<Executed, String> {
        // This independently checks the order/allocation join before consuming
        // any movement manifest. The named plan has already passed flow checks.
        bound
            .resolve(allocation)
            .map_err(|e| format!("physical empty allocation: {e:?}"))?;
        let (card, seed, mut yards) = physical.geography();
        let (car_rows, before, mut trains) = physical.empty_supply_input()?;
        let loaded_trains = trains.clone();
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
        let mut pools = BTreeMap::new();
        let mut terminals = Vec::new();
        for pool in &self.transfer_yards {
            let yard = YardId::new(pool.yard);
            if pool.servers == 0 || pool.handling_ms == 0 {
                return Err(
                    "physical empty transfer pool needs positive servers and handling time".into(),
                );
            }
            if !graph.yards.iter().any(|row| row.yard == yard) {
                return Err("physical empty transfer pool has an unknown yard".into());
            }
            if pools.insert(yard, pool).is_some() {
                return Err("duplicate physical empty transfer pool".into());
            }
            terminals.push(TerminalSpec {
                yard,
                anchor: anchors[&yard],
                servers: pool.servers,
            });
        }
        terminals.sort_by_key(|pool| pool.yard);
        let named = allocation.named();
        let mut assigned = BTreeSet::new();
        let mut loading_moves = BTreeSet::new();
        let mut initial = BTreeMap::<u64, Vec<EntityKey>>::new();
        // A receiving movement waits for every predecessor car, including
        // cars arriving on different feeders and stock initially at this yard.
        let mut incoming = BTreeMap::<u64, BTreeMap<EntityKey, u64>>::new();
        let mut transfers = BTreeMap::new();
        for journey in &named.journeys {
            if let Some(leg) = journey.legs.first() {
                if journey.origin != leg.from {
                    return Err("physical empty departure differs from the car's origin".into());
                }
                assigned.insert(journey.car);
                initial.entry(leg.movement).or_default().push(journey.car);
            }
            for pair in journey.legs.windows(2) {
                let [previous, next] = pair else {
                    unreachable!("two-leg window")
                };
                if previous.to != next.from || previous.movement == next.movement {
                    return Err("physical empty journey has a disconnected transfer".into());
                }
                if !pools.contains_key(&next.from) {
                    return Err("physical empty transfer requires a declared transfer pool".into());
                }
                incoming
                    .entry(next.movement)
                    .or_default()
                    .insert(journey.car, previous.movement);
                if transfers
                    .insert((previous.movement, journey.car), next.movement)
                    .is_some()
                {
                    return Err("physical empty car repeats a movement in its journey".into());
                }
            }
            if matches!(journey.ending, EmptyCarEnding::Delivered { .. }) {
                loading_moves.extend(journey.legs.iter().map(|leg| leg.movement));
            }
        }
        let mut consists = Vec::new();
        let mut queue = BTreeMap::new();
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
            let cars = initial.entry(id).or_default();
            cars.sort_unstable();
            if !cars.is_empty() {
                consists.push(Consist {
                    train,
                    cars: cars.clone(),
                });
            }
            queue.insert(id, (movement, slot, train));
        }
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
        let mut roster = EntityRoster::new(fleet.into_values(), consists, external)
            .map_err(|e| e.to_string())?;
        for (&id, movement) in &cards {
            if initial.get(&id).is_none_or(Vec::is_empty) {
                roster
                    .begin_formation(loaded::key(2, movement.train)?, owner)
                    .map_err(|e| e.to_string())?;
            }
        }
        let (power_card, crew_card) = physical.resource_cards();
        if crew_card.is_some() && !crews::execute_duties(crew_card)? {
            return Err("physical empty crew continuity requires execute_duties:true".into());
        }
        if queue.is_empty() && power_card.is_none() && crew_card.is_none() {
            return Ok(Executed {
                reports: Vec::new(),
                events: Vec::new(),
                cleared: None,
                source: None,
                resources: None,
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
        let mut requested = BTreeMap::new();
        let mut departure_holds = BTreeMap::new();
        let mut binding = b"frr.run-freight/physical-empty-supply/v2\0".to_vec();
        binding.extend_from_slice(bound.binding_digest().as_bytes());
        binding.extend_from_slice(named.receipt.model.as_bytes());
        binding.extend_from_slice(named.receipt.witness.as_bytes());
        binding.extend_from_slice(roster.digest().as_bytes());
        for (&yard, pool) in &pools {
            binding.extend(yard.to_bytes());
            binding.extend(pool.servers.to_be_bytes());
            binding.extend(pool.handling_ms.to_be_bytes());
        }
        let compile = |runs: &[TrainRun],
                       departures: &[DepartureConsist],
                       switches: &[ScheduledSwitch],
                       binding: &[u8]| {
            let mut runs = runs.to_vec();
            let declarations = runs
                .iter()
                .map(|run| (run.train, source::Operation::Owner))
                .collect::<Vec<_>>();
            let operating =
                source::declared_plan(&topology, epoch, &resources, &mut runs, &declarations)?;
            Ok::<_, String>((
                MovementScript {
                    input: Digest::hash(binding),
                    epoch,
                    resources: resources.clone(),
                    roster: roster.clone(),
                    runs,
                },
                ReplayOptions {
                    possessions: possessions.clone(),
                    switches: switches.to_vec(),
                    handoffs: Vec::new(),
                    departures: Some(departures.to_vec()),
                    operating_plan: Some(operating),
                },
            ))
        };
        let replay = |runs: &[TrainRun],
                      departures: &[DepartureConsist],
                      switches: &[ScheduledSwitch],
                      binding: &[u8]| {
            let (script, options) = compile(runs, departures, switches, binding)?;
            let mut replay = MovementReplay::with_options(script, options)
                .map_err(|e| format!("physical empty replay admission: {e}"))?;
            replay
                .run(u64::MAX)
                .map_err(|e| format!("physical empty replay: {e}"))?;
            Ok::<_, String>(replay)
        };
        let yards = anchors
            .iter()
            .map(|(&yard, &anchor)| YardAnchorBinding { yard, anchor })
            .collect::<Vec<_>>();
        let declared_complements = cards
            .values()
            .map(|movement| {
                Ok((
                    loaded::key(2, movement.train)?,
                    (movement.locomotives, movement.powered),
                ))
            })
            .collect::<Result<BTreeMap<_, _>, String>>()?;
        let selected_complements = queue
            .values()
            .map(|(movement, _, train)| (*train, (movement.locomotives, movement.powered)))
            .collect::<BTreeMap<_, _>>();
        let selected_trains = selected_complements.keys().copied().collect();
        let declared_trains = declared_complements.keys().copied().collect();
        let crew_scenario = crew_card
            .map(|card| {
                serde_json::to_vec(card)
                    .map(|bytes| Digest::hash(&bytes))
                    .map_err(|e| format!("empty crew source identity: {e}"))
            })
            .transpose()?;
        let crew_cards = crew_card
            .map(|card| crews::phase::partition(card, &declared_trains, &loaded_trains))
            .transpose()?;
        let power_cards = power_card
            .map(|card| {
                power::split_empty_card(
                    card,
                    &declared_complements,
                    &selected_trains,
                    &loaded_trains,
                    &yards,
                )
            })
            .transpose()?;
        let (empty_script, _) = compile(&[], &[], &[], &binding)?;
        let mut power_dispatch = power_cards
            .as_ref()
            .map(|cards| {
                power::Dispatch::new(
                    &cards.empty,
                    &empty_script,
                    &[],
                    &BTreeMap::new(),
                    &selected_complements,
                    &yards,
                )
            })
            .transpose()?
            .flatten();
        let mut crew_dispatch = crew_cards
            .as_ref()
            .map(|(card, _)| {
                crews::Dispatch::new(
                    card,
                    &empty_script,
                    &yards,
                    &BTreeMap::new(),
                    &declared_trains,
                    crew_scenario.ok_or("missing empty crew source identity")?,
                )
            })
            .transpose()?
            .flatten();
        let after = |at: Tick| {
            at.checked_add(DurationMs::new(1))
                .map_err(|e| e.to_string())
        };
        let mut full: Option<MovementReplay> = None;
        let mut work_calendar: Option<TerminalCalendar> = None;
        let mut completed = BTreeMap::<(u64, EntityKey), TerminalCompletion>::new();
        let mut setouts = BTreeMap::<u64, EventKey>::new();
        let mut scheduled = BTreeSet::new();
        let mut pending = BTreeSet::<(EventKey, u64)>::new();
        // Merge train readiness and actual arrivals in clock order. A distant
        // root train with a late arrival cannot reserve a handling server ahead
        // of a nearer car arriving after an earlier transfer.
        while scheduled.len() != queue.len() || !pending.is_empty() {
            let mut next = None;
            for (&id, &(movement, _, _)) in &queue {
                if scheduled.contains(&id) {
                    continue;
                }
                let mut pickup = None;
                let mut available = true;
                if let Some(predecessors) = incoming.get(&id) {
                    for (&car, &previous) in predecessors {
                        let Some(work) = completed.get(&(previous, car)) else {
                            available = false;
                            break;
                        };
                        let at = after(work.completed.t.max(setouts[&previous].t))?;
                        pickup = Some(pickup.map_or(at, |p: Tick| p.max(at)));
                    }
                }
                if !available {
                    continue;
                }
                let ready = match pickup {
                    Some(at) => movement.ready_ms.max(after(at)?),
                    None => movement.ready_ms,
                };
                let candidate = (ready, id, pickup);
                if next.as_ref().is_none_or(|old| candidate < *old) {
                    next = Some(candidate);
                }
            }
            if let Some(&(arrival, id)) = pending.first()
                && next.is_none_or(|(ready, _, _)| arrival.t <= ready)
            {
                pending.pop_first();
                let source = full
                    .as_ref()
                    .ok_or("missing physical empty arrival source")?;
                let (_, slot, train) = queue[&id];
                let jobs = named.movements[&id]
                    .iter()
                    .filter(|&&car| transfers.contains_key(&(id, car)))
                    .map(|&car| TerminalJob {
                        car,
                        train,
                        yard: slot.to,
                        duration: DurationMs::new(pools[&slot.to].handling_ms),
                    })
                    .collect::<Vec<_>>();
                if jobs.is_empty() {
                    continue;
                }
                let previous = work_calendar.take();
                let updated = match previous {
                    None => TerminalCalendar::new(source, terminals.clone(), jobs),
                    Some(calendar) => calendar.extend(source, jobs),
                }
                .map_err(|e| format!("physical empty transfer queue: {e}"))?;
                let mut work = TerminalReplay::with_calendar(source, updated.clone())
                    .map_err(|e| format!("physical empty transfer work: {e}"))?;
                work.run(u64::MAX)
                    .map_err(|e| format!("physical empty transfer work: {e}"))?;
                for expected in completed.values() {
                    if work.completion(expected.arrival.car, expected.arrival.train)
                        != Some(expected)
                    {
                        return Err("empty transfer changed committed handling work".into());
                    }
                }
                for &car in &named.movements[&id] {
                    if transfers.contains_key(&(id, car)) {
                        let done = *work
                            .completion(car, train)
                            .ok_or("empty transfer work did not complete")?;
                        completed.insert((id, car), done);
                    }
                }
                work_calendar = Some(updated);
                continue;
            }
            let (ready, id, pickup) =
                next.ok_or("physical empty transfers contain a dependency cycle")?;
            let (movement, slot, train) = queue[&id];
            let manifest = &named.movements[&id];
            let picked = incoming
                .get(&id)
                .map(|cars| cars.keys().copied().collect::<Vec<_>>())
                .unwrap_or_default();
            // The pickup is one real head cut. Identity-sorted allocation
            // membership stays distinct from the physical consist's order.
            let cars = picked
                .iter()
                .chain(&initial[&id])
                .copied()
                .collect::<Vec<_>>();
            let mut membership = cars.clone();
            membership.sort_unstable();
            if &membership != manifest {
                return Err("physical empty transfer lost allocated car membership".into());
            }
            let car_mass = cars.iter().try_fold(Kg::ZERO, |sum, &car| {
                sum.checked_add(
                    roster
                        .car(car)
                        .ok_or("missing empty car")?
                        .gross_mass()
                        .map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())
            })?;
            let car_length = cars.iter().try_fold(Mm::ZERO, |sum, &car| {
                sum.checked_add(roster.car(car).ok_or("missing empty car")?.length)
                    .map_err(|e| e.to_string())
            })?;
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
                        empty_cars: u32::try_from(cars.len()).map_err(|_| "too many empty cars")?,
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
            let (admitted, holds) = onward::admit_departure(
                &mut calendar,
                power_dispatch.as_mut(),
                crew_dispatch.as_mut(),
                train,
                owner,
                &route.passages,
                ready,
            )?;
            let mut traffic_hold = 0_u64;
            let mut power_hold = 0_u64;
            let mut crew_hold = 0_u64;
            for hold in &holds {
                let duration =
                    u64::try_from(i128::from(hold.to.get()) - i128::from(hold.from.get()))
                        .map_err(|_| "empty resource wait overflow")?;
                let total = match hold.cause {
                    onward::HoldCause::Traffic => &mut traffic_hold,
                    onward::HoldCause::Power => &mut power_hold,
                    onward::HoldCause::Crew => &mut crew_hold,
                };
                *total = total
                    .checked_add(duration)
                    .ok_or("empty resource wait overflow")?;
            }
            let setout = after(
                admitted
                    .passages
                    .last()
                    .ok_or("empty physical route")?
                    .clear,
            )?;
            if setout >= before {
                return Err(
                    "physical empty supply must clear and set out before the loaded phase begins"
                        .into(),
                );
            }
            binding.extend(id.to_be_bytes());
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
                cars: cars.clone(),
                car_mass,
                car_length,
                locomotive_mass: Kg::new(locomotive_mass),
                locomotive_length: Mm::new(locomotive_length),
                speed_mm_per_s: route.setup.train.speed_mm_per_s,
            });
            if let Some(at) = pickup {
                switches.push(ScheduledSwitch {
                    at,
                    work: SwitchWork {
                        train,
                        after: None,
                        set_out: Vec::new(),
                        pick_up: picked,
                        custodian: owner,
                    },
                });
            }
            switches.push(ScheduledSwitch {
                at: setout,
                work: SwitchWork {
                    train,
                    after: None,
                    set_out: cars.clone(),
                    pick_up: Vec::new(),
                    custodian: owner,
                },
            });
            let current = replay(&runs, &departures, &switches, &binding)?;
            if let Some(previous) = full.as_ref() {
                for expected in previous.arrivals() {
                    if !current.arrivals().any(|actual| actual == expected) {
                        return Err("empty transfer changed a committed arrival".into());
                    }
                }
                for expected in previous.committed_switches() {
                    if !current
                        .committed_switches()
                        .any(|actual| actual == expected)
                    {
                        return Err("empty transfer changed committed roster work".into());
                    }
                }
            }
            let arrival = current
                .arrivals()
                .find(|a| a.train == train && a.car == cars[0])
                .ok_or("physical empty movement has no committed arrival")?
                .committed_by;
            let cut = current
                .committed_switches()
                .find(|c| c.work.train == train && c.work.set_out == cars)
                .ok_or("physical empty movement has no committed terminal setout")?;
            setouts.insert(id, cut.committed_by);
            scheduled.insert(id);
            pending.insert((arrival, id));
            results.push((
                id,
                train,
                slot.from,
                slot.to,
                movement.ready_ms,
                ready,
                traffic_hold,
                power_hold,
                crew_hold,
                cars,
            ));
            requested.insert(train, ready);
            departure_holds.insert(train, holds);
            full = Some(current);
        }
        let (script, options) = compile(&runs, &departures, &switches, &binding)?;
        let power = match (&power_cards, power_dispatch) {
            (_, Some(dispatch)) => {
                Some(dispatch.finish(&script, &departures, &selected_complements, &yards)?)
            }
            (Some(cards), None) => Some(power::bind(
                &cards.empty,
                &script,
                &departures,
                &selected_complements,
                &yards,
                script.input,
            )?),
            (None, None) => None,
        };
        let crew_binding = if let Some(dispatch) = crew_dispatch {
            let (plan, assignments) = dispatch.finish(&script)?;
            Some(crews::CrewBinding {
                plan,
                assignments: Some(assignments),
                reliefs: Vec::new(),
                transports: Vec::new(),
                release_transports: Vec::new(),
            })
        } else {
            crew_cards
                .as_ref()
                .map(|(card, _)| {
                    crews::bind_with_reliefs(
                        card,
                        &script,
                        &yards,
                        &requested,
                        crew_scenario.ok_or("missing empty crew source identity")?,
                    )
                })
                .transpose()?
        };
        let (crew_plan, crew_program, named_crews) =
            crew_binding.map_or((None, CrewDutyProgram::default(), None), |binding| {
                (
                    Some(binding.plan),
                    CrewDutyProgram {
                        reliefs: binding.reliefs,
                        transports: binding.transports,
                        release_transports: binding.release_transports,
                    },
                    binding.assignments,
                )
            });
        let mut phase = EmptyPhase {
            script,
            options,
            guards: ReplayGuards {
                power,
                crews: crew_plan,
                ..ReplayGuards::default()
            },
            completed: None,
            requested,
            holds: departure_holds,
            crew_program,
            named_crews,
            loaded_crew: crew_cards.as_ref().map(|(_, loaded)| loaded.clone()),
            crew_released_at: None,
            loaded_power: power_cards.as_ref().map(|cards| cards.loaded.clone()),
            power_prior: None,
            fuel_prior: None,
        };
        let mut replay = phase.replay()?;
        replay
            .run(u64::MAX)
            .map_err(|e| format!("physical empty guarded execution: {e}"))?;
        if let Some(previous) = full
            && (previous.arrivals().collect::<Vec<_>>() != replay.arrivals().collect::<Vec<_>>()
                || previous.committed_switches().collect::<Vec<_>>()
                    != replay.committed_switches().collect::<Vec<_>>())
        {
            return Err("empty resource guards changed committed movement or roster work".into());
        }
        if let (Some((_, loaded)), Some(plan)) = (&crew_cards, &phase.guards.crews) {
            let continuation = crews::phase::continue_after(loaded, plan, &replay)?;
            phase.loaded_crew = Some(continuation.card);
            phase.crew_released_at = continuation.released_at;
        }
        // Establish the handoff from actual empty operations and crew release,
        // excluding unrelated future infrastructure events in this source.
        // With no issued empty work, an initial prefix before tick zero leaves
        // every authored fuel action in the loaded phase.
        if let Some(card) = physical.fuel_card() {
            let through = phase
                .script
                .runs
                .iter()
                .flat_map(|run| run.steps.iter().map(|step| step.clear))
                .chain(phase.options.switches.iter().map(|row| row.at))
                .chain(phase.crew_released_at)
                .chain(completed.values().map(|row| row.completed.t))
                .max()
                .unwrap_or(Tick::new(-1));
            if through >= before {
                return Err("empty fuel handoff must precede the loaded phase".into());
            }
            let notches = cards
                .values()
                .map(|row| Ok((loaded::key(2, row.train)?, row.notch)))
                .collect::<Result<BTreeMap<_, _>, String>>()?;
            let original = card.bind_empty(
                &phase.script,
                &yards,
                phase.guards.power.as_ref(),
                notches,
                fuel_period_ends,
            )?;
            // Admit the complete card once before partitioning schedules, so
            // duplicate receipt/refuel identities across phases cannot escape.
            phase.guards.fuel = Some(original.clone());
            phase.replay()?;
            let mut plan = original.clone();
            plan.supplies.retain(|row| row.at <= through);
            plan.refuels.retain(|row| row.at <= through);
            plan.meter_at.retain(|at| *at <= through);
            phase.guards.fuel = Some(plan);
            let mut actual = phase.replay()?;
            let prior = fuel::Continuation::probe(original, through, &mut actual);
            if prior.seed.is_ok() {
                // Existing resource continuation requires a completed source;
                // only unrelated future infrastructure can remain after this
                // fuel prefix. No future fuel action belongs to this replay.
                actual.run(u64::MAX).map_err(|error| {
                    format!("physical empty guarded execution after fuel handoff: {error}")
                })?;
                if replay.arrivals().collect::<Vec<_>>() != actual.arrivals().collect::<Vec<_>>()
                    || replay.committed_switches().collect::<Vec<_>>()
                        != actual.committed_switches().collect::<Vec<_>>()
                {
                    return Err("empty fuel guards changed actual movement or roster work".into());
                }
                replay = actual;
                if let (Some((_, loaded)), Some(plan)) = (&crew_cards, &phase.guards.crews) {
                    let continuation = crews::phase::continue_after(loaded, plan, &replay)?;
                    phase.loaded_crew = Some(continuation.card);
                    phase.crew_released_at = continuation.released_at;
                }
            }
            // An unsuccessful future probe is retained privately. The real
            // guarded empty replay refuses only when the requested horizon
            // reaches the offending event, preserving valid earlier prefixes.
            phase.fuel_prior = Some(prior);
        }
        if let (Some(cards), Some(plan)) = (&power_cards, &phase.guards.power) {
            phase.power_prior = Some(power::Continuation::from_replay(
                &cards.empty,
                plan,
                &replay,
                &yards,
            )?);
        }
        let resource_source = phase.replay()?.script_digest();
        if let Some(calendar) = work_calendar {
            let mut work =
                TerminalReplay::with_calendar(&replay, calendar).map_err(|e| e.to_string())?;
            work.run(u64::MAX).map_err(|e| e.to_string())?;
            for expected in completed.values() {
                if work.completion(expected.arrival.car, expected.arrival.train) != Some(expected) {
                    return Err("physical empty work differs from its final source".into());
                }
            }
        }
        let departure_facts: BTreeMap<_, _> =
            replay.departures().map(|d| ((d.train, d.car), d)).collect();
        let arrival_facts: BTreeMap<_, _> =
            replay.arrivals().map(|a| ((a.train, a.car), a)).collect();
        let mut reports = Vec::new();
        let mut events = Vec::new();
        for (id, train, from, to, requested, ready, delay, power_hold, crew_hold, consist) in
            results
        {
            let manifest = &named.movements[&id];
            let cut = replay
                .committed_switches()
                .find(|cut| cut.work.train == train && !cut.work.set_out.is_empty())
                .ok_or("physical empty movement has no committed terminal setout")?;
            if cut.at != anchors[&to]
                || cut.work.set_out != consist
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
                    "from":from.get(), "to":to.get(), "source":resource_source,
                    "committed_by":departure, "requested_ms":requested, "traffic_hold_ms":delay,
                    "transfer_ready_ms":ready, "power_hold_ms":power_hold, "crew_hold_ms":crew_hold,
                    "transfer_hold_ms":u64::try_from(i128::from(ready.get())-i128::from(requested.get())).map_err(|_|"empty transfer wait overflow")?,
                    "consist":consist.iter().map(|car|car.serial().to_string()).collect::<Vec<_>>(),
                }),
            ));
            events.push((
                cut.committed_by.t,
                json!({
                    "kind":"empty_arrival_report", "basis":"physical_replay",
                    "movement":id, "train":train.serial().to_string(), "cars":cars,
                    "from":from.get(), "to":to.get(), "source":resource_source,
                    "arrival_by":arrival, "setout_by":cut.committed_by,
                }),
            ));
            if let Some(picked) = replay
                .committed_switches()
                .find(|cut| cut.work.train == train && !cut.work.pick_up.is_empty())
            {
                if picked.at != anchors[&from] || picked.work.custodian != owner {
                    return Err("empty transfer pickup has the wrong origin or custody".into());
                }
                for &car in &picked.work.pick_up {
                    let previous = incoming[&id][&car];
                    let done = completed[&(previous, car)];
                    if picked.committed_by <= done.completed
                        || picked.committed_by <= setouts[&previous]
                    {
                        return Err("empty transfer pickup precedes its physical source".into());
                    }
                }
                events.push((picked.committed_by.t, json!({
                    "kind":"empty_transfer_pickup", "basis":"physical_replay", "movement":id,
                    "train":train.serial().to_string(), "yard":from.get(), "source":resource_source,
                    "cars":picked.work.pick_up.iter().map(|car|car.serial().to_string()).collect::<Vec<_>>(),
                    "committed_by":picked.committed_by,
                })));
            }
            if loading_moves.contains(&id) {
                reports.push(MoveReport {
                    movement: id,
                    departed: departure.t,
                    arrived: cut.committed_by.t,
                });
            }
        }
        for (&(inbound, car), done) in &completed {
            let outbound = transfers[&(inbound, car)];
            events.push((done.started.t, json!({
                "kind":"empty_transfer_started", "basis":"physical_replay", "car":car.serial().to_string(),
                "inbound":inbound, "outbound":outbound, "yard":done.yard.get(), "server":done.server,
                "arrival_by":done.arrival.committed_by, "committed_by":done.started, "source":resource_source,
            })));
            events.push((done.completed.t, json!({
                "kind":"empty_transfer_completed", "basis":"physical_replay", "car":car.serial().to_string(),
                "inbound":inbound, "outbound":outbound, "yard":done.yard.get(), "server":done.server,
                "arrival_by":done.arrival.committed_by, "started_by":done.started, "committed_by":done.completed,
                "queue_ms":done.queued_ms, "work_ms":done.work_ms, "source":resource_source,
            })));
        }
        reports.sort_by_key(|report| report.movement);
        events.sort_by_key(|(at, _)| *at);
        let cleared = events
            .last()
            .map(|(at, _)| *at)
            .into_iter()
            .chain(phase.crew_released_at)
            .max();
        if cleared.is_some_and(|at| at >= before) {
            return Err(
                "physical empty resources must release before the loaded phase begins".into(),
            );
        }
        phase.completed = cleared;
        Ok(Executed {
            reports,
            events,
            cleared,
            source: Some(resource_source),
            resources: (power_card.is_some() || crew_card.is_some()).then_some(phase),
        })
    }
}
