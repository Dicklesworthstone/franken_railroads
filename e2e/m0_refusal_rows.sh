#!/usr/bin/env bash
# BDX-0010 (`frr-877.15`) e2e: conversion-surfaced refusal rows (74 active rows,
# Tables 1-3, Table 4 reuse rulings), regenerated tables/docs, planted duplicate
# meaning and unassigned block fixtures, and representative conversion exits.
#
# Runs under `e2e/lib/runner.sh` (BD-0049, §45.2) and validates through
# `frr-harness validate-log` (BD-0048). Every step is an `artifact_step`
# over plain child processes (CV-8).
#
# Steps (denominator 5, bead BDX-0010):
#   1. registry_check           `xtask registry-check registries/refusals.toml` -> 0 violations
#   2. regenerate_empty_diff    `xtask gen-refusals --check` -> all_equal == true, diff_count == 0
#   3. planted_dup_630          fixture duplicating RC-630 with second meaning -> 1 violation (refusal/duplicate-meaning)
#   4. planted_unassigned_417   fixture placing RC-417 active -> 1 violation naming unassigned block
#   5. doc_conversion_rows      docs/refusals.md lists RC-150/250/330/420/540/630/860 with exits 3/3/7/7/8/6/3
#
# Planted negative run:
#   E2E_PLANT=drop_row_630      removes RC-630 from a scratch copy of the registry and regenerates
#                               the scratch doc before step 5; must exit 2 with step 5 first failing.
set -euo pipefail

CALLER_PWD="$(pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

TARGET_BASE="${CARGO_TARGET_DIR:-$E2E_REPO/target}"
case "$TARGET_BASE" in
  /*) ;;
  *) TARGET_BASE="$E2E_REPO/$TARGET_BASE" ;;
esac
if [ -n "${XTASK_BIN:-}" ]; then
  case "$XTASK_BIN" in
    /*) XTASK="$XTASK_BIN" ;;
    *)  XTASK="$CALLER_PWD/$XTASK_BIN" ;;
  esac
else
  _host_triple=""
  case "$(uname -s)-$(uname -m)" in
    Darwin-arm64)  _host_triple="aarch64-apple-darwin" ;;
    Darwin-x86_64) _host_triple="x86_64-apple-darwin" ;;
    Linux-x86_64)  _host_triple="x86_64-unknown-linux-gnu" ;;
    Linux-aarch64) _host_triple="aarch64-unknown-linux-gnu" ;;
  esac
  XTASK=""
  for _cand in \
    "$TARGET_BASE/debug/xtask" \
    ${_host_triple:+"$TARGET_BASE/$_host_triple/debug/xtask"} \
    "$TARGET_BASE/release/xtask" \
    ${_host_triple:+"$TARGET_BASE/$_host_triple/release/xtask"} \
    "$E2E_REPO/target/alt/debug/xtask"
  do
    if [ -x "$_cand" ]; then
      if [ -z "$XTASK" ] || [ "$_cand" -nt "$XTASK" ]; then
        XTASK="$_cand"
      fi
    fi
  done
  if [ -z "$XTASK" ]; then
    XTASK="$TARGET_BASE/debug/xtask"
  fi
fi

case "${E2E_PLANT:-}" in
  ""|drop_row_630)
    ;;
  *)
    echo "[m0_refusal_rows] unknown E2E_PLANT=${E2E_PLANT} (expected unset or drop_row_630)" >&2
    exit 3
    ;;
esac

# Bind the 5-step plan BEFORE running any step (denominator 5, bead BDX-0010).
e2e_plan --spec - <<'JSON'
{
  "bead": "BDX-0010",
  "steps": [
    {
      "step": "registry_check",
      "kind": "artifact_step",
      "required": true,
      "object": "step1_registry_report.json",
      "predicate": "exit == 0 && len(violations) == 0"
    },
    {
      "step": "regenerate_empty_diff",
      "kind": "artifact_step",
      "required": true,
      "object": "step2_regen_report.json",
      "predicate": "all_equal == true && diff_count == 0"
    },
    {
      "step": "planted_dup_630",
      "kind": "artifact_step",
      "required": true,
      "object": "step3_dup_630_report.json",
      "predicate": "len(violations) == 1 && violations[0].rule == \"refusal/duplicate-meaning\""
    },
    {
      "step": "planted_unassigned_417",
      "kind": "artifact_step",
      "required": true,
      "object": "step4_unassigned_417_report.json",
      "predicate": "len(violations) == 1 && violations[0].rule == \"refusal/tombstone-reuse\""
    },
    {
      "step": "doc_conversion_rows",
      "kind": "artifact_step",
      "required": true,
      "object": "step5_doc_report.json",
      "predicate": "ok == true && rc150_exit == 3 && rc250_exit == 3 && rc330_exit == 7 && rc420_exit == 7 && rc540_exit == 8 && rc630_exit == 6 && rc860_exit == 3"
    }
  ]
}
JSON

stage_refusal_repo() {
  local dest="$1"
  mkdir -p "$dest/registries" "$dest/docs" "$dest/crates/frr-core/src/refusal"
  cp "$E2E_REPO/registries/_schemas.toml" "$dest/registries/_schemas.toml"
  cp "$E2E_REPO/registries/refusals.toml" "$dest/registries/refusals.toml"
  cp "$E2E_REPO/crates/frr-core/src/refusal/catalogue_gen.rs" \
    "$dest/crates/frr-core/src/refusal/catalogue_gen.rs"
  cp "$E2E_REPO/docs/refusals_exit_table.md" "$dest/docs/refusals_exit_table.md"
  cp "$E2E_REPO/docs/refusals_family_table.md" "$dest/docs/refusals_family_table.md"
  cp "$E2E_REPO/docs/refusals.md" "$dest/docs/refusals.md"
  cp "$E2E_REPO/docs/refusals_surfaces.toml" "$dest/docs/refusals_surfaces.toml"
}

write_refusals_only_schema() {
  cat > "$1/registries/_schemas.toml" <<'TOML'
[[registry]]
name = "refusals"
files = ["registries/refusals.toml"]
validator = "refusals"
TOML
}

WORK_REPO="$E2E_RUN_DIR/work_repo"
stage_refusal_repo "$WORK_REPO"

# Step 1: xtask registry-check over extended registries/refusals.toml.
e2e_artifact_step registry_check step1_registry_report.json \
  'exit == 0 && len(violations) == 0' -- \
  "$XTASK" registry-check registries/refusals.toml \
  --repo "$E2E_REPO" \
  --out "$E2E_RUN_DIR/step1_registry_report.json"

# Step 2: regenerate tables and doc page; require byte equality.
e2e_artifact_step regenerate_empty_diff step2_regen_report.json \
  'all_equal == true && diff_count == 0' -- \
  "$XTASK" gen-refusals --check \
  --repo "$WORK_REPO" \
  --out "$E2E_RUN_DIR/step2_regen_report.json"

# Step 3: planted fixture giving RC-630 a second meaning -> exact 1 violation (refusal/duplicate-meaning).
PLANT_DUP_630="$E2E_RUN_DIR/fixtures/dup_630"
mkdir -p "$PLANT_DUP_630/registries"
write_refusals_only_schema "$PLANT_DUP_630"
python3 -I -c '
import sys
src, dst = sys.argv[1], sys.argv[2]
text = open(src, encoding="utf-8").read()
old = "code = 630\nfamily = \"GymProtocol\"\nmeaning = \"Rewrite under committed identity: A slot conflict, an edit under an already committed version, or an edit attempted after freeze.\""
new = "code = 630\nfamily = \"GymProtocol\"\nmeaning = [\"Rewrite under committed identity.\", \"Second conflicting meaning for RC-630.\"]"
assert old in text, "expected RC-630 row in refusals.toml"
open(dst, "w", encoding="utf-8").write(text.replace(old, new, 1))
' "$E2E_REPO/registries/refusals.toml" "$PLANT_DUP_630/registries/refusals.toml"

e2e_artifact_step planted_dup_630 step3_dup_630_report.json \
  'len(violations) == 1 && violations[0].rule == "refusal/duplicate-meaning"' -- \
  "$XTASK" registry-check registries/refusals.toml \
  --repo "$PLANT_DUP_630" \
  --out "$E2E_RUN_DIR/step3_dup_630_report.json"

# Step 4: planted fixture placing RC-417 active inside unassigned block RC-416..419 -> 1 violation.
PLANT_417="$E2E_RUN_DIR/fixtures/unassigned_417"
mkdir -p "$PLANT_417/registries"
write_refusals_only_schema "$PLANT_417"
cp "$E2E_REPO/registries/refusals.toml" "$PLANT_417/registries/refusals.toml"
cat >> "$PLANT_417/registries/refusals.toml" <<'TOML'

[[refusal]]
code = 417
family = "SafetySemantic"
meaning = "Planted active row inside unassigned block RC-416..419."
exit = 7
retry = { kind = "never" }
contexts = ["BDX-0010"]
disclosure = ["actor", "caller"]
repair_schema = "none"
owner = "§31"
sources = ["plant:unassigned-417"]
status = "active"
TOML

e2e_artifact_step planted_unassigned_417 step4_unassigned_417_report.json \
  'len(violations) == 1 && violations[0].rule == "refusal/tombstone-reuse"' -- \
  "$XTASK" registry-check registries/refusals.toml \
  --repo "$PLANT_417" \
  --out "$E2E_RUN_DIR/step4_unassigned_417_report.json"

# Step 5: check docs/refusals.md for RC-150/250/330/420/540/630/860 exits 3/3/7/7/8/6/3.
# Planted negative run: E2E_PLANT=drop_row_630 removes RC-630 from a scratch copy and regenerates doc.
DOC_REPO="$WORK_REPO"
if [ "${E2E_PLANT:-}" = "drop_row_630" ]; then
  DOC_REPO="$E2E_RUN_DIR/drop_630_repo"
  stage_refusal_repo "$DOC_REPO"
  python3 -I -c '
import re, sys
p = sys.argv[1]
text = open(p, encoding="utf-8").read()
pat = re.compile(r"\n\[\[refusal\]\]\ncode = 630\n(?:(?!\n\[\[).)*", re.DOTALL)
new_text, n = pat.subn("", text, count=1)
assert n == 1, "expected exactly one RC-630 block to drop"
open(p, "w", encoding="utf-8").write(new_text)
' "$DOC_REPO/registries/refusals.toml"
  "$XTASK" gen-refusals --write --repo "$DOC_REPO" > "$E2E_RUN_DIR/drop_630_regen.json"
fi

e2e_artifact_step doc_conversion_rows step5_doc_report.json \
  'ok == true && rc150_exit == 3 && rc250_exit == 3 && rc330_exit == 7 && rc420_exit == 7 && rc540_exit == 8 && rc630_exit == 6 && rc860_exit == 3' -- \
  "$XTASK" gen-refusals --check-conversion-doc \
  --repo "$DOC_REPO" \
  --out "$E2E_RUN_DIR/step5_doc_report.json"

e2e_finish
