#!/usr/bin/env bash
# Regression checks for the eligibility decisions in the hosted runner.
# Use a fresh directory so a local operator's real filings cannot affect them.
set -euo pipefail
# shellcheck source=hosted.sh
source "$(dirname "$0")/hosted.sh"
runner="$(cd "$(dirname "$0")" && pwd)/week0_validate.py"
scratch="$(mktemp -d "${RUNNER_TEMP:?}/hosted-test.XXXXXXXX")"
cd "$scratch"
export BUILD_SSD="$scratch" W0_SECOND_ROOT="$scratch/second"
unset W0_RETAINED_MANIFEST W0_ARCHIVE_MANIFEST W0_GATE_RECORD FRANKENSIM_CHECKOUT FRANKENSIM_XTASK_BIN
mkdir -p docs/delivery/gates .beads second
index=docs/delivery/_index.jsonl
printf '%s\n' '{"path":"docs/delivery/gates/other/entry.md"}' > "$index"
for name in week0_archive_verify week0_service_periods m0_tracker_modes m0_frankensim_spike w0_gate_ep724_archive; do
  [[ -n "$(hosted_local_input "$name")" ]] || { echo "missing prerequisite ignored for $name" >&2; exit 1; }
done
[[ -z "$(hosted_local_input gen_shortline_worlds)" ]]
[[ -z "$(hosted_local_input m0_fa_money_core_admission)" ]]
# Only these four scripts need the ignored page. A supplied path must
# be used even if broken, and a new web script runs by default.
unset SIMULATOR
mkdir -p web/data
web=(web_checkpoint_progress web_gym_accounting web_proof_coverage web_ride_recovery)
for name in "${web[@]}"; do
  [[ "$(hosted_local_input "$name")" == "pinned web/data/simulator.html" ]]
  [[ -z "$(SIMULATOR=absent.html hosted_local_input "$name")" ]]
  [[ -z "$(SIMULATOR="" hosted_local_input "$name")" ]]
done
[[ -z "$(hosted_local_input web_unrelated)" ]]
ln -s standalone.html web/data/simulator.html
for name in "${web[@]}"; do [[ -z "$(hosted_local_input "$name")" ]]; done
touch web/data/standalone.html
for name in "${web[@]}"; do [[ -z "$(hosted_local_input "$name")" ]]; done
valid='{"planned":9,"checked":9,"violations":0,"plant":null}'
printf '%s\n' "$valid" > clean.json
hosted_checkpoint_counts clean.json
for invalid in '.planned = 0 | .checked = 0' '.checked = 8' '.violations = 1' \
               '.plant = "hard_coded_61"' '.planned = "9" | .checked = "9"' '.,.'; do
  jq "$invalid" clean.json > broken.json
  if hosted_checkpoint_counts broken.json; then
    echo "Bad checkpoint result accepted for $invalid" >&2
    exit 1
  fi
done
if XTASK_BIN="$scratch/no-binary" hosted_web_checks web_proof_coverage; then
  echo "Missing native binary accepted" >&2
  exit 1
fi
echo "Checked absent and partial web inputs and the checkpoint step predicate."
# Incomplete or corrupt inputs must reach the actual script and fail there.
touch second/week0_manifest.jsonl .beads/beads.db
export FRANKENSIM_CHECKOUT="$scratch/partial"
mkdir "$FRANKENSIM_CHECKOUT"
printf '%s\n' '{"path":"docs/delivery/gates/GATE-SRC-EP724-ARCHIVE/absent.md"}' >> "$index"
for name in week0_archive_verify week0_service_periods m0_tracker_modes m0_frankensim_spike w0_gate_ep724_archive; do
  [[ -z "$(hosted_local_input "$name")" ]] || { echo "masked incomplete input for $name" >&2; exit 1; }
done
hosted_unfiled GATE-SUITE-1 fa-money-core
mkdir docs/delivery/gates/GATE-SUITE-1
touch docs/delivery/gates/GATE-SUITE-1/unfinished-fa-money-core.md
if hosted_unfiled GATE-SUITE-1 fa-money-core; then
  echo "unindexed FA filing was ignored" >&2
  exit 1
fi
echo "Hosted prerequisites distinguish missing inputs from partial data and dangling records."

# A synthetic ledger object exercises the hosted matcher. The Week-0
# runner itself writes and checks every record, including the unrun use.
mkdir -p e2e/lib
ln -s "$runner" e2e/lib/week0_validate.py
dir=target/e2e/m0_harn1_record/plant-undeclared_key
mkdir -p "$dir/target/ledger-check"
w0=(python3 -I "$runner")
E2E_PLANT=undeclared_key "${w0[@]}" plan "$dir" m0_harn1_record BD-0293 \
  run_report a.json 'ok == true' record_fields b.json 'ok == true' \
  ledger_check target/ledger-check/report.json 'violations == 0' bd0012_use use.json 'ok == true'
printf '%s\n' '{"ok":true}' > "$dir/a.json"
printf '%s\n' '{"ok":true}' > "$dir/b.json"
"${w0[@]}" step "$dir" run_report a.json 'ok == true' -- true
"${w0[@]}" step "$dir" record_fields b.json 'ok == true' -- true
ledger="$dir/target/ledger-check/report.json"
printf '%s\n' '{"violations":1,"undeclared_keys":1,"details":[{"rule":"ledger/undeclared-key","path":"docs/delivery/gates/GATE-HARN-1/2026-12-02-week1-acceptance.md"}]}' > "$ledger"
rc=0
"${w0[@]}" step "$dir" ledger_check target/ledger-check/report.json 'violations == 0' -- bash -c 'exit 3' || rc=$?
[[ "$rc" == 2 ]]
rc=0
"${w0[@]}" finish "$dir" || rc=$?
hosted_expected_failure m0_harn1_record undeclared_key ledger_check "$rc"
if hosted_expected_failure m0_harn1_record undeclared_key run_report "$rc" ||
   hosted_expected_failure m0_harn1_record undeclared_key ledger_check 3; then
  echo "unrelated step or runner fault accepted" >&2
  exit 1
fi
printf '\n' >> "$ledger"
if hosted_expected_failure m0_harn1_record undeclared_key ledger_check "$rc"; then
  echo "substituted ledger artifact accepted" >&2
  exit 1
fi
echo "Week-0 hosted matcher binds the validator result, intended failure and original ledger bytes."

# Minimal paired inputs for the hosted matcher. The native regime runner
# supplies the actual validated logs in the plant lane.
regime=target/e2e/regime_register
control="$regime/control"
mkdir -p "$control/steps/scenario_branch"
scenario="$control/steps/scenario_branch/envelope.json"
printf '%s\n' '{"data":{"synthetic":true,"result":{"card":"scenario"}},"effect":{"execution_authorized":false}}' > "$scenario"
printf '%s\n' '{"status":"unresolved_source","removed":1,"row":788,"missing_digest":"absent"}' > omit.json
printf '%s\n' '{"status":"admitted","age":90,"version":"current","proof":"matched"}' > boundary.json
omitted="$(sha256sum < omit.json)"
jq -n --arg omitted "sha256:${omitted%% *}" '
  {exit_code:0, verdict:{verdict:"Valid",met:true}, records:[
    {step:"load_register"},{step:"part_1144"},{step:"part_1145"},{step:"recorded_refused"},
    {step:"scenario_branch",argv_digest:"scenario",output_digest:"hypothetical"},
    {step:"stale_refused",age:91,code:258,version:"current",proof:"matched"},
    {step:"unresolved_snapshot",digest:$omitted,missing_digest:"absent"},
    {tag:"summary",script:"regime_register",bead:"BD-0087.2",denominator:7,passed:7,
     failed:0,faults:0,skipped:0,unexecuted:0}]}
' > "$control/validate_log.json"
regime_unmet_log() {
  local digest
  digest="$(sha256sum < "$dir/$path")"
  jq --arg plant "$plant" --arg step "$step" --argjson pos "$pos" --arg digest "sha256:${digest%% *}" '
    .exit_code = 2 | .verdict.met = false | .plan_plant = $plant |
    .records[-1] += {plant:$plant,run_id:("plant-" + $plant),first_failing:$step,
                     passed:$pos,failed:1,unexecuted:(6 - $pos)} |
    .records[$pos] += ({verdict:"fail"} + (if $pos == 3 then
      {verb:"regime",exit_code:0,argv_digest:"scenario",output_digest:"hypothetical"}
      else {child_exit:0,digest:$digest} end))
  ' "$control/validate_log.json" > "$dir/validate_log.json"
}
for plant in missing_snapshot nonoperative_admitted stale_admitted; do
  dir="$regime/plant-$plant"
  mkdir -p "$dir/steps/recorded_refused"
  case "$plant" in
    missing_snapshot) pos=0; path=register.json; cp omit.json "$dir/$path" ;;
    nonoperative_admitted) pos=3; path=steps/recorded_refused/envelope.json; cp "$scenario" "$dir/$path" ;;
    stale_admitted) pos=5; path=stale.json; cp boundary.json "$dir/$path" ;;
  esac
  step="$(jq -r ".records[$pos].step" "$control/validate_log.json")"
  regime_unmet_log
  hosted_expected_failure regime_register "$plant" "$step" 2
  if hosted_expected_failure regime_register "$plant" "$step" 3 ||
     hosted_expected_failure regime_register "$plant" part_1145 2; then
    echo "regime $plant accepted a fault or another failing step" >&2
    exit 1
  fi
  # Recompute the digest as if the producer itself returned the wrong evidence.
  case "$plant" in
    missing_snapshot) change='.row = 1144' ;;
    nonoperative_admitted) change='.data.result.card = "recorded"' ;;
    stale_admitted) change='.proof = "other"' ;;
  esac
  jq "$change" "$dir/$path" > changed.json
  cp changed.json "$dir/$path"
  regime_unmet_log
  if hosted_expected_failure regime_register "$plant" "$step" 2; then
    echo "regime $plant accepted unrelated evidence" >&2
    exit 1
  fi
done
echo "Regime plant isolation checked against the paired control."

# Minimal fixtures for the hosted matcher. The real generators run in e2e.
for plant in omit_card_citation requires_snapshot; do
  dir="target/e2e/gen_shortline_worlds/plant-$plant"
  mkdir -p "$dir"
  if [[ "$plant" == omit_card_citation ]]; then
    step=card_citations pos=5 code=0
    jq -n '{"davis":"a","tedb":"b","profile:sl1-synthetic/v1":"c"} as $p |
      {physical:$p, parent:{physical:$p}, mini:{physical:($p|del(.["profile:sl1-synthetic/v1"]))},
       citation_errors:["gen:shortline-mini/v1.comparison"]}' > "$dir/$step.json"
  else
    step=clean_rebuild pos=6 code=1
    printf '%s\n' '{"world_digest":"first"}' > "$dir/shortline_layout.json"
    printf '%s\n' '{"built":["shortline"],"matched":["shortline"],"commitments":{"shortline":"first"},"missing":"archive/week0_manifest.jsonl"}' > "$dir/$step.json"
  fi
  sha="$(sha256sum < "$dir/$step.json")"
  jq -n --arg step "$step" --arg plant "$plant" --argjson pos "$pos" --argjson code "$code" \
        --arg digest "sha256:${sha%% *}" '
    {exit_code:2,verdict:{verdict:"Valid",met:false},plan_plant:$plant,records:[
      {tag:"artifact_step",step:$step,verdict:"fail",child_exit:$code,digest:$digest},
      {tag:"summary",script:"gen_shortline_worlds",bead:"BD-0082",plant:$plant,run_id:("plant-"+$plant),
       first_failing:$step,denominator:7,passed:$pos,failed:1,faults:0,skipped:0,unexecuted:(6-$pos)}]}
  ' > "$dir/validate_log.json"
  hosted_expected_failure gen_shortline_worlds "$plant" "$step" 2
  printf '\n' >> "$dir/$step.json"
  if hosted_expected_failure gen_shortline_worlds "$plant" "$step" 2; then
    echo "Shortline $plant accepted substituted bytes" >&2
    exit 1
  fi
done
echo "Shortline citation and snapshot controls bind their measured artifacts."

# Exercise only the public projection. The paired benchmark runs separately.
bench_result='{"exit_code":2,"verdict":{"verdict":"Valid","met":false},"records":[{"runs":["private"]},{"tag":"summary","bead":"BDX-0068","script":"m1_bundle_bench","denominator":11,"passed":9,"failed":1,"skipped":0,"faults":0,"unexecuted":1,"first_failing":"measured","extra":"private"}]}'
printf '%s\n' "$bench_result" > bench.json
brief="$(hosted_bench_summary bench.json 2)"
[[ "$brief" != *private* ]]
jq -e '.passed == 9 and .unexecuted == 1 and .first_failing == "measured"' <<<"$brief"
if hosted_bench_summary bench.json 0; then exit 1; fi
jq '.verdict.verdict = "Invalid"' bench.json > invalid.json
if hosted_bench_summary invalid.json 2; then exit 1; fi
jq '.exit_code = 0 | .verdict.met = true | .records[-1] +=
    {passed:11,failed:0,unexecuted:0,first_failing:null}' bench.json > met.json
hosted_bench_summary met.json 0 | jq -e '.passed == .denominator and .failed == 0'
echo "Public benchmark summary excludes native draws and rejects an invalid or mismatched verdict."
