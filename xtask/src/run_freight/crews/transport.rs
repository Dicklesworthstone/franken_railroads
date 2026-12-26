//! Explicit road positioning to a relief assignment and return travel after
//! train work. Both remain part of the same complete employee reservation;
//! waiting and travel toward final release never create rest.
use frr_core::time::Tick;
use frr_crew::{
    hos::synthetic::{ActivityKind, ActivityRecord},
    roster::CrewJob,
};
use frr_kernel::movement::{
    CrewMovementPlan, CrewReleaseTransport, CrewRelief, CrewTransport, MovementScript,
};
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Transport {
    pub(super) from_terminal: u32,
    pub(super) duration_ms: u64,
}

/// Explicit waiting and road travel after the crew finishes its train work.
/// Neither interval is rest; the final arrival is the job's release boundary.
#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ReleaseTransport {
    pub(super) to_terminal: u32,
    #[serde(default)]
    pub(super) wait_ms: u64,
    pub(super) duration_ms: u64,
}

pub(super) fn append(transport: &ReleaseTransport, job: &mut CrewJob) -> Result<(), String> {
    if transport.to_terminal == 0
        || transport.to_terminal == job.destination
        || transport.duration_ms == 0
    {
        return Err(
            "crew release transport requires a distinct nonzero destination and positive duration_ms"
                .into(),
        );
    }
    let ready = job
        .duty
        .suffix
        .last()
        .ok_or("crew release transport has no completed train work")?
        .to;
    let later = |at: Tick, duration: u64| {
        i64::try_from(i128::from(at.get()) + i128::from(duration))
            .map(Tick::new)
            .map_err(|_| "crew release transport exceeds scenario clock".to_owned())
    };
    let depart = later(ready, transport.wait_ms)?;
    let arrive = later(depart, transport.duration_ms)?;
    if ready < depart {
        job.duty.suffix.push(ActivityRecord {
            from: ready,
            to: depart,
            activity: ActivityKind::AwaitingTransport,
        });
    }
    job.duty.suffix.push(ActivityRecord {
        from: depart,
        to: arrive,
        activity: ActivityKind::DeadheadTowardRelease,
    });
    job.destination = transport.to_terminal;
    Ok(())
}

/// Keep the physical handover and preparation fixed. The same crew now
/// reports at the depot before travel, so both report and call move earlier.
/// This runs before candidate selection, making transport consume the named
/// employees' duty budget and commitment interval.
pub(super) fn prepend(transport: &Transport, job: &mut CrewJob) -> Result<(), String> {
    if transport.from_terminal == 0
        || transport.from_terminal == job.origin
        || transport.duration_ms == 0
    {
        return Err(
            "crew transport requires a distinct nonzero report terminal and positive duration_ms"
                .into(),
        );
    }
    let first = job
        .duty
        .suffix
        .first()
        .ok_or("transported relief crew has no preparation")?;
    if first.activity != ActivityKind::OtherMandatoryService || first.from >= first.to {
        return Err("transported relief crew requires positive preparation before handover".into());
    }
    let arrive = first.from;
    let earlier = |at: Tick| {
        i64::try_from(i128::from(at.get()) - i128::from(transport.duration_ms))
            .map(Tick::new)
            .map_err(|_| "crew transport exceeds scenario clock".to_owned())
    };
    let depart = earlier(arrive)?;
    let call_at = earlier(job.call_at)?;
    job.origin = transport.from_terminal;
    job.call_at = call_at;
    job.duty.suffix.insert(
        0,
        ActivityRecord {
            from: depart,
            to: arrive,
            activity: ActivityKind::DeadheadToAssignment,
        },
    );
    Ok(())
}

/// Reconstruct transport bindings only from the selected, issued jobs. Unused
/// automatic-relief candidates produce neither transport nor execution events.
pub(super) fn selected(
    plan: &CrewMovementPlan,
    script: &MovementScript,
    reliefs: &[CrewRelief],
) -> Result<Vec<CrewTransport>, String> {
    let mut transports = Vec::new();
    for call in &plan.calls {
        let Some(first) = call.job.duty.suffix.first() else {
            continue;
        };
        if first.activity != ActivityKind::DeadheadToAssignment {
            continue;
        }
        let relief = reliefs
            .iter()
            .find(|relief| relief.train == call.train && relief.incoming == call.job.id)
            .ok_or("crew transport has no selected incoming relief assignment")?;
        transports.push(CrewTransport {
            train: call.train,
            assignment: call.job.id,
            origin: call.job.origin,
            destination: terminal(plan, script, relief.train, Some(relief.after_step))?,
            depart: first.from,
            arrive: first.to,
        });
    }
    transports.sort_by_key(|row| (row.train, row.assignment));
    Ok(transports)
}

/// Only selected jobs create a return journey. The operating endpoint stays
/// the actual track anchor even when final release is at a different terminal.
pub(super) fn selected_releases(
    plan: &CrewMovementPlan,
    script: &MovementScript,
    reliefs: &[CrewRelief],
) -> Result<Vec<CrewReleaseTransport>, String> {
    let mut transports = Vec::new();
    for call in &plan.calls {
        let Some(last) = call.job.duty.suffix.last() else {
            continue;
        };
        if last.activity != ActivityKind::DeadheadTowardRelease {
            continue;
        }
        let stop = reliefs
            .iter()
            .find(|relief| relief.train == call.train && relief.outgoing == call.job.id)
            .map(|relief| relief.after_step);
        transports.push(CrewReleaseTransport {
            train: call.train,
            assignment: call.job.id,
            origin: terminal(plan, script, call.train, stop)?,
            destination: call.job.destination,
            depart: last.from,
            arrive: last.to,
        });
    }
    transports.sort_by_key(|row| (row.train, row.assignment));
    Ok(transports)
}

fn terminal(
    plan: &CrewMovementPlan,
    script: &MovementScript,
    train: frr_core::key::EntityKey,
    after_step: Option<u32>,
) -> Result<u32, String> {
    let run = script
        .runs
        .iter()
        .find(|run| run.train == train)
        .ok_or("crew transport has no physical train")?;
    let step = match after_step {
        Some(index) => run.steps.get(index as usize),
        None => run.steps.last(),
    }
    .ok_or("crew transport has no physical endpoint")?;
    plan.terminals
        .get(&step.to)
        .copied()
        .ok_or_else(|| "crew transport endpoint has no terminal".into())
}
