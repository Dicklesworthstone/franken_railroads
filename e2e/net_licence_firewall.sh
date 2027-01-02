#!/usr/bin/env bash
# BD-0041.1. The cargo child is an artifact producer, never a Cab command.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
e2e_plan --spec - <<'JSON'
{
  "bead":"BD-0041.1",
  "breakdown":{"setup":"Test admissions over the Mixed Week-0 NARN excerpts, native ODbL store and two private fixture databases. Exact D0 on this host. CI joins the two ISA observations."},
  "steps":[
    {"step":"baseline","kind":"artifact_step","required":true,"object":"baseline.json",
     "predicate":"child_exit == 0 && artifacts == 16 && tests == 7 && seed_changed == true"},
    {"step":"absent","kind":"artifact_step","required":true,"object":"absent.json",
     "predicate":"child_exit == 0 && equal == 16"},
    {"step":"perturbed","kind":"artifact_step","required":true,"object":"perturbed.json",
     "predicate":"child_exit == 0 && seeds == 20 && equal == 320"},
    {"step":"mutations","kind":"artifact_step","required":true,"object":"mutations.json",
     "predicate":"child_exit == 0 && copied == \"Killed\" && selected == \"Killed\" && seeds == 20"}
  ]
}
JSON

audit=(python3 -IB "$here/lib/net_licence.py")
# A remote cargo runner may already hold both test executables. Run the
# identical tests directly there to avoid acquiring the build lock twice.
if [[ -n "${FRR_NET_LICENCE_TEST:-}${FRR_NET_ATTESTATION_TEST:-}" ]]; then
    child=(--binaries "${FRR_NET_LICENCE_TEST:-}" "${FRR_NET_ATTESTATION_TEST:-}")
else
    child=(rch exec -- cargo test --locked --color never -p frr-cli-sa -p frr-net
           --test net_licence --test replay --no-fail-fast --)
fi
e2e_artifact_step baseline baseline.json sha256 -- "${audit[@]}" baseline "${child[@]}"
e2e_artifact_step absent absent.json sha256 -- "${audit[@]}" absent
e2e_artifact_step perturbed perturbed.json sha256 -- "${audit[@]}" perturbed
e2e_artifact_step mutations mutations.json sha256 -- "${audit[@]}" mutations
e2e_finish
