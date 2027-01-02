//! Cut updates on the exact track axis. No length outside a performed
//! inspection, passage or remedy receives any part of that event.
use super::machine::{insufficient, obligation};
use super::*;
use frr_core::quantity::Mm;

/// 25 mph = 11,176 mm/s. The limit continues until a qualifying search
/// or replacement covers the affected rail.
pub const RESPONSE_CAP_MM_PER_S: u32 = 11_176;

fn slice(axis: SpanRef, x: u64, y: u64) -> Result<SpanRef> {
    match axis.start().period() {
        None => SpanRef::linear(axis.link(), Mm::new(x), Mm::new(y), axis.track()),
        Some(period) => {
            let end = if x != 0 && y == period.get() { 0 } else { y };
            SpanRef::circular(axis.link(), Mm::new(x), Mm::new(end), period, axis.track())
        }
    }
    .map_err(|_| MowRefusal::InvalidScope)
}

/// All edits land on the staged intervals. A late bad span discards
/// the entire event, including any earlier valid fragments.
pub(super) fn apply(
    next: &mut Vec<Interval>,
    area: SpanRef,
    mut change: impl FnMut(&mut Interval) -> Result<()>,
) -> Result<()> {
    let mut covered = 0u128;
    let mut out = Vec::with_capacity(next.len());
    for &old in next.iter() {
        if !overlaps(old.span, area) {
            out.push(old);
            continue;
        }
        if subset(&[old.span], &[area]) {
            let mut piece = old;
            change(&mut piece)?;
            covered += u128::from(old.span.length().get());
            out.push(piece);
            continue;
        }
        for (a, b) in pieces(old.span) {
            let mut cuts = vec![a, b];
            for (lo, hi) in pieces(area) {
                for x in [lo, hi] {
                    if a < x && x < b {
                        cuts.push(x);
                    }
                }
            }
            cuts.sort_unstable();
            cuts.dedup();
            for w in cuts.windows(2) {
                let mut part = Interval {
                    span: slice(old.span, w[0], w[1])?,
                    ..old
                };
                if overlaps(part.span, area) {
                    covered += u128::from(w[1] - w[0]);
                    change(&mut part)?;
                }
                out.push(part);
            }
        }
    }
    if covered != u128::from(area.length().get()) {
        return Err(MowRefusal::InvalidScope);
    }
    *next = out;
    Ok(())
}

// A receipt may cover just one part of a search. Report discharge only
// when no unprotected length remains for the original obligation.
fn status(next: &[Interval], id: ObligationRef, basis: EvidenceRef) -> RegInspectionOutcome {
    if let Some(s) = next
        .iter()
        .find(|s| s.obligation == id && s.invalid.is_some() && s.cap.is_none())
    {
        RegInspectionOutcome::ResponseDue {
            obligation: id,
            due: s.due,
        }
    } else {
        RegInspectionOutcome::Discharged {
            obligation: id,
            basis,
        }
    }
}

impl InspectionMachine<'_> {
    pub fn inspect(
        &mut self,
        at: EventKey,
        event: &InspectionEvent,
    ) -> Result<Vec<RegInspectionOutcome>> {
        use RegInspectionOutcome::*;
        if let Some(x) = self.check(at)? {
            return Ok(vec![x]);
        }
        if self.searches.contains(&event.id) {
            return Err(MowRefusal::DuplicateIdentity);
        }
        if at.t != event.actual_tick || event.applicable_mapping != Some(self.facts.mapping) {
            return Err(MowRefusal::WrongMapping);
        }
        if event.qualified_operator_record.is_none() {
            return Ok(vec![insufficient(RequirementRef::QualifiedOperator)]);
        }
        let Some(&basis) = event.evidence.first() else {
            return Ok(vec![insufficient(RequirementRef::Equipment)]);
        };
        if !matches!(
            event.method,
            InspectionMethod::UltrasonicContinuous | InspectionMethod::UltrasonicStopAndVerify
        ) {
            return Ok(vec![insufficient(RequirementRef::Method)]);
        }
        let spans = event.coverage.iter().map(|c| c.span).collect::<Vec<_>>();
        validate_spans(&spans)?;
        match &event.target {
            InspectionTarget::Designation(d) if *d == self.designation() => {}
            InspectionTarget::Spans(requested) => {
                validate_spans(requested)?;
                if !subset(&spans, requested) {
                    return Err(MowRefusal::InvalidScope);
                }
            }
            InspectionTarget::Asset(_) => return Ok(vec![insufficient(RequirementRef::Coverage)]),
            _ => return Err(MowRefusal::WrongMapping),
        }
        let mut next = self.intervals.clone();
        let mut affected = Vec::new();
        let mut receipts = Vec::new();
        for area in &event.coverage {
            if area.validity == SearchValidity::NotSearched {
                let existing = self.intervals.iter().map(|s| s.span).collect::<Vec<_>>();
                if !subset(&[area.span], &existing) {
                    return Err(MowRefusal::InvalidScope);
                }
                continue;
            }
            apply(&mut next, area.span, |part| {
                match area.validity {
                    SearchValidity::NotSearched => {}
                    SearchValidity::Invalid { reason } => {
                        if part.invalid.is_none() {
                            part.obligation = obligation(self.facts, part.span, at, 1);
                            part.invalid = Some((event.id, reason));
                        }
                        if part.cap.is_none() {
                            affected.push(part.obligation);
                        }
                    }
                    SearchValidity::Valid => {
                        if part.invalid.is_some() {
                            affected.push(part.obligation);
                            receipts.push(ResponseReceipt {
                                network: self.facts.network,
                                obligation: part.obligation,
                                span: part.span,
                                at,
                                basis,
                                lifts_cap: true,
                            });
                        }
                        let h = SearchHistory {
                            inspection: event.id,
                            tested_at: at.t,
                            gross_kg: 0,
                            evidence: basis,
                        };
                        part.history = Some(h);
                        part.gross_kg = 0;
                        if let Some(plug) = &mut part.plug {
                            plug.tested = Some(h);
                        }
                        part.cap = None;
                        part.invalid = None;
                        part.due = self.clock.deadline(at.t, self.branch)?;
                        part.obligation = obligation(self.facts, part.span, at, 2);
                    }
                }
                Ok(())
            })?;
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut outcomes = affected
            .into_iter()
            .filter(|&id| seen.insert(id))
            .map(|id| status(&next, id, basis))
            .collect::<Vec<_>>();
        if outcomes.is_empty() {
            outcomes.push(InForce);
        }
        self.commit(at, next);
        self.receipts.extend(receipts);
        self.searches.insert(event.id);
        Ok(outcomes)
    }

    pub fn respond(&mut self, at: EventKey, response: Response) -> Result<RegInspectionOutcome> {
        if let Some(x) = self.check(at)? {
            return Ok(x);
        }
        let Response {
            obligation: id,
            span,
            remedy,
            basis,
        } = response;
        let mut next = self.intervals.clone();
        apply(&mut next, span, |part| {
            if part.obligation != id || part.invalid.is_none() {
                return Err(MowRefusal::WrongClearance);
            }
            match remedy {
                Remedy::SpeedCap { mm_per_s } => {
                    if mm_per_s > RESPONSE_CAP_MM_PER_S || part.cap.is_some() {
                        return Err(MowRefusal::WrongClearance);
                    }
                    part.cap = Some((mm_per_s, basis));
                }
                Remedy::Replace { installation } => {
                    if self.used_rail.contains(&installation) {
                        return Err(MowRefusal::DuplicateIdentity);
                    }
                    part.replacement = Some((installation, at.t, basis));
                    part.history = None;
                    part.gross_kg = 0;
                    part.due = self.clock.deadline(at.t, self.branch)?;
                    part.plug = None;
                    part.cap = None;
                    part.invalid = None;
                    part.obligation = obligation(self.facts, part.span, at, 3);
                }
            }
            Ok(())
        })?;
        if let Remedy::Replace { installation } = remedy {
            self.used_rail.insert(installation);
        }
        self.receipts.push(ResponseReceipt {
            obligation: id,
            network: self.facts.network,
            span,
            at,
            basis,
            lifts_cap: matches!(remedy, Remedy::Replace { .. }),
        });
        self.commit(at, next);
        Ok(status(&self.intervals, id, basis))
    }
}
