#!/usr/bin/env bash
# BD-0293 (`frr-rlt.6`) e2e: GATE-HARN-1 week-one acceptance harness record check.
# Artifact-only under CV-15 (OR2-12, OR2-13) on BD-0007.3's Week-0 minimal runner.
#
# Steps (declared in plan.json before any step runs; denominator 4):
#   1. run_report    BD-0047.4's week1_report.json (passed via $1 or W0_WEEK1_REPORT)
#                    against the record's cited digests, counts, verdict, and CI lanes.
#                    If no report is provided, step 1 fails (never skipped).
#   2. record_fields GATE-HARN-1 GateReceipt front matter (gate, check, date <= 2026-12-07,
#                    Pass/Fail verdict, GenuinePass + ExpectedRed + Defect == denominator,
#                    all BD-0005 required fields and evidence links).
#   3. ledger_check  `xtask registry-check docs/delivery` (BD-0005.1), object
#                    `target/ledger-check/report.json`, predicate `violations == 0`.
#   4. bd0012_use    `docs/delivery/uses/BD-0012/GATE-HARN-1.md`: required outcome Pass
#                    and exact citation of the filed record path.
#
# Inputs:
#   $1 or W0_WEEK1_REPORT  path to BD-0047.4's week1_report.json (required; missing fails step 1)
#   W0_WEEK1_CRITERIA      matching criteria.toml from the filed revision (default embedded inventory)
#   FRR_HARNESS_BIN        default <CARGO_TARGET_DIR or repo/target>/debug/frr-harness
#   XTASK_BIN              default <CARGO_TARGET_DIR or repo/target>/debug/xtask
#   H1_RECORD_REL          optional override of record path (default docs/delivery/gates/GATE-HARN-1/2026-12-02-week1-harness.md)
#   H1_USE_REL             optional override of BD-0012 use path (default docs/delivery/uses/BD-0012/GATE-HARN-1.md)
#
# Planted negative:
#   E2E_PLANT=undeclared_key points step 3 at a scratch copy of the ledger with an
#   indexed copy of the record filed as `2026-12-02-week1-acceptance.md` (an undeclared
#   key in `registries/gate_keys/GATE-HARN-1.toml`). The run must exit 2 with step 3
#   (`ledger_check`) first failing (`undeclared_keys == 1`).
set -euo pipefail

CALLER_PWD="$(pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
source "$HERE/lib/week0_runner.sh"

fault() { echo "[m0_harn1_record] $*" >&2; W0_FINISHED=1; exit 3; }

TARGET_BASE="${CARGO_TARGET_DIR:-$W0_REPO/target}"
case "$TARGET_BASE" in
  /*) ;;
  *) TARGET_BASE="$W0_REPO/$TARGET_BASE" ;;
esac

HARNESS="${FRR_HARNESS_BIN:-$TARGET_BASE/debug/frr-harness}"
XTASK="${XTASK_BIN:-$TARGET_BASE/debug/xtask}"
case "$HARNESS" in
  /*) ;;
  *) HARNESS="$CALLER_PWD/$HARNESS" ;;
esac
case "$XTASK" in
  /*) ;;
  *) XTASK="$CALLER_PWD/$XTASK" ;;
esac

[ -x "$HARNESS" ] || fault "no frr-harness binary at $HARNESS (set FRR_HARNESS_BIN or build frr-harness)"
[ -x "$XTASK" ] || fault "no xtask binary at $XTASK (set XTASK_BIN or build xtask)"

RECORD_REL="${H1_RECORD_REL:-docs/delivery/gates/GATE-HARN-1/2026-12-02-week1-harness.md}"
USE_REL="${H1_USE_REL:-docs/delivery/uses/BD-0012/GATE-HARN-1.md}"

REPORT_PATH=""
if [ $# -ge 1 ]; then
  REPORT_PATH="$1"
elif [ -n "${W0_WEEK1_REPORT:-}" ]; then
  REPORT_PATH="$W0_WEEK1_REPORT"
fi
if [ -n "$REPORT_PATH" ]; then
  case "$REPORT_PATH" in
    /*) ;;
    *) REPORT_PATH="$CALLER_PWD/$REPORT_PATH" ;;
  esac
fi

LEDGER_REPO="$W0_REPO"
case "${E2E_PLANT:-}" in
  "")
    ;;
  undeclared_key)
    PLANT_REPO="$W0_RUN_DIR/planted_repo"
    mkdir -p "$PLANT_REPO/docs" "$PLANT_REPO/registries" \
      "$PLANT_REPO/crates/frr-harness/data" "$PLANT_REPO/fixtures/permanent"
    cp -R "$W0_REPO/docs/delivery" "$PLANT_REPO/docs/delivery"
    cp -R "$W0_REPO/registries/gate_keys" "$PLANT_REPO/registries/gate_keys"
    cp "$W0_REPO/crates/frr-harness/data/criteria.toml" "$PLANT_REPO/crates/frr-harness/data/criteria.toml"
    cp "$W0_REPO/registries/obligations.toml" "$PLANT_REPO/registries/obligations.toml"
    cp "$W0_REPO/fixtures/permanent/MANIFEST.toml" "$PLANT_REPO/fixtures/permanent/MANIFEST.toml"

    PLANT_REC_REL="docs/delivery/gates/GATE-HARN-1/2026-12-02-week1-acceptance.md"
    python3 -I -c '
import sys
src, dst = sys.argv[1], sys.argv[2]
with open(src, encoding="utf-8") as f:
    text = f.read()
assert "check = \"week1-harness\"" in text, "expected check = \"week1-harness\" in record"
planted = text.replace("check = \"week1-harness\"", "check = \"week1-acceptance\"", 1)
with open(dst, "w", encoding="utf-8") as f:
    f.write(planted)
' "$W0_REPO/$RECORD_REL" "$PLANT_REPO/$PLANT_REC_REL"

    IDX_FILE="$PLANT_REPO/docs/delivery/_index.jsonl"
    BEFORE_LINES=$(wc -l < "$IDX_FILE")
    "$XTASK" registry-check docs/delivery \
      --repo "$PLANT_REPO" \
      --out "$W0_RUN_DIR/plant_index_report.json" \
      --index "$PLANT_REPO/$PLANT_REC_REL" \
      > /dev/null 2> "$W0_RUN_DIR/plant_index.log" || true
    AFTER_LINES=$(wc -l < "$IDX_FILE")
    [ "$AFTER_LINES" -eq $((BEFORE_LINES + 1)) ] || \
      fault "failed to index planted record $PLANT_REC_REL: $(cat "$W0_RUN_DIR/plant_index.log")"
    LEDGER_REPO="$PLANT_REPO"
    ;;
  *)
    fault "unknown E2E_PLANT=${E2E_PLANT} (expected undeclared_key or unset)"
    ;;
esac

P1='report_provided == true && report_parsed == true && digest_matches == true && criteria_match == true && counts_match == true && verdict_matches == true && lanes_cited_ok == true'
P2='gate == "GATE-HARN-1" && check == "week1-harness" && date_ok == true && verdict_ok == true && counts_sum_ok == true && template_ok == true'
P3='violations == 0'
P4='consumer == "BD-0012" && gate == "GATE-HARN-1" && required_outcome_pass == true && cites_exact_record == true && use_ok == true'

w0_plan BD-0293 \
  run_report step1/run_report.json "$P1" \
  record_fields step2/record_fields.json "$P2" \
  ledger_check target/ledger-check/report.json "$P3" \
  bd0012_use step4/bd0012_use.json "$P4"

set -- --repo "$W0_REPO" --record "$RECORD_REL" --out step1/run_report.json
if [ -n "$REPORT_PATH" ]; then
  set -- "$@" --report "$REPORT_PATH"
fi
case "${W0_WEEK1_CRITERIA:-}" in
  "") ;;
  /*) set -- "$@" --criteria "$W0_WEEK1_CRITERIA" ;;
  *)  set -- "$@" --criteria "$CALLER_PWD/$W0_WEEK1_CRITERIA" ;;
esac
w0_artifact_step run_report step1/run_report.json "$P1" -- \
  "$HARNESS" harn1 verify-report "$@"

w0_artifact_step record_fields step2/record_fields.json "$P2" -- \
  "$HARNESS" harn1 verify-record \
  --repo "$W0_REPO" \
  --record "$RECORD_REL" \
  --out step2/record_fields.json

w0_artifact_step ledger_check target/ledger-check/report.json "$P3" -- \
  "$XTASK" registry-check docs/delivery \
  --repo "$LEDGER_REPO" \
  --out target/ledger-check/report.json

w0_artifact_step bd0012_use step4/bd0012_use.json "$P4" -- \
  "$HARNESS" harn1 verify-use \
  --repo "$W0_REPO" \
  --use "$USE_REL" \
  --record "$RECORD_REL" \
  --out step4/bd0012_use.json

w0_finish
