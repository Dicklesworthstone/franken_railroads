//! The LIC-1…LIC-11 enforcement map and the LIC-2 one-way-reference check (BD-0025.3, plan §11.6).
//!
//! `registries/lic_enforcement.toml` names, per LIC rule, the code that enforces it (`points`:
//! a file and an item defined in it) or the work that will (`pending`). The validator fails when
//! a rule is missing or listed twice, or when a point names a file or item that no longer exists.
//! Its `[lic2]` table drives the LIC-2 check: no struct or enum in an Open-lane schema source holds
//! a field typed with a ShareAlike or Private identity. Rust has no runtime reflection, so the
//! check reads the type definitions in source and follows schema aliases and re-exports
//! (comments, strings and `#[cfg(test)]` code masked);
//! every reviewed exception is an `allow` row, and an `allow` row that matches nothing fails.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::det::{Tok, tokens};
use crate::loc;
use crate::registry::Violation;

mod aliases;

const SCHEMA: &str = "lic_enforcement_schema";
const COMPLETE: &str = "lic_enforcement_complete";
const TARGET: &str = "lic_enforcement_target";
const LIC2: &str = "lic2_open_schema";
pub const RULES: [&str; 4] = [SCHEMA, COMPLETE, TARGET, LIC2];

/// The eleven rules the map must cover, once each.
pub const LIC_IDS: [&str; 11] = [
    "LIC-1", "LIC-2", "LIC-3", "LIC-4", "LIC-5", "LIC-6", "LIC-7", "LIC-8", "LIC-9", "LIC-10",
    "LIC-11",
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LicMap {
    pub schema_version: u32,
    pub lic2: Lic2,
    #[serde(default)]
    pub rule: Vec<LicRule>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lic2 {
    /// Open-lane schema sources: repository-relative files or directories.
    pub open_schema: Vec<String>,
    /// Type names that carry a ShareAlike or Private identity.
    pub restricted: Vec<String>,
    #[serde(default)]
    pub allow: Vec<Lic2Allow>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lic2Allow {
    pub file: String,
    pub item: String,
    pub ty: String,
    pub reason: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LicRule {
    pub id: String,
    pub enforced_by: String,
    #[serde(default)]
    pub points: Vec<Point>,
    pub pending: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    pub file: String,
    pub item: String,
}

/// A restricted type inside the definition of `item` in `file`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Lic2Finding {
    pub file: String,
    pub item: String,
    pub ty: String,
    pub line: usize,
}

fn masked_tokens(src: &str) -> (Vec<crate::det::Token>, Vec<bool>, bool) {
    let a = loc::analyse(src);
    (tokens(&a.text), a.test_line, a.test_only)
}

fn in_test(test_line: &[bool], test_only: bool, line: usize) -> bool {
    test_only
        || test_line
            .get(line.wrapping_sub(1))
            .copied()
            .unwrap_or(false)
}

/// Single-file view of the schema check for a Rust source. The registry
/// checks the entire source set together so imports can cross files.
pub fn scan_lic2(file: &str, src: &str, restricted: &BTreeSet<String>) -> Vec<Lic2Finding> {
    scan_schema(
        &BTreeMap::from([(file.to_owned(), src.to_owned())]),
        restricted,
    )
    .expect("scan_lic2 requires valid Rust source")
}

/// Collect field-body locations from the original source. Keep direct
/// detections even in token trees that a syntax visitor cannot expand.
fn body_names(src: &str) -> BTreeMap<(String, String), usize> {
    let (t, test_line, test_only) = masked_tokens(src);
    let mut seen: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut i = 0;
    while i + 1 < t.len() {
        let keyword = matches!(t[i].ident(), Some("struct" | "enum" | "union"));
        let name = t[i + 1].ident();
        let (Some(name), true) = (name, keyword) else {
            i += 1;
            continue;
        };
        if in_test(&test_line, test_only, t[i].line) {
            i += 1;
            continue;
        }
        // The body opens at the first `{` or `(`; a `;` first means a unit struct.
        let mut k = i + 2;
        while k < t.len() && !(t[k].is('{') || t[k].is('(') || t[k].is(';')) {
            k += 1;
        }
        if k >= t.len() || t[k].is(';') {
            i = k;
            continue;
        }
        let mut depth = 0usize;
        let mut end = k;
        for (j, tok) in t.iter().enumerate().skip(k) {
            match tok.tok {
                Tok::Punct('{' | '(' | '[') => depth += 1,
                Tok::Punct('}' | ')' | ']') => {
                    depth -= 1;
                    if depth == 0 {
                        end = j;
                        break;
                    }
                }
                _ => {}
            }
            end = j;
        }
        for tok in &t[k..=end] {
            if let Some(ty) = tok
                .ident()
                .filter(|_| !in_test(&test_line, test_only, tok.line))
            {
                seen.entry((name.to_string(), ty.to_string()))
                    .or_insert(tok.line);
            }
        }
        i = end + 1;
    }
    seen
}

/// Resolve aliases in all supplied Open-schema modules. Report the field
/// site under the original type name.
pub fn scan_schema(
    sources: &BTreeMap<String, String>,
    restricted: &BTreeSet<String>,
) -> Result<Vec<Lic2Finding>, String> {
    let index = aliases::Index::build(sources)?;
    let mut findings = Vec::new();
    for (file, src) in sources {
        let names = body_names(src);
        let mut seen = index.resolve(file, restricted, &names);
        for ((item, name), line) in names {
            if restricted.contains(&name) {
                seen.entry((item, name))
                    .and_modify(|old| *old = (*old).min(line))
                    .or_insert(line);
            }
        }
        findings.extend(seen.into_iter().map(|((item, ty), line)| Lic2Finding {
            file: file.clone(),
            item,
            ty,
            line,
        }));
    }
    Ok(findings)
}

/// `item` is defined (`fn`, `struct`, `enum`, `trait`, `type`, `const`, `static` or `mod`) in
/// the non-test code of `src`.
pub fn defines(src: &str, item: &str) -> bool {
    let (t, test_line, test_only) = masked_tokens(src);
    t.windows(2).any(|w| {
        matches!(
            w[0].ident(),
            Some("fn" | "struct" | "enum" | "trait" | "type" | "const" | "static" | "mod")
        ) && w[1].ident() == Some(item)
            && !in_test(&test_line, test_only, w[0].line)
    })
}

fn safe_rel(p: &str) -> bool {
    !p.is_empty() && !p.starts_with('/') && !p.split('/').any(|c| c == "..")
}

fn rust_files(repo: &Path, rel: &str) -> Result<Vec<PathBuf>, String> {
    let p = repo.join(rel);
    if p.is_file() {
        return Ok(vec![p]);
    }
    if !p.is_dir() {
        return Err(format!("open-schema path {rel} does not exist"));
    }
    let mut files = Vec::new();
    loc::walk(&p, &BTreeSet::new(), &mut files)?;
    files.retain(|f| f.extension().is_some_and(|e| e == "rs"));
    Ok(files)
}

/// Every finding of the map `text` against the tree at `repo`, as (rule, detail).
pub fn check_map(repo: &Path, text: &str) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let map: LicMap = match toml::from_str(text) {
        Ok(m) => m,
        Err(e) => return vec![(SCHEMA, e.to_string().trim().to_string())],
    };
    if map.schema_version != 1 {
        out.push((
            SCHEMA,
            format!("schema_version {} (want 1)", map.schema_version),
        ));
    }
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for r in &map.rule {
        if !LIC_IDS.contains(&r.id.as_str()) {
            out.push((SCHEMA, format!("unknown rule id {:?}", r.id)));
            continue;
        }
        *count.entry(r.id.as_str()).or_default() += 1;
        if r.enforced_by.trim().is_empty() {
            out.push((SCHEMA, format!("{}: enforced_by is empty", r.id)));
        }
        if r.pending.as_deref().is_some_and(|p| p.trim().is_empty()) {
            out.push((SCHEMA, format!("{}: pending is empty", r.id)));
        }
        if r.points.is_empty() && r.pending.is_none() {
            out.push((
                SCHEMA,
                format!("{}: names neither points nor pending work", r.id),
            ));
        }
        for p in &r.points {
            if !safe_rel(&p.file) || p.item.trim().is_empty() {
                out.push((
                    SCHEMA,
                    format!("{}: bad point {} / {:?}", r.id, p.file, p.item),
                ));
                continue;
            }
            match fs::read_to_string(repo.join(&p.file)) {
                Err(_) => out.push((TARGET, format!("{}: {} does not exist", r.id, p.file))),
                Ok(src) if !defines(&src, &p.item) => out.push((
                    TARGET,
                    format!("{}: `{}` is not defined in {}", r.id, p.item, p.file),
                )),
                Ok(_) => {}
            }
        }
    }
    for id in LIC_IDS {
        match count.get(id).copied().unwrap_or(0) {
            0 => out.push((COMPLETE, format!("{id} has no entry"))),
            1 => {}
            n => out.push((COMPLETE, format!("{id} is listed {n} times"))),
        }
    }
    out.extend(check_lic2(repo, &map.lic2));
    out
}

fn check_lic2(repo: &Path, l: &Lic2) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let restricted: BTreeSet<String> = l.restricted.iter().cloned().collect();
    if restricted.is_empty() || l.open_schema.is_empty() {
        out.push((
            SCHEMA,
            "lic2 needs open_schema and restricted entries".to_string(),
        ));
    }
    for a in &l.allow {
        if a.reason.trim().is_empty() {
            out.push((
                SCHEMA,
                format!("lic2 allow {} {}: empty reason", a.file, a.item),
            ));
        }
    }
    let mut sources = BTreeMap::new();
    for rel in &l.open_schema {
        if !safe_rel(rel) {
            out.push((SCHEMA, format!("bad open-schema path {rel:?}")));
            continue;
        }
        match rust_files(repo, rel) {
            Err(e) => out.push((LIC2, e)),
            Ok(files) => {
                for f in files {
                    let file = loc::rel(repo, &f);
                    match fs::read_to_string(&f) {
                        Ok(src) => {
                            sources.insert(file, src);
                        }
                        Err(e) => out.push((LIC2, format!("{file}: cannot read Open schema: {e}"))),
                    }
                }
            }
        }
    }
    let findings = match scan_schema(&sources, &restricted) {
        Ok(findings) => findings,
        Err(e) => {
            out.push((LIC2, e));
            return out;
        }
    };
    let allowed = |f: &Lic2Finding| {
        l.allow
            .iter()
            .any(|a| a.file == f.file && a.item == f.item && a.ty == f.ty)
    };
    for f in &findings {
        if !allowed(f) {
            out.push((
                LIC2,
                format!(
                    "{}:{}: Open-lane `{}` holds a `{}` (LIC-2 one-way references)",
                    f.file, f.line, f.item, f.ty
                ),
            ));
        }
    }
    for a in &l.allow {
        if !findings
            .iter()
            .any(|f| a.file == f.file && a.item == f.item && a.ty == f.ty)
        {
            out.push((
                LIC2,
                format!(
                    "allow row {} `{}` `{}` matches nothing",
                    a.file, a.item, a.ty
                ),
            ));
        }
    }
    out
}

/// The `lic-enforcement` registry-check validator.
pub fn check(repo: &Path, rel: &str, out: &mut Vec<Violation>) -> usize {
    let text = match fs::read_to_string(repo.join(rel)) {
        Ok(t) => t,
        Err(e) => {
            out.push(Violation {
                rule: SCHEMA,
                path: rel.to_string(),
                detail: format!("cannot read: {e}"),
            });
            return 0;
        }
    };
    let rows = toml::from_str::<LicMap>(&text).map_or(0, |m| m.rule.len());
    for (rule, detail) in check_map(repo, &text) {
        out.push(Violation {
            rule,
            path: rel.to_string(),
            detail,
        });
    }
    rows
}
