#!/usr/bin/env bash
# BD-0067. Every report comes from the same family-independent isolation
# driver. A plant swaps only the affected step for its feature build.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
driver="${FRR_ISOLATION_BIN:-$(dirname "$E2E_HARNESS")/examples/e2e_isolation}"
graph="$driver"
blind="$driver"
junction="$driver"
case "${E2E_PLANT:-}" in
    "") ;;
    accept_substitution) graph="${FRR_ISOLATION_SKIP_BIN:-missing-mut-narn-skip-merkle}" ;;
    admit_renamed) blind="${FRR_ISOLATION_ADMIT_BIN:-missing-mut-narn-allow-renamed}" ;;
    omit_alignment) junction="${FRR_ISOLATION_DROP_BIN:-missing-mut-narn-drop-alignment}" ;;
    *) echo "unknown Roadbed isolation plant" >&2; exit 4 ;;
esac

e2e_plan --spec - < <(printf '%s\n' '{
  "bead":"BD-0067",
  "breakdown":{"family":"NarnInference","seed":42,"setup":"Iowa fixture, synthetic impairment twins and test-only junction readings"},
  "steps":[
    {"step":"twin_pair","kind":"artifact_step","required":true,"object":"twin_pair.json",
     "predicate":"child_exit == 0 && synthetic == true && family == \"NarnInference\" && world == \"gen:roadbed-iowa/v1\" && len(trial.worlds) == 2 && len(trial.worlds[0]) == 64 && len(trial.worlds[1]) == 64 && trial.worlds[0] != trial.worlds[1] && trial.hidden_differences == 1 && trial.projections == 2 && trial.receipt == \"1cca994693fbc00307700f3b11e633d89cf101fa97717da5625a6bc331f5d308\"",
     "record":["trial"]},
    {"step":"twin_bytes","kind":"artifact_step","required":true,"object":"twin_bytes.json",
     "predicate":"child_exit == 0 && synthetic == true && family == \"NarnInference\" && world == \"gen:roadbed-iowa/v1\" && trial.comparison.bytes_equal == true && trial.comparison.receipts_equal == true && len(trial.comparison.differences) == 0 && trial.comparison.receipts[0] == trial.comparison.receipts[1] && trial.comparison.frames == 8 && trial.comparison.disclosure_ms == 23000 && trial.comparison.diverged_at_disclosure == true",
     "record":["trial"]},
    {"step":"graph_substitution","kind":"artifact_step","required":true,"object":"graph_substitution.json",
     "predicate":"child_exit == 0 && synthetic == true && family == \"NarnInference\" && world == \"gen:roadbed-iowa/v1\" && trial.fixture_attestations == true && trial.same_inputs == true && trial.changed_endpoints == 1 && len(trial.snapshots) == 3 && trial.receipts[0] != trial.receipts[1] && trial.expected == trial.roots[0] && trial.presented == trial.roots[1] && trial.presented != trial.expected && trial.receipt_mismatch == true && trial.refused == true && trial.failure == \"GraphIntegrity\"",
     "record":["trial"]},
    {"step":"renamed_real_graph","kind":"artifact_step","required":true,"object":"renamed_real_graph.json",
     "predicate":"child_exit == 0 && synthetic == true && family == \"NarnInference\" && world == \"gen:roadbed-iowa/v1\" && trial.requested_use == \"BlindedPolicyQualification\" && trial.original_links == 6 && trial.physical != trial.delivered && len(trial.drafts) == 4 && trial.refused[0] == true && trial.refused[1] == true && trial.refused[2] == true && trial.refused[3] == true && trial.refused_by_fingerprint == true",
     "record":["trial"]},
    {"step":"missed_junction","kind":"artifact_step","required":true,"object":"missed_junction.json",
     "predicate":"child_exit == 0 && synthetic == true && family == \"NarnInference\" && world == \"gen:roadbed-iowa/v1\" && trial[0].changed == 0 && trial[1].changed == 1 && trial[0].inherited == trial[1].inherited && trial[0].physical == trial[1].physical && trial[0].delivered != trial[1].delivered && trial[0].alignment != trial[1].alignment && trial[0].truth == trial[1].truth && trial[0].namespace == trial[1].namespace && trial[0].world == trial[0].with_alignment && trial[1].world == trial[1].with_alignment && trial[1].world != trial[1].without_alignment",
     "record":["trial"]}
  ]
}')

measure() {
    local step="$1" trial="$2" binary="${3:-$driver}"
    case "$binary" in /*) ;; *) binary="$PWD/$binary" ;; esac
    e2e_artifact_step "$step" "$step.json" sha256 -- "$binary" "$trial" \
        --world gen:roadbed-iowa/v1 --report "$E2E_RUN_DIR/$step.json"
}
measure twin_pair draw_twins
measure twin_bytes twin_bytes
measure graph_substitution substitute_graph "$graph"
measure renamed_real_graph renamed_real_graph "$blind"
measure missed_junction missed_junction "$junction"
e2e_finish
