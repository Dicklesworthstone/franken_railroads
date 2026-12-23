#!/usr/bin/env bash
# BDX-0128. Requires the local site inputs, Node with zlib.crc32 and Chromium
# with WebGPU and WebGL2. E2E_PLANT=missing_as_zero must fail only the second step.
set -euo pipefail
umask 077
HERE="$(cd "$(dirname "$0")" && pwd)"
HELPER="$HERE/lib/web_ride_recovery.py"
if [[ $# == 0 ]]; then
  export E2E_RUN_ID="${E2E_RUN_ID:-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
  export E2E_RUN_DIR="${E2E_RUN_DIR:-${E2E_OUT_ROOT:-$HERE/../target/e2e}/web_ride_recovery/$E2E_RUN_ID}"
  case "$E2E_RUN_DIR" in /*) ;; *) E2E_RUN_DIR="$PWD/$E2E_RUN_DIR" ;; esac
  if [[ -e "$E2E_RUN_DIR" || -L "$E2E_RUN_DIR" ]]; then
    echo "The ride needs a fresh run directory at $E2E_RUN_DIR" >&2
    exit 3
  fi
  rc=0
  /bin/bash "$HERE/web_ride_recovery.sh" run || rc=$?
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
for step in load_national_ride test_ground_coverage interrupt_and_reopen exercise_renderers; do
  e2e_artifact_step "$step" "$step.json" sha256 -- python3 -IB "$HELPER" "$step"
done
e2e_finish
