#!/usr/bin/env bash
# BD-0086. FRR_MICRO_PEER is the directory from the AArch64 peer job.
# FRR_MICRO_PEER_SHA256 is its separately returned peer.json hash.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
xtask="${XTASK_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/xtask}"
case "$xtask" in /*) ;; *) xtask="$PWD/$xtask" ;; esac

e2e_plan --spec - <<'JSON'
{
  "bead":"BD-0086",
  "breakdown":{"family":"Generated","setup":"Shortline-1, synthetic cards, T2a D2. No calibration claim."},
  "steps":[
    {"step":"baseline","kind":"artifact_step","required":true,"object":"baseline.json",
     "predicate":"child_exit == 0 && verdict == \"passed\" && len(cases) == 20 && len(failures) == 0 && activations == 0"},
    {"step":"grade","kind":"artifact_step","required":true,"object":"grade.json",
     "predicate":"child_exit == 0 && verdict == \"killed\" && mutation == \"mut-grade-sign-flipped\" && activations > 0 && len(failures) == 2"},
    {"step":"nearest","kind":"artifact_step","required":true,"object":"nearest.json",
     "predicate":"child_exit == 0 && verdict == \"killed\" && mutation == \"mut-nearest-rounding-on-bounds\" && activations > 0 && len(failures) == 1"},
    {"step":"expected","kind":"artifact_step","required":true,"object":"expected.json",
     "predicate":"child_exit == 0 && verdict == \"killed\" && mutation == \"mut-expected-arrival-substitution\" && activations > 0 && len(failures) == 1"},
    {"step":"grant","kind":"artifact_step","required":true,"object":"grant.json",
     "predicate":"child_exit == 0 && verdict == \"killed\" && mutation == \"mut-grant-as-origin\" && activations > 0 && len(failures) == 1"},
    {"step":"release","kind":"artifact_step","required":true,"object":"release.json",
     "predicate":"child_exit == 0 && verdict == \"killed\" && mutation == \"mut-release-at-predicted-clearance\" && activations > 0 && len(failures) == 1"},
    {"step":"travel","kind":"artifact_step","required":true,"object":"travel.json",
     "predicate":"child_exit == 0 && verdict == \"killed\" && mutation == \"mut-travel-row-as-rating\" && activations > 0 && len(failures) == 2"},
    {"step":"restore","kind":"artifact_step","required":true,"object":"restore.json",
     "predicate":"child_exit == 0 && bytes > 0 && len(table) == 64 && len(warm) == 64 && warm == cold"},
    {"step":"repeat","kind":"artifact_step","required":true,"object":"repeat.json",
     "predicate":"child_exit == 0 && filed_matches == true && len(linux.runs) == 3 && len(macos.runs) == 3 && len(macos.output_digest) == 64 && linux.revision == macos.revision && len(peer_sha256) == 64"}
  ]
}
JSON

for step in baseline grade nearest expected grant release travel restore repeat; do
    e2e_artifact_step "$step" "$step.json" sha256 -- \
        python3 -IB "$here/lib/micro_table_proofs.py" "$step" "$E2E_RUN_DIR" "$xtask"
done
e2e_finish
