#!/usr/bin/env bash
# BD-0066. Evaluator-only fixture with synthetic traffic on the Iowa opening.
# Supply the xtask, frr-harness and e2e_roadbed_family binaries from one
# revision. Each negative uses the matching feature-enabled xtask binary.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
bin="$(dirname "$E2E_HARNESS")"
tool="${XTASK_BIN:-$bin/xtask}"
driver="${FRR_ROADBED_BIN:-$bin/examples/e2e_roadbed_family}"
build="$tool"
verify="$tool"
case "${E2E_PLANT:-}" in
    "") ;;
    accept_tampered_graph) verify="${FRR_ROADBED_SKIP_BIN:-missing-mut-narn-skip-merkle}" ;;
    merge_roots) build="${FRR_ROADBED_MERGE_BIN:-missing-mut-narn-merge-roots}" ;;
    *) echo "unknown Roadbed plant" >&2; exit 4 ;;
esac
case "$driver" in /*) ;; *) driver="$PWD/$driver" ;; esac
case "$build" in /*) ;; *) build="$PWD/$build" ;; esac
case "$verify" in /*) ;; *) verify="$PWD/$verify" ;; esac
opening="$here/../fixtures/net/linkage/roadbed.json"
receipt=1cca994693fbc00307700f3b11e633d89cf101fa97717da5625a6bc331f5d308
audit="$here/lib/gen_roadbed_family.py"

e2e_plan --spec - < <(printf '%s\n' '{
  "bead":"BD-0066",
  "breakdown":{"seed":42,"family":"NarnInference","setup":"Pinned Iowa meso projection and synthetic service IA1"},
  "steps":[
    {"step":"projection_receipt","kind":"artifact_step","required":true,"object":"projection_receipt.json",
     "predicate":"child_exit == 0 && synthetic == true && projection == \"1cca994693fbc00307700f3b11e633d89cf101fa97717da5625a6bc331f5d308\" && admissions == 2 && links == 6 && sections == 7",
     "record":["projection","pin","segmentation","opening_digest"]},
    {"step":"narn_world_build","kind":"artifact_step","required":true,"object":"narn_world_build.json",
     "predicate":"child_exit == 0 && synthetic == true && built == true && status == \"built\" && card == \"gen:roadbed-iowa/v1\" && len(world_digest) == 64 && lineage.kind == \"RealAdjacency\" && len(claims) == 0",
     "record":["lineage","truth_digest","movement_algorithm"]},
    {"step":"three_roots","kind":"artifact_step","required":true,"object":"three_roots.json",
     "predicate":"child_exit == 0 && synthetic == true && bound == true && distinct == 3",
     "record":["roots","distinct","bound"]},
    {"step":"tampered_graph","kind":"artifact_step","required":true,"object":"tampered_graph.json",
     "predicate":"child_exit == 0 && synthetic == true && bit.rejected == true && reverse.rejected == true && bit.world_written == false && reverse.world_written == false && bit.opening_digest != reverse.opening_digest",
     "record":["bit","reverse"]},
    {"step":"movement_generator","kind":"artifact_step","required":true,"object":"movement_generator.json",
     "predicate":"child_exit == 0 && synthetic == true && bound == true && traversals == 2 && mass_distance_kg_mm == 5441939962773 && len(accumulator_digest) == 64",
     "record":["traversals","mass_distance_kg_mm","accumulator_digest"]}
  ]
}')
e2e_artifact_step projection_receipt projection_receipt.json sha256 -- \
    "$driver" projection --receipt "$receipt" --opening "$opening" --report "$E2E_RUN_DIR/projection_receipt.json"
e2e_artifact_step narn_world_build narn_world_build.json sha256 -- \
    "$build" gen-world --card gen:roadbed-iowa/v1 --seed 42 --opening "$opening" --report "$E2E_RUN_DIR/narn_world_build.json"
e2e_artifact_step three_roots three_roots.json sha256 -- \
    python3 -IB "$audit" three_roots "$E2E_RUN_DIR"
e2e_artifact_step tampered_graph tampered_graph.json sha256 -- \
    python3 -IB "$audit" tampered_graph "$E2E_RUN_DIR" "$verify" "$opening"
e2e_artifact_step movement_generator movement_generator.json sha256 -- \
    python3 -IB "$audit" movement_generator "$E2E_RUN_DIR" "$driver"
e2e_finish
