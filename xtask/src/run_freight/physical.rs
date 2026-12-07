//! Execute the physical source and finite terminal handling model in the
//! timetable's clock. Only committed prefixes enter the observer report.
use super::*;
use crate::run_physical::source;
use frr_core::{
    key::{EntityKindRegistry, EventKey, YardId},
    quantity::DurationMs,
    service::ServiceRun,
    time::ScenarioEpoch,
};
use frr_kernel::{
    boarding::ReadinessOrder,
    movement::{
        MovementReplay, ReplayGuards,
        connection::{ConnectionInput, TrainServiceBinding, YardAnchorBinding, bind_connection},
    },
    terminal::{TerminalJob, TerminalReplay, TerminalSpec},
};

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
    #[serde(default)]
    equipment: Option<Value>,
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
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    car: u64,
    train: Direction,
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
    terminals: Vec<TerminalSpec>,
    jobs: Vec<TerminalJob>,
    pub(super) yards: Vec<YardAnchorBinding>,
    pub(super) bindings: BTreeMap<(ServiceRun, u16, u16), TrainServiceBinding>,
    pub(super) onward: Vec<super::onward::Service>,
    pub(super) crew: Option<Value>,
    pub(super) power: Option<Value>,
    pub(super) equipment: Option<Value>,
    guards: ReplayGuards,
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
}

impl Scenario {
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

    pub(super) fn prepare(
        &self,
        epoch: ScenarioEpoch,
        dated: &DatedGraph,
        digest: Digest,
    ) -> Result<Prepared, String> {
        let bytes = serde_json::to_vec(&self.freight).map_err(|e| e.to_string())?;
        let mut source = source::freight(&self.card, self.seed, &bytes, epoch)?;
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
        let jobs = self
            .jobs
            .iter()
            .map(|row| {
                Ok(TerminalJob {
                    car: key(3, row.car)?,
                    train: row.train.train()?,
                    yard: YardId::new(row.yard),
                    duration: DurationMs::new(row.duration_ms),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        // The private compiler resolves movement and handling facts first.
        // Actual roster eligibility is enforced only on the observed prefix.
        let power = if self.onward.is_empty() {
            self.power
                .as_ref()
                .map(|card| {
                    super::power::bind(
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
                    )
                })
                .transpose()?
        } else {
            None
        };
        let guards = ReplayGuards {
            crews: if self.onward.is_empty() {
                self.crew
                    .as_ref()
                    .map(|card| {
                        super::crews::bind(
                            card,
                            &source.script,
                            &yards,
                            &source.requested_departures,
                            digest,
                        )
                    })
                    .transpose()?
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
        Ok(Prepared {
            source,
            full,
            work,
            terminals,
            jobs,
            yards,
            bindings,
            onward: self.onward.clone(),
            crew: self.crew.clone(),
            power: self.power.clone(),
            equipment: self.equipment.clone(),
            guards,
        })
    }
}

impl Prepared {
    pub(super) fn readiness(
        &self,
        trip: &CheckedTrip,
        leg: usize,
        dated: &DatedGraph,
    ) -> Result<(Tick, Tick, EventKey), String> {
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
        Ok((
            connection.arrival().committed_by.t,
            ready.at,
            completion.completed,
        ))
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
        let mut movement = match saved {
            Some(saved) => MovementReplay::restore_with_guards(
                self.source.script.clone(),
                self.source.options.clone(),
                self.guards.clone(),
                &saved.movement,
                saved.movement_digest,
            ),
            None => MovementReplay::with_guards(
                self.source.script.clone(),
                self.source.options.clone(),
                self.guards.clone(),
            ),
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
            .run_until(until, u64::MAX)
            .map_err(|e| format!("physical execution: {e}"))?;
        let terminal_report = terminal
            .run_until(until, u64::MAX)
            .map_err(|e| format!("terminal execution: {e:?}"))?;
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
        if let Some(plan) = &self.guards.crews {
            report["crews"] =
                super::crews::report(&movement, plan, &self.source.requested_departures, until)?;
        }
        if let Some(plan) = &self.guards.power {
            report["power"] = super::power::report(&movement, plan, until)?;
        }
        if let Some(plan) = &self.guards.equipment {
            report["equipment"] = super::equipment::report(&movement, plan, until);
        }
        Ok(View {
            saved,
            report,
            pending: movement_report.pending + terminal_report.pending,
        })
    }
}
