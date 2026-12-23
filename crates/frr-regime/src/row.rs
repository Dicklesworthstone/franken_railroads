//! The register's rows, verbatim from §26.3, and `operative`.

use std::fmt;

use frr_claim::{TimeBound, ValidWindow};
use frr_core::key::LawVersionId;
use frr_core::money::Jurisdiction;
use frr_core::time::CivilDate;
use frr_src::custody::SourceRef;
use serde::{Deserialize, Serialize};

/// A blank or padded reference: the text must be the reference exactly as its issuer prints it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefError(pub &'static str);

impl fmt::Display for RefError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "a {} is the reference as printed: not empty, no surrounding spaces",
            self.0
        )
    }
}

impl std::error::Error for RefError {}

// §26 names `ProvisionRef`, `DocketRef` and `PremiseRef` without giving them fields (§23's list of
// opaque references). DESIGN: each is the reference text as its issuer prints it, which is all a row
// needs to name the thing and all a reader can check against the source.
macro_rules! text_ref {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub struct $name(String);

        impl $name {
            pub fn new(text: impl Into<String>) -> Result<Self, RefError> {
                let text = text.into();
                if text.is_empty() || text.trim() != text {
                    return Err(RefError(stringify!($name)));
                }
                Ok(Self(text))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl TryFrom<String> for $name {
            type Error = RefError;
            fn try_from(text: String) -> Result<Self, RefError> {
                Self::new(text)
            }
        }

        impl From<$name> for String {
            fn from(r: $name) -> String {
                r.0
            }
        }
    };
}

text_ref!(
    /// The provision a row states, as cited, for example `49 CFR 1144.2`.
    ProvisionRef
);
text_ref!(
    /// A proceeding or court case, as its docket is numbered, for example `STB EP 788`.
    DocketRef
);
text_ref!(
    /// A premise a limit or a decision rests on, by its stable name, for example `ID-51`.
    PremiseRef
);

/// One docket action's id within the register.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DocketActionId(u32);

impl DocketActionId {
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

/// One version of one provision. A change in status is a new version, never an edit (§26.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LawVersion {
    pub id: LawVersionId,
    pub jurisdiction: Jurisdiction,
    pub instrument: LegalInstrumentKind,
    pub citation: String,
    pub provision: ProvisionRef,
    pub status: LawStatus,
    /// D2 §6.3. An open-ended end is `TimeBound::Unbounded { witness }`, citing this row's operative
    /// instrument.
    pub valid: ValidWindow,
    pub sources: Vec<SourceRef>,
    pub verified_on: CivilDate,
    pub text_policy: TextPolicy,
    /// The kind of each limit the row states; empty when it states none. Never optional on decode, so a
    /// row cannot drop it by leaving it out (G-REG-7).
    pub limits: Vec<LimitBasis>,
}

/// The kind of a limit a row states (DR EX-05).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum LimitBasis {
    QualifiedPersonResponsibility,
    RailroadDesignation,
    ApprovalOrCertification,
    ProhibitedInContext {
        context: PremiseRef,
    },
    EvidenceUnavailable,
    /// This project's own choice (B8 §1.3, ID-51). It never renders as a statutory prohibition (G-REG-7).
    ProjectExclusion {
        basis: PremiseRef,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LawStatus {
    InForce,
    /// For example the 2026 Canadian interswitching rates.
    Interim {
        pending: DocketRef,
    },
    Vacated {
        court: String,
        date: CivilDate,
        cite: String,
        remand: RemandState,
    },
    NotYetEffective {
        effective: CivilDate,
    },
    Expired {
        date: CivilDate,
    },
    Repealed {
        date: CivilDate,
        by: DocketRef,
    },
    /// A stay is a sourced successor version, and lifting it is another (PO-REG-2).
    Stayed {
        /// The staying court or agency action.
        by: DocketRef,
        since: CivilDate,
        until: Option<CivilDate>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RemandState {
    NoRemand,
    Pending { docket: DocketRef },
    Resolved { successor: Option<LawVersionId> },
}

/// A dated step in a proceeding about one or more versions. It can open a scenario branch; it never
/// changes whether a law is operative (C-B5-04).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocketAction {
    pub id: DocketActionId,
    pub docket: DocketRef,
    pub targets: Vec<LawVersionId>,
    pub kind: DocketKind,
    pub status: DocketStatus,
    pub date: CivilDate,
    pub sources: Vec<SourceRef>,
    pub verified_on: CivilDate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum DocketKind {
    ProposedRule,
    ProposedRepeal,
    FinalRule,
    CourtReview,
    Remand,
    Application,
    ResponsiveApplication,
    PreliminaryAction,
    Determination,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DocketStatus {
    Open { comments_close: Option<CivilDate> },
    UnderReview,
    PostJudicialReview,
    Decided { date: CivilDate, outcome: String },
    Withdrawn,
}

/// Not Fixed Assets' `InstrumentKind` (§23.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum LegalInstrumentKind {
    Statute,
    Rule,
    Determination,
    Order,
    Concession,
    OperatingRule,
    /// A decree's dated transitory schedule, as its own row.
    Transitory,
    /// A registered contract's terms, scoped to its parties and roles.
    CollectiveAgreement,
    Interpretation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TextPolicy {
    PublicDomain,
    PublishedNoRedistribute,
    ModelOnly,
}

/// Whether `law` is operative on `at`, from its status and valid time alone (§26.3). It takes no docket
/// argument: an order, stay or vacatur changes operation only through a sourced successor version.
///
/// HYPOTHESIS (the plan fixes only that operation is a function of status and valid time; this table is
/// the conversion's reading, pending the Rule Book owner's review). Inside `valid`:
///
/// | status | operative on `at` |
/// |---|---|
/// | `InForce` | yes |
/// | `Interim` | yes: an interim order is operative within its effectivity |
/// | `Vacated` | no, whatever the remand |
/// | `NotYetEffective { effective }` | `at >= effective` |
/// | `Expired { date }`, `Repealed { date, .. }` | `at < date` |
/// | `Stayed { since, until }` | no on `since <= at` and (`until` is `None` or `at < until`), yes otherwise |
///
/// Outside `valid`, no. A date is read at its start, 00:00 UTC, against the half-open window. An
/// endpoint known only within a range counts only where every reading of it agrees, and `Open` counts
/// nowhere, so an uncertain window never makes a law operative. `Unbounded { witness }` is open in its
/// direction; checking the witness at an evidence cut is `resolve`'s (BD-0087.2).
pub fn operative(law: &LawVersion, at: CivilDate) -> bool {
    if !within(&law.valid, at) && !mutant_ignores_window(at) {
        return false;
    }
    match &law.status {
        LawStatus::InForce => true,
        LawStatus::Interim { .. } => !mutant_interim_not_operative(),
        LawStatus::Vacated { .. } => false,
        LawStatus::NotYetEffective { effective } => at >= *effective,
        LawStatus::Expired { date } | LawStatus::Repealed { date, .. } => at < *date,
        LawStatus::Stayed { since, until, .. } => {
            let stayed = *since <= at && (*until).is_none_or(|until| at < until);
            !stayed
        }
    }
}

/// Whether `at` certainly falls in the half-open window `[start, end)`.
fn within(valid: &ValidWindow, at: CivilDate) -> bool {
    let Ok(t) = at.start_of_day() else {
        return false;
    };
    let started = match valid.start() {
        TimeBound::Unbounded { .. } => true,
        TimeBound::Exact(start) | TimeBound::NotAfter(start) => start <= t,
        TimeBound::Between { not_after, .. } => not_after <= t,
        TimeBound::NotBefore(_) | TimeBound::Open => false,
    };
    let before_end = match valid.end() {
        TimeBound::Unbounded { .. } => true,
        TimeBound::Exact(end) | TimeBound::NotBefore(end) => t < end,
        TimeBound::Between { not_before, .. } => t < not_before,
        TimeBound::NotAfter(_) | TimeBound::Open => false,
    };
    started && before_end
}

#[cfg(not(feature = "mut-ignore-valid-window"))]
const fn mutant_ignores_window(_: CivilDate) -> bool {
    false
}

#[cfg(feature = "mut-ignore-valid-window")]
fn mutant_ignores_window(at: CivilDate) -> bool {
    eprintln!(
        "MUTANT_ACTIVATED: mut-ignore-valid-window (status read outside the valid window at {at:?})"
    );
    true
}

#[cfg(not(feature = "mut-interim-not-operative"))]
const fn mutant_interim_not_operative() -> bool {
    false
}

#[cfg(feature = "mut-interim-not-operative")]
fn mutant_interim_not_operative() -> bool {
    eprintln!(
        "MUTANT_ACTIVATED: mut-interim-not-operative (an interim order read as not operative)"
    );
    true
}
