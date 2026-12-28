#!/usr/bin/env bash
# BD-0085.3. The first compile leaves one pinned binary in the run
# directory. Later steps read that same file through the production loader.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
xtask="${XTASK_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/xtask}"
case "$xtask" in /*) ;; *) xtask="$PWD/$xtask" ;; esac

change=change
substitute=substitute
world=world
case "${E2E_PLANT:-}" in
    "") ;;
    unchanged) change=unchanged ;;
    clean) substitute=clean ;;
    both) world=both ;;
    *) echo "unknown Shortline compile plant" >&2; exit 3 ;;
esac

# The rate is a measured TARGET. Report target_met even on a slow host.
e2e_plan --spec - < <(printf '%s\n' '{
    "bead":"BD-0085.3",
    "breakdown":{"family":"Generated","setup":"Shortline-1 public layout 42, synthetic cards, T2a, no calibration claim"},
    "steps":[
        {"step":"cards","kind":"artifact_step","required":true,"object":"cards.json",
         "predicate":"child_exit == 0 && len(world) == 64 && len(davis) == 64 && len(tedb) == 64 && len(profile) == 64 && davis != tedb"},
        {"step":"compile","kind":"artifact_step","required":true,"object":"compile.json",
         "predicate":"child_exit == 0 && len(output_digest) == 64 && rows == 11 && tonnage == 12 && len(blocked_starts) == 1 && bounds > 0 && quantum_ms == 1000 && train_ms > 0 && compile_ns > 0 && train_hours_per_second > 0 && target_train_hours_per_second == 1000 && claim_type == \"TARGET\" && reality == \"no-claim\""},
        {"step":"recompile","kind":"artifact_step","required":true,"object":"recompile.json",
         "predicate":"child_exit == 0 && len(original) == 64 && output_digest == original && same_bytes == true"},
        {"step":"change","kind":"artifact_step","required":true,"object":"change.json",
         "predicate":"child_exit == 0 && len(output_digest) == 64 && output_digest != original && card != original_card && different_runs > 0"},
        {"step":"substitute","kind":"artifact_step","required":true,"object":"substitute.json",
         "predicate":"child_exit == 0 && status == \"CardDigestMismatch\" && refusal_code == 525 && card == world_card"},
        {"step":"world","kind":"artifact_step","required":true,"object":"world.json",
         "predicate":"child_exit == 0 && status == \"ManifestNotWorldCards\" && refusal_code == 540 && card != world_card"},
        {"step":"tonnage","kind":"artifact_step","required":true,"object":"tonnage.json",
         "predicate":"child_exit == 0 && gross_kg == 2760000 && two_powered.admitted == true && one_isolated.admitted == false && low_adhesion.admitted == false && low_adhesion.has_travel == false"}
    ]
}')
for step in cards compile recompile change substitute world tonnage; do
    probe="$step"
    case "$step" in
        change) probe="$change" ;;
        substitute) probe="$substitute" ;;
        world) probe="$world" ;;
    esac
    e2e_artifact_step "$step" "$step.json" sha256 -- \
        "$xtask" micro-t2a --probe "$probe" --dir "$E2E_RUN_DIR"
done
e2e_finish
