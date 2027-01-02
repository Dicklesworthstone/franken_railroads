//! Physical usage only. Each family is replayed by its own identity.
//! Changing any field on an already recorded identity is a conflict.
use super::*;
use std::collections::BTreeMap;

// Additional Section Gang report units following §18.4's 0x1801–09.
pub const MILLIMETRES: ReportUnit =
    ReportUnit::new(frr_core::quantity::MeasureUnitId::from_registered(0x180a));
pub const ITEMS: ReportUnit =
    ReportUnit::new(frr_core::quantity::MeasureUnitId::from_registered(0x180b));

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RealizedIntervention {
    pub work: CompletedWorkId,
    pub asset: AssetId,
    pub installation: Option<InstallationId>,
    pub category: MowCategory,
    pub effect: InterventionEffectRef,
    pub at: EventKey,
    pub source: InterventionSource,
}

impl frr_degrade::InterventionView for RealizedIntervention {
    fn work(&self) -> CompletedWorkId {
        self.work
    }
    fn asset(&self) -> AssetId {
        self.asset
    }
    fn installation(&self) -> Option<InstallationId> {
        self.installation
    }
    fn category(&self) -> MowCategory {
        self.category
    }
    fn effect(&self) -> InterventionEffectRef {
        self.effect
    }
    fn at(&self) -> EventKey {
        self.at
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterventionSource {
    Program(MowScheduleRef),
    Afe {
        project: CapitalProjectRef,
        scope: u16,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkQuantityKind {
    Labor,
    Equipment,
    MaterialIssued,
    MaterialReturned,
    MaterialLost,
    ScopeLength,
    ScopeCount,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkQuantity {
    pub kind: WorkQuantityKind,
    pub qty: Qty,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsageEvent {
    WorkAttempt {
        job: WorkScopeRef,
        attempt: WorkAttemptId,
        asset: AssetId,
        installation: Option<InstallationId>,
        category: MowCategory,
        maintainer: MaintainerRef,
        quantities: Vec<WorkQuantity>,
        at: EventKey,
    },
    WorkCompleted {
        job: WorkScopeRef,
        work: CompletedWorkId,
        asset: AssetId,
        installation: Option<InstallationId>,
        category: MowCategory,
        maintainer: MaintainerRef,
        quantities: Vec<WorkQuantity>,
        at: EventKey,
    },
    Retirement {
        job: WorkScopeRef,
        work: CompletedWorkId,
        asset: AssetId,
        installation: InstallationId,
        category: MowCategory,
        maintainer: MaintainerRef,
        at: EventKey,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkPermit {
    pub window: WindowId,
    pub possession: SimPossessionRef,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attempt {
    pub permit: WorkPermit,
    pub attempt: WorkAttemptId,
    pub asset: AssetId,
    pub installation: Option<InstallationId>,
    pub category: MowCategory,
    pub maintainer: MaintainerRef,
    pub quantities: Vec<WorkQuantity>,
    pub at: EventKey,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Completion {
    pub permit: WorkPermit,
    /// Both keys are opaque core IDs. Keep the link explicitly, without
    /// interpreting any bits of the completion as an attempt counter.
    pub attempt: WorkAttemptId,
    pub intervention: RealizedIntervention,
    pub coverage: Vec<SpanRef>,
    pub quantities: Vec<WorkQuantity>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Retirement {
    pub permit: WorkPermit,
    pub work: CompletedWorkId,
    pub at: EventKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recorded {
    New,
    Replay,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorkLedger {
    usage: Vec<UsageEvent>,
    attempts: BTreeMap<WorkAttemptId, Attempt>,
    completed: BTreeMap<CompletedWorkId, Completion>,
    retirements: BTreeMap<CompletedWorkId, Retirement>,
}

impl WorkLedger {
    pub fn usage(&self) -> &[UsageEvent] {
        &self.usage
    }
    pub fn attempt(&self, id: WorkAttemptId) -> Option<&Attempt> {
        self.attempts.get(&id)
    }
    pub fn completion(&self, id: CompletedWorkId) -> Option<&Completion> {
        self.completed.get(&id)
    }

    /// Project only on an exact homogeneous sub-slice. A query straddling
    /// a completion boundary must be split before applying a condition law.
    pub fn effects(
        &self,
        installation: InstallationId,
        span: SpanRef,
        at: EventKey,
    ) -> Result<Vec<RealizedIntervention>> {
        let mut out = Vec::new();
        for c in self.completed.values() {
            let i = c.intervention;
            if i.at == at
                && i.installation == Some(installation)
                && c.coverage.iter().any(|&s| overlaps(span, s))
            {
                if !subset(&[span], &c.coverage) {
                    return Err(MowRefusal::InvalidScope);
                }
                out.push(i);
            }
        }
        Ok(out)
    }
    pub(crate) fn check_disposition(
        &self,
        w: &WorkWindow,
        disposition: &WorkDisposition,
    ) -> Result<()> {
        let invalid = MowRefusal::WrongDisposition;
        let mut completed = Vec::new();
        let mut spans = Vec::new();
        for (&id, c) in &self.completed {
            if c.permit.window == w.id {
                completed.push(id);
                spans.extend_from_slice(&c.coverage);
            }
        }
        let attempted = self.attempts.values().any(|a| a.permit.window == w.id);
        match disposition {
            WorkDisposition::ZeroScope | WorkDisposition::Abandoned { .. }
                if completed.is_empty() && attempted =>
            {
                Ok(())
            }
            WorkDisposition::Completed(ids) | WorkDisposition::Partial(ids)
                if !completed.is_empty() =>
            {
                let mut declared = ids.clone();
                declared.sort_unstable();
                let full = same_coverage(&spans, &w.affected_spans);
                if declared != completed
                    || full != matches!(disposition, WorkDisposition::Completed(_))
                {
                    return Err(invalid);
                }
                Ok(())
            }
            _ => Err(invalid),
        }
    }
}

fn replay<T: Eq>(prior: &T, offered: &T) -> Result<Recorded> {
    if prior == offered {
        Ok(Recorded::Replay)
    } else {
        Err(MowRefusal::DuplicateIdentity)
    }
}

fn quantities(items: &[WorkQuantity], physical: bool) -> Result<()> {
    use WorkQuantityKind::*;
    let invalid = MowRefusal::InvalidQuantity;
    if items.is_empty() {
        return Err(invalid);
    }
    for (i, item) in items.iter().enumerate() {
        if item.qty.amount <= 0
            || match item.kind {
                Labor | Equipment => item.qty.unit != frr_degrade::MILLISECONDS,
                ScopeLength => item.qty.unit != MILLIMETRES,
                ScopeCount => item.qty.unit != ITEMS,
                _ => false,
            }
            || matches!(item.kind, ScopeLength | ScopeCount) != physical
            || items[..i]
                .iter()
                .any(|prev| prev.kind == item.kind && prev.qty.unit == item.qty.unit)
        {
            return Err(invalid);
        }
        if matches!(item.kind, MaterialReturned | MaterialLost) {
            let balance = items
                .iter()
                .filter(|q| q.qty.unit == item.qty.unit)
                .map(|q| match q.kind {
                    MaterialIssued => i128::from(q.qty.amount),
                    MaterialReturned | MaterialLost => -i128::from(q.qty.amount),
                    _ => 0,
                })
                .sum::<i128>();
            if balance < 0 {
                return Err(invalid);
            }
        }
    }
    Ok(())
}

impl Possessions {
    fn post(&mut self, id: WindowId, at: EventKey, event: UsageEvent) {
        self.records.get_mut(&id).expect("working window").last_work = Some(at.t);
        self.frontier = Some(at);
        self.facts.usage.push(event);
    }

    pub fn record_attempt(&mut self, a: Attempt) -> Result<Recorded> {
        if let Some(prior) = self.facts.attempt(a.attempt) {
            return replay(prior, &a);
        }
        let window = a.permit.window;
        let record = self.working(window, a.permit.possession, a.at)?;
        quantities(&a.quantities, false)?;
        let event = UsageEvent::WorkAttempt {
            job: record.window.scope,
            attempt: a.attempt,
            asset: a.asset,
            installation: a.installation,
            category: a.category,
            maintainer: a.maintainer,
            quantities: a.quantities.clone(),
            at: a.at,
        };
        self.post(window, a.at, event);
        self.facts.attempts.insert(a.attempt, a);
        Ok(Recorded::New)
    }

    pub fn complete(&mut self, c: Completion) -> Result<Recorded> {
        let i = c.intervention;
        if let Some(prior) = self.facts.completion(i.work) {
            return replay(prior, &c);
        }
        let window = c.permit.window;
        let record = self.working(window, c.permit.possession, i.at)?;
        let a = self
            .facts
            .attempt(c.attempt)
            .filter(|a| {
                a.permit == c.permit
                    && a.asset == i.asset
                    && a.installation == i.installation
                    && a.category == i.category
            })
            .ok_or(MowRefusal::MissingAttempt)?;
        quantities(&c.quantities, true)?;
        let mm = c
            .coverage
            .iter()
            .map(|s| u128::from(s.length().get()))
            .sum::<u128>();
        if c.quantities.iter().any(|q| {
            q.kind == WorkQuantityKind::ScopeLength && u128::try_from(q.qty.amount) != Ok(mm)
        }) {
            return Err(MowRefusal::InvalidQuantity);
        }
        if !subset(&c.coverage, &record.window.affected_spans)
            || self.facts.completed.values().any(|prior| {
                prior.permit == c.permit
                    && prior
                        .coverage
                        .iter()
                        .any(|&s| c.coverage.iter().any(|&v| overlaps(s, v)))
            })
        {
            return Err(MowRefusal::InvalidScope);
        }
        let event = UsageEvent::WorkCompleted {
            job: record.window.scope,
            work: i.work,
            asset: i.asset,
            installation: i.installation,
            category: i.category,
            maintainer: a.maintainer,
            quantities: c.quantities.clone(),
            at: i.at,
        };
        self.post(window, i.at, event);
        self.facts.completed.insert(i.work, c);
        Ok(Recorded::New)
    }

    pub fn retire(&mut self, r: Retirement) -> Result<Recorded> {
        if let Some(prior) = self.facts.retirements.get(&r.work) {
            return replay(prior, &r);
        }
        let window = r.permit.window;
        let record = self.working(window, r.permit.possession, r.at)?;
        let c = self
            .facts
            .completion(r.work)
            .filter(|c| c.permit == r.permit)
            .ok_or(MowRefusal::MissingCompletion)?;
        let a = &self.facts.attempts[&c.attempt];
        let installation = a.installation.ok_or(MowRefusal::InvalidScope)?;
        if self
            .facts
            .retirements
            .keys()
            .any(|id| self.facts.completed[id].intervention.installation == Some(installation))
        {
            return Err(MowRefusal::DuplicateIdentity);
        }
        let event = UsageEvent::Retirement {
            job: record.window.scope,
            work: r.work,
            asset: a.asset,
            installation,
            category: a.category,
            maintainer: a.maintainer,
            at: r.at,
        };
        self.post(window, r.at, event);
        self.facts.retirements.insert(r.work, r);
        Ok(Recorded::New)
    }
}
