#!/usr/bin/env bash
# BDX-0019. FRR_EPI7_REPORTS is the archive of the two CI lane artifacts
# under <commit>/<lane>.json. Its contents never select the review window.
set -euo pipefail
[[ $# == 0 ]] || { echo 'usage: m0_gate_epi_7.sh' >&2; exit 4; }
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
XTASK_BIN="${XTASK_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/xtask}"
[[ "$XTASK_BIN" == /* ]] || XTASK_BIN="$PWD/$XTASK_BIN"
export XTASK_BIN
if [[ -n "${FRR_EPI7_REPORTS:-}" && "$FRR_EPI7_REPORTS" != /* ]]; then
  export FRR_EPI7_REPORTS="$PWD/$FRR_EPI7_REPORTS"
fi

e2e_plan --spec - <<'PLAN'
{
  "bead":"BDX-0019",
  "breakdown":{"gate":"GATE-EPI-7","lanes":["lane-x86_64-linux","lane-aarch64-macos"],
    "controls":["case2","case3","case6","case7","case1"],"window":"first required commit through M0 review, first parent"},
  "steps":[
    {"step":"wiring","kind":"artifact_step","required":true,"object":"wiring.json",
     "predicate":"child_exit == 0 && required_on_both_lanes == true && allow_failure == false && len(lanes) == 2",
     "record":["lanes","workflow_sha256","allowlist_sha256","manifest_sha256","error"]},
    {"step":"mislabel","kind":"artifact_step","required":true,"object":"mislabel.json",
     "predicate":"child_exit == 0 && findings == 1 && rule == \"wording\" && relabel == \"validated (scoped)\"",
     "record":["case","findings","rule","relabel","error"]},
    {"step":"bookkeeping","kind":"artifact_step","required":true,"object":"bookkeeping.json",
     "predicate":"child_exit == 0 && findings == 0 && case == \"case3\"",
     "record":["case","findings","error"]},
    {"step":"receipts","kind":"artifact_step","required":true,"object":"receipts.json",
     "predicate":"child_exit == 0 && findings == 3 && len(refused) == 3",
     "record":["refused","findings","error"]},
    {"step":"extract","kind":"artifact_step","required":true,"object":"extract.json",
     "predicate":"child_exit == 0 && merged_commits > 0 && ungreen_commits == 0 && verdict == \"Pass\"",
     "record":["first","last","merged_commits","green_commits","ungreen_commits","exceptions","error"]},
    {"step":"records","kind":"artifact_step","required":true,"object":"records.json",
     "predicate":"child_exit == 0 && violations == 0 && len(records) == 2 && resolved == true",
     "record":["records","violations","use_sha256","error"]}
  ]
}
PLAN
for step in wiring mislabel bookkeeping receipts extract records; do
  e2e_artifact_step "$step" "$step.json" sha256 -- python3 -IB "$here/lib/gate_epi_7.py" "$step"
done
e2e_finish
