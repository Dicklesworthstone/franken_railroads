#!/usr/bin/env bash
# BDX-0059. A fresh production sweep is input to an independent assignment search.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

CHECK="$HERE/lib/order_oracle_checks.py"
XTASK="${XTASK_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/xtask}"
case "$XTASK" in /*) ;; *) XTASK="$PWD/$XTASK" ;; esac
PREDICATE="child_exit == 0 && ok == true && digest != null"
PLAN="$(python3 -IB "$CHECK" plan "$PREDICATE")" || exit 3
e2e_plan --spec - <<< "$PLAN"
STEPS="$(python3 -IB -c 'import json,sys; print("\n".join(s["step"] for s in json.load(sys.stdin)["steps"]))' <<< "$PLAN")" || exit 3
while IFS= read -r step; do
  e2e_artifact_step "$step" "$step.json" "$PREDICATE" -- python3 -IB "$CHECK" step "$XTASK" "$step"
done <<< "$STEPS"
e2e_finish
