//! Reserve-before-grant reception. The leaf observes an existing named
//! reservation. It never searches for an alternative assignment on failure.
use super::*;

fn inbound_lengths(
    state: &YardState,
    input: &dyn YardInputs,
    train: EntityKey,
) -> Result<(u64, Vec<u64>), YardFault> {
    let invalid = YardFault::InvalidConsist { train };
    let inbound = state.approach.get(&train).ok_or_else(|| invalid.clone())?;
    if input.train_consist(inbound.run) != Some(inbound.consist) {
        return Err(invalid);
    }
    let mut lengths = Vec::with_capacity(inbound.cars.len());
    let total = inbound.cars.iter().try_fold(0u64, |mm, &car| {
        let facts = input
            .car(car)
            .filter(|c| c.length_mm > 0)
            .ok_or(YardFault::InvalidCar { car })?;
        lengths.push(facts.length_mm);
        mm.checked_add(facts.length_mm)
            .ok_or(YardFault::LimitExceeded)
    })?;
    Ok((total, lengths))
}

fn reservation(
    state: &YardState,
    input: &dyn YardInputs,
    train: EntityKey,
) -> Result<Option<(TrackId, GrantId)>, YardFault> {
    let mut named = None;
    for track in &state.layout.receiving {
        let Some(grant) = input.receiving_grant(train, track.id) else {
            continue;
        };
        if named.is_some() {
            return Err(YardFault::MissingReservation { train });
        }
        named = Some((track.id, grant));
    }
    Ok(named)
}

pub(crate) fn offered(
    state: &YardState,
    input: &dyn YardInputs,
    at: EventKey,
    train: EntityKey,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    if !state.approach.contains_key(&train) {
        return Err(YardFault::InvalidConsist { train });
    }
    let ev = match reservation(state, input, train)? {
        Some((track, _)) => YardEvent::ReceivingAssigned { train, track },
        None => YardEvent::ReceivingFull { train },
    };
    out.obs.push(YardObs::InboundOffered { train });
    out.schedule.push((at.t, Phase::Yard, at.target, ev));
    Ok(())
}

pub(crate) fn hold(
    state: &YardState,
    input: &dyn YardInputs,
    train: EntityKey,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    if reservation(state, input, train)?.is_some() {
        return Err(YardFault::MissingReservation { train });
    }
    let (length, _) = inbound_lengths(state, input, train)?;
    let mut longest = None;
    for track in &state.layout.receiving {
        let current = &state.tracks[state.track_slot(track.id)?];
        if current.reserved_by.is_none() && current.used_mm == 0 && current.cars.is_empty() {
            longest = longest.max(Some(track.clear_mm));
        }
    }
    let cause = match longest {
        Some(mm) if mm < length => format!("receiving track short by {} mm", length - mm),
        _ => "awaiting scheduled clearance".to_owned(),
    };
    out.obs.push(YardObs::Held { train, cause });
    Ok(())
}

pub(crate) fn assign(
    state: &mut YardState,
    input: &dyn YardInputs,
    at: EventKey,
    train: EntityKey,
    track: TrackId,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    let missing = YardFault::MissingReservation { train };
    let spec = state
        .layout
        .tracks()
        .find(|t| t.id == track)
        .ok_or(YardFault::UnknownTrack(track))?;
    let index = state.track_slot(track)?;
    let Some((named, grant)) = reservation(state, input, train)? else {
        return Err(missing);
    };
    // A grant tied to two destinations is just as invalid as a missing one.
    let slot = &state.tracks[index];
    if named != track
        || slot.reserved_by != Some(grant)
        || state
            .tracks
            .iter()
            .any(|t| t.track != track && t.reserved_by == Some(grant))
        || !slot.cars.is_empty()
        || slot.used_mm != 0
    {
        return Err(missing);
    }
    let (length, lengths) = inbound_lengths(state, input, train)?;
    if length > spec.clear_mm {
        return Err(YardFault::OverCapacity {
            track,
            by_mm: length - spec.clear_mm,
        });
    }
    let Inbound { run, cars, .. } = state
        .approach
        .remove(&train)
        .ok_or(YardFault::InvalidConsist { train })?;
    let n = u16::try_from(cars.len()).map_err(|_| YardFault::LimitExceeded)?;
    let visit = state.next_visit(train)?;
    // A car may have moved after the offer. Recheck against the commit snapshot.
    let inbound: std::collections::BTreeSet<_> = cars.iter().copied().collect();
    for &car in state.tracks.iter().flat_map(|slot| &slot.cars) {
        if inbound.contains(&car) {
            return Err(YardFault::InvalidCar { car });
        }
    }
    for (&car, mm) in cars.iter().zip(lengths) {
        if state.visits.contains_key(&car) || state.admitted_mm.insert(car, mm).is_some() {
            return Err(YardFault::InvalidCar { car });
        }
        let ordinal = state.next_visit(car)?;
        state
            .visits
            .insert(car, VisitDwell::new(car, state.spec, ordinal, at.t));
        out.cars.push((car, CarMove::ToTrack(track)));
    }
    let dest = &mut state.tracks[index];
    dest.reserved_by = None;
    dest.used_mm = length;
    dest.cars.clone_from(&cars);
    state.received.insert(
        train,
        Received {
            run,
            track,
            visit,
            cars,
        },
    );
    out.state.writes.push(YardWrite::Track {
        track,
        cars: n,
        used_mm: length,
    });
    out.obs.push(YardObs::Received {
        train,
        track,
        grant,
    });
    state.edit_queue(Stage::AwaitInspect, out, |q| {
        q.push_back(QueueItem::Train(train));
        Ok(())
    })?;
    inspect::dispatch(state, at, out)
}

#[cfg(test)]
mod tests;
