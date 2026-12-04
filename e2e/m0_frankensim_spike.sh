#!/usr/bin/env bash
# BD-0060 (`frr-vw6.1`) e2e: frankensim dependency spike, external matdb-pack /
# matdb-catalog tool validation, ADR front-matter check, and workspace Cargo
# edge scan (`KILL-KERN-FSDEP`, `KILL-MAT-2`).
#
# Runs under `e2e/lib/runner.sh` (BD-0049, §45.2) and validates through
# `frr-harness validate-log` (BD-0048). Every step is an `artifact_step` over
# plain child processes (CV-8); tool and cargo exit codes are recorded inside
# each step's JSON report and never checked against CV-3.
#
# Steps (denominator 7, bead BD-0060):
#   1. pinned_checkout        git rev-parse in checkout == adr.inspected_revision
#   2. pack_twice             two matdb-pack compiles produce equal output digests
#   3. catalog_discovery      matdb-catalog --pack lists seed_source_id
#   4. in_support_query       in-support query returns expected SI value
#   5. out_of_support_query   out-of-support query returns typed refusal (not value)
#   6. adr_present            CV-2 ADR date <= 2026-12-28, reconv/tool_posture, receipt digest match
#   7. no_cargo_edge          cargo metadata + manifest scan show 0 frankensim packages
#
# Planted negative run:
#   E2E_PLANT=forge_status    substitutes a status in step 2 differing from the
#                             ADR's recorded tool_posture; must exit 2 with
#                             step 2 (`pack_twice`, the first bound step) failing.
set -euo pipefail

CALLER_PWD="$(pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

# Resolve xtask binary (matching e2e/m0_refusal_rows.sh).
TARGET_BASE="${CARGO_TARGET_DIR:-$E2E_REPO/target}"
case "$TARGET_BASE" in
  /*) ;;
  *) TARGET_BASE="$E2E_REPO/$TARGET_BASE" ;;
esac
if [ -n "${XTASK_BIN:-}" ]; then
  case "$XTASK_BIN" in
    /*) XTASK="$XTASK_BIN" ;;
    *)  XTASK="$CALLER_PWD/$XTASK_BIN" ;;
  esac
else
  _host_triple=""
  case "$(uname -s)-$(uname -m)" in
    Darwin-arm64)  _host_triple="aarch64-apple-darwin" ;;
    Darwin-x86_64) _host_triple="x86_64-apple-darwin" ;;
    Linux-x86_64)  _host_triple="x86_64-unknown-linux-gnu" ;;
    Linux-aarch64) _host_triple="aarch64-unknown-linux-gnu" ;;
  esac
  XTASK=""
  for _cand in \
    "$TARGET_BASE/debug/xtask" \
    ${_host_triple:+"$TARGET_BASE/$_host_triple/debug/xtask"} \
    "$TARGET_BASE/release/xtask" \
    ${_host_triple:+"$TARGET_BASE/$_host_triple/release/xtask"} \
    "$E2E_REPO/target/alt/debug/xtask"
  do
    if [ -x "$_cand" ]; then
      if [ -z "$XTASK" ] || [ "$_cand" -nt "$XTASK" ]; then
        XTASK="$_cand"
      fi
    fi
  done
  if [ -z "$XTASK" ]; then
    XTASK="$TARGET_BASE/debug/xtask"
  fi
fi

case "${E2E_PLANT:-}" in
  ""|forge_status)
    ;;
  *)
    echo "[m0_frankensim_spike] unknown E2E_PLANT=${E2E_PLANT} (expected unset or forge_status)" >&2
    exit 3
    ;;
esac

ADR_FILE="${FRR_SPIKE_ADR:-$E2E_REPO/docs/adr/ADR-TBA-frankensim-dependency-verdict.md}"
RECEIPT_FILE="${FRR_SPIKE_RECEIPT:-$E2E_REPO/lifts/matdb_tool_run.json}"
BUILD_SSD_BASE="${BUILD_SSD:-/Volumes/SANDISK_SSD}"
FRANKENSIM_CHECKOUT="${FRANKENSIM_CHECKOUT:-$BUILD_SSD_BASE/frr-spike-frankensim-v2/frankensim-src}"
FRANKENSIM_XTASK_BIN="${FRANKENSIM_XTASK_BIN:-$BUILD_SSD_BASE/frr-spike-frankensim-v2/target/debug/xtask}"

ADR_INSPECTED_REV=""
ADR_TOOL_POSTURE="Usable"
ADR_TOOL_CAUSE=""
ADR_RECONV_STATUS=""
ADR_RECEIPT_DIGEST=""

if [ -f "$ADR_FILE" ]; then
  # Read ADR front-matter bindings before declaring the plan (TOML between `+++`).
  eval "$(python3 -I -c '
import shlex, sys, tomllib
text = open(sys.argv[1], encoding="utf-8").read()
lines = text.splitlines()
if lines and lines[0].strip() == "+++":
    body = []
    for line in lines[1:]:
        if line.strip() == "+++":
            break
        body.append(line)
    fm = tomllib.loads("\n".join(body))
    for k, var in [
        ("inspected_revision", "ADR_INSPECTED_REV"),
        ("tool_posture", "ADR_TOOL_POSTURE"),
        ("tool_posture_cause", "ADR_TOOL_CAUSE"),
        ("reconv_status", "ADR_RECONV_STATUS"),
        ("tool_run_receipt_digest", "ADR_RECEIPT_DIGEST"),
    ]:
        val = str(fm.get(k) or "")
        print(f"{var}={shlex.quote(val)}")
' "$ADR_FILE")"
fi

# Seed query parameters (from lifts/matdb_tool_run.json).
SEED_MANIFEST="data/matdb/seed-v1/aluminum-6061-t6-cryogenic/manifest.tsv"
SEED_SOURCE_ID="aluminum-6061-t6-cryogenic"
SEED_PROPERTY="young-modulus"
IN_SUPPORT_AT_1="temperature=200"
IN_SUPPORT_AT_2="source-pressure-known=0"
OUT_SUPPORT_AT_1="temperature=400"
OUT_SUPPORT_AT_2="source-pressure-known=0"
EXPECTED_SI="73558542000.0"

if [ "$ADR_TOOL_POSTURE" = "Unproven" ]; then
  P_STEP2='status == recorded_status && cause == recorded_cause'
  P_STEP3='status == recorded_status && cause == recorded_cause'
  P_STEP4='status == recorded_status && cause == recorded_cause'
  P_STEP5='status == recorded_status && cause == recorded_cause'
  P_STEP4_JSON="$P_STEP4"
  P_STEP5_JSON="$P_STEP5"
else
  P_STEP2='status == adr_status && run1.exit_code == 0 && run2.exit_code == 0 && run1.output_digest == run2.output_digest'
  P_STEP3='status == adr_status && exit_code == 0 && contains_seed_source == true'
  P_STEP4='status == adr_status && exit_code == 0 && outcome == "value" && value == expected'
  P_STEP5='status == adr_status && exit_code != 0 && outcome == "refusal"'
  P_STEP4_JSON='status == adr_status && exit_code == 0 && outcome == \"value\" && value == expected'
  P_STEP5_JSON='status == adr_status && exit_code != 0 && outcome == \"refusal\"'
fi

# Bind the 7-step plan BEFORE running any step (denominator 7, bead BD-0060).
e2e_plan --spec - <<JSON
{
  "bead": "BD-0060",
  "steps": [
    {
      "step": "pinned_checkout",
      "kind": "artifact_step",
      "required": true,
      "object": "step1_pinned_checkout.json",
      "predicate": "exit_code == 0 && revision == adr_inspected_revision"
    },
    {
      "step": "pack_twice",
      "kind": "artifact_step",
      "required": true,
      "object": "step2_pack_twice.json",
      "predicate": "$P_STEP2"
    },
    {
      "step": "catalog_discovery",
      "kind": "artifact_step",
      "required": true,
      "object": "step3_catalog_discovery.json",
      "predicate": "$P_STEP3"
    },
    {
      "step": "in_support_query",
      "kind": "artifact_step",
      "required": true,
      "object": "step4_in_support_query.json",
      "predicate": "$P_STEP4_JSON"
    },
    {
      "step": "out_of_support_query",
      "kind": "artifact_step",
      "required": true,
      "object": "step5_out_of_support_query.json",
      "predicate": "$P_STEP5_JSON"
    },
    {
      "step": "adr_present",
      "kind": "artifact_step",
      "required": true,
      "object": "step6_adr_present.json",
      "predicate": "ok == true && cv2_path_ok == true && date_yyyymmdd <= 20261228 && reconv_status == \"FAIL\" && tool_posture_present == true && receipt_digest_matches == true"
    },
    {
      "step": "no_cargo_edge",
      "kind": "artifact_step",
      "required": true,
      "object": "step7_no_cargo_edge.json",
      "predicate": "ok == true && frankensim_metadata_count == 0 && manifest_edge_count == 0"
    }
  ]
}
JSON

# Step 1: pinned_checkout (git rev-parse in isolated frankensim checkout).
e2e_artifact_step pinned_checkout step1_pinned_checkout.json \
  'exit_code == 0 && revision == adr_inspected_revision' -- \
  python3 -I -c '
import json, subprocess, sys
checkout, adr_rev, out_path = sys.argv[1:4]
p = subprocess.run(["git", "-C", checkout, "rev-parse", "HEAD"], capture_output=True, text=True)
rev = p.stdout.strip()
report = {
    "checkout": checkout,
    "exit_code": p.returncode,
    "revision": rev,
    "adr_inspected_revision": adr_rev,
    "stderr": p.stderr.strip(),
}
with open(out_path, "w", encoding="utf-8") as f:
    json.dump(report, f, indent=2, sort_keys=True)
    f.write("\n")
' "$FRANKENSIM_CHECKOUT" "$ADR_INSPECTED_REV" "$E2E_RUN_DIR/step1_pinned_checkout.json"

if [ "$ADR_TOOL_POSTURE" = "Unproven" ]; then
  # Unproven mode: bind steps 2-5 to the recorded failing invocation.
  for _pair in \
    "pack_twice:step2_pack_twice.json" \
    "catalog_discovery:step3_catalog_discovery.json" \
    "in_support_query:step4_in_support_query.json" \
    "out_of_support_query:step5_out_of_support_query.json"
  do
    _step="${_pair%%:*}"
    _obj="${_pair#*:}"
    e2e_artifact_step "$_step" "$_obj" \
      'status == recorded_status && cause == recorded_cause' -- \
      python3 -I -c '
import json, os, sys
receipt_path, adr_status, adr_cause, step_name, out_path = sys.argv[1:6]
rec = json.load(open(receipt_path, encoding="utf-8"))
sf = rec.get("stage_failure") or {}
status = rec.get("tool_posture", {}).get("status", adr_status)
cause = sf.get("cause", adr_cause)
if os.environ.get("E2E_PLANT", "") == "forge_status" and step_name == "pack_twice":
    status = "Usable"
report = {
    "step": step_name,
    "status": status,
    "recorded_status": adr_status,
    "cause": cause,
    "recorded_cause": adr_cause,
    "phase": sf.get("phase"),
}
with open(out_path, "w", encoding="utf-8") as f:
    json.dump(report, f, indent=2, sort_keys=True)
    f.write("\n")
' "$RECEIPT_FILE" "$ADR_TOOL_POSTURE" "$ADR_TOOL_CAUSE" "$_step" "$E2E_RUN_DIR/$_obj"
  done
else
  # Usable mode: if the external frankensim xtask binary cannot be launched,
  # pass it directly as the step producer so frr-harness records a genuine
  # runner_fault (phase=launch) and exits 3 (CV-4).
  if [ ! -x "$FRANKENSIM_XTASK_BIN" ]; then
    e2e_artifact_step pack_twice step2_pack_twice.json "$P_STEP2" -- \
      "$FRANKENSIM_XTASK_BIN" matdb-pack --manifest "$SEED_MANIFEST" --out "$E2E_RUN_DIR/pack1.fsmatpk"
  fi

  # Step 2: pack_twice
  e2e_artifact_step pack_twice step2_pack_twice.json "$P_STEP2" -- \
    python3 -I -c '
import hashlib, json, os, re, subprocess, sys
checkout, tool_bin, manifest, out_dir, adr_status, out_path = sys.argv[1:7]
def sha_bytes(b): return "sha256:" + hashlib.sha256(b).hexdigest()
def sha_file(p):
    with open(p, "rb") as f: return sha_bytes(f.read())

pack1 = os.path.join(out_dir, "pack1.fsmatpk")
pack2 = os.path.join(out_dir, "pack2.fsmatpk")
p1 = subprocess.run([tool_bin, "matdb-pack", "--manifest", manifest, "--out", pack1], cwd=checkout, capture_output=True)
p2 = subprocess.run([tool_bin, "matdb-pack", "--manifest", manifest, "--out", pack2], cwd=checkout, capture_output=True)

d1 = sha_file(pack1) if p1.returncode == 0 and os.path.isfile(pack1) else ""
d2 = sha_file(pack2) if p2.returncode == 0 and os.path.isfile(pack2) else ""
family, schema_ver, pack_hash = "", 0, ""
if os.path.isfile(pack1):
    with open(pack1, "rb") as f:
        hdr = f.read(16)
    family = hdr[:7].decode("ascii", errors="replace")
    schema_ver = int.from_bytes(hdr[8:12], "little")
m = re.search(r"hash ([0-9a-f]{64})", p1.stderr.decode("utf-8", errors="replace"))
if m:
    pack_hash = m.group(1)
src_ver = open(os.path.join(checkout, manifest), encoding="utf-8").readline().strip()

status = "Usable" if (p1.returncode == 0 and p2.returncode == 0 and d1 and d1 == d2) else "Unproven"
if os.environ.get("E2E_PLANT", "") == "forge_status":
    status = "Unproven" if adr_status == "Usable" else "Usable"

report = {
    "status": status,
    "adr_status": adr_status,
    "binary_digest": sha_file(tool_bin),
    "manifest_path": manifest,
    "manifest_digest": sha_file(os.path.join(checkout, manifest)),
    "source_manifest_version": src_ver,
    "compiled_family": family,
    "compiled_schema_version": schema_ver,
    "pack_hash": pack_hash,
    "run1": {
        "exit_code": p1.returncode,
        "output_digest": d1,
        "stdout_digest": sha_bytes(p1.stdout),
        "stderr_digest": sha_bytes(p1.stderr),
    },
    "run2": {
        "exit_code": p2.returncode,
        "output_digest": d2,
        "stdout_digest": sha_bytes(p2.stdout),
        "stderr_digest": sha_bytes(p2.stderr),
    },
}
with open(out_path, "w", encoding="utf-8") as f:
    json.dump(report, f, indent=2, sort_keys=True)
    f.write("\n")
' "$FRANKENSIM_CHECKOUT" "$FRANKENSIM_XTASK_BIN" "$SEED_MANIFEST" "$E2E_RUN_DIR" "$ADR_TOOL_POSTURE" "$E2E_RUN_DIR/step2_pack_twice.json"

  # Step 3: catalog_discovery
  e2e_artifact_step catalog_discovery step3_catalog_discovery.json "$P_STEP3" -- \
    python3 -I -c '
import hashlib, json, subprocess, sys
checkout, tool_bin, source_id, adr_status, out_path = sys.argv[1:6]
def sha_bytes(b): return "sha256:" + hashlib.sha256(b).hexdigest()
p = subprocess.run([tool_bin, "matdb-catalog", "--pack", source_id], cwd=checkout, capture_output=True)
lines = p.stdout.decode("utf-8", errors="replace").splitlines()
sources = [l.split("\t", 1)[1].strip() for l in lines if l.startswith("source\t")]
listed = source_id in sources
status = "Usable" if (p.returncode == 0 and listed) else "Unproven"
report = {
    "status": status,
    "adr_status": adr_status,
    "exit_code": p.returncode,
    "seed_source_id": source_id,
    "sources": sources,
    "contains_seed_source": listed,
    "stdout_digest": sha_bytes(p.stdout),
    "stderr_digest": sha_bytes(p.stderr),
}
with open(out_path, "w", encoding="utf-8") as f:
    json.dump(report, f, indent=2, sort_keys=True)
    f.write("\n")
' "$FRANKENSIM_CHECKOUT" "$FRANKENSIM_XTASK_BIN" "$SEED_SOURCE_ID" "$ADR_TOOL_POSTURE" "$E2E_RUN_DIR/step3_catalog_discovery.json"

  # Step 4: in_support_query
  e2e_artifact_step in_support_query step4_in_support_query.json "$P_STEP4" -- \
    python3 -I -c '
import hashlib, json, re, subprocess, sys
checkout, tool_bin, source_id, prop, at1, at2, expected_s, adr_status, out_path = sys.argv[1:10]
def sha_bytes(b): return "sha256:" + hashlib.sha256(b).hexdigest()
p = subprocess.run(
    [tool_bin, "matdb-catalog", "--pack", source_id, "--property", prop, "--at", at1, "--at", at2],
    cwd=checkout,
    capture_output=True,
)
stdout_text = p.stdout.decode("utf-8", errors="replace")
val = None
for line in stdout_text.splitlines():
    if line.startswith("evaluated-si\t"):
        m = re.search(re.escape(prop) + r"=([0-9eE.+\-]+)", line)
        if m:
            val = float(m.group(1))
            break
expected = float(expected_s)
outcome = "value" if (p.returncode == 0 and val is not None) else "refusal"
status = "Usable" if (outcome == "value" and val == expected) else "Unproven"
report = {
    "status": status,
    "adr_status": adr_status,
    "exit_code": p.returncode,
    "outcome": outcome,
    "value": val,
    "expected": expected,
    "stdout_digest": sha_bytes(p.stdout),
    "stderr_digest": sha_bytes(p.stderr),
}
with open(out_path, "w", encoding="utf-8") as f:
    json.dump(report, f, indent=2, sort_keys=True)
    f.write("\n")
' "$FRANKENSIM_CHECKOUT" "$FRANKENSIM_XTASK_BIN" "$SEED_SOURCE_ID" "$SEED_PROPERTY" \
  "$IN_SUPPORT_AT_1" "$IN_SUPPORT_AT_2" "$EXPECTED_SI" "$ADR_TOOL_POSTURE" \
  "$E2E_RUN_DIR/step4_in_support_query.json"

  # Step 5: out_of_support_query
  e2e_artifact_step out_of_support_query step5_out_of_support_query.json "$P_STEP5" -- \
    python3 -I -c '
import hashlib, json, re, subprocess, sys
checkout, tool_bin, source_id, prop, at1, at2, adr_status, out_path = sys.argv[1:9]
def sha_bytes(b): return "sha256:" + hashlib.sha256(b).hexdigest()
p = subprocess.run(
    [tool_bin, "matdb-catalog", "--pack", source_id, "--property", prop, "--at", at1, "--at", at2],
    cwd=checkout,
    capture_output=True,
)
stdout_text = p.stdout.decode("utf-8", errors="replace")
stderr_text = p.stderr.decode("utf-8", errors="replace").strip()
val = None
for line in stdout_text.splitlines():
    if line.startswith("evaluated-si\t"):
        m = re.search(re.escape(prop) + r"=([0-9eE.+\-]+)", line)
        if m:
            val = float(m.group(1))
            break
if val is not None:
    outcome = "value"
elif p.returncode != 0 and stderr_text:
    outcome = "refusal"
else:
    outcome = "unknown"
status = "Usable" if (outcome == "refusal" and p.returncode != 0) else "Unproven"
report = {
    "status": status,
    "adr_status": adr_status,
    "exit_code": p.returncode,
    "outcome": outcome,
    "value": val,
    "refusal_message": stderr_text if outcome == "refusal" else None,
    "stdout_digest": sha_bytes(p.stdout),
    "stderr_digest": sha_bytes(p.stderr),
}
with open(out_path, "w", encoding="utf-8") as f:
    json.dump(report, f, indent=2, sort_keys=True)
    f.write("\n")
' "$FRANKENSIM_CHECKOUT" "$FRANKENSIM_XTASK_BIN" "$SEED_SOURCE_ID" "$SEED_PROPERTY" \
  "$OUT_SUPPORT_AT_1" "$OUT_SUPPORT_AT_2" "$ADR_TOOL_POSTURE" \
  "$E2E_RUN_DIR/step5_out_of_support_query.json"
fi

# Assemble live steps 2-5 receipt from the step 1-5 reports (never copying
# lifts/matdb_tool_run.json in Usable mode) and validate the ADR against it.
python3 -I -c '
import json, sys, tomllib
run_dir, checkout, adr_posture, receipt_path, prop, in1, in2, out1, out2 = sys.argv[1:10]
s1 = json.load(open(f"{run_dir}/step1_pinned_checkout.json", encoding="utf-8"))
tc_doc = tomllib.loads(open(f"{checkout}/rust-toolchain.toml", encoding="utf-8").read())
tc_channel = tc_doc["toolchain"]["channel"]

if adr_posture == "Unproven":
    rec = json.load(open(receipt_path, encoding="utf-8"))
    steps_receipt = {
        "compiled_family": rec["compiled_family"],
        "compiled_schema_version": rec["compiled_schema_version"],
        "in_support_at": rec["in_support_at"],
        "invocations": rec["invocations"],
        "manifest_digest": rec["manifest_digest"],
        "manifest_path": rec["manifest_path"],
        "out_of_support_at": rec["out_of_support_at"],
        "output_digest": rec["output_digest"],
        "pack_hash": rec["pack_hash"],
        "property": rec["property"],
        "seed_source_id": rec["seed_source_id"],
        "source_manifest_version": rec["source_manifest_version"],
        "stage_failure": rec["stage_failure"],
        "tool_posture": rec["tool_posture"],
        "tool_revision": s1["revision"],
        "toolchain_channel": tc_channel,
    }
else:
    s2 = json.load(open(f"{run_dir}/step2_pack_twice.json", encoding="utf-8"))
    s3 = json.load(open(f"{run_dir}/step3_catalog_discovery.json", encoding="utf-8"))
    s4 = json.load(open(f"{run_dir}/step4_in_support_query.json", encoding="utf-8"))
    s5 = json.load(open(f"{run_dir}/step5_out_of_support_query.json", encoding="utf-8"))
    steps_receipt = {
        "compiled_family": s2["compiled_family"],
        "compiled_schema_version": s2["compiled_schema_version"],
        "in_support_at": [in1, in2],
        "invocations": {
            "catalog_discovery": {
                "exit_code": s3["exit_code"],
                "seed_source_listed": s3["contains_seed_source"],
                "stderr_digest": s3["stderr_digest"],
                "stdout_digest": s3["stdout_digest"],
            },
            "in_support_query": {
                "exit_code": s4["exit_code"],
                "expected_si": s4["expected"],
                "outcome": s4["outcome"],
                "refusal_message": None,
                "stderr_digest": s4["stderr_digest"],
                "stdout_digest": s4["stdout_digest"],
                "value_si": s4["value"],
            },
            "out_of_support_query": {
                "exit_code": s5["exit_code"],
                "expected_si": None,
                "outcome": s5["outcome"],
                "refusal_message": s5["refusal_message"],
                "stderr_digest": s5["stderr_digest"],
                "stdout_digest": s5["stdout_digest"],
                "value_si": s5["value"],
            },
            "pack": {
                "exit_code": s2["run1"]["exit_code"],
                "run1_output_digest": s2["run1"]["output_digest"],
                "run2_output_digest": s2["run2"]["output_digest"],
                "stderr_digest": s2["run1"]["stderr_digest"],
                "stdout_digest": s2["run1"]["stdout_digest"],
            },
        },
        "manifest_digest": s2["manifest_digest"],
        "manifest_path": s2["manifest_path"],
        "out_of_support_at": [out1, out2],
        "output_digest": s2["run1"]["output_digest"],
        "pack_hash": s2["pack_hash"],
        "property": prop,
        "seed_source_id": s3["seed_source_id"],
        "source_manifest_version": s2["source_manifest_version"],
        "stage_failure": None,
        "tool_posture": {"status": "Usable"},
        "tool_revision": s1["revision"],
        "toolchain_channel": tc_channel,
    }

with open(f"{run_dir}/steps_2_5_receipt.json", "w", encoding="utf-8") as f:
    json.dump(steps_receipt, f, sort_keys=True, separators=(",", ":"))
' "$E2E_RUN_DIR" "$FRANKENSIM_CHECKOUT" "$ADR_TOOL_POSTURE" "$RECEIPT_FILE" \
  "$SEED_PROPERTY" "$IN_SUPPORT_AT_1" "$IN_SUPPORT_AT_2" "$OUT_SUPPORT_AT_1" "$OUT_SUPPORT_AT_2"

# Step 6: adr_present
e2e_artifact_step adr_present step6_adr_present.json \
  'ok == true && cv2_path_ok == true && date_yyyymmdd <= 20261228 && reconv_status == "FAIL" && tool_posture_present == true && receipt_digest_matches == true' -- \
  "$XTASK" frankensim-spike adr-check \
  --repo "$E2E_REPO" \
  --adr "$ADR_FILE" \
  --steps-receipt "$E2E_RUN_DIR/steps_2_5_receipt.json" \
  --out "$E2E_RUN_DIR/step6_adr_present.json"

# Step 7: no_cargo_edge (cargo metadata via rch + manifest scan).
if command -v rch >/dev/null 2>&1; then
  (cd "$E2E_REPO" && rch exec -- cargo metadata --format-version 1 --locked --offline > "$E2E_RUN_DIR/workspace_metadata.json")
else
  (cd "$E2E_REPO" && cargo metadata --format-version 1 --locked --offline > "$E2E_RUN_DIR/workspace_metadata.json")
fi

e2e_artifact_step no_cargo_edge step7_no_cargo_edge.json \
  'ok == true && frankensim_metadata_count == 0 && manifest_edge_count == 0' -- \
  "$XTASK" frankensim-spike no-cargo-edge \
  --repo "$E2E_REPO" \
  --metadata "$E2E_RUN_DIR/workspace_metadata.json" \
  --checkout "$FRANKENSIM_CHECKOUT" \
  --out "$E2E_RUN_DIR/step7_no_cargo_edge.json"

e2e_finish
