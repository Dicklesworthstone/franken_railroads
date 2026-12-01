#!/usr/bin/env bash
# BD-0005.1 e2e: `cargo xtask registry-check docs/delivery` over fixture
# ledgers built in the run directory from the committed clean fixture
# (xtask/fixtures/ledger/clean/) and the real docs/delivery/_template/.
#
# Steps (declared in plan.json before any step runs; denominator 5). Each
# runs the checker as a plain child process (CV-8) and judges its
# report.json; the child's exit is a diagnostic only.
#   1. clean_ledger            the clean ledger: no violation
#   2. planted_undeclared_key  case 3: `…-archive-v2.md` under an undeclared key
#   3. planted_wrong_filer     case 17: two `m1-floor` records not BD-0120's
#   4. planted_key_table_edit  case 18 head B: `[keys.m0-spike]` rewritten
#                              relative to its base
#   5. deterministic           a second run over step 1's tree: the same
#                              report digest
#
# Inputs: XTASK_BIN (default <repo>/target/debug/xtask). A real run refuses a
# plant build of the checker.
#
# Planted negative: E2E_PLANT=filer_check_off runs a checker built with
# `--features plant-filer-check-off` (the "skip the filer comparison"
# mutant; its report says "plant"); the run must exit 2 with first failing
# step planted_wrong_filer.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
source "$HERE/lib/week0_runner.sh"

XTASK="${XTASK_BIN:-$W0_REPO/target/debug/xtask}"
# Steps run in the run directory: resolve the binary first.
[ -x "$XTASK" ] && XTASK="$(cd "$(dirname "$XTASK")" && pwd)/$(basename "$XTASK")"
FIXTURE="$W0_REPO/xtask/fixtures/ledger/clean"
TEMPLATES="$W0_REPO/docs/delivery/_template"
TREES="$W0_RUN_DIR/trees"
ARCHIVE_DIR="docs/delivery/gates/GATE-SRC-EP724-ARCHIVE"
KERN_DIR="docs/delivery/gates/GATE-KERN-1"
LINK="docs/delivery/receipts/BD-0010/2026-12-30-week0_archive_verify.json"
mkdir -p "$TREES"

fault() { echo "[w0_ledger_check] $*" >&2; exit 3; }

[ -x "$XTASK" ] || fault "no checker at $XTASK (set XTASK_BIN)"

new_tree() {
  local t="$TREES/$1"
  [ ! -e "$t" ] || fault "tree $t exists"
  mkdir -p "$t"
  cp -R "$FIXTURE/." "$t/"
  cp -R "$TEMPLATES" "$t/docs/delivery/_template"
}

# record <gate> <check> <date> <filer>: a complete gate record.
record() {
  # printf, not a heredoc: a heredoc over the host pipe buffer blocks bash
  # (macOS shrinks pipes to 512 bytes under pipe-memory pressure).
  printf '%s\n' "+++
gate = \"$1\"
spec = \"sha256:1111111111111111111111111111111111111111111111111111111111111111\"
check = \"$2\"
kind = \"Integrity\"
commit = \"889398b\"
inputs = []
measured = []
measured_by = \"w0_ledger_check\"
date = \"$3\"
verdict = \"Pass\"
filer = \"$4\"
reviewer = \"fixture reviewer\"
owner_row = \"§0 $1\"
evidence_links = [\"$LINK\"]

[scope]
Profile = \"core/reference\"

[execution]
tool = \"e2e/w0_ledger_check.sh\"
config = \"\"
fixture = \"\"
result = \"exit 0\"

[evidence]
path = \"$LINK\"
sha256 = \"sha256:3333333333333333333333333333333333333333333333333333333333333333\"

[denominator]
unit = \"targets\"
count = 1
dependence_unit = \"target\"
+++

planted record"
}

KERN_HEAD='gate = "GATE-KERN-1"
owner_row = "§0 GATE-KERN-1"
'
m0_spike() {
  printf '\n[keys.m0-spike]\nfiler = "BD-0059"\nkind = "Integrity"\ncriterion = "%s"\nsince = "2026-12-01"\n' "$1"
}
M1_FLOOR='
[keys.m1-floor]
filer = "BD-0120"
kind = "Integrity"
criterion = "the M1 kernel floor"
since = "2026-12-02"
'

# file_into <tree> <rel>: index a planted file with the checker's own helper.
file_into() {
  local t="$TREES/$1" idx="$TREES/$1/docs/delivery/_index.jsonl" before after
  before=$(wc -l < "$idx")
  "$XTASK" registry-check docs/delivery --repo "$t" --out "$t/.index-report.json" --index "$t/$2" \
    > /dev/null 2> "$t/.index.log" || true
  after=$(wc -l < "$idx")
  [ "$after" -eq $((before + 1)) ] || fault "could not index $2 in $1: $(cat "$t/.index.log")"
}

# The clean ledger, case 3, case 17 and case 18 (base and head B).
new_tree clean
new_tree undeclared
record GATE-SRC-EP724-ARCHIVE archive-v2 2026-12-30 BD-0011 > "$TREES/undeclared/$ARCHIVE_DIR/2026-12-30-archive-v2.md"
file_into undeclared "$ARCHIVE_DIR/2026-12-30-archive-v2.md"
new_tree filer
printf '%s%s%s' "$KERN_HEAD" "$(m0_spike 'the M0 kernel spike')" "$M1_FLOOR" > "$TREES/filer/registries/gate_keys/GATE-KERN-1.toml"
mkdir -p "$TREES/filer/$KERN_DIR"
record GATE-KERN-1 m1-floor 2026-12-10 BD-0059 > "$TREES/filer/$KERN_DIR/2026-12-10-m1-floor.md"
record GATE-KERN-1 m1-floor 2026-12-11 BD-0120 | grep -v '^filer = ' > "$TREES/filer/$KERN_DIR/2026-12-11-m1-floor.md"
record GATE-KERN-1 m1-floor 2026-12-12 BD-0120 > "$TREES/filer/$KERN_DIR/2026-12-12-m1-floor.md"
for d in 10 11 12; do file_into filer "$KERN_DIR/2026-12-$d-m1-floor.md"; done
new_tree keys-base
printf '%s%s\n' "$KERN_HEAD" "$(m0_spike 'the M0 kernel spike')" > "$TREES/keys-base/registries/gate_keys/GATE-KERN-1.toml"
new_tree keys-b
printf '%s%s%s' "$KERN_HEAD" "$(m0_spike 'any kernel spike')" "$M1_FLOOR" > "$TREES/keys-b/registries/gate_keys/GATE-KERN-1.toml"

# The checker build must match the run: a plant build only for the plant.
"$XTASK" registry-check docs/delivery --repo "$TREES/clean" --out "$W0_RUN_DIR/probe.json" > /dev/null 2>&1 || true
plant=$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1])).get("plant", ""))' "$W0_RUN_DIR/probe.json") \
  || fault "the checker wrote no report"
case "${E2E_PLANT:-}" in
  "") [ -z "$plant" ] || fault "$XTASK is a plant build ($plant); a real run needs the real checker" ;;
  filer_check_off) [ "$plant" = filer_check_off ] || fault "E2E_PLANT=filer_check_off needs XTASK_BIN built with --features plant-filer-check-off" ;;
  *) fault "unknown E2E_PLANT=${E2E_PLANT}" ;;
esac

# Step 5 compares the two reports' digests in a small object of its own.
PAIR_PY='import hashlib, json, sys
d = lambda p: "sha256:" + hashlib.sha256(open(p, "rb").read()).hexdigest()
json.dump({"first": d(sys.argv[1]), "second": d(sys.argv[2])}, open(sys.argv[3], "w"))'

P1='violations == 0 && records == 2 && uses == 1 && events == 1 && receipts == 2'
P2="undeclared_keys == 1 && wrong_filers == 0 && violations == 1 && first_path == \"$ARCHIVE_DIR/2026-12-30-archive-v2.md\""
P3="wrong_filers == 2 && undeclared_keys == 0 && violations == 2 && first_path == \"$KERN_DIR/2026-12-10-m1-floor.md\" && last_path == \"$KERN_DIR/2026-12-11-m1-floor.md\""
P4='key_table_mutations == 1 && violations == 1 && first_detail == "[keys.m0-spike] changed: criterion"'
P5='first == second'

w0_plan BD-0005.1 \
  clean_ledger clean/report.json "$P1" \
  planted_undeclared_key undeclared/report.json "$P2" \
  planted_wrong_filer filer/report.json "$P3" \
  planted_key_table_edit keys-b/report.json "$P4" \
  deterministic determinism.json "$P5"

w0_artifact_step clean_ledger clean/report.json "$P1" -- "$XTASK" registry-check docs/delivery --repo "$TREES/clean" --out clean/report.json
w0_artifact_step planted_undeclared_key undeclared/report.json "$P2" -- "$XTASK" registry-check docs/delivery --repo "$TREES/undeclared" --out undeclared/report.json
w0_artifact_step planted_wrong_filer filer/report.json "$P3" -- "$XTASK" registry-check docs/delivery --repo "$TREES/filer" --out filer/report.json
w0_artifact_step planted_key_table_edit keys-b/report.json "$P4" -- "$XTASK" registry-check docs/delivery --repo "$TREES/keys-b" --base "$TREES/keys-base" --out keys-b/report.json
w0_artifact_step deterministic determinism.json "$P5" -- bash -c \
  '"$0" registry-check docs/delivery --repo "$1" --out again/report.json; python3 -I -c "$2" clean/report.json again/report.json determinism.json' \
  "$XTASK" "$TREES/clean" "$PAIR_PY"
w0_finish
