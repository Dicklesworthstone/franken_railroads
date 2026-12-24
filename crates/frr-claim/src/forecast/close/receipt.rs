//! The standalone receipt is independent of whether the other arm is
//! present. The committed close additionally binds the pair disposition.
use super::super::{
    ContentHash, Eligibility, ForecastCommitWitness, ForecastRef, ForecastSlotRef, ScaleFault,
    UtcMillis,
};
use super::{Delivery, MissingReason, ReleaseFinding, TrackKind};
use crate::{
    LedgerPositionRef, RoleBinding, ScoreReceiptRef, VintageRef,
    encode::{
        put_anchor, put_bool, put_bytes, put_claim_id, put_cut_id, put_hash, put_i128, put_option,
        put_record_stamp, put_slice, put_u8, put_u16, put_u128, put_utc_millis,
    },
    score::{Score, Skill},
};
use frr_core::{
    ids::{AnchorRef, ClaimId, EvidenceCutId},
    quantity::Rational,
    refusal::RefusalCode,
    time::witness::RecordStamp,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MissingOutcomeRef(pub ContentHash);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Resolution {
    Pending,
    Scored {
        outcome: ClaimId,
        receipt: ScoreReceiptRef,
    },
    Missing {
        reason: MissingOutcomeRef,
    },
    Ineligible {
        reason: RefusalCode,
    },
}

/// A roster slot already binds campaign, target, track, and linked slot.
/// A revision can only be addressed in its own publisher vintage.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct CloseKey {
    pub slot: ForecastSlotRef,
    pub revision: Option<VintageRef>,
}

impl CloseKey {
    pub fn primary(slot: ForecastSlotRef) -> Self {
        Self {
            slot,
            revision: None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Observation {
    pub outcome: ClaimId,
    pub vintage: VintageRef,
    pub release: ContentHash,
    pub monitor: RoleBinding,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Decision {
    Scored {
        observed: Observation,
        score: Score,
    },
    Missing(MissingReason),
    Ineligible(RefusalCode),
    /// Revised evidence for which no separate score was enrolled.
    RevisionOnly(Observation),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PairDisposition {
    ComparatorAbsent,
    ComparatorIneligible(Eligibility),
    CandidateIneligible,
    NoMatchedOutcome,
    Paired {
        candidate: Rational,
        comparator: Rational,
        skill: Skill,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PairReceipt {
    pub comparator: ForecastSlotRef,
    pub disposition: PairDisposition,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RevisionReceipt {
    pub original: ScoreReceiptRef,
    pub revised: Observation,
    pub acquisition: AnchorRef,
    pub digest: ContentHash,
    pub rescore: Option<ScoreReceiptRef>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CloseRecord {
    pub forecast: ForecastRef,
    pub committed_at: RecordStamp,
    pub witness: Option<ForecastCommitWitness>,
    pub eligibility: Eligibility,
    pub acquisition: AnchorRef,
    pub cut: EvidenceCutId,
    pub ledger: LedgerPositionRef,
    pub deadline: UtcMillis,
    pub retired: bool,
    pub publisher_order: Vec<VintageRef>,
    pub releases: Vec<ReleaseFinding>,
    pub track: ContentHash,
    pub kind: TrackKind,
    pub original: Option<ScoreReceiptRef>,
    pub decision: Decision,
    pub pair: Option<PairReceipt>,
}

impl CloseRecord {
    pub fn score(&self) -> Option<&Score> {
        match &self.decision {
            Decision::Scored { score, .. } => Some(score),
            _ => None,
        }
    }

    pub fn observation(&self) -> Option<&Observation> {
        match &self.decision {
            Decision::Scored { observed, .. } | Decision::RevisionOnly(observed) => Some(observed),
            _ => None,
        }
    }

    pub fn key(&self) -> CloseKey {
        CloseKey {
            slot: self.forecast.slot,
            revision: self
                .original
                .and_then(|_| self.observation().map(|o| o.vintage)),
        }
    }

    /// A revision-only observation adds no score disposition.
    pub fn resolution(&self) -> Option<Resolution> {
        match &self.decision {
            Decision::Scored { observed, .. } => Some(Resolution::Scored {
                outcome: observed.outcome,
                receipt: ScoreReceiptRef::from_digest(ContentHash::hash(&self.arm_bytes())),
            }),
            Decision::Missing(_) => Some(Resolution::Missing {
                reason: MissingOutcomeRef(ContentHash::hash(&self.arm_bytes())),
            }),
            Decision::Ineligible(reason) => Some(Resolution::Ineligible { reason: *reason }),
            Decision::RevisionOnly(_) => None,
        }
    }

    pub fn revision(&self) -> Option<RevisionReceipt> {
        Some(RevisionReceipt {
            original: self.original?,
            revised: self.observation()?.clone(),
            acquisition: self.acquisition,
            digest: ContentHash::hash(&self.canonical_bytes()),
            rescore: match self.resolution() {
                Some(Resolution::Scored { receipt, .. }) => Some(receipt),
                _ => None,
            },
        })
    }

    /// Counted on this issuance track, including an eligible unmatched arm.
    pub fn issued_units(&self) -> u8 {
        u8::from(self.original.is_none() && self.eligibility == Eligibility::Eligible)
    }

    pub fn primary_units(&self) -> u8 {
        if self.original.is_some() && cfg!(feature = "mut-close-revision-extra-unit") {
            eprintln!("MUTANT_ACTIVATED: mut-close-revision-extra-unit");
            return 1;
        }
        u8::from(
            self.original.is_none()
                && self.kind == TrackKind::Primary
                && matches!(self.decision, Decision::Scored { .. }),
        )
    }

    pub fn paired_primary_units(&self) -> u8 {
        if matches!(
            self.pair.as_ref().map(|p| &p.disposition),
            Some(PairDisposition::Paired { .. })
        ) {
            self.primary_units()
        } else {
            0
        }
    }

    fn arm_bytes(&self) -> Vec<u8> {
        let mut out = b"frr.forecast.disposition/1".to_vec();
        put_hash(&mut out, self.forecast.slot.0);
        out.extend(self.forecast.anchor.to_bytes());
        put_record_stamp(&mut out, self.committed_at);
        put_option(&mut out, self.witness.as_ref(), |o, witness| {
            o.extend(witness.forecast().anchor.to_bytes());
            match witness.reading() {
                Ok(reading) => {
                    put_u8(o, 0);
                    put_bytes(o, &reading.to_bytes());
                }
                Err(ScaleFault::Undeclared) => put_u8(o, 1),
                Err(ScaleFault::LeapLabel) => put_u8(o, 2),
            }
        });
        put_u8(&mut out, eligibility_tag(self.eligibility));
        put_anchor(&mut out, self.acquisition);
        put_cut_id(&mut out, self.cut);
        self.ledger.encode_canonical(&mut out);
        put_utc_millis(&mut out, self.deadline);
        put_bool(&mut out, self.retired);
        put_slice(&mut out, &self.publisher_order, |o, v| {
            v.encode_canonical(o)
        });
        put_slice(&mut out, &self.releases, encode_finding);
        put_hash(&mut out, self.track);
        match self.kind {
            TrackKind::Primary => put_u8(&mut out, 0),
            TrackKind::Fallback => put_u8(&mut out, 1),
            TrackKind::Diagnostic { cutoff } => {
                put_u8(&mut out, 2);
                put_utc_millis(&mut out, cutoff);
            }
        }
        put_option(&mut out, self.original.as_ref(), |o, r| {
            r.encode_canonical(o)
        });
        match &self.decision {
            Decision::Scored { observed, score } => {
                put_u8(&mut out, 0);
                observed.encode(&mut out);
                encode_score(&mut out, score);
            }
            Decision::Missing(reason) => {
                put_u8(&mut out, 1);
                put_u8(&mut out, *reason as u8);
            }
            Decision::Ineligible(reason) => {
                put_u8(&mut out, 2);
                put_u16(&mut out, reason.raw());
            }
            Decision::RevisionOnly(observed) => {
                put_u8(&mut out, 3);
                observed.encode(&mut out);
            }
        }
        out
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = self.arm_bytes();
        put_option(&mut out, self.pair.as_ref(), |o, pair| {
            put_hash(o, pair.comparator.0);
            match &pair.disposition {
                PairDisposition::ComparatorAbsent => put_u8(o, 0),
                PairDisposition::ComparatorIneligible(why) => {
                    put_u8(o, 1);
                    put_u8(o, eligibility_tag(*why));
                }
                PairDisposition::CandidateIneligible => put_u8(o, 2),
                PairDisposition::NoMatchedOutcome => put_u8(o, 3),
                PairDisposition::Paired {
                    candidate,
                    comparator,
                    skill,
                } => {
                    put_u8(o, 4);
                    rational(o, *candidate);
                    rational(o, *comparator);
                    match skill {
                        Skill::Ratio(value) => {
                            put_u8(o, 0);
                            rational(o, *value);
                        }
                        Skill::ZeroBaseline => put_u8(o, 1),
                        Skill::NoPairs => put_u8(o, 2),
                    }
                }
            }
        });
        out
    }
}

fn eligibility_tag(e: Eligibility) -> u8 {
    match e {
        Eligibility::Eligible => 0,
        Eligibility::Late => 1,
        Eligibility::Unresolved => 2,
        Eligibility::NoWitness => 3,
    }
}

fn encode_finding(out: &mut Vec<u8>, f: &ReleaseFinding) {
    put_hash(out, f.release.payload());
    put_utc_millis(out, f.release.received);
    match f.release.delivery {
        Delivery::Publisher => put_u8(out, 0),
        Delivery::Mirror(artifact) => {
            put_u8(out, 1);
            put_hash(out, artifact);
        }
    }
    put_u8(out, f.disposition as u8);
    put_option(out, f.latency_ms.as_ref(), |o, x| put_i128(o, *x));
    put_option(out, f.mirror.as_ref(), |o, proof| {
        put_hash(o, proof.release);
        put_hash(o, proof.equivalence);
        proof.lineage.encode_canonical(o);
    });
}

fn rational(out: &mut Vec<u8>, x: Rational) {
    let x = x.canonical();
    put_i128(out, x.num);
    put_u128(out, x.den.get());
}

fn encode_score(out: &mut Vec<u8>, score: &Score) {
    rational(out, score.loss);
    rational(out, score.absolute_error);
    put_option(out, score.log_probability.as_ref(), |o, p| {
        p.encode_canonical(o)
    });
    put_slice(out, &score.intervals, |o, interval| {
        interval.coverage.encode_canonical(o);
        for x in [
            interval.width,
            interval.lower_miss,
            interval.upper_miss,
            interval.loss,
        ] {
            rational(o, x);
        }
    });
}

impl Observation {
    fn encode(&self, out: &mut Vec<u8>) {
        put_claim_id(out, self.outcome);
        self.vintage.encode_canonical(out);
        put_hash(out, self.release);
        self.monitor.encode_canonical(out);
    }
}
