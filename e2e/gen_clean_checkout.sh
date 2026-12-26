#!/usr/bin/env bash
# BD-0328. In the workspace printed by `python3 e2e/lib/gen_clean_checkout.py export`,
# build xtask and frr-harness with --locked, then run this script there.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
driver="$here/lib/gen_clean_checkout.py"
case "${E2E_PLANT:-}" in
  ""|requires_snapshot|pass_ingest|pass_net|unrefused_claim) ;;
  *) echo "unsupported clean checkout plant" >&2; exit 4 ;;
esac
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
XTASK_BIN="${XTASK_BIN:-$(dirname "$FRR_HARNESS_BIN")/xtask}"
case "$XTASK_BIN" in /*) ;; *) XTASK_BIN="$PWD/$XTASK_BIN" ;; esac
export XTASK_BIN CARGO_NET_OFFLINE=true
# Keep the reader live while feeding the plan. Under pipe pressure on
# macOS Bash can block writing a large here-document before exec.
e2e_plan --spec - < <(printf '%s\n' '{
  "bead":"BD-0328",
  "breakdown":{"seed":42,"family":"Generated","setup":"Check the clean source and plant two imports in independent copies in no_adapters."},
  "steps":[
    {"step":"no_adapters","kind":"artifact_step","required":true,"object":"no_adapters.json",
     "predicate":"child_exit == 0 && synthetic == true && clean == true && len(present) == 0 && imports_checked == true && len(findings) == 0",
     "record":["checked","present","imports_checked","findings","report_sha256"]},
    {"step":"build_mini","kind":"artifact_step","required":true,"object":"build_mini.json",
     "predicate":"child_exit == 0 && synthetic == true && valid == true && card == \"gen:shortline-mini/v1\" && lineage.kind == \"Generated\" && len(world) == 64 && tables == 19",
     "record":["card","lineage","world","tables","failures","report_sha256"]},
    {"step":"build_shortline","kind":"artifact_step","required":true,"object":"build_shortline.json",
     "predicate":"child_exit == 0 && synthetic == true && valid == true && card == \"gen:shortline/v1\" && lineage.kind == \"Generated\" && len(world) == 64 && tables == 19",
     "record":["card","lineage","world","tables","failures","report_sha256"]},
    {"step":"plant_ingest_import","kind":"artifact_step","required":true,"object":"plant_ingest_import.json",
     "predicate":"child_exit == 3 && synthetic == true && imports_checked == true && edge == true && target == \"frr-ingest\" && len(findings) == 1",
     "record":["target","findings","report_sha256"]},
    {"step":"plant_net_import","kind":"artifact_step","required":true,"object":"plant_net_import.json",
     "predicate":"child_exit == 3 && synthetic == true && imports_checked == true && edge == true && target == \"frr-net\" && len(findings) == 1",
     "record":["target","findings","report_sha256"]},
    {"step":"public_claim_refused","kind":"artifact_step","required":true,"object":"public_claim_refused.json",
     "predicate":"child_exit == 1 && synthetic == true && valid == true && refusal.reason == \"missing_adapter_receipt\" && refusal.claim == \"public-network\" && len(claims) == 0",
     "record":["world","refusal","claims","report_sha256"]},
    {"step":"closure_rule_34","kind":"artifact_step","required":true,"object":"closure_rule_34.json",
     "predicate":"child_exit == 0 && synthetic == true && checked == true && forbidden_found == 0 && closure == 103",
     "record":["entries","closure","forbidden_found","report_sha256"]}
  ]
}')
copies="$(python3 -I "$driver" fresh)"
for step in no_adapters build_mini build_shortline plant_ingest_import plant_net_import public_claim_refused closure_rule_34; do
  e2e_artifact_step "$step" "$step.json" sha256 -- python3 -I "$driver" "$step" "$copies"
done
e2e_finish
