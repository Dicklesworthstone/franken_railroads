#!/usr/bin/env bash
# BD-0021.2 (`frr-lye.3.2`) e2e: the GATE-EPI-7 claim lint on its planted fixture bundle.
#
# Runs under `e2e/lib/runner.sh` (BD-0049, §45.2) and validates through `frr-harness validate-log`
# (BD-0048). CV-8: no `frr` verb runs, so there is no `e2e_cab_step`. Every step is an `artifact_step`
# over a JSON report that `frr-harness claim-lint` writes as a plain child process; its exit code is
# never compared with CV-3.
#
# Steps (denominator 9, bead BD-0021.2):
#   1. fixture_manifest     fixtures/claim_lint/cases.json digest equals the pinned digest below
#   2. case1_public_reconciliation   findings == 1, rule claim_type, relabel parity
#   3. case2_holdout_reconciled      findings == 1, rule wording, relabel validated (scoped)
#   4. case6_parity_as_prospective   findings == 1, rule receipt_resolution, relabel parity
#   5. case7_other_population        findings == 1, rule receipt_resolution
#   6. case8_sensitivity_confidence  findings == 1, rule guarantee_wording, relabel sensitivity domain
#   7. case10_cannot_lose_more       findings == 1, rule guarantee_wording
#   8. case11_equal_values           findings == 1, rule guarantee_wording
#   9. case3_bookkeeping_control     findings == 0 (ID-40 case (b), allowlisted)
#
# Inputs (the script never invokes cargo): FRR_HARNESS_BIN (the runner's harness; also the lint driver).
#
# Planted negative run:
#   E2E_PLANT=tampered_bundle runs on a copy of the bundle with one byte changed; expected exit 2 with first
#   failing step 1 (`fixture_manifest`).
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

case "${E2E_PLANT:-}" in
  ""|tampered_bundle) ;;
  *)
    echo "[m0_claim_lint] unknown E2E_PLANT=${E2E_PLANT} (expected unset or tampered_bundle)" >&2
    exit 3
    ;;
esac

# The pinned digest of fixtures/claim_lint/cases.json (sha256). A fixture change must update it here.
EXPECTED_MANIFEST="c09448f045aff447684bb5d80164daadf7cb65db14fc69282bbce8bdd824eda5"
BUNDLE="$E2E_REPO/fixtures/claim_lint/cases.json"
if [ "${E2E_PLANT:-}" = "tampered_bundle" ]; then
  mkdir -p "$E2E_RUN_DIR/work"
  sed 's/holdout reconciled within 3%/holdout reconciled within 4%/' "$BUNDLE" > "$E2E_RUN_DIR/work/cases.json"
  BUNDLE="$E2E_RUN_DIR/work/cases.json"
fi
LINT="$E2E_HARNESS"

_json() { printf '%s' "$1" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))'; }

P1="manifest_digest == \"$EXPECTED_MANIFEST\""
P_CASE1='findings == 1 && rule == "claim_type" && relabel == "parity"'
P_CASE2='findings == 1 && rule == "wording" && relabel == "validated (scoped)"'
P_CASE6='findings == 1 && rule == "receipt_resolution" && relabel == "parity"'
P_CASE7='findings == 1 && rule == "receipt_resolution"'
P_CASE8='findings == 1 && rule == "guarantee_wording" && relabel == "sensitivity domain"'
P_CASE10='findings == 1 && rule == "guarantee_wording"'
P_CASE11='findings == 1 && rule == "guarantee_wording"'
P_CASE3='findings == 0'

step() { # name object predicate
  printf '{ "step": "%s", "kind": "artifact_step", "required": true, "object": "%s", "predicate": %s }' "$1" "$2" "$(_json "$3")"
}

e2e_plan --spec - <<JSON
{
  "bead": "BD-0021.2",
  "breakdown": { "bundle": "fixtures/claim_lint/cases.json", "expected_manifest": "$EXPECTED_MANIFEST", "plant": "${E2E_PLANT:-none}" },
  "steps": [
    $(step fixture_manifest fixture_manifest.json "$P1"),
    $(step case1_public_reconciliation case1.json "$P_CASE1"),
    $(step case2_holdout_reconciled case2.json "$P_CASE2"),
    $(step case6_parity_as_prospective case6.json "$P_CASE6"),
    $(step case7_other_population case7.json "$P_CASE7"),
    $(step case8_sensitivity_confidence case8.json "$P_CASE8"),
    $(step case10_cannot_lose_more case10.json "$P_CASE10"),
    $(step case11_equal_values case11.json "$P_CASE11"),
    $(step case3_bookkeeping_control case3.json "$P_CASE3")
  ]
}
JSON

e2e_artifact_step fixture_manifest fixture_manifest.json "$P1" -- \
  "$LINT" claim-lint manifest "$BUNDLE" --out "$E2E_RUN_DIR/fixture_manifest.json"
for spec in "case1_public_reconciliation case1 $P_CASE1" "case2_holdout_reconciled case2 $P_CASE2" \
  "case6_parity_as_prospective case6 $P_CASE6" "case7_other_population case7 $P_CASE7" \
  "case8_sensitivity_confidence case8 $P_CASE8" "case10_cannot_lose_more case10 $P_CASE10" \
  "case11_equal_values case11 $P_CASE11" "case3_bookkeeping_control case3 $P_CASE3"; do
  read -r name id pred <<< "$spec"
  e2e_artifact_step "$name" "$id.json" "$pred" -- \
    "$LINT" claim-lint case "$BUNDLE" "$id" --out "$E2E_RUN_DIR/$id.json"
done

e2e_finish
