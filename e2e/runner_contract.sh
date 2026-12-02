#!/usr/bin/env bash
# BD-0049 e2e: §45.2 runner contract self-verification (OR2-08, CV-5, CV-8).
#
# BD-0049 precedes the real `frr` Cab binary, so this outer script logs zero
# `cab_step` records and exercises the runner's Cab-step path against the
# committed fixture stub (`crates/frr-harness/fixtures/e2e/bin/frr`) inside
# nested self-test sub-runs (`self_test: true`, bead `BD-0049`, accepted only
# under BD-0048 rule V12). Each sub-run runs as a plain child in
# `target/e2e/runner_contract/<run_id>/sub/<name>/` and is judged by one outer
# `artifact_step` over its `log.jsonl` and CV-4 `child_exit`.
#
# Planted outer runs:
#   E2E_PLANT=green_is_wrong   runs step 2 with the wrong-refusal stub -> exit 2,
#                              first_failing = "cab_path_green"
#   E2E_PLANT=missing_producer replaces step 2's producer with a missing command ->
#                              exit 3, runner_fault (phase=launch) at "cab_path_green"
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

FX="$E2E_REPO/crates/frr-harness/fixtures/e2e"
STUB_BIN="$FX/bin"
SUB="$E2E_RUN_DIR/sub"
OUTER_PLANT="${E2E_PLANT:-}"

P_MANIFEST='all_matched == true && mismatches == 0 && checked_count == 3 && child_exit == 0'
P_GREEN='validator.verdict == "Valid" && validator.met == true && summary.denominator == 3 && summary.passed == 3 && steps.flags.flags.movement_authority_issued == false && steps.flags.flags.track_safety_signoff == false && steps.flags.flags.regulatory_compliance_claim == false && steps.flags.flags.real_carrier_forecast == false && steps.expected_refusal.exit_code == 4 && steps.expected_refusal.refusal_code == "RC-617" && steps.expected_refusal.verdict == "pass" && steps.state_assertion.verdict == "pass" && child_exit == 0'
P_WRONG='steps.expected_refusal.verdict == "fail" && steps.expected_refusal.refusal_code == "RC-302" && summary.failed == 1 && summary.unexecuted == 1 && summary.first_failing == "expected_refusal" && plan.plant == "wrong_refusal" && summary.plant == "wrong_refusal" && child_exit == 2'
P_MISSING='faults == 1 && steps.flags.tag == "runner_fault" && steps.flags.phase == "launch" && steps.expected_refusal.verdict == "unexecuted" && steps.state_assertion.verdict == "unexecuted" && summary.unexecuted == 2 && child_exit == 3'
P_FORGED='validator.verdict == "Invalid" && validator.first.rule == "V3" && validator.first.kind == "summary_count" && child_exit == 3'

e2e_plan --spec - <<'JSON'
{
  "bead": "BD-0049",
  "self_test": false,
  "steps": [
    {
      "step": "fixture_manifest",
      "kind": "artifact_step",
      "required": true,
      "object": "fixture_manifest_report.json",
      "predicate": "all_matched == true && mismatches == 0 && checked_count == 3 && child_exit == 0"
    },
    {
      "step": "cab_path_green",
      "kind": "artifact_step",
      "required": true,
      "object": "sub/cab_path_green/log.jsonl",
      "predicate": "validator.verdict == \"Valid\" && validator.met == true && summary.denominator == 3 && summary.passed == 3 && steps.flags.flags.movement_authority_issued == false && steps.flags.flags.track_safety_signoff == false && steps.flags.flags.regulatory_compliance_claim == false && steps.flags.flags.real_carrier_forecast == false && steps.expected_refusal.exit_code == 4 && steps.expected_refusal.refusal_code == \"RC-617\" && steps.expected_refusal.verdict == \"pass\" && steps.state_assertion.verdict == \"pass\" && child_exit == 0"
    },
    {
      "step": "cab_path_wrong_refusal",
      "kind": "artifact_step",
      "required": true,
      "object": "sub/cab_path_wrong_refusal/log.jsonl",
      "predicate": "steps.expected_refusal.verdict == \"fail\" && steps.expected_refusal.refusal_code == \"RC-302\" && summary.failed == 1 && summary.unexecuted == 1 && summary.first_failing == \"expected_refusal\" && plan.plant == \"wrong_refusal\" && summary.plant == \"wrong_refusal\" && child_exit == 2"
    },
    {
      "step": "cab_path_missing_stub",
      "kind": "artifact_step",
      "required": true,
      "object": "sub/cab_path_missing_stub/log.jsonl",
      "predicate": "faults == 1 && steps.flags.tag == \"runner_fault\" && steps.flags.phase == \"launch\" && steps.expected_refusal.verdict == \"unexecuted\" && steps.state_assertion.verdict == \"unexecuted\" && summary.unexecuted == 2 && child_exit == 3"
    },
    {
      "step": "forged_summary",
      "kind": "artifact_step",
      "required": true,
      "object": "sub/forged_summary/log.jsonl",
      "predicate": "validator.verdict == \"Invalid\" && validator.first.rule == \"V3\" && validator.first.kind == \"summary_count\" && child_exit == 3"
    }
  ]
}
JSON

# 1. Verify committed digests of the fixture stub and two fixture scripts.
e2e_artifact_step fixture_manifest fixture_manifest_report.json "$P_MANIFEST" -- \
  "$E2E_HARNESS" e2e check-manifest "$FX/manifest.json" "$E2E_RUN_DIR/fixture_manifest_report.json"

# 2. Nested green Cab-path sub-run (or planted outer failure).
#    Sub-runs explicitly clear outer E2E_PLANT and set their own.
case "$OUTER_PLANT" in
  green_is_wrong)
    e2e_artifact_step cab_path_green sub/cab_path_green/log.jsonl "$P_GREEN" -- \
      env -u E2E_PLANT E2E_PLANT=wrong_refusal \
        E2E_RUN_DIR="$SUB/cab_path_green" E2E_RUN_ID=cab_path_green \
        FRR_HARNESS_BIN="$E2E_HARNESS" PATH="$STUB_BIN:$PATH" \
        bash "$FX/cab_path.sh"
    ;;
  missing_producer)
    e2e_artifact_step cab_path_green sub/cab_path_green/log.jsonl "$P_GREEN" -- \
      frr_nonexistent_producer_bd0049
    ;;
  *)
    e2e_artifact_step cab_path_green sub/cab_path_green/log.jsonl "$P_GREEN" -- \
      env -u E2E_PLANT \
        E2E_RUN_DIR="$SUB/cab_path_green" E2E_RUN_ID=cab_path_green \
        FRR_HARNESS_BIN="$E2E_HARNESS" PATH="$STUB_BIN:$PATH" \
        bash "$FX/cab_path.sh"
    ;;
esac

# 3. Nested wrong-refusal sub-run (E2E_PLANT=wrong_refusal -> RC-302 != RC-617, exit 2).
e2e_artifact_step cab_path_wrong_refusal sub/cab_path_wrong_refusal/log.jsonl "$P_WRONG" -- \
  env -u E2E_PLANT E2E_PLANT=wrong_refusal \
    E2E_RUN_DIR="$SUB/cab_path_wrong_refusal" E2E_RUN_ID=cab_path_wrong_refusal \
    FRR_HARNESS_BIN="$E2E_HARNESS" PATH="$STUB_BIN:$PATH" \
    bash "$FX/cab_path.sh"

# 4. Nested missing-stub sub-run (stub absent from PATH -> runner_fault phase=launch, exit 3).
e2e_artifact_step cab_path_missing_stub sub/cab_path_missing_stub/log.jsonl "$P_MISSING" -- \
  env -u E2E_PLANT \
    E2E_RUN_DIR="$SUB/cab_path_missing_stub" E2E_RUN_ID=cab_path_missing_stub \
    FRR_HARNESS_BIN="$E2E_HARNESS" PATH="/usr/bin:/bin" \
    bash "$FX/cab_path.sh"

# 5. Nested forged-summary sub-run (script echoes summary -> validator V3 Invalid, exit 3).
e2e_artifact_step forged_summary sub/forged_summary/log.jsonl "$P_FORGED" -- \
  env -u E2E_PLANT \
    E2E_RUN_DIR="$SUB/forged_summary" E2E_RUN_ID=forged_summary \
    FRR_HARNESS_BIN="$E2E_HARNESS" PATH="$STUB_BIN:$PATH" \
    bash "$FX/forge_summary.sh"

# Finalize summary and end by calling `frr-harness validate-log` on our own run directory,
# returning the validator's verdict as exit status (CV-4).
e2e_finish_only
val_rc=0
"$E2E_HARNESS" validate-log "$E2E_RUN_DIR" > "$E2E_RUN_DIR/validate_log.json" || val_rc=$?
if [ "$E2E_FINISH_RC" -eq 3 ] || [ "$val_rc" -eq 3 ]; then
  exit 3
fi
exit "$val_rc"
