#!/usr/bin/env bash
# BDX-0043. The native report and checkpoint comparisons each run in fresh processes.
set -euo pipefail
if [[ $# != 0 ]]; then
  echo "usage: m1_returned_car.sh" >&2
  exit 4
fi
HERE="$(cd "$(dirname "$0")" && pwd)"
XTASK="${XTASK_BIN:-${CARGO_TARGET_DIR:-$HERE/../target}/debug/xtask}"
case "$XTASK" in /*) ;; *) XTASK="$PWD/$XTASK" ;; esac
CHECK="$HERE/lib/returned_car.py"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"
PREDICATE="child_exit == 0 && ok == true && digest != null"
PLAN="$(python3 -IB "$CHECK" plan "$PREDICATE")" || exit 3
e2e_plan --spec - <<< "$PLAN"
STEPS="$(python3 -IB -c 'import json,sys; print("\n".join(s["step"] for s in json.load(sys.stdin)["steps"]))' <<< "$PLAN")" || exit 3
while IFS= read -r step; do
  e2e_artifact_step "$step" "$step.json" "$PREDICATE" -- python3 -IB "$CHECK" step "$XTASK" "$step"
done <<< "$STEPS"
e2e_finish
