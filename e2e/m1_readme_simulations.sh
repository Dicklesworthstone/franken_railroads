#!/usr/bin/env bash
# BDX-0053. Never run Markdown or build software from this entry point.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
TARGET="${CARGO_TARGET_DIR:-$HERE/../target}"
case "$TARGET" in /*) ;; *) TARGET="$PWD/$TARGET" ;; esac
if [[ $# == 2 && "$1" == --profile && "$2" == debug ]]; then
  export FRR_README_PROFILE=debug
  export CARGO_TARGET_DIR="$TARGET"
  export XTASK_BIN="$TARGET/debug/xtask"
  export SHORTLINE_MEET_BIN="$TARGET/debug/examples/shortline_meet"
  export FRR_BENCH_BIN="$TARGET/release/frr-bench"
  export FRR_HARNESS_BIN="$TARGET/debug/frr-harness"
  E2E_OUT_ROOT="$TARGET/harness/readme/$(uname -s)-$(uname -m)"
  export E2E_OUT_ROOT
  unset E2E_RUN_DIR
elif [[ $# == 0 ]]; then
  export FRR_README_PROFILE=standalone
  export XTASK_BIN="${XTASK_BIN:-$TARGET/debug/xtask}"
  export SHORTLINE_MEET_BIN="${SHORTLINE_MEET_BIN:-$TARGET/debug/examples/shortline_meet}"
  export FRR_BENCH_BIN="${FRR_BENCH_BIN:-$TARGET/release/frr-bench}"
else
  echo 'usage: m1_readme_simulations.sh [--profile debug]' >&2
  exit 4
fi
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"
CHECK="$HERE/lib/readme_simulations.py"
PY="${PYTHON:-python3}"
PREDICATE="child_exit == 0 && ok == true && digest != null"
PLAN="$("$PY" -IB "$CHECK" plan "$PREDICATE")" || exit 3
e2e_plan --spec - <<< "$PLAN"
STEPS="$("$PY" -IB -c 'import json,sys; print("\n".join(s["step"] for s in json.load(sys.stdin)["steps"]))' <<< "$PLAN")" || exit 3
while IFS= read -r step; do
  e2e_artifact_step "$step" "$step.json" "$PREDICATE" -- "$PY" -IB "$CHECK" step "$step"
done <<< "$STEPS"
e2e_finish
