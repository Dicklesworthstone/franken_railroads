//! Find an inclusive completion tick by projecting the actual stop and
//! release work at neighbouring ticks. Each trial shifts the same remaining
//! activities. No fixed securement duration enters the calculation.
use super::{
    DeadlineError as Error,
    bounds::{self, Check},
    inputs::Member,
};
use crate::{
    hos::*,
    project::{Projection, time},
};

pub(super) struct Limit {
    pub delta: i128,
    pub clauses: Vec<ClauseId>,
}

pub(super) fn shifted(at: Tick, delta: i128) -> Result<Tick, Error> {
    i64::try_from(time(at) + delta)
        .map(Tick::new)
        .map_err(|_| Error::Clock)
}

struct Search<'a, 'b> {
    member: &'a Member<'b>,
    regime: &'a HosRegime,
    before: Option<&'a Projection>,
    pivot: usize,
}

impl Search<'_, '_> {
    fn probe(&self, delta: i128) -> Result<Check, Error> {
        let m = self.member;
        let mut trial = m.rows.clone();
        let segment = &mut trial[self.pivot..=m.release];
        for (i, row) in segment.iter_mut().enumerate() {
            if i != 0 {
                row.from = shifted(row.from, delta)?;
            }
            row.to = shifted(row.to, delta)?;
        }
        if let Some(next) = trial.get_mut(m.release + 1) {
            // A future report is absolute. Only the gap that the caller
            // actually documented as rest is available to a longer tour.
            next.from = shifted(next.from, delta)?;
        }
        bounds::inspect(m, self.regime, &trial, self.before)
    }

    fn domain(&self) -> Result<(i128, i128), Error> {
        let m = self.member;
        let pivot = &m.rows[self.pivot];
        let release = m.rows[m.release].to;
        let min = time(pivot.from) - time(pivot.to) + 1;
        let mut max = i128::from(i64::MAX) - time(release);
        if let Some(next) = m.rows.get(m.release + 1) {
            if !matches!(next.activity, ActivityKind::Rest { .. }) {
                return Ok((0, 0));
            }
            max = time(next.to) - time(next.from) - 1;
        }
        if let Some(clock) = m.facts.calendar {
            let zone = clock
                .rules
                .rules_for(clock.local)
                .map_err(|_| Error::Clock)?;
            let until = clock.epoch.tick_at(zone.to()).map_err(|_| Error::Clock)?;
            max = max.min(time(until) - time(release));
        }
        Ok((min, max.max(0)))
    }

    // Keep a legal lower endpoint and the set of witnesses at the first
    // illegal millisecond. A missing bound gives no certified endpoint.
    fn narrow(
        &self,
        mut good: i128,
        mut bad: i128,
        mut violation: Check,
    ) -> Result<Option<Limit>, Error> {
        while bad - good > 1 {
            let d = good + (bad - good) / 2;
            let next = self.probe(d)?;
            if next.legal() {
                good = d;
            } else {
                bad = d;
                violation = next;
            }
        }
        if !violation.unsupported.is_empty() {
            return Ok(None);
        }
        Ok(Some(Limit {
            delta: good,
            clauses: violation.failed.into_keys().collect(),
        }))
    }
}

pub(super) fn find(
    member: &Member<'_>,
    regime: &HosRegime,
    before: Option<&Projection>,
    actual: &Check,
) -> Result<Option<Limit>, Error> {
    let pivot = member.operating.unwrap_or(member.release);
    let search = Search {
        member,
        regime,
        before,
        pivot,
    };
    let (min, max) = search.domain()?;
    if !actual.legal() {
        if !actual.unsupported.is_empty() {
            return Ok(None);
        }
        let smallest = search.probe(min)?;
        if !smallest.legal() {
            // Even one millisecond of this work is inadmissible. The
            // existing cut may be legal, but it authorizes no movement.
            return Ok(Some(Limit {
                delta: min - 1,
                clauses: smallest.failed.into_keys().collect(),
            }));
        }
        return search.narrow(min, 0, actual.clone());
    }
    if max == 0 {
        return Ok(None);
    }
    let mut first = None;
    for c in &regime.clauses {
        if matches!(
            c.rule,
            HosRule::MaxConsecutiveOnDuty { .. }
                | HosRule::MonthlyCap { .. }
                | HosRule::LimboMonthlyCap { .. }
                | HosRule::RollingCap { .. }
                | HosRule::EmergencyExtension { .. }
        ) && let Some(&margin) = actual.margins.get(&c.id)
        {
            first = Some(first.map_or(margin, |v: i128| v.min(margin)));
        }
    }
    if first.is_none() && member.release + 1 == member.rows.len() {
        return Ok(None);
    }
    let mut good = 0;
    let mut next = first.unwrap_or(0).clamp(0, max);
    loop {
        if next == good {
            next += 1;
        }
        let probe = search.probe(next)?;
        if !probe.legal() {
            return search.narrow(good, next, probe);
        }
        good = next;
        if good == max {
            return Ok(None);
        }
        // An apparent limit may roll over or lie in a qualifying window.
        // Check its neighbour first and then grow the search interval.
        next = if first.take().is_some() {
            good + 1
        } else {
            (good * 2).min(max)
        };
    }
}
