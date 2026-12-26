#!/usr/bin/env bash
# BDX-0110. Local site and a pinned native binary. Never builds Rust or accesses the network.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
export XTASK_BIN="${XTASK_BIN:-${CARGO_TARGET_DIR:-$HERE/../target}/debug/xtask}"
case "$XTASK_BIN" in /*) ;; *) XTASK_BIN="$PWD/$XTASK_BIN" ;; esac
# shellcheck source=e2e/lib/runner.sh
source "$HERE/lib/runner.sh"
BUN="${BUN:-bun}"
PRODUCER="$HERE/lib/web_proof_coverage.ts"
PREDICATE="child_exit == 0 && violations == 0 && checked == planned && planned > 0"
PLAN="$("$BUN" "$PRODUCER" plan)" || exit 3
e2e_plan --spec - < <(printf '%s\n' "$PLAN")
for step in map_occurrences compare_tile_truth recover_in_place keyboard_recovery; do
  e2e_artifact_step "$step" "$step.json" "$PREDICATE" -- "$BUN" "$PRODUCER" step "$step"
done
e2e_finish
