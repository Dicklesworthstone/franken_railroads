#!/usr/bin/env bash
# BD-0032.1. Steps 1 and 37 exercise registered synthetic bytes.
# Source adapters add their cases between these two as they land:
# BD-0032.2 steps 2 and 3 interpret the committed NARN lines and nodes excerpts,
# BD-0032.3.1 step 6 interprets the committed EP 724 carrier workbook,
# BD-0032.3.2 step 7 the committed STB portal excerpt,
# BD-0032.3.3 steps 8-16 the committed AgTransport excerpts,
# BD-0032.4 steps 17-19 the original STB R-1, the isolated publisher
# known answer and the Form 55 reporting-system excerpt, and
# BD-0032.5.1 steps 20 and 21 the committed current and history Form 71
# excerpts.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
frr="${FRR_BIN:-$(dirname "$FRR_HARNESS_BIN")/frr}"
case "$frr" in /*) ;; *) frr="$PWD/$frr" ;; esac
base="$E2E_REPO/fixtures/ingest/SRC-US-066/0.1"
pins="$base/snapshots.json"
read_pin() {
    python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1], encoding="utf-8"))[sys.argv[2]]["snapshot"])' "$pins" "$1"
}
input="$(read_pin input)"
malformed="$(read_pin malformed)"
root="$(cat "$base/expected.digest")"
repair=none
case "${E2E_PLANT:-}" in
    "") ;;
    wrong_root) root="$(printf '%064d' 0)" ;;
    accepted_malformed) malformed="$input" ;;
    wrong_repair) repair=repair_available ;;
    *) echo "unknown ingest plant" >&2; exit 4 ;;
esac
# Only fixed-format content digests may enter the JSON plan.
for hash in "$input" "$malformed" "$root"; do
    [[ "$hash" =~ ^[0-9a-f]{64}$ ]] || { echo "invalid fixture pin" >&2; exit 3; }
done
# Each excerpt step: its name (also the parser id), source and schema directory.
# The step reads the excerpt's pinned snapshot and golden digest.
excerpts=("narn.lines SRC-NA-001 1.0" "narn.nodes SRC-NA-002 1.0"
  "ep724.legacy SRC-US-041 2.0" "ep724.portal SRC-US-042 1.0")
for src in SRC-US-043 SRC-US-044 SRC-US-045 SRC-US-046 SRC-US-047 SRC-US-048 SRC-US-049 SRC-US-050 SRC-US-051; do
    excerpts+=("agtransport.$src $src 1.0")
done
excerpts+=("r1.700_702.stb SRC-US-032 1.0" "r1.700_702.bnsf_known_answer SRC-US-094 1.0"
  "form55 SRC-US-028 1.0" "form71.current SRC-US-021 1.0" "form71.history SRC-US-022 1.0")
excerpt_snaps=()
excerpt_steps=""
for entry in "${excerpts[@]}"; do
    read -r step src schema <<< "$entry"
    major="${schema%%.*}"
    minor="${schema#*.}"
    dir="$E2E_REPO/fixtures/ingest/$src/$schema"
    snap="$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1], encoding="utf-8"))["input"]["snapshot"])' "$dir/snapshots.json")"
    digest="$(cat "$dir/expected.digest")"
    for hash in "$snap" "$digest"; do
        [[ "$hash" =~ ^[0-9a-f]{64}$ ]] || { echo "invalid excerpt pin" >&2; exit 3; }
    done
    excerpt_snaps+=("$snap")
    scope=""
    if [[ "$src" == "SRC-US-094" ]]; then
        scope=" && data.quarantined_test_only == true"
    fi
    excerpt_steps+=',
    {"step":"'"$step"'","kind":"cab_step","required":true,"expected_exit":0,
     "predicate":"data.synthetic == false'"$scope"' && data.admitted == false && data.interpretation.snapshot == \"'"$snap"'\" && data.interpretation.schema.source == \"'"$src"'\" && data.interpretation.schema.major == '"$major"' && data.interpretation.schema.minor == '"$minor"' && len(data.interpretation.parser) == 64 && data.interpretation.canonical == \"'"$digest"'\""}'
done
# Stream to the reader. A pre-exec here-document can fill a small macOS pipe.
e2e_plan --spec - < <(printf '%s\n' '{
  "bead":"BD-0032.1",
  "breakdown":{"setup":"Synthetic freight, NARN, EP 724, AgTransport, STB R-1, the quarantined BNSF known answer, Form 55 and both Form 71 layouts. All are fixtures without source admission."},
  "steps":[
    {"step":"framework.fixture_parser","kind":"cab_step","required":true,"expected_exit":0,
     "predicate":"data.synthetic == true && data.admitted == false && data.interpretation.snapshot == \"'"$input"'\" && data.interpretation.schema.source == \"SRC-US-066\" && data.interpretation.schema.major == 0 && data.interpretation.schema.minor == 1 && len(data.interpretation.parser) == 64 && data.interpretation.canonical == \"'"$root"'\" && len(data.interpretation_id) == 64"}'"$excerpt_steps"',
    {"step":"refusal.malformed_snapshot","kind":"cab_step","required":true,"expected_exit":3,"expected_refusal":"RC-275",
     "predicate":"refusal.family == \"Evidence\" && refusal.retry.kind == \"never\" && refusal.repair == \"'"$repair"'\" && len(next_actions) == 0 && data.parse_refusal.code == \"RC-275\" && data.parse_refusal.row == 2 && data.parse_refusal.detail == \"usd: unit conversion overflow or forbidden rounding\""}
  ]
}')
e2e_cab_step framework.fixture_parser -- "$frr" --robot src interpret --snapshot "$input" --parser fixture.freight.v1
for i in "${!excerpts[@]}"; do
    step="${excerpts[$i]%% *}"
    e2e_cab_step "$step" -- "$frr" --robot src interpret --snapshot "${excerpt_snaps[$i]}" --parser "$step"
done
e2e_cab_step refusal.malformed_snapshot -- "$frr" --robot src interpret --snapshot "$malformed" --parser fixture.freight.v1
e2e_finish
