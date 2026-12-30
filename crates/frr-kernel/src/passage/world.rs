//! Normalize the side tables once and derive requests from the physical
//! replay's committed prefix. Planned times alone never mint an arrival.
use super::{CODEC, Duty, ExoEvent, NodeRef, RailEvent, TrainEvent, TrainKey, activity::duties};
use crate::{
    EntityKey, EventKey, KernelFault, Phase, Tick,
    frontier::FrontierLimits,
    movement::{MovementReplay, MovementStage, TrainRun},
    scheduler::{Payload, Request, SchedulerConfig},
};
use frr_core::{
    ContentHash,
    key::{InfraChangeId, UnitId},
    money::Jurisdiction,
    service::{BorderCrossingId, BorderInput, BorderInputBody},
};
use std::collections::{BTreeMap, BTreeSet};

pub const TABLE_VERSION: u16 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Crossing {
    pub crossing: BorderCrossingId,
    pub unit: UnitId,
    pub from: NodeRef,
    pub to: NodeRef,
    pub leaving: Jurisdiction,
    pub entering: Jurisdiction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Visit {
    pub physical: EventKey,
    pub step: u32,
    pub route: Crossing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InfraChange {
    pub id: InfraChangeId,
    pub train: TrainKey,
    pub unit: UnitId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Delivery {
    pub at: Tick,
    pub target: EntityKey,
    pub event: ExoEvent,
}

/// Authored document indices refer to this input's 'border' vector. Binding
/// replaces them by content order before constructing requests or hashing.
#[derive(Clone, Debug)]
pub struct Manifest {
    pub version: u16,
    pub scenario: EntityKey,
    pub limits: FrontierLimits,
    pub crossings: Vec<Crossing>,
    pub duties: Vec<Duty>,
    pub changes: Vec<InfraChange>,
    pub weather_cells: Vec<u32>,
    pub border: Vec<BorderInput>,
    pub deliveries: Vec<Delivery>,
}

#[derive(Clone, Debug)]
pub(super) struct Input {
    pub request: Request<RailEvent>,
    pub physical: Option<EventKey>,
}

/// A sealed adapter world. Creating another replay of it cannot inject new
/// movement keys, change the document order or alter a roster at restore.
#[derive(Clone, Debug)]
pub struct PassageWorld {
    pub(super) config: SchedulerConfig,
    pub(super) scenario: EntityKey,
    pub(super) inputs: Vec<Input>,
    pub(super) visits: BTreeMap<(EntityKey, Tick), Visit>,
    pub(super) changes: BTreeMap<InfraChangeId, InfraChange>,
    pub(super) duties: BTreeMap<EntityKey, Duty>,
    pub(super) trains: BTreeSet<EntityKey>,
    border: Vec<BorderInput>,
    binding: Vec<u8>,
}

pub(super) fn bytes<T: serde::Serialize>(value: &T) -> Result<Vec<u8>, KernelFault> {
    serde_json::to_vec(value).map_err(|_| KernelFault::InvalidInput("passage record encoding"))
}

type Direction = (UnitId, NodeRef, NodeRef);

fn directions(
    replay: &MovementReplay,
    rows: Vec<Crossing>,
) -> Result<BTreeMap<Direction, Crossing>, KernelFault> {
    let mut routes = BTreeMap::new();
    let mut ids = BTreeMap::new();
    let resources: BTreeMap<_, _> = replay
        .track_resources()
        .iter()
        .map(|r| (r.unit, r))
        .collect();
    for c in rows {
        let r = resources
            .get(&c.unit)
            .ok_or(KernelFault::InvalidInput("unknown crossing unit"))?;
        if c.leaving == c.entering
            || !((r.from == c.from && r.to == c.to) || (r.from == c.to && r.to == c.from))
            || routes.insert((c.unit, c.from, c.to), c).is_some()
        {
            return Err(KernelFault::InvalidInput("ambiguous crossing direction"));
        }
        if let Some(other) = ids.insert(c.crossing, c)
            && (other.unit != c.unit
                || other.from != c.to
                || other.to != c.from
                || other.entering != c.leaving
                || other.leaving != c.entering)
        {
            return Err(KernelFault::InvalidInput("crossing identity reused"));
        }
    }
    Ok(routes)
}

#[derive(Default)]
struct Prefix {
    rows: Vec<Input>,
    visits: BTreeMap<(EntityKey, Tick), Visit>,
    last_motion: BTreeMap<EntityKey, Tick>,
}

fn movements(
    replay: &MovementReplay,
    runs: &BTreeMap<EntityKey, &TrainRun>,
    routes: &BTreeMap<Direction, Crossing>,
) -> Result<Prefix, KernelFault> {
    let mut prefix = Prefix::default();
    for (physical, event) in replay.observations() {
        let train = TrainKey::try_from(event.train)?;
        let step = runs
            .get(&event.train)
            .and_then(|r| r.steps.get(event.step as usize))
            .ok_or(KernelFault::InvalidInput("unresolved movement"))?;
        if event.unit != step.unit
            || physical.target != event.train
            || physical.origin != event.train
        {
            return Err(KernelFault::InvalidInput("foreign movement"));
        }
        let mut push = |payload| {
            prefix.rows.push(Input {
                request: Request {
                    at: physical.t,
                    phase: physical.phase,
                    target: event.train,
                    payload: RailEvent::Train(payload),
                },
                physical: Some(physical),
            })
        };
        let unit = event.unit;
        match event.stage {
            MovementStage::Enter => {
                if event.step == 0 {
                    push(TrainEvent::Depart { train });
                }
                push(TrainEvent::EnterUnit { train, unit });
            }
            MovementStage::HeadExit => {
                if let Some(&route) = routes.get(&(unit, step.from, step.to)) {
                    let visit = Visit {
                        physical,
                        step: event.step,
                        route,
                    };
                    if prefix
                        .visits
                        .insert((event.train, physical.t), visit)
                        .is_some()
                    {
                        return Err(KernelFault::InvalidInput("ambiguous physical passage"));
                    }
                }
                push(TrainEvent::Arrive { train, at: step.to });
            }
            MovementStage::RearClear => push(TrainEvent::ClearUnit { train, unit }),
        }
        prefix.last_motion.insert(event.train, physical.t);
    }
    Ok(prefix)
}

fn documents(
    replay: &MovementReplay,
    routes: &BTreeMap<Direction, Crossing>,
    rows: Vec<BorderInput>,
) -> Result<(Vec<BorderInput>, Vec<u32>), KernelFault> {
    // Yard work can change the roster after arrival. A physical report
    // must name cars that departed on this run, even if they have since
    // been set out. Ordinary filings do not require a departure.
    let aboard = std::cell::LazyCell::new(|| {
        replay
            .departures()
            .map(|d| (d.train, d.car))
            .collect::<BTreeSet<_>>()
    });
    let mut sorted = BTreeMap::new();
    let mut anchors = BTreeMap::new();
    let mut order = Vec::with_capacity(rows.len());
    for row in rows {
        let body_cars = match &row.body {
            BorderInputBody::PhysicalArrival {
                train,
                crossing,
                cars,
            } => {
                if !replay.planned_runs().iter().any(|r| {
                    r.train == *train
                        && r.steps.iter().any(|s| {
                            routes
                                .get(&(s.unit, s.from, s.to))
                                .is_some_and(|c| c.crossing == *crossing)
                        })
                }) {
                    return Err(KernelFault::InvalidInput("foreign border arrival"));
                }
                if cars.iter().any(|&car| !aboard.contains(&(*train, car))) {
                    return Err(KernelFault::InvalidInput("foreign arrival car"));
                }
                Some(cars)
            }
            BorderInputBody::FilingReceived { cars, .. }
            | BorderInputBody::Disposition { cars, .. } => Some(cars),
            BorderInputBody::FiscalDocument { .. } => None,
        };
        if let Some(list) = body_cars {
            let mut seen = BTreeSet::new();
            if list.is_empty()
                || list
                    .iter()
                    .any(|car| replay.roster().location(*car).is_none() || !seen.insert(*car))
            {
                return Err(KernelFault::InvalidInput("border document cars"));
            }
        }
        let raw = row.to_bytes();
        if anchors
            .insert((row.anchor.id, row.anchor.version), raw.clone())
            .is_some_and(|known| known != raw)
        {
            return Err(KernelFault::InvalidInput(
                "conflicting border delivery anchor",
            ));
        }
        order.push(raw.clone());
        sorted.insert(raw, row);
    }
    let index = sorted
        .keys()
        .enumerate()
        .map(|(i, key)| {
            u32::try_from(i)
                .map(|n| (key, n))
                .map_err(|_| KernelFault::CapacityExceeded)
        })
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    let remap = order.iter().map(|key| index[key]).collect();
    Ok((sorted.into_values().collect(), remap))
}

impl PassageWorld {
    pub fn bind(replay: &MovementReplay, manifest: Manifest) -> Result<Self, KernelFault> {
        let Manifest {
            version,
            scenario,
            limits,
            crossings,
            duties: jobs,
            changes: losses,
            weather_cells,
            border,
            deliveries,
        } = manifest;
        if version != TABLE_VERSION || scenario.kind().code() != 1 {
            return Err(KernelFault::InvalidInput(
                "passage table version or scenario",
            ));
        }
        let runs: BTreeMap<_, _> = replay.planned_runs().iter().map(|r| (r.train, r)).collect();
        let trains = runs.keys().copied().collect();
        let routes = directions(replay, crossings)?;
        let mut prefix = movements(replay, &runs, &routes)?;
        let duties = duties(jobs, &trains, &prefix.visits)?;
        let employees: BTreeSet<_> = duties
            .values()
            .flat_map(|d| {
                std::iter::once(d.open.facts.employee)
                    .chain(d.reliefs.iter().map(|r| r.incoming.employee))
            })
            .collect();
        let mut changes = BTreeMap::new();
        for loss in losses {
            if !runs
                .get(&loss.train.key())
                .is_some_and(|r| r.steps.iter().any(|s| s.unit == loss.unit))
                || changes.insert(loss.id, loss).is_some()
            {
                return Err(KernelFault::InvalidInput(
                    "unknown or duplicate infrastructure change",
                ));
            }
        }
        let weather: BTreeSet<_> = weather_cells.into_iter().collect();
        let (border, remap) = documents(replay, &routes, border)?;
        let mut delivered = BTreeSet::new();
        let mut seen = BTreeSet::new();
        for Delivery {
            at,
            target,
            mut event,
        } in deliveries
        {
            let valid = match &mut event {
                ExoEvent::Infra { change } => {
                    changes.get(change).is_some_and(|c| c.train.key() == target)
                }
                ExoEvent::Weather { cell } => target == scenario && weather.contains(cell),
                ExoEvent::MarkOff { employee } => {
                    *employee == target && employees.contains(employee)
                }
                ExoEvent::Emergency { .. } => trains.contains(&target),
                ExoEvent::Border { input } => {
                    *input = *remap
                        .get(*input as usize)
                        .ok_or(KernelFault::InvalidInput("missing border input"))?;
                    let doc = &border[*input as usize];
                    target == scenario && doc.issued_at <= at
                }
            };
            if !valid {
                return Err(KernelFault::InvalidInput(
                    "wrong external target or delivery",
                ));
            }
            if matches!(event, ExoEvent::Emergency { .. } | ExoEvent::Infra { .. })
                && prefix.last_motion.get(&target).is_some_and(|t| *t >= at)
            {
                return Err(KernelFault::InvalidInput("movement conflicts with stop"));
            }
            let payload = RailEvent::Exogenous(event);
            // An identical transport retry has no new causal identity.
            if !seen.insert((at, target, payload.encode())) {
                continue;
            }
            if let ExoEvent::Border { input } = event
                && !delivered.insert(input)
            {
                return Err(KernelFault::InvalidInput("conflicting delivery time"));
            }
            prefix.rows.push(Input {
                request: Request {
                    at,
                    phase: Phase::Exogenous,
                    target,
                    payload,
                },
                physical: None,
            });
        }
        prefix.rows.sort_by_cached_key(|row| {
            let r = &row.request;
            (r.at, r.phase, r.target, row.physical, r.payload.encode())
        });

        // The movement checkpoint covers the precise committed prefix,
        // including the queue. Hash normalized typed rows, never pointer
        // order or a caller-supplied digest in place of the actual inputs.
        let directions: Vec<_> = routes
            .values()
            .map(|c| {
                (
                    c.crossing,
                    c.unit,
                    c.from.to_bytes(),
                    c.to.to_bytes(),
                    c.leaving,
                    c.entering,
                )
            })
            .collect();
        let changes_wire: Vec<_> = changes
            .values()
            .map(|c| (c.id, c.train.key(), c.unit))
            .collect();
        let deliveries: Vec<_> = prefix
            .rows
            .iter()
            .map(|row| {
                let r = &row.request;
                (r.at, r.phase, r.target, r.payload.encode(), row.physical)
            })
            .collect();
        let binding = bytes(&(
            "frr-kernel/passage",
            CODEC,
            version,
            scenario,
            replay.checkpoint().digest(),
            directions,
            duties.values().collect::<Vec<_>>(),
            changes_wire,
            weather,
            &border,
            deliveries,
        ))?;
        let config = SchedulerConfig::new(
            ContentHash::hash(&binding),
            replay.epoch(),
            limits,
            [(1, 1), (8, 1)],
        )?;
        Ok(Self {
            config,
            scenario,
            inputs: prefix.rows,
            visits: prefix.visits,
            changes,
            duties,
            trains,
            border,
            binding,
        })
    }

    pub fn config(&self) -> &SchedulerConfig {
        &self.config
    }
    pub fn binding_bytes(&self) -> &[u8] {
        &self.binding
    }
    pub fn document(&self, input: u32) -> Option<&BorderInput> {
        self.border.get(input as usize)
    }
}
