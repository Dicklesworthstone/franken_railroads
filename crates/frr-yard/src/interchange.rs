//! Interchange workflow, physical setout and documentary evidence. A handoff
//! belongs to a specific attempt and roster. A cut is only a movement locator.
use super::*;
use crate::work::facts;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
struct Member {
    lineage: HandoffLineageId,
    on: CustodyOn,
    required: BTreeSet<EvidenceRef>,
    documents: BTreeMap<EvidenceRef, EventKey>,
    delivered: Option<EventKey>,
    confirmed: Option<EventKey>,
}
impl Member {
    fn qualifies(&self) -> bool {
        self.delivered.is_some()
            && match self.on {
                CustodyOn::PhysicalDelivery => true,
                CustodyOn::ConfirmedReceipt => self.confirmed.is_some(),
                CustodyOn::DeliveryWithDocumentation => self
                    .required
                    .iter()
                    .all(|doc| self.documents.contains_key(doc)),
            }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Exchange {
    attempt: HandoffAttemptId,
    source: CutAccess,
    from: RailroadId,
    to: RailroadId,
    track: TrackId,
    enter: TrackEnd,
    lead: LeadId,
    cutoff: Tick,
    members: BTreeMap<EntityKey, Member>,
    status: Option<HandoffState>,
    last: Option<EventKey>,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(crate) struct Handoffs {
    attempts: BTreeMap<HandoffAttemptId, Exchange>,
    due: BTreeMap<(EntityKey, HandoffLineageId), (HandoffAttemptId, EventKey)>,
}

impl YardState {
    /// Pin the agreed route, ordered membership, documentary predicates and
    /// custody trigger before an offer enters the calendar.
    pub fn prepare_handoff(
        &mut self,
        attempt: HandoffAttemptId,
        source: CutAccess,
        carriers: (RailroadId, RailroadId),
        destination: (TrackId, TrackEnd, LeadId),
        cutoff: Tick,
        roster: impl IntoIterator<Item = (EntityKey, HandoffLineageId, CustodyOn, Vec<EvidenceRef>)>,
    ) -> Result<YardEvent, YardFault> {
        let (from, to) = carriers;
        let (track, enter, lead) = destination;
        let invalid = YardFault::InvalidHandoff(attempt);
        let keys = self.named_cut(source.cut)?;
        if from == to
            || self.handoffs.attempts.contains_key(&attempt)
            || self.track_spec(track)?.role != TrackRole::Interchange
            || !matches!(
                self.track_spec(source.track)?.role,
                TrackRole::Bowl | TrackRole::Staging
            )
            || !self.track_spec(track)?.access.contains(&(enter, lead))
            || !self
                .track_spec(source.track)?
                .access
                .contains(&(source.end, lead))
            || cut_order(keys) != source.expected_order
        {
            return Err(invalid);
        }
        let mut members = BTreeMap::new();
        let mut lineages = SmallVec::new();
        for (car, lineage, on, docs) in roster {
            let required: BTreeSet<_> = docs.iter().copied().collect();
            if keys.get(members.len()) != Some(&car)
                || required.len() != docs.len()
                || (on == CustodyOn::DeliveryWithDocumentation && required.is_empty())
            {
                return Err(invalid);
            }
            members.insert(
                car,
                Member {
                    lineage,
                    on,
                    required,
                    documents: BTreeMap::new(),
                    delivered: None,
                    confirmed: None,
                },
            );
            lineages.push(lineage);
        }
        if members.len() != keys.len() {
            return Err(invalid);
        }
        self.handoffs.attempts.insert(
            attempt,
            Exchange {
                attempt,
                source,
                from,
                to,
                track,
                enter,
                lead,
                cutoff,
                members,
                status: None,
                last: None,
            },
        );
        Ok(YardEvent::InterchangeOffered {
            cut: source.cut,
            to,
            attempt,
            lineages,
        })
    }

    pub fn handoff_state(&self, id: HandoffAttemptId) -> Option<&HandoffState> {
        self.handoffs.attempts.get(&id)?.status.as_ref()
    }
    /// Expiry terminates the outstanding portion of a split cut. A member
    /// already delivered or confirmed retains its actual event time.
    pub fn member_state(
        &self,
        id: HandoffAttemptId,
        car: EntityKey,
        lineage: HandoffLineageId,
    ) -> Option<HandoffState> {
        let h = self.handoffs.attempts.get(&id)?;
        let m = h.members.get(&car).filter(|m| m.lineage == lineage)?;
        if let Some(at) = m.confirmed {
            Some(HandoffState::Received { at: at.t })
        } else if let Some(at) = m.delivered {
            Some(HandoffState::Delivered { at: at.t })
        } else {
            h.status.clone()
        }
    }
    pub fn handoff_document(
        &self,
        id: HandoffAttemptId,
        car: EntityKey,
        lineage: HandoffLineageId,
        evidence: EvidenceRef,
    ) -> Option<EventKey> {
        self.handoffs
            .attempts
            .get(&id)?
            .members
            .get(&car)
            .filter(|m| m.lineage == lineage)?
            .documents
            .get(&evidence)
            .copied()
    }
    pub fn custody_due(
        &self,
        car: EntityKey,
        lineage: HandoffLineageId,
    ) -> Option<(HandoffAttemptId, EventKey)> {
        self.handoffs.due.get(&(car, lineage)).copied()
    }
}

impl Exchange {
    fn invalid(&self) -> YardFault {
        YardFault::InvalidHandoff(self.attempt)
    }

    fn grant(&self) -> Option<GrantId> {
        match self.status {
            Some(HandoffState::Acknowledged { reservation, .. }) => reservation,
            _ => None,
        }
    }

    fn status(&mut self, status: HandoffState, out: &mut YardOutputs) {
        self.status = Some(status.clone());
        out.obs.push(YardObs::Handoff {
            attempt: self.attempt,
            state: status,
        });
    }

    fn offer(
        &mut self,
        state: &YardState,
        cut: CutId,
        to: RailroadId,
        lineages: &[HandoffLineageId],
        at: EventKey,
        out: &mut YardOutputs,
    ) -> Result<(), YardFault> {
        let cars = state.named_cut(cut)?;
        if self.status.is_some()
            || cut != self.source.cut
            || self.to != to
            || at.t > self.cutoff
            || cars.len() != lineages.len()
            || cut_order(cars) != self.source.expected_order
        {
            return Err(self.invalid());
        }
        for (&car, &lineage) in cars.iter().zip(lineages) {
            if self.members.get(&car).is_none_or(|m| m.lineage != lineage)
                || state.custody_due(car, lineage).is_some()
                || state.handoffs.attempts.values().any(|a| {
                    a.members.contains_key(&car)
                        && matches!(
                            a.status,
                            Some(
                                HandoffState::Offered { .. }
                                    | HandoffState::Acknowledged { .. }
                                    | HandoffState::Delivered { .. }
                            )
                        )
                })
            {
                return Err(self.invalid());
            }
        }
        self.source_range(state, cars)?;
        self.status(
            HandoffState::Offered {
                attempt: self.attempt,
                lineages: lineages.to_vec(),
                cutoff: self.cutoff,
            },
            out,
        );
        Ok(())
    }

    fn source_range(
        &self,
        state: &YardState,
        cars: &[EntityKey],
    ) -> Result<std::ops::Range<usize>, YardFault> {
        let slot = &state.tracks[state.track_slot(self.source.track)?];
        let n = cars.len();
        if slot.reserved_by.is_some() || state.local.owns(slot.track) {
            return Err(YardFault::MissingClaim(slot.track));
        }
        let range = match self.source.end {
            TrackEnd::A => 0..n,
            TrackEnd::B => slot.cars.len().checked_sub(n).ok_or(self.invalid())?..slot.cars.len(),
        };
        if slot.cars.get(range.clone()) != Some(cars) {
            return Err(YardFault::InvalidOrder(self.source.cut));
        }
        Ok(range)
    }

    fn target(
        &self,
        state: &YardState,
        grant: Option<GrantId>,
        mm: u64,
    ) -> Result<usize, YardFault> {
        let i = state.track_slot(self.track)?;
        let slot = &state.tracks[i];
        if slot.reserved_by != grant
            || state.local.owns(self.track)
            || grant.is_some()
                && state
                    .tracks
                    .iter()
                    .any(|t| t.track != self.track && t.reserved_by == grant)
        {
            return Err(YardFault::MissingClaim(self.track));
        }
        let end = slot
            .used_mm
            .checked_add(mm)
            .ok_or(YardFault::LimitExceeded)?;
        let clear = state.track_spec(self.track)?.clear_mm;
        if end > clear {
            return Err(YardFault::OverCapacity {
                track: self.track,
                by_mm: end - clear,
            });
        }
        Ok(i)
    }

    fn release(&self, state: &mut YardState, out: &mut YardOutputs) -> Result<(), YardFault> {
        if let Some(grant) = self.grant() {
            let i = state.track_slot(self.track)?;
            // An expired reservation can already have a new owner.
            if state.tracks[i].reserved_by == Some(grant) {
                state.tracks[i].reserved_by = None;
                state.tracks[i].write(out)?;
            }
        }
        Ok(())
    }

    fn acknowledge(
        &mut self,
        state: &YardState,
        input: &dyn YardInputs,
        at: EventKey,
        reservation: Option<GrantId>,
        cutoff: Tick,
        out: &mut YardOutputs,
    ) -> Result<(), YardFault> {
        if !matches!(self.status, Some(HandoffState::Offered { .. }))
            || cutoff != self.cutoff
            || at.t > cutoff
        {
            return Err(self.invalid());
        }
        if let Some(id) = reservation
            && state
                .handoffs
                .attempts
                .values()
                .any(|a| a.grant() == Some(id))
        {
            return Err(YardFault::MissingClaim(self.track));
        }
        let mm = self.members.keys().try_fold(0u64, |mm, &c| {
            mm.checked_add(facts(state, input, c)?.length_mm)
                .ok_or(YardFault::LimitExceeded)
        })?;
        self.target(state, reservation, mm)?;
        self.status(
            HandoffState::Acknowledged {
                reservation,
                cutoff,
            },
            out,
        );
        Ok(())
    }

    fn stop(
        &mut self,
        state: &mut YardState,
        input: &dyn YardInputs,
        at: EventKey,
        cause: Option<&HandoffRefusal>,
        out: &mut YardOutputs,
    ) -> Result<(), YardFault> {
        if !matches!(
            self.status,
            Some(HandoffState::Offered { .. } | HandoffState::Acknowledged { .. })
        ) || (cause.is_some() && self.members.values().any(|m| m.delivered.is_some()))
        {
            return Err(self.invalid());
        }
        let status = if let Some(reason) = cause {
            if at.t > self.cutoff {
                return Err(YardFault::InvalidTiming);
            }
            if let HandoffRefusal::CustomsHeld { hold } = reason
                && !self
                    .members
                    .keys()
                    .any(|&c| input.car(c).is_some_and(|f| f.customs == Some(*hold)))
            {
                return Err(self.invalid());
            }
            HandoffState::Refused {
                cause: reason.clone(),
                at: at.t,
            }
        } else {
            if at.t <= self.cutoff {
                return Err(YardFault::InvalidTiming);
            }
            HandoffState::Expired { at: at.t }
        };
        self.release(state, out)?;
        self.status(status, out);
        Ok(())
    }

    fn deliver(
        &mut self,
        state: &mut YardState,
        input: &dyn YardInputs,
        at: EventKey,
        cut: CutId,
        to: RailroadId,
        out: &mut YardOutputs,
    ) -> Result<(), YardFault> {
        if !matches!(self.status, Some(HandoffState::Acknowledged { .. }))
            || self.to != to
            || at.t > self.cutoff
        {
            return Err(self.invalid());
        }
        if !state.lead_available(self.lead, at.t) {
            return Err(YardFault::LeadUnavailable(self.lead));
        }
        let mut cars = state.named_cut(cut)?.to_vec();
        let range = self.source_range(state, &cars)?;
        let mut mm = 0u64;
        for &car in &cars {
            if self.members.get(&car).is_none_or(|m| m.delivered.is_some()) {
                return Err(self.invalid());
            }
            let f = facts(state, input, car)?;
            if let Some(hold) = f.customs {
                return Err(YardFault::CustomsHeld { car, hold });
            }
            if f.mechanical != MechanicalDisposition::InService {
                return Err(YardFault::InvalidCar { car });
            }
            mm = mm
                .checked_add(f.length_mm)
                .ok_or(YardFault::LimitExceeded)?;
        }
        let src = state.track_slot(self.source.track)?;
        let dst = self.target(state, self.grant(), mm)?;
        let capacity = state.track_spec(self.track)?.clear_mm;
        for &car in &cars {
            state.wait_in_bowl(car, at.t, WaitCause::HeldByPlan)?;
            state.served_at(car, at.t)?;
            self.members
                .get_mut(&car)
                .ok_or(YardFault::InvalidCar { car })?
                .delivered = Some(at);
            out.cars.push((car, CarMove::ToInterchange(to)));
        }
        let source = &mut state.tracks[src];
        source.used_mm = source
            .used_mm
            .checked_sub(mm)
            .ok_or(YardFault::InvalidState)?;
        source.cars.drain(range);
        source.write(out)?;
        if self.enter == self.source.end {
            cars.reverse()
        }
        state.tracks[dst].insert(self.enter, &cars, mm, capacity)?;
        if self.members.values().all(|m| m.delivered.is_some()) {
            state.tracks[dst].reserved_by = None;
            self.status(HandoffState::Delivered { at: at.t }, out);
        }
        state.tracks[dst].write(out)?;
        Ok(())
    }

    fn receive(
        &mut self,
        state: &YardState,
        at: EventKey,
        cut: CutId,
        from: RailroadId,
        out: &mut YardOutputs,
    ) -> Result<(), YardFault> {
        if from != self.from {
            return Err(self.invalid());
        }
        let invalid = self.invalid();
        for car in state.named_cut(cut)? {
            let m = self.members.get_mut(car).ok_or(invalid.clone())?;
            if m.delivered.is_none() || m.confirmed.is_some() {
                return Err(invalid);
            }
            m.confirmed = Some(at);
        }
        if self.members.values().all(|m| m.confirmed.is_some()) {
            self.status(HandoffState::Received { at: at.t }, out);
        }
        Ok(())
    }

    fn document(
        &mut self,
        at: EventKey,
        car: EntityKey,
        lineage: HandoffLineageId,
        evidence: EvidenceRef,
        out: &mut YardOutputs,
    ) -> Result<(), YardFault> {
        let invalid = self.invalid();
        let m = self.members.get_mut(&car).ok_or(invalid.clone())?;
        if m.lineage != lineage
            || !m.required.contains(&evidence)
            || self.status.is_none()
            || m.delivered.is_none()
                && (at.t > self.cutoff
                    || matches!(
                        self.status,
                        Some(HandoffState::Expired { .. } | HandoffState::Refused { .. })
                    ))
        {
            return Err(invalid);
        }
        if let std::collections::btree_map::Entry::Vacant(v) = m.documents.entry(evidence) {
            v.insert(at);
            out.obs.push(YardObs::Documented {
                attempt: self.attempt,
                car,
                lineage,
                evidence,
            });
        }
        Ok(())
    }

    fn qualify(
        &self,
        state: &mut YardState,
        at: EventKey,
        out: &mut YardOutputs,
    ) -> Result<(), YardFault> {
        for (&car, m) in &self.members {
            if !m.qualifies() {
                continue;
            }
            let key = (car, m.lineage);
            if let Some(&(id, _)) = state.handoffs.due.get(&key) {
                if id != self.attempt {
                    return Err(self.invalid());
                }
                continue;
            }
            state.handoffs.due.insert(key, (self.attempt, at));
            out.obs.push(YardObs::CustodyDue {
                attempt: self.attempt,
                car,
                lineage: m.lineage,
                from: self.from,
                to: self.to,
                on: m.on.clone(),
                at,
            });
        }
        Ok(())
    }
}

pub(crate) fn apply(
    state: &mut YardState,
    input: &dyn YardInputs,
    at: EventKey,
    ev: &YardEvent,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    use YardEvent::*;
    let id = match *ev {
        InterchangeOffered { attempt, .. }
        | InterchangeAcknowledged { attempt, .. }
        | InterchangeRefused { attempt, .. }
        | InterchangeExpired { attempt }
        | InterchangeDelivered { attempt, .. }
        | InterchangeReceived { attempt, .. }
        | InterchangeDocumentation { attempt, .. } => attempt,
        _ => return Err(YardFault::InvalidState),
    };
    let mut h = state
        .handoffs
        .attempts
        .remove(&id)
        .ok_or(YardFault::InvalidHandoff(id))?;
    if h.last.is_some_and(|last| at < last) {
        return Err(YardFault::InvalidTiming);
    }
    match *ev {
        InterchangeOffered {
            cut,
            to,
            ref lineages,
            ..
        } => h.offer(state, cut, to, lineages, at, out)?,
        InterchangeAcknowledged {
            reservation,
            cutoff,
            ..
        } => h.acknowledge(state, input, at, reservation, cutoff, out)?,
        InterchangeRefused { ref cause, .. } => h.stop(state, input, at, Some(cause), out)?,
        InterchangeExpired { .. } => h.stop(state, input, at, None, out)?,
        InterchangeDelivered { cut, to, .. } => h.deliver(state, input, at, cut, to, out)?,
        InterchangeReceived { cut, from, .. } => h.receive(state, at, cut, from, out)?,
        InterchangeDocumentation {
            car,
            lineage,
            evidence,
            ..
        } => h.document(at, car, lineage, evidence, out)?,
        _ => return Err(YardFault::InvalidState),
    }
    if !matches!(ev, InterchangeDocumentation { .. }) || !out.obs.is_empty() {
        h.last = Some(at);
        h.qualify(state, at, out)?;
    }
    state.handoffs.attempts.insert(id, h);
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests;
