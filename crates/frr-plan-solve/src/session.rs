//! Resumable planning replay over a caller-approved frozen freight scenario.
//!
//! Releases and delivered miss reports are the journal. A checkpoint stores
//! that journal, its frozen-input binding and a commitment to the replayed
//! decisions. Restore repeats the real checks and planning transitions; it
//! never deserializes trusted bookings, reservations or itinerary revisions.
//! Supplied report facts remain supplied facts, not physical execution proof.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{Digest, ids::EvidenceCutId, time::Tick};
use frr_plan::{
    check::{
        connections::DatedStop,
        itinerary::{CarryingLeg, Transfer},
    },
    schema::PlanVersionRef,
};

use crate::{
    booking::{
        BookingFault, BookingOutcome, BookingPlan, BookingRequest, FreightBook, Section,
        SectionCapacity, SectionUse,
    },
    itinerary::{CheckedTrip, Gap},
    recovery::{MissReport, RecoveryDecision, RecoveryFault, RecoveryOutcome},
};

const CHECKPOINT_TAG: &[u8] = b"frr-plan-solve/session/v1\0";

/// Complete frozen planning inputs. The session binds the resolved values of
/// every row, including all stop cutoffs, not only the caller's plan/cut digests.
#[derive(Clone, Debug)]
pub struct FreightInput {
    pub plan: PlanVersionRef,
    pub cut: EvidenceCutId,
    pub movements: Vec<CarryingLeg>,
    pub transfers: Vec<Transfer>,
    pub capacities: Vec<SectionCapacity>,
}

#[derive(Clone, Debug)]
pub struct ReleaseBatch {
    pub at: Tick,
    pub requests: Vec<BookingRequest>,
}

#[derive(Clone, Debug)]
pub enum SessionDecision {
    Release {
        at: Tick,
        plan: BookingPlan,
    },
    Report {
        at: Tick,
        decision: Box<RecoveryDecision>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionFault {
    Booking {
        at: Option<Tick>,
        cause: BookingFault,
    },
    Recovery {
        report: Digest,
        cause: RecoveryFault,
    },
    ReportIdConflict(Digest),
    Backdated {
        previous: Tick,
        supplied: Tick,
    },
    InvalidCheckpoint,
    InputMismatch,
    ReplayMismatch,
}

impl std::fmt::Display for SessionFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "freight session: {self:?}")
    }
}
impl std::error::Error for SessionFault {}

#[derive(Clone, Debug)]
enum Scheduled {
    Report(MissReport),
    Release(ReleaseBatch),
}

impl Scheduled {
    fn key(&self) -> (Tick, u8, Digest) {
        match self {
            Self::Report(report) => (report.delivered_at, 0, report.id),
            Self::Release(batch) => (batch.at, 1, Digest::from_bytes([0; 32])),
        }
    }
}

/// A deterministic planning session. Reports precede new releases at the same
/// tick. Equal-time release batches are combined so priority/car ordering is
/// global. Duplicate copies of one identical report are a single event.
#[derive(Clone, Debug)]
pub struct FreightSession {
    book: FreightBook,
    events: Vec<Scheduled>,
    next: usize,
    horizon: Option<Tick>,
    input: Digest,
    schedule: Vec<u8>,
    decisions: Vec<SessionDecision>,
}

impl FreightSession {
    pub fn new(
        mut input: FreightInput,
        releases: Vec<ReleaseBatch>,
        reports: Vec<MissReport>,
    ) -> Result<Self, SessionFault> {
        input.capacities.sort_unstable_by_key(|row| row.section);
        let mut dated = BTreeMap::<Tick, Vec<BookingRequest>>::new();
        for batch in releases {
            dated.entry(batch.at).or_default().extend(batch.requests);
        }
        let mut events = Vec::new();
        for (at, mut requests) in dated {
            requests.sort_unstable_by_key(|request| (request.priority, request.release.car));
            let mut cars = BTreeSet::new();
            for request in &requests {
                if !cars.insert(request.release.car) {
                    return Err(SessionFault::Booking {
                        at: Some(at),
                        cause: BookingFault::DuplicateCar(request.release.car),
                    });
                }
            }
            events.push(Scheduled::Release(ReleaseBatch { at, requests }));
        }
        let mut unique = BTreeMap::new();
        for report in reports {
            if let Some(previous) = unique.insert(report.id, report)
                && previous != report
            {
                return Err(SessionFault::ReportIdConflict(report.id));
            }
        }
        events.extend(unique.into_values().map(Scheduled::Report));
        events.sort_unstable_by_key(Scheduled::key);
        let schedule = encode_schedule(&events);
        let mut binding = encode_input(&input);
        blob(&mut binding, &schedule);
        let input_digest = Digest::hash(&binding);
        let book = FreightBook::new(
            input.plan,
            input.cut,
            input.movements,
            input.transfers,
            input.capacities,
        )
        .map_err(|cause| SessionFault::Booking { at: None, cause })?;
        Ok(Self {
            book,
            events,
            next: 0,
            horizon: None,
            input: input_digest,
            schedule,
            decisions: Vec::new(),
        })
    }

    pub fn book(&self) -> &FreightBook {
        &self.book
    }

    pub fn decisions(&self) -> &[SessionDecision] {
        &self.decisions
    }

    pub fn horizon(&self) -> Option<Tick> {
        self.horizon
    }

    pub fn pending(&self) -> usize {
        self.events.len() - self.next
    }

    pub fn input_digest(&self) -> Digest {
        self.input
    }

    /// Commit all scheduled events at or before `until`. A malformed event
    /// leaves the entire invocation unchanged, including its previous horizon.
    /// Advancing to the same horizon is an idempotent inspection.
    pub fn advance_until(&mut self, until: Tick) -> Result<Vec<SessionDecision>, SessionFault> {
        if let Some(previous) = self.horizon
            && until < previous
        {
            return Err(SessionFault::Backdated {
                previous,
                supplied: until,
            });
        }
        let end = self.events.partition_point(|event| event.key().0 <= until);
        if end == self.next {
            self.horizon = Some(until);
            return Ok(Vec::new());
        }
        let mut staged = self.book.clone();
        let mut decisions = Vec::with_capacity(end - self.next);
        for event in &self.events[self.next..end] {
            decisions.push(match event {
                Scheduled::Report(report) => SessionDecision::Report {
                    at: report.delivered_at,
                    decision: Box::new(staged.recover(*report, report.delivered_at).map_err(
                        |cause| SessionFault::Recovery {
                            report: report.id,
                            cause,
                        },
                    )?),
                },
                Scheduled::Release(batch) => SessionDecision::Release {
                    at: batch.at,
                    plan: staged
                        .dispatch(&batch.requests, batch.at)
                        .map_err(|cause| SessionFault::Booking {
                            at: Some(batch.at),
                            cause,
                        })?,
                },
            });
        }
        self.book = staged;
        self.next = end;
        self.horizon = Some(until);
        self.decisions.extend(decisions.iter().cloned());
        Ok(decisions)
    }

    /// Portable v1 bytes; pending schedule and committed decisions are bound
    /// independently. Writing these bytes durably belongs to the caller.
    pub fn checkpoint(&self) -> Vec<u8> {
        let mut bytes = CHECKPOINT_TAG.to_vec();
        bytes.extend(self.input.to_bytes());
        optional_tick(&mut bytes, self.horizon);
        count(&mut bytes, self.next);
        bytes.extend(self.state_digest().to_bytes());
        blob(&mut bytes, &self.schedule);
        bytes.extend(Digest::hash(&bytes).to_bytes());
        bytes
    }

    /// Restore only against the caller-approved inputs and complete schedule.
    /// A checksum detects damaged bytes; the independently recomputed input
    /// binding rejects changed facts even if a checksum has been recomputed.
    /// No persisted plan, reservation or successful check is trusted on read.
    pub fn restore(
        input: FreightInput,
        releases: Vec<ReleaseBatch>,
        reports: Vec<MissReport>,
        bytes: &[u8],
    ) -> Result<Self, SessionFault> {
        let mut session = Self::new(input, releases, reports)?;
        let payload_len = bytes
            .len()
            .checked_sub(32)
            .ok_or(SessionFault::InvalidCheckpoint)?;
        let (payload, checksum) = bytes.split_at(payload_len);
        if Digest::hash(payload).as_bytes().as_slice() != checksum {
            return Err(SessionFault::InvalidCheckpoint);
        }
        let mut reader = Reader(payload);
        if reader.take(CHECKPOINT_TAG.len())? != CHECKPOINT_TAG {
            return Err(SessionFault::InvalidCheckpoint);
        }
        if reader.digest()? != session.input {
            return Err(SessionFault::InputMismatch);
        }
        let horizon = match reader.take(1)?[0] {
            0 => None,
            1 => Some(Tick::new(i64::from_be_bytes(reader.array()?))),
            _ => return Err(SessionFault::InvalidCheckpoint),
        };
        let next = reader.usize()?;
        let state = reader.digest()?;
        let schedule_len = reader.usize()?;
        if reader.take(schedule_len)? != session.schedule {
            return Err(SessionFault::InputMismatch);
        }
        if !reader.0.is_empty() {
            return Err(SessionFault::InvalidCheckpoint);
        }
        if let Some(until) = horizon {
            session.advance_until(until)?;
        }
        if session.next != next || session.state_digest() != state {
            return Err(SessionFault::ReplayMismatch);
        }
        Ok(session)
    }

    /// Commitment to the replay's decisions and derived active/history/space
    /// state. This is a simulation identity, not an authorization signature.
    pub fn state_digest(&self) -> Digest {
        let mut bytes = b"frr-plan-solve/session-state/v1\0".to_vec();
        bytes.extend(self.input.to_bytes());
        optional_tick(&mut bytes, self.horizon);
        count(&mut bytes, self.next);
        count(&mut bytes, self.decisions.len());
        for decision in &self.decisions {
            encode_decision(&mut bytes, decision);
        }
        optional_tick(&mut bytes, self.book.last_built_at());
        utilization(&mut bytes, self.book.utilization());
        count(&mut bytes, self.book.cars.len());
        for (car, booking) in &self.book.cars {
            bytes.extend(car.to_bytes());
            request(&mut bytes, &booking.original);
            checked_trip(&mut bytes, &booking.current);
            count(&mut bytes, booking.history.len());
            for trip in &booking.history {
                checked_trip(&mut bytes, trip);
            }
            count(&mut bytes, booking.retained.len());
            for value in &booking.retained {
                section(&mut bytes, value);
            }
        }
        Digest::hash(&bytes)
    }
}

fn count(bytes: &mut Vec<u8>, value: usize) {
    bytes.extend((value as u64).to_be_bytes());
}

fn blob(bytes: &mut Vec<u8>, value: &[u8]) {
    count(bytes, value.len());
    bytes.extend(value);
}

fn optional_tick(bytes: &mut Vec<u8>, value: Option<Tick>) {
    bytes.push(u8::from(value.is_some()));
    if let Some(tick) = value {
        bytes.extend(tick.to_bytes());
    }
}

fn optional_index(bytes: &mut Vec<u8>, value: Option<usize>) {
    bytes.push(u8::from(value.is_some()));
    if let Some(index) = value {
        count(bytes, index);
    }
}

fn plan(bytes: &mut Vec<u8>, value: PlanVersionRef) {
    bytes.extend(value.plan.to_bytes());
    bytes.extend(value.version.to_be_bytes());
    bytes.extend(value.digest.to_bytes());
}

fn stop(bytes: &mut Vec<u8>, value: &DatedStop) {
    blob(bytes, &value.run().to_bytes());
    bytes.extend(value.stop().to_be_bytes());
    bytes.extend(value.departure().to_bytes());
    count(bytes, value.cutoffs().len());
    for (block, cutoff) in value.cutoffs() {
        bytes.extend(block.to_bytes());
        bytes.extend(cutoff.to_bytes());
    }
}

fn encode_input(input: &FreightInput) -> Vec<u8> {
    let mut bytes = b"frr-plan-solve/session-input/v1\0".to_vec();
    plan(&mut bytes, input.plan);
    bytes.extend(input.cut.to_bytes());
    count(&mut bytes, input.movements.len());
    for leg in &input.movements {
        plan(&mut bytes, leg.plan);
        stop(&mut bytes, &leg.board);
        stop(&mut bytes, &leg.set_out);
        bytes.extend(leg.from.to_bytes());
        bytes.extend(leg.to.to_bytes());
        bytes.extend(leg.carrier.to_bytes());
        bytes.extend(leg.block.to_bytes());
        bytes.extend(leg.arrival.to_bytes());
    }
    count(&mut bytes, input.transfers.len());
    for transfer in &input.transfers {
        count(&mut bytes, transfer.inbound);
        count(&mut bytes, transfer.outbound);
        bytes.extend(transfer.standard.get().to_be_bytes());
        bytes.push(u8::from(transfer.handoff.is_some()));
        if let Some(handoff) = transfer.handoff {
            bytes.extend(handoff.interchange.to_bytes());
            bytes.extend(handoff.from.to_bytes());
            bytes.extend(handoff.to.to_bytes());
            bytes.extend(handoff.eligible_at.to_bytes());
        }
    }
    count(&mut bytes, input.capacities.len());
    for row in &input.capacities {
        section(&mut bytes, &row.section);
        bytes.extend(row.capacity.to_be_bytes());
    }
    bytes
}

fn request(bytes: &mut Vec<u8>, value: &BookingRequest) {
    bytes.extend(value.priority.to_be_bytes());
    let release = value.release;
    bytes.extend(release.car.to_bytes());
    bytes.extend(release.shipment.to_bytes());
    bytes.extend(release.origin.to_bytes());
    bytes.extend(release.destination.to_bytes());
    bytes.extend(release.ready.to_bytes());
    bytes.extend(release.promise.0.to_be_bytes());
}

fn report(bytes: &mut Vec<u8>, value: &MissReport) {
    bytes.extend(value.id.to_bytes());
    bytes.extend(value.car.to_bytes());
    bytes.extend(value.shipment.to_bytes());
    bytes.extend(value.promise.0.to_be_bytes());
    bytes.extend(value.replaces.to_bytes());
    count(bytes, value.missed_leg);
    bytes.extend(value.location.to_bytes());
    bytes.extend(value.arrived_at.to_bytes());
    bytes.extend(value.ready_at.to_bytes());
    bytes.extend(value.observed_at.to_bytes());
    bytes.extend(value.delivered_at.to_bytes());
}

fn encode_schedule(events: &[Scheduled]) -> Vec<u8> {
    let mut bytes = Vec::new();
    count(&mut bytes, events.len());
    for event in events {
        match event {
            Scheduled::Report(value) => {
                bytes.push(0);
                report(&mut bytes, value);
            }
            Scheduled::Release(batch) => {
                bytes.push(1);
                bytes.extend(batch.at.to_bytes());
                count(&mut bytes, batch.requests.len());
                for value in &batch.requests {
                    request(&mut bytes, value);
                }
            }
        }
    }
    bytes
}

fn section(bytes: &mut Vec<u8>, value: &Section) {
    blob(bytes, &value.run.to_bytes());
    bytes.extend(value.from_stop.to_be_bytes());
}

fn utilization(bytes: &mut Vec<u8>, values: &BTreeMap<Section, SectionUse>) {
    count(bytes, values.len());
    for (key, usage) in values {
        section(bytes, key);
        bytes.extend(usage.capacity.to_be_bytes());
        bytes.extend(usage.booked.to_be_bytes());
    }
}

fn checked_trip(bytes: &mut Vec<u8>, value: &CheckedTrip) {
    bytes.extend(value.trip.digest().to_bytes());
    bytes.extend(value.receipt.itinerary.to_bytes());
    bytes.extend(value.receipt.checked_path.to_bytes());
    bytes.extend(value.receipt.input.to_bytes());
    plan(bytes, value.receipt.issued_by);
    count(bytes, value.witnesses.len());
    for witness in &value.witnesses {
        count(bytes, witness.movement);
        optional_index(bytes, witness.transfer);
        optional_index(bytes, witness.carry);
        optional_index(bytes, witness.same_tick);
    }
}

fn outcome(bytes: &mut Vec<u8>, value: &BookingOutcome) {
    match value {
        BookingOutcome::Booked(trip) => {
            bytes.push(0);
            checked_trip(bytes, trip);
        }
        BookingOutcome::NoItinerary {
            first_gap,
            reachable_movements,
        } => {
            bytes.push(1);
            match first_gap {
                Gap::MissingConnection { yard, after } => {
                    bytes.push(0);
                    bytes.extend(yard.to_bytes());
                    bytes.push(u8::from(after.is_some()));
                    if let Some(run) = after {
                        blob(bytes, &run.to_bytes());
                    }
                }
                Gap::MissedBoarding {
                    run,
                    stop,
                    block,
                    cutoff,
                } => {
                    bytes.push(1);
                    blob(bytes, &run.to_bytes());
                    bytes.extend(stop.to_be_bytes());
                    bytes.extend(block.to_bytes());
                    bytes.extend(cutoff.to_bytes());
                }
                Gap::MissingHandoff { inbound, outbound } => {
                    bytes.push(2);
                    blob(bytes, &inbound.to_bytes());
                    blob(bytes, &outbound.to_bytes());
                }
            }
            count(bytes, *reachable_movements);
        }
        BookingOutcome::Capacity { section: value } => {
            bytes.push(2);
            section(bytes, value);
        }
    }
}

fn encode_decision(bytes: &mut Vec<u8>, value: &SessionDecision) {
    match value {
        SessionDecision::Release { at, plan } => {
            bytes.push(1);
            bytes.extend(at.to_bytes());
            count(bytes, plan.bookings.len());
            for decision in &plan.bookings {
                request(bytes, &decision.request);
                outcome(bytes, &decision.outcome);
            }
            utilization(bytes, &plan.utilization);
        }
        SessionDecision::Report { at, decision } => {
            bytes.push(0);
            bytes.extend(at.to_bytes());
            report(bytes, &decision.report);
            bytes.push(u8::from(decision.repeated));
            bytes.push(u8::from(decision.blocked_space.is_some()));
            if let Some(blocked) = &decision.blocked_space {
                section(bytes, &blocked.section);
                bytes.extend(blocked.usage.capacity.to_be_bytes());
                bytes.extend(blocked.usage.booked.to_be_bytes());
                count(bytes, blocked.owners.len());
                for owner in &blocked.owners {
                    bytes.extend(owner.car.to_bytes());
                    bytes.push(u8::from(owner.active_itinerary));
                    bytes.push(u8::from(owner.traversed_prefix));
                }
            }
            match &decision.outcome {
                RecoveryOutcome::Replaced {
                    previous,
                    trip,
                    opening_transfer,
                } => {
                    bytes.push(0);
                    bytes.extend(previous.to_bytes());
                    checked_trip(bytes, trip);
                    optional_index(bytes, *opening_transfer);
                }
                RecoveryOutcome::Unchanged { active, reason } => {
                    bytes.push(1);
                    bytes.extend(active.to_bytes());
                    outcome(bytes, reason);
                }
            }
        }
    }
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8], SessionFault> {
        let (value, rest) = self
            .0
            .split_at_checked(len)
            .ok_or(SessionFault::InvalidCheckpoint)?;
        self.0 = rest;
        Ok(value)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], SessionFault> {
        self.take(N)?
            .try_into()
            .map_err(|_| SessionFault::InvalidCheckpoint)
    }

    fn digest(&mut self) -> Result<Digest, SessionFault> {
        Ok(Digest::from_bytes(self.array()?))
    }

    fn usize(&mut self) -> Result<usize, SessionFault> {
        usize::try_from(u64::from_be_bytes(self.array()?))
            .map_err(|_| SessionFault::InvalidCheckpoint)
    }
}
