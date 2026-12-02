#!/usr/bin/env bash
# Template for FrankenRailroads §45.2 e2e scripts (BD-0049).
#
# Copy this file to `e2e/<name>.sh`, replace `BD-XXXX` and the declared steps,
# and run every Cab or artifact step through `e2e/lib/runner.sh`. Scripts MUST
# NEVER write directly to `log.jsonl`; the shared runner writes every step
# record and the single terminal summary and validates the run with
# `frr-harness validate-log`.
#
# Exit codes (CV-4, never 1):
#   0  all required steps passed and validated log is met
#   2  valid log with a required step failed, skipped, or unexecuted
#   3  runner fault (setup/launch/output), interruption, or invalid/incomplete log
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

# 1. Bind the step plan BEFORE running any step.
#    If E2E_PLANT=<name> is set in the environment, the runner records it in
#    both plan.json and the terminal summary so planted runs are never counted
#    as acceptance evidence.
e2e_plan --spec - <<'JSON'
{
  "bead": "BD-XXXX",
  "steps": [
    {
      "step": "cab_happy_path",
      "kind": "cab_step",
      "required": true,
      "expected_exit": 0,
      "predicate": "ok == true"
    },
    {
      "step": "cab_expected_refusal",
      "kind": "cab_step",
      "required": true,
      "expected_exit": 4,
      "expected_refusal": "RC-617"
    },
    {
      "step": "artifact_check",
      "kind": "artifact_step",
      "required": true,
      "object": "report.json",
      "predicate": "status == \"ok\" && child_exit == 0"
    }
  ]
}
JSON

# 2. Execute each declared step through the runner.
#    An expected typed refusal passes its step and allows subsequent steps to
#    run; any unexpected failure stops the script, marks remaining steps
#    `unexecuted`, retains a crash pack, and exits non-zero.
e2e_cab_step cab_happy_path -- frr status
e2e_cab_step cab_expected_refusal -- frr check-refusal
e2e_artifact_step artifact_check report.json 'status == "ok" && child_exit == 0' -- \
  my-producer --out report.json

# 3. Emit the single runner-computed summary and validate the run directory.
e2e_finish
