#!/usr/bin/env bash
# BD-0082. Run both Shortline cards, the physical and hump fixtures,
# the substituted-card control, the citations and the clean rebuild.
# Build a separate xtask in gen_clean_checkout.py's export and set
# FRR_CLEAN_DIR and FRR_CLEAN_XTASK_BIN to that checkout and binary.
# The harness reserves world_digest for Cab. Record the identical
# world_commitment after checking equality in each generator report.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
case "${E2E_PLANT:-}" in
    ""|tampered_card_loads|omit_card_citation|requires_snapshot) ;;
    *) echo "unsupported Shortline plant" >&2; exit 4 ;;
esac
# Absolute executable paths are needed because the harness changes directory.
binary_path() {
    case "$1" in /*) printf '%s\n' "$1" ;; *) printf '%s/%s\n' "$PWD" "$1" ;; esac
}
generator="$(binary_path "${XTASK_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/xtask}")"
normal="$(binary_path "${FRR_SHORTLINE_CARDS_BIN:-missing-physical-cards-test}")"
tamper="$normal"
if [[ "${E2E_PLANT:-}" == "tampered_card_loads" ]]; then
    # A separately built mut-card-digest-skip binary. It sees the same three
    # one-byte substitutions and produces its own measured load count.
    tamper="$(binary_path "${FRR_TAMPERED_CARDS_BIN:-missing-mut-card-digest-skip-test}")"
fi
export FRR_SHORTLINE_PHYSICS_OUT="$E2E_RUN_DIR"
# Keep the reader live while feeding the plan. Under pipe pressure on
# macOS Bash can block writing a large here-document before exec.
e2e_plan --spec - < <(printf '%s\n' '{
    "bead":"BD-0082",
    "breakdown":{"family":"Generated","setup":"BD-0082.1 operating inputs, BD-0082.2 physical cards, BD-0082.3 mini and BD-0082.4 hump fixture on synthetic layouts, no real network claim"},
    "steps":[
        {"step":"shortline_layout","kind":"artifact_step","required":true,"object":"shortline_layout.json",
         "predicate":"child_exit == 0 && status == \"built\" && card == \"gen:shortline/v1\" && len(world_card_digest) == 64 && len(fx_path_digest) == 64 && len(hazard_digest) == 64 && hazard_digest == shortline_hazard_digest && shortline.customers == 12 && shortline.blocks == 2 && shortline.assigned_tracks == 4 && shortline.declared_histories == 1 && shortline.assigned_engines == 1 && shortline.maintained_tracks == 1 && shortline.priced_orders == 12 && shortline.loaded_cars == 12 && shortline.checked_trips == 12 && shortline.admitted_routes == 13 && shortline.witnessed_spots == 12 && shortline.released_pulls == 1 && shortline.confirmed_receipts == 1 && shortline.billed_deliveries == 12 && shortline.management_closes == 2 && reality == \"synthetic\" && len(claims) == 0 && len(world_digest) == 64 && world_digest == world_commitment && len(yard_digest) == 64 && yard_digest == fx_flat_1_digest && yard_digest == table_digests.yard",
         "record":["card","world_commitment","world_card_digest","fx_path_digest","yard_digest","fx_flat_1_digest","hazard_digest","shortline"]},
        {"step":"physical_cards","kind":"artifact_step","required":true,"object":"balance.json",
         "predicate":"child_exit == 0 && synthetic == true && basis == \"TARGET\" && len(davis) == 64 && len(tedb) == 64 && len(profile) == 64 && v >= 11.07 && v <= 11.09 && duty_mm_s == 11000 && gross_kg == 2760000 && grade_ppm == 12000 && one_loco_fails == true && two_locos_pass == true",
         "record":["davis","tedb","profile","v","fixed_mm_s","one_loco_mm_s","duty_mm_s","one_loco_fails","two_locos_pass","grade_ppm","gross_kg"]},
        {"step":"mini_layout","kind":"artifact_step","required":true,"object":"mini_layout.json",
         "predicate":"child_exit == 0 && status == \"built\" && card == \"gen:shortline-mini/v1\" && reality == \"synthetic\" && len(claims) == 0 && len(world_digest) == 64 && world_digest == world_commitment && len(yard_digest) == 64 && yard_digest == fx_flat_1_digest && yard_digest == table_digests.yard && yard_digest == shortline_yard_digest && len(hazard_digest) == 64 && hazard_digest == shortline_hazard_digest && mini.days == 7 && mini.return_jobs == 7 && mini.witnessed_orders == 6 && mini.crew_leaves == 128 && mini.trajectory_upper_bound == 8388608 && mini.horizon_ms == 604800000 && mini.hazmat_car_mm == 0",
         "record":["card","world_commitment","world_card_digest","yard_digest","fx_flat_1_digest","shortline_yard_digest","hazard_digest","shortline_hazard_digest","mini"]},
        {"step":"hump_fixture","kind":"artifact_step","required":true,"object":"hump_fixture.json",
         "predicate":"child_exit == 0 && status == \"built\" && card == \"gen:hump-fixture/v1\" && reality == \"synthetic\" && len(claims) == 0 && len(world_digest) == 64 && world_digest == world_commitment && len(yard_digest) == 64 && yard_digest == fx_hump_1_digest && yard_digest == table_digests.yard && hump.load_per_mille == 800 && hump.arrivals_per_day == 48 && len(table_digests.yard_opening) == 64 && len(table_digests.yard_schedule) == 64",
         "record":["card","world_commitment","yard_digest","fx_hump_1_digest","hump"]},
        {"step":"tampered_card","kind":"artifact_step","required":true,"object":"tamper.json",
         "predicate":"child_exit == 0 && synthetic == true && checked == 3 && len(rejected) == 3 && refused == true && card_refusal_code == 540 && refusal_exit == 8 && loaded_cards == 0",
         "record":["checked","rejected","refused","card_refusal_code","refusal_exit","loaded_cards"]},
        {"step":"card_citations","kind":"artifact_step","required":true,"object":"card_citations.json",
         "predicate":"child_exit == 0 && len(citation_errors) == 0 && len(yard) == 64 && len(hazard) == 64 && len(physical) == 3",
         "record":["yard","hazard","physical","parent","mini","citation_errors"]},
        {"step":"clean_rebuild","kind":"artifact_step","required":true,"object":"clean_rebuild.json",
         "predicate":"child_exit == 0 && len(workspace_sha256) == 64 && len(built) == 2 && len(matched) == 2 && len(commitments) == 2",
         "record":["built","matched","commitments","workspace_sha256"]}
    ]
}')
# A single atomic write feeds three consumers. The generator gets an
# isolated 32-byte stdin, never the rest of this pipe or its descriptor.
export XTASK_BIN="$generator"
driver=(python3 -IB "$here/lib/gen_shortline_worlds.py")
exec 9< <(python3 -IB -c 'import os; os.write(1, os.urandom(32) * 3)')
e2e_artifact_step shortline_layout shortline_layout.json sha256 -- \
    "${driver[@]}" shortline
e2e_artifact_step physical_cards balance.json sha256 -- "$normal" --exact balancing_speed_11_08 --nocapture 9<&-
e2e_artifact_step mini_layout mini_layout.json sha256 -- \
    "${driver[@]}" shortline-mini
e2e_artifact_step hump_fixture hump_fixture.json sha256 -- \
    "$generator" gen-world --card gen:hump-fixture/v1 --seed 42 --report "$E2E_RUN_DIR/hump_fixture.json" 9<&-
e2e_artifact_step tampered_card tamper.json sha256 -- "$tamper" --exact card_digest_mismatch_refused --nocapture 9<&-
e2e_artifact_step card_citations card_citations.json sha256 -- "${driver[@]}" citations 9<&-
e2e_artifact_step clean_rebuild clean_rebuild.json sha256 -- "${driver[@]}" rebuild
exec 9<&-
e2e_finish
