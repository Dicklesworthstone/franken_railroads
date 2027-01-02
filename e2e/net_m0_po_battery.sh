#!/usr/bin/env bash
# BD-0041. A reference host supplies the other ISA's net_licence baseline
# through FRR_NET_M0_PEER. Single-machine replay cannot satisfy PO-NET-2.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
case "${FRR_NET_M0_PEER:-}" in
    ""|/*) ;;
    *) export FRR_NET_M0_PEER="$PWD/$FRR_NET_M0_PEER" ;;
esac

e2e_plan --spec - <<'JSON'
{
  "bead":"BD-0041",
  "breakdown":{"setup":"Six groups of Cargo tests with fixture inputs, two ISA baselines, exact named mutations and separate release prerequisites. Test receipts alone do not file gates."},
  "steps":[
    {"step":"licence","kind":"artifact_step","required":true,"object":"licence.json",
     "predicate":"child_exit == 0 && passed == 9 && killed == 2"},
    {"step":"carrier","kind":"artifact_step","required":true,"object":"carrier.json",
     "predicate":"child_exit == 0 && passed == 14 && killed == 7"},
    {"step":"replay","kind":"artifact_step","required":true,"object":"replay.json",
     "predicate":"child_exit == 0 && passed == 17 && killed == 5"},
    {"step":"valid_time","kind":"artifact_step","required":true,"object":"valid_time.json",
     "predicate":"child_exit == 0 && passed == 14 && killed == 4"},
    {"step":"rights","kind":"artifact_step","required":true,"object":"rights.json",
     "predicate":"child_exit == 0 && passed == 28 && killed == 8"},
    {"step":"linkage","kind":"artifact_step","required":true,"object":"linkage.json",
     "predicate":"child_exit == 0 && passed == 5 && killed == 2"},
    {"step":"bundle","kind":"artifact_step","required":true,"object":"bundle.json",
     "predicate":"child_exit == 0 && count == 12"}
  ]
}
JSON

for step in licence carrier replay valid_time rights linkage bundle; do
    e2e_artifact_step "$step" "$step.json" sha256 -- python3 -IB "$here/lib/net_m0.py" "$step"
done
e2e_finish
