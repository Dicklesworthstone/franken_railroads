#!/usr/bin/env bash
# BDX-0056. E2E_PLANT=omit_refusal removes the candidate's RC-312 envelope.
# The separate BD-0049 synthetic path conflict always runs outside live Cab evidence.
set -euo pipefail
umask 077
case "${E2E_PLANT:-}" in ""|omit_refusal) ;; *) exit 4 ;; esac
[[ $# -eq 0 || ( $# -eq 1 && ${1:-} == --self-test ) ]] || exit 4
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"
HELPER="$HERE/lib/cab_replay.py"
FRR_BIN="${FRR_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/frr}"
case "$FRR_BIN" in /*) ;; *) FRR_BIN="$PWD/$FRR_BIN" ;; esac
export FRR_BIN
[[ -x "$FRR_BIN" && ! -e "$E2E_RUN_DIR" && ! -L "$E2E_RUN_DIR" ]] || exit 3
mkdir -p "$(dirname "$E2E_RUN_DIR")"
mkdir "$E2E_RUN_DIR"

if [[ $# -eq 1 ]]; then
  e2e_plan --spec - < <(printf '%s\n' '{
    "bead":"BD-0049","self_test":true,"steps":[
      {"step":"release_approve","kind":"cab_step","required":true,"expected_exit":7,"expected_refusal":"RC-312"},
      {"step":"runner_setup","kind":"cab_step","required":true,"expected_exit":0}]}')
  mkdir -p "$E2E_RUN_DIR/steps/release_approve/stderr.diag"
  e2e_cab_step release_approve -- "$FRR_BIN" release approve d:x
  e2e_cab_step runner_setup -- "$FRR_BIN" --version
  e2e_finish
fi

e2e_plan --spec - < <(python3 -IB "$HELPER" plan)
for step in bindings fault; do
  e2e_artifact_step "$step" "$step.json" 'child_exit == 0 && ok == true' -- python3 -IB "$HELPER" "$step"
done
e2e_finish
