#!/usr/bin/env bash
# BD-0039. Measure the resolving fixture through the two admitted reads.
# Both runs retain the same source rows, synthetic allocations and ledger.
# These are test admissions only. The public Cab preview remains unadmitted.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
host="${FRR_NET_CARRIER_BIN:-$(dirname "$FRR_HARNESS_BIN")/examples/net_carrier_fixture}"
case "$host" in /*) ;; *) host="$PWD/$host" ;; esac
plant="${E2E_PLANT:-}"
omission=mx-omission
case "$plant" in
    ""|missing_country|raw_rows) ;; # reader interventions on private copies
    silent_omission) omission=coverage ;;
    *) echo "unknown net coverage plant" >&2; exit 4 ;;
esac
e2e_plan --spec - <<'JSON'
{
  "bead":"BD-0039",
  "breakdown":{"family":"KnownAnswer","setup":"StructuralOnly fixture admissions, 18 resolving NARN arcs and synthetic respondent allocations. No shared vintage, routing or deployment claim."},
  "steps":[
    {"step":"capture","kind":"cab_step","required":true,"expected_exit":0,"stateful":true,
     "predicate":"data.served == true && data.admitted == true && data.support == \"BoundReleaseSet\" && data.coverage_scope == \"All\" && read_scope == \"record\" && reality == \"no-claim\" && anchor_before == anchor_after && len(receipt_refs) == 2 && len(artifact_digest) == 71"},
    {"step":"countries","kind":"artifact_step","required":true,"object":"countries.json",
     "predicate":"child_exit == 0 && countries == 3 && arcs == 18 && bins == 30 && source_mm == 25047936"},
    {"step":"us_union","kind":"artifact_step","required":true,"object":"steps/capture/envelope.json",
     "predicate":"data.rows.US.verdict == \"Pass\" && data.rows.US.coverage.source_arc_mm == 24522211 && data.rows.US.coverage.covered_mm == data.rows.US.coverage.source_arc_mm && len(data.rows.US.coverage.uncovered) == 0"},
    {"step":"mexico","kind":"cab_step","required":true,"expected_exit":0,"stateful":true,
     "predicate":"data.coverage_scope == \"UsOnly\" && data.rows.MX.verdict == \"Fail\" && data.rows.MX.disposition.kind == \"Omitted\" && data.rows.MX.disposition.country == \"MX\" && data.rows.MX.disposition.fallback == \"UsOnly\" && data.rows.MX.coverage.covered_mm == 0 && data.rows.MX.narn_parity == \"Pass\" && anchor_before == anchor_after && len(receipt_refs) == 2 && reality == \"no-claim\""},
    {"step":"residuals","kind":"artifact_step","required":true,"object":"residuals.json",
     "predicate":"child_exit == 0 && groups == 3 && unavailable_mm == 439296 && gaps == 1"}
  ]
}
JSON
audit="$here/lib/net_bound_coverage.py"
cab=("$host" --robot net coverage --countries "US,CA,MX")
FRR_NET_CARRIER_CASE=coverage e2e_cab_step capture -- "${cab[@]}"
e2e_artifact_step countries countries.json sha256 -- python3 -IB "$audit" "$E2E_RUN_DIR" countries "$plant"
e2e_artifact_step us_union steps/capture/envelope.json sha256
FRR_NET_CARRIER_CASE="$omission" e2e_cab_step mexico -- "${cab[@]}"
e2e_artifact_step residuals residuals.json sha256 -- python3 -IB "$audit" "$E2E_RUN_DIR" residuals "$plant"
e2e_finish
