//! Route admission after the local's disruption. Keep the first proposal,
//! its displaced departure and the actual dispatch in the same sealed setup.
//! A calendar reservation still needs a live grant from the movement kernel.
use super::{
    Digest, EntityKey, GeneratedTables, Keys, OperatingBinding, Tick, UnitId, WorldError, invalid,
};
use crate::{
    GeneratedTopology,
    generated::permissions,
    movement::{
        admission::{ProtectedTrack, RouteAdmission, RouteCalendar},
        corridor::Passage,
    },
};
use frr_core::time::TickInterval;
use frr_net_schema::{
    AnchorId,
    rights::{DirectedSpan, OperatingLeg, TravelDirection},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Work {
    setup_ms: u32,
    work_ms: u32,
    clearance_ms: u32,
}

impl Work {
    pub(super) fn validate(self) -> Result<(), WorldError> {
        if [self.setup_ms, self.work_ms, self.clearance_ms].contains(&0) {
            return Err(invalid("missing Shortline work stage"));
        }
        Ok(())
    }
}

#[derive(Debug, Serialize)]
pub struct Recovery {
    pub intervention: EntityKey,
    pub incident: EntityKey,
    plan: Tick,
    pub disrupted: Tick,
    pub departure: Tick,
    pub protected: Digest,
    pub requested: TickInterval,
    pub work: TickInterval,
    pub admission: Digest,
    /// Parallel to the canonical link list, separate from the terminal units.
    pub units: Vec<UnitId>,
}

fn at(start: Tick, ms: u64) -> Result<Tick, WorldError> {
    i64::try_from(ms)
        .ok()
        .and_then(|v| start.get().checked_add(v))
        .map(Tick::new)
        .ok_or_else(|| invalid("Shortline recovery clock overflow"))
}

/// Elapsed head travel, including the final continuation into staging. Each
/// physical link starts its own millisecond clock. Interior profile changes
/// do not create extra rounding boundaries.
pub(super) fn advance(
    mut t: Tick,
    mut mm: u64,
    route: &[DirectedSpan],
) -> Result<Tick, WorldError> {
    for part in route {
        let length = part.span.length().get();
        if mm <= length {
            break;
        }
        t = at(t, permissions::travel_ms(length))?;
        mm -= length;
    }
    at(t, permissions::travel_ms(mm))
}

pub(super) fn path(
    net: &GeneratedTopology,
    leg: &OperatingLeg,
    start: Tick,
    train_mm: u64,
) -> Result<Vec<Passage>, WorldError> {
    let mut enter = start;
    let mut route = Vec::new();
    let steps = &leg.spec().route;
    for (i, step) in steps.iter().enumerate() {
        let span = step.span;
        let link = net
            .links
            .iter()
            .find(|l| l.id == span.link().link)
            .ok_or_else(|| invalid("unknown recovery link"))?;
        if permissions::span(net, link.id)? != span {
            return Err(invalid("stale recovery span"));
        }
        let (from, to) = match step.direction {
            TravelDirection::Increasing => (link.from, link.to),
            TravelDirection::Decreasing => (link.to, link.from),
        };
        let exit = at(enter, permissions::travel_ms(link.length.get()))?;
        let clear = advance(exit, train_mm, &steps[i + 1..])?;
        route.push(Passage {
            span,
            from,
            to,
            enter,
            exit,
            clear,
        });
        enter = exit;
    }
    Ok(route)
}

fn admit(proposal: &[Passage], window: TickInterval) -> Result<RouteAdmission, WorldError> {
    // The first link is the occupied yard lead. Protect the next track and
    // both turnouts. The train may approach but cannot foul the work.
    let step = proposal
        .get(1)
        .ok_or_else(|| invalid("missing first road track"))?;
    let track = ProtectedTrack {
        span: step.span,
        from: step.from,
        to: step.to,
    };
    let mut calendar = RouteCalendar::default();
    calendar
        .protect(&[track], window.start, window.end)
        .map_err(|_| invalid("invalid Shortline possession"))?;
    calendar
        .admit(proposal, proposal[0].enter)
        .map_err(|_| invalid("no recovery path through work"))
}

impl OperatingBinding {
    pub(in crate::generated) fn recover(
        &self,
        keys: &mut Keys,
        local: &permissions::Local<'_>,
        first: AnchorId,
        incident: EntityKey,
        plan: Tick,
        delayed: Tick,
    ) -> Result<Recovery, WorldError> {
        let disrupted = delayed.max(self.release_time());
        let leg = local.leg(local.net.yard, first, disrupted)?;
        let proposal = path(local.net, &leg, disrupted, local.train_mm)?;
        let site = proposal
            .get(1)
            .ok_or_else(|| invalid("no road work site"))?;
        let job = self.card.maintenance;
        let start = at(site.enter, job.setup_ms.into())?;
        let end = at(start, job.work_ms.into())?;
        let requested = TickInterval {
            start: site.enter,
            end: at(end, job.clearance_ms.into())?,
        };
        let accepted = admit(&proposal, requested)?;
        let units = (0..local.net.links.len())
            .map(|i| {
                let n = u32::try_from(i)
                    .ok()
                    .and_then(|n| n.checked_add(500))
                    .ok_or_else(|| invalid("road unit overflow"))?;
                Ok::<_, WorldError>(UnitId::new_checked(n))
            })
            .collect::<Result<_, _>>()?;
        Ok(Recovery {
            intervention: keys.mint(4, "road work", 0)?,
            incident,
            plan,
            disrupted,
            departure: accepted.departure,
            protected: Digest::hash(&site.span.canonical_bytes()),
            requested,
            work: TickInterval { start, end },
            admission: accepted.input,
            units,
        })
    }
}

fn release(s: &super::ShortlineSetup) -> Result<Tick, WorldError> {
    s.blocks
        .iter()
        .map(|b| b.assemble.to())
        .max()
        .ok_or_else(|| invalid("no Shortline assembly"))
}

impl Recovery {
    /// Earliest proposed departure before the incident and the work.
    pub fn original(
        &self,
        t: &GeneratedTables,
        s: &super::ShortlineSetup,
    ) -> Result<Tick, WorldError> {
        let [worker] = t.employees.as_slice() else {
            return Err(invalid("missing Shortline crew"));
        };
        Ok(self.plan.max(worker.value.available_at).max(release(s)?))
    }

    /// Rebuild the unprotected path at the disrupted time. Check the actual
    /// issued leg from head entry through rear clearance against the decision.
    pub fn verify(
        &self,
        t: &GeneratedTables,
        s: &super::ShortlineSetup,
    ) -> Result<RouteAdmission, WorldError> {
        let ([train], [employee], [draw]) = (
            t.schedules.as_slice(),
            t.employees.as_slice(),
            t.disruptions.as_slice(),
        ) else {
            return Err(invalid("missing Shortline replanning inputs"));
        };
        let first = t
            .services
            .first()
            .ok_or_else(|| invalid("no road service"))?;
        let leg = t.legs.first().ok_or_else(|| invalid("no road grant"))?;
        let ready = self.plan.max(employee.value.available_at);
        let delay = u64::from(super::super::layers::incident_ms(draw.value.word));
        if self.incident != draw.key
            || draw.value.ordinal != 0
            || self.plan < Tick::ZERO
            || self.plan.get() > 1_800_000
            || self.disrupted != at(ready, delay)?.max(release(s)?)
            || self.departure != train.value.ready
            || train.value.crew != employee.key
            || train.value.legs.first() != Some(&first.key)
            || train.key != first.value.train
            || self.units.len() != t.network.links.len()
            || first.value.operating_leg != leg.digest()
            || first.value.window != leg.spec().window
            || first.value.window.start != self.departure
            || !(self.requested.start < self.work.start
                && self.work.start < self.work.end
                && self.work.end < self.requested.end)
        {
            return Err(invalid("inconsistent Shortline dispatch"));
        }
        let length = t
            .vehicles
            .iter()
            .try_fold(0_u64, |d, v| d.checked_add(v.value.length_mm))
            .ok_or_else(|| invalid("train length overflow"))?;
        let proposal = path(&t.network, leg, self.disrupted, length)?;
        let actual = path(&t.network, leg, self.departure, length)?;
        let result = admit(&proposal, self.requested)?;
        let site = proposal[1];
        if self.protected != Digest::hash(&site.span.canonical_bytes())
            || self.requested.start != site.enter
            || self.requested.end != actual[1].enter
            || self.admission != result.input
            || result.delay_ms == 0
            || self.departure != result.departure
            || actual != result.passages
            || actual.last().map(|p| p.clear) != Some(first.value.window.end)
        {
            return Err(invalid(
                "movement differs from the Shortline recovery decision",
            ));
        }
        Ok(result)
    }
}
