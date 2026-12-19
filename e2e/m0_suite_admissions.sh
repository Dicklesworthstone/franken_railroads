#!/usr/bin/env bash
# BD-0062. Exercise the installed checker, keeping all mutations in the run directory.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

HELPER="$HERE/lib/suite_admissions.py"
XTASK="${XTASK_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/xtask}"
case "$XTASK" in /*) ;; *) XTASK="$PWD/$XTASK" ;; esac
case "${E2E_PLANT:-}" in
  ""|undeclared_key) ;;
  *) echo "unsupported admissions plant" >&2; exit 3 ;;
esac

PREDICATE="child_exit == 0 && ok == true && digest != null"
PLAN="$(python3 -I "$HELPER" plan "$PREDICATE")" || exit 3
e2e_plan --spec - <<< "$PLAN"
STEPS="$(python3 -I -c 'import json,sys; print("\n".join(s["step"] for s in json.load(sys.stdin)["steps"]))' <<< "$PLAN")" || exit 3
while IFS= read -r step; do
  if [ ! -x "$XTASK" ]; then
    e2e_artifact_step "$step" "$step.json" "$PREDICATE" -- "$XTASK" --list
  fi
  e2e_artifact_step "$step" "$step.json" "$PREDICATE" -- python3 -I "$HELPER" "$step" "$XTASK"
done <<< "$STEPS"
e2e_finish
