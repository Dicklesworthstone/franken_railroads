//! Fixed synthetic maintenance windows shared by every physical freight phase.
//! Scheduling selects safe train times; the kernel separately commits actual
//! protection, work and release against live resource ownership.
use super::*;
use crate::run_physical::source;
use frr_core::{key::UnitId, quantity::DurationMs, time::TickInterval};
use frr_gen::movement::{
    admission::{ProtectedTrack, RouteCalendar},
    corridor::Passage,
};
use frr_kernel::movement::{
    MovementReplay, MovementScript, ScheduledPossession, TrackResource, TrainRun,
};

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Work {
    id: u64,
    tracks: Tracks,
    window: TickInterval,
    #[serde(default)]
    setup_ms: u64,
    work_ms: u64,
    #[serde(default)]
    clearance_ms: u64,
}

#[derive(Clone, Deserialize)]
#[serde(untagged)]
enum Tracks {
    All(AllTracks),
    Units(Vec<u32>),
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
enum AllTracks {
    All,
}

pub(super) fn bind(
    work: &[Work],
    resources: &[TrackResource],
) -> Result<Vec<ScheduledPossession>, String> {
    let known: BTreeSet<_> = resources.iter().map(|row| row.unit).collect();
    let mut seen = BTreeSet::new();
    let mut plans = Vec::with_capacity(work.len());
    for row in work {
        if row.id == 0 || !seen.insert(row.id) || row.window.is_empty() || row.work_ms == 0 {
            return Err(
                "possession needs a unique positive id, a nonempty window and positive work".into(),
            );
        }
        let mut units = match &row.tracks {
            Tracks::All(AllTracks::All) => known.iter().copied().collect::<Vec<_>>(),
            Tracks::Units(values) => {
                if values.iter().any(|&value| value == 0) {
                    return Err("possession track unit must be positive".into());
                }
                values.iter().copied().map(UnitId::new_checked).collect()
            }
        };
        units.sort_unstable();
        if units.is_empty()
            || units.windows(2).any(|pair| pair[0] == pair[1])
            || units.iter().any(|unit| !known.contains(unit))
        {
            return Err("possession has duplicate, unknown or missing track units".into());
        }
        let grant_at = row.window.start;
        let work_start = add(grant_at, row.setup_ms)?;
        let work_complete = add(work_start, row.work_ms)?;
        let release_at = add(work_complete, row.clearance_ms)?;
        plans.push(ScheduledPossession {
            id: physical::key(4, row.id)?,
            units,
            requested: row.window,
            grant_at,
            work_start,
            work_complete,
            release_at,
        });
    }
    plans.sort_unstable_by_key(|row| (row.grant_at, row.id));
    // Validate the entire window set, even if no train uses a selected track.
    calendar(resources, &plans)?;
    Ok(plans)
}

fn add(at: Tick, ms: u64) -> Result<Tick, String> {
    at.checked_add(DurationMs::new(ms))
        .map_err(|_| "possession time overflow".into())
}

/// The same reservation seed is used by incoming freight, onward dispatch,
/// locomotive positioning and remote-empty positioning. Endpoints are included
/// so a different track cannot cross a protected turnout.
pub(super) fn calendar(
    resources: &[TrackResource],
    plans: &[ScheduledPossession],
) -> Result<RouteCalendar, String> {
    let by_unit: BTreeMap<_, _> = resources.iter().map(|row| (row.unit, row)).collect();
    let mut calendar = RouteCalendar::default();
    for plan in plans {
        let tracks = plan
            .units
            .iter()
            .map(|unit| {
                let row = by_unit
                    .get(unit)
                    .ok_or("possession has unknown track unit")?;
                Ok(ProtectedTrack {
                    span: row.span,
                    from: row.from,
                    to: row.to,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        calendar
            .protect(&tracks, plan.grant_at, plan.release_at)
            .map_err(|e| format!("possession {} protection: {e}", plan.id.serial()))?;
    }
    Ok(calendar)
}

struct Shifted {
    runs: Vec<TrainRun>,
    /// Original rear clearance and uniform hold in ms, per train.
    shifts: BTreeMap<EntityKey, (Tick, u64)>,
}

/// Both entry points keep the motion-model travel, dwell and rear-clearance
/// intervals intact. Trains wait off-network at the origin. The caller binds
/// the requested operating rights only after the shifts are known.
fn shift_runs(script: &MovementScript, plans: &[ScheduledPossession]) -> Result<Shifted, String> {
    let mut calendar = calendar(&script.resources, plans)?;
    let resources: BTreeMap<_, _> = script.resources.iter().map(|row| (row.unit, row)).collect();
    let mut runs = script.runs.clone();
    let mut order = runs
        .iter()
        .enumerate()
        .map(|(index, run)| {
            Ok((
                run.steps
                    .first()
                    .ok_or("maintenance train has no route")?
                    .enter,
                run.train,
                index,
            ))
        })
        .collect::<Result<Vec<_>, String>>()?;
    order.sort_unstable();
    let mut shifts = BTreeMap::new();
    for (_, train, index) in order {
        let run = &mut runs[index];
        let before_clear = run
            .steps
            .last()
            .ok_or("maintenance train has no route")?
            .clear;
        let passages = run
            .steps
            .iter()
            .map(|step| {
                let row = resources
                    .get(&step.unit)
                    .ok_or("maintenance route has no track")?;
                Ok(Passage {
                    span: row.span,
                    from: step.from,
                    to: step.to,
                    enter: step.enter,
                    exit: step.exit,
                    clear: step.clear,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let admitted = calendar
            .admit(&passages, passages[0].enter)
            .map_err(|e| format!("maintenance train {} admission: {e}", train.serial()))?;
        for (step, passage) in run.steps.iter_mut().zip(&admitted.passages) {
            step.enter = passage.enter;
            step.exit = passage.exit;
            step.clear = passage.clear;
        }
        shifts.insert(train, (before_clear, admitted.delay_ms));
    }
    Ok(Shifted { runs, shifts })
}

pub(crate) fn protect_replay(
    bytes: &[u8],
    script: &mut MovementScript,
) -> Result<Vec<ScheduledPossession>, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Card {
        possessions: Vec<Work>,
    }
    let card: Card = serde_json::from_slice(bytes).map_err(|e| format!("possession card: {e}"))?;
    let plans = bind(&card.possessions, &script.resources)?;
    if !plans.is_empty() {
        script.runs = shift_runs(script, &plans)?.runs;
    }
    Ok(plans)
}

/// Original requested departures remain the crew call basis, making this
/// hold actual paid duty when journey execution is on.
pub(super) fn prepare(source: &mut source::Source, work: &[Work]) -> Result<(), String> {
    if work.is_empty() {
        return Ok(());
    }
    let plans = bind(work, &source.script.resources)?;
    let Shifted { mut runs, shifts } = shift_runs(&source.script, &plans)?;
    let mut options = source.options.clone();
    for visit in &mut options.switches {
        let &(old_clear, delay) = shifts
            .get(&visit.work.train)
            .ok_or("maintenance switch has no physical train")?;
        // Predeparture work remains attached to its real release. Terminal
        // work after the run moves with that run's actual rear clearance.
        if visit.at >= old_clear {
            visit.at = add(visit.at, delay)?;
        }
    }
    let declarations = runs
        .iter()
        .map(|run| (run.train, source::Operation::Owner))
        .collect::<Vec<_>>();
    options.operating_plan = Some(source::declared_plan(
        &source.topology,
        source.script.epoch,
        &source.script.resources,
        &mut runs,
        &declarations,
    )?);
    options.possessions = plans;
    source.script.runs = runs;
    source.options = options;
    Ok(())
}

pub(crate) fn report(resources: &[TrackResource], replay: &MovementReplay) -> Value {
    let events = replay
        .possession_events()
        .map(|event| {
            let row = event.possession;
            json!({
                "id": row.id.serial(),
                "stage": event.stage,
                "committed_by": event.committed_by,
                "units": row.units.iter().map(|unit| unit.get()).collect::<Vec<_>>(),
                "window": row.requested,
                "grant_at_ms": row.grant_at,
                "work_start_ms": row.work_start,
                "work_complete_ms": row.work_complete,
                "release_at_ms": row.release_at,
            })
        })
        .collect::<Vec<_>>();
    let resources = resources
        .iter()
        .map(|row| {
            json!({
                "unit": row.unit.get(),
                "span": row.span.canonical_bytes(),
                "start_mm": row.span.start().offset().get(),
                "end_mm": row.span.end().offset().get(),
                "length_mm": row.span.length().get(),
                "from": format!("{:032x}", row.from.get()),
                "to": format!("{:032x}", row.to.get()),
            })
        })
        .collect::<Vec<_>>();
    json!({
        "scope": "synthetic_fixed_track_possessions",
        "basis": "committed_kernel_protection_work_and_release",
        "resources": resources,
        "events": events,
    })
}
