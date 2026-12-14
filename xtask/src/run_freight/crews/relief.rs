//! Bind explicit staged relief crews to the same train's physical stopping
//! points. The train's rear may remain on the approach throughout handover.
use super::*;
use frr_kernel::movement::TrainRun;
use frr_net_schema::AnchorId;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Relief {
    pub(super) train: u64,
    pub(super) after_step: u32,
    terminal: u32,
    pub(super) incoming_assignment: u32,
    terms: CallTerms,
    #[serde(default)]
    transport: Option<transport::Transport>,
    #[serde(default)]
    outgoing_transport: Option<transport::ReleaseTransport>,
}

#[derive(Clone, Copy)]
pub(super) struct Journey<'a> {
    pub(super) call: &'a Call,
    pub(super) run: &'a TrainRun,
    pub(super) version: u32,
    pub(super) origin: u32,
    pub(super) destination: u32,
    pub(super) requested_departure: Tick,
}

pub(super) type Jobs = (Vec<TrainCrewJob>, Vec<CrewRelief>);

pub(super) fn bind_terminals(
    reliefs: &[Relief],
    script: &MovementScript,
    terminals: &mut BTreeMap<AnchorId, u32>,
) -> Result<(), String> {
    let mut stops = BTreeSet::new();
    for relief in reliefs {
        if relief.terminal == 0 || !stops.insert((relief.train, relief.after_step)) {
            return Err("crew relief needs a distinct internal stop and nonzero terminal".into());
        }
        relief.terms.validate()?;
        if let Some(transport) = &relief.transport
            && (transport.from_terminal == 0
                || transport.from_terminal == relief.terminal
                || transport.duration_ms == 0)
        {
            return Err(
                "crew transport requires a distinct nonzero report terminal and positive duration_ms"
                    .into(),
            );
        }
        if let Some(transport) = &relief.outgoing_transport
            && (transport.to_terminal == 0
                || transport.to_terminal == relief.terminal
                || transport.duration_ms == 0)
        {
            return Err(
                "crew release transport requires a distinct nonzero destination and positive duration_ms"
                    .into(),
            );
        }
        let train = super::super::physical::key(2, relief.train)?;
        let Some(run) = script.runs.iter().find(|run| run.train == train) else {
            if script.roster.is_forming(train) {
                continue;
            }
            return Err("crew relief names an unknown physical train".into());
        };
        let index = usize::try_from(relief.after_step)
            .map_err(|_| "crew relief step exceeds physical route")?;
        if index
            .checked_add(1)
            .is_none_or(|next| next >= run.steps.len())
        {
            return Err("crew relief must follow an internal physical route step".into());
        }
        let anchor = run.steps[index].to;
        if terminals.iter().any(|(&at, &terminal)| {
            (at == anchor && terminal != relief.terminal)
                || (terminal == relief.terminal && at != anchor)
        }) {
            return Err("crew relief terminal must identify exactly one physical anchor".into());
        }
        terminals.insert(anchor, relief.terminal);
    }
    Ok(())
}

pub(super) fn jobs(journey: Journey<'_>, reliefs: &[Relief]) -> Result<Jobs, String> {
    let mut stops: Vec<_> = reliefs
        .iter()
        .filter(|relief| relief.train == journey.call.train)
        .collect();
    stops.sort_by_key(|relief| relief.after_step);
    candidate_jobs(journey, &stops)?.ok_or_else(|| {
        "crew relief dwell must cover securement and handover before next entry".into()
    })
}

/// Build the entire ordered chain before reserving any of its crews. A short
/// stopped-head window is physical infeasibility; malformed terms are errors.
pub(super) fn candidate_jobs(
    journey: Journey<'_>,
    stops: &[&Relief],
) -> Result<Option<Jobs>, String> {
    let Journey {
        call,
        run,
        version,
        mut origin,
        destination,
        requested_departure,
    } = journey;
    let first = run.steps.first().ok_or("empty freight crew route")?;
    let last = run.steps.last().ok_or("empty freight crew route")?;
    let mut assignment = AssignmentRef {
        id: AssignmentId::new(
            u32::try_from(call.train)
                .map_err(|_| "freight crew train identity exceeds assignment ID range")?,
        ),
        version,
    };
    let mut basis = requested_departure;
    let mut operate_from = first.enter;
    let mut terms = &call.terms;
    let mut positioning = None;
    let mut calls = Vec::new();
    let mut handovers = Vec::new();
    for relief in stops {
        let step = &run.steps[relief.after_step as usize];
        let next = &run.steps[relief.after_step as usize + 1];
        let mut job = terms.job_with_wait(
            assignment,
            origin,
            relief.terminal,
            basis,
            operate_from,
            step.exit,
        )?;
        job.operating_carrier = run.railroad;
        let at = job
            .duty
            .suffix
            .last()
            .ok_or("crew relief has no release work")?
            .to;
        validate_incoming(journey, relief, at)?;
        if let Some(transport) = &relief.outgoing_transport {
            transport::append(transport, &mut job)?;
        }
        if at >= next.enter {
            return Ok(None);
        }
        if !handovers.is_empty()
            && job
                .duty
                .suffix
                .first()
                .is_none_or(|row| row.from >= operate_from)
        {
            return Err("incoming relief crew requires preparation before the handover".into());
        }
        if let Some(positioning) = positioning {
            transport::prepend(positioning, &mut job)?;
        }
        calls.push(TrainCrewJob {
            train: run.train,
            job,
        });
        let incoming = AssignmentRef {
            id: AssignmentId::new(relief.incoming_assignment),
            version,
        };
        handovers.push(CrewRelief {
            train: run.train,
            after_step: relief.after_step,
            outgoing: assignment,
            incoming,
            at,
        });
        assignment = incoming;
        origin = relief.terminal;
        terms = &relief.terms;
        positioning = relief.transport.as_ref();
        basis = at;
        operate_from = at;
    }
    let mut job = terms.job_with_wait(
        assignment,
        origin,
        destination,
        basis,
        operate_from,
        last.clear,
    )?;
    job.operating_carrier = run.railroad;
    if !handovers.is_empty()
        && job
            .duty
            .suffix
            .first()
            .is_none_or(|row| row.from >= operate_from)
    {
        return Err("incoming relief crew requires preparation before the handover".into());
    }
    if let Some(positioning) = positioning {
        transport::prepend(positioning, &mut job)?;
    }
    if let Some(transport) = &call.release_transport {
        transport::append(transport, &mut job)?;
    }
    calls.push(TrainCrewJob {
        train: run.train,
        job,
    });
    Ok(Some((calls, handovers)))
}

/// Validate even unused candidates. In a longer chain the preceding crew's
/// securement and handover terms determine the actual takeover tick, so a stop
/// that fails as the first relief must remain available as a later relief.
fn validate_incoming(journey: Journey<'_>, relief: &Relief, at: Tick) -> Result<(), String> {
    // Validate the incoming terms against a positive provisional operating
    // interval before deciding whether the physical window is reachable.
    let probe_end = at
        .checked_add(frr_core::quantity::DurationMs::new(1))
        .map_err(|_| "crew relief exceeds scenario clock")?;
    let mut incoming = relief.terms.job(
        AssignmentRef {
            id: AssignmentId::new(relief.incoming_assignment),
            version: journey.version,
        },
        relief.terminal,
        journey.destination,
        at,
        probe_end,
    )?;
    if incoming.territories.is_empty() || incoming.jurisdictions.is_empty() {
        return Err("incoming relief crew requires territory and jurisdiction terms".into());
    }
    if incoming.duty.suffix.first().is_none_or(|row| {
        row.activity != ActivityKind::OtherMandatoryService || row.from >= at || row.to != at
    }) {
        return Err("incoming relief crew requires preparation before the handover".into());
    }
    // Validate transport even at an unreachable candidate stop. Bad inputs
    // must not disappear merely because a different candidate is selected.
    if let Some(positioning) = &relief.transport {
        transport::prepend(positioning, &mut incoming)?;
    }
    Ok(())
}
