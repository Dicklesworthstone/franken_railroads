#!/usr/bin/env bash
# BD-0330. Exercise a filed record, or an explicitly supplied test ledger.
# The evaluator can write decisions only inside the run directory.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
case "${E2E_PLANT:-}" in
  ""|launcher_skips_seal) ;;
  *) echo "unknown generated seal plant" >&2; exit 4 ;;
esac
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
export XTASK_BIN="${XTASK_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/xtask}"
export FRR_GEN_SEAL_REPO="${FRR_GEN_SEAL_REPO:-$E2E_REPO}"
for name in XTASK_BIN FRR_GEN_SEAL_REPO; do
  case "${!name}" in
    /*) ;;
    *) export "$name=$PWD/${!name}" ;;
  esac
done

e2e_plan --spec - <<'JSON'
{
  "bead":"BD-0330",
  "breakdown":{"family":"Generated","scope":"M1","reality":"no-claim"},
  "steps":[
    {"step":"receipt","kind":"artifact_step","required":true,"object":"receipt.json",
     "predicate":"child_exit == 0 && reality == \"no-claim\" && current == true && owner == true && replayed == true && len(cards) == 3 && len(evidence) == 5",
     "record":["path","sha256","current","owner","replayed","cards","evidence","error"]},
    {"step":"admitted","kind":"artifact_step","required":true,"object":"admitted.json",
     "predicate":"child_exit == 0 && admitted == true && refused == false && exit == 0 && same_receipt == true",
     "record":["world","admitted","refused","exit","same_receipt","error"]},
    {"step":"withdrawn","kind":"artifact_step","required":true,"object":"withdrawn.json",
     "predicate":"child_exit == 0 && admitted == false && refused == true && refusal_code == 860 && exit == 3",
     "record":["world","admitted","refused","observed_code","exit","stale","error"]},
    {"step":"narn","kind":"artifact_step","required":true,"object":"narn.json",
     "predicate":"child_exit == 0 && world == \"NarnInference\" && refused == true && admitted == false && refusal_code == 860 && exit == 3",
     "record":["world","admitted","refused","observed_code","exit","error"]},
    {"step":"key_file","kind":"artifact_step","required":true,"object":"key_file.json",
     "predicate":"child_exit == 0 && active == true && filer == \"BD-0330\" && kind == \"Integrity\"",
     "record":["path","sha256","active","filer","kind","error"]},
    {"step":"ledger_check","kind":"artifact_step","required":true,"object":"ledger_check.json",
     "predicate":"child_exit == 0 && violations == 0 && records > 0 && exit == 0",
     "record":["violations","records","receipts","exit","error"]},
    {"step":"gate_eval","kind":"artifact_step","required":true,"object":"gate_eval.json",
     "predicate":"child_exit == 0 && selected_exactly == true && met == true && consumers > 0",
     "record":["selected_exactly","selected","met","consumers","uses","error"]}
  ]
}
JSON
for step in receipt admitted withdrawn narn key_file ledger_check gate_eval; do
  e2e_artifact_step "$step" "$step.json" sha256 -- python3 -IB "$here/lib/gen_seal_generated.py" "$step"
done
e2e_finish
