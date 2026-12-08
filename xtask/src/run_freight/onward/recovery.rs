//! Resolve delivered misses without rewriting any already resolved decision.
//! The finite report schedule is private compilation input; the public session
//! still advances only to its requested observation horizon.
use super::*;

fn same_trip(left: &CheckedTrip, right: &CheckedTrip) -> bool {
    left.trip == right.trip
        && left.receipt == right.receipt
        && left.witnesses.len() == right.witnesses.len()
        && left.witnesses.iter().zip(&right.witnesses).all(|(a, b)| {
            (a.movement, a.transfer, a.carry, a.same_tick)
                == (b.movement, b.transfer, b.carry, b.same_tick)
        })
}

fn same_booking(left: &BookingOutcome, right: &BookingOutcome) -> bool {
    match (left, right) {
        (BookingOutcome::Booked(a), BookingOutcome::Booked(b)) => same_trip(a, b),
        (
            BookingOutcome::NoItinerary {
                first_gap: a,
                reachable_movements: ac,
            },
            BookingOutcome::NoItinerary {
                first_gap: b,
                reachable_movements: bc,
            },
        ) => a == b && ac == bc,
        (BookingOutcome::Capacity { section: a }, BookingOutcome::Capacity { section: b }) => {
            a == b
        }
        _ => false,
    }
}

fn same_decision(left: &SessionDecision, right: &SessionDecision) -> bool {
    match (left, right) {
        (
            SessionDecision::Release { at: a, plan: ap },
            SessionDecision::Release { at: b, plan: bp },
        ) => {
            a == b
                && ap.utilization == bp.utilization
                && ap.bookings.len() == bp.bookings.len()
                && ap.bookings.iter().zip(&bp.bookings).all(|(x, y)| {
                    let (xr, yr) = (x.request.release, y.request.release);
                    x.request.priority == y.request.priority
                        && (
                            xr.car,
                            xr.shipment,
                            xr.origin,
                            xr.destination,
                            xr.ready,
                            xr.promise,
                        ) == (
                            yr.car,
                            yr.shipment,
                            yr.origin,
                            yr.destination,
                            yr.ready,
                            yr.promise,
                        )
                        && same_booking(&x.outcome, &y.outcome)
                })
        }
        (
            SessionDecision::Report {
                at: a,
                decision: ap,
            },
            SessionDecision::Report {
                at: b,
                decision: bp,
            },
        ) => {
            a == b
                && ap.report == bp.report
                && ap.repeated == bp.repeated
                && ap.blocked_space == bp.blocked_space
                && match (&ap.outcome, &bp.outcome) {
                    (
                        RecoveryOutcome::Replaced {
                            previous: av,
                            trip: at,
                            opening_transfer: ao,
                        },
                        RecoveryOutcome::Replaced {
                            previous: bv,
                            trip: bt,
                            opening_transfer: bo,
                        },
                    ) => av == bv && ao == bo && same_trip(at, bt),
                    (
                        RecoveryOutcome::Unchanged {
                            active: av,
                            reason: ar,
                        },
                        RecoveryOutcome::Unchanged {
                            active: bv,
                            reason: br,
                        },
                    ) => av == bv && same_booking(ar, br),
                    _ => false,
                }
        }
        _ => false,
    }
}

/// A newly discovered delivery may sort before an earlier compilation pass's
/// decisions. Replaying is permitted only if every old decision is identical,
/// including release bookings, reservation use and checked path witnesses.
pub(super) fn plan(
    initial: &input::Prepared,
    reports: &[MissReport],
    previous: Option<&FreightSession>,
) -> Result<FreightSession, String> {
    let mut next = FreightSession::new(
        initial.input.clone(),
        initial.releases.clone(),
        reports.to_vec(),
    )
    .map_err(|e| format!("onward delivered-report schedule: {e}"))?;
    next.advance_until(Tick::new(i64::MAX))
        .map_err(|e| format!("onward delivered-report planning: {e}"))?;
    if let Some(previous) = previous {
        for old in previous.decisions() {
            let matching = next.decisions().iter().find(|new| match (old, new) {
                (
                    SessionDecision::Release { at: a, .. },
                    SessionDecision::Release { at: b, .. },
                ) => a == b,
                (
                    SessionDecision::Report { decision: a, .. },
                    SessionDecision::Report { decision: b, .. },
                ) => a.report.id == b.report.id,
                _ => false,
            });
            if !matching.is_some_and(|new| same_decision(old, new)) {
                return Err(
                    "later miss report would change a previously resolved freight decision".into(),
                );
            }
        }
    }
    Ok(next)
}

/// Only actual selected attempts can generate reports. Predeclared alternative
/// rows without authenticated readiness are not observations of a missed trip.
pub(super) fn collect(
    replay: &BoardingReplay,
    attempts: &[Attempt],
    digest: Digest,
    reports: &mut Vec<MissReport>,
    consumed: &mut Vec<(Boarding, EntityKey)>,
) -> Result<bool, String> {
    let mut added = false;
    for attempt in attempts {
        let outcome = replay
            .outcomes()
            .iter()
            .find(|row| row.boarding == attempt.boarding && row.car == attempt.car)
            .ok_or("authenticated onward attempt has no committed boarding close")?;
        if outcome.disposition != BoardingDisposition::Missed {
            continue;
        }
        let Some(available) = attempt.ready else {
            // The car missed while still held by the delivering carrier.
            // A replacement cannot claim available custody before its cause.
            continue;
        };
        let ready = replay
            .ready_event(attempt.boarding, attempt.car)
            .ok_or("onward miss has no actual committed readiness")?;
        if ready.t != available {
            return Err("onward report readiness differs from its committed event".into());
        }
        let observed = outcome.close_event.t.max(ready.t);
        let delivered = observed
            .checked_add(attempt.report_lag)
            .map_err(|e| e.to_string())?;
        let mut identity = b"frr.run-freight/onward-boarding-miss/v1\0".to_vec();
        // Unlike the evolving auxiliary replay digest, the scenario digest and
        // predeclared event identities remain fixed across later discoveries.
        identity.extend_from_slice(digest.as_bytes());
        identity.extend_from_slice(attempt.trip.receipt.itinerary.as_bytes());
        identity.extend_from_slice(&outcome.close_event.to_bytes());
        identity.extend_from_slice(&ready.to_bytes());
        identity.extend_from_slice(&attempt.car.to_bytes());
        let report = MissReport {
            id: Digest::hash(&identity),
            car: attempt.car,
            shipment: attempt.trip.trip.shipment,
            promise: attempt.trip.trip.promise,
            replaces: attempt.trip.receipt.itinerary,
            missed_leg: attempt.leg,
            location: attempt.trip.trip.legs[attempt.leg].yard,
            arrived_at: attempt.arrived,
            ready_at: available,
            observed_at: observed,
            delivered_at: delivered,
        };
        if let Some(previous) = reports.iter().find(|old| old.id == report.id) {
            if previous != &report {
                return Err("onward report identity changed its authenticated payload".into());
            }
        } else {
            if reports.iter().any(|old| {
                old.car == report.car
                    && old.replaces == report.replaces
                    && old.missed_leg == report.missed_leg
            }) {
                return Err("onward report changed an already consumed boarding event".into());
            }
            reports.push(report);
            added = true;
        }
        let identity = (attempt.boarding, attempt.car);
        if !consumed.contains(&identity) {
            consumed.push(identity);
        }
    }
    reports.sort_unstable_by_key(|report| (report.delivered_at, report.id));
    Ok(added)
}

/// Install every issued replacement root, anchored to the actual inbound
/// movement named by its opening transfer. A suffix's leg zero cannot infer
/// this anchor from the original first-yard attempt.
pub(super) fn install(
    planning: &FreightSession,
    initial: &input::Prepared,
    physical: &physical::Prepared,
    source: &MovementReplay,
    work: &TerminalReplay,
    journey: &mut journey::Journey,
    selections: &mut Vec<Selection>,
    requests: &mut Vec<(usize, EntityKey)>,
    input: &mut BoardingInput,
    causes: &mut Vec<ReadinessCause>,
    attempts: &mut Vec<Attempt>,
    dated: &DatedGraph,
    layer: usize,
) -> Result<usize, String> {
    let mut installed = 0;
    for decision in planning.decisions() {
        let SessionDecision::Report { at, decision } = decision else {
            continue;
        };
        let RecoveryOutcome::Replaced {
            trip,
            opening_transfer,
            ..
        } = &decision.outcome
        else {
            continue;
        };
        if selections
            .iter()
            .any(|selected| selected.trip.receipt.itinerary == trip.receipt.itinerary)
        {
            continue;
        }
        let report = decision.report;
        let witness = trip
            .witnesses
            .first()
            .ok_or("physical replacement has no carrying leg")?;
        let movement = dated
            .movements
            .get(witness.movement)
            .ok_or("physical replacement has no dated carrying movement")?;
        let transfer = opening_transfer
            .and_then(|index| dated.transfers.get(index))
            .ok_or("physical replacement has no checked opening transfer")?;
        if transfer.outbound != witness.movement {
            return Err("replacement opening transfer differs from its selected movement".into());
        }
        let incoming = dated
            .movements
            .get(transfer.inbound)
            .ok_or("replacement opening transfer has no inbound movement")?;
        if incoming.to != report.location || movement.from != report.location {
            return Err("replacement opening transfer differs from actual recovery custody".into());
        }
        let inbound = journey.incoming(physical, incoming)?;
        let service = journey.binding(trip, 0, dated)?;
        if journey.stage(service.train)? < layer {
            return Err(
                "later recovery would change an already dispatched physical service".into(),
            );
        }
        let arrival = source
            .arrivals()
            .find(|arrival| arrival.car == report.car && arrival.train == inbound.train)
            .ok_or("replacement has no actual arrival on its opening inbound service")?;
        let anchor = physical
            .yards
            .iter()
            .find(|row| row.yard == report.location)
            .ok_or("replacement recovery yard has no physical anchor")?;
        if arrival.committed_by.t != report.arrived_at || arrival.at != anchor.anchor {
            return Err("replacement report differs from its actual inbound arrival".into());
        }
        let completion = work
            .completion(report.car, inbound.train)
            .ok_or("replacement has no authenticated terminal work at its recovery yard")?;
        if completion.arrival != arrival
            || completion.yard != report.location
            || completion.ready_at() > report.ready_at
        {
            return Err("replacement readiness differs from actual recovery-yard work".into());
        }
        let mut ready = report.ready_at.max(tick_after(*at)?).max(
            report
                .arrived_at
                .checked_add(transfer.standard)
                .map_err(|e| e.to_string())?,
        );
        if let Some(handoff) = transfer.handoff {
            ready = ready.max(handoff.eligible_at);
        }
        let boarding = Boarding {
            run: movement.board.run(),
            stop: movement.board.stop(),
            block: movement.block,
        };
        let available = super::super::interchange::readiness(
            source,
            report.car,
            inbound.train,
            movement.carrier,
            transfer.handoff,
            ready,
            completion.completed,
        )?;
        if let Some((ready, cause)) = available {
            continuation::authenticate(input, causes, movement, report.car, ready, cause)?;
        }
        let report_lag = initial
            .attempts
            .iter()
            .find(|attempt| attempt.car == report.car)
            .ok_or("replacement car has no original report delivery policy")?
            .report_lag;
        attempts.push(Attempt {
            car: report.car,
            boarding,
            trip: trip.as_ref().clone(),
            leg: 0,
            arrived: report.arrived_at,
            ready: available.map(|row| row.0),
            report_lag,
        });
        let index = selections.len();
        let selected = Selection {
            trip: trip.as_ref().clone(),
            leg: 0,
            service,
            activated: *at,
            recovery: true,
            observable_from: *at,
            handoff: transfer.handoff,
        };
        journey.include(&selected, dated)?;
        selections.push(selected);
        requests.push((index, inbound.train));
        installed += 1;
    }
    Ok(installed)
}
