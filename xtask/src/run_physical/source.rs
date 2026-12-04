//! Shared physical source for the standalone replay and freight execution.
//! Both paths use the same admitted consists, force model, track reservations,
//! operating-rights checks, and terminal tail-clear events.
use super::*;
use frr_kernel::movement::OperatingPlan;

pub(crate) struct Source {
    pub topology: GeneratedTopology,
    pub script: MovementScript,
    pub options: ReplayOptions,
    /// Exact locomotive and powered counts used by the force model per run.
    pub complements: BTreeMap<EntityKey, (u32, u32)>,
    /// Calls remain anchored here when the initial meet delays physical entry.
    pub requested_departures: BTreeMap<EntityKey, Tick>,
}

/// Reuse the declared synthetic owner's independent operating-leg admission
/// for additional routes in a composed physical scenario.
pub(crate) fn owner_plan(
    topology: &GeneratedTopology,
    epoch: ScenarioEpoch,
    resources: &[TrackResource],
    runs: &mut [TrainRun],
) -> Result<OperatingPlan, String> {
    operating::build(
        topology.digest(),
        epoch.id(),
        resources,
        runs,
        operating::Operation::Owner,
    )
    .map(|(plan, _)| plan)
}

pub(crate) fn freight(
    card: &str,
    seed: u64,
    bytes: &[u8],
    epoch: ScenarioEpoch,
) -> Result<Source, String> {
    let topology = generate_topology(card, seed).map_err(|e| e.to_string())?;
    let RunInputs {
        roster,
        timetable,
        admission,
        ..
    } = super::freight::from_bytes(bytes, &topology, key(2, 1)?, key(2, 2)?)?;
    let admission = admission.ok_or("freight source has no admitted departure consists")?;
    let (script, operating_plan, _) = script(
        &topology,
        roster,
        &timetable,
        admission.input,
        epoch,
        operating::Operation::Owner,
    )?;
    Ok(Source {
        topology,
        script,
        complements: BTreeMap::from([
            (key(2, 1)?, (admission.locomotives[0], admission.powered[0])),
            (key(2, 2)?, (admission.locomotives[1], admission.powered[1])),
        ]),
        requested_departures: BTreeMap::from([
            (key(2, 1)?, admission.requested_departures[0]),
            (key(2, 2)?, admission.requested_departures[1]),
        ]),
        options: ReplayOptions {
            switches: admission.switches,
            departures: Some(admission.departures),
            operating_plan: Some(operating_plan),
        },
    })
}

pub(super) fn script(
    topology: &GeneratedTopology,
    roster: EntityRoster,
    timetable: &ServiceTimetable,
    input: ContentHash,
    epoch: ScenarioEpoch,
    operation: operating::Operation,
) -> Result<(MovementScript, OperatingPlan, Value), String> {
    let edges: BTreeMap<_, _> = topology
        .graph
        .edges()
        .iter()
        .map(|&(link, from, to)| (link, (from, to)))
        .collect();
    let mut units = BTreeMap::new();
    let mut resources = Vec::new();
    for (i, &span) in topology.graph.spans().iter().enumerate() {
        let number = u32::try_from(i + 1).map_err(|_| "too many track resources")?;
        let unit = UnitId::new_checked(number);
        let (from, to) = *edges
            .get(&span.link().link)
            .ok_or("span has no physical edge")?;
        units.insert(span.link().link, unit);
        resources.push(TrackResource {
            unit,
            span,
            from,
            to,
        });
    }
    let mut runs = vec![
        train_run(key(2, 1)?, timetable.east(), &units)?,
        train_run(key(2, 2)?, timetable.west(), &units)?,
    ];
    let (plan, report) = operating::build(
        topology.digest(),
        epoch.id(),
        &resources,
        &mut runs,
        operation,
    )?;
    Ok((
        MovementScript {
            input,
            epoch,
            resources,
            roster,
            runs,
        },
        plan,
        report,
    ))
}
