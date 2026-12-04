#!/usr/bin/env bash
# BD-0345 (`frr-877.9`) e2e: DR suite case 15 (r7, DR P-12; PO-DET-7): leap-second, smear and no-leap fixtures.
#
# Runs under `e2e/lib/runner.sh` (BD-0049, §45.2) and validates through `frr-harness validate-log`
# (BD-0048). No `frr` verb covers these library checks, so all seven steps are `artifact_step` records over
# plain child processes (CV-8); no child exit is compared with CV-3. `refusal_code` is a Cab-only field, so
# the `leap-refused` predicate asserts RC-531 inside its step report.
#
# Steps (denominator 7, bead BD-0345):
#   1. leap-refused            timescale::leap_refused_rc531    staged LeapSecond, RC-531
#   2. leap-converted          timescale::leap_converted_tai    TAI 1483228836000 ms, 3 SI s across the leap
#   3. smear-declared          timescale::smear_declared        UTC 23:59:60.800, bound 3473 ns, Before
#   4. smear-undeclared        timescale::smear_undeclared      Unresolved
#   5. no-leap-control         timescale::no_leap_control       exact 109800250 ms
#   6. mut-dr-p12-clamp        mutation-lane row                Killed, green baseline, activation
#   7. mut-dr-p12-smear-as-utc mutation-lane row                Killed, green baseline, activation
#
# Inputs (compiled artifacts; the script never invokes cargo):
#   TIMESCALE_BIN        unmutated `timescale` test binary (default: newest under $CARGO_TARGET_DIR without a
#                        mutant marker)
#   TIMESCALE_CLAMP_BIN  `mut-dr-p12-clamp` build, used by the planted run (default: newest marked build)
#   DR15_MUTATION_REPORT `xtask mutants --only mut-dr-p12-clamp --only mut-dr-p12-smear-as-utc` report
#                        (default: <repo>/target/mutants/report.json)
#
# Planted negative run:
#   E2E_PLANT=clamp_build runs step 1 on the production build with clamping (`mut-dr-p12-clamp`); expected
#   exit 2 with first failing step 1 (`leap-refused`).
set -euo pipefail

CALLER_PWD="$(pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

case "${E2E_PLANT:-}" in
  ""|clamp_build) ;;
  *)
    echo "[m0_dr_case_15] unknown E2E_PLANT=${E2E_PLANT} (expected unset or clamp_build)" >&2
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

# Newest executable `timescale-<hash>` (classic `deps/` or build-dir `build/frr-core/<hash>/out/`). With
# no marker argument, binaries carrying any mutant activation marker are skipped; with one, only binaries
# carrying that marker qualify (the mutation lane links its feature builds into the same build dir).
_newest_bin() {
  local marker="${1:-}" best="" cand
  for cand in "$TARGET_BASE"/debug/deps/timescale-* "$TARGET_BASE"/debug/build/frr-core/*/out/timescale-*; do
    [ -e "$cand" ] || continue
    case "$cand" in *.d|*.dSYM|*.rlib|*.rmeta|*.o) continue ;; esac
    [ -f "$cand" ] && [ -x "$cand" ] || continue
    if [ -z "$marker" ]; then
      if grep -q -a 'MUTANT_ACTIVATED: mut-' "$cand" 2>/dev/null; then continue; fi
    else
      grep -q -a "MUTANT_ACTIVATED: $marker" "$cand" 2>/dev/null || continue
    fi
    if [ -z "$best" ] || [ "$cand" -nt "$best" ]; then best="$cand"; fi
  done
  printf '%s\n' "${best:-$TARGET_BASE/debug/deps/timescale-missing${marker:+-$marker}}"
}

TS_BIN="$(_abs_path "${TIMESCALE_BIN:-$(_newest_bin)}")"
STEP1_BIN="$TS_BIN"
if [ "${E2E_PLANT:-}" = "clamp_build" ]; then
  STEP1_BIN="$(_abs_path "${TIMESCALE_CLAMP_BIN:-$(_newest_bin mut-dr-p12-clamp)}")"
fi
MUT_REPORT="$(_abs_path "${DR15_MUTATION_REPORT:-$E2E_REPO/target/mutants/report.json}")"
HELPER="$HERE/lib/dr_case_13_14.py"
LEAP_TABLE="$E2E_REPO/fixtures/core/timescale/Leap_Second.dat"

P1='passed == 1 && failed == 0 && refusal_code == "RC-531" && staged == "LeapSecond"'
P2='passed == 1 && failed == 0 && tai_ms == "1483228836000" && si_elapsed_ms == "3000"'
P3='passed == 1 && failed == 0 && utc == "2016-12-31T23:59:60.800Z" && bound_ns == "3473" && verdict == "Before"'
P4='passed == 1 && failed == 0 && verdict == "Unresolved"'
P5='passed == 1 && failed == 0 && elapsed_ms == "109800250"'
PM='outcome == "Killed" && baseline == "green" && activation != null'

_json() { printf '%s' "$1" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))'; }
_sha() { python3 -I -c 'import hashlib,sys,os; p=sys.argv[1]; print("sha256:"+hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else "missing")' "$1"; }

e2e_plan --spec - <<JSON
{
  "bead": "BD-0345",
  "breakdown": {
    "dr_case": 15,
    "inputs": {
      "leap_table": "fixtures/core/timescale/Leap_Second.dat",
      "leap_table_blake3": "173a33453905d31df6512c11883dba6f80537effc0fad1caab46b0a31d881382",
      "leap_table_sha256": "$(_sha "$LEAP_TABLE")",
      "mutation_report_sha256": "$(_sha "$MUT_REPORT")"
    }
  },
  "steps": [
    { "step": "leap-refused", "kind": "artifact_step", "required": true, "object": "leap_refused.json", "predicate": $(_json "$P1") },
    { "step": "leap-converted", "kind": "artifact_step", "required": true, "object": "leap_converted.json", "predicate": $(_json "$P2") },
    { "step": "smear-declared", "kind": "artifact_step", "required": true, "object": "smear_declared.json", "predicate": $(_json "$P3") },
    { "step": "smear-undeclared", "kind": "artifact_step", "required": true, "object": "smear_undeclared.json", "predicate": $(_json "$P4") },
    { "step": "no-leap-control", "kind": "artifact_step", "required": true, "object": "no_leap_control.json", "predicate": $(_json "$P5") },
    { "step": "mut-dr-p12-clamp", "kind": "artifact_step", "required": true, "object": "mut_clamp.json", "predicate": $(_json "$PM") },
    { "step": "mut-dr-p12-smear-as-utc", "kind": "artifact_step", "required": true, "object": "mut_smear_as_utc.json", "predicate": $(_json "$PM") }
  ]
}
JSON

# A missing binary is invoked directly so frr-harness records a genuine launch runner_fault.
_libtest() {
  local step="$1" obj="$2" pred="$3" bin="$4" test="$5"
  if [ -x "$bin" ]; then
    e2e_artifact_step "$step" "$obj" "$pred" -- python3 -I "$HELPER" libtest "$bin" "$test" "$E2E_RUN_DIR/$obj"
  else
    e2e_artifact_step "$step" "$obj" "$pred" -- "$bin" "$test" --exact
  fi
}

_libtest leap-refused leap_refused.json "$P1" "$STEP1_BIN" leap_refused_rc531
_libtest leap-converted leap_converted.json "$P2" "$TS_BIN" leap_converted_tai
_libtest smear-declared smear_declared.json "$P3" "$TS_BIN" smear_declared
_libtest smear-undeclared smear_undeclared.json "$P4" "$TS_BIN" smear_undeclared
_libtest no-leap-control no_leap_control.json "$P5" "$TS_BIN" no_leap_control
e2e_artifact_step mut-dr-p12-clamp mut_clamp.json "$PM" -- \
  python3 -I "$HELPER" mutant "$MUT_REPORT" mut-dr-p12-clamp "$E2E_RUN_DIR/mut_clamp.json"
e2e_artifact_step mut-dr-p12-smear-as-utc mut_smear_as_utc.json "$PM" -- \
  python3 -I "$HELPER" mutant "$MUT_REPORT" mut-dr-p12-smear-as-utc "$E2E_RUN_DIR/mut_smear_as_utc.json"

e2e_finish
