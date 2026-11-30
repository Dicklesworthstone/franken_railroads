#!/usr/bin/env bash
# BD-0007.3 e2e: the Week-0 runner judged on three fixture sub-runs (CV-8).
# Each outer step runs one fixture as a plain child, then reads that sub-run's
# log.jsonl: the object must be a valid e2e log, and the predicate checks its
# summary and the sub-run's CV-4 exit (child_exit).
#
# Planted negative: E2E_PLANT=forge_summary makes the passing fixture write its
# own summary line; the sub-run log is then invalid and this script exits 3.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
source "$HERE/lib/week0_runner.sh"
FX="$HERE/fixtures/week0_runner"
SUB="$W0_RUN_DIR/sub"

P_PASS='summary.denominator == 3 && summary.passed == 3 && validator.met == true && child_exit == 0'
P_FAIL='summary.failed == 1 && summary.unexecuted == 1 && summary.first_failing == "check" && child_exit == 2'
P_FAULT='faults == 1 && summary.first_failing == "produce" && summary.unexecuted == 1 && child_exit == 3'

w0_plan BD-0007.3 \
  sub_pass sub/pass/run/log.jsonl "$P_PASS" \
  sub_fail sub/fail/run/log.jsonl "$P_FAIL" \
  sub_launch_fault sub/launch_fault/run/log.jsonl "$P_FAULT"

w0_artifact_step sub_pass sub/pass/run/log.jsonl "$P_PASS" -- \
  env W0_OUT_ROOT="$SUB" W0_RUN_ID=run bash "$FX/pass.sh"
w0_artifact_step sub_fail sub/fail/run/log.jsonl "$P_FAIL" -- \
  env W0_OUT_ROOT="$SUB" W0_RUN_ID=run bash "$FX/fail.sh"
w0_artifact_step sub_launch_fault sub/launch_fault/run/log.jsonl "$P_FAULT" -- \
  env W0_OUT_ROOT="$SUB" W0_RUN_ID=run bash "$FX/launch_fault.sh"
w0_finish
