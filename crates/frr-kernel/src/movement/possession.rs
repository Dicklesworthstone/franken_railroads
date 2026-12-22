//! Finite synthetic track-work possessions on the movement scheduler.
//!
//! A timetable may propose a fixed window; only an atomic live-resource grant
//! establishes protection. Setup, working time, completion and release commit
//! separately. An overrun never clears protection. These events establish no
//! inspection result, regulatory compliance, asset renewal or real authority.

use super::{MovementError, MovementReplay, MovementScript, Progress, ReplayEvent, RunProgress};
use crate::{
    EntityKey, EventKey, KernelFault, Phase, Tick,
    frontier::Frontier,
    scheduler::{Request, Scheduler},
};
use frr_core::{ContentHash, key::UnitId, time::TickInterval};
use frr_net_schema::AnchorId;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// One admitted fixed work program. Times describe the proposed execution;
/// [`MovementReplay::possession_events`] supplies the committed facts.
///
/// Protection covers every named unit and its endpoint turnouts from grant
/// through the actual release. Setup occupies [grant_at, work_start), work
/// [work_start, work_complete), and clearance [work_complete, release_at).
/// Empty setup and clearance are allowed; working time must be positive.
/// `requested.end` is the original planned release, not permission to enter
/// when the authored execution overruns it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduledPossession {
    /// The built-in Intervention entity kind; not a train identity.
    pub id: EntityKey,
    pub units: Vec<UnitId>,
    pub requested: TickInterval,
    pub grant_at: Tick,
    pub work_start: Tick,
    pub work_complete: Tick,
    pub release_at: Tick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PossessionStage {
    Proposed,
    Granted,
    WorkStarted,
    WorkCompleted,
    Overrun,
    Released,
}

impl PossessionStage {
    fn at(self, row: &ScheduledPossession) -> Tick {
        match self {
            Self::Proposed => row.requested.start,
            Self::Granted => row.grant_at,
            Self::WorkStarted => row.work_start,
            Self::WorkCompleted => row.work_complete,
            Self::Overrun => row.requested.end,
            Self::Released => row.release_at,
        }
    }

    fn phase(self) -> Phase {
        match self {
            Self::Proposed | Self::WorkCompleted => Phase::InfraChange,
            // Actual tails release before the possession is granted. Entry is
            // independently fenced at this tick, so it cannot steal the scope.
            Self::Granted => Phase::Grant,
            Self::WorkStarted => Phase::Yard,
            Self::Overrun => Phase::Observe,
            // Completion precedes release even with zero clearance, and this
            // release precedes another grant or a new train entry at the tick.
            Self::Released => Phase::Release,
        }
    }
}

/// A fact from the scheduler's committed prefix. The full proposal is retained
/// for identity and scope; its future times are not additional committed facts.
#[derive(Clone, Copy, Debug)]
pub struct PossessionEvent<'a> {
    pub possession: &'a ScheduledPossession,
    pub stage: PossessionStage,
    pub committed_by: EventKey,
}

#[derive(Clone, Copy)]
struct WorkStep {
    possession: usize,
    stage: PossessionStage,
}

pub(super) struct BoundPossessions {
    rows: Vec<ScheduledPossession>,
    endpoints: Vec<BTreeSet<AnchorId>>,
    steps: Vec<WorkStep>,
}

impl BoundPossessions {
    pub(super) fn new(
        script: &MovementScript,
        mut rows: Vec<ScheduledPossession>,
    ) -> Result<Self, MovementError> {
        rows.sort_by_key(|row| row.id);
        let resources: BTreeMap<_, _> = script.resources.iter().map(|r| (r.unit, r)).collect();
        let mut endpoints = Vec::new();
        let mut steps = Vec::new();
        let mut previous = None;
        for (index, row) in rows.iter_mut().enumerate() {
            if row.id.kind().code() != 4 || previous == Some(row.id) {
                return Err(MovementError::Script(
                    "invalid or repeated possession identity",
                ));
            }
            previous = Some(row.id);
            if !(row.requested.start <= row.grant_at
                && row.grant_at < row.requested.end
                && row.grant_at <= row.work_start
                && row.work_start < row.work_complete
                && row.work_complete <= row.release_at)
            {
                return Err(MovementError::Script("invalid possession lifecycle times"));
            }
            row.units.sort_unstable();
            if row.units.is_empty() || row.units.windows(2).any(|pair| pair[0] == pair[1]) {
                return Err(MovementError::Script(
                    "possession requires distinct physical units",
                ));
            }
            let mut anchors = BTreeSet::new();
            for unit in &row.units {
                let resource = resources.get(unit).ok_or(MovementError::Script(
                    "possession names an unknown physical unit",
                ))?;
                anchors.extend([resource.from, resource.to]);
            }
            endpoints.push(anchors);
            for stage in [
                PossessionStage::Proposed,
                PossessionStage::Granted,
                PossessionStage::WorkStarted,
                PossessionStage::WorkCompleted,
                PossessionStage::Overrun,
                PossessionStage::Released,
            ] {
                if stage != PossessionStage::Overrun || row.release_at > row.requested.end {
                    steps.push(WorkStep {
                        possession: index,
                        stage,
                    });
                }
            }
        }
        if steps.len() > u32::MAX as usize {
            return Err(MovementError::Overflow);
        }
        // Canonical factual output follows the same time/phase/identity order
        // as the scheduler, independent of the authored program's array order.
        steps.sort_by_key(|step| {
            let row = &rows[step.possession];
            (step.stage.at(row), step.stage.phase(), row.id)
        });
        Ok(Self {
            rows,
            endpoints,
            steps,
        })
    }

    pub(super) fn binding(&self, previous: ContentHash) -> ContentHash {
        if self.rows.is_empty() {
            return previous;
        }
        let mut bytes = b"frr-kernel/track-work-possessions/v1\0".to_vec();
        bytes.extend_from_slice(previous.as_bytes());
        bytes.extend_from_slice(&(self.rows.len() as u64).to_be_bytes());
        for row in &self.rows {
            bytes.extend_from_slice(&row.id.to_bytes());
            bytes.extend_from_slice(&(row.units.len() as u64).to_be_bytes());
            for unit in &row.units {
                bytes.extend_from_slice(&unit.to_bytes());
            }
            for at in [
                row.requested.start,
                row.requested.end,
                row.grant_at,
                row.work_start,
                row.work_complete,
                row.release_at,
            ] {
                bytes.extend_from_slice(&at.to_bytes());
            }
        }
        ContentHash::hash(&bytes)
    }

    pub(super) fn enqueue(
        &self,
        scheduler: &mut Scheduler<ReplayEvent>,
    ) -> Result<Vec<EventKey>, MovementError> {
        self.steps
            .iter()
            .enumerate()
            .map(|(index, step)| {
                let row = &self.rows[step.possession];
                let keys = scheduler.enqueue(
                    Frontier::EMPTY,
                    row.id,
                    vec![Request {
                        at: step.stage.at(row),
                        phase: step.stage.phase(),
                        target: row.id,
                        payload: ReplayEvent::Possession(index as u32),
                    }],
                )?;
                Ok(keys[0])
            })
            .collect()
    }
}

impl MovementReplay {
    pub fn possession_events(&self) -> impl Iterator<Item = PossessionEvent<'_>> + '_ {
        self.possession_events_since(0)
    }

    /// Committed work events after a previously observed count on this replay.
    /// Enqueue orders these root requests by tick, phase and target, so the
    /// first key past the frontier bounds the complete visible prefix. A
    /// sliced observer can skip directly to its cursor, including mid-tick.
    pub fn possession_events_since(
        &self,
        observed: usize,
    ) -> impl Iterator<Item = PossessionEvent<'_>> + '_ {
        let frontier = self.scheduler.frontier().last();
        self.possession_plan
            .steps
            .iter()
            .zip(&self.possession_keys)
            .skip(observed)
            .take_while(move |(_, key)| frontier.is_some_and(|last| **key <= last))
            .map(move |(step, &key)| PossessionEvent {
                possession: &self.possession_plan.rows[step.possession],
                stage: step.stage,
                committed_by: key,
            })
    }

    /// Actual work ownership at the committed frontier, including overruns.
    pub fn possession_holder(&self, unit: UnitId) -> Result<Option<EntityKey>, MovementError> {
        Ok(self.state()?.authority.possession_holder(unit))
    }

    fn require_possession_stage(
        &self,
        possession: usize,
        stage: PossessionStage,
    ) -> Result<(), MovementError> {
        let committed = self
            .possession_plan
            .steps
            .iter()
            .zip(&self.possession_keys)
            .any(|(step, &key)| {
                step.possession == possession
                    && step.stage == stage
                    && self
                        .scheduler
                        .frontier()
                        .last()
                        .is_some_and(|last| key <= last)
            });
        if !committed {
            return Err(MovementError::Script(
                "possession work precedes its committed prerequisite",
            ));
        }
        Ok(())
    }

    pub(super) fn check_possession_entry(
        &self,
        run: usize,
        step: usize,
        at: Tick,
    ) -> Result<(), MovementError> {
        let route = self.script.runs.get(run).ok_or(MovementError::Snapshot)?;
        let next = route.steps.get(step).ok_or(MovementError::Snapshot)?;
        for (index, row) in self.possession_plan.rows.iter().enumerate() {
            // Fence entries under the admitted plan even before the same-tick
            // Grant transaction. An earlier entry may still delay/refuse grant
            // until its actual tail and turnout lock have both released.
            if row.grant_at <= at && at < row.release_at {
                if row.units.binary_search(&next.unit).is_ok() {
                    return Err(MovementError::Script(
                        "train entry conflicts with track possession",
                    ));
                }
                if step > 0 && self.possession_plan.endpoints[index].contains(&next.from) {
                    return Err(MovementError::Script(
                        "train entry conflicts with possession turnout protection",
                    ));
                }
            }
        }
        Ok(())
    }

    fn check_possession_turnouts(&self, possession: usize) -> Result<(), MovementError> {
        let protected = &self.possession_plan.endpoints[possession];
        let state = self.state()?;
        for (index, row) in self.possession_plan.rows.iter().enumerate() {
            if index != possession
                && state.authority.possession_units(row.id).is_some()
                && !self.possession_plan.endpoints[index].is_disjoint(protected)
            {
                return Err(MovementError::Script(
                    "possession turnout protection overlaps active work",
                ));
            }
        }
        for run in &self.script.runs {
            let progress = RunProgress::decode(
                self.scheduler
                    .record(run.train)
                    .ok_or(MovementError::Snapshot)?,
                run.steps.len(),
            )?;
            for (index, pair) in run.steps.windows(2).enumerate() {
                // The head has crossed this internal turnout, but the rear has
                // not cleared its approach: the actual route lock still lives.
                if protected.contains(&pair[0].to)
                    && !matches!(progress.states[index + 1], Progress::Pending)
                    && !matches!(progress.states[index], Progress::Cleared)
                {
                    return Err(MovementError::Script(
                        "possession waits for actual turnout tail clearance",
                    ));
                }
            }
        }
        Ok(())
    }

    pub(super) fn commit_possession(
        &mut self,
        key: EventKey,
        index: u32,
    ) -> Result<Option<EventKey>, MovementError> {
        let step = *self
            .possession_plan
            .steps
            .get(index as usize)
            .ok_or(MovementError::Snapshot)?;
        let row = &self.possession_plan.rows[step.possession];
        if self.possession_keys.get(index as usize) != Some(&key)
            || key.target != row.id
            || key.origin != row.id
            || key.phase != step.stage.phase()
            || key.t != step.stage.at(row)
        {
            return Err(MovementError::Snapshot);
        }
        let mut state = self.state()?;
        match step.stage {
            PossessionStage::Proposed => (),
            PossessionStage::Granted => {
                self.require_possession_stage(step.possession, PossessionStage::Proposed)?;
                self.check_possession_turnouts(step.possession)?;
                state.authority.grant_possession(row.id, &row.units)?;
            }
            stage => {
                if state.authority.possession_units(row.id) != Some(row.units.as_slice()) {
                    return Err(MovementError::Script(
                        "work requires its own actual possession grant",
                    ));
                }
                self.require_possession_stage(
                    step.possession,
                    match stage {
                        PossessionStage::WorkStarted | PossessionStage::Overrun => {
                            PossessionStage::Granted
                        }
                        PossessionStage::WorkCompleted => PossessionStage::WorkStarted,
                        PossessionStage::Released => PossessionStage::WorkCompleted,
                        _ => return Err(MovementError::Snapshot),
                    },
                )?;
                if stage == PossessionStage::Released {
                    state.authority.release_possession(row.id)?;
                }
            }
        }
        state.events = state.events.checked_add(1).ok_or(MovementError::Overflow)?;
        let bytes = state.encode();
        let state_key = self.state_key;
        self.scheduler
            .dispatch(
                |view, txn| {
                    if view.key() != key || *view.payload() != ReplayEvent::Possession(index) {
                        return Err(KernelFault::StaleBoundary);
                    }
                    txn.write(state_key, bytes.clone());
                    Ok(())
                },
                |_, txn| {
                    if txn
                        .writes()
                        .eq(std::iter::once((state_key, bytes.as_slice())))
                        && txn.usage().is_empty()
                        && txn.observations().is_empty()
                        && txn.scheduled().is_empty()
                    {
                        Ok(())
                    } else {
                        Err(KernelFault::InvariantBreach { po: 20, at: key })
                    }
                },
            )
            .map_err(MovementError::Kernel)
    }
}
