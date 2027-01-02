use super::*;
use frr_degrade::PassageId;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldEnd {
    Truncated,
    Violation {
        obligation: ObligationRef,
        event: EventKey,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalReceipt {
    pub end: WorldEnd,
    pub state: Reg213_237State,
    /// Includes ordinary deadlines, unresolved lengths and continuing caps.
    pub intervals: Vec<Interval>,
}

#[derive(Debug)]
pub struct InspectionMachine<'a> {
    rules: &'a RailRules,
    pub(super) clock: InspectionClock<'a>,
    pub(super) facts: TrackEvidence,
    pub(super) branch: Branch,
    window: ReportingWindowRef,
    through: EventKey,
    pub(super) intervals: Vec<Interval>,
    pub(super) receipts: Vec<ResponseReceipt>,
    pub(super) searches: BTreeSet<InspectionId>,
    pub(super) used_rail: BTreeSet<InstallationId>,
    passages: BTreeMap<PassageId, Vec<PassageDelta>>,
    changes: Vec<(EventKey, DesignationChange)>,
    end: Option<WorldEnd>,
}

pub(super) fn obligation(
    facts: TrackEvidence,
    span: SpanRef,
    at: EventKey,
    reason: u8,
) -> ObligationRef {
    let mut b = b"frr.mow.inspection.obligation.v1\0".to_vec();
    b.extend(facts.network.root.to_bytes());
    b.extend(facts.network.seq.to_be_bytes());
    b.extend(facts.mapping.0.to_be_bytes());
    b.extend(facts.designation.expect("bound designation").0.to_bytes());
    b.extend(span.canonical_bytes());
    b.extend(at.to_bytes());
    b.push(reason);
    ObligationRef::new_checked(ContentHash::hash(&b))
}

pub(super) fn insufficient(requirement: RequirementRef) -> RegInspectionOutcome {
    RegInspectionOutcome::InsufficientEvidence { requirement }
}

fn plug_ref(p: PlugRail) -> PlugRailHistoryRef {
    let mut bytes = b"frr.mow.plug.v1\0".to_vec();
    bytes.extend(p.installation.to_bytes());
    if let Some(test) = p.tested {
        bytes.extend(test.inspection.0.to_be_bytes());
        bytes.extend(test.tested_at.to_bytes());
        bytes.extend(test.gross_kg.to_be_bytes());
        bytes.extend(test.evidence.id.get().to_be_bytes());
        bytes.extend(test.evidence.version.to_be_bytes());
    }
    PlugRailHistoryRef(ContentHash::hash(&bytes))
}

fn constraint(s: &Interval) -> Option<RegConstraintRef> {
    if s.cap.is_none() && !s.class_two() {
        return None;
    }
    let mut bytes = b"frr.mow.constraint.v1\0".to_vec();
    bytes.extend(s.obligation.to_bytes());
    bytes.extend(s.span.canonical_bytes());
    bytes.push(u8::from(s.class_two()));
    if let Some((limit, e)) = s.cap {
        bytes.extend(limit.to_be_bytes());
        bytes.extend(e.id.get().to_be_bytes());
        bytes.extend(e.version.to_be_bytes());
    }
    Some(RegConstraintRef(ContentHash::hash(&bytes)))
}

impl<'a> InspectionMachine<'a> {
    pub fn bind(
        rules: &'a RailRules,
        clock: InspectionClock<'a>,
        facts: TrackEvidence,
        window: ReportingWindowRef,
        at: EventKey,
        opening: &[OpeningSpan],
    ) -> std::result::Result<Self, RegInspectionOutcome> {
        let branch = facts.branch(rules, clock, at.t).map_err(insufficient)?;
        validate_spans(&opening.iter().map(|s| s.span).collect::<Vec<_>>())
            .map_err(|_| insufficient(RequirementRef::Coverage))?;
        let mut intervals = Vec::new();
        let mut searches = BTreeSet::new();
        let mut used_rail = BTreeSet::new();
        for seed in opening {
            let missing = insufficient(RequirementRef::PriorHistory);
            let prior = seed.search.ok_or(missing)?;
            for h in std::iter::once(prior).chain(seed.plug.and_then(|p| p.tested)) {
                if h.tested_at > at.t || h.gross_kg < 0 {
                    return Err(missing);
                }
                searches.insert(h.inspection);
            }
            if let Some(p) = seed.plug {
                used_rail.insert(p.installation);
            }
            let due = clock
                .deadline(prior.tested_at, branch)
                .map_err(|_| insufficient(RequirementRef::Calendar))?;
            intervals.push(Interval {
                span: seed.span,
                history: Some(prior),
                gross_kg: prior.gross_kg,
                plug: seed.plug,
                due,
                obligation: obligation(facts, seed.span, at, 0),
                invalid: None,
                cap: None,
                replacement: None,
            });
        }
        Ok(Self {
            rules,
            clock,
            facts,
            branch,
            window,
            through: at,
            intervals,
            receipts: vec![],
            searches,
            used_rail,
            passages: BTreeMap::new(),
            changes: vec![],
            end: None,
        })
    }
    pub fn intervals(&self) -> &[Interval] {
        &self.intervals
    }
    pub fn receipts(&self) -> &[ResponseReceipt] {
        &self.receipts
    }
    pub fn changes(&self) -> &[(EventKey, DesignationChange)] {
        &self.changes
    }
    pub fn designation(&self) -> InspectionDesignationRef {
        self.facts.designation.expect("bound designation")
    }
    pub fn state(&self) -> Reg213_237State {
        let mut open = Vec::new();
        // A later train can split the tonnage counters without creating
        // additional inspection obligations for that length.
        let mut pending = BTreeSet::new();
        let spans = self
            .intervals
            .iter()
            .map(|s| {
                if s.invalid.is_some() && s.cap.is_none() && pending.insert(s.obligation) {
                    open.push(PendingRegResponse {
                        obligation: s.obligation,
                        due: s.due,
                        response: 8,
                    });
                }
                RegInspectionSpan {
                    span: s.span,
                    last_valid_search: s.history.map(|h| h.inspection),
                    gross_kg_since_search: Some(s.gross_kg),
                    temporary_constraint: constraint(s),
                    plug_rail_history: s.plug.map(plug_ref),
                }
            })
            .collect();
        Reg213_237State {
            regime: RegimeVersionRef(self.rules.digest()),
            designation: self.designation(),
            evaluated_through: self.through,
            window: self.window,
            history: vec![],
            spans,
            service_failures: vec![],
            open_responses: open,
        }
    }
    pub fn terminal(&self) -> Option<TerminalReceipt> {
        self.end.map(|end| TerminalReceipt {
            end,
            state: self.state(),
            intervals: self.intervals.clone(),
        })
    }

    /// Include due events even on a dormant segment. An opening prefix
    /// already at its limit requires an immediate adjudication.
    pub fn next_due(&self) -> Option<Tick> {
        if self.end.is_some() {
            return None;
        }
        self.intervals
            .iter()
            .filter(|s| s.cap.is_none())
            .map(|s| {
                if s.due.reached(self.through.t, s.gross_kg) {
                    self.through.t
                } else {
                    s.due.no_traffic(s.gross_kg)
                }
            })
            .min()
    }

    fn forward(&self, at: EventKey) -> Result<()> {
        if self.end.is_some() {
            return Err(MowRefusal::Terminal);
        }
        if at <= self.through {
            return Err(MowRefusal::NonForward);
        }
        Ok(())
    }

    pub(super) fn check(&self, at: EventKey) -> Result<Option<RegInspectionOutcome>> {
        self.forward(at)?;
        if self.next_due().is_some_and(|limit| at.t >= limit) {
            return Err(MowRefusal::MissingDueEvent);
        }
        Ok(self
            .facts
            .branch(self.rules, self.clock, at.t)
            .err()
            .map(insufficient))
    }
    pub(super) fn commit(&mut self, at: EventKey, next: Vec<Interval>) {
        self.intervals = next;
        self.through = at;
    }

    fn violation(&mut self, at: EventKey) -> Option<RegInspectionOutcome> {
        let obligation = self
            .intervals
            .iter()
            .filter(|s| s.cap.is_none() && s.due.reached(at.t, s.gross_kg))
            .map(|s| s.obligation)
            .min()?;
        self.through = at;
        self.end = Some(WorldEnd::Violation {
            obligation,
            event: at,
        });
        Some(RegInspectionOutcome::Violation {
            obligation,
            event: at,
        })
    }
    pub fn due(&mut self, at: EventKey) -> Result<RegInspectionOutcome> {
        self.forward(at)?;
        if self.next_due() != Some(at.t) {
            return Err(MowRefusal::MissingDueEvent);
        }
        if let Err(r) = self.facts.branch(self.rules, self.clock, at.t) {
            return Ok(insufficient(r));
        }
        self.violation(at).ok_or(MowRefusal::MissingDueEvent)
    }
    pub fn truncate(&mut self, at: EventKey) -> Result<TerminalReceipt> {
        if self.check(at)?.is_some() {
            return Err(MowRefusal::InvalidEvidence);
        }
        self.through = at;
        self.end = Some(WorldEnd::Truncated);
        Ok(self.terminal().expect("terminal horizon"))
    }

    pub fn designate(
        &mut self,
        at: EventKey,
        change: DesignationChange,
    ) -> Result<RegInspectionOutcome> {
        if let Some(x) = self.check(at)? {
            return Ok(x);
        }
        if self.designation() != change.prior || change.proposed == change.prior {
            return Err(MowRefusal::StaleRevision);
        }
        if !change.in_effect(at.t) {
            return Ok(insufficient(RequirementRef::Designation));
        }
        self.facts.designation = Some(change.proposed);
        self.changes.push((at, change));
        self.through = at;
        Ok(RegInspectionOutcome::InForce)
    }

    pub fn passage(&mut self, p: &PassageDelta) -> Result<RegInspectionOutcome> {
        if let Some(x) = self.check(p.at)? {
            return Ok(x);
        }
        if p.mapping != self.facts.mapping
            || p.slot.network != self.facts.network
            || p.slot.link != p.coverage.link()
            || p.slot.track != p.coverage.track()
        {
            return Err(MowRefusal::WrongMapping);
        }
        if p.crossing_mass_kg <= 0
            || p.axle_basis
                .totals()
                .map_err(|_| MowRefusal::InvalidQuantity)?
                .1
                != p.crossing_mass_kg
        {
            return Err(MowRefusal::InvalidQuantity);
        }
        if self.passages.get(&p.passage).is_some_and(|seen| {
            seen.iter().any(|d| {
                d.witness != p.witness
                    || d.axle_basis != p.axle_basis
                    || overlaps(d.coverage, p.coverage)
            })
        }) {
            return Err(MowRefusal::DuplicateIdentity);
        }
        let mut next = self.intervals.clone();
        search::apply(&mut next, p.coverage, |s| {
            let add = |n: i128| {
                n.checked_add(p.crossing_mass_kg)
                    .ok_or(MowRefusal::Arithmetic)
            };
            s.gross_kg = add(s.gross_kg)?;
            if let Some(h) = s.history.as_mut() {
                h.gross_kg = s.gross_kg;
            }
            if let Some(h) = s.plug.as_mut().and_then(|plug| plug.tested.as_mut()) {
                h.gross_kg = add(h.gross_kg)?;
            }
            Ok(())
        })?;
        self.passages.entry(p.passage).or_default().push(p.clone());
        self.commit(p.at, next);
        Ok(self
            .violation(p.at)
            .unwrap_or(RegInspectionOutcome::InForce))
    }
}
