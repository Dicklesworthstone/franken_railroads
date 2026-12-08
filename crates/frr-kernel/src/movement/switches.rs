//! Timetable-bound work on the committed physical roster.

use super::{
    MovementError, MovementEvent, MovementReplay, MovementScript, Progress, RunProgress, wire,
};
use crate::{EventKey, KernelFault, Phase, Tick, entity::SwitchWork, scheduler::Payload};
use frr_core::ContentHash;
use frr_net_schema::AnchorId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduledSwitch {
    pub at: Tick,
    pub work: SwitchWork,
}

/// Actual conserved roster work at its train's checked physical boundary.
/// The anchor is the origin before departure, or the terminal after rear
/// clearance. A scheduled switch becomes visible only after its exact key
/// has committed; an external custodian alone supplies no location evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommittedSwitch<'a> {
    pub committed_by: EventKey,
    pub at: AnchorId,
    pub work: &'a SwitchWork,
}

fn anchor(script: &MovementScript, visit: &ScheduledSwitch) -> Result<AnchorId, MovementError> {
    let run = script
        .runs
        .binary_search_by_key(&visit.work.train, |run| run.train)
        .map_err(|_| MovementError::Script("switch target has no scheduled run"))?;
    let steps = &script.runs[run].steps;
    let first = steps
        .first()
        .ok_or(MovementError::Script("empty train run"))?;
    let last = steps
        .last()
        .ok_or(MovementError::Script("empty train run"))?;
    if visit.at < first.enter {
        Ok(first.from)
    } else if visit.at >= last.clear {
        Ok(last.to)
    } else {
        Err(MovementError::Script("yard work requires a clear train"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ReplayEvent {
    Movement(MovementEvent),
    Switch(u32),
}

impl Payload for ReplayEvent {
    fn kind(&self) -> u8 {
        match self {
            Self::Movement(event) => event.kind(),
            Self::Switch(_) => 4, // EventKind::Yard
        }
    }

    fn encode(&self) -> Vec<u8> {
        match self {
            Self::Movement(event) => event.encode(),
            Self::Switch(index) => {
                let mut bytes = vec![4];
                bytes.extend_from_slice(&index.to_be_bytes());
                bytes
            }
        }
    }

    fn decode(bytes: &[u8]) -> Result<Self, KernelFault> {
        match bytes {
            [4, a, b, c, d] => Ok(Self::Switch(u32::from_be_bytes([*a, *b, *c, *d]))),
            _ => MovementEvent::decode(bytes).map(Self::Movement),
        }
    }
}

pub(super) fn bind(
    script: &MovementScript,
    visits: &mut [ScheduledSwitch],
) -> Result<ContentHash, MovementError> {
    let movement = super::script_digest(script);
    if visits.is_empty() {
        return Ok(movement);
    }
    if visits.len() > u32::MAX as usize {
        return Err(MovementError::Overflow);
    }
    visits.sort_unstable_by_key(|v| (v.at, v.work.train));
    let mut bytes = b"frr-kernel/movement-with-switches/v1\0".to_vec();
    bytes.extend_from_slice(movement.as_bytes());
    let mut previous = None;
    for visit in visits {
        let identity = (visit.at, visit.work.train);
        if previous == Some(identity) {
            return Err(MovementError::Script(
                "duplicate yard stop for train at tick",
            ));
        }
        previous = Some(identity);
        anchor(script, visit)?;
        bytes.extend_from_slice(&visit.at.to_bytes());
        wire::write_blob(&mut bytes, &visit.work.encode());
    }
    Ok(ContentHash::hash(&bytes))
}

impl MovementReplay {
    /// Committed switches in event order, retaining the actual scheduler keys
    /// and physical anchors across checkpoints. The replay's queue is private
    /// and immutable after admission, and every event through this frontier
    /// has successfully committed. No caller-authored switch receipt is read.
    pub fn committed_switches(&self) -> impl Iterator<Item = CommittedSwitch<'_>> + '_ {
        let frontier = self.scheduler.frontier().last();
        self.switch_plan
            .iter()
            .zip(&self.switch_keys)
            .filter_map(move |(visit, &key)| {
                frontier
                    .filter(|&last| key <= last)
                    .map(|_| CommittedSwitch {
                        committed_by: key,
                        at: anchor(&self.script, visit).expect("admitted physical switch boundary"),
                        work: &visit.work,
                    })
            })
    }

    pub(super) fn commit_switch(
        &mut self,
        key: EventKey,
        index: u32,
    ) -> Result<Option<EventKey>, MovementError> {
        let visit = self
            .switch_plan
            .get(index as usize)
            .ok_or(MovementError::Snapshot)?;
        if key.phase != Phase::Yard
            || visit.at != key.t
            || visit.work.train != key.target
            || self.switch_keys.get(index as usize) != Some(&key)
        {
            return Err(MovementError::Snapshot);
        }
        let run = self
            .script
            .runs
            .binary_search_by_key(&key.target, |run| run.train)
            .map_err(|_| MovementError::Snapshot)?;
        let progress = self
            .scheduler
            .record(key.target)
            .ok_or(MovementError::Snapshot)?;
        let progress = RunProgress::decode(progress, self.script.runs[run].steps.len())?;
        let before_departure = progress
            .states
            .iter()
            .all(|state| matches!(state, Progress::Pending));
        if !before_departure
            && !progress
                .states
                .iter()
                .all(|state| matches!(state, Progress::Cleared))
        {
            return Err(MovementError::Script("yard work requires a clear train"));
        }
        let mut roster = self.script.roster.clone();
        roster.switch(&visit.work)?;
        if before_departure
            && self.departures.is_none()
            && roster.train_length(key.target).ok()
                != Some(self.script.roster.train_length(key.target)?)
        {
            return Err(MovementError::Script(
                "predeparture cut changes admitted train length",
            ));
        }

        let mut state = self.state()?;
        state.events = state.events.checked_add(1).ok_or(MovementError::Overflow)?;
        let state = state.encode();
        let cars = roster.encode();
        let state_key = self.state_key;
        let roster_key = self.roster_key;
        let committed = self.scheduler.dispatch(
            |view, txn| {
                if view.key() != key || *view.payload() != ReplayEvent::Switch(index) {
                    return Err(KernelFault::StaleBoundary);
                }
                txn.write(state_key, state.clone());
                txn.write(roster_key, cars.clone());
                Ok(())
            },
            |_, txn| {
                if txn
                    .writes()
                    .eq([(state_key, state.as_slice()), (roster_key, cars.as_slice())])
                    && txn.usage().is_empty()
                    && txn.observations().is_empty()
                    && txn.scheduled().is_empty()
                {
                    Ok(())
                } else {
                    Err(KernelFault::InvariantBreach { po: 19, at: key })
                }
            },
        )?;
        self.script.roster = roster;
        Ok(committed)
    }
}
