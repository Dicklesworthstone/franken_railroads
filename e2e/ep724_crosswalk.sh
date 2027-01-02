#!/usr/bin/env bash
# BD-0033. Freeze one observed cut and compare each mirror with the same primary.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
driver=(python3 -IB "$here/lib/ep724_crosswalk.py")
[[ $# == 0 ]] || exit 4
case "${E2E_PLANT:-}" in ""|missing_yard) ;; *) exit 4 ;; esac
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"

cab="${FRR_BIN:-$(dirname "$FRR_HARNESS_BIN")/frr}"
case "$cab" in /*) ;; *) cab="$PWD/$cab" ;; esac
compare() {
  local step="$1"
  shift
  e2e_cab_step "$step" -- "$cab" --robot src compare "$@"
}

spec="$("${driver[@]}" plan)"
e2e_plan --spec - <<<"$spec"
e2e_artifact_step setup.fixtures inventory.json blake3 -- "${driver[@]}" setup
fixture="$("${driver[@]}" spec)"
compare xwalk.freeze_frame --freeze-frame "$fixture"
frame="$("${driver[@]}" get xwalk.freeze_frame frame)"
cut="$("${driver[@]}" get xwalk.freeze_frame cut)"
query=(--frame "$frame" --cut "$cut")
for mirror in SRC-US-04{2..9}; do
  compare "xwalk.$mirror" --mirror "$mirror" "${query[@]}" --cells receipt
done
compare mutations.seeded "${query[@]}" --witness seeded
compare cpkc.period_key "${query[@]}" --witness cpkc

if "${driver[@]}" registered; then
  bad="$("${driver[@]}" get xwalk.SRC-US-043 divergent_key)"
  compare refusal.backfill_divergent "${query[@]}" --mirror SRC-US-043 --substitute "$bad"
  [[ "$frame" != "$cut" ]] || exit 3
  compare refusal.frame_not_frozen --mirror SRC-US-043 --frame "$cut" --cut "$cut"
elif [[ $? != 2 ]]; then
  exit 3
fi
# The individual measured comparisons are useful even before both CV-6 rows
# exist. The runner will still report both missing steps and exit unmet.
e2e_artifact_step artifact.parity_receipts receipts.json sha256 -- "${driver[@]}" receipts
e2e_finish
