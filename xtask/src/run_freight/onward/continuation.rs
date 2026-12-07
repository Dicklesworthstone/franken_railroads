//! Authenticate the next leg from actual carriage and completed terminal work.
use super::*;
use frr_kernel::{
    movement::connection::{ConnectionInput, bind_connection},
    terminal::TerminalReplay,
};

/// Fix every auxiliary row's identity before the first replay. The kernel
/// derives targets from sorted row positions, so adding a lower-numbered
/// service later would otherwise rewrite already consumed event keys.
/// Booked rows declare no readiness; actual carriage and work supply it below.
pub(super) fn seed(
    journey: &journey::Journey,
    input: &mut BoardingInput,
    dated: &DatedGraph,
) -> Result<(), String> {
    for next in &journey.continuations {
        let movement = next
            .trip
            .witnesses
            .get(next.leg)
            .and_then(|witness| dated.movements.get(witness.movement))
            .ok_or("onward continuation is missing its checked dated movement")?;
        let boarding = Boarding {
            run: movement.board.run(),
            stop: movement.board.stop(),
            block: movement.block,
        };
        let car = next.trip.trip.car;
        if let Some(row) = input.rows.iter_mut().find(|row| row.boarding() == boarding) {
            if row.stop != movement.board
                || row.superseded_at.is_some()
                || row.cars.contains(&car)
            {
                return Err("conflicting predeclared onward continuation boarding rows".into());
            }
            row.cars.push(car);
        } else {
            input.rows.push(BoardingRow {
                stop: movement.board.clone(),
                block: movement.block,
                cars: vec![car],
                superseded_at: None,
            });
        }
    }
    Ok(())
}

/// Add only legs whose immediate predecessor was actually carried to this
/// terminal. A missed predecessor leaves the car in its existing custody and
/// creates no invented arrival, handling job or later boarding readiness.
pub(super) fn prepare(
    layer: usize,
    journey: &journey::Journey,
    physical: &physical::Prepared,
    source: &MovementReplay,
    work: &TerminalReplay,
    original: &BoardingReplay,
    auxiliary: &BoardingReplay,
    selections: &mut Vec<Selection>,
    input: &mut BoardingInput,
    causes: &mut Vec<ReadinessCause>,
    dated: &DatedGraph,
) -> Result<Vec<(usize, EntityKey)>, String> {
    let mut requests = Vec::new();
    for next in journey
        .continuations
        .iter()
        .filter(|row| row.layer == layer)
    {
        let Some(previous) = selections.iter().find(|row| {
            row.trip.receipt.itinerary == next.trip.receipt.itinerary
                && row.leg + 1 == next.leg
                && row.service.train == next.inbound
        }) else {
            continue;
        };
        let observed = observe_execution(
            source,
            if previous.recovery {
                auxiliary
            } else {
                original
            },
            ExecutionInput {
                epoch: source.epoch().id(),
                service: previous.service,
                yards: &physical.yards,
                trip: &previous.trip.trip,
                witnesses: &previous.trip.witnesses,
                movements: &dated.movements,
                leg: previous.leg,
                activated_at: previous.activated,
            },
        )
        .map_err(|e| format!("onward predecessor execution: {e}"))?;
        if observed.connection.is_none() || observed.arrival.is_none() {
            continue;
        }
        let car = next.trip.trip.car;
        let connection = bind_connection(
            source,
            ConnectionInput {
                epoch: source.epoch().id(),
                service: previous.service,
                yards: &physical.yards,
                trip: &next.trip.trip,
                witnesses: &next.trip.witnesses,
                movements: &dated.movements,
                transfers: &dated.transfers,
                leg: next.leg,
            },
        )
        .map_err(|e| format!("onward continuation connection: {e:?}"))?
        .ok_or("onward continuation has no committed inbound arrival")?;
        let completion = work.completion(car, next.inbound).ok_or_else(|| {
            format!(
                "onward continuation car {} has no declared completed terminal job after train {}",
                car.serial(),
                next.inbound.serial()
            )
        })?;
        let readiness = connection
            .readiness(completion.ready_at(), ReadinessOrder::BeforeClose)
            .map_err(|e| format!("onward continuation readiness: {e:?}"))?;
        let movement = &dated.movements[next.trip.witnesses[next.leg].movement];
        let boarding = Boarding {
            run: movement.board.run(),
            stop: movement.board.stop(),
            block: movement.block,
        };
        let row = input
            .rows
            .iter()
            .find(|row| row.boarding() == boarding)
            .ok_or("onward continuation boarding was not predeclared")?;
        if row.stop != movement.board
            || row.superseded_at.is_some()
            || !row.cars.contains(&car)
        {
            return Err("onward continuation differs from its predeclared boarding".into());
        }
        if input
            .readiness
            .iter()
            .any(|ready| ready.boarding == boarding && ready.car == car)
        {
            return Err("onward continuation already has authenticated readiness".into());
        }
        input.readiness.push(ScheduledReadiness {
            boarding,
            car,
            at: readiness.at.max(tick_after(next.activated)?),
            order: ReadinessOrder::BeforeClose,
        });
        causes.push(ReadinessCause {
            boarding,
            car,
            committed_by: completion.completed,
        });
        let index = selections.len();
        selections.push(Selection {
            trip: next.trip.clone(),
            leg: next.leg,
            service: next.service,
            activated: next.activated,
            recovery: true,
            observable_from: observed
                .arrival
                .expect("checked committed predecessor arrival")
                .committed_by
                .t
                .max(next.activated),
        });
        requests.push((index, next.inbound));
    }
    Ok(requests)
}

pub(super) fn preserve_boarding(
    previous: &BoardingReplay,
    next: &BoardingReplay,
    used: &[(Boarding, EntityKey)],
) -> Result<(), String> {
    // Unconsumed future rows can gain their first real readiness and change a
    // provisional miss. Every outcome already used for dispatch is immutable.
    for &(boarding, car) in used {
        let outcome = previous
            .outcomes()
            .iter()
            .find(|row| row.boarding == boarding && row.car == car)
            .ok_or("consumed onward boarding is absent from the previous replay")?;
        if next
            .outcomes()
            .iter()
            .find(|row| row.boarding == boarding && row.car == car)
            != Some(outcome)
        {
            return Err("onward continuation changed an earlier boarding outcome".into());
        }
        if next.ready_event(boarding, car) != previous.ready_event(boarding, car) {
            return Err("onward continuation changed an earlier readiness event".into());
        }
    }
    Ok(())
}
