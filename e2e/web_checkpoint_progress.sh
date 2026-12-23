#!/usr/bin/env bash
# BDX-0111: the web checkpoint figure reports how far the saved run actually got, and native and browser
# continuations agree on every cut. Steps, in order:
#   measure_prefix       every budget through the terminal count, one more, and the legacy 61, on both engines
#   exchange_checkpoint  native->browser and browser->native on every cut, plus the version-edit control
#   drive_slider         the built page in Chrome: boundaries, a burst, an edit and a clean retry, an outage
#   keyboard_recovery    the same by keyboard at desktop and 390 px with reduced motion, from an outage
# Needs a native xtask from the same sources (XTASK_BIN, default target/debug/xtask), frr-harness
# (FRR_HARNESS_BIN), Bun and Chrome. Never builds Rust. E2E_PLANT=<name> activates one planted fault.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
TARGET="${CARGO_TARGET_DIR:-$HERE/../target}"
case "$TARGET" in /*) ;; *) TARGET="$PWD/$TARGET" ;; esac
export XTASK_BIN="${XTASK_BIN:-$TARGET/debug/xtask}"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"
PRODUCER="$HERE/lib/web_checkpoint_progress.ts"
BUN="${BUN:-bun}"
PREDICATE="child_exit == 0 && violations == 0 && checked == planned && planned > 0"
PLAN="$("$BUN" "$PRODUCER" plan)" || exit 3
e2e_plan --spec - <<< "$PLAN"
for step in measure_prefix exchange_checkpoint drive_slider keyboard_recovery; do
  e2e_artifact_step "$step" "$step.json" "$PREDICATE" -- "$BUN" "$PRODUCER" step "$step"
done
e2e_finish
