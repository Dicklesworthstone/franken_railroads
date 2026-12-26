//! BD-0058. PO-KERN-2 on the actual spike. The benchmark uses a runtime
//! and clocks alongside the scheduler. No such edge may descend from the
//! scheduler itself. BD-0002 checks native compiled units separately.
use crate::deps;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{io::Write, path::Path, process::ExitCode};

mod graph;
mod lint;
mod state;
pub(crate) use graph::forbidden;
pub use graph::{Selection, selection};
use lint::clippy;
pub use state::float_state;

const KERNEL: &str = "frr-kernel";
const CHECK: &str = "check-kernel-closure";

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Finding {
    pub rule: String,
    pub source: String,
    pub detail: String,
}

impl Finding {
    fn new(rule: &str, source: &str, detail: String) -> Self {
        Self {
            rule: rule.into(),
            source: source.into(),
            detail,
        }
    }
}

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub check: &'static str,
    pub host: String,
    pub topology_sha256: String,
    pub lock_sha256: String,
    pub clippy_sha256: String,
    pub sources: usize,
    pub selections: Vec<Selection>,
    pub violations: usize,
    pub details: Vec<Finding>,
}

pub fn run(ws: &Path) -> Result<Report, String> {
    let topology = ws.join("registries/topology.toml");
    let roots = deps::load_topology(&topology)?.root;
    let mut selections = Vec::new();
    let mut details = Vec::new();
    // Do not predict the set of consumers from a manifest walk. Even an
    // unexpected consumer must be examined under its own feature selection.
    for root in roots.iter().filter(|r| !r.test) {
        let (row, findings) = selection(ws, root)?;
        details.extend(findings);
        selections.push(row);
    }
    for required in [KERNEL, "frr-bench"] {
        if !selections
            .iter()
            .any(|s| s.root.package == required && s.root.features.is_empty())
        {
            return Err(format!("missing production selection for {required}"));
        }
    }
    let (sources, issues) = state::audit(ws, &selections)?;
    details.extend(issues);
    for rule in clippy(ws)? {
        details.push(Finding::new(&rule, KERNEL, "kernel Clippy denial".into()));
    }
    details.sort();
    details.dedup();
    Ok(Report {
        check: CHECK,
        host: deps::host_triple()?.0,
        topology_sha256: deps::sha256_file(&topology)?,
        lock_sha256: deps::sha256_file(&ws.join("Cargo.lock"))?,
        clippy_sha256: deps::sha256_file(&ws.join("crates/frr-kernel/clippy.toml"))?,
        sources,
        selections,
        violations: details.len(),
        details,
    })
}

pub fn check(args: &[String]) -> ExitCode {
    let mut output = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--locked" => continue, // Always locked, including with no flags.
            "--out" if output.is_none() => {
                output = args.next();
                if output.is_some() {
                    continue;
                }
            }
            _ => {}
        }
        eprintln!("usage: cargo xtask {CHECK} [--locked] [--out NEW_FILE]");
        return ExitCode::from(deps::EXIT_USAGE);
    }
    let report = match run(Path::new(".")) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{CHECK}: {e}");
            return ExitCode::from(deps::EXIT_IO);
        }
    };
    let mut json = match serde_json::to_vec(&report) {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("{CHECK}: {e}");
            return ExitCode::from(deps::EXIT_IO);
        }
    };
    json.push(b'\n');
    if let Some(path) = output
        && let Err(e) = std::fs::File::create_new(path).and_then(|mut file| file.write_all(&json))
    {
        eprintln!("{CHECK}: {path}: {e}");
        return ExitCode::from(deps::EXIT_IO);
    }
    if let Err(e) = std::io::stdout().lock().write_all(&json) {
        eprintln!("{CHECK}: {e}");
        return ExitCode::from(deps::EXIT_IO);
    }
    if report.violations == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(deps::EXIT_VIOLATIONS)
    }
}
