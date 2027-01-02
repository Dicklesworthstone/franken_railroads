//! Generated wire schemas (one JSON Schema per verb input and output, one envelope schema per
//! event) and the `robot-docs` view, all from the registry. `schemas/` holds the checked-in output;
//! regeneration must be byte-identical.

use std::collections::BTreeMap;

use frr_core::ids::SchemaId;
use serde_json::{Value, json};

use crate::envelope::{HARD_FALSE_FLAGS, TOKEN_ESTIMATOR};
use crate::registry::{
    CursorKind, JobRule, Registry, ResultProjection, SubjectTable, VerbEntry, VerbKind, cli_name,
    mcp_tool_name,
};

const DRAFT: &str = "https://json-schema.org/draft/2020-12/schema";

/// `schemas/` file name for a schema id: `frr.world.new.input/1` → `frr.world.new.input.v1.json`.
pub fn file_name(id: &SchemaId) -> String {
    let s = id.to_string();
    let (name, version) = s.rsplit_once('/').expect("schema ids render name/version");
    format!("{name}.v{version}.json")
}

fn kind_wire(k: VerbKind) -> &'static str {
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

/// The verb's input schema: declared flags, the `op` subcommand enum, the idempotency key, paging
/// and the token budget.
pub fn input_schema(e: &VerbEntry) -> Value {
    if e.forms.is_empty() {
        return base_input(e, &e.flags, &e.verb.input);
    }
    let mut schema = base_input(e, &[], &e.verb.input);
    crate::grammar::extend_schema(e, &mut schema);
    schema
}

fn base_input(e: &VerbEntry, flags: &[String], id: &SchemaId) -> Value {
    let mut props = serde_json::Map::new();
    let mut required = Vec::new();
    if !e.ops.is_empty() {
        props.insert(
            "op".into(),
            json!({"enum": e.ops.iter().map(|o| o.name.clone()).collect::<Vec<_>>()}),
        );
        required.push("op".to_owned());
    }
    for f in flags {
        props.insert(
            f.trim_start_matches('-').replace('-', "_"),
            json!({"type": "string"}),
        );
    }
    let keyed = if id == &e.verb.input {
        e.verb.idem.takes_key
    } else {
        e.v1_takes_key
    };
    if keyed {
        props.insert("key".into(), json!({"type": "string", "minLength": 1}));
        required.push("key".to_owned());
    }
    let paging = if id == &e.verb.input {
        e.verb.paging
    } else {
        e.v1_paging
    };
    if let Some(p) = paging {
        props.insert("limit".into(), json!({"type": "integer", "minimum": 1, "maximum": p.limit_max, "default": p.limit_default}));
        let cursor = match p.cursor {
            CursorKind::Page => "page",
            CursorKind::Report => "report",
        };
        props.insert(
            "cursor".into(),
            json!({"type": "string", "x-frr-cursor": cursor}),
        );
    }
    if let Some(b) = e.verb.budget {
        props.insert("max_tokens".into(), json!({"type": "integer", "minimum": 1, "maximum": b.max_tokens, "default": b.max_tokens}));
    }
    json!({
        "$schema": DRAFT,
        "$id": id.to_string(),
        "title": format!("{} input", e.verb.name.0),
        "type": "object",
        "additionalProperties": false,
        "properties": props,
        "required": required,
    })
}

/// The verb's output (`data`) schema. Every field is a Claim, a `ClaimRef`, a typed protocol scalar
/// with a range, or a non-quantity type; validation refuses anything else (`NakedQuantity`).
pub fn output_schema(e: &VerbEntry) -> Value {
    let mut props = serde_json::Map::new();
    for f in &e.output_fields {
        let s = match f.ty.as_str() {
            "claim" => json!({"$ref": "frr.claim/1"}),
            "claim_ref" => json!({"type": "string", "x-frr": "claim_ref"}),
            "bool" => json!({"type": "boolean"}),
            t if t.starts_with("protocol_") => {
                json!({"type": "integer", "minimum": f.min, "maximum": f.max, "x-frr": t})
            }
            t => json!({"type": "string", "x-frr": t}),
        };
        props.insert(f.name.clone(), s);
    }
    json!({
        "$schema": DRAFT,
        "$id": e.verb.output.to_string(),
        "title": format!("{} output", e.verb.name.0),
        "type": "object",
        "properties": props,
    })
}

/// The envelope schema for one event: the four flags and `effect.execution_authorized` are
/// `const: false`, and `data` refers to the event's output schema.
pub fn envelope_schema(e: &VerbEntry) -> Value {
    event_schema(
        e,
        &e.event.to_string(),
        &e.verb.name.0,
        json!({"$ref":e.verb.output.to_string()}),
    )
}

// A single verb can emit several event types. They share its modes and
// the same authority boundary, but each event has its own data contract.
fn event_schema(e: &VerbEntry, event: &str, name: &str, data: Value) -> Value {
    let flags: serde_json::Map<String, Value> = HARD_FALSE_FLAGS
        .iter()
        .map(|f| ((*f).to_owned(), json!({"const": false})))
        .collect();
    json!({
        "$schema": DRAFT,
        "$id": event,
        "title": format!("{name} envelope"),
        "type": "object",
        "required": ["v", "event", "req", "mode", "anchor", "reality", "data", "flags", "effect", "budget", "page", "warnings", "next_actions", "replayed"],
        "properties": {
            "v": {"const": 1},
            "event": {"const": event},
            "req": {"type": "string"},
            "world": {"type": ["string", "null"]},
            "mode": {"enum": e.verb.modes.iter().map(|m| crate::envelope::mode_wire(*m)).collect::<Vec<_>>()},
            "target": {"enum": ["sandbox", "real", null]},
            "anchor": {"type": "object", "required": ["belief_rev", "snapshot"]},
            "reality": {"oneOf": [{"const": "no-claim"}, {"type": "object", "required": ["calibrated"]}]},
            "provider_lane": {"type": ["string", "integer", "null"]},
            "data": data,
            "certificate": {"type": ["string", "null"]},
            "flags": {"type": "object", "additionalProperties": false, "required": HARD_FALSE_FLAGS, "properties": flags},
            "effect": {
                "type": "object",
                "required": ["execution_authorized"],
                "properties": {"execution_authorized": {"const": false}, "release": {"type": ["string", "null"]}},
            },
            "budget": {"type": "object", "properties": {"estimator": {"const": TOKEN_ESTIMATOR}, "est_tokens": {"type": "integer", "minimum": 0}}},
            "page": {"type": "object"},
            "warnings": {"type": "array"},
            "next_actions": {"type": "array"},
            "replayed": {"type": "boolean"},
        },
    })
}

fn pretty(v: &Value) -> String {
    serde_json::to_string_pretty(v).expect("schema values serialize") + "\n"
}

/// Every generated file: `verbs/<id>.json` for inputs and outputs, `envelope/<event>.json`.
pub fn generate(reg: &Registry) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for e in &reg.verbs {
        if !e.forms.is_empty() {
            // /2 changes wire types and required arguments. Keep /1
            // addressable for replay and compare both against checkout.
            let previous = SchemaId::new(e.verb.input.name(), 1).expect("checked schema name");
            out.insert(
                format!("verbs/{}", file_name(&previous)),
                pretty(&base_input(e, &e.v1_flags, &previous)),
            );
        }
        out.insert(
            format!("verbs/{}", file_name(&e.verb.input)),
            pretty(&input_schema(e)),
        );
        out.insert(
            format!("verbs/{}", file_name(&e.verb.output)),
            pretty(&output_schema(e)),
        );
        out.insert(
            format!("envelope/{}", file_name(&e.event)),
            pretty(&envelope_schema(e)),
        );
        if e.verb.name.0 == "run.until" {
            // §31.5 and §31.9: the next-decision event is discoverable
            // before a live world or a registry of DP kinds is available.
            let data = json!({
                "type":"object", "required":["pending"],
                "properties":{"pending":{"type":"array","items":{
                    "type":"object",
                    "required":["dp","kind","desk","answer_by","default","brief","rev"],
                    "properties":{
                        "dp":{"type":"string"}, "kind":{"type":"string"},
                        "desk":{"type":"string"}, "answer_by":{"type":"string"},
                        "default":{"type":"string"}, "brief":{"type":"string"},
                        "rev":{"type":"integer","minimum":0}
                    }
                }}}
            });
            let schema = event_schema(e, "frr.dp.batch/1", "decision point batch", data);
            out.insert("envelope/frr.dp.batch.v1.json".into(), pretty(&schema));
        }
    }
    out
}

/// Files whose checked-in bytes (`have`: relative path → text) differ from regeneration, plus
/// missing and extra files.
pub fn check_schemas(reg: &Registry, have: &BTreeMap<String, String>) -> Vec<String> {
    let want = generate(reg);
    let mut diff: Vec<String> = want
        .iter()
        .filter(|(rel, text)| have.get(*rel) != Some(*text))
        .map(|(rel, _)| rel.clone())
        .collect();
    diff.extend(have.keys().filter(|rel| !want.contains_key(*rel)).cloned());
    diff.sort();
    diff
}

/// Envelope schemas (generated) whose flag or effect fields are not `const: false`.
pub fn flags_not_const(files: &BTreeMap<String, String>) -> Vec<String> {
    files
        .iter()
        .filter(|(rel, _)| rel.starts_with("envelope/"))
        .filter(|(_, text)| {
            let v: Value = serde_json::from_str(text).unwrap_or(Value::Null);
            let flags_ok = HARD_FALSE_FLAGS
                .iter()
                .all(|f| v["properties"]["flags"]["properties"][f]["const"] == json!(false));
            let effect_ok = v["properties"]["effect"]["properties"]["execution_authorized"]["const"]
                == json!(false);
            !(flags_ok && effect_ok)
        })
        .map(|(rel, _)| rel.clone())
        .collect()
}

/// The `robot-docs` view: each verb with its renderings, kind, surfaces, projection, admin mark,
/// provenance label and capability status (`present`, `missing` or `unlinked`).
pub fn robot_docs(reg: &Registry, subjects: &SubjectTable) -> Value {
    let rows: Vec<Value> = reg
        .verbs
        .iter()
        .map(|e| {
            let v = &e.verb;
            let status = match e.capability.as_ref().map(|c| subjects.get(c)) {
                None => "unlinked",
                Some(Some(true)) => "present",
                Some(_) => "missing",
            };
            let mut row = json!({
                "verb": v.name.0,
                "cli": cli_name(&v.name.0),
                "mcp": v.surfaces.mcp.then(|| mcp_tool_name(&v.name.0)),
                "ops": e.ops.iter().map(|o| o.name.clone()).collect::<Vec<_>>(),
                "cluster": v.cluster.0,
                "kind": kind_wire(v.kind),
                "admin": v.kind == VerbKind::Admin,
                "surfaces": {"cli": v.surfaces.cli, "mcp": v.surfaces.mcp, "tui": v.surfaces.tui, "annex": v.surfaces.annex},
                "projection": projection_wire(v.projection),
                "job": match v.job { JobRule::Inline => json!("inline"), JobRule::Job { retry_after_ms } => json!({"retry_after_ms": retry_after_ms}) },
                "label": e.provenance.label.clone().unwrap_or_else(|| "DESIGN".into()),
                "origin": e.provenance.origin,
                "capability": e.capability,
                "capability_status": status,
                "input": v.input.to_string(),
                "output": v.output.to_string(),
                "event": e.event.to_string(),
            });
            if !e.forms.is_empty() {
                row["grammar"] = crate::grammar::discovery(e);
            }
            row
        })
        .collect();
    json!({"schema": "frr.robot-docs/1", "verbs": rows})
}
