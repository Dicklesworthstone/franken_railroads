//! `frr-archive`: the Week-0 archive tool (BD-0007).
//!
//! ```text
//! frr-archive inventory build --listing <html> --retrieved-at <utc> --frozen-at <utc>
//!                             --out <toml> --log <jsonl> [--base <toml>] [--listing-url <url>]
//! frr-archive inventory verify <toml>
//! frr-archive inventory freeze <rows.toml> --frozen-at <utc> --out <toml>
//! frr-archive capture <inventory> --out <root> --second-copy <root> [--manifest <jsonl>]
//!             [--inbox <dir>] [--report <json>] [--dry-run] [--target <id>]... [--url <endpoint>]
//!             [--listing <html>] [--lost-after <utc>] [--recapture] [--delay-ms <n>]
//!             [--targets-file <path>] [--max-consecutive-failures <n>]
//! frr-archive adopt <raw-dir> --log <jsonl> --inventory <toml> --origin <text> --out <root>
//!             --second-copy <root> [--second-copy-label <name>] [--manifest <jsonl>] [--report <json>]
//! frr-archive manifest verify <jsonl> [--store <root>] [--second-copy <root>] [--head <sha256:hex>] [--report <json>]
//! frr-archive manifest supersede <inventory> --manifest <jsonl> --target <placeholder>
//!             --by <id[,id...]> --reason <text>
//! frr-archive archive observe-service <csv> --sha256 <hex>
//! frr-archive archive service-periods <inventory> --manifest <jsonl> --store <root>
//!             --inventory-digest <sha256:hex> --manifest-sha256 <sha256:hex> [--head <sha256:hex>] [--table]
//! ```
//!
//! Exits (CV-3 numbering, HYPOTHESIS for this tool): 0 OK; 2 usage; 3 refused
//! (the inventory breaks a rule, a re-freeze is not append-only, an endpoint
//! outside the inventory, a manual drop without attestation); 4 environment
//! (every network request failed); 5 store I/O; 6 conflict (the manifest head
//! moved and retries ran out); 8 integrity (a digest or a blob does not
//! re-hash, the chain is broken). Exit 1 is never emitted.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::process::ExitCode;

use frr_archive::inventory::{self, Inventory};
use frr_archive::listing::{self, ListingCapture};
use frr_archive::{appj, catalog, sha256_hex};

const EXIT_OK: u8 = 0;
const EXIT_USAGE: u8 = 2;
const EXIT_REFUSED: u8 = 3;
const EXIT_IO: u8 = 5;
const EXIT_CONFLICT: u8 = 6;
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
        ["inventory", "freeze", rest @ ..] => freeze(rest),
        ["inventory", "append", rest @ ..] => append_rows(rest),
        ["capture", rest @ ..] => capture(rest),
        ["adopt", rest @ ..] => adopt(rest),
        ["manifest", "verify", rest @ ..] => manifest_verify(rest),
        ["manifest", "replicate", rest @ ..] => manifest_replicate(rest),
        ["manifest", "supersede", rest @ ..] => manifest_supersede(rest),
        ["archive", "plan", rest @ ..] => archive_plan(rest),
        ["archive", "audit", rest @ ..] => archive_audit(rest),
        ["archive", "observe-service", path, "--sha256", hex] => observe_service(path, hex),
        ["archive", "service-periods", rest @ ..] => service_periods(rest),
        ["archive", "plant-missing-target", rest @ ..] => archive_plant_missing(rest),
        ["gate-record", "build", rest @ ..] => gate_record_build(rest),
        ["gate-record", "check", rest @ ..] => gate_record_check(rest),
        ["gate-record", "ledger", rest @ ..] => gate_record_ledger(rest),
        ["gate-record", "plant-lost-unlisted", rest @ ..] => gate_record_plant(rest),
        _ => {
            eprintln!(
                "       frr-archive archive observe-service <csv> --sha256 <hex>\n       frr-archive archive service-periods <inventory> --manifest <jsonl> --store <root> --inventory-digest <sha256:hex> --manifest-sha256 <sha256:hex> [--head <sha256:hex>] [--table]"
            );
            eprintln!(
                "usage: frr-archive inventory build --listing <html> --retrieved-at <utc> --frozen-at <utc> --out <toml> --log <jsonl> [--base <toml>] [--listing-url <url>]\n       frr-archive inventory verify <toml>\n       frr-archive inventory freeze <rows.toml> --frozen-at <utc> --out <toml>\n       frr-archive inventory append <base.toml> --rows <rows.toml> --frozen-at <utc> --out <toml> --log <jsonl>\n       frr-archive capture <inventory> --out <root> --second-copy <root> [--manifest <jsonl>] [--inbox <dir>] [--report <json>] [--dry-run] [--target <id>]... [--url <endpoint>] [--listing <html>] [--lost-after <utc>] [--recapture] [--delay-ms <n>] [--targets-file <path>] [--max-consecutive-failures <n>]\n       frr-archive adopt <raw-dir> --log <jsonl> --inventory <toml> --origin <text> --out <root> --second-copy <root> [--second-copy-label <name>] [--manifest <jsonl>] [--report <json>]\n       frr-archive manifest verify <jsonl> [--store <root>] [--second-copy <root>] [--head <sha256:hex>] [--report <json>]\n       frr-archive manifest replicate <jsonl> --store <root> --to <root> [--report <json>]\n       frr-archive manifest supersede <inventory> --manifest <jsonl> --target <placeholder> --by <id[,id...]> --reason <text>\n       frr-archive archive plan <inventory> --manifest <jsonl> --out <tsv>\n       frr-archive archive audit <inventory> --manifest <jsonl> --retained <jsonl> --store <root> --second-copy <root> --out <dir>\n       frr-archive archive plant-missing-target <inventory> --frozen-at <utc> --out <toml>\n       frr-archive gate-record build --repo <root> --inventory <rel> --manifest <rel> --run-receipt <rel> --links <path[,path...]> --commit <sha> --date <YYYY-MM-DD> --measured-by <id> --reviewer <name> --out <md>\n       frr-archive gate-record check <record.md> --repo <root> --inventory <toml> --manifest <jsonl> [--run-log <jsonl|receipt>] [--keys <toml>] [--as <rel>] [--report <json>]\n       frr-archive gate-record ledger <report.json> --repo <root> --record <rel> --out <json>\n       frr-archive gate-record plant-lost-unlisted <record.md> --out <md>"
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
                return ExitCode::from(if base_violations.iter().any(|v| v.rule == "digest") {
                    EXIT_INTEGRITY
                } else {
                    EXIT_REFUSED
                });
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
                        old.target
                            .iter()
                            .any(|o| &o.target_id == parent && o.expected_title != t.expected_title)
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

/// Parse `--flag value`, boolean `--flag` and repeatable `--target`.
struct Args<'a> {
    positional: Vec<&'a str>,
    values: BTreeMap<&'a str, &'a str>,
    bools: BTreeSet<&'a str>,
    targets: Vec<&'a str>,
}

fn parse_args<'a>(
    rest: &[&'a str],
    value_flags: &[&str],
    bool_flags: &[&str],
) -> Result<Args<'a>, String> {
    let mut a = Args {
        positional: Vec::new(),
        values: BTreeMap::new(),
        bools: BTreeSet::new(),
        targets: Vec::new(),
    };
    let mut it = rest.iter();
    while let Some(arg) = it.next() {
        let Some(name) = arg.strip_prefix("--") else {
            a.positional.push(arg);
            continue;
        };
        if bool_flags.contains(&name) {
            a.bools.insert(name);
        } else if name == "target" {
            a.targets.push(it.next().ok_or("--target needs a value")?);
        } else if value_flags.contains(&name) {
            let v = it.next().ok_or_else(|| format!("--{name} needs a value"))?;
            if a.values.insert(name, v).is_some() {
                return Err(format!("--{name} given twice"));
            }
        } else {
            return Err(format!("unknown flag --{name}"));
        }
    }
    Ok(a)
}

fn report_preflight(a: &Args<'_>) -> Result<(), u8> {
    let mut destinations: Vec<std::path::PathBuf> = a
        .values
        .get("report")
        .map(std::path::PathBuf::from)
        .into_iter()
        .collect();
    if let Some(out) = a.values.get("out") {
        destinations.push(std::path::Path::new(out).join("report.json"));
    }
    if destinations.is_empty() {
        return Ok(());
    }
    let mut files = Vec::new();
    let mut directories = Vec::new();
    for input in &a.positional {
        let path = std::path::PathBuf::from(input);
        if path.is_dir() {
            directories.push(path);
        } else {
            files.push(path);
        }
    }
    for flag in ["log", "inventory", "listing", "targets-file", "manifest"] {
        if let Some(path) = a.values.get(flag) {
            files.push(std::path::PathBuf::from(path));
        }
    }
    if let Some(path) = a.values.get("inbox") {
        directories.push(std::path::PathBuf::from(path));
    }
    for flag in ["out", "store", "second-copy", "to"] {
        if let Some(root) = a.values.get(flag) {
            let root = std::path::PathBuf::from(root);
            directories.push(root.join("store"));
            directories.push(root.join("store/open/raw"));
            directories.push(root.join("inbox"));
            files.push(root.join("week0_manifest.jsonl"));
        }
    }
    for path in destinations {
        frr_archive::report::validate_destination(&path, &files, &directories).map_err(
            |error| {
                eprintln!("frr-archive: unsafe report destination: {error}");
                if error.kind() == std::io::ErrorKind::InvalidInput {
                    EXIT_REFUSED
                } else {
                    EXIT_IO
                }
            },
        )?;
    }
    Ok(())
}

fn write_report(path: Option<&&str>, json: &serde_json::Value) -> Result<(), u8> {
    println!("{json}");
    if let Some(p) = path
        && let Err(e) = frr_archive::report::write_atomic(
            std::path::Path::new(p),
            format!("{json:#}\n").as_bytes(),
        )
    {
        eprintln!("frr-archive: cannot write {p}: {e}");
        return Err(EXIT_IO);
    }
    Ok(())
}

fn capture(rest: &[&str]) -> ExitCode {
    use frr_archive::capture;
    let a = match parse_args(
        rest,
        &[
            "out",
            "second-copy",
            "second-copy-label",
            "manifest",
            "inbox",
            "report",
            "url",
            "listing",
            "lost-after",
            "delay-ms",
            "targets-file",
            "max-consecutive-failures",
        ],
        &["dry-run", "recapture"],
    ) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let ([inventory_path], Some(out)) = (a.positional.as_slice(), a.values.get("out")) else {
        eprintln!("frr-archive: capture needs one <inventory> and --out <root>");
        return ExitCode::from(EXIT_USAGE);
    };
    if let Err(code) = report_preflight(&a) {
        return ExitCode::from(code);
    }
    let inv = match fs::read_to_string(inventory_path)
        .map_err(|e| e.to_string())
        .and_then(|t| inventory::parse(&t).map_err(|e| e.to_string()))
    {
        Ok(i) => i,
        Err(e) => {
            eprintln!("frr-archive: inventory {inventory_path}: {e}");
            return ExitCode::from(EXIT_REFUSED);
        }
    };
    let out = std::path::PathBuf::from(out);
    let Some(lost_after_ms) = frr_archive::time::parse_utc(
        a.values
            .get("lost-after")
            .copied()
            .unwrap_or(capture::DEFAULT_LOST_AFTER),
    ) else {
        eprintln!("frr-archive: --lost-after must be YYYY-MM-DDTHH:MM:SSZ");
        return ExitCode::from(EXIT_USAGE);
    };
    let Ok(delay_ms) = a
        .values
        .get("delay-ms")
        .copied()
        .unwrap_or("1000")
        .parse::<u64>()
    else {
        eprintln!("frr-archive: --delay-ms must be a number");
        return ExitCode::from(EXIT_USAGE);
    };
    let mut listed_titles = BTreeMap::new();
    if let Some(p) = a.values.get("listing") {
        match fs::read(p) {
            Ok(b) => {
                for an in listing::anchors(&String::from_utf8_lossy(&b)) {
                    let title = if an.text.is_empty() {
                        an.title_attr.unwrap_or_default()
                    } else {
                        an.text
                    };
                    listed_titles
                        .entry(listing::absolute(&an.href))
                        .or_insert(title);
                }
            }
            Err(e) => {
                eprintln!("frr-archive: cannot read --listing {p}: {e}");
                return ExitCode::from(EXIT_IO);
            }
        }
    }
    if a.values.contains_key("targets-file") && !a.targets.is_empty() {
        eprintln!("frr-archive: give --target or --targets-file, not both");
        return ExitCode::from(EXIT_USAGE);
    }
    let order: Option<Vec<String>> = match a.values.get("targets-file") {
        Some(p) => match fs::read_to_string(p) {
            Ok(t) => Some(
                t.lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty() && !l.starts_with('#'))
                    .map(str::to_string)
                    .collect(),
            ),
            Err(e) => {
                eprintln!("frr-archive: cannot read --targets-file {p}: {e}");
                return ExitCode::from(EXIT_IO);
            }
        },
        None => None,
    };
    let Ok(max_consecutive_failures) = a
        .values
        .get("max-consecutive-failures")
        .copied()
        .unwrap_or("10")
        .parse::<usize>()
    else {
        eprintln!("frr-archive: --max-consecutive-failures must be a number");
        return ExitCode::from(EXIT_USAGE);
    };
    let opt = capture::Options {
        manifest: a.values.get("manifest").map_or_else(
            || out.join("week0_manifest.jsonl"),
            std::path::PathBuf::from,
        ),
        inbox: a
            .values
            .get("inbox")
            .map_or_else(|| out.join("inbox/manual"), std::path::PathBuf::from),
        second_copy: a.values.get("second-copy").map(std::path::PathBuf::from),
        second_copy_label: a.values.get("second-copy-label").map_or_else(
            || capture::DEFAULT_SECOND_COPY_LABEL.to_string(),
            |s| (*s).to_string(),
        ),
        out,
        dry_run: a.bools.contains("dry-run"),
        targets: match &order {
            Some(o) => Some(o.iter().cloned().collect()),
            None => (!a.targets.is_empty())
                .then(|| a.targets.iter().map(|s| (*s).to_string()).collect()),
        },
        order,
        max_consecutive_failures,
        url: a.values.get("url").map(|s| (*s).to_string()),
        listed_titles,
        lost_after_ms,
        recapture: a.bools.contains("recapture"),
        delay: std::time::Duration::from_millis(delay_ms),
    };
    let http = frr_archive::fetch::Http::default();
    let report = capture::run(&inv, &opt, &http, &frr_archive::time::now_ms);
    let json = serde_json::to_value(&report).expect("a report always serializes");
    if (report.selected > 0 || opt.out.is_dir())
        && let Err(e) =
            frr_archive::output::write_report(&opt.out, format!("{json:#}\n").as_bytes())
    {
        eprintln!("frr-archive: {e}");
        return ExitCode::from(e.exit_code());
    }
    if let Err(code) = write_report(a.values.get("report"), &json) {
        return ExitCode::from(code);
    }
    for n in report
        .refused
        .iter()
        .chain(&report.failed_attempts)
        .chain(&report.awaiting_manual)
    {
        eprintln!("frr-archive: {} {}", n.target_id, n.reason);
    }
    for f in report.integrity_failures.iter().chain(&report.io_errors) {
        eprintln!("frr-archive: {f}");
    }
    ExitCode::from(report.exit)
}

fn manifest_verify(rest: &[&str]) -> ExitCode {
    let a = match parse_args(rest, &["store", "second-copy", "head", "report"], &[]) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let [path] = a.positional.as_slice() else {
        eprintln!("frr-archive: manifest verify needs one <manifest>");
        return ExitCode::from(EXIT_USAGE);
    };
    if let Err(code) = report_preflight(&a) {
        return ExitCode::from(code);
    }
    if a.values
        .get("head")
        .is_some_and(|h| !frr_archive::manifest::is_digest(h))
    {
        eprintln!("frr-archive: --head needs sha256: followed by 64 lowercase hexadecimal digits");
        return ExitCode::from(EXIT_USAGE);
    }
    let v = frr_archive::capture::verify_with_head(
        std::path::Path::new(path),
        a.values.get("store").map(std::path::Path::new),
        a.values.get("second-copy").map(std::path::Path::new),
        a.values.get("head").copied(),
    );
    let json = serde_json::to_value(&v).expect("a report always serializes");
    if let Err(code) = write_report(a.values.get("report"), &json) {
        return ExitCode::from(code);
    }
    for f in &v.failures {
        eprintln!("frr-archive: {f}");
    }
    ExitCode::from(v.exit)
}

/// `manifest supersede <inventory> --manifest <jsonl> --target <placeholder>
/// --by <id[,id...]> --reason <text>` (BD-0009): append the `Superseded` row
/// that resolves a provisional placeholder (see `frr_archive::supersede`).
fn manifest_supersede(rest: &[&str]) -> ExitCode {
    let a = match parse_args(rest, &["manifest", "by", "reason"], &[]) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let ([inv_path], [target], Some(manifest), Some(by), Some(reason)) = (
        a.positional.as_slice(),
        a.targets.as_slice(),
        a.values.get("manifest"),
        a.values.get("by"),
        a.values.get("reason"),
    ) else {
        eprintln!(
            "frr-archive: manifest supersede needs <inventory>, one --target, --manifest, --by and --reason"
        );
        return ExitCode::from(EXIT_USAGE);
    };
    let inv = match fs::read_to_string(inv_path)
        .map_err(|e| format!("{inv_path}: {e}"))
        .and_then(|t| inventory::parse(&t).map_err(|e| format!("{inv_path}: {e}")))
    {
        Ok(i) => i,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_REFUSED);
        }
    };
    let path = std::path::Path::new(manifest);
    let rows = match frr_archive::manifest::read_rows(path)
        .and_then(|rows| frr_archive::manifest::verify_chain(&rows).map(|_| rows))
    {
        Ok(rows) => rows,
        Err(e) => {
            eprintln!("frr-archive: {manifest}: {e}");
            return ExitCode::from(EXIT_INTEGRITY);
        }
    };
    let by: Vec<String> = by
        .split(',')
        .map(str::trim)
        .filter(|b| !b.is_empty())
        .map(str::to_string)
        .collect();
    let row = match frr_archive::supersede::row(&inv, &rows, target, &by, reason) {
        Ok(row) => row,
        Err(e) => {
            eprintln!("frr-archive: refused: {e}");
            return ExitCode::from(EXIT_REFUSED);
        }
    };
    match frr_archive::manifest::append(path, &frr_archive::manifest::head(&rows), &row) {
        Ok(head) => {
            println!(
                "{}",
                serde_json::json!({"target_id": target, "superseded_by": by, "head": head})
            );
            ExitCode::from(EXIT_OK)
        }
        Err(e @ frr_archive::manifest::ManifestError::Conflict { .. }) => {
            eprintln!("frr-archive: {e}");
            ExitCode::from(EXIT_CONFLICT)
        }
        Err(e) => {
            eprintln!("frr-archive: {e}");
            ExitCode::from(EXIT_IO)
        }
    }
}

/// Inspect an explicitly identified EP 787 CSV locally, without acquiring
/// anything or creating a manifest entry.
fn observe_service(path: &str, hex: &str) -> ExitCode {
    if !frr_archive::manifest::is_sha256(hex) {
        eprintln!("frr-archive: --sha256 requires a lower-case content hash");
        return ExitCode::from(EXIT_USAGE);
    }
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("frr-archive: {path}: {e}");
            return ExitCode::from(EXIT_IO);
        }
    };
    let blob = frr_archive::manifest::BlobRef {
        bytes: bytes.len() as u64,
        media_type: "text/csv".into(),
        sha256: hex.into(),
    };
    let periods = frr_archive::capture::observe_service(std::slice::from_ref(&blob), Some(&bytes));
    let exit = match periods.unresolved.first().map(|i| i.problem) {
        Some(frr_archive::service::Problem::DigestMismatch) => EXIT_INTEGRITY,
        Some(_) => EXIT_REFUSED,
        None => EXIT_OK,
    };
    println!(
        "{}",
        serde_json::json!({
            "blob": blob, "observed_coverage": periods.coverage(), "periods": periods
        })
    );
    ExitCode::from(exit)
}

/// Resolve both pins before reading any source blob. Only stdout receives
/// the projection. A historical prefix may be selected by its chain head.
fn service_periods(rest: &[&str]) -> ExitCode {
    use frr_archive::{gate, manifest, service};
    let required = ["manifest", "store", "inventory-digest", "manifest-sha256"];
    let read = || -> Result<u8, (u8, String)> {
        let mut flags = required.to_vec();
        flags.push("head");
        let a = parse_args(rest, &flags, &["table"]).map_err(|e| (EXIT_USAGE, e))?;
        if a.positional.len() != 1
            || !a.targets.is_empty()
            || required.iter().any(|f| !a.values.contains_key(f))
        {
            return Err((EXIT_USAGE, "service-periods needs an inventory, --manifest, --store, --inventory-digest and --manifest-sha256".into()));
        }
        let text = fs::read_to_string(a.positional[0]).map_err(|e| (EXIT_IO, e.to_string()))?;
        let inv = inventory::parse(&text).map_err(|e| (EXIT_REFUSED, e.to_string()))?;
        if inv.inventory.digest != a.values["inventory-digest"] {
            return Err((
                EXIT_INTEGRITY,
                "inventory differs from requested cut".into(),
            ));
        }
        if let Some(problem) = inventory::validate(&inv).first() {
            return Err((EXIT_INTEGRITY, problem.to_string()));
        }
        let all = manifest::read_rows(std::path::Path::new(a.values["manifest"]))
            .map_err(|e| (EXIT_INTEGRITY, e.to_string()))?;
        let rows = match a.values.get("head") {
            Some(head) => service::at_head(&all, head).map_err(|e| (EXIT_INTEGRITY, e))?,
            None => all.as_slice(),
        };
        if service::manifest_sha256(rows) != a.values["manifest-sha256"] {
            return Err((EXIT_INTEGRITY, "manifest differs from requested cut".into()));
        }
        let root = std::path::Path::new(a.values["store"]);
        let view = if a.bools.contains("table") {
            let (text, view) =
                gate::preview_table(&inv, rows, root).map_err(|e| (EXIT_INTEGRITY, e))?;
            print!("{text}");
            view
        } else {
            let view = service::project(&inv, rows, root).map_err(|e| (EXIT_INTEGRITY, e))?;
            serde_json::to_writer(std::io::stdout().lock(), &view)
                .map_err(|e| (EXIT_IO, e.to_string()))?;
            println!();
            view
        };
        for (id, t) in &view.targets {
            if let Some(issue) = t.periods.unresolved.first() {
                eprintln!("frr-archive: {id}: {:?}", issue.problem);
            }
        }
        Ok(if view.resolved() {
            EXIT_OK
        } else {
            EXIT_REFUSED
        })
    };
    match read() {
        Ok(code) => ExitCode::from(code),
        Err((code, msg)) => {
            eprintln!("frr-archive: {msg}");
            ExitCode::from(code)
        }
    }
}

/// `archive plan <inventory> --manifest <jsonl> --out <tsv>` (BD-0010): the
/// runner steps, one tab-separated `<step> <object> <predicate>` per line.
fn archive_plan(rest: &[&str]) -> ExitCode {
    let a = match parse_args(rest, &["manifest", "out"], &[]) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let ([inv_path], Some(manifest), Some(out)) = (
        a.positional.as_slice(),
        a.values.get("manifest"),
        a.values.get("out"),
    ) else {
        eprintln!("frr-archive: archive plan needs <inventory>, --manifest and --out");
        return ExitCode::from(EXIT_USAGE);
    };
    let inv = match fs::read_to_string(inv_path)
        .map_err(|e| format!("{inv_path}: {e}"))
        .and_then(|t| inventory::parse(&t).map_err(|e| format!("{inv_path}: {e}")))
    {
        Ok(i) => i,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_REFUSED);
        }
    };
    let lines: Vec<String> = match fs::read_to_string(manifest) {
        Ok(t) => t
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(str::to_string)
            .collect(),
        Err(e) => {
            eprintln!("frr-archive: {manifest}: {e}");
            return ExitCode::from(EXIT_IO);
        }
    };
    let steps = match frr_archive::audit::plan(&inv, &lines) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_REFUSED);
        }
    };
    if let Err(e) = fs::write(out, frr_archive::audit::plan_tsv(&steps)) {
        eprintln!("frr-archive: cannot write {out}: {e}");
        return ExitCode::from(EXIT_IO);
    }
    println!(
        "{}",
        serde_json::json!({"steps": steps.len(), "targets": inv.target.len()})
    );
    ExitCode::from(EXIT_OK)
}

/// `archive plant-missing-target <inventory> --frozen-at <utc> --out <toml>`
/// (BD-0010 `E2E_PLANT=missing_target`): the inventory plus one row with no
/// disposition, re-frozen. A verifier fixture; never an archive inventory.
fn archive_plant_missing(rest: &[&str]) -> ExitCode {
    let a = match parse_args(rest, &["frozen-at", "out"], &[]) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let ([inv_path], Some(frozen_at), Some(out)) = (
        a.positional.as_slice(),
        a.values.get("frozen-at"),
        a.values.get("out"),
    ) else {
        eprintln!(
            "frr-archive: archive plant-missing-target needs <inventory>, --frozen-at and --out"
        );
        return ExitCode::from(EXIT_USAGE);
    };
    let planted = fs::read_to_string(inv_path)
        .map_err(|e| format!("{inv_path}: {e}"))
        .and_then(|t| inventory::parse(&t).map_err(|e| format!("{inv_path}: {e}")))
        .and_then(|inv| frr_archive::audit::plant_missing_target(&inv, frozen_at));
    let planted = match planted {
        Ok(p) => p,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_REFUSED);
        }
    };
    if let Err(e) = fs::write(out, inventory::to_toml(&planted)) {
        eprintln!("frr-archive: cannot write {out}: {e}");
        return ExitCode::from(EXIT_IO);
    }
    println!(
        "{}",
        serde_json::json!({"rows": planted.target.len(), "digest": planted.inventory.digest, "supersedes": planted.inventory.supersedes})
    );
    ExitCode::from(EXIT_OK)
}

/// `archive audit <inventory> --manifest --retained --store --second-copy
/// --out <dir>` (BD-0010): the per-check reports the runner judges.
fn archive_audit(rest: &[&str]) -> ExitCode {
    let a = match parse_args(
        rest,
        &["manifest", "retained", "store", "second-copy", "out"],
        &[],
    ) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let get = |k: &str| a.values.get(k).map(std::path::Path::new);
    let ([inv_path], Some(manifest), Some(retained), Some(store), Some(second), Some(out)) = (
        a.positional.as_slice(),
        get("manifest"),
        get("retained"),
        get("store"),
        get("second-copy"),
        get("out"),
    ) else {
        eprintln!(
            "frr-archive: archive audit needs <inventory>, --manifest, --retained, --store, --second-copy and --out"
        );
        return ExitCode::from(EXIT_USAGE);
    };
    let input = frr_archive::audit::Inputs {
        inventory: std::path::Path::new(inv_path),
        manifest,
        retained,
        store,
        second,
    };
    match frr_archive::audit::audit(&input, out) {
        Ok(()) => ExitCode::from(EXIT_OK),
        Err(e) => {
            eprintln!("frr-archive: {e}");
            ExitCode::from(EXIT_IO)
        }
    }
}

fn manifest_replicate(rest: &[&str]) -> ExitCode {
    let a = match parse_args(rest, &["store", "to", "report"], &[]) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let ([path], Some(store), Some(to)) = (
        a.positional.as_slice(),
        a.values.get("store"),
        a.values.get("to"),
    ) else {
        eprintln!("frr-archive: manifest replicate needs <manifest>, --store and --to");
        return ExitCode::from(EXIT_USAGE);
    };
    if let Err(code) = report_preflight(&a) {
        return ExitCode::from(code);
    }
    let v = frr_archive::capture::replicate(
        std::path::Path::new(path),
        std::path::Path::new(store),
        std::path::Path::new(to),
    );
    let json = serde_json::to_value(&v).expect("a report always serializes");
    if let Err(code) = write_report(a.values.get("report"), &json) {
        return ExitCode::from(code);
    }
    for f in &v.failures {
        eprintln!("frr-archive: {f}");
    }
    ExitCode::from(v.exit)
}

/// `[[target]]` rows without a header: the input of `inventory freeze`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Unfrozen {
    target: Vec<inventory::Target>,
}

/// Freeze hand-written rows (fixture inventories for tests and e2e). The
/// committed Week-0 inventory is built by `inventory build`, not this.
fn freeze(rest: &[&str]) -> ExitCode {
    let a = match parse_args(rest, &["frozen-at", "out"], &[]) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let ([input], Some(frozen_at), Some(out)) = (
        a.positional.as_slice(),
        a.values.get("frozen-at"),
        a.values.get("out"),
    ) else {
        eprintln!("frr-archive: inventory freeze needs <rows.toml>, --frozen-at and --out");
        return ExitCode::from(EXIT_USAGE);
    };
    if frr_archive::time::parse_utc(frozen_at).is_none() {
        eprintln!("frr-archive: --frozen-at must be YYYY-MM-DDTHH:MM:SSZ");
        return ExitCode::from(EXIT_USAGE);
    }
    let rows: Unfrozen = match fs::read_to_string(input)
        .map_err(|e| e.to_string())
        .and_then(|t| toml::from_str(&t).map_err(|e| e.to_string()))
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("frr-archive: {input}: {e}");
            return ExitCode::from(EXIT_REFUSED);
        }
    };
    let inv = inventory::freeze(rows.target, frozen_at, None);
    if let Err(e) = fs::write(out, inventory::to_toml(&inv)) {
        eprintln!("frr-archive: cannot write {out}: {e}");
        return ExitCode::from(EXIT_IO);
    }
    println!(
        "{}",
        serde_json::json!({"rows": inv.target.len(), "digest": inv.inventory.digest})
    );
    ExitCode::from(EXIT_OK)
}

/// Re-freeze `<base>` with the rows of `--rows` appended (new IDs only, old
/// rows byte-equal, `supersedes` = the base digest), refusing a result that
/// breaks any inventory rule; nothing is written on refusal.
fn append_rows(rest: &[&str]) -> ExitCode {
    let a = match parse_args(rest, &["rows", "frozen-at", "out", "log"], &[]) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let ([base], Some(rows), Some(frozen_at), Some(out), Some(log)) = (
        a.positional.as_slice(),
        a.values.get("rows"),
        a.values.get("frozen-at"),
        a.values.get("out"),
        a.values.get("log"),
    ) else {
        eprintln!(
            "frr-archive: inventory append needs <base.toml>, --rows, --frozen-at, --out and --log"
        );
        return ExitCode::from(EXIT_USAGE);
    };
    if frr_archive::time::parse_utc(frozen_at).is_none() {
        eprintln!("frr-archive: --frozen-at must be YYYY-MM-DDTHH:MM:SSZ");
        return ExitCode::from(EXIT_USAGE);
    }
    let read = |p: &str| fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
    let old =
        match read(base).and_then(|t| inventory::parse(&t).map_err(|e| format!("{base}: {e}"))) {
            Ok(i) => i,
            Err(e) => {
                eprintln!("frr-archive: {e}");
                return ExitCode::from(EXIT_REFUSED);
            }
        };
    let add: Unfrozen =
        match read(rows).and_then(|t| toml::from_str(&t).map_err(|e| format!("{rows}: {e}"))) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("frr-archive: {e}");
                return ExitCode::from(EXIT_REFUSED);
            }
        };
    let added: Vec<String> = add.target.iter().map(|t| t.target_id.clone()).collect();
    let new = match inventory::refreeze(&old, add.target, frozen_at) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_REFUSED);
        }
    };
    let violations = inventory::validate(&new);
    if !violations.is_empty() || inventory::check_appends_only(&old, &new).is_err() {
        eprintln!(
            "frr-archive: the appended inventory is refused: {}",
            violations
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ")
        );
        return ExitCode::from(EXIT_REFUSED);
    }
    // The lineage entry lets a reader walk every digest back to the listing
    // freeze and replay each append from its rows file.
    let entry = serde_json::json!({
        "kind": "append",
        "frozen_at": frozen_at,
        "rows_file": rows,
        "rows_added": added,
        "rows_total": new.target.len(),
        "new_digest": new.inventory.digest,
        "supersedes": new.inventory.supersedes,
    });
    if let Err(e) = fs::write(out, inventory::to_toml(&new)) {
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
    ExitCode::from(EXIT_OK)
}

fn adopt(rest: &[&str]) -> ExitCode {
    let a = match parse_args(
        rest,
        &[
            "log",
            "inventory",
            "origin",
            "out",
            "second-copy",
            "second-copy-label",
            "manifest",
            "report",
        ],
        &[],
    ) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let get = |k: &str| a.values.get(k).copied();
    let ([raw_dir], Some(log), Some(inv_path), Some(origin), Some(out), Some(second)) = (
        a.positional.as_slice(),
        get("log"),
        get("inventory"),
        get("origin"),
        get("out"),
        get("second-copy"),
    ) else {
        eprintln!(
            "frr-archive: adopt needs <raw-dir>, --log, --inventory, --origin, --out and --second-copy"
        );
        return ExitCode::from(EXIT_USAGE);
    };
    if let Err(code) = report_preflight(&a) {
        return ExitCode::from(code);
    }
    let inv = match fs::read_to_string(inv_path)
        .map_err(|e| e.to_string())
        .and_then(|t| inventory::parse(&t).map_err(|e| e.to_string()))
    {
        Ok(i) => i,
        Err(e) => {
            eprintln!("frr-archive: inventory {inv_path}: {e}");
            return ExitCode::from(EXIT_REFUSED);
        }
    };
    let out = std::path::PathBuf::from(out);
    let opt = frr_archive::adopt::AdoptOptions {
        raw_dir: raw_dir.into(),
        log: log.into(),
        origin: origin.to_string(),
        manifest: get("manifest").map_or_else(
            || out.join("week0_manifest.jsonl"),
            std::path::PathBuf::from,
        ),
        second_copy: second.into(),
        second_copy_label: get("second-copy-label")
            .unwrap_or(frr_archive::capture::DEFAULT_SECOND_COPY_LABEL)
            .to_string(),
        out,
    };
    let report = frr_archive::adopt::adopt(&inv, &opt, frr_archive::time::now_ms());
    let json = serde_json::to_value(&report).expect("a report always serializes");
    if let Err(e) = frr_archive::output::write_report(&opt.out, format!("{json:#}\n").as_bytes()) {
        eprintln!("frr-archive: {e}");
        return ExitCode::from(e.exit_code());
    }
    if let Err(code) = write_report(a.values.get("report"), &json) {
        return ExitCode::from(code);
    }
    for n in report.refused.iter().chain(&report.hash_mismatches) {
        eprintln!("frr-archive: {} {}", n.target_id, n.reason);
    }
    for u in &report.unmapped {
        eprintln!("frr-archive: unmapped {:?}: {}", u.paths, u.reason);
    }
    for f in report.integrity_failures.iter().chain(&report.io_errors) {
        eprintln!("frr-archive: {f}");
    }
    ExitCode::from(report.exit)
}

/// The inventory, the manifest's rows and file sha256, and BD-0010's run.
type GateInputs = (
    Inventory,
    Vec<frr_archive::manifest::Row>,
    String,
    frr_archive::gate::Run,
);

/// Inputs both `gate-record` verbs read: the inventory, the manifest and
/// BD-0010's run (its `log.jsonl` or its CV-7 receipt).
fn gate_inputs(
    inv_path: &std::path::Path,
    manifest: &std::path::Path,
    log: &std::path::Path,
) -> Result<GateInputs, (u8, String)> {
    let shown = |p: &std::path::Path| p.display().to_string();
    let inv = fs::read_to_string(inv_path)
        .map_err(|e| (EXIT_IO, format!("{}: {e}", shown(inv_path))))
        .and_then(|t| {
            inventory::parse(&t).map_err(|e| (EXIT_REFUSED, format!("{}: {e}", shown(inv_path))))
        })?;
    let rows = frr_archive::manifest::read_rows(manifest)
        .map_err(|e| (EXIT_INTEGRITY, format!("{}: {e}", shown(manifest))))?;
    let manifest_sha = fs::read(manifest)
        .map(|b| format!("sha256:{}", sha256_hex(&b)))
        .map_err(|e| (EXIT_IO, format!("{}: {e}", shown(manifest))))?;
    if manifest_sha != frr_archive::service::manifest_sha256(&rows) {
        return Err((
            EXIT_INTEGRITY,
            "manifest changed while reading the gate inputs".into(),
        ));
    }
    let run = fs::read_to_string(log)
        .map_err(|e| (EXIT_IO, format!("{}: {e}", shown(log))))
        .and_then(|t| {
            frr_archive::gate::read_run(&t)
                .map_err(|e| (EXIT_REFUSED, format!("{}: {e}", shown(log))))
        })?;
    Ok((inv, rows, manifest_sha, run))
}

/// Host-specific or signed text that must never reach a committed record.
fn host_text(text: &str, repo: &std::path::Path) -> Option<String> {
    let mut marks: Vec<String> = [
        "/Users/",
        "/Volumes/",
        "/private/",
        "X-Amz",
        "Signature=",
        "Security-Token",
    ]
    .iter()
    .map(|m| m.to_string())
    .collect();
    if let Ok(abs) = repo.canonicalize() {
        marks.push(abs.to_string_lossy().into_owned());
    }
    marks.into_iter().find(|m| text.contains(m.as_str()))
}

/// `gate-record build` (BD-0011): write the GATE-SRC-EP724-ARCHIVE record
/// from the evidence; the verdict is derived, never given, from the run the
/// cited BD-0010 receipt summarises. Paths are relative to `--repo` (they
/// are written into the record). Refuses to overwrite an existing file (the
/// record is immutable) and to write host paths or signed URLs.
fn gate_record_build(rest: &[&str]) -> ExitCode {
    let flags = [
        "repo",
        "inventory",
        "manifest",
        "run-receipt",
        "links",
        "commit",
        "date",
        "measured-by",
        "reviewer",
        "out",
    ];
    let a = match parse_args(rest, &flags, &[]) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    if let Some(missing) = flags.iter().find(|f| !a.values.contains_key(**f)) {
        eprintln!("frr-archive: gate-record build needs --{missing}");
        return ExitCode::from(EXIT_USAGE);
    }
    let repo = std::path::Path::new(a.values["repo"]);
    let receipt = a.values["run-receipt"];
    if let Some(f) = ["inventory", "manifest", "run-receipt"]
        .into_iter()
        .find(|f| !frr_archive::gate::repo_relative(a.values[*f]))
    {
        eprintln!(
            "frr-archive: --{f} {} is not a path inside --repo",
            a.values[f]
        );
        return ExitCode::from(EXIT_USAGE);
    }
    let (inv, rows, manifest_sha, run) = match gate_inputs(
        &repo.join(a.values["inventory"]),
        &repo.join(a.values["manifest"]),
        &repo.join(receipt),
    ) {
        Ok(x) => x,
        Err((code, e)) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(code);
        }
    };
    let unbound = frr_archive::gate::run_binding(&run, &inv, &manifest_sha);
    if !unbound.is_empty() {
        for p in &unbound {
            eprintln!("frr-archive: {receipt}: {p}");
        }
        eprintln!("frr-archive: refusing to build from a run over other inputs; rerun BD-0010");
        return ExitCode::from(EXIT_REFUSED);
    }
    let receipt_sha = match fs::read(repo.join(receipt)) {
        Ok(b) => format!("sha256:{}", sha256_hex(&b)),
        Err(e) => {
            eprintln!("frr-archive: {receipt}: {e}");
            return ExitCode::from(EXIT_IO);
        }
    };
    let reenum_path = "registries/archive/week0_reenumeration.jsonl";
    let reenumeration = match fs::read_to_string(repo.join(reenum_path)) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("frr-archive: {reenum_path}: {e}");
            return ExitCode::from(EXIT_IO);
        }
    };
    let links: Vec<String> = a.values["links"]
        .split(',')
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    let b = frr_archive::gate::Build {
        inventory: &inv,
        inventory_path: a.values["inventory"],
        rows: &rows,
        manifest_path: a.values["manifest"],
        run: &run,
        run_receipt: (receipt, &receipt_sha),
        links: &links,
        reenumeration: &reenumeration,
        commit: a.values["commit"],
        date: a.values["date"],
        measured_by: a.values["measured-by"],
        reviewer: a.values["reviewer"],
    };
    let store = repo.join(a.values["manifest"]);
    let text = match frr_archive::gate::build_with_store(&b, store.parent().unwrap_or(repo)) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_REFUSED);
        }
    };
    if let Some(m) = host_text(&text, repo) {
        eprintln!("frr-archive: refusing to write a record containing {m:?}");
        return ExitCode::from(EXIT_REFUSED);
    }
    let out = a.values["out"];
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(out)
    {
        Ok(mut f) => {
            if let Err(e) = f.write_all(text.as_bytes()) {
                eprintln!("frr-archive: cannot write {out}: {e}");
                return ExitCode::from(EXIT_IO);
            }
        }
        Err(e) => {
            eprintln!(
                "frr-archive: refusing to write {out}: {e} (a gate record is never rewritten)"
            );
            return ExitCode::from(EXIT_REFUSED);
        }
    }
    let (v, why) = frr_archive::gate::verdict(&inv, &rows, &run);
    println!(
        "{}",
        serde_json::json!({"record": out, "verdict": v, "reasons": why, "sha256": format!("sha256:{}", sha256_hex(text.as_bytes()))})
    );
    ExitCode::from(EXIT_OK)
}

/// `gate-record check <record.md>` (BD-0011 tests 2-7): judge a filed
/// record against the evidence. Exit 0 when every check holds, 8 otherwise.
fn gate_record_check(rest: &[&str]) -> ExitCode {
    let a = match parse_args(
        rest,
        &[
            "repo",
            "inventory",
            "manifest",
            "run-log",
            "keys",
            "as",
            "report",
        ],
        &[],
    ) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let ([record], Some(repo)) = (a.positional.as_slice(), a.values.get("repo")) else {
        eprintln!("frr-archive: gate-record check needs <record.md> and --repo");
        return ExitCode::from(EXIT_USAGE);
    };
    let repo = std::path::Path::new(repo);
    let text = match fs::read_to_string(repo.join(record)) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("frr-archive: {record}: {e}");
            return ExitCode::from(EXIT_IO);
        }
    };
    // The run is the evidence the record cites unless --run-log overrides it.
    let cited = frr_archive::gate::front_matter(&text)
        .ok()
        .and_then(|t| {
            t.get("evidence")
                .and_then(|e| e.get("path"))
                .and_then(|p| p.as_str().map(str::to_string))
        })
        .filter(|p| frr_archive::gate::repo_relative(p))
        .map(|p| repo.join(p));
    let Some(log) = a
        .values
        .get("run-log")
        .map(std::path::PathBuf::from)
        .or(cited)
    else {
        eprintln!(
            "frr-archive: {record} cites no [evidence] path inside the repository; pass --run-log"
        );
        return ExitCode::from(EXIT_USAGE);
    };
    let (Some(inv_path), Some(manifest)) = (a.values.get("inventory"), a.values.get("manifest"))
    else {
        eprintln!("frr-archive: gate-record check needs --inventory and --manifest");
        return ExitCode::from(EXIT_USAGE);
    };
    let (inv, rows, manifest_sha, run) = match gate_inputs(
        std::path::Path::new(inv_path),
        std::path::Path::new(manifest),
        &log,
    ) {
        Ok(x) => x,
        Err((code, e)) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(code);
        }
    };
    // `--as`: judge the text as if filed at that path (a planted copy).
    let rel = a.values.get("as").copied().unwrap_or(record);
    let mut report = frr_archive::gate::check(rel, &text, &inv, (&rows, &manifest_sha), &run, repo);
    if let Some(keys) = a.values.get("keys") {
        match fs::read_to_string(repo.join(keys)) {
            Ok(k) => frr_archive::gate::apply_keys(&mut report, &k, &text),
            Err(e) => {
                eprintln!("frr-archive: {keys}: {e}");
                return ExitCode::from(EXIT_IO);
            }
        }
    }
    let json = serde_json::to_string(&report).expect("a report always serializes");
    if let Some(out) = a.values.get("report")
        && let Err(e) = fs::write(out, format!("{json}\n"))
    {
        eprintln!("frr-archive: cannot write {out}: {e}");
        return ExitCode::from(EXIT_IO);
    }
    println!("{json}");
    for p in &report.problems {
        eprintln!("frr-archive: {record}: {p}");
    }
    ExitCode::from(if report.ok() { EXIT_OK } else { EXIT_INTEGRITY })
}

/// `gate-record ledger <report.json>` (BD-0011 e2e steps 4-6): BD-0005.1's
/// ledger report narrowed to GATE-SRC-EP724-ARCHIVE, the record's index row
/// and this gate's uses files. Exit 0 once written; the e2e predicate
/// judges the fields.
fn gate_record_ledger(rest: &[&str]) -> ExitCode {
    let a = match parse_args(rest, &["repo", "record", "out"], &[]) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let ([report_path], Some(repo), Some(record), Some(out)) = (
        a.positional.as_slice(),
        a.values.get("repo"),
        a.values.get("record"),
        a.values.get("out"),
    ) else {
        eprintln!(
            "frr-archive: gate-record ledger needs <report.json>, --repo, --record and --out"
        );
        return ExitCode::from(EXIT_USAGE);
    };
    let repo = std::path::Path::new(repo);
    let read = |p: &std::path::Path| fs::read(p).map_err(|e| format!("{}: {e}", p.display()));
    let result = (|| -> Result<frr_archive::gate::LedgerScope, String> {
        let bytes = read(std::path::Path::new(report_path))?;
        let report: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(|e| format!("{report_path}: {e}"))?;
        let record_bytes = read(&repo.join(record))?;
        let index =
            String::from_utf8_lossy(&read(&repo.join("docs/delivery/_index.jsonl"))?).into_owned();
        let mut uses = Vec::new();
        if let Ok(dirs) = fs::read_dir(repo.join("docs/delivery/uses")) {
            let mut dirs: Vec<_> = dirs.filter_map(Result::ok).collect();
            dirs.sort_by_key(fs::DirEntry::file_name);
            for d in dirs {
                let f = d.path().join(format!("{}.md", frr_archive::gate::GATE));
                if f.is_file() {
                    let rel = format!(
                        "docs/delivery/uses/{}/{}.md",
                        d.file_name().to_string_lossy(),
                        frr_archive::gate::GATE
                    );
                    uses.push((rel, String::from_utf8_lossy(&read(&f)?).into_owned()));
                }
            }
        }
        Ok(frr_archive::gate::ledger_scope(
            &report,
            &format!("sha256:{}", sha256_hex(&bytes)),
            &index,
            (record, &format!("sha256:{}", sha256_hex(&record_bytes))),
            &uses,
        ))
    })();
    let scope = match result {
        Ok(s) => s,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_IO);
        }
    };
    let json = serde_json::to_string(&scope).expect("a scope always serializes");
    if let Err(e) = fs::write(out, format!("{json}\n")) {
        eprintln!("frr-archive: cannot write {out}: {e}");
        return ExitCode::from(EXIT_IO);
    }
    println!("{json}");
    ExitCode::from(EXIT_OK)
}

/// `gate-record plant-lost-unlisted <record.md> --out <md>` (BD-0011
/// `E2E_PLANT=lost_unlisted`): a scratch copy with one `Lost` file removed.
fn gate_record_plant(rest: &[&str]) -> ExitCode {
    let a = match parse_args(rest, &["out"], &[]) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let ([record], Some(out)) = (a.positional.as_slice(), a.values.get("out")) else {
        eprintln!("frr-archive: gate-record plant-lost-unlisted needs <record.md> and --out");
        return ExitCode::from(EXIT_USAGE);
    };
    let planted = match fs::read_to_string(record)
        .map_err(|e| format!("{record}: {e}"))
        .and_then(|t| frr_archive::gate::plant_lost_unlisted(&t))
    {
        Ok(t) => t,
        Err(e) => {
            eprintln!("frr-archive: {e}");
            return ExitCode::from(EXIT_REFUSED);
        }
    };
    if let Err(e) = fs::write(out, planted) {
        eprintln!("frr-archive: cannot write {out}: {e}");
        return ExitCode::from(EXIT_IO);
    }
    ExitCode::from(EXIT_OK)
}
