//! Applicability at a pinned Gauge cut (§26.3). Conditions and authorities
//! name the positive evidence required by this rule, not arbitrary files.
use std::collections::BTreeSet;

use frr_claim::{EvidenceRead, Membership, ValidWindow, valid_at};
use frr_core::{
    Blake3,
    ids::{AnchorRef, EvidenceCutId},
    time::UtcMillis,
};
use frr_net_schema::SpanRef;
use serde::{Deserialize, Serialize};

use crate::{ClauseKey, ClauseRegistry, LawRef, PremiseRef};

pub use frr_net_schema::InstrumentRef;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ConditionRef(pub Blake3);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PredicateReceiptRef(pub Blake3);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Applicability {
    Applies { proof: PredicateReceiptRef },
    OutsideScope,
    Unresolved { missing: Vec<PremiseRef> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationScope {
    pub movement_kinds: Vec<String>,
    pub max_speed_kmh: Option<u16>,
    pub conditions: Vec<ConditionRef>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopedRuleReceipt {
    pub rule: ClauseKey,
    pub authority: Option<InstrumentRef>,
    pub window: ValidWindow,
    pub span: SpanRef,
    pub operation: OperationScope,
    pub conditions: Vec<ConditionRef>,
    pub verdict: Applicability,
    pub cut: EvidenceCutId,
}

/// A positive, span-specific rule compiled from a clause. An omitted
/// authority means the clause requires none. A named approval must be
/// present at the cut even when every other condition is met.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopedRule {
    pub rule: LawRef,
    pub authority: Option<InstrumentRef>,
    pub window: ValidWindow,
    pub span: SpanRef,
    pub operation: OperationScope,
    pub conditions: Vec<ConditionRef>,
}

#[derive(Debug, Clone, Copy)]
pub struct Operation<'a> {
    pub at: UtcMillis,
    pub span: SpanRef,
    pub kind: &'a str,
    pub speed_kmh: Option<u16>,
    pub cut: EvidenceCutId,
}

/// The archive and the span predicate must agree on both the principal's
/// anchor and the materialized membership of its eligible read set.
pub(crate) struct CutEvidence {
    pub anchor_time: Option<(AnchorRef, UtcMillis)>,
    pub available: Option<BTreeSet<Blake3>>,
}

pub(crate) fn cut_evidence(id: EvidenceCutId, evidence: &dyn EvidenceRead) -> CutEvidence {
    let resolved = evidence
        .resolved_cut(id)
        .ok()
        .filter(|cut| cut.verify_id(id).is_ok());
    let anchor_time = evidence.cut_anchor_time(id).filter(|(anchor, time)| {
        resolved
            .as_ref()
            .is_some_and(|cut| cut.as_of().anchor() == *anchor)
            && evidence.anchor_time(*anchor) == Some(*time)
    });
    let available = resolved.and_then(|cut| {
        let members = evidence.read_set_members(cut.eligible())?;
        (evidence.resolved_cut_eligible(id)? == members).then_some(members)
    });
    CutEvidence {
        anchor_time,
        available,
    }
}

pub(crate) fn premise(value: impl Into<String>) -> PremiseRef {
    PremiseRef::new(value).expect("internally named Rule Book premise")
}

fn outside() -> Applicability {
    if cfg!(feature = "mut-outside-scope-as-unresolved") {
        eprintln!("MUTANT_ACTIVATED: mut-outside-scope-as-unresolved (known exclusion)");
        return Applicability::Unresolved {
            missing: vec![premise("scope")],
        };
    }
    Applicability::OutsideScope
}

impl ClauseRegistry {
    /// Known exclusions take precedence over absent evidence. Failure to
    /// prove a window, cut or required approval never implies exclusion.
    pub fn assess(
        &self,
        rule: &ScopedRule,
        request: Operation<'_>,
        evidence: &dyn EvidenceRead,
    ) -> ScopedRuleReceipt {
        let mut receipt = ScopedRuleReceipt {
            rule: (rule.rule.law, rule.rule.clause.clone()),
            authority: rule.authority,
            window: rule.window,
            span: rule.span,
            operation: rule.operation.clone(),
            conditions: rule.conditions.clone(),
            cut: request.cut,
            verdict: Applicability::OutsideScope,
        };
        let kind_known = !request.kind.trim().is_empty() && request.kind.trim() == request.kind;
        let outside_kind = kind_known
            && !rule
                .operation
                .movement_kinds
                .iter()
                .any(|k| k == request.kind);
        let too_fast = matches!((request.speed_kmh, rule.operation.max_speed_kmh),
            (Some(speed), Some(limit)) if speed > limit);
        if request.span != rule.span || outside_kind || too_fast {
            receipt.verdict = outside();
            return receipt;
        }
        let mut missing = BTreeSet::new();
        if !kind_known {
            missing.insert(premise("movement_kind"));
        }
        if rule.operation.max_speed_kmh.is_some() && request.speed_kmh.is_none() {
            missing.insert(premise("speed_kmh"));
        }
        let CutEvidence {
            anchor_time,
            available,
        } = cut_evidence(request.cut, evidence);
        match anchor_time {
            None => {
                missing.insert(premise("cut"));
            }
            Some((anchor, _)) => match valid_at(&[rule.window], request.at, anchor, evidence) {
                Membership::Holds => {}
                Membership::Inactive => {
                    receipt.verdict = outside();
                    return receipt;
                }
                Membership::Unresolved | Membership::Conflicted => {
                    missing.insert(premise("valid_window"));
                }
            },
        }
        if available.is_none() {
            missing.insert(premise("cut"));
        }
        let holds = |digest: Blake3| available.as_ref().is_some_and(|s| s.contains(&digest));
        let clause = self.source(&rule.rule);
        if !clause.is_some_and(|entry| holds(entry.blob)) {
            missing.insert(premise(format!("clause:{}", rule.rule.clause.as_str())));
        }
        if let Some(authority) = rule.authority
            && !holds(authority.0)
        {
            missing.insert(premise(format!("authority:{}", authority.0)));
        }
        for condition in rule.conditions.iter().chain(&rule.operation.conditions) {
            if !holds(condition.0) {
                missing.insert(premise(format!("condition:{}", condition.0)));
            }
        }
        receipt.verdict = match clause {
            Some(entry) if missing.is_empty() => Applicability::Applies {
                proof: receipt.predicate_ref(&entry.entry, request),
            },
            _ => Applicability::Unresolved {
                missing: missing.into_iter().collect(),
            },
        };
        receipt
    }
}
