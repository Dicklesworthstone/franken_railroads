#!/usr/bin/env bash
# BD-0046.1. FRR_RT2_BIN is the frr-runtime native-store libtest from this
# build. The writer and parent use that same executable. FRR_BENCH_BIN must
# have native-store enabled. The runner owns launch failures and digests.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

case "${E2E_PLANT:-}" in
  ""|missing|writer_missing|skip) ;;
  *) echo "unknown store crash plant" >&2; exit 3 ;;
esac
absolute_path() {
  case "$1" in /*) printf '%s' "$1" ;; *) printf '%s/%s' "$PWD" "$1" ;; esac
}
WRITER="$(absolute_path "${FRR_RT2_BIN:-missing-FRR_RT2_BIN}")"
BENCH="$(absolute_path "${FRR_BENCH_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/frr-bench}")"
if [[ "${E2E_PLANT:-}" == writer_missing ]]; then
  WRITER="$E2E_RUN_DIR/unavailable-writer"
fi

e2e_plan --spec - <<'JSON'
{
  "bead":"BD-0046.1",
  "steps":[
    {"step":"object_staging","kind":"artifact_step","stateful":true,"required":true,"object":"object_staging.json","predicate":"child_exit == 0 && cut == \"object_staging\" && signal == 9 && verified == true && prefix_verified == true && disposition_verified == true && anchor_after == expected && anchor_before == anchor_after","record":["anchor_before","anchor_after","pid","seed","signal"]},
    {"step":"persistence","kind":"artifact_step","stateful":true,"required":true,"object":"persistence.json","predicate":"child_exit == 0 && cut == \"persistence\" && signal == 9 && verified == true && prefix_verified == true && disposition_verified == true && anchor_after == expected && anchor_before == anchor_after","record":["anchor_before","anchor_after","pid","seed","signal"]},
    {"step":"fence_check","kind":"artifact_step","stateful":true,"required":true,"object":"fence_check.json","predicate":"child_exit == 0 && cut == \"fence_check\" && signal == 9 && verified == true && prefix_verified == true && disposition_verified == true && anchor_after == expected && anchor_before == anchor_after","record":["anchor_before","anchor_after","pid","seed","signal"]},
    {"step":"metadata_commit","kind":"artifact_step","stateful":true,"required":true,"object":"metadata_commit.json","predicate":"child_exit == 0 && cut == \"metadata_commit\" && signal == 9 && verified == true && prefix_verified == true && disposition_verified == true && anchor_after == expected && anchor_before == anchor_after","record":["anchor_before","anchor_after","pid","seed","signal"]},
    {"step":"acknowledgement","kind":"artifact_step","stateful":true,"required":true,"object":"acknowledgement.json","predicate":"child_exit == 0 && cut == \"acknowledgement\" && signal == 9 && verified == true && prefix_verified == true && disposition_verified == true && anchor_after == expected && anchor_before != anchor_after","record":["anchor_before","anchor_after","pid","seed","signal"]},
    {"step":"durability_cost","kind":"artifact_step","required":true,"object":"cost/receipt.json","predicate":"child_exit == 0 && schema == \"frr.bench.durability/1\" && len(classes) == 3 && host.load_milli >= 0 && host.scheduled_cores > 0","record":["declared_allocation","host_contended"]}
  ]
}
JSON

for cut in object_staging persistence fence_check metadata_commit acknowledgement; do
  plant=""
  if [[ "$cut" == acknowledgement ]]; then
    case "${E2E_PLANT:-}" in
      missing) plant=missing ;;
      skip) continue ;; # finish must count this required cut as unexecuted
    esac
  fi
  FRR_RT2_OUTPUT="$cut.json" FRR_RT2_PLANT="$plant" \
    e2e_artifact_step "$cut" "$cut.json" sha256 -- "$WRITER" --exact \
      "native_store::rt2::process::native_process_kill_$cut" --test-threads=1 --nocapture
done

# The digest covers the actual cost receipt. The producer must also
# independently validate the receipt or the predicate rejects child_exit.
cost_producer="$(cat <<'PRODUCER'
set -euo pipefail
"$1" run --workload native-durability --allocation "$2" --out cost
"$1" validate cost/receipt.json > cost/validation.json
PRODUCER
)"
e2e_artifact_step durability_cost cost/receipt.json sha256 -- \
  bash -c "$cost_producer" cost "$BENCH" "${BENCH_ALLOCATION:-unpinned}"
e2e_finish
