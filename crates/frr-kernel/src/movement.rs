//! Deterministic physical replay of an admitted timetable on exclusive units.
//!
//! Head entry, head exit and rear clearance are separate events. Reservations
//! and progress commit with the scheduler record. The caller supplies physical
//! timing. Optional issued legs enforce declared scenario operating rights at
//! admission and every entry. Optional crew calls bind named employees to each run.
//! Internal path anchors are exclusive turnout boundaries. Their protected
//! intervals are checked independently before this fixed timetable is admitted;
//! the caller provides off-network staging at each run's terminal endpoints.

use crate::{
    EntityKey, EventKey, KernelFault, Phase, Tick,
    authority::{PhysicalAuthority, Reservation, UnitClaim, UnitSpec},
    entity::EntityRoster,
    frontier::{Frontier, FrontierLimits},
    scheduler::{Payload, Request, Scheduler, SchedulerConfig},
    snapshot::Checkpoint,
};
use frr_core::{
    ContentHash,
    key::{EntityKind, EntityKindRegistry, GrantId, RailroadId, UnitId},
    quantity::{CarMm, KgMm, Mm},
    time::ScenarioEpoch,
};
use frr_net_schema::{AnchorId, LinkId, LinkVersionRef, Measure, SpanRef, TrackSlot};
use frr_plan::power::PowerPlan;
use std::collections::BTreeMap;

mod arrivals;
pub use arrivals::{CarArrival, CarDeparture};
pub mod connection;
mod crew;
mod crew_duties;
mod crew_release;
mod crew_relief;
mod crew_transport;
pub mod dispatch;
pub mod execution;
pub mod interchange;
use crew::BoundCrews;
pub use crew::{CrewCoverage, CrewDistrict, CrewMovementPlan, TrainCrewAssignment, TrainCrewJob};
use crew_duties::BoundCrewDuties;
pub use crew_duties::{CrewDutyActivity, CrewDutyAudit, CrewDutyJournal, CrewOpenActivity};
pub use crew_release::CrewReleaseTransport;
pub use crew_relief::{CrewRelief, CrewReliefEvent};
pub use crew_transport::{CrewDutyProgram, CrewTransport, CrewTransportEvent};
use interchange::BoundInterchange;
pub use interchange::{AdmittedHandoff, CustodyInterval, CustodyTransfer, HandoffEvent};
mod departures;
pub use departures::DepartureConsist;
mod equipment;
use equipment::BoundEquipment;
pub use equipment::{EquipmentAssignment, EquipmentFacts, EquipmentPlan};
mod operating;
pub use operating::{OperatingAssignment, OperatingPlan};
pub mod fuel;
use fuel::BoundFuel;
pub use fuel::{
    FUEL_DENOMINATOR, FuelError, FuelEvent, FuelEventKind, FuelNotch, FuelPad, FuelPadState,
    FuelPlan, FuelRateCard, FuelRefuel, FuelState, FuelSupply, FuelTank, FuelTankState,
};
mod power;
pub use power::LocomotiveState;
use power::{BoundPower, PowerState};
mod possession;
use possession::BoundPossessions;
pub use possession::{PossessionEvent, PossessionStage, ScheduledPossession};
mod switches;
use switches::ReplayEvent;
pub use switches::{CommittedSwitch, ScheduledSwitch};
mod turnouts;
mod wire;
use wire::{Progress, ReplayState, RunProgress};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackResource {
    pub unit: UnitId,
    pub span: SpanRef,
    pub from: AnchorId,
    pub to: AnchorId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunStep {
    pub unit: UnitId,
    pub from: AnchorId,
    pub to: AnchorId,
    pub enter: Tick,
    pub exit: Tick,
    pub clear: Tick,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrainRun {
    pub train: EntityKey,
    pub railroad: RailroadId,
    pub steps: Vec<RunStep>,
}

#[derive(Clone, Debug)]
pub struct MovementScript {
    pub input: ContentHash,
    pub epoch: ScenarioEpoch,
    pub resources: Vec<TrackResource>,
    pub roster: EntityRoster,
    pub runs: Vec<TrainRun>,
}

/// Independently supplied admission inputs. Combining them preserves both the
/// post-switch consist checks and the issued-leg scope in replay and restore.
#[derive(Clone, Debug, Default)]
pub struct ReplayOptions {
    pub switches: Vec<ScheduledSwitch>,
    pub handoffs: Vec<AdmittedHandoff>,
    pub possessions: Vec<ScheduledPossession>,
    pub departures: Option<Vec<DepartureConsist>>,
    pub operating_plan: Option<OperatingPlan>,
}

/// Scenario-authored eligibility checks for physical entry and checkpoint replay.
#[derive(Clone, Debug, Default)]
pub struct ReplayGuards {
    pub equipment: Option<EquipmentPlan>,
    pub crews: Option<CrewMovementPlan>,
    pub power: Option<PowerPlan>,
    pub fuel: Option<FuelPlan>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MovementStage {
    Enter,
    HeadExit,
    RearClear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MovementObservation {
    pub train: EntityKey,
    pub unit: UnitId,
    pub step: u32,
    pub stage: MovementStage,
}

/// The TrainMovement fields from the quantity-only usage contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrainMovement {
    pub train: EntityKey,
    pub unit: UnitId,
    pub railroad: RailroadId,
    pub mm: u64,
    pub gross_kg: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovementReport {
    pub events: u64,
    pub pending: usize,
    pub frontier: Option<EventKey>,
    pub kg_mm: KgMm,
    pub distance_mm: u128,
    pub car_mm: CarMm,
    pub cars: usize,
    pub trace: ContentHash,
}

#[derive(Debug)]
pub enum MovementError {
    Script(&'static str),
    Kernel(KernelFault),
    Authority(crate::authority::AuthorityError),
    Roster(crate::entity::EntityError),
    Rights(frr_net_schema::rights::RightsFinding),
    CrewRoster(frr_crew::roster::RosterError),
    CrewHold {
        train: EntityKey,
        candidates: Vec<frr_crew::roster::CandidateRejection>,
    },
    /// The caller's selected employees fail the issued job on proposal facts.
    /// Another eligible crew is never substituted for a named assignment.
    CrewProposal {
        train: EntityKey,
        member: Option<(frr_crew::roster::Role, EntityKey)>,
        reason: frr_crew::roster::RosterRefusal,
    },
    CrewEntry {
        train: EntityKey,
        member: Option<(frr_crew::roster::Role, EntityKey)>,
        reason: frr_crew::roster::RosterRefusal,
    },
    /// RC-410 on the proposed, synthetic movement.
    EquipmentProposal(frr_plan::check::equipment::EquipmentFault),
    /// RC-731 on evaluator truth at entry. This record is private to replay.
    EquipmentEntry(frr_plan::check::equipment::EquipmentFault),
    /// The declared fleet or assignment fails the independent power checker.
    PowerProposal(frr_plan::power::PowerFault),
    /// Checked power does not describe these exact physical runs and consists.
    PowerBinding {
        train: EntityKey,
        reason: &'static str,
    },
    /// Committed locomotive custody prevents this physical entry or release.
    PowerEntry {
        train: EntityKey,
        locomotive: EntityKey,
        reason: &'static str,
    },
    Fuel(FuelError),
    Interchange(interchange::HandoffError),
    /// Fixed-timetable admission found two internal route transitions using
    /// the same turnout before rear release. No replay has been constructed.
    /// Step indices name the outgoing entries in the corresponding train runs.
    TurnoutConflict {
        anchor: AnchorId,
        first_train: EntityKey,
        first_step: u32,
        second_train: EntityKey,
        second_step: u32,
    },
    Overflow,
    Snapshot,
}
impl std::fmt::Display for MovementError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Self::TurnoutConflict {
            anchor,
            first_train,
            first_step,
            second_train,
            second_step,
        } = self
        {
            return write!(
                f,
                "physical movement replay admission: turnout {anchor:?} overlaps between \
                 train {first_train:?} step {first_step} and train {second_train:?} step {second_step}"
            );
        }
        match self {
            Self::CrewHold { .. } | Self::CrewRoster(_) => {
                write!(f, "physical movement replay: crew dispatch: {self:?}")
            }
            Self::CrewProposal {
                train,
                member: Some((role, id)),
                reason,
            } => write!(
                f,
                "named crew proposal refused for {train:?}, {role:?} {id:?}: {reason:?}"
            ),
            Self::CrewProposal {
                train,
                member: None,
                reason,
            } => write!(f, "named crew proposal refused for {train:?}: {reason:?}"),
            Self::CrewEntry {
                train,
                member: Some((role, id)),
                reason,
            } => write!(
                f,
                "crew entry refused for {train:?}, {role:?} {id:?}: {reason:?}"
            ),
            Self::CrewEntry {
                train,
                member: None,
                reason,
            } => write!(f, "crew entry refused for {train:?}: {reason:?}"),
            Self::EquipmentProposal(fault) => write!(f, "RC-410 equipment proposal: {fault:?}"),
            Self::EquipmentEntry(fault) => write!(f, "RC-731 equipment entry: {fault:?}"),
            Self::Fuel(fault) => fault.fmt(f),
            _ => write!(f, "physical movement replay: {self:?}"),
        }
    }
}
impl std::error::Error for MovementError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Fuel(fault) => Some(fault),
            _ => None,
        }
    }
}

/// An attempted event, distinct from the last committed frontier. Only a
/// refusal exposes this key, never a successful pause before a future event.
#[derive(Debug)]
pub struct MovementRefusal {
    pub event: EventKey,
    pub cause: MovementError,
}

impl std::fmt::Display for MovementRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let key = self.event;
        write!(
            f,
            "{} at_ms={} round={} phase={:?} target={:016x} origin={:016x} oseq={}",
            self.cause,
            key.t.get(),
            key.round,
            key.phase,
            key.target.raw(),
            key.origin.raw(),
            key.oseq
        )
    }
}

impl std::error::Error for MovementRefusal {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.cause)
    }
}
impl From<KernelFault> for MovementError {
    fn from(value: KernelFault) -> Self {
        Self::Kernel(value)
    }
}
impl From<crate::authority::AuthorityError> for MovementError {
    fn from(value: crate::authority::AuthorityError) -> Self {
        Self::Authority(value)
    }
}
impl From<crate::entity::EntityError> for MovementError {
    fn from(value: crate::entity::EntityError) -> Self {
        Self::Roster(value)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MovementEvent {
    run: u32,
    step: u32,
    stage: MovementStage,
}
impl Payload for MovementEvent {
    fn kind(&self) -> u8 {
        1
    } // EventKind::Train, §15.5.
    fn encode(&self) -> Vec<u8> {
        let mut bytes = vec![1, self.stage.tag()];
        bytes.extend_from_slice(&self.run.to_be_bytes());
        bytes.extend_from_slice(&self.step.to_be_bytes());
        bytes
    }
    fn decode(bytes: &[u8]) -> Result<Self, KernelFault> {
        if bytes.len() != 10 || bytes[0] != 1 {
            return Err(KernelFault::InvalidSnapshot("movement payload"));
        }
        Ok(Self {
            run: u32::from_be_bytes(bytes[2..6].try_into().expect("fixed field")),
            step: u32::from_be_bytes(bytes[6..10].try_into().expect("fixed field")),
            stage: MovementStage::from_tag(bytes[1])
                .ok_or(KernelFault::InvalidSnapshot("movement stage"))?,
        })
    }
}
impl MovementStage {
    fn tag(self) -> u8 {
        match self {
            Self::Enter => 0,
            Self::HeadExit => 1,
            Self::RearClear => 2,
        }
    }
    fn from_tag(tag: u8) -> Option<Self> {
        match tag {
            0 => Some(Self::Enter),
            1 => Some(Self::HeadExit),
            2 => Some(Self::RearClear),
            _ => None,
        }
    }
    fn phase(self) -> Phase {
        match self {
            Self::RearClear => Phase::Release,
            _ => Phase::Movement,
        }
    }
}

pub struct MovementReplay {
    script: MovementScript,
    scheduler: Scheduler<ReplayEvent>,
    switch_plan: Vec<ScheduledSwitch>,
    /// Exact keys returned when the immutable switch schedule was admitted.
    /// The validated scheduler frontier distinguishes actual commits from
    /// future work; restore reconstructs and verifies the same keys.
    switch_keys: Vec<EventKey>,
    possession_plan: BoundPossessions,
    possession_keys: Vec<EventKey>,
    interchange: BoundInterchange,
    interchange_key: EntityKey,
    movement_observations: Vec<usize>,
    movement_usage: Vec<usize>,
    departures: Option<Vec<DepartureConsist>>,
    operating_plan: Option<OperatingPlan>,
    equipment: Option<BoundEquipment>,
    crews: Option<BoundCrews>,
    crew_duties: Option<BoundCrewDuties>,
    crew_duty_key: EntityKey,
    power: Option<BoundPower>,
    power_key: EntityKey,
    fuel: Option<BoundFuel>,
    fuel_key: EntityKey,
    fuel_action_keys: Vec<EventKey>,
    fuel_events: Vec<FuelEvent>,
    roster_key: EntityKey,
    input_digest: ContentHash,
    resources: BTreeMap<UnitId, TrackResource>,
    specs: Vec<UnitSpec>,
    state_key: EntityKey,
}

impl MovementReplay {
    pub fn new(script: MovementScript) -> Result<Self, MovementError> {
        Self::with_switches(script, Vec::new())
    }

    /// Run an admitted timetable with physical yard work before departure or
    /// after final tail clearance. Input times remain fixed during this replay.
    pub fn with_switches(
        script: MovementScript,
        switch_plan: Vec<ScheduledSwitch>,
    ) -> Result<Self, MovementError> {
        Self::assemble(
            script,
            switch_plan,
            Vec::new(),
            Vec::new(),
            None,
            None,
            ReplayGuards::default(),
        )
    }

    /// Admit explicit replacement timings for the ordered, post-switch consists.
    /// All runs use their supplied constant speeds, including terminal runout.
    pub fn with_departures(
        script: MovementScript,
        switch_plan: Vec<ScheduledSwitch>,
        departures: Vec<DepartureConsist>,
    ) -> Result<Self, MovementError> {
        Self::assemble(
            script,
            switch_plan,
            Vec::new(),
            Vec::new(),
            Some(departures),
            None,
            ReplayGuards::default(),
        )
    }

    /// Enforce one complete issued leg per train before granting track, then
    /// recheck the actual operator, direction and event time at every entry.
    pub fn with_operating_plan(
        script: MovementScript,
        switch_plan: Vec<ScheduledSwitch>,
        plan: OperatingPlan,
    ) -> Result<Self, MovementError> {
        Self::assemble(
            script,
            switch_plan,
            Vec::new(),
            Vec::new(),
            None,
            Some(plan),
            ReplayGuards::default(),
        )
    }

    pub fn with_options(
        script: MovementScript,
        options: ReplayOptions,
    ) -> Result<Self, MovementError> {
        Self::assemble(
            script,
            options.switches,
            options.handoffs,
            options.possessions,
            options.departures,
            options.operating_plan,
            ReplayGuards::default(),
        )
    }

    /// Bind each run's checked equipment proposal and separately supplied entry
    /// facts to the replay identity alongside switches and operating rights.
    pub fn with_equipment(
        script: MovementScript,
        options: ReplayOptions,
        equipment: EquipmentPlan,
    ) -> Result<Self, MovementError> {
        Self::with_guards(
            script,
            options,
            ReplayGuards {
                equipment: Some(equipment),
                ..ReplayGuards::default()
            },
        )
    }

    pub fn restore_with_equipment(
        script: MovementScript,
        options: ReplayOptions,
        equipment: EquipmentPlan,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, MovementError> {
        Self::with_equipment(script, options, equipment)?.restore_prefix(bytes, digest)
    }

    pub fn with_guards(
        script: MovementScript,
        options: ReplayOptions,
        guards: ReplayGuards,
    ) -> Result<Self, MovementError> {
        Self::assemble(
            script,
            options.switches,
            options.handoffs,
            options.possessions,
            options.departures,
            options.operating_plan,
            guards,
        )
    }

    pub fn restore_with_guards(
        script: MovementScript,
        options: ReplayOptions,
        guards: ReplayGuards,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, MovementError> {
        Self::with_guards(script, options, guards)?.restore_prefix(bytes, digest)
    }

    /// Preserve an external scheduler's exact crew selections. A crew plan is
    /// required and every issued call must have exactly one named assignment.
    /// Both proposal admission and actual entry use the ordinary named roster
    /// checks, including all fixed jobs in delivered-call order.
    pub fn with_named_crews(
        script: MovementScript,
        options: ReplayOptions,
        guards: ReplayGuards,
        assignments: Vec<TrainCrewAssignment>,
    ) -> Result<Self, MovementError> {
        Self::assemble_named(
            script,
            options.switches,
            options.handoffs,
            options.possessions,
            options.departures,
            options.operating_plan,
            guards,
            Some(assignments),
            false,
            CrewDutyProgram::default(),
        )
    }

    pub fn restore_with_named_crews(
        script: MovementScript,
        options: ReplayOptions,
        guards: ReplayGuards,
        assignments: Vec<TrainCrewAssignment>,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, MovementError> {
        Self::with_named_crews(script, options, guards, assignments)?.restore_prefix(bytes, digest)
    }

    pub fn crew_coverage(&self) -> &[CrewCoverage] {
        self.crews
            .as_ref()
            .map_or(&[], |bound| bound.coverage.as_slice())
    }

    /// Admit individual locomotive assignments alongside optional equipment
    /// evidence. Power is acquired on first entry and remains held through the
    /// final rear-clearance commit, then waits its declared turnaround.
    /// Use `with_guards` when this replay also needs named crew coverage.
    pub fn with_resources(
        script: MovementScript,
        options: ReplayOptions,
        equipment: Option<EquipmentPlan>,
        power: Option<PowerPlan>,
    ) -> Result<Self, MovementError> {
        Self::with_guards(
            script,
            options,
            ReplayGuards {
                equipment,
                crews: None,
                power,
                fuel: None,
            },
        )
    }

    pub fn restore_with_resources(
        script: MovementScript,
        options: ReplayOptions,
        equipment: Option<EquipmentPlan>,
        power: Option<PowerPlan>,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, MovementError> {
        Self::with_resources(script, options, equipment, power)?.restore_prefix(bytes, digest)
    }

    fn assemble(
        script: MovementScript,
        switch_plan: Vec<ScheduledSwitch>,
        handoffs: Vec<AdmittedHandoff>,
        possessions: Vec<ScheduledPossession>,
        departures: Option<Vec<DepartureConsist>>,
        operating_plan: Option<OperatingPlan>,
        guards: ReplayGuards,
    ) -> Result<Self, MovementError> {
        Self::assemble_named(
            script,
            switch_plan,
            handoffs,
            possessions,
            departures,
            operating_plan,
            guards,
            None,
            false,
            CrewDutyProgram::default(),
        )
    }

    fn assemble_named(
        mut script: MovementScript,
        mut switch_plan: Vec<ScheduledSwitch>,
        handoffs: Vec<AdmittedHandoff>,
        possessions: Vec<ScheduledPossession>,
        mut departures: Option<Vec<DepartureConsist>>,
        mut operating_plan: Option<OperatingPlan>,
        guards: ReplayGuards,
        crew_assignments: Option<Vec<TrainCrewAssignment>>,
        execute_crew_duties: bool,
        crew_program: CrewDutyProgram,
    ) -> Result<Self, MovementError> {
        if crew_assignments.is_some() && guards.crews.is_none() {
            return Err(MovementError::Script(
                "named crew assignments require a crew movement plan",
            ));
        }
        script
            .resources
            .sort_unstable_by_key(|resource| resource.unit);
        script.runs.sort_unstable_by_key(|run| run.train);
        validate_script(&script)?;
        let possession_plan = BoundPossessions::new(&script, possessions)?;
        for run in &script.runs {
            if script.roster.is_forming(run.train) && departures.is_none() {
                return Err(MovementError::Script(
                    "forming freight movement requires an admitted departure consist",
                ));
            }
            if script.roster.is_locomotive_only(run.train) {
                let departure = departures
                    .as_ref()
                    .and_then(|rows| rows.iter().find(|row| row.train == run.train))
                    .ok_or(MovementError::Script(
                        "locomotive-only movement requires an admitted departure consist",
                    ))?;
                departure.verify(&script.roster)?;
            }
        }
        let specs = script
            .resources
            .iter()
            .map(|resource| UnitSpec {
                id: resource.unit,
                capacity: 1,
                clear_length: resource.span.length(),
                segment: None,
                conflicts: Vec::new(),
            })
            .collect::<Vec<_>>();
        let authority = PhysicalAuthority::new(specs.clone(), Vec::new())?;
        let movement_digest = switches::bind(&script, &mut switch_plan)?;
        let interchange =
            BoundInterchange::new(script.epoch, handoffs).map_err(MovementError::Interchange)?;
        interchange
            .authenticate_carriers(&script, operating_plan.as_ref())
            .map_err(MovementError::Interchange)?;
        let movement_digest = interchange.binding(movement_digest);
        let physical_digest = match &mut departures {
            Some(rows) => departures::admit(
                &script,
                &switch_plan,
                rows,
                movement_digest,
                &interchange,
                operating_plan.as_ref(),
            )?,
            None => movement_digest,
        };
        let input_digest = match &mut operating_plan {
            Some(plan) => plan.bind(&script, physical_digest)?,
            None => physical_digest,
        };
        let power = guards
            .power
            .map(|plan| {
                BoundPower::bind(
                    plan,
                    &script,
                    departures.as_deref(),
                    guards.equipment.as_ref(),
                )
            })
            .transpose()?;
        let fuel = guards
            .fuel
            .map(|plan| BoundFuel::bind(plan, &script, power.as_ref()))
            .transpose()?;
        let equipment = guards
            .equipment
            .map(|plan| plan.bind(&script, departures.as_deref(), input_digest))
            .transpose()?;
        let input_digest = equipment.as_ref().map_or(input_digest, |plan| plan.digest);
        let crews = guards
            .crews
            .map(|plan| {
                if crew_program.reliefs.is_empty()
                    && crew_program.transports.is_empty()
                    && crew_program.release_transports.is_empty()
                {
                    match crew_assignments {
                        Some(assignments) => plan.bind_named(&script, input_digest, assignments),
                        None => plan.bind(&script, input_digest),
                    }
                } else {
                    plan.bind_program(&script, input_digest, crew_assignments, crew_program)
                }
            })
            .transpose()?;
        let input_digest = crews.as_ref().map_or(input_digest, |plan| plan.digest);
        let input_digest = power
            .as_ref()
            .map_or(input_digest, |plan| plan.binding(input_digest));
        let crew_duties = if execute_crew_duties {
            Some(BoundCrewDuties::new(crews.as_ref().ok_or(
                MovementError::Script("crew duty execution requires a crew movement plan"),
            )?)?)
        } else {
            None
        };
        let input_digest = crew_duties
            .as_ref()
            .map_or(input_digest, |plan| plan.binding(input_digest));
        let input_digest = possession_plan.binding(input_digest);
        let input_digest = fuel
            .as_ref()
            .map_or(input_digest, |plan| plan.binding(input_digest));
        let config = SchedulerConfig::new(input_digest, script.epoch, FrontierLimits::DEFAULT, [])?;
        let registry =
            EntityKindRegistry::built_in().map_err(|_| MovementError::Script("entity registry"))?;
        let kind = EntityKind::new_checked(1, registry)
            .map_err(|_| MovementError::Script("scenario kind"))?;
        let state_key =
            EntityKey::new_checked(kind, 0).map_err(|_| MovementError::Script("scenario key"))?;
        let roster_key =
            EntityKey::new_checked(kind, 1).map_err(|_| MovementError::Script("roster key"))?;
        let power_key =
            EntityKey::new_checked(kind, 2).map_err(|_| MovementError::Script("power key"))?;
        let interchange_key = EntityKey::new_checked(kind, 3)
            .map_err(|_| MovementError::Script("interchange key"))?;
        let crew_duty_key =
            EntityKey::new_checked(kind, 4).map_err(|_| MovementError::Script("crew duty key"))?;
        let fuel_key =
            EntityKey::new_checked(kind, 5).map_err(|_| MovementError::Script("fuel key"))?;
        let state = ReplayState::new(authority);
        let mut records = vec![(state_key, state.encode())];
        if let Some(plan) = &crew_duties {
            records.push((crew_duty_key, plan.initial_bytes()?));
        }
        if let Some(plan) = &power {
            records.push((power_key, plan.initial().encode()));
        }
        if let Some(plan) = &fuel {
            records.push((fuel_key, plan.initial().encode()));
        }
        if !switch_plan.is_empty() || !interchange.is_empty() {
            records.push((roster_key, script.roster.encode()));
        }
        if !interchange.is_empty() {
            records.push((interchange_key, interchange.state_bytes()));
        }
        records.extend(
            script
                .runs
                .iter()
                .map(|run| (run.train, RunProgress::new(run.steps.len()).encode())),
        );
        let mut scheduler = Scheduler::new(config, records)?;
        for (run_index, run) in script.runs.iter().enumerate() {
            let mut requests = Vec::new();
            for (step_index, step) in run.steps.iter().enumerate() {
                for (stage, at) in [
                    (MovementStage::Enter, step.enter),
                    (MovementStage::HeadExit, step.exit),
                    (MovementStage::RearClear, step.clear),
                ] {
                    requests.push(Request {
                        at,
                        phase: stage.phase(),
                        target: run.train,
                        payload: ReplayEvent::Movement(MovementEvent {
                            run: run_index as u32,
                            step: step_index as u32,
                            stage,
                        }),
                    });
                }
            }
            scheduler.enqueue(Frontier::EMPTY, run.train, requests)?;
        }
        let mut switch_keys = Vec::with_capacity(switch_plan.len());
        for (index, visit) in switch_plan.iter().enumerate() {
            let keys = scheduler.enqueue(
                Frontier::EMPTY,
                visit.work.train,
                vec![Request {
                    at: visit.at,
                    phase: Phase::Yard,
                    target: visit.work.train,
                    payload: ReplayEvent::Switch(index as u32),
                }],
            )?;
            switch_keys.push(*keys.first().expect("one admitted switch request"));
        }
        interchange
            .enqueue(&mut scheduler)
            .map_err(MovementError::Interchange)?;
        let possession_keys = possession_plan.enqueue(&mut scheduler)?;
        if let Some(plan) = &crew_duties {
            plan.enqueue(&mut scheduler)?;
        }
        if let Some(plan) = &fuel {
            plan.enqueue(&mut scheduler, fuel_key)?;
        }
        let resources = script
            .resources
            .iter()
            .cloned()
            .map(|r| (r.unit, r))
            .collect();
        Ok(Self {
            script,
            scheduler,
            resources,
            specs,
            state_key,
            switch_plan,
            switch_keys,
            possession_plan,
            possession_keys,
            interchange,
            interchange_key,
            movement_observations: Vec::new(),
            movement_usage: Vec::new(),
            departures,
            operating_plan,
            equipment,
            crews,
            crew_duties,
            crew_duty_key,
            power,
            power_key,
            fuel,
            fuel_key,
            fuel_action_keys: Vec::new(),
            fuel_events: Vec::new(),
            roster_key,
            input_digest,
        })
    }

    pub fn step(&mut self) -> Result<Option<EventKey>, MovementError> {
        self.step_with_context().map_err(|failure| failure.cause)
    }

    /// Spend one event attempt and retain its identity on refusal. Sliced
    /// runners can still poll for cancellation before every attempt.
    pub fn step_with_context(&mut self) -> Result<Option<EventKey>, MovementRefusal> {
        let Some((key, event)) = self.scheduler.next().map(|(key, event)| (key, *event)) else {
            return Ok(None);
        };
        self.step_event(key, event)
            .map_err(|cause| MovementRefusal { event: key, cause })
    }

    fn step_event(
        &mut self,
        key: EventKey,
        event: ReplayEvent,
    ) -> Result<Option<EventKey>, MovementError> {
        let event = match event {
            ReplayEvent::Movement(event) => event,
            ReplayEvent::Switch(index) => return self.commit_switch(key, index),
            ReplayEvent::Handoff(attempt, index) => {
                return self.commit_handoff(key, attempt, index);
            }
            ReplayEvent::CrewDuty(index) => return self.commit_crew_duty(key, index),
            ReplayEvent::CrewRelief(index) => return self.commit_crew_relief(key, index),
            ReplayEvent::CrewDue(assignment, activity) => {
                return self.commit_crew_due(key, assignment, activity);
            }
            ReplayEvent::Possession(index) => return self.commit_possession(key, index),
            ReplayEvent::Fuel(index) => return self.commit_fuel(key, index),
        };
        let (next, progress, usage, power) = self.prepare(event, key.t)?;
        let (fuel, fuel_events) = self.prepare_fuel_movement(event, key, power.as_ref())?;
        let mut writes = BTreeMap::from([
            (self.state_key, next.encode()),
            (key.target, progress.encode()),
        ]);
        if let Some(power) = power {
            writes.insert(self.power_key, power.encode());
        }
        if let Some(fuel) = fuel {
            writes.insert(self.fuel_key, fuel.encode());
        }
        let observation = arrivals::encode(&self.script, event)?;
        let movement_usage = usage.is_some();
        let usage: Vec<_> = usage
            .into_iter()
            .map(|usage| usage.encode())
            .chain(fuel_events.iter().map(FuelEvent::usage_bytes))
            .collect();
        let observation_index = self.scheduler.observations().len();
        let usage_index = self.scheduler.usage().len();
        let committed = self.scheduler.dispatch(
            |view, txn| {
                if view.key() != key || *view.payload() != ReplayEvent::Movement(event) {
                    return Err(KernelFault::StaleBoundary);
                }
                for (&target, record) in &writes {
                    txn.write(target, record.clone());
                }
                txn.observe(observation.clone());
                for usage in &usage {
                    txn.record_usage(usage.clone());
                }
                Ok(())
            },
            |_, txn| {
                let valid = txn.writes().eq(writes
                    .iter()
                    .map(|(&target, record)| (target, record.as_slice())))
                    && txn.scheduled().is_empty()
                    && txn.observations() == std::slice::from_ref(&observation)
                    && txn.usage().iter().eq(usage.iter());
                if valid {
                    Ok(())
                } else {
                    Err(KernelFault::InvariantBreach { po: 19, at: key })
                }
            },
        )?;
        if committed.is_some() {
            self.movement_observations.push(observation_index);
            if movement_usage {
                self.movement_usage.push(usage_index);
            }
            self.fuel_events.extend(fuel_events);
        }
        Ok(committed)
    }

    fn state(&self) -> Result<ReplayState, MovementError> {
        let bytes = self
            .scheduler
            .record(self.state_key)
            .ok_or(MovementError::Snapshot)?;
        ReplayState::decode(bytes, &self.specs)
    }

    fn power_record(&self) -> Result<Option<PowerState>, MovementError> {
        self.power
            .as_ref()
            .map(|plan| {
                let bytes = self
                    .scheduler
                    .record(self.power_key)
                    .ok_or(MovementError::Snapshot)?;
                plan.decode(bytes)
            })
            .transpose()
    }

    fn prepare(
        &self,
        event: MovementEvent,
        at: Tick,
    ) -> Result<
        (
            ReplayState,
            RunProgress,
            Option<TrainMovement>,
            Option<PowerState>,
        ),
        MovementError,
    > {
        let mut state = self.state()?;
        let mut power = self.power_record()?;
        let run = self
            .script
            .runs
            .get(event.run as usize)
            .ok_or(MovementError::Snapshot)?;
        let step = run
            .steps
            .get(event.step as usize)
            .ok_or(MovementError::Snapshot)?;
        let bytes = self
            .scheduler
            .record(run.train)
            .ok_or(MovementError::Snapshot)?;
        let mut progress = RunProgress::decode(bytes, run.steps.len())?;
        let before = progress.states[event.step as usize];
        let departure = self
            .departures
            .as_ref()
            .map(|rows| &rows[event.run as usize]);
        let mut usage = None;
        match (event.stage, before) {
            (MovementStage::Enter, Progress::Pending) => {
                self.check_possession_entry(event.run as usize, event.step as usize, at)?;
                if let Some(crews) = &self.crews {
                    crews.check_entry(event.run as usize, event.step as usize, run, step, at)?;
                    self.check_committed_relief(event.run as usize, event.step as usize)?;
                }
                if event.step > 0
                    && !matches!(
                        progress.states[event.step as usize - 1],
                        Progress::Exited(_) | Progress::Cleared,
                    )
                {
                    return Err(MovementError::Snapshot);
                }
                if let (Some(plan), Some(power)) = (&self.power, &mut power) {
                    plan.enter(power, run, event.step == 0, at)?;
                }
                if let Some(plan) = &self.operating_plan {
                    let resource = self
                        .resources
                        .get(&step.unit)
                        .ok_or(MovementError::Snapshot)?;
                    plan.admit_entry(
                        run,
                        event.step as usize,
                        resource,
                        step,
                        at,
                        self.script.epoch.id(),
                    )?;
                }
                if let Some(plan) = &self.equipment {
                    let resource = self
                        .resources
                        .get(&step.unit)
                        .ok_or(MovementError::Snapshot)?;
                    plan.check_entry(
                        event.run as usize,
                        event.step as usize,
                        run,
                        resource,
                        step,
                        at,
                        &self.script.roster,
                        departure,
                    )?;
                }
                if event.step == 0
                    && let Some(row) = departure
                {
                    row.verify(&self.script.roster)?;
                }
                let length = match departure {
                    Some(row) => row.length()?,
                    None => self.script.roster.train_length(run.train)?,
                };
                let grant = state.authority.reserve(Reservation {
                    train: run.train,
                    length,
                    route: vec![UnitClaim {
                        unit: step.unit,
                        standing: false,
                    }],
                    directions: Vec::new(),
                })?;
                state.authority.enter(grant, step.unit, run.train)?;
                progress.states[event.step as usize] = Progress::Entered(grant);
            }
            (MovementStage::HeadExit, Progress::Entered(grant)) => {
                let distance = self.resources[&step.unit].span.length();
                let mass = match departure {
                    Some(row) => row.gross_mass()?,
                    None => self.script.roster.train_mass(run.train)?,
                };
                let cars = self
                    .script
                    .roster
                    .consist(run.train)
                    .ok_or(MovementError::Snapshot)?
                    .cars
                    .len();
                let cars = u64::try_from(cars).map_err(|_| MovementError::Overflow)?;
                let mass_distance = mass
                    .checked_mul_mm(distance)
                    .map_err(|_| MovementError::Overflow)?;
                let car_distance =
                    CarMm::from_movement(cars, distance).map_err(|_| MovementError::Overflow)?;
                state.kg_mm = state
                    .kg_mm
                    .checked_add(mass_distance)
                    .map_err(|_| MovementError::Overflow)?;
                state.car_mm = state
                    .car_mm
                    .checked_add(car_distance)
                    .map_err(|_| MovementError::Overflow)?;
                state.distance_mm = state
                    .distance_mm
                    .checked_add(u128::from(distance.get()))
                    .ok_or(MovementError::Overflow)?;
                progress.states[event.step as usize] = Progress::Exited(grant);
                usage = Some(TrainMovement {
                    train: run.train,
                    unit: step.unit,
                    railroad: run.railroad,
                    mm: distance.get(),
                    gross_kg: mass.get(),
                });
            }
            (MovementStage::RearClear, Progress::Exited(grant)) => {
                state.authority.tail_clear(grant, step.unit, run.train)?;
                if event.step as usize + 1 == run.steps.len()
                    && let (Some(plan), Some(power)) = (&self.power, &mut power)
                {
                    if progress.states[..event.step as usize]
                        .iter()
                        .any(|state| !matches!(state, Progress::Cleared))
                    {
                        return Err(MovementError::Snapshot);
                    }
                    plan.release(power, run, at)?;
                }
                progress.states[event.step as usize] = Progress::Cleared;
            }
            _ => return Err(MovementError::Snapshot),
        }
        state.events = state.events.checked_add(1).ok_or(MovementError::Overflow)?;
        Ok((state, progress, usage, power))
    }

    pub fn run(&mut self, max_events: u64) -> Result<MovementReport, MovementError> {
        self.run_to(None, max_events)
            .map_err(|failure| failure.cause)
    }

    /// Commit at most `max_events` events through the inclusive tick horizon.
    /// A pause never advances the frontier past the last actual commit.
    pub fn run_until(
        &mut self,
        until: Tick,
        max_events: u64,
    ) -> Result<MovementReport, MovementError> {
        self.run_until_with_context(until, max_events)
            .map_err(|failure| failure.cause)
    }

    /// Like `run_until`, retaining the precise attempted key on refusal.
    pub fn run_until_with_context(
        &mut self,
        until: Tick,
        max_events: u64,
    ) -> Result<MovementReport, MovementRefusal> {
        self.run_to(Some(until), max_events)
    }

    fn run_to(
        &mut self,
        until: Option<Tick>,
        max_events: u64,
    ) -> Result<MovementReport, MovementRefusal> {
        for _ in 0..max_events {
            let Some((event, &payload)) = self.scheduler.next() else {
                break;
            };
            if until.is_some_and(|until| event.t > until) {
                break;
            }
            self.step_event(event, payload)
                .map_err(|cause| MovementRefusal { event, cause })?;
        }
        Ok(self.report())
    }

    pub fn report(&self) -> MovementReport {
        let state = self.state().expect("replay only commits validated state");
        MovementReport {
            events: state.events,
            pending: self.scheduler.pending_len(),
            frontier: self.scheduler.frontier().last(),
            kg_mm: state.kg_mm,
            distance_mm: state.distance_mm,
            car_mm: state.car_mm,
            cars: self.script.roster.cars().len(),
            trace: self.scheduler.trace(),
        }
    }

    pub fn observations(
        &self,
    ) -> impl ExactSizeIterator<Item = (EventKey, MovementObservation)> + '_ {
        self.movement_observations.iter().map(|&index| {
            let row = &self.scheduler.observations()[index];
            let event = arrivals::decode(&row.body)
                .expect("validated movement observation")
                .event;
            let run = &self.script.runs[event.run as usize];
            (
                row.source,
                MovementObservation {
                    train: run.train,
                    unit: run.steps[event.step as usize].unit,
                    step: event.step,
                    stage: event.stage,
                },
            )
        })
    }

    pub fn usage(&self) -> impl ExactSizeIterator<Item = (EventKey, TrainMovement)> + '_ {
        self.movement_usage.iter().map(|&index| {
            let row = &self.scheduler.usage()[index];
            (
                row.source,
                TrainMovement::decode(&row.body).expect("validated movement usage"),
            )
        })
    }

    pub fn checkpoint(&self) -> Checkpoint {
        self.scheduler.checkpoint()
    }

    /// Replay the bounded committed prefix and compare the entire canonical
    /// checkpoint. A new digest alone cannot authorize an altered state, output
    /// record, origin counter or pending event.
    pub fn restore(
        script: MovementScript,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, MovementError> {
        Self::restore_with_switches(script, Vec::new(), bytes, digest)
    }

    pub fn restore_with_switches(
        script: MovementScript,
        switches: Vec<ScheduledSwitch>,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, MovementError> {
        Self::with_switches(script, switches)?.restore_prefix(bytes, digest)
    }

    pub fn restore_with_departures(
        script: MovementScript,
        switches: Vec<ScheduledSwitch>,
        departures: Vec<DepartureConsist>,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, MovementError> {
        Self::with_departures(script, switches, departures)?.restore_prefix(bytes, digest)
    }

    pub fn restore_with_operating_plan(
        script: MovementScript,
        switches: Vec<ScheduledSwitch>,
        plan: OperatingPlan,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, MovementError> {
        Self::with_operating_plan(script, switches, plan)?.restore_prefix(bytes, digest)
    }

    pub fn restore_with_options(
        script: MovementScript,
        options: ReplayOptions,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, MovementError> {
        Self::with_options(script, options)?.restore_prefix(bytes, digest)
    }

    fn restore_prefix(mut self, bytes: &[u8], digest: ContentHash) -> Result<Self, MovementError> {
        let restored =
            Scheduler::<ReplayEvent>::restore(self.scheduler.config().clone(), bytes, digest)?;
        if let Some(frontier) = restored.frontier().last() {
            while let Some((next, _)) = self.scheduler.next() {
                if next > frontier {
                    break;
                }
                self.step()?;
            }
        }
        if self.checkpoint().bytes() != bytes {
            return Err(MovementError::Snapshot);
        }
        Ok(self)
    }

    pub fn script_digest(&self) -> ContentHash {
        self.input_digest
    }

    /// Admitted paths, including any unexecuted steps. For realized occupancy
    /// use `observations` and the corresponding unit in `track_resources`.
    pub fn planned_runs(&self) -> &[TrainRun] {
        &self.script.runs
    }

    /// Fixed resource geometry from the same script as the observations.
    pub fn track_resources(&self) -> &[TrackResource] {
        &self.script.resources
    }

    /// The pinned clock shared by physical event ticks and connected adapters.
    pub fn epoch(&self) -> ScenarioEpoch {
        self.script.epoch
    }

    pub fn operating_plan(&self) -> Option<&OperatingPlan> {
        self.operating_plan.as_ref()
    }

    /// The conserved physical roster at the committed frontier.
    pub fn roster(&self) -> &EntityRoster {
        &self.script.roster
    }

    /// Individual locomotive custody at the committed frontier, in stable
    /// identity order. Absent only when this replay has no individual power plan.
    pub fn power_state(&self) -> Result<Option<Vec<LocomotiveState>>, MovementError> {
        Ok(self.power_record()?.map(|state| state.0))
    }
}

fn validate_script(script: &MovementScript) -> Result<(), MovementError> {
    script.roster.verify()?;
    let mut resources = BTreeMap::new();
    let mut versions = BTreeMap::<LinkId, LinkVersionRef>::new();
    let mut intervals = BTreeMap::<(LinkVersionRef, TrackSlot), Vec<(Mm, Mm)>>::new();
    for resource in &script.resources {
        if resources.insert(resource.unit, resource).is_some() {
            return Err(MovementError::Script("duplicate unit"));
        }
        if resource.from == resource.to {
            return Err(MovementError::Script("resource endpoints"));
        }
        let (Measure::Linear { s: start }, Measure::Linear { s: end }) =
            (resource.span.start(), resource.span.end())
        else {
            return Err(MovementError::Script("linear movement resource required"));
        };
        let link = resource.span.link();
        if let Some(known) = versions.insert(link.link, link)
            && known != link
        {
            return Err(MovementError::Script("conflicting geometry versions"));
        }
        intervals
            .entry((link, resource.span.track()))
            .or_default()
            .push((start, end));
    }
    for intervals in intervals.values_mut() {
        intervals.sort_unstable();
        if intervals.windows(2).any(|pair| pair[1].0 < pair[0].1) {
            return Err(MovementError::Script("overlapping physical resources"));
        }
    }
    if script.runs.len() > u32::MAX as usize {
        return Err(MovementError::Overflow);
    }
    for pair in script.runs.windows(2) {
        if pair[0].train == pair[1].train {
            return Err(MovementError::Script("duplicate train run"));
        }
    }
    for run in &script.runs {
        script.roster.train_mass(run.train)?;
        if run.steps.is_empty() {
            return Err(MovementError::Script("empty train run"));
        }
        if run.steps.len() > u32::MAX as usize {
            return Err(MovementError::Overflow);
        }
        for step in &run.steps {
            let resource = resources
                .get(&step.unit)
                .ok_or(MovementError::Script("unknown movement unit"))?;
            if !((step.from == resource.from && step.to == resource.to)
                || (step.from == resource.to && step.to == resource.from))
            {
                return Err(MovementError::Script(
                    "step endpoints do not match resource",
                ));
            }
            if !(step.enter < step.exit && step.exit < step.clear) {
                return Err(MovementError::Script("head and tail chronology"));
            }
        }
        for pair in run.steps.windows(2) {
            // A stopped head retains the approach until it moves onward.
            // A positive-length consist cannot clear at that head-entry tick.
            if pair[0].clear <= pair[1].enter {
                return Err(MovementError::Script(
                    "rear clears before onward head movement",
                ));
            }
            if pair[0].to != pair[1].from
                || pair[1].enter < pair[0].exit
                || pair[1].clear < pair[0].clear
            {
                return Err(MovementError::Script(
                    "disconnected or retrograde train route",
                ));
            }
        }
    }
    turnouts::check(script)
}

fn script_digest(script: &MovementScript) -> ContentHash {
    // Version 3 also commits origin-car membership in first-entry observations.
    let mut bytes = b"frr-kernel/physical-movement-script/v3\0".to_vec();
    bytes.extend_from_slice(script.input.as_bytes());
    bytes.extend_from_slice(&script.epoch.to_bytes());
    wire::write_blob(&mut bytes, &script.roster.encode());
    wire::write_len(&mut bytes, script.resources.len());
    for resource in &script.resources {
        bytes.extend_from_slice(&resource.unit.to_bytes());
        wire::write_blob(&mut bytes, &resource.span.canonical_bytes());
        bytes.extend_from_slice(&resource.from.to_bytes());
        bytes.extend_from_slice(&resource.to.to_bytes());
    }
    wire::write_len(&mut bytes, script.runs.len());
    for run in &script.runs {
        bytes.extend_from_slice(&run.train.to_bytes());
        bytes.extend_from_slice(&run.railroad.to_bytes());
        wire::write_len(&mut bytes, run.steps.len());
        for step in &run.steps {
            bytes.extend_from_slice(&step.unit.to_bytes());
            bytes.extend_from_slice(&step.from.to_bytes());
            bytes.extend_from_slice(&step.to.to_bytes());
            for tick in [step.enter, step.exit, step.clear] {
                bytes.extend_from_slice(&tick.to_bytes());
            }
        }
    }
    ContentHash::hash(&bytes)
}
