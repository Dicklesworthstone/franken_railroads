//! `cargo xtask deny` (BD-0003.5; plan §35.2 check row `cargo-deny`, §37.3,
//! §34.4, §15.22).
//!
//! Runs `cargo deny --offline check <check>` once per check (`advisories`,
//! `bans`, `licenses`, `sources`) against the committed policy, so every
//! finding carries cargo-deny's own check name, after two checks of its
//! own, both reported under `advisories`:
//!
//! - the pinned advisory snapshot (`# frr-advisory-snapshot: url=… rev=…
//!   dir=…` in the policy) must exist under `[advisories] db-path` at that
//!   revision (codes `snapshot-missing`, `snapshot-revision`,
//!   `snapshot-url`); a lane without the snapshot fails `advisories`, it
//!   never skips it;
//! - every `[advisories] ignore` entry needs `reason = "review-by
//!   YYYY-MM-DD: …"` with the date not past (codes `ignore-undated`,
//!   `ignore-expired`).
//!
//! Output: one JSON summary on stdout (`checks`, `failed`, `findings`, the
//! snapshot pin); exit 0 when no check failed, 2 usage, 3 a failed check,
//! 5 I/O (including a missing `cargo-deny`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use serde_json::{Value as Json, json};

pub const EXIT_OK: u8 = 0;
pub const EXIT_USAGE: u8 = 2;
pub const EXIT_VIOLATIONS: u8 = 3;
pub const EXIT_IO: u8 = 5;

pub const CHECKS: [&str; 4] = ["advisories", "bans", "licenses", "sources"];

const PIN: &str = "# frr-advisory-snapshot:";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub url: String,
    pub rev: String,
    pub dir: String,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub check: String,
    pub code: String,
    pub crates: Vec<String>,
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CheckRun {
    /// cargo-deny ran this check (it did not for `advisories` without the
    /// pinned snapshot).
    pub ran: bool,
    pub errors: u64,
    pub warnings: u64,
}

#[derive(Debug, Clone)]
pub struct Options {
    pub repo: PathBuf,
    pub config: PathBuf,
    /// `YYYY-MM-DD`; the review dates are compared with it.
    pub today: String,
    pub cargo_deny: PathBuf,
}

#[derive(Debug, Clone, Default)]
pub struct Report {
    pub snapshot: Option<Snapshot>,
    pub today: String,
    pub checks: BTreeMap<String, CheckRun>,
    pub findings: Vec<Finding>,
}

impl Report {
    /// Checks with an error from cargo-deny or from this wrapper.
    pub fn failed(&self) -> BTreeSet<&str> {
        let mut f: BTreeSet<&str> = self.findings.iter().map(|x| x.check.as_str()).collect();
        f.extend(
            self.checks
                .iter()
                .filter(|(_, c)| c.errors > 0)
                .map(|(n, _)| n.as_str()),
        );
        f
    }
    pub fn codes(&self, check: &str) -> BTreeSet<&str> {
        self.findings
            .iter()
            .filter(|f| f.check == check)
            .map(|f| f.code.as_str())
            .collect()
    }
    pub fn exit(&self) -> u8 {
        if self.failed().is_empty() {
            EXIT_OK
        } else {
            EXIT_VIOLATIONS
        }
    }
    pub fn to_json(&self) -> Json {
        json!({
            "check": "deny",
            "snapshot": self.snapshot.as_ref().map(|s| json!({"url": s.url, "rev": s.rev, "dir": s.dir})),
            "today": self.today,
            "checks": self.checks.iter().map(|(n, c)| (n.clone(), json!({
                "ran": c.ran, "errors": c.errors, "warnings": c.warnings,
                "status": if self.failed().contains(n.as_str()) { "failed" } else { "ok" },
            }))).collect::<serde_json::Map<String, Json>>(),
            "failed": self.failed(),
            "findings": self.findings.iter().map(|f| json!({
                "check": f.check, "code": f.code, "crates": f.crates, "message": f.message,
            })).collect::<Vec<_>>(),
            "exit": self.exit(),
        })
    }
}

/// The pin line of the policy.
pub fn snapshot(policy: &str) -> Option<Snapshot> {
    let line = policy.lines().find_map(|l| l.trim().strip_prefix(PIN))?;
    let kv: BTreeMap<&str, &str> = line
        .split_whitespace()
        .filter_map(|w| w.split_once('='))
        .collect();
    Some(Snapshot {
        url: kv.get("url")?.to_string(),
        rev: kv.get("rev")?.to_string(),
        dir: kv.get("dir")?.to_string(),
    })
}

fn expand(p: &str) -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    let cargo_home = std::env::var("CARGO_HOME").unwrap_or_else(|_| format!("{home}/.cargo"));
    let s = p.replace("$CARGO_HOME", &cargo_home);
    match s.strip_prefix("~/") {
        Some(rest) => Path::new(&home).join(rest),
        None => PathBuf::from(s),
    }
}

/// Days since 1970-01-01 to a civil date (H. Hinnant's algorithm).
fn civil(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Today's UTC date (tooling, not a strict crate).
pub fn today_utc() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    civil((secs / 86_400) as i64)
}

fn valid_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// Review-date findings for the `[advisories] ignore` list.
pub fn ignore_findings(policy: &toml::Value, today: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    let ignores = policy
        .get("advisories")
        .and_then(|a| a.get("ignore"))
        .and_then(|i| i.as_array());
    for entry in ignores.into_iter().flatten() {
        let id = entry
            .as_str()
            .or_else(|| entry.get("id").and_then(|v| v.as_str()))
            .or_else(|| entry.get("crate").and_then(|v| v.as_str()))
            .unwrap_or("?")
            .to_string();
        let reason = entry.get("reason").and_then(|r| r.as_str()).unwrap_or("");
        let date = reason
            .strip_prefix("review-by ")
            .and_then(|r| r.split_once(':'))
            .map(|(d, _)| d.trim())
            .filter(|d| valid_date(d));
        match date {
            None => out.push(Finding {
                check: "advisories".into(),
                code: "ignore-undated".into(),
                crates: vec![],
                message: format!("ignore {id} has no `reason = \"review-by YYYY-MM-DD: …\"`"),
            }),
            Some(d) if d < today => out.push(Finding {
                check: "advisories".into(),
                code: "ignore-expired".into(),
                crates: vec![],
                message: format!("ignore {id} was due for review on {d} (today {today})"),
            }),
            Some(_) => {}
        }
    }
    out
}

/// Check the pinned snapshot: `None` when present at the pinned revision.
fn snapshot_finding(policy: &toml::Value, pin: &Snapshot) -> Option<Finding> {
    let adv = policy.get("advisories");
    let urls: Vec<&str> = adv
        .and_then(|a| a.get("db-urls"))
        .and_then(|u| u.as_array())
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str())
        .collect();
    let fail = |code: &str, message: String| {
        Some(Finding {
            check: "advisories".into(),
            code: code.into(),
            crates: vec![],
            message,
        })
    };
    if urls != [pin.url.as_str()] {
        return fail(
            "snapshot-url",
            format!(
                "[advisories] db-urls {urls:?} is not exactly the pinned {}",
                pin.url
            ),
        );
    }
    let db_path = adv
        .and_then(|a| a.get("db-path"))
        .and_then(|p| p.as_str())
        .unwrap_or("$CARGO_HOME/advisory-dbs");
    let dir = expand(db_path).join(&pin.dir);
    let head = Command::new("git")
        .arg("-C")
        .arg(&dir)
        .args(["rev-parse", "HEAD"])
        .output();
    match head {
        Ok(o) if o.status.success() => {
            let got = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if got == pin.rev {
                None
            } else {
                fail(
                    "snapshot-revision",
                    format!(
                        "advisory snapshot {} is at {got}, not the pinned {}",
                        pin.dir, pin.rev
                    ),
                )
            }
        }
        _ => fail(
            "snapshot-missing",
            format!(
                "no advisory snapshot {} under {db_path}; provision it at {} (the check is not skipped)",
                pin.dir, pin.rev
            ),
        ),
    }
}

/// Run one cargo-deny check; its summary and error diagnostics.
fn run_check(
    opt: &Options,
    repo: &Path,
    config: &Path,
    check: &str,
) -> Result<(CheckRun, Vec<Finding>), String> {
    let out = Command::new(&opt.cargo_deny)
        .arg("--offline")
        .arg("--manifest-path")
        .arg(repo.join("Cargo.toml"))
        .args(["--format", "json", "--color", "never", "--config"])
        .arg(config)
        .arg("check")
        .arg(check)
        .output()
        .map_err(|e| format!("{}: {e}", opt.cargo_deny.display()))?;
    let mut run = CheckRun {
        ran: true,
        ..CheckRun::default()
    };
    let mut findings = Vec::new();
    let mut summary = false;
    let stderr = String::from_utf8_lossy(&out.stderr);
    for line in stderr.lines() {
        let Ok(d) = serde_json::from_str::<Json>(line) else {
            continue;
        };
        let f = &d["fields"];
        match d["type"].as_str() {
            Some("summary") => {
                summary = true;
                run.errors = f[check]["errors"].as_u64().unwrap_or(0);
                run.warnings = f[check]["warnings"].as_u64().unwrap_or(0);
            }
            Some("diagnostic") if f["severity"] == "error" => {
                let mut crates: Vec<String> = f["graphs"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|g| {
                        let k = &g["Krate"];
                        Some(format!(
                            "{}@{}",
                            k["name"].as_str()?,
                            k["version"].as_str()?
                        ))
                    })
                    .collect();
                crates.sort();
                crates.dedup();
                findings.push(Finding {
                    check: check.into(),
                    code: f["code"].as_str().unwrap_or("").into(),
                    crates,
                    message: {
                        // The labels carry the specifics (the licence, the
                        // source); the top-level message is generic.
                        let mut labels: Vec<String> = f["labels"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|l| {
                                let span = l["span"].as_str()?;
                                let m = l["message"].as_str().unwrap_or("");
                                Some(if m.is_empty() {
                                    span.to_string()
                                } else {
                                    format!("{span}: {m}")
                                })
                            })
                            .collect();
                        labels.dedup();
                        let head = f["message"].as_str().unwrap_or("");
                        if labels.is_empty() {
                            head.to_string()
                        } else {
                            format!("{head} [{}]", labels.join("; "))
                        }
                    },
                });
            }
            _ => {}
        }
    }
    if !summary {
        // cargo-deny itself failed (bad config, unresolvable graph): the
        // check did not pass.
        let tail: Vec<&str> = stderr.lines().rev().take(3).collect();
        findings.push(Finding {
            check: check.into(),
            code: "cargo-deny-failed".into(),
            crates: vec![],
            message: format!(
                "exit {:?}: {}",
                out.status.code(),
                tail.into_iter().rev().collect::<Vec<_>>().join(" | ")
            ),
        });
    }
    Ok((run, findings))
}

pub fn run(opt: &Options) -> Result<Report, (u8, String)> {
    let text = fs::read_to_string(&opt.config)
        .map_err(|e| (EXIT_IO, format!("{}: {e}", opt.config.display())))?;
    let policy: toml::Value = toml::from_str(&text)
        .map_err(|e| (EXIT_USAGE, format!("{}: {e}", opt.config.display())))?;
    let pin = snapshot(&text).ok_or((
        EXIT_USAGE,
        format!(
            "{}: no `{PIN} url=… rev=… dir=…` line",
            opt.config.display()
        ),
    ))?;
    if !valid_date(&opt.today) {
        return Err((
            EXIT_USAGE,
            format!("--today {:?} is not YYYY-MM-DD", opt.today),
        ));
    }
    let repo = fs::canonicalize(&opt.repo)
        .map_err(|e| (EXIT_IO, format!("{}: {e}", opt.repo.display())))?;
    let config = fs::canonicalize(&opt.config)
        .map_err(|e| (EXIT_IO, format!("{}: {e}", opt.config.display())))?;
    let mut report = Report {
        snapshot: Some(pin.clone()),
        today: opt.today.clone(),
        ..Report::default()
    };
    let snap = snapshot_finding(&policy, &pin);
    report.findings.extend(ignore_findings(&policy, &opt.today));
    for check in CHECKS {
        if check == "advisories" && snap.is_some() {
            report.checks.insert(check.into(), CheckRun::default());
            continue;
        }
        let (r, f) = run_check(opt, &repo, &config, check).map_err(|e| (EXIT_IO, e))?;
        report.checks.insert(check.into(), r);
        report.findings.extend(f);
    }
    report.findings.extend(snap);
    report.findings.sort();
    report.findings.dedup();
    Ok(report)
}

/// `cargo xtask deny [--repo <dir>] [--config <deny.toml>] [--today
/// YYYY-MM-DD] [--out <json>]`; `CARGO_DENY` names the binary.
pub fn check(args: &[String]) -> ExitCode {
    let mut opt = Options {
        repo: PathBuf::from("."),
        config: PathBuf::from("deny.toml"),
        today: today_utc(),
        cargo_deny: PathBuf::from(
            std::env::var("CARGO_DENY").unwrap_or_else(|_| "cargo-deny".into()),
        ),
    };
    let mut out = None;
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let Some(v) = it.next() else {
            eprintln!("deny: {flag} needs a value");
            return ExitCode::from(EXIT_USAGE);
        };
        match flag.as_str() {
            "--repo" => opt.repo = PathBuf::from(v),
            "--config" => opt.config = PathBuf::from(v),
            "--today" => opt.today = v.clone(),
            "--out" => out = Some(PathBuf::from(v)),
            _ => {
                eprintln!("deny: unknown flag {flag}");
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }
    let report = match run(&opt) {
        Ok(r) => r,
        Err((code, e)) => {
            eprintln!("deny: {e}");
            return ExitCode::from(code);
        }
    };
    let text = format!("{:#}\n", report.to_json());
    if let Some(p) = &out
        && let Err(e) = fs::write(p, &text)
    {
        eprintln!("deny: {}: {e}", p.display());
        return ExitCode::from(EXIT_IO);
    }
    print!("{text}");
    eprintln!(
        "deny: failed checks {:?}, {} finding(s)",
        report.failed(),
        report.findings.len()
    );
    ExitCode::from(report.exit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates() {
        assert_eq!(civil(0), "1970-01-01");
        assert_eq!(civil(20_423), "2025-12-01");
        assert_eq!(civil(11_016), "2000-02-29");
    }

    #[test]
    fn pin_and_ignores() {
        let text = "# frr-advisory-snapshot: url=https://x.invalid/advisory-db rev=abc dir=advisory-db-1 date=2026-11-29\n[advisories]\nignore = [\n  { id = \"RUSTSEC-1\", reason = \"review-by 2026-01-01: old\" },\n  { id = \"RUSTSEC-2\", reason = \"review-by 2999-01-01: fine\" },\n  { id = \"RUSTSEC-3\", reason = \"no date\" },\n  \"RUSTSEC-4\",\n]\n";
        assert_eq!(
            snapshot(text),
            Some(Snapshot {
                url: "https://x.invalid/advisory-db".into(),
                rev: "abc".into(),
                dir: "advisory-db-1".into()
            })
        );
        let v: toml::Value = toml::from_str(text).unwrap();
        let codes: Vec<String> = ignore_findings(&v, "2026-11-30")
            .into_iter()
            .map(|f| f.code)
            .collect();
        assert_eq!(
            codes,
            ["ignore-expired", "ignore-undated", "ignore-undated"]
        );
    }
}
