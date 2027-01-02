#!/usr/bin/env bash
# BDX-0124. Only --capture may contact the publisher. Run verification
# separately. Retain the five input bodies outside the source checkout.
set -euo pipefail
umask 077
here="$(cd "$(dirname "$0")" && pwd)"
if [[ $# -eq 1 && $1 == --capture ]]; then
    exec python3 -IB "$here/lib/tc_crossings.py" capture "${FRR_TC_GCI:?private capture directory required}"
fi
[[ $# -eq 0 ]] || exit 3
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
export FRR_TC_GCI_BIN="${FRR_TC_GCI_BIN-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/examples/tc_crossings}"
case "$FRR_TC_GCI_BIN" in
  /*) ;;
  *) export FRR_TC_GCI_BIN="$PWD/$FRR_TC_GCI_BIN" ;;
esac
e2e_plan --spec - <<'JSON'
{
  "bead":"BDX-0124",
  "breakdown":{"setup":"SRC-CA-004 d0f54727-6c0b-4e5a-aa04-ea1463cf9f4c, English 2023. Bind package, terms, preamble, dictionary, CSV and interpretation. Recheck retained bytes, lineage, all 24852 points, histograms, two cuts, restricted-field invariance, schema, duplicate and range controls."},
  "steps":[
    {"step":"bind_capture","kind":"artifact_step","required":true,"object":"bind_capture.json",
     "predicate":"child_exit == 0 && violations == 0 && checked == planned && planned == 6"},
    {"step":"recheck_as_of","kind":"artifact_step","required":true,"object":"recheck_as_of.json",
     "predicate":"child_exit == 0 && violations == 0 && checked == planned && planned == 9"}
  ]
}
JSON
for step in bind_capture recheck_as_of; do
    e2e_artifact_step "$step" "$step.json" sha256 -- python3 -IB "$here/lib/tc_replay.py" "$step"
done
e2e_finish
