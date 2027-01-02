//! BD-0103 and OR2-18. One nominal type per maintenance identity.
//! Check the actual workspace sources, including the two core key macros,
//! and require kernel projections to import the original IDs without aliases.
use super::{ClosureViolation, RuleRef, Workspace, movement};
use std::{collections::BTreeMap, fs};
use syn::{Item, UseTree, Visibility};

pub(super) const RULE: &str = "mow/identity-owner";
const KEYS: [&str; 9] = [
    "UnitRestriction",
    "UnitWorkWindow",
    "WindowId",
    "SlowOrderId",
    "MaintainerRef",
    "MaintenanceProgramRef",
    "MowScheduleRef",
    "WorkAttemptId",
    "CompletedWorkId",
];

fn owner(name: &str) -> &'static str {
    match name {
        "WindowId" | "SlowOrderId" => "frr-mow",
        "UnitRestriction" | "UnitWorkWindow" => "frr-kernel",
        _ => "frr-core",
    }
}

fn imports(tree: &UseTree, parts: &[&str]) -> bool {
    match tree {
        UseTree::Path(p) if parts.first().is_some_and(|n| p.ident == *n) => {
            imports(&p.tree, &parts[1..])
        }
        UseTree::Name(n) => parts.len() == 1 && n.ident == parts[0],
        UseTree::Group(g) => g.items.iter().any(|t| imports(t, parts)),
        _ => false,
    }
}

fn window_alias(tree: &UseTree) -> Option<String> {
    match tree {
        UseTree::Path(p) => window_alias(&p.tree),
        UseTree::Group(g) => g.items.iter().find_map(window_alias),
        UseTree::Rename(r) if r.ident == "WindowId" && r.rename != "WindowId" => {
            Some(r.rename.to_string())
        }
        _ => None,
    }
}

#[derive(Default)]
struct Inventory {
    sites: BTreeMap<String, Vec<(String, String)>>,
    bad: Vec<String>,
}

impl Inventory {
    fn declare(&mut self, krate: &str, path: &str, name: &str) {
        let name = name.trim_start_matches("r#");
        if KEYS.contains(&name) {
            self.sites
                .entry(name.to_owned())
                .or_default()
                .push((krate.into(), path.into()));
        }
    }
    fn scan(&mut self, krate: &str, path: &str, items: &[Item]) {
        for item in items {
            match item {
                Item::Mod(m) => {
                    if let Some((_, inner)) = &m.content {
                        self.scan(krate, &format!("{path}::{}", m.ident), inner)
                    }
                }
                Item::Struct(s) => {
                    if matches!(s.vis, Visibility::Public(_)) {
                        self.declare(krate, path, &s.ident.to_string())
                    }
                    let name = s.ident.to_string();
                    let expected = match name.as_str() {
                        "UnitWorkWindow" => "WindowId",
                        "UnitRestriction" => "SlowOrderId",
                        _ => continue,
                    };
                    let src = s
                        .fields
                        .iter()
                        .find(|f| f.ident.as_ref().is_some_and(|n| n == "source"));
                    let direct=src.is_some_and(|f|matches!(&f.vis,Visibility::Public(_)) &&
                        matches!(&f.ty,syn::Type::Path(t) if t.qself.is_none() && t.path.is_ident(expected)));
                    let import = items.iter().any(
                        |i| matches!(i,Item::Use(u) if imports(&u.tree,&["frr_mow",expected])),
                    );
                    if krate != "frr-kernel" || !direct || !import {
                        self.bad.push(format!(
                            "{path} {name}.source must use the direct frr_mow::{expected} import"
                        ));
                    }
                }
                Item::Union(s) if matches!(s.vis, Visibility::Public(_)) => {
                    self.declare(krate, path, &s.ident.to_string())
                }
                Item::Enum(s) if matches!(s.vis, Visibility::Public(_)) => {
                    self.declare(krate, path, &s.ident.to_string())
                }
                Item::Type(s) => {
                    if matches!(s.vis, Visibility::Public(_)) {
                        self.declare(krate, path, &s.ident.to_string())
                    }
                    if krate == "frr-kernel"
                        && (s.ident == "MowRef"
                            || matches!(&*s.ty, syn::Type::Path(t) if t.path.segments.last().is_some_and(|p|p.ident=="WindowId")))
                    {
                        self.bad
                            .push(format!("{path} type {} aliases WindowId", s.ident));
                    }
                }
                Item::Use(u) if krate == "frr-kernel" => {
                    if let Some(alias) = window_alias(&u.tree) {
                        self.bad
                            .push(format!("{path} import aliases WindowId as {alias}"));
                    }
                }
                Item::Macro(m)
                    if m.mac.path.is_ident("integer_keys")
                        || m.mac.path.is_ident("digest_references") =>
                {
                    for token in m.mac.tokens.clone() {
                        self.declare(krate, path, &token.to_string())
                    }
                }
                _ => {}
            }
        }
    }
}

pub fn check_mow_ids(w: &Workspace) -> Vec<ClosureViolation> {
    let Some(mow) = w.members.get("frr-mow") else {
        return vec![];
    };
    let mut inv = Inventory::default();
    for (krate, id) in &w.members {
        let paths = match movement::files(w, id) {
            Ok(v) => v,
            Err(e) => {
                inv.bad.push(format!("{krate} {e}"));
                continue;
            }
        };
        for file in paths {
            let path = crate::loc::rel(&w.root, &file);
            let code = match fs::read_to_string(&file) {
                Ok(s) => s,
                Err(e) => {
                    inv.bad.push(format!("{path} {e}"));
                    continue;
                }
            };
            if !KEYS.into_iter().chain(["MowRef"]).any(|k| code.contains(k)) {
                continue;
            }
            match syn::parse_file(&code) {
                Ok(unit) => inv.scan(krate, &path, &unit.items),
                Err(e) => inv.bad.push(format!("{path} {e}")),
            }
        }
    }
    for name in KEYS {
        let sites = inv.sites.remove(name).unwrap_or_default();
        let home = owner(name);
        if !matches!(sites.as_slice(),[(krate,path)] if krate==home &&
            (home!="frr-core" || path.ends_with("src/key.rs")) &&
            (home!="frr-kernel" || path.ends_with("crates/frr-kernel/src/authority.rs")))
        {
            inv.bad.push(format!(
                "{name} must be declared once by {home}, found {sites:?}"
            ));
        }
    }
    inv.bad
        .into_iter()
        .map(|detail| ClosureViolation {
            rule: RuleRef(RULE.into()),
            edge: None,
            package: Some(mow.clone()),
            detail,
        })
        .collect()
}
