//! BD-0003.11: the planted-violation corpus (plan §44.4 closing paragraph).
//!
//! Corpus A (the six xtask checks) runs through `cargo xtask selftest`;
//! Corpora B and C (the prototypes' thirty-five plants and the created ones)
//! and the clean round-7 run through `cargo xtask plan-check --corpus`, both
//! over `tools/plan-check/fixtures/corpus.toml`. One full run of each is
//! shared by the cases that read it; the planted-manifest negatives run only
//! the entries they need (`--only`).

use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

const MANIFEST: &str = "tools/plan-check/fixtures/corpus.toml";
const KNOWN: &str = "tools/plan-check/fixtures/known_answers_r7.toml";
const MARKER: &str = "marker = \"implemented by BD-0333\"\n";
const TODAY: &str = "2026-11-30";
const CHECK_IDS: [&str; 6] = [
    "check-det",
    "check-caps",
    "check-lifts",
    "registry-check",
    "loc",
    "cargo-deny",
];

static N: AtomicUsize = AtomicUsize::new(0);

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let n = N.fetch_add(1, Ordering::SeqCst);
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("corpus-{name}-{}-{n}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    d
}

struct Run {
    code: Option<i32>,
    out: Vec<u8>,
    lines: Vec<Value>,
}

fn xtask(args: &[&str]) -> Run {
    let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .current_dir(root())
        .output()
        .unwrap();
    eprint!("{}", String::from_utf8_lossy(&o.stderr));
    let lines = String::from_utf8(o.stdout.clone())
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")))
        .collect();
    Run {
        code: o.status.code(),
        out: o.stdout,
        lines,
    }
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

/// `cargo xtask plan-check --corpus <manifest> [extra…]`.
fn corpus(manifest: &Path, extra: &[&str]) -> Run {
    let r = root();
    let mut args = vec!["plan-check", "--repo", s(&r), "--corpus", s(manifest)];
    args.extend(extra);
    xtask(&args)
}

/// `cargo xtask selftest [--manifest <m>] [extra…]`.
fn selftest(manifest: Option<&Path>, extra: &[&str]) -> Run {
    let (r, ws) = (root(), scratch("ws"));
    let mut args = vec![
        "selftest",
        "--repo",
        s(&r),
        "--scratch",
        s(&ws),
        "--today",
        TODAY,
    ];
    if let Some(m) = manifest {
        args.extend(["--manifest", s(m)]);
    }
    args.extend(extra);
    xtask(&args)
}

/// The shared full plan-check corpus run over the committed manifest.
fn full() -> &'static Run {
    static FULL: OnceLock<Run> = OnceLock::new();
    FULL.get_or_init(|| corpus(&root().join(MANIFEST), &[]))
}

/// The shared full Corpus A run.
fn corpus_a() -> &'static Run {
    static A: OnceLock<Run> = OnceLock::new();
    A.get_or_init(|| selftest(None, &[]))
}

fn summary(r: &Run) -> &Value {
    r.lines.last().unwrap()
}

fn line<'a>(r: &'a Run, id: &str) -> &'a Value {
    r.lines
        .iter()
        .find(|l| l["id"] == id && l.get("step").is_none_or(|s| s == "plant"))
        .unwrap_or_else(|| panic!("no line for {id}"))
}

fn plants(r: &Run) -> Vec<&Value> {
    r.lines
        .iter()
        .filter(|l| l["corpus"] == "B" || l["corpus"] == "C")
        .collect()
}

fn by_source<'a>(r: &'a Run, source: &str) -> Vec<&'a Value> {
    plants(r)
        .into_iter()
        .filter(|l| l["source"] == source && l["corpus"] == "B")
        .collect()
}

fn rule_no(l: &Value) -> u32 {
    l["rule"]
        .as_str()
        .unwrap()
        .rsplit('-')
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

fn rules(v: &[&Value]) -> BTreeSet<u32> {
    v.iter().map(|l| rule_no(l)).collect()
}

/// Each plant failed exactly its own rule and passed.
fn all_pass(v: &[&Value]) {
    for l in v {
        assert_eq!(l["verdict"], "pass", "{l}");
        assert_eq!(l["observed"], serde_json::json!([l["rule"]]), "{l}");
    }
}

/// A copy of the committed manifest with `f` applied.
fn planted_manifest(name: &str, f: impl FnOnce(String) -> String) -> PathBuf {
    let text = fs::read_to_string(root().join(MANIFEST)).unwrap();
    let t = f(text.clone());
    assert_ne!(t, text, "the planted manifest {name} changed nothing");
    let p = scratch(name).join("corpus.toml");
    fs::write(&p, t).unwrap();
    p
}

fn replace_once(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "{old}");
    text.replacen(old, new, 1)
}

/// The manifest without the `[[plant]]` table of `id`.
fn drop_entry(text: &str, id: &str) -> String {
    let head = format!("[[plant]]\nid = \"{id}\"\n");
    let start = text.find(&head).unwrap();
    let end = text[start + 1..]
        .find("[[plant]]")
        .map_or(text.len(), |i| start + 1 + i);
    format!("{}{}", &text[..start], &text[end..])
}

/// Case 1: each xtask check's clean control passes and its plant fails with
/// exactly its rule name; a manifest naming another rule makes the plant fail.
#[test]
fn corpus_xtask_checks() {
    let a = corpus_a();
    assert_eq!(a.code, Some(0), "{}", String::from_utf8_lossy(&a.out));
    let ids: Vec<&str> = a
        .lines
        .iter()
        .filter(|l| l["step"] == "plant")
        .map(|l| l["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, CHECK_IDS);
    for l in a.lines.iter().filter(|l| l.get("step").is_some()) {
        assert_eq!(l["verdict"], "pass", "{l}");
        let want = if l["step"] == "clean" {
            serde_json::json!([])
        } else {
            serde_json::json!([l["rule"]])
        };
        assert_eq!(l["observed"], want, "{l}");
    }
    let sm = summary(a);
    assert_eq!(
        (&sm["controls_passed"], &sm["plants_passed"], &sm["failed"]),
        (
            &serde_json::json!(6),
            &serde_json::json!(6),
            &serde_json::json!(0)
        )
    );
    let m = planted_manifest("det-wrong-rule", |t| {
        replace_once(
            &t,
            "rule = \"det/ambient-time\"",
            "rule = \"det/ambient-rng\"",
        )
    });
    let r = selftest(Some(&m), &["--only", "check-det"]);
    assert_eq!(r.code, Some(3));
    let p = line(&r, "check-det");
    assert_eq!(p["verdict"], "fail", "{p}");
    assert_eq!(p["observed"], serde_json::json!(["det/ambient-time"]));
}

/// Case 2: r3's eight plants.
#[test]
fn corpus_prototype_r3() {
    let v = by_source(full(), "r3");
    assert_eq!(v.len(), 8);
    all_pass(&v);
    assert_eq!(rules(&v), BTreeSet::from([10, 11, 12, 13, 14, 15, 16, 20]));
}

/// Case 3: r4's seven plants (R18–R24); rule 22's six texts and rule 21's two
/// tracker defects are one entry each.
#[test]
fn corpus_prototype_r4() {
    let v = by_source(full(), "r4");
    assert_eq!(v.len(), 7);
    all_pass(&v);
    assert_eq!(rules(&v), BTreeSet::from([5, 8, 10, 13, 15, 21, 22]));
    let n = |id: &str| line(full(), id)["patch"].as_array().unwrap().len();
    assert_eq!(n("r4-rule22-round3-texts"), 6);
    assert_eq!(n("r4-rule21-duplicate-identity-and-advisory"), 2);
}

/// Case 4: r5's six plants.
#[test]
fn corpus_prototype_r5() {
    let v = by_source(full(), "r5");
    assert_eq!(v.len(), 6);
    all_pass(&v);
    assert_eq!(rules(&v), (23..=28).collect());
}

/// Case 5: r6's four plants.
#[test]
fn corpus_prototype_r6() {
    let v = by_source(full(), "r6");
    assert_eq!(v.len(), 4);
    all_pass(&v);
    assert_eq!(rules(&v), (29..=32).collect());
}

/// Case 6: r6b's four rule-33 plants, one per part, each failure naming its
/// part; a plant registered under the wrong part fails.
#[test]
fn corpus_prototype_r6b() {
    let v = by_source(full(), "r6b");
    assert_eq!(v.len(), 4);
    all_pass(&v);
    assert_eq!(rules(&v), BTreeSet::from([33]));
    let parts: BTreeSet<&str> = v.iter().map(|l| l["part"].as_str().unwrap()).collect();
    assert_eq!(parts, BTreeSet::from(["a", "b", "c", "d"]));
    let id = "r6b-rule33-b-parser-without-row";
    let m = planted_manifest("wrong-part", |t| {
        replace_once(
            &t,
            "patch = [\"selftest:rule33_part_b\"]\npart = \"b\"",
            "patch = [\"selftest:rule33_part_b\"]\npart = \"c\"",
        )
    });
    let r = corpus(&m, &["--only", id]);
    assert_eq!(r.code, Some(3));
    let p = line(&r, id);
    assert_eq!(p["verdict"], "fail", "{p}");
    assert!(p["why"].as_str().unwrap().contains("part (c)"), "{p}");
}

/// Case 7: the rule-38 plant fails rule 38.
#[test]
fn corpus_prototype_r7_rule38() {
    let p = line(full(), "r7-rule38-wp66-widened-to-bd0373");
    all_pass(&[p]);
    assert_eq!(rule_no(p), 38);
}

/// Case 8: after BD-0333.3 implements rules 34, 35 and 37, only the rule-36
/// plant remains under the marker and is reported `ExpectedRed`, never counted
/// passed; the four retired rule-34, -35 and -37 plants now fail with their
/// rule names; without the marker an unimplemented rule's plant fails, and the
/// marker on an implemented rule's plant fails.
#[test]
fn corpus_prototype_r7_expected_red() {
    let f = full();
    let red: Vec<&Value> = plants(f)
        .into_iter()
        .filter(|l| l["marker"] == "implemented by BD-0333")
        .collect();
    assert_eq!(red.len(), 1);
    let mut ns: Vec<u32> = red.iter().map(|l| rule_no(l)).collect();
    ns.sort();
    assert_eq!(ns, [36]);
    for l in &red {
        assert_eq!(l["verdict"], "ExpectedRed", "{l}");
        assert_eq!(l["observed"], serde_json::json!([]), "{l}");
        assert_eq!(l["source"], "r7");
    }
    for (id, want_rule) in [
        ("r7-rule34-bd0328-on-bd0036", 34),
        ("r7-rule35-bd0343-dropped", 35),
        ("r7-rule35-empty-mutant-cell", 35),
        ("r7-rule37-older-release-restored", 37),
    ] {
        let p = line(f, id);
        all_pass(&[p]);
        assert_eq!(rule_no(p), want_rule, "{p}");
        assert!(p.get("marker").is_none(), "marker must be retired: {p}");
    }
    let sm = summary(f);
    let passed = plants(f).iter().filter(|l| l["verdict"] == "pass").count();
    assert_eq!(sm["expected_red"], 1);
    assert_eq!(sm["passed"], passed);
    assert_eq!(
        sm["passed"].as_u64().unwrap() + 1,
        sm["run"].as_u64().unwrap()
    );

    let id = "r7-rule36-second-guaranteekind";
    let m = planted_manifest("no-marker", |t| {
        let patch = "patch = [\"selftest:rule36_second_guaranteekind\"]\n";
        replace_once(&t, &format!("{patch}{MARKER}"), patch)
    });
    let r = corpus(&m, &["--only", id]);
    assert_eq!(r.code, Some(3));
    let p = line(&r, id);
    assert_eq!(p["verdict"], "fail", "{p}");
    assert!(
        p["why"].as_str().unwrap().contains("carries no marker"),
        "{p}"
    );
    assert_eq!(summary(&r)["expected_red"], 0);

    let id = "r7-rule38-wp66-widened-to-bd0373";
    let m = planted_manifest("marker-on-38", |t| {
        let patch = "patch = [\"selftest:rule38_wp66_widened_to_bd0373\"]\n";
        replace_once(&t, patch, &format!("{patch}{MARKER}"))
    });
    let r = corpus(&m, &["--only", id]);
    assert_eq!(r.code, Some(3));
    let p = line(&r, id);
    assert_eq!(p["verdict"], "fail", "{p}");
    assert!(
        p["why"]
            .as_str()
            .unwrap()
            .contains("rule 38 is implemented"),
        "{p}"
    );
}

/// Case 9: the created plants (Corpus C) each fail with their rule name.
#[test]
fn corpus_created_plants() {
    let v: Vec<&Value> = plants(full())
        .into_iter()
        .filter(|l| l["corpus"] == "C")
        .collect();
    let doc: toml::Table = fs::read_to_string(root().join(MANIFEST))
        .unwrap()
        .parse()
        .unwrap();
    let c = doc["plant"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["corpus"].as_str() == Some("C"))
        .count();
    assert_eq!(v.len(), c);
    all_pass(&v);
    let have = rules(&v);
    for n in [1, 2, 3, 4, 5, 6, 7, 9, 17, 18, 19, 21] {
        assert!(have.contains(&n), "no created plant for rule {n}");
    }
    for (n, k) in [(1, 2), (6, 2), (21, 2)] {
        assert!(
            v.iter().filter(|l| rule_no(l) == n).count() >= k,
            "rule {n}"
        );
    }
}

/// Case 10: every plant trips its expected rule and no other, and ids are
/// unique; a plant registered under the wrong rule fails.
#[test]
fn corpus_one_rule_each() {
    let v = plants(full());
    for l in &v {
        if l["verdict"] != "ExpectedRed" {
            all_pass(&[l]);
        }
    }
    let ids: BTreeSet<&str> = v.iter().map(|l| l["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), v.len());
    let id = "planted-wrong-rule";
    let m = planted_manifest("wrong-rule", |t| {
        t + "\n[[plant]]\nid = \"planted-wrong-rule\"\ncorpus = \"C\"\nrule = \"plan-check/rule-31\"\n\
             source = \"created\"\npatch = [\"selftest:rule30_bead_count_999\"]\n"
    });
    let r = corpus(&m, &["--only", id]);
    assert_eq!(r.code, Some(3));
    let p = line(&r, id);
    assert_eq!(p["verdict"], "fail", "{p}");
    assert_eq!(p["observed"], serde_json::json!(["plan-check/rule-30"]));
    let problems = r.lines[0]["problems"].to_string();
    assert!(
        problems.contains(
            "planted-wrong-rule: plant rule30_bead_count_999 is registered for rule 30, not 31"
        ),
        "{problems}"
    );
}

/// Case 11: the manifest covers every rule 1–33 and 38 and every xtask
/// check; P is its B + C count; a manifest missing a rule or reusing an id
/// fails.
#[test]
fn corpus_manifest_complete() {
    let f = full();
    assert_eq!(f.lines[0]["corpus"], "manifest");
    assert_eq!(f.lines[0]["problems"], serde_json::json!([]));
    assert_eq!(f.lines[0]["verdict"], "pass");
    let doc: toml::Table = fs::read_to_string(root().join(MANIFEST))
        .unwrap()
        .parse()
        .unwrap();
    let entries = doc["plant"].as_array().unwrap();
    let of = |c: &str| {
        entries
            .iter()
            .filter(|p| p["corpus"].as_str() == Some(c))
            .collect::<Vec<_>>()
    };
    let a: BTreeSet<&str> = of("A").iter().map(|p| p["id"].as_str().unwrap()).collect();
    assert_eq!(a, CHECK_IDS.into_iter().collect());
    let (b, c) = (of("B").len(), of("C").len());
    assert_eq!(b, 35);
    let sm = summary(f);
    assert_eq!(sm["plants"], b + c);
    assert_eq!(sm["corpus_b"], b);
    assert_eq!(sm["corpus_c"], c);
    let covered: BTreeSet<u32> = of("B")
        .into_iter()
        .chain(of("C"))
        .map(|p| {
            p["rule"]
                .as_str()
                .unwrap()
                .rsplit('-')
                .next()
                .unwrap()
                .parse()
                .unwrap()
        })
        .collect();
    for n in (1..=35).chain([37, 38]) {
        assert!(covered.contains(&n), "rule {n} has no plant");
    }

    let m = planted_manifest("no-rule-2", |t| drop_entry(&t, "c-rule2-second-root"));
    let r = corpus(&m, &["--only", "c-rule3-orphan-wp"]);
    assert_eq!(r.code, Some(3));
    assert_eq!(r.lines[0]["verdict"], "fail");
    assert_eq!(
        r.lines[0]["problems"],
        serde_json::json!(["rule 2 has no planted violation"])
    );
    let m = planted_manifest("dup-id", |t| {
        replace_once(
            &t,
            "id = \"c-rule3-orphan-wp\"",
            "id = \"c-rule2-second-root\"",
        )
    });
    let r = corpus(&m, &["--only", "c-rule1-two-bead-cycle"]);
    assert_eq!(r.code, Some(3));
    let problems = r.lines[0]["problems"].to_string();
    assert!(
        problems.contains("id c-rule2-second-root is registered 2 times"),
        "{problems}"
    );
}

/// Case 12: the committed plan passes every implemented rule and reproduces
/// the known answers; a wrong known answer fails the clean run.
#[test]
fn corpus_clean_r7() {
    let f = full();
    let clean = &f.lines[1];
    assert_eq!(clean["id"], "plan-check-clean");
    assert_eq!(clean["observed"], serde_json::json!([]), "{clean}");
    assert_eq!(clean["mismatches"], serde_json::json!([]), "{clean}");
    assert_eq!(clean["known_answers"], 20);
    assert_eq!(clean["verdict"], "pass");
    assert_eq!(f.code, Some(0));
    let known = fs::read_to_string(root().join(KNOWN)).unwrap();
    for k in [
        "\"wps\" = 67",
        "\"wp_edges\" = 213",
        "\"beads\" = 404",
        "\"bead_edges\" = 938",
        "\"types\" = \"209 / 102 / 88 / 3 / 2\"",
        "\"next_free\" = \"BD-0405\"",
        "\"evidence.pos.proved\" = 310",
        "\"timing.m1_exit.filed\" = 55",
    ] {
        assert!(known.contains(k), "{k}");
    }
    let p = scratch("known").join("known.toml");
    fs::write(
        &p,
        replace_once(&known, "\"beads\" = 404", "\"beads\" = 405"),
    )
    .unwrap();
    let r = corpus(
        &root().join(MANIFEST),
        &[
            "--known-answers",
            s(&p),
            "--only",
            "r6-rule30-bead-count-999",
        ],
    );
    assert_eq!(r.code, Some(3));
    assert_eq!(r.lines[1]["verdict"], "fail");
    assert_eq!(
        r.lines[1]["mismatches"],
        serde_json::json!([{"fact": "beads", "known": 405, "computed": 404}])
    );
}

/// Case 13: two runs of each corpus report are byte-identical.
#[test]
fn corpus_deterministic() {
    let b = corpus(&root().join(MANIFEST), &[]);
    assert_eq!(b.out, full().out);
    let a = selftest(None, &[]);
    assert_eq!(a.out, corpus_a().out);
}
