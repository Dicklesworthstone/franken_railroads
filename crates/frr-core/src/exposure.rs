//! Shared exposure declarations (BDX-0012; §35.1 r7 homes): the exposure
//! regime [§28.7], the standing basis and the `ExposureBoundReceipt` family
//! [§29.6–§29.7]. The meter that fills a receipt (BD-0342) and the release-side
//! checks (BD-0122, BD-0257) own the behaviour; no receipt unlocks an effect by
//! itself (ID-51).

use crate::{
    Blake3, Digest,
    decision::{DeclError, codec::Canon, decl_codec, record_canon, unit_enum_canon},
    ids::{ArtifactDigest, PrincipalRef, Signature},
    key::{CapRowId, ExposureBoundReceiptRef},
    money::Money,
    quantity::Rational,
    time::UtcMillis,
};

/// Cap rows and their caps, read as parallel rows (HYPOTHESIS check).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExposureRegime {
    pub cap_rows: Vec<CapRowId>,
    pub caps: Vec<Money>,
    pub claim: ExposureClaimKind,
}

impl ExposureRegime {
    fn check(&self) -> Result<(), DeclError> {
        if self.cap_rows.len() != self.caps.len() {
            return Err(DeclError::Invalid(
                "ExposureRegime: cap_rows and caps differ in length",
            ));
        }
        Ok(())
    }
}
record_canon!(ExposureRegime { cap_rows, caps, claim } => check);

/// What a standing release stands on [§29.6].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StandingBasis {
    /// A verified receipt whose `PromotionScope.intervention` is `StandingRelease`.
    Identified { receipt: Digest },
    /// A registered, bounded, separately randomized standing arm (§29.8).
    StandingTrial { decision: Digest, arm: Digest },
}

impl Canon for StandingBasis {
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            Self::Identified { receipt } => {
                out.push(0);
                receipt.put(out);
            }
            Self::StandingTrial { decision, arm } => {
                out.push(1);
                decision.put(out);
                arm.put(out);
            }
        }
    }
    fn get(input: &mut &[u8]) -> Result<Self, DeclError> {
        match crate::decision::codec::tag(input)? {
            0 => Ok(Self::Identified {
                receipt: Canon::get(input)?,
            }),
            1 => Ok(Self::StandingTrial {
                decision: Canon::get(input)?,
                arm: Canon::get(input)?,
            }),
            t => Err(DeclError::InvalidTag {
                ty: "StandingBasis",
                tag: t,
            }),
        }
    }
}
decl_codec!(StandingBasis);

/// The basis of an exposure bound [§29.7]. Equality and hashing only: a
/// derived order would rank `DeterministicBound` below `BudgetEstimate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExposureClaimKind {
    DeterministicBound,
    CalibratedRiskLimit,
    BudgetEstimate,
}

// §39.6 planted potency mutant (BDX-0012 test 9): the order a derive would
// give, declaration order, with the activation marker on every comparison.
#[cfg(feature = "mut-derived-ord-claim-kind")]
impl Ord for ExposureClaimKind {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        eprintln!("MUTANT_ACTIVATED: mut-derived-ord-claim-kind ({self:?} vs {other:?})");
        (*self as u8).cmp(&(*other as u8))
    }
}
#[cfg(feature = "mut-derived-ord-claim-kind")]
impl PartialOrd for ExposureClaimKind {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
unit_enum_canon!(ExposureClaimKind { DeterministicBound = 0, CalibratedRiskLimit = 1, BudgetEstimate = 2 });

/// The exposure meter's signed bound for one effect against one portfolio
/// head [§29.7; producer BD-0342].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExposureBoundReceipt {
    /// The frozen draft's canonical payload digest.
    pub payload: Digest,
    /// The `ExposureLedger` portfolio head the bound was composed against.
    pub portfolio: Digest,
    /// `horizon.0 < horizon.1` (HYPOTHESIS check).
    pub horizon: (UtcMillis, UtcMillis),
    /// The registered scenario support or uncertainty set.
    pub support: Digest,
    /// The pinned exposure model the operation row registers.
    pub model_version: ArtifactDigest,
    pub expiry: UtcMillis,
    pub kind: ExposureClaimKind,
    /// The tail level of a `CalibratedRiskLimit`; `None` otherwise.
    pub level: Option<Rational>,
    /// The increase in the joint bound from adding this effect at `portfolio`;
    /// may be negative under verified netting. Same currency as `joint_bound`.
    pub effect_bound: Money,
    /// The conservative joint exposure of the portfolio with this effect.
    pub joint_bound: Money,
    /// The joint evaluation, or a verified netting or subadditivity witness.
    pub composition: Option<Digest>,
    /// The meter's service identity (signed).
    pub producer: PrincipalRef,
    pub signature: Signature,
}

impl ExposureBoundReceipt {
    /// The canonical encoding of every field except `signature` (so `producer`
    /// is signed). BD-0342 signs these bytes and BD-0257 verifies them.
    pub fn signing_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.put_unsigned(&mut out);
        out
    }

    /// BLAKE3 over the encoding of the whole receipt, signature included.
    pub fn receipt_ref(&self) -> ExposureBoundReceiptRef {
        ExposureBoundReceiptRef(Blake3::hash(&self.to_bytes()))
    }

    fn put_unsigned(&self, out: &mut Vec<u8>) {
        self.payload.put(out);
        self.portfolio.put(out);
        self.horizon.put(out);
        self.support.put(out);
        self.model_version.put(out);
        self.expiry.put(out);
        self.kind.put(out);
        self.level.put(out);
        self.effect_bound.put(out);
        self.joint_bound.put(out);
        self.composition.put(out);
        self.producer.put(out);
    }

    fn check(&self) -> Result<(), DeclError> {
        if self.level.is_some() != (self.kind == ExposureClaimKind::CalibratedRiskLimit) {
            return Err(DeclError::Invalid(
                "ExposureBoundReceipt: level must be Some exactly for CalibratedRiskLimit",
            ));
        }
        if self.horizon.0 >= self.horizon.1 {
            return Err(DeclError::Invalid(
                "ExposureBoundReceipt: empty or inverted horizon",
            ));
        }
        if self.effect_bound.currency() != self.joint_bound.currency() {
            return Err(DeclError::Invalid(
                "ExposureBoundReceipt: effect_bound and joint_bound currencies differ",
            ));
        }
        Ok(())
    }
}

impl Canon for ExposureBoundReceipt {
    fn put(&self, out: &mut Vec<u8>) {
        self.put_unsigned(out);
        self.signature.put(out);
    }
    fn get(input: &mut &[u8]) -> Result<Self, DeclError> {
        let value = Self {
            payload: Canon::get(input)?,
            portfolio: Canon::get(input)?,
            horizon: Canon::get(input)?,
            support: Canon::get(input)?,
            model_version: Canon::get(input)?,
            expiry: Canon::get(input)?,
            kind: Canon::get(input)?,
            level: Canon::get(input)?,
            effect_bound: Canon::get(input)?,
            joint_bound: Canon::get(input)?,
            composition: Canon::get(input)?,
            producer: Canon::get(input)?,
            signature: Canon::get(input)?,
        };
        value.check()?;
        Ok(value)
    }
}
decl_codec!(ExposureBoundReceipt);
