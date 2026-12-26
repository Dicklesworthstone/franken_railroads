//! Yard-owned snapshot and the pure kernel-facing step (§17.3–4).
use super::*;
use crate::inspect::{Inspection, InspectionLaw};
use frr_core::key::EntityKindRegistry;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackState {
    pub track: TrackId,
    /// Physical order from A to B, independent of the direction of travel.
    pub cars: Vec<EntityKey>,
    pub used_mm: u64,
    pub reserved_by: Option<GrantId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueueItem {
    Train(EntityKey),
    Cut(CutId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerState {
    pub pool: u8,
    pub shift: u8,
    pub busy_until: SmallVec<[Tick; 8]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct YardJobState {
    pub job: JobId,
    pub revision: u32,
    pub batch: Option<SubcutBatch>,
    pub claims: SmallVec<[GrantId; 4]>,
}

/// Bind the train's actual ordered car keys at the approach. A consist
/// revision alone is a commitment and cannot reconstruct this list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inbound {
    pub run: ServiceRun,
    pub consist: ConsistRevision,
    pub cars: Vec<EntityKey>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Received {
    pub run: ServiceRun,
    pub track: TrackId,
    pub visit: u32,
    pub cars: Vec<EntityKey>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct YardState {
    pub spec: YardId,
    pub spec_version: u32,
    pub plan: BlockToTrackPlanRef,
    pub tracks: Vec<TrackState>,
    pub queues: Vec<(Stage, VecDeque<QueueItem>)>,
    pub servers: Vec<ServerState>,
    pub jobs: Vec<YardJobState>,
    pub visit_ordinals: BTreeMap<EntityKey, u32>,

    // Private snapshot data needed to replay the named writes. The immutable
    // rule set and quantiles are shared across forks, never looked up globally.
    pub(crate) layout: Arc<YardSpec>,
    pub(crate) law: Arc<InspectionLaw>,
    pub(crate) approach: BTreeMap<EntityKey, Inbound>,
    pub(crate) received: BTreeMap<EntityKey, Received>,
    pub(crate) visits: BTreeMap<EntityKey, VisitDwell>,
    // Physical length is fixed for a visit. Other facts, including holds
    // and a car's block, may change under the kernel's authority.
    pub(crate) admitted_mm: BTreeMap<EntityKey, u64>,
    pub(crate) running: BTreeMap<JobToken, Inspection>,
    pub(crate) completed: BTreeMap<JobToken, EntityKey>,
    pub(crate) work: work::Work,
    pub(crate) sorting: classify::Sorting,
    pub(crate) assembly: pull::Assembly,
    pub(crate) brakes: brake::Testing,
    pub(crate) connections: dwell::Connections,
    pub(crate) local: local::Locals,
    pub(crate) handoffs: interchange::Handoffs,
}

impl YardState {
    pub fn new(layout: YardSpec, version: u32, world: u64, shift: u8) -> Result<Self, SpecFault> {
        layout.validate()?;
        if shift >= 3 {
            return Err(SpecFault::InvalidShift);
        }
        let tracks = layout
            .tracks()
            .map(|track| TrackState {
                track: track.id,
                cars: Vec::new(),
                used_mm: 0,
                reserved_by: None,
            })
            .collect();
        let servers = layout
            .servers
            .iter()
            .enumerate()
            .map(|(pool, spec)| {
                let slots = spec.count_by_shift.into_iter().max().unwrap_or_default();
                ServerState {
                    pool: pool as u8,
                    shift,
                    busy_until: smallvec::smallvec![Tick::new(i64::MIN); usize::from(slots)],
                }
            })
            .collect();
        let queues = [Stage::AwaitInspect, Stage::InboundInspect, Stage::AwaitSort]
            .into_iter()
            .map(|stage| (stage, VecDeque::new()))
            .collect();
        let law = Arc::new(InspectionLaw::new(&layout, world)?);
        Ok(Self {
            spec: layout.id,
            spec_version: version,
            plan: layout.plan,
            layout: Arc::new(layout),
            law,
            tracks,
            queues,
            servers,
            jobs: Vec::new(),
            visit_ordinals: BTreeMap::new(),
            approach: BTreeMap::new(),
            received: BTreeMap::new(),
            visits: BTreeMap::new(),
            admitted_mm: BTreeMap::new(),
            running: BTreeMap::new(),
            completed: BTreeMap::new(),
            work: Default::default(),
            sorting: Default::default(),
            assembly: Default::default(),
            brakes: Default::default(),
            connections: Default::default(),
            local: Default::default(),
            handoffs: Default::default(),
        })
    }

    pub fn layout(&self) -> &YardSpec {
        &self.layout
    }
    pub fn dwell(&self, car: EntityKey) -> Option<&VisitDwell> {
        self.visits.get(&car)
    }

    /// Snapshot the approach order after the caller resolves the consist.
    /// A retry may repeat that snapshot but cannot silently substitute cars.
    pub fn offer(&mut self, inbound: Inbound) -> Result<(), YardFault> {
        let train = inbound.consist.train;
        let kinds = EntityKindRegistry::built_in().map_err(|_| YardFault::InvalidState)?;
        let train_kind = kinds.kind(2).map_err(|_| YardFault::InvalidState)?;
        let car_kind = kinds.kind(3).map_err(|_| YardFault::InvalidState)?;
        if train.kind() != train_kind
            || inbound.cars.is_empty()
            || self.received.contains_key(&train)
            || self
                .received
                .values()
                .any(|active| active.run == inbound.run)
            || self.approach.get(&train).is_some_and(|old| old != &inbound)
            || self
                .approach
                .values()
                .any(|old| old.consist.train != train && old.run == inbound.run)
        {
            return Err(YardFault::InvalidConsist { train });
        }
        if inbound.cars.len() > usize::from(u16::MAX) {
            return Err(YardFault::LimitExceeded);
        }
        let mut unique = BTreeSet::new();
        for &car in &inbound.cars {
            if car.kind() != car_kind || self.visits.contains_key(&car) || !unique.insert(car) {
                return Err(YardFault::InvalidCar { car });
            }
        }
        // Scan each existing consist once, including trains on approach.
        let elsewhere = self.tracks.iter().flat_map(|track| &track.cars).chain(
            self.approach
                .values()
                .filter(|old| old.consist.train != train)
                .flat_map(|old| &old.cars),
        );
        for &car in elsewhere {
            if unique.contains(&car) {
                return Err(YardFault::InvalidCar { car });
            }
        }
        self.approach.insert(train, inbound);
        Ok(())
    }

    /// Resolve the unique physical slot once. A corrupt snapshot must never
    /// allow a grant on one occurrence to admit cars to a second occurrence.
    pub(crate) fn track_slot(&self, track: TrackId) -> Result<usize, YardFault> {
        let mut matches = self
            .tracks
            .iter()
            .enumerate()
            .filter(|(_, t)| t.track == track);
        let (slot, _) = matches.next().ok_or(YardFault::UnknownTrack(track))?;
        if matches.next().is_some() {
            return Err(YardFault::InvalidState);
        }
        Ok(slot)
    }

    pub fn queue(&self, stage: &Stage) -> Option<&VecDeque<QueueItem>> {
        self.queues.iter().find(|(s, _)| s == stage).map(|(_, q)| q)
    }

    pub(crate) fn edit_queue(
        &mut self,
        stage: Stage,
        out: &mut YardOutputs,
        edit: impl FnOnce(&mut VecDeque<QueueItem>) -> Result<(), YardFault>,
    ) -> Result<(), YardFault> {
        let (_, queue) = self
            .queues
            .iter_mut()
            .find(|(s, _)| *s == stage)
            .ok_or(YardFault::InvalidState)?;
        edit(queue)?;
        let len = u32::try_from(queue.len()).map_err(|_| YardFault::LimitExceeded)?;
        out.state.writes.push(YardWrite::Queue { stage, len });
        Ok(())
    }

    pub(crate) fn next_visit(&mut self, entity: EntityKey) -> Result<u32, YardFault> {
        let next = self.visit_ordinals.entry(entity).or_default();
        let visit = *next;
        *next = visit.checked_add(1).ok_or(YardFault::LimitExceeded)?;
        Ok(visit)
    }

    /// Apply an already-committed shift change. Busy workers finish their
    /// current inspections. New work uses only servers on the new shift.
    pub fn change_shift(&self, at: EventKey, shift: u8) -> Result<(Self, YardOutputs), YardFault> {
        self.check_phase(at)?;
        if shift >= 3 {
            return Err(YardFault::InvalidState);
        }
        let mut next = self.clone();
        for server in &mut next.servers {
            server.shift = shift;
        }
        let mut out = YardOutputs::default();
        inspect::dispatch(&mut next, at, &mut out)?;
        Ok((next, out))
    }

    pub(crate) fn check_phase(&self, at: EventKey) -> Result<(), YardFault> {
        if at.phase != Phase::Yard {
            return Err(YardFault::WrongPhase(at.phase));
        }
        if self.spec != self.layout.id {
            return Err(YardFault::InvalidState);
        }
        Ok(())
    }
}

/// Return the snapshot and outputs together. The adapter can retain both
/// on commit or discard both on a failed resource transaction. In particular
/// a late timing error cannot partially consume a receiving reservation.
pub fn transition(
    state: &YardState,
    input: &dyn YardInputs,
    at: EventKey,
    ev: &YardEvent,
) -> Result<(YardState, YardOutputs), YardFault> {
    state.check_phase(at)?;
    let mut out = YardOutputs::default();
    if state.work.disposed(ev, &mut out)? {
        return Ok((state.clone(), out));
    }
    let mut next = state.clone();
    match *ev {
        YardEvent::InboundOffered { train } => arrive::offered(&next, input, at, train, &mut out)?,
        YardEvent::ReceivingFull { train } => arrive::hold(&next, input, train, &mut out)?,
        YardEvent::ReceivingAssigned { train, track } => {
            arrive::assign(&mut next, input, at, train, track, &mut out)?
        }
        YardEvent::InspectDone { train, done } => {
            inspect::finish(&mut next, at, train, done, &mut out)?
        }
        YardEvent::SortStart { cut } => classify::start(&mut next, input, at, cut, &mut out)?,
        YardEvent::SubcutDone { .. } | YardEvent::SortDone { .. } => {
            classify::finish(&mut next, input, at, ev, &mut out)?
        }
        YardEvent::TrackFull { .. } | YardEvent::Overflow { .. } => {
            classify::signal(&mut next, at, ev, &mut out)?
        }
        YardEvent::PullStart { .. } => pull::start(&mut next, input, at, ev, &mut out)?,
        YardEvent::AssembleDone { outbound, done } => {
            pull::finish(&mut next, input, at, outbound, done, &mut out)?
        }
        YardEvent::BoardingClosed {
            outbound,
            stop,
            block,
        } => next.close_boarding(
            at,
            Boarding {
                outbound,
                stop,
                block,
            },
            &mut out,
        )?,
        YardEvent::AirTestDone { .. } => brake::finish(&mut next, input, at, ev, &mut out)?,
        YardEvent::TrainReady { .. } => brake::release(&mut next, input, at, ev, &mut out)?,
        YardEvent::LocalDepart { job, plan } => {
            local::depart(&mut next, input, at, job, plan, &mut out)?
        }
        YardEvent::Spot { .. } | YardEvent::Pull { .. } => {
            local::finish(&mut next, input, at, ev, &mut out)?
        }
        YardEvent::PlacementNoticeIssued { notice } => {
            next.issue_notice(input, at, notice, &mut out)?
        }
        YardEvent::InterchangeOffered { .. }
        | YardEvent::InterchangeAcknowledged { .. }
        | YardEvent::InterchangeRefused { .. }
        | YardEvent::InterchangeExpired { .. }
        | YardEvent::InterchangeDelivered { .. }
        | YardEvent::InterchangeReceived { .. }
        | YardEvent::InterchangeDocumentation { .. } => {
            interchange::apply(&mut next, input, at, ev, &mut out)?
        }
    }
    Ok((next, out))
}

/// Pure §17.4 leaf signature. Publish writes only after the whole step succeeds.
pub fn step(
    state: &YardState,
    input: &dyn YardInputs,
    at: EventKey,
    ev: &YardEvent,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    *out = transition(state, input, at, ev)?.1;
    Ok(())
}
