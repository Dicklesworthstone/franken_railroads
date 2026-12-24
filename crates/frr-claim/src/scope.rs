//! Reality scope, opaque versioned references, evidence classes/colours,
//! licence scope, calibration status, guarantee kinds, and `GaugeEnvelope`
//! (BD-0019.2; plan §6.2–§6.5, §7.2–§7.3, §8.2–§8.3, §8.6).
//!
//! All struct fields are private and immutable. Every `*Ref`/`*Id` is opaque
//! and versioned; `frr-claim` imports no concrete subsystem type.

use std::collections::BTreeSet;

use frr_core::digest::ContentHash;
use frr_core::ids::{ActorObjectRef, AnchorRef, ClaimId, Mode};
use frr_core::lane::{AttributionId, LicenceLane, Taint};
use frr_core::time::SimCursor;
use serde::{Deserialize, Serialize};

use crate::encode::{
    put_anchor, put_attribution_id, put_claim_id, put_hash, put_licence_lane, put_option,
    put_sim_cursor, put_slice, put_taint, put_u8, put_u32, put_u64,
};

/// Opaque versioned reference carrying a content hash and schema/object version.
///
/// Fields are private so callers cannot forge or mutate inner bytes directly.
macro_rules! versioned_ref {
    ($($(#[$meta:meta])* $name:ident),+ $(,)?) => {$(
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct $name {
            digest: ContentHash,
            version: u32,
        }

        impl $name {
            pub const fn new(digest: ContentHash, version: u32) -> Self {
                Self { digest, version }
            }

            pub const fn from_digest(digest: ContentHash) -> Self {
                Self { digest, version: 1 }
            }

            pub const fn digest(self) -> ContentHash {
                self.digest
            }

            pub const fn version(self) -> u32 {
                self.version
            }

            pub fn to_bytes(self) -> [u8; 36] {
                let mut out = [0u8; 36];
                out[..32].copy_from_slice(self.digest.as_bytes());
                out[32..].copy_from_slice(&self.version.to_be_bytes());
                out
            }

            pub fn encode_canonical(&self, out: &mut Vec<u8>) {
                put_hash(out, self.digest);
                put_u32(out, self.version);
            }
        }
    )+};
}

versioned_ref!(
    /// Versioned estimand definition, subject, and `About` target (§8.2).
    EstimandRef,
    /// Immutable input and effective-vintage manifest reference (§8.2).
    VintageRef,
    /// Target activity period reference (§8.2).
    PeriodRef,
    /// Population definition (operators, directions, coverage mask) (§8.2).
    PopulationRef,
    /// Versioned network span-set reference (§8.2).
    SpanSetVersionRef,
    /// Aggregate membership basis (county, corridor, carrier system, O-D, named yard) (§8.2).
    AggregateRef,
    /// Versioned network span reference for a point subject (§8.2).
    NetSpanVersionRef,
    /// Versioned physical asset reference (§8.2).
    AssetVersionRef,
    /// Versioned scenario object reference (§8.2).
    ScenarioObjectRef,
    /// Versioned layer object reference (§8.2).
    LayerObjectVersionRef,
    /// Extensive additive measure reference (§8.2).
    MeasureRef,
    /// Intensive reducer reference (§8.2).
    ReducerRef,
    /// Identification certificate reference (§8.2).
    IdentificationRef,
    /// Certified bound witness reference (§8.2).
    BoundWitnessRef,
    /// Prior-sensitivity analysis reference (§8.2).
    PriorSensitivityRef,
    /// Identification failure witness reference (§8.2).
    IdentificationFailureRef,
    /// Unresolved identification search reference (§8.2).
    IdentificationSearchRef,
    /// Scenario specification reference (§8.2).
    ScenarioSpecRef,
    /// Registered parametric or empirical distribution reference (§8.2).
    DistributionRef,
    /// Ensemble realization-space index reference (§8.2).
    RealizationSpaceRef,
    /// Registered discrete category code reference (§8.2).
    CategoryRef,
    /// Registered point-selection or summary projection rule reference (§8.2).
    ProjectionRuleRef,
    /// Coverage calibration receipt reference (§8.2).
    CalibrationRef,
    /// Registered §21.3 method card identifier (§8.2).
    MethodCardId,
    /// Registered statistical functional definition identifier (§8.2).
    FunctionalDefinitionId,
    /// Registered statistical assumption reference (§8.2).
    AssumptionRef,
    /// Simultaneous selection-scope reference (§8.2).
    SelectionScopeRef,
    /// Transformation recipe reference (§8.2).
    RecipeRef,
    /// Content-addressed read-set reference (`used_inputs` / `producer_access`) (§8.2).
    ReadSetRef,
    /// Provenance witness reference (§8.2).
    WitnessRef,
    /// Access-scope policy reference (§8.2).
    AccessScopeRef,
    /// Authority attestation reference (§8.2).
    AttestationRef,
    /// Validity-domain specification reference (§8.2).
    ValidityDomainRef,
    /// Independent qualification receipt reference (§7.3, §8.6).
    QualificationRef,
    /// Certified verification witness reference (§7.3, §8.6).
    VerificationRef,
    /// Envelope certificate reference (§6.5).
    CertificateRef,
    /// Registered role-plan reference (§8.2).
    RolePlanRef,
    /// Frozen forecast references (§10.2, BD-0022.1).
    ArtifactOrPrincipalRef,
    SeriesSegmentRef,
    HorizonRef,
    ForecastFamilyRef,
    ResolutionContractRef,
    ScorePlanRef,
    MonitorPlanRef,
    /// Registered source-slice reference (§8.2).
    SourceSliceRef,
    /// Registered §8.3 / `G-<AREA>-n` guard identifier (§8.6).
    GuardId,
    /// Registered guard revision reference (§8.6).
    GuardRevisionRef,
    /// Scored descriptive/pending receipt reference (§8.6, §10.5).
    ScoreReceiptRef,
    /// Aleatory variation reference (§9.3).
    VariationRef,
    /// Parametric uncertainty set reference (§9.3).
    ParameterSetRef,
    /// Structural hypothesis set reference (§9.3).
    HypothesisSetRef,
    /// Single competing explanation hypothesis reference (§9.3).
    HypothesisRef,
    /// Reference-class basis reference (§9.3, §9.4 KILL-EPI-4).
    RefClassRef,
    /// Contamination sensitivity family reference (§9.3).
    FamilyRef,
    /// Flip-margin witness resolving one D7 §24.3 `FlipBoundary` (§9.3, DR E06).
    FlipWitnessRef,
    /// Robustness irrelevance witness reference (§9.3).
    RobustnessRef,
    /// Registered investigation owner reference (§9.3).
    OwnerRef,
    /// Registered candidate probe reference (§9.3, GB-EPI-4).
    ProbeRef,
    /// Registered investigation disposition reference (§9.3).
    DispositionRef,
    /// Frozen §11 per-principal visibility relation reference (MF-2, §6.3, BD-0019.3).
    VisibilityRelationRef,
    /// Recorded historical `UseAssessment` reference (§8.2, BD-0019.4).
    AssessmentRef,
    /// Trusted `CurrentUseView` reference (§8.2, §8.6, BD-0019.4).
    CurrentUseViewRef,
    /// Principal-specific projection/redaction policy reference (§8.2, BD-0019.4).
    RedactionRef,
    /// Qualification monitor & ledger state reference (§8.2, BD-0019.4).
    QualificationStateRef,
    /// Committed §29 grants & §11 licence-position revision reference (ID-50, §8.6, BD-0019.4).
    PermissionRevisionRef,
    /// Monotonic §10 qualification-ledger position reference (`version` carries commit sequence; §8.6, BD-0019.4).
    LedgerPositionRef,
    /// Check receipt producer / execution-receipt reference (§8.3, §40.2, BD-0019.4).
    ProducerRef,
    /// Check evaluation-scope reference (§8.3, §40.2, BD-0019.4).
    EvaluationScopeRef,
    /// Check verdict reference (§8.3, §40.2, BD-0019.4).
    VerdictRef,
    /// Reporting-population movement/equipment eligibility rule reference (§10.2, BD-0019.4).
    EligibilityRuleRef,
    /// Reporting-population visit start/end event-kind rule reference (§10.2, BD-0019.4).
    EventRuleRef,
    /// Reporting-population exclusion rule reference (§10.2, BD-0019.4).
    ExclusionRuleRef,
    /// Reporting-population deduplication-key definition reference (§10.2, BD-0019.4).
    DedupKeyRef,
    /// Publisher-declared component reference for containment checks (§10.2, BD-0019.4).
    ComponentRef,
);

// `Mode` has its single home in `frr_core::ids` (CV-14); re-exported from `scope`.
pub use frr_core::ids::Mode as EnvelopeMode;

/// What a claim's estimand is about (§7.3, §8.2).
///
/// Claims with [`About::World`] are capped at [`EvidenceColour::Validated`] and
/// may never be constructed [`EvidenceColour::Verified`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum About {
    Record,
    Rule,
    World,
}

impl About {
    pub fn encode_canonical(self, out: &mut Vec<u8>) {
        put_u8(
            out,
            match self {
                Self::Record => 0,
                Self::Rule => 1,
                Self::World => 2,
            },
        );
    }
}

/// Railroad model architectural layer (§6.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RailLayer {
    Physical,
    Rights,
    Service,
    Traffic,
    Commercial,
}

/// Epistemic plane of a claim (§6.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Plane {
    Truth,
    Belief,
    Actor,
    Record,
}

impl Plane {
    pub(crate) fn encode_canonical(self, out: &mut Vec<u8>) {
        put_u8(
            out,
            match self {
                Self::Truth => 0,
                Self::Belief => 1,
                Self::Actor => 2,
                Self::Record => 3,
            },
        );
    }
}

/// Origin class of evidence supporting a claim (§7.2, §8.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceClass {
    Measured,
    Reported,
    Derived,
    Estimated,
    Imputed,
    Synthetic,
    Assumed,
    Elicited,
    Assertion,
}

impl EvidenceClass {
    pub(crate) fn encode_canonical(self, out: &mut Vec<u8>) {
        put_u8(
            out,
            match self {
                Self::Measured => 0,
                Self::Reported => 1,
                Self::Derived => 2,
                Self::Estimated => 3,
                Self::Imputed => 4,
                Self::Synthetic => 5,
                Self::Assumed => 6,
                Self::Elicited => 7,
                Self::Assertion => 8,
            },
        );
    }
}

/// Discipline role of a data slice in a role plan (§8.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceRole {
    Calibrate,
    Validate,
    Monitor,
}

impl EvidenceRole {
    pub(crate) fn encode_canonical(self, out: &mut Vec<u8>) {
        put_u8(
            out,
            match self {
                Self::Calibrate => 0,
                Self::Validate => 1,
                Self::Monitor => 2,
            },
        );
    }
}

/// Binding of a claim to its evidence role plan and source slice (§8.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum RoleBinding {
    Assigned {
        role: EvidenceRole,
        plan: RolePlanRef,
        slice: SourceSliceRef,
    },
    NotEvidenceForFitOrScore,
}

impl RoleBinding {
    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::Assigned { role, plan, slice } => {
                put_u8(out, 0);
                role.encode_canonical(out);
                plan.encode_canonical(out);
                slice.encode_canonical(out);
            }
            Self::NotEvidenceForFitOrScore => put_u8(out, 1),
        }
    }
}

/// Opaque subject identifier for a point claim (§6.2, §8.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "ref", rename_all = "snake_case")]
pub enum SubjectRef {
    Network(NetSpanVersionRef),
    Asset(AssetVersionRef),
    Scenario(ScenarioObjectRef),
    ActorAlias(ActorObjectRef),
    Object(LayerObjectVersionRef),
    Aggregate(AggregateRef),
}

impl SubjectRef {
    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::Network(r) => {
                put_u8(out, 0);
                r.encode_canonical(out);
            }
            Self::Asset(r) => {
                put_u8(out, 1);
                r.encode_canonical(out);
            }
            Self::Scenario(r) => {
                put_u8(out, 2);
                r.encode_canonical(out);
            }
            Self::ActorAlias(r) => {
                put_u8(out, 3);
                out.extend_from_slice(&r.to_bytes());
            }
            Self::Object(r) => {
                put_u8(out, 4);
                r.encode_canonical(out);
            }
            Self::Aggregate(r) => {
                put_u8(out, 5);
                r.encode_canonical(out);
            }
        }
    }
}

/// Spatial support of an estimand (§8.2; Rule-36 shared-vocabulary home `frr-claim`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "ref", rename_all = "snake_case")]
pub enum SpatialSupport {
    Point(SubjectRef),
    Spans(SpanSetVersionRef),
    Aggregate(AggregateRef),
}

impl SpatialSupport {
    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::Point(s) => {
                put_u8(out, 0);
                s.encode_canonical(out);
            }
            Self::Spans(r) => {
                put_u8(out, 1);
                r.encode_canonical(out);
            }
            Self::Aggregate(r) => {
                put_u8(out, 2);
                r.encode_canonical(out);
            }
        }
    }
}

/// Full support (space × target period × population) of an estimand (§8.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Support {
    space: SpatialSupport,
    target_period: PeriodRef,
    population: PopulationRef,
}

impl Support {
    pub const fn new(
        space: SpatialSupport,
        target_period: PeriodRef,
        population: PopulationRef,
    ) -> Self {
        Self {
            space,
            target_period,
            population,
        }
    }

    pub const fn space(&self) -> &SpatialSupport {
        &self.space
    }

    pub const fn target_period(&self) -> PeriodRef {
        self.target_period
    }

    pub const fn population(&self) -> PopulationRef {
        self.population
    }

    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        self.space.encode_canonical(out);
        self.target_period.encode_canonical(out);
        self.population.encode_canonical(out);
    }
}

/// Reality qualification key: `estimand × support × vintage × role` (CF-05, §8.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScopeKey {
    estimand: EstimandRef,
    support: Support,
    vintage: VintageRef,
    role: RoleBinding,
}

impl ScopeKey {
    pub const fn new(
        estimand: EstimandRef,
        support: Support,
        vintage: VintageRef,
        role: RoleBinding,
    ) -> Self {
        Self {
            estimand,
            support,
            vintage,
            role,
        }
    }

    pub const fn estimand(&self) -> EstimandRef {
        self.estimand
    }

    pub const fn support(&self) -> &Support {
        &self.support
    }

    pub const fn vintage(&self) -> VintageRef {
        self.vintage
    }

    pub const fn role(&self) -> &RoleBinding {
        &self.role
    }

    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        self.estimand.encode_canonical(out);
        self.support.encode_canonical(out);
        self.vintage.encode_canonical(out);
        self.role.encode_canonical(out);
    }
}

/// Aggregation law of a claim quantity (§8.2; Rule-36 shared-vocabulary home `frr-claim`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Additivity {
    Extensive { measure: MeasureRef },
    Intensive { reducer: ReducerRef },
    Categorical,
    NonAdditive,
}

impl Additivity {
    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::Extensive { measure } => {
                put_u8(out, 0);
                measure.encode_canonical(out);
            }
            Self::Intensive { reducer } => {
                put_u8(out, 1);
                reducer.encode_canonical(out);
            }
            Self::Categorical => put_u8(out, 2),
            Self::NonAdditive => put_u8(out, 3),
        }
    }
}

/// The single workspace definition of `EvidenceColour` (§7.3, §8.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum EvidenceColour {
    Verified { witness: VerificationRef },
    Validated { receipt: QualificationRef },
    Estimated,
    Unrated,
}

impl EvidenceColour {
    /// Rank for monotone provenance floor computation (higher = stronger standing).
    pub(crate) const fn rank(self) -> u8 {
        match self {
            Self::Unrated => 0,
            Self::Estimated => 1,
            Self::Validated { .. } => 2,
            Self::Verified { .. } => 3,
        }
    }

    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::Verified { witness } => {
                put_u8(out, 0);
                witness.encode_canonical(out);
            }
            Self::Validated { receipt } => {
                put_u8(out, 1);
                receipt.encode_canonical(out);
            }
            Self::Estimated => put_u8(out, 2),
            Self::Unrated => put_u8(out, 3),
        }
    }
}

/// Issuance-time availability status of a claim (§7.3, §8.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    Current,
    Unknown,
    Conflicted,
    Stale,
    NotObservable,
    Redacted,
    NotApplicable,
}

impl Availability {
    pub(crate) fn encode_canonical(self, out: &mut Vec<u8>) {
        put_u8(
            out,
            match self {
                Self::Current => 0,
                Self::Unknown => 1,
                Self::Conflicted => 2,
                Self::Stale => 3,
                Self::NotObservable => 4,
                Self::Redacted => 5,
                Self::NotApplicable => 6,
            },
        );
    }
}

/// Issuance-time calibration standing of a claim (§8.6, §10.4–§10.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CalibrationStatus {
    Unearned,
    Descriptive {
        scores: ScoreReceiptRef,
    },
    PendingConfirmation {
        enrolled: ScoreReceiptRef,
    },
    Qualified {
        receipt: QualificationRef,
    },
    Suspended {
        receipt: QualificationRef,
        alarm: ClaimId,
    },
}

impl CalibrationStatus {
    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::Unearned => put_u8(out, 0),
            Self::Descriptive { scores } => {
                put_u8(out, 1);
                scores.encode_canonical(out);
            }
            Self::PendingConfirmation { enrolled } => {
                put_u8(out, 2);
                enrolled.encode_canonical(out);
            }
            Self::Qualified { receipt } => {
                put_u8(out, 3);
                receipt.encode_canonical(out);
            }
            Self::Suspended { receipt, alarm } => {
                put_u8(out, 4);
                receipt.encode_canonical(out);
                put_claim_id(out, *alarm);
            }
        }
    }
}

/// Scoped outward reality standing; defaults to [`Reality::NoClaim`] (CF-05, §6.5).
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Reality {
    #[default]
    NoClaim,
    Calibrated {
        scope: Box<ScopeKey>,
        evidence_ref: QualificationRef,
    },
}

impl Reality {
    pub fn calibrated(scope: ScopeKey, evidence_ref: QualificationRef) -> Self {
        Self::Calibrated {
            scope: Box::new(scope),
            evidence_ref,
        }
    }

    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::NoClaim => put_u8(out, 0),
            Self::Calibrated {
                scope,
                evidence_ref,
            } => {
                put_u8(out, 1);
                scope.encode_canonical(out);
                evidence_ref.encode_canonical(out);
            }
        }
    }
}

/// Epistemic half of an outward response envelope (§6.5).
///
/// Cab composes the §29 effect half externally; `frr-claim` never imports
/// `frr-authz` (§35.2 allows `frr-authz -> frr-claim` only).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GaugeEnvelope {
    mode: Mode,
    anchor: AnchorRef,
    simulation: Option<SimCursor>,
    claims: Vec<ClaimId>,
    #[serde(deserialize_with = "unqualified_wire")]
    reality: Reality,
    certificate: Option<CertificateRef>,
}

// A wire record cannot vouch for its own qualification. Only a local
// assessment against the selected ledger may raise the outward standing.
fn unqualified_wire<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Reality, D::Error> {
    match Reality::deserialize(d)? {
        Reality::NoClaim => Ok(Reality::NoClaim),
        Reality::Calibrated { .. } => Err(serde::de::Error::custom(
            "reassess qualification at the pinned ledger",
        )),
    }
}

impl GaugeEnvelope {
    /// Construct a `GaugeEnvelope` whose outward reality defaults to [`Reality::NoClaim`].
    pub fn new(
        mode: Mode,
        anchor: AnchorRef,
        simulation: Option<SimCursor>,
        claims: Vec<ClaimId>,
        certificate: Option<CertificateRef>,
    ) -> Self {
        Self {
            mode,
            anchor,
            simulation,
            claims,
            reality: Reality::NoClaim,
            certificate,
        }
    }

    /// Compute the standing of this exact claim set at the selected cut.
    /// A mismatched anchor or simulation cannot borrow another cut's proof.
    pub fn assessed(
        mut self,
        aggregate: Option<ClaimId>,
        at: &crate::ClaimUse,
        evidence: &dyn crate::EvidenceRead,
    ) -> Self {
        self.reality = match evidence.resolved_cut(at.cut()) {
            Ok(cut)
                if cut.verify_id(at.cut()).is_ok()
                    && cut.as_of().anchor() == self.anchor
                    && cut.as_of().simulation() == self.simulation
                    && self.mode != Mode::Sim =>
            {
                crate::reality_of(&self.claims, aggregate, at, evidence)
            }
            _ => Reality::NoClaim,
        };
        self
    }

    #[cfg(feature = "mut-epi-reality-settable")]
    pub fn set_reality(&mut self, reality: Reality) {
        eprintln!("MUTANT_ACTIVATED: mut-epi-reality-settable (unverified standing)");
        self.reality = reality;
    }

    // The worked-example negative deliberately forges a synthetic KPI.
    #[cfg(feature = "mut-wc-kpi-calibrated")]
    pub fn with_reality(
        mode: Mode,
        anchor: AnchorRef,
        simulation: Option<SimCursor>,
        claims: Vec<ClaimId>,
        reality: Reality,
        certificate: Option<CertificateRef>,
    ) -> Self {
        Self {
            mode,
            anchor,
            simulation,
            claims,
            reality,
            certificate,
        }
    }

    pub const fn mode(&self) -> Mode {
        self.mode
    }

    pub const fn anchor(&self) -> AnchorRef {
        self.anchor
    }

    pub const fn simulation(&self) -> Option<SimCursor> {
        self.simulation
    }

    pub fn claims(&self) -> &[ClaimId] {
        &self.claims
    }

    pub const fn reality(&self) -> &Reality {
        &self.reality
    }

    pub const fn certificate(&self) -> Option<CertificateRef> {
        self.certificate
    }

    pub fn to_canonical_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        put_u8(&mut out, self.mode.tag());
        put_anchor(&mut out, self.anchor);
        put_option(&mut out, self.simulation.as_ref(), |o, s| {
            put_sim_cursor(o, *s);
        });
        put_slice(&mut out, &self.claims, |o, c| put_claim_id(o, *c));
        self.reality.encode_canonical(&mut out);
        put_option(&mut out, self.certificate.as_ref(), |o, c| {
            c.encode_canonical(o);
        });
        out
    }
}

/// Guarantee kind vocabulary (§8.3; Rule-36 shared-vocabulary home `frr-claim`).
///
/// Derivation rules belong to BD-0069; BD-0019.2 owns the single type home.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuaranteeKind {
    ExactIdentity,
    DeterministicEnclosure,
    StatisticalCoverage,
    EmpiricalValidation,
    ModelConditional,
    PolicyBound,
}

/// Canonical, deterministically ordered set of attribution obligations (§8.2, §11.3).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AttributionSet {
    obligations: BTreeSet<AttributionId>,
}

impl AttributionSet {
    pub fn new(obligations: BTreeSet<AttributionId>) -> Self {
        Self { obligations }
    }

    pub fn obligations(&self) -> &BTreeSet<AttributionId> {
        &self.obligations
    }

    pub fn is_empty(&self) -> bool {
        self.obligations.is_empty()
    }

    pub fn len(&self) -> usize {
        self.obligations.len()
    }

    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        put_u64(out, self.obligations.len() as u64);
        for attr in &self.obligations {
            put_attribution_id(out, *attr);
        }
    }
}

/// Licence lane, monotone taint, and attribution obligations carried by a Claim (§8.2, §11.3).
///
/// `lane` and `attribution` are always derived directly from `taint` so the
/// outward lane can never contradict the underlying taint lattice (enforced on
/// both construction and deserialization).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LicenceScope {
    lane: LicenceLane,
    taint: Taint,
    attribution: AttributionSet,
}

impl<'de> Deserialize<'de> for LicenceScope {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct LicenceScopeWire {
            lane: LicenceLane,
            taint: Taint,
            attribution: AttributionSet,
        }
        let wire = LicenceScopeWire::deserialize(deserializer)?;
        if wire.lane != wire.taint.lane() {
            return Err(serde::de::Error::custom(
                "LicenceScope.lane disagrees with taint.lane()",
            ));
        }
        if wire.attribution.obligations() != wire.taint.attribution() {
            return Err(serde::de::Error::custom(
                "LicenceScope.attribution disagrees with taint.attribution()",
            ));
        }
        Ok(Self {
            lane: wire.lane,
            taint: wire.taint,
            attribution: wire.attribution,
        })
    }
}

impl LicenceScope {
    pub fn from_taint(taint: Taint) -> Self {
        let lane = taint.lane();
        let attribution = AttributionSet::new(taint.attribution().clone());
        Self {
            lane,
            taint,
            attribution,
        }
    }

    pub fn join(&self, other: &Self) -> Self {
        Self::from_taint(self.taint.join(&other.taint))
    }

    pub const fn lane(&self) -> LicenceLane {
        self.lane
    }

    pub fn taint(&self) -> &Taint {
        &self.taint
    }

    pub fn attribution(&self) -> &AttributionSet {
        &self.attribution
    }

    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        put_licence_lane(out, self.lane);
        put_taint(out, &self.taint);
        self.attribution.encode_canonical(out);
    }
}
