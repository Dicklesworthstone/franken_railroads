#!/usr/bin/env bash
# Regression checks for the eligibility decisions in the hosted runner.
# Use a fresh directory so a local operator's real filings cannot affect them.
set -euo pipefail
# shellcheck source=hosted.sh
source "$(dirname "$0")/hosted.sh"
scratch="$(mktemp -d "${RUNNER_TEMP:?}/hosted-test.XXXXXXXX")"
cd "$scratch"
export BUILD_SSD="$scratch" W0_SECOND_ROOT="$scratch/second"
unset W0_RETAINED_MANIFEST W0_ARCHIVE_MANIFEST W0_GATE_RECORD FRANKENSIM_CHECKOUT FRANKENSIM_XTASK_BIN
mkdir -p docs/delivery/gates .beads second
index=docs/delivery/_index.jsonl
printf '%s\n' '{"path":"docs/delivery/gates/other/entry.md"}' > "$index"
for name in week0_archive_verify week0_service_periods m0_tracker_modes m0_frankensim_spike w0_gate_ep724_archive; do
  [[ -n "$(hosted_local_input "$name")" ]] || { echo "missing prerequisite ignored for $name" >&2; exit 1; }
done
[[ -z "$(hosted_local_input gen_shortline_worlds)" ]]
[[ -z "$(hosted_local_input m0_fa_money_core_admission)" ]]
# Incomplete or corrupt inputs must reach the actual script and fail there.
touch second/week0_manifest.jsonl .beads/beads.db
export FRANKENSIM_CHECKOUT="$scratch/partial"
mkdir "$FRANKENSIM_CHECKOUT"
printf '%s\n' '{"path":"docs/delivery/gates/GATE-SRC-EP724-ARCHIVE/absent.md"}' >> "$index"
for name in week0_archive_verify week0_service_periods m0_tracker_modes m0_frankensim_spike w0_gate_ep724_archive; do
  [[ -z "$(hosted_local_input "$name")" ]] || { echo "masked incomplete input for $name" >&2; exit 1; }
done
hosted_unfiled GATE-SUITE-1 fa-money-core
mkdir docs/delivery/gates/GATE-SUITE-1
touch docs/delivery/gates/GATE-SUITE-1/unfinished-fa-money-core.md
if hosted_unfiled GATE-SUITE-1 fa-money-core; then
  echo "unindexed FA filing was ignored" >&2
  exit 1
fi
echo "Hosted prerequisites distinguish missing inputs from partial data and dangling records."
