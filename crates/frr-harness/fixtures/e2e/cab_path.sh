#!/usr/bin/env bash
# BD-0049 nested self-test fixture exercising the runner's Cab-step path (§45.2).
# Runs ONLY under `self_test: true` for bead BD-0049 (V12).
set -euo pipefail

FX_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$FX_DIR/../../../.." && pwd)"

# shellcheck source=../../../../e2e/lib/runner.sh
source "$REPO_ROOT/e2e/lib/runner.sh"

e2e_plan --spec - <<'JSON'
{
  "bead": "BD-0049",
  "self_test": true,
  "frr_binary": "crates/frr-harness/fixtures/e2e/bin/frr",
  "steps": [
    {
      "step": "flags",
      "kind": "cab_step",
      "required": true,
      "expected_exit": 0
    },
    {
      "step": "expected_refusal",
      "kind": "cab_step",
      "required": true,
      "expected_exit": 4,
      "expected_refusal": "RC-617"
    },
    {
      "step": "state_assertion",
      "kind": "cab_step",
      "required": true,
      "expected_exit": 0,
      "predicate": "state.ready == true"
    }
  ]
}
JSON

e2e_cab_step flags -- frr flags
e2e_cab_step expected_refusal -- frr check-refusal
e2e_cab_step state_assertion -- frr state-check
e2e_finish
