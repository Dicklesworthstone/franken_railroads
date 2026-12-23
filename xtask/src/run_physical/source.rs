//! Shared physical source for the standalone replay and freight execution.
//! Both paths use the same admitted consists, force model, track reservations,
//! operating-rights checks, and terminal tail-clear events.
pub(crate) use super::operating::Operation;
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

/// The standalone physical runner and offline ensembles share one synthetic
/// elapsed-time epoch, so their per-world traces can be compared directly.
pub(crate) fn elapsed_epoch() -> ScenarioEpoch {
    ScenarioEpoch::new(
        UtcMillis::new(0),
        ContentHash::hash(b"frr.synthetic.elapsed-time/v1"),
    )
}

/// The composed journey tests need the editable meet before replay admission.
#[cfg(test)]
pub(crate) fn meet(card: &str, seed: u64) -> Result<Source, String> {
    let topology = generate_topology(card, seed).map_err(|e| e.to_string())?;
    let east = key(2, 1)?;
    let west = key(2, 2)?;
    let RunInputs {
        roster,
        specs,
        timetable,
        ..
    } = fixed_meet(&topology, east, west)?;
    let (script, operating_plan, _) = script(
        &topology,
        roster,
        &timetable,
        topology.digest(),
        elapsed_epoch(),
        operating::Operation::Owner,
    )?;
    Ok(Source {
        topology,
        script,
        options: ReplayOptions {
            possessions: Vec::new(),
            handoffs: Vec::new(),
            switches: Vec::new(),
            departures: None,
            operating_plan: Some(operating_plan),
        },
        complements: BTreeMap::new(),
        requested_departures: BTreeMap::from([(east, specs[0].ready), (west, specs[1].ready)]),
    })
}

/// Select each composed run's explicitly declared synthetic transit rights.
/// The input run names its commercial carrier; the selected assignment keeps
/// that identity while the run is assigned its actual physical operator.
pub(crate) fn declared_plan(
    topology: &GeneratedTopology,
    epoch: ScenarioEpoch,
    resources: &[TrackResource],
    runs: &mut [TrainRun],
    declarations: &[(EntityKey, Operation)],
) -> Result<OperatingPlan, String> {
    operating::build_declared(topology.digest(), epoch.id(), resources, runs, declarations)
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
            possessions: Vec::new(),
            handoffs: Vec::new(),
            switches: admission.switches,
            departures: Some(admission.departures),
            operating_plan: Some(operating_plan),
        },
    })
}

fn script(
    topology: &GeneratedTopology,
    roster: EntityRoster,
    timetable: &ServiceTimetable,
    input: ContentHash,
    epoch: ScenarioEpoch,
    operation: operating::Operation,
) -> Result<(MovementScript, OperatingPlan, Value), String> {
    let mut script = route(topology, roster, timetable, input, epoch)?;
    let (plan, report) = admit(topology, &mut script, operation)?;
    Ok((script, plan, report))
}

/// Transit declarations bind every time in the actual route. Call only
/// after a maintenance calendar has imposed any origin holds.
pub(super) fn admit(
    topology: &GeneratedTopology,
    script: &mut MovementScript,
    operation: Operation,
) -> Result<(OperatingPlan, Value), String> {
    operating::build(
        topology.digest(),
        script.epoch.id(),
        &script.resources,
        &mut script.runs,
        operation,
    )
}

/// Every physical program uses the same stable unit numbering for a topology.
pub(crate) fn track_resources(topology: &GeneratedTopology) -> Result<Vec<TrackResource>, String> {
    let edges: BTreeMap<_, _> = topology
        .graph
        .edges()
        .iter()
        .map(|&(link, from, to)| (link, (from, to)))
        .collect();
    let mut resources = Vec::new();
    for (i, &span) in topology.graph.spans().iter().enumerate() {
        let number = u32::try_from(i + 1).map_err(|_| "too many track resources")?;
        let unit = UnitId::new_checked(number);
        let (from, to) = *edges
            .get(&span.link().link)
            .ok_or("span has no physical edge")?;
        resources.push(TrackResource {
            unit,
            span,
            from,
            to,
        });
    }
    Ok(resources)
}

pub(super) fn route(
    topology: &GeneratedTopology,
    roster: EntityRoster,
    timetable: &ServiceTimetable,
    input: ContentHash,
    epoch: ScenarioEpoch,
) -> Result<MovementScript, String> {
    let resources = track_resources(topology)?;
    let units = resources
        .iter()
        .map(|r| (r.span.link().link, r.unit))
        .collect();
    let runs = vec![
        train_run(key(2, 1)?, timetable.east(), &units)?,
        train_run(key(2, 2)?, timetable.west(), &units)?,
    ];
    Ok(MovementScript {
        input,
        epoch,
        resources,
        roster,
        runs,
    })
}
