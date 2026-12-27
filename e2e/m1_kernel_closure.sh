#!/usr/bin/env bash
# BD-0095.3. Use a second xtask built with --features plant-kernel-closure-off
# for the negative control. Never mutate the shipping registry or the live tree.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

HELPER="$HERE/lib/kernel_closure.py"
TARGET="${CARGO_TARGET_DIR:-$E2E_REPO/target}"
case "${E2E_PLANT:-}" in
  ""|rule_disabled) ;;
  *) echo "unsupported kernel closure plant" >&2; exit 3 ;;
esac
if [[ "${E2E_PLANT:-}" == rule_disabled ]]; then
  XTASK="${FRR_KERNEL_CLOSURE_PLANT_BIN:-$TARGET/debug/xtask-kernel-closure-off}"
else
  XTASK="${XTASK_BIN:-$TARGET/debug/xtask}"
fi
case "$XTASK" in /*) ;; *) XTASK="$PWD/$XTASK" ;; esac
case "$TARGET" in /*) ;; *) TARGET="$PWD/$TARGET" ;; esac
PLAN="$(python3 -I "$HELPER" plan)" || exit 3
e2e_plan --spec - <<< "$PLAN"

# check-deps records its binaries in a fresh build directory. Keep these
# out of the log upload. The reports themselves are the runner's artifacts.
mkdir -p "$TARGET"
SCRATCH="$(mktemp -d "$TARGET/id57.XXXXXXXX")" || exit 3
STEPS="$(python3 -I -c 'import json,sys
for s in json.load(sys.stdin)["steps"]:
    print(s["step"], s["predicate"], sep="\t")' <<< "$PLAN")" || exit 3
while IFS=$'\t' read -r step predicate; do
  if [[ ! -x "$XTASK" ]]; then
    e2e_artifact_step "$step" "$step.json" "$predicate" -- "$XTASK" --list
  fi
  e2e_artifact_step "$step" "$step.json" "$predicate" -- \
    python3 -I "$HELPER" "$step" "$XTASK" "$SCRATCH"
done <<< "$STEPS"
e2e_finish
