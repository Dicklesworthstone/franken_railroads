//! The command table generated from the embedded registry, and dispatch.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use frr_core::ids::Mode;
use frr_verbs::grammar::Input;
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
        consumed: usize,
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
        if words[..k]
            .iter()
            .any(|word| word.contains(char::is_whitespace))
        {
            continue;
        }
        if let Some(&i) = by_words().get(&words[..k].join(" ")) {
            let entry = &reg.verbs[i];
            return Resolved::Verb { entry, consumed: k };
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

pub(crate) fn dispatch(
    req: &Req,
    ctx: &Context,
    out: &mut Out,
    handoff: &mut Option<Input<'static>>,
    network: Option<crate::net::Reader<'_>>,
) {
    let w: Vec<&str> = req.words.iter().map(String::as_str).collect();
    let resolved = resolve(&req.words);
    // Reserved paths always reach the human-only refusal, even if someone
    // appends flags that would be invalid on an ordinary request.
    if let Resolved::Verb { entry, .. } = &resolved
        && is_release_only(entry)
    {
        return reserved(req, entry, out);
    }
    if let Some(msg) = &req.bad_flag {
        return usage(out, "bad_flag", msg, None);
    }
    if req.version && (!w.is_empty() || req.help || !req.options.is_empty()) {
        return usage(
            out,
            "bad_flag",
            "--version takes no command or options",
            None,
        );
    }
    if !matches!(resolved, Resolved::Verb { .. }) {
        for option in &req.options {
            let valid = match (w.as_slice(), option.name.as_str(), option.value.as_deref()) {
                (["verbs"], "--cluster", Some(v)) | (["robot-docs"], "--section", Some(v)) => {
                    !v.is_empty()
                }
                (["robot-docs"], "--max-tokens", Some(v)) => v.parse::<u32>().is_ok_and(|n| n > 0),
                _ => false,
            };
            if !valid {
                return usage(
                    out,
                    "bad_flag",
                    &format!(
                        "invalid option {} at argument {}",
                        option.name, option.position
                    ),
                    None,
                );
            }
        }
    }
    match w.as_slice() {
        [] if req.version => out.emit(Emit::ok(
            "frr.version",
            json!({"frr": env!("CARGO_PKG_VERSION"), "registry_verbs": registry().verbs.len()}),
        )),
        [] if req.help => out.emit(meta::verbs(None)),
        [] => out.emit(meta::triage(ctx)),
        ["verbs"] => match req.value("--cluster") {
            Some(c) if !registry().cluster_counts().contains_key(c) => {
                usage(out, "unknown_cluster", &format!("no cluster `{c}`"), None);
            }
            c => out.emit(meta::verbs(c)),
        },
        ["robot-docs"] => out.emit(meta::robot_docs(
            ctx,
            req.value("--max-tokens").and_then(|n| n.parse().ok()),
            req.value("--section"),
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
        _ => verb(req, resolved, out, handoff, &ctx.cwd, network),
    }
}

fn verb(
    req: &Req,
    resolved: Resolved,
    out: &mut Out,
    handoff: &mut Option<Input<'static>>,
    cwd: &std::path::Path,
    network: Option<crate::net::Reader<'_>>,
) {
    let (entry, consumed) = match resolved {
        Resolved::Verb { entry, consumed } => (entry, consumed),
        Resolved::Consolidated { spelling } => {
            let form = registry()
                .consolidated(&spelling)
                .expect("resolved spellings are registered");
            if cfg!(feature = "mut-cli-alias-consolidated") {
                eprintln!("MUTANT_ACTIVATED: mut-cli-alias-consolidated (old spelling dispatched)");
                if let Some(e) = registry().lookup(&form.verb.0) {
                    return out.emit(disconnected(e, None));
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
    if req.help && req.words.len() == consumed && req.options.is_empty() {
        return out.emit(meta::verb_help(entry));
    }
    let operands = req.positions[consumed..]
        .iter()
        .copied()
        .zip(req.words[consumed..].iter().map(String::as_str));
    let options = req
        .options
        .iter()
        .map(|o| (o.position, o.name.as_str(), o.value.as_deref()));
    match frr_verbs::grammar::Input::parse(entry, operands, options) {
        Ok(_) if req.help => out.emit(meta::verb_help(entry)),
        Ok(input) => {
            out.emit(run_verb(&input, cwd, network));
            *handoff = Some(input);
        }
        Err(detail) => usage(out, "bad_input", &detail, None),
    }
}

fn reserved(req: &Req, entry: &VerbEntry, out: &mut Out) {
    if req.help {
        return out.emit(meta::verb_help(entry));
    }
    if cfg!(feature = "mut-cli-release-as-unknown") {
        eprintln!("MUTANT_ACTIVATED: mut-cli-release-as-unknown (release path reported unknown)");
        return usage(
            out,
            "unknown_verb",
            &format!("`{}` is not a registered verb", entry.verb.name.0),
            None,
        );
    }
    out.emit(refuse(
        entry,
        None,
        RC_RELEASE_ONLY,
        "release paths are human-only; frr adds no authority (ID-51, ID-20)",
    ));
}

/// Dispatch consumes only the checked request. In particular a transport
/// cannot look up a key or operation in a second interpretation of argv.
fn run_verb(
    input: &Input<'_>,
    cwd: &std::path::Path,
    network: Option<crate::net::Reader<'_>>,
) -> Emit {
    if let Some(reader) = network {
        return reader.serve(input);
    }
    if let Some(result) = crate::regime::local(input, cwd) {
        return result;
    }
    if let Some(result) = crate::interpret::local(input, cwd) {
        return result;
    }
    if let Some(result) = crate::query::local(input) {
        return result;
    }
    if let Some(result) = crate::r1::local(input).or_else(|| crate::xwalk::local(input)) {
        return result;
    }
    if let Some(result) = crate::net::local(input) {
        return result;
    }
    disconnected(input.entry(), input.fields()["op"].as_str())
}

fn disconnected(entry: &VerbEntry, op: Option<&str>) -> Emit {
    if entry.verb.kind != VerbKind::Read {
        refuse(
            entry,
            op,
            612,
            "no frrd at M0: mutating verbs need a live session (BD-0164)",
        )
    } else {
        read_without_frrd(entry, op)
    }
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
    out.emit(usage_reply(kind, detail, hint));
}

pub(crate) fn usage_reply(kind: &str, detail: &str, hint: Option<&str>) -> Emit {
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
    e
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
