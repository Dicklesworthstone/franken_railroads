//! Executable handoffs at declared off-corridor terminal facilities.
//!
//! Arrival, handling, setout, delivery, documentation, confirmation and custody
//! remain distinct facts. This bounded model reserves declared receiving slots;
//! it does not claim named receiving tracks, local maneuvers or customs release.

use super::{CarArrival, MovementReplay, ScheduledSwitch, connection::YardAnchorBinding};
use crate::{
    EntityKey, EventKey, KernelFault, Tick,
    entity::{CarLocation, EntityError, EntityRoster, SwitchWork},
    terminal::{TerminalCompletion, TerminalReplay},
};
use frr_core::{
    ContentHash,
    key::{HandoffAttemptId, HandoffLineageId, InterchangeId, RailroadId, YardId},
    quantity::DurationMs,
    service::{CustodyOn, EvidenceRef, HandoffRefusal, HandoffState},
    time::ScenarioEpoch,
};
use frr_net_schema::AnchorId;
use frr_plan::{check::itinerary::Handoff, schema::CustodyTrigger};
use std::collections::{BTreeMap, BTreeSet};

mod project;
mod runtime;
mod wire;
pub(super) use runtime::BoundInterchange;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandoffDocument {
    pub at: Tick,
    pub evidence: EvidenceRef,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandoffMember {
    pub car: EntityKey,
    pub inbound: EntityKey,
    pub lineage: HandoffLineageId,
    pub required_documents: Vec<EvidenceRef>,
    pub documentation: Vec<HandoffDocument>,
    pub received_at: Option<Tick>,
}

/// A finite, scenario-declared agreement and its immutable offered roster.
/// Acknowledgment reserves one receiving slot per admitted member. Slots stay
/// reserved until an actual receiving pickup, refusal, or undelivered expiry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandoffAttempt {
    pub attempt: HandoffAttemptId,
    pub trigger: CustodyTrigger,
    pub from: RailroadId,
    pub to: RailroadId,
    pub yard: YardId,
    pub offered_at: Tick,
    pub acknowledged_at: Tick,
    pub cutoff: Tick,
    pub capacity_cars: u32,
    pub members: Vec<HandoffMember>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BoundMember {
    arrival: CarArrival,
    completion: TerminalCompletion,
    set_out_at: Tick,
    set_out_by: Option<EventKey>,
    delivered_at: Option<Tick>,
}

/// Only compile_handoffs can issue this physical admission. A replay still
/// authenticates its actual arrival and setout when delivery commits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdmittedHandoff {
    attempt: HandoffAttempt,
    epoch: ScenarioEpoch,
    at: AnchorId,
    members: Vec<BoundMember>,
    source: ContentHash,
}

#[derive(Clone, Debug)]
pub struct HandoffPlan {
    switches: Vec<ScheduledSwitch>,
    handoffs: Vec<AdmittedHandoff>,
}

impl HandoffPlan {
    pub fn switches(&self) -> &[ScheduledSwitch] {
        &self.switches
    }
    pub fn handoffs(&self) -> &[AdmittedHandoff] {
        &self.handoffs
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HandoffEventKind {
    Offered,
    Acknowledged,
    Refused(HandoffRefusal),
    Delivered {
        car: EntityKey,
        lineage: HandoffLineageId,
    },
    Documentation {
        car: EntityKey,
        lineage: HandoffLineageId,
        evidence: EvidenceRef,
    },
    Received {
        car: EntityKey,
        lineage: HandoffLineageId,
    },
    Expired,
}

/// Only committed events appear here. Applied=false identifies a duplicate or
/// an input for an attempt that had already been refused or expired.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandoffEvent {
    pub committed_by: EventKey,
    pub attempt: HandoffAttemptId,
    pub interchange: InterchangeId,
    pub kind: HandoffEventKind,
    pub applied: bool,
    pub state: HandoffState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustodyTransfer {
    pub car: EntityKey,
    pub from: RailroadId,
    pub to: RailroadId,
    pub interchange: InterchangeId,
    pub lineage: HandoffLineageId,
    pub attempt: HandoffAttemptId,
    pub yard: YardId,
    pub at: AnchorId,
    pub arrival: CarArrival,
    pub set_out_by: EventKey,
    pub delivered_by: EventKey,
    pub committed_by: EventKey,
    pub trigger: CustodyTrigger,
}

/// Custody history begins at the first authenticated terminal setout, rather
/// than inventing a custody start before this replay's admitted evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustodyInterval {
    pub car: EntityKey,
    pub custodian: RailroadId,
    pub from: EventKey,
    pub to: Option<EventKey>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HandoffError {
    EpochMismatch,
    DuplicateAttempt(HandoffAttemptId),
    DuplicateLineage {
        car: EntityKey,
        lineage: HandoffLineageId,
    },
    DuplicateCar(EntityKey),
    DuplicateYard(YardId),
    MissingYard(YardId),
    MissingArrival {
        car: EntityKey,
        train: EntityKey,
    },
    MissingWork {
        car: EntityKey,
        train: EntityKey,
    },
    WrongArrival(EntityKey),
    WrongCarrier(EntityKey),
    WrongOrigin(EntityKey),
    CarAlreadyMoved(EntityKey),
    UnprovenSetout(EntityKey),
    PendingCarWork(EntityKey),
    MissingDeclaration(EntityKey),
    InvalidSchedule(&'static str),
    CapacityDeclaration(InterchangeId),
    OriginCollision,
    Snapshot,
    Overflow,
    Entity(EntityError),
    Kernel(KernelFault),
}

impl From<EntityError> for HandoffError {
    fn from(value: EntityError) -> Self {
        Self::Entity(value)
    }
}
impl From<KernelFault> for HandoffError {
    fn from(value: KernelFault) -> Self {
        Self::Kernel(value)
    }
}
impl std::fmt::Display for HandoffError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "physical interchange: {self:?}")
    }
}
impl std::error::Error for HandoffError {}

fn next_tick(at: Tick) -> Result<Tick, HandoffError> {
    at.checked_add(DurationMs::new(1))
        .map_err(|_| HandoffError::Overflow)
}

pub(super) fn commercial_carrier(source: &MovementReplay, train: EntityKey) -> Option<RailroadId> {
    let run = source.script.runs.iter().find(|run| run.train == train)?;
    Some(
        source
            .operating_plan()
            .and_then(|plan| {
                plan.assignments
                    .iter()
                    .find(|row| row.train == train)
                    .and_then(|row| row.commercial_carrier)
            })
            .unwrap_or(run.railroad),
    )
}

#[derive(Clone, Debug)]
pub(super) struct CutFact {
    key: EventKey,
    at: AnchorId,
    work: SwitchWork,
}

fn cuts(source: &MovementReplay) -> Vec<CutFact> {
    source
        .committed_switches()
        .map(|cut| CutFact {
            key: cut.committed_by,
            at: cut.at,
            work: cut.work.clone(),
        })
        .collect()
}

fn holding(
    roster: &EntityRoster,
    cuts: &[CutFact],
    arrival: CarArrival,
    owner: RailroadId,
) -> Result<EventKey, HandoffError> {
    if roster.location(arrival.car) != Some(CarLocation::External(owner)) {
        return Err(HandoffError::CarAlreadyMoved(arrival.car));
    }
    let mut touches = cuts.iter().filter(|cut| {
        cut.key > arrival.committed_by
            && (cut.work.set_out.contains(&arrival.car) || cut.work.pick_up.contains(&arrival.car))
    });
    let cut = touches
        .next()
        .ok_or(HandoffError::UnprovenSetout(arrival.car))?;
    if touches.next().is_some()
        || cut.work.train != arrival.train
        || cut.at != arrival.at
        || cut.work.custodian != owner
        || !cut.work.set_out.contains(&arrival.car)
        || cut.work.pick_up.contains(&arrival.car)
    {
        return Err(HandoffError::UnprovenSetout(arrival.car));
    }
    Ok(cut.key)
}

/// Compile terminal cuts independently of any receiving boarding result.
/// The caller executes these cuts and handoffs before deriving boarding
/// readiness; missing documents or confirmation leave an authentic held car.
pub fn compile_handoffs(
    source: &MovementReplay,
    work: &TerminalReplay,
    yards: &[YardAnchorBinding],
    attempts: &[HandoffAttempt],
) -> Result<HandoffPlan, HandoffError> {
    if source.epoch() != work.epoch() {
        return Err(HandoffError::EpochMismatch);
    }
    let mut by_yard = BTreeMap::new();
    for yard in yards {
        if by_yard.insert(yard.yard, yard.anchor).is_some() {
            return Err(HandoffError::DuplicateYard(yard.yard));
        }
    }
    let arrivals: BTreeMap<_, _> = source
        .arrivals()
        .map(|row| ((row.car, row.train), row))
        .collect();
    let facts = cuts(source);
    let mut seen_attempts: BTreeSet<_> = source.interchange.admitted.keys().copied().collect();
    let mut seen_lineages: BTreeSet<_> = source
        .interchange
        .admitted
        .values()
        .flat_map(|row| {
            row.attempt
                .members
                .iter()
                .map(|member| (member.car, member.lineage))
        })
        .collect();
    let mut seen_cars: BTreeSet<_> = source
        .interchange
        .admitted
        .iter()
        .flat_map(|(id, input)| {
            let current = &source.interchange.state.attempts[id];
            input
                .attempt
                .members
                .iter()
                .enumerate()
                .filter_map(move |(i, member)| {
                    (current.members[i].reserved
                        || matches!(current.workflow, None | Some(HandoffState::Offered { .. })))
                    .then_some(member.car)
                })
        })
        .collect();
    let mut declarations = attempts.to_vec();
    declarations.sort_by_key(|row| row.attempt);
    let mut compiled = Vec::new();
    let mut actions = Vec::new();
    for mut attempt in declarations {
        if !seen_attempts.insert(attempt.attempt) {
            return Err(HandoffError::DuplicateAttempt(attempt.attempt));
        }
        if attempt.from == attempt.to
            || attempt.trigger.rule_version == 0
            || attempt.capacity_cars == 0
            || attempt.members.is_empty()
            || attempt.offered_at > attempt.acknowledged_at
            || attempt.acknowledged_at > attempt.cutoff
        {
            return Err(HandoffError::InvalidSchedule(
                "offer, acknowledgment, trigger or capacity",
            ));
        }
        let at = *by_yard
            .get(&attempt.yard)
            .ok_or(HandoffError::MissingYard(attempt.yard))?;
        attempt
            .members
            .sort_by_key(|member| (member.car, member.lineage));
        let mut bound = Vec::new();
        for member in &mut attempt.members {
            if !seen_cars.insert(member.car) {
                return Err(HandoffError::DuplicateCar(member.car));
            }
            if !seen_lineages.insert((member.car, member.lineage)) {
                return Err(HandoffError::DuplicateLineage {
                    car: member.car,
                    lineage: member.lineage,
                });
            }
            member.required_documents.sort();
            if member
                .required_documents
                .windows(2)
                .any(|pair| pair[0] == pair[1])
                || (attempt.trigger.on == CustodyOn::DeliveryWithDocumentation
                    && member.required_documents.is_empty())
            {
                return Err(HandoffError::InvalidSchedule("document requirements"));
            }
            member
                .documentation
                .sort_by_key(|row| (row.at, row.evidence));
            if member
                .documentation
                .iter()
                .any(|row| row.at < attempt.offered_at)
                || member
                    .received_at
                    .is_some_and(|received| received < attempt.offered_at)
            {
                return Err(HandoffError::InvalidSchedule("evidence precedes offer"));
            }
            if commercial_carrier(source, member.inbound) != Some(attempt.from) {
                return Err(HandoffError::WrongCarrier(member.car));
            }
            let arrival = *arrivals.get(&(member.car, member.inbound)).ok_or(
                HandoffError::MissingArrival {
                    car: member.car,
                    train: member.inbound,
                },
            )?;
            let completion =
                *work
                    .completion(member.car, member.inbound)
                    .ok_or(HandoffError::MissingWork {
                        car: member.car,
                        train: member.inbound,
                    })?;
            if completion.arrival != arrival || completion.yard != attempt.yard {
                return Err(HandoffError::WrongArrival(member.car));
            }
            if arrival.at != at {
                return Err(HandoffError::WrongOrigin(member.car));
            }
            let frontier = source.scheduler.frontier().last();
            if source
                .switch_plan
                .iter()
                .zip(&source.switch_keys)
                .any(|(cut, key)| {
                    frontier.is_none_or(|last| *key > last)
                        && (cut.work.set_out.contains(&member.car)
                            || cut.work.pick_up.contains(&member.car))
                })
            {
                return Err(HandoffError::PendingCarWork(member.car));
            }
            let existing = match source.roster().location(member.car) {
                Some(CarLocation::Train(train)) if train == member.inbound => {
                    if source
                        .switch_plan
                        .iter()
                        .any(|cut| cut.work.train == train && cut.at >= arrival.committed_by.t)
                    {
                        return Err(HandoffError::UnprovenSetout(member.car));
                    }
                    None
                }
                Some(CarLocation::External(owner)) if owner == attempt.from => {
                    Some(holding(source.roster(), &facts, arrival, owner)?)
                }
                _ => return Err(HandoffError::CarAlreadyMoved(member.car)),
            };
            let set_out_at = match existing {
                Some(key) if key.t > completion.completed.t.max(arrival.committed_by.t) => key.t,
                Some(_) => return Err(HandoffError::UnprovenSetout(member.car)),
                None => next_tick(
                    completion
                        .completed
                        .t
                        .max(arrival.committed_by.t)
                        .max(attempt.acknowledged_at),
                )?,
            };
            if existing.is_none() {
                actions.push((
                    set_out_at,
                    member.inbound,
                    member.car,
                    compiled.len(),
                    bound.len(),
                ));
            }
            bound.push(BoundMember {
                arrival,
                completion,
                set_out_at,
                set_out_by: existing,
                delivered_at: None,
            });
        }
        let mut bytes = b"frr-kernel/handoff-source/v1\0".to_vec();
        bytes.extend(source.script_digest().to_bytes());
        bytes.extend(source.checkpoint().digest().to_bytes());
        bytes.extend(work.input_digest().to_bytes());
        bytes.extend(work.checkpoint().digest().to_bytes());
        compiled.push(AdmittedHandoff {
            attempt,
            epoch: source.epoch(),
            at,
            members: bound,
            source: ContentHash::hash(&bytes),
        });
    }
    actions.sort();
    let mut occupied: BTreeSet<_> = source
        .switch_plan
        .iter()
        .map(|row| (row.at, row.work.train))
        .collect();
    let mut roster = source.roster().clone();
    let mut switches = Vec::new();
    for (mut at, train, car, attempt, member) in actions {
        while !occupied.insert((at, train)) {
            at = next_tick(at)?;
        }
        let consist = roster
            .consist(train)
            .ok_or(HandoffError::CarAlreadyMoved(car))?;
        let index = consist
            .cars
            .iter()
            .position(|&id| id == car)
            .ok_or(HandoffError::CarAlreadyMoved(car))?;
        let work = SwitchWork {
            train,
            after: index.checked_sub(1).map(|index| consist.cars[index]),
            set_out: vec![car],
            pick_up: Vec::new(),
            custodian: compiled[attempt].attempt.from,
        };
        roster.switch(&work)?;
        compiled[attempt].members[member].set_out_at = at;
        switches.push(ScheduledSwitch { at, work });
    }
    for row in &mut compiled {
        for (member, bound) in row.attempt.members.iter().zip(&mut row.members) {
            let delivery = next_tick(bound.set_out_at.max(row.attempt.acknowledged_at))?;
            bound.delivered_at = (delivery <= row.attempt.cutoff).then_some(delivery);
            if bound.delivered_at.is_some()
                && member
                    .received_at
                    .is_some_and(|received| received < delivery)
            {
                return Err(HandoffError::InvalidSchedule(
                    "confirmation precedes physical delivery",
                ));
            }
        }
    }
    Ok(HandoffPlan {
        switches,
        handoffs: compiled,
    })
}
