# shellcheck shell=bash
# Shared e2e runner helper (BD-0049, plan §45.2). Source it from an e2e script:
#
#   set -euo pipefail
#   source "$(dirname "$0")/lib/runner.sh"
#   e2e_plan --spec - <<'JSON'
#   { "bead": "BD-XXXX", "steps": [ ... ] }
#   JSON
#   e2e_cab_step step_one -- frr ...
#   e2e_artifact_step step_two report.json 'ok == true' -- producer ...
#   e2e_finish
#
# Records are written to <run_dir>/log.jsonl ONLY by `frr-harness e2e`, never by
# the script. A failing step stops the run (remaining steps are recorded
# `unexecuted`), retains a crash pack, emits one runner-computed summary, and
# validates the run through `frr-harness validate-log`.
#
# Exits follow CV-4 (never 1):
#   0  validated summary met (failed=0, unexecuted=0, all required passed)
#   2  valid log with a required step failed, skipped, or unexecuted
#   3  runner fault (setup/launch/output), interruption, or invalid/incomplete log
#   4  CLI usage error
#
# Environment:
#   FRR_HARNESS_BIN  explicit path to the `frr-harness` binary
#   E2E_OUT_ROOT     artifact root (default: <repo>/target/e2e)
#   E2E_RUN_ID       run identifier (default: UTC timestamp + PID)
#   E2E_RUN_DIR      explicit run directory override (for nested sub-runs)
#   E2E_PLANT        declared planted-negative name (recorded in plan + summary)
#   E2E_BYTE_BUDGET  per-run diagnostics + log byte cap
#
# Compatible with macOS bash 3.2 as well as modern bash.

E2E_LIB="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
E2E_REPO="$(cd "$E2E_LIB/../.." && pwd)"
E2E_SCRIPT="${E2E_SCRIPT:-$(basename "${0%.sh}")}"
E2E_RUN_ID="${E2E_RUN_ID:-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
if [ -z "${E2E_RUN_DIR:-}" ]; then
  E2E_RUN_DIR="${E2E_OUT_ROOT:-$E2E_REPO/target/e2e}/$E2E_SCRIPT/$E2E_RUN_ID"
fi
case "$E2E_RUN_DIR" in
  /*) ;;
  *)  E2E_RUN_DIR="$PWD/$E2E_RUN_DIR" ;;
esac
E2E_FINISHED=0
E2E_PLANNED=0
E2E_FINISH_RC=0

_e2e_resolve_harness() {
  local cand=""
  if [ -n "${FRR_HARNESS_BIN:-}" ]; then
    if [ -x "$FRR_HARNESS_BIN" ]; then
      case "$FRR_HARNESS_BIN" in
        /*) printf '%s\n' "$FRR_HARNESS_BIN" ;;
        *)  printf '%s/%s\n' "$PWD" "$FRR_HARNESS_BIN" ;;
      esac
      return 0
    fi
    echo "[e2e] FRR_HARNESS_BIN is not executable: $FRR_HARNESS_BIN" >&2
    return 1
  fi
  for cand in \
    "${CARGO_TARGET_DIR:-}/debug/frr-harness" \
    "${CARGO_TARGET_DIR:-}/release/frr-harness" \
    "$E2E_REPO/target/debug/frr-harness" \
    "$E2E_REPO/target/release/frr-harness" \
    "$E2E_REPO/target/alt/debug/frr-harness" \
    "$E2E_REPO/target/alt/release/frr-harness" \
    "${BUILD_SSD:-}/target/debug/frr-harness" \
    "${BUILD_SSD:-}/target/release/frr-harness"
  do
    if [ -n "$cand" ] && [ -x "$cand" ]; then
      printf '%s\n' "$cand"
      return 0
    fi
  done
  if cand="$(command -v frr-harness 2>/dev/null)" && [ -x "$cand" ]; then
    printf '%s\n' "$cand"
    return 0
  fi
  echo "[e2e] setup fault: cannot locate executable 'frr-harness' (set FRR_HARNESS_BIN or build frr-harness)" >&2
  return 1
}

if ! E2E_HARNESS="$(_e2e_resolve_harness)"; then
  E2E_FINISHED=1
  exit 3
fi
FRR_HARNESS_BIN="$E2E_HARNESS"
export E2E_REPO E2E_SCRIPT E2E_RUN_ID E2E_RUN_DIR E2E_HARNESS FRR_HARNESS_BIN

# e2e_plan [--spec <file|->]
# Reads the plan specification JSON (from stdin when `--spec -` or omitted) and
# writes <run_dir>/plan.json before any step executes.
e2e_plan() {
  mkdir -p "$E2E_RUN_DIR" || {
    echo "[e2e] setup fault: cannot create $E2E_RUN_DIR" >&2
    E2E_FINISHED=1
    exit 3
  }
  local rc=0
  "$E2E_HARNESS" e2e plan "$E2E_RUN_DIR" --script "$E2E_SCRIPT" --run-id "$E2E_RUN_ID" "$@" || rc=$?
  if [ "$rc" -ne 0 ]; then
    E2E_FINISHED=1
    exit 3
  fi
  E2E_PLANNED=1
}

# e2e_cab_step <step> -- <frr> <verb> [args...]
e2e_cab_step() {
  local rc=0
  "$E2E_HARNESS" e2e cab-step "$E2E_RUN_DIR" "$@" || rc=$?
  if [ "$rc" -ne 0 ]; then
    e2e_finish
  fi
}

# e2e_artifact_step <step> <object> <expected-digest|predicate> [-- <producer> [args...]]
e2e_artifact_step() {
  local rc=0
  "$E2E_HARNESS" e2e artifact-step "$E2E_RUN_DIR" "$@" || rc=$?
  if [ "$rc" -ne 0 ]; then
    e2e_finish
  fi
}

# e2e_skip <step> <reason>
e2e_skip() {
  local rc=0
  "$E2E_HARNESS" e2e skip "$E2E_RUN_DIR" "$1" "$2" || rc=$?
  if [ "$rc" -ne 0 ]; then
    e2e_finish
  fi
}

# e2e_finish_only: finalize unexecuted steps and append the one runner-computed
# summary without exiting, recording the runner's CV-4 exit in E2E_FINISH_RC.
e2e_finish_only() {
  if [ "$E2E_FINISHED" -eq 1 ]; then
    return 0
  fi
  E2E_FINISHED=1
  if [ "$E2E_PLANNED" -ne 1 ]; then
    echo "[e2e] e2e_finish called before e2e_plan" >&2
    E2E_FINISH_RC=3
    return 0
  fi
  E2E_FINISH_RC=0
  "$E2E_HARNESS" e2e finish "$E2E_RUN_DIR" || E2E_FINISH_RC=$?
}

# e2e_finish: finalize, run `frr-harness validate-log` on the run directory,
# and exit with the CV-4 verdict (0 met, 2 unmet, 3 fault/invalid/incomplete).
e2e_finish() {
  e2e_finish_only
  local val_rc=0
  "$E2E_HARNESS" validate-log "$E2E_RUN_DIR" > "$E2E_RUN_DIR/validate_log.json" || val_rc=$?
  if [ "$E2E_FINISH_RC" -eq 3 ] || [ "$val_rc" -eq 3 ]; then
    exit 3
  fi
  exit "$val_rc"
}

_e2e_on_exit() {
  local rc=$?
  if [ "$E2E_FINISHED" -eq 1 ]; then
    return "$rc"
  fi
  if [ "$rc" -ne 0 ] && [ "$E2E_PLANNED" -eq 1 ]; then
    E2E_FINISHED=1
    "$E2E_HARNESS" e2e interrupt "$E2E_RUN_DIR" \
      "script exited $rc before e2e_finish (unplanned termination)" || true
    exit 3
  fi
  if [ "$E2E_PLANNED" -eq 1 ]; then
    e2e_finish
  fi
  exit 3
}

_e2e_on_signal() {
  E2E_FINISHED=1
  if [ "$E2E_PLANNED" -eq 1 ]; then
    "$E2E_HARNESS" e2e interrupt "$E2E_RUN_DIR" \
      "signal $1 before e2e_finish" --signal "$1" || true
  fi
  exit 3
}

trap _e2e_on_exit EXIT
trap '_e2e_on_signal TERM' TERM
trap '_e2e_on_signal INT' INT
