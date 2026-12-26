#!/usr/bin/env bash
# BDX-0045. Set FRR_BIN and FRR_HARNESS_BIN to matching sibling executables.
# Each E2E_PLANT in lib/cab_evidence.py requires a separate fresh run.
set -euo pipefail
umask 077
HERE="$(cd "$(dirname "$0")" && pwd)"
HELPER="$HERE/lib/cab_evidence.py"

if [[ $# -eq 0 ]]; then
  id="${E2E_RUN_ID:-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
  run="${E2E_RUN_DIR:-${E2E_OUT_ROOT:-$HERE/../target/e2e}/m0_cab_evidence/$id}"
  base="${CARGO_TARGET_DIR:-$HERE/../target}"
  frr="${FRR_BIN:-$base/debug/frr}"
  harness="${FRR_HARNESS_BIN:-$base/debug/frr-harness}"
  case "$run" in /*) ;; *) run="$PWD/$run" ;; esac
  case "$frr" in /*) ;; *) frr="$PWD/$frr" ;; esac
  case "$harness" in /*) ;; *) harness="$PWD/$harness" ;; esac
  if [[ -e "$run" || -L "$run" || ! -x "$frr" || ! -x "$harness" ]]; then
    echo "Cab evidence requires two executable siblings and a new run directory" >&2
    exit 3
  fi
  # No operator credentials, existing journal, daemon settings or real ledger.
  exec env -i PATH="$PATH" HOME="$run/client/home" XDG_STATE_HOME="$run/client/state" \
    XDG_DATA_HOME="$run/client/data" XDG_CONFIG_HOME="$run/client/config" \
    XDG_CACHE_HOME="$run/client/cache" XDG_RUNTIME_DIR="$run/client/runtime" \
    FRR_BIN="$frr" FRR_HARNESS_BIN="$harness" FRR_ROBOT=1 E2E_RUN_DIR="$run" \
    E2E_RUN_ID="$id" E2E_PLANT="${E2E_PLANT:-}" E2E_BYTE_BUDGET="${E2E_BYTE_BUDGET:-}" \
    /bin/bash "$HERE/m0_cab_evidence.sh" run
fi
[[ $# -eq 1 && "$1" == run ]] || exit 4
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"
mkdir -p "$(dirname "$E2E_RUN_DIR")"
mkdir "$E2E_RUN_DIR"
mkdir "$E2E_RUN_DIR/client"
mkdir "$HOME" "$XDG_STATE_HOME" "$XDG_CONFIG_HOME" "$XDG_DATA_HOME" "$XDG_CACHE_HOME" "$XDG_RUNTIME_DIR"
(cd "$E2E_RUN_DIR" && python3 -IB "$HELPER" plan)
e2e_plan --spec "$E2E_RUN_DIR/spec.json"

while IFS= read -r -d '' kind <&3; do
  IFS= read -r -d '' name <&3
  IFS= read -r -d '' count <&3
  case "$kind" in
    prepare|audit)
      step="${kind}_$name"
      e2e_artifact_step "$step" "$step.json" 'ok == true' -- python3 -IB "$HELPER" "$kind" "$name"
      ;;
    cab)
      args=("$FRR_BIN")
      for ((i=0; i<count; i++)); do
        IFS= read -r -d '' arg <&3
        args+=("$arg")
      done
      e2e_cab_step "$name" -- "${args[@]}"
      ;;
    *) exit 3 ;;
  esac
done 3< "$E2E_RUN_DIR/argv.nul"
e2e_finish
