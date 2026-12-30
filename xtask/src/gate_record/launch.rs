//! BD-0330. A preflight is read-only. BD-0320 registers the decision
//! separately, before the use is indexed. Never select by date here.
use super::{
    Evidence, Json, Options, digest, fault, fs,
    generated::{CARDS, GATE, PROFILE, RULE},
    json,
    ledger::{self, IndexRow},
    record, save,
};
use frr_core::{
    Digest,
    refusal::{self, RefusalCode},
};
use std::{collections::BTreeMap, path::Path, process::ExitCode};

const USAGE: &str = "sealed-launch --world ID --report PATH [--consumer M1] [--repo DIR]";
type Check<T> = Result<T, &'static str>;

fn indexed(repo: &Path, rows: &[IndexRow], path: &str) -> Check<(usize, String)> {
    let (index, row) = rows
        .iter()
        .enumerate()
        .find(|(_, r)| r.path == path)
        .ok_or("no indexed record")?;
    if rows.iter().any(|r| r.supersedes.as_deref() == Some(path)) {
        return Err("record withdrawn");
    }
    let real = repo
        .join(path)
        .canonicalize()
        .map_err(|_| "missing record")?;
    if !real.starts_with(repo) {
        return Err("unresolved record");
    }
    let file = fs::read_to_string(real).map_err(|_| "unreadable record")?;
    if digest(file.as_bytes()) != row.sha256 {
        return Err("record digest mismatch");
    }
    Ok((index + 1, file))
}

// Compare the exact wire identities written by exit-eval. The subject
// binds the consumer, gate and observed ledger position. The spec covers
// the entire use except the decisions themselves.
fn selection(text: &str, consumer: &str, use_position: usize) -> Check<(String, String, usize)> {
    let mut spec = ledger::front_matter(text).map_err(|_| "invalid use")?;
    if !ledger::use_problems(&spec).is_empty() {
        return Err("malformed registered use");
    }
    let decisions = spec.remove("decision").ok_or("no decision")?;
    let u = json!(spec);
    if u["consumer"] != consumer
        || u["gate"] != GATE
        || u["spec_revision"] != RULE.owner
        || u["required_keys"] != json!([RULE.key])
        || u["rule"] != "all-of"
        || u["scope_selector"] != json!({"Profile":PROFILE})
        || u["permitted_dispositions"] != json!(["Pass"])
        || u["required_kind"] != RULE.kind
        || u["fallback_witness"] != ""
        || u["filer"] != RULE.filer
        || !u["trigger"].as_str().is_some_and(|s| !s.trim().is_empty())
        || spec
            .keys()
            .any(|k| k != "required_kind" && !ledger::USE_FIELDS.contains(&k.as_str()))
    {
        return Err("use does not require the M1 generated seal");
    }
    let hash = Digest::hash(
        toml::to_string(&spec)
            .map_err(|_| "unreadable specification")?
            .as_bytes(),
    );
    let expected = format!("blake3:{hash}");
    let mut matches = decisions
        .as_array()
        .ok_or("invalid decisions")?
        .iter()
        .filter(|d| d.get("use_spec").and_then(toml::Value::as_str) == Some(expected.as_str()));
    let d = json!(matches.next().ok_or("missing matching use decision")?);
    if matches.next().is_some()
        || d["verdict"] != "Pass"
        || d.get("unsatisfied_json").is_some()
        || d["linkage"] != "all-of over 1 independent arms"
        || d.get("linkage_digest").is_some()
    {
        return Err("ambiguous or unsatisfied decision");
    }
    let prefix = format!("{consumer} evaluation of {GATE} at ledger position ");
    let pos = d["request_subject"]
        .as_str()
        .and_then(|s| s.strip_prefix(&prefix))
        .and_then(|s| s.parse::<usize>().ok())
        .ok_or("invalid use subject")?;
    let subject = Digest::hash(format!("{consumer}:{GATE}:{pos}").as_bytes());
    if pos == 0
        || pos >= use_position
        || d["request_subject"] != format!("{prefix}{pos}")
        || d["request_subject_digest"] != format!("blake3:{subject}")
    {
        return Err("wrong decision subject or cutoff");
    }
    let single = |key: &str| {
        d[key]
            .as_array()
            .filter(|v| v.len() == 1)
            .and_then(|v| v[0].as_str())
            .map(str::to_owned)
            .ok_or("expected one selected receipt")
    };
    let rel = single("selected")?;
    if !rel
        .strip_prefix(&format!("gates/{GATE}/"))
        .and_then(|name| name.strip_suffix("-generated.md"))
        .is_some_and(ledger::is_date)
    {
        return Err("wrong topology family or path");
    }
    Ok((
        format!("docs/delivery/{rel}"),
        single("selected_digests")?,
        pos,
    ))
}

fn verify(repo: &Path, world: &str, consumer: &str) -> Check<Json> {
    if !CARDS.iter().any(|c| c.0 == world) {
        return Err("world is outside the M1 generated release");
    }
    if consumer.is_empty()
        || !consumer.starts_with(|c: char| c.is_ascii_alphanumeric())
        || !consumer
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    {
        return Err("invalid consumer");
    }
    let since = RULE
        .registered_since(repo)
        .map_err(|_| "inactive or missing key")?;
    let (index, issues) = ledger::inspected_index(repo);
    if issues
        .iter()
        .any(|issue| issue.path.starts_with("docs/delivery/_index.jsonl"))
    {
        return Err("invalid delivery index");
    }
    let use_path = format!("docs/delivery/uses/{consumer}/{GATE}.md");
    let (use_pos, file) = indexed(repo, &index, &use_path)?;
    let (path, selected, pos) = selection(&file, consumer, use_pos)?;
    let (record_pos, file) = indexed(repo, &index, &path)?;
    if record_pos > pos || selected != Digest::hash(file.as_bytes()).to_string() {
        return Err("decision does not name these gate bytes at that position");
    }
    let header = ledger::front_matter(&file).map_err(|_| "invalid gate")?;
    if header.get("verdict").and_then(toml::Value::as_str) != Some("Pass") {
        return Err("generated family did not pass");
    }
    let receipts = header
        .get("evidence_links")
        .and_then(toml::Value::as_array)
        .ok_or("missing evidence")?
        .iter()
        .map(|v| {
            v.as_str()
                .filter(|p| index[..record_pos - 1].iter().any(|r| r.path == *p))
                .ok_or("evidence was not indexed before filing")
        })
        .collect::<Check<Vec<_>>>()?;
    let opt = Options {
        repo: repo.to_owned(),
        rule: &RULE,
        receipts,
        report: "",
        check: Some(&path),
        write: None,
        reviewer: None,
        date: None,
    };
    let mut evidence = Evidence::read(&opt).map_err(|_| "unreadable execution evidence")?;
    let decision = (RULE.judge)(&mut evidence);
    if decision.verdict != "pass" {
        return Err(decision.reason.unwrap_or("unverified execution"));
    }
    let replay = record::render(&opt, &since, &evidence, &decision, Some(&file))
        .map_err(|_| "invalid gate record")?
        .ok_or("unreviewed decision")?;
    if !record::matches(&file, &replay) {
        return Err("receipt does not match execution");
    }
    let facts = &decision.figures[0];
    let card = facts["cards"]
        .as_array()
        .and_then(|cards| cards.iter().find(|c| c["id"] == world))
        .ok_or("missing world card")?;
    Ok(
        json!({"record":path,"sha256":digest(file.as_bytes()),"selected_digest":selected,
        "spec":RULE.owner,"use":use_path,"position":pos,"card":card,
        "cards":facts["cards"],"evidence":evidence.citations(),"commit":header.get("commit")}),
    )
}

fn run(args: &[String]) -> super::Result<u8> {
    let usage = || (2, USAGE.to_owned());
    let mut flags = BTreeMap::new();
    for pair in args.chunks(2) {
        let [flag, value] = pair else {
            return Err(usage());
        };
        if !matches!(
            flag.as_str(),
            "--world" | "--report" | "--repo" | "--consumer"
        ) || value.starts_with('-')
            || value.trim().is_empty()
            || flags.insert(flag.as_str(), value.as_str()).is_some()
        {
            return Err(usage());
        }
    }
    let world = *flags.get("--world").ok_or_else(usage)?;
    let report = *flags.get("--report").ok_or_else(usage)?;
    let consumer = flags.get("--consumer").copied().unwrap_or("M1");
    let repo = fs::canonicalize(flags.get("--repo").copied().unwrap_or("."));
    let checked = repo
        .map_err(|_| "unavailable repository")
        .and_then(|root| verify(&root, world, consumer));
    let mut out = json!({"world":world,"consumer":consumer,"gate":GATE,"check":RULE.key,"reality":"no-claim",
        "admitted":checked.is_ok(),"refused":checked.is_err()});
    let exit = match checked {
        Ok(proof) => {
            out["seal"] = proof;
            0
        }
        Err(reason) => {
            let code = RefusalCode::from_registered(860).ok_or_else(|| fault("missing RC-860"))?;
            let row = refusal::row(code).ok_or_else(|| fault("missing refusal"))?;
            let exit = row.exit.ok_or_else(|| fault("missing refusal exit"))?.0;
            out["refusal_code"] = json!(code.raw());
            out["family"] = json!(format!("{:?}", row.family));
            out["reason"] = json!(reason);
            eprintln!("sealed-launch: {GATE} RC-{}: {reason}", code.raw());
            exit
        }
    };
    out["exit"] = json!(exit);
    save(Path::new(report), &serde_json::to_vec(&out).map_err(fault)?)?;
    Ok(exit)
}

pub(crate) fn check(args: &[String]) -> ExitCode {
    ExitCode::from(run(args).unwrap_or_else(|(status, why)| {
        eprintln!("{why}");
        status
    }))
}
