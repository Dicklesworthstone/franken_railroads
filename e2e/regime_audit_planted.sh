#!/usr/bin/env bash
# BD-0089. All four steps use synthetic records at a frozen evidence cut.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"

bin="$(dirname "$FRR_HARNESS_BIN")"
frr="${FRR_BIN:-$bin/frr}"
fixture="${FRR_REGIME_AUDIT_FIXTURE:-$bin/examples/regime_audit}"
case "$frr" in /*) ;; *) frr="$PWD/$frr" ;; esac
case "$fixture" in /*) ;; *) fixture="$PWD/$fixture" ;; esac
driver="$here/lib/regime_audit.py"
inputs="$E2E_RUN_DIR/inputs"
first=planted
third=stay
again=planted
# Plant by changing the source of one invocation. Keep every predicate fixed.
case "${E2E_PLANT:-}" in
  "") ;;
  omit_error) first=clean ;;
  omit_stay) third=clean ;;
  replay_clean) again=clean ;;
  *) echo "unknown regime audit plant" >&2; exit 3 ;;
esac

e2e_plan --spec - < <(python3 -IB "$driver" plan)
"$fixture" "$inputs"
pin="$(python3 -IB "$driver" pin "$inputs")"
e2e_cab_step planted -- "$frr" --robot regime audit --register "$inputs/$first/audit.json"
e2e_cab_step clean -- "$frr" --robot regime audit --register "$inputs/clean/audit.json"
e2e_cab_step stay -- "$frr" --robot regime audit --register "$inputs/$third/audit.json"
e2e_artifact_step repeat receipt_replay.json sha256 -- python3 -IB "$driver" repeat \
  "$E2E_RUN_DIR" "$frr" "$FRR_HARNESS_BIN" "$inputs/$again/audit.json" "$pin"
e2e_finish
