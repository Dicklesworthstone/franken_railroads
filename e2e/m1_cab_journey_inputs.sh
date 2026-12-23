#!/usr/bin/env bash
# BDX-0130. Thirty requests, six malformed commands, two reserved paths.
# All paths remain disconnected. Run again with E2E_PLANT=wrong_until_arm.
set -euo pipefail
umask 077
HERE="$(cd "$(dirname "$0")" && pwd)"
HELPER="$HERE/lib/m1_cab_journey_inputs.py"

# Give every process the same empty client environment. The outer process
# also checks the runner's saved verdict after e2e_finish exits.
if [[ $# == 0 ]]; then
  case "${E2E_PLANT:-}" in
    ""|wrong_until_arm) ;;
    *) echo "Unknown Cab input plant" >&2; exit 3 ;;
  esac
  run_id="${E2E_RUN_ID:-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
  run="${E2E_RUN_DIR:-${E2E_OUT_ROOT:-$HERE/../target/e2e}/m1_cab_journey_inputs/$run_id}"
  case "$run" in /*) ;; *) run="$PWD/$run" ;; esac
  if [[ -e "$run" || -L "$run" ]]; then
    echo "A new Cab run directory is required at $run" >&2
    exit 3
  fi
  base="${CARGO_TARGET_DIR:-$HERE/../target}"
  frr="${FRR_BIN:-$base/debug/frr}"
  producer="${FRR_JOURNEY_BIN:-$base/debug/examples/journey_inputs}"
  harness="${FRR_HARNESS_BIN:-$base/debug/frr-harness}"
  case "$frr" in /*) ;; *) frr="$PWD/$frr" ;; esac
  case "$producer" in /*) ;; *) producer="$PWD/$producer" ;; esac
  case "$harness" in /*) ;; *) harness="$PWD/$harness" ;; esac
  rc=0
  env -i PATH="$PATH" HOME="$run/work/home" XDG_STATE_HOME="$run/work/state" \
    XDG_CONFIG_HOME="$run/work/config" XDG_DATA_HOME="$run/work/data" \
    XDG_CACHE_HOME="$run/work/cache" XDG_RUNTIME_DIR="$run/work/runtime" \
    FRR_BIN="$frr" FRR_JOURNEY_BIN="$producer" FRR_HARNESS_BIN="$harness" \
    E2E_RUN_ID="$run_id" E2E_RUN_DIR="$run" E2E_PLANT="${E2E_PLANT:-}" \
    /bin/bash "$HERE/m1_cab_journey_inputs.sh" run || rc=$?
  case "$rc" in
    0|2) python3 -IB "$HELPER" verify "$run" "$rc" "${E2E_PLANT:-}" || exit 3 ;;
    *) exit 3 ;;
  esac
  exit "$rc"
fi

[[ "$1" == run && $# == 1 ]] || exit 3
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"
mkdir -p "$E2E_RUN_DIR/work"
mkdir "$HOME" "$XDG_STATE_HOME" "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME" "$XDG_DATA_HOME" "$XDG_RUNTIME_DIR"
spec="$(python3 -IB "$HELPER" plan)" || exit 3
e2e_plan --spec - <<< "$spec"
e2e_artifact_step typed_inputs typed_inputs.json 'checked == 30 && mismatches == 0' -- \
  python3 -IB "$HELPER" typed_inputs

# Unpack literal argv, including any whitespace. Never evaluate a rendered
# command as shell source. The file is retained for independent replay.
python3 -IB "$HELPER" argv
while IFS= read -r -d '' step <&3; do
  IFS= read -r -d '' count <&3
  argv=()
  for ((i=0; i<count; i++)); do
    IFS= read -r -d '' token <&3
    argv+=("$token")
  done
  e2e_cab_step "$step" -- "$FRR_BIN" "${argv[@]}"
done 3< "$E2E_RUN_DIR/argv.nul"

e2e_artifact_step evidence evidence.json 'calls == 38 && violations == 0' -- \
  python3 -IB "$HELPER" evidence
e2e_finish
