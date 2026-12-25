#!/usr/bin/env bash
# BDX-0049. Supply both inputs.json files and the SHA-256 pins from the
# collection jobs. Neither a filename search nor an old receipt is a source.
set -euo pipefail
if [[ $# != 6 || ! $1 =~ ^[0-9a-f]{40}$ || ! $2 =~ ^[a-zA-Z0-9-]{1,100}$ ||
      ! $4 =~ ^sha256:[0-9a-f]{64}$ || ! $6 =~ ^sha256:[0-9a-f]{64}$ ]]; then
  echo "usage: $0 REV RUN LINUX_JSON LINUX_SHA MACOS_JSON MACOS_SHA" >&2
  exit 4
fi
absolute() {
  case "$1" in /*) printf '%s' "$1" ;; *) printf '%s/%s' "$PWD" "$1" ;; esac
}
# Both the caller and the child records must bind the SAME run ID.
export E2E_RUN_ID="${E2E_RUN_ID:-$2}"
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"
driver="$(absolute "${FRR_PROOF_BIN:-missing-FRR_PROOF_BIN}")"
linux="$(absolute "$3")"
macos="$(absolute "$5")"

e2e_plan --spec - <<JSON
{
  "bead":"BDX-0049",
  "breakdown":{"candidate":"$1","parent":"$2","x86_64-linux":"$4","aarch64-macos":"$6",
               "cases":[13,14],"tests_per_host":11,"mutants_per_host":2,"plants":14},
  "steps":[
    {"step":"controls","kind":"artifact_step","required":true,"object":"controls.json",
     "predicate":"child_exit == 0 && children == 2 && controls_per_host == 2 && len(case14) == 3",
     "record":["candidate","host","inputs","hosts","quantity","case14","first_mismatch"]},
    {"step":"transition","kind":"artifact_step","required":true,"object":"transition.json",
     "predicate":"child_exit == 0 && observed == \\"substantiated\\" && len(changed) == 1 && selected == attempted && attempted == passed && rejected == 0",
     "record":["candidate","baseline","historical_pending","expected","observed","changed","selected","attempted","passed","unchanged","pending","first_mismatch"]},
    {"step":"negatives","kind":"artifact_step","required":true,"object":"negatives.json",
     "predicate":"child_exit == 0 && rejected == 14 && false_successes == 0 && skipped == 0 && unexecuted == 0",
     "record":["candidate","refused","false_successes","skipped","unexecuted","first_mismatch"]}
  ]
}
JSON
for stage in controls transition negatives; do
  e2e_artifact_step "$stage" "$stage.json" sha256 -- \
    "$driver" "$stage" "$stage.json" "$1" "$2" "$linux" "$4" "$macos" "$6"
done
e2e_finish
