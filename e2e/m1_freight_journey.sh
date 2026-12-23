#!/usr/bin/env bash
# BDX-0041. Bind the two CI runs to the binaries that the unfiltered
# workspace tests built. Direct operator runs never earn profile credit.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
TARGET="${CARGO_TARGET_DIR:-$HERE/../target}"
case "$TARGET" in /*) ;; *) TARGET="$PWD/$TARGET" ;; esac
if [[ $# == 2 && "$1" == "--profile" && ( "$2" == debug || "$2" == release ) ]]; then
  export FRR_JOURNEY_PROFILE="$2"
  export FRR_HARNESS_BIN="$TARGET/$2/frr-harness"
  export E2E_OUT_ROOT="$TARGET/harness/freight/$2"
  unset E2E_RUN_DIR
  XTASK="$TARGET/$2/xtask"
elif [[ $# == 0 ]]; then
  export FRR_JOURNEY_PROFILE=standalone
  XTASK="${XTASK_BIN:-$TARGET/debug/xtask}"
  case "$XTASK" in /*) ;; *) XTASK="$PWD/$XTASK" ;; esac
else
  echo "usage: m1_freight_journey.sh [--profile debug|release]" >&2
  exit 4
fi
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"
CHECK="$HERE/lib/freight_journey.py"
PREDICATE="child_exit == 0 && ok == true && digest != null"
PLAN="$(python3 -IB "$CHECK" plan "$PREDICATE")" || exit 3
e2e_plan --spec - <<< "$PLAN"
STEPS="$(python3 -IB -c 'import json,sys; print("\n".join(s["step"] for s in json.load(sys.stdin)["steps"]))' <<< "$PLAN")" || exit 3
while IFS= read -r step; do
  e2e_artifact_step "$step" "$step.json" "$PREDICATE" -- python3 -IB "$CHECK" step "$XTASK" "$step"
done <<< "$STEPS"
e2e_finish
