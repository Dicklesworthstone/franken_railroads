#!/usr/bin/env bash
# BD-0061 (`frr-vw6.2`) e2e: the frankensim firewall (KILL-KERN-FSDEP, KILL-MAT-2) on the real workspace and on
# planted fixtures.
#
# Runs under `e2e/lib/runner.sh` (BD-0049, §45.2) and validates through `frr-harness validate-log` (BD-0048). Every
# checker (`xtask …`) runs as a plain child process writing a report; `e2e/lib/fsim_firewall.py` flattens it into the
# step's object (CV-8). Checker exit codes stay in the reports; an expected checker failure is a passing step.
#
# Steps (denominator 8, bead BD-0061):
#   1. clean_check_deps             check-deps on the workspace                      violations == 0
#   2. clean_check_lifts            check-lifts on the workspace                     violations == 0
#   3. clean_plan_check             plan-check --rule no-upstream-critpath           violations == 0
#   4. clean_no_runtime_validator   check-lifts' no-runtime-validator rule           violations == 0
#   5. planted_fs_ports             check-deps, frr-kernel -> fs-ports               fsim-dep-ban names KILL-KERN-FSDEP
#   6. planted_lift_use             check-lifts, a lifted file imports fs_material   lifts/lift-no-fsim-use fires
#   7. planted_exit_ancestor        plan-check, tracker edge BD-0176 ← BD-0181        path [BD-0176, BD-0181] named
#   8. planted_build_rs             check-lifts, a build.rs runs matdb-pack          lifts/no-runtime-validator fires
#
# Inputs (the script never invokes cargo itself; xtask's check-deps builds the roots it checks):
#   XTASK_BIN     the xtask binary (default: $CARGO_TARGET_DIR/debug/xtask)
#   XTASK_PREFIX  words that replace the binary, for hosts where check-deps' own cargo must run inside a build
#                 wrapper (for example `rch exec -- cargo run -q -p xtask --locked --`); CI uses the binary
#   FSIM_E2E_WORK the planted workspaces' directory (default: <run dir>/work); point it inside the repository
#                 when the wrapper syncs only the repository tree
#
# Planted negative run:
#   E2E_PLANT=unplanted_lift runs step 6 on a lifted file with no frankensim import; expected exit 2 with first
#   failing step 6 (`planted_lift_use`): the step's own plant is what the rule must catch.
set -euo pipefail

CALLER_PWD="$(pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

case "${E2E_PLANT:-}" in
  ""|unplanted_lift) ;;
  *)
    echo "[m0_fsim_firewall] unknown E2E_PLANT=${E2E_PLANT} (expected unset or unplanted_lift)" >&2
    exit 3
    ;;
esac

TARGET_BASE="${CARGO_TARGET_DIR:-$E2E_REPO/target}"
case "$TARGET_BASE" in
  /*) ;;
  *) TARGET_BASE="$E2E_REPO/$TARGET_BASE" ;;
esac
case "${XTASK_BIN:-}" in
  "") XTASK="$TARGET_BASE/debug/xtask" ;;
  /*) XTASK="$XTASK_BIN" ;;
  *) XTASK="$CALLER_PWD/$XTASK_BIN" ;;
esac
read -r -a XTASK_CMD <<< "${XTASK_PREFIX:-$XTASK}"
HELPER="$HERE/lib/fsim_firewall.py"
WORK="${FSIM_E2E_WORK:-$E2E_RUN_DIR/work}"
mkdir -p "$WORK"
LIFT_PLANT="lift-use"
[ "${E2E_PLANT:-}" = "unplanted_lift" ] && LIFT_PLANT="unplanted"

P_CLEAN='violations == 0'
P5='violations >= 1 && fsim_kill >= 1'
P6='violations >= 1 && lift_no_fsim_use >= 1'
P7='violations >= 1 && exit_ancestor_hits == 1'
P8='violations >= 1 && no_runtime_validator >= 1'

_json() { printf '%s' "$1" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))'; }

e2e_plan --spec - <<JSON
{
  "bead": "BD-0061",
  "breakdown": { "kills": ["KILL-KERN-FSDEP", "KILL-MAT-2"], "fixtures": "xtask/fixtures/fsim" },
  "steps": [
    { "step": "clean_check_deps", "kind": "artifact_step", "required": true, "object": "clean_check_deps.json", "predicate": $(_json "$P_CLEAN") },
    { "step": "clean_check_lifts", "kind": "artifact_step", "required": true, "object": "clean_check_lifts.json", "predicate": $(_json "$P_CLEAN") },
    { "step": "clean_plan_check", "kind": "artifact_step", "required": true, "object": "clean_plan_check.json", "predicate": $(_json "$P_CLEAN") },
    { "step": "clean_no_runtime_validator", "kind": "artifact_step", "required": true, "object": "clean_no_runtime_validator.json", "predicate": $(_json "$P_CLEAN") },
    { "step": "planted_fs_ports", "kind": "artifact_step", "required": true, "object": "planted_fs_ports.json", "predicate": $(_json "$P5") },
    { "step": "planted_lift_use", "kind": "artifact_step", "required": true, "object": "planted_lift_use.json", "predicate": $(_json "$P6") },
    { "step": "planted_exit_ancestor", "kind": "artifact_step", "required": true, "object": "planted_exit_ancestor.json", "predicate": $(_json "$P7") },
    { "step": "planted_build_rs", "kind": "artifact_step", "required": true, "object": "planted_build_rs.json", "predicate": $(_json "$P8") }
  ]
}
JSON

# Each producer runs one checker (its exit is data) and flattens the report into the step's object.
RUN='set -u; repo="$1"; helper="$2"; kind="$3"; report="$4"; obj="$5"; shift 5
mkdir -p "$(dirname "$report")"
cd "$repo"
"$@" >"$report.log" 2>&1 || true
python3 -I "$helper" "$kind" "$report" "$obj"'
RUN_RULE='set -u; repo="$1"; helper="$2"; rule="$3"; report="$4"; obj="$5"; shift 5
mkdir -p "$(dirname "$report")"
cd "$repo"
"$@" >"$report.log" 2>&1 || true
python3 -I "$helper" lifts-rule "$report" "$rule" "$obj"'

e2e_artifact_step clean_check_deps clean_check_deps.json "$P_CLEAN" -- \
  bash -c "$RUN" run "$E2E_REPO" "$HELPER" deps "$WORK/deps-clean/report.json" "$E2E_RUN_DIR/clean_check_deps.json" \
  "${XTASK_CMD[@]}" check-deps --workspace "$E2E_REPO" --topology "$E2E_REPO/registries/topology.toml" \
  --rules "$E2E_REPO/registries/closure_rules.toml" --out "$WORK/deps-clean" --locked
e2e_artifact_step clean_check_lifts clean_check_lifts.json "$P_CLEAN" -- \
  bash -c "$RUN" run "$E2E_REPO" "$HELPER" lifts "$WORK/lifts-clean.json" "$E2E_RUN_DIR/clean_check_lifts.json" \
  "${XTASK_CMD[@]}" check-lifts --repo "$E2E_REPO" --out "$WORK/lifts-clean.json"
e2e_artifact_step clean_plan_check clean_plan_check.json "$P_CLEAN" -- \
  bash -c "$RUN" run "$E2E_REPO" "$HELPER" plan "$WORK/plan-clean.jsonl" "$E2E_RUN_DIR/clean_plan_check.json" \
  "${XTASK_CMD[@]}" plan-check --repo "$E2E_REPO" --rule no-upstream-critpath --out "$WORK/plan-clean.jsonl"
e2e_artifact_step clean_no_runtime_validator clean_no_runtime_validator.json "$P_CLEAN" -- \
  bash -c "$RUN_RULE" run "$E2E_REPO" "$HELPER" lifts/no-runtime-validator "$WORK/lifts-clean2.json" \
  "$E2E_RUN_DIR/clean_no_runtime_validator.json" "${XTASK_CMD[@]}" check-lifts --repo "$E2E_REPO" --out "$WORK/lifts-clean2.json"

python3 -I "$HELPER" prepare-deps "$E2E_REPO" "$WORK/deps-planted" fs-ports
e2e_artifact_step planted_fs_ports planted_fs_ports.json "$P5" -- \
  bash -c "$RUN" run "$E2E_REPO" "$HELPER" deps "$WORK/deps-planted/out/report.json" "$E2E_RUN_DIR/planted_fs_ports.json" \
  "${XTASK_CMD[@]}" check-deps --workspace "$WORK/deps-planted/ws" --topology "$WORK/deps-planted/ws/topology.toml" \
  --rules "$WORK/deps-planted/ws/closure_rules.toml" --root kernel --out "$WORK/deps-planted/out"

python3 -I "$HELPER" prepare-lifts "$E2E_REPO" "$WORK/lift-use" "$LIFT_PLANT"
e2e_artifact_step planted_lift_use planted_lift_use.json "$P6" -- \
  bash -c "$RUN" run "$E2E_REPO" "$HELPER" lifts "$WORK/lift-use/report.json" "$E2E_RUN_DIR/planted_lift_use.json" \
  "${XTASK_CMD[@]}" check-lifts --repo "$WORK/lift-use/ws" --out "$WORK/lift-use/report.json"

python3 -I "$HELPER" prepare-tracker "$E2E_REPO" "$WORK/tracker-planted.jsonl" BD-0176 BD-0181
e2e_artifact_step planted_exit_ancestor planted_exit_ancestor.json "$P7" -- \
  bash -c "$RUN" run "$E2E_REPO" "$HELPER" plan "$WORK/plan-planted.jsonl" "$E2E_RUN_DIR/planted_exit_ancestor.json" \
  "${XTASK_CMD[@]}" plan-check --repo "$E2E_REPO" --rule no-upstream-critpath --tracker "$WORK/tracker-planted.jsonl" \
  --out "$WORK/plan-planted.jsonl"

python3 -I "$HELPER" prepare-lifts "$E2E_REPO" "$WORK/build-rs" build-rs
e2e_artifact_step planted_build_rs planted_build_rs.json "$P8" -- \
  bash -c "$RUN" run "$E2E_REPO" "$HELPER" lifts "$WORK/build-rs/report.json" "$E2E_RUN_DIR/planted_build_rs.json" \
  "${XTASK_CMD[@]}" check-lifts --repo "$WORK/build-rs/ws" --out "$WORK/build-rs/report.json"

e2e_finish
