#!/usr/bin/env bash
# BD-0059. Replay a filed M0 gate. The CI fixture is always named in the
# plan, cannot file evidence and is only supplied before a live filing.
set -euo pipefail
case "${E2E_PLANT:-}" in
  ""|verdict_flipped) ;;
  *) echo "unknown GATE-KERN-1 plant" >&2; exit 4 ;;
esac
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
export XTASK_BIN="${XTASK_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/xtask}"
case "$XTASK_BIN" in /*) ;; *) XTASK_BIN="$PWD/$XTASK_BIN" ;; esac
helper="$here/lib/m0_gate_kern1.py"
basis=ledger
if [[ -n "${FRR_KERN1_PLANTED_ROOT:-}" ]]; then basis=planted-fixture; fi
# Bash 5.3 on macOS can block in heredoc_write before the reader starts.
# An independent writer lets the harness drain the entire plan.
plan='
{
  "bead":"BD-0059",
  "breakdown":{"basis":"'"$basis"'","gate":"GATE-KERN-1","key":"m0-spike"},
  "steps":[
    {"step":"replay","kind":"artifact_step","required":true,"object":"replay.json",
     "predicate":"child_exit == 0 && record_matches == true && len(unresolved_evidence) == 0 && len(invalid_evidence) == 0",
     "record":["gate","key","evidence","record_matches","unresolved_evidence","invalid_evidence","failure"]},
    {"step":"record","kind":"artifact_step","required":true,"object":"record.json",
     "predicate":"child_exit == 0 && cv1 == true && template == true && linked == true && figures == true && labels == true",
     "record":["source","source_sha256","decision","figures","failure"]},
    {"step":"key","kind":"artifact_step","required":true,"object":"key.json",
     "predicate":"child_exit == 0 && schema == true && active == true && filer == \"BD-0059\" && same_filer == true",
     "record":["source","source_sha256","filer","active","failure"]},
    {"step":"ledger","kind":"artifact_step","required":true,"object":"ledger.json",
     "predicate":"child_exit == 0 && indexed == true && len(scoped_violations) == 0",
     "record":["source","source_sha256","indexed","scoped_violations","failure"]},
    {"step":"uses","kind":"artifact_step","required":true,"object":"uses.json",
     "predicate":"child_exit == 0 && checked == true && len(defects) == 0 && use_count >= 0",
     "record":["source","source_sha256","use_count","defects","failure"]},
    {"step":"missing_allocation","kind":"artifact_step","required":true,"object":"missing_allocation.json",
     "predicate":"child_exit == 0 && verdict == \"fail\" && reason == \"invalid-evidence\" && len(unresolved_evidence) == 0 && len(invalid_evidence) == 1",
     "record":["reason","invalid_evidence","failure"]},
    {"step":"undeclared_key","kind":"artifact_step","required":true,"object":"undeclared_key.json",
     "predicate":"child_exit == 0 && undeclared_keys == 1 && named == true",
     "record":["source","source_sha256","undeclared_keys","planted_path","failure"]}
  ]
}'
e2e_plan --spec - < <(printf '%s\n' "$plan")
for step in replay record key ledger uses missing_allocation undeclared_key; do
  e2e_artifact_step "$step" "$step.json" sha256 -- python3 -I "$helper" "$step"
done
e2e_finish
