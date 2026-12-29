#!/usr/bin/env bash
# BD-0083. Run the exact Cargo integration binaries for xtask/gen_disclosures
# and frr-gen/draws. Pin both paths when more than one build is present.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
case "${E2E_PLANT:-}" in
  ""|average_of_means) ;;
  *) echo "unsupported disclosure/draw plant" >&2; exit 4 ;;
esac

# Artifact producers run from the new run directory.
for name in FRR_GEN_DISCLOSURES_BIN FRR_GEN_DRAWS_BIN CARGO_TARGET_DIR; do
  case "${!name:-}" in
    ""|/*) ;;
    *) export "$name=$PWD/${!name}" ;;
  esac
done
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
e2e_plan --spec - <<'JSON'
{
  "bead":"BD-0083",
  "breakdown":{"purpose":"discovery","disclosures":21,"draws":14,"obligations":4},
  "steps":[
    {"step":"disclosures","kind":"artifact_step","required":true,"object":"disclosures.json",
     "predicate":"child_exit == 0 && binary_exit == 0 && claim_type == \"disclosure\" && reality == \"no-claim\" && average_plant == false && len(errors) == 0 && cases == 21 && len(receipts) == 21 && len(case_sha256) == 64 && len(binary_sha256) == 64 && len(log_sha256) == 64",
     "record":["binary_exit","average_plant","cases","errors","case_file","case_sha256","receipts","log_sha256","binary_sha256"]},
    {"step":"draws","kind":"artifact_step","required":true,"object":"draws.json",
     "predicate":"child_exit == 0 && binary_exit == 0 && reality == \"no-claim\" && len(errors) == 0 && cases == 14 && len(receipts) == 14 && len(ledger) == 7 && len(case_sha256) == 64 && len(binary_sha256) == 64 && len(log_sha256) == 64",
     "record":["binary_exit","cases","errors","case_file","case_sha256","receipts","ledger","log_sha256","binary_sha256"]},
    {"step":"bundle","kind":"artifact_step","required":true,"object":"bundle.json",
     "predicate":"child_exit == 0 && len(errors) == 0 && len(groups) == 4 && len(groups.PO-GEN-3.cases) == 21 && len(groups.PO-GEN-4.cases) == 2 && len(groups.PO-GEN-5.cases) == 3 && len(groups.PO-GEN-6.cases) == 9 && len(closure.forbidden) == 0 && len(closure.blocked_controls) == 3",
     "record":["groups","closure","errors"]}
  ]
}
JSON
for step in disclosures draws bundle; do
  e2e_artifact_step "$step" "$step.json" sha256 -- python3 -IB "$here/lib/gen_disclosure_draws.py" "$step"
done
e2e_finish
