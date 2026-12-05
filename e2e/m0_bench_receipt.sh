#!/usr/bin/env bash
# BD-0045 (`frr-wiw.3`) e2e: `frr-bench` receipts name their allocation and load (MF-4), the 1 µs spin
# calibration resolves, the validator refuses a receipt without load, and an unpinned run is host-contended.
#
# Runs under `e2e/lib/runner.sh` (BD-0049, §45.2) and validates through `frr-harness validate-log` (BD-0048).
# Every step is an `artifact_step` whose producer, `frr-bench`, runs as a plain child process (CV-8): the
# object is `frr-bench validate`'s report on the step's receipt; exits are data, never compared with CV-3.
#
# Steps (denominator 3, bead BD-0045):
#   1. spin_receipt        run spin-1us on a declared allocation   valid == true && calibration_ok == true
#   2. missing_load        validate a receipt without load_milli    valid == false && rule == "bench/missing-load"
#   3. unpinned_contended  run scripted on an unpinned allocation   valid == true && host_contended == true
#
# Inputs (the script never invokes cargo):
#   FRR_BENCH_BIN            the frr-bench binary (default: $CARGO_TARGET_DIR/debug/frr-bench)
#   FRR_BENCH_DROP_LOAD_BIN  the `mut-bench-drop-load` build, used by the planted run
#   BENCH_ALLOCATION         step 1's declared allocation (default: cores=0)
#
# Planted negative run:
#   E2E_PLANT=drop_load runs step 1 with the `mut-bench-drop-load` build; expected exit 2 with first failing
#   step 1 (`spin_receipt`).
set -euo pipefail

CALLER_PWD="$(pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

case "${E2E_PLANT:-}" in
  ""|drop_load) ;;
  *)
    echo "[m0_bench_receipt] unknown E2E_PLANT=${E2E_PLANT} (expected unset or drop_load)" >&2
    exit 3
    ;;
esac

TARGET_BASE="${CARGO_TARGET_DIR:-$E2E_REPO/target}"
case "$TARGET_BASE" in
  /*) ;;
  *) TARGET_BASE="$E2E_REPO/$TARGET_BASE" ;;
esac
_abs() {
  case "$1" in
    /*) printf '%s\n' "$1" ;;
    *)  printf '%s/%s\n' "$CALLER_PWD" "$1" ;;
  esac
}
BENCH="$(_abs "${FRR_BENCH_BIN:-$TARGET_BASE/debug/frr-bench}")"
STEP1_BENCH="$BENCH"
if [ "${E2E_PLANT:-}" = "drop_load" ]; then
  STEP1_BENCH="$(_abs "${FRR_BENCH_DROP_LOAD_BIN:?the planted run needs FRR_BENCH_DROP_LOAD_BIN}")"
fi
ALLOCATION="${BENCH_ALLOCATION:-cores=0}"
FIXTURE="$E2E_REPO/crates/frr-bench/tests/fixtures/receipt_missing_load.json"

P1='valid == true && calibration_ok == true'
P2='valid == false && rule == "bench/missing-load"'
P3='valid == true && host_contended == true'

_json() { printf '%s' "$1" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))'; }

e2e_plan --spec - <<JSON
{
  "bead": "BD-0045",
  "breakdown": { "allocation": "$ALLOCATION", "fixture": "crates/frr-bench/tests/fixtures/receipt_missing_load.json" },
  "steps": [
    { "step": "spin_receipt", "kind": "artifact_step", "required": true, "object": "spin_receipt.json", "predicate": $(_json "$P1") },
    { "step": "missing_load", "kind": "artifact_step", "required": true, "object": "missing_load.json", "predicate": $(_json "$P2") },
    { "step": "unpinned_contended", "kind": "artifact_step", "required": true, "object": "unpinned_contended.json", "predicate": $(_json "$P3") }
  ]
}
JSON

# A producer that runs one workload, then writes `frr-bench validate`'s report on its receipt (exits are data).
RUN_AND_VALIDATE='set -u; bin="$1"; workload="$2"; alloc="$3"; dir="$4"; obj="$5"
"$bin" run --workload "$workload" --allocation "$alloc" --out "$dir" >"$dir.log" 2>&1 || true
"$bin" validate "$dir/receipt.json" >"$obj" 2>>"$dir.log" || true'
VALIDATE='set -u; "$1" validate "$2" >"$3" || true'

e2e_artifact_step spin_receipt spin_receipt.json "$P1" -- \
  bash -c "$RUN_AND_VALIDATE" run "$STEP1_BENCH" spin-1us "$ALLOCATION" "$E2E_RUN_DIR/spin" "$E2E_RUN_DIR/spin_receipt.json"
e2e_artifact_step missing_load missing_load.json "$P2" -- \
  bash -c "$VALIDATE" validate "$BENCH" "$FIXTURE" "$E2E_RUN_DIR/missing_load.json"
e2e_artifact_step unpinned_contended unpinned_contended.json "$P3" -- \
  bash -c "$RUN_AND_VALIDATE" run "$BENCH" scripted unpinned "$E2E_RUN_DIR/unpinned" "$E2E_RUN_DIR/unpinned_contended.json"

e2e_finish
