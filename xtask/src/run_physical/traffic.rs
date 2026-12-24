//! Reporting windows over the dispatch prefix. A train can be on several
//! spans at once. Entry, movement usage and release have different clocks.
use super::{EntityKey, GeneratedTopology, Kg, MovementReplay, Tick, TickInterval, UnitId};
use frr_gen::movement::{
    accounting::account_movements_with_coverage,
    projection::{ObservedPassage, project_observed_traffic},
};
use frr_kernel::movement::{MovementReport, MovementStage};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(super) fn add_window(windows: &mut Vec<TickInterval>, text: &str) -> Result<(), String> {
    let malformed = "--traffic-window expects start_ms..end_ms in elapsed milliseconds";
    let (a, b) = text.split_once("..").ok_or(malformed)?;
    let parse = |s: &str| s.parse::<i64>().map(Tick::new).map_err(|_| malformed);
    let (start, end) = (parse(a)?, parse(b)?);
    if start < Tick::ZERO || start >= end || windows.last().is_some_and(|w| start < w.end) {
        return Err(
            "--traffic-window needs nonnegative, nonempty windows in order without overlap".into(),
        );
    }
    windows.push(TickInterval { start, end });
    Ok(())
}

/// Join by step, not just by train. While the head is on the next span the
/// rear may be waiting to clear the last one. Use the same post-switch gross
/// masses as admission, checking them against each committed usage record.
fn crossings(
    replay: &MovementReplay,
    masses: &[(EntityKey, Kg)],
) -> Result<BTreeMap<UnitId, Vec<ObservedPassage>>, String> {
    let spans: BTreeMap<_, _> = replay
        .track_resources()
        .iter()
        .map(|r| (r.unit, r.span))
        .collect();
    let mut passages = BTreeMap::new();
    let mut usage = replay.usage();
    for (event, movement) in replay.observations() {
        let key = (movement.train, movement.step);
        let span = *spans
            .get(&movement.unit)
            .ok_or("traffic on unknown track")?;
        if movement.stage == MovementStage::Enter {
            let &(_, mass) = masses
                .iter()
                .find(|(train, _)| *train == movement.train)
                .ok_or("missing admitted train mass")?;
            let passage = ObservedPassage {
                span,
                enter: event.t,
                exit: None,
                clear: None,
                mass,
            };
            if passages.insert(key, (movement.unit, passage)).is_some() {
                return Err("duplicate track entry".into());
            }
            continue;
        }
        let (unit, passage) = passages.get_mut(&key).ok_or("traffic without entry")?;
        if *unit != movement.unit {
            return Err("track changed during crossing".into());
        }
        match movement.stage {
            MovementStage::HeadExit => {
                let (source, row) = usage.next().ok_or("head exit without movement usage")?;
                if source != event
                    || row.train != movement.train
                    || row.unit != *unit
                    || row.mm != span.length().get()
                    || row.gross_kg != passage.mass.get()
                    || passage.exit.replace(event.t).is_some()
                {
                    return Err(format!("usage disagrees with head exit at {event:?}"));
                }
            }
            MovementStage::RearClear if passage.exit.is_some() && passage.clear.is_none() => {
                passage.clear = Some(event.t);
            }
            _ => return Err("invalid crossing event order".into()),
        }
    }
    if usage.next().is_some() {
        return Err("movement usage without head exit".into());
    }
    let mut tracks = BTreeMap::<_, Vec<_>>::new();
    for (unit, passage) in passages.into_values() {
        tracks.entry(unit).or_default().push(passage);
    }
    Ok(tracks)
}

pub(super) fn report(
    topology: &GeneratedTopology,
    replay: &MovementReplay,
    result: &MovementReport,
    masses: &[(EntityKey, Kg)],
    windows: &[TickInterval],
) -> Result<Value, String> {
    let through = result.frontier.map(|key| key.t);
    let tracks = crossings(replay, masses)?;
    let resources = replay.track_resources();
    let units: BTreeMap<_, _> = resources.iter().map(|r| (r.span.link(), r.unit)).collect();
    let links: BTreeMap<_, _> = topology
        .links
        .iter()
        .map(|link| (link.id, link.kind))
        .collect();

    // One geometry revision and one track per generated link. The common
    // accounting kernel counts route length once and includes unused tracks.
    let mut supports = topology.mileage_supports(0);
    let totals = account_movements_with_coverage(
        supports.iter().copied(),
        tracks
            .values()
            .flatten()
            .filter(|p| p.exit.is_some())
            .map(|p| (p.span, p.mass)),
    )
    .map_err(|e| e.to_string())?;
    let totals = totals.get(&0).ok_or("empty traffic footprint")?;
    if totals.mass_distance != result.kg_mm {
        return Err("track mass-distance differs from replay usage".into());
    }
    for (cut, _) in &mut supports {
        cut.support = units.get(&cut.link).ok_or("missing track in replay")?.get();
    }

    let mut observations = BTreeMap::new();
    for r in resources {
        let movements = tracks.get(&r.unit).into_iter().flatten().copied();
        let projected =
            project_observed_traffic(r.span, windows, through.unwrap_or(Tick::ZERO), movements)
                .map_err(|e| e.to_string())?;
        observations.insert(r.unit, projected);
    }

    let mut rows = Vec::with_capacity(windows.len());
    for (index, window) in windows.iter().enumerate() {
        let mut exits = BTreeMap::<_, usize>::new();
        let traversals = tracks.iter().flat_map(|(unit, items)| {
            items
                .iter()
                .filter_map(move |p| p.exit.filter(|&t| window.contains(t)).map(|_| (*unit, p)))
        });
        let distances = account_movements_with_coverage(
            supports.iter().copied(),
            traversals.map(|(unit, p)| {
                *exits.entry(unit).or_default() += 1;
                (p.span, p.mass)
            }),
        )
        .map_err(|e| e.to_string())?;
        let mut spans = Vec::with_capacity(resources.len());
        let mut train_ms = 0_u128;
        let mut kg_mm = 0_i128;
        for r in resources {
            let link = r.span.link().link;
            let kind = links.get(&link).ok_or("unrecognized traffic link")?;
            let sample = observations[&r.unit][index];
            let exposure = distances
                .get(&r.unit.get())
                .ok_or("missing mileage support")?;
            let distance = exposure.mass_distance.get();
            train_ms += u128::from(sample.train_time.get());
            kg_mm = kg_mm
                .checked_add(distance)
                .ok_or("traffic mass-distance overflow")?;
            spans.push(json!({
                "unit":r.unit.get(), "link":format!("{:032x}", link.get()), "kind":kind.as_str(),
                "length_mm":r.span.length().get().to_string(), "entries":sample.entries,
                "entered_gross_kg":sample.gross_mass.get().to_string(),
                "occupied_ms":sample.train_time.get().to_string(),
                "head_exits":exits.get(&r.unit).copied().unwrap_or_default(),
                "gross_mass_distance_kg_mm":distance.to_string(),
            }));
        }
        let status = if result.pending == 0 || through.is_some_and(|at| at >= window.end) {
            "complete"
        } else if through.is_some_and(|at| at >= window.start) {
            "partial"
        } else {
            "unobserved"
        };
        rows.push(json!({
            "start_ms":window.start.get(), "end_ms":window.end.get(), "status":status,
            "train_span_ms":train_ms.to_string(), "gross_mass_distance_kg_mm":kg_mm.to_string(),
            "spans":spans,
        }));
    }
    Ok(json!({
        "route_length_mm":totals.route_length.get().to_string(),
        "track_length_mm":totals.track_length.get().to_string(),
        "windows":rows,
    }))
}
