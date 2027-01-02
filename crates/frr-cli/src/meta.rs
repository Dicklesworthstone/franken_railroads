//! Meta commands generated from the registry: `frr verbs` (also `frr --help`), `frr robot-docs`,
//! `frr robot schema <id>`, `frr <verb> --help` and bare `frr` (triage).

use std::collections::BTreeMap;

use frr_core::ids::FieldPath;
use frr_core::refusal::actor_refusal_codes;
use frr_verbs::registry::VerbEntry;
use frr_verbs::{JobRule, Omitted, ResultProjection, VerbKind, est_tokens};
use serde_json::{Value, json};

use crate::out::{Emit, build, intent, meta_event, refusal_json, refusal_row};
use crate::table::{cli_words, criteria, is_release_only, registry};
use crate::{Context, doctor};

pub(crate) fn kind_wire(k: VerbKind) -> &'static str {
    match k {
        VerbKind::Read => "read",
        VerbKind::Run => "run",
        VerbKind::Prepare => "prepare",
        VerbKind::Admin => "admin",
    }
}

fn projection_wire(p: ResultProjection) -> &'static str {
    match p {
        ResultProjection::Actor => "actor",
        ResultProjection::Discovery => "discovery",
        ResultProjection::Evaluator => "evaluator",
    }
}

/// `present`, `missing`, or `unlinked` (no criterion named) from BD-0047's inventory.
pub(crate) fn capability_status(e: &VerbEntry) -> &'static str {
    match e.capability.as_ref().map(|c| criteria().get(c)) {
        None => "unlinked",
        Some(Some(true)) => "present",
        Some(_) => "missing",
    }
}

fn label(e: &VerbEntry) -> String {
    e.provenance
        .label
        .clone()
        .unwrap_or_else(|| "DESIGN".into())
}

fn verb_row(e: &VerbEntry) -> Value {
    let v = &e.verb;
    json!({
        "verb": v.name.0,
        "cli": format!("frr {}", cli_words(&v.name.0)),
        "cluster": v.cluster.0,
        "kind": kind_wire(v.kind),
        "admin": v.kind == VerbKind::Admin,
        "surfaces": {"cli": v.surfaces.cli, "mcp": v.surfaces.mcp, "tui": v.surfaces.tui, "annex": v.surfaces.annex},
        "projection": projection_wire(v.projection),
        "label": label(e),
        "ops": e.ops.iter().map(|o| json!({"op": o.name, "kind": kind_wire(o.kind)})).collect::<Vec<_>>(),
    })
}

/// `frr verbs [--cluster <c>]` and `frr --help`: every registry row, ops under their verb.
pub(crate) fn verbs(cluster: Option<&str>) -> Emit {
    let reg = registry();
    let rows: Vec<Value> = reg
        .verbs
        .iter()
        .filter(|e| cluster.is_none_or(|c| e.verb.cluster.0 == c))
        .map(verb_row)
        .collect();
    let counts = reg.cluster_counts();
    let shown: BTreeMap<&String, &usize> = counts
        .iter()
        .filter(|(c, _)| cluster.is_none_or(|x| x == c.as_str()))
        .collect();
    let mut e = Emit::ok(
        "frr.verbs",
        json!({
            "cluster": cluster,
            "count": rows.len(),
            "clusters": shown,
            "max_cluster": shown.values().copied().max().copied().unwrap_or(0),
            "verbs": rows,
        }),
    );
    e.next = vec![intent(
        "robot-docs",
        meta_event("frr.robot.docs.input"),
        "frr robot-docs".into(),
        "the whole registry with schemas, refusals and capability status",
    )];
    e
}

/// The refusals a verb can return at M0: its registered ones and the dispatcher's own.
fn m0_refusals(e: &VerbEntry) -> Vec<u16> {
    let mut codes: Vec<u16> = e.verb.refusals.iter().map(|c| c.raw()).collect();
    if let (_, Some(code)) = m0_expectation(e) {
        codes.push(code);
    }
    if e.verb.name.0 == "src.query" {
        codes.extend([250, 251, 275, 302, 525]);
    }
    codes.sort_unstable();
    codes.dedup();
    codes
}

/// What the M0 dispatcher does with this verb: (exit, refusal).
pub(crate) fn m0_expectation(e: &VerbEntry) -> (u8, Option<u16>) {
    if is_release_only(e) {
        (7, Some(312))
    } else if e.verb.kind != VerbKind::Read {
        (4, Some(612))
    } else {
        (0, None)
    }
}

fn placeholder(flag: &str) -> String {
    format!("{}:demo", flag.trim_start_matches("--").replace('-', "_"))
}

/// Two examples generated from the registry row, each with the outcome the M0 dispatcher gives
/// (CI-checked by `help_has_two_examples_and_refusals`). Registry `Example` rows (fixture plus
/// golden, PO-CAB-10) replace these once BD-0056's fixtures exist.
fn examples(e: &VerbEntry, grammar: Option<&Value>) -> Vec<Value> {
    let (exit, refusal) = m0_expectation(e);
    let expect = json!({"exit": exit, "refusal": refusal.map(|c| format!("RC-{c}"))});
    if let Some(grammar) = grammar {
        return grammar["examples"]
            .as_array()
            .expect("typed samples")
            .iter()
            .cloned()
            .map(|mut sample| {
                sample["expect"] = expect.clone();
                sample["source"] = json!("generated");
                sample
            })
            .collect();
    }
    let mut base = format!("frr {}", cli_words(&e.verb.name.0));
    if let Some(op) = e.ops.first() {
        base.push(' ');
        base.push_str(&op.name);
    }
    let first = e
        .flags
        .first()
        .map(|f| format!(" {f} {}", placeholder(f)))
        .unwrap_or_default();
    let all: String = e
        .flags
        .iter()
        .map(|f| format!(" {f} {}", placeholder(f)))
        .collect();
    vec![
        json!({"argv": format!("{base}{first}"), "expect": expect, "source": "generated"}),
        json!({"argv": format!("{base}{all} --robot"), "expect": expect, "source": "generated"}),
    ]
}

/// `frr <verb> --help`.
pub(crate) fn verb_help(e: &VerbEntry) -> Emit {
    let v = &e.verb;
    let grammar = (!e.forms.is_empty()).then(|| frr_verbs::grammar::discovery(e));
    let schema = frr_verbs::schema::input_schema(e);
    let inputs: Vec<Value> = schema["properties"]
        .as_object()
        .map(|props| {
            props
                .iter()
                .map(|(name, p)| {
                    let ty = p["type"].as_str().or_else(|| p["$ref"].as_str())
                        .unwrap_or(if p.get("oneOf").is_some() { "oneOf" } else { "object" });
                    json!({"field": name, "type": ty, "unit": if ty.starts_with("protocol_") { ty } else { "none" }})
                })
                .collect()
        })
        .unwrap_or_default();
    let refusals: Vec<Value> = m0_refusals(e)
        .into_iter()
        .map(|c| refusal_json(refusal_row(c)))
        .collect();
    let local = crate::regime::help(&v.name.0)
        .or_else(|| crate::query::help(&v.name.0))
        .or_else(|| crate::xwalk::help(&v.name.0));
    let (purpose, samples) = local.unwrap_or_else(|| {
        let purpose = format!(
            "{} verb `{}` in cluster `{}`: takes {} and returns {} (purpose text is generated from the \
             registry row; the registry carries no prose yet)",
            kind_wire(v.kind),
            v.name.0,
            v.cluster.0,
            v.input,
            v.output
        );
        (purpose, examples(e, grammar.as_ref()))
    });
    let authority = frr_verbs::seeds::authority_help(v);
    let mut em = Emit::ok(
        "frr.help",
        json!({
            "verb": v.name.0,
            "cli": format!("frr {}", cli_words(&v.name.0)),
            "purpose": purpose,
            "input_schema": v.input.to_string(),
            "output_schema": v.output.to_string(),
            "inputs": inputs,
            "flags": e.flags,
            "examples": samples,
            "refusals": refusals,
            "modes": v.modes.iter().map(|m| frr_verbs::envelope::mode_wire(*m)).collect::<Vec<_>>(),
            "authority": authority,
            "capability": e.capability,
            "capability_status": capability_status(e),
            "label": label(e),
            "job": match v.job { JobRule::Inline => json!("inline"), JobRule::Job { retry_after_ms } => json!({"retry_after_ms": retry_after_ms}) },
        }),
    );
    if let Some(grammar) = grammar {
        em.data["forms"] = grammar["forms"].clone();
        em.data["bindings"] = grammar["bindings"].clone();
    }
    em.next = vec![
        intent(
            "robot-schema",
            meta_event("frr.robot.schema.input"),
            format!("frr robot schema {}", v.input),
            "the input schema",
        ),
        intent(
            "doctor",
            meta_event("frr.doctor.input"),
            "frr doctor".into(),
            "check what this environment can serve",
        ),
    ];
    em
}

/// `frr robot schema <id>`: one generated schema (verb input/output or envelope).
pub(crate) fn robot_schema(id: &str) -> Option<Emit> {
    frr_verbs::schema::generate(registry())
        .into_iter()
        .find_map(|(path, text)| {
            let v: Value = serde_json::from_str(&text).ok()?;
            (v["$id"].as_str() == Some(id)).then(|| {
                Emit::ok(
                    "frr.robot.schema",
                    json!({"id": id, "path": path, "schema": v}),
                )
            })
        })
}

fn capabilities() -> Value {
    let (present, missing): (Vec<_>, Vec<_>) = criteria().iter().partition(|(_, p)| **p);
    json!({
        "present": present.iter().map(|(k, _)| k).collect::<Vec<_>>(),
        "missing": missing.iter().map(|(k, _)| k).collect::<Vec<_>>(),
        "source": "crates/frr-harness/data/criteria.toml (BD-0047)",
    })
}

fn missing_section(what: &str, owner: &str) -> Value {
    json!({"status": "missing", "detail": format!("no {what} registry exists at M0"), "owner": owner})
}

/// The full robot-docs document, sections in the order they are dropped under a budget.
fn robot_docs_sections(ctx: &Context) -> Vec<(&'static str, Value)> {
    let reg = registry();
    let docs = frr_verbs::schema::robot_docs(reg, criteria());
    // Actor-facing codes only: 7xx private-actuation outcomes never render into an actor-facing
    // refusal list (PO-KERN-16).
    let refusals: Vec<Value> = actor_refusal_codes()
        .iter()
        .map(|c| refusal_json(refusal_row(c.raw())))
        .collect();
    // The binary may be run outside the checkout, or against a newer
    // registry. Label its installed documentation and local file separately.
    let file = crate::doctor::POLICY_MATRIX_REL;
    let matrix = match frr_verbs::seeds::authority_catalogue() {
        Ok(catalog) => {
            let local = match ctx.repo_root().map(|root| std::fs::read(root.join(file))) {
                None => "outside-repository",
                Some(Err(e)) if e.kind() == std::io::ErrorKind::NotFound => "missing",
                Some(Err(_)) => "unreadable",
                Some(Ok(bytes))
                    if frr_core::Digest::hash(&bytes).to_string() == catalog["matrix"] =>
                {
                    "matches"
                }
                Some(Ok(_)) => "different",
            };
            json!({"status":"present","file":file,"local_registry":local,
                "installed":catalog,"markdown":include_str!("../../../docs/authz/matrix.md")})
        }
        Err(detail) => json!({"status":"unavailable","file":file,"detail":detail}),
    };
    let consolidated: Vec<Value> = reg
        .consolidated
        .iter()
        .map(|c| json!({"spelling": c.spelling, "verb": c.form.verb.0, "flag": c.form.flag, "op": c.form.op}))
        .collect();
    vec![
        ("refusals", json!(refusals)),
        ("verbs", docs["verbs"].clone()),
        ("capabilities", capabilities()),
        ("consolidated", json!(consolidated)),
        ("matrix", matrix),
        ("desks", missing_section("desk", "WP-31")),
        ("dp_kinds", missing_section("DP-kind", "BD-0164")),
    ]
}

fn section_count(v: &Value) -> u32 {
    let n = match v {
        Value::Array(a) => a.len(),
        Value::Object(o) => o.len(),
        _ => 1,
    };
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// `frr robot-docs [--max-tokens N] [--section S]`.
pub(crate) fn robot_docs(ctx: &Context, max_tokens: Option<u32>, section: Option<&str>) -> Emit {
    let mut sections = robot_docs_sections(ctx);
    if let Some(s) = section {
        sections.retain(|(k, _)| *k == s);
    }
    let names: Vec<String> = registry()
        .verbs
        .iter()
        .map(|e| e.verb.name.0.clone())
        .collect();
    let assemble = |kept: &[(&str, Value)], compact_verbs: bool| {
        let mut m = serde_json::Map::new();
        m.insert("schema".into(), json!("frr.robot-docs/1"));
        for (k, v) in kept {
            m.insert((*k).to_owned(), v.clone());
        }
        if compact_verbs {
            m.insert("verb_names".into(), json!(names));
        }
        Value::Object(m)
    };
    let mut kept = sections.clone();
    let mut omitted: Vec<Omitted> = Vec::new();
    let mut compact = false;
    let fits = |data: &Value, omitted: &[Omitted]| {
        let Some(max) = max_tokens else { return true };
        let mut e = Emit::ok("frr.robot.docs", data.clone());
        e.budget = Some((!omitted.is_empty(), omitted.to_vec()));
        est_tokens(&build(&[], e).0.to_string()) <= max
    };
    while !fits(&assemble(&kept, compact), &omitted) && !kept.is_empty() {
        let (k, v) = kept.remove(0);
        if k == "verbs" {
            compact = true;
        }
        omitted.push(Omitted {
            path: FieldPath(k.to_owned()),
            count: section_count(&v),
            fetch: intent(
                "robot-docs",
                meta_event("frr.robot.docs.input"),
                format!("frr robot-docs --section {k}"),
                "fetch the omitted section",
            ),
        });
    }
    if compact && !fits(&assemble(&kept, true), &omitted) {
        compact = false;
    }
    let mut e = Emit::ok("frr.robot.docs", assemble(&kept, compact));
    e.budget = Some((!omitted.is_empty(), omitted));
    e
}

/// Bare `frr`: what needs attention and which capabilities are present or missing.
pub(crate) fn triage(ctx: &Context) -> Emit {
    let missing = |source: &str, owner: &str| json!({"source": source, "status": "missing-capability", "owner": owner, "items": []});
    let (gates, gate_action) = doctor::attention(ctx);
    let caps = capabilities();
    let mut e = Emit::ok(
        "frr.triage",
        json!({
            "milestone": "M0",
            "attention": [
                missing("open_dps_near_answer_by", "BD-0164 (frrd)"),
                missing("refusals_awaiting_repair", "BD-0054 (journal)"),
                missing("budgets_near_limit", "BD-0164 (frrd)"),
                gates,
                missing("stale_feeds_real_modes", "real modes (M2+)"),
                missing("open_campaigns", "WP-31"),
            ],
            "capabilities": {
                "present": caps["present"].as_array().map_or(0, Vec::len),
                "missing": caps["missing"].as_array().map_or(0, Vec::len),
                "missing_keys": caps["missing"],
                "present_keys": caps["present"],
            },
        }),
    );
    e.next = vec![
        intent(
            "doctor",
            meta_event("frr.doctor.input"),
            "frr doctor".into(),
            "environment checks and the unmet exit uses",
        ),
        intent(
            "robot-docs",
            meta_event("frr.robot.docs.input"),
            "frr robot-docs".into(),
            "learn every verb, refusal and capability",
        ),
        intent(
            "verbs",
            meta_event("frr.verbs.input"),
            "frr verbs".into(),
            "list the registered verbs",
        ),
    ];
    e.next.extend(gate_action);
    e
}

/// `frr next`: the typed intents an agent should consider now (triage's next actions, rendered).
pub(crate) fn next(ctx: &Context) -> Emit {
    let t = triage(ctx);
    let intents: Vec<Value> = t
        .next
        .iter()
        .map(|a| json!({"verb": a.verb.0, "render": a.render, "why": a.why}))
        .collect();
    let mut e = Emit::ok("frr.next", json!({"intents": intents}));
    e.next = t.next;
    e
}
