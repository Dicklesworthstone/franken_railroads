//! BDX-0048. Isolated CV-7 input fixtures exercise the same resolver as CI.
//! The two platform labels below are test data, never reference-lane results.
use frr_harness::{
    criteria::sha256_hex,
    fixtures::{VerificationReport, default_fixtures_root, verify_permanent_fixtures},
    obligations::{OBLIGATIONS_TOML, ObligationRegistry, PlanObligationIndex, evidence::*},
};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        atomic::{AtomicU64, Ordering},
    },
};

#[path = "../examples/obligation_evidence/rejections.rs"]
mod rejections;

#[path = "obligation_evidence/runtime.rs"]
mod runtime;

const PO: &str = "PO-DET-8";
const FORECAST: &str = "PO-EPI-13";
const ISSUANCE: &str = "PO-EPI-5";
const ACCESS: &str = "PO-EPI-10";
const GAUGE: [&str; 6] = [
    "PO-EPI-1", "PO-EPI-2", "PO-EPI-3", "PO-EPI-4", ISSUANCE, ACCESS,
];
const CASES: [&str; 9] = [
    "po_epi_13::case_16_as_of_replay",
    "po_epi_13::case_17_ineligible_information",
    "po_epi_13::case_18_dependency_closure",
    "po_epi_13::case_19_commit_stamps",
    "po_epi_13::case_20_durable_before_witness",
    "po_epi_13::case_21_slot_race",
    "po_epi_13::case_22_pairing",
    "po_epi_13::case_23_reporting_week",
    "po_epi_13::case_24_duplicate_resolution",
];
const MUTATIONS: [&str; 8] = [
    "mut-epi13-caller-stamp",
    "mut-epi13-pre-write-sample",
    "mut-epi13-borrow-reading",
    "mut-epi13-last-write-wins",
    "mut-epi13-pair-on-late-comparator",
    "mut-close-first-caller-wins",
    "mut-close-arrival-order",
    "mut-close-revision-extra-unit",
];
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
    fs::create_dir_all(dir.join("docs/delivery/receipts")).unwrap();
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

// Keep historical replay immutable. Carry only reviewed selectors into
// isolated fixtures, independently of future live receipt filings.
fn pending_registry() -> String {
    with_selectors(&CASES, &MUTATIONS)
}

fn with_selectors(tests: &[&str], mutations: &[&str]) -> String {
    static REVIEWED: OnceLock<String> = OnceLock::new();
    let base = REVIEWED.get_or_init(|| {
        let live = ObligationRegistry::load_from_str(OBLIGATIONS_TOML).unwrap();
        let mut base = WEEK_ONE.to_owned();
        for (i, id) in GAUGE.into_iter().enumerate() {
            let row = &live.get(id).unwrap().row;
            let previous = if i == 1 { r#"["twin-a-twin-b"]"# } else { "[]" };
            base = base.replacen(
                &format!(
                    "tests = [\"{id}\"]\nmutations = [\"mut-po-epi-{}\"]\nfixtures = {previous}",
                    id.strip_prefix("PO-EPI-").unwrap()
                ),
                &format!(
                    "tests = {}\nmutations = {}\nfixtures = {}",
                    json!(row.tests),
                    json!(row.mutations),
                    json!(row.fixtures)
                ),
                1,
            );
        }
        for po in runtime::IDS {
            let row = &live.get(po).unwrap().row;
            let number = po.strip_prefix("PO-RT-").unwrap();
            base = base.replacen(
                &format!("tests = [\"{po}\"]\nmutations = [\"mut-po-rt-{number}\"]"),
                &format!(
                    "tests = {}\nmutations = {}",
                    json!(row.tests),
                    json!(row.mutations)
                ),
                1,
            );
        }
        base
    });
    base.replacen(
        "tests = [\"T-YC-8\"]\nmutations = [\"mut-po-epi-13\"]",
        &format!("tests = {}\nmutations = {}", json!(tests), json!(mutations)),
        1,
    )
}

fn advance(input: &str, po: &str, receipts: &[String]) -> String {
    let id = format!("id = \"{po}\"");
    let (before, after) = input.split_once(&id).unwrap();
    let updated = after.replacen(
        "status = \"pending\"",
        &format!("status = \"evidenced\"\nreceipts = {}", json!(receipts)),
        1,
    );
    format!("{before}{id}{updated}")
}

fn write_fixture(plant: &str) -> PathBuf {
    write_cases(PO, plant)
}

// Isolated libtest transcripts for the two independent access-path
// replays. Changing their contents also changes the artifact and index hashes.
fn case9_artifacts(
    dir: &Path,
    lane: &str,
    names: &BTreeSet<&str>,
    defect: &str,
    artifacts: &mut Vec<serde_json::Value>,
) {
    const CASE: &str = "train_speed_and_withheld_hours";
    assert_eq!(names.len(), 23);
    for (index, id) in [
        "mut-reduce-mean-of-ratios",
        "mut-reduce-time-weighted-harmonic",
    ]
    .into_iter()
    .enumerate()
    {
        if (index == 0 && defect == "no-mean") || (index == 1 && defect == "no-harmonic") {
            continue;
        }
        let mut text = String::from("running 23 tests\n");
        for name in names {
            let failure = if defect == "different-failure" {
                "stale_caller_context"
            } else {
                CASE
            };
            let verdict = if *name == failure { "FAILED" } else { "ok" };
            text.push_str(&format!("test {name} ... {verdict}\n"));
        }
        if defect == "duplicate-case9" {
            text.push_str(&format!("test {CASE} ... FAILED\n"));
        }
        let section = if defect == "marker-outside" {
            "stale_caller_context"
        } else {
            CASE
        };
        text.push_str(&format!("\nfailures:\n\n---- {section} stdout ----\n"));
        if defect == "other-test-marker" {
            text.push_str("\n---- a_different_test stdout ----\n");
        }
        if defect != "inactive-case9" {
            let suffix = if defect == "wrong-activation" {
                "-other"
            } else {
                ""
            };
            text.push_str(&format!("MUTANT_ACTIVATED: {id}{suffix} (fixture)\n"));
        }
        text.push_str(&format!("\nfailures:\n    {CASE}\n\ntest result: FAILED. 22 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n"));
        if defect == "unrelated-failure" {
            text = text.replace("22 passed; 1 failed", "21 passed; 2 failed");
        }
        let path = format!("case9-{lane}-{id}");
        let code = if defect == "green-exit" { 0 } else { 101 };
        fs::write(dir.join(&path), &text).unwrap();
        artifacts.push(json!({"role":format!("case9:{id}"), "path":path, "sha256":hash(text.as_bytes()), "exit_code":code}));
    }
}

fn write_cases(po: &str, plant: &str) -> PathBuf {
    let dir = root();
    let forecast = po == FORECAST;
    let gauge = GAUGE.contains(&po);
    let package = if forecast || gauge {
        "frr-claim"
    } else {
        "frr-core"
    };
    let mut paths = vec![];
    let mut chain = String::new();
    let mut prev = format!("sha256:{}", "0".repeat(64));
    let mut index = |path: &str, bytes: &[u8], supersedes: Option<&String>| {
        let line = json!({"path":path,"sha256":hash(bytes),"prev":prev,"supersedes":supersedes,"filed_at":"2026-12-19T00:00:00Z"}).to_string();
        prev = hash(line.as_bytes());
        chain.push_str(&line);
        chain.push('\n');
    };
    let pending = pending_registry();
    let registry = ObligationRegistry::load_from_str(&pending).unwrap();
    let row = &registry.get(po).unwrap().row;
    let manifest: BTreeMap<_, _> = fixtures()
        .fixtures
        .iter()
        .filter(|f| row.fixtures.iter().any(|id| id.as_str() == f.id))
        .map(|f| (&f.id, &f.digest))
        .collect();
    let rules: toml::Value = toml::from_str(include_str!("../mutations/registry.toml")).unwrap();
    let registered = rules["mutant"].as_array().unwrap().len();
    let hosts = [("x86_64", "linux"), ("aarch64", "macos")];
    for ((arch, os), &component) in hosts.into_iter().flat_map(|host| {
        runtime::producers(po)
            .iter()
            .map(move |producer| (host, producer))
    }) {
        let rt = !component.is_empty();
        if (plant == "missing-slice" && component == "BD-0080")
            || (plant == "missing-drain" && component == "BD-0046.3")
            || (plant == "one-slice-host" && component == "BD-0080" && os == "macos")
        {
            continue;
        }
        let lane = format!("{arch}-{os}");
        let defect = if arch == "x86_64" { plant } else { "" };
        let bead = match (forecast, defect) {
            (true, "wrong-producer") => "BD-0022.1",
            (true, _) => "BD-0023.3",
            (false, "wrong-producer") if gauge => "BD-0023.3",
            (false, _) if po == ISSUANCE => "BD-0023.1",
            (false, _) if po == ACCESS => "BD-0023.2",
            (false, _) if gauge => "BD-0070",
            (_, "wrong-producer") if rt => "BD-0046",
            _ if rt => component,
            _ => "BD-0344",
        };
        fs::create_dir_all(dir.join("docs/delivery/receipts").join(bead)).unwrap();
        let mut tests = vec![];
        let mut artifacts = vec![];
        let mut controls = vec![];
        let mut mutations = vec![];
        let mut suites: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for id in &row.mutations {
            let rule = rules["mutant"]
                .as_array()
                .unwrap()
                .iter()
                .find(|rule| rule["id"].as_str() == Some(id.as_str()))
                .unwrap();
            let source = rule["bead"].as_str().unwrap();
            if rt && source != component {
                continue;
            }
            let package = if rt {
                rule["package"].as_str().unwrap()
            } else {
                package
            };
            let suite = rule["test"].as_str().unwrap();
            // Corrupt only case 13 in the DR replay. Case 14 stays a control.
            let defect = if po == PO && id.as_str() != "mut-dr-13-midpoint" {
                ""
            } else {
                defect
            };
            let owner = match (defect, suite) {
                ("swap-producer", "reduce") => "BD-0023.2",
                ("swap-producer", "forecast_admit") => "BD-0022.2",
                ("swap-producer", "lib:forecast::close::tests") => "BD-0022.1",
                ("swap-producer", "lib:sweep::tests") => "BD-0046.3",
                _ => source,
            };
            let kills = rule["kills"].as_array().unwrap();
            let names = suites.entry(suite).or_default();
            if names.is_empty() {
                controls.push(json!({"test":suite,"package":package,"ok":defect!="control","exit_code":0,"reason":null}));
            }
            if !forecast && !gauge && !rt {
                let expected = match id.as_str() {
                    "mut-dr-13-midpoint" => json!(["case13_bounded_never_point", "case13_control"]),
                    "mut-dr-14-units" => json!(["case14_compile_fail"]),
                    other => panic!("unreviewed PO-DET-8 mutant {other}"),
                };
                assert_eq!(json!(kills), expected);
            }
            names.extend(kills.iter().map(|k| k.as_str().unwrap()));
            mutations.push(json!({"id":id,"package":package,"test":suite,"bead":owner,"kills":kills,"failed":kills,
                "activation":if defect=="inactive"{0}else{1},"exit_code":101,"verdict":if defect=="survived"{"Survived"}else{"Killed"},"reason":null}));
            if defect == "swapped" {
                mutations.last_mut().unwrap()["failed"] = json!(["case14_compile_fail"]);
            }
        }
        if rt {
            // Lib filters identify mutation baselines. The acceptance
            // artifacts themselves come from the whole test binaries.
            suites = runtime::captures(row, defect);
            match defect {
                "missing-mutant" => {
                    mutations.pop().unwrap();
                }
                "wrong-package" => mutations.last_mut().unwrap()["package"] = json!("frr-bench"),
                "missing-baseline" => {
                    controls.pop().unwrap();
                }
                _ => {}
            }
        } else if forecast {
            if defect != "missing-target" {
                let names = suites.entry("po_epi_13").or_default();
                names.extend(CASES.map(|t| t.strip_prefix("po_epi_13::").unwrap()));
                if matches!(defect, "drop-case" | "substitute") {
                    assert!(names.remove("case_17_ineligible_information"));
                }
                if matches!(defect, "extra-case" | "substitute") {
                    names.insert("unreviewed_case");
                }
            }
            if defect == "missing-baseline" {
                controls.pop().unwrap();
            }
            if defect == "missing-mutant" {
                mutations.pop().unwrap();
            }
            if defect == "wrong-kill" {
                mutations[0]["failed"] = json!(["slot_conflict"]);
            }
        } else if gauge {
            assert_eq!(suites.len(), 1 + usize::from(po == ACCESS));
            for (&suite, names) in &mut suites {
                let labels: BTreeSet<_> = row
                    .tests
                    .iter()
                    .filter_map(|key| key.as_str().split_once("::"))
                    .filter_map(|(bin, name)| (bin == suite).then_some(name))
                    .collect();
                assert!(names.is_subset(&labels), "{suite}");
                names.extend(labels);
            }
            // Substitute consistently in every transcript so the exact
            // selector check, not a disagreement between runs, must catch it.
            if defect == "substitute" {
                let names = suites.values_mut().next().unwrap();
                names.pop_first().unwrap();
                names.insert("unreviewed_case");
            }
            if po == ACCESS {
                case9_artifacts(&dir, &lane, &suites["po_epi_10"], defect, &mut artifacts);
                if defect == "drop-reducer" {
                    suites.get_mut("reduce").unwrap().pop_first().unwrap();
                }
                if defect == "missing-reducer-control" {
                    controls.retain(|c| c["test"] != "reduce");
                }
            }
            let names = suites.values_mut().next().unwrap();
            if matches!(defect, "drop-case" | "different-rosters") {
                names.pop_first().unwrap();
            }
            if matches!(defect, "extra-case" | "different-rosters") {
                names.insert("unreviewed_case");
            }
            if defect == "missing-mutant" {
                mutations.pop().unwrap();
            }
            if defect == "wrong-kill" {
                mutations[0]["failed"] = json!(["another_case"]);
            }
        } else {
            let names = suites.get_mut("amount_result").unwrap();
            names.extend([
                "case13_control",
                "case13_bounded_never_point",
                "unpaired_bounded",
                "paired_point",
                "pairing_label_plants",
                "sign_crossing",
                "overflow_bound",
                "unsupported_point_unresolved",
                "constructor_checks",
            ]);
            if defect == "extra-case" {
                names.insert("unreviewed_case");
            }
            suites
                .get_mut("typed_eq")
                .unwrap()
                .extend(["case14_control", "case14_compile_fail"]);
        }
        for (suite, names) in suites {
            let mut list = String::new();
            let plural = if names.len() == 1 { "" } else { "s" };
            let mut stdout = format!("running {} test{plural}\n", names.len());
            if defect == "conflicting-case" {
                stdout.push_str(&format!("test {} ... FAILED\n", names.first().unwrap()));
            }
            if defect == "duplicate-pass" {
                stdout.push_str(&format!("test {} ... ok\n", names.first().unwrap()));
            }
            if defect == "extra-summary" {
                stdout.push_str("test result: FAILED. 0 passed; 1 failed;\n");
            }
            if defect == "extra-run" {
                stdout.push_str("running 0 tests\n");
            }
            for name in &names {
                tests.push(json!({"name":format!("{suite}::{name}"),"verdict":"pass"}));
                list.push_str(&format!("{name}: test\n"));
                let result = if defect == "edited-output"
                    && suite == "typed_eq"
                    && *name == "case14_control"
                {
                    "FAILED"
                } else {
                    "ok"
                };
                stdout.push_str(&format!("test {name} ... {result}\n"));
            }
            stdout.push_str(&format!("\ntest result: ok. {} passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n\n",names.len()));
            for (name, data) in [("list", list), ("stdout", stdout)] {
                let path = format!("{bead}-{lane}-{}-{name}", suite.replace('/', "-"));
                fs::write(dir.join(&path), &data).unwrap();
                artifacts.push(json!({"role":format!("{name}:{suite}"),"path":path,"sha256":hash(data.as_bytes()),"exit_code":0}));
            }
        }
        let report=json!({"schema":"frr-mutation-report/1","commit":CANDIDATE,"host":{"arch":arch,"os":os},"baselines":controls,"mutants":mutations,
            "summary":{"registered":registered,"killed":mutations.len(),"survived":0,"invalid_run":0}}).to_string();
        let file = format!("{bead}-{lane}-mutations.json");
        fs::write(dir.join(&file), &report).unwrap();
        artifacts.push(
            json!({"role":"mutations","path":file,"sha256":hash(report.as_bytes()),"exit_code":0}),
        );
        let n = tests.len();
        let mut body = json!({"kind":"unit_tests","bead":bead,"date":"2026-12-19","runner":null,"run_dir_digest":null,
            "lane":lane,"commit":CANDIDATE,"tests":tests,"artifacts":artifacts,"summary":{
                "profile":"debug","po":po,"scope_sha256":scope_digest(row).unwrap(),"fixtures":manifest,
                "selected":n,"attempted":n,"passed":n,"failed":0,"skipped":0}});
        match defect {
            "wrong-po" => body["summary"]["po"] = json!("PO-DET-7"),
            "wrong-test" => body["tests"][0]["name"] = json!("typed_eq::other"),
            "miscount" => body["summary"]["attempted"] = json!(n - 1),
            "zero" => body["summary"]["selected"] = json!(0),
            "skip" => body["tests"][0]["verdict"] = json!("skip"),
            "crash" => body["artifacts"][1]["exit_code"] = json!(101),
            "scope" => body["summary"]["scope_sha256"] = json!(hash(b"other")),
            "host" => body["lane"] = json!("aarch64-macos"),
            "revision" => body["commit"] = json!(REVISION),
            "fixture" => body["summary"]["fixtures"] = json!({}),
            _ => {}
        }
        let path = format!("docs/delivery/receipts/{bead}/2026-12-19-{lane}.json");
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
    let mut live = advance(&pending, po, &paths);
    if plant == "second" {
        live = advance(&live, "PO-DET-7", &paths);
    }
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
    fs::write(dir.join(SOURCE), pending_registry()).unwrap();
    fs::write(dir.join(INDEX), "").unwrap();
    let result = check(&dir);
    assert!(result.valid(), "{:?}", result.errors);
    assert_eq!(
        (result.total, result.pending, result.substantiated),
        (309, 309, 0)
    );
    let bad = advance(&pending_registry(), PO, &["unresolved".into()])
        .replace("status = \"evidenced\"", "status = \"pending\"");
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
fn replay_rejects_each_plant_for_its_exact_cause() {
    let control = check(&write_fixture(""));
    assert!(control.valid(), "{:?}", control.errors);
    assert_eq!(control.results[PO], "substantiated");
    let path = "docs/delivery/receipts/BD-0344/2026-12-19-x86_64-linux.json";
    for (plant, cause) in rejections::REJECTIONS {
        let result = check(&write_fixture(plant));
        let target = if plant == "second" { "PO-DET-7" } else { PO };
        let mut expected = control.results.clone();
        expected.insert(target.into(), format!("{path}: {cause}"));
        assert!(!result.valid(), "{plant} survived");
        assert_eq!((result.invalid, result.stale), (1, 0), "{plant}");
        assert_eq!(
            result.errors,
            [format!("{target}: {path}: {cause}")],
            "{plant}"
        );
        assert_eq!(
            result.results, expected,
            "{plant} changed unrelated verdicts"
        );
        eprintln!("{plant} rejected by {}", result.errors[0]);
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
    reject("duplicate-pass", "incomplete run");
    reject("extra-summary", "incomplete run");
    reject("extra-case", "reviewed PO-DET-8 inventory");
}
#[test]
fn historical_replay_is_pinned() {
    let changed = WEEK_ONE.replacen("owner = \"§32\"", "owner = \"§31\"", 1);
    assert_ne!(changed, WEEK_ONE);
    assert!(historical(&changed).is_err());
    assert!(historical(&advance(WEEK_ONE, PO, &["reference".into()])).is_err());
    let dir = root();
    let drift = pending_registry().replacen("owner = \"§32\"", "owner = \"§31\"", 1);
    fs::write(dir.join(SOURCE), drift).unwrap();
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

#[test]
fn forecast_migration_pins_the_reviewed_scope() {
    let baseline = historical(WEEK_ONE).unwrap();
    let old = baseline.get(FORECAST).unwrap();
    assert_eq!(json!(old.row.tests), json!(["T-YC-8"]));
    assert_eq!(json!(old.row.mutations), json!(["mut-po-epi-13"]));
    let pending = pending_registry();
    let reviewed = ObligationRegistry::load_from_str(&pending).unwrap();
    let expected = reviewed.get(FORECAST).unwrap();
    let live = ObligationRegistry::load_from_str(OBLIGATIONS_TOML).unwrap();
    let current = live.get(FORECAST).unwrap();
    assert_eq!(current.plan_line, old.plan_line);
    assert_eq!(current.row, expected.row);
    assert!(historical(&pending).is_err());
    eprintln!(
        "reviewed 9 cases and 8 mutations, scope {}",
        scope_digest(&current.row).unwrap()
    );

    // Only the historical reader may still use the pre-migration row.
    let mut reordered = MUTATIONS;
    reordered.swap(0, 4);
    for (plant, source) in [
        ("rollback", with_selectors(&["T-YC-8"], &["mut-po-epi-13"])),
        ("drop-case", with_selectors(&CASES[1..], &MUTATIONS)),
        ("drop-mutant", with_selectors(&CASES, &MUTATIONS[1..])),
        ("reordered", with_selectors(&CASES, &reordered)),
        (
            "unreviewed",
            pending.replacen(CASES[8], "po_epi_13::other", 1),
        ),
        (
            "owner",
            pending.replace(
                "id = \"PO-EPI-13\"\nplan_line = 2429\nowner = \"§10\"",
                "id = \"PO-EPI-13\"\nplan_line = 2429\nowner = \"§11\"",
            ),
        ),
    ] {
        let dir = root();
        fs::write(dir.join(SOURCE), source).unwrap();
        fs::write(dir.join(INDEX), "").unwrap();
        let report = check(&dir);
        eprintln!("{plant}: {:?}", report.errors);
        assert!(!report.valid(), "{plant}");
        assert_eq!(report.invalid, 1, "{plant}");
        assert!(report.results[FORECAST].contains("foundation"), "{plant}");
    }
}

#[test]
fn forecast_evidence_requires_both_producers_and_all_cases() {
    let dir = write_cases(FORECAST, "");
    let control = check(&dir);
    assert!(control.valid(), "{:?}", control.errors);
    assert_eq!(
        (control.total, control.pending, control.substantiated),
        (309, 308, 1)
    );
    assert_eq!(control.results[FORECAST], "substantiated");
    assert_eq!(control, check(&dir));
    // The artifact bytes, index chain, scope and counts are recomputed in
    // each fixture so an unrelated hash mismatch cannot reject the plant.
    for (plant, reason) in [
        ("wrong-producer", "receipt producer"),
        ("swap-producer", "mutant mut-epi13-caller-stamp"),
        ("missing-baseline", "missing baseline"),
        ("missing-mutant", "unexecuted mut-close-revision-extra-unit"),
        ("wrong-kill", "mutant mut-epi13-caller-stamp"),
        ("inactive", "mutant mut-epi13-caller-stamp"),
        ("control", "failed control"),
        ("missing-target", "artifact roster"),
        ("drop-case", "incomplete run for po_epi_13"),
        ("extra-case", "incomplete run for po_epi_13"),
        (
            "substitute",
            "missing executable selector for po_epi_13::case_17",
        ),
        ("host", "host"),
        ("revision", "stale"),
        ("scope", "wrong PO or scope"),
    ] {
        let report = check(&write_cases(FORECAST, plant));
        eprintln!("{plant}: {:?}", report.errors);
        assert!(!report.valid(), "{plant}");
        assert_eq!(report.substantiated, 0, "{plant}");
        assert!(
            report.results[FORECAST].contains(reason),
            "{plant}: {:?}",
            report.errors
        );
    }
}

#[test]
fn gauge_migration_preserves_history_and_rejects_drift() {
    let old = historical(WEEK_ONE).unwrap();
    let live = ObligationRegistry::load_from_str(OBLIGATIONS_TOML).unwrap();
    let valid = pending_registry();
    let template = ObligationRegistry::load_from_str(&valid).unwrap();
    let mut all = 0;
    for (i, id) in GAUGE.into_iter().enumerate() {
        let baseline = old.get(id).unwrap();
        let current = live.get(id).unwrap();
        let row = &current.row;
        assert_eq!(json!(baseline.row.tests), json!([id]));
        assert_eq!(
            json!(baseline.row.mutations),
            json!([format!("mut-{}", id.to_ascii_lowercase())])
        );
        assert_eq!(current.plan_line, baseline.plan_line);
        assert_eq!(row, &template.get(id).unwrap().row);
        let (cases, mutants) = [(14, 2), (12, 6), (13, 2), (15, 3), (31, 16), (32, 9)][i];
        assert_eq!((row.tests.len(), row.mutations.len()), (cases, mutants));
        all += cases;
        let expected = match id {
            ISSUANCE | ACCESS => json!([]),
            "PO-EPI-2" => json!(["twin-a-twin-b", "gauge"]),
            _ => json!(["gauge"]),
        };
        assert_eq!(json!(row.fixtures), expected);
        let (prefix, rest) = valid.split_once(&format!("id = \"{id}\"")).unwrap();
        let selectors = json!(row.tests);
        let mutations = json!(row.mutations);
        let mut drift = vec![
            (selectors.to_string(), json!([id]).to_string()),
            (
                mutations.to_string(),
                json!(&row.mutations[1..]).to_string(),
            ),
            (
                format!("owner = \"{}\"", row.owner),
                "owner = \"§11\"".into(),
            ),
        ];
        if row.fixtures != baseline.row.fixtures {
            drift.push((
                expected.to_string(),
                json!(baseline.row.fixtures).to_string(),
            ));
        } else {
            drift.push(("fixtures = []".into(), "fixtures = [\"gauge\"]".into()));
        }
        for (from, to) in drift {
            let changed = rest.replacen(&from, &to, 1);
            assert_ne!(rest, changed, "{id} {from}");
            let dir = root();
            fs::write(dir.join(SOURCE), format!("{prefix}id = \"{id}\"{changed}")).unwrap();
            fs::write(dir.join(INDEX), "").unwrap();
            let result = check(&dir);
            assert_eq!(result.invalid, 1, "{id} {from} {:?}", result.errors);
            assert!(result.results[id].contains("foundation"));
        }
        eprintln!(
            "{id} {cases} {mutants} mutations: {}",
            scope_digest(row).unwrap()
        );
    }
    assert_eq!(all, 54 + 31 + 23 + 9);
}

#[test]
fn gauge_receipts_require_both_lanes_and_exact_controls() {
    for po in GAUGE {
        let control = check(&write_cases(po, ""));
        assert!(control.valid(), "{po} {:?}", control.errors);
        assert_eq!(control.results[po], "substantiated");
        assert_eq!((control.pending, control.substantiated), (308, 1));
        eprintln!("isolated {po} two-lane fixture accepted");
    }
    for (plant, reason) in [
        ("wrong-producer", "receipt producer"),
        ("host", "host"),
        ("inactive", "mutant"),
        ("wrong-kill", "mutant"),
        ("fixture", "fixture set"),
        ("missing-mutant", "unexecuted"),
        ("drop-case", "incomplete run"),
        ("extra-case", "incomplete run"),
        ("substitute", "missing executable selector"),
        ("revision", "stale"),
    ] {
        let result = check(&write_cases(GAUGE[1], plant));
        eprintln!("{plant} {:?}", result.errors);
        assert_eq!(result.substantiated, 0);
        assert!(
            result.results[GAUGE[1]].contains(reason),
            "{plant} {:?}",
            result.errors
        );
    }
}

#[test]
fn issuance_and_access_pins_are_exact_and_keep_reducer_ownership() {
    let live = ObligationRegistry::load_from_str(OBLIGATIONS_TOML).unwrap();
    for (po, expected, mutants, digest) in [
        (
            ISSUANCE,
            [31, 0, 0],
            16,
            "sha256:e6a9bf43027c205fcd6f982c84cdf745b3172a09509c978420e2bee61142fd1a",
        ),
        (
            ACCESS,
            [0, 23, 9],
            9,
            "sha256:d6d0ad04ff88ed81bbd64eda792a5688b4c95aad808ce6616354d6f655425c07",
        ),
    ] {
        let row = &live.get(po).unwrap().row;
        assert_eq!(scope_digest(row).unwrap(), digest);
        let groups = ["po_epi_05::", "po_epi_10::", "reduce::"].map(|p| {
            row.tests
                .iter()
                .filter(|t| t.as_str().starts_with(p))
                .count()
        });
        assert_eq!(groups, expected);
        assert_eq!(row.mutations.len(), mutants);
        for (defect, reason) in [
            ("wrong-producer", "receipt producer"),
            ("host", "host"),
            ("inactive", "mutant"),
            ("wrong-kill", "mutant"),
            ("missing-mutant", "unexecuted"),
            ("drop-case", "incomplete run"),
            ("extra-case", "incomplete run"),
            ("substitute", "missing executable selector"),
        ] {
            let result = check(&write_cases(po, defect));
            eprintln!("{po} {defect}: {:?}", result.errors);
            assert_eq!(result.substantiated, 0);
            assert!(
                result.results[po].contains(reason),
                "{po} {defect} {:?}",
                result.errors
            );
        }
    }
}

#[test]
fn both_reducer_kills_must_repeat_against_access_case_9() {
    let row = check(&write_cases(ACCESS, ""));
    assert!(row.valid(), "{:?}", row.errors);
    assert_eq!(row.substantiated, 1);
    for (plant, reason) in [
        ("swap-producer", "mutant mut-reduce"),
        ("missing-reducer-control", "missing baseline"),
        ("drop-reducer", "incomplete run for reduce"),
        ("no-mean", "artifact roster"),
        ("no-harmonic", "artifact roster"),
        ("inactive-case9", "case 9"),
        ("wrong-activation", "case 9"),
        ("marker-outside", "case 9"),
        ("other-test-marker", "case 9"),
        ("different-rosters", "case 9"),
        ("green-exit", "exit"),
        ("duplicate-case9", "case 9"),
        ("different-failure", "case 9"),
        ("unrelated-failure", "case 9"),
    ] {
        let result = check(&write_cases(ACCESS, plant));
        eprintln!("case 9 {plant}: {:?}", result.errors);
        assert_eq!(result.substantiated, 0);
        assert!(
            result.results[ACCESS].contains(reason),
            "{plant}: {:?}",
            result.errors
        );
    }
}
