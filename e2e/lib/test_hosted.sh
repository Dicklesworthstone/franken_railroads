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
(
  unset FRR_GEN_SEAL_REPO FRR_GEN_SEAL_RECORD
  dir=target/e2e/gen_seal_generated/absent
  mkdir -p "$dir"
  printf '%s\n' '{"gate":"GATE-GEN-SEAL","key":"generated","current":false,"status":"unfiled","reality":"no-claim"}' > "$dir/receipt.json"
  hash="$(sha256sum < "$dir/receipt.json")"
  jq -n --arg hash "sha256:${hash%% *}" '
    {exit_code:2,verdict:{verdict:"Valid",met:false},plan_bead:"BD-0330",plan_self_test:false,
     records:[{tag:"artifact_step",step:"receipt",object:"receipt.json",verdict:"fail",child_exit:0,digest:$hash},
         (range(6)|{verdict:"unexecuted"}),
         {tag:"summary",bead:"BD-0330",script:"gen_seal_generated",run_id:"absent",denominator:7,
          first_failing:"receipt",passed:0,failed:1,skipped:0,faults:0,unexecuted:6}]}
  ' > "$dir/validate_log.json"
  hosted_gen_seal_pending 2 absent
  if hosted_gen_seal_pending 3 absent || FRR_GEN_SEAL_REPO=fixture hosted_gen_seal_pending 2 absent; then exit 1; fi
  printf '\n' >> "$dir/receipt.json"
  if hosted_gen_seal_pending 2 absent; then exit 1; fi
  printf '%s\n' '{"gate":"GATE-GEN-SEAL","key":"generated","current":false,"status":"unfiled","reality":"no-claim"}' > "$dir/receipt.json"
  mkdir -p docs/delivery/gates/GATE-GEN-SEAL
  printf 'partial\n' > docs/delivery/gates/GATE-GEN-SEAL/2026-12-30-generated.md
  if hosted_gen_seal_pending 2 absent; then exit 1; fi

  dir=target/e2e/gen_seal_generated/plant-launcher_skips_seal
  mkdir -p "$dir/steps/withdrawn"
  printf '%s\n' '{"admitted":true,"consumer":"BD-0330","world":"gen:shortline/v1","refused":false,"exit":0}' > "$dir/launch.json"
  jq '. + {stale:true,observed_code:null}' "$dir/launch.json" > "$dir/withdrawn.json"
  printf '%s\n' 'MUTANT_ACTIVATED: launcher_skips_seal (cached world admission)' > "$dir/steps/withdrawn/producer.diag"
  hash="$(sha256sum < "$dir/withdrawn.json")"
  jq -n --arg hash "sha256:${hash%% *}" '
    {exit_code:2,verdict:{verdict:"Valid",met:false},plan_bead:"BD-0330",plan_self_test:false,
     plan_plant:"launcher_skips_seal",records:[{verdict:"pass"},{verdict:"pass"},
       {step:"withdrawn",child_exit:0,verdict:"fail",digest:$hash,admitted:true,stale:true,refused:false,exit:0},
       (range(4)|{verdict:"unexecuted"}),
       {tag:"summary",bead:"BD-0330",script:"gen_seal_generated",run_id:"plant-launcher_skips_seal",
        plant:"launcher_skips_seal",denominator:7,first_failing:"withdrawn",passed:2,failed:1,skipped:0,faults:0,unexecuted:4}]}
  ' > "$dir/validate_log.json"
  hosted_expected_failure gen_seal_generated launcher_skips_seal withdrawn 2
  printf 'unrelated error\n' > "$dir/steps/withdrawn/producer.diag"
  if hosted_expected_failure gen_seal_generated launcher_skips_seal withdrawn 2; then exit 1; fi
)
unset FRR_TC_GCI
[[ -n "$(hosted_local_input m1_tc_crossings)" ]]
[[ -z "$(FRR_TC_GCI=broken hosted_local_input m1_tc_crossings)" ]]
[[ -z "$(FRR_TC_GCI='' hosted_local_input m1_tc_crossings)" ]]
unset FRR_NET_M0_PEER
[[ -z "$(FRR_NET_M0_PEER=broken hosted_local_input net_m0_po_battery)" ]]
[[ -z "$(FRR_NET_M0_PEER='' hosted_local_input net_m0_po_battery)" ]]
for name in week0_archive_verify week0_service_periods m0_frankensim_spike w0_gate_ep724_archive net_m0_po_battery; do
  [[ -n "$(hosted_local_input "$name")" ]] || { echo "missing prerequisite ignored for $name" >&2; exit 1; }
done
# A checkout with only the tracked export must exercise the no-DB operator
# path. Even a missing export is a broken checkout, never a local-only skip.
[[ -z "$(hosted_local_input m0_tracker_modes)" ]]
touch .beads/issues.jsonl
[[ -z "$(hosted_local_input m0_tracker_modes)" ]]
[[ -z "$(hosted_local_input gen_shortline_worlds)" ]]
unset FRR_MINI_MANIFEST_DIGEST
hosted_mini_unfiled
if FRR_MINI_MANIFEST_DIGEST=published hosted_mini_unfiled; then exit 1; fi
(
  set -euo pipefail
  mkdir -p mini/docs/delivery/events mini/docs/delivery/receipts/BD-0273
  cp "$index" mini/docs/delivery/
  cd mini
  hosted_mini_unfiled
  base=target/e2e/gen_mini_freeze
  for mode in missing changed; do
    if [[ "$mode" == missing ]]; then
      id=control mini_step=registration child=2 passed=0 mini_plant=null result=unregistered
    else
      id=plant-unversioned_edit mini_step=edit child=0 passed=3 mini_plant='"unversioned_edit"' result=accepted
    fi
    dir="$base/$id"
    mkdir -p "$dir"
    jq -n --arg status "$result" '{status:$status}' > "$dir/$mini_step.json"
    sha="$(sha256sum < "$dir/$mini_step.json")"
    jq -n --arg id "$id" --arg step "$mini_step" --argjson child "$child" --argjson passed "$passed" \
        --argjson plant "$mini_plant" --arg digest "sha256:${sha%% *}" '
      {exit_code:2,verdict:{verdict:"Valid",met:false},plan_plant:$plant,records:[
        {tag:"artifact_step",step:$step,verdict:"fail",child_exit:$child,digest:$digest},
        {tag:"summary",script:"gen_mini_freeze",bead:"BD-0273",plant:$plant,run_id:$id,
         first_failing:$step,denominator:5,passed:$passed,failed:1,faults:0,skipped:0,unexecuted:(4-$passed)}]}
    ' > "$dir/validate_log.json"
    if [[ "$mode" == missing ]]; then
      hosted_mini_pending 2 "$id"
      if hosted_mini_pending 3 "$id"; then exit 1; fi
      printf '\n' >> "$dir/$mini_step.json"
      if hosted_mini_pending 2 "$id"; then exit 1; fi
    else
      hosted_expected_failure gen_mini_freeze unversioned_edit edit 2
      printf '\n' >> "$dir/$mini_step.json"
      if hosted_expected_failure gen_mini_freeze unversioned_edit edit 2; then exit 1; fi
    fi
  done
  printf '%s\n' '{"path":"docs/delivery/events/2026-12-28-open-gen-4-resolved.md"}' >> "$index"
  if hosted_mini_unfiled; then exit 1; fi
  printf '%s\n' '{"path":"docs/delivery/gates/other/entry.md"}' > "$index"
  touch docs/delivery/receipts/BD-0273/2026-12-28-mini-freeze.json
  if hosted_mini_unfiled; then exit 1; fi
)
echo "Mini registration controls reject missing pins, partial filings and digest substitutions."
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

# Classifier fixtures only. Never grant the missing-history exception to a
# producer failure, a stale/forged summary or a partly filed review.
(
  unset FRR_EPI7_REPORTS
  id=20261227T234500Z-123
  dir=target/e2e/m0_gate_epi_7/$id
  mkdir -p "$dir"
  echo '{"gate":"GATE-EPI-7","verdict":"NotRun","error":"missing lane archive"}' > "$dir/extract.json"
  hash="$(sha256sum < "$dir/extract.json")"
  jq -nc --arg hash "sha256:${hash%% *}" --arg id "$id" '
    {run_id:$id,script:"m0_gate_epi_7"} + (
     ({tag:"artifact_step"} + (
       (["wiring","mislabel","bookkeeping","receipts"][] | {step:.,verdict:"pass",child_exit:0}),
       {step:"extract",digest:$hash,verdict:"fail",child_exit:2,error:"missing lane archive"},
       {step:"records",verdict:"unexecuted",child_exit:null}
     ) | .object = (.step + ".json")),
     {tag:"summary",bead:"BDX-0019",denominator:6,passed:4,failed:1,first_failing:"extract",
      faults:0,skipped:0,unexecuted:1}
    )' > "$dir/log.jsonl"
  jq -s '{exit_code:2, verdict:{verdict:"Valid",met:false}, plan_bead:"BDX-0019",plan_self_test:false,
          plan_plant:null,records:.}' "$dir/log.jsonl" > "$dir/validate_log.json"
  hosted_epi7_pending 2 "$id"
  if hosted_epi7_pending 3 "$id" || FRR_EPI7_REPORTS="" hosted_epi7_pending 2 "$id"; then exit 1; fi
  serial=0
  for edit in '.records[1].verdict = "fail"' '.records[4].child_exit = 3' '.records += [.records[-1]]' \
              '.records[4].digest = "stale"' '.records[-1].passed = 6' '.plan_plant = "mislabel"' \
              '.records[0].run_id = "stale"' '.verdict.met = true'; do
    other="20261227T234500Z-$((++serial))"
    alt="target/e2e/m0_gate_epi_7/$other"
    mkdir "$alt"
    cp "$dir/extract.json" "$alt/"
    jq --arg id "$other" "(.records[].run_id = \$id) | $edit" "$dir/validate_log.json" > "$alt/validate_log.json"
    jq -c '.records[]' "$alt/validate_log.json" > "$alt/log.jsonl"
    if hosted_epi7_pending 2 "$other"; then echo "accepted partial check for $edit" >&2; exit 1; fi
  done
  printf '%s\n' '{"path":"docs/delivery/uses/M0-exit/GATE-EPI-7.md"}' >> "$index"
  if hosted_epi7_pending 2 "$id"; then exit 1; fi
  echo "GATE-EPI-7 distinguishes an unfiled 4/6 run from a failure or partial filing."
)

# Reproduce the hosted ordering with stale, unfiled and plant runs
# alongside the current control. No sibling may supply a missing log.
for name in m0_store_crash_cuts gen_truth_mirror m1_gate_suite_3; do
  id="$(hosted_clean_id "$name")"
  root="target/e2e/$name"
  for stale in plant-writer_missing unfiled 99991231T235959Z-1; do
    mkdir -p "$root/$stale"
    printf '{"tag":"summary","script":"%s","run_id":"%s","failed":1}\n' "$name" "$stale" > "$root/$stale/log.jsonl"
  done
  if hosted_clean_summary "$name" "$id"; then exit 1; fi
  mkdir -p "$root/$id"
  log="$root/$id/log.jsonl"
  printf '{"tag":"summary","script":"%s","run_id":"%s","denominator":6,"passed":6,"failed":0}\n' "$name" "$id" > "$log"
  brief="$(hosted_clean_summary "$name" "$id")"
  digest="$(sha256sum < "$log")"
  [[ "$brief" == "[e2e-ci] $name run=$id log.jsonl sha256=${digest%% *}"$'\n'"[e2e-ci] $name summary $(cat "$log")" ]]
  if hosted_clean_summary "$name" plant-writer_missing || hosted_clean_summary "$name" unfiled; then exit 1; fi
  for change in '.plant="truth"' '.run_id="other"' '.script="other"' '.tag="interruption"'; do
    bad="$(jq -c "$change" <<< "${brief##* summary }")"
    printf '%s\n' "$bad" > "$log"
    if hosted_clean_summary "$name" "$id"; then exit 1; fi
  done
done
[[ "$(hosted_clean_id m0_harn1_record)" == filed && "$(hosted_clean_id m0_fa_money_core_admission)" == admission ]]
mkdir -p target/e2e/m0_fa_money_core_admission/admission
if hosted_clean_id m0_fa_money_core_admission; then exit 1; fi
echo "Hosted summaries bind the fresh control, ignore earlier runs and reject mismatched records."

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

# Exercise the actual Week-0 plan and log format alongside that plant.
id="$(hosted_clean_id m0_harn1_record)"
control="target/e2e/m0_harn1_record/$id"
mkdir -p "$control"
"${w0[@]}" plan "$control" m0_harn1_record BD-0293 run_report a.json 'ok == true'
printf '%s\n' '{"ok":true}' > "$control/a.json"
"${w0[@]}" step "$control" run_report a.json 'ok == true' -- true
"${w0[@]}" finish "$control"
brief="$(hosted_clean_summary m0_harn1_record "$id")"
jq -e '.run_id == "filed" and .passed == 1 and .failed == 0' <<< "${brief##* summary }"
echo "The Week-0 control is selected beside the deliberate failure."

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

# libtest writes the report before the planted physical-card assertion.
# Vary one observation at a time, recomputing the digest for changed counts.
plant=tampered_card_loads
dir="target/e2e/gen_shortline_worlds/plant-$plant"
mkdir -p "$dir/steps/tampered_card"
for variant in intended success wrong_panic missing_card wrong_count wrong_log wrong_bytes; do
  code=101 loaded=9 reason='a substituted physical card loaded'
  case "$variant" in
    success) code=0 ;;
    wrong_panic) reason='another assertion failed' ;;
    wrong_count) loaded=6 ;;
  esac
  jq -n --argjson loaded "$loaded" '{reality:"no-claim",synthetic:true,checked:3,
      loaded_cards:$loaded,refused:false,rejected:[],card_refusal_code:null,refusal_exit:null}' \
    > "$dir/tamper.json"
  sha="$(sha256sum < "$dir/tamper.json")"
  jq --arg plant "$plant" --arg variant "$variant" --argjson code "$code" \
      --arg digest "sha256:${sha%% *}" '
    {exit_code:2,verdict:{verdict:"Valid",met:false},plan_plant:$plant,records:[
      (del(.reality,.synthetic) + {tag:"artifact_step",step:"tampered_card",object:"tamper.json",
        verdict:"fail",child_exit:$code,digest:$digest} |
        if $variant == "wrong_log" then .loaded_cards = 6 else . end),
      {tag:"summary",script:"gen_shortline_worlds",bead:"BD-0082",plant:$plant,run_id:("plant-"+$plant),
       first_failing:"tampered_card",denominator:7,passed:4,failed:1,faults:0,skipped:0,unexecuted:2}]}
  ' "$dir/tamper.json" > "$dir/validate_log.json"
  if [[ "$variant" == wrong_bytes ]]; then printf '\n' >> "$dir/tamper.json"; fi
  {
    echo 'test card_digest_mismatch_refused ... FAILED'
    for card in davis tedb profile; do
      if [[ "$variant:$card" == missing_card:tedb ]]; then continue; fi
      echo "MUTANT_ACTIVATED: mut-card-digest-skip (accepted substituted $card:sl1-synthetic/v1)"
    done
    printf "assertion \`left == right\` failed: %s\n  left: 3\n right: 0\n" "$reason"
  } > "$dir/steps/tampered_card/producer.diag"
  if hosted_expected_failure gen_shortline_worlds "$plant" tampered_card 2; then
    [[ "$variant" == intended ]] || { echo "accepted unrelated tamper evidence: $variant" >&2; exit 1; }
  elif [[ "$variant" == intended ]]; then
    echo "missed the physical-card assertion" >&2
    exit 1
  fi
done
echo "Shortline tamper requires the named loader fault, assertion, report and child status."

# A matching runner summary alone cannot establish that EP 724 used an
# unweighted mean. Require the actual collector to reject this empty log.
ln -s "${runner%/*}/gen_disclosure_draws.py" e2e/lib/gen_disclosure_draws.py
dir=target/e2e/gen_disclosure_draws/plant-average_of_means
mkdir -p "$dir"
jq -n '{exit_code:2,verdict:{verdict:"Valid",met:false},plan_plant:"average_of_means",records:[
    {step:"disclosures",verdict:"fail",average_plant:true,binary_exit:101},
    {tag:"summary",script:"gen_disclosure_draws",plant:"average_of_means",run_id:"plant-average_of_means",
     first_failing:"disclosures",denominator:3,passed:0,failed:1,faults:0,skipped:0,unexecuted:2}]}' \
  > "$dir/validate_log.json"
printf '%s\n' '{"binary_exit":101,"average_plant":true,"cases":20,"errors":[]}' > "$dir/disclosures.json"
printf '%s\n' '[]' > "$dir/disclosures-cases.json"
touch "$dir/disclosures.log"
if FRR_GEN_DISCLOSURES_BIN="$(command -v python3)" \
    hosted_expected_failure gen_disclosure_draws average_of_means disclosures 2 2>"$dir/reason"; then
  echo "An empty EP 724 log counted as the weighted-mean failure" >&2
  exit 1
fi
grep -F 'average_of_means: disclosures: inconsistent results' "$dir/reason"

# Exercise the matcher alone. The production table and mutations run in
# micro_t2a_compile.sh. Rehash a wrong response to test more than integrity.
for plant in unchanged clean both; do
  dir="target/e2e/micro_t2a_compile/plant-$plant"
  mkdir -p "$dir"
  case "$plant" in
    unchanged) step=change pos=3 ;;
    clean) step=substitute pos=4 ;;
    both) step=world pos=5 ;;
  esac
  jq -n '{bead:"BD-0085.3",output_digest:("a"*64),cards:[("b"*64),("c"*64),("d"*64)]}' > "$dir/compile.json"
  manifest="$(sha256sum < "$dir/compile.json")"
  for valid in true false; do
    jq --arg plant "$plant" --argjson valid "$valid" '
      {bead, output_digest, card:.cards[1]} +
      (if $plant == "unchanged" then
         {original:.output_digest,original_card:.cards[1],different_runs:(if $valid then 0 else 1 end)}
       elif $plant == "clean" then
         {world_card:.cards[1],status:"loaded"} + (if $valid then {refusal_code:null} else {} end)
       else
         {world_card:("e"*64),status:"CardDigestMismatch",refusal_code:(if $valid then 525 else 540 end)}
       end)
    ' "$dir/compile.json" > "$dir/$step.json"
    sha="$(sha256sum < "$dir/$step.json")"
    jq -n --arg step "$step" --arg plant "$plant" --argjson pos "$pos" \
      --arg manifest "sha256:${manifest%% *}" --arg digest "sha256:${sha%% *}" '
      {exit_code:2,verdict:{verdict:"Valid",met:false},plan_plant:$plant,records:[
        {tag:"artifact_step",step:"compile",object:"compile.json",verdict:"pass",child_exit:0,digest:$manifest},
        {tag:"artifact_step",step:$step,object:($step+".json"),verdict:"fail",child_exit:0,digest:$digest},
        {tag:"summary",script:"micro_t2a_compile",bead:"BD-0085.3",plant:$plant,run_id:("plant-"+$plant),
         first_failing:$step,denominator:7,passed:$pos,failed:1,faults:0,skipped:0,unexecuted:(6-$pos)}]}
    ' > "$dir/validate_log.json"
    if [[ "$valid" == true ]]; then
      hosted_expected_failure micro_t2a_compile "$plant" "$step" 2
      printf '\n' >> "$dir/$step.json"
      if hosted_expected_failure micro_t2a_compile "$plant" "$step" 2; then
        echo "Shortline $plant accepted a changed probe" >&2
        exit 1
      fi
    elif hosted_expected_failure micro_t2a_compile "$plant" "$step" 2; then
      echo "Shortline $plant accepted an unrelated failure" >&2
      exit 1
    fi
  done
done
echo "Shortline checks bind the failed probe to the compiled table and refusal."

# Test the hosted matcher separately from the real native runs.
for plant in no_host merged_kinds; do
  dir="target/e2e/m1_gate_suite_3/plant-$plant"
  mkdir -p "$dir/measurement"
  if [[ "$plant" == no_host ]]; then
    step=backlog-bench pos=0
    printf '%s\n' '{"schema":"frr.bench.backlog/1","host":{"scheduled_cores":1,"load_milli":0}}' > "$dir/measurement/receipt.json"
    jq 'del(.host)' "$dir/measurement/receipt.json" > "$dir/$step.json"
    printf '%s\n' '{"valid":false,"rule":"bench/missing-host"}' > "$dir/no-host-validation.json"
  else
    step=record-backlog pos=5
    printf '%s\n' '{"verdict":"invalid","unresolved_evidence":[],"invalid_evidence":[{"path":"backlog","rule":"merged Integrity and Performance evidence"}]}' > "$dir/combined-replay.json"
    replay="$(sha256sum < "$dir/combined-replay.json")"
    jq --arg sha "sha256:${replay%% *}" '
      {key:"backlog",violations:1,template_violations:1,merged:"combined.md",
       details:[{path:"combined.md",detail:"invalid CheckKind"}],replay_sha256:$sha,
       invalid_evidence:.invalid_evidence}
    ' "$dir/combined-replay.json" > "$dir/$step.json"
  fi
  sha="$(sha256sum < "$dir/$step.json")"
  jq -n --arg step "$step" --arg plant "$plant" --argjson pos "$pos" --arg digest "sha256:${sha%% *}" '
    {exit_code:2,verdict:{verdict:"Valid",met:false},plan_plant:$plant,records:[
      {tag:"artifact_step",step:$step,verdict:"fail",child_exit:0,digest:$digest},
      {tag:"summary",script:"m1_gate_suite_3",bead:"BD-0081.1",plant:$plant,run_id:("plant-"+$plant),
       first_failing:$step,denominator:8,passed:$pos,failed:1,faults:0,skipped:0,unexecuted:(7-$pos)}]}
  ' > "$dir/validate_log.json"
  hosted_expected_failure m1_gate_suite_3 "$plant" "$step" 2
  printf '\n' >> "$dir/$step.json"
  if hosted_expected_failure m1_gate_suite_3 "$plant" "$step" 2; then
    echo "Suite $plant accepted changed bytes" >&2
    exit 1
  fi
done
echo "Both native store controls bind the rejected inputs and the failure reason."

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
