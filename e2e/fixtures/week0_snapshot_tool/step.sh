#!/usr/bin/env bash
# BD-0007.2 e2e step bodies for e2e/week0_snapshot_tool.sh. Each step runs
# frr-archive as a plain child process (CV-8). A tool's exit status is kept in
# its report, never used to stop the step, and every step always writes its
# object in the run directory, so the declared predicate does the judging.
set -uo pipefail
: "${BIN:?}" "${WORK:?}" "${FIXTURE_INV:?}" "${COMMITTED_INV:?}" "${HELPER:?}" "${SECOND:?}"
PRIMARY="$WORK/primary"
MANIFEST="$PRIMARY/week0_manifest.jsonl"
H() { python3 -I "$HELPER" "$@"; }
CAPTURE=(capture "$FIXTURE_INV" --out "$PRIMARY" --second-copy "$SECOND" --delay-ms 0)

case "$1" in
  dry_run_rows)
    "$BIN" inventory verify "$COMMITTED_INV" > "$WORK/dry_inventory.json"
    "$BIN" capture "$COMMITTED_INV" --dry-run --out "$WORK/dry" --report "$WORK/dry_capture.json"
    "$BIN" manifest verify "$WORK/dry/week0_manifest.jsonl" --report "$WORK/dry_verify.json"
    H merge dry_run_rows.json inventory="$WORK/dry_inventory.json" \
      capture="$WORK/dry_capture.json" verify="$WORK/dry_verify.json"
    ;;
  fixture_capture)
    "$BIN" "${CAPTURE[@]}" --target fx-a --target fx-b --target fx-c \
      --listing "$WORK/listing.html" --report "$WORK/capture.json"
    if [ "${E2E_PLANT:-}" = "flip_blob_byte" ]; then
      H flip "$MANIFEST" "$PRIMARY"
    fi
    "$BIN" manifest verify "$MANIFEST" --store "$PRIMARY" --second-copy "$SECOND" \
      --report "$WORK/capture_verify.json"
    H merge fixture_capture.json capture="$WORK/capture.json" \
      verify="$WORK/capture_verify.json" rows=@jsonl:"$MANIFEST"
    ;;
  fixture_403_manual)
    "$BIN" "${CAPTURE[@]}" --target fx-blocked --report "$WORK/blocked.json"
    # The persisted request note must suppress another automated attempt in a
    # fresh process. A later attested drop still has to be accepted.
    "$BIN" "${CAPTURE[@]}" --target fx-blocked --report "$WORK/blocked_retry.json"
    H merge "$WORK/blocked_pending.json" \
      note=@exists:"$PRIMARY/inbox/manual/SRC-US-041/REQUEST-fx-blocked.json" \
      rows=@jsonl:"$MANIFEST"
    python3 -I - "$PRIMARY" "$WORK/manual_expected.json" <<'PY'
import hashlib
import json
import sys
from datetime import datetime, timezone
from pathlib import Path

drop = Path(sys.argv[1]) / "inbox/manual/SRC-US-041/fx-blocked"
drop.mkdir(parents=True, exist_ok=True)
payload = b"Week Ending,Railroad,Dwell\n11/7/2026,Fixture,12.5\n11/21/2026,Fixture,13.5\n"
retrieved_at = "2026-11-29T12:00:00Z"
attestation = {
    "operator_role": "fixture operator",
    "attestation": "Synthetic fixture created locally; no publisher download is claimed.",
    "retrieved_at": retrieved_at,
}
(drop / "blocked.csv").write_bytes(payload)
(drop / "attestation.json").write_text(json.dumps(attestation) + "\n")
expected = {
    "sha256": hashlib.sha256(payload).hexdigest(),
    "retrieved_at": int(datetime.strptime(retrieved_at, "%Y-%m-%dT%H:%M:%SZ")
                        .replace(tzinfo=timezone.utc).timestamp() * 1000),
    "operator_role": attestation["operator_role"],
    "attestation": attestation["attestation"],
}
Path(sys.argv[2]).write_text(json.dumps(expected) + "\n")
PY
    "$BIN" "${CAPTURE[@]}" --target fx-blocked --listing "$WORK/listing.html" \
      --report "$WORK/blocked_manual.json"
    "$BIN" manifest verify "$MANIFEST" --store "$PRIMARY" --second-copy "$SECOND" \
      --report "$WORK/blocked_manual_verify.json"
    H requests "$WORK/requests.jsonl" /blocked.xlsx "$WORK/blocked_requests.json"
    H merge fixture_403_manual.json capture="$WORK/blocked.json" \
      retry="$WORK/blocked_retry.json" manual="$WORK/blocked_manual.json" \
      verify="$WORK/blocked_manual_verify.json" expected="$WORK/manual_expected.json" \
      requests="$WORK/blocked_requests.json" pending="$WORK/blocked_pending.json" \
      rows=@jsonl:"$MANIFEST" last=@last:"$MANIFEST"
    ;;
  fixture_lost)
    "$BIN" "${CAPTURE[@]}" --target fx-gone --lost-after 2026-01-01T00:00:00Z \
      --report "$WORK/lost.json"
    H merge fixture_lost.json capture="$WORK/lost.json" last=@last:"$MANIFEST"
    ;;
  chain_verify)
    "$BIN" manifest verify "$MANIFEST" --store "$PRIMARY" --second-copy "$SECOND" \
      --report "$WORK/chain_tool.json"
    H chain "$MANIFEST" "$WORK/chain_independent.json"
    H merge chain_verify.json tool="$WORK/chain_tool.json" \
      independent="$WORK/chain_independent.json"
    ;;
  *)
    echo "step.sh: unknown step $1" >&2
    exit 2
    ;;
esac
