#!/usr/bin/env bash
# BD-0081.3. Run on a build worker with the native-store frr-runtime
# libtest, xtask and frr-bench from the same checkout. xtask runs the
# registered mutation suites on that worker and retains both streams.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"

case "${E2E_PLANT:-}" in
    ""|lost_obligation|surviving_mutant|skip) ;;
    *) echo "unknown Ballast plant" >&2; exit 4 ;;
esac
battery="${FRR_BATTERY_BIN:-${FRR_RT2_BIN:-missing-native-runtime-test-binary}}"
bench="${FRR_BENCH_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/frr-bench}"
case "$battery" in /*) ;; *) battery="$PWD/$battery" ;; esac
case "$bench" in /*) ;; *) bench="$PWD/$bench" ;; esac
xtask="${XTASK_BIN:-$(dirname "$bench")/xtask}"
case "$xtask" in /*) ;; *) xtask="$PWD/$xtask" ;; esac
export FRR_BATTERY_DIR="$E2E_RUN_DIR"
# Stream the plan to a concurrent reader. Large Bash here-documents can
# block before exec when a loaded macOS host reduces its pipe capacity.
e2e_plan --spec - < <(printf '%s\n' '{
  "bead":"BD-0081.3",
  "breakdown":{"family":"Ballast","setup":"Bounded LabRuntime exploration and process restart on the native store"},
  "steps":[
    {
      "step":"schedule-suite","kind":"artifact_step","required":true,"object":"schedule.json",
      "predicate":"child_exit == 0 && passed == true && lost_obligations == 0 && orphan_publications == 0 && fence_violations == 0 && seed_count == 66 && executed >= 66 && executed <= 264 && len(manifest.scenarios) == 8 && len(additional.slice_cases) == 6 && len(failures) == 0 && len(manifest_blake3) == 64",
      "record":["seed_count","executed","bounds","manifest_blake3","trace_digest"]
    },
    {
      "step":"restart-battery","kind":"artifact_step","required":true,"stateful":true,"object":"restart.json",
      "predicate":"child_exit == 0 && passed == true && lost_obligations == 0 && orphan_publications == 0 && fence_violations == 0 && executed == 14 && len(manifest.scenarios) == 7 && len(failures) == 0 && len(anchor_before) == 64 && len(anchor_after) == 64 && anchor_before != anchor_after",
      "record":["anchor_before","anchor_after","executed","lost_obligations","manifest_blake3","trace_digest"]
    },
    {
      "step":"mutation-pass","kind":"artifact_step","required":true,"object":"mutations.json",
      "predicate":"child_exit == 0 && passed == true && runner_exit == 0 && len(declared) == 5 && len(report.baselines) == 3 && report.summary.killed == 5 && report.summary.survived == 0 && report.summary.invalid_run == 0 && len(failed) == 0",
      "record":["declared","failed","runner_exit"]
    },
    {
      "step":"t-kern-17-dry-run","kind":"artifact_step","required":true,"object":"dry/receipt.json",
      "predicate":"child_exit == 0 && schema == \"frr.bench.t-kern-17.dry-run/1\" && len(declared_allocation) > 0 && host.scheduled_cores > 0 && len(strata) == 3 && len(strata[0].probes) == 100 && len(strata[1].probes) == 100 && len(strata[2].probes) == 100",
      "record":["manifest_sha256","declared_allocation","host","driver"]
    }
  ]
}')

e2e_artifact_step schedule-suite schedule.json sha256 -- "$battery" \
    --exact battery::tests::explored_bound_stated --test-threads=1 --nocapture
e2e_artifact_step restart-battery restart.json sha256 -- "$battery" \
    --exact battery::tests::evidence_categories_complete --test-threads=1 --nocapture
e2e_artifact_step mutation-pass mutations.json sha256 -- "$battery" \
    --exact battery::tests::declared_mutants_killed --test-threads=1 --nocapture

if [[ "${E2E_PLANT:-}" != skip ]]; then
    producer="$(cat <<'PRODUCER'
set -euo pipefail
"$1" run --workload t-kern-17 --allocation "$2" --out dry
"$1" validate dry/receipt.json > dry/validation.json
"$3" ballast-battery . > dry/battery.json
PRODUCER
)"
    e2e_artifact_step t-kern-17-dry-run dry/receipt.json sha256 -- \
        bash -c "$producer" dry "$bench" "${BENCH_ALLOCATION:-unpinned}" "$xtask"
fi
e2e_finish
