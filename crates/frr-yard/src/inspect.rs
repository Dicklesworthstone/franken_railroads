//! Inbound inspection is non-preemptive. No service time is drawn for a
//! hold or a wait, and changing the queue order never changes a draw address.
use super::*;
use crate::work::Activity;
use frr_core::{
    ids::CardRef,
    key::EntityKindRegistry,
    quantity::DurationMs,
    rng::{
        ColourTag, DrawKey, OrdinalLawId, ResolvedStream, StreamId, StreamMeaning, StreamRegistry,
        StreamSpec, UsageUnit,
    },
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct InspectionLaw {
    pool: usize,
    registry: StreamRegistry,
    world: u64,
    stream: StreamId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Inspection {
    train: EntityKey,
    server: u8,
    finish: Tick,
}

impl InspectionLaw {
    pub(crate) fn new(layout: &YardSpec, world: u64) -> Result<Self, SpecFault> {
        let pool = layout
            .servers
            .iter()
            .position(|p| p.role == ServerRole::InboundInspect)
            .ok_or(SpecFault::MissingInspection)?;
        let service = &layout.servers[pool].service;
        let kinds = EntityKindRegistry::built_in().map_err(|_| SpecFault::DrawRegistry)?;
        let law = OrdinalLawId::new(1);
        // Keep all 32 yard bits: the lower half selects a stream within
        // the inspection family, the upper half prefixes its 48-bit ordinal.
        let stream = StreamId::new(0x5949_0000 | (layout.id.get() & 0xffff));
        let resolved = ResolvedStream::from_spec(
            StreamSpec {
                id: stream,
                meaning: "inbound inspection duration in milliseconds",
                keyed_by: kinds.kind(2).map_err(|_| SpecFault::DrawRegistry)?,
                exogenous: false,
                unit: UsageUnit::YardInspection,
                card: CardRef::from_digest(service.content()),
                colour: ColourTag::Unrated,
                beyond_card: false,
            },
            StreamMeaning {
                draws: "one duration per admitted train visit".into(),
                consumer: "frr-yard::inspect".into(),
            },
            law,
            Some(service.content()),
        )
        .map_err(|_| SpecFault::DrawRegistry)?;
        resolved
            .check_quantiles(service)
            .map_err(|_| SpecFault::DrawRegistry)?;
        let mut streams = vec![resolved];
        for activity in [Activity::Sort, Activity::Trim, Activity::AirTest] {
            let (kind, unit, name, digest, quantiles) = match activity {
                Activity::Sort => match &layout.sort {
                    SortSpec::Hump { per_car, .. } => (
                        3,
                        UsageUnit::YardSort,
                        "hump time per car",
                        per_car.content(),
                        Some(per_car.content()),
                    ),
                    SortSpec::Flat { per_cut, .. } => (
                        5,
                        UsageUnit::YardSort,
                        "flat switching by car and cut count",
                        per_cut.digest,
                        None,
                    ),
                },
                Activity::Trim | Activity::AirTest => {
                    let (role, kind, unit, name) = match activity {
                        Activity::Trim => (
                            ServerRole::Trim,
                            5,
                            UsageUnit::YardTrim,
                            "trim time per work order",
                        ),
                        _ => (
                            ServerRole::AirTest,
                            2,
                            UsageUnit::YardAirTest,
                            "air-test duration per attempt",
                        ),
                    };
                    let Some(pool) = layout.servers.iter().find(|p| p.role == role) else {
                        continue;
                    };
                    let digest = pool.service.content();
                    (kind, unit, name, digest, Some(digest))
                }
            };
            streams.push(
                ResolvedStream::from_spec(
                    StreamSpec {
                        id: activity.stream(layout.id),
                        meaning: name,
                        keyed_by: kinds.kind(kind).map_err(|_| SpecFault::DrawRegistry)?,
                        exogenous: false,
                        unit,
                        card: CardRef::from_digest(digest),
                        colour: ColourTag::Unrated,
                        beyond_card: false,
                    },
                    StreamMeaning {
                        draws: name.into(),
                        consumer: "frr-yard".into(),
                    },
                    law,
                    quantiles,
                )
                .map_err(|_| SpecFault::DrawRegistry)?,
            );
        }
        let registry = StreamRegistry::new(
            kinds,
            [(
                law,
                "yard high 16 bits followed by zero-based entity visit or job attempt".into(),
            )],
            streams,
        )
        .map_err(|_| SpecFault::DrawRegistry)?;
        Ok(Self {
            pool,
            registry,
            world,
            stream,
        })
    }

    /// A service window is pinned by the adapter. Replaying or reordering
    /// unrelated local jobs must not shift the switch-time draw for a car.
    pub(crate) fn switch_duration(
        &self,
        yard: YardId,
        car: EntityKey,
        attempt: ServiceWindowId,
        table: &IntQuantileTable,
    ) -> Result<DurationMs, YardFault> {
        let id = StreamId::new(0x594c_0000 | (yard.get() & 0xffff));
        let kinds = EntityKindRegistry::built_in().map_err(|_| YardFault::InvalidState)?;
        let law = OrdinalLawId::new(1);
        let stream = ResolvedStream::from_spec(
            StreamSpec {
                id,
                meaning: "customer switching per car and service window",
                keyed_by: kinds.kind(3).map_err(|_| YardFault::InvalidState)?,
                exogenous: false,
                unit: UsageUnit::YardIndustry,
                card: CardRef::from_digest(table.content()),
                colour: ColourTag::Unrated,
                beyond_card: false,
            },
            StreamMeaning {
                draws: "one industry attempt in milliseconds".into(),
                consumer: "frr-yard::local".into(),
            },
            law,
            Some(table.content()),
        )
        .map_err(|_| YardFault::InvalidState)?;
        stream
            .check_quantiles(table)
            .map_err(|_| YardFault::InvalidState)?;
        let registry = StreamRegistry::new(
            kinds,
            [(law, "yard high 16 bits and service window".into())],
            [stream],
        )
        .map_err(|_| YardFault::InvalidState)?;
        let word = registry
            .draw_u32(&DrawKey {
                world: self.world,
                stream: id,
                entity: car,
                ordinal: (u64::from(yard.get() >> 16) << 32) | u64::from(attempt.get()),
            })
            .map_err(|_| YardFault::InvalidState)?;
        let ms = table.sample(word).map_err(|_| YardFault::InvalidTiming)?;
        u64::try_from(ms)
            .ok()
            .filter(|ms| *ms > 0)
            .map(DurationMs::new)
            .ok_or(YardFault::InvalidTiming)
    }

    pub(crate) fn duration(
        &self,
        yard: YardId,
        activity: Activity,
        entity: EntityKey,
        ordinal: u32,
        table: &IntQuantileTable,
    ) -> Result<DurationMs, YardFault> {
        let draw = DrawKey {
            world: self.world,
            stream: activity.stream(yard),
            entity,
            ordinal: (u64::from(yard.get() >> 16) << 32) | u64::from(ordinal),
        };
        let stream = self
            .registry
            .resolve(draw.stream)
            .map_err(|_| YardFault::InvalidState)?;
        // Flat switching resolves a cell of the validated, digest-pinned grid.
        if stream.quantiles().is_some() {
            stream
                .check_quantiles(table)
                .map_err(|_| YardFault::InvalidState)?;
        }
        let word = self
            .registry
            .draw_u32(&draw)
            .map_err(|_| YardFault::InvalidState)?;
        let ms = table.sample(word).map_err(|_| YardFault::InvalidTiming)?;
        Ok(DurationMs::new(
            u64::try_from(ms).map_err(|_| YardFault::InvalidTiming)?,
        ))
    }

    fn service(
        &self,
        layout: &YardSpec,
        train: EntityKey,
        visit: u32,
    ) -> Result<(DrawKey, DurationMs), YardFault> {
        let draw = DrawKey {
            world: self.world,
            stream: self.stream,
            entity: train,
            ordinal: (u64::from(layout.id.get() >> 16) << 32) | u64::from(visit),
        };
        let word = self
            .registry
            .draw_u32(&draw)
            .map_err(|_| YardFault::InvalidState)?;
        let ms = layout.servers[self.pool]
            .service
            .sample(word)
            .map_err(|_| YardFault::InvalidTiming)?;
        Ok((
            draw,
            DurationMs::new(u64::try_from(ms).map_err(|_| YardFault::InvalidTiming)?),
        ))
    }
}

pub(crate) fn dispatch(
    state: &mut YardState,
    at: EventKey,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    let pool = state.law.pool;
    let group = state
        .servers
        .get(pool)
        .filter(|s| usize::from(s.pool) == pool)
        .ok_or(YardFault::InvalidState)?;
    let active = *state.layout.servers[pool]
        .count_by_shift
        .get(usize::from(group.shift))
        .ok_or(YardFault::InvalidState)?;
    if group.busy_until.len() < usize::from(active) {
        return Err(YardFault::InvalidState);
    }
    for server in 0..active {
        let slot = usize::from(server);
        // A completion at this very tick might still be in the event queue.
        if state.servers[pool].busy_until[slot] > at.t
            || state.running.values().any(|i| i.server == server)
        {
            continue;
        }
        let queue = state
            .queue(&Stage::AwaitInspect)
            .ok_or(YardFault::InvalidState)?;
        let Some(&item) = queue.front() else {
            break;
        };
        let QueueItem::Train(train) = item else {
            return Err(YardFault::InvalidState);
        };
        let arrival = state.received.get(&train).ok_or(YardFault::InvalidState)?;
        let (draw, duration) = state.law.service(&state.layout, train, arrival.visit)?;
        let finish =
            at.t.checked_add(duration)
                .map_err(|_| YardFault::InvalidTiming)?;
        let job = JobId(train.raw());
        let revision = arrival.visit;
        let done = JobToken {
            job,
            revision,
            step: 0,
        };
        if state.jobs.iter().any(|j| j.job == job) || state.completed.contains_key(&done) {
            return Err(YardFault::InvalidState);
        }
        for car in &arrival.cars {
            state
                .visits
                .get_mut(car)
                .ok_or(YardFault::InvalidState)?
                .through(Stage::AwaitInspect, at.t)?;
        }
        state.servers[pool].busy_until[slot] = finish;
        state.running.insert(
            done,
            Inspection {
                train,
                server,
                finish,
            },
        );
        state.jobs.push(YardJobState {
            job,
            revision,
            batch: None,
            claims: SmallVec::new(),
        });
        state.edit_queue(Stage::AwaitInspect, out, |q| {
            q.pop_front();
            Ok(())
        })?;
        state.edit_queue(Stage::InboundInspect, out, |q| {
            q.push_back(item);
            Ok(())
        })?;
        out.state.writes.push(YardWrite::Job {
            job,
            token: Some(done),
        });
        out.schedule.push((
            finish,
            Phase::Yard,
            at.target,
            YardEvent::InspectDone { train, done },
        ));
        out.obs.push(YardObs::InspectionScheduled {
            train,
            done,
            server,
            start: at.t,
            finish,
            draw,
        });
    }
    Ok(())
}

pub(crate) fn finish(
    state: &mut YardState,
    at: EventKey,
    train: EntityKey,
    done: JobToken,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    if state.completed.get(&done) == Some(&train) {
        out.obs.push(YardObs::AlreadyCommitted { done });
        return Ok(());
    }
    let work = state
        .running
        .get(&done)
        .filter(|i| i.train == train)
        .ok_or(YardFault::UnissuedToken { token: done })?;
    if at.t != work.finish {
        return Err(YardFault::InvalidTiming);
    }
    let job = state
        .jobs
        .iter()
        .position(|j| j.job == done.job && j.revision == done.revision)
        .ok_or(YardFault::InvalidState)?;
    let arrival = state.received.get(&train).ok_or(YardFault::InvalidState)?;
    let booked = state
        .servers
        .get(state.law.pool)
        .and_then(|group| group.busy_until.get(usize::from(work.server)));
    if booked != Some(&work.finish) {
        return Err(YardFault::InvalidState);
    }
    if state.tracks[state.track_slot(arrival.track)?].cars != arrival.cars {
        return Err(YardFault::InvalidConsist { train });
    }
    for car in &arrival.cars {
        let visit = state.visits.get_mut(car).ok_or(YardFault::InvalidState)?;
        visit.through(Stage::InboundInspect, at.t)?;
        if !visit.balanced() {
            return Err(YardFault::InvalidTiming);
        }
    }
    state.running.remove(&done);
    state.jobs.remove(job);
    state.completed.insert(done, train);
    out.state.writes.push(YardWrite::Job {
        job: done.job,
        token: None,
    });
    let item = QueueItem::Train(train);
    state.edit_queue(Stage::InboundInspect, out, |q| {
        let index = q
            .iter()
            .position(|i| *i == item)
            .ok_or(YardFault::InvalidState)?;
        q.remove(index);
        Ok(())
    })?;
    state.edit_queue(Stage::AwaitSort, out, |q| {
        q.push_back(item);
        Ok(())
    })?;
    out.obs.push(YardObs::Inspected { train, done });
    dispatch(state, at, out)
}

#[cfg(test)]
mod tests;
