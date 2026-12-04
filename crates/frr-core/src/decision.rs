//! Shared decision declarations (BDX-0012; §35.1 r7 homes): the attribution
//! basis [§24.3], `MeasurementCost` [§27], and the intervention and review
//! records [§28.7, §29.8]. Declarations only: the owning sections keep the
//! behaviour. Every type has equality, a canonical encoding (`to_bytes`) and a
//! checked decode (`from_bytes`); value checks are decode failures, not refusals.
//!
//! Neither claim enum derives an ordering (CX-x2-24, ID-58 (a)): §29.7's "kind
//! at least" comparison is explicit and lives with its owners.
//!
//! ```compile_fail,E0277
//! fn ranked<T: PartialOrd>() {}
//! ranked::<frr_core::InterventionMode>();
//! ```
//!
//! ```compile_fail,E0277
//! fn ranked<T: PartialOrd>() {}
//! ranked::<frr_core::ExposureClaimKind>();
//! ```
//!
//! Control, differing only in the bound (it compiles):
//!
//! ```
//! fn comparable<T: Eq + core::hash::Hash>() {}
//! comparable::<frr_core::InterventionMode>();
//! comparable::<frr_core::ExposureClaimKind>();
//! ```

pub(crate) mod codec;

use crate::{
    Blake3, Digest,
    key::{AltId, InterventionGraphRef, MechanismId, ReviewerPolicyRef, RoleRef},
    money::Money,
    quantity::{DurationMs, Rational},
    time::TickInterval,
};
use codec::{Canon, tag};
use core::fmt;

/// A BDX-0012 value failed its checked decode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeclError {
    Truncated,
    TrailingBytes,
    InvalidTag { ty: &'static str, tag: u8 },
    Invalid(&'static str),
}

impl fmt::Display for DeclError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid decision/exposure declaration: {self:?}")
    }
}
impl std::error::Error for DeclError {}

macro_rules! decl_codec {
    ($($ty:ty),+ $(,)?) => {$(
        impl $ty {
            /// Canonical encoding (module docs of `decision::codec`).
            pub fn to_bytes(&self) -> Vec<u8> { $crate::decision::codec::to_bytes(self) }
            /// Checked decode: exact length, known tags and the value checks.
            pub fn from_bytes(bytes: &[u8]) -> Result<Self, $crate::decision::DeclError> {
                $crate::decision::codec::from_bytes(bytes)
            }
        }
    )+};
}
pub(crate) use decl_codec;

/// Fields in declaration order; `=> check` runs after decode.
macro_rules! record_canon {
    ($name:ident { $($f:ident),+ $(,)? } $(=> $check:ident)?) => {
        impl $crate::decision::codec::Canon for $name {
            fn put(&self, out: &mut Vec<u8>) { $($crate::decision::codec::Canon::put(&self.$f, out);)+ }
            fn get(input: &mut &[u8]) -> Result<Self, $crate::decision::DeclError> {
                let value = Self { $($f: $crate::decision::codec::Canon::get(input)?),+ };
                $(value.$check()?;)?
                Ok(value)
            }
        }
        $crate::decision::decl_codec!($name);
    };
}
pub(crate) use record_canon;

/// Fieldless enums tagged by declaration order.
macro_rules! unit_enum_canon {
    ($name:ident { $($v:ident = $t:literal),+ $(,)? }) => {
        impl $crate::decision::codec::Canon for $name {
            fn put(&self, out: &mut Vec<u8>) {
                out.push(match self { $(Self::$v => $t),+ });
            }
            fn get(input: &mut &[u8]) -> Result<Self, $crate::decision::DeclError> {
                match $crate::decision::codec::tag(input)? {
                    $($t => Ok(Self::$v),)+
                    t => Err($crate::decision::DeclError::InvalidTag { ty: stringify!($name), tag: t }),
                }
            }
        }
        $crate::decision::decl_codec!($name);
    };
}
pub(crate) use unit_enum_canon;

/// How a decision card attributes value to mechanisms [§24.3 Train Order].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributionBasis {
    /// The card's feasible `baseline`.
    pub baseline: AltId,
    /// The mechanisms switched on, each a registered paired-run intervention (§24.6.2).
    pub intervention_graph: InterventionGraphRef,
    pub convention: AttributionConvention,
    pub interaction: InteractionTreatment,
}
record_canon!(AttributionBasis {
    baseline,
    intervention_graph,
    convention,
    interaction
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttributionConvention {
    /// Each term is conditional on the interventions before it; the order is
    /// meaning, so two orders are two bases.
    OrderedTelescoping { order: Vec<MechanismId> },
    /// Symmetric over coalitions; a chosen convention, not a discovery of
    /// causation. `approx_bound` is `None` exactly when `exact`.
    Shapley {
        exact: bool,
        approx_bound: Option<Money>,
    },
    /// Each mechanism alone from the baseline; everything else in `interaction`.
    MainEffectsPlusInteraction,
}

impl Canon for AttributionConvention {
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            Self::OrderedTelescoping { order } => {
                out.push(0);
                order.put(out);
            }
            Self::Shapley {
                exact,
                approx_bound,
            } => {
                out.push(1);
                exact.put(out);
                approx_bound.put(out);
            }
            Self::MainEffectsPlusInteraction => out.push(2),
        }
    }
    fn get(input: &mut &[u8]) -> Result<Self, DeclError> {
        match tag(input)? {
            0 => Ok(Self::OrderedTelescoping {
                order: Canon::get(input)?,
            }),
            1 => {
                let (exact, approx_bound) = (bool::get(input)?, Option::<Money>::get(input)?);
                if exact == approx_bound.is_some() {
                    return Err(DeclError::Invalid(
                        "Shapley: approx_bound must be None iff exact",
                    ));
                }
                Ok(Self::Shapley {
                    exact,
                    approx_bound,
                })
            }
            2 => Ok(Self::MainEffectsPlusInteraction),
            t => Err(DeclError::InvalidTag {
                ty: "AttributionConvention",
                tag: t,
            }),
        }
    }
}
decl_codec!(AttributionConvention);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InteractionTreatment {
    ExplicitResidual,
    AssignedByConvention,
}
unit_enum_canon!(InteractionTreatment { ExplicitResidual = 0, AssignedByConvention = 1 });

/// The cost of a measurement action [§27 Roundhouse; §24.3 names it].
/// `staff_min` is whole staff-minutes; `track_window` is half-open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeasurementCost {
    pub money: Money,
    pub staff_min: u32,
    pub track_window: Option<TickInterval>,
    pub latency: DurationMs,
}
record_canon!(MeasurementCost {
    money,
    staff_min,
    track_window,
    latency
});

/// The rung an intervention runs at: R0, R1, R2, R3 pilot, R4+ [§28.7].
/// Equality and hashing only; see the module docs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InterventionMode {
    Simulated,
    Forecast,
    Shadow,
    RecommendationOffer,
    StandingRelease,
}
unit_enum_canon!(InterventionMode {
    Simulated = 0,
    Forecast = 1,
    Shadow = 2,
    RecommendationOffer = 3,
    StandingRelease = 4,
});

/// Who reviews what before release [§28.7, §29.8]. `ReviewerPolicyRef` is the
/// BLAKE3 of this record's encoding, so changing any field is an intervention
/// change. `reviewers` encodes sorted and de-duplicated (HYPOTHESIS): listing
/// the same roles in another order is the same policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewerPolicy {
    pub reviewers: Vec<RoleRef>,
    /// Which items a human reviews before release.
    pub selection: ReviewSelection,
    /// Registered automatic-acceptance criteria, if any.
    pub auto_accept: Option<Digest>,
    /// Who may override, reverse or roll back, and inside which window.
    pub override_rights: Digest,
}

impl ReviewerPolicy {
    /// Sorts and de-duplicates `reviewers`, and checks `selection`.
    pub fn new(
        mut reviewers: Vec<RoleRef>,
        selection: ReviewSelection,
        auto_accept: Option<Digest>,
        override_rights: Digest,
    ) -> Result<Self, DeclError> {
        reviewers.sort_unstable();
        reviewers.dedup();
        selection.check()?;
        Ok(Self {
            reviewers,
            selection,
            auto_accept,
            override_rights,
        })
    }

    /// `ReviewerPolicyRef = BLAKE3(encode(ReviewerPolicy))`.
    pub fn policy_ref(&self) -> ReviewerPolicyRef {
        ReviewerPolicyRef(Blake3::hash(&self.to_bytes()))
    }
}

impl Canon for ReviewerPolicy {
    fn put(&self, out: &mut Vec<u8>) {
        let mut reviewers = self.reviewers.clone();
        reviewers.sort_unstable();
        reviewers.dedup();
        reviewers.put(out);
        self.selection.put(out);
        self.auto_accept.put(out);
        self.override_rights.put(out);
    }
    fn get(input: &mut &[u8]) -> Result<Self, DeclError> {
        let reviewers = Vec::<RoleRef>::get(input)?;
        if reviewers.windows(2).any(|w| w[0] >= w[1]) {
            return Err(DeclError::Invalid(
                "ReviewerPolicy: reviewers not sorted and unique",
            ));
        }
        Ok(Self {
            reviewers,
            selection: Canon::get(input)?,
            auto_accept: Canon::get(input)?,
            override_rights: Canon::get(input)?,
        })
    }
}
decl_codec!(ReviewerPolicy);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewSelection {
    Every,
    /// `0 < share <= 1`.
    Sampled {
        share: Rational,
    },
    Flagged {
        rule: Digest,
    },
    None,
}

impl ReviewSelection {
    fn check(&self) -> Result<(), DeclError> {
        match self {
            Self::Sampled { share } => {
                let s = share.canonical();
                if s.num <= 0 || s.num.unsigned_abs() > s.den.get() {
                    return Err(DeclError::Invalid(
                        "ReviewSelection::Sampled: share must be in (0, 1]",
                    ));
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

impl Canon for ReviewSelection {
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            Self::Every => out.push(0),
            Self::Sampled { share } => {
                out.push(1);
                share.put(out);
            }
            Self::Flagged { rule } => {
                out.push(2);
                rule.put(out);
            }
            Self::None => out.push(3),
        }
    }
    fn get(input: &mut &[u8]) -> Result<Self, DeclError> {
        let value = match tag(input)? {
            0 => Self::Every,
            1 => Self::Sampled {
                share: Canon::get(input)?,
            },
            2 => Self::Flagged {
                rule: Canon::get(input)?,
            },
            3 => Self::None,
            t => {
                return Err(DeclError::InvalidTag {
                    ty: "ReviewSelection",
                    tag: t,
                });
            }
        };
        value.check()?;
        Ok(value)
    }
}
decl_codec!(ReviewSelection);

/// Daily volume band; `lo_per_day <= hi_per_day` (HYPOTHESIS check).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VolumeBand {
    pub lo_per_day: u32,
    pub hi_per_day: u32,
}

impl VolumeBand {
    fn check(&self) -> Result<(), DeclError> {
        if self.lo_per_day > self.hi_per_day {
            return Err(DeclError::Invalid(
                "VolumeBand: lo_per_day above hi_per_day",
            ));
        }
        Ok(())
    }
}
record_canon!(VolumeBand { lo_per_day, hi_per_day } => check);
