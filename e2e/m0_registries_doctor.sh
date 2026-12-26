#!/usr/bin/env bash
# BD-0064 (`frr-kao.2`) e2e: `frr doctor` over the licence-position registry and the policy-matrix seed,
# `xtask registry-check` over the committed and planted registries, the licence resolution known answers,
# and BD-0063's owner-decision calendar check.
#
# Runs under `e2e/lib/runner.sh` (BD-0049, §45.2) and validates through `frr-harness validate-log` (BD-0048).
# CV-8: steps 1-3 are the only `cab_step`s (they run `frr doctor`; their exits are Cab exits checked against
# CV-3, exit 4 = environment). Steps 4-7 run `xtask` as plain child processes; each writes a JSON report that
# an `artifact_step` reads, and the step's verdict is its predicate, never the child's exit.
#
# The runner starts every child in the run directory, and `frr doctor` finds its repository from its working
# directory (the nearest ancestor holding registries/verbs.toml). Steps 1-3 therefore stage registries/ in the
# run directory, adding files and never removing one: verbs.toml and the matrix, then the planted licence
# file, then the committed licence file over it. Every staged file is a byte copy of a committed file, or the
# planted edit of one; their sha256s are in the plan's breakdown.
#
# Steps (denominator 7, bead BD-0064):
#   1. doctor_missing        `frr doctor` with no licence_positions.toml: exit 4 with RC-618 (environment
#                            check failed), the missing file named; the matrix still passes
#   2. doctor_unknown        `frr doctor` whose first `undecided` row reads `maybe`: exit 4 with RC-618,
#                            that row named
#   3. doctor_present        `frr doctor` over the committed bytes of both files: exit 0; licence_positions,
#                            provider_lanes and policy_matrix_seed pass; no environment failure
#   4. registry_committed    registry-check-committed.json over the committed bytes of both files: zero
#                            violations; both files' sha256 equal the committed files'
#   5. registry_planted      registry-check-planted.json over a matrix copy with one cell removed and a licence
#                            copy with two conflicting rows: exactly those two violations
#   6. resolution_fixtures   resolution-fixtures.json from `xtask licence-resolution`: 9 cases, 0 mismatches,
#                            no byte sent on a refusal, the table's published sha256
#   7. calendar              owner-decisions-calendar.json: the committed calendar clean, a copy with OD-07's
#                            date removed giving exactly one violation, naming OD-07
#
# Inputs (the script never invokes cargo): FRR_BIN (default <target>/debug/frr), XTASK_BIN (default
# <target>/debug/xtask), FRR_HARNESS_BIN (the runner's harness).
#
# Planted negative run:
#   E2E_PLANT=accept_missing stages the committed licence file before step 1; expected exit 2 with first
#   failing step 1 (`doctor_missing`): a doctor pass where a registry is missing fails the script.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

case "${E2E_PLANT:-}" in
  ""|accept_missing) ;;
  *)
    echo "[m0_registries_doctor] unknown E2E_PLANT=${E2E_PLANT} (expected unset or accept_missing)" >&2
    exit 3
    ;;
esac

TARGET_BASE="${CARGO_TARGET_DIR:-$E2E_REPO/target}"
case "$TARGET_BASE" in
  /*) ;;
  *) TARGET_BASE="$E2E_REPO/$TARGET_BASE" ;;
esac
FRR="${FRR_BIN:-$TARGET_BASE/debug/frr}"
XTASK="${XTASK_BIN:-$TARGET_BASE/debug/xtask}"
HELPER="$HERE/lib/registries_doctor.py"
REG="$E2E_REPO/registries"

# The published sha256 of fixtures/registries/licence_resolution.toml (BD-0137 cites it; a table change
# updates it here and in frr-verbs/tests/seeds.rs together).
RESOLUTION_SHA256="beaa15dc0177754fb1be0df47b4a1c5c704af1a99f3f5baf720acf87c01cbf96"

sha() { python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"; }
_json() { printf '%s' "$1" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))'; }

# The clean environment every frr child inherits; the state directory exists, so the only environment
# findings doctor can raise here are the registries'.
WORK="$E2E_RUN_DIR/work"
mkdir -p "$WORK/home" "$WORK/state/frr" "$WORK/config"
export HOME="$WORK/home" XDG_STATE_HOME="$WORK/state" XDG_CONFIG_HOME="$WORK/config"
unset FRR_ROBOT

# Doctor's staged repository (the run directory) and the registry-check trees (registry-check takes --repo).
DOC="$E2E_RUN_DIR/registries"
T_COMMITTED="$WORK/tree_committed"; T_PLANTED="$WORK/tree_planted"; T_CAL="$WORK/tree_calendar"
mkdir -p "$DOC" "$T_COMMITTED/registries" "$T_PLANTED/registries" "$T_CAL/docs/delivery"
cp "$REG/verbs.toml" "$REG/policy_matrix.toml" "$DOC/"
if [ "${E2E_PLANT:-}" = "accept_missing" ]; then
  cp "$REG/licence_positions.toml" "$DOC/"
fi
UNKNOWN_ROW=$(python3 -I "$HELPER" plant-unknown "$REG/licence_positions.toml" "$WORK/licence_unknown.toml")
for t in "$T_COMMITTED" "$T_PLANTED"; do
  python3 -I "$HELPER" schemas "$REG/_schemas.toml" "$t/registries/_schemas.toml"
done
cp "$REG/licence_positions.toml" "$REG/policy_matrix.toml" "$T_COMMITTED/registries/"
python3 -I "$HELPER" plant-conflict "$REG/licence_positions.toml" "$T_PLANTED/registries/licence_positions.toml"
python3 -I "$HELPER" plant-cell "$REG/policy_matrix.toml" "$T_PLANTED/registries/policy_matrix.toml"
python3 -I "$HELPER" plant-od07 "$E2E_REPO/docs/delivery/owner_decisions.md" "$T_CAL/docs/delivery/owner_decisions.md"
LSHA=$(sha "$REG/licence_positions.toml")
MSHA=$(sha "$REG/policy_matrix.toml")

P1='data.summary.licence_positions == "pass" && data.summary.provider_lanes == "pass" && data.summary.policy_matrix_seed == "pass" && data.summary.environment_fail == 0'
P2='data.summary.licence_positions == "fail" && data.summary.licence_positions_detail == "registries/licence_positions.toml is missing" && data.summary.policy_matrix_seed == "pass"'
P3="data.summary.licence_positions == \"fail\" && data.summary.licence_positions_row == $UNKNOWN_ROW && data.summary.policy_matrix_seed == \"pass\""
P4="len(violations) == 0 && len(files) == 2 && files[0].file == \"registries/licence_positions.toml\" && files[0].digest == \"$LSHA\" && files[1].file == \"registries/policy_matrix.toml\" && files[1].digest == \"$MSHA\""
P5='len(violations) == 2 && violations[0].rule == "licence_positions_unique_scope" && violations[0].path == "registries/licence_positions.toml" && violations[1].rule == "policy_matrix_cell_count" && violations[1].path == "registries/policy_matrix.toml"'
P6="cases_total == 9 && mismatches == 0 && refused_bytes_sent == 0 && fixture_sha256 == \"$RESOLUTION_SHA256\""
P7='len(committed.violations) == 0 && len(planted.violations) == 1 && planted.violations[0].rule == "registry/owner-decisions" && len(planted.od_violations) == 1 && planted.od_violations[0] == "OD-07"'

cab() { # step expected_exit expected_refusal|- predicate
  local r=""
  [ "$3" != "-" ] && r=", \"expected_refusal\": \"$3\""
  printf '{ "step": "%s", "kind": "cab_step", "required": true, "expected_exit": %s%s, "predicate": %s }' "$1" "$2" "$r" "$(_json "$4")"
}
art() { # step object predicate
  printf '{ "step": "%s", "kind": "artifact_step", "required": true, "object": "%s", "predicate": %s }' "$1" "$2" "$(_json "$3")"
}

e2e_plan --spec - <<JSON
{
  "bead": "BD-0064",
  "breakdown": { "licence_sha256": "$LSHA", "matrix_sha256": "$MSHA", "resolution_sha256": "$RESOLUTION_SHA256", "unknown_row": $UNKNOWN_ROW, "plant": "${E2E_PLANT:-none}" },
  "steps": [
    $(cab doctor_missing 4 RC-618 "$P2"),
    $(cab doctor_unknown 4 RC-618 "$P3"),
    $(cab doctor_present 0 - "$P1"),
    $(art registry_committed registry-check-committed.json "$P4"),
    $(art registry_planted registry-check-planted.json "$P5"),
    $(art resolution_fixtures resolution-fixtures.json "$P6"),
    $(art calendar owner-decisions-calendar.json "$P7")
  ]
}
JSON

e2e_cab_step doctor_missing -- "$FRR" doctor
cp "$WORK/licence_unknown.toml" "$DOC/licence_positions.toml"
e2e_cab_step doctor_unknown -- "$FRR" doctor
cp "$REG/licence_positions.toml" "$DOC/licence_positions.toml"
e2e_cab_step doctor_present -- "$FRR" doctor

e2e_artifact_step registry_committed registry-check-committed.json "$P4" -- \
  "$XTASK" registry-check registries --repo "$T_COMMITTED" --out "$E2E_RUN_DIR/registry-check-committed.json"
e2e_artifact_step registry_planted registry-check-planted.json "$P5" -- \
  "$XTASK" registry-check registries --repo "$T_PLANTED" --out "$E2E_RUN_DIR/registry-check-planted.json"
e2e_artifact_step resolution_fixtures resolution-fixtures.json "$P6" -- \
  "$XTASK" licence-resolution fixtures/registries/licence_resolution.toml --repo "$E2E_REPO" --out "$E2E_RUN_DIR/resolution-fixtures.json"
e2e_artifact_step calendar owner-decisions-calendar.json "$P7" -- \
  python3 -I "$HELPER" calendar "$E2E_RUN_DIR/owner-decisions-calendar.json" "$E2E_REPO" "$T_CAL" -- "$XTASK"

e2e_finish
