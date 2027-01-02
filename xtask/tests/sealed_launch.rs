//! BD-0330. The raw observations are preserved from the hosted producer
//! run at fc093599. Envelopes, reviewer and use below are scratch fixtures.
//! Every decision comes from the real issuer, ledger and exit evaluator.
mod common;

use common::{file, fixture, put, read, repo_root, rules, run};
use frr_core::Digest;
use frr_harness::exit::{ExitVerdict, evaluate_milestone};
use serde_json::{Value as Json, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};
use xtask::ledger;

const GATE: &str = "GATE-GEN-SEAL";
const KEY: &str = "registries/gate_keys/GATE-GEN-SEAL.toml";
const RECORD: &str = "docs/delivery/gates/GATE-GEN-SEAL/2026-12-30-generated.md";
const USE: &str = "docs/delivery/uses/M1-exit/GATE-GEN-SEAL.md";
const CITE: &str = "fc0935991b039152d471600e7174191eb62bc66d";
const MINI: &str = "gen:shortline-mini/v1";
const CARDS: [(&str, &str); 3] = [
    ("shortline", "shortline_layout"),
    ("shortline-mini", "mini_layout"),
    ("hump-fixture", "hump_fixture"),
];

fn content(path: &Path) -> Json {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn gather(root: &str, dest: &mut Vec<String>) {
    for entry in fs::read_dir(repo_root().join(root)).unwrap() {
        let entry = entry.unwrap();
        let rel = format!("{root}/{}", entry.file_name().to_str().unwrap());
        if entry.file_type().unwrap().is_dir() {
            gather(&rel, dest);
        } else {
            dest.push(rel);
        }
    }
}

fn sha(data: &[u8]) -> String {
    format!("sha256:{}", ledger::sha256_hex(data))
}

// Make a consistent negative: even a fresh hash over the altered bytes
// cannot replace a plant that actually escaped.
fn disarm(dir: &Path, root: &str) {
    let sub = format!("{root}/gen_isolation_generated/plant-leak_passes");
    let leak = format!("{sub}/report_leak.json");
    let mut event = content(&dir.join(&leak));
    event["trial"]["delivered"] = json!(0);
    put(dir, &leak, &event.to_string());
    let checked = format!("{sub}/validate_log.json");
    let mut validation = content(&dir.join(&checked));
    let row = &mut validation["records"][2];
    row["digest"] = json!(sha(event.to_string().as_bytes()));
    row["trial"] = event["trial"].clone();
    let log: String = validation["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| format!("{v}\n"))
        .collect();
    put(dir, &checked, &validation.to_string());
    put(dir, &format!("{sub}/log.jsonl"), &log);
}

struct Ledger {
    dir: PathBuf,
    links: Vec<String>,
}
impl Ledger {
    fn new(plant: bool) -> Self {
        Self::with_observations(|bead, dir, root| {
            if plant && bead == "BD-0329" {
                disarm(dir, root);
            }
        })
    }
    fn with_observations(edit: impl Fn(&str, &Path, &str)) -> Self {
        Self::with_evidence(edit, |_, _| {})
    }
    fn with_evidence(edit: impl Fn(&str, &Path, &str), envelope: impl Fn(&str, &mut Json)) -> Self {
        let dir = fixture("generated-seal");
        put(&dir, KEY, &read(KEY));
        fs::create_dir_all(dir.join(RECORD).parent().unwrap()).unwrap();
        let mut links = Vec::new();
        for bead in ["BD-0082", "BD-0329", "BD-0083"] {
            let root = format!("docs/evidence/{bead}/2026-12-29");
            let suite = format!("{root}/tests-52467542475.txt");
            let tests: Vec<_> = read(&suite)
                .lines()
                .filter_map(|line| {
                    let name = line.strip_prefix("test ")?.strip_suffix(" ... ok")?;
                    Some(json!({"name":name,"verdict":"pass"}))
                })
                .collect();
            let mut sources = Vec::new();
            gather(&root, &mut sources);
            sources.sort();
            for path in &sources {
                put(&dir, path, &read(path));
            }
            edit(bead, &dir, &root);
            let mut issue = |name: &str, mut r: Json, files: Vec<String>| {
                let path = format!("docs/delivery/receipts/{bead}/2026-12-29-{name}.json");
                let artifacts: Vec<_> = files
                    .iter()
                    .map(|f| json!({"path":f,"sha256":sha(&fs::read(dir.join(f)).unwrap())}))
                    .collect();
                r["bead"] = json!(bead);
                r["date"] = json!("2026-12-29");
                r["commit"] = json!(CITE);
                r["lane"] = json!("test-fixture");
                r["tests"] = json!(tests);
                r["artifacts"] = json!(artifacts);
                envelope(bead, &mut r);
                file(&dir, &path, &r.to_string());
                links.push(path);
            };
            if bead == "BD-0082" {
                for (id, report) in CARDS {
                    let path = format!("crates/frr-gen/cards/{id}-v1.toml");
                    put(&dir, &path, &read(&path));
                    let report = sources
                        .iter()
                        .find(|p| p.ends_with(&format!("/{report}.json")))
                        .unwrap();
                    let v = content(&dir.join(report));
                    issue(
                        id,
                        json!({"kind":"digest","card":v["card"],"seed":v["seed"],
                        "world_card_digest":v["world_card_digest"],"world_digest":v["world_digest"],
                        "runner":null,"run_dir_digest":null,"summary":null}),
                        vec![path, report.clone(), suite.clone()],
                    );
                }
            } else {
                let path = sources
                    .iter()
                    .find(|p| p.ends_with("/validate_log.json") && !p.contains("/plant-"))
                    .unwrap();
                let control = content(&dir.join(path));
                let summary = control["records"].as_array().unwrap().last().unwrap();
                let log =
                    |p: &str| sha(&fs::read(dir.join(p).with_file_name("log.jsonl")).unwrap());
                let plants: Vec<_> = sources
                    .iter()
                    .filter(|p| p.ends_with("/validate_log.json") && p.contains("/plant-"))
                    .map(|p| {
                        let v = content(&dir.join(p));
                        let last = v["records"].as_array().unwrap().last().unwrap();
                        json!({"plant":v["plan_plant"],"exit_code":v["exit_code"],
                               "first_failing":last["first_failing"],"run_dir_digest":log(p)})
                    })
                    .collect();
                issue(
                    "generated",
                    json!({"kind":"e2e","runner":"e2e/lib/runner.sh",
                    "run_dir_digest":log(path),"summary":summary,
                    "script_exit":control["exit_code"],"negative_controls":plants}),
                    sources,
                );
            }
        }
        Self { dir, links }
    }

    fn cli(&self, verb: &str, args: &[&str], code: i32) -> Json {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let report = self.dir.join(format!(
            "observation-{}.json",
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .current_dir(&self.dir)
            .arg(verb)
            .args(args)
            .arg("--report")
            .arg(&report)
            .output()
            .unwrap();
        eprintln!("{verb} {args:?}: {output:?}");
        assert_eq!(output.status.code(), Some(code));
        let v = content(&report);
        eprintln!(
            "verdict {} reason {} invalid {}",
            v["verdict"], v["reason"], v["invalid_evidence"]
        );
        v
    }
    fn decide(&self, extra: &[&str], code: i32) -> Json {
        let mut args = vec![GATE, "--key", "generated", "--receipts"];
        args.extend(self.links.iter().map(String::as_str));
        args.extend(extra);
        self.cli("gate-record", &args, code)
    }
    fn write(&self) -> Json {
        let r = self.decide(&["--write", RECORD, "--reviewer", "fixture-reviewer"], 0);
        ledger::append_index(
            &self.dir,
            &self.dir.join(RECORD),
            None,
            "2026-12-30T00:00:00Z",
        )
        .unwrap();
        r
    }
    fn header(&self) -> Json {
        json!(ledger::front_matter(&fs::read_to_string(self.dir.join(RECORD)).unwrap()).unwrap())
    }
    fn register(&self) {
        let spec = self.header();
        let text = format!(
            r#"+++
consumer = "M1-exit"
gate = "GATE-GEN-SEAL"
spec_revision = "{}"
trigger = "Before opening M1 generated worlds, test fixture"
required_keys = ["generated"]
rule = "all-of"
permitted_dispositions = ["Pass"]
required_kind = "Integrity"
fallback_witness = ""
filer = "BD-0330"

[scope_selector]
Profile = "generated/M1"
+++
"#,
            spec["spec"].as_str().unwrap()
        );
        put(&self.dir, USE, &text);
        let result = evaluate_milestone(
            "M1",
            &self.dir.join("docs/delivery"),
            Some(&self.dir.join("exit.json")),
        )
        .unwrap();
        eprintln!("{result:#?}");
        assert_eq!(result.verdict, ExitVerdict::Met);
        assert_eq!(result.uses.len(), 1);
        assert_eq!(result.uses[0].consumer, "M1-exit");
        let selected = &result.uses[0].decision.selected;
        assert_eq!(selected.len(), 1);
        assert_eq!(
            selected[0].receipt(),
            Digest::hash(&fs::read(self.dir.join(RECORD)).unwrap())
        );
    }
    fn index_use(&self) {
        ledger::append_index(&self.dir, &self.dir.join(USE), None, "2026-12-30T00:00:01Z").unwrap();
    }
    fn ready() -> Self {
        let l = Self::new(false);
        assert_eq!(l.write()["verdict"], "pass");
        l.register();
        l.index_use();
        l
    }
    fn launch(&self, id: &str, ok: bool) -> Json {
        let r = self.cli("sealed-launch", &["--world", id], if ok { 0 } else { 3 });
        assert_eq!(r["admitted"], ok);
        assert_eq!(r["refused"], !ok);
        if !ok {
            assert_eq!(r["refusal_code"], 860);
            assert_eq!(r["family"], "Qualification");
        }
        r
    }
}

#[test]
fn record_cites_owner_row() {
    let l = Ledger::new(false);
    assert_eq!(l.write()["verdict"], "pass");
    let h = l.header();
    assert_eq!(h["check"], "generated");
    assert_eq!(
        h["spec"],
        "sha256:5fd63599e15eee0cf04e8a148cd48170c187176aa9fe685afab6d7aa1d504251"
    );
    assert_eq!(h["spec"], h["owner_row"]);
    assert_eq!(h["commit"], CITE);
    assert_eq!(h["citations"].as_array().unwrap().len(), 5);
    assert_eq!(l.decide(&["--check", RECORD], 0)["record_matches"], true);
}

// Change the envelope before it is indexed, leaving the real producer
// observations, artifact hashes and validator output intact.
fn changed_envelope(target: &str, edit: impl Fn(&mut Json)) -> Ledger {
    Ledger::with_evidence(
        |_, _, _| {},
        |bead, r| {
            if bead == target {
                edit(r);
            }
        },
    )
}

#[test]
fn receipt_binds_the_exact_control_log() {
    for target in ["BD-0083", "BD-0329"] {
        let l = changed_envelope(target, |r| {
            let validator = r["artifacts"]
                .as_array()
                .unwrap()
                .iter()
                .find(|a| {
                    let path = a["path"].as_str().unwrap();
                    path.ends_with("/validate_log.json") && !path.contains("/plant-")
                })
                .unwrap();
            let wrong = validator["sha256"].clone();
            eprintln!(
                "{target} control {} vs validator {wrong}",
                r["run_dir_digest"]
            );
            assert_ne!(wrong, r["run_dir_digest"]);
            r["run_dir_digest"] = wrong;
        });
        let result = l.write();
        assert_eq!(result["verdict"], "fail", "{target}");
        assert_eq!(result["reason"], "control log citation mismatch");
        assert_eq!(l.header()["measured"], json!([]));
        l.launch(MINI, false);
    }
    let result = changed_envelope("BD-0083", |r| r["script_exit"] = json!(2)).write();
    assert_eq!(result["reason"], "control log citation mismatch");
}

#[test]
fn declared_escapes_bind_individual_runs() {
    let reversed = changed_envelope("BD-0329", |r| {
        r["negative_controls"].as_array_mut().unwrap().reverse()
    });
    assert_eq!(reversed.write()["verdict"], "pass");
    for error in ["swap", "duplicate", "missing", "extra", "boundary", "exit"] {
        let l = changed_envelope("BD-0329", |r| {
            let rows = r["negative_controls"].as_array_mut().unwrap();
            eprintln!("BD-0329 change {error} from {rows:?}");
            match error {
                "swap" => {
                    let first = rows[0]["run_dir_digest"].take();
                    rows[0]["run_dir_digest"] = rows[1]["run_dir_digest"].take();
                    rows[1]["run_dir_digest"] = first;
                }
                "duplicate" => rows[1] = rows[0].clone(),
                "missing" => {
                    rows.pop().unwrap();
                }
                "extra" => rows.push(rows[0].clone()),
                "boundary" => rows[0]["first_failing"] = rows[1]["first_failing"].clone(),
                "exit" => rows[0]["exit_code"] = json!(0),
                _ => unreachable!(),
            }
        });
        let result = l.write();
        assert_eq!(result["verdict"], "fail", "{error}");
        assert_eq!(result["reason"], "plant log citation mismatch");
    }
    let result = changed_envelope("BD-0083", |r| {
        r["negative_controls"][0]["run_dir_digest"] = r["run_dir_digest"].clone();
    })
    .write();
    assert_eq!(result["reason"], "plant log citation mismatch");
}

#[test]
fn runner_metadata_is_optional_but_log_replay_is_not() {
    let l = Ledger::with_evidence(
        |_, _, _| {},
        |bead, r| {
            if bead != "BD-0082" {
                let envelope = r.as_object_mut().unwrap();
                envelope.remove("negative_controls").unwrap();
                envelope.remove("script_exit").unwrap();
            }
        },
    );
    assert_eq!(l.write()["verdict"], "pass");
    l.register();
    l.index_use();
    l.launch(MINI, true);
    put(
        &l.dir,
        "docs/evidence/BD-0083/2026-12-29/gen_disclosure_draws/plant-average_of_means/log.jsonl",
        "truncated",
    );
    assert_eq!(l.launch(MINI, false)["reason"], "invalid-evidence");
}

#[test]
fn missing_po_gen1_fail() {
    let mut l = Ledger::new(false);
    l.links.retain(|s| !s.contains("/BD-0329/"));
    assert_eq!(l.write()["verdict"], "fail");
    assert_eq!(l.header()["verdict"], "Fail");
    l.launch(MINI, false);
}

#[test]
fn missing_po_gen3_6_fail() {
    let mut l = Ledger::new(false);
    l.links.retain(|s| !s.contains("/BD-0083/"));
    assert_eq!(l.write()["verdict"], "fail");
    assert_eq!(l.header()["verdict"], "Fail");
}

#[test]
fn undetected_escape_fails() {
    let l = Ledger::new(true);
    let result = l.write();
    assert_eq!(result["verdict"], "fail");
    assert_eq!(
        result["reason"],
        "isolation plant did not activate at its intended boundary"
    );
    assert_eq!(l.header()["measured"], json!([]));
}

#[test]
fn legal_resampling_is_retained_and_reordered_attempt_is_rejected() {
    let baseline = Ledger::new(false);
    assert_eq!(baseline.write()["verdict"], "pass");
    assert_eq!(
        baseline.header()["generated"]["cards"][0]["failed_attempts"],
        json!([{"attempt":0,"cause":"route/outside-operating-permission"}])
    );
    let changed = Ledger::with_observations(|bead, dir, root| {
        if bead == "BD-0082" {
            let path =
                format!("{root}/gen_shortline_worlds/20261229T081924Z-27075/shortline_layout.json");
            let mut report = content(&dir.join(&path));
            report["failures"][0]["attempt"] = json!(1);
            put(dir, &path, &report.to_string());
        }
    });
    let gate = changed.write();
    assert_eq!(gate["verdict"], "fail");
    assert_eq!(gate["reason"], "invalid route resampling history");
}

#[test]
fn launcher_checks_seal() {
    let l = Ledger::new(false);
    l.launch(MINI, false);
    assert_eq!(l.write()["verdict"], "pass");
    l.launch(MINI, false);
    l.register();
    l.launch(MINI, false);
    l.index_use();
    l.launch(MINI, true);
    let report = "docs/evidence/BD-0329/2026-12-29/gen_isolation_generated/plant-leak_passes/report_leak.json";
    put(&l.dir, report, "{}");
    assert_eq!(l.launch(MINI, false)["reason"], "invalid-evidence");
}

#[test]
fn roadbed_seal_not_required() {
    let l = Ledger::ready();
    eprintln!("BD0330_FIXTURE {}", l.dir.display());
    assert!(
        !fs::read_to_string(l.dir.join(KEY))
            .unwrap()
            .contains("roadbed-derived")
    );
    for (card, _) in CARDS {
        let id = format!("gen:{card}/v1");
        let r = l.launch(&id, true);
        assert_eq!(r["consumer"], "M1-exit");
        assert_eq!(r["seal"]["use"], USE);
        assert_eq!(r["seal"]["record"], RECORD);
        assert_eq!(r["seal"]["card"]["id"], id);
    }
}

#[test]
fn launcher_requires_a_ledger_consumer() {
    let l = Ledger::ready();
    for invalid in ["M1", "M7-exit", "e2e-bd-0330", "BD-0330/../M1-exit"] {
        let refused = l.cli(
            "sealed-launch",
            &["--world", MINI, "--consumer", invalid],
            3,
        );
        assert_eq!(refused["consumer"], invalid);
        assert_eq!(refused["reason"], "invalid consumer");
        assert_eq!(refused["refusal_code"], 860);
        assert_eq!(refused["admitted"], false);
    }
    let missing = l.cli(
        "sealed-launch",
        &["--world", MINI, "--consumer", "BD-0330"],
        3,
    );
    assert_eq!(missing["reason"], "no indexed record");
}

#[test]
fn roadbed_world_not_admitted_by_generated_seal() {
    let l = Ledger::ready();
    for id in [
        "NarnInference",
        "gen:mine-rail/v1",
        "gen:shortline/v2",
        "gen:shortline/v1/../v2",
    ] {
        l.launch(id, false);
    }
}

#[test]
fn denominators_reported() {
    let l = Ledger::new(false);
    assert_eq!(l.write()["verdict"], "pass");
    let h = l.header();
    let d = &h["denominator"];
    assert_eq!(d["unit"], "worlds");
    assert_eq!(d["dependence_unit"], "world family");
    assert_eq!(d["count"], 5);
    assert_eq!(d["seeds"]["isolation"][0]["seed"], 42);
    assert_eq!(d["seeds"]["PO-GEN-6"][2]["seeds"], json!([42, 43]));
    assert_eq!(
        d["access_paths"],
        json!([
            "serializer",
            "store",
            "command_registry",
            "observations",
            "reports",
            "scores",
            "fork",
            "twin_bytes",
            "cross_firm_delivery",
            "renamed_real_graph",
            "disclosures",
            "draws"
        ])
    );
    assert_eq!(h["measured"][0]["value"], "9");
    assert_eq!(h["measured"][1]["value"], "4");
    assert_eq!(h["generated"]["admitted_operators"], json!([]));
    assert_eq!(
        h["generated"]["discovery_only"].as_array().unwrap().len(),
        13
    );
}

#[test]
fn receipt_immutable() {
    let l = Ledger::ready();
    let first = fs::read(l.dir.join(RECORD)).unwrap();
    l.decide(&["--write", RECORD, "--reviewer", "other"], 5);
    assert_eq!(fs::read(l.dir.join(RECORD)).unwrap(), first);
    let second = "docs/delivery/gates/GATE-GEN-SEAL/2026-12-31-generated.md";
    l.decide(
        &[
            "--write",
            second,
            "--reviewer",
            "other",
            "--date",
            "2026-12-31",
        ],
        0,
    );
    ledger::append_index(&l.dir, &l.dir.join(second), None, "2026-12-31T00:00:00Z").unwrap();
    assert_eq!(l.launch(MINI, true)["seal"]["record"], RECORD);
    put(&l.dir, RECORD, "mutated");
    l.launch(MINI, false);
}

#[test]
fn family_cards_listed() {
    let l = Ledger::new(false);
    assert_eq!(l.write()["verdict"], "pass");
    let h = l.header();
    for (i, (card, _)) in CARDS.iter().enumerate() {
        let item = &h["generated"]["cards"][i];
        let bytes = fs::read(l.dir.join(item["receipt"].as_str().unwrap())).unwrap();
        assert_eq!(item["sha256"], sha(&bytes));
        let r: Json = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(r["card"], format!("gen:{card}/v1"));
        assert_eq!(r["bead"], "BD-0082");
        let pin = format!("blake3:{}", r["world_card_digest"].as_str().unwrap());
        assert_eq!(item["world_card_digest"], pin);
        assert!(h["inputs"].as_array().unwrap().contains(&json!(pin)));
    }
    let mut no_hump = Ledger::new(false);
    no_hump.links.retain(|p| !p.ends_with("-hump-fixture.json"));
    assert_eq!(no_hump.write()["verdict"], "fail");
}

#[test]
fn key_row_declared() {
    let l = Ledger::new(false);
    let source = read(KEY);
    let (preamble, generated) = source.split_once("[keys.generated]").unwrap();
    let other = format!(
        "{preamble}[keys.roadbed-derived]\nfiler = \"BD-0084\"\nkind = \"Integrity\"\ncriterion = \"independent fixture\"\nsince = \"2026-12-01\"\n"
    );
    let both = format!("{other}\n[keys.generated]{generated}");
    put(&l.dir, KEY, &both);
    assert_eq!(l.write()["verdict"], "pass");
    assert_eq!(l.header()["filer"], "BD-0330");
    assert!(run(&l.dir).violations.is_empty());
    assert!(
        fs::read_to_string(l.dir.join(KEY))
            .unwrap()
            .starts_with(&other)
    );
    put(&l.dir, KEY, &other);
    assert!(rules(&run(&l.dir)).contains(&("ledger/undeclared-key", RECORD.to_owned())));
    let wrong = Ledger::new(false);
    put(&wrong.dir, KEY, &both);
    let text = fs::read_to_string(l.dir.join(RECORD)).unwrap();
    file(
        &wrong.dir,
        RECORD,
        &text.replace("filer = \"BD-0330\"", "filer = \"BD-0084\""),
    );
    assert!(rules(&run(&wrong.dir)).contains(&("ledger/wrong-filer", RECORD.to_owned())));
}

#[test]
fn decision_digest_and_subject_cannot_be_rebound() {
    for field in [
        "use_spec",
        "selected_digests",
        "request_subject_digest",
        "request_subject",
        "trigger",
    ] {
        let l = Ledger::new(false);
        l.write();
        l.register();
        let raw = fs::read_to_string(l.dir.join(USE)).unwrap();
        let key = if field == "selected_digests" {
            "selected_digests = [\"".to_string()
        } else {
            format!("{field} = \"")
        };
        assert!(raw.contains(&key));
        put(&l.dir, USE, &raw.replacen(&key, &format!("{key}x"), 1));
        l.index_use();
        l.launch(MINI, false);
    }
}
