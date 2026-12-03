#!/usr/bin/env bash
# BD-0016 (`frr-877.5`) e2e: frozen quantity, money, FX, coordinate, calendar,
# elapsed-time and metamorphic core-substrate fixtures on the host ISA.
#
# Runs under `e2e/lib/runner.sh` (BD-0049, §45.2) and validates through
# `frr-harness validate-log` (BD-0048). All 17 cases are `artifact_step`
# records (CV-8: plain child processes; exit codes are never checked against CV-3).
#
# Planted negative run:
#   E2E_PLANT=leg_rounding executes the `mut-leg-rounding` build of `core_fixtures`;
#   expected exit 2 with first failing step 1 (`case_01`).
#
# Environment overrides:
#   CORE_FIXTURES_BIN               explicit path to compiled `core_fixtures` test binary
#   CORE_FIXTURES_LEG_ROUNDING_BIN  explicit path to `mut-leg-rounding` compiled binary
#   FRR_CORE_FIXTURES_FILE          optional fixture file override (default committed cases_v1.toml)
set -euo pipefail

CALLER_PWD="$(pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

case "${E2E_PLANT:-}" in
  ""|leg_rounding)
    ;;
  *)
    echo "[m0_core_fixtures] unknown E2E_PLANT=${E2E_PLANT} (expected unset or leg_rounding)" >&2
    exit 3
    ;;
esac

TARGET_BASE="${CARGO_TARGET_DIR:-$E2E_REPO/target}"
case "$TARGET_BASE" in
  /*) ;;
  *) TARGET_BASE="$E2E_REPO/$TARGET_BASE" ;;
esac

_abs_path() {
  case "$1" in
    /*) printf '%s\n' "$1" ;;
    *)  printf '%s/%s\n' "$CALLER_PWD" "$1" ;;
  esac
}

_newest_core_fixtures_bin() {
  local profile_dir="$1"
  local best=""
  local cand
  if [ ! -d "$profile_dir" ]; then
    return 0
  fi
  for cand in \
    "$profile_dir"/deps/core_fixtures-* \
    "$profile_dir"/build/frr-core/*/out/core_fixtures-*
  do
    [ -e "$cand" ] || continue
    case "$cand" in
      *.d|*.dSYM|*.rlib|*.rmeta|*.o) continue ;;
    esac
    if [ -f "$cand" ] && [ -x "$cand" ]; then
      if [ -z "$best" ] || [ "$cand" -nt "$best" ]; then
        best="$cand"
      fi
    fi
  done
  if [ -n "$best" ]; then
    printf '%s\n' "$best"
  fi
}

_host_triple=""
case "$(uname -s)-$(uname -m)" in
  Darwin-arm64)  _host_triple="aarch64-apple-darwin" ;;
  Darwin-x86_64) _host_triple="x86_64-apple-darwin" ;;
  Linux-x86_64)  _host_triple="x86_64-unknown-linux-gnu" ;;
  Linux-aarch64) _host_triple="aarch64-unknown-linux-gnu" ;;
esac

# Resolve compiled test binary without invoking cargo inside the script.
# If missing, do NOT exit before e2e_plan: step 1 invokes the missing path
# through e2e_artifact_step so frr-harness records a genuine runner_fault
# (phase "launch") and exits 3.
CORE_BIN=""
if [ "${E2E_PLANT:-}" = "leg_rounding" ]; then
  if [ -n "${CORE_FIXTURES_LEG_ROUNDING_BIN:-}" ]; then
    CORE_BIN="$(_abs_path "$CORE_FIXTURES_LEG_ROUNDING_BIN")"
  elif [ -n "${CORE_FIXTURES_BIN:-}" ]; then
    CORE_BIN="$(_abs_path "$CORE_FIXTURES_BIN")"
  else
    for _dir in \
      "$TARGET_BASE/mut-leg-rounding/debug" \
      ${_host_triple:+"$TARGET_BASE/mut-leg-rounding/$_host_triple/debug"} \
      "$TARGET_BASE/mut-leg-rounding/release" \
      "$E2E_REPO/target/mut-leg-rounding/debug"
    do
      _found="$(_newest_core_fixtures_bin "$_dir")"
      if [ -n "$_found" ]; then
        if [ -z "$CORE_BIN" ] || [ "$_found" -nt "$CORE_BIN" ]; then
          CORE_BIN="$_found"
        fi
      fi
    done
    if [ -z "$CORE_BIN" ]; then
      CORE_BIN="$TARGET_BASE/mut-leg-rounding/debug/deps/core_fixtures-missing"
    fi
  fi
else
  if [ -n "${CORE_FIXTURES_BIN:-}" ]; then
    CORE_BIN="$(_abs_path "$CORE_FIXTURES_BIN")"
  else
    for _dir in \
      "$TARGET_BASE/debug" \
      ${_host_triple:+"$TARGET_BASE/$_host_triple/debug"} \
      "$TARGET_BASE/release" \
      ${_host_triple:+"$TARGET_BASE/$_host_triple/release"} \
      "$E2E_REPO/target/debug" \
      "$E2E_REPO/target/alt/debug"
    do
      _found="$(_newest_core_fixtures_bin "$_dir")"
      if [ -n "$_found" ]; then
        if [ -z "$CORE_BIN" ] || [ "$_found" -nt "$CORE_BIN" ]; then
          CORE_BIN="$_found"
        fi
      fi
    done
    if [ -z "$CORE_BIN" ]; then
      CORE_BIN="$TARGET_BASE/debug/deps/core_fixtures-missing"
    fi
  fi
fi

# Bound digests from §39.10 independent Python/b3sum oracle (fixtures/core_fixtures/cases_v1.toml).
FIXTURE_SET_DIGEST="471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6"

P01='passed == true && fixture_set_digest == "471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6" && fixture_digest == "f0d8f034478efd93cfd5f6c69c134ce6a2d72ecd4858c39824d8b6dc10bb3dea" && outcome_digest == "bf1cfca224f41c6bb2c949b3d9bbd20efcd0e66e8dd5727b322e5aa413d49a48"'
P02='passed == true && fixture_set_digest == "471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6" && fixture_digest == "1edd00ae865123e087cf4135c9b7682fb6a58c32ff6643410ae52f77d9a90956" && outcome_digest == "bc1bd608f6cdcf435e99800773f0be5a88df0afcfd0e9f482a78fb4977711c8f"'
P03='passed == true && fixture_set_digest == "471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6" && fixture_digest == "0d1f71a43dece9b977e9459492d809a3535cf2183cbf00e14eedfa7bdfe4322c" && outcome_digest == "7660340813a0e18cee982ea617553210e2294e17e56b6b94a24b7e885d82fb59"'
P04='passed == true && fixture_set_digest == "471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6" && fixture_digest == "f2537856abccfebf7f9ded397b416cf062439f82771ba0be502566c9672eb0f4" && outcome_digest == "7a4e80bd4e36d8f24b07023c14d5ee3929c2b114983949bd02439d50ed022fa3"'
P05='passed == true && fixture_set_digest == "471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6" && fixture_digest == "e81eefb555784dfd38645619b77b7d595d49280088debb3d8f7192914ab17ba0" && outcome_digest == "b1cc425fa9faa234e032ff2b8eaae2c920916cb8365a1ba9ef1eb00c538ea17f"'
P06='passed == true && fixture_set_digest == "471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6" && fixture_digest == "6c9d28e303dc2f20c2aba3706b11df88afc59f615a72dc0d483c0ae41137324b" && outcome_digest == "74f5fdbb4e3e99fb3fc6e8710118235fcf1e74c997623e566af15812ea8e9fce"'
P07='passed == true && fixture_set_digest == "471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6" && fixture_digest == "e2f7c78ac2c8d937df6c5444048a9a61caca88cda75383a9db21854815ccfaf3" && outcome_digest == "49c606327806b30d2086ac61350370dab10f3ee84ce44935fe4a4a441dd76f6a"'
P08='passed == true && fixture_set_digest == "471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6" && fixture_digest == "e9554ae9551ffff42827ec9f1f3ce65b3b4651ccbad0b947ea4f0f46997b5736" && outcome_digest == "e9742a0774a4d160a728b538cb157c0d502be61c15a49a6d6e7a77cce63f8de4" && len(refusal_codes) == 1 && refusal_codes[0] == "RC-532"'
P09='passed == true && fixture_set_digest == "471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6" && fixture_digest == "2396b4a437a194411425d5bccd07ce8dc6db8846a439efa7f2a9fed1fc2e19df" && outcome_digest == "09c2e3c2d4dbe0da59c105a6466392c21b9858e9fb25399da56486aba4535177"'
P10='passed == true && fixture_set_digest == "471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6" && fixture_digest == "6f88def1783ee9d58c65dd5415da18fba6a8ae6ddd7e9f4f177ef2ebb4b4843d" && outcome_digest == "929b80068bb50aaf2d2152c2b0268fc40b05e2b4280d2367e96b29508ab8bd71"'
P11='passed == true && fixture_set_digest == "471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6" && fixture_digest == "218f6ee0a1c3684c4ffa9dc04a93fc38341dbed80ea1906ba22018696d28d6ef" && outcome_digest == "a96c4bec2b951d9a1ce8d1481481dfeeb102f5fdbf7d1f25b685af7276ba978f" && len(refusal_codes) == 1 && refusal_codes[0] == "RC-106"'
P12='passed == true && fixture_set_digest == "471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6" && fixture_digest == "dfa4b4a219b4b7f76918741b95cf81c0ce0f15641dc3b952d3a5b67d9c4d061c" && outcome_digest == "c8945953e6438877e2d31dc4492363bba665a9eb16cdb481a27b8f4b64dd5dda"'
P13='passed == true && fixture_set_digest == "471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6" && fixture_digest == "c5351c194d89a644fe900174b291ee72992e2fb71600400468704cbf76c9b629" && outcome_digest == "27bd2dcc85e9a82f9cd4e78e8a233244296b5284a3615893df8f2c9ceb16982f" && len(refusal_codes) == 1 && refusal_codes[0] == "RC-106"'
P14='passed == true && fixture_set_digest == "471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6" && fixture_digest == "c5aaaa9ae6c32c5fa6a9d776b800e5c0a3eea84f42511b6bcbdb3b18948e3dd1" && outcome_digest == "22c2be1ca95b567c3749e73ed25f2b9f74b0e9735d9644e1b456b90ab9c9a3dd" && len(refusal_codes) == 1 && refusal_codes[0] == "RC-530"'
P15='passed == true && fixture_set_digest == "471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6" && fixture_digest == "76ac9d4bd93fcbf8ab33dc6f82d8851d3874da572fd12837eeb8b1c68cab2e16" && outcome_digest == "cb8a4218a436a3fdaa1a13f7e77f7f6823fb4cf8209ff7689ade9447beab2611"'
P16='passed == true && fixture_set_digest == "471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6" && fixture_digest == "cf925f3e846c3cb9e8ca3a8aa3dc8b00381c559c3c2a50cb2362bd0520b38c23" && outcome_digest == "931cc026e754018ca2f14fbc835a6a4888f0826e67402a339df7cc9f8fa79f4d" && len(refusal_codes) == 1 && refusal_codes[0] == "RC-530"'
P17='passed == true && fixture_set_digest == "471b53a208dc7b9ea0058acd4cadfb422c2d6a18b5e2eb81a1abcfb7a0dda2a6" && fixture_digest == "ed78c9dbecafe9b7b88735b4b42f0c882909848c60d555349e38acef4d5d3a9d" && outcome_digest == "868fa99d947d28a9734234df8aae99386c4cc23fcc0285c22b8e98e9628f85a7"'

# Bind all 17 steps, fixture-set digest, per-case fixture digests, and expected
# outcome digests in plan.json BEFORE any step runs (denominator 17, bead BD-0016).
e2e_plan --spec - <<JSON
{
  "bead": "BD-0016",
  "breakdown": {
    "fixture_set_digest": "$FIXTURE_SET_DIGEST",
    "families": {
      "quantities": 7,
      "money_fx": 3,
      "coordinates": 3,
      "calendars_clock": 3,
      "metamorphic": 1
    }
  },
  "steps": [
    { "step": "case_01", "kind": "artifact_step", "required": true, "object": "reports/case_01.json", "predicate": $(printf '%s' "$P01" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))') },
    { "step": "case_02", "kind": "artifact_step", "required": true, "object": "reports/case_02.json", "predicate": $(printf '%s' "$P02" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))') },
    { "step": "case_03", "kind": "artifact_step", "required": true, "object": "reports/case_03.json", "predicate": $(printf '%s' "$P03" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))') },
    { "step": "case_04", "kind": "artifact_step", "required": true, "object": "reports/case_04.json", "predicate": $(printf '%s' "$P04" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))') },
    { "step": "case_05", "kind": "artifact_step", "required": true, "object": "reports/case_05.json", "predicate": $(printf '%s' "$P05" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))') },
    { "step": "case_06", "kind": "artifact_step", "required": true, "object": "reports/case_06.json", "predicate": $(printf '%s' "$P06" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))') },
    { "step": "case_07", "kind": "artifact_step", "required": true, "object": "reports/case_07.json", "predicate": $(printf '%s' "$P07" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))') },
    { "step": "case_08", "kind": "artifact_step", "required": true, "object": "reports/case_08.json", "predicate": $(printf '%s' "$P08" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))') },
    { "step": "case_09", "kind": "artifact_step", "required": true, "object": "reports/case_09.json", "predicate": $(printf '%s' "$P09" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))') },
    { "step": "case_10", "kind": "artifact_step", "required": true, "object": "reports/case_10.json", "predicate": $(printf '%s' "$P10" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))') },
    { "step": "case_11", "kind": "artifact_step", "required": true, "object": "reports/case_11.json", "predicate": $(printf '%s' "$P11" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))') },
    { "step": "case_12", "kind": "artifact_step", "required": true, "object": "reports/case_12.json", "predicate": $(printf '%s' "$P12" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))') },
    { "step": "case_13", "kind": "artifact_step", "required": true, "object": "reports/case_13.json", "predicate": $(printf '%s' "$P13" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))') },
    { "step": "case_14", "kind": "artifact_step", "required": true, "object": "reports/case_14.json", "predicate": $(printf '%s' "$P14" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))') },
    { "step": "case_15", "kind": "artifact_step", "required": true, "object": "reports/case_15.json", "predicate": $(printf '%s' "$P15" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))') },
    { "step": "case_16", "kind": "artifact_step", "required": true, "object": "reports/case_16.json", "predicate": $(printf '%s' "$P16" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))') },
    { "step": "case_17", "kind": "artifact_step", "required": true, "object": "reports/case_17.json", "predicate": $(printf '%s' "$P17" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))') }
  ]
}
JSON

export FRR_CORE_FIXTURES_REPORT_DIR="$E2E_RUN_DIR/reports"
mkdir -p "$FRR_CORE_FIXTURES_REPORT_DIR"

e2e_artifact_step case_01 reports/case_01.json "$P01" -- "$CORE_BIN" core_fixtures::case_01 --exact --nocapture
e2e_artifact_step case_02 reports/case_02.json "$P02" -- "$CORE_BIN" core_fixtures::case_02 --exact --nocapture
e2e_artifact_step case_03 reports/case_03.json "$P03" -- "$CORE_BIN" core_fixtures::case_03 --exact --nocapture
e2e_artifact_step case_04 reports/case_04.json "$P04" -- "$CORE_BIN" core_fixtures::case_04 --exact --nocapture
e2e_artifact_step case_05 reports/case_05.json "$P05" -- "$CORE_BIN" core_fixtures::case_05 --exact --nocapture
e2e_artifact_step case_06 reports/case_06.json "$P06" -- "$CORE_BIN" core_fixtures::case_06 --exact --nocapture
e2e_artifact_step case_07 reports/case_07.json "$P07" -- "$CORE_BIN" core_fixtures::case_07 --exact --nocapture
e2e_artifact_step case_08 reports/case_08.json "$P08" -- "$CORE_BIN" core_fixtures::case_08 --exact --nocapture
e2e_artifact_step case_09 reports/case_09.json "$P09" -- "$CORE_BIN" core_fixtures::case_09 --exact --nocapture
e2e_artifact_step case_10 reports/case_10.json "$P10" -- "$CORE_BIN" core_fixtures::case_10 --exact --nocapture
e2e_artifact_step case_11 reports/case_11.json "$P11" -- "$CORE_BIN" core_fixtures::case_11 --exact --nocapture
e2e_artifact_step case_12 reports/case_12.json "$P12" -- "$CORE_BIN" core_fixtures::case_12 --exact --nocapture
e2e_artifact_step case_13 reports/case_13.json "$P13" -- "$CORE_BIN" core_fixtures::case_13 --exact --nocapture
e2e_artifact_step case_14 reports/case_14.json "$P14" -- "$CORE_BIN" core_fixtures::case_14 --exact --nocapture
e2e_artifact_step case_15 reports/case_15.json "$P15" -- "$CORE_BIN" core_fixtures::case_15 --exact --nocapture
e2e_artifact_step case_16 reports/case_16.json "$P16" -- "$CORE_BIN" core_fixtures::case_16 --exact --nocapture
e2e_artifact_step case_17 reports/case_17.json "$P17" -- "$CORE_BIN" core_fixtures::case_17 --exact --nocapture

# Aggregate per-family fixture receipt (denominator, pass count, law versions,
# outcome digests, mutants covered, host ISA).
python3 -I - "$FRR_CORE_FIXTURES_REPORT_DIR" "$E2E_RUN_DIR/fixture_receipt.json" "$FIXTURE_SET_DIGEST" <<'PY'
import json
import sys
from pathlib import Path

report_dir = Path(sys.argv[1])
out_path = Path(sys.argv[2])
fixture_set_digest = sys.argv[3]

cases = []
families = {}
host_isa = None
for i in range(1, 18):
    data = json.loads((report_dir / f"case_{i:02d}.json").read_text(encoding="utf-8"))
    cases.append(data)
    host_isa = data["host_isa"]
    fam = data["family"]
    bucket = families.setdefault(fam, {
        "denominator": 0,
        "passed": 0,
        "conversion_law_ids": set(),
        "zone_rule_digests": set(),
        "frame_ids": set(),
        "transform_ids": set(),
        "mutants": set(),
        "cases": [],
    })
    bucket["denominator"] += 1
    if data["passed"]:
        bucket["passed"] += 1
    lv = data["law_versions"]
    bucket["conversion_law_ids"].update(lv["conversion_law_ids"])
    if lv["zone_rule_digest"]:
        bucket["zone_rule_digests"].add(lv["zone_rule_digest"])
    bucket["frame_ids"].update(lv["frame_ids"])
    bucket["transform_ids"].update(lv["transform_ids"])
    bucket["mutants"].update(data["mutants"])
    bucket["cases"].append({
        "case_id": data["case_id"],
        "po": data["po"],
        "fixture_digest": data["fixture_digest"],
        "outcome_digest": data["outcome_digest"],
        "passed": data["passed"],
    })

families_json = {}
for fam, b in sorted(families.items()):
    families_json[fam] = {
        "denominator": b["denominator"],
        "passed": b["passed"],
        "conversion_law_ids": sorted(b["conversion_law_ids"]),
        "zone_rule_digests": sorted(b["zone_rule_digests"]),
        "frame_ids": sorted(b["frame_ids"]),
        "transform_ids": sorted(b["transform_ids"]),
        "mutants_covered": sorted(b["mutants"]),
        "cases": b["cases"],
    }

receipt = {
    "schema_version": 1,
    "bead": "BD-0016",
    "host_isa": host_isa,
    "fixture_set_digest": fixture_set_digest,
    "denominator": len(cases),
    "passed": sum(1 for c in cases if c["passed"]),
    "families": families_json,
}
out_path.write_text(json.dumps(receipt, indent=2, sort_keys=True) + "\n", encoding="utf-8")
PY

e2e_finish
