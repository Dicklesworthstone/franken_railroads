//! Local, read-only interpretation of registered fixtures: the synthetic
//! freight table and the committed excerpts of Week-0 captures (AgTransport,
//! STB EP 724 and FRA Form 71 records, public domain). No request is submitted, no
//! journal key allocated and no admission minted.
use frr_ingest::{excerpts::Excerpts, fixture::Fixtures};
use frr_verbs::grammar::{Input, Readiness};
use serde_json::json;

use crate::out::Emit;
use crate::table::{refuse, verb_mode};

pub(crate) fn local(input: &Input<'_>) -> Option<Emit> {
    let entry = input.entry();
    if entry.verb.name.0 != "src.interpret" || input.readiness() == Readiness::Probe {
        return None;
    }
    let fields = input.fields().as_object()?;
    let snapshot = fields.get("snapshot")?.as_str()?;
    let parser = fields.get("parser")?.as_str()?;
    // NeedsKey is a draft for transport. It can be evaluated locally since
    // this path never submits a job or writes a store. Leave richer requests
    // (scope, region, output, rebuild) to the daemon.
    if fields
        .keys()
        .any(|k| !matches!(k.as_str(), "snapshot" | "parser" | "key"))
    {
        return None;
    }
    let synthetic = !frr_ingest::excerpts::handles(parser);
    let result = if synthetic {
        Fixtures::load().and_then(|mut fixtures| fixtures.interpret(snapshot, parser))
    } else {
        Excerpts::load().and_then(|mut excerpts| excerpts.interpret(snapshot, parser))
    };
    let mut output = match result {
        Ok(record) => Emit::ok(
            "frr.src.interpret",
            json!({
                "verb":entry.verb.name.0, "synthetic":synthetic, "admitted":false,
                "interpretation_id":record.id().0,
                "interpretation":{
                    "snapshot":record.snapshot, "parser":record.parser.0,
                    "schema":record.schema, "canonical":record.canonical.0
                }
            }),
        ),
        Err(error) => {
            let mut output = refuse(entry, None, error.code.raw(), &error.detail);
            output.data["parse_refusal"] = json!({
                "code":error.code, "row":error.row, "detail":error.detail
            });
            output.next.clear();
            output
        }
    };
    output.event = entry.event.clone();
    output.mode = verb_mode(entry);
    Some(output)
}
