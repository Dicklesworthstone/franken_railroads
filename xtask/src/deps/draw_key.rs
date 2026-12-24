//! ID-46 is a type-ownership rule. Cargo edges alone cannot detect a
//! generator that introduces its own copy of the core Philox key.
use super::{ClosureViolation, RuleRef, Workspace};
use crate::{det, loc};
use std::{collections::BTreeSet, fs, path::Path};

pub(super) const RULE: &str = "gen/shared-draw-key";

fn declarations(source: &str) -> Vec<usize> {
    let tokens = det::tokens(&loc::mask(source));
    let mut lines = Vec::new();
    for (i, item) in tokens.iter().enumerate() {
        if !matches!(item.ident(), Some("enum" | "union" | "struct" | "type")) {
            continue;
        }
        let mut rest = &tokens[i + 1..];
        if matches!(rest,[r,hash,..] if r.ident()==Some("r") && hash.is('#')) {
            rest = &rest[2..];
        }
        let Some(name) = rest.first().and_then(det::Token::ident) else {
            continue;
        };
        if matches!(name, "DrawKey" | "DrawAddress") {
            lines.push(item.line);
            continue;
        }
        // Also reject a differently named copy of the four counter fields.
        if item.ident() != Some("struct") {
            continue;
        }
        let Some(open) = rest
            .iter()
            .position(|t| t.is('{') || t.is(';') || t.is('('))
        else {
            continue;
        };
        if !rest[open].is('{') {
            continue;
        }
        let mut fields = BTreeSet::new();
        for pair in rest[open + 1..].windows(2).take_while(|p| !p[0].is('}')) {
            if pair[1].is(':')
                && let Some(field) = pair[0].ident()
            {
                fields.insert(field);
            }
        }
        if ["world", "stream", "entity", "ordinal"]
            .iter()
            .all(|field| fields.contains(field))
        {
            lines.push(item.line);
        }
    }
    lines
}

fn scan(root: &Path, source: &Path) -> Result<Vec<String>, String> {
    let mut files = Vec::new();
    loc::walk(source, &BTreeSet::new(), &mut files)?;
    let mut details = Vec::new();
    for file in files
        .into_iter()
        .filter(|p| p.extension().is_some_and(|ext| ext == "rs"))
    {
        let code = fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        for line in declarations(&code) {
            details.push(format!(
                "{}:{line}: use frr_core::rng::DrawKey instead of a local draw key",
                loc::rel(root, &file)
            ));
        }
    }
    Ok(details)
}

pub fn check_draw_key(w: &Workspace) -> Vec<ClosureViolation> {
    let Some(id) = w.members.get("frr-gen") else {
        return Vec::new();
    };
    let hits = w
        .packages
        .get(id)
        .and_then(|p| p.source.strip_prefix("path:"))
        .ok_or_else(|| "missing generator source".to_string())
        .and_then(|p| scan(&w.root, &w.root.join(p).join("src")))
        .unwrap_or_else(|e| vec![format!("cannot check generator draw keys: {e}")]);
    hits.into_iter()
        .map(|detail| ClosureViolation {
            rule: RuleRef(RULE.into()),
            edge: None,
            package: Some(id.clone()),
            detail,
        })
        .collect()
}
