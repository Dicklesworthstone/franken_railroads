#!/usr/bin/env bash
# BDX-0112. Use a matching native xtask and web/engine/dist/frr.wasm. Supply
# FRR_NATIVE_BUILD and FRR_WASM_BUILD for build provenance. A second run with
# E2E_PLANT=omit_incumbent must lose precisely index 310 on railroad 42, search 7.
set -euo pipefail
umask 077
HERE="$(cd "$(dirname "$0")" && pwd)"
HELPER="$HERE/lib/web_gym_accounting.py"
export FRR_NATIVE="${FRR_NATIVE:-${XTASK_BIN:-$HERE/../target/debug/xtask}}"
case "$FRR_NATIVE" in /*) ;; *) FRR_NATIVE="$PWD/$FRR_NATIVE" ;; esac
if [[ $# == 0 ]]; then
  export E2E_RUN_ID="${E2E_RUN_ID:-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
  export E2E_RUN_DIR="${E2E_RUN_DIR:-${E2E_OUT_ROOT:-$HERE/../target/e2e}/web_gym_accounting/$E2E_RUN_ID}"
  case "$E2E_RUN_DIR" in /*) ;; *) E2E_RUN_DIR="$PWD/$E2E_RUN_DIR" ;; esac
  if [[ -e "$E2E_RUN_DIR" || -L "$E2E_RUN_DIR" ]]; then
    echo "The gym run needs a fresh directory at $E2E_RUN_DIR" >&2
    exit 3
  fi
  rc=0
  /bin/bash "$HERE/web_gym_accounting.sh" run || rc=$?
  case "$rc" in
    0|2) python3 -IB "$HELPER" verify "$E2E_RUN_DIR" "$rc" "${E2E_PLANT:-}" || exit 3 ;;
    *) exit 3 ;;
  esac
  exit "$rc"
fi
[[ $# == 1 && "$1" == run ]] || exit 3
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"
spec="$(python3 -IB "$HELPER" plan)" || exit 3
e2e_plan --spec - <<< "$spec"
for step in price_grid count_observations present_policy keyboard_recovery; do
  # The runner takes the predeclared predicate from plan.json and hashes the dynamic artifact.
  e2e_artifact_step "$step" "$step.json" sha256 -- python3 -IB "$HELPER" "$step"
done
e2e_finish
