//! Compare Waybill's v1 surface to the reviewed ADR, including feature-gated
//! declarations. The historical hashes remain fixed across additive changes.
mod inventory;

use crate::lic;
pub use inventory::{Sources, sources};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::ExitCode,
};

pub const ADR: &str = "docs/adr/ADR-TBA-provenance-licence-freeze.md";
const PARSER_API: &str = "docs/adr/ADR-TBA-parser-source-v2.md";
const V1_TABLE: &str = "9e9a37430e8921bbad43c8ee28093d6bade5ce3e0e3784c0468069e686cca23d";
const V1_DOCS: &str = "00c6330b5410d31e6a970c81bfa74e549d1859c16f7feb520937bdee9e38f58a";

type Table = BTreeMap<String, Row>;

struct Row {
    members: Vec<String>,
    signature: String,
    docs: String,
}

fn digest(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

fn section<'a>(adr: &'a str, title: &str) -> Result<&'a str, String> {
    let delimiter = format!("\n## {title}\n");
    let mut parts = adr.split(delimiter.as_str());
    parts.next();
    match (parts.next(), parts.next()) {
        (Some(body), None) => Ok(body.split("\n## ").next().unwrap_or_default().trim()),
        _ => Err(format!("missing or repeated ADR section: {title}")),
    }
}

/// Pin the reviewed table independently. Changing code and replacing the
/// corresponding hash in the document cannot establish compatibility.
fn frozen(adr: &str) -> Result<Table, String> {
    let text = section(adr, "Frozen declarations")?;
    let mut rows = Table::new();
    for line in text.lines().skip(2) {
        let cols: Vec<_> = line
            .split('|')
            .map(|s| s.trim().trim_matches('`'))
            .collect();
        let ["", name, members, signature, ""] = cols.as_slice() else {
            return Err(format!("malformed v1 row: {line}"));
        };
        let row = Row {
            members: if *members == "-" {
                Vec::new()
            } else {
                members.split(", ").map(str::to_owned).collect()
            },
            signature: (*signature).into(),
            docs: String::new(),
        };
        if rows.insert((*name).into(), row).is_some() {
            return Err(format!("duplicate v1 row: {name}"));
        }
    }
    if digest(text) != V1_TABLE {
        return Err("v1 table differs from the reviewed ADR".into());
    }
    Ok(rows)
}

#[derive(Debug)]
pub struct Comparison {
    pub declarations: usize,
    pub review_docs: bool,
}

/// Compare the source projection to v1, requiring the same set of owners and
/// declarations in both directions. An omitted module must not compare clean.
pub fn compare(adr: &str, files: &Sources) -> Result<Comparison, String> {
    let old = frozen(adr)?;
    let (current, review_source) = inventory::extract(files, &old)?;
    for key in old.keys() {
        if !current.contains_key(key) {
            return Err(format!("{key}: missing declaration"));
        }
    }
    // A declaration with no row is reported together with every other one, each
    // followed by the row its source projects to. An additive extension is
    // reviewed against these rows; the pinned table digest still has to change.
    let unlisted: Vec<String> = current
        .iter()
        .filter(|(name, _)| !old.contains_key(*name))
        .map(|(name, row)| {
            let members = if row.members.is_empty() {
                "-".to_owned()
            } else {
                row.members.join(", ")
            };
            format!(
                "{name}: missing ADR row | `{name}` | `{members}` | `{}` |",
                row.signature
            )
        })
        .collect();
    if !unlisted.is_empty() {
        return Err(unlisted.join("\n"));
    }
    let mut docs = String::new();
    for (name, row) in &current {
        let expected = &old[name];
        if row.members != expected.members {
            return Err(format!(
                "{name}: v1 members {:?}, observed {:?}",
                expected.members, row.members
            ));
        }
        let actual = if cfg!(feature = "mut-adr-digest-from-table") {
            if row.signature != expected.signature {
                eprintln!("MUTANT_ACTIVATED: mut-adr-digest-from-table");
            }
            &expected.signature
        } else {
            &row.signature
        };
        if *actual != expected.signature {
            return Err(format!(
                "{name}: expected v1 digest {}, observed {actual}",
                expected.signature
            ));
        }
        docs.push_str(name);
        docs.push('\n');
        docs.push_str(&row.docs);
        docs.push('\n');
    }
    Ok(Comparison {
        declarations: current.len(),
        review_docs: review_source || digest(&docs) != V1_DOCS,
    })
}

#[derive(Deserialize)]
struct Lock {
    package: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    #[serde(default)]
    dependencies: Vec<String>,
}

/// Cargo.lock is the resolution used by the locked build. Follow package
/// names (including aliased, optional and build edges). Multiple versions
/// contribute the union of their edges, conservatively.
pub fn placement_rule(files: &Sources, lock: &str) -> Result<(), String> {
    let (table, _) = inventory::extract(files, &Table::new())?;
    for key in [
        "frr-core::lane::LicenceLane",
        "frr-core::lane::Taint",
        "frr-core::refusal::RefusalBasis",
    ] {
        if !table.contains_key(key) {
            return Err(format!("wire type must be declared in {key}"));
        }
    }
    let lock: Lock = toml::from_str(lock).map_err(|e| format!("Cargo.lock: {e}"))?;
    let mut graph = BTreeMap::<&str, Vec<&str>>::new();
    for pkg in &lock.package {
        let edges = graph.entry(&pkg.name).or_default();
        for dep in &pkg.dependencies {
            let name = dep
                .split_whitespace()
                .next()
                .ok_or("empty dependency in Cargo.lock")?;
            edges.push(name);
        }
    }
    let mut seen = BTreeSet::new();
    let mut pending = vec!["frr-claim"];
    while let Some(name) = pending.pop() {
        if !seen.insert(name) {
            continue;
        }
        let deps = graph
            .get(name)
            .ok_or_else(|| format!("{name}: missing Cargo.lock package"))?;
        if deps.contains(&"frr-src") {
            return Err(format!("frr-claim closure reaches frr-src through {name}"));
        }
        pending.extend(deps.iter().copied());
    }
    if !seen.contains("frr-core") {
        return Err("missing wire dependency from frr-claim to frr-core".into());
    }
    Ok(())
}

/// Cross-check the LIC citations with the existing map and its source validator.
pub fn adr_sections_present(repo: &Path, adr: &str) -> Result<(), String> {
    let parser = read(repo, PARSER_API)?;
    if !section(&parser, "Decision")?.contains("`fn source(&self) -> crate::SrcId;`")
        || !section(&parser, "Migration")?.contains("No stored field changes.")
    {
        return Err("missing Parser v2 contract or migration".into());
    }
    for (title, terms) in [
        (
            "MF-2 evidence cut",
            &[
                "record anchor",
                "SourceEntry",
                "Interpretation",
                "RolePlan",
                "delivery cursor",
                "dated visibility",
                "admitted",
                "visible",
                "first-known",
                "durable admission",
                "retrieved_at",
            ][..],
        ),
        (
            "Additive-field rule",
            &[
                "explicit recorded default",
                "None",
                "enum variant",
                "major type version",
                "new ADR",
                "migration",
                "SchemaVersion",
                "SchemaContract",
                "SourceEntry",
                "Snapshot",
                "Interpretation",
            ],
        ),
        (
            "Open decisions",
            &[
                "OPEN-SRC-4",
                "OPEN-NET-12",
                "OPEN-SRC-6",
                "CC0 decision — rejected for v1",
                "SRC-US-016",
            ],
        ),
    ] {
        let body = section(adr, title)?
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        for term in terms {
            if !body.contains(term) {
                return Err(format!("{title}: missing {term}"));
            }
        }
    }
    let rules = section(adr, "Licence rules")?;
    let map = read(repo, "registries/lic_enforcement.toml")?;
    let errors = lic::check_map(repo, &map);
    if !errors.is_empty() {
        return Err(format!("licence enforcement map: {errors:?}"));
    }
    let map: lic::LicMap = toml::from_str(&map).map_err(|e| e.to_string())?;
    let lines: Vec<_> = rules.lines().filter(|l| l.starts_with("| LIC-")).collect();
    if lines.len() != map.rule.len() {
        return Err("licence rule count differs from enforcement map".into());
    }
    for rule in map.rule {
        let prefix = format!("| {} | ", rule.id);
        let line = lines
            .iter()
            .find_map(|l| l.strip_prefix(&prefix))
            .ok_or_else(|| format!("missing {}", rule.id))?;
        let (requirement, points) = line
            .split_once(" | ")
            .ok_or_else(|| format!("incomplete {}", rule.id))?;
        if requirement.trim().is_empty()
            || rule.pending.is_some() != points.contains("Pending")
            || rule
                .points
                .iter()
                .any(|p| !points.contains(&format!("`{}`", p.item)))
        {
            return Err(format!(
                "{}: incomplete rule or stale enforcement points",
                rule.id
            ));
        }
    }
    Ok(())
}

fn read(root: &Path, path: &str) -> Result<String, String> {
    fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}"))
}

pub fn check(root: &Path) -> Result<Comparison, String> {
    let adr = read(root, ADR)?;
    let files = sources(root)?;
    adr_sections_present(root, &adr)?;
    placement_rule(&files, &read(root, "Cargo.lock")?)?;
    compare(&adr, &files)
}

pub fn run(args: &[String]) -> ExitCode {
    if !args.is_empty() {
        eprintln!("usage: cargo xtask adr-freeze-check");
        return ExitCode::from(crate::EXIT_USAGE);
    }
    match check(Path::new(".")) {
        Ok(result) => {
            println!(
                "adr-freeze-check: {} v1 declarations compatible, Parser v2 source required",
                result.declarations
            );
            if result.review_docs {
                eprintln!("review changed declaration documentation for a change of meaning");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("adr-freeze-check: {e}");
            ExitCode::from(3)
        }
    }
}
