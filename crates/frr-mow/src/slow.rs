//! Dated restrictions on pinned track slices. A new restriction does
//! not silently lift a prior one, even when their identifiers coincide.
use super::*;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MovementClassSet(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestrictionCause {
    Condition { finding: FindingRef },
    RuleResponse { obligation: ObligationRef },
    Work { window: WindowId },
    Weather,
    Other(u16),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClearingRequirement {
    Repair { scope: WorkScopeRef },
    Reinspection { method: InspectionMethod },
    RuleResponse(ObligationRef),
    Elapsed(Tick),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlowOrder {
    pub id: SlowOrderId,
    pub coverage: Vec<SpanRef>,
    pub network_version: TwinVersionRef,
    pub effective_from: Tick,
    pub speed_cap_mm_per_s: u32,
    pub applies_to: MovementClassSet,
    pub cause: RestrictionCause,
    pub clearing: ClearingRequirement,
    pub basis: ClaimRef,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Revision {
    pub source: SlowOrderId,
    pub digest: ContentHash,
}

#[derive(Debug, Clone, Copy)]
pub enum ClearBy<'a> {
    Repair {
        work: CompletedWorkId,
        possessions: &'a Possessions,
    },
    Reinspection {
        network: TwinVersionRef,
        search: &'a inspection::InspectionEvent,
    },
    RuleResponse(&'a inspection::ResponseReceipt),
    Elapsed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClearanceBasis {
    Repair(CompletedWorkId),
    Reinspection(InspectionId),
    RuleResponse(EvidenceRef),
    Elapsed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Restriction {
    pub order: SlowOrder,
    pub applied: EventKey,
    pub cleared: Option<(EventKey, ClearanceBasis)>,
}

impl Restriction {
    pub fn in_force(&self, at: EventKey) -> bool {
        self.applied <= at
            && self.order.effective_from <= at.t
            && self.cleared.is_none_or(|(end, _)| at < end)
    }
    fn resolve(&self, at: EventKey, proof: ClearBy<'_>) -> Result<ClearanceBasis> {
        let w = &self.order;
        let err = MowRefusal::WrongClearance;
        match (w.clearing, proof) {
            (ClearingRequirement::Elapsed(end), ClearBy::Elapsed) if at.t >= end => {
                Ok(ClearanceBasis::Elapsed)
            }
            (ClearingRequirement::Repair { scope }, ClearBy::Repair { work, possessions }) => {
                let c = possessions.ledger().completion(work).ok_or(err)?;
                let window = possessions.window(c.permit.window).ok_or(err)?;
                if window.scope != scope
                    || window.network_version != w.network_version
                    || c.intervention.category == MowCategory::Inspection
                    || !self.in_force(c.intervention.at)
                    || c.intervention.at > at
                    || !subset(&w.coverage, &c.coverage)
                {
                    return Err(err);
                }
                Ok(ClearanceBasis::Repair(work))
            }
            (
                ClearingRequirement::Reinspection { method },
                ClearBy::Reinspection { network, search },
            ) => {
                if network != w.network_version
                    || search.method != method
                    || search.actual_tick < w.effective_from
                    || search.actual_tick > at.t
                    || search.qualified_operator_record.is_none()
                    || search.evidence.is_empty()
                {
                    return Err(err);
                }
                let valid = search
                    .coverage
                    .iter()
                    .filter(|c| matches!(c.validity, inspection::SearchValidity::Valid))
                    .map(|c| c.span)
                    .collect::<Vec<_>>();
                validate_spans(&search.coverage.iter().map(|c| c.span).collect::<Vec<_>>())
                    .map_err(|_| err)?;
                if !subset(&w.coverage, &valid) {
                    return Err(err);
                }
                Ok(ClearanceBasis::Reinspection(search.id))
            }
            (ClearingRequirement::RuleResponse(obligation), ClearBy::RuleResponse(r))
                if r.obligation() == obligation
                    && r.network() == w.network_version
                    && r.at() <= at
                    && self.in_force(r.at())
                    && r.lifts_cap()
                    && subset(&w.coverage, &[r.span()]) =>
            {
                Ok(ClearanceBasis::RuleResponse(r.basis()))
            }
            _ => Err(err),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SlowOrders {
    frontier: Option<EventKey>,
    orders: BTreeMap<Revision, Restriction>,
}

impl SlowOrders {
    pub fn history(&self) -> impl Iterator<Item = (&Revision, &Restriction)> {
        self.orders.iter()
    }

    pub fn apply(&mut self, at: EventKey, order: SlowOrder) -> Result<Revision> {
        if self.frontier.is_some_and(|k| k >= at) {
            return Err(MowRefusal::NonForward);
        }
        validate_spans(&order.coverage)?;
        if !order.id.valid()
            || order.applies_to.0 == 0
            || order.effective_from < at.t
            || matches!(order.clearing,ClearingRequirement::Elapsed(end) if end<=order.effective_from)
            || matches!(order.cause,RestrictionCause::Work{window} if !window.valid())
        {
            return Err(MowRefusal::InvalidSchedule);
        }
        let revision = order.revision();
        if self.orders.contains_key(&revision) {
            return Err(MowRefusal::DuplicateIdentity);
        }
        self.orders.insert(
            revision,
            Restriction {
                order,
                applied: at,
                cleared: None,
            },
        );
        self.frontier = Some(at);
        Ok(revision)
    }

    pub fn clear(&mut self, at: EventKey, revision: Revision, proof: ClearBy<'_>) -> Result<()> {
        if self.frontier.is_some_and(|k| k >= at) {
            return Err(MowRefusal::NonForward);
        }
        let restriction = self
            .orders
            .get_mut(&revision)
            .filter(|s| s.in_force(at))
            .ok_or(MowRefusal::StaleRevision)?;
        let basis = restriction.resolve(at, proof)?;
        restriction.cleared = Some((at, basis));
        self.frontier = Some(at);
        Ok(())
    }

    /// A zero cap is a stop. An absent cap says only that no matching
    /// restriction was found. No maximum speed or grant is inferred.
    pub fn cap(
        &self,
        at: EventKey,
        network: TwinVersionRef,
        span: SpanRef,
        class: MovementClassSet,
    ) -> Result<Option<u32>> {
        if class.0 == 0 {
            return Err(MowRefusal::InvalidScope);
        }
        let mut result = None;
        for r in self
            .orders
            .values()
            .filter(|r| r.in_force(at) && r.order.applies_to.0 & class.0 != 0)
        {
            let o = &r.order;
            if o.network_version != network {
                return Err(MowRefusal::WrongMapping);
            }
            for &s in &o.coverage {
                if protected_overlap(s, span)? {
                    result = Some(result.map_or(o.speed_cap_mm_per_s, |old: u32| {
                        old.min(o.speed_cap_mm_per_s)
                    }));
                }
            }
        }
        Ok(result)
    }
}
