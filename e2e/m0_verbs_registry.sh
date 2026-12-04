#!/usr/bin/env bash
# BD-0052 (`frr-98u.1`) e2e: the Cab verb registry (`registries/verbs.toml`), its validator, the planted
# registries and the generated `schemas/`.
#
# Runs under `e2e/lib/runner.sh` (BD-0049, §45.2) and validates through `frr-harness validate-log`
# (BD-0048). This bead precedes the Cab (CV-5, OR2-08): every step is an `artifact_step` over a report
# written by a plain child process (CV-8); no child exit is compared with CV-3.
#
# Steps (denominator 7, bead BD-0052):
#   1. frr_verbs_tests              the compiled frr-verbs `registry` test binary: failed == 0, passed >= 18
#   2. seed_registry_valid          `xtask verbs-report --registry`: every validation count is zero
#   3. cluster_cap                  max cluster <= 7; decide 6, net 7, src 7
#   4. owner_rows_and_map           no unlabelled owner row, no dangling consolidation, no governance row
#   5. planted_registries_refused   `--planted tests/fixtures/planted`: all 10 refused with their errors
#   6. schemas_regenerated          `--check-schemas schemas`: regeneration diff is empty
#   7. envelope_flags_const_false   generated envelope schemas: the four flags and effect are const false
#
# Inputs (the script never invokes cargo):
#   XTASK_BIN        the xtask binary (default: $CARGO_TARGET_DIR/debug/xtask)
#   VERBS_TEST_BIN   the frr-verbs `registry` test binary (default: newest without a mutant marker)
#
# Planted negative run:
#   E2E_PLANT=eighth_decide_verb runs steps 2-7 on a seed copy with an eighth `decide` row; expected
#   exit 2 with first failing step 3 (`cluster_cap`).
set -euo pipefail

CALLER_PWD="$(pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

case "${E2E_PLANT:-}" in
  ""|eighth_decide_verb) ;;
  *)
    echo "[m0_verbs_registry] unknown E2E_PLANT=${E2E_PLANT} (expected unset or eighth_decide_verb)" >&2
    exit 3
    ;;
esac

TARGET_BASE="${CARGO_TARGET_DIR:-$E2E_REPO/target}"
case "$TARGET_BASE" in
  /*) ;;
  *) TARGET_BASE="$E2E_REPO/$TARGET_BASE" ;;
esac

_abs_path() {
  case "$1" in
    /*) printf '%s\n' "$1" ;;
    *)  printf '%s/%s\n' "$CALLER_PWD" "$1" ;;
  esac
}

# Newest `registry-<hash>` test binary of frr-verbs (classic `deps/` or build-dir layout), skipping builds
# that carry a mutant activation marker.
_newest_test_bin() {
  local best="" cand
  for cand in "$TARGET_BASE"/debug/deps/registry-* "$TARGET_BASE"/debug/build/frr-verbs/*/out/registry-*; do
    [ -e "$cand" ] || continue
    case "$cand" in *.d|*.dSYM|*.rlib|*.rmeta|*.o) continue ;; esac
    [ -f "$cand" ] && [ -x "$cand" ] || continue
    if grep -q -a 'MUTANT_ACTIVATED: mut-' "$cand" 2>/dev/null; then continue; fi
    if [ -z "$best" ] || [ "$cand" -nt "$best" ]; then best="$cand"; fi
  done
  printf '%s\n' "${best:-$TARGET_BASE/debug/deps/registry-missing}"
}

XTASK="$(_abs_path "${XTASK_BIN:-$TARGET_BASE/debug/xtask}")"
TEST_BIN="$(_abs_path "${VERBS_TEST_BIN:-$(_newest_test_bin)}")"
REGISTRY="$E2E_REPO/registries/verbs.toml"
# The producers do not run in the repository root, so the link tables are passed explicitly.
LINKS=(--refusals "$E2E_REPO/registries/refusals.toml" --criteria "$E2E_REPO/crates/frr-harness/data/criteria.toml")
if [ "${E2E_PLANT:-}" = "eighth_decide_verb" ]; then
  REGISTRY="$E2E_RUN_DIR/plant/verbs.toml"
  mkdir -p "$E2E_RUN_DIR/plant"
  python3 -I -c '
import sys
src, dst = sys.argv[1:3]
row = open(src).read().split("[[verb]]\n")[1].split("\n\n")[0]
extra = "[[verb]]\n" + row.replace("world.new", "decide.extra").replace("cluster = \"world\"", "cluster = \"decide\"").replace("frr.world.new", "frr.decide.extra")
open(dst, "w").write(open(src).read().rstrip("\n") + "\n\n" + extra + "\n")
' "$E2E_REPO/registries/verbs.toml" "$REGISTRY"
fi

P1='failed == 0 && passed >= 18'
P2='errors == 0 && unregistered_refusals == 0 && dangling_capabilities == 0 && collisions_cli == 0 && collisions_mcp == 0 && admin_in_mcp == 0 && growable_without_budget == 0 && paging_without_limits == 0'
P3='max_cluster <= 7 && len(over_cap) == 0 && clusters.decide == 6 && clusters.net == 7 && clusters.src == 7'
P4='owner_rows_unlabelled == 0 && consolidation_dangling == 0 && not_cab_present == 0'
P5='planted_refused == 10 && planted_total == 10'
P6='schemas_diff_files == 0'
P7='flags_not_const == 0 && schema_files > 0'

_json() { printf '%s' "$1" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))'; }
_sha() { python3 -I -c 'import hashlib,sys,os; p=sys.argv[1]; print("sha256:"+hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else "missing")' "$1"; }

e2e_plan --spec - <<JSON
{
  "bead": "BD-0052",
  "breakdown": {
    "inputs": {
      "registry": "registries/verbs.toml",
      "registry_sha256": "$(_sha "$E2E_REPO/registries/verbs.toml")",
      "planted_dir": "crates/frr-verbs/tests/fixtures/planted"
    }
  },
  "steps": [
    { "step": "frr_verbs_tests", "kind": "artifact_step", "required": true, "object": "frr_verbs_tests.json", "predicate": $(_json "$P1") },
    { "step": "seed_registry_valid", "kind": "artifact_step", "required": true, "object": "seed_registry.json", "predicate": $(_json "$P2") },
    { "step": "cluster_cap", "kind": "artifact_step", "required": true, "object": "cluster_cap.json", "predicate": $(_json "$P3") },
    { "step": "owner_rows_and_map", "kind": "artifact_step", "required": true, "object": "owner_rows.json", "predicate": $(_json "$P4") },
    { "step": "planted_registries_refused", "kind": "artifact_step", "required": true, "object": "planted.json", "predicate": $(_json "$P5") },
    { "step": "schemas_regenerated", "kind": "artifact_step", "required": true, "object": "schemas.json", "predicate": $(_json "$P6") },
    { "step": "envelope_flags_const_false", "kind": "artifact_step", "required": true, "object": "flags.json", "predicate": $(_json "$P7") }
  ]
}
JSON

# Step 1's producer runs the compiled test binary and writes its libtest totals.
LIBTEST='set -eu
"$1" --test-threads=1 > "$2.log" 2>&1 || true
python3 -I -c "
import json,re,sys
t = open(sys.argv[1]).read()
m = re.findall(r\"test result: \\w+\\. (\\d+) passed; (\\d+) failed\", t)
p = sum(int(a) for a, _ in m); f = sum(int(b) for _, b in m)
json.dump({\"passed\": p, \"failed\": f, \"results\": len(m)}, open(sys.argv[2], \"w\"))
" "$2.log" "$2"'

e2e_artifact_step frr_verbs_tests frr_verbs_tests.json "$P1" -- \
  bash -c "$LIBTEST" libtest "$TEST_BIN" "$E2E_RUN_DIR/frr_verbs_tests.json"
e2e_artifact_step seed_registry_valid seed_registry.json "$P2" -- \
  "$XTASK" verbs-report "${LINKS[@]}" --registry "$REGISTRY" --report "$E2E_RUN_DIR/seed_registry.json"
e2e_artifact_step cluster_cap cluster_cap.json "$P3" -- \
  "$XTASK" verbs-report "${LINKS[@]}" --registry "$REGISTRY" --report "$E2E_RUN_DIR/cluster_cap.json"
e2e_artifact_step owner_rows_and_map owner_rows.json "$P4" -- \
  "$XTASK" verbs-report "${LINKS[@]}" --registry "$REGISTRY" --report "$E2E_RUN_DIR/owner_rows.json"
e2e_artifact_step planted_registries_refused planted.json "$P5" -- \
  "$XTASK" verbs-report "${LINKS[@]}" --planted "$E2E_REPO/crates/frr-verbs/tests/fixtures/planted" --report "$E2E_RUN_DIR/planted.json"
e2e_artifact_step schemas_regenerated schemas.json "$P6" -- \
  "$XTASK" verbs-report "${LINKS[@]}" --registry "$REGISTRY" --check-schemas "$E2E_REPO/schemas" --report "$E2E_RUN_DIR/schemas.json"
e2e_artifact_step envelope_flags_const_false flags.json "$P7" -- \
  "$XTASK" verbs-report "${LINKS[@]}" --registry "$REGISTRY" --report "$E2E_RUN_DIR/flags.json"

e2e_finish
