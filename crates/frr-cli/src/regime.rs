//! Explicit local reads of a dated register. Bare Cab probes still have no
//! projection. Nothing here submits a command, mints a key or grants a right.
use std::path::Path;

use frr_core::Blake3;
use frr_regime::{RegisterArchive, RegisterReadError};
use frr_verbs::{
    grammar::{Input, Readiness},
    registry::VerbEntry,
};
use serde_json::{Value, json};

use crate::{
    out::Emit,
    table::{refuse, verb_mode},
};

mod audit;

enum Request<'a> {
    Show(u32),
    Branch(&'a str),
}

fn query(
    path: &Path,
    blobs: Option<std::path::PathBuf>,
    request: Request<'_>,
) -> Result<Value, RegisterReadError> {
    let bytes = std::fs::read(path).map_err(|_| RegisterReadError::UnreadableSnapshot)?;
    let archive: RegisterArchive =
        serde_json::from_slice(&bytes).map_err(|_| RegisterReadError::InvalidArchive)?;
    let register = archive.open()?;
    let root = blobs.unwrap_or_else(|| path.with_file_name("blobs"));
    let read = |digest: Blake3| std::fs::read(root.join(digest.to_string())).ok();
    let result = match request {
        Request::Show(number) => {
            // The selector names an admitted law. Only the register supplies the key.
            let law = register
                .rows()
                .laws()
                .find(|law| law.id.get() == number)
                .ok_or(RegisterReadError::UnknownRow)?;
            json!(register.show(law.id, read)?)
        }
        Request::Branch(card) => json!(register.branch(card, read)?),
    };
    Ok(
        json!({"served":true, "synthetic":register.synthetic(), "as_of":register.as_of(),
        "cut":register.cut(), "result":result}),
    )
}

fn usage(detail: &str) -> Emit {
    let mut e = Emit::ok("frr.usage", json!({"error":"regime","detail":detail}));
    e.exit = 2;
    e
}

fn render(entry: &VerbEntry, result: Result<Value, RegisterReadError>) -> Emit {
    match result {
        Ok(mut data) => {
            data["verb"] = json!(entry.verb.name.0);
            Emit::ok("frr.read", data)
        }
        Err(RegisterReadError::InvalidArchive) => {
            usage("invalid register archive or snapshot binding")
        }
        Err(RegisterReadError::UnknownRow) => usage("unknown law version"),
        Err(RegisterReadError::UnknownCard) => usage("unknown regime card"),
        Err(RegisterReadError::UnreadableSnapshot) => refuse(
            entry,
            None,
            613,
            "cannot read the register or verify its stored bytes",
        ),
        Err(RegisterReadError::BasisNotCurrent) => refuse(
            entry,
            None,
            258,
            "the archived cut, operative law or docket review does not support this card",
        ),
    }
}

/// File-backed reads use mutually exclusive selectors. Run the examples
/// against the repository's synthetic archive, including one rejected card.
pub(crate) fn help(verb: &str) -> Option<(String, Vec<Value>)> {
    let (purpose, selector, first, second, exit, refusal) = match verb {
        "regime.show" => (
            "Show a dated law version, docket actions and verification history.",
            "row",
            "1144",
            "1145",
            0,
            None,
        ),
        "regime.branch" => (
            "Read a card's recorded or hypothetical basis. A current card without an operative basis returns RC-258.",
            "card",
            "scenario",
            "recorded",
            3,
            Some("RC-258"),
        ),
        _ => return None,
    };
    let base = format!(
        "frr {} --register fixtures/regime/register.json --{selector}",
        crate::table::cli_words(verb)
    );
    Some((
        format!(
            "{purpose} Pass --register FILE and --{selector} ID. By default, snapshots come from the adjacent blobs directory. Run these synthetic examples from the repository root."
        ),
        vec![
            json!({"argv":format!("{base} {first}"),"expect":{"exit":0,"refusal":null},"source":"fixture"}),
            json!({"argv":format!("{base} {second} --blobs fixtures/regime/blobs --robot"),"expect":{"exit":exit,"refusal":refusal},"source":"fixture"}),
        ],
    ))
}

pub(crate) fn local(input: &Input<'_>, cwd: &Path) -> Option<Emit> {
    let entry = input.entry();
    let verb = entry.verb.name.0.as_str();
    if verb == "regime.audit" && input.readiness() != Readiness::Probe {
        return Some(audit::run(input, cwd));
    }
    if !matches!(verb, "regime.show" | "regime.branch") || input.readiness() == Readiness::Probe {
        return None;
    }
    let fields = input.fields().as_object()?;
    let show = verb == "regime.show";
    let selector = if show { "row" } else { "card" };
    if !fields.contains_key("register")
        && !fields.contains_key("blobs")
        && !fields.contains_key(selector)
    {
        return None;
    }
    let get = |k: &str| {
        fields
            .get(k)
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
    };
    let args = get("register").zip(get(selector));
    let blobs = get("blobs");
    let supported = fields
        .keys()
        .all(|k| k == selector || matches!(k.as_str(), "register" | "blobs"))
        && (!fields.contains_key("blobs") || blobs.is_some());
    let mut out = match args {
        Some((path, key)) if supported => {
            let request = if show {
                key.parse::<u32>()
                    .ok()
                    .filter(|v| v.to_string() == key)
                    .map(Request::Show)
            } else {
                Some(Request::Branch(key))
            };
            match request {
                Some(request) => render(
                    entry,
                    query(&cwd.join(path), blobs.map(|dir| cwd.join(dir)), request),
                ),
                None => usage("--row takes a decimal law version ID"),
            }
        }
        _ if show => usage("local show takes --register FILE --row ID [--blobs DIR]"),
        _ => usage("local branch takes --register FILE --card ID [--blobs DIR]"),
    };
    if out.exit != 2 {
        out.event = entry.event.clone();
        out.mode = verb_mode(entry);
    }
    Some(out)
}
