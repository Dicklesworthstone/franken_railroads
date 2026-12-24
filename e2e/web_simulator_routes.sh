#!/usr/bin/env bash
# BDX-0127. Run from the repository with the public atlas and both engines
# installed. E2E_PLANT=wrong_cars must fail only compare_charts, pair.online.
set -euo pipefail
umask 077
HERE="$(cd "$(dirname "$0")" && pwd)"
HELPER="$HERE/lib/web_simulator_routes.py"
if [[ $# == 0 ]]; then
  export E2E_RUN_ID="${E2E_RUN_ID:-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
  export E2E_RUN_DIR="${E2E_RUN_DIR:-${E2E_OUT_ROOT:-$HERE/../target/e2e}/web_simulator_routes/$E2E_RUN_ID}"
  case "$E2E_RUN_DIR" in /*) ;; *) E2E_RUN_DIR="$PWD/$E2E_RUN_DIR" ;; esac
  if [[ -e "$E2E_RUN_DIR" || -L "$E2E_RUN_DIR" ]]; then
    echo "Expected a fresh run directory at $E2E_RUN_DIR" >&2
    exit 3
  fi
  rc=0
  /bin/bash "$HERE/web_simulator_routes.sh" run || rc=$?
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
for step in check_public_entries reach_car_seven operate_map read_dated_reports compare_charts keyboard_recovery; do
  e2e_artifact_step "$step" "$step.json" sha256 -- python3 -IB "$HELPER" "$step"
done
e2e_finish
