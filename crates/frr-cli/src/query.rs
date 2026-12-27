//! Explicit, offline, synthetic Waybill examples. All other selectors, review
//! requests and page cursors retain the normal daemon routing.
use crate::{
    out::Emit,
    table::{refuse, verb_mode},
};
use frr_ingest::{
    query::InformationCut,
    query::fixture::{Fixture, capabilities, mass_request},
    schema::freight_schema,
};
use frr_verbs::grammar::{Input, Readiness};
use serde_json::{Value, json};

pub(crate) fn help(verb: &str) -> Option<(String, Vec<Value>)> {
    if verb != "src.query" {
        return None;
    }
    let examples = ["a", "b"].map(|desk| {
        json!({
            "argv":format!("frr src query --source SRC-US-066 --at fixture:desk-{desk}:t2 --robot"),
            "expect":{"exit":0,"refusal":null},"source":"fixture"
        })
    });
    let purpose = "Read a Waybill source as known to a desk. Compare both desks at t2 in this \
        synthetic example. Try t1, t3, dated, hindcast, unwitnessed, no-basis or withdrawn \
        in place of t2. Other sources require frrd.";
    Some((purpose.into(), examples.into()))
}

pub(crate) fn local(input: &Input<'_>) -> Option<Emit> {
    let entry = input.entry();
    if entry.verb.name.0 != "src.query" || input.readiness() == Readiness::Probe {
        return None;
    }
    let fields = input.fields().as_object()?;
    if fields
        .keys()
        .any(|key| !matches!(key.as_str(), "source" | "at"))
    {
        return None;
    }
    let source = fields.get("source")?.as_str()?;
    if source != freight_schema().source.as_str() {
        return None;
    }
    let name = fields.get("at")?.as_str()?.strip_prefix("fixture:")?;
    let result = Fixture::load().and_then(|mut replay| {
        let (desk, at) = replay.request(name)?;
        let grants = capabilities(false);
        let session = desk.session(&grants);
        let (answer, claim) = if matches!(at.information(), InformationCut::PublicHindcast { .. }) {
            let (answer, claim) = replay.archive.reconstruct(session, &at, mass_request)?;
            let summary = json!({
                "id": claim.id().digest(),
                "class": claim.class(),
                "colour": claim.colour(),
                "value": claim.value(),
                "cut": claim.provenance().cut().digest(),
                "reconstructed_first_known": answer.cut.reconstructed_first_known(),
            });
            (answer, Some(summary))
        } else {
            (replay.archive.query(session, &at)?, None)
        };
        Ok(json!({
            "verb": "src.query", "source": source, "served": true, "synthetic": true,
            "at": at, "admission": answer.admission.0, "record": answer.record,
            "cut": answer.id.digest(),
            "reconstructed_first_known": answer.cut.reconstructed_first_known(),
            "lane": answer.access.taint().lane(), "answer_digest": answer.output_digest,
            "table_digest": answer.table.digest.0, "rows": answer.table.rows, "claim": claim,
        }))
    });
    let mut response = match result {
        Ok(data) => Emit::ok("frr.src.query", data),
        Err(err) => {
            let registered = err.refusal()?;
            let mut out = refuse(
                entry,
                None,
                registered.code.raw(),
                "synthetic source unavailable for this evidence cut",
            );
            out.data["synthetic"] = json!(true);
            out.next.clear();
            out
        }
    };
    response.event = entry.event.clone();
    response.mode = verb_mode(entry);
    Some(response)
}
