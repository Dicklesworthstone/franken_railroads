#![cfg(test)]
//! Walk the parsed Rust signatures, including methods and wrapped returns.
//! Test helpers live outside the production file set.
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
struct TypeNames(BTreeSet<String>);

impl<'ast> Visit<'ast> for TypeNames {
    fn visit_path_segment(&mut self, s: &'ast syn::PathSegment) {
        self.0.insert(s.ident.to_string());
        visit::visit_path_segment(self, s);
    }
}

#[derive(Default, Debug)]
struct Scan {
    behavior: Vec<String>,
    clock: bool,
}

fn time_import(tree: &UseTree, root: bool) -> bool {
    match tree {
        UseTree::Group(g) => g.items.iter().any(|t| time_import(t, root)),
        UseTree::Path(p) if root => p.ident == "std" && time_import(&p.tree, false),
        UseTree::Path(p) => p.ident == "time",
        UseTree::Name(n) => !root && n.ident == "time",
        UseTree::Rename(n) => !root && n.ident == "time",
        UseTree::Glob(_) => !root,
    }
}

impl<'ast> Visit<'ast> for Scan {
    fn visit_signature(&mut self, sig: &'ast Signature) {
        let mut inputs = TypeNames::default();
        for arg in &sig.inputs {
            inputs.visit_fn_arg(arg);
        }
        let mut returns = TypeNames::default();
        returns.visit_return_type(&sig.output);
        let name = sig.ident.to_string();
        let journal_input = inputs.0.iter().any(|s| {
            matches!(
                s.as_str(),
                "ActivityKind"
                    | "ActivityRecord"
                    | "ActivityJournalView"
                    | "ActivityJournal"
                    | "CrewContact"
                    | "DutyLog"
            )
        });
        if returns.0.iter().any(|s| {
            matches!(s.as_str(), "DutyClass" | "DutyLog" | "DutyInterval")
                || s.contains("Counter")
                || (journal_input
                    && matches!(
                        s.as_str(),
                        "Tick" | "DurationMs" | "u8" | "u16" | "u32" | "u64" | "i64" | "usize"
                    ))
        }) || name.starts_with("classify")
            || name.starts_with("project")
            || name.starts_with("count_")
        {
            self.behavior.push(format!("hos/schema-only: {name}"));
        }
        visit::visit_signature(self, sig);
    }

    fn visit_path(&mut self, p: &'ast syn::Path) {
        let mut parts = p.segments.iter();
        self.clock |= parts.next().is_some_and(|s| s.ident == "std")
            && parts.next().is_some_and(|s| s.ident == "time");
        visit::visit_path(self, p);
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.clock |= time_import(&item.tree, true);
        visit::visit_item_use(self, item);
    }
}

fn inspect(code: &str) -> Scan {
    let mut scan = Scan::default();
    scan.visit_file(&syn::parse_file(code).expect("valid Rust source for HOS inspection"));
    scan
}

fn collect(dir: &Path, files: &mut Vec<PathBuf>) {
    for item in fs::read_dir(dir).unwrap() {
        let path = item.unwrap().path();
        if path.file_stem().is_some_and(|v| v == "tests") {
            continue;
        }
        if path.is_dir() {
            collect(&path, files);
        } else if path.extension().is_some_and(|v| v == "rs") {
            files.push(path);
        }
    }
}

pub(super) fn pure_data() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![src.join("hos.rs")];
    collect(&src.join("hos"), &mut files);
    files.sort();
    assert!(files.iter().any(|p| p.ends_with("journal.rs")));
    for path in &files {
        let violations = inspect(&fs::read_to_string(path).unwrap()).behavior;
        assert!(violations.is_empty(), "{path:?}: {violations:?}");
    }
    let planted = inspect("fn classify(_: &ActivityKind) -> DutyClass { loop {} }");
    assert_eq!(planted.behavior, ["hos/schema-only: classify"]);
    for bad in [
        "fn map(_: &ActivityRecord) -> Option<crate::hos::DutyInterval> { None }",
        "fn fold(_: &[ActivityRecord]) -> Result<DutyLog, Error> { loop {} }",
        "fn total(_: ActivityJournalView<'_>) -> u64 { 0 }",
        "impl A { fn tally(&self) -> MonthlyCounter { loop {} } }",
    ] {
        assert_eq!(inspect(bad).behavior.len(), 1, "{bad}");
    }
    assert!(
        inspect("// fn classify() -> DutyLog\nstruct Facts;")
            .behavior
            .is_empty()
    );
    eprintln!(
        "hos/schema-only: {} files, rejected classifier, interval, log and counters",
        files.len()
    );
}

pub(super) fn no_clock() {
    let mut files = Vec::new();
    collect(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    assert!(files.iter().any(|p| p.ends_with("hos.rs")));
    for path in &files {
        assert!(
            !inspect(&fs::read_to_string(path).unwrap()).clock,
            "det/ambient-time: {path:?}"
        );
    }
    for bad in [
        "use std::time;",
        "use std::{mem, time::Instant as Clock};",
        "fn now() { ::std::time::SystemTime::now(); }",
    ] {
        assert!(inspect(bad).clock, "missed {bad}");
    }
    assert!(!inspect("use frr_core::time::Tick;").clock);
    eprintln!(
        "det/ambient-time: {} crew files, 3 planted clock paths rejected",
        files.len()
    );
}
