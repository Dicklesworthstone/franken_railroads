#!/usr/bin/env bash
# BD-0065. Build xtask's e2e_truth_mirror example and frr-harness first.
# The planted executable is built separately with --features plant-truth-accessor.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
examples="${CARGO_TARGET_DIR:-$here/../target}/debug/examples"
case "${E2E_PLANT:-}" in
  "") driver="${FRR_TRUTH_MIRROR_BIN:-$examples/e2e_truth_mirror}" ;;
  truth_accessor) driver="${FRR_TRUTH_PLANT_BIN:-$examples/e2e_truth_mirror_plant}" ;;
  *) echo "unsupported truth-mirror plant" >&2; exit 4 ;;
esac
case "$driver" in /*) ;; *) driver="$PWD/$driver" ;; esac
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"

# The operators' independent Shortline fixture commitments all include
# this same world. Every child redraws that world at the same release cut.
world=4dff8b56f4026e97a92790df14ad36ba901f2a7619f2aa70361f96425d81f018
# Inspect each recorded batch too. A missing operator or an edited
# digest must fail even when the aggregate counts still match.
per_batch=""
for i in {0..12}; do
  per_batch+=" && len(batches[$i].operator) == 64 && batches[$i].synthetic == true"
  per_batch+=" && batches[$i].digest == batches[$i].expected"
done
e2e_plan --spec - <<JSON
{
  "bead":"BD-0065",
  "breakdown":{"world":"$world","operators":13,"fixture":"shortline-mini/v1","purpose":"discovery"},
  "steps":[
    {"step":"world_commitment","kind":"artifact_step","required":true,"object":"world_commitment.json",
     "predicate":"child_exit == 0 && synthetic == true && world == \"$world\" && scorer_opened == true && replayed == true && hazard_covered == true && other_inputs_equal == true && foreign_refused == true && non_scorers_refused == 8",
     "record":["world","hazard_covered","replayed","foreign_refused","non_scorers_refused","first_mismatch"]},
    {"step":"render_per_operator","kind":"artifact_step","required":true,"object":"render_per_operator.json",
     "predicate":"child_exit == 0 && synthetic == true && world == \"$world\" && complete == true && len(batches) == 13 && named == 13 && pinned == 13 && matching == 13 && synthetic_batches == 13$per_batch",
     "record":["world","renderer","prefix","batches","matching","named","first_mismatch"]},
    {"step":"actor_truth_fetch","kind":"artifact_step","required":true,"object":"actor_truth_fetch.json",
     "predicate":"child_exit == 0 && synthetic == true && world == \"$world\" && authorization_refused == true && truth_obtained == false",
     "record":["world","authorization_refused","truth_obtained","plant_active","first_mismatch"]},
    {"step":"twin_bytes","kind":"artifact_step","required":true,"object":"twin_bytes.json",
     "predicate":"child_exit == 0 && synthetic == true && world == \"$world\" && private_changed == true && same_view == true && refused_before == true && delivery_ms == 80000102 && bytes > 0 && visible_control == true",
     "record":["world","private_changed","same_view","refused_before","delivery_ms","bytes","visible_control","first_mismatch"]},
    {"step":"future_event_render","kind":"artifact_step","required":true,"object":"future_event_render.json",
     "predicate":"child_exit == 0 && synthetic == true && world == \"$world\" && future_commit_refused == true && no_batch == true && out_of_scope == true && unchanged == true && recovered == true",
     "record":["world","future_commit_refused","no_batch","out_of_scope","unchanged","recovered","first_mismatch"]},
    {"step":"synthetic_into_real_cut","kind":"artifact_step","required":true,"object":"synthetic_into_real_cut.json",
     "predicate":"child_exit == 0 && synthetic == true && world == \"$world\" && control_advanced == true && same_bytes == true && same_table == true && same_interpretation == true && distinct_admissions == true && origin_retained == true && rc254 == true && head_unchanged == true",
     "record":["world","source","table","control_advanced","same_table","distinct_admissions","origin_retained","rc254","head_unchanged","first_mismatch"]}
  ]
}
JSON
probe() {
  e2e_artifact_step "$1" "$1.json" sha256 -- "$driver" "$2" --report "$1.json"
}
probe world_commitment world_commitment
probe render_per_operator render
probe actor_truth_fetch actor_fetch_truth
probe twin_bytes twin_bytes
probe future_event_render render_future
probe synthetic_into_real_cut admit_synthetic_origin
e2e_finish
