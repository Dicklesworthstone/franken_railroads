//! Compile committed boundaries once, before publishing the first job token.
use super::*;
use crate::work::{Activity, add, elapsed, facts};
use frr_core::quantity::DurationMs;
use std::collections::{BTreeMap, BTreeSet};

/// Pause active work for the union of the intersecting outage intervals.
/// A completion exactly at the start of an outage is already earned.
fn finish_time(
    state: &YardState,
    lead: LeadId,
    mut t: Tick,
    duration: DurationMs,
) -> Result<Tick, YardFault> {
    let mut left = duration.get();
    for outage in state.work.outages.iter().filter(|o| o.lead == lead) {
        if outage.to <= t {
            continue;
        }
        if t < outage.from {
            let available = elapsed(t, outage.from)?.get();
            if available >= left {
                break;
            }
            left -= available;
        }
        t = outage.to;
    }
    add(t, DurationMs::new(left))
}

fn assignment(
    state: &YardState,
    order: &SortOrder,
    at: Tick,
    block: Option<BlockId>,
) -> Result<Option<(TrackId, TrackEnd)>, YardFault> {
    let plan = state.sorting.plan.as_ref().ok_or(YardFault::InvalidState)?;
    let mut rows = plan.assign.iter().filter(|r| {
        Some(r.block) == block
            && r.purpose == AssignmentPurpose::Classify
            && r.from() <= at
            && at < r.to()
    });
    let Some(row) = rows.next() else {
        return Ok(None);
    };
    if rows.next().is_some() || row.lead != order.lead {
        return Err(YardFault::InvalidState);
    }
    Ok(Some((row.track, row.access)))
}

fn choose(
    state: &YardState,
    order: &SortOrder,
    cars: &mut BTreeMap<TrackId, u64>,
    row: Option<(TrackId, TrackEnd)>,
    length: u64,
) -> Result<(TrackId, TrackEnd, Option<OverflowCause>, bool), YardFault> {
    let mut fit = |track: TrackId| -> Result<Option<bool>, YardFault> {
        let spec = state.track_spec(track)?;
        let slot = &state.tracks[state.track_slot(track)?];
        let used = cars.entry(track).or_insert(slot.used_mm);
        let end = used.checked_add(length).ok_or(YardFault::LimitExceeded)?;
        if slot.reserved_by.is_some() || end > spec.clear_mm {
            return Ok(None);
        }
        *used = end;
        Ok(Some(end == spec.clear_mm))
    };
    let cause = if let Some((track, end)) = row {
        if let Some(full) = fit(track)? {
            return Ok((track, end, None, full));
        }
        if state.tracks[state.track_slot(track)?].reserved_by.is_some() {
            OverflowCause::Reserved(track)
        } else {
            OverflowCause::InsufficientLength(track)
        }
    } else {
        OverflowCause::Unassigned
    };
    let (track, end) = order.overflow.ok_or(YardFault::InvalidState)?;
    let spec = state.track_spec(track)?;
    if !matches!(spec.role, TrackRole::Bowl | TrackRole::Staging)
        || !spec.access.contains(&(end, order.lead))
    {
        return Err(YardFault::LeadUnavailable(order.lead));
    }
    let Some(full) = fit(track)? else {
        let slot = &state.tracks[state.track_slot(track)?];
        if slot.reserved_by.is_some() {
            return Err(YardFault::MissingClaim(track));
        }
        let used = cars.get(&track).copied().ok_or(YardFault::InvalidState)?;
        let by_mm = used
            .checked_add(length)
            .and_then(|v| v.checked_sub(spec.clear_mm))
            .ok_or(YardFault::InvalidState)?;
        return Err(YardFault::OverCapacity { track, by_mm });
    };
    Ok((track, end, Some(cause), full))
}

pub(super) fn compile(
    state: &YardState,
    input: &dyn YardInputs,
    order: &SortOrder,
    at: Tick,
    cars: &[EntityKey],
    token: JobToken,
) -> Result<(Vec<Placement>, SubcutBatch), YardFault> {
    let n = u16::try_from(cars.len()).map_err(|_| YardFault::LimitExceeded)?;
    if n == 0 {
        return Err(YardFault::InvalidState);
    }
    let rows = cars
        .iter()
        .map(|&car| facts(state, input, car))
        .collect::<Result<Vec<_>, _>>()?;
    let flat = match &state.layout.sort {
        SortSpec::Flat { per_cut, .. } => {
            let cuts = u16::try_from(rows.chunk_by(|a, b| a.block == b.block).count())
                .map_err(|_| YardFault::LimitExceeded)?;
            let cell = per_cut.lookup(n, cuts).ok_or(YardFault::InvalidState)?;
            let total = state
                .law
                .duration(
                    state.spec,
                    Activity::Sort,
                    order.cut.0,
                    token.revision,
                    cell,
                )?
                .get();
            if total < u64::from(n) {
                return Err(YardFault::InvalidTiming);
            }
            // Spread integral milliseconds over the push. Floor the cumulative
            // fraction, keeping the exact cell total even with a remainder.
            Some(move |i: usize| (u128::from(total) * i as u128 / u128::from(n)) as u64)
        }
        SortSpec::Hump { .. } => None,
    };
    let mut t = at;
    let mut volumes = BTreeMap::new();
    let mut boundaries: BTreeSet<Tick> = order.observe.iter().copied().collect();
    for outage in state.work.outages.iter().filter(|o| o.lead == order.lead) {
        boundaries.extend([outage.from, outage.to]);
    }
    let plan = state.sorting.plan.as_ref().ok_or(YardFault::InvalidState)?;
    for row in &plan.assign {
        if row.lead == order.lead {
            boundaries.extend([row.from(), row.to()]);
            boundaries.extend(row.cutoff());
        }
    }
    let mut placed = Vec::with_capacity(cars.len());
    for (i, (&car, facts)) in cars.iter().zip(rows).enumerate() {
        let service = match (&state.layout.sort, flat) {
            (SortSpec::Hump { per_car, .. }, _) => {
                let visit = state.dwell(car).ok_or(YardFault::InvalidCar { car })?.visit;
                state
                    .law
                    .duration(state.spec, Activity::Sort, car, visit, per_car)?
            }
            (_, Some(ms)) => DurationMs::new(ms(i + 1) - ms(i)),
            _ => return Err(YardFault::InvalidState),
        };
        t = finish_time(state, order.lead, t, service)?;
        if let Some(a) = state.attempts(car).last() {
            boundaries.extend([a.opportunity.cutoff, a.opportunity.departure]);
        }
        let row = assignment(state, order, t, facts.block)?;
        let (track, end, overflow, full) =
            choose(state, order, &mut volumes, row, facts.length_mm)?;
        placed.push(Placement {
            car,
            track,
            end,
            service,
            modeled: t,
            facts,
            overflow,
            full,
        });
    }
    let mut commit_points = SmallVec::new();
    for (i, p) in placed.iter().enumerate() {
        let last = placed.get(i + 1);
        // A known observation or intervention before the next placement needs
        // the exact preceding state. Overflow and saturation are themselves events.
        let material =
            last.is_none_or(|next| boundaries.range(p.modeled..=next.modeled).next().is_some());
        if material || p.full || p.overflow.is_some() {
            commit_points.push((i as u16, p.modeled));
        }
    }
    // §39.6. Only a real decision boundary can activate either defect.
    // Delaying the work and dating the trace correctly are distinguishable
    // from losing both the early placement and its modeled time.
    #[cfg(any(
        feature = "plant-all-at-cut-end",
        feature = "plant-backdated-trace-only"
    ))]
    if commit_points.len() > 1 {
        commit_points.retain(|(_, finish)| *finish == t);
        #[cfg(feature = "plant-all-at-cut-end")]
        {
            for p in &mut placed {
                p.modeled = t;
            }
            eprintln!(
                "MUTANT_ACTIVATED: mut-all-at-cut-end (all placements dated and released at {t:?})"
            );
        }
        #[cfg(feature = "plant-backdated-trace-only")]
        eprintln!(
            "MUTANT_ACTIVATED: mut-backdated-trace-only (kept earlier timestamps but withheld all cars until {t:?})"
        );
    }
    Ok((
        placed,
        SubcutBatch {
            cut: order.cut,
            token,
            next: 0,
            commit_points,
        },
    ))
}
