#![cfg(test)]
//! Inspect the actual schema and declared direct edges. Negative import
//! compilation runs as three independent rustdoc tests on ReplayOracle.
use std::{fs, path::Path};
use syn::visit::Visit;

#[derive(Default)]
struct ScalarScan {
    bad: Vec<String>,
}
impl<'ast> Visit<'ast> for ScalarScan {
    fn visit_ident(&mut self, ident: &'ast syn::Ident) {
        if ident == "f32" || ident == "f64" || ident == "Money" {
            self.bad.push(ident.to_string());
        }
    }
}

pub(super) fn forbidden(text: &str) -> Vec<String> {
    let mut scan = ScalarScan::default();
    scan.visit_file(&syn::parse_file(text).expect("complete Rust schema"));
    scan.bad
}

fn walk(dir: &Path, files: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if !path.ends_with("tests") {
                walk(&path, files);
            }
        } else if path.extension().is_some_and(|s| s == "rs") && !path.ends_with("tests.rs") {
            files.push(path);
        }
    }
}

pub(super) fn scan_schema() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![root.join("schema.rs")];
    walk(&root.join("schema"), &mut files);
    files.sort();
    for file in files {
        let text = fs::read_to_string(&file).unwrap();
        let bad = forbidden(&text);
        assert!(bad.is_empty(), "{} exposes {bad:?}", file.display());
        eprintln!("checked integer-only schema in {}", file.display());
    }
}

pub(super) fn has_dep(text: &str, package: &str) -> bool {
    fn contains(table: &toml::Table, package: &str) -> bool {
        table.iter().any(|(key, value)| match key.as_str() {
            "dependencies" | "dev-dependencies" | "build-dependencies" => {
                value.as_table().is_some_and(|deps| {
                    deps.iter().any(|(name, dependency)| {
                        name == package
                            || dependency.get("package").and_then(toml::Value::as_str)
                                == Some(package)
                    })
                })
            }
            _ => value
                .as_table()
                .is_some_and(|child| contains(child, package)),
        })
    }
    contains(&toml::from_str(text).expect("Cargo.toml"), package)
}

pub(super) const PLAN: &str = include_str!("../../../Cargo.toml");
pub(super) const CREW: &str = include_str!("../../../../frr-crew/Cargo.toml");
pub(super) const REPLAY: &str = include_str!("../replay.rs");
