#!/usr/bin/env bash
# BD-0053 (`frr-98u.2`) e2e: the `frr` Cab contract at M0 on the real binary, with no mocks.
#
# Runs under `e2e/lib/runner.sh` (BD-0049, §45.2) and validates through `frr-harness validate-log`
# (BD-0048). Every `cab_step` runs one `frr` command; its exit is checked against CV-3 and its single
# stdout envelope against the step's predicate (CV-8). The environment is clean: a fresh HOME,
# XDG_STATE_HOME and XDG_CONFIG_HOME under the run directory, FRR_ROBOT unset, no frrd, and stdout
# captured by the runner, so robot mode is the default.
#
# Steps (denominator 15, bead BD-0053):
#    1. runner_setup        `frr --version`: exit 0; host (OS and arch) and the binary's sha256 are in
#                           the plan's breakdown
#    2. verbs               `frr verbs`: every registry row, each cluster <= 7
#    3. verbs_decide        `frr verbs --cluster decide`: exactly the decide rows, <= 7
#    4. help                `frr --help`: the same data as step 2 (digest compared in step 15)
#    5. verb_help           `frr decide propose --help`: two examples, refusals with repairs, modes
#    6. robot_docs_budget   `frr robot-docs --max-tokens 2000`: truncated, est_tokens <= 2000, omitted[]
#    7. mutating_refused    `frr decide commit dp:x --expect-rev 1`: exit 4, RC-612, retry after
#    8. release_approve     `frr release approve d:x`: exit 7, RC-312
#    9. authority_mint      `frr authority mint`: exit 7, RC-312
#   10. unknown_verb        `frr no-such-verb`: exit 2, no refusal code
#   11. consolidated        `frr src promote`: exit 2, no refusal code, one intent naming src.admit --promote
#   12. doctor              `frr doctor`: exit 4, RC-618 (the fresh state home has no frr directory); MCP, TUI and
#                           annex parity are missing-capability; one asupersync package for frr
#   13. doctor_plan         `frr doctor plan`: exit 0, one repair under one digest
#   14. doctor_apply_other  `frr doctor apply <zeros>`: exit 6, RC-632, nothing executed
#   15. envelopes           every captured stdout is one envelope with the four flags and
#                           effect.execution_authorized false; 14 byte-exact output digests;
#                           14 complete, byte-verified diagnostics; no envelope on stderr; no exit 1; steps 2
#                           and 4 carry the same data_digest; the refused apply created nothing
#
# Inputs (the script never invokes cargo):
#   FRR_BIN   the frr binary (default: $CARGO_TARGET_DIR/debug/frr)
#
# Planted negative run:
#   E2E_PLANT=wrong_refusal declares step 7 with RC-613; expected exit 2 with first failing step 7
#   (`mutating_refused`).
set -euo pipefail

CALLER_PWD="$(pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

# A relative CARGO_TARGET_DIR can yield a relative runner path. Pin it
# before the artifact producer changes working directory to the run.
case "$E2E_HARNESS" in
  /*) ;;
  *) export FRR_HARNESS_BIN="$CALLER_PWD/$E2E_HARNESS" ;;
esac

case "${E2E_PLANT:-}" in
  ""|wrong_refusal) ;;
  *)
    echo "[m0_cab_cli] unknown E2E_PLANT=${E2E_PLANT} (expected unset or wrong_refusal)" >&2
    exit 3
    ;;
esac

TARGET_BASE="${CARGO_TARGET_DIR:-$E2E_REPO/target}"
case "$TARGET_BASE" in
  /*) ;;
  *) TARGET_BASE="$E2E_REPO/$TARGET_BASE" ;;
esac
case "${FRR_BIN:-}" in
  "") FRR="$TARGET_BASE/debug/frr" ;;
  /*) FRR="$FRR_BIN" ;;
  *) FRR="$CALLER_PWD/$FRR_BIN" ;;
esac
HELPER="$HERE/lib/cab_cli.py"

# The clean environment every frr child inherits.
WORK="$E2E_RUN_DIR/work"
mkdir -p "$WORK/home" "$WORK/state" "$WORK/config"
export HOME="$WORK/home" XDG_STATE_HOME="$WORK/state" XDG_CONFIG_HOME="$WORK/config"
unset FRR_ROBOT

# Every child runs in E2E_RUN_DIR. Use the same checkout inputs there even
# when an external output volume has no enclosing Cargo.lock or registries.
DOCTOR_INPUTS=$(python3 -IB "$HELPER" prepare-doctor "$E2E_RUN_DIR") || exit 3
NVERBS=$(grep -c '^\[\[verb\]\]' "$E2E_RUN_DIR/registries/verbs.toml")
NDECIDE=$(grep -c '^cluster = "decide"' "$E2E_RUN_DIR/registries/verbs.toml")
BIN_SHA=$(python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$FRR" || echo missing)
HOST="$(uname -s) $(uname -m)"
ZEROS=$(printf '0%.0s' $(seq 1 64))
REFUSAL7="RC-612"
[ "${E2E_PLANT:-}" = "wrong_refusal" ] && REFUSAL7="RC-613"

_json() { printf '%s' "$1" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))'; }

P1="data.registry_verbs == $NVERBS"
P2="data.count == $NVERBS && len(data.verbs) == $NVERBS && data.max_cluster <= 7"
P3="data.count == $NDECIDE && data.count <= 7"
P4="data.count == $NVERBS"
P5='len(data.examples) == 2 && len(data.refusals) >= 1 && len(data.modes) >= 1 && len(next_actions) >= 1'
P6='budget.truncated == true && budget.est_tokens <= 2000 && len(budget.omitted) > 0'
P7='refusal.retry.kind == "after" && len(warnings) == 1'
P10='data.error == "unknown_verb"'
P11='data.error == "consolidated_spelling" && data.hint_verb == "src.admit" && data.hint_flag == "--promote" && len(next_actions) == 1'
P12='data.summary.parity_mcp == "missing-capability" && data.summary.parity_tui == "missing-capability" && data.summary.parity_annex == "missing-capability" && data.summary.asupersync_packages == 1'
P13='len(data.plan) == 1'
P14='len(data.executed) == 0'
P15='envelopes == 14 && verified_digests == 14 && verified_stderr == 14 && len(capture_errors) == 0 && bad_lines == 0 && flags_true == 0 && exit_one == 0 && stderr_envelopes == 0 && help_digest_equal == true && apply_executed == false'

cab() { # step expected_exit expected_refusal|- predicate
  local r=""
  [ "$3" != "-" ] && r=", \"expected_refusal\": \"$3\""
  printf '{ "step": "%s", "kind": "cab_step", "required": true, "expected_exit": %s%s, "predicate": %s },\n' "$1" "$2" "$r" "$(_json "$4")"
}

# Feed the expanded plan while the runner reads. A large here-document
# can fill the pipe before Bash starts the reader on macOS.
cab_plan() {
  printf '{"bead":"BD-0053","breakdown":{"host":"%s","frr_sha256":"%s","registry_verbs":%s,"plant":"%s","doctor_inputs_sha256":%s},"steps":[\n' \
    "$HOST" "$BIN_SHA" "$NVERBS" "${E2E_PLANT:-none}" "$DOCTOR_INPUTS"
  cab runner_setup 0 - "$P1"
  cab verbs 0 - "$P2"
  cab verbs_decide 0 - "$P3"
  cab help 0 - "$P4"
  cab verb_help 0 - "$P5"
  cab robot_docs_budget 0 - "$P6"
  cab mutating_refused 4 "$REFUSAL7" "$P7"
  cab release_approve 7 RC-312 'len(warnings) == 1'
  cab authority_mint 7 RC-312 'len(warnings) == 1'
  cab unknown_verb 2 - "$P10"
  cab consolidated 2 - "$P11"
  cab doctor 4 RC-618 "$P12"
  cab doctor_plan 0 - "$P13"
  cab doctor_apply_other 6 RC-632 "$P14"
  printf '{"step":"envelopes","kind":"artifact_step","required":true,"object":"envelopes.json","predicate":%s}]}\n' "$(_json "$P15")"
}
e2e_plan --spec - < <(cab_plan)

e2e_cab_step runner_setup -- "$FRR" --version
e2e_cab_step verbs -- "$FRR" verbs
e2e_cab_step verbs_decide -- "$FRR" verbs --cluster decide
e2e_cab_step help -- "$FRR" --help
e2e_cab_step verb_help -- "$FRR" decide propose --help
e2e_cab_step robot_docs_budget -- "$FRR" robot-docs --max-tokens 2000
e2e_cab_step mutating_refused -- "$FRR" decide commit dp:x --expect-rev 1
e2e_cab_step release_approve -- "$FRR" release approve d:x
e2e_cab_step authority_mint -- "$FRR" authority mint
e2e_cab_step unknown_verb -- "$FRR" no-such-verb
e2e_cab_step consolidated -- "$FRR" src promote
e2e_cab_step doctor -- "$FRR" doctor
e2e_cab_step doctor_plan -- "$FRR" doctor plan
e2e_cab_step doctor_apply_other -- "$FRR" doctor apply "$ZEROS"
e2e_artifact_step envelopes envelopes.json "$P15" -- \
  python3 -I "$HELPER" envelopes "$E2E_RUN_DIR" "$XDG_STATE_HOME/frr" "$E2E_RUN_DIR/envelopes.json"

e2e_finish
