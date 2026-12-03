#!/usr/bin/env bash
# BD-0050 (`frr-rlt.4`) e2e: Harness self-test and log validator
# (plan §31.17 PO-CAB-10, §40.1 rules 1/4/9, §40.2, §45.2).
#
# Runs under `e2e/lib/runner.sh` (BD-0049) and validates through
# `frr-harness validate-log` (BD-0048). Every step is an `e2e_artifact_step`
# over plain child processes (CV-8).
#
# Steps (denominator 15, bead BD-0050):
#   1.    fixture_ledger_digest           committed fixtures/selftest/ledger digest
#   2a-d. example_{template,runner,validator,exit_eval}
#                                         controlled fixture commands matching committed goldens
#   3a-h. malformed_{1..8}_*              all 8 BD-0048 negative log cases driven through the
#                                         runner -> each Invalid(<rule>/<kind>)
#   4.    exit_eval_selftest_ledger       exit evaluator over fixture ledger (cases 3-17, 20 uses)
#   5.    exit_eval_rerun_idempotent      rerun leaves all 20 decision files & report byte-identical
#
# Planted negative control:
#   E2E_PLANT=stale_golden  plants a stale golden digest on step 2 (`example_template`);
#                           must exit 2 with `example_template` first failing.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

case "${E2E_PLANT:-}" in
  ""|stale_golden)
    ;;
  *)
    echo "[harness_selftest] unknown E2E_PLANT=${E2E_PLANT} (expected unset or stale_golden)" >&2
    exit 3
    ;;
esac

FIXTURE_LEDGER="$E2E_REPO/fixtures/selftest/ledger"
GOLDENS_JSON="$E2E_REPO/fixtures/selftest/examples/goldens.json"
OUTER_PLANT="${E2E_PLANT:-}"

P_LEDGER='ledger_digest == "sha256:47874ad3949e910ae5453cb3ae9a42c01652436ab6969b1d0f8c1afe5e81111f" && use_count == 20'
P_EX_TPL='golden_matched == true && actual_digest == "sha256:b5cd2398dd0daa91fc0e77a32fb36f25b7028573764119d546f9e5471290eace"'
P_EX_RUN='golden_matched == true && actual_digest == "sha256:8ddb7373bf00931191b458e5f23cd025b82020f043b258d258af40e11d6435bc"'
P_EX_VAL='golden_matched == true && actual_digest == "sha256:9d87ec44391c6f5820ea70df6bf9cf1a8789d21af2a496442043757408e83e75"'
P_EX_EXIT='golden_matched == true && actual_digest == "sha256:686a7a6ec4026df798c466397f540325c3fea4e92f8565760d19672902893bd8"'
P_MAL1='verdict == "Invalid" && rule == "V1" && kind == "missing_field" && all_five_tags_invalid == true && validator_exit == 3'
P_MAL2='verdict == "Invalid" && rule == "V5" && kind == "zero_steps" && validator_exit == 3'
P_MAL3='verdict == "Invalid" && rule == "V3" && kind == "summary_count" && validator_exit == 3'
P_MAL4='verdict == "Invalid" && rule == "V2" && kind == "missing_step" && validator_exit == 3'
P_MAL5='verdict == "Invalid" && rule == "V6" && kind == "digest" && validator_exit == 3'
P_MAL6='verdict == "Invalid" && rule == "V4" && kind == "totals" && validator_exit == 3'
P_MAL7='verdict == "Invalid" && rule == "V8" && kind == "cab_exit_code_one" && validator_exit == 3'
P_MAL8='verdict == "Invalid" && rule == "V10" && kind == "projection_mismatch" && validator_exit == 3'
P_EVAL='decision_set_digest == "sha256:315258d5f48a6e0fd393885e7b06cf972a6005153245620b5aaafe1acfab12f6" && use_count == 20 && defect_count == 0 && verdict == "Unmet"'
P_RERUN='bytes_identical == true && decisions_added == 0 && report_byte_identical == true && committed_digest == "sha256:47874ad3949e910ae5453cb3ae9a42c01652436ab6969b1d0f8c1afe5e81111f"'

e2e_plan --spec - <<'JSON'
{
  "bead": "BD-0050",
  "self_test": false,
  "steps": [
    {
      "step": "fixture_ledger_digest",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/fixture_ledger_digest/result.json",
      "predicate": "ledger_digest == \"sha256:47874ad3949e910ae5453cb3ae9a42c01652436ab6969b1d0f8c1afe5e81111f\" && use_count == 20"
    },
    {
      "step": "example_template",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/example_template/result.json",
      "predicate": "golden_matched == true && actual_digest == \"sha256:b5cd2398dd0daa91fc0e77a32fb36f25b7028573764119d546f9e5471290eace\""
    },
    {
      "step": "example_runner",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/example_runner/result.json",
      "predicate": "golden_matched == true && actual_digest == \"sha256:8ddb7373bf00931191b458e5f23cd025b82020f043b258d258af40e11d6435bc\""
    },
    {
      "step": "example_validator",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/example_validator/result.json",
      "predicate": "golden_matched == true && actual_digest == \"sha256:9d87ec44391c6f5820ea70df6bf9cf1a8789d21af2a496442043757408e83e75\""
    },
    {
      "step": "example_exit_eval",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/example_exit_eval/result.json",
      "predicate": "golden_matched == true && actual_digest == \"sha256:686a7a6ec4026df798c466397f540325c3fea4e92f8565760d19672902893bd8\""
    },
    {
      "step": "malformed_1_missing_field",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/malformed_1_missing_field/result.json",
      "predicate": "verdict == \"Invalid\" && rule == \"V1\" && kind == \"missing_field\" && all_five_tags_invalid == true && validator_exit == 3"
    },
    {
      "step": "malformed_2_zero_step",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/malformed_2_zero_step/result.json",
      "predicate": "verdict == \"Invalid\" && rule == \"V5\" && kind == \"zero_steps\" && validator_exit == 3"
    },
    {
      "step": "malformed_3_dup_summary",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/malformed_3_dup_summary/result.json",
      "predicate": "verdict == \"Invalid\" && rule == \"V3\" && kind == \"summary_count\" && validator_exit == 3"
    },
    {
      "step": "malformed_4_omitted_step",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/malformed_4_omitted_step/result.json",
      "predicate": "verdict == \"Invalid\" && rule == \"V2\" && kind == \"missing_step\" && validator_exit == 3"
    },
    {
      "step": "malformed_5_bad_digest",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/malformed_5_bad_digest/result.json",
      "predicate": "verdict == \"Invalid\" && rule == \"V6\" && kind == \"digest\" && validator_exit == 3"
    },
    {
      "step": "malformed_6_inconsistent_totals",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/malformed_6_inconsistent_totals/result.json",
      "predicate": "verdict == \"Invalid\" && rule == \"V4\" && kind == \"totals\" && validator_exit == 3"
    },
    {
      "step": "malformed_7_exit_code_one",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/malformed_7_exit_code_one/result.json",
      "predicate": "verdict == \"Invalid\" && rule == \"V8\" && kind == \"cab_exit_code_one\" && validator_exit == 3"
    },
    {
      "step": "malformed_8_sampled_vs_full",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/malformed_8_sampled_vs_full/result.json",
      "predicate": "verdict == \"Invalid\" && rule == \"V10\" && kind == \"projection_mismatch\" && validator_exit == 3"
    },
    {
      "step": "exit_eval_selftest_ledger",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/exit_eval_selftest_ledger/result.json",
      "predicate": "decision_set_digest == \"sha256:315258d5f48a6e0fd393885e7b06cf972a6005153245620b5aaafe1acfab12f6\" && use_count == 20 && defect_count == 0 && verdict == \"Unmet\""
    },
    {
      "step": "exit_eval_rerun_idempotent",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/exit_eval_rerun_idempotent/result.json",
      "predicate": "bytes_identical == true && decisions_added == 0 && report_byte_identical == true && committed_digest == \"sha256:47874ad3949e910ae5453cb3ae9a42c01652436ab6969b1d0f8c1afe5e81111f\""
    }
  ]
}
JSON

HELPER="$E2E_RUN_DIR/selftest_step.py"
cat > "$HELPER" <<'PY'
import hashlib, json, os, shutil, subprocess, sys, tomllib

STALE_GOLDEN = "sha256:000000000000000000000000000000000000000000000000000000000000dead"


def sha256_str(data: bytes) -> str:
    return "sha256:" + hashlib.sha256(data).hexdigest()


def canonical_json(obj) -> bytes:
    return (json.dumps(obj, indent=2, sort_keys=True) + "\n").encode("utf-8")


def write_json(path: str, obj) -> None:
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(canonical_json(obj))


def dir_sha256(root: str) -> str:
    entries = []
    for dp, dn, fn in os.walk(root):
        dn.sort()
        for f in sorted(fn):
            if f == ".DS_Store":
                continue
            p = os.path.join(dp, f)
            rel = os.path.relpath(p, root).replace("\\", "/")
            entries.append((rel, open(p, "rb").read()))
    entries.sort()
    h = hashlib.sha256()
    for rel, data in entries:
        h.update(rel.encode("utf-8") + b"\0" + len(data).to_bytes(8, "big") + data)
    return "sha256:" + h.hexdigest()


def parse_front_matter(path: str):
    text = open(path, encoding="utf-8").read()
    parts = text.split("+++\n", 2)
    body = parts[1]
    if body.endswith("+++"):
        body = body[:-3]
    return tomllib.loads(body)


def clean_env():
    env = dict(os.environ)
    env.pop("E2E_PLANT", None)
    return env


def run_bin(bin_path, args, *, cwd=None, stdin_text=None, check=True):
    return subprocess.run(
        [bin_path] + args,
        cwd=cwd,
        input=stdin_text,
        text=True,
        capture_output=True,
        env=clean_env(),
        check=check,
    )


def build_runner_art_run(bin_path, run_dir, steps):
    os.makedirs(run_dir, exist_ok=True)
    spec = {
        "run_id": os.path.basename(run_dir),
        "script": "selftest_malformed",
        "bead": "BD-0050",
        "self_test": False,
        "steps": steps,
    }
    run_bin(bin_path, ["e2e", "plan", run_dir, "--spec", "-"], stdin_text=json.dumps(spec))
    for st in steps:
        obj = st["object"]
        with open(os.path.join(run_dir, obj), "w", encoding="utf-8") as f:
            f.write('{"ok":true}\n')
        run_bin(bin_path, ["e2e", "artifact-step", run_dir, st["step"], obj, 'ok == true'])
    run_bin(bin_path, ["e2e", "finish", run_dir])


def read_jsonl(run_dir):
    return [
        json.loads(line)
        for line in open(os.path.join(run_dir, "log.jsonl"), encoding="utf-8")
        if line.strip()
    ]


def write_jsonl(run_dir, recs):
    with open(os.path.join(run_dir, "log.jsonl"), "w", encoding="utf-8") as f:
        for r in recs:
            f.write(json.dumps(r) + "\n")


def validate_dir(bin_path, run_dir):
    proc = run_bin(bin_path, ["validate-log", run_dir], check=False)
    rep = json.loads(proc.stdout)
    v = rep["verdict"]
    first = v.get("first", {}) if isinstance(v, dict) else {}
    return {
        "validator_exit": proc.returncode,
        "verdict": v.get("verdict", ""),
        "rule": first.get("rule", ""),
        "kind": first.get("kind", ""),
        "detail": first.get("detail", ""),
    }


mode = sys.argv[1]
out_path = sys.argv[2]
repo = sys.argv[3]
bin_path = sys.argv[4]

if mode == "fixture_ledger_digest":
    ledger = sys.argv[5]
    uses_dir = os.path.join(ledger, "uses", "selftest")
    uses = sorted(f for f in os.listdir(uses_dir) if f.endswith(".md"))
    write_json(out_path, {
        "ledger_digest": dir_sha256(ledger),
        "use_count": len(uses),
        "uses": uses,
    })

elif mode == "example_template":
    work_dir, goldens_path, plant = sys.argv[5:8]
    goldens = json.load(open(goldens_path, encoding="utf-8"))
    expected = STALE_GOLDEN if plant == "stale_golden" else goldens["examples"]["example_template"]
    tpl_path = os.path.join(repo, "e2e", "_template.sh")
    subprocess.run(["bash", "-n", tpl_path], check=True)
    tpl_txt = open(tpl_path, encoding="utf-8").read()
    j0 = tpl_txt.index("<<'JSON'\n") + len("<<'JSON'\n")
    j1 = tpl_txt.index("\nJSON", j0)
    tpl_spec = json.loads(tpl_txt[j0:j1])
    tpl_steps = [s["step"] for s in tpl_spec["steps"]]
    run_dir = os.path.join(work_dir, "tpl_run")
    stub_frr = os.path.join(repo, "crates/frr-harness/fixtures/e2e/bin/frr")
    spec = {
        "bead": "BD-0050",
        "self_test": True,
        "frr_binary": "crates/frr-harness/fixtures/e2e/bin/frr",
        "steps": tpl_spec["steps"],
    }
    run_bin(bin_path, ["e2e", "plan", run_dir, "--spec", "-", "--script", "template_example", "--run-id", "tpl-01"], stdin_text=json.dumps(spec))
    run_bin(bin_path, ["e2e", "cab-step", run_dir, "cab_happy_path", "--", stub_frr, "flags"])
    run_bin(bin_path, ["e2e", "cab-step", run_dir, "cab_expected_refusal", "--", stub_frr, "check-refusal"])
    src_art = os.path.join(work_dir, "sample_ok.json")
    os.makedirs(work_dir, exist_ok=True)
    open(src_art, "w", encoding="utf-8").write('{"status":"ok"}\n')
    run_bin(bin_path, ["e2e", "artifact-step", run_dir, "artifact_check", "report.json", 'status == "ok" && child_exit == 0', "--", "cp", src_art, os.path.join(run_dir, "report.json")])
    run_bin(bin_path, ["e2e", "finish", run_dir])
    vrep = json.loads(run_bin(bin_path, ["validate-log", run_dir]).stdout)
    recs = {r.get("step", r["tag"]): r for r in vrep["records"]}
    summary = {
        "artifact_verdict": recs["artifact_check"]["verdict"],
        "cab_happy_flags": recs["cab_happy_path"]["flags"],
        "cab_happy_verdict": recs["cab_happy_path"]["verdict"],
        "cab_refusal_code": recs["cab_expected_refusal"]["refusal_code"],
        "cab_refusal_exit": recs["cab_expected_refusal"]["exit_code"],
        "cab_refusal_verdict": recs["cab_expected_refusal"]["verdict"],
        "denominator": recs["summary"]["denominator"],
        "passed": recs["summary"]["passed"],
        "template_steps": tpl_steps,
        "validator_met": vrep["verdict"]["met"],
        "validator_verdict": vrep["verdict"]["verdict"],
    }
    actual = sha256_str(canonical_json(summary))
    write_json(out_path, {
        "example": "example_template",
        "expected_golden": expected,
        "actual_digest": actual,
        "golden_matched": actual == expected,
    })

elif mode == "example_runner":
    work_dir, goldens_path = sys.argv[5:7]
    goldens = json.load(open(goldens_path, encoding="utf-8"))
    expected = goldens["examples"]["example_runner"]
    os.makedirs(work_dir, exist_ok=True)
    help_out = run_bin(bin_path, ["e2e", "--help"]).stdout.encode("utf-8")
    cm_out = os.path.join(work_dir, "check_manifest.json")
    run_bin(bin_path, ["e2e", "check-manifest", "crates/frr-harness/fixtures/e2e/manifest.json", cm_out], cwd=repo)
    cm_rep = json.load(open(cm_out, encoding="utf-8"))
    summary = {
        "all_matched": cm_rep["all_matched"],
        "checked_count": cm_rep["checked_count"],
        "entries": cm_rep["entries"],
        "help_sha256": sha256_str(help_out),
        "manifest": cm_rep["manifest"],
        "mismatches": cm_rep["mismatches"],
    }
    actual = sha256_str(canonical_json(summary))
    write_json(out_path, {
        "example": "example_runner",
        "expected_golden": expected,
        "actual_digest": actual,
        "golden_matched": actual == expected,
    })

elif mode == "example_validator":
    goldens_path = sys.argv[5]
    goldens = json.load(open(goldens_path, encoding="utf-8"))
    expected = goldens["examples"]["example_validator"]
    help_out = run_bin(bin_path, ["--help"]).stdout.encode("utf-8")
    v_rep = json.loads(run_bin(bin_path, ["validate-log", "fixtures/selftest/examples/valid_run"], cwd=repo).stdout)
    summary = {
        "exit_code": v_rep["exit_code"],
        "help_sha256": sha256_str(help_out),
        "plan_bead": v_rep["plan_bead"],
        "record_count": len(v_rep["records"]),
        "verdict": v_rep["verdict"],
    }
    actual = sha256_str(canonical_json(summary))
    write_json(out_path, {
        "example": "example_validator",
        "expected_golden": expected,
        "actual_digest": actual,
        "golden_matched": actual == expected,
    })

elif mode == "example_exit_eval":
    work_dir, goldens_path = sys.argv[5:7]
    goldens = json.load(open(goldens_path, encoding="utf-8"))
    expected = goldens["examples"]["example_exit_eval"]
    help_out = run_bin(bin_path, ["exit-eval", "--help"]).stdout.encode("utf-8")
    m0_scratch = os.path.join(work_dir, "m0_fixture")
    shutil.copytree(os.path.join(repo, "fixtures/exit_eval/m0_fixture"), m0_scratch)
    rep_path = os.path.join(work_dir, "m0_report.json")
    run_bin(bin_path, ["exit-eval", "M0-fixture", "--ledger", m0_scratch, "--report", rep_path])
    rep_bytes = open(rep_path, "rb").read()
    rep = json.loads(rep_bytes)
    summary = {
        "help_sha256": sha256_str(help_out),
        "milestone": rep["milestone"],
        "position": rep["position"],
        "report_sha256": sha256_str(rep_bytes),
        "use_count": len(rep["uses"]),
        "verdict": rep["verdict"],
    }
    actual = sha256_str(canonical_json(summary))
    write_json(out_path, {
        "example": "example_exit_eval",
        "expected_golden": expected,
        "actual_digest": actual,
        "golden_matched": actual == expected,
    })

elif mode == "malformed_1_missing_field":
    work_dir = sys.argv[5]
    stub_frr = os.path.join(repo, "crates/frr-harness/fixtures/e2e/bin/frr")
    tag_results = {}
    # cab_step
    d = os.path.join(work_dir, "cab")
    spec = {
        "run_id": "m1-cab", "script": "s", "bead": "BD-0050", "self_test": True,
        "frr_binary": "crates/frr-harness/fixtures/e2e/bin/frr",
        "steps": [{"step": "s1", "kind": "cab_step", "required": True, "expected_exit": 0, "predicate": "ok == true"}],
    }
    run_bin(bin_path, ["e2e", "plan", d, "--spec", "-"], stdin_text=json.dumps(spec))
    run_bin(bin_path, ["e2e", "cab-step", d, "s1", "--", stub_frr, "flags"])
    run_bin(bin_path, ["e2e", "finish", d])
    recs = read_jsonl(d); recs[0].pop("flags"); write_jsonl(d, recs)
    tag_results["cab_step"] = validate_dir(bin_path, d)
    # artifact_step
    d = os.path.join(work_dir, "art")
    build_runner_art_run(bin_path, d, [{"step": "s1", "kind": "artifact_step", "required": True, "object": "a.json", "predicate": "ok == true"}])
    recs = read_jsonl(d); recs[0].pop("object"); write_jsonl(d, recs)
    tag_results["artifact_step"] = validate_dir(bin_path, d)
    # runner_fault
    d = os.path.join(work_dir, "flt")
    spec = {"run_id": "m1-flt", "script": "s", "bead": "BD-0050", "self_test": False,
            "steps": [{"step": "s1", "kind": "artifact_step", "required": True, "object": "missing.json", "predicate": "ok == true"}]}
    run_bin(bin_path, ["e2e", "plan", d, "--spec", "-"], stdin_text=json.dumps(spec))
    run_bin(bin_path, ["e2e", "artifact-step", d, "s1", "missing.json", "ok == true"], check=False)
    recs = read_jsonl(d); recs[0].pop("phase"); write_jsonl(d, recs)
    tag_results["runner_fault"] = validate_dir(bin_path, d)
    # summary
    d = os.path.join(work_dir, "sum")
    build_runner_art_run(bin_path, d, [{"step": "s1", "kind": "artifact_step", "required": True, "object": "a.json", "predicate": "ok == true"}])
    recs = read_jsonl(d); recs[-1].pop("replay_refs"); write_jsonl(d, recs)
    tag_results["summary"] = validate_dir(bin_path, d)
    # interruption
    d = os.path.join(work_dir, "intr")
    spec = {"run_id": "m1-intr", "script": "s", "bead": "BD-0050", "self_test": False,
            "steps": [{"step": "s1", "kind": "artifact_step", "required": True, "object": "a.json", "predicate": "ok == true"}]}
    run_bin(bin_path, ["e2e", "plan", d, "--spec", "-"], stdin_text=json.dumps(spec))
    run_bin(bin_path, ["e2e", "interrupt", d, "SIGTERM", "--step", "s1", "--signal", "SIGTERM"], check=False)
    recs = read_jsonl(d); recs[0].pop("cause"); write_jsonl(d, recs)
    tag_results["interruption"] = validate_dir(bin_path, d)

    all_ok = all(
        r["verdict"] == "Invalid" and r["rule"] == "V1" and r["kind"] == "missing_field" and r["validator_exit"] == 3
        for r in tag_results.values()
    )
    out = dict(tag_results["cab_step"])
    out["all_five_tags_invalid"] = all_ok
    out["by_tag"] = tag_results
    write_json(out_path, out)

elif mode == "malformed_2_zero_step":
    d = sys.argv[5]
    build_runner_art_run(bin_path, d, [{"step": "s1", "kind": "artifact_step", "required": True, "object": "a.json", "predicate": "ok == true"}])
    plan = json.load(open(os.path.join(d, "plan.json"), encoding="utf-8"))
    plan["steps"] = []
    write_json(os.path.join(d, "plan.json"), plan)
    recs = read_jsonl(d)
    summ = recs[-1]; summ["denominator"] = 0; summ["passed"] = 0
    write_jsonl(d, [summ])
    write_json(out_path, validate_dir(bin_path, d))

elif mode == "malformed_3_dup_summary":
    d = sys.argv[5]
    build_runner_art_run(bin_path, d, [{"step": "s1", "kind": "artifact_step", "required": True, "object": "a.json", "predicate": "ok == true"}])
    recs = read_jsonl(d); recs.append(dict(recs[-1])); write_jsonl(d, recs)
    write_json(out_path, validate_dir(bin_path, d))

elif mode == "malformed_4_omitted_step":
    d = sys.argv[5]
    build_runner_art_run(bin_path, d, [
        {"step": "s1", "kind": "artifact_step", "required": True, "object": "a.json", "predicate": "ok == true"},
        {"step": "s2", "kind": "artifact_step", "required": True, "object": "b.json", "predicate": "ok == true"},
    ])
    recs = read_jsonl(d); del recs[1]; write_jsonl(d, recs)
    write_json(out_path, validate_dir(bin_path, d))

elif mode == "malformed_5_bad_digest":
    d = sys.argv[5]
    build_runner_art_run(bin_path, d, [{"step": "s1", "kind": "artifact_step", "required": True, "object": "a.json", "predicate": "ok == true"}])
    recs = read_jsonl(d); recs[0]["digest"] = "md5:not-registered"; write_jsonl(d, recs)
    write_json(out_path, validate_dir(bin_path, d))

elif mode == "malformed_6_inconsistent_totals":
    d = sys.argv[5]
    build_runner_art_run(bin_path, d, [{"step": "s1", "kind": "artifact_step", "required": True, "object": "a.json", "predicate": "ok == true"}])
    recs = read_jsonl(d); recs[-1]["passed"] = 0; write_jsonl(d, recs)
    write_json(out_path, validate_dir(bin_path, d))

elif mode == "malformed_7_exit_code_one":
    d = sys.argv[5]
    stub_frr = os.path.join(repo, "crates/frr-harness/fixtures/e2e/bin/frr")
    spec = {
        "run_id": "m7-exit1", "script": "s", "bead": "BD-0050", "self_test": True,
        "frr_binary": "crates/frr-harness/fixtures/e2e/bin/frr",
        "steps": [{"step": "cab_exit1", "kind": "cab_step", "required": True, "expected_exit": 0}],
    }
    run_bin(bin_path, ["e2e", "plan", d, "--spec", "-"], stdin_text=json.dumps(spec))
    run_bin(bin_path, ["e2e", "cab-step", d, "cab_exit1", "--", stub_frr, "exit-one"], check=False)
    run_bin(bin_path, ["e2e", "finish", d], check=False)
    write_json(out_path, validate_dir(bin_path, d))

elif mode == "malformed_8_sampled_vs_full":
    d = sys.argv[5]
    build_runner_art_run(bin_path, d, [{"step": "s1", "kind": "artifact_step", "required": True, "object": "a.json", "predicate": "ok == true"}])
    recs = read_jsonl(d)
    recs[-1]["replay_refs"] = [{
        "receipt_id": "rec-01",
        "projection_kind": "sampled_projection",
        "digest": "blake3:1111111111111111111111111111111111111111111111111111111111111111",
        "compared_against_kind": "full_trace",
        "compared_against_digest": "blake3:2222222222222222222222222222222222222222222222222222222222222222",
    }]
    write_jsonl(d, recs)
    write_json(out_path, validate_dir(bin_path, d))

elif mode == "exit_eval_selftest_ledger":
    fixture_dir, scratch_dir, report_path = sys.argv[5:8]
    shutil.copytree(fixture_dir, scratch_dir)
    run_bin(bin_path, ["exit-eval", "selftest", "--ledger", scratch_dir, "--report", report_path])
    rep_bytes = open(report_path, "rb").read()
    rep = json.loads(rep_bytes)
    defects = sum(len(u["receipt_defects"]) for u in rep["uses"])
    write_json(out_path, {
        "decision_set_digest": sha256_str(rep_bytes),
        "use_count": len(rep["uses"]),
        "defect_count": defects,
        "verdict": rep["verdict"],
        "position": rep["position"],
    })

elif mode == "exit_eval_rerun_idempotent":
    fixture_dir, scratch_dir, rep1_path, rep2_path = sys.argv[5:9]
    uses_dir = os.path.join(scratch_dir, "uses", "selftest")
    before_bytes = {}
    before_counts = {}
    for f in sorted(os.listdir(uses_dir)):
        if f.endswith(".md"):
            p = os.path.join(uses_dir, f)
            before_bytes[f] = open(p, "rb").read()
            before_counts[f] = len(parse_front_matter(p).get("decision", []))
    run_bin(bin_path, ["exit-eval", "selftest", "--ledger", scratch_dir, "--report", rep2_path])
    bytes_identical = True
    decisions_added = 0
    for f, old_b in before_bytes.items():
        p = os.path.join(uses_dir, f)
        if open(p, "rb").read() != old_b:
            bytes_identical = False
        new_c = len(parse_front_matter(p).get("decision", []))
        decisions_added += max(0, new_c - before_counts[f])
    write_json(out_path, {
        "bytes_identical": bytes_identical,
        "decisions_added": decisions_added,
        "report_byte_identical": open(rep1_path, "rb").read() == open(rep2_path, "rb").read(),
        "committed_digest": dir_sha256(fixture_dir),
    })

else:
    sys.stderr.write(f"unknown mode: {mode}\n")
    sys.exit(3)
PY

SCRATCH_LEDGER="$E2E_RUN_DIR/scratch_ledger"
RAW_REP1="$E2E_RUN_DIR/steps/exit_eval_selftest_ledger/report1.json"
RAW_REP2="$E2E_RUN_DIR/steps/exit_eval_rerun_idempotent/report2.json"

# 1. Fixture ledger digest
e2e_artifact_step fixture_ledger_digest steps/fixture_ledger_digest/result.json "$P_LEDGER" -- \
  python3 -I "$HELPER" fixture_ledger_digest "$E2E_RUN_DIR/steps/fixture_ledger_digest/result.json" \
  "$E2E_REPO" "$E2E_HARNESS" "$FIXTURE_LEDGER"

# 2. Controlled harness examples (4 steps; E2E_PLANT=stale_golden plants stale golden on step 2)
e2e_artifact_step example_template steps/example_template/result.json "$P_EX_TPL" -- \
  python3 -I "$HELPER" example_template "$E2E_RUN_DIR/steps/example_template/result.json" \
  "$E2E_REPO" "$E2E_HARNESS" "$E2E_RUN_DIR/work/ex_template" "$GOLDENS_JSON" "$OUTER_PLANT"

e2e_artifact_step example_runner steps/example_runner/result.json "$P_EX_RUN" -- \
  python3 -I "$HELPER" example_runner "$E2E_RUN_DIR/steps/example_runner/result.json" \
  "$E2E_REPO" "$E2E_HARNESS" "$E2E_RUN_DIR/work/ex_runner" "$GOLDENS_JSON"

e2e_artifact_step example_validator steps/example_validator/result.json "$P_EX_VAL" -- \
  python3 -I "$HELPER" example_validator "$E2E_RUN_DIR/steps/example_validator/result.json" \
  "$E2E_REPO" "$E2E_HARNESS" "$GOLDENS_JSON"

e2e_artifact_step example_exit_eval steps/example_exit_eval/result.json "$P_EX_EXIT" -- \
  python3 -I "$HELPER" example_exit_eval "$E2E_RUN_DIR/steps/example_exit_eval/result.json" \
  "$E2E_REPO" "$E2E_HARNESS" "$E2E_RUN_DIR/work/ex_exit_eval" "$GOLDENS_JSON"

# 3. Eight malformed log cases driven through the runner & validator
e2e_artifact_step malformed_1_missing_field steps/malformed_1_missing_field/result.json "$P_MAL1" -- \
  python3 -I "$HELPER" malformed_1_missing_field "$E2E_RUN_DIR/steps/malformed_1_missing_field/result.json" \
  "$E2E_REPO" "$E2E_HARNESS" "$E2E_RUN_DIR/work/mal1"

e2e_artifact_step malformed_2_zero_step steps/malformed_2_zero_step/result.json "$P_MAL2" -- \
  python3 -I "$HELPER" malformed_2_zero_step "$E2E_RUN_DIR/steps/malformed_2_zero_step/result.json" \
  "$E2E_REPO" "$E2E_HARNESS" "$E2E_RUN_DIR/work/mal2"

e2e_artifact_step malformed_3_dup_summary steps/malformed_3_dup_summary/result.json "$P_MAL3" -- \
  python3 -I "$HELPER" malformed_3_dup_summary "$E2E_RUN_DIR/steps/malformed_3_dup_summary/result.json" \
  "$E2E_REPO" "$E2E_HARNESS" "$E2E_RUN_DIR/work/mal3"

e2e_artifact_step malformed_4_omitted_step steps/malformed_4_omitted_step/result.json "$P_MAL4" -- \
  python3 -I "$HELPER" malformed_4_omitted_step "$E2E_RUN_DIR/steps/malformed_4_omitted_step/result.json" \
  "$E2E_REPO" "$E2E_HARNESS" "$E2E_RUN_DIR/work/mal4"

e2e_artifact_step malformed_5_bad_digest steps/malformed_5_bad_digest/result.json "$P_MAL5" -- \
  python3 -I "$HELPER" malformed_5_bad_digest "$E2E_RUN_DIR/steps/malformed_5_bad_digest/result.json" \
  "$E2E_REPO" "$E2E_HARNESS" "$E2E_RUN_DIR/work/mal5"

e2e_artifact_step malformed_6_inconsistent_totals steps/malformed_6_inconsistent_totals/result.json "$P_MAL6" -- \
  python3 -I "$HELPER" malformed_6_inconsistent_totals "$E2E_RUN_DIR/steps/malformed_6_inconsistent_totals/result.json" \
  "$E2E_REPO" "$E2E_HARNESS" "$E2E_RUN_DIR/work/mal6"

e2e_artifact_step malformed_7_exit_code_one steps/malformed_7_exit_code_one/result.json "$P_MAL7" -- \
  python3 -I "$HELPER" malformed_7_exit_code_one "$E2E_RUN_DIR/steps/malformed_7_exit_code_one/result.json" \
  "$E2E_REPO" "$E2E_HARNESS" "$E2E_RUN_DIR/work/mal7"

e2e_artifact_step malformed_8_sampled_vs_full steps/malformed_8_sampled_vs_full/result.json "$P_MAL8" -- \
  python3 -I "$HELPER" malformed_8_sampled_vs_full "$E2E_RUN_DIR/steps/malformed_8_sampled_vs_full/result.json" \
  "$E2E_REPO" "$E2E_HARNESS" "$E2E_RUN_DIR/work/mal8"

# 4. Exit evaluator over full selftest fixture ledger (cases 3-17)
e2e_artifact_step exit_eval_selftest_ledger steps/exit_eval_selftest_ledger/result.json "$P_EVAL" -- \
  python3 -I "$HELPER" exit_eval_selftest_ledger "$E2E_RUN_DIR/steps/exit_eval_selftest_ledger/result.json" \
  "$E2E_REPO" "$E2E_HARNESS" "$FIXTURE_LEDGER" "$SCRATCH_LEDGER" "$RAW_REP1"

# 5. Rerun idempotency check
e2e_artifact_step exit_eval_rerun_idempotent steps/exit_eval_rerun_idempotent/result.json "$P_RERUN" -- \
  python3 -I "$HELPER" exit_eval_rerun_idempotent "$E2E_RUN_DIR/steps/exit_eval_rerun_idempotent/result.json" \
  "$E2E_REPO" "$E2E_HARNESS" "$FIXTURE_LEDGER" "$SCRATCH_LEDGER" "$RAW_REP1" "$RAW_REP2"

e2e_finish
