#!/usr/bin/env bash
# BDX-0126. The producer imports committed movement receipts in a synthetic
# world. Only the independent consumer sees the requested output mutation.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"

case "${E2E_PLANT:-}" in
  ""|clearance_split|duplicate|same_employee|lose_tick|alias_cause|swap_table|legacy|drop_cut) ;;
  *) echo "unsupported border replay plant" >&2; exit 3 ;;
esac
driver="$here/lib/kernel_border_and_disruption.py"
binary="${XTASK_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/xtask}"
case "$binary" in /*) ;; *) binary="$PWD/$binary" ;; esac
plan="$(python3 -I "$driver" plan)" || exit 3
e2e_plan --spec - <<< "$plan"
for step in bind_rosters apply_typed_events compare_resume; do
  e2e_artifact_step "$step" "$step.json" sha256 -- \
    python3 -I "$driver" "$step" "$binary" "${E2E_PLANT:-}"
done
e2e_finish
