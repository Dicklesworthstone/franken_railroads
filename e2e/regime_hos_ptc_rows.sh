#!/usr/bin/env bash
# BD-0088. Public texts at a synthetic cut. The verdicts belong to the machines.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"

bin="$(dirname "$FRR_HARNESS_BIN")"
frr="${FRR_BIN:-$bin/frr}"
reader="${FRR_REGIME_ROWS:-$bin/examples/regime_hos_ptc}"
case "$frr" in /*) ;; *) frr="$PWD/$frr" ;; esac
case "$reader" in /*) ;; *) reader="$PWD/$reader" ;; esac
signal=236042
foreign=mx
case "${E2E_PLANT:-}" in
  "") ;;
  wrong_threshold) signal=236032 ;;
  domestic_copy) foreign=us ;;
  *) echo "unknown HOS or PTC plant" >&2; exit 3 ;;
esac
e2e_plan --spec - <<'PLAN'
{
  "bead": "BD-0088",
  "breakdown": {
    "setup": "Archived public excerpts at a synthetic information cut"
  },
  "steps": [
    {
      "step": "us_a2",
      "kind": "cab_step",
      "required": true,
      "expected_exit": 0,
      "predicate": "event == \"frr.regime.show/1\" && data.synthetic == true && effect.execution_authorized == false && data.result.id == 2110302 && data.result.us_rule.clause == \"US-A2\" && data.result.us_rule.label == \"FACT\" && data.result.us_rule.source == \"SRC-US-091\" && data.result.us_rule.read_on.year == 2026 && data.result.us_rule.read_on.month == 11 && data.result.us_rule.read_on.day == 27 && data.result.us_rule.retrieved.year == 2027 && data.result.us_rule.response == \"592804d48ee4d8665aacf216e9e6620fe8e3c33eb1dbe0b86e581fad2ac6503a\" && data.result.us_rule.text == \"a794cafb1a725c2872fe22d9b71ff928ff51f5da32128c4054d78b852a996032\""
    },
    {
      "step": "fra_2012",
      "kind": "cab_step",
      "required": true,
      "expected_exit": 0,
      "predicate": "event == \"frr.regime.show/1\" && data.synthetic == true && effect.execution_authorized == false && data.result.id == 7712408 && data.result.us_rule.instrument == \"Interpretation\" && data.result.us_rule.source == \"SRC-US-092\" && data.result.us_rule.valid_from.year == 2012 && data.result.us_rule.valid_from.month == 5 && data.result.us_rule.valid_from.day == 29"
    },
    {
      "step": "ptc_d2",
      "kind": "cab_step",
      "required": true,
      "expected_exit": 0,
      "predicate": "event == \"frr.regime.show/1\" && data.synthetic == true && effect.execution_authorized == false && data.result.id == 236042 && data.result.us_rule.clause == \"PTC-D2\" && data.result.us_rule.signal.approval_slot == \"ScopedRuleReceipt.authority\" && data.result.us_rule.signal.freight_mph == 80 && data.result.us_rule.signal.passenger_mph == 80 && data.result.us_rule.valid_from.year == 2015 && data.result.us_rule.valid_from.month == 12 && data.result.us_rule.valid_from.day == 31"
    },
    {
      "step": "specs",
      "kind": "artifact_step",
      "required": true,
      "object": "specs.json",
      "predicate": "child_exit == 0 && cases == 12 && laws == 15 && len(cases_by_name) == 12 && digest_blake3 == \"60ef4993c21bd340d4478df7e399568ec12357e2591aaea7b1096438927b4364\"",
      "record": [
        "cases",
        "laws",
        "digest_blake3"
      ]
    },
    {
      "step": "foreign",
      "kind": "artifact_step",
      "required": true,
      "object": "foreign.json",
      "predicate": "child_exit == 0 && outcome == \"ForeignHosWithoutFact\" && jurisdiction == \"Mx\" && row == 2110302",
      "record": [
        "outcome",
        "jurisdiction",
        "row"
      ]
    }
  ]
}
PLAN
dir="$E2E_RUN_DIR/inputs"
"$reader" prepare "$dir"
for pair in us_a2:2110302 fra_2012:7712408 "ptc_d2:$signal"; do
  e2e_cab_step "${pair%:*}" -- "$frr" --robot regime show --register "$dir/register.json" --row "${pair#*:}"
done
e2e_artifact_step specs specs.json sha256 -- "$reader" specs \
  "$E2E_REPO/crates/frr-regime/fixtures" "$E2E_RUN_DIR/specs.json"
e2e_artifact_step foreign foreign.json sha256 -- "$reader" foreign "$foreign" "$E2E_RUN_DIR/foreign.json"
e2e_finish
