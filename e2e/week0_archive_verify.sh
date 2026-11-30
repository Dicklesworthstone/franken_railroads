#!/usr/bin/env bash
# BD-0010 e2e: the Week-0 archive verified against its frozen inventory
# (PO-SRC-4, Week-0 archive part; evidence for GATE-SRC-EP724-ARCHIVE).
#
# Steps (declared in plan.json before any check runs; denominator 4 + the
# inventory size):
#   1. inventory_digest         the inventory re-hashes to its recorded digest
#   2. manifest_chain           the primary manifest's hash chain is intact
#   3. retained_manifest_match  the manifest retained with the second copy
#                               (on another device) equals the primary, row
#                               by row
#   4. join_completeness        every inventory target has a disposition and
#                               no disposition lacks an inventory row
#   5. target/<target_id>       per target: every primary blob re-hashes to
#                               the manifest sha256, and every blob restored
#                               from the second copy, by the hash the retained
#                               manifest names, hashes to it too; a Lost row
#                               has all four Lost fields
# `frr-archive archive audit` (step 1's command) writes one read-only report
# per check under audit/; the runner judges each with its declared predicate
# (CV-8) and keeps going after a failed check, so a missing target or an
# unreadable second copy fails with the other targets' hashes intact. Each
# target record carries src, class, status and its hashes; the runner
# computes the summary's inventory denominator from those records, by class
# then disposition (a failed target counts as "failed").
#
# Inputs: FRR_ARCHIVE_BIN, W0_ARCHIVE_INVENTORY, W0_ARCHIVE_MANIFEST,
# W0_ARCHIVE_STORE (defaults: the committed Week-0 archive), W0_SECOND_ROOT
# (required: the second-copy root) and W0_RETAINED_MANIFEST (default: the
# manifest's name under W0_SECOND_ROOT).
#
# Planted negative: E2E_PLANT=missing_target re-freezes a copy of the
# inventory, in the run directory, with one more row that has no disposition
# (`frr-archive archive plant-missing-target`); the run must exit 2 with
# first failing step join_completeness.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
source "$HERE/lib/week0_runner.sh"

abs() { (cd "$(dirname "$1")" && printf '%s/%s\n' "$(pwd)" "$(basename "$1")"); }

BIN="${FRR_ARCHIVE_BIN:-$W0_REPO/target/debug/frr-archive}"
INV="$(abs "${W0_ARCHIVE_INVENTORY:-$W0_REPO/registries/archive/week0_inventory.toml}")"
MANIFEST="$(abs "${W0_ARCHIVE_MANIFEST:-$W0_REPO/archive/week0_manifest.jsonl}")"
STORE="$(cd "${W0_ARCHIVE_STORE:-$W0_REPO/archive}" && pwd)"
if [ -z "${W0_SECOND_ROOT:-}" ]; then
  echo "[week0_archive_verify] set W0_SECOND_ROOT to the second-copy root" >&2
  exit 3
fi
SECOND="$(cd "$W0_SECOND_ROOT" && pwd)"
RETAINED="${W0_RETAINED_MANIFEST:-$SECOND/$(basename "$MANIFEST")}"
mkdir -p "$W0_RUN_DIR"

case "${E2E_PLANT:-}" in
  "") ;;
  missing_target)
    if ! "$BIN" archive plant-missing-target "$INV" --frozen-at "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
        --out "$W0_RUN_DIR/plant_inventory.toml" > "$W0_RUN_DIR/plant.json"; then
      echo "[week0_archive_verify] cannot build the planted inventory" >&2
      exit 3
    fi
    INV="$W0_RUN_DIR/plant_inventory.toml"
    ;;
  *)
    echo "[week0_archive_verify] unknown E2E_PLANT=${E2E_PLANT}" >&2
    exit 3
    ;;
esac

if ! "$BIN" archive plan "$INV" --manifest "$MANIFEST" --out "$W0_RUN_DIR/steps.tsv" > "$W0_RUN_DIR/steps.json"; then
  echo "[week0_archive_verify] cannot derive the plan from $INV" >&2
  exit 3
fi
# One record per target carries its hashes (a few hundred bytes per blob):
# the log budget is declared from the plan size, not left at 1 MiB.
steps=$(wc -l < "$W0_RUN_DIR/steps.tsv")
export W0_BYTE_BUDGET="${W0_BYTE_BUDGET:-$(( steps * 4096 + 1048576 ))}"
w0_plan_file BD-0010 "$W0_RUN_DIR/steps.tsv" class status

sed -n '5,$p' "$W0_RUN_DIR/steps.tsv" > "$W0_RUN_DIR/target_steps.tsv"
setup_step() { sed -n "${1}p" "$W0_RUN_DIR/steps.tsv"; }

IFS=$'\t' read -r S O P <<EOF
$(setup_step 1)
EOF
w0_check_step "$S" "$O" "$P" -- "$BIN" archive audit "$INV" --manifest "$MANIFEST" \
  --retained "$RETAINED" --store "$STORE" --second-copy "$SECOND" --out audit
for n in 2 3 4; do
  IFS=$'\t' read -r S O P <<EOF
$(setup_step "$n")
EOF
  w0_check_step "$S" "$O" "$P"
done
w0_check_steps "$W0_RUN_DIR/target_steps.tsv"
w0_finish
