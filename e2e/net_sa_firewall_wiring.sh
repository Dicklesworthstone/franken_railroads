#!/usr/bin/env bash
# BD-0037. Run on the build worker. The Cab binaries come from the clean
# check-deps capture. FRR_SA_STORE_TEST and FRR_SA_SURFACE_TEST select
# Cargo's compartment and firewall integration test executables.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
case "${E2E_PLANT:-}" in
    ""|accepted_edge|root_changed|taint_by_rows|export_symbol) ;;
    *) echo "unknown ShareAlike firewall plant" >&2; exit 4 ;;
esac
export FRR_XTASK_BIN="${FRR_XTASK_BIN:-$(dirname "$FRR_HARNESS_BIN")/xtask}"
e2e_plan --spec - <<'JSON'
{
 "bead":"BD-0037",
 "breakdown":{"family":"KnownAnswer","setup":"Isolated four-link fixture. Production closure checker and native database. No live release, export or admission."},
 "steps":[
  {"step":"clean","kind":"artifact_step","required":true,"object":"clean.json",
   "predicate":"child_exit == 0 && exit == 0 && violations == 0 && ineligible == 0 && isolated == true && provisioned == true"},
  {"step":"planted","kind":"artifact_step","required":true,"object":"planted.json",
   "predicate":"child_exit == 0 && exit == 3 && violations == 1 && ineligible == 0 && rule == \"ban/open-sharealike\" && linked == true"},
  {"step":"present","kind":"cab_step","required":true,"expected_exit":0,
   "predicate":"data.served == true && data.fixture == \"fixture:lic2-meso-v1\" && data.links == 4 && reality == \"no-claim\" && read_scope == \"record\" && len(artifact_digest) == 71"},
  {"step":"absent","kind":"cab_step","required":true,"expected_exit":0,
   "predicate":"data.served == true && data.fixture == \"fixture:lic2-meso-v1\" && data.links == 4 && reality == \"no-claim\" && read_scope == \"record\" && len(artifact_digest) == 71"},
  {"step":"unchanged","kind":"artifact_step","required":true,"object":"unchanged.json",
   "predicate":"child_exit == 0 && same == true && open == true && separated == true"},
  {"step":"bound","kind":"cab_step","required":true,"expected_exit":0,
   "predicate":"data.served == true && data.fixture == \"fixture:lic2-meso-v1\" && data.links == 4 && reality == \"no-claim\" && read_scope == \"record\" && len(artifact_digest) == 71"},
  {"step":"unused","kind":"artifact_step","required":true,"object":"unused.json",
   "predicate":"child_exit == 0 && share_alike == true && publishable_open == false && same_graph == true"},
  {"step":"surface","kind":"artifact_step","required":true,"object":"surface.json",
   "predicate":"child_exit == 0 && exit == 0 && len(symbols) > 0 && len(forbidden) == 0"}
 ]
}
JSON
audit=(python3 -IB "$here/lib/net_sa_firewall.py")
e2e_artifact_step clean clean.json sha256 -- "${audit[@]}" clean
e2e_artifact_step planted planted.json sha256 -- "${audit[@]}" planted
frr="$(cat "$E2E_RUN_DIR/open.bin")"
sa="$(cat "$E2E_RUN_DIR/bound.bin")"
request=(--robot net project --release fixture:lic2-meso-v1 --level meso --lane-ceiling)
export XDG_STATE_HOME="$E2E_RUN_DIR/present"
export FRR_SA_FIXTURE_ROOT="$XDG_STATE_HOME/frr"
e2e_cab_step present -- "$frr" "${request[@]}" open
export XDG_STATE_HOME="$E2E_RUN_DIR/absent"
export FRR_SA_FIXTURE_ROOT="$XDG_STATE_HOME/frr"
e2e_cab_step absent -- "$frr" "${request[@]}" open
e2e_artifact_step unchanged unchanged.json sha256 -- "${audit[@]}" unchanged
export XDG_STATE_HOME="$E2E_RUN_DIR/present"
export FRR_SA_FIXTURE_ROOT="$XDG_STATE_HOME/frr"
e2e_cab_step bound -- "$sa" "${request[@]}" share-alike
e2e_artifact_step unused unused.json sha256 -- "${audit[@]}" unused
e2e_artifact_step surface surface.json sha256 -- "${audit[@]}" surface
e2e_finish
