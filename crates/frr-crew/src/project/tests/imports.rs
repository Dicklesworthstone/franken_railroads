#![cfg(test)]
//! Check Rust syntax. Comments, strings and methods like member.project()
//! are not module imports. Nested and renamed uses still grant access.
use std::{collections::BTreeSet, fs, path::Path};
use syn::{
    UseTree,
    visit::{self, Visit},
};

#[derive(Default)]
struct Imports(bool);

fn reaches(tree: &UseTree) -> bool {
    match tree {
        UseTree::Group(items) => items.items.iter().any(reaches),
        UseTree::Path(p) => p.ident == "project" || reaches(&p.tree),
        UseTree::Rename(v) => v.ident == "project",
        UseTree::Name(v) => v.ident == "project",
        UseTree::Glob(_) => false,
    }
}

impl<'ast> Visit<'ast> for Imports {
    fn visit_item_use(&mut self, u: &'ast syn::ItemUse) {
        self.0 |= reaches(&u.tree);
        visit::visit_item_use(self, u);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        self.0 |= path.segments.iter().any(|s| s.ident == "project");
        visit::visit_path(self, path);
    }
}

fn imports(src: &str) -> bool {
    let mut visitor = Imports::default();
    visitor.visit_file(&syn::parse_file(src).unwrap());
    visitor.0
}

fn scan(root: &Path, dir: &Path, out: &mut BTreeSet<String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.file_stem().is_some_and(|stem| stem == "tests") {
            continue;
        }
        if path.is_dir() {
            scan(root, &path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let relative = path.strip_prefix(root).unwrap();
            let module = relative
                .iter()
                .next()
                .unwrap()
                .to_str()
                .unwrap()
                .trim_end_matches(".rs");
            if module != "project" && imports(&fs::read_to_string(&path).unwrap()) {
                out.insert(module.to_owned());
            }
        }
    }
}

pub(super) fn check() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut used = BTreeSet::new();
    scan(&src, &src, &mut used);
    let permitted = |name: &str| matches!(name, "plan" | "check" | "workforce");
    eprintln!("forward projection importers: {used:?}");
    assert!(used.contains("plan"));
    assert!(used.iter().all(|name| permitted(name)));
    for module in ["roster", "verify"] {
        for plant in [
            "use crate::project;",
            "use crate::{hos, project::project as copy};",
            "use super::project as p;",
            "use crate as root; fn f() { root::project::evaluate(); }",
        ] {
            assert!(imports(plant) && !permitted(module), "{module}: {plant}");
        }
    }
    assert!(!imports(
        "// use crate::project;\nfn f(b: Board) { b.project(); }"
    ));
}
