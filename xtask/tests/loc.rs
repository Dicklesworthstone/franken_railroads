//! BD-0003.4 cases 1–11: `xtask loc` over scratch copies of the fixture
//! workspace `xtask/fixtures/loc/clean/`, one plant per case. The expected
//! counts are hand-counted from the fixture files (see its README).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use xtask::loc::{self, Counts, Options, Report};

static N: AtomicU64 = AtomicU64::new(0);

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

fn fixture(name: &str) -> PathBuf {
    let n = N.fetch_add(1, Ordering::SeqCst);
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("loc-{name}-{}-{n}", std::process::id()));
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/loc/clean"),
        &d,
    );
    d
}

fn opts(ws: &Path) -> Options {
    Options {
        repo: ws.to_path_buf(),
        caps: ws.join("registries/loc_caps.toml"),
        lifts: ws.join("registries/lifts.toml"),
        base: None,
    }
}

fn run_with(o: &Options) -> Report {
    let r = loc::run(o).unwrap_or_else(|(code, e)| panic!("loc exit {code}: {e}"));
    eprintln!("[{}] {:#}", o.repo.display(), r.to_json());
    r
}

fn run(ws: &Path) -> Report {
    run_with(&opts(ws))
}

fn hits(r: &Report) -> BTreeSet<String> {
    r.rules_hit().into_iter().map(str::to_string).collect()
}

fn set(rules: &[&str]) -> BTreeSet<String> {
    rules.iter().map(|s| s.to_string()).collect()
}

fn counts<'a>(r: &'a Report, krate: &str) -> &'a Counts {
    &r.crates
        .get(krate)
        .unwrap_or_else(|| panic!("no row for {krate}"))
        .1
}

fn status<'a>(r: &'a Report, krate: &str) -> &'a str {
    &r.crates[krate].2
}

fn edit(ws: &Path, rel: &str, f: impl FnOnce(String) -> String) {
    let p = ws.join(rel);
    let s = fs::read_to_string(&p).unwrap();
    fs::write(&p, f(s)).unwrap();
}

fn put(ws: &Path, rel: &str, text: &str) {
    let p = ws.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

const RECORD: &str = "\n[[record]]\nid = \"LOC-ALPHA-1\"\nscope = \"alpha\"\nallows = {allows}\nresponsibility = \"alpha also parses the fixture's sixth constant\"\nverification = \"case 1 of tests/loc.rs\"\nreviewed_by = \"{reviewer}\"\n";

fn record(allows: u64, reviewer: &str) -> String {
    RECORD
        .replace("{allows}", &allows.to_string())
        .replace("{reviewer}", reviewer)
}

fn alpha_row(cap: u64, record: &str) -> impl FnOnce(String) -> String {
    let new = format!("name = \"alpha\"\ncap = {cap}\nrecord = \"{record}\"\n");
    move |s| {
        assert!(s.contains("name = \"alpha\"\ncap = 10\n"));
        s.replacen("name = \"alpha\"\ncap = 10\n", &new, 1)
    }
}

/// Case 1: 11 production lines at a 10-line cap; a reviewed budget-protocol
/// record allowing 11 clears it, one allowing 10 or an unreviewed one does
/// not. The fixture sits at the boundary: 10 code lines among comment-only
/// and blank lines.
#[test]
fn loc_over_cap_planted() {
    let ws = fixture("over-cap");
    assert_eq!(counts(&run(&ws), "alpha").production, 10);
    edit(&ws, "crates/alpha/src/lib.rs", |s| {
        s + "pub const SIX: u32 = 6;\n"
    });
    let r = run(&ws);
    assert_eq!(counts(&r, "alpha").production, 11);
    assert_eq!(hits(&r), set(&["loc/over-cap"]));
    assert_eq!(r.violations[0].scope, "alpha");

    edit(
        &ws,
        "registries/loc_caps.toml",
        alpha_row(10, "LOC-ALPHA-1"),
    );
    edit(&ws, "registries/loc_caps.toml", |s| {
        s + &record(10, "BD-0003.4")
    });
    assert_eq!(
        hits(&run(&ws)),
        set(&["loc/over-cap"]),
        "a record allowing 10 does not cover 11"
    );

    let ws = fixture("over-cap-record");
    edit(&ws, "crates/alpha/src/lib.rs", |s| {
        s + "pub const SIX: u32 = 6;\n"
    });
    edit(
        &ws,
        "registries/loc_caps.toml",
        alpha_row(10, "LOC-ALPHA-1"),
    );
    edit(&ws, "registries/loc_caps.toml", |s| s + &record(11, ""));
    assert_eq!(
        hits(&run(&ws)),
        set(&["loc/over-cap"]),
        "an unreviewed record does not count"
    );
    edit(&ws, "registries/loc_caps.toml", |s| {
        s.replace("reviewed_by = \"\"", "reviewed_by = \"BD-0003.4\"")
    });
    let r = run(&ws);
    assert_eq!(r.exit(), loc::EXIT_OK, "{:#}", r.to_json());
    assert_eq!(status(&r, "alpha"), "allowed:LOC-ALPHA-1");
}

/// Case 2: the registered lift is production and shown in `lifted`.
#[test]
fn loc_lifted_counts_as_production() {
    let ws = fixture("lifted");
    let r = run(&ws);
    let c = counts(&r, "beta");
    assert_eq!((c.production, c.lifted), (9, 4));
    edit(&ws, "registries/lifts.toml", |_| String::new());
    let c = counts(&run(&ws), "beta").clone();
    assert_eq!(
        (c.production, c.lifted),
        (9, 0),
        "unregistering the lift moves no lines out of production"
    );
}

/// Case 3: registered generated Rust is its own column.
#[test]
fn loc_generated_separate() {
    let r = run(&fixture("generated"));
    let c = counts(&r, "beta");
    assert_eq!((c.generated, c.production), (3, 9));
    assert!(r.violations.is_empty());
}

/// Case 4: inline `#[cfg(test)]` items, the out-of-line test module,
/// `tests/` and fixture bytes stay out of `production`.
#[test]
fn loc_tests_and_fixtures_separate() {
    let r = run(&fixture("tests"));
    let c = counts(&r, "gamma");
    assert_eq!((c.production, c.tests, c.fixture_bytes), (3, 17, 36));
}

/// Case 5: a cap edited against the base without a reviewed record.
#[test]
fn loc_cap_changed_unreviewed() {
    let ws = fixture("cap-changed");
    fs::copy(
        ws.join("registries/loc_caps.toml"),
        ws.join("base_caps.toml"),
    )
    .unwrap();
    let mut o = opts(&ws);
    o.base = Some(ws.join("base_caps.toml"));
    assert_eq!(run_with(&o).exit(), loc::EXIT_OK, "an unchanged cap passes");
    edit(&ws, "registries/loc_caps.toml", |s| {
        s.replacen(
            "name = \"alpha\"\ncap = 10\n",
            "name = \"alpha\"\ncap = 20\n",
            1,
        )
    });
    let r = run_with(&o);
    assert_eq!(hits(&r), set(&["loc/cap-changed-unreviewed"]));
    assert!(
        r.violations[0].detail.contains("10 -> 20"),
        "{:?}",
        r.violations
    );

    edit(&ws, "registries/loc_caps.toml", |s| {
        s.replacen(
            "name = \"alpha\"\ncap = 20\n",
            "name = \"alpha\"\ncap = 20\nrecord = \"LOC-ALPHA-1\"\n",
            1,
        ) + &record(20, "")
    });
    assert_eq!(
        hits(&run_with(&o)),
        set(&["loc/cap-changed-unreviewed"]),
        "an unreviewed record does not count"
    );
    edit(&ws, "registries/loc_caps.toml", |s| {
        s.replace("reviewed_by = \"\"", "reviewed_by = \"BD-0003.4\"")
    });
    assert_eq!(run_with(&o).exit(), loc::EXIT_OK);
}

/// Case 6.
#[test]
fn loc_unknown_crate() {
    let ws = fixture("unknown");
    put(
        &ws,
        "crates/delta/Cargo.toml",
        "[package]\nname = \"delta\"\nversion.workspace = true\nedition.workspace = true\n",
    );
    put(&ws, "crates/delta/src/lib.rs", "pub fn delta() {}\n");
    let r = run(&ws);
    assert_eq!(hits(&r), set(&["loc/unknown-crate"]));
    assert_eq!(r.violations[0].scope, "delta");
    assert_eq!(status(&r, "delta"), "unknown");
}

/// Case 7: a generated file outside every registered generated path is
/// flagged (and counted as the production it would pass for).
#[test]
fn loc_generated_unmarked() {
    let ws = fixture("unmarked");
    put(
        &ws,
        "crates/gamma/src/gen2.rs",
        "// @generated by a tool nobody registered.\npub const X: u32 = 1;\n",
    );
    let r = run(&ws);
    assert_eq!(hits(&r), set(&["loc/generated-unmarked"]));
    assert!(r.violations[0].detail.contains("crates/gamma/src/gen2.rs"));
    assert_eq!(counts(&r, "gamma").production, 4);
}

/// Case 8: the group cap is checked on the sum, not per crate.
#[test]
fn loc_group_cap() {
    let ws = fixture("group");
    let r = run(&ws);
    assert_eq!(r.groups[0].3, 27);
    for c in ["wheel", "track", "fatigue"] {
        assert_eq!(status(&r, c), "group:wheel-track-fatigue");
    }
    edit(&ws, "crates/wheel/src/lib.rs", |s| {
        s + "pub fn f4() -> u32 {\n    4\n}\n"
    });
    let r = run(&ws);
    assert_eq!(
        (r.groups[0].3, r.exit()),
        (30, loc::EXIT_OK),
        "at the group cap passes"
    );
    edit(&ws, "crates/wheel/src/lib.rs", |s| {
        s + "pub const F5: u32 = 5;\n"
    });
    let r = run(&ws);
    assert_eq!(r.groups[0].3, 31);
    assert_eq!(hits(&r), set(&["loc/over-cap"]));
    assert_eq!(r.violations[0].scope, "wheel-track-fatigue");
}

/// The §35.1 crate-map table of the plan: (crates, cap cell) per row.
fn plan_cap_rows() -> Vec<(Vec<String>, String)> {
    let plan = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md"),
    )
    .unwrap();
    let section = plan
        .split("\n### 35.1 ")
        .nth(1)
        .and_then(|s| s.split("\n### 35.2 ").next())
        .expect("plan §35.1");
    let mut rows = Vec::new();
    let mut in_table = false;
    for line in section.lines() {
        if line.starts_with("| Crate or data |") {
            assert!(line.trim_end().ends_with("| LOC cap |"), "{line}");
            in_table = true;
            continue;
        }
        if in_table && !line.starts_with('|') {
            break;
        }
        if !in_table || line.starts_with("|---") {
            continue;
        }
        let cells: Vec<&str> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        let crates = cells[0]
            .split(',')
            .map(|c| c.trim().trim_matches('`').to_string())
            .collect();
        rows.push((crates, cells[cells.len() - 1].to_string()));
    }
    rows
}

/// "12k" -> 12000; "8k + 3k" -> 11000; "20k total" -> 20000.
fn kilo(cell: &str) -> u64 {
    cell.trim_end_matches(" total")
        .split('+')
        .map(|k| k.trim().trim_end_matches('k').parse::<u64>().unwrap() * 1000)
        .sum()
}

/// Case 9 (known answer): the real registry holds exactly the caps of the
/// plan's §35.1 crate-map table, read from the plan itself.
#[test]
fn loc_caps_match_plan() {
    let caps =
        loc::load_caps(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../registries/loc_caps.toml"))
            .unwrap();
    let rows = plan_cap_rows();
    assert!(rows.len() >= 45, "the §35.1 table has {} rows", rows.len());
    let mut want_crates = BTreeMap::new();
    let mut want_groups = Vec::new();
    for (crates, cell) in &rows {
        if cell == "Data" {
            assert!(crates.iter().all(|c| c.starts_with("packs/")), "{crates:?}");
            continue;
        }
        // §35.1 lists Roadbed under frr-net. BD-0327 ships its parser-free
        // schema as a second package inside that same production budget.
        if crates.as_slice() == ["frr-net"] {
            want_groups.push((vec!["frr-net".into(), "frr-net-schema".into()], kilo(cell)));
        } else if crates.len() > 1 {
            assert!(cell.ends_with(" total"), "{crates:?}: {cell}");
            want_groups.push((crates.clone(), kilo(cell)));
        } else {
            want_crates.insert(crates[0].clone(), kilo(cell));
        }
    }
    // A crate cap may differ from §35.1 only under a reviewed budget-protocol
    // record naming that crate and allowing exactly the registered cap; such a
    // row is compared at its plan value, and the overrides are pinned below so a
    // new one must be stated here.
    let mut got = BTreeMap::new();
    let mut overrides = Vec::new();
    for r in &caps.crates {
        let plan = want_crates.get(&r.name).copied();
        let mut compared = r.cap;
        if let Some(p) = plan
            && p != r.cap
        {
            compared = p;
            let rec = caps
                .record
                .iter()
                .find(|x| x.id == r.record)
                .unwrap_or_else(|| {
                    panic!(
                        "{}: cap {} differs from §35.1 {plan:?} with no record",
                        r.name, r.cap
                    )
                });
            assert!(
                rec.scope == r.name
                    && rec.allows == r.cap
                    && [&rec.responsibility, &rec.verification, &rec.reviewed_by]
                        .iter()
                        .all(|s| !s.trim().is_empty()),
                "{}: record {} does not review the cap {}",
                r.name,
                rec.id,
                r.cap
            );
            overrides.push((r.name.clone(), plan, r.cap, rec.id.clone()));
        }
        got.insert(r.name.clone(), compared);
    }
    assert_eq!(got, want_crates);
    assert_eq!(
        overrides,
        [
            (
                "frr-core".to_owned(),
                Some(12_000),
                17_000,
                "LOC-0001-frr-core".to_owned()
            ),
            (
                "frr-claim".to_owned(),
                Some(10_000),
                12_000,
                "LOC-0003-frr-claim".to_owned()
            ),
            (
                "frr-harness".to_owned(),
                Some(10_000),
                12_000,
                "LOC-0002-frr-harness".to_owned()
            )
        ],
        "reviewed cap overrides of §35.1"
    );
    assert_eq!(want_crates["frr-interchange"], 11_000, "8k + 3k");
    let got_groups: Vec<(Vec<String>, u64)> = caps
        .group
        .iter()
        .map(|g| (g.crates.clone(), g.cap))
        .collect();
    assert_eq!(got_groups, want_groups);
    let uncapped: BTreeSet<&str> = caps.uncapped.iter().map(|u| u.name.as_str()).collect();
    assert!(uncapped.contains("xtask") && uncapped.contains("plan-check"));
    let records: Vec<&str> = caps.record.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        records,
        [
            "LOC-0001-frr-core",
            "LOC-0002-frr-harness",
            "LOC-0003-frr-claim"
        ],
        "only the reviewed frr-core, frr-harness and frr-claim cap changes are admitted"
    );
}

/// Case 10.
#[test]
fn loc_clean_control() {
    let r = run(&fixture("clean"));
    assert!(r.violations.is_empty(), "{:#}", r.to_json());
    assert_eq!(r.exit(), loc::EXIT_OK);
    let table: Vec<(&str, u64, u64, u64, u64, u64)> = r
        .crates
        .iter()
        .map(|(n, (_, c, _))| {
            (
                n.as_str(),
                c.production,
                c.lifted,
                c.generated,
                c.tests,
                c.fixture_bytes,
            )
        })
        .collect();
    assert_eq!(
        table,
        [
            ("alpha", 10, 0, 0, 0, 0),
            ("beta", 9, 4, 3, 0, 0),
            ("fatigue", 9, 0, 0, 0, 0),
            ("gamma", 3, 0, 0, 17, 36),
            ("tool", 1, 0, 0, 0, 0),
            ("track", 9, 0, 0, 0, 0),
            ("wheel", 9, 0, 0, 0, 0),
        ]
    );
    assert_eq!(status(&r, "tool"), "uncapped");
}

/// Case 11: two CLI runs give byte-identical JSON, with no host paths.
#[test]
fn loc_output_stable() {
    let ws = fixture("stable");
    edit(&ws, "crates/alpha/src/lib.rs", |s| {
        s + "pub const SIX: u32 = 6;\n"
    });
    let cli = || {
        let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .arg("loc")
            .arg("--repo")
            .arg(&ws)
            .arg("--caps")
            .arg(ws.join("registries/loc_caps.toml"))
            .arg("--lifts")
            .arg(ws.join("registries/lifts.toml"))
            .output()
            .unwrap();
        assert_eq!(
            o.status.code(),
            Some(3),
            "{}",
            String::from_utf8_lossy(&o.stderr)
        );
        o.stdout
    };
    let (a, b) = (cli(), cli());
    assert_eq!(a, b);
    let text = String::from_utf8(a).unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["violations"][0]["rule"], "loc/over-cap");
    assert!(
        !text.contains(&ws.display().to_string()),
        "no scratch paths in the output"
    );
}
