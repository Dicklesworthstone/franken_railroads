//! Immutable content-addressed [`Claim<Q>`], [`CanonicalClaim`], authorized
//! leaf/derivation constructors, and registry-backed [`ClaimRefusal`]
//! (BD-0019.2; plan §6.2–§6.5, §7.2–§7.3, §8.2, §9.3–§9.4, §31.6).
//!
//! # Immutability (`body_immutable_supersedes_only`, BD-0019.2 test 2)
//!
//! All 22 fields of [`Claim<Q>`] are private and no `&mut` accessor exists.
//! Attempting to mutate a field directly does not compile:
//! ```compile_fail,E0616
//! use frr_claim::claim::Claim;
//! fn mutate(c: &mut Claim<i64>) {
//!     c.plane = frr_claim::scope::Plane::Record;
//! }
//! ```
//!
//! Attempting to obtain a mutable reference through an accessor also fails:
//! ```compile_fail,E0599
//! use frr_claim::claim::Claim;
//! fn mutate_via_accessor(c: &mut Claim<i64>) {
//!     let _ = c.value_mut();
//! }
//! ```
//!
//! Compiling read-only control differing only in using the immutable accessor:
//! ```
//! use frr_claim::claim::Claim;
//! fn inspect(c: &Claim<i64>) -> frr_claim::scope::Plane {
//!     c.plane()
//! }
//! let _ = inspect;
//! ```
//!
//! # Derivation cannot self-declare standing (`derive_takes_no_class_or_reality`, test 3)
//!
//! Passing `class`, `colour`, `lane`, or `reality` to [`DeriveRequest`] does
//! not compile — those fields are computed by [`Claim::derive`] from the
//! provenance closure:
//! ```compile_fail,E0560
//! use frr_claim::claim::DeriveRequest;
//! use frr_claim::scope::EvidenceClass;
//! fn bad(req: DeriveRequest<i64>) {
//!     let _ = DeriveRequest { class: EvidenceClass::Measured, ..req };
//! }
//! ```
//! ```compile_fail,E0560
//! use frr_claim::claim::DeriveRequest;
//! use frr_claim::scope::EvidenceColour;
//! fn bad(req: DeriveRequest<i64>) {
//!     let _ = DeriveRequest { colour: EvidenceColour::Estimated, ..req };
//! }
//! ```
//! ```compile_fail,E0560
//! use frr_claim::claim::DeriveRequest;
//! use frr_core::lane::LicenceLane;
//! fn bad(req: DeriveRequest<i64>) {
//!     let _ = DeriveRequest { lane: LicenceLane::Open, ..req };
//! }
//! ```
//! ```compile_fail,E0560
//! use frr_claim::claim::DeriveRequest;
//! use frr_claim::scope::Reality;
//! fn bad(req: DeriveRequest<i64>) {
//!     let _ = DeriveRequest { reality: Reality::NoClaim, ..req };
//! }
//! ```
//!
//! Compiling control using the valid [`DeriveRequest`] API (zero standing args):
//! ```
//! use frr_claim::claim::DeriveRequest;
//! fn ok(req: DeriveRequest<i64>) -> DeriveRequest<i64> {
//!     req
//! }
//! let _ = ok;
//! ```

use core::fmt;

use frr_core::digest::{Blake3, ContentHash};
use frr_core::gauge_wire::CheckReceiptRef;
use frr_core::ids::{AnchorRef, ClaimId, EvidenceCutId, UnitRef};
use frr_core::lane::{LicenceLane, Taint};
use frr_core::refusal::{self, CV6_PENDING_NOTE, RcRow, Refusal, RefusalCode, RuleRef};
use frr_core::time::{Tick, TickInterval};
use serde::{Deserialize, Serialize};

use crate::clock::ClockStamp;
use crate::encode::{put_claim_id, put_option, put_refusal_code, put_slice, put_u16, put_unit_ref};
use crate::provenance::{EvidenceRead, GuardReceiptSet, Provenance};
use crate::scope::{
    About, AccessScopeRef, Additivity, AttestationRef, Availability, CalibrationStatus,
    EvidenceClass, EvidenceColour, LicenceScope, Plane, ScopeKey, SpatialSupport,
    ValidityDomainRef,
};
use crate::uu::{UuTerm, verify_kill_epi_4};
use crate::value::{CanonicalQuantity, ClaimValue, KnowledgeState};

/// Domain tag prefixed to every canonical Claim body before BLAKE3 hashing (`OPEN-EPI-3`).
pub const CANONICAL_CLAIM_DOMAIN: &[u8] = b"frr.claim.body/v1\0";
/// Canonical schema version of the Claim body wire layout.
pub const CANONICAL_CLAIM_SCHEMA_VERSION: u16 = 1;

/// Named refusal lookup keys in `registries/refusals.toml` (BD-0019.2 & BDX-0010).
///
/// Tests assert the registry row **name** (meaning prefix) rather than hard-coding
/// conversion-proposed numbers, per ruling `CX-x3-01`.
pub const ROW_INCOMPATIBLE_QUANTITY_BASIS: &str = "Incompatible quantity basis";
pub const ROW_INVALID_SUPPORT_OPERATION: &str = "Invalid support operation";
pub const ROW_DOUBLE_COUNT: &str = "Double count";
pub const ROW_MEAN_WITHOUT_LIKE_POPULATION: &str = "Mean without a like-population denominator";
pub const ROW_DIGEST_FAILURE_CODE: u16 = 525;
pub const ROW_STALE_ANCHOR_CODE: u16 = 608;
pub const ROW_STALE_PAGE_ANCHOR_CODE: u16 = 616;
pub const ROW_UNIDENTIFIED_CODE: u16 = 201;
pub const ROW_UNSUPPORTED_SHARED_TRACK_CODE: u16 = 202;
pub const ROW_ACCESS_BOUNDARY_CODE: u16 = 302;
pub const ROW_CROSS_COMPANY_WALL_CODE: u16 = 303;
pub const ROW_LICENCE_LANE_BLOCKED_CODE: u16 = 306;
pub const ROW_QUALIFICATION_MISSING_CODE: u16 = 845;
pub const ROW_RECEIPT_SCOPE_MISMATCH_CODE: u16 = 862;
pub const ROW_WITHDRAWN_BY_KILL_CODE: u16 = 872;

/// Build a boxed registered [`Refusal`] directly from a BDX-0010 row name
/// prefix in `frr-core::refusal`'s compiled catalogue (CX-x3-03).
pub fn registered_refusal_by_name(
    row_name: &'static str,
    message: impl Into<String>,
    binding_rule: &str,
) -> Box<Refusal> {
    let row = lookup_row_by_name(row_name).expect("named refusal row must exist in catalogue");
    Box::new(build_registered_refusal(row, message, binding_rule))
}

/// Build a boxed registered [`Refusal`] directly from an active numeric code in
/// `frr-core::refusal`'s compiled catalogue.
pub fn registered_refusal_by_code(
    code: u16,
    message: impl Into<String>,
    binding_rule: &str,
) -> Box<Refusal> {
    let row = RefusalCode::from_registered(code)
        .and_then(refusal::row)
        .expect("registered refusal code must exist in catalogue");
    Box::new(build_registered_refusal(row, message, binding_rule))
}

/// Look up an active catalogue row by exact meaning prefix (e.g.
/// `"Incompatible quantity basis"` or `"Invalid support operation"`).
pub fn lookup_row_by_name(row_name: &str) -> Option<&'static RcRow> {
    refusal::all_rows()
        .iter()
        .find(|r| r.meaning.starts_with(row_name))
}

/// Build a full [`Refusal`] from an active row in `frr-core::refusal`'s compiled catalogue.
pub fn build_registered_refusal(
    row: &'static RcRow,
    message: impl Into<String>,
    binding_rule: &str,
) -> Refusal {
    let rule = RuleRef::new(binding_rule).unwrap_or_else(|_| {
        RuleRef::new("frr-claim::invariant").expect("static rule ref is non-empty")
    });
    let exit = row.exit.unwrap_or(refusal::ExitCode(3));
    Refusal {
        code: row.code,
        exit,
        family: row.family,
        retry: row.retry,
        message: message.into(),
        binding_rule: rule,
        as_of: TickInterval::new(Tick::new(0), Tick::new(0)).expect("zero-length interval valid"),
        basis: Vec::new(),
        repairs: Vec::new(),
        refs: Vec::new(),
    }
}

/// Typed refusal returned when Claim construction, derivation, or projection fails.
///
/// Uses active rows from `frr-core::refusal` for all registered codes (`RC-150`,
/// `RC-151`, `RC-201`, `RC-202`, `RC-525`, `RC-608`, `RC-616`) and explicit CV-6
/// wording (`CV6_PENDING_NOTE`) for plan-named construction failures whose row is
/// pending BD-0014 registry review. Never invents an unregistered `RC-nnn` number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaimRefusal {
    /// Refusal backed by an active row in `registries/refusals.toml`.
    Registered {
        row_name: &'static str,
        refusal: Box<Refusal>,
    },
    /// Plan-named refusal pending BD-0014 registry review (CV-6).
    PendingRegistryReview {
        detail: String,
        cv6_note: &'static str,
    },
}

impl ClaimRefusal {
    pub fn registered_by_name(
        row_name: &'static str,
        message: impl Into<String>,
        binding_rule: &str,
    ) -> Self {
        match lookup_row_by_name(row_name) {
            Some(row) => Self::Registered {
                row_name,
                refusal: Box::new(build_registered_refusal(row, message, binding_rule)),
            },
            None => Self::pending_cv6(format!(
                "{row_name}: {} (row absent from compiled catalogue)",
                message.into()
            )),
        }
    }

    pub fn registered_by_code(
        code: u16,
        row_name: &'static str,
        message: impl Into<String>,
        binding_rule: &str,
    ) -> Self {
        match RefusalCode::from_registered(code).and_then(refusal::row) {
            Some(row) => Self::Registered {
                row_name,
                refusal: Box::new(build_registered_refusal(row, message, binding_rule)),
            },
            None => Self::pending_cv6(format!(
                "RC-{code:03} ({row_name}): {} (code absent from compiled catalogue)",
                message.into()
            )),
        }
    }

    pub fn pending_cv6(detail: impl Into<String>) -> Self {
        Self::PendingRegistryReview {
            detail: detail.into(),
            cv6_note: CV6_PENDING_NOTE,
        }
    }

    /// Registry code, if backed by an active catalogue row.
    pub fn code(&self) -> Option<RefusalCode> {
        match self {
            Self::Registered { refusal, .. } => Some(refusal.code),
            Self::PendingRegistryReview { .. } => None,
        }
    }

    /// Expected catalogue row name (for `CX-x3-01` row-name assertions).
    pub fn row_name(&self) -> Option<&'static str> {
        match self {
            Self::Registered { row_name, .. } => Some(*row_name),
            Self::PendingRegistryReview { .. } => None,
        }
    }

    /// Full [`Refusal`] payload when backed by a registered row.
    pub fn refusal(&self) -> Option<&Refusal> {
        match self {
            Self::Registered { refusal, .. } => Some(refusal),
            Self::PendingRegistryReview { .. } => None,
        }
    }

    /// Catalogue row metadata when backed by a registered row.
    pub fn row(&self) -> Option<&'static RcRow> {
        self.code().and_then(refusal::row)
    }

    /// CV-6 pending wording when no registered row applies.
    pub fn cv6_note(&self) -> Option<&'static str> {
        match self {
            Self::Registered { .. } => None,
            Self::PendingRegistryReview { cv6_note, .. } => Some(*cv6_note),
        }
    }
}

impl fmt::Display for ClaimRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Registered { row_name, refusal } => {
                write!(f, "{} ({row_name}): {}", refusal.code, refusal.message)
            }
            Self::PendingRegistryReview { detail, cv6_note } => {
                write!(f, "{detail} [{cv6_note}]")
            }
        }
    }
}

impl std::error::Error for ClaimRefusal {}

/// Immutable canonical bytes paired with their content-addressed [`ClaimId`] (§8.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanonicalClaim {
    id: ClaimId,
    body: Vec<u8>,
}

impl CanonicalClaim {
    /// Hash a canonical body into its `ClaimId` and bind both immutably.
    pub fn from_body(body: Vec<u8>) -> Self {
        let digest = Blake3::hash(&body);
        Self {
            id: ClaimId::from_digest(digest),
            body,
        }
    }

    /// Verify that `self.id` matches `BLAKE3(self.body)` (`RC-525` on mismatch).
    pub fn verify_digest(&self) -> Result<(), ClaimRefusal> {
        let actual = ClaimId::from_digest(Blake3::hash(&self.body));
        if actual != self.id {
            return Err(ClaimRefusal::registered_by_code(
                ROW_DIGEST_FAILURE_CODE,
                "Digest failure",
                "CanonicalClaim id does not match BLAKE3(body)",
                "frr-claim::canonical_digest",
            ));
        }
        Ok(())
    }

    pub const fn id(&self) -> ClaimId {
        self.id
    }

    pub fn body(&self) -> &[u8] {
        &self.body
    }
}

/// Authorized source-leaf construction request for [`Claim::source_leaf`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLeafRequest<Q> {
    pub scope: ScopeKey,
    pub plane: Plane,
    pub clocks: ClockStamp,
    pub unit: UnitRef,
    pub additivity: Additivity,
    pub class: EvidenceClass,
    pub colour: EvidenceColour,
    pub knowledge: KnowledgeState,
    pub availability: Availability,
    pub value: ClaimValue<Q>,
    pub provenance: Provenance,
    pub declared_taint: Taint,
    pub access: AccessScopeRef,
    pub authority: AttestationRef,
    pub decision_facing: bool,
    pub uncertainty: Vec<UuTerm>,
    pub calibration: CalibrationStatus,
    pub checks: Vec<CheckReceiptRef>,
    pub validity_domain: ValidityDomainRef,
    pub guards: GuardReceiptSet,
    pub refusal_codes: Vec<RefusalCode>,
    pub supersedes: Option<ClaimId>,
}

/// Derivation construction request for [`Claim::derive`].
///
/// Intentionally carries **no** `class`, `colour`, `lane`, or `reality` field:
/// those standing attributes are computed from the provenance closure
/// (`derive_takes_no_class_or_reality`, BD-0019.2 test 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeriveRequest<Q> {
    pub scope: ScopeKey,
    pub plane: Plane,
    pub clocks: ClockStamp,
    pub unit: UnitRef,
    pub additivity: Additivity,
    pub knowledge: KnowledgeState,
    pub availability: Availability,
    pub value: ClaimValue<Q>,
    pub provenance: Provenance,
    pub access: AccessScopeRef,
    pub authority: AttestationRef,
    pub decision_facing: bool,
    pub uncertainty: Vec<UuTerm>,
    pub calibration: CalibrationStatus,
    pub checks: Vec<CheckReceiptRef>,
    pub validity_domain: ValidityDomainRef,
    pub guards: GuardReceiptSet,
    pub refusal_codes: Vec<RefusalCode>,
    pub supersedes: Option<ClaimId>,
    /// Optional explicit qualification receipt verified against this exact scope.
    pub scope_qualification: Option<crate::scope::QualificationRef>,
}

/// Immutable, content-addressed Gauge [`Claim<Q>`] (BD-0019.2; plan §8.2).
///
/// All 22 fields are private with read-only accessors only. Revisions never
/// mutate an existing Claim; instead they construct a new Claim carrying
/// `supersedes: Some(previous.id())`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, bound(deserialize = "Q: Ord + Deserialize<'de>"))]
pub struct Claim<Q> {
    id: ClaimId,
    scope: ScopeKey,
    plane: Plane,
    clocks: ClockStamp,
    unit: UnitRef,
    additivity: Additivity,
    class: EvidenceClass,
    colour: EvidenceColour,
    knowledge: KnowledgeState,
    availability: Availability,
    value: ClaimValue<Q>,
    provenance: Provenance,
    licence: LicenceScope,
    access: AccessScopeRef,
    authority: AttestationRef,
    uncertainty: Option<UuTerm>,
    calibration: CalibrationStatus,
    checks: Vec<CheckReceiptRef>,
    validity_domain: ValidityDomainRef,
    guards: GuardReceiptSet,
    refusal_codes: Vec<RefusalCode>,
    supersedes: Option<ClaimId>,
}

impl<Q: CanonicalQuantity> Claim<Q> {
    /// Authorized leaf constructor (`Claim::source_leaf`, BD-0019.2).
    ///
    /// Enforces:
    /// - `used_inputs ⊆ resolved_cut`;
    /// - source artifact digest integrity (`RC-525`);
    /// - anchor freshness against the resolved cut (`RC-608`);
    /// - LIC-3 taint join over `producer_access` (unproved `producer_access`
    ///   cannot earn `LicenceLane::Open`);
    /// - `About::World` colour cap (`Verified` refused via CV-6);
    /// - decision-facing exactly-one `UuTerm` rule & `KILL-EPI-4` auditability;
    /// - `Refused` claims record their code and carry no numeric payload.
    pub fn source_leaf(
        req: SourceLeafRequest<Q>,
        reader: &dyn EvidenceRead,
    ) -> Result<Self, ClaimRefusal> {
        verify_provenance_cut_and_digests(
            &req.provenance,
            req.clocks.record().committed_at(),
            reader,
        )?;
        let licence = compute_licence_scope(&req.declared_taint, &req.provenance, reader)?;
        verify_colour_cap(req.scope.estimand(), req.colour, reader)?;
        let uncertainty = verify_uu_terms(
            req.decision_facing,
            req.uncertainty,
            req.scope.support(),
            reader,
        )?;
        let refusal_codes = normalize_refusal_codes(&req.value, req.refusal_codes);

        Ok(build_canonical_claim(ClaimParts {
            scope: req.scope,
            plane: req.plane,
            clocks: req.clocks,
            unit: req.unit,
            additivity: req.additivity,
            class: req.class,
            colour: req.colour,
            knowledge: req.knowledge,
            availability: req.availability,
            value: req.value,
            provenance: req.provenance,
            licence,
            access: req.access,
            authority: req.authority,
            uncertainty,
            calibration: req.calibration,
            checks: req.checks,
            validity_domain: req.validity_domain,
            guards: req.guards,
            refusal_codes,
            supersedes: req.supersedes,
        }))
    }

    /// Derivation constructor (`Claim::derive`, BD-0019.2).
    ///
    /// Computes `class`, `colour`, and `licence` (lane + taint + attribution)
    /// from the provenance closure and `producer_access` read set. Enforces:
    /// - quantity-basis compatibility (`RC-150` "Incompatible quantity basis");
    /// - support operation admissibility (`RC-151` "Invalid support operation");
    /// - `used_inputs ⊆ resolved_cut`, digest integrity (`RC-525`), and anchor
    ///   freshness (`RC-608`);
    /// - `About::World` colour cap, decision-facing UU rule, and `KILL-EPI-4`.
    pub fn derive(
        req: DeriveRequest<Q>,
        parents: &[&Claim<Q>],
        reader: &dyn EvidenceRead,
    ) -> Result<Self, ClaimRefusal> {
        if parents.is_empty() {
            return Err(ClaimRefusal::pending_cv6(
                "Claim::derive requires at least one parent Claim",
            ));
        }
        // Verify every parent's ClaimId is referenced by provenance and check
        // parent-closure quantity basis (RC-150) and support operation (RC-151).
        verify_quantity_basis(parents, req.unit, &req.additivity)?;
        verify_support_operation(parents, req.scope.support().space(), reader)?;
        verify_provenance_cut_and_digests(
            &req.provenance,
            req.clocks.record().committed_at(),
            reader,
        )?;

        // Join taint monotonically over every parent + producer_access (LIC-3).
        let mut inherited_taint = Taint::default();
        for parent in parents {
            inherited_taint = inherited_taint.join(parent.licence.taint());
        }
        let licence = compute_licence_scope(&inherited_taint, &req.provenance, reader)?;

        // Compute evidence colour floor from parents, optionally elevated to
        // Validated only when an explicit scope qualification receipt is attached,
        // and always capped at Validated for About::World.
        let mut colour = compute_parent_colour_floor(parents);
        if let Some(qual_receipt) = req.scope_qualification {
            let validated = EvidenceColour::Validated {
                receipt: qual_receipt,
            };
            if colour.rank() < validated.rank() {
                colour = validated;
            }
        }
        if !matches!(
            reader.estimand_about(req.scope.estimand()),
            Some(About::Record | About::Rule)
        ) && matches!(colour, EvidenceColour::Verified { .. })
        {
            colour = match req.scope_qualification {
                Some(receipt) => EvidenceColour::Validated { receipt },
                None => EvidenceColour::Estimated,
            };
        }
        verify_colour_cap(req.scope.estimand(), colour, reader)?;

        let uncertainty = verify_uu_terms(
            req.decision_facing,
            req.uncertainty,
            req.scope.support(),
            reader,
        )?;
        let refusal_codes = normalize_refusal_codes(&req.value, req.refusal_codes);

        // NL-5: a required Redacted, Conflicted, Stale or Unknown parent survives into the output;
        // a non-observed parent becomes Unknown (negative evidence needs a checked coverage model,
        // which this constructor does not take).
        let availability = {
            let worst = [
                Availability::Redacted,
                Availability::Conflicted,
                Availability::Stale,
                Availability::Unknown,
            ]
            .into_iter()
            .find(|a| parents.iter().any(|p| p.availability == *a));
            match worst {
                Some(a) => a,
                None if parents
                    .iter()
                    .any(|p| p.availability == Availability::NotObservable) =>
                {
                    Availability::Unknown
                }
                None => req.availability,
            }
        };
        // NL-4: a parent's qualification never propagates; a status that only repeats a parent's
        // receipt starts over as Unearned.
        let inherited = |receipt: crate::scope::QualificationRef| {
            parents.iter().any(|p| {
                matches!(p.calibration,
                    CalibrationStatus::Qualified { receipt: r }
                    | CalibrationStatus::Suspended { receipt: r, .. } if r == receipt)
            })
        };
        let calibration = match req.calibration {
            CalibrationStatus::Qualified { receipt }
            | CalibrationStatus::Suspended { receipt, .. }
                if inherited(receipt) =>
            {
                CalibrationStatus::Unearned
            }
            other => other,
        };

        // Ensure provenance parents list is synchronized with the supplied parents.
        let expected_parent_ids: Vec<ClaimId> = parents.iter().map(|p| p.id()).collect();
        let provenance = if req.provenance.parents().is_empty() {
            Provenance::new(
                expected_parent_ids,
                req.provenance.sources().to_vec(),
                req.provenance.transformation(),
                req.provenance.cut(),
                req.provenance.used_inputs(),
                req.provenance.producer_access(),
                req.provenance.witnesses().to_vec(),
            )
        } else {
            // Every declared parent in provenance must match the supplied closure.
            for pid in &expected_parent_ids {
                if !req.provenance.parents().contains(pid) {
                    return Err(ClaimRefusal::pending_cv6(
                        "Claim::derive provenance.parents omits a supplied parent ClaimId",
                    ));
                }
            }
            req.provenance
        };

        Ok(build_canonical_claim(ClaimParts {
            scope: req.scope,
            plane: req.plane,
            clocks: req.clocks,
            unit: req.unit,
            additivity: req.additivity,
            class: EvidenceClass::Derived,
            colour,
            knowledge: req.knowledge,
            availability,
            value: req.value,
            provenance,
            licence,
            access: req.access,
            authority: req.authority,
            uncertainty,
            calibration,
            checks: req.checks,
            validity_domain: req.validity_domain,
            guards: req.guards,
            refusal_codes,
            supersedes: req.supersedes,
        }))
    }

    /// Return the immutable canonical byte representation paired with `self.id`.
    pub fn canonical(&self) -> CanonicalClaim {
        let body = self.encode_body();
        CanonicalClaim { id: self.id, body }
    }

    /// Re-encode the canonical body and verify that `self.id` matches its BLAKE3 hash.
    pub fn verify_id(&self) -> Result<(), ClaimRefusal> {
        self.canonical().verify_digest()
    }

    /// Build a typed stale-page-anchor refusal (`RC-616`, §31.6) for pagination consumers.
    pub fn stale_page_anchor_refusal(detail: impl Into<String>) -> ClaimRefusal {
        ClaimRefusal::registered_by_code(
            ROW_STALE_PAGE_ANCHOR_CODE,
            "Expired page anchor",
            detail,
            "frr-claim::page_anchor",
        )
    }

    /// Encode all 21 body fields deterministically (big-endian, length-prefixed,
    /// ISA-independent). `ClaimId` is `BLAKE3` of this exact byte vector.
    fn encode_body(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(512);
        out.extend_from_slice(CANONICAL_CLAIM_DOMAIN);
        put_u16(&mut out, CANONICAL_CLAIM_SCHEMA_VERSION);
        self.scope.encode_canonical(&mut out);
        self.plane.encode_canonical(&mut out);
        self.clocks.encode_canonical(&mut out);
        put_unit_ref(&mut out, self.unit);
        self.additivity.encode_canonical(&mut out);
        self.class.encode_canonical(&mut out);
        self.colour.encode_canonical(&mut out);
        self.knowledge.encode_canonical(&mut out);
        self.availability.encode_canonical(&mut out);
        self.value.encode_canonical(&mut out);
        self.provenance.encode_canonical(&mut out);
        self.licence.encode_canonical(&mut out);
        self.access.encode_canonical(&mut out);
        self.authority.encode_canonical(&mut out);
        put_option(&mut out, self.uncertainty.as_ref(), |o, u| {
            u.encode_canonical(o);
        });
        self.calibration.encode_canonical(&mut out);
        put_slice(&mut out, &self.checks, |o, c| {
            o.extend_from_slice(&c.to_canonical_bytes());
        });
        self.validity_domain.encode_canonical(&mut out);
        self.guards.encode_canonical(&mut out);
        put_slice(&mut out, &self.refusal_codes, |o, rc| {
            put_refusal_code(o, *rc);
        });
        put_option(&mut out, self.supersedes.as_ref(), |o, s| {
            put_claim_id(o, *s);
        });
        out
    }

    /// Produce the content-addressed [`CanonicalClaim`] (canonical bytes + `ClaimId`).
    pub fn to_canonical(&self) -> CanonicalClaim {
        CanonicalClaim::from_body(self.encode_body())
    }

    // --- Immutable read-only accessors for all 22 private fields ---

    pub const fn id(&self) -> ClaimId {
        self.id
    }

    pub const fn scope(&self) -> &ScopeKey {
        &self.scope
    }

    pub const fn plane(&self) -> Plane {
        self.plane
    }

    pub const fn clocks(&self) -> &ClockStamp {
        &self.clocks
    }

    pub const fn unit(&self) -> UnitRef {
        self.unit
    }

    pub const fn additivity(&self) -> &Additivity {
        &self.additivity
    }

    pub const fn class(&self) -> EvidenceClass {
        self.class
    }

    pub const fn colour(&self) -> EvidenceColour {
        self.colour
    }

    pub const fn knowledge(&self) -> KnowledgeState {
        self.knowledge
    }

    pub const fn availability(&self) -> Availability {
        self.availability
    }

    pub fn value(&self) -> &ClaimValue<Q> {
        &self.value
    }

    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }

    pub fn licence(&self) -> &LicenceScope {
        &self.licence
    }

    pub const fn access(&self) -> AccessScopeRef {
        self.access
    }

    pub const fn authority(&self) -> AttestationRef {
        self.authority
    }

    pub const fn uncertainty(&self) -> Option<&UuTerm> {
        self.uncertainty.as_ref()
    }

    pub const fn calibration(&self) -> CalibrationStatus {
        self.calibration
    }

    pub fn checks(&self) -> &[CheckReceiptRef] {
        &self.checks
    }

    pub const fn validity_domain(&self) -> ValidityDomainRef {
        self.validity_domain
    }

    pub fn guards(&self) -> &GuardReceiptSet {
        &self.guards
    }

    pub fn refusal_codes(&self) -> &[RefusalCode] {
        &self.refusal_codes
    }

    pub const fn supersedes(&self) -> Option<ClaimId> {
        self.supersedes
    }
}

struct ClaimParts<Q> {
    scope: ScopeKey,
    plane: Plane,
    clocks: ClockStamp,
    unit: UnitRef,
    additivity: Additivity,
    class: EvidenceClass,
    colour: EvidenceColour,
    knowledge: KnowledgeState,
    availability: Availability,
    value: ClaimValue<Q>,
    provenance: Provenance,
    licence: LicenceScope,
    access: AccessScopeRef,
    authority: AttestationRef,
    uncertainty: Option<UuTerm>,
    calibration: CalibrationStatus,
    checks: Vec<CheckReceiptRef>,
    validity_domain: ValidityDomainRef,
    guards: GuardReceiptSet,
    refusal_codes: Vec<RefusalCode>,
    supersedes: Option<ClaimId>,
}

fn build_canonical_claim<Q: CanonicalQuantity>(parts: ClaimParts<Q>) -> Claim<Q> {
    let placeholder_id = ClaimId::from_digest(ContentHash::from_bytes([0u8; 32]));
    let mut claim = Claim {
        id: placeholder_id,
        scope: parts.scope,
        plane: parts.plane,
        clocks: parts.clocks,
        unit: parts.unit,
        additivity: parts.additivity,
        class: parts.class,
        colour: parts.colour,
        knowledge: parts.knowledge,
        availability: parts.availability,
        value: parts.value,
        provenance: parts.provenance,
        licence: parts.licence,
        access: parts.access,
        authority: parts.authority,
        uncertainty: parts.uncertainty,
        calibration: parts.calibration,
        checks: parts.checks,
        validity_domain: parts.validity_domain,
        guards: parts.guards,
        refusal_codes: parts.refusal_codes,
        supersedes: parts.supersedes,
    };
    let body = claim.encode_body();
    claim.id = ClaimId::from_digest(Blake3::hash(&body));
    claim
}

fn normalize_refusal_codes<Q>(
    value: &ClaimValue<Q>,
    mut codes: Vec<RefusalCode>,
) -> Vec<RefusalCode> {
    if let ClaimValue::Refused(refusal) = value
        && !codes.contains(&refusal.code)
    {
        codes.push(refusal.code);
    }
    codes.sort();
    codes.dedup();
    codes
}

fn verify_provenance_cut_and_digests(
    provenance: &Provenance,
    claim_anchor: AnchorRef,
    reader: &dyn EvidenceRead,
) -> Result<(), ClaimRefusal> {
    // 1. Source digest integrity check (RC-525).
    for src in provenance.sources() {
        if let Some(recomputed) = reader.recomputed_source_digest(*src)
            && recomputed != src.digest()
        {
            return Err(ClaimRefusal::registered_by_code(
                ROW_DIGEST_FAILURE_CODE,
                "Digest failure",
                "recomputed source artifact digest disagrees with recorded SourceArtifactRef",
                "frr-claim::source_digest",
            ));
        }
    }

    // 2. Anchor freshness against the resolved cut (RC-608).
    if let Some((cut_anchor, cut_ts)) = reader.cut_anchor_time(provenance.cut())
        && claim_anchor != cut_anchor
        && let Some(claim_ts) = reader.anchor_time(claim_anchor)
        && claim_ts < cut_ts
    {
        return Err(ClaimRefusal::registered_by_code(
            ROW_STALE_ANCHOR_CODE,
            "Stale anchor",
            "claim anchor is older than the resolved evidence cut's anchor",
            "frr-claim::anchor_freshness",
        ));
    }

    // 3. Used inputs must be a subset of the resolved cut's eligible set.
    let Some(eligible) = reader.resolved_cut_eligible(provenance.cut()) else {
        return Err(ClaimRefusal::pending_cv6(
            "provenance.cut does not resolve to an eligible input set",
        ));
    };
    let Some(used) = reader.read_set_members(provenance.used_inputs()) else {
        return Err(ClaimRefusal::pending_cv6(
            "provenance.used_inputs does not resolve to a concrete read set",
        ));
    };
    for item in &used {
        if !eligible.contains(item) {
            return Err(ClaimRefusal::pending_cv6(
                "provenance.used_inputs contains an input outside the resolved evidence cut",
            ));
        }
    }
    Ok(())
}

fn compute_licence_scope(
    base_taint: &Taint,
    provenance: &Provenance,
    reader: &dyn EvidenceRead,
) -> Result<LicenceScope, ClaimRefusal> {
    match reader.producer_access_proof(provenance.producer_access()) {
        Some(proof) => {
            if proof.read_set() != provenance.producer_access() {
                return Err(ClaimRefusal::registered_by_code(
                    ROW_DIGEST_FAILURE_CODE,
                    "Digest failure",
                    "producer_access proof read_set disagrees with provenance.producer_access",
                    "frr-claim::producer_access_binding",
                ));
            }
            let joined = base_taint.join(proof.taint());
            Ok(LicenceScope::from_taint(joined))
        }
        None => {
            // Unproved producer_access can NEVER earn an Open or ShareAlike Claim
            // (only Private sits at the top of the confidentiality lattice; BD-0019.2 test 6).
            let base_scope = LicenceScope::from_taint(base_taint.clone());
            if base_scope.lane() != LicenceLane::Private {
                return Err(ClaimRefusal::pending_cv6(
                    "producer_access is not bound by Waybill's LIC-3 adapter; an unproved session cannot earn an Open Claim",
                ));
            }
            Ok(base_scope)
        }
    }
}

fn verify_colour_cap(
    estimand: crate::scope::EstimandRef,
    colour: EvidenceColour,
    reader: &dyn EvidenceRead,
) -> Result<(), ClaimRefusal> {
    if matches!(colour, EvidenceColour::Verified { .. })
        && !matches!(
            reader.estimand_about(estimand),
            Some(About::Record | About::Rule)
        )
    {
        return Err(ClaimRefusal::pending_cv6(
            "About::World (or unproved-About) Claims are capped at EvidenceColour::Validated and may never be constructed Verified",
        ));
    }
    Ok(())
}

fn verify_uu_terms(
    decision_facing: bool,
    terms: Vec<UuTerm>,
    decision_support: &crate::scope::Support,
    reader: &dyn EvidenceRead,
) -> Result<Option<UuTerm>, ClaimRefusal> {
    if decision_facing {
        if terms.len() != 1 {
            return Err(ClaimRefusal::pending_cv6(format!(
                "decision-facing Claim requires exactly 1 admissible UuTerm, got {}",
                terms.len()
            )));
        }
    } else if terms.len() > 1 {
        return Err(ClaimRefusal::pending_cv6(format!(
            "Claim may carry at most 1 UuTerm, got {}",
            terms.len()
        )));
    }

    let term = terms.into_iter().next();
    if let Some(ref uu) = term
        && let Some(basis) = uu.audited_basis()
    {
        let audit = reader.ref_class_audit(basis);
        verify_kill_epi_4(basis, decision_support, audit.as_ref())?;
    }
    Ok(term)
}

fn verify_quantity_basis<Q>(
    parents: &[&Claim<Q>],
    target_unit: UnitRef,
    target_additivity: &Additivity,
) -> Result<(), ClaimRefusal> {
    for parent in parents {
        if parent.unit != target_unit {
            return Err(ClaimRefusal::registered_by_name(
                ROW_INCOMPATIBLE_QUANTITY_BASIS,
                "parent Claim unit differs from target Claim unit in derivation",
                "frr-claim::quantity_basis",
            ));
        }
        if let (Additivity::Extensive { measure: p_m }, Additivity::Extensive { measure: t_m }) =
            (&parent.additivity, target_additivity)
            && p_m != t_m
        {
            return Err(ClaimRefusal::registered_by_name(
                ROW_INCOMPATIBLE_QUANTITY_BASIS,
                "parent Claim extensive measure differs from target measure in derivation",
                "frr-claim::quantity_basis",
            ));
        }
        if matches!(target_additivity, Additivity::Extensive { .. })
            && !matches!(parent.additivity, Additivity::Extensive { .. })
        {
            return Err(ClaimRefusal::registered_by_name(
                ROW_INCOMPATIBLE_QUANTITY_BASIS,
                "cannot combine non-extensive parent into an extensive aggregate",
                "frr-claim::quantity_basis",
            ));
        }
    }
    Ok(())
}

fn verify_support_operation<Q>(
    parents: &[&Claim<Q>],
    target_space: &SpatialSupport,
    reader: &dyn EvidenceRead,
) -> Result<(), ClaimRefusal> {
    let parent_spaces: Vec<SpatialSupport> =
        parents.iter().map(|p| *p.scope.support().space()).collect();
    if !reader.support_operation_admitted(&parent_spaces, target_space) {
        return Err(ClaimRefusal::registered_by_name(
            ROW_INVALID_SUPPORT_OPERATION,
            "derivation spatial support operation is not admitted by the parents' membership/overlap basis",
            "frr-claim::support_operation",
        ));
    }
    Ok(())
}

/// NL-1: the meet of the parents' colours under the partial order of [`crate::nl::colour_meet`]
/// (`Verified` and `Validated` are incomparable; their meet is `Estimated`).
fn compute_parent_colour_floor<Q>(parents: &[&Claim<Q>]) -> EvidenceColour {
    parents
        .iter()
        .map(|p| p.colour)
        .reduce(crate::nl::colour_meet)
        .unwrap_or(EvidenceColour::Unrated)
}

/// Convenience helper: compute a deterministic cut id over canonical bytes.
pub fn hash_cut_inputs(bytes: &[u8]) -> EvidenceCutId {
    EvidenceCutId::from_digest(Blake3::hash(bytes))
}
