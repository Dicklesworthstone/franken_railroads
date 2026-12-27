#![cfg(test)]
//! Unit guard, not a substitute for the policy/oracle differential. Inspect
//! definitions, including methods. Calls to the public predicate are fine.
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};
use syn::{
    Signature, UseTree,
    visit::{self, Visit},
};

#[derive(Default)]
struct Names(BTreeSet<String>);
impl<'a> Visit<'a> for Names {
    fn visit_path_segment(&mut self, segment: &'a syn::PathSegment) {
        self.0.insert(segment.ident.to_string());
        visit::visit_path_segment(self, segment);
    }
}

#[derive(Default)]
struct Guard {
    aliases: Vec<(String, String)>,
    definitions: Vec<String>,
}

impl Guard {
    fn aliases(&mut self, tree: &UseTree) {
        match tree {
            UseTree::Path(p) => self.aliases(&p.tree),
            UseTree::Group(g) => {
                for child in &g.items {
                    self.aliases(child);
                }
            }
            UseTree::Rename(r) => self
                .aliases
                .push((r.rename.to_string(), r.ident.to_string())),
            _ => {}
        }
    }
    fn inspect(&mut self, sig: &Signature) {
        let mut types = Names::default();
        types.visit_signature(sig);
        for (local, original) in &self.aliases {
            if types.0.contains(local) {
                types.0.insert(original.clone());
            }
        }
        let name = sig.ident.to_string();
        let named = name == "eligible"
            || name == "firstout_eligible"
            || (name.contains("eligib") && (name.contains("crew") || name.contains("roster")));
        let composite = types.0.contains("CrewCallAction")
            && (types.0.contains("QualificationView") || types.0.contains("DeliveredTimekeeping"))
            && ["bool", "DutyDeadlines", "RosterRefusal", "CallOutcome"]
                .iter()
                .any(|n| types.0.contains(*n));
        if named || composite {
            self.definitions.push(name);
        }
    }
}
impl<'a> Visit<'a> for Guard {
    fn visit_signature(&mut self, sig: &'a Signature) {
        self.inspect(sig);
    }
    fn visit_item_mod(&mut self, m: &'a syn::ItemMod) {
        if !test_only(&m.attrs) {
            visit::visit_item_mod(self, m);
        }
    }
}
fn test_only(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg") && a.parse_args::<syn::Ident>().is_ok_and(|x| x == "test")
    })
}
fn definitions(src: &str) -> Vec<String> {
    let file = syn::parse_file(src).unwrap();
    if test_only(&file.attrs) {
        return vec![];
    }
    let mut guard = Guard::default();
    for item in &file.items {
        if let syn::Item::Use(u) = item {
            guard.aliases(&u.tree);
        }
    }
    guard.visit_file(&file);
    guard.definitions
}
fn sources(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let e = entry.unwrap();
        let path = e.path();
        if e.file_type().unwrap().is_dir() {
            sources(&path, files);
        } else if path.extension().is_some_and(|x| x == "rs") {
            files.push(path);
        }
    }
}

pub(super) fn check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = vec![];
    for entry in fs::read_dir(root).unwrap() {
        let dir = entry.unwrap().path();
        let name = dir.file_name().unwrap().to_str().unwrap();
        if (name == "frr-crew" || name == "frr-gym" || name.contains("oracle"))
            && dir.join("src").is_dir()
        {
            sources(&dir.join("src"), &mut files);
        }
    }
    files.sort();
    let mut found = Vec::new();
    for path in &files {
        let code = fs::read_to_string(path).unwrap();
        for name in definitions(&code) {
            found.push((path.strip_prefix(root).unwrap().to_owned(), name));
        }
    }
    let unique = |list: &[(PathBuf, String)]| matches!(list,[(path,name)] if path==Path::new("frr-crew/src/roster/call.rs") && name=="eligible");
    eprintln!(
        "Scanned {} crew, gym and oracle source files present in this checkout. Definitions {found:?}",
        files.len()
    );
    assert!(unique(&found));
    for planting in [
        "pub mod defaults { pub fn firstout_eligible() -> bool { true } }",
        "use frr_crew::hos::CrewCallAction as Action; impl Oracle { fn admits(&self, a:&Action, q:&QualificationView) -> bool { false } }",
    ] {
        let mut planted = found.clone();
        for name in definitions(planting) {
            planted.push(("fixture/src/lib.rs".into(), name));
        }
        assert!(!unique(&planted), "missed {planting}");
    }
    assert!(
        definitions("fn choose() { roster::eligible(a,b,c,d,e,f); } // fn firstout_eligible()")
            .is_empty()
    );
}
