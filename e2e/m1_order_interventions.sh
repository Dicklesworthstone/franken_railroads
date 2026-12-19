#!/usr/bin/env bash
# BDX-0058. Use built binaries. The runner owns the log, crash pack and CV-4 exit.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

HELPER="$HERE/lib/order_interventions.py"
XTASK="${XTASK_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/xtask}"
case "$XTASK" in /*) ;; *) XTASK="$PWD/$XTASK" ;; esac
case "${E2E_PLANT:-}" in
  ""|drop-arm|duplicate-arm|wrong-car|moved-pending|double-replay|spent-twice) ;;
  *) echo "unsupported order intervention plant" >&2; exit 3 ;;
esac
PREDICATE="child_exit == 0 && ok == true && digest != null"
PLAN="$(python3 -I "$HELPER" plan "$PREDICATE")" || exit 3
e2e_plan --spec - <<< "$PLAN"
STEPS="$(python3 -I -c 'import json,sys; print("\n".join(s["step"] for s in json.load(sys.stdin)["steps"]))' <<< "$PLAN")" || exit 3
while IFS= read -r step; do
  if [ ! -x "$XTASK" ]; then
    # Let the runner classify a launch fault, retaining every unexecuted step.
    e2e_artifact_step "$step" "$step.json" "$PREDICATE" -- "$XTASK" --list
  fi
  e2e_artifact_step "$step" "$step.json" "$PREDICATE" -- python3 -I "$HELPER" "$step" "$XTASK"
done <<< "$STEPS"
e2e_finish
