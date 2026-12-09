//! Explicit road positioning before an incoming relief crew prepares at its
//! train. Travel is part of the same checked duty, including call lead and
//! complete finite employee reservations.
use frr_core::time::Tick;
use frr_crew::{
    hos::{ActivityKind, ActivityRecord},
    roster::CrewJob,
};
use frr_kernel::movement::{CrewMovementPlan, CrewRelief, CrewTransport};
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Transport {
    pub(super) from_terminal: u32,
    pub(super) duration_ms: u64,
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
        let outgoing = plan
            .calls
            .iter()
            .find(|row| row.train == relief.train && row.job.id == relief.outgoing)
            .ok_or("crew transport has no outgoing relief assignment")?;
        transports.push(CrewTransport {
            train: call.train,
            assignment: call.job.id,
            origin: call.job.origin,
            destination: outgoing.job.destination,
            depart: first.from,
            arrive: first.to,
        });
    }
    transports.sort_by_key(|row| (row.train, row.assignment));
    Ok(transports)
}
