//! Bind booked connections to authored synthetic arrival and work-completion facts.
use super::*;
use frr_core::{key::EntityKindRegistry, quantity::DurationMs};
use frr_kernel::boarding::{
    BoardingInput, BoardingRow, ReadinessCause, ReadinessOrder, ScheduledReadiness,
};
use frr_plan::check::connections::Boarding;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Scenario {
    pub timetable: Timetable,
    pub capacities: Vec<Capacity>,
    #[serde(default)]
    pub batches: Vec<Batch>,
    pub commercial: Option<super::commercial::Program>,
    #[serde(skip)]
    pub resolved: Option<super::commercial::Resolved>,
    pub unloading: Option<super::unloading::Program>,
    pub returned: Option<super::returned::Program>,
    pub boardings: Vec<Execution>,
    #[serde(default)]
    pub physical: Option<super::physical::Scenario>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Batch {
    pub at_ms: i64,
    pub requests: Vec<Request>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    pub(super) priority: u32,
    pub(super) release: Release,
    pub(super) promised_delivery_ms: i64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Execution {
    car: u64,
    leg: usize,
    #[serde(default)]
    arrived_ms: Option<i64>,
    #[serde(default)]
    available_ms: Option<i64>,
    same_tick: EqualOrder,
    report_lag_ms: u64,
}
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum EqualOrder {
    BeforeClose,
    AfterClose,
}

#[derive(Clone, Copy)]
pub(super) struct Promise {
    pub shipment: u64,
    pub id: u64,
    pub due: i64,
}
pub(super) struct Attempt {
    pub car: EntityKey,
    pub boarding: Boarding,
    pub trip: CheckedTrip,
    pub leg: usize,
    pub arrived: Tick,
    /// None while actual interchange custody is still unavailable.
    pub ready: Option<Tick>,
    pub report_lag: DurationMs,
}
pub(super) struct Prepared {
    pub input: FreightInput,
    pub releases: Vec<ReleaseBatch>,
    pub promises: BTreeMap<EntityKey, Promise>,
    pub boarding: BoardingInput,
    pub attempts: Vec<Attempt>,
    /// Origin pickup and destination share a train. No transfer close or
    /// recovery report is generated for this trip.
    pub direct: Vec<(CheckedTrip, frr_kernel::movement::CarArrival)>,
    pub causes: Vec<ReadinessCause>,
}

struct ReleaseInputs {
    batches: Vec<ReleaseBatch>,
    times: BTreeMap<u64, (Tick, Tick)>,
    promises: BTreeMap<EntityKey, Promise>,
}

/// Both pickup admission and the live replay must dispatch exactly the same
/// release batches. In particular, same-tick requests compete together even
/// when they came from different authored or commercial rows.
fn release_inputs(rows: &[Batch]) -> Result<ReleaseInputs, String> {
    let mut batches = BTreeMap::<Tick, Vec<BookingRequest>>::new();
    let mut times = BTreeMap::new();
    let mut promises = BTreeMap::new();
    let mut promise_bindings = BTreeMap::new();
    for batch in rows {
        for request in &batch.requests {
            let release = request.release.car_facts()?;
            times.insert(
                release.car.serial(),
                (Tick::new(batch.at_ms), release.ready),
            );
            let promise = Promise {
                shipment: release.shipment.get(),
                id: release.promise.0,
                due: request.promised_delivery_ms,
            };
            if promises.insert(release.car, promise).is_some() {
                return Err(format!(
                    "car {} has multiple releases",
                    release.car.serial()
                ));
            }
            if let Some(old) = promise_bindings.insert(promise.id, (promise.shipment, promise.due))
                && old != (promise.shipment, promise.due)
            {
                return Err(format!("promise {} has conflicting terms", promise.id));
            }
            batches
                .entry(Tick::new(batch.at_ms))
                .or_default()
                .push(BookingRequest {
                    priority: request.priority,
                    release,
                });
        }
    }
    Ok(ReleaseInputs {
        batches: batches
            .into_iter()
            .map(|(at, requests)| ReleaseBatch { at, requests })
            .collect(),
        times,
        promises,
    })
}

/// Select pickup work from checked original bookings before building the
/// physical roster. Loaded cars denied space remain released at the shipper;
/// an empty allocation or loading completion alone cannot put them on a train.
fn booked_pool_cars(
    timetable: &Timetable,
    capacities: &[Capacity],
    batches: &[Batch],
    released: &BTreeMap<u64, Tick>,
    digest: Digest,
) -> Result<BTreeSet<u64>, String> {
    let (plan, dated) = timetable.expand()?;
    let capacities = capacity_table(timetable, &dated, capacities)?;
    let mut preview = FreightBook::new(
        plan,
        EvidenceCutId::from_digest(digest),
        dated.movements,
        dated.transfers,
        capacities.issued,
    )
    .map_err(|e| format!("booking inputs: {e:?}"))?;
    let mut booked = BTreeSet::new();
    for batch in release_inputs(batches)?.batches {
        let decisions = preview
            .dispatch(&batch.requests, batch.at)
            .map_err(|e| format!("dispatch at {:?}: {e:?}", batch.at))?;
        for decision in decisions.bookings {
            let car = decision.request.release.car.serial();
            if released.contains_key(&car) && matches!(decision.outcome, BookingOutcome::Booked(_))
            {
                booked.insert(car);
            }
        }
    }
    Ok(booked)
}

impl Scenario {
    pub(super) fn parse(bytes: &[u8]) -> Result<Self, String> {
        let mut input: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if input.returned.is_some()
            && (input.commercial.is_none() || input.unloading.is_none() || input.physical.is_none())
        {
            return Err(
                "returned stock requires commercial, physical and unloading execution".into(),
            );
        }
        if let Some(program) = &mut input.commercial {
            let resolved = program.resolve(
                input.timetable.epoch(),
                &mut input.batches,
                input.physical.as_ref(),
                input.returned.as_ref(),
            )?;
            if let Some(supply) = &program.supply {
                let physical = input
                    .physical
                    .as_mut()
                    .ok_or("optimized supply requires a physical freight scenario")?;
                if input
                    .boardings
                    .iter()
                    .any(|row| resolved.pool.contains(&row.car))
                {
                    return Err("authored boarding reuses a reserved pool car".into());
                }
                let booked = booked_pool_cars(
                    &input.timetable,
                    &input.capacities,
                    &input.batches,
                    &resolved.releases,
                    Digest::hash(bytes),
                )?;
                physical.load_from_pool(
                    &resolved.pool,
                    &resolved.releases,
                    &booked,
                    &supply.train,
                    supply.handling_ms,
                )?;
                if let Some(empty) = &resolved.empty_resources {
                    physical.continue_empty_resources(empty);
                }
                for car in booked {
                    input.boardings.push(Execution {
                        car,
                        leg: 1,
                        arrived_ms: None,
                        available_ms: None,
                        same_tick: EqualOrder::BeforeClose,
                        report_lag_ms: supply.report_lag_ms,
                    });
                }
            }
            input.resolved = Some(resolved);
        }
        Ok(input)
    }

    pub(super) fn demand(&self) -> Result<BTreeMap<EntityKey, super::compare::Demand>, String> {
        let mut cars = BTreeMap::new();
        for batch in &self.batches {
            for request in &batch.requests {
                let release = request.release.car_facts()?;
                let demand = super::compare::Demand {
                    released: batch.at_ms,
                    priority: request.priority,
                    shipment: release.shipment.get(),
                    promise: release.promise.0,
                    origin: release.origin,
                    destination: release.destination,
                    ready: release.ready,
                    deadline: request.promised_delivery_ms,
                };
                if cars.insert(release.car, demand).is_some() {
                    return Err(format!(
                        "car {} has multiple releases",
                        release.car.serial()
                    ));
                }
            }
        }
        Ok(cars)
    }

    pub(super) fn prepare(
        &self,
        digest: Digest,
        plan: frr_plan::schema::PlanVersionRef,
        dated: &DatedGraph,
        capacities: &CapacityTable<'_>,
        physical: Option<&super::physical::Prepared>,
    ) -> Result<Prepared, String> {
        if let Some(cleared) = self.resolved.as_ref().and_then(|r| r.empty_supply_until) {
            self.physical
                .as_ref()
                .ok_or("physical empty supply has no loaded phase")?
                .check_empty_supply_boundary(cleared, dated)?;
        }
        let ReleaseInputs {
            batches: releases,
            times: release_times,
            promises,
        } = release_inputs(&self.batches)?;
        // Compile only through the last observed release. A later batch
        // cannot compete retroactively with an earlier booking. Reports
        // delivered between batches are checked against the live replay.
        let last = self
            .boardings
            .iter()
            .filter_map(|e| release_times.get(&e.car))
            .map(|&(at, _)| at)
            .max();
        // A complete supply shortfall or loaded stock awaiting train space is
        // a valid commercial outcome, without manufacturing a boarding.
        if last.is_none()
            && !(self.boardings.is_empty()
                && self.commercial.as_ref().is_some_and(|p| p.supply.is_some()))
        {
            return Err("at least one observed connection needs a released car".into());
        }
        let input = FreightInput {
            plan,
            cut: EvidenceCutId::from_digest(digest),
            movements: dated.movements.clone(),
            transfers: dated.transfers.clone(),
            capacities: capacities.issued.clone(),
        };
        let mut preview = FreightBook::new(
            plan,
            input.cut,
            input.movements.clone(),
            input.transfers.clone(),
            input.capacities.clone(),
        )
        .map_err(|e| format!("booking inputs: {e:?}"))?;
        for batch in releases.iter().take_while(|b| Some(b.at) <= last) {
            preview
                .dispatch(&batch.requests, batch.at)
                .map_err(|e| format!("dispatch at {:?}: {e:?}", batch.at))?;
        }
        let kind = EntityKindRegistry::built_in()
            .and_then(|r| r.kind(3))
            .map_err(|e| e.to_string())?;
        let mut seen = BTreeSet::new();
        let mut rows: Vec<BoardingRow> = Vec::new();
        let mut readiness = Vec::new();
        let mut attempts = Vec::new();
        let mut direct = Vec::new();
        let mut causes = Vec::new();
        for event in &self.boardings {
            let car = EntityKey::new_checked(kind, event.car).map_err(|e| e.to_string())?;
            if !seen.insert(car) {
                return Err(format!(
                    "car {} has more than one observed connection",
                    event.car
                ));
            }
            let trip = preview
                .active(car)
                .ok_or_else(|| {
                    format!(
                        "car {} must have a booked itinerary in its release batch",
                        event.car
                    )
                })?
                .clone();
            if let Some(at) = self
                .resolved
                .as_ref()
                .and_then(|r| r.releases.get(&event.car))
                && let Some(arrival) = physical
                    .ok_or("pool car has no physical source")?
                    .check_loaded_departure(car, *at, &trip, dated)?
            {
                direct.push((trip, arrival));
                continue;
            }
            let leg = trip
                .trip
                .legs
                .get(event.leg)
                .ok_or_else(|| format!("car {} has no booked leg {}", event.car, event.leg))?;
            let witness = trip.witnesses[event.leg];
            let movement = &dated.movements[witness.movement];
            let (arrived, available, cause) = match physical {
                Some(source) => {
                    if event.arrived_ms.is_some() || event.available_ms.is_some() {
                        return Err(
                            "physical boardings cannot override arrival or work completion times"
                                .into(),
                        );
                    }
                    let (arrived, available) = source.readiness(&trip, event.leg, dated)?;
                    (
                        arrived,
                        available.map(|row| row.0),
                        available.map(|row| row.1),
                    )
                }
                None => (
                    Tick::new(
                        event
                            .arrived_ms
                            .ok_or("authored boarding requires arrived_ms")?,
                    ),
                    Some(Tick::new(
                        event
                            .available_ms
                            .ok_or("authored boarding requires available_ms")?,
                    )),
                    None,
                ),
            };
            if available.is_some_and(|available| available < arrived) {
                return Err(format!("car {} is available before it arrives", event.car));
            }
            if event.leg > 0 && arrived < trip.trip.legs[event.leg - 1].planned_depart {
                return Err(format!(
                    "car {} arrives before its inbound departure",
                    event.car
                ));
            }
            // Use the same admitted transfer standard and carrier handoff as
            // the itinerary checker; a caller cannot omit inspection time.
            let ready = available
                .map(|mut ready| -> Result<Tick, String> {
                    if event.leg == 0 {
                        let (at, available) = release_times[&event.car];
                        ready = ready.max(available).max(at);
                    }
                    if let Some(index) = witness.transfer {
                        let transfer = &dated.transfers[index];
                        ready = ready.max(
                            arrived
                                .checked_add(transfer.standard)
                                .map_err(|e| e.to_string())?,
                        );
                        if let Some(handoff) = transfer.handoff {
                            ready = ready.max(handoff.eligible_at);
                        }
                    }
                    Ok(ready)
                })
                .transpose()?;
            let boarding = Boarding {
                run: leg.run,
                stop: leg.board_at_stop,
                block: leg.block,
            };
            if let Some(committed_by) = cause {
                causes.push(ReadinessCause {
                    boarding,
                    car,
                    committed_by,
                });
            }
            if let Some(row) = rows.iter_mut().find(|r| {
                r.stop.run() == boarding.run
                    && r.stop.stop() == boarding.stop
                    && r.block == boarding.block
            }) {
                if row.stop != movement.board {
                    return Err("inconsistent dated boarding rows".into());
                }
                row.cars.push(car);
            } else {
                rows.push(BoardingRow {
                    stop: movement.board.clone(),
                    block: leg.block,
                    cars: vec![car],
                    superseded_at: None,
                });
            }
            if let Some(ready) = ready {
                readiness.push(ScheduledReadiness {
                    boarding,
                    car,
                    at: ready,
                    order: match event.same_tick {
                        EqualOrder::BeforeClose => ReadinessOrder::BeforeClose,
                        EqualOrder::AfterClose => ReadinessOrder::AfterClose,
                    },
                });
            }
            attempts.push(Attempt {
                car,
                boarding,
                trip,
                leg: event.leg,
                arrived,
                ready,
                report_lag: DurationMs::new(event.report_lag_ms),
            });
        }
        attempts.sort_by_key(|a| a.car);
        Ok(Prepared {
            input,
            releases,
            promises,
            attempts,
            direct,
            causes,
            boarding: BoardingInput {
                input: digest,
                epoch: self.timetable.epoch(),
                rows,
                readiness,
            },
        })
    }
}

/// Compare original bookings, even after a car has been rebooked. Current
/// active trips alone cannot establish which connection was first attempted.
pub(super) fn check_observed_bookings(
    attempts: &[Attempt],
    direct: &[(CheckedTrip, frr_kernel::movement::CarArrival)],
    session: &FreightSession,
    until: Tick,
) -> Result<(), String> {
    let mut expected: BTreeMap<_, _> = attempts
        .iter()
        .map(|a| &a.trip)
        .chain(direct.iter().map(|(trip, _)| trip))
        .filter(|trip| trip.trip.built_at <= until)
        .map(|trip| (trip.trip.car, trip))
        .collect();
    for decision in session.decisions() {
        let SessionDecision::Release { plan, .. } = decision else {
            continue;
        };
        for row in &plan.bookings {
            let car = row.request.release.car;
            let Some(original) = expected.remove(&car) else {
                continue;
            };
            if !matches!(&row.outcome, BookingOutcome::Booked(t)
                if t.trip == original.trip && t.receipt == original.receipt)
            {
                return Err(format!(
                    "car {} observed connection no longer matches its release booking",
                    car.serial()
                ));
            }
        }
    }
    if !expected.is_empty() {
        return Err("observed connection is missing a release decision".into());
    }
    Ok(())
}
