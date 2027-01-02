//! BD-0033. Read-only comparison of registered public excerpts. A frame
//! is content-addressed. It can be recomputed across Cab processes without
//! trusting a caller's saved receipt, a file path or a session cache.
use crate::{
    out::{Emit, intent},
    table::{read_without_frrd, usage_reply, verb_mode},
};
use frr_core::Digest;
use frr_ingest::xwalk::{
    Fault, Mirror, Status,
    fixtures::{MISSING_YARD, SPEC, Trial, transition},
};
use frr_verbs::grammar::{Input, Readiness};
use serde_json::{Map, Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Usage,
    Evidence(Fault),
}

impl From<Fault> for Error {
    fn from(f: Fault) -> Self {
        Self::Evidence(f)
    }
}

pub(crate) fn help(verb: &str) -> Option<(String, Vec<Value>)> {
    if verb != "src.compare" {
        return None;
    }
    let examples = [SPEC, MISSING_YARD].map(|spec| {
        json!({
            "argv":format!("frr src compare --freeze-frame {spec} --robot"),
            "expect":{"exit":0,"refusal":null},"source":"fixture"
        })
    });
    let purpose = "Compare four BNSF filings with eight EP 724 mirrors offline. The second example \
        removes one yard as a control. Use the returned frame and cut with --mirror SRC-US-042 \
        through SRC-US-049. Add --cells receipt for the canonical rows. For the 2025 BNSF R-1 \
        workbook use --operands 720AD,755L104. Without a common population witness the result \
        is a scope discrepancy. Check data.served before using an answer. A fixture comparison \
        grants no admission.";
    Some((purpose.into(), examples.into()))
}

pub(crate) fn local(input: &Input<'_>) -> Option<Emit> {
    let entry = input.entry();
    let data = match compare(input)? {
        Ok(data) => data,
        Err(Error::Usage) => {
            return Some(usage_reply(
                "bad_input",
                "choose a single comparison and supply its matching selectors",
                Some("frr src compare --help"),
            ));
        }
        // The frame and backfill evidence refusals still await CV-6
        // registration. Use the existing unserved read, with no result,
        // cell or receipt. Retain the typed error for service callers.
        Err(Error::Evidence(fault)) => {
            let mut unavailable = read_without_frrd(entry, None);
            unavailable.data["why"] = json!(match fault {
                Fault::Frame => "the comparison requires a known frame and its exact cut",
                Fault::Backfill => "no equal cell is available at this cut",
                _ => "the pinned source comparison is unavailable",
            });
            return Some(unavailable);
        }
    };
    let mut reply = Emit::ok("frr.src.compare", data);
    reply.event = entry.event.clone();
    reply.mode = verb_mode(entry);
    if input.fields().get("freeze_frame").is_some() {
        let frame = reply.data["frame"].as_str()?;
        let cut = reply.data["cut"].as_str()?;
        reply.next.push(intent(
            &entry.verb.name.0,
            entry.verb.input.clone(),
            format!("frr src compare --mirror SRC-US-043 --frame {frame} --cut {cut}"),
            "compare the yard series at this frozen cut",
        ));
    }
    Some(reply)
}

/// Operate on the registry-checked request. Generic comparisons without
/// EP 724 selectors still belong to the service.
pub fn compare(input: &Input<'_>) -> Option<Result<Value, Error>> {
    if input.entry().verb.name.0 != "src.compare" || input.readiness() != Readiness::Complete {
        return None;
    }
    let fields = input.fields().as_object()?;
    if !fields.keys().any(|key| {
        matches!(
            key.as_str(),
            "freeze_frame" | "frame" | "cut" | "mirror" | "substitute"
        )
    }) && !matches!(fields.get("witness")?.as_str()?, "seeded" | "cpkc")
    {
        return None;
    }
    Some(evaluate(fields))
}

fn evaluate(fields: &Map<String, Value>) -> Result<Value, Error> {
    let get = |name: &str| fields.get(name).and_then(Value::as_str);
    if let Some(spec) = get("freeze_frame") {
        if fields.len() != 1 {
            return Err(Error::Usage);
        }
        let trial = Trial::freeze(spec)?;
        return Ok(json!({
            "verb":"src.compare", "served":true, "admitted":false, "fixture":spec,
            "synthetic":trial.planted, "inventory":trial.inventory,
            "frame":trial.frame.id(), "cut":trial.frame.cut(), "minimum":trial.frame.minimum(),
            "primary":trial.frame.primary(), "mirrors":trial.frame.mirrors(),
        }));
    }
    if fields.keys().any(|s| {
        !matches!(
            s.as_str(),
            "frame" | "cut" | "mirror" | "cells" | "substitute" | "witness"
        )
    }) {
        return Err(Error::Usage);
    }
    let frame = get("frame")
        .ok_or(Fault::Frame)?
        .parse::<Digest>()
        .map_err(|_| Fault::Frame)?;
    let cut = get("cut")
        .ok_or(Fault::Frame)?
        .parse::<Digest>()
        .map_err(|_| Fault::Frame)?;
    let mut trial = Trial::freeze(SPEC)?;
    if trial.frame.id() != frame {
        trial = Trial::freeze(MISSING_YARD)?;
    }
    if trial.frame.id() != frame || trial.frame.cut() != cut {
        return Err(Fault::Frame.into());
    }
    let mut data = json!({
        "verb":"src.compare", "served":true, "admitted":false,
        "fixture": if trial.planted {MISSING_YARD} else {SPEC},
        "synthetic":trial.planted, "inventory":trial.inventory, "frame":frame, "cut":cut,
        "minimum":trial.frame.minimum(),
    });
    if let Some(witness) = get("witness") {
        if fields.len() != 3 {
            return Err(Error::Usage);
        }
        match witness {
            "seeded" => {
                data["synthetic"] = json!(true);
                data["controls"] = json!(trial.seeded()?);
            }
            "cpkc" => data["transition"] = json!(transition()?),
            _ => return Err(Error::Usage),
        }
        return Ok(data);
    }
    let mirror = Mirror::new(get("mirror").ok_or(Error::Usage)?).map_err(|_| Error::Usage)?;
    let cells = get("cells");
    let request = get("substitute");
    if cells.is_some_and(|d| d != "receipt" || request.is_some()) {
        return Err(Error::Usage);
    }
    let receipt = trial.run(mirror)?;
    let report = receipt.report();
    data["mirror"] = json!(mirror);
    data["parity_receipt"] = json!(receipt.digest());
    if let Some(id) = request {
        let key = id.parse::<Digest>().map_err(|_| Fault::Backfill)?;
        data["cell"] = json!(key);
        data["reading"] = json!(receipt.substitute(cut, key)?);
        return Ok(data);
    }
    data["class"] = json!(report.overall.class);
    data["counts"] = json!(report.overall.counts);
    data["comparable_weeks"] = json!(report.overall.comparable_weeks);
    data["eligible_primary"] = json!(report.overall.eligible_primary);
    data["withheld"] = json!(report.overall.withheld);
    data["discontinuities"] = json!(report.overall.discontinuities);
    data["independent"] = json!(report.independent.len());
    let sample = |status| {
        report
            .rows
            .iter()
            .find(|r| r.status == status)
            .map(|r| r.id)
    };
    data["equal_key"] = json!(sample(Status::Equal));
    data["divergent_key"] = json!(sample(Status::Divergent));
    data["missing_key"] = json!(sample(Status::Missing));
    data["noncomparable_key"] = json!(sample(Status::Noncomparable));
    if cells.is_some() {
        // Keep the canonical byte order, including all breakdowns, within
        // the captured envelope. No output file is selected by the caller.
        data["receipt"] = Value::String(
            String::from_utf8(receipt.canonical_bytes()?).map_err(|_| Fault::Encoding)?,
        );
    } else {
        data["metrics"] = json!(report.metrics);
        data["series"] = json!(report.series);
    }
    Ok(data)
}
