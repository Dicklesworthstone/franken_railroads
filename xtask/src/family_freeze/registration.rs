//! The reviewed family manifest is the trust root. A receipt and a freshly
//! recomputed checksum beside it cannot authorize a same-version rewrite.
use super::{
    micro,
    panel::{self, Commitments, Enrollment},
    receipt,
};
use crate::ledger::sha256_hex;
use frr_core::{Digest, time::CivilDate};
use frr_gen::{
    generated::mini::ID,
    world::{Evaluator, MiniPanel},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::Path;

pub const MANIFEST: &str = "scenarios/shortline-1/mini-v1.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Unregistered,
    EarlyIntake,
    Rewrite,
    Invalid,
}

impl Failure {
    pub fn report(self) -> Value {
        match self {
            Self::Unregistered => json!({"status":"unregistered"}),
            Self::EarlyIntake => json!({"status":"refused","reason":"intake_before_freeze"}),
            Self::Rewrite => json!({"status":"refused","refusal_code":630,"retry":"never"}),
            Self::Invalid => json!({"status":"invalid"}),
        }
    }
    pub fn exit(self) -> u8 {
        if self == Self::Rewrite { 6 } else { 2 }
    }
}

/// This caller-provided pin comes from the recorded evaluator decision.
/// Never derive it by reading back an untrusted candidate's own manifest.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    family: String,
    instance_digest: Digest,
    registered_at_ms: u64,
    reviewer: String,
    commit: String,
    bindings: Commitments,
    receipt_sha256: String,
    resolution_sha256: String,
}

pub struct Bundle {
    pub manifest: Vec<u8>,
    pub receipt: Vec<u8>,
    pub resolution: Vec<u8>,
}

pub struct Registration {
    record: Value,
    manifest: Manifest,
}

impl Registration {
    pub fn record(&self) -> &Value {
        &self.record
    }

    pub fn registered_at_ms(&self) -> u64 {
        self.manifest.registered_at_ms
    }

    pub(super) fn receipt_digest(&self) -> &str {
        &self.manifest.receipt_sha256
    }

    /// Only the evaluator that can reproduce the earlier commitments may
    /// order this panel. The caller still has to submit both comparators.
    pub fn authorize(
        &self,
        enrollment: Enrollment,
        intake_ms: u64,
    ) -> Result<(Evaluator, MiniPanel), Failure> {
        self.check_time(intake_ms)?;
        if enrollment.commitments() != &self.manifest.bindings {
            return Err(Failure::Rewrite);
        }
        Ok(enrollment.into_parts())
    }

    fn check_time(&self, intake_ms: u64) -> Result<(), Failure> {
        if intake_ms <= self.registered_at_ms() {
            Err(Failure::EarlyIntake)
        } else {
            Ok(())
        }
    }

    /// Test a proposed definition against the committed version. This also
    /// covers additions, unknown fields and edits with a recomputed digest.
    pub fn admit(&self, proposed: &Value) -> Result<(), Failure> {
        self.compare(proposed, false)
    }

    fn compare(&self, proposed: &Value, plant: bool) -> Result<(), Failure> {
        if proposed != &self.record {
            if plant || cfg!(feature = "mut-freeze-unversioned-edit") {
                eprintln!("MUTANT_ACTIVATED: mut-freeze-unversioned-edit (accept changed v1)");
            } else {
                return Err(Failure::Rewrite);
            }
        }
        Ok(())
    }

    /// Restricted to a read-only challenge on a copy. No intake or write
    /// path accepts the planted switch.
    pub(super) fn revision_probe(&self, plant: bool) -> Value {
        let mut edit = self.record.clone();
        edit["rfq_markup"]["numerator"] = json!(2);
        match self.compare(&edit, plant) {
            Ok(()) => json!({"status":"accepted"}),
            Err(e) => e.report(),
        }
    }

    pub(super) fn order_probe(&self) -> Result<Value, Failure> {
        let missing = decode(b"{}", Digest::hash(b"{}"))
            .err()
            .ok_or(Failure::Invalid)?;
        let at = self.registered_at_ms();
        Ok(
            json!({"status":missing.report()["status"], "earlier_refused":self.check_time(at-1) == Err(Failure::EarlyIntake),
            "equal_refused":self.check_time(at) == Err(Failure::EarlyIntake),
            "later_allowed":self.check_time(at.checked_add(1).ok_or(Failure::Invalid)?).is_ok()}),
        )
    }
}

fn date(ms: u64) -> Result<String, Failure> {
    let day = CivilDate::from_unix_day((ms / 86_400_000) as i64).map_err(|_| Failure::Invalid)?;
    let d = format!("{:04}-{:02}-{:02}", day.year(), day.month(), day.day());
    if ms == 0 || !crate::ledger::is_date(&d) {
        return Err(Failure::Invalid);
    }
    Ok(d)
}

pub fn paths(ms: u64) -> Result<[String; 2], Failure> {
    let day = date(ms)?;
    Ok([
        format!("docs/delivery/receipts/BD-0273/{day}-mini-freeze.json"),
        format!("docs/delivery/events/{day}-open-gen-4-resolved.md"),
    ])
}

fn encode(v: &impl Serialize) -> Result<Vec<u8>, Failure> {
    let mut data = serde_json::to_vec_pretty(v).map_err(|_| Failure::Invalid)?;
    data.push(b'\n');
    Ok(data)
}

fn sha(bytes: &[u8]) -> String {
    format!("sha256:{}", sha256_hex(bytes))
}

pub fn hand_scores(root: &Path) -> Result<micro::KnownAnswer, Failure> {
    let bytes = std::fs::read(root.join(micro::FIXTURE)).map_err(|_| Failure::Invalid)?;
    let capture = std::fs::read(root.join(micro::CAPTURE)).map_err(|_| Failure::Invalid)?;
    micro::check(&bytes, &capture).map_err(|_| Failure::Rewrite)
}

/// Build the three public files without touching the current registration.
/// The CV-7 envelope cites the exact bytes of both permanent inputs.
pub fn prepare(
    root: &Path,
    enrollment: &Enrollment,
    commit: &str,
    reviewer: &str,
    ms: u64,
) -> Result<Bundle, Failure> {
    files(root, enrollment.commitments(), commit, reviewer, ms)
}

fn files(
    root: &Path,
    seal: &Commitments,
    commit: &str,
    reviewer: &str,
    ms: u64,
) -> Result<Bundle, Failure> {
    let day = date(ms)?;
    if commit.len() != 40
        || !commit
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
        || reviewer.is_empty()
        || !reviewer
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    {
        return Err(Failure::Invalid);
    }
    let fixture = std::fs::read(root.join(micro::FIXTURE)).map_err(|_| Failure::Invalid)?;
    let capture = std::fs::read(root.join(micro::CAPTURE)).map_err(|_| Failure::Invalid)?;
    // Only static diagnoses from these checks are safe to log. Keep
    // the same public refusal and never print enrollment material.
    let rewrite = |reason: &'static str| {
        eprintln!("mini freeze rejected before publication: {reason}");
        Failure::Rewrite
    };
    let answer = micro::check(&fixture, &capture).map_err(rewrite)?;
    let instance = receipt::definition(seal, &answer).map_err(rewrite)?;
    let instance_digest: Digest = serde_json::from_value(instance["instance_digest"].clone())
        .map_err(|_| Failure::Invalid)?;
    let mut record = json!({
        "bead":"BD-0273", "kind":"digest", "date":day, "commit":commit,
        "lane":null, "runner":null, "run_dir_digest":null, "summary":null, "tests":[],
        "artifacts":[{"path":micro::FIXTURE,"sha256":sha(&fixture)},{"path":micro::CAPTURE,"sha256":sha(&capture)}],
        "registered_at_ms":ms,
    });
    record
        .as_object_mut()
        .ok_or(Failure::Invalid)?
        .extend(instance.as_object().ok_or(Failure::Invalid)?.clone());
    let receipt = encode(&record)?;
    let receipt_sha256 = sha(&receipt);
    let [path, _] = paths(ms)?;
    let resolution = format!(r#"+++
event = "Disposition"
gate = "GATE-AGENT-2"
date = "{day}"
filer = "BD-0273"
reviewer = "{reviewer}"
evidence_links = ["{path}"]
disposition = {{ NotApplicable = {{ trigger_basis = "M1 discovery only. The M2 gap trigger requires the first full default run." }} }}
+++

# OPEN-GEN-4 resolution for {ID}

Register instance `{instance_digest}` before intake at UTC epoch millisecond {ms}.
The machine-readable freeze is [{path}](../../../{path}) with digest `{receipt_sha256}`.
The markup, beta, absolute caps and wall budget are hypotheses. The paired
hazard commitment covers the parent law. Only accepted trajectories rank.
The unmerged BDX-0021 replay is the independent reference.

Reopen before an M2 gap claim if the first full default trajectory misses
a quote, order, crew call, maintenance, recovery or management close.
"#).into_bytes();
    let manifest = encode(&Manifest {
        family: ID.into(),
        instance_digest,
        registered_at_ms: ms,
        reviewer: reviewer.into(),
        commit: commit.into(),
        bindings: seal.clone(),
        receipt_sha256,
        resolution_sha256: sha(&resolution),
    })?;
    Ok(Bundle {
        manifest,
        receipt,
        resolution,
    })
}

fn decode(bytes: &[u8], trusted: Digest) -> Result<Manifest, Failure> {
    if bytes.is_empty() {
        return Err(Failure::Unregistered);
    }
    let doc: Value = serde_json::from_slice(bytes).map_err(|_| Failure::Rewrite)?;
    if doc.get("instance_digest").is_none() {
        return Err(Failure::Unregistered);
    }
    if Digest::hash(bytes) != trusted {
        return Err(Failure::Rewrite);
    }
    serde_json::from_slice(bytes).map_err(|_| Failure::Rewrite)
}

pub fn verify(
    root: &Path,
    bundle: &Bundle,
    trusted: Digest,
    intake_ms: Option<u64>,
) -> Result<Registration, Failure> {
    let manifest = decode(&bundle.manifest, trusted)?;
    if panel::world_card().map_err(|_| Failure::Invalid)? != manifest.bindings.world_card_digest {
        return Err(Failure::Rewrite);
    }
    let expected = files(
        root,
        &manifest.bindings,
        &manifest.commit,
        &manifest.reviewer,
        manifest.registered_at_ms,
    )?;
    if expected.manifest != bundle.manifest || expected.resolution != bundle.resolution {
        return Err(Failure::Rewrite);
    }
    let record = serde_json::from_slice(&expected.receipt).map_err(|_| Failure::Invalid)?;
    let registration = Registration { record, manifest };
    if let Some(ms) = intake_ms {
        registration.check_time(ms)?;
    }
    let proposed: Value = serde_json::from_slice(&bundle.receipt).map_err(|_| Failure::Rewrite)?;
    if encode(&proposed)? != bundle.receipt {
        return Err(Failure::Rewrite);
    }
    registration.admit(&proposed)?;
    Ok(registration)
}

pub fn load(root: &Path, trusted: Digest, intake_ms: Option<u64>) -> Result<Registration, Failure> {
    let manifest = std::fs::read(root.join(MANIFEST)).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            Failure::Unregistered
        } else {
            Failure::Invalid
        }
    })?;
    let [r, e] = paths(decode(&manifest, trusted)?.registered_at_ms)?;
    let read = |p: String| std::fs::read(root.join(p)).map_err(|_| Failure::Rewrite);
    let bundle = Bundle {
        manifest,
        receipt: read(r)?,
        resolution: read(e)?,
    };
    verify(root, &bundle, trusted, intake_ms)
}
