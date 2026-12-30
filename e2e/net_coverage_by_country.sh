#!/usr/bin/env bash
# BD-0039. Check the Cab's captured-support diagnostics. The two pinned
# excerpts have no admitted joint release or parity projection. The MX
# omission is a synthetic allocation fixture. Neither is M0 gate evidence.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
frr="${FRR_BIN:-$(dirname "$FRR_HARNESS_BIN")/frr}"
case "$frr" in /*) ;; *) frr="$PWD/$frr" ;; esac
countries=US,CA,MX
omission=fixture:mx-omission
case "${E2E_PLANT:-}" in
    "") ;;
    missing_country) countries=US,MX ;;
    silent_omission) omission=US,CA,MX ;;
    raw_rows) ;; # reader negative on a private copy of the omission envelope
    *) echo "unknown net coverage plant" >&2; exit 4 ;;
esac
e2e_plan --spec - <<'JSON'
{
  "bead":"BD-0039",
  "breakdown":{"family":"KnownAnswer","setup":"Unadmitted NARN excerpts and explicit MX omission fixture. No record, parity or qualification claim."},
  "steps":[
    {"step":"capture","kind":"cab_step","required":true,"expected_exit":0,
     "predicate":"data.served == true && data.synthetic == false && data.admitted == false && reality == \"no-claim\" && len(artifact_digest) == 71"},
    {"step":"countries","kind":"artifact_step","required":true,"object":"countries.json",
     "predicate":"child_exit == 0 && countries == 3 && arcs == 20 && bins == 30"},
    {"step":"us_union","kind":"artifact_step","required":true,"object":"steps/capture/envelope.json",
     "predicate":"data.rows.US.verdict == \"Pass\" && data.rows.US.coverage.source_arc_mm == 24577403 && data.rows.US.coverage.covered_mm == data.rows.US.coverage.source_arc_mm && len(data.rows.US.coverage.uncovered) == 0"},
    {"step":"mexico","kind":"cab_step","required":true,"expected_exit":0,
     "predicate":"data.synthetic == true && data.fixture == \"fixture:mx-omission\" && data.coverage_scope == \"UsOnly\" && data.rows.MX.verdict == \"Fail\" && data.rows.MX.disposition.kind == \"Omitted\" && data.rows.MX.disposition.country == \"MX\" && data.rows.MX.disposition.fallback == \"UsOnly\" && data.rows.MX.coverage.covered_mm == 0 && reality == \"no-claim\""},
    {"step":"residuals","kind":"artifact_step","required":true,"object":"residuals.json",
     "predicate":"child_exit == 0 && groups == 3 && unavailable_mm == 439296 && gaps == 1"}
  ]
}
JSON
audit="$here/lib/net_coverage_by_country.py"
e2e_cab_step capture -- "$frr" --robot net coverage --countries "$countries"
e2e_artifact_step countries countries.json sha256 -- python3 -IB "$audit" "$E2E_RUN_DIR" countries
e2e_artifact_step us_union steps/capture/envelope.json sha256
e2e_cab_step mexico -- "$frr" --robot net coverage --countries "$omission"
e2e_artifact_step residuals residuals.json sha256 -- python3 -IB "$audit" "$E2E_RUN_DIR" residuals "${E2E_PLANT:-}"
e2e_finish
