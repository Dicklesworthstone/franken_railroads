//! BD-0320 (`frr-rlt.7`): 18 unit tests for `frr_harness::exit` (§40.1 rules 1,
//! 3, 4 and 9; §40.2 types; digest row C-17) and kills for all three registered
//! mutants (`mut-exit-notrun-as-met`, `mut-exit-join-ignore-run-root`,
//! `mut-exit-decision-overwrite`).

#[path = "../../frr-claim/tests/common/mod.rs"]
pub mod common;
#[path = "../../frr-claim/tests/support/renderer.rs"]
pub mod renderer;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use frr_core::gauge_wire::{ClaimType, PublicLeg};
use frr_core::key::FallbackId;
use frr_core::lane::PartnerId;
use frr_harness::exit::{
    CheckKind, EXIT_REPORT_WRITTEN, ExitEvalReport, ExitVerdict, GateCheckKey, MissingItem,
    ReceiptDefectKind, ScopeAxis, Verdict, evaluate_milestone, evaluate_milestone_at, run_cli_args,
    verify_current,
};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fresh_ledger(tag: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd0320-{tag}-{}-{n}", std::process::id()));
    fs::create_dir_all(dir.join("gate_keys")).unwrap();
    fs::create_dir_all(dir.join("gates")).unwrap();
    fs::create_dir_all(dir.join("receipts/BD-1001")).unwrap();
    fs::create_dir_all(dir.join("uses")).unwrap();
    dir
}

fn write_file(base: &Path, rel: &str, body: &str) -> String {
    let path = base.join(rel);
    if let Some(p) = path.parent() {
        fs::create_dir_all(p).unwrap();
    }
    fs::write(&path, body).unwrap();
    format!(
        "sha256:{}",
        frr_harness::criteria::sha256_hex(body.as_bytes())
    )
}

fn append_index(base: &Path, rel: &str, sha256: &str) {
    let idx = base.join("_index.jsonl");
    let prev = if idx.is_file() {
        let content = fs::read_to_string(&idx).unwrap();
        let last = content.lines().rfind(|l| !l.trim().is_empty());
        match last {
            Some(line) => format!(
                "sha256:{}",
                frr_harness::criteria::sha256_hex(line.as_bytes())
            ),
            None => format!("sha256:{}", "0".repeat(64)),
        }
    } else {
        format!("sha256:{}", "0".repeat(64))
    };
    let row = serde_json::json!({
        "filed_at": "2026-12-03T18:00:00Z",
        "path": rel,
        "prev": prev,
        "sha256": sha256,
        "supersedes": null
    });
    let mut existing = fs::read_to_string(&idx).unwrap_or_default();
    existing.push_str(&row.to_string());
    existing.push('\n');
    fs::write(&idx, existing).unwrap();
}

fn write_indexed(base: &Path, rel: &str, body: &str) -> String {
    let sha = write_file(base, rel, body);
    append_index(base, rel, &sha);
    sha
}

fn add_key_file(base: &Path, gate: &str, keys: &[(&str, &str)], fallbacks: &[&str]) {
    let mut body = format!("gate = \"{gate}\"\nowner_row = \"§40.1 {gate}\"\n");
    if !fallbacks.is_empty() {
        let fb: Vec<String> = fallbacks.iter().map(|f| format!("\"{f}\"")).collect();
        body.push_str(&format!("registered_fallbacks = [{}]\n", fb.join(", ")));
    }
    for (key, filer) in keys {
        body.push_str(&format!(
            "\n[keys.{key}]\nfiler = \"{filer}\"\nkind = \"Integrity\"\ncriterion = \"{key}\"\nsince = \"2026-12-03\"\n"
        ));
    }
    write_file(base, &format!("gate_keys/{gate}.toml"), &body);
}

#[derive(Default)]
struct ReceiptOpts<'a> {
    gate: &'a str,
    folder: &'a str,
    date: &'a str,
    check: &'a str,
    spec: &'a str,
    commit: &'a str,
    filer: &'a str,
    verdict_toml: &'a str,
    scope_lines: &'a str,
    exec_extra: &'a str,
    promo_lines: &'a str,
    extra_top: &'a str,
    evidence_rel: &'a str,
    evidence_body: Option<&'a str>,
    create_evidence: bool,
}

fn add_receipt(base: &Path, o: &ReceiptOpts<'_>) -> String {
    let ev_rel = if o.evidence_rel.is_empty() {
        format!("receipts/BD-1001/{}-{}.json", o.date, o.check)
    } else {
        o.evidence_rel.to_owned()
    };
    let ev_sha = if let Some(body) = o.evidence_body {
        write_indexed(base, &ev_rel, body)
    } else if o.create_evidence {
        write_indexed(base, &ev_rel, &format!("{{\"check\":\"{}\"}}\n", o.check))
    } else {
        format!("sha256:{}", "9".repeat(64))
    };
    let folder = if o.folder.is_empty() {
        o.gate
    } else {
        o.folder
    };
    let commit = if o.commit.is_empty() {
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    } else {
        o.commit
    };
    let spec = if o.spec.is_empty() {
        "sha256:1111111111111111111111111111111111111111111111111111111111111111"
    } else {
        o.spec
    };
    let verdict_line = if o.verdict_toml.is_empty() {
        "verdict = \"Pass\""
    } else {
        o.verdict_toml
    };
    let scope = if o.scope_lines.is_empty() {
        "Profile = \"core/reference\""
    } else {
        o.scope_lines
    };
    let promo = if o.promo_lines.is_empty() {
        String::new()
    } else {
        format!("\n[promotion_scope]\n{}\n", o.promo_lines)
    };
    let body = format!(
        "+++\n\
         gate = \"{}\"\n\
         spec = \"{spec}\"\n\
         check = \"{}\"\n\
         kind = \"Integrity\"\n\
         commit = \"{commit}\"\n\
         inputs = [\"sha256:2222222222222222222222222222222222222222222222222222222222222222\"]\n\
         measured_by = \"test-actor\"\n\
         date = \"{}\"\n\
         filer = \"{}\"\n\
         reviewer = \"FoggySpring\"\n\
         owner_row = \"§40.1 {}\"\n\
         evidence_links = [\"{ev_rel}\"]\n\
         supersedes = \"\"\n\
         {verdict_line}\n\
         {}\n\
         [scope]\n\
         {scope}\n\
         \n\
         [execution]\n\
         tool = \"frr-harness\"\n\
         config = \"\"\n\
         fixture = \"\"\n\
         result = \"exit 0\"\n\
         {}\n\
         [evidence]\n\
         path = \"{ev_rel}\"\n\
         sha256 = \"{ev_sha}\"\n\
         \n\
         [denominator]\n\
         unit = \"checks\"\n\
         count = 1\n\
         dependence_unit = \"check\"\n\
         \n\
         [[measured]]\n\
         name = \"ok\"\n\
         value = \"1\"\n\
         {promo}+++\n\n# {} — {}\n",
        o.gate, o.check, o.date, o.filer, o.gate, o.extra_top, o.exec_extra, o.gate, o.check
    );
    let rel = format!("gates/{folder}/{}-{}.md", o.date, o.check);
    write_indexed(base, &rel, &body);
    rel
}

fn add_use(base: &Path, consumer: &str, file_stem: &str, front_matter: &str) -> String {
    let rel = format!("uses/{consumer}/{file_stem}.md");
    let body = format!("+++\n{front_matter}\n+++\n\n# Use {file_stem} by {consumer}\n");
    write_indexed(base, &rel, &body);
    rel
}

fn recursive_dir_digest(dir: &Path) -> String {
    let mut map: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    fn walk(root: &Path, cur: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in fs::read_dir(cur).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                let rel = p
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, fs::read(&p).unwrap());
            }
        }
    }
    walk(dir, dir, &mut map);
    let mut h = blake3::Hasher::new();
    for (k, v) in map {
        h.update(k.as_bytes());
        h.update(&[0]);
        h.update(&v);
    }
    h.finalize().to_hex().to_string()
}

fn copy_dir_recursive(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for e in fs::read_dir(src).unwrap() {
        let p = e.unwrap().path();
        let target = dst.join(p.file_name().unwrap());
        if p.is_dir() {
            copy_dir_recursive(&p, &target);
        } else {
            fs::copy(&p, &target).unwrap();
        }
    }
}

// BDX-0036. Make independent M0 consumers over the permanent fixture receipts.
// A and C have evidence, B has none. Leave the original fixture untouched.
fn cab_ledger(gates: &str, optional_b: bool) -> (PathBuf, ExitEvalReport) {
    let dir = fresh_ledger("cab");
    copy_dir_recursive(&repo_root().join("fixtures/exit_eval/m0_fixture"), &dir);
    for gate in gates.chars() {
        let name = format!("GATE-FIX-{gate}.md");
        let raw = fs::read_to_string(dir.join("uses/M0-fixture").join(&name)).unwrap();
        let mut body = raw.replace("M0-fixture", "M0");
        if gate == 'B' && optional_b {
            body = body.replace("[scope_selector]", "optional = true\n[scope_selector]");
        }
        write_indexed(&dir, &format!("uses/M0/{name}"), &body);
    }
    let report = evaluate_milestone("M0", &dir, None).unwrap();
    (dir, report)
}

#[test]
fn required_use_parity() {
    for (gates, optional, verdict) in [
        ("AC", false, ExitVerdict::Met),
        ("ABC", false, ExitVerdict::Unmet),
        ("ABC", true, ExitVerdict::Met),
    ] {
        let (dir, report) = cab_ledger(gates, optional);
        eprintln!("current {gates}, optional B={optional}, expected {verdict:?}");
        assert_eq!(report.verdict, verdict);
        let checked = verify_current("M0", &dir).unwrap();
        assert_eq!(
            checked.optional_uses.contains("uses/M0/GATE-FIX-B.md"),
            optional
        );
        let unmet: Vec<_> = report.uses.iter().filter(|u| !u.met).collect();
        assert_eq!(unmet.len(), usize::from(gates.contains('B')));
        for u in unmet {
            let p = u.unsatisfied.as_ref().unwrap();
            assert_eq!(
                p.missing,
                [MissingItem::CheckKey(GateCheckKey("check-b".into()))]
            );
            assert!(p.would_meet[0].contains("check-b"));
        }
    }
}

#[test]
fn scope_and_roster_match() {
    let (dir, report) = cab_ledger("AC", false);
    let path = dir.join("reports/exit-eval-M0.json");
    verify_current("M0", &dir).unwrap();
    let good = serde_json::to_value(&report).unwrap();
    for case in [
        "scope",
        "old",
        "future",
        "digest",
        "truncate",
        "duplicate",
        "consumer",
        "decision",
        "contradiction",
        "verdict",
        "absent-null",
        "extra",
    ] {
        let mut bad = good.clone();
        match case {
            "scope" => bad["milestone"] = "M0-fixture".into(),
            "old" => bad["position"] = (report.position - 1).into(),
            "future" => bad["position"] = (report.position + 1).into(),
            "digest" => bad["ledger_digest"] = "0".repeat(64).into(),
            "truncate" => {
                bad["uses"].as_array_mut().unwrap().pop();
            }
            "duplicate" => bad["uses"][1] = good["uses"][0].clone(),
            "consumer" => bad["uses"][0]["consumer"] = "M0-exit".into(),
            "decision" => bad["uses"][0]["decision"] = good["uses"][1]["decision"].clone(),
            "contradiction" => bad["uses"][0]["met"] = false.into(),
            "verdict" => bad["verdict"] = "Unmet".into(),
            "absent-null" => {
                bad["uses"][0]
                    .as_object_mut()
                    .unwrap()
                    .remove("unsatisfied");
            }
            "extra" => bad["optional"] = true.into(),
            _ => unreachable!(),
        }
        assert_ne!(bad, good, "plant {case}");
        fs::write(&path, bad.to_string()).unwrap();
        let failure = verify_current("M0", &dir).expect_err(case);
        eprintln!("rejected {case}: {failure}");
    }
    fs::write(&path, good.to_string()).unwrap();
    verify_current("M0", &dir).unwrap();
    let file = dir.join(&report.uses[0].use_path);
    let original = fs::read_to_string(&file).unwrap();
    let altered = original.replace("selected = [", "selected = [\"other.md\", ");
    assert_ne!(altered, original);
    fs::write(&file, altered).unwrap();
    assert!(verify_current("M0", &dir).unwrap_err().contains("decision"));
    fs::write(file, original).unwrap();
    write_indexed(&dir, "receipts/BD-1001/later.json", "{}");
    assert!(
        verify_current("M0", &dir)
            .unwrap_err()
            .contains("historical")
    );
    // An updated report header cannot make an old immutable decision current.
    evaluate_milestone("M0", &dir, None).unwrap();
    assert!(verify_current("M0", &dir).unwrap_err().contains("decision"));
}

#[test]
fn no_diagnosis_writes() {
    let (dir, report) = cab_ledger("AC", false);
    let args = [
        "M0".into(),
        "--verify".into(),
        "--ledger".into(),
        dir.to_string_lossy().into_owned(),
    ];
    let before = recursive_dir_digest(&dir);
    let first = run_cli_args(&args);
    assert_eq!(first.0, 0, "{first:?}");
    assert_eq!(run_cli_args(&args), first);
    assert_eq!(before, recursive_dir_digest(&dir));
    let file = dir.join(&report.uses[0].use_path);
    let body = fs::read_to_string(&file).unwrap();
    let (spec, _) = body.split_once("[[decision]]").unwrap();
    fs::write(&file, format!("{spec}+++\n")).unwrap();
    for case in ["missing decision", "torn report"] {
        if case == "torn report" {
            fs::write(&file, &body).unwrap();
            fs::write(dir.join("reports/exit-eval-M0.json"), "{\"milestone\":").unwrap();
        }
        let snapshot = recursive_dir_digest(&dir);
        let result = run_cli_args(&args);
        eprintln!("read-only failure {case}: {result:?}");
        assert_eq!(result.0, 3);
        assert_eq!(snapshot, recursive_dir_digest(&dir), "{case}");
    }
}

/// Test 1: a passing receipt whose `Jurisdiction` selector differs is ineligible;
/// the use is unmet and its unsatisfied predicate names `ScopeAxis::Jurisdiction`.
#[test]
fn exit_wrong_scope_receipt_ineligible() {
    let dir = fresh_ledger("wrong-scope");
    add_key_file(&dir, "GATE-SC-1", &[("k1", "BD-1001")], &[]);
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-SC-1",
            date: "2026-12-03",
            check: "k1",
            filer: "BD-1001",
            scope_lines: "Jurisdiction = \"CA\"\nProfile = \"core/reference\"",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_use(
        &dir,
        "M0-exit",
        "GATE-SC-1",
        "consumer = \"M0-exit\"\ngate = \"GATE-SC-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0 exit\"\nrequired_keys = [\"k1\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nJurisdiction = \"US\"\nProfile = \"core/reference\"",
    );

    let rep = evaluate_milestone("M0", &dir, None).unwrap();
    eprintln!("exit_wrong_scope_receipt_ineligible: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);
    assert!(!rep.uses[0].met);
    let unsat = rep.uses[0].unsatisfied.as_ref().unwrap();
    assert!(
        unsat
            .missing
            .contains(&MissingItem::Scope(ScopeAxis::Jurisdiction)),
        "predicate must name Jurisdiction scope axis: {unsat:?}"
    );
}

/// Test 2 (kills `mut-exit-notrun-as-met`): missing mandatory receipt records
/// `NotRun { cause }`, never "pending", and leaves the use and milestone unmet.
#[test]
fn exit_missing_mandatory_notrun() {
    let dir = fresh_ledger("missing-notrun");
    add_key_file(&dir, "GATE-NR-1", &[("req-key", "BD-1001")], &[]);
    add_use(
        &dir,
        "M0-exit",
        "GATE-NR-1",
        "consumer = \"M0-exit\"\ngate = \"GATE-NR-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0 exit\"\nrequired_keys = [\"req-key\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );

    let rep = evaluate_milestone("M0", &dir, None).unwrap();
    eprintln!("exit_missing_mandatory_notrun: {rep:?}");
    assert!(!rep.uses[0].met, "mandatory NotRun must never count as met");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);
    assert!(
        matches!(rep.uses[0].decision.verdict, Verdict::NotRun { ref cause } if !cause.is_empty()),
        "expected NotRun with cause, got {:?}",
        rep.uses[0].decision.verdict
    );
    let unsat = rep.uses[0].unsatisfied.as_ref().unwrap();
    assert!(
        unsat
            .missing
            .contains(&MissingItem::CheckKey(GateCheckKey("req-key".into())))
    );
}

/// Test 3: optional use with `NotRun` leaves the milestone unaffected (`Met`)
/// while leaving its own claim unopened (`NotRun`, `met == false`).
#[test]
fn exit_optional_notrun_claim_unopened() {
    let dir = fresh_ledger("opt-notrun");
    add_key_file(&dir, "GATE-MAND-1", &[("k1", "BD-1001")], &[]);
    add_key_file(&dir, "GATE-OPT-1", &[("kopt", "BD-1001")], &[]);
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-MAND-1",
            date: "2026-12-03",
            check: "k1",
            filer: "BD-1001",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_use(
        &dir,
        "M0-exit",
        "GATE-MAND-1",
        "consumer = \"M0-exit\"\ngate = \"GATE-MAND-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0 exit\"\nrequired_keys = [\"k1\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );
    add_use(
        &dir,
        "M0-exit",
        "GATE-OPT-1",
        "consumer = \"M0-exit\"\ngate = \"GATE-OPT-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"optional claim\"\nrequired_keys = [\"kopt\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\noptional = true\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );

    let rep = evaluate_milestone("M0", &dir, None).unwrap();
    eprintln!("exit_optional_notrun_claim_unopened: {rep:?}");
    assert_eq!(
        rep.verdict,
        ExitVerdict::Met,
        "optional NotRun must not block milestone"
    );
    let opt = rep
        .uses
        .iter()
        .find(|u| u.gate.as_str() == "GATE-OPT-1")
        .unwrap();
    assert!(!opt.met, "optional NotRun must keep claim unopened");
    assert!(matches!(opt.decision.verdict, Verdict::NotRun { .. }));
}

/// Test 4: mandatory `Fail` with a pre-registered fallback and witness meets the
/// use; the same without the witness stays unmet.
#[test]
fn exit_fallback_exercised_meets() {
    // 4a. With pre-registered fallback + witness -> Met.
    let dir_ok = fresh_ledger("fb-ok");
    add_key_file(&dir_ok, "GATE-FB-1", &[("k1", "BD-1001")], &["fb-alpha"]);
    write_indexed(
        &dir_ok,
        "receipts/BD-1001/fb-alpha.json",
        "{\"exercised\":true}\n",
    );
    add_receipt(
        &dir_ok,
        &ReceiptOpts {
            gate: "GATE-FB-1",
            date: "2026-12-03",
            check: "k1",
            filer: "BD-1001",
            verdict_toml: "verdict = \"Fail\"",
            extra_top: "fallback_exercised = \"fb-alpha\"\nfallback_witness_ref = \"receipts/BD-1001/fb-alpha.json\"",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_use(
        &dir_ok,
        "M0-exit",
        "GATE-FB-1",
        "consumer = \"M0-exit\"\ngate = \"GATE-FB-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0 exit\"\nrequired_keys = [\"k1\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\", \"FallbackExercised\"]\nfallback_witness = \"fb-alpha\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );
    let rep_ok = evaluate_milestone("M0", &dir_ok, None).unwrap();
    eprintln!("exit_fallback_exercised_meets (with witness): {rep_ok:?}");
    assert_eq!(rep_ok.verdict, ExitVerdict::Met);
    assert_eq!(
        rep_ok.uses[0].decision.verdict,
        Verdict::FallbackExercised {
            fallback: FallbackId::new_checked("fb-alpha").unwrap()
        }
    );

    // 4b. Same Fail without witness -> Unmet.
    let dir_no = fresh_ledger("fb-no-witness");
    add_key_file(&dir_no, "GATE-FB-1", &[("k1", "BD-1001")], &["fb-alpha"]);
    add_receipt(
        &dir_no,
        &ReceiptOpts {
            gate: "GATE-FB-1",
            date: "2026-12-03",
            check: "k1",
            filer: "BD-1001",
            verdict_toml: "verdict = \"Fail\"",
            extra_top: "fallback_exercised = \"fb-alpha\"",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_use(
        &dir_no,
        "M0-exit",
        "GATE-FB-1",
        "consumer = \"M0-exit\"\ngate = \"GATE-FB-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0 exit\"\nrequired_keys = [\"k1\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\", \"FallbackExercised\"]\nfallback_witness = \"fb-alpha\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );
    let rep_no = evaluate_milestone("M0", &dir_no, None).unwrap();
    eprintln!("exit_fallback_exercised_meets (without witness): {rep_no:?}");
    assert_eq!(rep_no.verdict, ExitVerdict::Unmet);
    assert!(!rep_no.uses[0].met);
}

/// Test 5: a fallback witness for a fallback absent from the gate row leaves the use unmet.
#[test]
fn exit_fallback_not_preregistered() {
    let dir = fresh_ledger("fb-unregistered");
    add_key_file(&dir, "GATE-FB-2", &[("k1", "BD-1001")], &["fb-approved"]);
    write_indexed(
        &dir,
        "receipts/BD-1001/fb-invented.json",
        "{\"exercised\":true}\n",
    );
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-FB-2",
            date: "2026-12-03",
            check: "k1",
            filer: "BD-1001",
            verdict_toml: "[verdict.FallbackExercised]\nfallback = \"fb-invented\"",
            extra_top: "fallback_witness_ref = \"receipts/BD-1001/fb-invented.json\"",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_use(
        &dir,
        "M0-exit",
        "GATE-FB-2",
        "consumer = \"M0-exit\"\ngate = \"GATE-FB-2\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0 exit\"\nrequired_keys = [\"k1\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\", \"FallbackExercised\"]\nfallback_witness = \"fb-approved\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );

    let rep = evaluate_milestone("M0", &dir, None).unwrap();
    eprintln!("exit_fallback_not_preregistered: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);
    assert!(!rep.uses[0].met);
}

/// Test 6: `NotApplicable` satisfies only a use that explicitly lists it in
/// `permitted_dispositions`.
#[test]
fn exit_notapplicable_only_if_accepted() {
    let dir = fresh_ledger("na-check");
    add_key_file(&dir, "GATE-NA-1", &[("k1", "BD-1001")], &[]);
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-NA-1",
            date: "2026-12-03",
            check: "k1",
            filer: "BD-1001",
            verdict_toml: "[verdict.NotApplicable]\ntrigger_basis = \"M0 has no MXN lane\"",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_use(
        &dir,
        "M0-reject",
        "GATE-NA-1",
        "consumer = \"M0-reject\"\ngate = \"GATE-NA-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"strict\"\nrequired_keys = [\"k1\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );
    add_use(
        &dir,
        "M0-accept",
        "GATE-NA-1",
        "consumer = \"M0-accept\"\ngate = \"GATE-NA-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"allows NA\"\nrequired_keys = [\"k1\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\", \"NotApplicable\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );

    let r_rej = evaluate_milestone("M0-reject", &dir, None).unwrap();
    let r_acc = evaluate_milestone("M0-accept", &dir, None).unwrap();
    eprintln!(
        "exit_notapplicable_only_if_accepted: rej={:?}, acc={:?}",
        r_rej.verdict, r_acc.verdict
    );
    assert_eq!(r_rej.verdict, ExitVerdict::Unmet);
    assert!(!r_rej.uses[0].met);
    assert_eq!(r_acc.verdict, ExitVerdict::Met);
    assert!(r_acc.uses[0].met);
}

/// Test 7: two check keys with one missing -> unmet under `all-of`, met under `any-of`.
#[test]
fn exit_all_of_any_of() {
    let dir = fresh_ledger("all-any");
    add_key_file(
        &dir,
        "GATE-AA-1",
        &[("k1", "BD-1001"), ("k2", "BD-1001")],
        &[],
    );
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-AA-1",
            date: "2026-12-03",
            check: "k1",
            filer: "BD-1001",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_use(
        &dir,
        "M0-all",
        "GATE-AA-1",
        "consumer = \"M0-all\"\ngate = \"GATE-AA-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"all\"\nrequired_keys = [\"k1\", \"k2\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );
    add_use(
        &dir,
        "M0-any",
        "GATE-AA-1",
        "consumer = \"M0-any\"\ngate = \"GATE-AA-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"any\"\nrequired_keys = [\"k1\", \"k2\"]\nrule = \"any-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );

    let r_all = evaluate_milestone("M0-all", &dir, None).unwrap();
    let r_any = evaluate_milestone("M0-any", &dir, None).unwrap();
    eprintln!(
        "exit_all_of_any_of: all={:?}, any={:?}",
        r_all.verdict, r_any.verdict
    );
    assert_eq!(r_all.verdict, ExitVerdict::Unmet);
    assert!(
        r_all.uses[0]
            .unsatisfied
            .as_ref()
            .unwrap()
            .missing
            .contains(&MissingItem::CheckKey(GateCheckKey("k2".into())))
    );
    assert_eq!(r_any.verdict, ExitVerdict::Met);
    assert_eq!(r_any.uses[0].decision.selected.len(), 1);
}

/// Test 8 (kills `mut-exit-join-ignore-run-root`): same-run join passes on equal
/// `run_root` and fails when two passing receipts come from different run roots.
#[test]
fn exit_join_same_run() {
    // 8a. Equal run_root -> Met.
    let dir_same = fresh_ledger("join-same");
    add_key_file(
        &dir_same,
        "GATE-JN-1",
        &[("world", "BD-1001"), ("company", "BD-1001")],
        &[],
    );
    for key in ["world", "company"] {
        add_receipt(
            &dir_same,
            &ReceiptOpts {
                gate: "GATE-JN-1",
                date: "2026-12-03",
                check: key,
                filer: "BD-1001",
                exec_extra: "run_root = \"blake3:aaaa000000000000000000000000000000000000000000000000000000000000\"",
                create_evidence: true,
                ..Default::default()
            },
        );
    }
    add_use(
        &dir_same,
        "M1-exit",
        "GATE-JN-1",
        "consumer = \"M1-exit\"\ngate = \"GATE-JN-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"same integrated run\"\nrequired_keys = [\"world\", \"company\"]\nrule = \"all-of\"\nrelationship = \"same-run\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );
    let rep_same = evaluate_milestone("M1", &dir_same, None).unwrap();
    eprintln!("exit_join_same_run (equal): {rep_same:?}");
    assert_eq!(rep_same.verdict, ExitVerdict::Met);
    assert_eq!(rep_same.uses[0].decision.selected.len(), 2);

    // 8b. Different run roots -> Unmet.
    let dir_diff = fresh_ledger("join-diff");
    add_key_file(
        &dir_diff,
        "GATE-JN-1",
        &[("world", "BD-1001"), ("company", "BD-1001")],
        &[],
    );
    add_receipt(
        &dir_diff,
        &ReceiptOpts {
            gate: "GATE-JN-1",
            date: "2026-12-03",
            check: "world",
            filer: "BD-1001",
            exec_extra: "run_root = \"blake3:aaaa000000000000000000000000000000000000000000000000000000000000\"",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_receipt(
        &dir_diff,
        &ReceiptOpts {
            gate: "GATE-JN-1",
            date: "2026-12-03",
            check: "company",
            filer: "BD-1001",
            exec_extra: "run_root = \"blake3:bbbb000000000000000000000000000000000000000000000000000000000000\"",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_use(
        &dir_diff,
        "M1-exit",
        "GATE-JN-1",
        "consumer = \"M1-exit\"\ngate = \"GATE-JN-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"same integrated run\"\nrequired_keys = [\"world\", \"company\"]\nrule = \"all-of\"\nrelationship = \"same-run\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );
    let rep_diff = evaluate_milestone("M1", &dir_diff, None).unwrap();
    eprintln!("exit_join_same_run (different): {rep_diff:?}");
    assert_eq!(
        rep_diff.verdict,
        ExitVerdict::Unmet,
        "different run_roots must not combine"
    );
    assert!(!rep_diff.uses[0].met);
    assert!(
        rep_diff.uses[0]
            .unsatisfied
            .as_ref()
            .unwrap()
            .missing
            .iter()
            .any(|m| matches!(m, MissingItem::Relationship(_)))
    );
}

/// Test 9: registered conjunction declaring `independent-arms` passes with
/// different run roots.
#[test]
fn exit_join_independent_arms() {
    let dir = fresh_ledger("join-indep");
    add_key_file(
        &dir,
        "GATE-IN-1",
        &[("arm-a", "BD-1001"), ("arm-b", "BD-1001")],
        &[],
    );
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-IN-1",
            date: "2026-12-03",
            check: "arm-a",
            filer: "BD-1001",
            exec_extra: "run_root = \"blake3:1111000000000000000000000000000000000000000000000000000000000000\"",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-IN-1",
            date: "2026-12-03",
            check: "arm-b",
            filer: "BD-1001",
            exec_extra: "run_root = \"blake3:2222000000000000000000000000000000000000000000000000000000000000\"",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_use(
        &dir,
        "M1-exit",
        "GATE-IN-1",
        "consumer = \"M1-exit\"\ngate = \"GATE-IN-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"independent arms\"\nrequired_keys = [\"arm-a\", \"arm-b\"]\nrule = \"all-of\"\nrelationship = \"independent-arms\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );

    let rep = evaluate_milestone("M1", &dir, None).unwrap();
    eprintln!("exit_join_independent_arms: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Met);
    assert_eq!(rep.uses[0].decision.selected.len(), 2);
}

/// Test 10 (rule 9): a validly signed Dispatch `PromotionScope` receipt is
/// refused against a Treasury promotion use.
#[test]
fn exit_promotion_scope_mismatch() {
    let dir = fresh_ledger("promo-mismatch");
    add_key_file(&dir, "GATE-PR-1", &[("promo", "BD-1001")], &[]);
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-PR-1",
            date: "2026-12-03",
            check: "promo",
            filer: "BD-1001",
            promo_lines: "artifact = \"company-v1\"\ndesk_or_role = \"Dispatch\"\nintervention = \"Shadow\"",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_use(
        &dir,
        "M2-exit",
        "GATE-PR-1",
        "consumer = \"M2-exit\"\ngate = \"GATE-PR-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"Treasury promotion\"\nrequired_keys = [\"promo\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"\n[promotion_scope]\nartifact = \"company-v1\"\ndesk_or_role = \"Treasury\"\nintervention = \"Shadow\"",
    );

    let rep = evaluate_milestone("M2", &dir, None).unwrap();
    eprintln!("exit_promotion_scope_mismatch: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);
    assert!(!rep.uses[0].met);
    let unsat = rep.uses[0].unsatisfied.as_ref().unwrap();
    assert!(unsat.missing.contains(&MissingItem::Scope(ScopeAxis::Role)));
}

/// Test 11 (kills `mut-exit-decision-overwrite`): a newer eligible receipt filed
/// after a recorded `GateUseDecision` never rewrites the earlier decision or its
/// exact selected references.
#[test]
fn exit_decision_immutable() {
    let dir = fresh_ledger("immutable");
    add_key_file(&dir, "GATE-IM-1", &[("k1", "BD-1001")], &[]);
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-IM-1",
            date: "2026-12-01",
            check: "k1",
            filer: "BD-1001",
            create_evidence: true,
            ..Default::default()
        },
    );
    let use_rel = add_use(
        &dir,
        "M0-exit",
        "GATE-IM-1",
        "consumer = \"M0-exit\"\ngate = \"GATE-IM-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0 exit\"\nrequired_keys = [\"k1\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );

    let r1 = evaluate_milestone("M0", &dir, None).unwrap();
    assert_eq!(r1.verdict, ExitVerdict::Met);
    let first_selected = r1.uses[0].decision.selected.clone();
    let use_bytes_after_1 = fs::read(dir.join(&use_rel)).unwrap();

    // File a newer eligible receipt for the same gate/key/spec.
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-IM-1",
            date: "2026-12-03",
            check: "k1",
            filer: "BD-1001",
            create_evidence: true,
            ..Default::default()
        },
    );
    let r2 = evaluate_milestone("M0", &dir, None).unwrap();
    let use_bytes_after_2 = fs::read(dir.join(&use_rel)).unwrap();
    eprintln!(
        "exit_decision_immutable: first={first_selected:?}, second={:?}",
        r2.uses[0].decision.selected
    );
    assert_eq!(
        r2.uses[0].decision.selected, first_selected,
        "later receipt must never rewrite earlier GateUseDecision"
    );
    assert_eq!(
        use_bytes_after_2, use_bytes_after_1,
        "recorded use file must remain byte-identical"
    );
}

/// Test 12 (rule 3): `v2` spec does not consume a `v1` receipt; both uses are
/// reported side by side.
#[test]
fn exit_version_rescope() {
    let dir = fresh_ledger("rescope");
    add_key_file(&dir, "GATE-RS-1", &[("k1", "BD-1001")], &[]);
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-RS-1",
            folder: "GATE-RS-1",
            date: "2026-12-01",
            check: "k1",
            spec: "sha256:1111111111111111111111111111111111111111111111111111111111111111",
            filer: "BD-1001",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_use(
        &dir,
        "M0-exit",
        "GATE-RS-1",
        "consumer = \"M0-exit\"\ngate = \"GATE-RS-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"v1\"\nrequired_keys = [\"k1\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );
    add_use(
        &dir,
        "M0-exit",
        "GATE-RS-1-v2",
        "consumer = \"M0-exit\"\ngate = \"GATE-RS-1 v2\"\nspec_revision = \"sha256:2222222222222222222222222222222222222222222222222222222222222222\"\ntrigger = \"v2 rescope\"\nrequired_keys = [\"k1\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );

    let rep = evaluate_milestone("M0", &dir, None).unwrap();
    eprintln!("exit_version_rescope: {rep:?}");
    assert_eq!(rep.uses.len(), 2, "both v1 and v2 uses must be reported");
    let v1 = rep
        .uses
        .iter()
        .find(|u| u.gate.as_str() == "GATE-RS-1")
        .unwrap();
    let v2 = rep
        .uses
        .iter()
        .find(|u| u.gate.as_str() == "GATE-RS-1 v2")
        .unwrap();
    assert!(v1.met);
    assert!(!v2.met, "v2 must not consume v1 receipt");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);
}

/// Test 13: milestone requires all mandatory uses met (one unmet -> `Unmet`, all met -> `Met`).
#[test]
fn exit_milestone_requires_all() {
    let dir = fresh_ledger("ms-all");
    add_key_file(&dir, "GATE-M-1", &[("k1", "BD-1001")], &[]);
    add_key_file(&dir, "GATE-M-2", &[("k2", "BD-1001")], &[]);
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-M-1",
            date: "2026-12-03",
            check: "k1",
            filer: "BD-1001",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_use(
        &dir,
        "M0-exit",
        "GATE-M-1",
        "consumer = \"M0-exit\"\ngate = \"GATE-M-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0\"\nrequired_keys = [\"k1\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );
    add_use(
        &dir,
        "M0-exit",
        "GATE-M-2",
        "consumer = \"M0-exit\"\ngate = \"GATE-M-2\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0\"\nrequired_keys = [\"k2\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );

    let r_unmet = evaluate_milestone("M0", &dir, None).unwrap();
    assert_eq!(r_unmet.verdict, ExitVerdict::Unmet);

    // Second ledger with both met.
    let dir2 = fresh_ledger("ms-all-green");
    copy_dir_recursive(&dir, &dir2);
    // Re-write clean uses without recorded NotRun decision before adding GATE-M-2 receipt.
    add_use(
        &dir2,
        "M0-exit",
        "GATE-M-2",
        "consumer = \"M0-exit\"\ngate = \"GATE-M-2\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0\"\nrequired_keys = [\"k2\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );
    add_receipt(
        &dir2,
        &ReceiptOpts {
            gate: "GATE-M-2",
            date: "2026-12-03",
            check: "k2",
            filer: "BD-1001",
            create_evidence: true,
            ..Default::default()
        },
    );
    let r_met = evaluate_milestone("M0", &dir2, None).unwrap();
    eprintln!(
        "exit_milestone_requires_all: unmet={:?}, met={:?}",
        r_unmet.verdict, r_met.verdict
    );
    assert_eq!(r_met.verdict, ExitVerdict::Met);
}

/// Test 14: a valid scoped receipt from the wrong producer build is ineligible
/// for a build-bound check.
#[test]
fn exit_wrong_producer_build() {
    let dir = fresh_ledger("wrong-build");
    add_key_file(&dir, "GATE-BLD-1", &[("k1", "BD-1001")], &[]);
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-BLD-1",
            date: "2026-12-03",
            check: "k1",
            commit: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            filer: "BD-1001",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_use(
        &dir,
        "M0-exit",
        "GATE-BLD-1",
        "consumer = \"M0-exit\"\ngate = \"GATE-BLD-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"build bound\"\nrequired_keys = [\"k1\"]\nrule = \"all-of\"\nrequired_build = \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );

    let rep = evaluate_milestone("M0", &dir, None).unwrap();
    eprintln!("exit_wrong_producer_build: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);
    assert!(!rep.uses[0].met);
    assert!(
        rep.uses[0]
            .unsatisfied
            .as_ref()
            .unwrap()
            .would_meet
            .iter()
            .any(|s| s.contains("aaaaaaaaaaaaaaaa"))
    );
}

/// PO-EPI-5, BD-0320 consumer. GateReceipt has an evidence reference
/// and rational measurements. It has no inline Claim renderer. Exercise
/// the reader on both slots without promoting an opaque link to proof.
#[test]
fn claim_evidence_is_not_a_receipt_measurement() {
    use frr_claim::{Availability, ClaimValue, recipient};
    use renderer::Sample;

    let samples = [
        Sample::issue(40, ClaimValue::Exact(42), Availability::Current),
        Sample::issue(41, ClaimValue::Exact(42), Availability::Stale),
        Sample::issue(42, ClaimValue::StateOnly, Availability::Redacted),
        Sample::refused(43),
    ];
    for sample in &samples {
        let delivered =
            recipient::project(&sample.claim, &sample.request, &sample.evidence).unwrap();
        let document = sample
            .display()
            .checked(&sample.claim, Some(&delivered.assessment))
            .unwrap();
        let evidence = serde_json::to_string(&document).unwrap();
        for inline in [false, true] {
            let dir = fresh_ledger("claim-evidence");
            add_key_file(&dir, "GATE-DF-1", &[("key-a", "BD-1001")], &[]);
            let link = "receipts/BD-1001/2026-12-03-key-a.json";
            let extra = if inline {
                format!(
                    "\n[[measured]]\nname = \"claim\"\nvalue = {}",
                    toml::Value::String(evidence.clone())
                )
            } else {
                String::new()
            };
            let path = add_receipt(
                &dir,
                &ReceiptOpts {
                    gate: "GATE-DF-1",
                    check: "key-a",
                    date: "2026-12-03",
                    filer: "BD-1001",
                    extra_top: &extra,
                    evidence_rel: link,
                    evidence_body: Some(&evidence),
                    ..Default::default()
                },
            );
            add_use(
                &dir,
                "M0-exit",
                "GATE-DF-1",
                r#"consumer = "M0-exit"
gate = "GATE-DF-1"
spec_revision = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
trigger = "M0"
required_keys = ["key-a"]
rule = "all-of"
permitted_dispositions = ["Pass"]
fallback_witness = ""
filer = "BD-1001"
[scope_selector]
Profile = "core/reference""#,
            );
            let report = evaluate_milestone("M0", &dir, None).unwrap();
            let [decision] = report.uses.as_slice() else {
                panic!("{report:?}")
            };
            eprintln!(
                "Claim {:?} inline={inline}, {:?}",
                sample.claim.id(),
                report.verdict
            );
            assert_eq!(decision.met, !inline);
            if inline {
                let [defect] = decision.receipt_defects.as_slice() else {
                    panic!("{decision:?}")
                };
                assert_eq!(defect.receipt_path, path);
                assert_eq!(defect.filer.as_deref(), Some("BD-1001"));
                assert_eq!(defect.defect, ReceiptDefectKind::ParseFailed);
                assert_eq!(report.verdict, ExitVerdict::Unmet);
            } else {
                assert!(decision.receipt_defects.is_empty());
                assert_eq!(report.verdict, ExitVerdict::Met);
            }
            assert_eq!(fs::read_to_string(dir.join(link)).unwrap(), evidence);
            let saved: serde_json::Value = serde_json::from_str(&evidence).unwrap();
            assert_eq!(saved["claim"], serde_json::json!(sample.claim.id()));
            assert_eq!(saved["scope"], serde_json::json!(sample.claim.scope()));
            assert_eq!(saved["features"], serde_json::json!(delivered.features));
            assert!(serde_json::from_value::<frr_harness::exit::Measured>(saved).is_err());
        }
    }
}

/// Test 15: well-formed receipt by bead A satisfies the use while four defective
/// files are dropped and attributed (`UndeclaredKey`, `UnresolvedEvidenceLink`,
/// `ParseFailed`, `WrongFiler`) with exact paths and filers.
#[test]
fn exit_receipt_defects_attributed() {
    let dir = fresh_ledger("defects");
    add_key_file(
        &dir,
        "GATE-DF-1",
        &[("key-a", "BD-1001"), ("key-b", "BD-1002")],
        &[],
    );
    // 1. Valid passing receipt filed by bead A.
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-DF-1",
            date: "2026-12-03",
            check: "key-a",
            filer: "BD-1001",
            create_evidence: true,
            ..Default::default()
        },
    );
    // 2. Undeclared key filed by bead B.
    let p_undecl = add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-DF-1",
            date: "2026-12-03",
            check: "ghost-key",
            filer: "BD-1002",
            create_evidence: true,
            ..Default::default()
        },
    );
    // 3. Unresolved evidence link filed by bead B.
    let p_link = add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-DF-1",
            date: "2026-12-03",
            check: "key-b",
            filer: "BD-1002",
            evidence_rel: "receipts/BD-1002/missing-artifact.json",
            create_evidence: false,
            ..Default::default()
        },
    );
    // 4. Unparseable file filed by bead B.
    let p_parse = "gates/GATE-DF-1/2026-12-03-broken.md";
    write_indexed(&dir, p_parse, "+++\nnot = valid = toml [[\n+++\n");
    // 5. Wrong filer (BD-1003 writing under BD-1001's declared key-a).
    let p_wrong = add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-DF-1",
            date: "2026-12-02",
            check: "key-a",
            filer: "BD-1003",
            create_evidence: true,
            ..Default::default()
        },
    );

    add_use(
        &dir,
        "M0-exit",
        "GATE-DF-1",
        "consumer = \"M0-exit\"\ngate = \"GATE-DF-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0\"\nrequired_keys = [\"key-a\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );

    let rep = evaluate_milestone("M0", &dir, None).unwrap();
    eprintln!("exit_receipt_defects_attributed: {rep:?}");
    assert_eq!(
        rep.verdict,
        ExitVerdict::Met,
        "use decided on bead A's valid receipt alone"
    );
    assert!(rep.uses[0].met);
    let defects = &rep.uses[0].receipt_defects;
    assert_eq!(
        defects.len(),
        4,
        "expected 4 attributed defects: {defects:?}"
    );

    let find = |path: &str| defects.iter().find(|d| d.receipt_path == path).unwrap();
    assert_eq!(find(&p_undecl).defect, ReceiptDefectKind::UndeclaredKey);
    assert_eq!(find(&p_undecl).filer.as_deref(), Some("BD-1002"));
    assert_eq!(
        find(&p_link).defect,
        ReceiptDefectKind::UnresolvedEvidenceLink
    );
    assert_eq!(find(&p_link).filer.as_deref(), Some("BD-1002"));
    assert_eq!(find(p_parse).defect, ReceiptDefectKind::ParseFailed);
    assert_eq!(find(p_parse).filer, None);
    assert_eq!(find(&p_wrong).defect, ReceiptDefectKind::WrongFiler);
}

/// Test 16: `exit-eval M0-fixture --ledger <copy>` writes decisions and report
/// only under `<copy>`, leaving the committed fixture ledger digest unchanged.
#[test]
fn exit_scratch_ledger_only() {
    let orig = repo_root().join("fixtures/exit_eval/m0_fixture");
    let before = recursive_dir_digest(&orig);
    let scratch = fresh_ledger("scratch-only").join("m0_fixture_copy");
    copy_dir_recursive(&orig, &scratch);

    let args = vec![
        "M0-fixture".to_owned(),
        "--ledger".to_owned(),
        scratch.to_string_lossy().into_owned(),
    ];
    let (code, stdout, stderr) = run_cli_args(&args);
    eprintln!("exit_scratch_ledger_only: code={code}, stderr={stderr}");
    assert_eq!(code, EXIT_REPORT_WRITTEN);
    let rep: ExitEvalReport = serde_json::from_str(&stdout).unwrap();
    assert_eq!(rep.milestone, "M0-fixture");
    assert_eq!(rep.uses.len(), 3);
    assert!(scratch.join("reports/exit-eval-M0-fixture.json").is_file());
    assert_eq!(
        recursive_dir_digest(&orig),
        before,
        "original committed fixture ledger must never be touched"
    );
}

/// Test 17: report verdict is `Unmet` with one unmet use, then `Met`, and is
/// byte-identical across two runs on the same ledger.
#[test]
fn exit_report_verdict() {
    let dir = fresh_ledger("report-verdict");
    add_key_file(&dir, "GATE-RV-1", &[("k1", "BD-1001")], &[]);
    add_key_file(&dir, "GATE-RV-2", &[("k2", "BD-1001")], &[]);
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-RV-1",
            date: "2026-12-03",
            check: "k1",
            filer: "BD-1001",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_use(
        &dir,
        "M0-exit",
        "GATE-RV-1",
        "consumer = \"M0-exit\"\ngate = \"GATE-RV-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0\"\nrequired_keys = [\"k1\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );
    add_use(
        &dir,
        "M0-exit",
        "GATE-RV-2",
        "consumer = \"M0-exit\"\ngate = \"GATE-RV-2\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0\"\nrequired_keys = [\"k2\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );

    let p1 = dir.join("r1.json");
    let p2 = dir.join("r2.json");
    let r1 = evaluate_milestone("M0", &dir, Some(&p1)).unwrap();
    let r2 = evaluate_milestone("M0", &dir, Some(&p2)).unwrap();
    assert_eq!(r1.verdict, ExitVerdict::Unmet);
    assert_eq!(r1.uses.iter().filter(|u| !u.met).count(), 1);
    assert_eq!(r1, r2);
    assert_eq!(
        fs::read(&p1).unwrap(),
        fs::read(&p2).unwrap(),
        "report JSON must be byte-identical across two runs on the same ledger"
    );

    // Second ledger where both uses are met.
    let dir_met = fresh_ledger("report-verdict-met");
    add_key_file(&dir_met, "GATE-RV-1", &[("k1", "BD-1001")], &[]);
    add_key_file(&dir_met, "GATE-RV-2", &[("k2", "BD-1001")], &[]);
    add_receipt(
        &dir_met,
        &ReceiptOpts {
            gate: "GATE-RV-1",
            date: "2026-12-03",
            check: "k1",
            filer: "BD-1001",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_receipt(
        &dir_met,
        &ReceiptOpts {
            gate: "GATE-RV-2",
            date: "2026-12-03",
            check: "k2",
            filer: "BD-1001",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_use(
        &dir_met,
        "M0-exit",
        "GATE-RV-1",
        "consumer = \"M0-exit\"\ngate = \"GATE-RV-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0\"\nrequired_keys = [\"k1\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );
    add_use(
        &dir_met,
        "M0-exit",
        "GATE-RV-2",
        "consumer = \"M0-exit\"\ngate = \"GATE-RV-2\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0\"\nrequired_keys = [\"k2\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );
    let m1 = dir_met.join("m1.json");
    let m2 = dir_met.join("m2.json");
    let rm1 = evaluate_milestone("M0", &dir_met, Some(&m1)).unwrap();
    let rm2 = evaluate_milestone("M0", &dir_met, Some(&m2)).unwrap();
    assert_eq!(rm1.verdict, ExitVerdict::Met);
    assert_eq!(rm1, rm2);
    assert_eq!(fs::read(&m1).unwrap(), fs::read(&m2).unwrap());
}

/// Test 18: `CheckKind::to_claim_type` across all 8 variants equals BD-0019.1's
/// published `fixtures/gauge/claim_type_mapping.toml` (BD-0019.1 places the table
/// under `fixtures/gauge/` rather than `fixtures/permanent/` because `permanent/`
/// is reserved for §39.5 counterexample directories).
#[test]
fn check_kind_claim_type_table() {
    let path = repo_root().join("fixtures/gauge/claim_type_mapping.toml");
    let raw = fs::read_to_string(&path).expect("read claim_type_mapping.toml");
    let doc: toml::Table = raw.parse().expect("parse claim_type_mapping.toml");
    let rows = doc["row"].as_array().expect("[[row]] array");
    assert_eq!(rows.len(), CheckKind::ALL.len());

    let partner = PartnerId::new(7);
    for row in rows {
        let ck_str = row["check_kind"].as_str().unwrap();
        let ct_str = row["claim_type"].as_str().unwrap();
        let requires_partner = row
            .get("requires_partner")
            .and_then(toml::Value::as_bool)
            .unwrap_or(false);
        let ck = CheckKind::parse_str(ck_str).unwrap();
        let expected = match ct_str {
            "KnownAnswer" => Some(ClaimType::KnownAnswer),
            "Parity" => Some(ClaimType::Parity),
            "ValidatedScoped(Holdout)" => Some(ClaimType::ValidatedScoped(PublicLeg::Holdout)),
            "ValidatedScoped(Prospective)" => {
                Some(ClaimType::ValidatedScoped(PublicLeg::Prospective))
            }
            "Reconciliation" => Some(ClaimType::Reconciliation { partner }),
            "Performance" => Some(ClaimType::Performance),
            "none" => None,
            other => panic!("unexpected claim_type label `{other}`"),
        };
        if requires_partner {
            assert!(
                ck.to_claim_type(None).is_err(),
                "{ck_str} must require PartnerId"
            );
            assert_eq!(ck.to_claim_type(Some(partner)).unwrap(), expected);
        } else {
            assert_eq!(ck.to_claim_type(None).unwrap(), expected);
            assert!(
                ck.to_claim_type(Some(partner)).is_err(),
                "{ck_str} must reject unexpected PartnerId"
            );
        }
    }
    eprintln!(
        "check_kind_claim_type_table: verified all 8 CheckKind rows against {}",
        path.display()
    );
}

/// Regression: a superseded `Pass` receipt cannot satisfy a use once a newer
/// `Fail` receipt supersedes it via `supersedes` / `_index.jsonl` (§40.1 rule 6).
#[test]
fn exit_superseded_pass_excluded() {
    let dir = fresh_ledger("superseded");
    add_key_file(&dir, "GATE-SUP-1", &[("k1", "BD-1001")], &[]);
    let old_rel = add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-SUP-1",
            date: "2026-12-01",
            check: "k1",
            filer: "BD-1001",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-SUP-1",
            date: "2026-12-03",
            check: "k1",
            filer: "BD-1001",
            verdict_toml: "verdict = \"Fail\"",
            extra_top: &format!("supersedes = \"{old_rel}\""),
            create_evidence: true,
            ..Default::default()
        },
    );
    // Avoid duplicate `supersedes` key by keeping the fixture valid: write the
    // superseding receipt cleanly with one `supersedes` line.
    let new_path = dir.join("gates/GATE-SUP-1/2026-12-03-k1.md");
    let fixed = fs::read_to_string(&new_path)
        .unwrap()
        .replacen("supersedes = \"\"\n", "", 1);
    fs::write(&new_path, fixed).unwrap();

    add_use(
        &dir,
        "M0-exit",
        "GATE-SUP-1",
        "consumer = \"M0-exit\"\ngate = \"GATE-SUP-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0\"\nrequired_keys = [\"k1\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );

    let rep = evaluate_milestone("M0", &dir, None).unwrap();
    eprintln!("exit_superseded_pass_excluded: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);
    assert!(!rep.uses[0].met);
    assert_eq!(rep.uses[0].decision.verdict, Verdict::Fail);
}

/// Regression: `PartnerOperatingScope`, `required_kind`, and `require_n_rule_met`
/// are strictly enforced on receipt eligibility (ID-40 / §40.2 / MF-18).
#[test]
fn exit_partner_operating_and_kind_and_power() {
    let dir = fresh_ledger("partner-kind-power");
    add_key_file(&dir, "GATE-REC-1", &[("rec", "BD-1001")], &[]);
    let adm_good = "blake3:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let adm_bad = "blake3:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    // Wrong partner (partner=8 instead of 7) and wrong admission digest.
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-REC-1",
            date: "2026-12-01",
            check: "rec",
            filer: "BD-1001",
            scope_lines: &format!(
                "Profile = \"core/reference\"\n[scope.partner_operating]\npartner = 8\ncompartment = 1\nadmission = \"{adm_good}\""
            ),
            create_evidence: true,
            ..Default::default()
        },
    );
    // Patch kind -> Reconciliation on the wrong-partner receipt.
    let p1 = dir.join("gates/GATE-REC-1/2026-12-01-rec.md");
    fs::write(
        &p1,
        fs::read_to_string(&p1)
            .unwrap()
            .replace("kind = \"Integrity\"", "kind = \"Reconciliation\""),
    )
    .unwrap();

    // Right partner, wrong admission (agreement revision), underpowered n_rule.
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-REC-1",
            date: "2026-12-02",
            check: "rec",
            filer: "BD-1001",
            scope_lines: &format!(
                "Profile = \"core/reference\"\n[scope.partner_operating]\npartner = 7\ncompartment = 1\nadmission = \"{adm_bad}\""
            ),
            create_evidence: true,
            ..Default::default()
        },
    );
    let p2 = dir.join("gates/GATE-REC-1/2026-12-02-rec.md");
    fs::write(
        &p2,
        fs::read_to_string(&p2)
            .unwrap()
            .replace("kind = \"Integrity\"", "kind = \"Reconciliation\""),
    )
    .unwrap();

    // Right partner + right admission, but synthetic non-Reconciliation kind.
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-REC-1",
            date: "2026-12-03",
            check: "rec",
            filer: "BD-1001",
            scope_lines: &format!(
                "Profile = \"core/reference\"\n[scope.partner_operating]\npartner = 7\ncompartment = 1\nadmission = \"{adm_good}\""
            ),
            create_evidence: true,
            ..Default::default()
        },
    );

    let use_fm = format!(
        "consumer = \"M0-exit\"\ngate = \"GATE-REC-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"partner recon\"\nrequired_keys = [\"rec\"]\nrule = \"all-of\"\nrequired_kind = \"Reconciliation\"\nrequire_n_rule_met = true\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"\n[scope_selector.partner_operating]\npartner = 7\ncompartment = 1\nadmission = \"{adm_good}\""
    );
    add_use(&dir, "M0-exit", "GATE-REC-1", &use_fm);

    let r_bad = evaluate_milestone("M0", &dir, None).unwrap();
    eprintln!("exit_partner_operating_and_kind_and_power (unmet): {r_bad:?}");
    assert_eq!(r_bad.verdict, ExitVerdict::Unmet);
    assert!(!r_bad.uses[0].met);

    // Properly bound control with Reconciliation kind + n_rule.met = true -> Met.
    let dir_ok = fresh_ledger("partner-kind-power-ok");
    add_key_file(&dir_ok, "GATE-REC-1", &[("rec", "BD-1001")], &[]);
    add_receipt(
        &dir_ok,
        &ReceiptOpts {
            gate: "GATE-REC-1",
            date: "2026-12-03",
            check: "rec",
            filer: "BD-1001",
            scope_lines: &format!(
                "Profile = \"core/reference\"\n[scope.partner_operating]\npartner = 7\ncompartment = 1\nadmission = \"{adm_good}\""
            ),
            create_evidence: true,
            ..Default::default()
        },
    );
    let pok = dir_ok.join("gates/GATE-REC-1/2026-12-03-rec.md");
    let txt = fs::read_to_string(&pok)
        .unwrap()
        .replace("kind = \"Integrity\"", "kind = \"Reconciliation\"")
        .replace(
            "+++\n\n#",
            "\n[n_rule]\npairs = 200\ns_delta = \"1/10\"\nhalf_width = \"1/20\"\nmet = true\nachieved = \"1/25\"\n+++\n\n#",
        );
    fs::write(&pok, txt).unwrap();
    add_use(&dir_ok, "M0-exit", "GATE-REC-1", &use_fm);

    let r_ok = evaluate_milestone("M0", &dir_ok, None).unwrap();
    eprintln!("exit_partner_operating_and_kind_and_power (met): {r_ok:?}");
    assert_eq!(r_ok.verdict, ExitVerdict::Met);
    assert!(r_ok.uses[0].met);
}

/// Regression: `evaluate_milestone_at` evaluates at a historical ledger position
/// without seeing receipts or defective receipts committed at later positions.
#[test]
fn exit_historical_position_cut() {
    let dir = fresh_ledger("hist-pos");
    add_key_file(&dir, "GATE-HP-1", &[("k1", "BD-1001")], &[]);
    add_use(
        &dir,
        "M0-exit",
        "GATE-HP-1",
        "consumer = \"M0-exit\"\ngate = \"GATE-HP-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0\"\nrequired_keys = [\"k1\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );
    // Position 1 is the use file; positions 2 & 3 are the evidence + receipt;
    // position 4 is a later unparseable receipt that must stay invisible at pos=1.
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-HP-1",
            date: "2026-12-03",
            check: "k1",
            filer: "BD-1001",
            create_evidence: true,
            ..Default::default()
        },
    );
    write_indexed(
        &dir,
        "gates/GATE-HP-1/2026-12-04-future-broken.md",
        "+++\nnot = valid = toml [[\n+++\n",
    );

    let r_early = evaluate_milestone_at("M0", &dir, None, Some(1)).unwrap();
    eprintln!("exit_historical_position_cut (pos=1): {r_early:?}");
    assert_eq!(r_early.position, 1);
    assert_eq!(r_early.verdict, ExitVerdict::Unmet);
    assert!(!r_early.uses[0].met);
    assert!(
        r_early.uses[0].receipt_defects.is_empty(),
        "defective receipt committed at pos=4 must not leak into pos=1 evaluation: {:?}",
        r_early.uses[0].receipt_defects
    );

    // Fresh copy evaluated at head (pos=4) sees both the valid pos=3 receipt and pos=4 defect.
    let dir2 = fresh_ledger("hist-pos-head");
    copy_dir_recursive(&dir, &dir2);
    add_use(
        &dir2,
        "M0-exit",
        "GATE-HP-1",
        "consumer = \"M0-exit\"\ngate = \"GATE-HP-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0\"\nrequired_keys = [\"k1\"]\nrule = \"all-of\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nProfile = \"core/reference\"",
    );
    let r_head = evaluate_milestone_at("M0", &dir2, None, Some(4)).unwrap();
    assert_eq!(r_head.position, 4);
    assert_eq!(r_head.verdict, ExitVerdict::Met);
    assert_eq!(r_head.uses[0].receipt_defects.len(), 1);
    assert_eq!(
        r_head.uses[0].receipt_defects[0].defect,
        ReceiptDefectKind::ParseFailed
    );
}

/// Regression: on a multi-key gate, a receipt for an unrelated check key with a
/// different scope/build/kind must not pollute another use's `UnsatisfiedPredicate`.
#[test]
fn exit_unrelated_key_does_not_pollute_predicate() {
    let dir = fresh_ledger("unrelated-key");
    add_key_file(
        &dir,
        "GATE-MK-1",
        &[("k-us", "BD-1001"), ("k-ca", "BD-1001")],
        &[],
    );
    // Unrelated key `k-ca` has Jurisdiction=CA and different build commit.
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-MK-1",
            date: "2026-12-03",
            check: "k-ca",
            commit: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            filer: "BD-1001",
            scope_lines: "Jurisdiction = \"CA\"",
            create_evidence: true,
            ..Default::default()
        },
    );
    // Required key `k-us` has right Jurisdiction=US and build commit, but Fail verdict.
    add_receipt(
        &dir,
        &ReceiptOpts {
            gate: "GATE-MK-1",
            date: "2026-12-03",
            check: "k-us",
            commit: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            filer: "BD-1001",
            scope_lines: "Jurisdiction = \"US\"",
            verdict_toml: "verdict = \"Fail\"",
            create_evidence: true,
            ..Default::default()
        },
    );
    add_use(
        &dir,
        "M0-exit",
        "GATE-MK-1",
        "consumer = \"M0-exit\"\ngate = \"GATE-MK-1\"\nspec_revision = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"\ntrigger = \"M0\"\nrequired_keys = [\"k-us\"]\nrule = \"all-of\"\nrequired_build = \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\npermitted_dispositions = [\"Pass\"]\nfallback_witness = \"\"\nfiler = \"BD-1001\"\n[scope_selector]\nJurisdiction = \"US\"",
    );

    let rep = evaluate_milestone("M0", &dir, None).unwrap();
    eprintln!("exit_unrelated_key_does_not_pollute_predicate: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);
    assert!(!rep.uses[0].met);
    assert_eq!(rep.uses[0].decision.verdict, Verdict::Fail);
    let unsat = rep.uses[0].unsatisfied.as_ref().unwrap();
    assert!(
        !unsat
            .missing
            .contains(&MissingItem::Scope(ScopeAxis::Jurisdiction)),
        "unrelated key `k-ca` must not pollute `k-us` with Scope(Jurisdiction): {:?}",
        unsat.missing
    );
    assert!(
        !unsat
            .missing
            .iter()
            .any(|m| matches!(m, MissingItem::Disposition(s) if s.contains("producer build"))),
        "unrelated key `k-ca` must not pollute `k-us` with build mismatch: {:?}",
        unsat.missing
    );
}
