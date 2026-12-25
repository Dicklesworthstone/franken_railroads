//! Evidence-cut resolver (`AsOf` -> `ResolvedCut` -> `EvidenceCutId`), the
//! `AsKnown` variants (`TwinRecord`, `PublicHindcast`, `Actor`), date-only
//! release eligibility, transitive cutoff enforcement, and `SourceRelease`
//! (BD-0019.3; plan §6.3, §8.6).
//!
//! Only [`resolve`] consumes an unresolved [`AsOf`]. Warm paths (`Provenance`,
//! `ClaimUse`, forecast admission) take [`EvidenceCutId`] only, so a cache hit
//! or retry can never rebuild lane, role, or eligible-input fields from
//! defaults.
//!
//! # Compile-fail proofs (BD-0019.3 test 10: `only_resolver_takes_asof`)
//!
//! Passing an [`AsOf`] where [`Provenance`] requires an [`EvidenceCutId`] must
//! fail to compile:
//!
//! ```compile_fail,E0308
//! use frr_claim::cut::{AsOf, InformationCut};
//! use frr_claim::provenance::Provenance;
//! use frr_claim::scope::ReadSetRef;
//! use frr_core::digest::ContentHash;
//! use frr_core::ids::AnchorRef;
//! use frr_core::time::UtcMillis;
//!
//! let anchor = AnchorRef::from_digest(ContentHash::from_bytes([1u8; 32]));
//! let as_of = AsOf::new(anchor, UtcMillis::new(1_700_000_000_000), InformationCut::TwinRecord, None);
//! let rs = ReadSetRef::new(ContentHash::from_bytes([2u8; 32]), 1);
//! let _ = Provenance::new(vec![], vec![], None, as_of, rs, rs, vec![]);
//! ```
//!
//! Control (differs only by resolving to [`EvidenceCutId`]):
//!
//! ```
//! use frr_claim::provenance::Provenance;
//! use frr_claim::scope::ReadSetRef;
//! use frr_core::digest::ContentHash;
//! use frr_core::ids::EvidenceCutId;
//!
//! let cut_id = EvidenceCutId::from_digest(ContentHash::from_bytes([1u8; 32]));
//! let rs = ReadSetRef::new(ContentHash::from_bytes([2u8; 32]), 1);
//! let prov = Provenance::new(vec![], vec![], None, cut_id, rs, rs, vec![]);
//! assert_eq!(prov.cut(), cut_id);
//! ```

use std::collections::BTreeSet;

use frr_core::digest::{Blake3, ContentHash};
use frr_core::ids::{AnchorRef, EvidenceCutId, PrincipalRef};
use frr_core::lane::LicenceLane;
use frr_core::time::{AvailabilityWitnessRef, Bound, Bounds, DeliveryCursor, SimCursor, UtcMillis};
use serde::{Deserialize, Serialize};

use crate::claim::{ClaimRefusal, ROW_DIGEST_FAILURE_CODE, ROW_STALE_ANCHOR_CODE};
use crate::encode::{
    put_anchor, put_availability_witness, put_delivery_cursor, put_licence_lane, put_option,
    put_principal_ref, put_sim_cursor, put_u8, put_utc_millis,
};
use crate::provenance::EvidenceRead;
use crate::scope::{ReadSetRef, RolePlanRef, VisibilityRelationRef};

pub mod actor;
pub use actor::{
    ActorEligible, DatumVisibility, ReplayTarget, VisibilityBasisView, actor_eligibility,
};

/// Domain-separation prefix for canonical [`ResolvedCut`] hashing (`OPEN-EPI-3`).
const RESOLVED_CUT_DOMAIN_V1: &[u8] = b"frr.claim.resolved_cut.v1\0";

/// Named BDX-0010 refusal row for `RC-250` (asserted by row name per `CX-x3-02`).
pub const ROW_INFORMATION_CUT_INELIGIBLE: &str = "Information cut ineligible";
/// Named BDX-0010 refusal row for `RC-251` (asserted by row name per `CX-x3-02`).
pub const ROW_HINDCAST_WITHOUT_WITNESS: &str = "Hindcast without witness";

fn refuse_cut_ineligible(msg: impl Into<String>) -> ClaimRefusal {
    ClaimRefusal::registered_by_name(
        ROW_INFORMATION_CUT_INELIGIBLE,
        msg,
        "frr-claim::cut::resolve",
    )
}

fn refuse_hindcast_no_witness(msg: impl Into<String>) -> ClaimRefusal {
    ClaimRefusal::registered_by_name(
        ROW_HINDCAST_WITHOUT_WITNESS,
        msg,
        "frr-claim::cut::hindcast",
    )
}

fn refuse_digest_mismatch(msg: impl Into<String>) -> ClaimRefusal {
    ClaimRefusal::registered_by_code(
        ROW_DIGEST_FAILURE_CODE,
        "Digest mismatch",
        msg,
        "frr-claim::cut::digest",
    )
}

fn refuse_stale_anchor(msg: impl Into<String>) -> ClaimRefusal {
    ClaimRefusal::registered_by_code(
        ROW_STALE_ANCHOR_CODE,
        "Stale belief revision",
        msg,
        "frr-claim::cut::anchor",
    )
}

/// Unresolved query-time evidence specification consumed **only** by [`resolve`]
/// (§6.3, BD-0019.3).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AsOf {
    anchor: AnchorRef,
    cutoff: UtcMillis,
    information: InformationCut,
    simulation: Option<SimCursor>,
}

impl AsOf {
    pub const fn new(
        anchor: AnchorRef,
        cutoff: UtcMillis,
        information: InformationCut,
        simulation: Option<SimCursor>,
    ) -> Self {
        Self {
            anchor,
            cutoff,
            information,
            simulation,
        }
    }

    read_field!(anchor: AnchorRef);
    read_field!(cutoff: UtcMillis);
    read_field!(information: &InformationCut);
    read_field!(simulation: Option<SimCursor>);

    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        put_anchor(out, self.anchor);
        put_utc_millis(out, self.cutoff);
        self.information.encode_canonical(out);
        put_option(out, self.simulation.as_ref(), |o, sim| {
            put_sim_cursor(o, *sim);
        });
    }
}

/// Explicit information cut of an `AsKnown` query (§6.3, BD-0019.3).
///
/// A caller cannot build an actor replay or a public hindcast from an anchor
/// and cutoff alone.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "cut_kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum InformationCut {
    /// Historical admission anchor of the twin.
    TwinRecord,
    /// Reconstructed public hindcast pinned to an archive anchor and backed by
    /// an availability witness proving public availability by the cutoff.
    /// Outputs are always flagged `reconstructed_first_known`.
    PublicHindcast {
        archive: AnchorRef,
        availability: AvailabilityWitnessRef,
    },
    /// Per-principal actor replay bound to a frozen §11 visibility relation
    /// (MF-2); `delivery` is required for `Cursor` (§27) and absent for `Dated` (§11).
    Actor {
        principal: PrincipalRef,
        visibility: VisibilityRelationRef,
        delivery: Option<DeliveryCursor>,
    },
}

impl InformationCut {
    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::TwinRecord => put_u8(out, 0),
            Self::PublicHindcast {
                archive,
                availability,
            } => {
                put_u8(out, 1);
                put_anchor(out, *archive);
                put_availability_witness(out, *availability);
            }
            Self::Actor {
                principal,
                visibility,
                delivery,
            } => {
                put_u8(out, 2);
                put_principal_ref(out, *principal);
                visibility.encode_canonical(out);
                put_option(out, delivery.as_ref(), |o, cur| {
                    put_delivery_cursor(o, *cur);
                });
            }
        }
    }
}

/// Provenance basis of first-known knowledge for a [`ResolvedCut`] (§6.3, §11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FirstKnownBasis {
    /// Historical project admission (`TwinRecord`) or delivered actor cut (`Actor`).
    AdmittedRecord,
    /// Reconstructed public availability (`PublicHindcast`); never presented as
    /// project admission history or desk delivery.
    ReconstructedFirstKnown,
}

/// Content-addressed result of resolving an [`AsOf`] against committed evidence
/// (§6.3, BD-0019.3).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolvedCut {
    as_of: AsOf,
    lane_ceiling: LicenceLane,
    roles: Option<RolePlanRef>,
    eligible: ReadSetRef,
}

impl ResolvedCut {
    read_field!(as_of: &AsOf);
    read_field!(lane_ceiling: LicenceLane);
    read_field!(roles: Option<RolePlanRef>);
    read_field!(eligible: ReadSetRef);

    /// True iff this cut is a `PublicHindcast` and its outputs must be labelled
    /// `reconstructed_first_known` (§6.3, §11, BD-0019.3 test 11).
    pub const fn reconstructed_first_known(&self) -> bool {
        matches!(
            self.as_of.information,
            InformationCut::PublicHindcast { .. }
        )
    }

    /// Distinguish `AdmittedRecord` from `ReconstructedFirstKnown`.
    pub const fn first_known_basis(&self) -> FirstKnownBasis {
        if self.reconstructed_first_known() {
            FirstKnownBasis::ReconstructedFirstKnown
        } else {
            FirstKnownBasis::AdmittedRecord
        }
    }

    /// Deterministic big-endian canonical byte encoding of this [`ResolvedCut`].
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(256);
        out.extend_from_slice(RESOLVED_CUT_DOMAIN_V1);
        #[cfg(feature = "mut-epi-cutid-omits-principal")]
        if let InformationCut::Actor { visibility, .. } = self.as_of.information() {
            eprintln!(
                "MUTANT_ACTIVATED: mut-epi-cutid-omits-principal (relation without recipient and position)"
            );
            put_anchor(&mut out, self.as_of.anchor);
            put_utc_millis(&mut out, self.as_of.cutoff);
            put_u8(&mut out, 2);
            visibility.encode_canonical(&mut out);
            put_option(&mut out, self.as_of.simulation.as_ref(), |o, s| {
                put_sim_cursor(o, *s)
            });
        } else {
            self.as_of.encode_canonical(&mut out);
        }
        #[cfg(not(feature = "mut-epi-cutid-omits-principal"))]
        self.as_of.encode_canonical(&mut out);

        #[cfg(not(feature = "mut-cutid-omits-lane"))]
        put_licence_lane(&mut out, self.lane_ceiling);
        #[cfg(feature = "mut-cutid-omits-lane")]
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-cutid-omits-lane (omitting lane_ceiling {:?} from ResolvedCut hash)",
                self.lane_ceiling
            );
        }

        #[cfg(not(feature = "mut-cutid-omits-roles"))]
        put_option(&mut out, self.roles.as_ref(), |o, role_plan| {
            role_plan.encode_canonical(o);
        });
        #[cfg(feature = "mut-cutid-omits-roles")]
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-cutid-omits-roles (omitting roles {:?} from ResolvedCut hash)",
                self.roles
            );
        }

        self.eligible.encode_canonical(&mut out);
        out
    }

    /// Verify that `expected` matches the recomputed canonical [`cut_id`],
    /// refusing with `RC-525` if the body was tampered with (BD-0019.3 test 13).
    pub fn verify_id(&self, expected: EvidenceCutId) -> Result<(), ClaimRefusal> {
        verify_resolved_cut(self, expected)
    }
}

/// Compute the content-addressed [`EvidenceCutId`] over the full canonical
/// bytes of `cut` (§6.3, BD-0019.3).
pub fn cut_id(cut: &ResolvedCut) -> EvidenceCutId {
    EvidenceCutId::from_digest(Blake3::hash(&cut.canonical_bytes()))
}

/// Verify that `cut`'s canonical content digest equals `expected`; returns
/// `RC-525` on any tamper or mismatch (BD-0019.3 test 13).
pub fn verify_resolved_cut(cut: &ResolvedCut, expected: EvidenceCutId) -> Result<(), ClaimRefusal> {
    let actual = cut_id(cut);
    if actual != expected {
        return Err(refuse_digest_mismatch(format!(
            "resolved cut digest mismatch: expected {}, recomputed {}",
            expected.digest(),
            actual.digest()
        )));
    }
    Ok(())
}

/// Eligibility of a date-only or interval-witnessed source release against an
/// explicit `cutoff` (§6.3, BD-0019.3 test 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseEligibility {
    /// Witnessed release interval ends at or before `cutoff`.
    Eligible,
    /// Witnessed release interval crosses `cutoff` (or has an unbounded upper
    /// end starting at or before `cutoff`), so availability at `cutoff` is not
    /// established.
    Unresolved,
    /// Witnessed release interval lies strictly after `cutoff`.
    Ineligible,
}

/// Evaluate whether a witnessed release interval `released` establishes public
/// availability by `cutoff` (§6.3, BD-0019.3 test 8).
///
/// Eligibility requires the witnessed release interval to **end by** `cutoff`.
/// An interval that crosses `cutoff` (e.g. `[cutoff - 1d, cutoff + 1d)`) leaves
/// eligibility [`ReleaseEligibility::Unresolved`].
pub fn release_eligibility(released: Bounds<UtcMillis>, cutoff: UtcMillis) -> ReleaseEligibility {
    let ends_by_cutoff = match released.upper() {
        Bound::Closed(hi) | Bound::Open(hi) => *hi <= cutoff,
        Bound::Unbounded => false,
    };
    if ends_by_cutoff {
        return ReleaseEligibility::Eligible;
    }

    let strictly_after_cutoff = match released.lower() {
        Bound::Closed(lo) => *lo > cutoff,
        Bound::Open(lo) => *lo >= cutoff,
        Bound::Unbounded => false,
    };
    if strictly_after_cutoff {
        ReleaseEligibility::Ineligible
    } else {
        ReleaseEligibility::Unresolved
    }
}

/// Availability witness payload resolved through [`EvidenceRead`] for
/// [`InformationCut::PublicHindcast`] (§6.3, BD-0019.3 tests 8 and 11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailabilityWitnessRecord {
    /// Archive anchor to which this availability proof is pinned.
    pub archive: AnchorRef,
    /// Witnessed upstream public release interval (e.g. a civil day for a
    /// date-only release).
    pub released: Bounds<UtcMillis>,
    /// Exact input digests proved publicly available by `released`.
    pub covered_inputs: BTreeSet<ContentHash>,
}

/// Kind of information-bearing dependency in a cut's transitive closure (§6.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DependencyKind {
    SourceBytes,
    Crosswalk,
    FittedParameter,
    LearnedFeature,
    HumanCorrection,
    RegimeInput,
    DeterministicRereader,
}

/// Single dependency in the transitive closure of an evidence cut (§6.3,
/// BD-0019.3 test 12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CutDependency {
    pub digest: ContentHash,
    pub kind: DependencyKind,
    /// When this dependency version was committed / became available.
    pub committed_at: UtcMillis,
    /// Anchor at which this dependency version was committed.
    pub committed_anchor: AnchorRef,
    /// Optional witnessed upstream release bounds (for date-only releases).
    pub release_bounds: Option<Bounds<UtcMillis>>,
}

/// Committed candidate cut materialization returned by [`EvidenceRead`] for
/// [`resolve`] to validate against cutoff, anchor freshness, hindcast witness,
/// and transitive dependency rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CutInputManifest {
    /// Anchor actually materialized by the store/archive for this query.
    pub materialized_anchor: AnchorRef,
    /// Admitted input read set for this resolved query.
    pub eligible: ReadSetRef,
    /// Transitive closure of every information-bearing dependency.
    pub dependencies: Vec<CutDependency>,
}

/// Resolve an explicit [`AsOf`] query under `lane_ceiling` and optional `roles`
/// into a content-addressed `(ResolvedCut, EvidenceCutId)` (§6.3, BD-0019.3).
///
/// This is the **only** function in `frr-claim` that consumes an unresolved
/// [`AsOf`]. Enforces:
/// - Knowledge-anchor existence (`RC-250`) and freshness (`RC-608` if the
///   materialized anchor is older than `as_of.anchor`).
/// - `PublicHindcast`: requires an admitted availability witness (`RC-251` if
///   missing or not covering the exact inputs) whose release interval ends by
///   `as_of.cutoff` (`RC-250` if unresolved or after cutoff).
/// - `Actor`: verifies principal match on `DeliveryCursor` (and generation when
///   `simulation` is set) and checks the pinned visibility relation (`RC-250`).
/// - Apply the cutoff transitively. A reconstructed public cut can use
///   late-ingested source bytes only when their exact release was witnessed
///   by the cutoff and the pinned archive contains the admission. This
///   exception never admits later corrections, crosswalks or fitted models.
pub fn resolve(
    as_of: &AsOf,
    lane_ceiling: LicenceLane,
    roles: Option<RolePlanRef>,
    evidence: &dyn EvidenceRead,
) -> Result<(ResolvedCut, EvidenceCutId), ClaimRefusal> {
    let Some(requested_anchor_time) = evidence.anchor_time(as_of.anchor) else {
        return Err(refuse_cut_ineligible(format!(
            "requested knowledge anchor {} is unknown",
            as_of.anchor.digest()
        )));
    };

    // Variant-specific prerequisites before reading dependencies.
    let mut actor = None;
    let hindcast_witness = match &as_of.information {
        InformationCut::TwinRecord => None,
        InformationCut::PublicHindcast {
            archive,
            availability,
        } => {
            if availability.digest() == ContentHash::from_bytes([0u8; 32]) {
                return Err(refuse_hindcast_no_witness(
                    "PublicHindcast carries an empty availability witness",
                ));
            }
            if evidence.anchor_time(*archive).is_none() {
                return Err(refuse_cut_ineligible(format!(
                    "PublicHindcast archive anchor {} is unknown",
                    archive.digest()
                )));
            }
            let Some(record) = evidence.availability_witness(*availability) else {
                return Err(refuse_hindcast_no_witness(format!(
                    "PublicHindcast missing availability witness {}",
                    availability.digest()
                )));
            };
            if record.archive != *archive {
                return Err(refuse_cut_ineligible(format!(
                    "availability witness archive {} disagrees with requested archive {}",
                    record.archive.digest(),
                    archive.digest()
                )));
            }
            match release_eligibility(record.released, as_of.cutoff) {
                ReleaseEligibility::Eligible => {}
                ReleaseEligibility::Unresolved => {
                    return Err(refuse_cut_ineligible(
                        "PublicHindcast witnessed release interval crosses cutoff (Unresolved)",
                    ));
                }
                ReleaseEligibility::Ineligible => {
                    return Err(refuse_cut_ineligible(
                        "PublicHindcast witnessed release interval is after cutoff",
                    ));
                }
            }
            Some(record)
        }
        InformationCut::Actor {
            principal,
            visibility,
            delivery,
        } => {
            // MF-2 (BD-0020): the principal's projected visibility basis decides eligibility before
            // any input read; no basis, or a mismatched one, is RC-250.
            let target = ReplayTarget {
                world: as_of.simulation.map(|s| s.world),
                generation: as_of
                    .simulation
                    .and_then(|s| evidence.replay_generation(s.world)),
                simulation: as_of.simulation.is_some(),
            };
            let basis = evidence.actor_visibility_basis(*principal, *visibility, *delivery);
            let eligible =
                actor_eligibility(&as_of.information, &target, basis.as_ref(), as_of.cutoff)?;
            actor = Some((*visibility, eligible));
            None
        }
    };

    let Some(manifest) = evidence.resolve_cut_inputs(as_of, lane_ceiling, roles) else {
        return Err(refuse_cut_ineligible(
            "evidence store has no eligible cut manifest for the requested AsOf/lane/roles",
        ));
    };

    let Some(materialized_anchor_time) = evidence.anchor_time(manifest.materialized_anchor) else {
        return Err(refuse_cut_ineligible(format!(
            "materialized anchor {} is unknown",
            manifest.materialized_anchor.digest()
        )));
    };

    // Anchor older than the request's knowledge anchor → RC-608 (BD-0019.3 test 13).
    if materialized_anchor_time < requested_anchor_time {
        return Err(refuse_stale_anchor(format!(
            "stale anchor: materialized anchor time {} is older than requested knowledge anchor time {}",
            materialized_anchor_time.get(),
            requested_anchor_time.get()
        )));
    }

    // Check both the eligible read set and (below) its declared closure.
    // A manifest can omit a member from the dependency list.
    if let Some(witness) = &hindcast_witness
        && !evidence
            .read_set_members(manifest.eligible)
            .is_some_and(|inputs| inputs.is_subset(&witness.covered_inputs))
    {
        return Err(refuse_hindcast_no_witness(
            "availability witness does not establish public release of the eligible read set",
        ));
    }

    // Eligibility of the cursor does not confer visibility of all the
    // dependencies in the store. Check the actual read set as well as
    // its transitive closure, without disclosing a missing datum's id.
    if let Some((relation, proof)) = actor {
        let members = evidence
            .read_set_members(manifest.eligible)
            .ok_or_else(|| refuse_cut_ineligible("missing actor read set"))?;
        let deps = manifest
            .dependencies
            .iter()
            .filter(|d| d.kind != DependencyKind::DeterministicRereader)
            .map(|d| d.digest);
        for digest in members.into_iter().chain(deps) {
            if !evidence
                .datum_visibility(relation, digest)
                .is_some_and(|d| d.datum == digest && proof.admits(&d))
            {
                return Err(refuse_cut_ineligible(
                    "dependency not visible at this delivery position",
                ));
            }
        }
    }

    // Transitive cutoff over every information-bearing dependency (BD-0019.3 test 12).
    for dep in &manifest.dependencies {
        if dep.kind == DependencyKind::DeterministicRereader {
            continue;
        }
        let archived_source = dep.kind == DependencyKind::SourceBytes
            && hindcast_witness.as_ref().is_some_and(|w| {
                dep.committed_anchor == w.archive
                    && w.covered_inputs.contains(&dep.digest)
                    && evidence
                        .anchor_time(w.archive)
                        .is_some_and(|t| dep.committed_at <= t)
            });
        if dep.committed_at > as_of.cutoff && !archived_source {
            return Err(refuse_cut_ineligible(format!(
                "dependency {:?} ({}) committed at {} exceeds cutoff {}",
                dep.kind,
                dep.digest,
                dep.committed_at.get(),
                as_of.cutoff.get()
            )));
        }
        if matches!(as_of.information, InformationCut::TwinRecord) {
            let Some(dep_anchor_time) = evidence.anchor_time(dep.committed_anchor) else {
                return Err(refuse_cut_ineligible(format!(
                    "TwinRecord dependency {:?} ({}) references unknown committed_anchor {}",
                    dep.kind,
                    dep.digest,
                    dep.committed_anchor.digest()
                )));
            };
            if dep_anchor_time > requested_anchor_time {
                return Err(refuse_cut_ineligible(format!(
                    "TwinRecord dependency {:?} ({}) committed at anchor time {} after requested anchor time {}",
                    dep.kind,
                    dep.digest,
                    dep_anchor_time.get(),
                    requested_anchor_time.get()
                )));
            }
        }
        if let Some(bounds) = dep.release_bounds
            && release_eligibility(bounds, as_of.cutoff) != ReleaseEligibility::Eligible
        {
            return Err(refuse_cut_ineligible(format!(
                "dependency {:?} ({}) release interval does not end by cutoff {}",
                dep.kind,
                dep.digest,
                as_of.cutoff.get()
            )));
        }
        if let Some(ref witness) = hindcast_witness
            && !witness.covered_inputs.contains(&dep.digest)
        {
            return Err(refuse_hindcast_no_witness(format!(
                "PublicHindcast dependency {:?} ({}) is not covered by the availability witness",
                dep.kind, dep.digest
            )));
        }
    }

    let resolved = ResolvedCut {
        as_of: as_of.clone(),
        lane_ceiling,
        roles,
        eligible: manifest.eligible,
    };
    let id = cut_id(&resolved);
    Ok((resolved, id))
}

/// Resolve the `SourceRelease` query meaning: reproduce immutable source
/// content at its exact release digest with no cutoff logic (§6.3, BD-0019.3
/// test 14).
///
/// Refuses unknown digests with `RC-250` and digest corruption with `RC-525`.
pub fn source_release(
    release: ContentHash,
    evidence: &dyn EvidenceRead,
) -> Result<ReadSetRef, ClaimRefusal> {
    if let Some(recomputed) = evidence.recomputed_release_digest(release)
        && recomputed != release
    {
        return Err(refuse_digest_mismatch(format!(
            "SourceRelease digest mismatch: expected {}, recomputed {}",
            release, recomputed
        )));
    }
    evidence
        .source_release_read_set(release)
        .ok_or_else(|| refuse_cut_ineligible(format!("unknown SourceRelease digest {}", release)))
}
