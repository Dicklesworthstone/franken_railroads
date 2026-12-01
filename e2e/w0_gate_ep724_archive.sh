#!/usr/bin/env bash
# BD-0011 e2e: the GATE-SRC-EP724-ARCHIVE record and its check key, judged
# artifact-only (CV-15; operator rulings OR2-12, OR2-13) on the Week-0
# runner. No step runs an `frr` verb; BD-0010's run is not repeated here, and
# its CV-7 receipt (the record's [evidence]) is the evidence judged.
#
# Steps (denominator 6):
#   1. key_file               registries/gate_keys/GATE-SRC-EP724-ARCHIVE.toml
#                             declares one live key, archive, filed by BD-0011,
#                             kind Integrity, the owner-row criterion; the
#                             record's filer equals it
#   2. record                 the record sits at its CV-1 path, is dated on or
#                             before 2026-12-31, states Pass or Fail (never
#                             NotRun here) as the evidence supports, names the
#                             inventory digest, cites a run over exactly the
#                             inventory and manifest judged, and every
#                             evidence link resolves
#   3. counts_match_evidence  counts by class and disposition equal BD-0010's
#                             summary, and every Lost file is listed with its
#                             four fields (and no other file is listed)
#   4. ledger_check           BD-0005.1's `xtask registry-check docs/delivery`
#                             (its report digest kept) names no violation under
#                             this gate's record folder, key file or uses
#                             files, and the record has its index row (an
#                             unindexed or edited record fails here)
#   5. uses_files             each docs/delivery/uses/*/GATE-SRC-EP724-ARCHIVE.md
#                             cites the record by path and sha256 under
#                             archive; zero uses passes
#   6. planted_undeclared_key the ledger check on a scratch copy holding the
#                             record again as <date>-archive-v2.md reports
#                             exactly one undeclared key, naming that copy
#
# Inputs: FRR_ARCHIVE_BIN, XTASK_BIN, W0_ARCHIVE_INVENTORY, W0_ARCHIVE_MANIFEST
# (defaults: the repository's) and W0_GATE_RECORD (repository-relative or
# under W0_REPO; default: the one record under
# docs/delivery/gates/GATE-SRC-EP724-ARCHIVE/).
#
# Planted negative: E2E_PLANT=lost_unlisted judges a scratch copy of the
# record with one Lost file removed (`frr-archive gate-record
# plant-lost-unlisted`) as if filed at the record's path; the run must exit 2
# with first failing step counts_match_evidence.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
source "$HERE/lib/week0_runner.sh"

BIN="${FRR_ARCHIVE_BIN:-$W0_REPO/target/debug/frr-archive}"
XTASK="${XTASK_BIN:-$W0_REPO/target/debug/xtask}"
INV="${W0_ARCHIVE_INVENTORY:-$W0_REPO/registries/archive/week0_inventory.toml}"
MANIFEST="${W0_ARCHIVE_MANIFEST:-$W0_REPO/archive/week0_manifest.jsonl}"
GATE="GATE-SRC-EP724-ARCHIVE"
KEYS="registries/gate_keys/$GATE.toml"

if [ -z "${W0_GATE_RECORD:-}" ]; then
  n=0
  for f in "$W0_REPO/docs/delivery/gates/$GATE/"*-archive.md; do
    if [ -f "$f" ]; then
      n=$((n + 1))
      W0_GATE_RECORD="${f#"$W0_REPO"/}"
    fi
  done
  if [ "$n" -ne 1 ]; then
    echo "[w0_gate_ep724_archive] expected one record under docs/delivery/gates/$GATE/, found $n; set W0_GATE_RECORD" >&2
    exit 3
  fi
fi
REC="${W0_GATE_RECORD#"$W0_REPO"/}"
V2="${REC%-archive.md}-archive-v2.md"
JUDGED="$REC"
mkdir -p "$W0_RUN_DIR/gate" "$W0_RUN_DIR/ledger" "$W0_RUN_DIR/plant"

case "${E2E_PLANT:-}" in
  "") ;;
  lost_unlisted)
    if ! "$BIN" gate-record plant-lost-unlisted "$W0_REPO/$REC" --out "$W0_RUN_DIR/plant_record.md"; then
      echo "[w0_gate_ep724_archive] cannot build the planted record" >&2
      exit 3
    fi
    JUDGED="$W0_RUN_DIR/plant_record.md"
    ;;
  *)
    echo "[w0_gate_ep724_archive] unknown E2E_PLANT=${E2E_PLANT}" >&2
    exit 3
    ;;
esac

P1='key_checked == true && len(key_problems) == 0'
P2='path_ok == true && date_ok == true && verdict_ok == true && verdict != "NotRun" && verdict_matches_evidence == true && inventory_digest_in_inputs == true && len(run_binding) == 0 && len(unresolved_links) == 0'
P3='len(count_mismatches) == 0 && len(lost_unlisted) == 0 && len(lost_extra) == 0'
P4='len(gate_violations) == 0 && record_indexed == true'
P5='len(bad_uses) == 0'
P6="undeclared_keys == 1 && undeclared_key_first == \"$V2\""

w0_plan BD-0011 \
  key_file gate/check.json "$P1" \
  record gate/check.json "$P2" \
  counts_match_evidence gate/check.json "$P3" \
  ledger_check ledger/scope.json "$P4" \
  uses_files ledger/scope.json "$P5" \
  planted_undeclared_key plant/scope.json "$P6"

w0_artifact_step key_file gate/check.json "$P1" -- "$BIN" gate-record check "$JUDGED" --as "$REC" \
  --repo "$W0_REPO" --inventory "$INV" --manifest "$MANIFEST" --keys "$KEYS" --report gate/check.json
w0_artifact_step record gate/check.json "$P2"
w0_artifact_step counts_match_evidence gate/check.json "$P3"
# The ledger check runs as a plain child; its non-zero exit for violations
# elsewhere in the ledger is not this gate's, so the scope file judges it.
w0_artifact_step ledger_check ledger/scope.json "$P4" -- bash -c \
  '"$1" registry-check docs/delivery --repo "$2" --out ledger/report.json; "$3" gate-record ledger ledger/report.json --repo "$2" --record "$4" --out ledger/scope.json' \
  ledger_check "$XTASK" "$W0_REPO" "$BIN" "$REC"
w0_artifact_step uses_files ledger/scope.json "$P5"
w0_artifact_step planted_undeclared_key plant/scope.json "$P6" -- bash -c \
  'set -e; mkdir -p plant/repo/docs plant/repo/registries; cp -R "$2/docs/delivery" plant/repo/docs/; cp -R "$2/registries/gate_keys" plant/repo/registries/; cp "$2/$4" "plant/repo/$5"; "$1" registry-check docs/delivery --repo plant/repo --out plant/report.json || true; "$3" gate-record ledger plant/report.json --repo plant/repo --record "$4" --out plant/scope.json' \
  planted_undeclared_key "$XTASK" "$W0_REPO" "$BIN" "$REC" "$V2"
w0_finish
