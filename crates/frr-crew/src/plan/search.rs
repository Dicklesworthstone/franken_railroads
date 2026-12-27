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
use std::collections::BTreeSet;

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
        if trial[self.pivot].to == trial[self.pivot].from {
            // A stop at the cut can still have mandatory work left.
            // Keep every required interval, omitting only the zero-width
            // hypothetical movement.
            trial.remove(self.pivot);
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

    /// Feasibility can disappear and return when the moving tail crosses
    /// a break in coverage. Never bisect across such a break: test both
    /// sides of each change of evidence, scope or civil accounting period.
    fn bracket(
        &self,
        mut good: i128,
        high: i128,
        known: Option<&Check>,
    ) -> Result<Option<(i128, i128, Check)>, Error> {
        let m = self.member;
        let mut cuts = BTreeSet::from([high]);
        let facts = &m.facts;
        let mut edges = Vec::new();
        for (_, ex) in facts.exceptions {
            edges.extend([ex.window.0, ex.window.1, ex.source.key().t]);
        }
        for event in facts.committed {
            if let Some(end) = event.cleared {
                edges.push(end.key().t);
            }
        }
        for facility in facts.facilities {
            edges.extend([facility.from, facility.to]);
        }
        for row in &m.rows[self.pivot..=m.release] {
            // Every shifted start equals the preceding shifted end.
            let origin = time(row.to);
            let mut split = |edge: i128| {
                for delta in [edge - origin - 1, edge - origin, edge - origin + 1] {
                    if delta > good && delta <= high {
                        cuts.insert(delta);
                    }
                }
            };
            for &edge in &edges {
                split(time(edge));
            }
            if let Some(clock) = facts.calendar {
                for edge in clock.cuts(shifted(row.to, good)?, shifted(row.to, high)?)? {
                    split(edge);
                }
            }
        }
        for next in cuts {
            let trial = match known {
                Some(known) if next == high => known.clone(),
                _ => self.probe(next)?,
            };
            if !trial.legal() {
                return Ok(Some((good, next, trial)));
            }
            good = next;
        }
        Ok(None)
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
            // Do not certify a fictitious release when even the required
            // tail cannot fit. With no tail and no later work, a zero
            // continuation is the current cut only at an exact limit.
            let pivot = &member.rows[pivot];
            let zero = time(pivot.from) - time(pivot.to);
            if min != zero + 1 || !smallest.unsupported.is_empty() {
                return Ok(None);
            }
            let fits = if search.pivot < member.release {
                search.probe(zero)?.legal()
            } else {
                member.release + 1 == member.rows.len()
                    && smallest
                        .failed
                        .keys()
                        .all(|id| smallest.margins.get(id) == Some(&-1))
            };
            if !fits {
                return Ok(None);
            }
            return Ok(Some(Limit {
                delta: zero,
                clauses: smallest.failed.into_keys().collect(),
            }));
        }
        return match search.bracket(min, 0, Some(actual))? {
            Some((a, b, violation)) => search.narrow(a, b, violation),
            None => Ok(None),
        };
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
        if let Some((a, b, violation)) = search.bracket(good, next, None)? {
            return search.narrow(a, b, violation);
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
