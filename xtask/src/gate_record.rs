//! BD-0059. Render a registered criterion from indexed inputs, or replay a
//! filed decision. A failed criterion is a result (exit 0). An unresolved
//! input is different (exit 3), and an unknown rule never gets a verdict.
use crate::ledger;
use serde_json::{Value as Json, json};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

mod evidence;
mod generated;
pub(crate) mod launch;
mod record;
mod spike;
pub(crate) mod suite;
use evidence::Evidence;

const USAGE: &str = "gate-record GATE-ID --key KEY --receipts PATH ... --report OUT.json [--repo ROOT] [--check RECORD | --write RECORD --reviewer NAME] [--date YYYY-MM-DD]";
const RULES: &[Rule] = &[spike::RULE, generated::RULE];

struct Rule {
    gate: &'static str,
    key: &'static str,
    filer: &'static str,
    owner: &'static str,
    owner_row: &'static str,
    criterion: &'static str,
    kind: &'static str,
    judge: fn(&mut Evidence) -> Decision,
}

struct Decision {
    verdict: &'static str,
    reason: Option<&'static str>,
    figures: Vec<Json>,
    measured: Vec<Json>,
    inputs: Vec<String>,
    host: Option<Json>,
    scope: String,
    summary: String,
}

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{}", ledger::sha256_hex(bytes))
}

type Result<T> = std::result::Result<T, (u8, String)>;
fn usage(detail: &str) -> (u8, String) {
    (2, format!("{detail}\n{USAGE}"))
}
fn fault(e: impl std::fmt::Display) -> (u8, String) {
    (5, e.to_string())
}

struct Options<'a> {
    rule: &'static Rule,
    repo: PathBuf,
    receipts: Vec<&'a str>,
    report: &'a str,
    check: Option<&'a str>,
    write: Option<&'a str>,
    reviewer: Option<&'a str>,
    date: Option<&'a str>,
}

impl<'a> Options<'a> {
    fn parse(args: &'a [String]) -> Result<Self> {
        let mut args = args.iter().map(String::as_str).peekable();
        let gate = args.next().ok_or_else(|| usage("missing gate"))?;
        let mut values = std::collections::BTreeMap::new();
        let mut receipts = Vec::new();
        while let Some(flag) = args.next() {
            if flag == "--receipts" && receipts.is_empty() {
                while let Some(path) = args.next_if(|s| !s.starts_with('-')) {
                    receipts.push(path);
                }
                if receipts.is_empty() {
                    return Err(usage("missing receipt paths"));
                }
                continue;
            }
            if !matches!(
                flag,
                "--key" | "--repo" | "--check" | "--write" | "--report" | "--date" | "--reviewer"
            ) {
                return Err(usage(flag));
            }
            let v = args
                .next()
                .filter(|v| !v.trim().is_empty() && !v.starts_with('-'))
                .ok_or_else(|| usage(flag))?;
            if values.insert(flag, v).is_some() {
                return Err(usage("repeated option"));
            }
        }
        let get = |key: &str| values.get(key).copied();
        let rule = RULES
            .iter()
            .chain(suite::RULES)
            .find(|r| r.gate == gate && Some(r.key) == get("--key"))
            .ok_or_else(|| usage("unregistered gate or key"))?;
        let (check, write, reviewer, date) = (
            get("--check"),
            get("--write"),
            get("--reviewer"),
            get("--date"),
        );
        if receipts.is_empty()
            || (write.is_some() && (check.is_some() || reviewer.is_none()))
            || date.is_some_and(|d| !ledger::is_date(d))
            || reviewer.is_some_and(|r| r == "unreviewed" || r.chars().any(char::is_control))
        {
            return Err(usage(
                "missing receipts, invalid metadata or conflicting operations",
            ));
        }
        receipts.sort_unstable();
        if receipts.windows(2).any(|w| w[0] == w[1]) {
            return Err(usage("duplicate receipt"));
        }
        let repo = fs::canonicalize(get("--repo").unwrap_or(".")).map_err(fault)?;
        let report = get("--report").ok_or_else(|| usage("missing --report"))?;
        Ok(Self {
            rule,
            repo,
            receipts,
            report,
            check,
            write,
            reviewer,
            date,
        })
    }
}

impl Rule {
    fn registered_since(&self, repo: &Path) -> Result<String> {
        let path = repo.join(format!("registries/gate_keys/{}.toml", self.gate));
        let text = fs::read_to_string(&path).map_err(|e| match e.kind() {
            io::ErrorKind::NotFound => usage("gate has no key file"),
            _ => fault(e),
        })?;
        let problems = ledger::key_file_problems(self.gate, &text);
        if !problems.is_empty() {
            return Err(usage(&problems.join(", ")));
        }
        let t: toml::Table = text.parse().map_err(fault)?;
        let k = t["keys"]
            .get(self.key)
            .ok_or_else(|| usage("undeclared key"))?;
        if t["owner_row"].as_str() != Some(self.owner)
            || k["filer"].as_str() != Some(self.filer)
            || k["kind"].as_str() != Some(self.kind)
            || k["criterion"].as_str() != Some(self.criterion)
            || k.get("retired").is_some()
        {
            return Err(usage("key does not match its registered active rule"));
        }
        Ok(k["since"].as_str().unwrap_or_default().to_owned())
    }
}

/// Never overwrite a filed decision, an input receipt, or a prior report.
fn save(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::File::create_new(path)
        .and_then(|mut f| f.write_all(bytes))
        .map_err(|e| fault(format!("{}: {e}", path.display())))
}

fn run(opt: Options<'_>) -> Result<u8> {
    let rule = opt.rule;
    let since = rule.registered_since(&opt.repo)?;
    let mut evidence = Evidence::read(&opt)?;
    let mut decision = (rule.judge)(&mut evidence);
    if !evidence.unresolved.is_empty() || !evidence.invalid.is_empty() {
        decision.verdict = "fail";
        decision.reason = Some("invalid-evidence");
    }
    let filed = opt
        .check
        .map(|p| fs::read_to_string(opt.repo.join(p)).map_err(fault))
        .transpose()?;
    let storage = rule.gate == suite::GATE;
    let invalid = storage && (!evidence.invalid.is_empty() || !evidence.unresolved.is_empty());
    let record = if invalid {
        decision.verdict = "invalid";
        None
    } else {
        record::render(&opt, &since, &evidence, &decision, filed.as_deref())?
    };
    let kill = if storage && decision.verdict == "fail" {
        record
            .as_deref()
            .map(|text| suite::event(&opt.repo, text))
            .transpose()?
    } else {
        None
    };
    let mut report = json!({
        "gate":rule.gate, "key":rule.key,"filer":rule.filer,
        "verdict":decision.verdict,"reason":decision.reason,
        "figures":decision.figures,"evidence":evidence.citations(),
        "unresolved_evidence":evidence.unresolved, "invalid_evidence":evidence.invalid,
        "record":record,
    });
    if let Some(text) = filed {
        report["record_matches"] = json!(
            record
                .as_ref()
                .is_some_and(|rendered| record::matches(&text, rendered))
                && kill
                    .as_ref()
                    .is_none_or(|(path, expected)| fs::read_to_string(path)
                        .is_ok_and(|event| record::matches(&event, expected)))
        );
    }
    report.sort_all_objects();
    let mut out = serde_json::to_vec(&report).map_err(fault)?;
    out.push(b'\n');
    save(Path::new(opt.report), &out)?;
    if invalid || !evidence.unresolved.is_empty() {
        return Ok(3);
    }
    if let (Some(path), Some(rendered)) = (opt.write, record) {
        let target = opt.repo.join(path);
        if let Some((event, body)) = kill {
            if target.try_exists().map_err(fault)? {
                return Err(fault("store decision is already filed"));
            }
            fs::create_dir_all(opt.repo.join("docs/delivery/events")).map_err(fault)?;
            save(&event, body.as_bytes())?;
        }
        save(&target, rendered.as_bytes())?;
    }
    Ok(0)
}

pub fn check(args: &[String]) -> ExitCode {
    match Options::parse(args).and_then(run) {
        Ok(code) => ExitCode::from(code),
        Err((code, detail)) => {
            eprintln!("gate-record: {detail}");
            ExitCode::from(code)
        }
    }
}
