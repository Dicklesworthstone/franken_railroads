//! Read-only interpretation of registered fixtures. No journal submission
//! or admission. The publisher test has no public excerpt registration.
use frr_ingest::{
    excerpts::{self, Excerpts},
    fixture::Fixtures,
};
use frr_verbs::grammar::{Input, Readiness};
use serde_json::json;

use crate::out::Emit;
use crate::table::{refuse, usage_reply, verb_mode};

pub mod rebuild;

pub(crate) fn local(input: &Input<'_>, cwd: &std::path::Path) -> Option<Emit> {
    let entry = input.entry();
    if entry.verb.name.0 != "src.interpret" || input.readiness() == Readiness::Probe {
        return None;
    }
    // The network-off launcher enters its staged store before exec.
    // Neither an argument nor a repository locator can choose another root.
    if let Some(result) = rebuild::rebuild(input, cwd) {
        let mut output = match result {
            Ok(data) => Emit::ok("frr.src.interpret", data),
            Err(rebuild::Fault::Usage) => {
                return Some(usage_reply(
                    "bad_input",
                    "an offline rebuild requires both switches and an exact registered scope and region",
                    Some("frr src interpret --rebuild --offline --scope golden"),
                ));
            }
            // Only a fully measured rebuild can be served locally. Keep
            // the ordinary M0 refusal for unavailable operations until
            // the dedicated CV-6 rebuild errors have catalogue entries.
            Err(_) => return None,
        };
        output.event = entry.event.clone();
        output.mode = verb_mode(entry);
        return Some(output);
    }
    let fields = input.fields().as_object()?;
    let snapshot = fields.get("snapshot")?.as_str()?;
    let parser = fields.get("parser")?.as_str()?;
    // NeedsKey is a draft for transport. It can be evaluated locally since
    // this path never submits a job or writes a store. Leave richer requests
    // with extra output or service selectors to the daemon.
    if fields
        .keys()
        .any(|k| !matches!(k.as_str(), "snapshot" | "parser" | "key"))
    {
        return None;
    }
    let isolated = excerpts::publisher_test(snapshot, parser, |file| {
        // The harness runs Cab in its artifact directory, which can
        // be on another volume. Only the test runner's explicit
        // source root may supply this file. Never search a live store.
        let root = std::path::PathBuf::from(std::env::var_os("E2E_REPO")?);
        if !root.is_absolute() {
            return None;
        }
        let path = root
            .join("fixtures/ingest/SRC-US-094/1.0/quarantine")
            .join(file);
        let meta = path.symlink_metadata().ok()?;
        if !meta.is_file() || meta.len() > 64 * 1024 {
            return None;
        }
        std::fs::read(path).ok()
    });
    let quarantine = isolated.is_some();
    let synthetic = !quarantine && !excerpts::handles(parser);
    let result = if let Some(answer) = isolated {
        answer
    } else if synthetic {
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
    if quarantine && output.exit == 0 {
        output.data["quarantined_test_only"] = json!(true);
    }
    output.event = entry.event.clone();
    output.mode = verb_mode(entry);
    Some(output)
}
