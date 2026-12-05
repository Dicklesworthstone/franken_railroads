//! The command table generated from the embedded registry, and dispatch.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use frr_core::ids::Mode;
use frr_verbs::registry::{RC_RELEASE_ONLY, SubjectTable, VerbEntry, load_subject_table};
use frr_verbs::{Registry, VerbKind};
use serde_json::{Value, json};

use crate::out::{Emit, Out, intent, meta_event};
use crate::{Context, Req, doctor, journal, meta};

/// The verb registry `frr` is generated from (BD-0052's seed).
pub const VERBS_TOML: &str = include_str!("../../../registries/verbs.toml");

/// BD-0047's acceptance-criterion inventory: which capabilities are present or still missing.
pub const CRITERIA_TOML: &str = include_str!("../../frr-harness/data/criteria.toml");

/// The parsed registry (a parse failure is a build defect, reported as RC-543).
pub fn registry() -> &'static Registry {
    static R: OnceLock<Registry> = OnceLock::new();
    R.get_or_init(|| Registry::parse(VERBS_TOML).expect("embedded registries/verbs.toml parses"))
}

/// Criterion key -> present, from the embedded inventory.
pub fn criteria() -> &'static SubjectTable {
    static C: OnceLock<SubjectTable> = OnceLock::new();
    C.get_or_init(|| load_subject_table(CRITERIA_TOML).expect("embedded criteria.toml parses"))
}

/// The words that select a verb: its name with `.` as spaces (BD-0052's CLI rendering).
pub(crate) fn cli_words(verb: &str) -> String {
    frr_verbs::cli_name(verb)
        .trim_start_matches("frr ")
        .replace('_', "-")
}

fn by_words() -> &'static BTreeMap<String, usize> {
    static M: OnceLock<BTreeMap<String, usize>> = OnceLock::new();
    M.get_or_init(|| {
        registry()
            .verbs
            .iter()
            .enumerate()
            .map(|(i, e)| (cli_words(&e.verb.name.0), i))
            .collect()
    })
}

/// What the leading words name.
pub(crate) enum Resolved {
    Verb {
        entry: &'static VerbEntry,
        op: Option<String>,
    },
    Consolidated {
        spelling: String,
    },
    Unknown {
        spelling: String,
    },
}

/// Resolve the leading words: the longest registered verb, else a consolidated spelling (a usage
/// error with a hint, never an alias), else unknown.
pub(crate) fn resolve(words: &[String]) -> Resolved {
    let reg = registry();
    for k in (1..=words.len().min(3)).rev() {
        if let Some(&i) = by_words().get(&words[..k].join(" ")) {
            let entry = &reg.verbs[i];
            let op = words
                .get(k)
                .filter(|w| entry.ops.iter().any(|o| &o.name == *w))
                .cloned();
            return Resolved::Verb { entry, op };
        }
    }
    for k in (1..=words.len().min(3)).rev() {
        let spelling = words[..k].join(".");
        if reg.consolidated(&spelling).is_some() {
            return Resolved::Consolidated { spelling };
        }
    }
    Resolved::Unknown {
        spelling: words.join(" "),
    }
}

/// A release-only path: registered with RC-312 as its only refusal and no `frr` handler.
pub(crate) fn is_release_only(e: &VerbEntry) -> bool {
    !e.frr_handler
        && e.verb
            .refusals
            .iter()
            .map(|c| c.raw())
            .eq([RC_RELEASE_ONLY])
}

/// The mode an envelope for this verb reports (its first registered mode).
pub(crate) fn verb_mode(e: &VerbEntry) -> Mode {
    e.verb.modes.iter().next().copied().unwrap_or(Mode::Sim)
}

pub(crate) fn dispatch(req: &Req, ctx: &Context, out: &mut Out) {
    if let Some(msg) = &req.bad_flag {
        return usage(out, "bad_flag", msg, None);
    }
    let w: Vec<&str> = req.words.iter().map(String::as_str).collect();
    match w.as_slice() {
        [] if req.version => out.emit(Emit::ok(
            "frr.version",
            json!({"frr": env!("CARGO_PKG_VERSION"), "registry_verbs": registry().verbs.len()}),
        )),
        [] if req.help => out.emit(meta::verbs(None)),
        [] => out.emit(meta::triage(ctx)),
        ["verbs"] => match &req.cluster {
            Some(c) if !registry().cluster_counts().contains_key(c) => {
                usage(out, "unknown_cluster", &format!("no cluster `{c}`"), None);
            }
            c => out.emit(meta::verbs(c.as_deref())),
        },
        ["robot-docs"] => out.emit(meta::robot_docs(
            ctx,
            req.max_tokens,
            req.section.as_deref(),
        )),
        ["robot", "schema", id] => match meta::robot_schema(id) {
            Some(e) => out.emit(e),
            None => usage(out, "unknown_schema", &format!("no schema `{id}`"), None),
        },
        ["doctor"] => out.emit(doctor::doctor(ctx)),
        ["doctor", "plan"] => out.emit(doctor::plan(ctx)),
        ["doctor", "apply", digest] => out.emit(doctor::apply(ctx, digest)),
        ["next"] => out.emit(meta::next(ctx)),
        ["retry", request_ref] => retry(ctx, request_ref, out),
        _ => verb(req, out),
    }
}

fn verb(req: &Req, out: &mut Out) {
    let (entry, op) = match resolve(&req.words) {
        Resolved::Verb { entry, op } => (entry, op),
        Resolved::Consolidated { spelling } => {
            let form = registry()
                .consolidated(&spelling)
                .expect("resolved spellings are registered");
            if cfg!(feature = "mut-cli-alias-consolidated") {
                eprintln!("MUTANT_ACTIVATED: mut-cli-alias-consolidated (old spelling dispatched)");
                if let Some(e) = registry().lookup(&form.verb.0) {
                    return run_verb(req, e, None, out);
                }
            }
            let target = registry()
                .lookup(&form.verb.0)
                .expect("consolidated forms name registered verbs");
            let mut render = format!("frr {}", cli_words(&form.verb.0));
            for part in [&form.op, &form.flag].into_iter().flatten() {
                render.push(' ');
                render.push_str(part);
            }
            let hint = intent(
                &form.verb.0,
                target.verb.input.clone(),
                render,
                "the registered form of this consolidated spelling",
            );
            let data = json!({
                "error": "consolidated_spelling",
                "spelling": spelling,
                "detail": "a consolidated spelling is a usage error, never an alias",
                "hint_verb": form.verb.0,
                "hint_flag": form.flag,
                "hint_op": form.op,
            });
            let mut e = Emit::ok("frr.usage", data);
            e.exit = 2;
            e.next = vec![hint];
            return out.emit(e);
        }
        Resolved::Unknown { spelling } => {
            return usage(
                out,
                "unknown_verb",
                &format!("`{spelling}` is not a registered verb"),
                None,
            );
        }
    };
    run_verb(req, entry, op.as_deref(), out);
}

fn run_verb(req: &Req, entry: &'static VerbEntry, op: Option<&str>, out: &mut Out) {
    if req.help {
        return out.emit(meta::verb_help(entry));
    }
    let name = entry.verb.name.0.as_str();
    if is_release_only(entry) {
        if cfg!(feature = "mut-cli-release-as-unknown") {
            eprintln!(
                "MUTANT_ACTIVATED: mut-cli-release-as-unknown (release path reported unknown)"
            );
            return usage(
                out,
                "unknown_verb",
                &format!("`{name}` is not a registered verb"),
                None,
            );
        }
        return out.emit(refuse(
            entry,
            op,
            RC_RELEASE_ONLY,
            "release paths are human-only; frr adds no authority (ID-51, ID-20)",
        ));
    }
    if entry.verb.kind != VerbKind::Read {
        if let Some(k) = &req.key
            && let Err(e) = journal::check_key(k)
        {
            return usage(
                out,
                "bad_key",
                &format!("--key must be printable ASCII of 1..=128 bytes ({e:?})"),
                None,
            );
        }
        return out.emit(refuse(
            entry,
            op,
            612,
            "no frrd at M0: mutating verbs need a live session (BD-0164)",
        ));
    }
    out.emit(read_without_frrd(entry, op));
}

/// A refusal envelope for `entry` under its own event schema.
pub(crate) fn refuse(entry: &VerbEntry, op: Option<&str>, code: u16, why: &str) -> Emit {
    let mut e = Emit::ok(
        "frr.refusal",
        json!({"verb": entry.verb.name.0, "op": op, "why": why}),
    );
    e.event = entry.event.clone();
    e.mode = verb_mode(entry);
    e.refusal = Some(code);
    e.next = vec![intent(
        "doctor",
        meta_event("frr.doctor.input"),
        "frr doctor".into(),
        "see what this environment can serve",
    )];
    e
}

/// A read verb at M0: no projection is served without `frrd`, so the envelope says the capability
/// is missing (HYPOTHESIS: exit 0 with a typed missing status; the plan names no refusal for it).
pub(crate) fn read_without_frrd(entry: &VerbEntry, op: Option<&str>) -> Emit {
    let status = meta::capability_status(entry);
    let mut e = Emit::ok(
        "frr.read",
        json!({
            "verb": entry.verb.name.0,
            "op": op,
            "result": Value::Null,
            "capability": entry.capability,
            "capability_status": status,
            "served": false,
            "why": "no projection is served at M0 (frrd, BD-0164)",
        }),
    );
    e.event = entry.event.clone();
    e.mode = verb_mode(entry);
    e.next = vec![intent(
        "doctor",
        meta_event("frr.doctor.input"),
        "frr doctor".into(),
        "see what this environment can serve",
    )];
    e
}

/// A usage error: exit 2, no refusal code.
pub(crate) fn usage(out: &mut Out, kind: &str, detail: &str, hint: Option<&str>) {
    let mut e = Emit::ok(
        "frr.usage",
        json!({"error": kind, "detail": detail, "hint": hint}),
    );
    e.exit = 2;
    e.next = vec![intent(
        "verbs",
        meta_event("frr.verbs.input"),
        "frr verbs".into(),
        "list the registered verbs",
    )];
    out.emit(e);
}

/// The journal of this M0 client: no session exists, so principal and compartment are the local
/// defaults (HYPOTHESIS until frrd's sessions, BD-0164).
pub(crate) fn local_journal(ctx: &Context) -> Result<journal::Journal, String> {
    let home = ctx
        .state_home
        .as_ref()
        .ok_or("neither XDG_STATE_HOME nor HOME is set")?;
    journal::Journal::open(home, "local", "default").map_err(|e| e.to_string())
}

/// `frr retry <request_ref>`: the journaled request is found and would be resent unchanged; at M0 no
/// frrd exists to receive it (RC-612).
fn retry(ctx: &Context, request_ref: &str, out: &mut Out) {
    let entry =
        match local_journal(ctx).and_then(|j| j.load(request_ref).map_err(|e| e.to_string())) {
            Ok(e) => e,
            Err(e) => return usage(out, "unknown_request_ref", &e, None),
        };
    let mut e = Emit::ok(
        "frr.retry",
        json!({"request_ref": entry.request_ref, "verb": entry.verb, "request_bytes": entry.request.len(),
               "why": "exact retry needs frrd (BD-0164); the journaled bytes are kept unchanged"}),
    );
    e.refusal = Some(612);
    out.emit(e);
}
