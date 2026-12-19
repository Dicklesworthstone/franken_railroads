//! Execute the physical source and finite terminal handling model in the
//! timetable's clock. Only committed prefixes enter the observer report.
mod loading;

use super::*;
use crate::run_physical::source;
use frr_core::{
    key::{EntityKindRegistry, EventKey, RailroadId, YardId},
    quantity::DurationMs,
    service::ServiceRun,
    time::ScenarioEpoch,
};
use frr_kernel::{
    boarding::ReadinessOrder,
    entity::{CarLocation, SwitchWork},
    movement::{
        CrewDutyProgram, CrewReleaseTransport, CrewRelief, CrewTransport, MovementReplay,
        MovementScript, ReplayGuards, ReplayOptions, ScheduledSwitch, TrainCrewAssignment,
        connection::{ConnectionInput, TrainServiceBinding, YardAnchorBinding, bind_connection},
    },
    terminal::{TerminalCompletion, TerminalJob, TerminalReplay, TerminalSpec, TerminalStart},
};
use frr_net_schema::AnchorId;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Scenario {
    card: String,
    seed: u64,
    freight: Value,
    yards: Vec<Yard>,
    bindings: Vec<Binding>,
    jobs: Vec<Job>,
    #[serde(default)]
    onward: Vec<super::onward::Service>,
    #[serde(default)]
    crew: Option<Value>,
    #[serde(default)]
    power: Option<Value>,
    #[serde(skip)]
    power_prior: Option<super::power::Continuation>,
    #[serde(skip)]
    empty_resource_boundary: Option<Tick>,
    #[serde(skip)]
    empty_crew_release: Option<Tick>,
    #[serde(skip)]
    empty_crew_scenario: Option<Digest>,
    #[serde(default)]
    fuel: Option<super::fuel::Card>,
    #[serde(skip)]
    fuel_prior: Option<super::fuel::Continuation>,
    #[serde(default)]
    equipment: Option<Value>,
    #[serde(default)]
    handoffs: Vec<super::interchange::Agreement>,
    #[serde(default)]
    possessions: Vec<super::maintenance::Work>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Yard {
    yard: u32,
    terminal: Terminal,
    servers: u16,
}
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum NamedTerminal {
    Yard,
    Interchange,
}
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub(super) enum Terminal {
    Named(NamedTerminal),
    Customer { customer: usize },
}
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Direction {
    East,
    West,
}
impl Direction {
    fn train(self) -> Result<EntityKey, String> {
        key(
            2,
            match self {
                Self::East => 1,
                Self::West => 2,
            },
        )
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Binding {
    train: Direction,
    movement: String,
    service_day: i32,
}
#[derive(Clone, Copy, Deserialize)]
#[serde(untagged)]
enum JobTrain {
    Incoming(Direction),
    Number(u64),
}
impl JobTrain {
    fn train(self) -> Result<EntityKey, String> {
        match self {
            Self::Incoming(direction) => direction.train(),
            Self::Number(serial) => key(2, serial),
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    car: u64,
    train: JobTrain,
    yard: u32,
    duration_ms: u64,
}
pub(super) fn key(kind: u8, serial: u64) -> Result<EntityKey, String> {
    let registry = EntityKindRegistry::built_in().map_err(|e| e.to_string())?;
    EntityKey::new_checked(registry.kind(kind).map_err(|e| e.to_string())?, serial)
        .map_err(|e| e.to_string())
}

pub(super) struct Prepared {
    pub(super) source: source::Source,
    pub(super) full: MovementReplay,
    pub(super) work: TerminalReplay,
    pub(super) terminals: Vec<TerminalSpec>,
    /// Jobs belonging to the original incoming movement replay only.
    pub(super) jobs: Vec<TerminalJob>,
    /// Authored onward work, admitted only after its actual car/train arrival.
    pub(super) deferred_jobs: Vec<TerminalJob>,
    pub(super) yards: Vec<YardAnchorBinding>,
    pub(super) bindings: BTreeMap<(ServiceRun, u16, u16), TrainServiceBinding>,
    pub(super) onward: Vec<super::onward::Service>,
    pub(super) crew: Option<Value>,
    pub(super) execute_crew_duties: bool,
    pub(super) power: Option<Value>,
    pub(super) fuel: Option<super::fuel::Prepared>,
    pub(super) power_prior: Option<super::power::Continuation>,
    pub(super) empty_resource_boundary: Option<Tick>,
    pub(super) empty_crew_release: Option<Tick>,
    pub(super) empty_crew_scenario: Option<Digest>,
    pub(super) equipment: Option<Value>,
    pub(super) handoffs: Vec<frr_kernel::movement::interchange::HandoffAttempt>,
    pub(super) admitted_handoffs: BTreeSet<frr_core::key::HandoffAttemptId>,
    guards: ReplayGuards,
    crew_reliefs: Vec<CrewRelief>,
    crew_transports: Vec<CrewTransport>,
    crew_release_transports: Vec<CrewReleaseTransport>,
    named_crews: Option<Vec<TrainCrewAssignment>>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Saved {
    movement: Vec<u8>,
    movement_digest: Digest,
    terminal: Vec<u8>,
    terminal_digest: Digest,
}
pub(super) struct View {
    pub saved: Saved,
    pub report: Value,
    pub pending: usize,
    pub arrivals: BTreeMap<(EntityKey, EntityKey), frr_kernel::movement::CarArrival>,
    pub terminal_starts: Vec<TerminalStart>,
    pub terminal_completions: Vec<TerminalCompletion>,
    pub crew_duties: Option<Vec<frr_kernel::movement::CrewDutyJournal>>,
    pub crew_coverage: Vec<frr_kernel::movement::CrewCoverage>,
    pub fuel: Option<super::fuel::View>,
}

/// Hand typed terminal work to observers only after its physical
/// arrival and work commits belong to the currently executed prefix.
pub(super) fn observed_terminal_work(
    movement: &MovementReplay,
    terminal: &TerminalReplay,
    until: Tick,
) -> Result<(Vec<TerminalStart>, Vec<TerminalCompletion>), String> {
    let arrivals = movement
        .arrivals()
        .map(|row| ((row.train, row.car), row))
        .collect::<BTreeMap<_, _>>();
    if terminal.starts().iter().any(|row| {
        row.event.t > until
            || arrivals.get(&(row.arrival.train, row.arrival.car)) != Some(&row.arrival)
    }) || terminal.completions().iter().any(|row| {
        row.completed.t > until
            || arrivals.get(&(row.arrival.train, row.arrival.car)) != Some(&row.arrival)
    }) {
        return Err("terminal work does not belong to the observed physical prefix".into());
    }
    Ok((terminal.starts().to_vec(), terminal.completions().to_vec()))
}

/// A destination already joined to its active final carrying leg by the caller.
/// Physical admission still authenticates the car, arrival, handling and cut.
#[derive(Clone, Copy, Debug)]
pub(super) struct DestinationSetout {
    pub car: EntityKey,
    pub train: EntityKey,
    pub at: AnchorId,
    pub delay: DurationMs,
    pub custodian: RailroadId,
}

/// Append terminal cuts without renumbering any earlier switch payload or key.
/// All changes remain private until the whole movement replay has succeeded.
pub(super) fn compile_destination_setouts(
    script: &MovementScript,
    options: &ReplayOptions,
    previous: &MovementReplay,
    work: &TerminalReplay,
    requests: &[DestinationSetout],
) -> Result<(ReplayOptions, MovementReplay), String> {
    let mut seen = BTreeSet::new();
    let mut pending = Vec::new();
    for request in requests {
        if request.delay == DurationMs::ZERO {
            return Err("destination setout delay must be positive".into());
        }
        if !seen.insert(request.car) {
            return Err("destination setout repeats a car".into());
        }
        let arrival = previous
            .arrivals()
            .filter(|arrival| arrival.car == request.car)
            .max_by_key(|arrival| arrival.committed_by)
            .ok_or("destination setout has no committed car arrival")?;
        if arrival.train != request.train || arrival.at != request.at {
            return Err("destination setout does not match the car's final arrival".into());
        }
        let ready = match work.completion(request.car, request.train) {
            Some(completion) if completion.arrival != arrival => {
                return Err("destination handling names a different physical arrival".into());
            }
            Some(completion) => completion.ready_at().max(arrival.committed_by.t),
            None => arrival.committed_by.t,
        };
        match previous.roster().location(request.car) {
            Some(CarLocation::External(custodian)) => {
                let setout = previous
                    .committed_switches()
                    .filter(|cut| {
                        cut.work.set_out.contains(&request.car)
                            || cut.work.pick_up.contains(&request.car)
                    })
                    .max_by_key(|cut| cut.committed_by)
                    .ok_or("destination car has no committed terminal setout")?;
                if custodian != request.custodian
                    || setout.work.custodian != request.custodian
                    || setout.work.train != request.train
                    || !setout.work.set_out.contains(&request.car)
                    || setout.at != request.at
                    || setout.committed_by.t <= ready
                {
                    return Err(
                        "existing destination setout precedes handling or has different physical custody"
                            .into(),
                    );
                }
            }
            Some(CarLocation::Train(train)) if train == request.train => {
                let at = ready
                    .checked_add(request.delay)
                    .map_err(|e| format!("destination setout timing: {e}"))?;
                pending.push((at, *request));
            }
            _ => {
                return Err("destination car is not on its final train or at its setout".into());
            }
        }
    }
    pending.sort_unstable_by_key(|(at, request)| (*at, request.train, request.car));
    let mut next_options = options.clone();
    let mut roster = previous.roster().clone();
    let mut last_switch = options.switches.iter().map(|cut| cut.at).max();
    for (earliest, request) in pending {
        let at = match last_switch {
            Some(last) => earliest.max(
                last.checked_add(DurationMs::new(1))
                    .map_err(|e| format!("destination setout ordering: {e}"))?,
            ),
            None => earliest,
        };
        let cars = &roster
            .consist(request.train)
            .ok_or("destination train has no remaining consist")?
            .cars;
        let position = cars
            .iter()
            .position(|&car| car == request.car)
            .ok_or("destination car is absent from its final consist")?;
        let cut = SwitchWork {
            train: request.train,
            after: position.checked_sub(1).map(|index| cars[index]),
            set_out: vec![request.car],
            pick_up: Vec::new(),
            custodian: request.custodian,
        };
        roster
            .switch(&cut)
            .map_err(|e| format!("destination setout cut: {e}"))?;
        next_options
            .switches
            .push(ScheduledSwitch { at, work: cut });
        last_switch = Some(at);
    }
    // The observed replay retains the original guards. Future equipment or
    // crew findings must not become refusals before their observed horizon.
    let mut full = MovementReplay::with_options(script.clone(), next_options.clone())
        .map_err(|e| format!("destination setout inputs: {e}"))?;
    full.run(u64::MAX)
        .map_err(|e| format!("destination setout execution: {e}"))?;
    super::onward::preserve_movement(previous, &full)?;
    Ok((next_options, full))
}

impl Scenario {
    pub(super) fn has_fuel(&self) -> bool {
        self.fuel.is_some()
    }

    pub(super) fn fuel_card(&self) -> Option<&super::fuel::Card> {
        self.fuel.as_ref()
    }

    pub(in crate::run_freight) fn possession_plan(
        &self,
        resources: &[frr_kernel::movement::TrackResource],
    ) -> Result<Vec<frr_kernel::movement::ScheduledPossession>, String> {
        super::maintenance::bind(&self.possessions, resources)
    }

    pub(super) fn resource_cards(&self) -> (Option<&Value>, Option<&Value>) {
        (self.power.as_ref(), self.crew.as_ref())
    }

    pub(super) fn continue_empty_resources(&mut self, empty: &super::resources::EmptyPhase) {
        self.power = empty.loaded_power.clone();
        self.crew = empty.loaded_crew.clone();
        self.empty_crew_release = empty.crew_released_at;
        self.empty_crew_scenario = empty
            .guards
            .crews
            .as_ref()
            .and_then(|plan| plan.regimes.first())
            .map(|regime| regime.scenario);
        self.power_prior = empty.power_prior.clone();
        self.fuel_prior = empty.fuel_prior.clone();
        self.empty_resource_boundary = empty.completed;
    }

    pub(super) fn executes_crew_duties(&self) -> Result<bool, String> {
        super::crews::execute_duties(self.crew.as_ref())
    }

    pub(super) fn check_positioning_capacity(
        &self,
        dated: &DatedGraph,
        capacities: &CapacityTable<'_>,
    ) -> Result<(), String> {
        for service in &self.onward {
            service.check_positioning_capacity(dated, capacities)?;
        }
        Ok(())
    }

    /// Server counts and operating policies may vary on the same terminals.
    pub(super) fn geography(&self) -> (&str, u64, BTreeMap<u32, Terminal>) {
        (
            self.card.as_str(),
            self.seed,
            self.yards
                .iter()
                .map(|yard| (yard.yard, yard.terminal))
                .collect(),
        )
    }

    /// The empty-supply phase must finish before the authored loaded script
    /// begins. Reuse its exact car dimensions and reserve its train identities.
    pub(super) fn empty_supply_input(
        &self,
    ) -> Result<(&[Value], Tick, BTreeSet<EntityKey>), String> {
        let cars = self.freight["cars"]
            .as_array()
            .ok_or("empty supply requires the physical car roster")?;
        let mut before = [
            self.freight["east"]["ready_ms"].as_i64(),
            self.freight["west"]["ready_ms"].as_i64(),
        ]
        .into_iter()
        .collect::<Option<Vec<_>>>()
        .ok_or("empty supply requires both loaded train ready times")?
        .into_iter()
        .min()
        .expect("two incoming trains");
        if let Some(switches) = self.freight.get("switches") {
            for row in switches.as_array().ok_or("expected physical switch list")? {
                before = before.min(
                    row["at_ms"]
                        .as_i64()
                        .ok_or("invalid physical switch tick")?,
                );
            }
        }
        let mut trains = BTreeSet::from([key(2, 1)?, key(2, 2)?]);
        for service in &self.onward {
            if !trains.insert(service.train()?) {
                return Err("duplicate loaded physical train".into());
            }
        }
        Ok((cars.as_slice(), Tick::new(before), trains))
    }

    /// Onward and light-engine services can precede incoming freight.
    /// The empty and loaded calendars therefore need this explicit boundary.
    pub(super) fn check_empty_supply_boundary(
        &self,
        cleared: Tick,
        dated: &DatedGraph,
    ) -> Result<(), String> {
        for service in &self.onward {
            if service.movement(dated)?.board.departure() <= cleared {
                return Err(
                    "physical empty supply must clear before every onward or positioning departure"
                        .into(),
                );
            }
        }
        Ok(())
    }

    pub(super) fn prepare(
        &self,
        epoch: ScenarioEpoch,
        dated: &DatedGraph,
        digest: Digest,
        fuel_period_ends: &[Tick],
    ) -> Result<Prepared, String> {
        for service in &self.onward {
            if service.is_positioning() && (self.crew.is_none() || self.power.is_none()) {
                return Err(
                    "locomotive positioning requires explicit physical crew and power cards".into(),
                );
            }
            if service.operation(dated)? == source::Operation::Haulage
                && (self.crew.is_none() || self.power.is_none())
            {
                return Err(
                    "onward haulage requires explicit physical crew and power cards for the host operator"
                        .into(),
                );
            }
        }
        let bytes = serde_json::to_vec(&self.freight).map_err(|e| e.to_string())?;
        let mut source = source::freight(&self.card, self.seed, &bytes, epoch)?;
        let fuel = self
            .fuel
            .as_ref()
            .map(|card| {
                card.prepare(&self.freight, &self.onward, fuel_period_ends)
                    .map(|prepared| prepared.continue_after(self.fuel_prior.clone()))
            })
            .transpose()?;
        super::maintenance::prepare(&mut source, &self.possessions)?;
        super::onward::park(&mut source, &self.onward, dated)?;
        let mut yards = Vec::new();
        let mut terminals = Vec::new();
        let mut seen_yards = BTreeSet::new();
        let mut seen_anchors = BTreeSet::new();
        for row in &self.yards {
            let yard = YardId::new(row.yard);
            let anchor = match row.terminal {
                Terminal::Named(NamedTerminal::Yard) => source.topology.yard,
                Terminal::Named(NamedTerminal::Interchange) => source.topology.interchange,
                Terminal::Customer { customer } => *customer
                    .checked_sub(1)
                    .and_then(|index| source.topology.customers.get(index))
                    .ok_or("unknown physical customer terminal (customer numbers start at 1)")?,
            };
            if !seen_yards.insert(yard) || !seen_anchors.insert(anchor) {
                return Err("physical yard mappings must be one-to-one".into());
            }
            yards.push(YardAnchorBinding { yard, anchor });
            terminals.push(TerminalSpec {
                yard,
                anchor,
                servers: row.servers,
            });
        }
        let mut bindings = BTreeMap::new();
        let mut trains = BTreeSet::new();
        for row in &self.bindings {
            let train = row.train.train()?;
            let index = dated
                .labels
                .iter()
                .enumerate()
                .find_map(|(index, label)| {
                    (label == &row.movement
                        && dated.movements[index].board.run().date.get() == row.service_day)
                        .then_some(index)
                })
                .ok_or_else(|| {
                    format!(
                        "unknown physical carrying movement {:?} on day {}",
                        row.movement, row.service_day
                    )
                })?;
            let movement = &dated.movements[index];
            let binding = TrainServiceBinding {
                train,
                run: movement.board.run(),
                board_at_stop: movement.board.stop(),
                set_out_at_stop: movement.set_out.stop(),
            };
            let segment = (binding.run, binding.board_at_stop, binding.set_out_at_stop);
            if !trains.insert(train) || bindings.insert(segment, binding).is_some() {
                return Err(
                    "a physical train and dated movement must each have exactly one binding".into(),
                );
            }
        }
        let onward_destinations = self
            .onward
            .iter()
            .map(|service| Ok((service.train()?, service.movement(dated)?.to)))
            .collect::<Result<BTreeMap<_, _>, String>>()?;
        let positioning_trains = self
            .onward
            .iter()
            .filter(|service| service.is_positioning())
            .map(super::onward::Service::train)
            .collect::<Result<BTreeSet<_>, _>>()?;
        let mut jobs = Vec::new();
        let mut deferred_jobs = Vec::new();
        let mut deferred_visits = BTreeSet::new();
        for row in &self.jobs {
            let job = TerminalJob {
                car: key(3, row.car)?,
                train: row.train.train()?,
                yard: YardId::new(row.yard),
                duration: DurationMs::new(row.duration_ms),
            };
            if positioning_trains.contains(&job.train) {
                return Err(
                    "locomotive positioning cannot perform freight-car terminal jobs".into(),
                );
            }
            if matches!(job.train.serial(), 1 | 2) {
                // Preserve the original terminal replay's admission and errors.
                jobs.push(job);
                continue;
            }
            let destination = onward_destinations.get(&job.train).ok_or_else(|| {
                format!(
                    "deferred terminal job names unknown onward train {}",
                    job.train.serial()
                )
            })?;
            if !seen_yards.contains(&job.yard) {
                return Err(format!(
                    "deferred terminal job names unknown yard {}",
                    job.yard.get()
                ));
            }
            if job.yard != *destination {
                return Err(format!(
                    "deferred terminal job for train {} must use its destination yard {}",
                    job.train.serial(),
                    destination.get()
                ));
            }
            if source.script.roster.car(job.car).is_none() {
                return Err(format!(
                    "deferred terminal job names unknown car {}",
                    job.car.serial()
                ));
            }
            if job.duration == DurationMs::ZERO {
                return Err("deferred terminal job duration_ms must be positive".into());
            }
            if !deferred_visits.insert((job.car, job.train)) {
                return Err(format!(
                    "duplicate deferred terminal job for car {} on train {}",
                    job.car.serial(),
                    job.train.serial()
                ));
            }
            // A declared job does not prove that this train carries the car.
            // The onward compiler must supply its committed arrival before it
            // can create a TerminalReplay job or publish a readiness cause.
            deferred_jobs.push(job);
        }
        // The private compiler resolves movement and handling facts first.
        // Actual roster eligibility is enforced only on the observed prefix.
        let power = if self.onward.is_empty() {
            self.power
                .as_ref()
                .map(|card| {
                    super::power::bind_with_prior(
                        card,
                        &source.script,
                        source
                            .options
                            .departures
                            .as_deref()
                            .ok_or("power has no departure basis")?,
                        &source.complements,
                        &yards,
                        digest,
                        self.power_prior.as_ref(),
                    )
                })
                .transpose()?
        } else {
            None
        };
        let (crews, crew_reliefs, crew_transports, crew_release_transports, named_crews) =
            if self.onward.is_empty() {
                self.crew
                    .as_ref()
                    .map(|card| {
                        super::crews::bind_with_reliefs(
                            card,
                            &source.script,
                            &yards,
                            &source.requested_departures,
                            self.empty_crew_scenario.unwrap_or(digest),
                        )
                    })
                    .transpose()?
                    .map_or(
                        (None, Vec::new(), Vec::new(), Vec::new(), None),
                        |binding| {
                            (
                                Some(binding.plan),
                                binding.reliefs,
                                binding.transports,
                                binding.release_transports,
                                binding.assignments,
                            )
                        },
                    )
            } else {
                (None, Vec::new(), Vec::new(), Vec::new(), None)
            };
        if let (Some(plan), Some(released_at)) = (&crews, self.empty_crew_release) {
            super::crews::phase::validate_continuation(plan, released_at)?;
        }
        let guards = ReplayGuards {
            crews,
            fuel: if self.onward.is_empty() {
                fuel.as_ref()
                    .map(|card| card.bind(&source.script, &yards, power.as_ref()))
                    .transpose()?
                    .flatten()
            } else {
                None
            },
            equipment: if self.onward.is_empty() {
                self.equipment
                    .as_ref()
                    .map(|card| {
                        super::equipment::bind(
                            card,
                            &source.script,
                            source
                                .options
                                .departures
                                .as_deref()
                                .ok_or("equipment has no departure basis")?,
                            &source.complements,
                            power.as_ref(),
                            digest,
                        )
                    })
                    .transpose()?
            } else {
                None
            },
            power,
        };
        let mut full = MovementReplay::with_options(source.script.clone(), source.options.clone())
            .map_err(|e| format!("physical inputs: {e}"))?;
        full.run(u64::MAX)
            .map_err(|e| format!("physical execution: {e}"))?;
        let mut work = TerminalReplay::new(&full, terminals.clone(), jobs.clone())
            .map_err(|e| format!("terminal inputs: {e:?}"))?;
        work.run(u64::MAX)
            .map_err(|e| format!("terminal execution: {e:?}"))?;
        let handoffs = super::interchange::bind(
            &self.handoffs,
            &source,
            &self.onward,
            &yards,
            &jobs,
            &deferred_jobs,
        )?;
        let mut admitted_handoffs = BTreeSet::new();
        if super::interchange::admit(
            &full,
            &work,
            &yards,
            &handoffs,
            &mut admitted_handoffs,
            &mut source.options,
        )? {
            full = MovementReplay::with_options(source.script.clone(), source.options.clone())
                .map_err(|e| format!("physical interchange inputs: {e}"))?;
            full.run(u64::MAX)
                .map_err(|e| format!("physical interchange execution: {e}"))?;
            work = TerminalReplay::new(&full, terminals.clone(), jobs.clone())
                .map_err(|e| format!("interchange terminal inputs: {e:?}"))?;
            work.run(u64::MAX)
                .map_err(|e| format!("interchange terminal execution: {e:?}"))?;
        }
        Ok(Prepared {
            source,
            full,
            work,
            terminals,
            jobs,
            deferred_jobs,
            yards,
            bindings,
            onward: self.onward.clone(),
            crew: self.crew.clone(),
            execute_crew_duties: super::crews::execute_duties(self.crew.as_ref())?,
            power: self.power.clone(),
            fuel,
            power_prior: self.power_prior.clone(),
            empty_resource_boundary: self.empty_resource_boundary,
            empty_crew_release: self.empty_crew_release,
            empty_crew_scenario: self.empty_crew_scenario,
            equipment: self.equipment.clone(),
            handoffs,
            admitted_handoffs,
            guards,
            crew_reliefs,
            crew_transports,
            crew_release_transports,
            named_crews,
        })
    }
}

impl Prepared {
    pub(super) fn destination_source(&self) -> Result<MovementReplay, String> {
        let checkpoint = self.full.checkpoint();
        MovementReplay::restore_with_options(
            self.source.script.clone(),
            self.source.options.clone(),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .map_err(|e| format!("destination physical source: {e}"))
    }

    pub(super) fn append_destination_setouts(
        &mut self,
        requests: &[DestinationSetout],
    ) -> Result<MovementReplay, String> {
        let (options, full) = compile_destination_setouts(
            &self.source.script,
            &self.source.options,
            &self.full,
            &self.work,
            requests,
        )?;
        let mut work = TerminalReplay::new(&full, self.terminals.clone(), self.jobs.clone())
            .map_err(|e| format!("destination terminal inputs: {e:?}"))?;
        work.run(u64::MAX)
            .map_err(|e| format!("destination terminal execution: {e:?}"))?;
        super::onward::preserve_work(&self.work, &work)?;
        let checkpoint = full.checkpoint();
        let stored = MovementReplay::restore_with_options(
            self.source.script.clone(),
            options.clone(),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .map_err(|e| format!("destination physical source: {e}"))?;
        self.source.options = options;
        self.full = stored;
        self.work = work;
        Ok(full)
    }

    pub(super) fn readiness(
        &self,
        trip: &CheckedTrip,
        leg: usize,
        dated: &DatedGraph,
    ) -> Result<(Tick, Option<(Tick, EventKey)>), String> {
        let inbound = leg
            .checked_sub(1)
            .and_then(|i| trip.witnesses.get(i))
            .ok_or("physical connection requires a booked inbound carrying leg")?;
        let movement = &dated.movements[inbound.movement];
        let segment = (
            movement.board.run(),
            movement.board.stop(),
            movement.set_out.stop(),
        );
        let service = *self
            .bindings
            .get(&segment)
            .ok_or("booked inbound leg has no physical train binding")?;
        let connection = bind_connection(
            &self.full,
            ConnectionInput {
                epoch: self.source.script.epoch.id(),
                service,
                yards: &self.yards,
                trip: &trip.trip,
                witnesses: &trip.witnesses,
                movements: &dated.movements,
                transfers: &dated.transfers,
                leg,
            },
        )
        .map_err(|e| format!("physical connection: {e:?}"))?
        .ok_or("physical replay did not commit the booked car's terminal arrival")?;
        let completion = self
            .work
            .completion(trip.trip.car, service.train)
            .ok_or("booked car has no completed terminal handling job")?;
        let ready = connection
            .readiness(completion.ready_at(), ReadinessOrder::BeforeClose)
            .map_err(|e| format!("physical readiness: {e:?}"))?;
        let handoff = trip.witnesses[leg]
            .transfer
            .and_then(|index| dated.transfers[index].handoff);
        let available = if self.onward.is_empty() && self.handoffs.is_empty() {
            // The original handling-only experiment checks cutoff eligibility
            // under its authored handoff floor. It has no receiving physical
            // train and makes no executed custody or carriage claim.
            Some((ready.at, completion.completed))
        } else {
            super::interchange::readiness(
                &self.full,
                trip.trip.car,
                service.train,
                dated.movements[trip.witnesses[leg].movement].carrier,
                handoff,
                ready.at,
                completion.completed,
            )?
        };
        Ok((connection.arrival().committed_by.t, available))
    }

    pub(super) fn verify_saved(&self, saved: &Saved, until: Tick) -> Result<(), String> {
        if self.advance(until, None)?.saved != *saved {
            return Err(
                "physical/terminal checkpoint is not the committed prefix at its horizon".into(),
            );
        }
        Ok(())
    }

    pub(super) fn advance(&self, until: Tick, saved: Option<&Saved>) -> Result<View, String> {
        let mut movement = if !self.crew_reliefs.is_empty()
            || !self.crew_transports.is_empty()
            || !self.crew_release_transports.is_empty()
            || self.named_crews.is_some()
        {
            match saved {
                Some(saved) => MovementReplay::restore_with_crew_program(
                    self.source.script.clone(),
                    self.source.options.clone(),
                    self.guards.clone(),
                    CrewDutyProgram {
                        reliefs: self.crew_reliefs.clone(),
                        transports: self.crew_transports.clone(),
                        release_transports: self.crew_release_transports.clone(),
                    },
                    self.named_crews.clone(),
                    &saved.movement,
                    saved.movement_digest,
                ),
                None => MovementReplay::with_crew_program(
                    self.source.script.clone(),
                    self.source.options.clone(),
                    self.guards.clone(),
                    CrewDutyProgram {
                        reliefs: self.crew_reliefs.clone(),
                        transports: self.crew_transports.clone(),
                        release_transports: self.crew_release_transports.clone(),
                    },
                    self.named_crews.clone(),
                ),
            }
        } else {
            match (saved, self.execute_crew_duties && self.onward.is_empty()) {
                (Some(saved), true) => MovementReplay::restore_with_crew_duties(
                    self.source.script.clone(),
                    self.source.options.clone(),
                    self.guards.clone(),
                    &saved.movement,
                    saved.movement_digest,
                ),
                (None, true) => MovementReplay::with_crew_duties(
                    self.source.script.clone(),
                    self.source.options.clone(),
                    self.guards.clone(),
                ),
                (Some(saved), false) => MovementReplay::restore_with_guards(
                    self.source.script.clone(),
                    self.source.options.clone(),
                    self.guards.clone(),
                    &saved.movement,
                    saved.movement_digest,
                ),
                (None, false) => MovementReplay::with_guards(
                    self.source.script.clone(),
                    self.source.options.clone(),
                    self.guards.clone(),
                ),
            }
        }
        .map_err(|e| format!("physical checkpoint: {e}"))?;
        let mut terminal = match saved {
            Some(saved) => TerminalReplay::restore(
                &self.full,
                self.terminals.clone(),
                self.jobs.clone(),
                &saved.terminal,
                saved.terminal_digest,
            ),
            None => TerminalReplay::new(&self.full, self.terminals.clone(), self.jobs.clone()),
        }
        .map_err(|e| format!("terminal checkpoint: {e:?}"))?;
        let movement_report = movement
            .run_until_with_context(until, u64::MAX)
            .map_err(|e| format!("physical execution: {e}"))?;
        let terminal_report = terminal
            .run_until(until, u64::MAX)
            .map_err(|e| format!("terminal execution: {e:?}"))?;
        let (terminal_starts, terminal_completions) =
            observed_terminal_work(&movement, &terminal, until)?;
        let movement_checkpoint = movement.checkpoint();
        let terminal_checkpoint = terminal.checkpoint();
        let saved = Saved {
            movement: movement_checkpoint.bytes().to_vec(),
            movement_digest: movement_checkpoint.digest(),
            terminal: terminal_checkpoint.bytes().to_vec(),
            terminal_digest: terminal_checkpoint.digest(),
        };
        let mut report = json!({
            "model": "force_checked_synthetic_movement_and_finite_terminal_servers",
            "card": self.source.topology.card, "seed": self.source.topology.seed.to_string(),
            "topology_digest": self.source.topology.digest(), "input_digest": movement.script_digest(),
            "movement_trace": movement_report.trace, "movement_events": movement_report.events,
            "pending_movement_events": movement_report.pending,
            "terminal_trace": terminal_report.trace,
            "interchange": super::interchange::report(&movement),
            "pending_terminal_events": terminal_report.pending,
            "car_arrivals": movement.arrivals().map(|a| json!({
                "car": a.car.serial().to_string(), "train": a.train.serial().to_string(),
                "terminal_anchor": format!("{:032x}", a.at.get()), "committed_by": a.committed_by,
            })).collect::<Vec<_>>(),
            "terminal_completions": terminal.completions().iter().map(|c| json!({
                "car": c.arrival.car.serial().to_string(), "train": c.arrival.train.serial().to_string(),
                "yard": c.yard.get(), "server": c.server,
                "arrived_by": c.arrival.committed_by, "started_by": c.started, "finished_by": c.completed,
                "queue_ms": c.queued_ms.to_string(), "work_ms": c.work_ms.to_string(),
            })).collect::<Vec<_>>(),
        });
        if let Some(plan) = &self.guards.crews
            && self.empty_resource_boundary.is_none_or(|at| at <= until)
        {
            report["crews"] =
                super::crews::report(&movement, plan, &self.source.requested_departures, until)?;
        }
        if let Some(plan) = &self.guards.power
            && self.empty_resource_boundary.is_none_or(|at| at <= until)
        {
            report["power"] =
                super::power::report_with_prior(&movement, plan, until, self.power_prior.as_ref())?;
        }
        if let Some(plan) = &self.guards.equipment {
            report["equipment"] = super::equipment::report(&movement, plan, until);
        }
        if !self.source.options.possessions.is_empty() {
            report["maintenance"] =
                super::maintenance::report(&self.source.script.resources, &movement);
        }
        let fuel = self
            .guards
            .fuel
            .as_ref()
            .filter(|plan| {
                plan.continuation
                    .as_ref()
                    .is_none_or(|prior| prior.through() <= until)
            })
            .map(|plan| {
                super::fuel::observe(
                    &movement,
                    plan,
                    self.guards
                        .power
                        .as_ref()
                        .ok_or("fuel has no named power binding")?,
                    until,
                )
            })
            .transpose()?;
        if let Some(fuel) = &fuel {
            report["fuel"] = fuel.report.clone();
        }
        Ok(View {
            saved,
            report,
            pending: movement_report.pending + terminal_report.pending,
            arrivals: movement.arrivals().map(|a| ((a.train, a.car), a)).collect(),
            terminal_starts,
            terminal_completions,
            crew_duties: movement
                .crew_duty_journals()
                .map_err(|e| format!("physical crew journals: {e:?}"))?,
            crew_coverage: movement.crew_coverage().to_vec(),
            fuel,
        })
    }
}

#[cfg(test)]
mod destination_setout_tests {
    use super::*;

    fn prepared() -> Prepared {
        let mut input: Value = serde_json::from_slice(include_bytes!(
            "../../../fixtures/shortline/physical-journey.json"
        ))
        .unwrap();
        input["physical"]["onward"] = json!([]);
        let timetable: crate::plan_trip::Timetable =
            serde_json::from_value(input["timetable"].clone()).unwrap();
        let (_, dated) = timetable.expand().unwrap();
        let scenario: Scenario = serde_json::from_value(input["physical"].clone()).unwrap();
        scenario
            .prepare(
                timetable.epoch(),
                &dated,
                Digest::hash(b"destination-setout-test"),
                &[],
            )
            .unwrap()
    }

    #[test]
    fn terminal_observer_requires_committed_arrivals_and_exact_work_horizons() {
        let prepared = prepared();
        let started = *prepared.work.starts().first().unwrap();
        let completed = *prepared
            .work
            .completion(started.arrival.car, started.arrival.train)
            .unwrap();
        let before_start = Tick::new(started.event.t.get() - 1);
        let before = prepared.advance(before_start, None).unwrap();
        assert!(before.terminal_starts.is_empty());
        assert!(before.terminal_completions.is_empty());
        let active = prepared
            .advance(started.event.t, Some(&before.saved))
            .unwrap();
        assert!(active.terminal_starts.contains(&started));
        assert!(!active.terminal_completions.contains(&completed));
        let done = prepared
            .advance(completed.completed.t, Some(&active.saved))
            .unwrap();
        assert!(done.terminal_completions.contains(&completed));
        let direct = prepared.advance(completed.completed.t, None).unwrap();
        assert_eq!(done.terminal_starts, direct.terminal_starts);
        assert_eq!(done.terminal_completions, direct.terminal_completions);
        assert_eq!(done.report, direct.report);
        assert!(done.saved == direct.saved);

        assert!(
            observed_terminal_work(&prepared.full, &prepared.work, before_start).is_err(),
            "a completed private work replay cannot publish future work"
        );
        let unexecuted = MovementReplay::with_options(
            prepared.source.script.clone(),
            prepared.source.options.clone(),
        )
        .unwrap();
        assert!(
            observed_terminal_work(&unexecuted, &prepared.work, Tick::new(i64::MAX)).is_err(),
            "unobserved physical arrivals cannot supply financial work"
        );
        eprintln!(
            "typed terminal observations require exact committed arrivals and work horizons; restored prefixes match direct execution"
        );
    }

    fn request(prepared: &Prepared, car: u64) -> DestinationSetout {
        let car = key(3, car).unwrap();
        let arrival = prepared.full.arrivals().find(|row| row.car == car).unwrap();
        let custodian = prepared
            .source
            .script
            .runs
            .iter()
            .find(|run| run.train == arrival.train)
            .unwrap()
            .railroad;
        DestinationSetout {
            car,
            train: arrival.train,
            at: arrival.at,
            delay: DurationMs::new(17),
            custodian,
        }
    }

    #[test]
    fn destination_setouts_preserve_handling_keys_and_resume_from_before_the_cut() {
        let mut prepared = prepared();
        let requests = [request(&prepared, 2), request(&prepared, 1)];
        let arrivals = prepared.full.arrivals().collect::<Vec<_>>();
        let switches = prepared
            .full
            .committed_switches()
            .map(|cut| (cut.committed_by, cut.at, cut.work.clone()))
            .collect::<Vec<_>>();
        let completions = prepared.work.completions().to_vec();
        let car_count = prepared.full.roster().cars().len();
        let full = prepared.append_destination_setouts(&requests).unwrap();
        assert_eq!(full.arrivals().collect::<Vec<_>>(), arrivals);
        assert_eq!(prepared.work.completions(), completions);
        assert_eq!(full.roster().cars().len(), car_count);
        for (event, at, work) in switches {
            assert!(
                full.committed_switches()
                    .any(|cut| { cut.committed_by == event && cut.at == at && cut.work == &work })
            );
        }
        for request in requests {
            let completion = prepared
                .work
                .completion(request.car, request.train)
                .unwrap();
            let cut = full
                .committed_switches()
                .find(|cut| cut.work.set_out.contains(&request.car))
                .unwrap();
            assert!(
                cut.committed_by.t >= completion.ready_at().checked_add(request.delay).unwrap()
            );
            assert_eq!(cut.at, request.at);
            assert_eq!(
                full.roster().location(request.car),
                Some(CarLocation::External(request.custodian))
            );
            assert!(full.roster().car(request.car).unwrap().load.get() > 0);
        }
        let first_cut = full
            .committed_switches()
            .filter(|cut| !cut.work.set_out.is_empty())
            .map(|cut| cut.committed_by.t)
            .min()
            .unwrap();
        let prefix = prepared
            .advance(Tick::new(first_cut.get() - 1), None)
            .unwrap();
        let until = Tick::new(200_000_000);
        let resumed = prepared.advance(until, Some(&prefix.saved)).unwrap();
        let complete = prepared.advance(until, None).unwrap();
        assert!(resumed.saved == complete.saved);
        assert_eq!(resumed.report, complete.report);
        let mut reordered = self::prepared();
        let reordered_full = reordered
            .append_destination_setouts(&[requests[1], requests[0]])
            .unwrap();
        assert_eq!(full.script_digest(), reordered_full.script_digest());
        assert_eq!(full.roster().digest(), reordered_full.roster().digest());
        eprintln!(
            "destination setouts: exact arrival/handling and old switch keys retained; loaded cars conserved; reordered requests and checkpoint resume agree"
        );
    }

    #[test]
    fn destination_setouts_append_after_late_existing_work_and_reuse_atomically() {
        let mut prepared = prepared();
        let mut late = request(&prepared, 9);
        late.delay = DurationMs::new(100_000_000);
        prepared.append_destination_setouts(&[late]).unwrap();
        let last = prepared
            .source
            .options
            .switches
            .iter()
            .map(|cut| cut.at)
            .max()
            .unwrap();
        let one = request(&prepared, 1);
        let two = request(&prepared, 2);
        let before = prepared.full.script_digest();
        let mut invalid = two;
        invalid.at = prepared.source.topology.yard;
        assert!(
            prepared
                .append_destination_setouts(&[one, invalid])
                .is_err()
        );
        assert_eq!(prepared.full.script_digest(), before);
        assert!(prepared.append_destination_setouts(&[one, one]).is_err());
        assert_eq!(prepared.full.script_digest(), before);
        let full = prepared.append_destination_setouts(&[one]).unwrap();
        let cut = full
            .committed_switches()
            .find(|cut| cut.work.set_out.contains(&one.car))
            .unwrap();
        assert_eq!(
            cut.committed_by.t,
            last.checked_add(DurationMs::new(1)).unwrap()
        );
        let count = prepared.source.options.switches.len();
        let reused = prepared.append_destination_setouts(&[one]).unwrap();
        assert_eq!(reused.script_digest(), full.script_digest());
        assert_eq!(prepared.source.options.switches.len(), count);
        let mut zero = two;
        zero.delay = DurationMs::ZERO;
        assert!(prepared.append_destination_setouts(&[zero]).is_err());
        let mut foreign = one;
        foreign.custodian = RailroadId::new_checked(one.custodian.get() + 1);
        assert!(prepared.append_destination_setouts(&[foreign]).is_err());
        assert_eq!(prepared.full.script_digest(), full.script_digest());
        eprintln!(
            "destination setouts: late existing cut causes a truthful one-tick append delay; failed batches are atomic; matching existing setout reused; zero delay and foreign custody refused"
        );
    }

    #[test]
    fn destination_setout_cannot_reuse_a_cut_before_required_handling() {
        let mut prepared = prepared();
        let request = request(&prepared, 1);
        let arrival = prepared
            .full
            .arrivals()
            .find(|row| row.car == request.car)
            .unwrap();
        let mut options = prepared.source.options.clone();
        options.switches.push(ScheduledSwitch {
            at: arrival
                .committed_by
                .t
                .checked_add(DurationMs::new(1))
                .unwrap(),
            work: SwitchWork {
                train: request.train,
                after: None,
                set_out: vec![request.car],
                pick_up: Vec::new(),
                custodian: request.custodian,
            },
        });
        let mut full =
            MovementReplay::with_options(prepared.source.script.clone(), options.clone()).unwrap();
        full.run(u64::MAX).unwrap();
        let mut work =
            TerminalReplay::new(&full, prepared.terminals.clone(), prepared.jobs.clone()).unwrap();
        work.run(u64::MAX).unwrap();
        prepared.source.options = options;
        prepared.full = full;
        prepared.work = work;
        let before = prepared.full.script_digest();
        let error = prepared
            .append_destination_setouts(&[request])
            .err()
            .unwrap();
        assert!(error.contains("precedes handling"), "{error}");
        assert_eq!(prepared.full.script_digest(), before);
        eprintln!(
            "destination setout: a real but premature source setout cannot bypass required terminal handling"
        );
    }
}
