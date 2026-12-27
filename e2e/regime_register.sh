#!/usr/bin/env bash
# BD-0087.2. A pinned synthetic archive, no external legal findings.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"

bin="$(dirname "$FRR_HARNESS_BIN")"
frr="${FRR_BIN:-$bin/frr}"
probe="${FRR_REGIME_PROBE:-$bin/examples/regime_register}"
case "$frr" in /*) ;; *) frr="$PWD/$frr" ;; esac
case "$probe" in /*) ;; *) probe="$PWD/$probe" ;; esac
register="$E2E_REPO/fixtures/regime/register.json"
load_case=load
card=recorded
age_case=stale
# Vary only the input. The plan and expected outcomes stay fixed.
case "${E2E_PLANT:-}" in
    "") ;;
    missing_snapshot) load_case=omit ;;
    nonoperative_admitted) card=scenario ;;
    stale_admitted) age_case=boundary ;;
    *) echo "unknown regime plant" >&2; exit 4 ;;
esac

e2e_plan --spec - < <(printf '%s\n' '{
  "bead":"BD-0087.2",
  "breakdown":{"setup":"Synthetic register and local snapshot bytes"},
  "steps":[
    {"step":"load_register","kind":"artifact_step","required":true,"object":"register.json",
     "predicate":"child_exit == 0 && status == \"loaded\" && synthetic == true && removed == 0 && total == 3 && held == total && len(cut) == 64",
     "record":["total","held","removed","cut"]},
    {"step":"part_1144","kind":"cab_step","required":true,"expected_exit":0,
     "predicate":"data.synthetic == true && data.result.id == 1144 && data.result.status == \"InForce\" && data.result.actions[0].docket == \"STB EP 788\" && data.result.actions[0].kind == \"ProposedRepeal\" && len(data.result.actions[0].verification.snapshots) == 1"},
    {"step":"part_1145","kind":"cab_step","required":true,"expected_exit":0,
     "predicate":"data.synthetic == true && data.result.id == 1145 && data.result.status.Vacated.remand.Pending.docket == \"24-1811\""},
    {"step":"recorded_refused","kind":"cab_step","required":true,"expected_exit":3,"expected_refusal":"RC-258",
     "predicate":"refusal.code == \"RC-258\" && refusal.family == \"Evidence\" && effect.execution_authorized == false"},
    {"step":"scenario_branch","kind":"cab_step","required":true,"expected_exit":0,
     "predicate":"data.synthetic == true && data.result.branches[0].basis.Hypothetical.branch == \"scenario-restore-1145\" && data.result.branches[0].instruments[0] == 1145 && data.result.branches[0].weight.Estimated.numerator == 1 && data.result.branches[0].weight.Estimated.denominator == 4 && effect.execution_authorized == false"},
    {"step":"stale_refused","kind":"artifact_step","required":true,"object":"stale.json",
     "predicate":"child_exit == 0 && status == \"refused\" && age == 91 && code == 258 && exit == 3 && row == 1144 && len(missing) == 1 && missing[0] == \"verified_on\" && len(version) == 64 && len(proof) == 64",
     "record":["status","age","code","exit","row","missing","version","proof"]},
    {"step":"unresolved_snapshot","kind":"artifact_step","required":true,"object":"omitted.json",
     "predicate":"child_exit == 0 && status == \"unresolved_source\" && removed == 1 && row == 788 && expected_row == row && missing_digest == expected_digest && len(missing_digest) == 64",
     "record":["removed","row","missing_digest"]}
  ]
}')
e2e_artifact_step load_register register.json sha256 -- \
    "$probe" "$register" "$load_case" "$E2E_RUN_DIR/register.json"
e2e_cab_step part_1144 -- "$frr" --robot regime show --register "$register" --row 1144
e2e_cab_step part_1145 -- "$frr" --robot regime show --register "$register" --row 1145
e2e_cab_step recorded_refused -- "$frr" --robot regime branch --register "$register" --card "$card"
e2e_cab_step scenario_branch -- "$frr" --robot regime branch --register "$register" --card scenario
e2e_artifact_step stale_refused stale.json sha256 -- \
    "$probe" "$register" "$age_case" "$E2E_RUN_DIR/stale.json"
e2e_artifact_step unresolved_snapshot omitted.json sha256 -- \
    "$probe" "$register" omit "$E2E_RUN_DIR/omitted.json"
e2e_finish
