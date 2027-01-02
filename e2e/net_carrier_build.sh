#!/usr/bin/env bash
# BD-0036. Offline deployment of the production Cab over two test-only
# admissions. The standalone binary cannot install these grants.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
plant="${E2E_PLANT:-}"
principal=share-alike
dated=""
extra=()
warm=()
case "$plant" in
    ""|wrong_member|drop_coherence|coverage_sum|move_anchor) ;;
    parity_bytes) extra=(--level meso) ;;
    lane_widening) principal="" ;;
    warm_page) warm=(--limit 1) ;;
    independent_turn) dated=charted ;;
    no_turn_evidence) dated=no-claim ;;
    *) echo "unknown carrier plant" >&2; exit 4 ;;
esac
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
host="${FRR_NET_CARRIER_BIN:-$(dirname "$FRR_HARNESS_BIN")/examples/net_carrier_fixture}"
case "$host" in /*) ;; *) host="$PWD/$host" ;; esac
audit=(python3 -IB "$here/lib/net_carrier_build.py")
snapshot="$("${audit[@]}" snapshot)"
spec="$("${audit[@]}" plan)"
e2e_plan --spec - <<<"$spec"
unset FRR_NET_CARRIER_CASE
cab=("$host" --robot net project)
record=("${cab[@]}" --level meso --mode record --lane-ceiling open)
e2e_artifact_step manifest manifest.json sha256 -- "${audit[@]}" manifest "$plant" "$host"
e2e_cab_step record -- "${record[@]}"
e2e_artifact_step coverage coverage.json sha256 -- "${audit[@]}" coverage "$plant"
e2e_cab_step parity -- "${cab[@]}" --mode narn-parity --release "$snapshot" ${extra[@]+"${extra[@]}"}
FRR_NET_CARRIER_CASE="$principal" e2e_cab_step ceiling -- "${cab[@]}" --level meso --lane-ceiling open
FRR_NET_CARRIER_CASE=warm e2e_cab_step warm -- "${record[@]}" ${warm[@]+"${warm[@]}"}
FRR_NET_CARRIER_CASE="$dated" e2e_cab_step dated -- "${cab[@]}" --view dated-traversal --as-of 2026-01-02
e2e_finish
