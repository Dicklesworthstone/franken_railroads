#!/usr/bin/env bash
# BD-0014 (`frr-877.3`) e2e: refusal registry, generated catalogue/tables/docs,
# planted two-exit and actor-visible 7xx fixtures, and RC-608 vs RC-610 parity.
#
# Runs under `e2e/lib/runner.sh` (BD-0049, §45.2) and validates through
# `frr-harness validate-log` (BD-0048). All 5 steps are `artifact_step` records
# (CV-8: plain child processes; exit codes are never checked against CV-3).
#
# Planted negative run:
#   E2E_PLANT=hand_edited_table alters one exit in the staged §31.6 table
#   (`docs/refusals_exit_table.md`) before step 2; expected exit 2 with first
#   failing step 2 (`regenerate_empty_diff`).
set -euo pipefail

CALLER_PWD="$(pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

# Resolve xtask binary cleanly without invoking cargo inside the script.
# If the binary is missing (or XTASK_BIN points at a nonexistent path), do NOT
# exit before e2e_plan: Step 1 invokes it through e2e_artifact_step so
# frr-harness records a genuine runner_fault (phase "launch") and exits 3.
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
  ""|hand_edited_table)
    ;;
  *)
    echo "[m0_refusal_registry] unknown E2E_PLANT=${E2E_PLANT} (expected unset or hand_edited_table)" >&2
    exit 3
    ;;
esac

# Bind the 5-step plan BEFORE running any step (denominator 5, bead BD-0014).
e2e_plan --spec - <<'JSON'
{
  "bead": "BD-0014",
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
      "step": "planted_two_exits",
      "kind": "artifact_step",
      "required": true,
      "object": "step3_two_exits_report.json",
      "predicate": "len(violations) == 1 && violations[0].rule == \"refusal/one-exit\""
    },
    {
      "step": "planted_actor_rc720",
      "kind": "artifact_step",
      "required": true,
      "object": "step4_actor_720_report.json",
      "predicate": "len(violations) == 1 && violations[0].rule == \"refusal/private-family\""
    },
    {
      "step": "doc_rc608_rc610",
      "kind": "artifact_step",
      "required": true,
      "object": "step5_doc_report.json",
      "predicate": "rc608_present == true && rc608_exit == 6 && rc610_present == true && rc610_exit == 3 && messages_differ == true"
    }
  ]
}
JSON

# Stage isolated workspace copies inside $E2E_RUN_DIR so planted runs and
# negative fixtures never mutate the real working tree.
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

WORK_REPO="$E2E_RUN_DIR/work_repo"
stage_refusal_repo "$WORK_REPO"

# Step 1: validate registries/refusals.toml (real repo).
e2e_artifact_step registry_check step1_registry_report.json \
  'exit == 0 && len(violations) == 0' -- \
  "$XTASK" registry-check registries/refusals.toml \
  --repo "$E2E_REPO" \
  --out "$E2E_RUN_DIR/step1_registry_report.json"

# Planted negative run: alter one exit in the committed §31.6 table before step 2.
if [ "${E2E_PLANT:-}" = "hand_edited_table" ]; then
  python3 -I -c '
import sys
p = sys.argv[1]
with open(p, encoding="utf-8") as f:
    text = f.read()
old = "| 6 | Conflict |"
new = "| 7 | Conflict |"
assert old in text, "expected exit 6 row in refusals_exit_table.md"
with open(p, "w", encoding="utf-8") as f:
    f.write(text.replace(old, new, 1))
' "$WORK_REPO/docs/refusals_exit_table.md"
fi

# Step 2: regenerate catalogue, §31.6/§31.7 tables, docs and surface lists; require empty diff.
e2e_artifact_step regenerate_empty_diff step2_regen_report.json \
  'all_equal == true && diff_count == 0' -- \
  "$XTASK" gen-refusals --check \
  --repo "$WORK_REPO" \
  --out "$E2E_RUN_DIR/step2_regen_report.json"

# Build isolated planted fixture repos for Steps 3 and 4.
write_refusals_only_schema() {
  cat > "$1/registries/_schemas.toml" <<'TOML'
[[registry]]
name = "refusals"
files = ["registries/refusals.toml"]
validator = "refusals"
TOML
}

PLANT_TWO_EXITS="$E2E_RUN_DIR/fixtures/two_exits"
mkdir -p "$PLANT_TWO_EXITS/registries"
write_refusals_only_schema "$PLANT_TWO_EXITS"
python3 -I -c '
import sys
src, dst = sys.argv[1], sys.argv[2]
with open(src, encoding="utf-8") as f:
    text = f.read()
old = "code = 608\nfamily = \"GymProtocol\"\nmeaning = \"Commit attempted against a stale actor belief revision; refresh belief state and prepare a fresh proposal.\"\nexit = 6"
new = "code = 608\nfamily = \"GymProtocol\"\nmeaning = \"Commit attempted against a stale actor belief revision; refresh belief state and prepare a fresh proposal.\"\nexit = [6, 3]"
assert old in text, "expected RC-608 exit = 6 row"
with open(dst, "w", encoding="utf-8") as f:
    f.write(text.replace(old, new, 1))
' "$E2E_REPO/registries/refusals.toml" "$PLANT_TWO_EXITS/registries/refusals.toml"

# Step 3: checker on planted two-exit fixture must emit 1 violation naming refusal/one-exit.
e2e_artifact_step planted_two_exits step3_two_exits_report.json \
  'len(violations) == 1 && violations[0].rule == "refusal/one-exit"' -- \
  "$XTASK" registry-check registries/refusals.toml \
  --repo "$PLANT_TWO_EXITS" \
  --out "$E2E_RUN_DIR/step3_two_exits_report.json"

PLANT_ACTOR_720="$E2E_RUN_DIR/fixtures/actor_720"
mkdir -p "$PLANT_ACTOR_720/registries"
write_refusals_only_schema "$PLANT_ACTOR_720"
python3 -I -c '
import sys
src, dst = sys.argv[1], sys.argv[2]
with open(src, encoding="utf-8") as f:
    text = f.read()
old = "code = 720\nfamily = \"PrivateActuation\"\nmeaning = \"Private actuation triggered the hours-of-service must-stop guard on actual duty for a granted movement.\"\nretry = { kind = \"never\" }\ncontexts = [\"actuation\"]\ndisclosure = [\"evaluator\", \"trainer\"]"
new = "code = 720\nfamily = \"PrivateActuation\"\nmeaning = \"Private actuation triggered the hours-of-service must-stop guard on actual duty for a granted movement.\"\nretry = { kind = \"never\" }\ncontexts = [\"actuation\"]\ndisclosure = [\"actor\", \"evaluator\", \"trainer\"]"
assert old in text, "expected RC-720 disclosure row"
with open(dst, "w", encoding="utf-8") as f:
    f.write(text.replace(old, new, 1))
' "$E2E_REPO/registries/refusals.toml" "$PLANT_ACTOR_720/registries/refusals.toml"

# Step 4: checker on planted actor-visible RC-720 fixture must emit 1 violation naming refusal/private-family.
e2e_artifact_step planted_actor_rc720 step4_actor_720_report.json \
  'len(violations) == 1 && violations[0].rule == "refusal/private-family"' -- \
  "$XTASK" registry-check registries/refusals.toml \
  --repo "$PLANT_ACTOR_720" \
  --out "$E2E_RUN_DIR/step4_actor_720_report.json"

# Step 5: verify generated doc page carries distinct RC-608 (exit 6) and RC-610 (exit 3) entries.
e2e_artifact_step doc_rc608_rc610 step5_doc_report.json \
  'rc608_present == true && rc608_exit == 6 && rc610_present == true && rc610_exit == 3 && messages_differ == true' -- \
  "$XTASK" gen-refusals --check-doc \
  --repo "$WORK_REPO" \
  --out "$E2E_RUN_DIR/step5_doc_report.json"

e2e_finish
