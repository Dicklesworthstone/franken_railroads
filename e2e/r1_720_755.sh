#!/usr/bin/env bash
# BD-0290.3. Compare only the public workbook. Independently rebuild the
# publisher's two schedules in a private store behind the E-SRC sandbox.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
driver=(python3 -IB "$here/lib/r1_720_755.py")
split=(python3 -IB "$here/lib/fetch_split.py")
if [[ "${1:-}" == --robot ]]; then
  exec "${split[@]}" "$@"
fi
[[ $# == 0 ]] || exit 4
case "${E2E_PLANT:-}" in ""|shortcut_operand_registered) ;; *) exit 4 ;; esac
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"

bin="$(dirname "$FRR_HARNESS_BIN")"
cab="${FRR_BIN:-$bin/frr}"
shortcut="${FRR_R1_SHORTCUT_BIN:-$bin/examples/r1_shortcut}"
case "$cab" in /*) ;; *) cab="$PWD/$cab" ;; esac
case "$shortcut" in /*) ;; *) shortcut="$PWD/$shortcut" ;; esac
spec="$("${driver[@]}" plan)"
e2e_plan --spec - <<<"$spec"
selectors="$("${driver[@]}" selectors)"
while read -r step snapshot parser; do
  e2e_cab_step "$step" -- "$cab" --robot src interpret --snapshot "$snapshot" --parser "$parser"
done <<<"$selectors"
e2e_cab_step compare.no_witness -- "$cab" --robot src compare --operands 720AD,755L104

# The control is a separate Cab deployment reading the scratch registry.
# The regular binary has no switch to install the displayed total.
registered=0
if [[ -n "${E2E_PLANT:-}" ]]; then
  "${driver[@]}" plant
  e2e_cab_step refusal.displayed_total_shortcut -- "$shortcut" --robot src compare --operands 720TOTAL,755L104
elif "${driver[@]}" registered; then
  registered=1
  e2e_cab_step refusal.displayed_total_shortcut -- "$cab" --robot src compare --operands 720TOTAL,755L104
elif [[ $? != 2 ]]; then
  exit 3
fi

scratch="$(mktemp -d "${BUILD_SSD:-${TMPDIR:-/tmp}}/frr-r1.XXXXXXXX")"
export FRR_REBUILD_BIN="$cab" FRR_REBUILD_STEP=rebuild.offline_720_755
export FRR_REBUILD_ROOT="$scratch/rebuild"
"${split[@]}" stage-r1 "$FRR_REBUILD_ROOT"
e2e_cab_step "$FRR_REBUILD_STEP" -- "$here/r1_720_755.sh" \
  --robot src interpret --rebuild --offline --scope r1-720-755
"${driver[@]}" check-redirect || exit 3
if [[ $registered == 1 ]]; then
  e2e_artifact_step artifact.known_answers known_answers.json sha256 -- "${driver[@]}" receipt
fi
e2e_finish
