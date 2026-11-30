//! `frr-archive`: the Week-0 archive tool (BD-0007).
//!
//! ```text
//! frr-archive inventory build --listing <html> --retrieved-at <utc> --frozen-at <utc>
//!                             --out <toml> --log <jsonl> [--base <toml>] [--listing-url <url>]
//! frr-archive inventory verify <toml>
//! ```
//!
//! Exits (CV-3 numbering, HYPOTHESIS for this tool): 0 OK; 2 usage; 3 refused
//! (the inventory breaks a rule, or a re-freeze is not append-only); 5 store
//! I/O; 8 integrity (the header digest does not match the rows). Exit 1 is
//! never emitted. `capture` is BD-0007.2 and is not registered yet.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::process::ExitCode;

use frr_archive::inventory::{self, Inventory};
use frr_archive::listing::{self, ListingCapture};
use frr_archive::{appj, catalog, sha256_hex};

const EXIT_USAGE: u8 = 2;
const EXIT_REFUSED: u8 = 3;
const EXIT_IO: u8 = 5;
const EXIT_INTEGRITY: u8 = 8;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["inventory", "build", rest @ ..] => build(rest),
        ["inventory", "verify", path] => verify(path),
        _ => {
            eprintln!(
                "usage: frr-archive inventory build --listing <html> --retrieved-at <utc> --frozen-at <utc> --out <toml> --log <jsonl> [--base <toml>] [--listing-url <url>]\n       frr-archive inventory verify <toml>"
            );
            ExitCode::from(EXIT_USAGE)
        }
    }
}

fn flags<'a>(rest: &[&'a str]) -> Result<BTreeMap<&'a str, &'a str>, String> {
    let mut out = BTreeMap::new();
    let mut it = rest.iter();
    while let Some(k) = it.next() {
        let Some(name) = k.strip_prefix("--") else {
            return Err(format!("unexpected argument {k}"));
        };
        let v = it.next().ok_or_else(|| format!("--{name} needs a value"))?;
        if out.insert(name, *v).is_some() {
            return Err(format!("--{name} given twice"));
        }
    }
    Ok(out)
}

fn build(rest: &[&str]) -> ExitCode {
    let f = match flags(rest) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let known = [
        "listing",
        "retrieved-at",
        "frozen-at",
        "out",
        "log",
        "base",
        "listing-url",
    ];
    if let Some(k) = f.keys().find(|k| !known.contains(k)) {
        eprintln!("frr-archive: unknown flag --{k}");
        return ExitCode::from(EXIT_USAGE);
    }
    let (Some(listing_path), Some(retrieved_at), Some(frozen_at), Some(out), Some(log)) = (
        f.get("listing"),
        f.get("retrieved-at"),
        f.get("frozen-at"),
        f.get("out"),
        f.get("log"),
    ) else {
        eprintln!(
            "frr-archive: --listing, --retrieved-at, --frozen-at, --out and --log are required"
        );
        return ExitCode::from(EXIT_USAGE);
    };
    let bytes = match fs::read(listing_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("frr-archive: cannot read {listing_path}: {e}");
            return ExitCode::from(EXIT_IO);
        }
    };
    let html = String::from_utf8_lossy(&bytes);
    let capture = ListingCapture {
        url: f
            .get("listing-url")
            .copied()
            .unwrap_or(appj::STB_RAIL_SERVICE_DATA)
            .to_string(),
        retrieved_at: (*retrieved_at).to_string(),
        sha256: sha256_hex(&bytes),
    };
    let en = listing::enumerate(&html, &capture);
    let mut rows = catalog::static_targets(&capture.evidence());
    rows.extend(en.targets.iter().cloned());

    let (inv, supersedes, added, revised, unlisted) = match f.get("base") {
        None => {
            let n = rows.len();
            (
                inventory::freeze(rows, frozen_at, None),
                None,
                n,
                0,
                Vec::new(),
            )
        }
        Some(base_path) => {
            let old = match fs::read_to_string(base_path)
                .map_err(|e| e.to_string())
                .and_then(|t| inventory::parse(&t).map_err(|e| e.to_string()))
            {
                Ok(o) => o,
                Err(e) => {
                    eprintln!("frr-archive: base inventory {base_path}: {e}");
                    return ExitCode::from(EXIT_REFUSED);
                }
            };
            let base_violations = inventory::validate(&old);
            if !base_violations.is_empty() {
                for violation in &base_violations {
                    eprintln!("frr-archive: base inventory: {violation}");
                }
                return ExitCode::from(
                    if base_violations.iter().any(|v| v.rule == "digest") {
                        EXIT_INTEGRITY
                    } else {
                        EXIT_REFUSED
                    },
                );
            }
            let new_endpoints: BTreeSet<&str> = rows.iter().map(|t| t.endpoint.as_str()).collect();

            let unlisted: Vec<String> = old
                .target
                .iter()
                .filter(|o| {
                    o.listing_evidence.contains("#sha256:")
                        && !new_endpoints.contains(o.endpoint.as_str())
                })
                .map(|o| o.target_id.clone())
                .collect();
            let additions = match inventory::reenumeration_additions(&old, rows) {
                Ok(additions) => additions,
                Err(e) => {
                    eprintln!("frr-archive: {e}");
                    return ExitCode::from(EXIT_REFUSED);
                }
            };
            let revised = additions
                .iter()
                .filter(|t| {
                    t.revision_of.as_ref().is_some_and(|parent| {
                        old.target.iter().any(|o| {
                            &o.target_id == parent && o.expected_title != t.expected_title
                        })
                    })
                })
                .count();
            let n = additions.len();
            let new = match inventory::refreeze(&old, additions, frozen_at) {
                Ok(n) => n,
                Err(e) => {
                    eprintln!("frr-archive: {e}");
                    return ExitCode::from(EXIT_REFUSED);
                }
            };
            if let Err(e) = inventory::check_appends_only(&old, &new) {
                eprintln!("frr-archive: {e}");
                return ExitCode::from(EXIT_REFUSED);
            }
            (
                new,
                Some(old.inventory.digest.clone()),
                n,
                revised,
                unlisted,
            )
        }
    };

    let violations = inventory::validate(&inv);
    if !violations.is_empty() {
        for v in &violations {
            eprintln!("frr-archive: {v}");
        }
        eprintln!(
            "frr-archive: refused: {} violation(s); nothing written",
            violations.len()
        );
        return ExitCode::from(EXIT_REFUSED);
    }

    let entry = serde_json::json!({
        "frozen_at": frozen_at,
        "listing_url": capture.url,
        "listing_retrieved_at": capture.retrieved_at,
        "listing_sha256": capture.sha256,
        "listed_file_anchors": en.anchors,
        "unique_listed_files": en.unique_files,
        "listing_rows": en.targets.len(),
        "excluded": en.excluded.iter().map(|x| serde_json::json!({"endpoint": x.endpoint, "reason": x.reason})).collect::<Vec<_>>(),
        "rows_total": inv.target.len(),
        "rows_added": added,
        "rows_revised_title": revised,
        "rows_unlisted": unlisted,
        "new_digest": inv.inventory.digest,
        "supersedes": supersedes,
    });
    if let Err(e) = fs::write(out, inventory::to_toml(&inv)) {
        eprintln!("frr-archive: cannot write {out}: {e}");
        return ExitCode::from(EXIT_IO);
    }
    let appended = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .and_then(|mut fh| writeln!(fh, "{entry}"));
    if let Err(e) = appended {
        eprintln!("frr-archive: cannot append {log}: {e}");
        return ExitCode::from(EXIT_IO);
    }
    println!("{entry}");
    ExitCode::SUCCESS
}

fn verify(path: &str) -> ExitCode {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("frr-archive: cannot read {path}: {e}");
            return ExitCode::from(EXIT_IO);
        }
    };
    let inv: Inventory = match inventory::parse(&text) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_REFUSED);
        }
    };
    let violations = inventory::validate(&inv);
    let mut by_src: BTreeMap<&str, usize> = BTreeMap::new();
    for t in &inv.target {
        *by_src.entry(t.src.as_str()).or_default() += 1;
    }
    println!(
        "{}",
        serde_json::json!({
            "digest": inv.inventory.digest,
            "recomputed": inventory::digest(&inv.target),
            "rows": inv.target.len(),
            "rows_by_src": by_src,
            "violations": violations.iter().map(ToString::to_string).collect::<Vec<_>>(),
        })
    );
    if violations.iter().any(|v| v.rule == "digest") {
        ExitCode::from(EXIT_INTEGRITY)
    } else if violations.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(EXIT_REFUSED)
    }
}
