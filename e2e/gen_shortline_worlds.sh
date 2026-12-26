#!/usr/bin/env bash
# BD-0082.2, physical cases 2 and 5 of the Shortline suite. This child run
# covers two artifacts. The seven-step parent needs the other world cards.
# Supply the physical_cards test executable from the current Cargo build.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
case "${E2E_PLANT:-}" in
    ""|tampered_card_loads) ;;
    *) echo "unsupported physical card plant" >&2; exit 4 ;;
esac
# Absolute executable paths are needed because the harness changes directory.
binary_path() {
    case "$1" in /*) printf '%s\n' "$1" ;; *) printf '%s/%s\n' "$PWD" "$1" ;; esac
}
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
    "bead":"BD-0082.2",
    "breakdown":{"family":"Generated","setup":"Shortline-1 synthetic physical cards, no real network claim"},
    "steps":[
        {"step":"physical_cards","kind":"artifact_step","required":true,"object":"balance.json",
         "predicate":"child_exit == 0 && synthetic == true && basis == \"TARGET\" && len(davis) == 64 && len(tedb) == 64 && len(profile) == 64 && v >= 11.07 && v <= 11.09 && duty_mm_s == 11000 && gross_kg == 2760000 && grade_ppm == 12000 && one_loco_fails == true && two_locos_pass == true",
         "record":["davis","tedb","profile","v","fixed_mm_s","one_loco_mm_s","duty_mm_s","one_loco_fails","two_locos_pass","grade_ppm","gross_kg"]},
        {"step":"tampered_card","kind":"artifact_step","required":true,"object":"tamper.json",
         "predicate":"child_exit == 0 && synthetic == true && checked == 3 && len(rejected) == 3 && refused == true && card_refusal_code == 540 && refusal_exit == 8 && loaded_cards == 0",
         "record":["checked","rejected","refused","card_refusal_code","refusal_exit","loaded_cards"]}
    ]
}')
e2e_artifact_step physical_cards balance.json sha256 -- "$normal" --exact balancing_speed_11_08 --nocapture
e2e_artifact_step tampered_card tamper.json sha256 -- "$tamper" --exact card_digest_mismatch_refused --nocapture
e2e_finish
