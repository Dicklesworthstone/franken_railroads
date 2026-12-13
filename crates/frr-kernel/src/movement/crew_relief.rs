//! Explicit crew handovers at admitted internal stops. A relief changes the
//! employees responsible for an existing train; it never releases track,
//! changes its consist, or transfers its locomotives.

use super::{MovementError, MovementScript, TrainCrewJob};
use crate::{EntityKey, EventKey, Tick};
use frr_core::service::AssignmentRef;
use frr_net_schema::AnchorId;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The outgoing crew stops at `after_step`'s head exit and performs its
/// remaining work before this handover. The incoming crew reports at that
/// anchor before `at`. Movement resumes strictly after the Crew transaction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrewRelief {
    pub train: EntityKey,
    pub after_step: u32,
    pub outgoing: AssignmentRef,
    pub incoming: AssignmentRef,
    pub at: Tick,
}

/// A committed, atomic change of the complete crew on the same physical train.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewReliefEvent {
    pub train: EntityKey,
    pub after_step: u32,
    #[serde(with = "anchor_wire")]
    pub anchor: AnchorId,
    #[serde(with = "super::crew_duties::assignment_wire")]
    pub outgoing: AssignmentRef,
    #[serde(with = "super::crew_duties::assignment_wire")]
    pub incoming: AssignmentRef,
    pub outgoing_engineer: EntityKey,
    pub outgoing_conductor: EntityKey,
    pub incoming_engineer: EntityKey,
    pub incoming_conductor: EntityKey,
    pub committed_by: EventKey,
}

mod anchor_wire {
    use frr_net_schema::AnchorId;
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub(super) fn serialize<S: Serializer>(anchor: &AnchorId, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&format!("{:032x}", anchor.get()))
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<AnchorId, D::Error> {
        let value = String::deserialize(d)?;
        let anchor = u128::from_str_radix(&value, 16).map_err(D::Error::custom)?;
        if value != format!("{anchor:032x}") {
            return Err(D::Error::custom("noncanonical crew relief anchor"));
        }
        Ok(AnchorId::new(anchor))
    }
}

pub(super) struct CrewSegment {
    pub train: EntityKey,
    pub assignment: AssignmentRef,
    pub run: usize,
    pub first: usize,
    pub last: usize,
    pub incoming: Option<usize>,
    pub outgoing: Option<usize>,
}

pub(super) struct BoundCrewRelief {
    pub input: CrewRelief,
    pub run: usize,
    pub outgoing: usize,
    pub incoming: usize,
    pub anchor: AnchorId,
}

/// Build complete, ordered coverage without creating virtual trains or
/// pretending an occupied approach has already rear-cleared.
pub(super) fn segments(
    script: &MovementScript,
    calls: &[TrainCrewJob],
    reliefs: &mut [CrewRelief],
) -> Result<Vec<CrewSegment>, MovementError> {
    reliefs.sort_by_key(|row| (row.train, row.after_step));
    let mut call_keys = BTreeSet::new();
    let mut jobs = BTreeSet::new();
    for call in calls {
        if !call_keys.insert((call.train, call.job.id)) || !jobs.insert(call.job.id) {
            return Err(MovementError::Script("duplicate crew job"));
        }
    }
    let known_trains: BTreeSet<_> = script.runs.iter().map(|run| run.train).collect();
    if calls.iter().any(|call| !known_trains.contains(&call.train))
        || reliefs.iter().any(|row| !known_trains.contains(&row.train))
    {
        return Err(MovementError::Script(
            "unknown train in crew call or relief",
        ));
    }
    let mut answer = Vec::new();
    for (run_index, run) in script.runs.iter().enumerate() {
        let chain: Vec<_> = reliefs
            .iter()
            .enumerate()
            .filter(|(_, row)| row.train == run.train)
            .collect();
        let assigned: Vec<_> = calls
            .iter()
            .filter(|call| call.train == run.train)
            .collect();
        if assigned.len() != chain.len() + 1 {
            return Err(MovementError::Script(
                "crew calls must exactly cover the train's relief chain",
            ));
        }
        let mut assignment = chain
            .first()
            .map_or(assigned[0].job.id, |(_, row)| row.outgoing);
        let mut first = 0;
        let mut incoming = None;
        for &(relief_index, row) in &chain {
            let after = row.after_step as usize;
            let next = run.steps.get(after + 1).ok_or(MovementError::Script(
                "crew relief requires an internal stop",
            ))?;
            let approach = &run.steps[after];
            if after < first
                || row.outgoing != assignment
                || row.outgoing == row.incoming
                || !call_keys.contains(&(run.train, row.outgoing))
                || !call_keys.contains(&(run.train, row.incoming))
                || approach.to != next.from
                || approach.exit >= row.at
                || row.at >= next.enter
            {
                return Err(MovementError::Script(
                    "crew relief requires an ordered chain and a handover inside an actual dwell",
                ));
            }
            answer.push(CrewSegment {
                train: run.train,
                assignment,
                run: run_index,
                first,
                last: after,
                incoming,
                outgoing: Some(relief_index),
            });
            assignment = row.incoming;
            first = after + 1;
            incoming = Some(relief_index);
        }
        answer.push(CrewSegment {
            train: run.train,
            assignment,
            run: run_index,
            first,
            last: run.steps.len() - 1,
            incoming,
            outgoing: None,
        });
    }
    let used: BTreeSet<_> = answer
        .iter()
        .map(|row| (row.train, row.assignment))
        .collect();
    if used != call_keys || used.len() != answer.len() {
        return Err(MovementError::Script(
            "crew relief chain omits or repeats an assignment",
        ));
    }
    Ok(answer)
}

pub(super) fn bind(
    script: &MovementScript,
    segments: &[CrewSegment],
    reliefs: Vec<CrewRelief>,
) -> Result<Vec<BoundCrewRelief>, MovementError> {
    let indexes: BTreeMap<_, _> = segments
        .iter()
        .enumerate()
        .map(|(i, row)| ((row.train, row.assignment), i))
        .collect();
    reliefs
        .into_iter()
        .map(|input| {
            let outgoing = *indexes
                .get(&(input.train, input.outgoing))
                .ok_or(MovementError::Snapshot)?;
            let incoming = *indexes
                .get(&(input.train, input.incoming))
                .ok_or(MovementError::Snapshot)?;
            let run = segments[outgoing].run;
            Ok(BoundCrewRelief {
                input,
                run,
                outgoing,
                incoming,
                anchor: script.runs[run].steps[input.after_step as usize].to,
            })
        })
        .collect()
}
