#!/usr/bin/env bash
# BD-0057. Run on the scheduled Linux allocation, for example with
# BENCH_ALLOCATION=cores=3 under taskset -c 3. The launcher owns affinity.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"
HELPER="$HERE/lib/kernel_spike.py"
case "${E2E_PLANT:-}" in
  ""|missing-allocation|missing-digest|flat-spin) ;;
  *) echo "unknown T-KERN-1 plant" >&2; exit 3 ;;
esac
PLAN="$(python3 -I "$HELPER" plan)" || exit 3
e2e_plan --spec - <<< "$PLAN"
STEPS="$(python3 -I -c 'import json,sys
for s in json.load(sys.stdin)["steps"]:
    print(s["step"],s["predicate"],sep="\t")' <<< "$PLAN")" || exit 3
while IFS=$'\t' read -r step predicate; do
  e2e_artifact_step "$step" "$step.json" "$predicate" -- python3 -I "$HELPER" "$step"
done <<< "$STEPS"
e2e_finish
