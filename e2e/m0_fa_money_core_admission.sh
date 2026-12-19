#!/usr/bin/env bash
# BD-0347. Use the actual test executables from one paired build.
# FA_BATTERY_BIN and FA_ADMISSION_BIN are frr-core's fa_money_battery and
# fa_admission with fa-money-alloc,fa-money-probe. FA_REGISTRY_BIN is xtask's
# fa_admission. Supply FA_GATE_RECORD (basename) and FA_CLOSURE_REPORT (the
# check-deps JSON for every production binary) to evaluate a filed decision.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

case "${E2E_PLANT:-}" in
  ""|envelope_mismatch) ;;
  *) echo "unsupported FA admission plant" >&2; exit 3 ;;
esac
absolute_path() {
  case "$1" in /*) printf '%s' "$1" ;; *) printf '%s/%s' "$PWD" "$1" ;; esac
}
# The runner owns setup/launch failures. A missing binary must leave all
# seven steps accounted for, with no search for an older matching executable.
BATTERY="$(absolute_path "${FA_BATTERY_BIN:-missing-FA_BATTERY_BIN}")"
ADMISSION="$(absolute_path "${FA_ADMISSION_BIN:-missing-FA_ADMISSION_BIN}")"
REGISTRY="$(absolute_path "${FA_REGISTRY_BIN:-missing-FA_REGISTRY_BIN}")"
XTASK="$(absolute_path "${XTASK_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/xtask}")"
if [ -n "${FA_CLOSURE_REPORT:-}" ]; then
  FA_CLOSURE_REPORT="$(absolute_path "$FA_CLOSURE_REPORT")"
  export FA_CLOSURE_REPORT
fi
e2e_plan --spec - <<'JSON'
{
  "bead":"BD-0347",
  "steps":[
    {"step":"battery","kind":"artifact_step","required":true,"object":"battery.json","predicate":"child_exit == 0 && len(cases) == 12"},
    {"step":"schema","kind":"artifact_step","required":true,"object":"schema.json","predicate":"child_exit == 0 && ok == true"},
    {"step":"missing","kind":"artifact_step","required":true,"object":"missing.json","predicate":"child_exit == 0 && ok == true"},
    {"step":"binding","kind":"artifact_step","required":true,"object":"binding.json","predicate":"child_exit == 0 && ok == true"},
    {"step":"envelope","kind":"artifact_step","required":true,"object":"envelope.json","predicate":"child_exit == 0 && ok == true"},
    {"step":"gate","kind":"artifact_step","required":true,"object":"gate.json","predicate":"child_exit == 0 && ok == true"},
    {"step":"ledger","kind":"artifact_step","required":true,"object":"ledger.json","predicate":"child_exit == 0 && violations == 0"}
  ]
}
JSON
FRR_BATTERY_RECEIPT_OUT=battery.json e2e_artifact_step battery battery.json \
  'child_exit == 0 && len(cases) == 12' -- "$BATTERY" --exact receipt_complete --nocapture

admission_step() {
  FRR_ADMISSION_OUT="$1.json" FRR_ADMISSION_BATTERY=battery.json \
    e2e_artifact_step "$1" "$1.json" 'child_exit == 0 && ok == true' -- \
      "$2" --exact "$3" --nocapture
}
admission_step schema "$REGISTRY" admission_record_validates
admission_step missing "$REGISTRY" missing_field_fails
admission_step binding "$ADMISSION" battery_receipt_bound
admission_step envelope "$ADMISSION" envelope_digest_equal
admission_step gate "$REGISTRY" gate_record_fields
e2e_artifact_step ledger ledger.json 'child_exit == 0 && violations == 0' -- \
  "$XTASK" registry-check docs/delivery --repo "$E2E_REPO" --out ledger.json
e2e_finish
