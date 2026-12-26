#!/usr/bin/env bash
# BDX-0036 (`frr-98u.6`) e2e: `frr doctor` and bare `frr` never report a current M0 pass from
# missing, stale or corrupt exit evidence, on the real frr and frr-harness binaries.
#
# Step 1 runs e2e/lib/cab_exit.py. For each of its 22 report variants it builds an isolated
# ledger from fixtures/exit_eval/m0_fixture, writes the report with `frr-harness exit-eval` (or
# plants the corrupt form), then runs `frr doctor`, bare `frr` and `frr next` in robot and human
# form. Each variant asserts the gate status and `current` flag, the exit-eval next action,
# robot/human data_digest parity and an unchanged ledger digest. The artifact keeps one line per
# variant and the totals.
#
# Consumer: the BDX-0036 close (the bead's batch-verification workflow) and the E2E workflow,
# which runs every e2e/*.sh. Defect class: a false current M0 pass in doctor or triage.
# Deletion: when e2e/m0_cab_evidence.sh (BDX-0045) enrols all 22 variants.
#
# Inputs (the script never invokes cargo):
#   FRR_BIN   the frr binary; frr-harness must be its sibling (default: $CARGO_TARGET_DIR/debug/frr)
#
# Planted negative run:
#   E2E_PLANT=wrong_count declares 23 variants; expected exit 2 with first failing step 1
#   (`cab_exit`).
set -euo pipefail

CALLER_PWD="$(pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

case "$E2E_HARNESS" in
  /*) ;;
  *) export FRR_HARNESS_BIN="$CALLER_PWD/$E2E_HARNESS" ;;
esac

case "${E2E_PLANT:-}" in
  ""|wrong_count) ;;
  *)
    echo "[m0_cab_exit] unknown E2E_PLANT=${E2E_PLANT} (expected unset or wrong_count)" >&2
    exit 3
    ;;
esac

TARGET_BASE="${CARGO_TARGET_DIR:-$E2E_REPO/target}"
case "$TARGET_BASE" in
  /*) ;;
  *) TARGET_BASE="$E2E_REPO/$TARGET_BASE" ;;
esac
case "${FRR_BIN:-}" in
  "") FRR="$TARGET_BASE/debug/frr" ;;
  /*) FRR="$FRR_BIN" ;;
  *) FRR="$CALLER_PWD/$FRR_BIN" ;;
esac

COUNT=22
[ "${E2E_PLANT:-}" = "wrong_count" ] && COUNT=23
P1="enrolled == $COUNT && passed == $COUNT && false_successes == 0 && skipped == 0 && exit == 0 && len(variants) == $COUNT"

e2e_plan --spec - <<JSON
{
  "bead": "BDX-0036",
  "steps": [
    { "step": "cab_exit", "kind": "artifact_step", "required": true, "object": "cab_exit.json", "predicate": "$P1" }
  ]
}
JSON

e2e_artifact_step cab_exit cab_exit.json "$P1" -- \
  python3 -I "$HERE/lib/cab_exit_report.py" "$HERE/lib/cab_exit.py" "$FRR" "$E2E_RUN_DIR/cases" "$E2E_RUN_DIR/cab_exit.json"

e2e_finish
