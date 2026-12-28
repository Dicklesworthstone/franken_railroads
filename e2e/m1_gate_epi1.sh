#!/usr/bin/env bash
# BD-0071. No builds or filings. The obligation_evidence example replays
# BDX-0048, and exit-eval writes decisions only in the run directory.
set -euo pipefail
[[ -z "${E2E_PLANT:-}" ]] || { echo "unknown GATE-EPI-1 plant" >&2; exit 3; }
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
bin="${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug"
XTASK_BIN="${XTASK_BIN:-$bin/xtask}"
FRR_PROOF_BIN="${FRR_PROOF_BIN:-$bin/examples/obligation_evidence}"
[[ "$XTASK_BIN" == /* ]] || XTASK_BIN="$PWD/$XTASK_BIN"
[[ "$FRR_PROOF_BIN" == /* ]] || FRR_PROOF_BIN="$PWD/$FRR_PROOF_BIN"
export XTASK_BIN FRR_PROOF_BIN
basis=ledger
unset FRR_EPI1_FIXTURE
if [[ $# -eq 2 && "$1" == --fixture && "$2" == /* && -d "$2" ]]; then
  export FRR_EPI1_FIXTURE="$2"
  basis=isolated-test-only
elif [[ $# -ne 0 ]]; then
  echo "usage: m1_gate_epi1.sh [--fixture ABSOLUTE_DIRECTORY]" >&2
  exit 3
fi
plan='
{
  "bead":"BD-0071",
  "breakdown":{"basis":"'"$basis"'","gate":"GATE-EPI-1"},
  "steps":[
    {"step":"temporal","kind":"artifact_step","required":true,"object":"temporal.json",
     "predicate":"child_exit == 0 && digest_match == true && verdict == \"Pass\"",
     "record":["source","source_sha256","commit","failure"]},
    {"step":"wall","kind":"artifact_step","required":true,"object":"wall.json",
     "predicate":"child_exit == 0 && digest_match == true && verdict == \"Pass\"",
     "record":["source","source_sha256","commit","failure"]},
    {"step":"identity","kind":"artifact_step","required":true,"object":"identity.json",
     "predicate":"child_exit == 0 && digest_match == true && verdict == \"Pass\"",
     "record":["source","source_sha256","commit","failure"]},
    {"step":"envelope","kind":"artifact_step","required":true,"object":"envelope.json",
     "predicate":"child_exit == 0 && digest_match == true && verdict == \"Pass\"",
     "record":["source","source_sha256","commit","failure"]},
    {"step":"nl","kind":"artifact_step","required":true,"object":"nl.json",
     "predicate":"child_exit == 0 && digest_match == true && verdict == \"Pass\"",
     "record":["source","source_sha256","commit","failure"]},
    {"step":"provenance-use","kind":"artifact_step","required":true,"object":"provenance-use.json",
     "predicate":"child_exit == 0 && digest_match == true && verdict == \"Pass\"",
     "record":["source","source_sha256","commit","failure"]},
    {"step":"forecast-ledger","kind":"artifact_step","required":true,"object":"forecast-ledger.json",
     "predicate":"child_exit == 0 && digest_match == true && verdict == \"Pass\"",
     "record":["source","source_sha256","commit","failure"]},
    {"step":"mutants","kind":"artifact_step","required":true,"object":"mutants.json",
     "predicate":"child_exit == 0 && verdict == \"Pass\" && killed > 0 && survivors == 0 && invalid == 0",
     "record":["source","source_sha256","killed","survivors","invalid","failure"]},
    {"step":"wrong-scope","kind":"artifact_step","required":true,"object":"wrong-scope.json",
     "predicate":"child_exit == 0 && rejected == 1 && missing == \"identity\"",
     "record":["rejected","missing","decisions","failure"]},
    {"step":"consumers","kind":"artifact_step","required":true,"object":"consumers.json",
     "predicate":"child_exit == 0 && rejected == 0 && len(decisions) == 2 && len(selected) == 8",
     "record":["decisions","selected","failure"]},
    {"step":"kill","kind":"artifact_step","required":true,"object":"kill.json",
     "predicate":"child_exit == 0 && verdict == \"Pass\" && fired == false",
     "record":["source","source_sha256","fired","event","failure"]},
    {"step":"gate-keys","kind":"artifact_step","required":true,"object":"gate-keys.json",
     "predicate":"child_exit == 0 && len(keys) == 8",
     "record":["key_sha256","keys","failure"]},
    {"step":"kill-keys","kind":"artifact_step","required":true,"object":"kill-keys.json",
     "predicate":"child_exit == 0 && len(keys) == 1",
     "record":["key_sha256","keys","failure"]},
    {"step":"ledger","kind":"artifact_step","required":true,"object":"ledger.json",
     "predicate":"child_exit == 0 && violations == 0 && wrong_filers == 0 && undeclared_keys == 0 && key_table_mutations == 0",
     "record":["registry_sha256","violations","failure"]},
    {"step":"wrong-filer","kind":"artifact_step","required":true,"object":"wrong-filer.json",
     "predicate":"child_exit == 0 && wrong_filers == 1 && violations == 1",
     "record":["registry_sha256","wrong_filers","details","failure"]}
  ]
}'
e2e_plan --spec - < <(printf '%s\n' "$plan")
for step in temporal wall identity envelope nl provenance-use forecast-ledger mutants \
    wrong-scope consumers kill gate-keys kill-keys ledger wrong-filer; do
  e2e_artifact_step "$step" "$step.json" sha256 -- python3 -IB "$here/lib/m1_gate_epi1.py" "$step"
done
e2e_finish
