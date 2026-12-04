#!/usr/bin/env bash
# BD-0344 (`frr-877.8`) e2e: DR suite cases 13 and 14 (r7, DR E07, EX-04; PO-DET-8).
#
# Runs under `e2e/lib/runner.sh` (BD-0049, §45.2) and validates through
# `frr-harness validate-log` (BD-0048). No `frr` verb covers these library
# checks, so all four steps are `artifact_step` records over plain child
# processes (CV-8); producer exit codes are never checked against CV-3.
#
# Steps (denominator 4, bead BD-0344):
#   1. case13-control  amount_result::case13_control          passed == 1 && failed == 0
#   2. case13-mutant   mutation-lane row for mut-dr-13-midpoint  Killed, green baseline, activation
#   3. case14-control  typed_eq::case14_control               passed == 1 && failed == 0
#   4. case14-mutant   mut-dr-14-units Killed by case14_compile_fail, and check-contracts refusing the
#                      planted dollars-versus-car-hours equation with exactly one contracts/equation-units hit
#
# Inputs (compiled artifacts; the script never invokes cargo):
#   AMOUNT_RESULT_BIN, TYPED_EQ_BIN  test binaries (default: newest under $CARGO_TARGET_DIR/debug/deps)
#   XTASK_BIN                        xtask binary (default: $CARGO_TARGET_DIR/debug/xtask)
#   DR_MUTATION_REPORT               `xtask mutants --only mut-dr-13-midpoint --only mut-dr-14-units` report
#                                    (default: <repo>/target/mutants/report.json)
#
# Planted negative run:
#   E2E_PLANT=mutant_survives substitutes a mutation receipt with outcome Survived; expected exit 2 with
#   `case13-mutant` as the first failing step.
set -euo pipefail

CALLER_PWD="$(pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

case "${E2E_PLANT:-}" in
  ""|mutant_survives) ;;
  *)
    echo "[m0_dr_case_13_14] unknown E2E_PLANT=${E2E_PLANT} (expected unset or mutant_survives)" >&2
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

# Newest executable `<name>-<hash>` test binary under the target dir (classic `deps/` layout or the
# build-dir layout `build/frr-core/<hash>/out/`). `xtask mutants` links its feature builds into the same
# build dir, so binaries carrying a mutant activation marker are skipped: controls run the unmutated build.
_newest_test_bin() {
  local name="$1" best="" cand
  for cand in "$TARGET_BASE"/debug/deps/"$name"-* "$TARGET_BASE"/debug/build/frr-core/*/out/"$name"-*; do
    [ -e "$cand" ] || continue
    case "$cand" in *.d|*.dSYM|*.rlib|*.rmeta|*.o) continue ;; esac
    if grep -q -a 'MUTANT_ACTIVATED: mut-' "$cand" 2>/dev/null; then continue; fi
    if [ -f "$cand" ] && [ -x "$cand" ]; then
      if [ -z "$best" ] || [ "$cand" -nt "$best" ]; then best="$cand"; fi
    fi
  done
  printf '%s\n' "${best:-$TARGET_BASE/debug/deps/$name-missing}"
}

AR_BIN="$(_abs_path "${AMOUNT_RESULT_BIN:-$(_newest_test_bin amount_result)}")"
TE_BIN="$(_abs_path "${TYPED_EQ_BIN:-$(_newest_test_bin typed_eq)}")"
XTASK="$(_abs_path "${XTASK_BIN:-$TARGET_BASE/debug/xtask}")"
MUT_REPORT="$(_abs_path "${DR_MUTATION_REPORT:-$E2E_REPO/target/mutants/report.json}")"
HELPER="$HERE/lib/dr_case_13_14.py"

P1='passed == 1 && failed == 0 && result_line_found == true'
P2='outcome == "Killed" && baseline == "green" && activation != null'
P3='passed == 1 && failed == 0 && result_line_found == true'
P4='compile_fail_matched == true && violations == 1 && rule == "contracts/equation-units"'

_json() { printf '%s' "$1" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))'; }

e2e_plan --spec - <<JSON
{
  "bead": "BD-0344",
  "breakdown": {
    "dr_cases": [13, 14],
    "inputs": {
      "mutation_report_sha256": "$(python3 -I -c 'import hashlib,sys,os; p=sys.argv[1]; print("sha256:"+hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else "missing")' "$MUT_REPORT")"
    }
  },
  "steps": [
    { "step": "case13-control", "kind": "artifact_step", "required": true, "object": "case13_control.json", "predicate": $(_json "$P1") },
    { "step": "case13-mutant", "kind": "artifact_step", "required": true, "object": "case13_mutant.json", "predicate": $(_json "$P2") },
    { "step": "case14-control", "kind": "artifact_step", "required": true, "object": "case14_control.json", "predicate": $(_json "$P3") },
    { "step": "case14-mutant", "kind": "artifact_step", "required": true, "object": "case14_mutant.json", "predicate": $(_json "$P4") }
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

_libtest case13-control case13_control.json "$P1" "$AR_BIN" case13_control

PLANT_ARG=""
if [ "${E2E_PLANT:-}" = "mutant_survives" ]; then PLANT_ARG="survives"; fi
e2e_artifact_step case13-mutant case13_mutant.json "$P2" -- \
  python3 -I "$HELPER" mutant "$MUT_REPORT" mut-dr-13-midpoint "$E2E_RUN_DIR/case13_mutant.json" ${PLANT_ARG:+"$PLANT_ARG"}

_libtest case14-control case14_control.json "$P3" "$TE_BIN" case14_control

if [ -x "$XTASK" ]; then
  e2e_artifact_step case14-mutant case14_mutant.json "$P4" -- \
    python3 -I "$HELPER" case14 "$MUT_REPORT" "$XTASK" "$E2E_REPO" "$E2E_RUN_DIR/case14_lint" "$E2E_RUN_DIR/case14_mutant.json"
else
  e2e_artifact_step case14-mutant case14_mutant.json "$P4" -- "$XTASK" check-contracts
fi

e2e_finish
