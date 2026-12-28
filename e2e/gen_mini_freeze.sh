#!/usr/bin/env bash
# BD-0273. Use the evaluator's independent public manifest pin. No private
# inputs, generation, candidate intake or registration occurs in this run.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"

case "${E2E_PLANT:-}" in
    "") edit=edit ;;
    unversioned_edit) edit=unversioned_edit ;;
    *) echo "unsupported mini freeze plant" >&2; exit 3 ;;
esac
xtask="${XTASK_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/xtask}"
case "$xtask" in /*) ;; *) xtask="$PWD/$xtask" ;; esac
root="$E2E_REPO"
case "$#" in
    0) ;;
    2)
        [[ "$1" == --rehearsal && "$2" == /* && "$2" != "$root" ]] || exit 3
        root="$2"
        echo "Isolated BD-0273 rehearsal. No live registration claim." >&2 ;;
    *) exit 3 ;;
esac

e2e_plan --spec - < <(printf '%s\n' '{
    "bead":"BD-0273",
    "breakdown":{"family":"Generated","setup":"Shortline mini discovery, frozen evaluator commitment and independent scores, no real network claim"},
    "steps":[
        {"step":"registration","kind":"artifact_step","required":true,"object":"registration.json",
         "predicate":"child_exit == 0 && status == \"registered\" && family == \"gen:shortline-mini/v1\" && len(manifest_digest) == 64 && len(instance_digest) == 64 && len(receipt_sha256) == 71 && len(resolution) > 0 && len(receipt) > 0"},
        {"step":"micro","kind":"artifact_step","required":true,"object":"micro.json",
         "predicate":"child_exit == 0 && len(micro_fixture) == 64 && len(capture_record) == 64 && trajectories == 64 && accepted == 24 && optimum_cents == 2650 && f02_cents == 500 && gap_denominator_cents == 2150"},
        {"step":"ordering","kind":"artifact_step","required":true,"object":"ordering.json",
         "predicate":"child_exit == 0 && status == \"unregistered\" && earlier_refused == true && equal_refused == true && later_allowed == true"},
        {"step":"edit","kind":"artifact_step","required":true,"object":"edit.json",
         "predicate":"child_exit == 0 && status == \"refused\" && refusal_code == 630 && retry == \"never\""},
        {"step":"fields","kind":"artifact_step","required":true,"object":"fields.json",
         "predicate":"child_exit == 0 && horizon_ms == 604800000 && h_ext_ms == 2419200000 && budget == 8388608 && cap_ms == 3600000 && len(counting_rule) == 64 && acceptance_reading == \"full-inherited-set\" && non_enumerated == \"mask-fixed-to-default\" && rfq_markup.numerator == 1 && rfq_markup.denominator == 10 && comparison_rule == \"paired F-02\" && len(comparison.mini_world) == 64 && len(comparison.shortline_world) == 64 && len(time_to_place_rule) > 0"}
    ]
}')
for step in registration micro ordering edit fields; do
    probe="$step"
    if [[ "$step" == edit ]]; then probe="$edit"; fi
    e2e_artifact_step "$step" "$step.json" sha256 -- \
        "$xtask" family-freeze --root "$root" --probe "$probe" \
        --pin "${FRR_MINI_MANIFEST_DIGEST:-}" --report "$E2E_RUN_DIR/$step.json"
done
e2e_finish
