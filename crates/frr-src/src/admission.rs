//! Admission (BD-0025.2; plan §11.4 steps 5–6): the immutable `AdmissionReceipt` that binds an
//! interpretation to its checks, read policy, anchor and origin; release-set manifests; origin
//! eligibility (PO-GEN-3, NL-9); and the read gate (PO-SRC-11).
//!
//! `OriginBinding` is set by the importer's scoped capability, never by the parser. Origin is resolved
//! before eligibility: a `Synthetic` origin is refused by real-default heads, real Calibrate and Validate
//! cuts and real Monitor resolution even when its `TableDigest` equals a real capture's (RC-254,
//! conversion-proposed by BDX-0010). No consumer reads a snapshot without an admission for its use, and
//! staged material is never readable.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::digest::ContentHash;
use frr_core::key::SnapshotId;
use frr_core::lane::{SchemaVersion, SyntheticReport};
use frr_core::refusal::RefusalCode;
use frr_core::time::witness::RecordStamp;
use frr_store::object::{BlobRef, BlobStore};

use crate::check::{CompletenessVerdict, DriftKind, DriftVerdict, ReaderRunRef};
use crate::custody::{Enc, Interpretation, InterpretationId, Snapshot};
use crate::layout::STAGING_DIR;
use crate::parse::{ParseRefusal, Parser};
use crate::types::Role;

macro_rules! hash_ref {
    ($($(#[$m:meta])* $name:ident),*) => {$(
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub ContentHash);
    )*};
}
hash_ref!(
    /// The digest of an admission receipt.
    AdmissionId,
    /// Content hash of a `ReleaseSetManifest`.
    ReleaseSetId,
    /// The registered member roles, keys and joint-cut evidence a consumer requires.
    ReleaseSetContractRef,
    /// Coherent { publisher evidence } | StructuralOnly | Mixed.
    CoherenceReceiptRef,
    /// Content hash of the versioned enrolled-reader roster of one default scope.
    ReaderRosterVersion,
    /// The read policy an admission was committed under.
    ReadPolicyRef
);

pub use frr_core::lane::{RendererVersion, SealedRunNamespace, SyntheticOrigin};

/// Synthetic admission is only available to the importer for this world,
/// renderer and sealed run. The trusted composition root supplies the scope
/// from the episode registration, independently of the offered report.
pub struct SyntheticImport {
    expected: SyntheticOrigin,
    schema: SchemaVersion,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportError {
    WrongScope,
    WrongSnapshot,
    Parse(ParseRefusal),
    WrongInterpretation,
    Admission(AdmissionError),
}

/// Confine a normal parser to the exact bytes being admitted.
struct ReportBlob(BlobRef, Vec<u8>);

impl BlobStore for ReportBlob {
    fn read(&self, blob: &BlobRef) -> Option<Vec<u8>> {
        (*blob == self.0).then(|| self.1.clone())
    }
}

impl SyntheticImport {
    pub fn new(expected: SyntheticOrigin, schema: SchemaVersion) -> Self {
        Self { expected, schema }
    }

    pub fn admit<P: Parser>(
        &self,
        report: &dyn SyntheticReport,
        snapshot: &Snapshot,
        parser: &P,
        mut parts: AdmissionParts,
    ) -> Result<(AdmissionReceipt, Interpretation), ImportError> {
        if report.origin() != self.expected
            || report.schema() != &self.schema
            || parser.source() != self.schema.source
        {
            return Err(ImportError::WrongScope);
        }
        let bytes = report.payload();
        let raw = BlobRef::for_bytes(&bytes);
        let manifest = snapshot.manifest();
        if manifest.raw != [raw]
            || manifest.source != self.schema.source
            || manifest.schema != self.schema
            || manifest.lane != report.reads().lane()
        {
            return Err(ImportError::WrongSnapshot);
        }
        let table = parser
            .parse(snapshot, &ReportBlob(raw, bytes))
            .map_err(ImportError::Parse)?;
        if !table.verify() {
            return Err(ImportError::WrongInterpretation);
        }
        let interpretation = Interpretation {
            snapshot: snapshot.id(),
            parser: parser.version(),
            schema: self.schema.clone(),
            canonical: table.digest,
        };
        if interpretation.id() != parts.interpretation {
            return Err(ImportError::WrongInterpretation);
        }
        // The origin in a proposed set of checks is never authoritative.
        parts.origin = OriginBinding::Synthetic(self.expected);
        let receipt = AdmissionReceipt::admit(parts).map_err(ImportError::Admission)?;
        Ok((receipt, interpretation))
    }
}

/// Set by the importer's scoped capability, never by the parser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OriginBinding {
    Real { custody: SnapshotId },
    Synthetic(SyntheticOrigin),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdmissionError {
    /// The drift verdict lacks these kinds.
    DriftKindsMissing(Vec<DriftKind>),
}

/// The immutable admission of one interpretation for a set of uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmissionReceipt {
    interpretation: InterpretationId,
    drift: DriftVerdict,
    completeness: CompletenessVerdict,
    frozen_readers: Vec<ReaderRunRef>,
    roster: ReaderRosterVersion,
    read_policy: ReadPolicyRef,
    anchor: RecordStamp,
    origin: OriginBinding,
    prev: Option<AdmissionId>,
    /// The use scopes the read policy admits (HYPOTHESIS field: the plan's read policy is a reference).
    uses: BTreeSet<String>,
}

/// Everything an admission is built from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmissionParts {
    pub interpretation: InterpretationId,
    pub drift: DriftVerdict,
    pub completeness: CompletenessVerdict,
    pub frozen_readers: Vec<ReaderRunRef>,
    pub roster: ReaderRosterVersion,
    pub read_policy: ReadPolicyRef,
    pub anchor: RecordStamp,
    pub origin: OriginBinding,
    pub prev: Option<AdmissionId>,
    pub uses: BTreeSet<String>,
}

impl AdmissionReceipt {
    /// Admit: the drift verdict must hold all eight kinds.
    pub fn admit(p: AdmissionParts) -> Result<Self, AdmissionError> {
        p.drift
            .validate()
            .map_err(AdmissionError::DriftKindsMissing)?;
        Ok(Self {
            interpretation: p.interpretation,
            drift: p.drift,
            completeness: p.completeness,
            frozen_readers: p.frozen_readers,
            roster: p.roster,
            read_policy: p.read_policy,
            anchor: p.anchor,
            origin: p.origin,
            prev: p.prev,
            uses: p.uses,
        })
    }

    pub const fn interpretation(&self) -> InterpretationId {
        self.interpretation
    }

    pub const fn origin(&self) -> OriginBinding {
        self.origin
    }

    pub const fn anchor(&self) -> RecordStamp {
        self.anchor
    }

    pub fn admits_use(&self, use_scope: &str) -> bool {
        self.uses.contains(use_scope)
    }

    pub(crate) fn permits(
        &self,
        i: &Interpretation,
        snapshot: SnapshotId,
        use_scope: &str,
        target: ReadTarget,
    ) -> bool {
        // Real custody binds exactly one acquisition even if another parses identically.
        let custody_matches = match self.origin {
            OriginBinding::Real { custody } => custody == snapshot,
            OriginBinding::Synthetic(_) => true,
        };
        eligible(self, target).is_ok()
            && custody_matches
            && i.snapshot == snapshot
            && self.interpretation == i.id()
            && self.admits_use(use_scope)
    }

    pub const fn prev(&self) -> Option<AdmissionId> {
        self.prev
    }

    /// The admission's identity: every field, so two admissions that differ in any check, reader run,
    /// anchor or origin never share an id (release sets name members by this id).
    pub fn id(&self) -> AdmissionId {
        AdmissionId(ContentHash::hash(&self.canonical_bytes()))
    }

    /// Exact preimage of the admission ID for immutable storage. This
    /// includes custody and reader evidence and belongs to the authority
    /// store. Consumer reads still go through [`ReadGate`].
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut e = Enc(Vec::new());
        e.str("frr.src.admission/2");
        e.bytes(self.interpretation.0.as_bytes());
        self.drift.encode(&mut e);
        self.completeness.encode(&mut e);
        e.seq(self.frozen_readers.iter(), |e, r| r.encode(e));
        e.bytes(self.roster.0.as_bytes());
        e.bytes(self.read_policy.0.as_bytes());
        e.bytes(&self.anchor.to_bytes());
        match self.origin {
            OriginBinding::Real { custody } => {
                e.tag(0);
                e.bytes(&custody.0.0);
            }
            OriginBinding::Synthetic(s) => {
                e.tag(1);
                e.bytes(s.world.as_bytes());
                e.bytes(s.renderer.0.as_bytes());
                e.bytes(s.run_namespace.0.as_bytes());
            }
        }
        e.opt(self.prev, |e, p| e.bytes(p.0.as_bytes()));
        e.seq(self.uses.iter(), |e, u| e.str(u));
        e.0
    }
}

/// Where an admission is offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadTarget {
    /// The real default release-set head.
    RealDefaultHead,
    /// A real evidence cut in a fit or confirmation role.
    RealCut(Role),
    /// Real Monitor resolution.
    RealMonitor,
    /// A synthetic study in its own sealed namespace.
    Synthetic(SealedRunNamespace),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EligibilityError {
    /// RC-254 "Synthetic offered as real".
    SyntheticOfferedAsReal { code: Option<RefusalCode> },
    /// A real origin offered to a synthetic namespace, or a synthetic one to another namespace.
    WrongNamespace,
}

/// RC-254, the conversion-proposed "Synthetic offered as real" row.
pub const RC_SYNTHETIC_AS_REAL: u16 = 254;

/// Origin first: a synthetic admission is never eligible for a real target, whatever its table digest.
pub fn eligible(adm: &AdmissionReceipt, target: ReadTarget) -> Result<(), EligibilityError> {
    match (adm.origin, target) {
        (
            OriginBinding::Synthetic(_),
            ReadTarget::RealDefaultHead | ReadTarget::RealCut(_) | ReadTarget::RealMonitor,
        ) => Err(EligibilityError::SyntheticOfferedAsReal {
            code: RefusalCode::from_registered(RC_SYNTHETIC_AS_REAL),
        }),
        (OriginBinding::Synthetic(s), ReadTarget::Synthetic(ns)) if s.run_namespace != ns => {
            Err(EligibilityError::WrongNamespace)
        }
        (OriginBinding::Real { .. }, ReadTarget::Synthetic(_)) => {
            Err(EligibilityError::WrongNamespace)
        }
        _ => Ok(()),
    }
}

/// Why a read is refused (PO-SRC-11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadRefusal {
    /// `store/staging/` is never readable by consumers.
    Staging,
    /// No admission of this snapshot admits the requested use.
    NoAdmission {
        snapshot: SnapshotId,
        use_scope: String,
    },
}

/// The consumer read gate over the admissions and the interpretations they bind.
#[derive(Debug, Clone, Default)]
pub struct ReadGate {
    admissions: Vec<(AdmissionReceipt, Interpretation)>,
}

impl ReadGate {
    pub(crate) fn revisions(&self) -> &[(AdmissionReceipt, Interpretation)] {
        &self.admissions
    }

    pub fn add(&mut self, adm: AdmissionReceipt, interp: Interpretation) {
        self.admissions.push((adm, interp));
    }

    /// An unscoped consumer read is a real-data read. Synthetic consumers
    /// must name their sealed namespace explicitly via `read_for`.
    pub fn read(
        &self,
        path: &str,
        snapshot: SnapshotId,
        use_scope: &str,
    ) -> Result<&AdmissionReceipt, ReadRefusal> {
        self.read_for(path, snapshot, use_scope, ReadTarget::RealDefaultHead)
    }

    /// Apply the origin check during selection. A synthetic row with the
    /// same interpretation must neither authorize nor shadow a real one.
    pub fn read_for(
        &self,
        path: &str,
        snapshot: SnapshotId,
        use_scope: &str,
        target: ReadTarget,
    ) -> Result<&AdmissionReceipt, ReadRefusal> {
        self.select(path, snapshot, use_scope, target, None)
    }

    /// Resolve a named real release-set member. Several admissions may
    /// permit the same use of one snapshot, even of one interpretation.
    /// A sibling receipt is neither a substitute nor a reason to stop
    /// looking for the admission selected by the manifest.
    pub fn read_member(
        &self,
        path: &str,
        snapshot: SnapshotId,
        use_scope: &str,
        member: AdmissionId,
    ) -> Result<&AdmissionReceipt, ReadRefusal> {
        self.select(
            path,
            snapshot,
            use_scope,
            ReadTarget::RealDefaultHead,
            Some(member),
        )
    }

    fn select(
        &self,
        path: &str,
        snapshot: SnapshotId,
        use_scope: &str,
        target: ReadTarget,
        member: Option<AdmissionId>,
    ) -> Result<&AdmissionReceipt, ReadRefusal> {
        if path == STAGING_DIR || path.starts_with(&format!("{STAGING_DIR}/")) {
            return Err(ReadRefusal::Staging);
        }
        self.admissions
            .iter()
            .find(|(a, i)| {
                a.permits(i, snapshot, use_scope, target) && member.is_none_or(|id| a.id() == id)
            })
            .map(|(a, _)| a)
            .ok_or_else(|| ReadRefusal::NoAdmission {
                snapshot,
                use_scope: use_scope.to_owned(),
            })
    }
}

/// A role named by a release-set contract; extended only by a registered contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MemberRole {
    NarnLines,
    NarnNodes,
    /// Monthly system totals. County labels are provenance only.
    Form55TrainMiles,
}

/// One coordinated, immutable read of several admitted members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseSetManifest {
    pub contract: ReleaseSetContractRef,
    pub members: BTreeMap<MemberRole, AdmissionId>,
    pub coherence: CoherenceReceiptRef,
    /// Compare-and-set at the §33.4 durable writer, together with `expected_roster`.
    pub expected_predecessor: Option<ReleaseSetId>,
    pub expected_roster: ReaderRosterVersion,
}

impl ReleaseSetManifest {
    pub fn id(&self) -> ReleaseSetId {
        let mut b = Vec::new();
        b.extend_from_slice(b"frr.src.release-set/1");
        b.extend_from_slice(self.contract.0.as_bytes());
        for (role, adm) in &self.members {
            b.push(*role as u8);
            b.extend_from_slice(adm.0.as_bytes());
        }
        b.extend_from_slice(self.coherence.0.as_bytes());
        if let Some(p) = self.expected_predecessor {
            b.extend_from_slice(p.0.as_bytes());
        }
        b.extend_from_slice(self.expected_roster.0.as_bytes());
        ReleaseSetId(ContentHash::hash(&b))
    }
}
