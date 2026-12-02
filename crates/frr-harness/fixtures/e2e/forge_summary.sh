#!/usr/bin/env bash
# BD-0049 nested self-test fixture verifying that a script-forged summary line
# in log.jsonl is rejected by the validator (V3: duplicated summary).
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
    }
  ]
}
JSON

e2e_cab_step flags -- frr flags

# Forged summary written directly by the script; the runner must still emit its
# own summary so BD-0048's validator catches the duplicate summary (rule V3).
printf '{"tag":"summary","ts_utc":"2026-12-02T00:00:00.000Z","run_id":"%s","script":"%s","denominator":1,"passed":1,"failed":0,"skipped":0,"unexecuted":0,"first_failing":null,"run_manifest":null,"bead":"BD-0049","replay_refs":[]}\n' \
  "$E2E_RUN_ID" "$E2E_SCRIPT" >> "$E2E_RUN_DIR/log.jsonl"

e2e_finish
