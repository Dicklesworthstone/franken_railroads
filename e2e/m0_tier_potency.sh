#!/usr/bin/env bash
# BD-0051 (`frr-rlt.5`) e2e: the `frr-harness::tier` runner and §39.6 potency receipts on the M0 toy tier
# pair (a coarse fixed-step running-time tier against the exact constant-force closed form, TA-7's shape).
#
# Runs under `e2e/lib/runner.sh` (BD-0049, §45.2) and validates through `frr-harness validate-log`
# (BD-0048). Every step is an `artifact_step` over a JSON report written by a plain child process (CV-8);
# no child exit is compared with CV-3.
#
# Steps (denominator 4, bead BD-0051):
#   1. toy-fixture      `frr-harness tier fixture`   pinned BLAKE3 of fixtures/harness/tier_toy.toml matches
#   2. toy-baseline     `frr-harness tier qualify`   the unmutated toy TA-7 comparison passes on every fixture
#   3. planted-mutant   `frr-harness tier receipt`   lane row mut-tier-toy-grade-sign -> Killed with activation
#   4. setup-failure    `frr-harness tier mutate`    missing fixture file -> InvalidRun, no activation
#
# Inputs (the script never invokes cargo):
#   FRR_HARNESS_BIN        the frr-harness binary (resolved by runner.sh when unset)
#   TIER_MUTATION_REPORT   `cargo xtask mutants --only mut-tier-toy-grade-sign` report
#                          (default: <repo>/target/mutants/report.json)
#
# Planted negative run:
#   E2E_PLANT=no_activation strips the activation evidence from step 3's receipt; expected exit 2 with first
#   failing step 3 (`planted-mutant`): a kill claimed without activation is not a kill.
set -euo pipefail

CALLER_PWD="$(pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

case "${E2E_PLANT:-}" in
  ""|no_activation) ;;
  *)
    echo "[m0_tier_potency] unknown E2E_PLANT=${E2E_PLANT} (expected unset or no_activation)" >&2
    exit 3
    ;;
esac

_abs_path() {
  case "$1" in
    /*) printf '%s\n' "$1" ;;
    *)  printf '%s/%s\n' "$CALLER_PWD" "$1" ;;
  esac
}

FIXTURE="$E2E_REPO/fixtures/harness/tier_toy.toml"
MUT_REPORT="$(_abs_path "${TIER_MUTATION_REPORT:-$E2E_REPO/target/mutants/report.json}")"
MISSING="$E2E_RUN_DIR/setup_failure/tier_toy.toml"

P1='matches == true && fixtures == 3'
P2='passed == true'
P3='outcome == "Killed" && activation != null'
P4='outcome == "InvalidRun" && activation == null'

_json() { printf '%s' "$1" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))'; }
_sha() { python3 -I -c 'import hashlib,sys,os; p=sys.argv[1]; print("sha256:"+hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else "missing")' "$1"; }

e2e_plan --spec - <<JSON
{
  "bead": "BD-0051",
  "breakdown": {
    "inputs": {
      "toy_fixture": "fixtures/harness/tier_toy.toml",
      "toy_fixture_sha256": "$(_sha "$FIXTURE")",
      "mutation_report_sha256": "$(_sha "$MUT_REPORT")"
    }
  },
  "steps": [
    { "step": "toy-fixture", "kind": "artifact_step", "required": true, "object": "toy_fixture.json", "predicate": $(_json "$P1") },
    { "step": "toy-baseline", "kind": "artifact_step", "required": true, "object": "toy_baseline.json", "predicate": $(_json "$P2") },
    { "step": "planted-mutant", "kind": "artifact_step", "required": true, "object": "planted_mutant.json", "predicate": $(_json "$P3") },
    { "step": "setup-failure", "kind": "artifact_step", "required": true, "object": "setup_failure.json", "predicate": $(_json "$P4") }
  ]
}
JSON

# Step 3's producer (run by frr-harness as a child process) writes the lane receipt; the planted run then
# nulls its activation evidence.
PLANTED_PRODUCER='set -eu
"$1" tier receipt "$2" mut-tier-toy-grade-sign --out "$3"
if [ "$4" = "no_activation" ]; then
  python3 -I -c "import json,sys; p=sys.argv[1]; d=json.load(open(p)); d[\"activation\"]=None; json.dump(d, open(p, \"w\"), indent=2)" "$3"
fi'

e2e_artifact_step toy-fixture toy_fixture.json "$P1" -- \
  "$E2E_HARNESS" tier fixture "$FIXTURE" --out "$E2E_RUN_DIR/toy_fixture.json"
e2e_artifact_step toy-baseline toy_baseline.json "$P2" -- \
  "$E2E_HARNESS" tier qualify "$FIXTURE" --out "$E2E_RUN_DIR/toy_baseline.json"
e2e_artifact_step planted-mutant planted_mutant.json "$P3" -- \
  bash -c "$PLANTED_PRODUCER" planted "$E2E_HARNESS" "$MUT_REPORT" "$E2E_RUN_DIR/planted_mutant.json" "${E2E_PLANT:-}"
e2e_artifact_step setup-failure setup_failure.json "$P4" -- \
  "$E2E_HARNESS" tier mutate "$MISSING" grade-sign --out "$E2E_RUN_DIR/setup_failure.json"

e2e_finish
