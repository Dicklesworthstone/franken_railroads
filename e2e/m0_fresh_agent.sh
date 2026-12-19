#!/usr/bin/env bash
# BD-0056. Capture version in setup, so plan and refused apply each have
# a verdict in the 12-step denominator. Only the shared runner writes the log.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"
FRR="${FRR_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/frr}"
case "$FRR" in /*) ;; *) FRR="$PWD/$FRR" ;; esac
case "$E2E_HARNESS" in /*) ;; *) E2E_HARNESS="$PWD/$E2E_HARNESS" ;; esac
case "${E2E_PLANT:-}" in ""|wrong-refusal|skip-missing-examples) ;; *) exit 3 ;; esac

if [ "$#" -eq 0 ]; then
  exec env -i PATH="$PATH" FRR_BIN="$FRR" FRR_HARNESS_BIN="$E2E_HARNESS" \
    E2E_RUN_ID="$E2E_RUN_ID" E2E_RUN_DIR="$E2E_RUN_DIR" E2E_PLANT="${E2E_PLANT:-}" \
    bash "$HERE/m0_fresh_agent.sh" --isolated
fi
[ "$#" -eq 1 ] && [ "$1" = --isolated ] || exit 3
cd "$E2E_REPO"
umask 077
export HOME="$E2E_RUN_DIR/work/home" XDG_STATE_HOME="$E2E_RUN_DIR/work/state"
export XDG_CONFIG_HOME="$E2E_RUN_DIR/work/config"
unset FRR_ROBOT
HELPER="$HERE/lib/fresh_agent.py"
PLAN="$(python3 -IB "$HELPER" plan "$FRR")" || exit 3
e2e_plan --spec - <<< "$PLAN"
FAULT="$(python3 -IB -c 'import json,sys; print(json.load(sys.stdin)["breakdown"]["setup_fault"])' <<< "$PLAN")"
if [ -n "$FAULT" ]; then
  "$E2E_HARNESS" e2e setup-fault "$E2E_RUN_DIR" robot_docs "$FAULT" || e2e_finish
  exit 3
fi
e2e_cab_step robot_docs -- "$FRR" robot-docs
e2e_cab_step dp_schema -- "$FRR" robot schema frr.dp.batch/1
e2e_cab_step triage -- "$FRR"
e2e_cab_step doctor -- "$FRR" doctor
e2e_cab_step doctor_plan -- "$FRR" doctor plan
e2e_cab_step doctor_apply_other -- "$FRR" doctor apply "$(printf '%064d' 0)"
e2e_cab_step verbs_decide -- "$FRR" verbs --cluster decide
e2e_cab_step mutating_refused -- "$FRR" decide commit dp:x --expect-rev 1
e2e_cab_step release_approve -- "$FRR" release approve d:x
e2e_cab_step unknown_verb -- "$FRR" no-such-verb
e2e_artifact_step examples examples.json sha256 -- python3 -IB "$HELPER" audit "$FRR"
e2e_artifact_step envelopes envelopes.json sha256
e2e_finish
