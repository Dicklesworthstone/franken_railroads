#!/usr/bin/env bash
# BD-0007.2 e2e: the snapshot tool `frr-archive capture` on the Week-0 runner
# (BD-0007.3). Five artifact steps, each running frr-archive as a plain child
# (CV-8) and judged by a declared predicate over its report object:
#
#   dry_run_rows        dry run of the committed inventory: one Planned row per
#                       inventory row (three independent counts agree)
#   fixture_capture     3 targets from a loopback fixture server: every blob
#                       re-hashes in the primary and the second copy; rows carry
#                       listed title, retrieval, observed schema and coverage
#                       (workbook date cells and CSV date column)
#   fixture_403_manual  a 403 target: awaits ManualAcquisition across reruns,
#                       one request with the generic client string, then an
#                       attested manual drop retaining its original timestamp
#   fixture_lost        an unreachable target past --lost-after: a complete Lost row
#   chain_verify        the manifest chain verifies end to end, by the tool and by
#                       an independent re-derivation of the hash links
#
# Planted negative: E2E_PLANT=flip_blob_byte flips one byte of a captured blob
# before verification; the run exits 2 with first failing step fixture_capture.
#
# Binary: $FRR_ARCHIVE_BIN, else <repo>/target/debug/frr-archive (build it with
# `rch exec -- cargo build -p frr-archive` first).
# Second-copy storage: $W0_SECOND_ROOT on an independent volume, or an
# automatically selected /dev/shm or system temporary directory. Each run
# creates a unique directory and retains its fixture bytes for inspection.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
source "$HERE/lib/week0_runner.sh"
FX="$HERE/fixtures/week0_snapshot_tool"
export BIN="${FRR_ARCHIVE_BIN:-$W0_REPO/target/debug/frr-archive}"
export WORK="$W0_RUN_DIR/work"
export HELPER="$FX/helper.py"
export COMMITTED_INV="$W0_REPO/registries/archive/week0_inventory.toml"
export FIXTURE_INV="$WORK/inventory.toml"

P_DRY='inventory.rows > 0 && capture.planned == inventory.rows && verify.rows == inventory.rows && verify.rows_by_status.Planned == inventory.rows && verify.chain_ok == true && capture.inventory_digest == inventory.digest && capture.http_requests == 0 && capture.exit == 0'
P_CAPTURE='capture.captured == 3 && verify.blobs_total == 3 && verify.blobs_rehash_ok == 3 && verify.second_copy_ok == 3 && len(verify.failures) == 0 && len(rows) == 3 && rows[0].listed_title == "EP 724 fixture workbook (listed)" && rows[1].listed_title == "EP 724 fixture CSV (listed)" && rows[2].listed_title == "EP 724 fixture methodology (listed)" && rows[0].retrieval.Automated.client == "frr-archive/0.1" && rows[0].schema_observed[0] == "Terminal Dwell" && rows[0].observed_coverage == "2026-11-07..2026-11-21 (workbook date cells)" && rows[1].observed_coverage == "2026-11-07..2026-11-21 (Week Ending)" && len(rows[2].second_copy) == 1 && len(capture.coverage_unobserved) == 0 && len(capture.listed_title_missing) == 0'
P_403='len(capture.awaiting_manual) == 1 && capture.awaiting_manual[0].target_id == "fx-blocked" && capture.rows_written == 0 && len(retry.awaiting_manual) == 1 && retry.awaiting_manual[0].target_id == "fx-blocked" && retry.rows_written == 0 && retry.http_requests == 0 && pending.note == true && len(pending.rows) == 3 && manual.captured == 1 && manual.http_requests == 0 && requests.count == 1 && requests.user_agents[0] == "frr-archive/0.1" && len(rows) == 4 && last.target_id == "fx-blocked" && last.retrieval.Manual.operator_role == expected.operator_role && last.retrieval.Manual.attestation == expected.attestation && last.retrieved_at == expected.retrieved_at && last.blobs[0].sha256 == expected.sha256 && verify.rows_by_status.Captured == 4 && verify.blobs_rehash_ok == 4 && verify.second_copy_ok == 4 && len(verify.failures) == 0'
P_LOST='capture.lost == 1 && last.target_id == "fx-gone" && last.disposition.Lost.expected_title == "EP 724 fixture that cannot be reached" && last.disposition.Lost.reason != "" && last.disposition.Lost.last_attempt > 0 && last.disposition.Lost.expected_support != "" && len(last.blobs) == 0'
P_CHAIN='tool.chain_ok == true && tool.rows == 5 && tool.rows_by_status.Captured == 4 && tool.rows_by_status.Lost == 1 && tool.blobs_rehash_ok == 4 && tool.second_copy_ok == 4 && tool.exit == 0 && independent.rows == 5 && independent.links_ok == true && independent.lines_canonical == true'

w0_plan BD-0007.2 \
  dry_run_rows dry_run_rows.json "$P_DRY" \
  fixture_capture fixture_capture.json "$P_CAPTURE" \
  fixture_403_manual fixture_403_manual.json "$P_403" \
  fixture_lost fixture_lost.json "$P_LOST" \
  chain_verify chain_verify.json "$P_CHAIN"

# Setup: loopback fixture server on an ephemeral port (it exits with this
# script), a port with nothing listening, and the fixture inventory frozen by
# the tool itself. A setup failure ends the run as an interruption (exit 3).
mkdir -p "$WORK"
SECOND="$(python3 -I - "$WORK" "${W0_SECOND_ROOT:-}" <<'PY'
import os
import sys
import tempfile
from pathlib import Path

primary_device = Path(sys.argv[1]).stat().st_dev
explicit = sys.argv[2]
candidates = [explicit] if explicit else ["/dev/shm", tempfile.gettempdir()]
for candidate in candidates:
    root = Path(candidate).resolve()
    if explicit:
        root.mkdir(parents=True, exist_ok=True)
    if not root.is_dir() or root.stat().st_dev == primary_device:
        continue
    second = tempfile.mkdtemp(prefix="frr-week0-snapshot-", dir=root)
    if os.stat(second).st_dev == primary_device:
        print("[week0_snapshot_tool] second-copy volume changed during setup", file=sys.stderr)
        sys.exit(3)
    print(second)
    break
else:
    print("[week0_snapshot_tool] no independent second-copy volume; set W0_SECOND_ROOT", file=sys.stderr)
    sys.exit(3)
PY
)"
export SECOND
: > "$WORK/requests.jsonl"
python3 -I "$FX/server.py" --port-file "$WORK/port" --log "$WORK/requests.jsonl" --parent-pid $$ &
SERVER_PID=$!
for _ in $(seq 1 100); do
  [ -s "$WORK/port" ] && break
  sleep 0.1
done
[ -s "$WORK/port" ] || { echo "[week0_snapshot_tool] fixture server did not start" >&2; exit 3; }
PORT="$(cat "$WORK/port")"
DEAD="$(python3 -I "$HELPER" free-port)"
python3 -I "$HELPER" fixture-rows "$PORT" "$DEAD" "$WORK/rows.toml" "$WORK/listing.html"
"$BIN" inventory freeze "$WORK/rows.toml" --frozen-at 2026-11-30T00:00:00Z --out "$FIXTURE_INV" >&2

for step in dry_run_rows fixture_capture fixture_403_manual fixture_lost; do
  case "$step" in
    dry_run_rows) pred="$P_DRY" ;;
    fixture_capture) pred="$P_CAPTURE" ;;
    fixture_403_manual) pred="$P_403" ;;
    fixture_lost) pred="$P_LOST" ;;
  esac
  w0_artifact_step "$step" "$step.json" "$pred" -- bash "$FX/step.sh" "$step"
done
kill "$SERVER_PID" 2>/dev/null || true
w0_artifact_step chain_verify chain_verify.json "$P_CHAIN" -- bash "$FX/step.sh" chain_verify
w0_finish
