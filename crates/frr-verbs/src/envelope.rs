//! The §31.12 reply envelope. Four safety flags are false for ever: [`HardFalseFlags`] is a private
//! zero-sized field with no setter, and its serializer writes four `false` literals. The effect field
//! is private and has no setter reachable at M0 (`execution_authorized` is computed only by
//! `frr-authz` from a verified release receipt, from WP-31 on).
//!
//! ```compile_fail
//! // No code outside this module can name or build the flag field (test 11).
//! let _ = frr_verbs::envelope::HardFalseFlags;
//! ```
//!
//! ```compile_fail
//! // The effect field is private: no struct literal, no setter.
//! let _ = frr_verbs::envelope::EffectField { execution_authorized: true, release: None };
//! ```
//!
//! ```compile_fail
//! fn set(e: &mut frr_verbs::Envelope<()>) { e.effect.execution_authorized = true; }
//! ```
//!
//! ```compile_fail
//! fn set(e: &mut frr_verbs::Envelope<()>) { e.flags = Default::default(); }
//! ```
//!
//! Compiling control: the public reader exists and reports `false`.
//!
//! ```
//! use frr_core::ids::{BeliefRev, Mode, SchemaId};
//! use frr_core::refusal::Anchor;
//! let anchor = Anchor { belief_rev: BeliefRev(1), snapshot: None };
//! let e = frr_verbs::Envelope::new(SchemaId::new("frr.dp.batch", 1).unwrap(), frr_verbs::ReqId("q:1".into()), Mode::Sim, anchor, ());
//! assert!(!e.execution_authorized());
//! ```

use frr_claim::scope::Reality;
use frr_core::digest::Digest;
use frr_core::ids::{
    EstimatorDigest, FieldPath, Mode, PrincipalId, ProviderLaneId, SchemaId, Target, WorldId,
};
use frr_core::key::DpKey;
use frr_core::refusal::Anchor;
use serde_json::{Map, Value, json};

/// A request id (§31.12 assigns the name without a shape; opaque newtype, HYPOTHESIS).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReqId(pub String);

/// An opaque reference to a request the client retained in its operation journal (§31.9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RequestRef(pub Digest);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetryDisposition {
    ExactRetry { request_ref: RequestRef },
    Fresh,
    Restart,
}

/// The opaque, authenticated page cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cursor(Vec<u8>);

impl Cursor {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

/// Canonical bytes under the next action's input schema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedArgs(pub Vec<u8>);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preconditions {
    pub anchor: Anchor,
    /// The destination principal.
    pub principal: PrincipalId,
    pub dp: Option<DpKey>,
}

/// A typed next-action intent; `render` is an optional CLI view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextAction {
    pub verb: crate::VerbName,
    pub schema: SchemaId,
    pub args: TypedArgs,
    pub missing: Vec<FieldPath>,
    pub pre: Preconditions,
    pub why: String,
    pub retry: RetryDisposition,
    pub render: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Omitted {
    pub path: FieldPath,
    pub count: u32,
    pub fetch: NextAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetReport {
    pub est_tokens: u32,
    pub estimator: EstimatorDigest,
    pub truncated: bool,
    pub omitted: Vec<Omitted>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    pub code: String,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Page {
    pub next_cursor: Option<Cursor>,
}

/// The registered token estimator: ⌈UTF-8 bytes ÷ 4⌉ (an estimate, not a provider tokenizer).
pub const TOKEN_ESTIMATOR: &str = "frr.tokens.utf8div4/1";

/// `frr.tokens.utf8div4/1` over a UTF-8 string.
pub fn est_tokens(text: &str) -> u32 {
    u32::try_from(text.len().div_ceil(4)).unwrap_or(u32::MAX)
}

/// The estimator's digest: BLAKE3 of its registered name.
pub fn estimator_digest() -> EstimatorDigest {
    EstimatorDigest::from_digest(Digest::hash(TOKEN_ESTIMATOR.as_bytes()))
}

/// The four hard-false flags. Zero-sized and private to this module: nothing outside can build,
/// name or set it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg(not(feature = "mut-flag-setter"))]
struct HardFalseFlags;

#[cfg(feature = "mut-flag-setter")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct HardFalseFlags {
    movement: bool,
}

#[cfg(feature = "mut-flag-setter")]
mod flag_setter;

/// The four flag names in wire order.
pub const HARD_FALSE_FLAGS: [&str; 4] = [
    "movement_authority_issued",
    "track_safety_signoff",
    "regulatory_compliance_claim",
    "real_carrier_forecast",
];

impl HardFalseFlags {
    #[cfg(not(feature = "mut-flag-setter"))]
    const NEW: Self = Self;
    #[cfg(feature = "mut-flag-setter")]
    const NEW: Self = Self { movement: false };

    fn to_json(self) -> Value {
        let value = cfg!(feature = "mut-verbs-const-true-flag");
        if value {
            eprintln!(
                "MUTANT_ACTIVATED: mut-verbs-const-true-flag (serializer writes a true flag)"
            );
        }
        #[cfg(feature = "mut-flag-setter")]
        let value = value || self.movement;
        let mut m = Map::new();
        for (i, name) in HARD_FALSE_FLAGS.iter().enumerate() {
            m.insert((*name).to_owned(), Value::Bool(value && i == 0));
        }
        Value::Object(m)
    }
}

/// Private effect field: `execution_authorized` is false at M0 and has no setter.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct EffectField {
    execution_authorized: bool,
    release: Option<Digest>,
}

/// The §31.12 reply envelope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope<T> {
    pub v: u8,
    pub event: SchemaId,
    pub req: ReqId,
    pub world: Option<WorldId>,
    pub mode: Mode,
    pub target: Option<Target>,
    pub anchor: Anchor,
    pub reality: Reality,
    pub provider_lane: Option<ProviderLaneId>,
    pub data: T,
    pub certificate: Option<Digest>,
    flags: HardFalseFlags,
    effect: EffectField,
    pub budget: BudgetReport,
    pub page: Page,
    pub warnings: Vec<Warning>,
    pub next_actions: Vec<NextAction>,
    pub replayed: bool,
}

impl<T> Envelope<T> {
    /// A version-1 envelope with no claim, no target, an empty page and an empty budget report.
    pub fn new(event: SchemaId, req: ReqId, mode: Mode, anchor: Anchor, data: T) -> Self {
        Self {
            v: 1,
            event,
            req,
            world: None,
            mode,
            target: None,
            anchor,
            reality: Reality::NoClaim,
            provider_lane: None,
            data,
            certificate: None,
            flags: HardFalseFlags::NEW,
            effect: EffectField::default(),
            budget: BudgetReport {
                est_tokens: 0,
                estimator: estimator_digest(),
                truncated: false,
                omitted: Vec::new(),
            },
            page: Page::default(),
            warnings: Vec::new(),
            next_actions: Vec::new(),
            replayed: false,
        }
    }

    /// Read-only: false at M0, and no code path in this crate can set it.
    pub fn execution_authorized(&self) -> bool {
        self.effect.execution_authorized
    }

    /// The wire object; `data` renders the payload. `budget.est_tokens` is recomputed from the
    /// serialized line with [`TOKEN_ESTIMATOR`].
    pub fn to_json(&self, data: impl FnOnce(&T) -> Value) -> Value {
        let mut v = json!({
            "v": self.v,
            "event": self.event.to_string(),
            "req": self.req.0,
            "world": self.world.map(|w| json_of(&w)),
            "mode": mode_wire(self.mode),
            "target": self.target.map(target_wire),
            "anchor": json!({
                "belief_rev": json_of(&self.anchor.belief_rev),
                "snapshot": self.anchor.snapshot.map(|s| s.digest().to_string()),
            }),
            "reality": reality_wire(&self.reality),
            "provider_lane": self.provider_lane.map(|p| json_of(&p)),
            "data": data(&self.data),
            "certificate": self.certificate.map(|c| c.to_string()),
            "flags": self.flags.to_json(),
            "effect": json!({
                "execution_authorized": self.effect.execution_authorized,
                "release": self.effect.release.map(|r| r.to_string()),
            }),
            "budget": json!({
                "est_tokens": self.budget.est_tokens,
                "estimator": TOKEN_ESTIMATOR,
                "truncated": self.budget.truncated,
                "omitted": self.budget.omitted.iter().map(omitted_wire).collect::<Vec<_>>(),
            }),
            "page": json!({ "next_cursor": self.page.next_cursor.as_ref().map(|c| hex(c.as_bytes())) }),
            "warnings": self.warnings.iter().map(|w| json!({"code": w.code, "detail": w.detail})).collect::<Vec<_>>(),
            "next_actions": self.next_actions.iter().map(next_action_wire).collect::<Vec<_>>(),
            "replayed": self.replayed,
        });
        let est = est_tokens(&v.to_string());
        v["budget"]["est_tokens"] = json!(est);
        v
    }

    /// One NDJSON line (the only format in which serde is used).
    pub fn to_ndjson_line(&self, data: impl FnOnce(&T) -> Value) -> String {
        let mut line = self.to_json(data).to_string();
        line.push('\n');
        line
    }
}

impl<Q: frr_claim::CanonicalQuantity> Envelope<&frr_claim::Claim<Q>> {
    /// Render a proposed Claim document at the recipient's current cut.
    /// Check delivery before inspecting the proposed slots. Neither the
    /// canonical body nor a caller-supplied JSON callback crosses this path.
    pub fn to_claim_ndjson_line(
        &self,
        at: &frr_claim::ClaimUse,
        evidence: &dyn frr_claim::EvidenceRead,
        shown: frr_claim::nl::Display<'_>,
    ) -> Result<String, Box<frr_core::refusal::Refusal>> {
        use frr_claim::nl::{NlRule, code_of};
        let delivered = frr_claim::recipient::project(self.data, at, evidence)?;
        let invalid = || {
            frr_claim::claim::registered_refusal_by_code(
                code_of(NlRule::Render).expect("registered renderer gate"),
                "Claim envelope does not match the recipient projection",
                "KILL-EPI-3",
            )
        };
        let observed = shown.observed_at;
        let document = shown.checked(self.data, Some(&delivered.assessment))?;
        if observed != Some(delivered.observed_at)
            || (self.reality != Reality::NoClaim
                && self.reality != frr_claim::reality_of(&[self.data.id()], None, at, evidence))
        {
            return Err(invalid());
        }
        // A withheld result must not reappear in an omitted count,
        // diagnostic or suggested repair outside the checked document.
        if delivered.features.availability() == frr_claim::Availability::Redacted
            && (!self.budget.omitted.is_empty()
                || !self.warnings.is_empty()
                || !self.next_actions.is_empty()
                || self.page.next_cursor.is_some())
        {
            return Err(invalid());
        }
        let data = serde_json::to_value(document).map_err(|_| invalid())?;
        Ok(self.to_ndjson_line(|_| data))
    }
}

fn json_of<S: serde::Serialize>(value: &S) -> Value {
    serde_json::to_value(value).expect("frr-core id types serialize infallibly")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `sim | replay | shadow | recommend | delegated`.
pub const fn mode_wire(mode: Mode) -> &'static str {
    match mode {
        Mode::Sim => "sim",
        Mode::Replay => "replay",
        Mode::Shadow => "shadow",
        Mode::Recommend => "recommend",
        Mode::Delegated => "delegated",
    }
}

/// `sandbox | real`.
pub const fn target_wire(target: Target) -> &'static str {
    match target {
        Target::Sandbox => "sandbox",
        Target::Real => "real",
    }
}

fn reality_wire(reality: &Reality) -> Value {
    match reality {
        Reality::NoClaim => json!("no-claim"),
        Reality::Calibrated {
            scope,
            evidence_ref,
        } => {
            json!({"calibrated": {"scope": json_of(scope), "evidence_ref": json_of(evidence_ref)}})
        }
    }
}

fn next_action_wire(a: &NextAction) -> Value {
    json!({
        "verb": a.verb.0,
        "schema": a.schema.to_string(),
        "args": hex(&a.args.0),
        "missing": a.missing.iter().map(json_of).collect::<Vec<_>>(),
        "pre": {
            "anchor": {"belief_rev": json_of(&a.pre.anchor.belief_rev), "snapshot": a.pre.anchor.snapshot.map(|s| s.digest().to_string())},
            "principal": json_of(&a.pre.principal),
            "dp": a.pre.dp.map(|d| json_of(&d)),
        },
        "why": a.why,
        "retry": match &a.retry {
            RetryDisposition::ExactRetry { request_ref } => json!({"exact_retry": request_ref.0.to_string()}),
            RetryDisposition::Fresh => json!("fresh"),
            RetryDisposition::Restart => json!("restart"),
        },
        "render": a.render,
    })
}

fn omitted_wire(o: &Omitted) -> Value {
    json!({"path": json_of(&o.path), "count": o.count, "fetch": next_action_wire(&o.fetch)})
}
