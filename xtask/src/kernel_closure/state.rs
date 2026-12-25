//! Check the stored types, including nested generic arguments, aliases and
//! enum payloads. Inspect the actual spike arena as well as the scheduler.
//! Timings and rates in the benchmark's measurement code are not world state.
use super::{Finding, KERNEL, Selection};
use crate::det;
use std::{collections::BTreeSet, fs, path::Path};
use syn::visit::{self, Visit};

#[derive(Default)]
struct StoredFloats {
    fields: BTreeSet<String>,
}

impl<'ast> Visit<'ast> for StoredFloats {
    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        if !item.attrs.iter().any(|a| {
            a.path().is_ident("cfg") && a.parse_args::<syn::Ident>().is_ok_and(|id| id == "test")
        }) {
            visit::visit_item_mod(self, item);
        }
    }

    fn visit_field(&mut self, field: &'ast syn::Field) {
        let label = field
            .ident
            .as_ref()
            .map_or_else(|| "tuple field".to_owned(), ToString::to_string);
        self.check(label, &field.ty);
    }

    fn visit_use_rename(&mut self, alias: &'ast syn::UseRename) {
        if alias.ident == "f32" || alias.ident == "f64" {
            self.fields.insert(alias.rename.to_string());
        }
    }

    fn visit_impl_item_type(&mut self, item: &'ast syn::ImplItemType) {
        self.check(item.ident.to_string(), &item.ty);
    }

    fn visit_item_type(&mut self, item: &'ast syn::ItemType) {
        self.check(item.ident.to_string(), &item.ty);
    }
}

#[derive(Default)]
struct ContainsFloat(bool);

impl<'ast> Visit<'ast> for ContainsFloat {
    fn visit_type_path(&mut self, ty: &'ast syn::TypePath) {
        if ty
            .path
            .segments
            .last()
            .is_some_and(|p| p.ident == "f32" || p.ident == "f64")
        {
            self.0 = true;
        }
        #[cfg(not(feature = "mut-kernel-shallow-state"))]
        visit::visit_type_path(self, ty);
        #[cfg(feature = "mut-kernel-shallow-state")]
        if ty.path.segments.iter().any(|p| !p.arguments.is_empty()) {
            static ACTIVATION: std::sync::Once = std::sync::Once::new();
            ACTIVATION.call_once(|| {
                eprintln!("MUTANT_ACTIVATED: mut-kernel-shallow-state skipped a nested field type")
            });
        }
    }
}

impl StoredFloats {
    fn check(&mut self, label: String, ty: &syn::Type) {
        let mut floats = ContainsFloat::default();
        floats.visit_type(ty);
        if floats.0 {
            self.fields.insert(label);
        }
    }
}

pub fn float_state(source: &str) -> Result<Vec<String>, String> {
    let ast = syn::parse_file(source).map_err(|e| e.to_string())?;
    let mut state = StoredFloats::default();
    state.visit_file(&ast);
    Ok(state.fields.into_iter().collect())
}

pub(super) fn audit(ws: &Path, selections: &[Selection]) -> Result<(usize, Vec<Finding>), String> {
    let mut packages = BTreeSet::new();
    let mut root_features = BTreeSet::new();
    for row in selections.iter().filter(|s| !s.packages.is_empty()) {
        for feature in &row.root.features {
            root_features.insert(format!("{}/{}", row.root.package, feature));
        }
        for package in &row.packages {
            let (label, flags) = package.rsplit_once('|').ok_or("missing package features")?;
            let (name, rest) = label.split_once(" v").ok_or("missing package version")?;
            let version = rest
                .split_whitespace()
                .next()
                .ok_or("empty package version")?;
            if name == KERNEL && !label.contains("(./crates/frr-kernel)") {
                return Err("selected kernel is not the workspace kernel".to_owned());
            }
            packages.insert((name, version, flags));
        }
    }
    let mut hits = Vec::new();
    let mut count = 0;
    let root_features = root_features.into_iter().collect::<Vec<_>>();
    let repo = ws.canonicalize().map_err(|e| e.to_string())?;
    let mut inspect =
        |path: &str, src: &str, member: bool, flags: &BTreeSet<String>| -> Result<(), String> {
            count += 1;
            for (rule, line, col, detail) in det::scan_file(src, member, false, flags) {
                hits.push(Finding::new(&rule, path, format!("{line}:{col} {detail}")));
            }
            if member {
                for field in float_state(src).map_err(|e| format!("{path}: {e}"))? {
                    hits.push(Finding::new("kernel/float-state", path, field));
                }
            }
            Ok(())
        };
    det::visit_selected(&repo, &root_features, &packages, &mut inspect)?;
    // The workload's event handler runs outside the kernel crate. Apply the
    // same clock, entropy and hash-order rules to it, excluding measure.rs.
    for path in [
        "crates/frr-bench/src/workloads/mod.rs",
        "crates/frr-bench/src/workloads/variants.rs",
    ] {
        let src = fs::read_to_string(ws.join(path)).map_err(|e| format!("{path}: {e}"))?;
        inspect(path, &src, true, &BTreeSet::new())?;
    }
    Ok((count, hits))
}
