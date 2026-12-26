//! BD-0028. Exercise the real v1 declarations and stale/changed copies in memory.
use std::{fs, path::Path, process::Command};
use xtask::adr_freeze::{
    ADR, Sources, adr_sections_present as sections, compare, placement_rule as placement, sources,
};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap()
}

fn edit(files: &Sources, owner: &str, was: &str, now: &str) -> Sources {
    let mut changed = files.clone();
    let s = changed.get_mut(owner).unwrap();
    assert_eq!(
        s.matches(was).count(),
        1,
        "edit must touch exactly one declaration in {owner}: {was}"
    );
    *s = s.replacen(was, now, 1);
    changed
}

fn rejected(adr: &str, files: &Sources, reason: &str) {
    let err = compare(adr, files).expect_err("incompatible source passed the v1 check");
    eprintln!("expect {reason}, observed {err}");
    assert!(err.contains(reason), "{reason} expected, got {err}");
}

#[test]
fn adr_lists_all_frozen_types() {
    let adr = read(ADR);
    let files = sources(root()).unwrap();
    let result = compare(&adr, &files).unwrap();
    let listed = adr.lines().filter(|l| l.starts_with("| `frr-")).count();
    assert_eq!(listed, result.declarations);
    for key in [
        "frr-core::key::Sha256",
        "frr-core::key::SnapshotId",
        "frr-core::key::LegalCiteRef",
        "frr-core::key::PolicyRevision",
        "frr-core::time::witness::RecordStamp",
        "frr-core::lane::SrcId",
        "frr-core::lane::SchemaVersion",
        "frr-core::lane::Taint::lattice",
        "frr-src::admission::AdmissionId",
        "frr-src::types::MethodVersion",
        "frr-src::cut::SeriesSegment",
        "frr-src::taint::taint_of",
        "frr-src::fetch::Fetcher",
        "frr-src::parse::Parser",
    ] {
        assert!(adr.contains(&format!("| `{key}` |")), "{key}");
    }
    eprintln!(
        "matched {listed} live declarations, including generated IDs and feature-gated fetch"
    );
    let mut extra = files.clone();
    extra
        .get_mut("frr-src::types")
        .unwrap()
        .push_str("\npub enum Omitted { First }\n");
    rejected(&adr, &extra, "frr-src::types::Omitted: missing ADR row");
    let mut absent = files.clone();
    absent.remove("frr-src::fetch").unwrap();
    rejected(&adr, &absent, "frr-src::fetch::");
    rejected(
        &adr.replace("`frr-core::key::LegalCiteRef`", "`frr-core::key::Unknown`"),
        &files,
        "v1 table",
    );
}

#[test]
fn type_digest_matches() {
    let adr = read(ADR);
    let files = sources(root()).unwrap();
    let report = compare(&adr, &files).unwrap();
    eprintln!(
        "source-derived signatures match, documentation review = {}",
        report.review_docs
    );

    // Change a body without changing the inventory or the field names. Reading
    // the expected signature from the ADR for both sides would accept it.
    let changed = edit(
        &files,
        "frr-core::lane",
        "self.share_alike && !self.private.is_empty()",
        "self.share_alike || !self.private.is_empty()",
    );
    rejected(&adr, &changed, "Taint::lattice: expected v1 digest");
    let changed = edit(
        &files,
        "frr-src::types",
        "pub null_tokens: Vec<String>,",
        "pub null_tokens: Vec<u32>,",
    );
    rejected(&adr, &changed, "ColumnSpec: expected v1 digest");
    let changed = edit(
        &files,
        "frr-src::types",
        "pub publisher: String,",
        "/// Publisher of this version.\n    pub publisher: String,",
    );
    assert!(compare(&adr, &changed).unwrap().review_docs);
}

#[test]
fn parser_source_contract() {
    let adr = read(ADR);
    let files = sources(root()).unwrap();
    let source = "fn source(&self) -> crate::SrcId;";
    let owner = "frr-src::parse";
    compare(&adr, &files).expect("v2 API with unchanged v1 declaration");
    for wrong in [
        "",
        "fn source(self) -> crate::SrcId;",
        "fn source(&self) -> String;",
        "fn source(&self) -> crate::SrcId { self.fallback() }",
        "#[cfg(feature = \"fetch\")] fn source(&self) -> crate::SrcId;",
    ] {
        rejected(
            &adr,
            &edit(&files, owner, source, wrong),
            "Parser v2 requires",
        );
    }
    let changed = edit(
        &files,
        owner,
        "fn version(&self) -> ParserVersion;",
        "fn version(&self) -> String;",
    );
    rejected(&adr, &changed, "Parser: expected v1 digest");
    let duplicate = edit(&files, owner, source, &format!("{source} {source}"));
    rejected(&adr, &duplicate, "Parser: v1 members");
    let docs = edit(
        &files,
        owner,
        "independent of any offered snapshot",
        "selected from the offered snapshot",
    );
    assert!(compare(&adr, &docs).unwrap().review_docs);
    eprintln!(
        "required Parser v2 source, preserved v1 signature and flagged changed method meaning"
    );
}

#[test]
fn additive_rule_lint() {
    let files = sources(root()).unwrap();
    let adr = read(ADR);
    for (owner, was, now, reason) in [
        (
            "custody",
            "    id: SnapshotId,\n",
            "",
            "Snapshot: v1 members",
        ),
        (
            "types",
            "pub publisher: String,",
            "pub producer: String,",
            "SourceEntry: v1 members",
        ),
        (
            "check",
            "Count(u64),",
            "Count(u32),",
            "DriftValue: expected v1 digest",
        ),
        ("check", "    Restamp,\n", "", "DriftKind: v1 members"),
        (
            "check",
            "    Restamp,\n",
            "    Restated,\n",
            "DriftKind: v1 members",
        ),
        (
            "types",
            "#[serde(default)]\n    pub null_tokens: Vec<String>,",
            "pub null_tokens: Vec<String>,",
            "ColumnSpec: expected v1 digest",
        ),
        (
            "types",
            "pub unique_within: String,",
            "pub unique_within: String, pub note: Option<String>,",
            "note needs a reviewed default",
        ),
        (
            "types",
            "pub unique_within: String,",
            "pub unique_within: String, #[serde(default, alias=\"fields\")] pub note: Option<String>,",
            "note needs a reviewed default",
        ),
        (
            "check",
            "    Restamp,\n",
            "    Restamp, #[serde(rename=\"Unit\")] Other,\n",
            "review wire mapping",
        ),
        ("types", "    CcBy4,\n", "    CcBy4, Cc0,\n", "CC0 decision"),
    ] {
        let changed = edit(&files, &format!("frr-src::{owner}"), was, now);
        rejected(&adr, &changed, reason);
    }
    let field = edit(
        &files,
        "frr-src::types",
        "pub unique_within: String,",
        "pub unique_within: String,\n    #[serde(default)] pub note: Option<String>,",
    );
    compare(&adr, &field).expect("absent notes decode to None");
    let variant = edit(
        &field,
        "frr-src::check",
        "    Restamp,\n",
        "    Restamp, NewlyObserved,\n",
    );
    compare(&adr, &variant).expect("new wire-disjoint variant");
    let mixed = edit(
        &variant,
        "frr-src::types",
        "pub unique_within: String,",
        "pub unique_within: u32,",
    );
    rejected(&adr, &mixed, "KeySpec: expected v1 digest");
    eprintln!("additive Option/None and new variant passed, including the combined case");
}

#[test]
fn placement_rule() {
    let files = sources(root()).unwrap();
    let lock = read("Cargo.lock");
    placement(&files, &lock).unwrap();
    for (module, ty) in [
        ("lane", "enum LicenceLane"),
        ("lane", "struct Taint"),
        ("refusal", "enum RefusalBasis"),
    ] {
        let moved = edit(
            &files,
            &format!("frr-core::{module}"),
            &format!("pub {ty} "),
            &format!("pub(crate) {ty} "),
        );
        let e = placement(&moved, &lock).unwrap_err();
        assert!(e.contains("wire type"), "{ty} visibility: {e}");
    }
    let path = r#"
[[package]]
name = "frr-claim"
dependencies = ["frr-core 0.1.0"]
[[package]]
name = "frr-core"
dependencies = ["frr-src 0.1.0"]
[[package]]
name = "frr-src"
"#;
    let err = placement(&files, path).unwrap_err();
    assert!(err.contains("reaches frr-src through frr-core"), "{err}");
    eprintln!(
        "wire owners and real locked claim closure passed, indirect dependency rejected: {err}"
    );
}

#[test]
fn adr_sections_present() {
    let adr = read(ADR);
    sections(root(), &adr).unwrap();
    for item in [
        "MF-2 evidence cut",
        "new ADR",
        "OPEN-NET-12",
        "OPEN-SRC-4",
        "OPEN-SRC-6",
        "CC0 decision — rejected for v1",
        "`taint_of`",
        "| LIC-11 |",
    ] {
        let changed = adr.replace(item, "");
        assert_ne!(adr, changed);
        let reason = sections(root(), &changed).unwrap_err();
        eprintln!("removed {item}, rejected: {reason}");
    }
    let run = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(root())
        .arg("adr-freeze-check")
        .output()
        .unwrap();
    assert!(run.status.success(), "{run:?}");
    let text = String::from_utf8(run.stdout).unwrap();
    assert!(text.contains("v1 declarations compatible"), "{text}");
    assert!(text.contains("Parser v2 source required"), "{text}");
    eprintln!("{text}");
}
