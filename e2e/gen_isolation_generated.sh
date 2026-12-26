#!/usr/bin/env bash
# BD-0329. Supply the current frr-gen example executable. The harness records
# plain producer exits and checks the measured result in each fresh report.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"

driver="${FRR_ISOLATION_BIN:-missing-e2e-isolation}"
leak="$driver"
compare=twin_bytes
delivery=cross_firm_delivery
case "${E2E_PLANT:-}" in
    "") ;;
    leak_passes) leak="${FRR_ISOLATION_LEAK_BIN:-missing-mut-answer-key-leak}" ;;
    wrong_refusal) delivery=wrong_refusal ;;
    unequal_twin_bytes) compare=unequal_twin_bytes ;;
    *) echo "unknown generated isolation plant" >&2; exit 4 ;;
esac
# Keep the reader live while feeding the plan. Under pipe pressure on
# macOS Bash can block writing a large here-document before exec.
e2e_plan --spec - < <(printf '%s\n' '{
  "bead": "BD-0329",
  "breakdown": {
    "family": "Generated",
    "setup": "Shortline Mini, paired synthetic inspections with committed rows"
  },
  "steps": [
    {
      "step": "twin_pair",
      "kind": "artifact_step",
      "required": true,
      "object": "twin_pair.json",
      "predicate": "child_exit == 0 && synthetic == true && world == \"gen:shortline-mini/v1\" && len(trial.worlds) == 2 && len(trial.worlds[0]) == 64 && len(trial.worlds[1]) == 64 && trial.worlds[0] != trial.worlds[1] && trial.hidden_differences == 1 && trial.unchanged_tables >= 18 && trial.generated == true && trial.projections == 0",
      "record": [
        "trial"
      ]
    },
    {
      "step": "twin_bytes",
      "kind": "artifact_step",
      "required": true,
      "object": "twin_bytes.json",
      "predicate": "child_exit == 0 && synthetic == true && world == \"gen:shortline-mini/v1\" && trial.bytes_equal == true && trial.receipts_equal == true && trial.receipts[0] == trial.receipts[1] && len(trial.differences) == 0 && trial.frames == 8 && trial.disclosure_ms == 23000 && trial.diverged_at_disclosure == true",
      "record": [
        "trial"
      ]
    },
    {
      "step": "report_leak",
      "kind": "artifact_step",
      "required": true,
      "object": "report_leak.json",
      "predicate": "child_exit == 0 && synthetic == true && world == \"gen:shortline-mini/v1\" && trial.operator == \"5504a6bd7474d18d1e99c9116ed0365d9c5c6997154f62725e00f6db6a2a4c6c\" && trial.refusal.family == \"Integrity\" && trial.refusal.code == 525 && trial.refusal.exit == 8 && trial.copied == false && trial.issued == 0 && trial.delivered == 0 && trial.next_cut == 10000",
      "record": [
        "trial"
      ]
    },
    {
      "step": "cross_firm_delivery",
      "kind": "artifact_step",
      "required": true,
      "object": "cross_firm_delivery.json",
      "predicate": "child_exit == 0 && synthetic == true && world == \"gen:shortline-mini/v1\" && trial.refusal.family == \"Authority\" && trial.refusal.code == 303 && trial.refusal.exit == 7 && trial.delivered_rows == 0 && trial.authorized_rows == 1 && trial.unchanged == true",
      "record": [
        "trial"
      ]
    },
    {
      "step": "renamed_real_graph",
      "kind": "artifact_step",
      "required": true,
      "object": "renamed_real_graph.json",
      "predicate": "child_exit == 0 && synthetic == true && world == \"gen:shortline-mini/v1\" && trial.requested_use == \"BlindedPolicyQualification\" && trial.refused_by_fingerprint == true && trial.generated == true && trial.projections == 0 && trial.refusal != null",
      "record": [
        "trial"
      ]
    },
    {
      "step": "wall_locations",
      "kind": "artifact_step",
      "required": true,
      "object": "wall_locations.json",
      "predicate": "child_exit == 0 && synthetic == true && world == \"gen:shortline-mini/v1\" && trial.rejections == 6 && len(trial.locations) == 6 && trial.privileged_denials == 6 && trial.fork.refusal.code == 603 && trial.fork.actor_branches == 0 && trial.fork.authorized_branches == 1 && trial.fork.unchanged == true",
      "record": [
        "trial"
      ]
    }
  ]
}')

measure() {
    local step="$1" trial="$2" binary="${3:-$driver}"
    case "$binary" in /*) ;; *) binary="$PWD/$binary" ;; esac
    e2e_artifact_step "$step" "$step.json" sha256 -- "$binary" "$trial" \
        --world gen:shortline-mini/v1 --report "$E2E_RUN_DIR/$step.json"
}
measure twin_pair draw_twins
measure twin_bytes "$compare"
measure report_leak planted_report_leak "$leak"
measure cross_firm_delivery "$delivery"
measure renamed_real_graph renamed_real_graph
measure wall_locations wall_locations
e2e_finish
