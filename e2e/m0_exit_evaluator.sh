#!/usr/bin/env bash
# BD-0320 (`frr-rlt.7`) e2e: Milestone exit evaluator over the `docs/delivery/`
# gate ledger (§40.1 rules 1, 3, 4, 9; §40.2; C-17).
#
# Runs under `e2e/lib/runner.sh` (BD-0049, §45.2) and validates through
# `frr-harness validate-log` (BD-0048). Every step is an `e2e_artifact_step`
# (CV-8: plain child process; consumers check predicates, never exit codes).
#
# Steps (denominator 5, bead BD-0320):
#   1. ledger_digest         committed fixture ledger (3 uses) matches planned digest
#   2. evaluate_m0_fixture   use A met (Pass), use B unmet (NotRun naming check-b),
#                            use C met (FallbackExercised fb-c), overall Unmet
#   3. decisions_written     GateUseDecision records written under scratch uses/
#                            match expected selected receipts and verdicts
#   4. rerun_idempotent      second run leaves decision records byte-identical
#                            and adds none
#   5. receipt_defect_report scratch copy with planted undeclared-key receipt
#                            attributes UndeclaredKey + filer, affected use unmet,
#                            and committed fixture ledger digest unchanged
#
# Planted negative runs:
#   E2E_PLANT=notrun_as_met        uses `mut-exit-notrun-as-met` build;
#                                  must exit 2 with `evaluate_m0_fixture` first failing
#   E2E_PLANT=overwrite_decision   uses `mut-exit-decision-overwrite` build;
#                                  must exit 2 with `rerun_idempotent` first failing
set -euo pipefail

CALLER_PWD="$(pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

case "${E2E_PLANT:-}" in
  ""|notrun_as_met|overwrite_decision)
    ;;
  *)
    echo "[m0_exit_evaluator] unknown E2E_PLANT=${E2E_PLANT} (expected unset, notrun_as_met, or overwrite_decision)" >&2
    exit 3
    ;;
esac

TARGET_BASE="${CARGO_TARGET_DIR:-$E2E_REPO/target}"
case "$TARGET_BASE" in
  /*) ;;
  *) TARGET_BASE="$E2E_REPO/$TARGET_BASE" ;;
esac

_abs_path() {
  case "$1" in
    /*) printf '%s\n' "$1" ;;
    *)  printf '%s/%s\n' "$CALLER_PWD" "$1" ;;
  esac
}

FIXTURE_LEDGER="${EXIT_FIXTURE_LEDGER:-$E2E_REPO/fixtures/exit_eval/m0_fixture}"
EXPECTED_LEDGER_DIGEST="sha256:65b6bbdaca8defd0b4f0079a94cee9f0502c7608931716960bb072d3be732b55"

# Resolve the frr-harness binary to test (distinct from runner's clean E2E_HARNESS).
EXIT_BIN=""
if [ "${E2E_PLANT:-}" = "notrun_as_met" ]; then
  if [ -n "${EXIT_EVAL_NOTRUN_BIN:-}" ]; then
    EXIT_BIN="$(_abs_path "$EXIT_EVAL_NOTRUN_BIN")"
  elif [ -x "$TARGET_BASE/mut-exit-notrun-as-met/debug/frr-harness" ]; then
    EXIT_BIN="$TARGET_BASE/mut-exit-notrun-as-met/debug/frr-harness"
  elif [ -x "$TARGET_BASE/mut-exit-notrun-as-met/aarch64-apple-darwin/debug/frr-harness" ]; then
    EXIT_BIN="$TARGET_BASE/mut-exit-notrun-as-met/aarch64-apple-darwin/debug/frr-harness"
  else
    EXIT_BIN="$TARGET_BASE/mut-exit-notrun-as-met/debug/frr-harness-missing"
  fi
elif [ "${E2E_PLANT:-}" = "overwrite_decision" ]; then
  if [ -n "${EXIT_EVAL_OVERWRITE_BIN:-}" ]; then
    EXIT_BIN="$(_abs_path "$EXIT_EVAL_OVERWRITE_BIN")"
  elif [ -x "$TARGET_BASE/mut-exit-decision-overwrite/debug/frr-harness" ]; then
    EXIT_BIN="$TARGET_BASE/mut-exit-decision-overwrite/debug/frr-harness"
  elif [ -x "$TARGET_BASE/mut-exit-decision-overwrite/aarch64-apple-darwin/debug/frr-harness" ]; then
    EXIT_BIN="$TARGET_BASE/mut-exit-decision-overwrite/aarch64-apple-darwin/debug/frr-harness"
  else
    EXIT_BIN="$TARGET_BASE/mut-exit-decision-overwrite/debug/frr-harness-missing"
  fi
else
  if [ -n "${EXIT_EVAL_BIN:-}" ]; then
    EXIT_BIN="$(_abs_path "$EXIT_EVAL_BIN")"
  else
    EXIT_BIN="$E2E_HARNESS"
  fi
fi

P1="ledger_digest == \"$EXPECTED_LEDGER_DIGEST\" && use_count == 3"
P2='use_a_met == true && use_a_verdict == "Pass" && use_b_met == false && use_b_verdict == "NotRun" && use_b_missing_key == "check-b" && use_c_met == true && use_c_verdict == "FallbackExercised" && verdict == "Unmet"'
P3='files_checked == 3 && decisions_per_file_ok == true && verdicts_match_golden == true && selected_refs_ok == true'
P4='bytes_identical == true && decisions_added == 0 && report_byte_identical == true'
P5="defect_found == true && defect_kind == \"UndeclaredKey\" && defect_filer == \"BD-9999\" && affected_use_met == false && committed_digest == \"$EXPECTED_LEDGER_DIGEST\""

e2e_plan --spec - <<'JSON'
{
  "bead": "BD-0320",
  "self_test": false,
  "steps": [
    {
      "step": "ledger_digest",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/ledger_digest/result.json",
      "predicate": "ledger_digest == \"sha256:65b6bbdaca8defd0b4f0079a94cee9f0502c7608931716960bb072d3be732b55\" && use_count == 3"
    },
    {
      "step": "evaluate_m0_fixture",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/evaluate_m0_fixture/result.json",
      "predicate": "use_a_met == true && use_a_verdict == \"Pass\" && use_b_met == false && use_b_verdict == \"NotRun\" && use_b_missing_key == \"check-b\" && use_c_met == true && use_c_verdict == \"FallbackExercised\" && verdict == \"Unmet\""
    },
    {
      "step": "decisions_written",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/decisions_written/result.json",
      "predicate": "files_checked == 3 && decisions_per_file_ok == true && verdicts_match_golden == true && selected_refs_ok == true"
    },
    {
      "step": "rerun_idempotent",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/rerun_idempotent/result.json",
      "predicate": "bytes_identical == true && decisions_added == 0 && report_byte_identical == true"
    },
    {
      "step": "receipt_defect_report",
      "kind": "artifact_step",
      "required": true,
      "object": "steps/receipt_defect_report/result.json",
      "predicate": "defect_found == true && defect_kind == \"UndeclaredKey\" && defect_filer == \"BD-9999\" && affected_use_met == false && committed_digest == \"sha256:65b6bbdaca8defd0b4f0079a94cee9f0502c7608931716960bb072d3be732b55\""
    }
  ]
}
JSON

# Write self-contained helper script inside $E2E_RUN_DIR (outside repo tree).
HELPER="$E2E_RUN_DIR/exit_eval_step.py"
cat > "$HELPER" <<'PY'
import hashlib, json, os, shutil, subprocess, sys, tomllib

def dir_sha256(root):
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

def parse_front_matter(path):
    text = open(path, encoding="utf-8").read()
    parts = text.split("+++\n", 2)
    assert len(parts) >= 2 and parts[0] == "", f"missing front matter in {path}"
    body = parts[1]
    if body.endswith("+++"):
        body = body[:-3]
    return tomllib.loads(body)

def verdict_name(v):
    if isinstance(v, str):
        return v
    if isinstance(v, dict) and len(v) == 1:
        return next(iter(v.keys()))
    return str(v)

def write_json(path, obj):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        json.dump(obj, f, indent=2, sort_keys=True)
        f.write("\n")

mode = sys.argv[1]
out_path = sys.argv[2]

if mode == "ledger_digest":
    fixture_dir = sys.argv[3]
    uses_dir = os.path.join(fixture_dir, "uses", "M0-fixture")
    uses = sorted(f for f in os.listdir(uses_dir) if f.endswith(".md"))
    write_json(out_path, {
        "ledger_digest": dir_sha256(fixture_dir),
        "use_count": len(uses),
        "uses": uses,
    })

elif mode == "evaluate_m0_fixture":
    fixture_dir, scratch_dir, exit_bin, report_path = sys.argv[3:7]
    shutil.copytree(fixture_dir, scratch_dir)
    proc = subprocess.run(
        [exit_bin, "exit-eval", "M0-fixture", "--ledger", scratch_dir, "--report", report_path],
        capture_output=True, text=True,
    )
    if proc.returncode != 0:
        sys.stderr.write(proc.stderr)
        sys.exit(proc.returncode)
    rep = json.load(open(report_path, encoding="utf-8"))
    by_gate = {u["gate"]: u for u in rep["uses"]}
    ua, ub, uc = by_gate["GATE-FIX-A"], by_gate["GATE-FIX-B"], by_gate["GATE-FIX-C"]
    missing_b = ""
    if ub.get("unsatisfied"):
        for item in ub["unsatisfied"].get("missing", []):
            if isinstance(item, dict) and "CheckKey" in item:
                missing_b = item["CheckKey"]
    write_json(out_path, {
        "verdict": rep["verdict"],
        "use_a_met": ua["met"],
        "use_a_verdict": verdict_name(ua["decision"]["verdict"]),
        "use_b_met": ub["met"],
        "use_b_verdict": verdict_name(ub["decision"]["verdict"]),
        "use_b_missing_key": missing_b,
        "use_c_met": uc["met"],
        "use_c_verdict": verdict_name(uc["decision"]["verdict"]),
        "report_sha256": "sha256:" + hashlib.sha256(open(report_path, "rb").read()).hexdigest(),
    })

elif mode == "decisions_written":
    scratch_dir = sys.argv[3]
    uses_dir = os.path.join(scratch_dir, "uses", "M0-fixture")
    expected = {
        "GATE-FIX-A.md": ("Pass", ["gates/GATE-FIX-A/2026-12-03-check-a.md"], None),
        "GATE-FIX-B.md": ("NotRun", [], None),
        "GATE-FIX-C.md": ("FallbackExercised", ["gates/GATE-FIX-C/2026-12-03-check-c.md"], "fb-c"),
    }
    decisions_per_file_ok = True
    verdicts_match_golden = True
    selected_refs_ok = True
    snap = {}
    for fname, (want_v, want_sel, want_fb) in sorted(expected.items()):
        p = os.path.join(uses_dir, fname)
        raw = open(p, "rb").read()
        snap[fname] = hashlib.sha256(raw).hexdigest()
        fm = parse_front_matter(p)
        decs = fm.get("decision", [])
        if len(decs) != 1:
            decisions_per_file_ok = False
            continue
        d = decs[0]
        if verdict_name(d["verdict"]) != want_v:
            verdicts_match_golden = False
        if want_fb is not None and d["verdict"].get("FallbackExercised", {}).get("fallback") != want_fb:
            verdicts_match_golden = False
        if d.get("selected", []) != want_sel or len(d.get("selected_digests", [])) != len(want_sel):
            selected_refs_ok = False
    write_json(out_path, {
        "files_checked": len(expected),
        "decisions_per_file_ok": decisions_per_file_ok,
        "verdicts_match_golden": verdicts_match_golden,
        "selected_refs_ok": selected_refs_ok,
        "decision_file_hashes": snap,
    })

elif mode == "rerun_idempotent":
    scratch_dir, exit_bin, report1_path, report2_path = sys.argv[3:7]
    uses_dir = os.path.join(scratch_dir, "uses", "M0-fixture")
    before_bytes = {}
    before_counts = {}
    for f in sorted(os.listdir(uses_dir)):
        if f.endswith(".md"):
            p = os.path.join(uses_dir, f)
            before_bytes[f] = open(p, "rb").read()
            before_counts[f] = len(parse_front_matter(p).get("decision", []))
    proc = subprocess.run(
        [exit_bin, "exit-eval", "M0-fixture", "--ledger", scratch_dir, "--report", report2_path],
        capture_output=True, text=True,
    )
    if proc.returncode != 0:
        sys.stderr.write(proc.stderr)
        sys.exit(proc.returncode)
    bytes_identical = True
    decisions_added = 0
    for f, old_b in before_bytes.items():
        p = os.path.join(uses_dir, f)
        new_b = open(p, "rb").read()
        if new_b != old_b:
            bytes_identical = False
        new_c = len(parse_front_matter(p).get("decision", []))
        decisions_added += max(0, new_c - before_counts[f])
    report_byte_identical = open(report1_path, "rb").read() == open(report2_path, "rb").read()
    write_json(out_path, {
        "bytes_identical": bytes_identical,
        "decisions_added": decisions_added,
        "report_byte_identical": report_byte_identical,
    })

elif mode == "receipt_defect_report":
    fixture_dir, defect_dir, exit_bin, report_path = sys.argv[3:7]
    shutil.copytree(fixture_dir, defect_dir)
    planted_rel = "gates/GATE-FIX-B/2026-12-03-undeclared-plant.md"
    planted_path = os.path.join(defect_dir, planted_rel)
    os.makedirs(os.path.dirname(planted_path), exist_ok=True)
    with open(planted_path, "w", encoding="utf-8") as f:
        f.write("""+++
gate = "GATE-FIX-B"
spec = "sha256:2222222222222222222222222222222222222222222222222222222222222222"
check = "undeclared-plant"
kind = "Integrity"
commit = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
inputs = ["sha256:2020202020202020202020202020202020202020202020202020202020202020"]
measured_by = "plant"
date = "2026-12-03"
verdict = "Pass"
filer = "BD-9999"
reviewer = "FoggySpring"
owner_row = "§40.1 fixture GATE-FIX-B"
evidence_links = ["receipts/BD-0320/2026-12-03-check-a.json"]
supersedes = ""

[scope]
Profile = "core/reference"

[execution]
tool = "frr-harness"
config = ""
fixture = ""
result = "exit 0"

[evidence]
path = "receipts/BD-0320/2026-12-03-check-a.json"
sha256 = "sha256:0000000000000000000000000000000000000000000000000000000000000000"

[denominator]
unit = "checks"
count = 1
dependence_unit = "check"

[[measured]]
name = "ok"
value = "1"
+++

# Planted undeclared key receipt
""")
    proc = subprocess.run(
        [exit_bin, "exit-eval", "M0-fixture", "--ledger", defect_dir, "--report", report_path],
        capture_output=True, text=True,
    )
    if proc.returncode != 0:
        sys.stderr.write(proc.stderr)
        sys.exit(proc.returncode)
    rep = json.load(open(report_path, encoding="utf-8"))
    ub = next(u for u in rep["uses"] if u["gate"] == "GATE-FIX-B")
    matching = [d for d in ub["receipt_defects"] if d["receipt_path"] == planted_rel]
    write_json(out_path, {
        "defect_found": len(matching) == 1,
        "defect_kind": matching[0]["defect"] if matching else "",
        "defect_filer": matching[0]["filer"] if matching else "",
        "affected_use_met": ub["met"],
        "committed_digest": dir_sha256(fixture_dir),
    })
else:
    sys.stderr.write(f"unknown mode: {mode}\n")
    sys.exit(3)
PY

SCRATCH_LEDGER="$E2E_RUN_DIR/scratch_ledger"
DEFECT_LEDGER="$E2E_RUN_DIR/defect_ledger"
RAW_REP1="$E2E_RUN_DIR/steps/evaluate_m0_fixture/raw_report.json"
RAW_REP2="$E2E_RUN_DIR/steps/rerun_idempotent/raw_report2.json"
DEFECT_REP="$E2E_RUN_DIR/steps/receipt_defect_report/defect_report.json"

e2e_artifact_step ledger_digest steps/ledger_digest/result.json "$P1" -- \
  python3 -I "$HELPER" ledger_digest "$E2E_RUN_DIR/steps/ledger_digest/result.json" "$FIXTURE_LEDGER"

e2e_artifact_step evaluate_m0_fixture steps/evaluate_m0_fixture/result.json "$P2" -- \
  python3 -I "$HELPER" evaluate_m0_fixture "$E2E_RUN_DIR/steps/evaluate_m0_fixture/result.json" \
  "$FIXTURE_LEDGER" "$SCRATCH_LEDGER" "$EXIT_BIN" "$RAW_REP1"

e2e_artifact_step decisions_written steps/decisions_written/result.json "$P3" -- \
  python3 -I "$HELPER" decisions_written "$E2E_RUN_DIR/steps/decisions_written/result.json" "$SCRATCH_LEDGER"

e2e_artifact_step rerun_idempotent steps/rerun_idempotent/result.json "$P4" -- \
  python3 -I "$HELPER" rerun_idempotent "$E2E_RUN_DIR/steps/rerun_idempotent/result.json" \
  "$SCRATCH_LEDGER" "$EXIT_BIN" "$RAW_REP1" "$RAW_REP2"

e2e_artifact_step receipt_defect_report steps/receipt_defect_report/result.json "$P5" -- \
  python3 -I "$HELPER" receipt_defect_report "$E2E_RUN_DIR/steps/receipt_defect_report/result.json" \
  "$FIXTURE_LEDGER" "$DEFECT_LEDGER" "$EXIT_BIN" "$DEFECT_REP"

e2e_finish
