//! Taint by read-set (BD-0025.3; plan §11.6 LIC-3, LIC-5, LIC-7, LIC-8).
//!
//! An artifact's taint is the join over what its producing principal **could** read: a recipe's
//! declared input manifest, an agent session's capability set (each capability pinned to the
//! stores, sources and Private scopes it opens) or a human attestation session's visible layers.
//! It is never the join over the values actually used, so comparison and selection influence that
//! copies no value is still covered (LIC-3, OSMF guideline W8). A producer holding a restricted
//! capability it never uses still cannot emit into Open. Taint never delays a claim; it only
//! restricts where the claim may go. The lattice itself (`Taint`, `join`, `lane`) is declared once
//! in `frr_core::lane`.

use std::collections::BTreeSet;

use frr_core::digest::Digest;
use frr_core::lane::{AttributionId, LicenceLane, PrivateScope, SrcId, Taint};
use serde::{Deserialize, Serialize};

use crate::registry::private_scope;
use crate::types::{Admissibility, Registry, SourceEntry};

/// A lane store a capability or viewer opens (lanes are separate stores, LIC-2).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Store {
    Open,
    ShareAlike,
    Private(PrivateScope),
}

/// A derived artifact, read with the taint recorded when it was produced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactRead {
    /// Content address or registered name of the artifact.
    pub artifact: String,
    pub taint: Taint,
    /// A LIC-8 scalar quality metric comparing Open outputs with ShareAlike data: a terminal
    /// ShareAlike artifact that no Open recipe may read (revocable by KILL-NET-5).
    pub lic8_metric: bool,
}

/// One thing a principal can read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Readable {
    /// A registered source, read at its latest registered version.
    Source(SrcId),
    /// A whole lane store.
    Store(Store),
    /// A derived artifact.
    Artifact(ArtifactRead),
}

/// A recipe's declared inputs (content-addressed with the recipe). Fitted parameters inherit the
/// lane of everything their fit declares (LIC-7).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputManifest {
    pub inputs: Vec<Readable>,
}

/// A capability granted to an agent session, pinned to what it actually opens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capability {
    pub name: String,
    pub opens: Vec<Readable>,
}

/// An agent session: the capabilities it holds and, for audit only, what it was seen to use.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentSession {
    pub capabilities: Vec<Capability>,
    /// Never part of the read set: taint follows what the session could read.
    pub used: Vec<Readable>,
}

/// The principal producing an artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Principal {
    /// A recipe and the lane it declares for its outputs.
    Recipe {
        lane: LicenceLane,
        manifest: InputManifest,
    },
    AgentSession(AgentSession),
    /// A human attestation session and the layers its viewer shows (LIC-5: Open-lane attesters
    /// work in an Open-only viewer).
    HumanAttestation {
        visible_layers: BTreeSet<Store>,
    },
}

/// A refusal decided by the taint rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaintRefusal {
    /// LIC-8: an Open recipe's manifest lists a metrics-only artifact.
    Lic8MetricRead { artifact: String },
    /// LIC-3: a join over two or more Private scopes without an authorized producer, or with a
    /// recipient some scope's terms do not permit.
    MixedScopes {
        scopes: Vec<PrivateScope>,
        detail: String,
    },
}

impl TaintRefusal {
    /// The registered refusal code, where one exists. LIC-8 is ShareAlike reaching an Open recipe
    /// (RC-330, NL-11 "export closure breach"; conversion-proposed in BDX-0010, HYPOTHESIS). The
    /// mixed-scope refusal has no registered code yet.
    pub fn code(&self) -> Option<u16> {
        match self {
            TaintRefusal::Lic8MetricRead { .. } => Some(330),
            TaintRefusal::MixedScopes { .. } => None,
        }
    }
}

/// What a principal could read, built once at read-capability construction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadSet {
    readable: Vec<Readable>,
}

impl ReadSet {
    /// Read-capability construction for `p`. Refuses an Open recipe whose manifest lists a LIC-8
    /// metric artifact.
    pub fn for_principal(p: &Principal) -> Result<ReadSet, TaintRefusal> {
        let readable = match p {
            Principal::Recipe { lane, manifest } => {
                if *lane == LicenceLane::Open
                    && let Some(m) = manifest.inputs.iter().find_map(|r| match r {
                        Readable::Artifact(a) if a.lic8_metric => Some(a),
                        _ => None,
                    })
                {
                    return Err(TaintRefusal::Lic8MetricRead {
                        artifact: m.artifact.clone(),
                    });
                }
                manifest.inputs.clone()
            }
            Principal::AgentSession(s) => session_reads(s),
            Principal::HumanAttestation { visible_layers } => visible_layers
                .iter()
                .cloned()
                .map(Readable::Store)
                .collect(),
        };
        Ok(ReadSet { readable })
    }

    pub fn readable(&self) -> &[Readable] {
        &self.readable
    }
}

#[cfg(not(feature = "mut-taint-by-values-used"))]
fn session_reads(s: &AgentSession) -> Vec<Readable> {
    s.capabilities
        .iter()
        .flat_map(|c| c.opens.iter().cloned())
        .collect()
}

#[cfg(feature = "mut-taint-by-values-used")]
fn session_reads(s: &AgentSession) -> Vec<Readable> {
    // BD-0025.3 test 4 potency mutant: taint by the values used instead of the read set.
    eprintln!("MUTANT_ACTIVATED: mut-taint-by-values-used (agent session read set = values used)");
    s.used.clone()
}

/// The join over everything in `rs` (LIC-3). A source that is not registered, or is registered but
/// not admitted to a lane (quarantined, model-only, excluded), taints Private to its own internal
/// scope: fail closed, so an unknown input can never reach a public path.
pub fn taint_of(rs: &ReadSet, reg: &Registry) -> Taint {
    rs.readable
        .iter()
        .map(|r| readable_taint(r, reg))
        .fold(Taint::default(), |acc, t| acc.join(&t))
}

fn readable_taint(r: &Readable, reg: &Registry) -> Taint {
    match r {
        Readable::Source(id) => source_taint(id, reg.latest(id)),
        Readable::Store(Store::Open) => Taint::default(),
        Readable::Store(Store::ShareAlike) => Taint::new(BTreeSet::new(), true, BTreeSet::new()),
        Readable::Store(Store::Private(s)) => {
            Taint::new(BTreeSet::new(), false, BTreeSet::from([s.clone()]))
        }
        Readable::Artifact(a) => a.taint.clone(),
    }
}

/// The attribution obligation of a registered source: the content address of its attribution
/// text (HYPOTHESIS until the attribution registry assigns `AttributionId`s).
pub fn attribution_id(e: &SourceEntry) -> Option<AttributionId> {
    e.attribution
        .as_ref()
        .map(|t| AttributionId::new(Digest::hash(t.0.as_bytes())))
}

pub(crate) fn source_taint(id: &SrcId, e: Option<&SourceEntry>) -> Taint {
    let fail_closed = || {
        Taint::new(
            BTreeSet::new(),
            false,
            BTreeSet::from([PrivateScope::Internal(id.clone())]),
        )
    };
    let Some(e) = e else { return fail_closed() };
    let attribution: BTreeSet<AttributionId> = attribution_id(e).into_iter().collect();
    match e.admissibility {
        Admissibility::Admitted(LicenceLane::Open) => {
            Taint::new(attribution, false, BTreeSet::new())
        }
        Admissibility::Admitted(LicenceLane::ShareAlike) => {
            Taint::new(attribution, true, BTreeSet::new())
        }
        Admissibility::Admitted(LicenceLane::Private) => {
            let scope = private_scope(e).unwrap_or_else(|| PrivateScope::Internal(id.clone()));
            Taint::new(attribution, false, BTreeSet::from([scope]))
        }
        _ => fail_closed().join(&Taint::new(attribution, false, BTreeSet::new())),
    }
}

/// One Private scope's terms: who may produce a joined artifact and who may receive it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopeTerms {
    pub scope: PrivateScope,
    pub producers: BTreeSet<String>,
    pub recipients: BTreeSet<String>,
}

/// The mixed-scope receipt a producer presents for a join over two or more Private scopes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MixedScopeReceipt {
    pub producer: String,
    pub recipients: BTreeSet<String>,
}

/// LIC-3's mixed-scope rule: a taint over two or more Private scopes needs a receipt whose
/// producer every scope's terms authorize and whose recipients every scope's terms permit.
pub fn check_mixed_scopes(
    t: &Taint,
    terms: &[ScopeTerms],
    receipt: Option<&MixedScopeReceipt>,
) -> Result<(), TaintRefusal> {
    if t.private().len() < 2 {
        return Ok(());
    }
    let scopes: Vec<PrivateScope> = t.private().iter().cloned().collect();
    let refuse = |detail: String| TaintRefusal::MixedScopes {
        scopes: scopes.clone(),
        detail,
    };
    let Some(r) = receipt else {
        return Err(refuse("no mixed-scope receipt".into()));
    };
    for s in &scopes {
        let mut applicable = terms.iter().filter(|st| st.scope == *s).peekable();
        if applicable.peek().is_none() {
            return Err(refuse(format!("no terms for scope {s:?}")));
        }
        // Every restriction applies. A permissive first row cannot mask
        // another agreement covering the same private scope.
        for st in applicable {
            if !st.producers.contains(&r.producer) {
                return Err(refuse(format!(
                    "producer {} is not authorized by {s:?}",
                    r.producer
                )));
            }
            if let Some(x) = r.recipients.iter().find(|x| !st.recipients.contains(*x)) {
                return Err(refuse(format!("recipient {x} is not permitted by {s:?}")));
            }
        }
    }
    Ok(())
}
