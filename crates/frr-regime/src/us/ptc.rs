//! §236.0(c)(2) and (d)(2) are separate tests. A reported crossing signal
//! is not evidence of the required block, speed, PTC or approval.
use super::{UsBook, UsRule};
use crate::{Applicability, Operation, ScopedRule, ScopedRuleReceipt, receipt::cut_evidence};
use frr_claim::{EvidenceRead, TimeBound};
use frr_core::{ids::EvidenceCutId, time::CivilDate};
use frr_net_schema::{Enforcement, SpanRef, Tri};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Thresholds {
    pub freight_mph: u16,
    pub passenger_mph: u16,
    pub approval_slot: &'static str,
}

pub fn thresholds(rule: UsRule) -> Option<Thresholds> {
    let (freight_mph, passenger_mph) = match rule {
        UsRule::Block => (50, 60),
        UsRule::Control => (80, 80),
        _ => return None,
    };
    Some(Thresholds {
        freight_mph,
        passenger_mph,
        approval_slot: "ScopedRuleReceipt.authority",
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Train {
    Freight,
    Passenger,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {
    OutsideWindow,
    BelowThreshold,
    Satisfied,
    Flagged,
    Unresolved,
}

/// `Absent` requires affirmative evidence of absence. An omitted receipt
/// in a profile is normally `Unknown`. Both tests check their own rule.
#[derive(Debug, Clone, Copy)]
pub enum Approval<'a> {
    Absent,
    Unknown,
    Submitted(&'a ScopedRule),
}

#[derive(Debug, Clone, Copy)]
pub struct Service<'a> {
    pub at: CivilDate,
    pub span: SpanRef,
    pub cut: EvidenceCutId,
    pub train: Train,
    pub authorized_mph: Option<u16>,
    pub qualifying_block: Tri,
    pub enforcement: Enforcement,
    pub subpart_i: Tri,
    pub subject_speed: Approval<'a>,
    pub continuation: Approval<'a>,
    pub observed_tracksignaled: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub verdict: Verdict,
    pub approval: Option<ScopedRuleReceipt>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Findings {
    pub c2: Finding,
    pub d2: Finding,
    /// Carried only as an uncertain observation, never a compliance premise.
    pub observed_tracksignaled: Option<bool>,
}

fn both(a: Tri, b: Tri) -> Tri {
    match (a, b) {
        (Tri::No, _) | (_, Tri::No) => Tri::No,
        (Tri::Yes, Tri::Yes) => Tri::Yes,
        _ => Tri::Unknown,
    }
}
fn either(a: Tri, b: Tri) -> Tri {
    match (a, b) {
        (Tri::Yes, _) | (_, Tri::Yes) => Tri::Yes,
        (Tri::No, Tri::No) => Tri::No,
        _ => Tri::Unknown,
    }
}

impl Service<'_> {
    /// Test legal thresholds in mph. A whole km/h approval ceiling is
    /// respected exactly by rounding the positive requested speed up.
    pub fn operation(&self) -> Option<Operation<'static>> {
        let speed_kmh = self
            .authorized_mph
            .map(|mph| u16::try_from((u64::from(mph) * 1_609_344).div_ceil(1_000_000)).ok());
        let speed_kmh = match speed_kmh {
            None => None,
            Some(n) => Some(n?),
        };
        Some(Operation {
            at: self.at.start_of_day().ok()?,
            span: self.span,
            cut: self.cut,
            speed_kmh,
            kind: match self.train {
                Train::Freight => "freight",
                Train::Passenger => "passenger",
                Train::Unknown => "",
            },
        })
    }
}

impl UsBook {
    pub fn signals(&self, service: &Service<'_>, evidence: &dyn EvidenceRead) -> Findings {
        Findings {
            c2: self.signal(UsRule::Block, service, evidence),
            d2: self.signal(UsRule::Control, service, evidence),
            observed_tracksignaled: service.observed_tracksignaled,
        }
    }

    fn signal(&self, row: UsRule, s: &Service<'_>, evidence: &dyn EvidenceRead) -> Finding {
        use Verdict::*;
        let bare = |verdict| Finding {
            verdict,
            approval: None,
        };
        if !self.operating(row, s.at) {
            return bare(OutsideWindow);
        }
        let Some(speed) = s.authorized_mph else {
            return bare(Unresolved);
        };
        let limit = thresholds(row).expect("signal provision");
        let floor = match s.train {
            Train::Freight => limit.freight_mph,
            Train::Passenger => limit.passenger_mph,
            Train::Unknown if speed >= limit.freight_mph && speed < limit.passenger_mph => {
                return bare(Unresolved);
            }
            Train::Unknown => limit.freight_mph,
        };
        if speed < floor {
            return bare(BelowThreshold);
        }
        let cut = cut_evidence(s.cut, evidence);
        let Some((anchor, _)) = cut.anchor_time else {
            return bare(Unresolved);
        };
        let law = self.rows().law(row.id()).expect("loaded signal row");
        if !cut
            .available
            .is_some_and(|held| held.contains(&law.sources[0].digest))
            || matches!(law.valid.end(),TimeBound::Unbounded{witness} if evidence.unbounded_witness_anchor(witness)!=Some(anchor))
        {
            return bare(Unresolved);
        }

        let ptc = s.enforcement.ptc;
        let (direct, other, approval) = if row == UsRule::Block {
            (s.qualifying_block, ptc.installed, s.subject_speed)
        } else {
            (
                both(both(ptc.installed, ptc.operational), s.subpart_i),
                s.enforcement.cab_ats_atc,
                s.continuation,
            )
        };
        let mut receipt = None;
        let approved = match approval {
            Approval::Absent if row == UsRule::Block && ptc.approved_for.is_some() => Tri::Unknown,
            Approval::Absent => Tri::No,
            Approval::Unknown => Tri::Unknown,
            Approval::Submitted(rule)
                if rule.authority.is_none() || rule.rule != row.citation() =>
            {
                Tri::Unknown
            }
            Approval::Submitted(rule) => {
                let Some(request) = s.operation() else {
                    return bare(Unresolved);
                };
                let evaluated = self.clauses().assess(rule, request, evidence);
                let decision = match &evaluated.verdict {
                    Applicability::OutsideScope => Tri::No,
                    Applicability::Unresolved { .. } => Tri::Unknown,
                    Applicability::Applies { .. }
                        if row == UsRule::Block
                            && ptc.approved_for != Some(evaluated.receipt_ref()) =>
                    {
                        Tri::Unknown
                    }
                    Applicability::Applies { .. } => Tri::Yes,
                };
                receipt = Some(evaluated);
                decision
            }
        };
        let verdict = match either(direct, both(other, approved)) {
            Tri::Yes => Satisfied,
            Tri::No => Flagged,
            Tri::Unknown => Unresolved,
        };
        Finding {
            verdict,
            approval: receipt,
        }
    }
}
