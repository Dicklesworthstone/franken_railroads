//! LIC-2 source-level resolution. Collect declarations before checking any
//! fields so order, re-exports and nested generic arguments do not hide IDs.
use std::collections::{BTreeMap, BTreeSet};
use syn::ext::IdentExt;
use syn::visit::{self, Visit};
use syn::{Attribute, Item, UseTree};

type Name = Vec<String>;
type Sites = BTreeMap<(String, String), usize>;

fn module(file: &str) -> Name {
    let Some((root, path)) = file.split_once("/src/") else {
        return vec!["crate".into()];
    };
    let krate = root.rsplit('/').next().unwrap().replace('-', "_");
    let mut parts = vec![krate];
    parts.extend(path.trim_end_matches(".rs").split('/').map(String::from));
    if matches!(
        parts.last().map(String::as_str),
        Some("lib" | "main" | "mod")
    ) {
        parts.pop();
    }
    parts
}

fn test_only(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg") && a.parse_args::<syn::Ident>().is_ok_and(|id| id == "test")
    })
}

fn child(scope: &[String], leaf: &syn::Ident) -> Name {
    let mut path = scope.to_vec();
    path.push(leaf.unraw().to_string());
    path
}

/// Collect type paths only. A field called `scope` or a function using a
/// private helper is not itself an alias reference in a stored type.
struct Types<'a> {
    params: &'a syn::Generics,
    paths: Vec<Name>,
}

impl<'ast> Visit<'ast> for Types<'_> {
    fn visit_type_path(&mut self, ty: &'ast syn::TypePath) {
        let path = &ty.path;
        if !self.params.type_params().any(|p| path.is_ident(&p.ident)) {
            self.paths.push(
                path.segments
                    .iter()
                    .map(|s| s.ident.unraw().to_string())
                    .collect(),
            );
        }
        visit::visit_type_path(self, ty);
    }
}

#[derive(Default)]
pub(super) struct Index {
    crates: BTreeSet<String>,
    modules: BTreeSet<Name>,
    aliases: BTreeMap<Name, BTreeSet<Name>>,
    globs: BTreeMap<Name, BTreeSet<Name>>,
    fields: BTreeMap<String, Vec<(String, Name)>>,
}

impl Index {
    pub(super) fn build(sources: &BTreeMap<String, String>) -> Result<Self, String> {
        let mut index = Self {
            crates: sources.keys().map(|file| module(file)[0].clone()).collect(),
            ..Self::default()
        };
        for (file, src) in sources {
            let ast =
                syn::parse_file(src).map_err(|e| format!("{file}: invalid Open schema: {e}"))?;
            if !test_only(&ast.attrs) {
                index.collect(file, &module(file), &ast.items);
            }
        }
        Ok(index)
    }

    fn qualify(&self, scope: &[String], path: &[String]) -> Name {
        let mut base = scope.to_vec();
        let mut rest = path;
        while let Some((first, tail)) = rest.split_first() {
            match first.as_str() {
                "crate" => base.truncate(1),
                "self" => {}
                "super" if base.len() > 1 => {
                    base.pop();
                }
                _ if self.crates.contains(first) => return rest.to_vec(),
                _ => break,
            }
            rest = tail;
        }
        base.extend_from_slice(rest);
        base
    }

    fn imports(&mut self, scope: &[String], prefix: &[String], tree: &UseTree) {
        let (original, local) = match tree {
            UseTree::Path(p) => return self.imports(scope, &child(prefix, &p.ident), &p.tree),
            UseTree::Group(g) => {
                for part in &g.items {
                    self.imports(scope, prefix, part);
                }
                return;
            }
            UseTree::Glob(_) => {
                let target = self.qualify(scope, prefix);
                self.globs.entry(scope.to_vec()).or_default().insert(target);
                return;
            }
            UseTree::Name(n) => (&n.ident, &n.ident),
            UseTree::Rename(r) => (&r.ident, &r.rename),
        };
        let target = if original == "self" {
            self.qualify(scope, prefix)
        } else {
            self.qualify(scope, &child(prefix, original))
        };
        let mut key = child(scope, local);
        if local == "self" {
            key[scope.len()] = target.last().unwrap().clone();
        }
        if target != key && local != "_" {
            self.aliases.entry(key).or_default().insert(target);
        }
    }

    fn collect(&mut self, file: &str, scope: &[String], items: &[Item]) {
        self.modules.insert(scope.to_vec());
        for item in items {
            let (name, params, fields): (_, _, Vec<&syn::Field>) = match item {
                Item::Mod(m) if !test_only(&m.attrs) => {
                    if let Some((_, items)) = &m.content {
                        self.collect(file, &child(scope, &m.ident), items);
                    }
                    continue;
                }
                Item::Use(u) if !test_only(&u.attrs) => {
                    self.imports(scope, &[], &u.tree);
                    continue;
                }
                Item::Type(t) if !test_only(&t.attrs) => {
                    let mut refs = Types {
                        params: &t.generics,
                        paths: vec![],
                    };
                    refs.visit_type(&t.ty);
                    for path in refs.paths {
                        let target = self.qualify(scope, &path);
                        self.aliases
                            .entry(child(scope, &t.ident))
                            .or_default()
                            .insert(target);
                    }
                    continue;
                }
                Item::Struct(s) if !test_only(&s.attrs) => {
                    (&s.ident, &s.generics, s.fields.iter().collect())
                }
                Item::Union(u) if !test_only(&u.attrs) => {
                    (&u.ident, &u.generics, u.fields.named.iter().collect())
                }
                Item::Enum(e) if !test_only(&e.attrs) => (
                    &e.ident,
                    &e.generics,
                    e.variants
                        .iter()
                        .filter(|v| !test_only(&v.attrs))
                        .flat_map(|v| &v.fields)
                        .collect(),
                ),
                _ => continue,
            };
            let mut refs = Types {
                params,
                paths: vec![],
            };
            for field in fields {
                if !test_only(&field.attrs) {
                    refs.visit_type(&field.ty);
                }
            }
            for path in refs.paths {
                let target = self.qualify(scope, &path);
                self.fields
                    .entry(file.into())
                    .or_default()
                    .push((name.unraw().to_string(), target));
            }
        }
    }

    pub(super) fn resolve(
        &self,
        file: &str,
        restricted: &BTreeSet<String>,
        names: &Sites,
    ) -> Sites {
        let mut found = Sites::new();
        for (item, path) in self.fields.get(file).into_iter().flatten() {
            let site = (item.clone(), path.last().unwrap().clone());
            let line = names.get(&site).copied().unwrap_or(1);
            let mut pending = vec![path.clone()];
            let mut seen = BTreeSet::new();
            while let Some(next) = pending.pop() {
                if !seen.insert(next.clone()) {
                    continue;
                }
                let (leaf, parent) = next.split_last().unwrap();
                if restricted.contains(leaf) {
                    found
                        .entry((item.clone(), leaf.clone()))
                        .and_modify(|n| *n = (*n).min(line))
                        .or_insert(line);
                    continue;
                }
                // `use crate::ids as m; struct Row(m::Scope);` renames the
                // module, not the leaf. Expand only actual schema modules,
                // bounding cycles in recursive imports by the known scopes.
                for i in 1..next.len() {
                    if let Some(targets) = self.aliases.get(&next[..i]) {
                        for target in targets {
                            if self.modules.contains(target) {
                                let mut renamed = target.clone();
                                renamed.extend_from_slice(&next[i..]);
                                if self.modules.contains(&renamed[..renamed.len() - 1]) {
                                    pending.push(renamed);
                                }
                            }
                        }
                    }
                }
                if let Some(aliases) = self.aliases.get(&next) {
                    pending.extend(aliases.iter().cloned());
                } else if let Some(globs) = self.globs.get(parent) {
                    for base in globs {
                        let mut target = base.clone();
                        target.push(leaf.clone());
                        pending.push(target);
                    }
                }
            }
        }
        found
    }
}
