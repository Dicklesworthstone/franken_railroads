#!/usr/bin/env bash
# BDX-0044 and BDX-0054. Run both epochs, including explicit missing-DB
# errors on fresh exports and the isolated advancing-snapshot checks.
set -euo pipefail
if [ "$#" -ne 0 ]; then
  echo "usage: e2e/m0_tracker_modes.sh" >&2
  exit 4
fi
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"
HELPER="$HERE/lib/tracker_modes.py"
PREDICATE="child_exit == 0 && ok == true && digest != null && raw_exit == expected_exit"
PLAN="$(python3 -IB "$HELPER" plan "$PREDICATE")" || exit 3
e2e_plan --spec - <<< "$PLAN"
STEPS="$(python3 -IB -c 'import json,sys; print("\n".join(s["step"] for s in json.load(sys.stdin)["steps"]))' <<< "$PLAN")" || exit 3
SNAPSHOT="$(python3 -IB -c 'import json,sys; print(json.dumps(json.load(sys.stdin)["breakdown"]["inputs"]))' <<< "$PLAN")" || exit 3
while IFS= read -r step; do
  e2e_artifact_step "$step" "$step.json" "$PREDICATE" -- python3 -IB "$HELPER" "$step" "$SNAPSHOT"
done <<< "$STEPS"
e2e_finish
