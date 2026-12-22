//! Handoff transitions committed with conserved roster custody and usage.

use super::*;
use crate::{
    Phase,
    frontier::{ExternalRequest, Frontier, OriginCounter, assign_external},
    movement::{MovementError, MovementScript, OperatingPlan, switches::ReplayEvent},
    scheduler::Request,
};
use frr_core::key::EntityKindRegistry;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    Offer,
    Acknowledge,
    Deliver(usize),
    Document(usize, usize),
    Receive(usize),
    Expire,
}

/// One scheduled step of a handoff attempt, with the key it is running under.
#[derive(Clone, Copy, Debug)]
pub(super) struct HandoffStep {
    pub(super) attempt: HandoffAttemptId,
    pub(super) index: u32,
    pub(super) key: EventKey,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Scheduled {
    pub(super) key: EventKey,
    pub(super) action: Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Delivery {
    pub(super) set_out_by: EventKey,
    pub(super) delivered_by: EventKey,
}

#[derive(Clone, Debug, Default)]
pub(super) struct MemberState {
    pub(super) delivery: Option<Delivery>,
    pub(super) documents: BTreeSet<EvidenceRef>,
    pub(super) received: Option<EventKey>,
    pub(super) transfer: Option<usize>,
    pub(super) reserved: bool,
}

#[derive(Clone, Debug)]
pub(super) struct AttemptState {
    pub(super) workflow: Option<HandoffState>,
    pub(super) members: Vec<MemberState>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct State {
    pub(super) attempts: BTreeMap<HandoffAttemptId, AttemptState>,
    pub(super) events: Vec<HandoffEvent>,
    pub(super) transfers: Vec<CustodyTransfer>,
    pub(super) intervals: Vec<CustodyInterval>,
}

#[derive(Clone, Debug)]
pub(crate) struct BoundInterchange {
    pub(super) admitted: BTreeMap<HandoffAttemptId, AdmittedHandoff>,
    pub(super) schedule: BTreeMap<HandoffAttemptId, Vec<Scheduled>>,
    pub(super) state: State,
}

impl BoundInterchange {
    pub(crate) fn new(
        epoch: ScenarioEpoch,
        inputs: Vec<AdmittedHandoff>,
    ) -> Result<Self, HandoffError> {
        let mut admitted = BTreeMap::new();
        let mut facilities = BTreeMap::new();
        let mut lineages = BTreeSet::new();
        for input in inputs {
            if input.epoch != epoch {
                return Err(HandoffError::EpochMismatch);
            }
            let spec = &input.attempt;
            let facility = (spec.yard, input.at, spec.capacity_cars);
            if let Some(old) = facilities.insert(spec.trigger.interchange, facility)
                && old != facility
            {
                return Err(HandoffError::CapacityDeclaration(spec.trigger.interchange));
            }
            for member in &spec.members {
                if !lineages.insert((member.car, member.lineage)) {
                    return Err(HandoffError::DuplicateLineage {
                        car: member.car,
                        lineage: member.lineage,
                    });
                }
            }
            let id = spec.attempt;
            if admitted.insert(id, input).is_some() {
                return Err(HandoffError::DuplicateAttempt(id));
            }
        }
        let registry = EntityKindRegistry::built_in().map_err(|_| HandoffError::Snapshot)?;
        let kind = registry.kind(1).map_err(|_| HandoffError::Snapshot)?;
        let mut origins = BTreeSet::new();
        let mut schedule = BTreeMap::new();
        let mut state = State::default();
        for (&id, input) in &admitted {
            let mut identity = b"frr-kernel/handoff-origin/v1\0".to_vec();
            identity.extend(epoch.to_bytes());
            identity.extend(id.to_bytes());
            let digest = ContentHash::hash(&identity);
            let raw = u64::from_be_bytes(digest.as_bytes()[..8].try_into().expect("digest prefix"));
            let origin = EntityKey::new_checked(kind, (raw & ((1 << 47) - 1)) | (1 << 47))
                .map_err(|_| HandoffError::Overflow)?;
            if !origins.insert(origin) {
                return Err(HandoffError::OriginCollision);
            }
            let spec = &input.attempt;
            let mut actions = vec![
                (spec.offered_at, 0, 0, 0, Action::Offer),
                (spec.acknowledged_at, 1, 0, 0, Action::Acknowledge),
            ];
            for (i, (member, bound)) in spec.members.iter().zip(&input.members).enumerate() {
                for (j, document) in member.documentation.iter().enumerate() {
                    actions.push((document.at, 2, i, j, Action::Document(i, j)));
                }
                if let Some(at) = bound.delivered_at {
                    actions.push((at, 3, i, 0, Action::Deliver(i)));
                }
                if let Some(at) = member.received_at {
                    actions.push((at, 4, i, 0, Action::Receive(i)));
                }
            }
            // Known on-time deliveries do not need a future no-op expiry that
            // would artificially extend a private compilation's frontier.
            if input
                .members
                .iter()
                .any(|member| member.delivered_at.is_none())
            {
                actions.push((next_tick(spec.cutoff)?, 5, 0, 0, Action::Expire));
            }
            actions.sort_unstable_by_key(|&(at, rank, member, document, _)| {
                (at, rank, member, document)
            });
            if actions.len() > u32::MAX as usize {
                return Err(HandoffError::Overflow);
            }
            let mut counter = OriginCounter::new(origin);
            let events = actions
                .into_iter()
                .map(|(at, _, _, _, action)| {
                    let key = assign_external(
                        &Frontier::EMPTY,
                        ExternalRequest {
                            t: at,
                            phase: Phase::Yard,
                            target: origin,
                        },
                        &mut counter,
                    )?;
                    Ok(Scheduled { key, action })
                })
                .collect::<Result<Vec<_>, HandoffError>>()?;
            schedule.insert(id, events);
            state.attempts.insert(
                id,
                AttemptState {
                    workflow: None,
                    members: vec![MemberState::default(); spec.members.len()],
                },
            );
        }
        Ok(Self {
            admitted,
            schedule,
            state,
        })
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.admitted.is_empty()
    }

    /// A staged replay may append services, but cannot silently relabel the
    /// commercial delivering carrier of a previously admitted physical visit.
    pub(crate) fn authenticate_carriers(
        &self,
        script: &MovementScript,
        operating: Option<&OperatingPlan>,
    ) -> Result<(), HandoffError> {
        for input in self.admitted.values() {
            for member in &input.attempt.members {
                let run = script
                    .runs
                    .iter()
                    .find(|run| run.train == member.inbound)
                    .ok_or(HandoffError::WrongCarrier(member.car))?;
                let carrier = operating
                    .and_then(|plan| {
                        plan.assignments
                            .iter()
                            .find(|row| row.train == member.inbound)
                            .and_then(|row| row.commercial_carrier)
                    })
                    .unwrap_or(run.railroad);
                if carrier != input.attempt.from {
                    return Err(HandoffError::WrongCarrier(member.car));
                }
            }
        }
        Ok(())
    }

    pub(crate) fn binding(&self, previous: ContentHash) -> ContentHash {
        if self.is_empty() {
            return previous;
        }
        let mut bytes = b"frr-kernel/movement-handoffs/v1\0".to_vec();
        bytes.extend(previous.to_bytes());
        for input in self.admitted.values() {
            super::wire::input(&mut bytes, input);
        }
        ContentHash::hash(&bytes)
    }

    pub(crate) fn state_bytes(&self) -> Vec<u8> {
        super::wire::state(&self.state)
    }

    pub(crate) fn enqueue(
        &self,
        scheduler: &mut crate::scheduler::Scheduler<ReplayEvent>,
    ) -> Result<(), HandoffError> {
        for (&attempt, schedule) in &self.schedule {
            let origin = schedule[0].key.origin;
            let requests = schedule
                .iter()
                .enumerate()
                .map(|(index, event)| Request {
                    at: event.key.t,
                    phase: Phase::Yard,
                    target: origin,
                    payload: ReplayEvent::Handoff(attempt, index as u32),
                })
                .collect();
            let keys = scheduler.enqueue(Frontier::EMPTY, origin, requests)?;
            if !keys.iter().copied().eq(schedule.iter().map(|row| row.key)) {
                return Err(HandoffError::Snapshot);
            }
        }
        Ok(())
    }

    pub(super) fn advance(
        &self,
        state: &mut State,
        roster: &mut EntityRoster,
        step: HandoffStep,
        arrivals: &BTreeMap<(EntityKey, EntityKey), CarArrival>,
        cuts: &[CutFact],
    ) -> Result<(), HandoffError> {
        let HandoffStep {
            attempt,
            index,
            key,
        } = step;
        let input = self.admitted.get(&attempt).ok_or(HandoffError::Snapshot)?;
        let event = self
            .schedule
            .get(&attempt)
            .and_then(|rows| rows.get(index as usize))
            .ok_or(HandoffError::Snapshot)?;
        if event.key != key {
            return Err(HandoffError::Snapshot);
        }
        let spec = &input.attempt;
        let mut current = state
            .attempts
            .get(&attempt)
            .cloned()
            .ok_or(HandoffError::Snapshot)?;
        let stopped = matches!(
            current.workflow,
            Some(HandoffState::Refused { .. } | HandoffState::Expired { .. })
        );
        let mut candidate = None;
        let mut applied = true;
        let mut kind = match event.action {
            Action::Offer => HandoffEventKind::Offered,
            Action::Acknowledge => HandoffEventKind::Acknowledged,
            Action::Deliver(i) => HandoffEventKind::Delivered {
                car: spec.members[i].car,
                lineage: spec.members[i].lineage,
            },
            Action::Document(i, j) => HandoffEventKind::Documentation {
                car: spec.members[i].car,
                lineage: spec.members[i].lineage,
                evidence: spec.members[i].documentation[j].evidence,
            },
            Action::Receive(i) => HandoffEventKind::Received {
                car: spec.members[i].car,
                lineage: spec.members[i].lineage,
            },
            Action::Expire => HandoffEventKind::Expired,
        };
        match event.action {
            Action::Offer => {
                if current.workflow.is_some() {
                    return Err(HandoffError::Snapshot);
                }
                current.workflow = Some(HandoffState::Offered {
                    attempt,
                    lineages: spec.members.iter().map(|member| member.lineage).collect(),
                    cutoff: spec.cutoff,
                });
            }
            Action::Acknowledge => {
                if !matches!(current.workflow, Some(HandoffState::Offered { .. })) {
                    return Err(HandoffError::InvalidSchedule(
                        "acknowledgment without offer",
                    ));
                }
                let used: usize = state
                    .attempts
                    .iter()
                    .filter(|(id, _)| {
                        self.admitted[id].attempt.trigger.interchange == spec.trigger.interchange
                    })
                    .map(|(_, state)| {
                        state
                            .members
                            .iter()
                            .filter(|member| member.reserved)
                            .count()
                    })
                    .sum();
                if used
                    .checked_add(spec.members.len())
                    .is_none_or(|count| count > spec.capacity_cars as usize)
                {
                    let cause = HandoffRefusal::ReceivingCapacity;
                    current.workflow = Some(HandoffState::Refused {
                        cause: cause.clone(),
                        at: key.t,
                    });
                    kind = HandoffEventKind::Refused(cause);
                } else {
                    for member in &mut current.members {
                        member.reserved = true;
                    }
                    current.workflow = Some(HandoffState::Acknowledged {
                        reservation: None,
                        cutoff: spec.cutoff,
                    });
                }
            }
            Action::Deliver(i) => {
                if stopped {
                    applied = false;
                } else {
                    if !matches!(
                        current.workflow,
                        Some(HandoffState::Acknowledged { .. } | HandoffState::Delivered { .. })
                    ) || !current.members[i].reserved
                        || key.t > spec.cutoff
                    {
                        return Err(HandoffError::InvalidSchedule(
                            "delivery without live acknowledgment",
                        ));
                    }
                    let member = &spec.members[i];
                    let bound = &input.members[i];
                    if arrivals.get(&(member.car, member.inbound)) != Some(&bound.arrival) {
                        return Err(HandoffError::WrongArrival(member.car));
                    }
                    let setout = holding(roster, cuts, bound.arrival, spec.from)?;
                    if setout.t != bound.set_out_at
                        || bound.set_out_by.is_some_and(|expected| expected != setout)
                        || setout.t
                            <= bound
                                .completion
                                .completed
                                .t
                                .max(bound.arrival.committed_by.t)
                        || key.t <= setout.t
                    {
                        return Err(HandoffError::UnprovenSetout(member.car));
                    }
                    current.members[i].delivery = Some(Delivery {
                        set_out_by: setout,
                        delivered_by: key,
                    });
                    if let Some(open) = state
                        .intervals
                        .iter()
                        .rev()
                        .find(|row| row.car == member.car && row.to.is_none())
                    {
                        if open.custodian != spec.from {
                            return Err(HandoffError::WrongCarrier(member.car));
                        }
                    } else {
                        state.intervals.push(CustodyInterval {
                            car: member.car,
                            custodian: spec.from,
                            from: setout,
                            to: None,
                        });
                    }
                    if current
                        .members
                        .iter()
                        .all(|member| member.delivery.is_some())
                    {
                        current.workflow = Some(HandoffState::Delivered { at: key.t });
                    }
                    candidate = Some(i);
                }
            }
            Action::Document(i, j) => {
                if current.workflow.is_none() {
                    return Err(HandoffError::InvalidSchedule("document without offer"));
                }
                if stopped && current.members[i].delivery.is_none() {
                    applied = false;
                } else {
                    applied = current.members[i]
                        .documents
                        .insert(spec.members[i].documentation[j].evidence);
                    candidate = Some(i);
                }
            }
            Action::Receive(i) => {
                if stopped && current.members[i].delivery.is_none() {
                    applied = false;
                } else if current.members[i].delivery.is_none() {
                    return Err(HandoffError::InvalidSchedule(
                        "receipt without committed delivery",
                    ));
                } else {
                    // Confirmation after physical-delivery custody and pickup
                    // remains a separate fact, and never transfers twice.
                    applied = current.members[i].received.is_none();
                    if applied {
                        current.members[i].received = Some(key);
                    }
                    if current
                        .members
                        .iter()
                        .all(|member| member.received.is_some())
                    {
                        current.workflow = Some(HandoffState::Received { at: key.t });
                    }
                    candidate = Some(i);
                }
            }
            Action::Expire => {
                applied = !stopped
                    && current
                        .members
                        .iter()
                        .any(|member| member.delivery.is_none());
                if applied {
                    current.workflow = Some(HandoffState::Expired { at: key.t });
                    for member in &mut current.members {
                        if member.delivery.is_none() {
                            member.reserved = false;
                        }
                    }
                }
            }
        }
        if let Some(i) = candidate {
            let supplied = &spec.members[i];
            let member = &mut current.members[i];
            if let Some(delivery) = member.delivery
                && member.transfer.is_none()
                && match spec.trigger.on {
                    CustodyOn::PhysicalDelivery => true,
                    CustodyOn::ConfirmedReceipt => member.received.is_some(),
                    CustodyOn::DeliveryWithDocumentation => supplied
                        .required_documents
                        .iter()
                        .all(|doc| member.documents.contains(doc)),
                }
            {
                let setout = holding(roster, cuts, input.members[i].arrival, spec.from)?;
                if setout != delivery.set_out_by {
                    return Err(HandoffError::UnprovenSetout(supplied.car));
                }
                if state
                    .transfers
                    .iter()
                    .any(|old| old.car == supplied.car && old.lineage == supplied.lineage)
                {
                    return Err(HandoffError::DuplicateLineage {
                        car: supplied.car,
                        lineage: supplied.lineage,
                    });
                }
                roster.transfer_custody(supplied.car, spec.from, spec.to)?;
                let old = state
                    .intervals
                    .iter_mut()
                    .rev()
                    .find(|row| row.car == supplied.car && row.to.is_none())
                    .ok_or(HandoffError::Snapshot)?;
                if old.custodian != spec.from {
                    return Err(HandoffError::WrongCarrier(supplied.car));
                }
                old.to = Some(key);
                state.intervals.push(CustodyInterval {
                    car: supplied.car,
                    custodian: spec.to,
                    from: key,
                    to: None,
                });
                member.transfer = Some(state.transfers.len());
                state.transfers.push(CustodyTransfer {
                    car: supplied.car,
                    from: spec.from,
                    to: spec.to,
                    interchange: spec.trigger.interchange,
                    lineage: supplied.lineage,
                    attempt,
                    yard: spec.yard,
                    at: input.at,
                    arrival: input.members[i].arrival,
                    set_out_by: delivery.set_out_by,
                    delivered_by: delivery.delivered_by,
                    committed_by: key,
                    trigger: spec.trigger.clone(),
                });
            }
        }
        state.events.push(HandoffEvent {
            committed_by: key,
            attempt,
            interchange: spec.trigger.interchange,
            kind,
            applied,
            state: current.workflow.clone().ok_or(HandoffError::Snapshot)?,
        });
        state.attempts.insert(attempt, current);
        Ok(())
    }

    pub(super) fn after_switch(
        &self,
        state: &mut State,
        work: &SwitchWork,
        at: AnchorId,
        carrier: RailroadId,
        key: EventKey,
    ) -> Result<(), HandoffError> {
        // Releasing or refusing a receiving slot does not release the car's
        // actual custody. Only a committed qualifying handoff may change it;
        // a raw pickup or setout cannot relabel the owner through SwitchWork.
        for &car in work.set_out.iter().chain(&work.pick_up) {
            let visit = self
                .admitted
                .values()
                .flat_map(|input| {
                    input.attempt.members.iter().zip(&input.members).filter_map(
                        move |(member, bound)| {
                            (member.car == car && key > bound.arrival.committed_by)
                                .then_some((bound.arrival.committed_by, input.attempt.from))
                        },
                    )
                })
                .max_by_key(|(arrival, _)| *arrival);
            let Some((_, from)) = visit else {
                continue;
            };
            let owner = state
                .intervals
                .iter()
                .rev()
                .find(|row| row.car == car && row.to.is_none())
                .map_or(from, |row| row.custodian);
            if work.custodian != owner || carrier != owner {
                return Err(HandoffError::WrongCarrier(car));
            }
        }
        for (&attempt, input) in &self.admitted {
            let current = state
                .attempts
                .get_mut(&attempt)
                .ok_or(HandoffError::Snapshot)?;
            for (i, supplied) in input.attempt.members.iter().enumerate() {
                // An early reservation for a later physical visit cannot
                // govern the pickup that brings this car to that visit.
                if current.members[i].reserved
                    && work.pick_up.contains(&supplied.car)
                    && key > input.members[i].arrival.committed_by
                {
                    if current.members[i].transfer.is_none() {
                        return Err(HandoffError::MissingDeclaration(supplied.car));
                    }
                    if work.custodian != input.attempt.to || carrier != input.attempt.to {
                        return Err(HandoffError::WrongCarrier(supplied.car));
                    }
                    if at != input.at {
                        return Err(HandoffError::WrongOrigin(supplied.car));
                    }
                    current.members[i].reserved = false;
                }
            }
        }
        Ok(())
    }

    pub(crate) fn switched(
        &self,
        work: &SwitchWork,
        at: AnchorId,
        carrier: RailroadId,
        key: EventKey,
    ) -> Result<Self, HandoffError> {
        let mut next = self.clone();
        self.after_switch(&mut next.state, work, at, carrier, key)?;
        Ok(next)
    }
}

impl MovementReplay {
    pub fn handoff_events(&self) -> impl ExactSizeIterator<Item = &HandoffEvent> {
        self.interchange.state.events.iter()
    }
    pub fn custody_transfers(&self) -> impl ExactSizeIterator<Item = &CustodyTransfer> {
        self.interchange.state.transfers.iter()
    }
    pub fn custody_intervals(&self) -> impl ExactSizeIterator<Item = &CustodyInterval> {
        self.interchange.state.intervals.iter()
    }

    pub fn handoff_transfer(
        &self,
        car: EntityKey,
        inbound: EntityKey,
        handoff: Handoff,
    ) -> Result<Option<CustodyTransfer>, HandoffError> {
        let matches = |input: &AdmittedHandoff| {
            input.attempt.trigger.interchange == handoff.interchange
                && input.attempt.from == handoff.from
                && input.attempt.to == handoff.to
                && input
                    .attempt
                    .members
                    .iter()
                    .any(|member| member.car == car && member.inbound == inbound)
        };
        if !self.interchange.admitted.values().any(matches) {
            return Err(HandoffError::MissingDeclaration(car));
        }
        Ok(self
            .interchange
            .state
            .transfers
            .iter()
            .rev()
            .find(|row| {
                row.car == car
                    && row.arrival.train == inbound
                    && row.interchange == handoff.interchange
                    && row.from == handoff.from
                    && row.to == handoff.to
            })
            .cloned())
    }

    pub(crate) fn handoff_holding(&self, transfer: &CustodyTransfer) -> Result<(), HandoffError> {
        // The retained physical setout belongs to the delivering carrier; the
        // qualifying custody event is what permits its unchanged holding place
        // to belong to the receiving carrier now.
        if self.roster().location(transfer.car) != Some(CarLocation::External(transfer.to)) {
            return Err(HandoffError::CarAlreadyMoved(transfer.car));
        }
        let facts = cuts(self);
        let mut touches = facts.iter().filter(|cut| {
            cut.key > transfer.arrival.committed_by
                && (cut.work.pick_up.contains(&transfer.car)
                    || cut.work.set_out.contains(&transfer.car))
        });
        let cut = touches
            .next()
            .ok_or(HandoffError::UnprovenSetout(transfer.car))?;
        if touches.next().is_some()
            || cut.key != transfer.set_out_by
            || cut.at != transfer.at
            || cut.work.train != transfer.arrival.train
            || cut.work.custodian != transfer.from
            || !cut.work.set_out.contains(&transfer.car)
            || cut.work.pick_up.contains(&transfer.car)
        {
            return Err(HandoffError::UnprovenSetout(transfer.car));
        }
        let frontier = self.scheduler.frontier().last();
        if self
            .switch_plan
            .iter()
            .zip(&self.switch_keys)
            .any(|(cut, key)| {
                frontier.is_none_or(|last| *key > last)
                    && (cut.work.pick_up.contains(&transfer.car)
                        || cut.work.set_out.contains(&transfer.car))
            })
        {
            return Err(HandoffError::PendingCarWork(transfer.car));
        }
        Ok(())
    }

    pub(crate) fn commit_handoff(
        &mut self,
        key: EventKey,
        attempt: HandoffAttemptId,
        index: u32,
    ) -> Result<Option<EventKey>, MovementError> {
        if self.scheduler.record(self.interchange_key)
            != Some(self.interchange.state_bytes().as_slice())
        {
            return Err(MovementError::Snapshot);
        }
        let arrivals = self
            .arrivals()
            .map(|row| ((row.car, row.train), row))
            .collect();
        let facts = cuts(self);
        let mut next = self.interchange.state.clone();
        let mut roster = self.script.roster.clone();
        self.interchange
            .advance(
                &mut next,
                &mut roster,
                HandoffStep {
                    attempt,
                    index,
                    key,
                },
                &arrivals,
                &facts,
            )
            .map_err(MovementError::Interchange)?;
        let observation = super::wire::event(next.events.last().ok_or(MovementError::Snapshot)?);
        let usage: Vec<_> = next.transfers[self.interchange.state.transfers.len()..]
            .iter()
            .map(super::wire::transfer)
            .collect();
        let mut physical = self.state()?;
        physical.events = physical
            .events
            .checked_add(1)
            .ok_or(MovementError::Overflow)?;
        let writes = BTreeMap::from([
            (self.state_key, physical.encode()),
            (self.roster_key, roster.encode()),
            (self.interchange_key, super::wire::state(&next)),
        ]);
        let committed = self.scheduler.dispatch(
            |view, txn| {
                if view.key() != key || *view.payload() != ReplayEvent::Handoff(attempt, index) {
                    return Err(KernelFault::StaleBoundary);
                }
                for (&target, bytes) in &writes {
                    txn.write(target, bytes.clone());
                }
                txn.observe(observation.clone());
                for row in &usage {
                    txn.record_usage(row.clone());
                }
                Ok(())
            },
            |_, txn| {
                if txn.writes().eq(writes
                    .iter()
                    .map(|(&target, bytes)| (target, bytes.as_slice())))
                    && txn.observations() == std::slice::from_ref(&observation)
                    && txn.usage() == usage
                    && txn.scheduled().is_empty()
                {
                    Ok(())
                } else {
                    Err(KernelFault::InvariantBreach { po: 19, at: key })
                }
            },
        )?;
        self.script.roster = roster;
        self.interchange.state = next;
        Ok(committed)
    }
}
