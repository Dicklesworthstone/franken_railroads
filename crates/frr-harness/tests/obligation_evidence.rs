//! BDX-0048. Isolated CV-7 input fixtures exercise the same resolver as CI.
//! The two platform labels below are test data, never reference-lane results.
use frr_harness::{
    criteria::sha256_hex,
    fixtures::{VerificationReport, default_fixtures_root, verify_permanent_fixtures},
    obligations::{ObligationRegistry, PlanObligationIndex, evidence::*},
};
use serde_json::json;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        atomic::{AtomicU64, Ordering},
    },
};

const PO: &str = "PO-DET-8";
const SOURCE: &str = "registries/obligations.toml";
const INDEX: &str = "docs/delivery/_index.jsonl";
const CANDIDATE: &str = "1111111111111111111111111111111111111111";

fn fixtures() -> &'static VerificationReport {
    static REPORT: OnceLock<VerificationReport> = OnceLock::new();
    REPORT.get_or_init(|| verify_permanent_fixtures(&default_fixtures_root()).unwrap())
}

fn root() -> PathBuf {
    static N: AtomicU64 = AtomicU64::new(0);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "po-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    fs::create_dir(dir.join("registries")).unwrap();
    fs::create_dir_all(dir.join("docs/delivery/receipts/BD-0344")).unwrap();
    dir
}

fn input_hashes(dir: &Path) -> BTreeMap<PathBuf, String> {
    let mut files = BTreeMap::new();
    let mut dirs = vec![dir.to_owned()];
    while let Some(parent) = dirs.pop() {
        for entry in fs::read_dir(parent).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() {
                dirs.push(path);
            } else {
                assert!(entry.file_type().unwrap().is_file(), "{path:?}");
                files.insert(
                    path.strip_prefix(dir).unwrap().to_owned(),
                    hash(&fs::read(path).unwrap()),
                );
            }
        }
    }
    files
}

fn check(dir: &Path) -> EvidenceReport {
    let original = input_hashes(dir);
    let historical = historical(WEEK_ONE).unwrap();
    let plan = PlanObligationIndex {
        po_def: historical
            .entries()
            .iter()
            .map(|e| (e.row.id.to_string(), e.plan_line))
            .collect(),
        live_po_ids: historical
            .live_ids()
            .into_iter()
            .map(str::to_string)
            .collect(),
        denied_po_ids: historical
            .tombstone_ids()
            .into_iter()
            .map(str::to_string)
            .collect(),
        tombstoned_plan_pos: Default::default(),
        old_po_ids: Default::default(),
        tombstoned_po_ids: Default::default(),
    };
    let result = evaluate(dir, &plan, Some(fixtures()), Some(CANDIDATE.into()));
    assert_eq!(
        input_hashes(dir),
        original,
        "evaluation changed isolated inputs"
    );
    if result.valid() {
        for (path, digest) in original {
            assert_eq!(
                result.inputs.get(path.to_str().unwrap()),
                Some(&digest),
                "{path:?}"
            );
        }
    }
    result
}

fn hash(bytes: &[u8]) -> String {
    format!("sha256:{}", sha256_hex(bytes))
}

fn advance(receipts: &[String]) -> String {
    let (before, after) = WEEK_ONE.split_once("id = \"PO-DET-8\"").unwrap();
    let updated = after.replacen(
        "status = \"pending\"",
        &format!("status = \"evidenced\"\nreceipts = {}", json!(receipts)),
        1,
    );
    format!("{before}id = \"PO-DET-8\"{updated}")
}

fn write_fixture(plant: &str) -> PathBuf {
    let dir = root();
    let mut paths = vec![];
    let mut chain = String::new();
    let mut prev = format!("sha256:{}", "0".repeat(64));
    let mut index = |path: &str, bytes: &[u8], supersedes: Option<&String>| {
        let line = json!({"path":path,"sha256":hash(bytes),"prev":prev,"supersedes":supersedes,"filed_at":"2026-12-19T00:00:00Z"}).to_string();
        prev = hash(line.as_bytes());
        chain.push_str(&line);
        chain.push('\n');
    };
    let registry = historical(WEEK_ONE).unwrap();
    let row = &registry.get(PO).unwrap().row;
    let manifest: BTreeMap<_, _> = fixtures()
        .fixtures
        .iter()
        .filter(|f| row.fixtures.iter().any(|id| id.as_str() == f.id))
        .map(|f| (&f.id, &f.digest))
        .collect();
    let rules: toml::Value = toml::from_str(include_str!("../mutations/registry.toml")).unwrap();
    let registered = rules["mutant"].as_array().unwrap().len();
    for (arch, os) in [("x86_64", "linux"), ("aarch64", "macos")] {
        let lane = format!("{arch}-{os}");
        let defect = if arch == "x86_64" { plant } else { "" };
        let mut tests = vec![];
        let mut artifacts = vec![];
        let mut controls = vec![];
        let mut mutations = vec![];
        for (suite, feature, names, kills) in [
            (
                "amount_result",
                "mut-dr-13-midpoint",
                &[
                    "case13_control",
                    "case13_bounded_never_point",
                    "unpaired_bounded",
                    "paired_point",
                    "pairing_label_plants",
                    "sign_crossing",
                    "overflow_bound",
                    "unsupported_point_unresolved",
                    "constructor_checks",
                ][..],
                &["case13_bounded_never_point", "case13_control"][..],
            ),
            (
                "typed_eq",
                "mut-dr-14-units",
                &["case14_control", "case14_compile_fail"][..],
                &["case14_compile_fail"][..],
            ),
        ] {
            let mut names = names.to_vec();
            if defect == "extra-case" && suite == "amount_result" {
                names.push("unreviewed_case");
            }
            let mut list = String::new();
            let mut stdout = format!("running {} tests\n", names.len());
            if defect == "conflicting-case" {
                stdout.push_str(&format!("test {} ... FAILED\n", names[0]));
            }
            if defect == "extra-run" {
                stdout.push_str("running 0 tests\n");
            }
            for name in &names {
                tests.push(json!({"name":format!("{suite}::{name}"),"verdict":"pass"}));
                list.push_str(&format!("{name}: test\n"));
                stdout.push_str(&format!("test {name} ... ok\n"));
            }
            stdout.push_str(&format!("\ntest result: ok. {} passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n\n",names.len()));
            for (name, data) in [("list", list), ("stdout", stdout)] {
                let path = format!("{lane}-{suite}-{name}");
                fs::write(dir.join(&path), &data).unwrap();
                artifacts.push(json!({"role":format!("{name}:{suite}"),"path":path,"sha256":hash(data.as_bytes()),"exit_code":0}));
            }
            controls.push(json!({"test":suite,"package":"frr-core","ok":defect!="control","exit_code":0,"reason":null}));
            mutations.push(json!({"id":feature,"package":"frr-core","test":suite,"bead":"BD-0344","kills":kills,"failed":kills,
                "activation":if defect=="inactive"{0}else{1},"exit_code":101,"verdict":if defect=="survived"{"Survived"}else{"Killed"},"reason":null}));
        }
        let report=json!({"schema":"frr-mutation-report/1","commit":CANDIDATE,"host":{"arch":arch,"os":os},"baselines":controls,"mutants":mutations,
            "summary":{"registered":registered,"killed":2,"survived":0,"invalid_run":0}}).to_string();
        let file = format!("{lane}-mutations.json");
        fs::write(dir.join(&file), &report).unwrap();
        artifacts.push(
            json!({"role":"mutations","path":file,"sha256":hash(report.as_bytes()),"exit_code":0}),
        );
        let n = tests.len();
        let mut body = json!({"kind":"unit_tests","bead":"BD-0344","date":"2026-12-19","runner":null,"run_dir_digest":null,
            "lane":lane,"commit":CANDIDATE,"tests":tests,"artifacts":artifacts,"summary":{
                "profile":"debug","po":PO,"scope_sha256":scope_digest(row).unwrap(),"fixtures":manifest,
                "selected":n,"attempted":n,"passed":n,"failed":0,"skipped":0}});
        match defect {
            "wrong-po" => body["summary"]["po"] = json!("PO-DET-7"),
            "wrong-test" => body["tests"][0]["name"] = json!("typed_eq::other"),
            "zero" => body["summary"]["selected"] = json!(0),
            "skip" => body["tests"][0]["verdict"] = json!("skip"),
            "crash" => body["artifacts"][1]["exit_code"] = json!(101),
            "scope" => body["summary"]["scope_sha256"] = json!(hash(b"other")),
            "host" => body["lane"] = json!("aarch64-macos"),
            "revision" => body["commit"] = json!(REVISION),
            "fixture" => body["summary"]["fixtures"] = json!({}),
            _ => {}
        }
        let path = format!("docs/delivery/receipts/BD-0344/2026-12-19-{lane}.json");
        let bytes = serde_json::to_vec(&body).unwrap();
        index(&path, &bytes, None);
        if defect != "missing" {
            fs::write(
                dir.join(&path),
                if defect == "digest" {
                    b"{}".as_slice()
                } else {
                    &bytes
                },
            )
            .unwrap();
        }
        if defect == "superseded" {
            let replacement = "docs/delivery/receipts/BD-0344/2026-12-20-correction.json";
            fs::write(dir.join(replacement), &bytes).unwrap();
            index(replacement, &bytes, Some(&path));
        }
        paths.push(path);
    }
    fs::write(dir.join(INDEX), chain).unwrap();
    let mut live = advance(&paths);
    if plant == "guarantee" {
        let at = live.find("id = \"PO-DET-8\"").unwrap();
        live = format!(
            "{}{}",
            &live[..at],
            live[at..].replacen("guarantee = \"DeterministicEnclosure\"\n", "", 1)
        );
    }
    fs::write(dir.join(SOURCE), live).unwrap();
    dir
}

fn reject(plant: &str, reason: &str) {
    let result = check(&write_fixture(plant));
    eprintln!("{plant}: {:?}", result.errors);
    assert!(!result.valid());
    assert_eq!(result.substantiated, 0);
    assert!(
        result
            .errors
            .iter()
            .any(|e| e.contains(PO) && e.contains(reason)),
        "{:?}",
        result.errors
    );
}

#[test]
fn pending_still_means_pending() {
    let dir = root();
    fs::write(dir.join(SOURCE), WEEK_ONE).unwrap();
    fs::write(dir.join(INDEX), "").unwrap();
    let result = check(&dir);
    assert!(result.valid(), "{:?}", result.errors);
    assert_eq!(
        (result.total, result.pending, result.substantiated),
        (309, 309, 0)
    );
    let bad =
        advance(&["unresolved".into()]).replace("status = \"evidenced\"", "status = \"pending\"");
    assert!(ObligationRegistry::load_from_str(&bad).is_err());
    eprintln!("309 pending, 0 substantiated; contradictory pending receipt rejected");
}
#[test]
fn proof_needs_resolution() {
    reject("missing", "x86_64-linux.json");
    reject("wrong-po", "wrong PO");
    reject("wrong-test", "selection");
}
#[test]
fn proof_counts_coverage() {
    let dir = write_fixture("");
    let before = check(&dir);
    eprintln!(
        "isolated evidence fixture: {} pending, {} substantiated, {:?}",
        before.pending, before.substantiated, before.errors
    );
    assert!(before.valid(), "{:?}", before.errors);
    assert_eq!(
        (before.total, before.pending, before.substantiated),
        (309, 308, 1)
    );
    assert_eq!(before.results[PO], "substantiated");
    assert_eq!(check(&dir), before);
    assert!(historical(WEEK_ONE).unwrap().all_pending());
    for (plant, reason) in [
        ("zero", "counts"),
        ("skip", "outcomes"),
        ("crash", "exit"),
        ("control", "failed control"),
        ("survived", "mutant"),
        ("inactive", "mutant"),
    ] {
        reject(plant, reason);
    }
}

#[test]
fn proof_rejects_conflicting_case_streams() {
    let control = check(&write_fixture(""));
    assert!(control.valid(), "{:?}", control.errors);
    assert_eq!(control.results.len(), 309);
    for (id, outcome) in control.results {
        assert_eq!(
            outcome,
            if id == PO { "substantiated" } else { "pending" },
            "{id}"
        );
    }
    // Rehash the planted outputs and receipts. A digest mismatch cannot
    // accidentally satisfy any of these assertions.
    reject("conflicting-case", "incomplete run");
    reject("extra-run", "incomplete run");
    reject("extra-case", "reviewed PO-DET-8 inventory");
}
#[test]
fn historical_replay_is_pinned() {
    let changed = WEEK_ONE.replacen("owner = \"§32\"", "owner = \"§31\"", 1);
    assert_ne!(changed, WEEK_ONE);
    assert!(historical(&changed).is_err());
    assert!(historical(&advance(&["reference".into()])).is_err());
    let dir = root();
    fs::write(dir.join(SOURCE), changed).unwrap();
    fs::write(dir.join(INDEX), "").unwrap();
    let result = check(&dir);
    assert!(!result.valid());
    assert_eq!(result.invalid, 1);
    eprintln!("historical pin and live owner drift independently rejected");
}
#[test]
fn proof_scope_binding() {
    for (defect, expected) in [
        ("revision", "stale"),
        ("scope", "scope"),
        ("host", "host"),
        ("digest", "digest"),
        ("guarantee", "foundation"),
        ("superseded", "superseded"),
        ("fixture", "fixture"),
    ] {
        reject(defect, expected);
    }
}
#[test]
fn baseline_is_not_fallback() {
    assert!(historical(WEEK_ONE).is_ok());
    let result = check(&root());
    assert!(!result.valid());
    assert!(result.errors[0].contains(SOURCE));
    eprintln!("missing live registry: {:?}", result.errors);
}
