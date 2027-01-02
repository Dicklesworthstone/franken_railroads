#!/usr/bin/env bash
# BD-0034. Exercise the actual dependency audit and rebuild from a private
# snapshot store. Only reports and digests go in the uploaded run directory.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
driver=(python3 -IB "$here/lib/fetch_split.py")
# The runner preserves the Cab argv. Enter a fresh sandbox for every exec.
if [[ "${1:-}" == --robot ]]; then
  exec "${driver[@]}" "$@"
fi
[[ $# == 0 ]] || exit 4
case "${E2E_PLANT:-}" in ""|fetch_dep) ;; *) exit 4 ;; esac
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"

bin="$(dirname "$FRR_HARNESS_BIN")"
xtask="${XTASK_BIN:-$bin/xtask}"
FRR_REBUILD_BIN="${FRR_BIN:-$bin/frr}"
case "$xtask" in /*) ;; *) xtask="$PWD/$xtask" ;; esac
case "$FRR_REBUILD_BIN" in /*) ;; *) FRR_REBUILD_BIN="$PWD/$FRR_REBUILD_BIN" ;; esac
export FRR_REBUILD_BIN

spec="$("${driver[@]}" plan)"
e2e_plan --spec - <<<"$spec"
e2e_artifact_step audit.closure audit.json sha256 -- "${driver[@]}" audit "$xtask"

scratch="$(mktemp -d "${BUILD_SSD:-${TMPDIR:-/tmp}}/frr-split.XXXXXXXX")"
export FRR_REBUILD_ROOT="$scratch/rebuild"
e2e_artifact_step sandbox.dns_fails dns_probe.json sha256 -- "${driver[@]}" setup
rebuild() {
  export FRR_REBUILD_STEP="$1"
  shift
  e2e_cab_step "$FRR_REBUILD_STEP" -- "$here/fetch_interpret_split.sh" \
    --robot src interpret --rebuild --offline --scope "$@"
}
rebuild rebuild.golden golden
rebuild rebuild.roadbed_s1_iowa roadbed-s1 --region IA

# A generic M0 refusal cannot prove either control. Until both CV-6 rows
# exist leave the required steps unexecuted and let the runner report unmet.
if "${driver[@]}" controls; then
  rebuild refusal.live_fetch golden
  rebuild refusal.second_registry golden
  e2e_artifact_step artifact.po_src_5_receipt po_src_5.json sha256 -- "${driver[@]}" receipt
elif [[ $? != 2 ]]; then
  exit 3
fi
e2e_finish
