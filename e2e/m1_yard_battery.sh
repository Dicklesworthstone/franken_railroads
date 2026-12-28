#!/usr/bin/env bash
# BD-0101. Supply the unmutated xtask yard_battery test executable selected
# from Cargo's compiler-artifact output and the matching §39.6 report.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"

case "${E2E_PLANT:-}" in
    ""|drop_replication|one_fewer_receiving) ;;
    *) echo "[m1_yard_battery] unknown plant" >&2; exit 3 ;;
esac
driver="$here/lib/yard_battery.py"
battery="${FRR_YARD_TEST_BIN:-missing-yard-test-binary}"
report="${FRR_YARD_MUTATION_REPORT:-$E2E_REPO/target/mutants/report.json}"
case "$battery" in /*) ;; *) battery="$PWD/$battery" ;; esac
case "$report" in /*) ;; *) report="$PWD/$report" ;; esac
export FRR_YARD_TEST_BIN="$battery" FRR_YARD_MUTATION_REPORT="$report"
export FRR_YARD_PLANT="${E2E_PLANT:-}"

e2e_plan --spec - < <(python3 -IB "$driver" plan)
steps="$(python3 -IB "$driver" steps)" || exit 3
while IFS= read -r step; do
    e2e_artifact_step "$step" "$step.json" sha256 -- python3 -IB "$driver" "$step"
done <<< "$steps"
e2e_finish
