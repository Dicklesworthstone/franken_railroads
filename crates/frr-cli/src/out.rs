//! The one-envelope writer: robot NDJSON or the human rendering of the same data, diagnostics on
//! stderr, refusals and exit codes from the compiled catalogue.

use frr_core::digest::Digest;
use frr_core::ids::{BeliefRev, Mode, PrincipalId, SchemaId};
use frr_core::refusal::{Anchor, RcRow, RefusalCode, RetryClass, row};
use frr_verbs::{
    Envelope, NextAction, Omitted, Preconditions, ReqId, RetryDisposition, TypedArgs, VerbName,
    Warning, est_tokens,
};
use serde_json::{Value, json};

/// What one invocation produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub stdout: String,
    pub stderr: String,
    pub exit: u8,
}

impl Outcome {
    /// Deliver one envelope. All deployment profiles share the registered
    /// transport failure exit and never attempt a second reply.
    pub fn deliver(&self) -> u8 {
        use std::io::Write;
        let mut stdout = std::io::stdout().lock();
        let sent = stdout
            .write_all(self.stdout.as_bytes())
            .and_then(|_| stdout.flush());
        let mut stderr = std::io::stderr().lock();
        let _ = stderr.write_all(self.stderr.as_bytes());
        match sent {
            Ok(()) => self.exit,
            Err(error) => {
                let registered = frr_core::refusal::RefusalCode::from_registered(613)
                    .and_then(frr_core::refusal::row)
                    .and_then(refusal_exit);
                if let Some(exit) = registered {
                    let _ = writeln!(
                        stderr,
                        "frr: RC-613: could not deliver reply on stdout: {error}"
                    );
                    exit
                } else {
                    let _ = writeln!(
                        stderr,
                        "frr: RC-543: missing transport exit. Please file a bug report."
                    );
                    8
                }
            }
        }
    }
}

/// The digest an envelope's `data` carries as `data_digest`; the human rendering prints the same.
pub fn data_digest(data: &Value) -> String {
    Digest::hash(data.to_string().as_bytes()).to_string()
}

/// The warning every M0 envelope carries.
pub(crate) const DEGRADED_WARNING: &str = "degraded.read_only";

/// Agent principal used in M0 intents (no session exists to name one).
const M0_PRINCIPAL: u32 = 0;

/// Event schema id for a meta command (`frr.verbs/1`, ...).
pub(crate) fn meta_event(name: &str) -> SchemaId {
    SchemaId::new(name, 1).expect("meta event names are lowercase dotted words")
}

pub(crate) fn anchor() -> Anchor {
    Anchor {
        belief_rev: BeliefRev(0),
        snapshot: None,
    }
}

/// A typed `next_actions` intent with a rendered command line.
pub(crate) fn intent(verb: &str, schema: SchemaId, render: String, why: &str) -> NextAction {
    NextAction {
        verb: VerbName(verb.to_owned()),
        schema,
        args: TypedArgs(render.clone().into_bytes()),
        missing: Vec::new(),
        pre: Preconditions {
            anchor: anchor(),
            principal: PrincipalId::new(M0_PRINCIPAL),
            dp: None,
        },
        why: why.to_owned(),
        retry: RetryDisposition::Fresh,
        render: Some(render),
    }
}

/// Look up a registered refusal row; a missing row is a registry bug (caught as RC-543).
pub(crate) fn refusal_row(code: u16) -> &'static RcRow {
    RefusalCode::from_registered(code)
        .and_then(row)
        .unwrap_or_else(|| panic!("RC-{code} is not in the compiled refusal catalogue"))
}

pub(crate) fn retry_json(r: RetryClass) -> Value {
    match r {
        RetryClass::Exact => json!({"kind": "exact"}),
        RetryClass::AfterRefresh => json!({"kind": "after_refresh"}),
        RetryClass::After { ms } => json!({"kind": "after", "ms": ms}),
        RetryClass::Never => json!({"kind": "never"}),
    }
}

/// One exit mapping for the process, wire refusal and transport diagnostics.
pub fn refusal_exit(r: &RcRow) -> Option<u8> {
    if cfg!(feature = "mut-wrong-exit-for-609") && r.code.raw() == 609 {
        eprintln!("MUTANT_ACTIVATED: mut-wrong-exit-for-609 (idempotency mismatch exits 3)");
        return Some(3);
    }
    r.exit.map(|e| e.0)
}

pub(crate) fn refusal_json(r: &RcRow) -> Value {
    json!({
        "code": format!("RC-{}", r.code.raw()),
        "family": format!("{:?}", r.family),
        "meaning": r.meaning,
        "exit": refusal_exit(r),
        "retry": retry_json(r.retry),
        "repair": r.repair_schema,
    })
}

/// A projection names one complete result even when the reply is paged.
/// Reports bind the projection and any second receipt (source replay for
/// coverage, filing admission for mileage parity) plus their own data digest.
pub(crate) enum NetworkReceipt {
    Projection(Digest),
    Query(Digest),
    Coverage {
        projection: Digest,
        parity: Digest,
    },
    Rights {
        projection: Digest,
        admission: Digest,
    },
}

/// One envelope to write.
pub(crate) struct Emit {
    pub event: SchemaId,
    pub mode: Mode,
    pub data: Value,
    pub next: Vec<NextAction>,
    /// A refusal: the envelope carries it and the exit comes from its catalogue row.
    pub refusal: Option<u16>,
    /// The exit when there is no refusal: 0 or 2 (usage). Every other exit comes from a refusal
    /// (doctor's failing environment check is RC-618, exit 4).
    pub exit: u8,
    pub budget: Option<(bool, Vec<Omitted>)>,
    /// Only a completed Record projection has a graph Merkle root.
    pub projection_root: Option<frr_core::key::Sha256>,
    /// The actual read, bracketed by two observations of the twin.
    pub network_read: Option<(
        NetworkReceipt,
        frr_net::schema::TwinVersion,
        frr_net::schema::TwinVersion,
    )>,
    /// A request scoped to the twin record, including a denied read.
    /// Gauge reality is independent of this scope.
    pub record_read: bool,
    pub next_cursor: Option<frr_verbs::Cursor>,
}

impl Emit {
    pub fn ok(event: &str, data: Value) -> Self {
        Self {
            event: meta_event(event),
            mode: Mode::Sim,
            data,
            next: Vec::new(),
            refusal: None,
            exit: 0,
            budget: None,
            projection_root: None,
            network_read: None,
            record_read: false,
            next_cursor: None,
        }
    }
}

pub(crate) struct Out {
    robot: bool,
    argv: Vec<String>,
    stdout: String,
    stderr: String,
    exit: u8,
}

impl Out {
    pub fn new(robot: bool, argv: &[String]) -> Self {
        Self {
            robot,
            argv: argv.to_vec(),
            stdout: String::new(),
            stderr: String::new(),
            exit: 0,
        }
    }

    /// A diagnostic: stderr only, never data.
    pub fn diag(&mut self, msg: &str) {
        if cfg!(feature = "mut-cli-stdout-diagnostic") {
            eprintln!("MUTANT_ACTIVATED: mut-cli-stdout-diagnostic (diagnostic written to stdout)");
            self.stdout.push_str(msg);
            self.stdout.push('\n');
            return;
        }
        self.stderr.push_str(msg);
        self.stderr.push('\n');
    }

    /// Write the invocation's envelope (robot) or its human rendering, and set the exit.
    pub fn emit(&mut self, e: Emit) {
        let (v, exit) = build(&self.argv, e);
        self.exit = exit;
        if self.robot {
            self.stdout.push_str(&v.to_string());
            self.stdout.push('\n');
        } else {
            self.stdout.push_str(&render_human(&v));
        }
    }

    pub fn finish(self) -> Outcome {
        Outcome {
            stdout: self.stdout,
            stderr: self.stderr,
            exit: self.exit,
        }
    }
}

fn req_id(argv: &[String]) -> ReqId {
    let d = Digest::hash(argv.join("\u{0}").as_bytes()).to_string();
    ReqId(format!("req-{}", &d[..16.min(d.len())]))
}

/// Build the envelope JSON (with `data_digest` and any `refusal`) and its exit code.
pub(crate) fn build(argv: &[String], e: Emit) -> (Value, u8) {
    let mut env = Envelope::new(e.event, req_id(argv), e.mode, anchor(), e.data);
    env.warnings.push(Warning {
        code: DEGRADED_WARNING.into(),
        detail: Some(
            "no frrd at M0 (BD-0164): answers come from the embedded registry and on-disk files; \
             mutating verbs are refused"
                .into(),
        ),
    });
    env.next_actions = e.next;
    env.page.next_cursor = e.next_cursor;
    if let Some((truncated, omitted)) = e.budget {
        env.budget.truncated = truncated;
        env.budget.omitted = omitted;
    }
    let mut v = env.to_json(Value::clone);
    let digest = data_digest(&v["data"]);
    if e.record_read {
        v["read_scope"] = json!("record");
    }
    // The served network data is the complete read-only report.
    // BD-0049 records the algorithm-tagged digest of that object, separate
    // from the hash of the entire stdout envelope.
    if e.refusal.is_none()
        && matches!(
            v["event"].as_str(),
            Some("frr.net.coverage/1" | "frr.net.project/1" | "frr.net.rights/1")
        )
        && v["data"]["served"] == true
    {
        if let Some((receipt, before, after)) = e.network_read {
            // The stateful runner consumes the anchors alongside the
            // envelope, independently of the logical data digest.
            v["anchor_before"] = json!(format!("{}:{}", before.seq, before.root));
            v["anchor_after"] = json!(format!("{}:{}", after.seq, after.root));
            match receipt {
                NetworkReceipt::Projection(id) => {
                    let reference = format!("blake3:{id}");
                    v["receipt_refs"] = json!([reference]);
                    v["artifact_digest"] = json!(reference);
                }
                NetworkReceipt::Query(projection) => {
                    v["receipt_refs"] = json!([format!("blake3:{projection}")]);
                    v["artifact_digest"] = json!(format!("blake3:{digest}"));
                }
                NetworkReceipt::Coverage {
                    projection,
                    parity: second,
                }
                | NetworkReceipt::Rights {
                    projection,
                    admission: second,
                } => {
                    v["receipt_refs"] =
                        json!([format!("blake3:{projection}"), format!("blake3:{second}")]);
                    v["artifact_digest"] = json!(format!("blake3:{digest}"));
                }
            }
            if v["data"]["mode"] == "narn-parity" {
                v["claim_type"] = json!("Parity");
            }
        } else if let Some(root) = e.projection_root {
            v["artifact_digest"] = json!(format!("blake3:{root}"));
            v["read_scope"] = json!("record");
        } else {
            v["artifact_digest"] = json!(format!("blake3:{digest}"));
        }
        if v["event"] == "frr.net.coverage/1" && v["data"]["admitted"] == true {
            // The coverage artifact binds all rows and residuals. The two
            // underlying receipt digests identify the separate projections.
            v["claim_type"] = json!("Parity");
        }
        if v["event"] == "frr.net.rights/1" {
            v["read_scope"] = json!("record");
            if v["data"]["op"] == "parity" {
                v["claim_type"] = json!("Parity");
            }
        }
    }
    v["data_digest"] = json!(digest);
    let exit = match e.refusal {
        Some(code) => {
            let r = refusal_row(code);
            v["refusal"] = refusal_json(r);
            refusal_exit(r).unwrap_or_else(|| panic!("RC-{code} has no exit in the catalogue"))
        }
        None => e.exit,
    };
    // `to_json` estimated before the two fields above; re-estimate the final line.
    for _ in 0..2 {
        v["budget"]["est_tokens"] = json!(est_tokens(&v.to_string()));
    }
    (v, exit)
}

/// RC-543: the top-level handler's answer to a panic (or an escaped exit 1).
pub(crate) fn internal_fault(
    robot: bool,
    argv: &[String],
    msg: &str,
    prior_stderr: Option<String>,
) -> Outcome {
    let mut out = Out::new(robot, argv);
    if let Some(s) = prior_stderr {
        out.stderr.push_str(&s);
    }
    out.diag(&format!(
        "frr: internal fault: {msg}. Please file a bug report with this envelope."
    ));
    let mut e = Emit::ok(
        "frr.fault",
        json!({"fault": msg, "report": "file a bug report with this envelope"}),
    );
    e.refusal = Some(543);
    out.emit(e);
    out.finish()
}

/// The human rendering: the same data, the refusal and next steps, and the same `data_digest`.
fn render_human(v: &Value) -> String {
    let mut s = format!("frr {}\n", v["event"].as_str().unwrap_or("?"));
    for w in v["warnings"].as_array().into_iter().flatten() {
        s.push_str(&format!(
            "warning {}: {}\n",
            w["code"].as_str().unwrap_or(""),
            w["detail"].as_str().unwrap_or("")
        ));
    }
    if let Some(r) = v.get("refusal") {
        s.push_str(&format!(
            "refused {} (exit {}): {}\n  retry {}  repair {}\n",
            r["code"].as_str().unwrap_or(""),
            r["exit"],
            r["meaning"].as_str().unwrap_or(""),
            r["retry"],
            r["repair"].as_str().unwrap_or("")
        ));
    }
    render_value(&v["data"], 0, &mut s);
    if v["budget"]["truncated"] == json!(true) {
        s.push_str("truncated; omitted:\n");
        render_value(&v["budget"]["omitted"], 1, &mut s);
    }
    for a in v["next_actions"].as_array().into_iter().flatten() {
        s.push_str(&format!(
            "next: {}  ({})\n",
            a["render"].as_str().unwrap_or(""),
            a["why"].as_str().unwrap_or("")
        ));
    }
    s.push_str(&format!(
        "data_digest {}\n",
        v["data_digest"].as_str().unwrap_or("")
    ));
    s
}

fn scalar(v: &Value) -> Option<String> {
    match v {
        Value::Null => Some("-".into()),
        Value::Bool(b) => Some(b.to_string()),
        Value::Number(n) => Some(n.to_string()),
        Value::String(t) => Some(t.clone()),
        Value::Array(a) if a.iter().all(|x| !x.is_object() && !x.is_array()) => Some(
            a.iter()
                .map(|x| scalar(x).unwrap_or_default())
                .collect::<Vec<_>>()
                .join(", "),
        ),
        _ => None,
    }
}

fn render_value(v: &Value, depth: usize, s: &mut String) {
    let pad = "  ".repeat(depth);
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                match scalar(x) {
                    Some(t) => s.push_str(&format!("{pad}{k}: {t}\n")),
                    None => {
                        s.push_str(&format!("{pad}{k}:\n"));
                        render_value(x, depth + 1, s);
                    }
                }
            }
        }
        Value::Array(a) => {
            for x in a {
                match scalar(x) {
                    Some(t) => s.push_str(&format!("{pad}- {t}\n")),
                    None => {
                        s.push_str(&format!("{pad}-\n"));
                        render_value(x, depth + 1, s);
                    }
                }
            }
        }
        other => s.push_str(&format!("{pad}{}\n", scalar(other).unwrap_or_default())),
    }
}
