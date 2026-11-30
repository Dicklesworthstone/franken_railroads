# shellcheck shell=bash
# Week-0 minimal e2e runner (BD-0007.3). Source it from an e2e script:
#
#   set -euo pipefail
#   source "$(dirname "$0")/lib/week0_runner.sh"
#   w0_plan BD-0007.2 \
#     dry_run_rows report.json 'planned == inventory_rows'
#   w0_artifact_step dry_run_rows report.json 'planned == inventory_rows' -- frr-archive ...
#   w0_finish
#
# Records go to target/e2e/<script>/<run_id>/log.jsonl in BD-0049's shapes and
# are written only by e2e/lib/week0_validate.py, never by the script. A failing
# step stops the run (remaining steps are recorded `unexecuted`). Exits follow
# CV-4: 0 all required steps passed, 2 a step failed, was skipped or was not
# executed, 3 a runner fault or an invalid or incomplete log. Exit 1 is never
# the runner's.
#
# Environment: W0_OUT_ROOT (default <repo>/target/e2e), W0_RUN_ID (default a
# UTC timestamp plus the PID), E2E_PLANT (a declared planted-negative name),
# W0_BYTE_BUDGET (log and diagnostics cap, bytes).
# Written for bash 3.2 (the macOS /bin/bash) as well as current bash.

W0_LIB="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
W0_REPO="$(cd "$W0_LIB/../.." && pwd)"
W0_PY="$W0_LIB/week0_validate.py"
W0_SCRIPT="$(basename "${0%.sh}")"
W0_RUN_ID="${W0_RUN_ID:-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
W0_RUN_DIR="${W0_OUT_ROOT:-$W0_REPO/target/e2e}/$W0_SCRIPT/$W0_RUN_ID"
W0_FINISHED=0
W0_PLANNED=0
export W0_RUN_DIR W0_RUN_ID

_w0_py() { python3 -I "$W0_PY" "$@"; }

# w0_plan <bead> <step> <object> <predicate> [<step> <object> <predicate> ...]
w0_plan() {
  local bead="$1"
  shift
  mkdir -p "$W0_RUN_DIR" || { echo "[w0] cannot create $W0_RUN_DIR" >&2; W0_FINISHED=1; exit 3; }
  if ! _w0_py plan "$W0_RUN_DIR" "$W0_SCRIPT" "$bead" "$@"; then
    W0_FINISHED=1
    exit 3
  fi
  W0_PLANNED=1
  echo "[w0] planned $W0_SCRIPT run $W0_RUN_ID in $W0_RUN_DIR" >&2
}

# w0_artifact_step <step> <object> <predicate> [-- <command> ...]
# The command runs as a plain child in the run directory; its exit status is
# recorded only as `child_exit`. The object (relative to the run directory or
# absolute) is digested and the predicate evaluated over it.
w0_artifact_step() {
  local rc=0
  _w0_py step "$W0_RUN_DIR" "$@" || rc=$?
  if [ "$rc" -ne 0 ]; then
    w0_finish
  fi
}

# w0_plan_file <bead> <tsv> [<group> <value>]: the plan from a TSV of
# step/object/predicate[/record-fields] lines (a plan too large for one argv);
# with <group> <value> the summary carries the runner-computed breakdown of
# the judged records (see week0_validate.py plan_file).
w0_plan_file() {
  mkdir -p "$W0_RUN_DIR" || { echo "[w0] cannot create $W0_RUN_DIR" >&2; W0_FINISHED=1; exit 3; }
  if ! _w0_py plan_file "$W0_RUN_DIR" "$W0_SCRIPT" "$@"; then
    W0_FINISHED=1
    exit 3
  fi
  W0_PLANNED=1
  echo "[w0] planned $W0_SCRIPT run $W0_RUN_ID in $W0_RUN_DIR" >&2
}

# w0_check_step <step> <object> <predicate> [-- <command> ...]: as
# w0_artifact_step, but a failed predicate is recorded and the run goes on,
# so independent later checks still run; a runner fault still stops it.
w0_check_step() {
  local rc=0
  _w0_py step "$W0_RUN_DIR" "$@" || rc=$?
  if [ "$rc" -ne 0 ] && [ "$rc" -ne 2 ]; then
    w0_finish
  fi
}

# w0_check_steps <tsv>: many command-less w0_check_step lines in one process.
w0_check_steps() {
  local rc=0
  _w0_py steps "$W0_RUN_DIR" "$1" || rc=$?
  if [ "$rc" -ne 0 ] && [ "$rc" -ne 2 ]; then
    w0_finish
  fi
}

# w0_skip <step> <reason>: a skip is never a pass.
w0_skip() {
  local rc=0
  _w0_py skip "$W0_RUN_DIR" "$1" "$2" || rc=$?
  if [ "$rc" -ne 0 ]; then
    w0_finish
  fi
}

# w0_finish: record unexecuted steps, write the one runner-computed summary,
# validate the log and exit with its CV-4 code.
w0_finish() {
  local rc=0
  if [ "$W0_FINISHED" -eq 1 ]; then
    return 0
  fi
  W0_FINISHED=1
  if [ "$W0_PLANNED" -ne 1 ]; then
    echo "[w0] w0_finish before w0_plan" >&2
    exit 3
  fi
  _w0_py finish "$W0_RUN_DIR" || rc=$?
  exit "$rc"
}

_w0_on_exit() {
  local rc=$?
  if [ "$W0_FINISHED" -eq 1 ]; then
    return 0
  fi
  if [ "$rc" -ne 0 ] && [ "$W0_PLANNED" -eq 1 ]; then
    W0_FINISHED=1
    _w0_py interrupt "$W0_RUN_DIR" "script exited $rc before w0_finish (unplanned termination)" || true
    exit 3
  fi
  if [ "$W0_PLANNED" -eq 1 ]; then
    w0_finish
  fi
  exit 3
}

_w0_on_signal() {
  W0_FINISHED=1
  if [ "$W0_PLANNED" -eq 1 ]; then
    _w0_py interrupt "$W0_RUN_DIR" "signal $1 before w0_finish" || true
  fi
  exit 3
}

trap _w0_on_exit EXIT
trap '_w0_on_signal TERM' TERM
trap '_w0_on_signal INT' INT
