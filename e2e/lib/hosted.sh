#!/usr/bin/env bash
# Shared by the control and plant passes in e2e.yml. A missing local input
# can explain an unrun script. It cannot turn a failed script into a pass.

# Even a dangling index row requires investigation. Let the script fail if
# a filing is malformed, duplicated or missing from one side of the ledger.
hosted_unfiled() {
  local folder="docs/delivery/gates/$1" key="$2"
  local matches=("$folder/"*"$key"*)
  [[ ! -e "$folder" || -d "$folder" ]] || return 1
  [[ ! -e "${matches[0]}" && ! -L "${matches[0]}" ]] || return 1
  jq -es --arg root "$folder/" --arg key "$key" '
    length > 0 and all(.[]; (.path | type == "string") and
      (.path | (startswith($root) and contains($key)) | not))
  ' docs/delivery/_index.jsonl >/dev/null
}

# BD-0330. A scratch run never counts as a filing. Only the precise first
# step absence is pending, and only until either a file or an index row lands.
hosted_gen_seal_pending() {
  local dir="target/e2e/gen_seal_generated/$2" sha
  [[ "$1" == 2 && -z "${FRR_GEN_SEAL_REPO:-}${FRR_GEN_SEAL_RECORD:-}" ]] &&
    hosted_unfiled GATE-GEN-SEAL generated || return 1
  sha="$(sha256sum < "$dir/receipt.json")" || return 1
  jq -e '. == {gate:"GATE-GEN-SEAL",key:"generated",current:false,status:"unfiled",reality:"no-claim"}' "$dir/receipt.json" &&
  jq -e --arg id "$2" --arg hash "sha256:${sha%% *}" '
    .exit_code == 2 and .verdict.verdict == "Valid" and .verdict.met == false and
    .plan_bead == "BD-0330" and .plan_plant == null and .plan_self_test == false and
    (.records | length == 8) and
    (.records[-1] | .tag == "summary" and .script == "gen_seal_generated" and .bead == "BD-0330" and
       .run_id == $id and .plant == null and .denominator == 7 and .first_failing == "receipt" and
       .passed == 0 and .failed == 1 and .unexecuted == 6 and .skipped == 0 and .faults == 0) and
    (.records[0] | .tag == "artifact_step" and .step == "receipt" and .object == "receipt.json" and
       .verdict == "fail" and .child_exit == 0 and .digest == $hash) and
    all(.records[1:7][]; .verdict == "unexecuted")
  ' "$dir/validate_log.json"
}

# Only a completely absent OPEN-GEN-4 decision may run the separate
# rehearsal. A pin, partial filing, dangling symlink or index row counts.
hosted_mini_unfiled() {
  local path
  [[ -z "${FRR_MINI_MANIFEST_DIGEST:-}" ]] || return 1
  for path in scenarios/shortline-1/mini-v1.json docs/delivery/events/*-open-gen-4-resolved.md \
      docs/delivery/receipts/BD-0273/*-mini-freeze.json; do
    [[ ! -e "$path" && ! -L "$path" ]] || return 1
  done
  jq -es 'length > 0 and all(.[]; (.path | type == "string") and
      (.path | (endswith("-open-gen-4-resolved.md") or
       (startswith("docs/delivery/receipts/BD-0273/") and endswith("-mini-freeze.json"))) | not))' \
    docs/delivery/_index.jsonl >/dev/null
}

hosted_mini_pending() {
  local dir="target/e2e/gen_mini_freeze/$2" sha
  [[ "$1" == 2 ]] && hosted_mini_unfiled || return 1
  sha="$(sha256sum < "$dir/registration.json")" || return 1
  jq -e '. == {"status":"unregistered"}' "$dir/registration.json" &&
  jq -e --arg id "$2" --arg digest "sha256:${sha%% *}" '
    .exit_code == 2 and .verdict.verdict == "Valid" and .verdict.met == false and
    (.records[-1] | .tag == "summary" and .script == "gen_mini_freeze" and
      .bead == "BD-0273" and .run_id == $id and .plant == null and .denominator == 5 and
      .first_failing == "registration" and .passed == 0 and .failed == 1 and
      .faults == 0 and .skipped == 0 and .unexecuted == 4) and
    any(.records[]; .step == "registration" and .tag == "artifact_step" and
      .verdict == "fail" and .child_exit == 2 and .digest == $digest)
  ' "$dir/validate_log.json"
}

hosted_local_input() {
  local spike="${BUILD_SSD:-}/frr-spike-frankensim-v2"
  case "$1" in
    m1_tc_crossings)
      if [[ -z "${FRR_TC_GCI+x}" ]]; then
        echo "private Transport Canada SRC-CA-004 archive"
      fi ;;
    net_m0_po_battery)
      # An explicit path, even a broken one, must reach the verifier.
      if [[ -z "${FRR_NET_M0_PEER+x}" ]]; then
        echo "the other reference ISA's net_licence baseline.json at this commit"
      fi ;;
    week0_archive_verify|week0_service_periods)
      local manifest="${W0_ARCHIVE_MANIFEST:-archive/week0_manifest.jsonl}"
      local retained="${W0_RETAINED_MANIFEST:-${W0_SECOND_ROOT:-}/${manifest##*/}}"
      if [[ -z "${W0_SECOND_ROOT:-}" || ! -e "$retained" ]]; then
        echo "retained Week-0 archive and independent second copy"
      fi ;;
    m0_frankensim_spike)
      if [[ ! -e "${FRANKENSIM_CHECKOUT:-$spike/frankensim-src}" &&
            ! -e "${FRANKENSIM_XTASK_BIN:-$spike/target/debug/xtask}" ]]; then
        echo "pinned FrankenSim checkout and its xtask"
      fi ;;
    web_checkpoint_progress|web_gym_accounting|web_proof_coverage|web_ride_recovery)
      # Every one of these four builds the site. Only the *absent* ignored
      # page is local-only. Explicit paths and partial copies must be tested.
      if [[ -z "${SIMULATOR+x}" && ! -e web/data/simulator.html && ! -L web/data/simulator.html ]]; then
        echo "pinned web/data/simulator.html"
      fi ;;
    w0_gate_ep724_archive)
      if [[ -z "${W0_GATE_RECORD:-}" ]] && hosted_unfiled GATE-SRC-EP724-ARCHIVE ""; then
        echo "GATE-SRC-EP724-ARCHIVE filing"
      fi ;;
  esac
}

# Retain the engine checks that run before the browser. A successful
# partial run never goes in passed.txt or substitutes for the full plan.
hosted_checkpoint_counts() {
  jq -es 'select(length == 1) | .[0] |
    select(.plant == null and (.planned | type) == "number" and .planned > 0 and
      .checked == .planned and .violations == 0) | {planned,checked,violations}' "$1"
}

hosted_web_checks() (
  local name="$1" step dir producer="$PWD/e2e/lib/web_checkpoint_progress.ts"
  [[ -f "${XTASK_BIN:-}" && -s "$XTASK_BIN" && -x "$XTASK_BIN" ]] || exit 3
  case "$name" in
    web_checkpoint_progress)
      dir="$(mktemp -d "${RUNNER_TEMP:?}/web-checkpoints.XXXXXXXX")" || exit 3
      cd "$dir" || exit 3
      for step in measure_prefix exchange_checkpoint; do
        timeout 900 "${BUN:-bun}" "$producer" step "$step" || exit "$?"
        hosted_checkpoint_counts "$step.json" || exit 2
      done
      echo "Both checkpoint engine steps ran. Browser steps require the standalone simulator." ;;
    web_proof_coverage)
      # The recording names an exact executable (currently arm64-darwin).
      # Check everything preceding the native comparison, even on Linux.
      timeout 300 "${BUN:-bun}" -e '
        import {checkInputs, compare, fingerprint, scratch, stored, wasmFile} from "./web/scripts/proof-recording";
        const proof = await Bun.file(stored).json();
        const wasm = new Uint8Array(await Bun.file(wasmFile).arrayBuffer());
        const binary = process.env.XTASK_BIN;
        const host = process.arch + "-" + process.platform;
        const expected = proof.engine.native;
        const file = Bun.file(binary);
        if (host === expected.target || (file.size === expected.bytes && fingerprint(await file.bytes()).sha256 === expected.sha256)) {
          await compare(proof, wasm, binary, scratch());
          console.log("Recorded native and Wasm comparisons completed.");
        } else {
          await checkInputs(proof, wasm);
          console.log("Recording and Wasm checked. Native comparison needs the recorded " + expected.target + " executable.");
        }' ;;
    *) exit 3 ;;
  esac
)

# Only the validated disposition and case counts belong in the public log.
# The raw paired draws, process journal and captures stay on the evaluator.
hosted_bench_summary() {
  jq -ec --argjson rc "$2" '
    select(.exit_code == $rc and .verdict.verdict == "Valid" and
      ((.verdict.met == true and $rc == 0) or (.verdict.met == false and $rc == 2))) |
    .records[-1] |
    select(.tag == "summary" and .script == "m1_bundle_bench" and .bead == "BDX-0068") |
    {script, bead, denominator, passed, failed, skipped, unexecuted, faults, first_failing}
  ' "$1"
}

# The control can share a script root with earlier plant-* and unfiled
# runs. Name it before launch so both the log and the diagnostics come
# from this invocation. The two fixed names are part of their readers.
hosted_clean_id() {
  local name="$1" id
  case "$name" in
    m0_fa_money_core_admission) id=admission ;;
    m0_harn1_record) id=filed ;;
    *) id="$(date -u +%Y%m%dT%H%M%SZ)-$$" ;;
  esac
  if [[ -e "target/e2e/$name/$id" || -L "target/e2e/$name/$id" ]]; then
    echo "[e2e-ci] $name refusing existing control run $id" >&2
    return 1
  fi
  printf '%s\n' "$id"
}

hosted_clean_summary() {
  local name="$1" id="$2" log="target/e2e/$1/$2/log.jsonl" summary digest
  [[ "$id" != plant-* && "$id" != unfiled && -s "$log" ]] || return 1
  summary="$(tail -n 1 "$log")" || return 1
  jq -e --arg name "$name" --arg id "$id" '
    .tag == "summary" and .script == $name and .run_id == $id and .plant == null
  ' <<< "$summary" >/dev/null || return 1
  digest="$(sha256sum < "$log")" || return 1
  echo "[e2e-ci] $name run=$id log.jsonl sha256=${digest%% *}"
  echo "[e2e-ci] $name summary $summary"
}

hosted_run() (
  local name="$1" limit="$2"
  shift 2
  case "$name" in
    m1_bundle_bench)
      local bin="$RUNNER_TEMP/bundle-${GITHUB_SHA:?}/release" private rc=0
      [[ -x "$bin/xtask" && -x "$bin/frr-harness" ]] || exit 3
      umask 077
      private="$(mktemp -d "$RUNNER_TEMP/bundle-run.XXXXXXXX")" || exit 3
      export E2E_RUN_DIR="$private/run" XTASK_BIN="$bin/xtask" FRR_HARNESS_BIN="$bin/frr-harness"
      export FRR_BENCH_BUILD_REVISION="$GITHUB_SHA"
      timeout "$limit" "$@" bash "e2e/$name.sh" > "$private/driver.log" 2>&1 || rc=$?
      if [[ "$rc" == 0 || "$rc" == 2 ]]; then
        hosted_bench_summary "$E2E_RUN_DIR/validate_log.json" "$rc" || exit 3
      else
        echo "bundle benchmark interrupted or faulted (exit $rc)" >&2
      fi
      exit "$rc" ;;
    web_gym_accounting|web_proof_coverage|web_ride_recovery)
      if [[ -z "${FRR_CHROMIUM+x}" ]] && command -v google-chrome >/dev/null; then
        FRR_CHROMIUM="$(command -v google-chrome)"
        export FRR_CHROMIUM
      fi ;;
    gen_clean_checkout)
      # The clean build must never find the full workspace's binaries by fallback.
      local out_root="$PWD/target/e2e" target="$RUNNER_TEMP/clean-target"
      cd "${FRR_CLEAN_DIR:?}" || exit 3
      [[ -x "$target/debug/xtask" && -x "$target/debug/frr-harness" ]] || exit 3
      set -- "$@" env E2E_OUT_ROOT="$out_root" CARGO_TARGET_DIR="$target" \
        XTASK_BIN="$target/debug/xtask" FRR_HARNESS_BIN="$target/debug/frr-harness" ;;
    m0_harn1_record)
      export W0_RUN_ID="${E2E_RUN_ID:-filed}" ;;
    m0_fa_money_core_admission)
      local run_id="${E2E_RUN_ID:-admission}"
      set -- "$@" env E2E_RUN_ID="$run_id"
      if ! hosted_unfiled GATE-SUITE-1 fa-money-core; then
        local files=(docs/delivery/gates/GATE-SUITE-1/*-fa-money-core.md)
        [[ "${#files[@]}" == 1 && -f "${files[0]}" ]] || exit 3
        local out="$RUNNER_TEMP/e2e-logs/fa-$run_id"
        "$XTASK_BIN" check-deps --locked --out "$out" || exit 3
        export FA_GATE_RECORD="${files[0]##*/}" FA_CLOSURE_REPORT="$out/report.json"
      fi ;;
  esac
  timeout "$limit" "$@" bash "e2e/$name.sh"
)

# A hosted checkout has no historical lane archive. Keep its 4/6 control
# run visible as unmet only for this exact missing input, before any filing.
hosted_epi7_pending() {
  local id="$2" dir="target/e2e/m0_gate_epi_7/$2" use=docs/delivery/uses/M0-exit/GATE-EPI-7.md hash
  [[ "$1" == 2 && -z "${FRR_EPI7_REPORTS+x}" && ! -e "$use" && ! -L "$use" &&
     "$id" =~ ^[0-9]{8}T[0-9]{6}Z-[0-9]+$ ]] || return 1
  hosted_unfiled GATE-EPI-7 "" || return 1
  hash="$(sha256sum < "$dir/extract.json")" || return 1
  jq -es --arg id "$id" --arg hash "sha256:${hash%% *}" --arg use "$use" \
    --slurpfile log "$dir/log.jsonl" --slurpfile extract "$dir/extract.json" \
    --slurpfile index docs/delivery/_index.jsonl '
    length == 1 and all($index[]; .path != $use) and
    $extract == [{"gate":"GATE-EPI-7","verdict":"NotRun","error":"missing lane archive"}] and
    (.[0] | .records == $log and .exit_code == 2 and .verdict.verdict == "Valid" and
      .verdict.met == false and .plan_plant == null and .plan_self_test == false and
      .plan_bead == "BDX-0019") and
    ($log | length == 7 and all(.[]; .script == "m0_gate_epi_7" and .run_id == $id) and
      all(.[0:6][]; .tag == "artifact_step" and .object == (.step + ".json")) and
      [.[0:4][].step] == ["wiring","mislabel","bookkeeping","receipts"] and
      all(.[0:4][]; .verdict == "pass" and .child_exit == 0) and
      (.[4] | .step == "extract" and .verdict == "fail" and .child_exit == 2 and
        .digest == $hash and .error == "missing lane archive") and
      (.[5] | .step == "records" and .verdict == "unexecuted" and .child_exit == null) and
      (.[6] | .tag == "summary" and .bead == "BDX-0019" and .plant == null and
        .denominator == 6 and .passed == 4 and .failed == 1 and .first_failing == "extract" and
        .faults == 0 and .skipped == 0 and .unexecuted == 1))
  ' "$dir/validate_log.json" >/dev/null
}

# This run still has exit 2. Only the missing decision after five successful
# steps can be reported as pending. No launch, ledger or producer fault can.
hosted_fa_pending() {
  local dir=target/e2e/m0_fa_money_core_admission/admission
  [[ "$1" == 2 ]] && hosted_unfiled GATE-SUITE-1 fa-money-core &&
  jq -e '
    .exit_code == 2 and .verdict.verdict == "Valid" and .verdict.met == false and
    .plan_plant == null and
    (.records[-1] | .tag == "summary" and .bead == "BD-0347" and
      .script == "m0_fa_money_core_admission" and .run_id == "admission" and
      .denominator == 7 and .passed == 5 and .failed == 1 and .first_failing == "gate" and
      .faults == 0 and .skipped == 0 and .unexecuted == 1) and
    ([.records[] | select(.verdict == "pass") | .step] ==
      ["battery","schema","missing","binding","envelope"]) and
    (.records[-3] | .tag == "artifact_step" and .step == "gate" and
      .child_exit == 101 and .verdict == "fail") and
    (.records[-2] | .step == "ledger" and .verdict == "unexecuted")
  ' "$dir/validate_log.json" &&
  jq -e '.ok == false and .gate == "GATE-SUITE-1" and .check == "fa-money-core"' "$dir/gate.json" &&
  grep -Fq 'missing or ineligible FA disposition' "$dir/steps/gate/producer.diag"
}

# The three regime probes substitute inputs already exercised by the passing
# run. Compare with that run so a different snapshot, card or proof cannot
# count as detection just because the same step failed.
hosted_regime_failure() {
  local dir="$1" plant="$2" step="$3" candidate control="" object digest=""
  for candidate in "${dir%/*}"/*; do
    [[ -f "$candidate/validate_log.json" && "${candidate##*/}" != plant-* ]] || continue
    [[ -z "$control" ]] || return 1
    control="$candidate"
  done
  [[ -n "$control" ]] || return 1
  case "$plant:$step" in
    missing_snapshot:load_register) object=register.json ;;
    nonoperative_admitted:recorded_refused)
      object=steps/recorded_refused/envelope.json
      cmp -s "$dir/$object" "$control/steps/scenario_branch/envelope.json" || return 1 ;;
    stale_admitted:stale_refused) object=stale.json ;;
    *) return 1 ;;
  esac
  if [[ "$plant" != nonoperative_admitted ]]; then
    digest="$(sha256sum < "$dir/$object")" || return 1
  fi
  jq -se --slurpfile good "$control/validate_log.json" --slurpfile result "$dir/$object" \
    --arg plant "$plant" --arg step "$step" --arg digest "sha256:${digest%% *}" '
    length == 1 and ($good | length == 1) and ($result | length == 1) and
    ($good[0] | .exit_code == 0 and .verdict.verdict == "Valid" and .verdict.met == true and
      .plan_plant == null and .records[-1].passed == 7) and
    (.[0].records as $rows | $good[0].records as $base | $result[0] as $r |
     ($rows[-1].bead == "BD-0087.2" and $base[-1].bead == $rows[-1].bead) and
     $rows[-1].denominator == 7 and $base[-1].denominator == 7 and
     ([$rows[:-1][] | .step] == [$base[:-1][] | .step]) and
     ([$rows[] | select(.step == $step and .verdict == "fail")][0] as $f |
      if $plant == "nonoperative_admitted" then
        $base[4].step == "scenario_branch" and $f.exit_code == 0 and $f.refusal_code == null and
        $f.verb == "regime" and $f.argv_digest == $base[4].argv_digest and
        $f.output_digest != null and $f.output_digest == $base[4].output_digest and
        $r.data.result.card == "scenario" and $r.data.synthetic == true and
        $r.effect.execution_authorized == false
      else
        $f.child_exit == 0 and $f.digest == $digest and
        (if $plant == "missing_snapshot" then
           $base[6].step == "unresolved_snapshot" and $f.digest == $base[6].digest and
           $r.status == "unresolved_source" and $r.removed == 1 and $r.row == 788 and
           $r.missing_digest != null and
           $r.missing_digest == $base[6].missing_digest
         else
           $base[5].step == "stale_refused" and $base[5].age == 91 and $base[5].code == 258 and
           $r.status == "admitted" and $r.age == 90 and $r.version != null and $r.proof != null and
           $r.version == $base[5].version and $r.proof == $base[5].proof
         end)
      end))
  ' "$dir/validate_log.json"
}

# Bind each Shortline negative to the bytes measured at its planned step.
hosted_shortline_artifact() {
  local dir="$1" step="$2" file="$3" passed="$4" code="$5" sha
  sha="$(sha256sum < "$dir/$file")" || return 1
  jq -e --arg step "$step" --arg digest "sha256:${sha%% *}" \
      --argjson passed "$passed" --argjson code "$code" '
    (.records[-1] | .bead == "BD-0082" and .denominator == 7 and .passed == $passed) and
    any(.records[]; .step == $step and .tag == "artifact_step" and .verdict == "fail" and
        .digest == $digest and .child_exit == $code)
  ' "$dir/validate_log.json"
}

# BD-0081.1. Both perturbations must reach the measurement checker and
# fail the intended predicate. A missing producer cannot trip this test.
hosted_store_failure() {
  local dir="$1" plant="$2" step="$3" passed digest replay
  case "$plant:$step" in
    no_host:backlog-bench)
      passed=0
      jq -e --slurpfile original "$dir/measurement/receipt.json" '
        .schema == "frr.bench.backlog/1" and
        $original[0].host.scheduled_cores > 0 and $original[0].host.load_milli >= 0 and
        . == ($original[0] | del(.host))' "$dir/$step.json" &&
      jq -e '.valid == false and .rule == "bench/missing-host"' \
        "$dir/no-host-validation.json" || return 1 ;;
    merged_kinds:record-backlog)
      passed=5
      replay="$(sha256sum < "$dir/combined-replay.json")" || return 1
      jq -e --arg sha "sha256:${replay%% *}" --slurpfile decision "$dir/combined-replay.json" '
        .key == "backlog" and .violations == 1 and .template_violations == 1 and
        .details[0].path == .merged and (.details[0].detail | contains("CheckKind")) and
        .replay_sha256 == $sha and $decision[0].verdict == "invalid" and
        $decision[0].unresolved_evidence == [] and .invalid_evidence == $decision[0].invalid_evidence and
        .invalid_evidence == [{"path":"backlog","rule":"merged Integrity and Performance evidence"}]
      ' "$dir/$step.json" || return 1 ;;
    *) return 1 ;;
  esac
  digest="$(sha256sum < "$dir/$step.json")" || return 1
  jq -e --arg step "$step" --arg sha "sha256:${digest%% *}" --argjson passed "$passed" '
    (.records[-1] | .bead == "BD-0081.1" and .denominator == 8 and .passed == $passed) and
    any(.records[]; .tag == "artifact_step" and .step == $step and .child_exit == 0 and
        .digest == $sha and .verdict == "fail")
  ' "$dir/validate_log.json"
}

# Tie the negative to the table and tractive-effort card produced in its
# own run. A missing probe, stale result or different refusal is not a kill.
hosted_micro_compile_failure() {
  local dir="$1" plant="$2" step="$3" passed manifest report
  case "$plant:$step" in
    unchanged:change) passed=3 ;;
    clean:substitute) passed=4 ;;
    both:world) passed=5 ;;
    *) return 1 ;;
  esac
  manifest="$(sha256sum < "$dir/compile.json")" || return 1
  report="$(sha256sum < "$dir/$step.json")" || return 1
  jq -e --arg step "$step" --arg plant "$plant" --argjson passed "$passed" \
    --arg manifest "sha256:${manifest%% *}" --arg report "sha256:${report%% *}" \
    --slurpfile source "$dir/compile.json" --slurpfile probe "$dir/$step.json" '
    def bound($name; $sha; $verdict):
      any(.records[]; .tag == "artifact_step" and .step == $name and
          .object == ($name + ".json") and .child_exit == 0 and
          .digest == $sha and .verdict == $verdict);
    (.records[-1] | .bead == "BD-0085.3" and .denominator == 7 and .passed == $passed) and
    bound("compile"; $manifest; "pass") and bound($step; $report; "fail") and
    ($source | length == 1) and ($probe | length == 1) and
    ($source[0] as $m | $probe[0] |
     $m.bead == "BD-0085.3" and .bead == $m.bead and
     ($m.cards[1] | test("^[0-9a-f]{64}$")) and .card == $m.cards[1] and
     (.output_digest | test("^[0-9a-f]{64}$")) and .output_digest == $m.output_digest and
     (if $plant == "unchanged" then
        .original == .output_digest and .original_card == .card and .different_runs == 0
      elif $plant == "clean" then
        .world_card == .card and .status == "loaded" and has("refusal_code") and .refusal_code == null
      else
        (.world_card | test("^[0-9a-f]{64}$")) and .world_card != .card and
        .status == "CardDigestMismatch" and .refusal_code == 525
      end))
  ' "$dir/validate_log.json"
}

# Require a valid unmet log for each named control, including evidence that
# the intended fault, rather than an unrelated error, reached its predicate.
hosted_expected_failure() {
  local name="$1" plant="$2" step="$3" rc="$4"
  local dir="target/e2e/$name/plant-$plant"
  [[ "$rc" == 2 ]] || return 1
  if [[ "$name:$plant" == m0_harn1_record:undeclared_key ]]; then
    # The Week-0 runner writes log.jsonl. Its validator returns the run
    # exit even when the log is valid. Reject unrelated ledger failures.
    local verdict digest validated=0
    verdict="$(python3 -I e2e/lib/week0_validate.py validate "$dir")" || validated=$?
    digest="$(sha256sum "$dir/target/ledger-check/report.json")" || return 1
    [[ "$step" == ledger_check && "$validated" == 2 ]] &&
    jq -e '.exit == 2 and .verdict == "Valid" and .met == false' <<<"$verdict" &&
    jq -es --arg digest "sha256:${digest%% *}" '
      (.[2] | .object == "target/ledger-check/report.json" and .digest == $digest) and
      (.[-1] | .tag == "summary" and .script == "m0_harn1_record" and .bead == "BD-0293" and
        .plant == "undeclared_key" and .run_id == "plant-undeclared_key" and
        .denominator == 4 and .passed == 2 and .failed == 1 and .unexecuted == 1 and
        .faults == 0 and .skipped == 0 and .first_failing == "ledger_check") and
      ([.[] | select(.tag == "artifact_step") | [.step,.verdict,.child_exit]] ==
        [["run_report","pass",0],["record_fields","pass",0],["ledger_check","fail",3],
         ["bd0012_use","unexecuted",null]])
    ' "$dir/log.jsonl" &&
    jq -e '.violations == 1 and .undeclared_keys == 1 and
      (.details | length == 1) and .details[0].rule == "ledger/undeclared-key" and
      .details[0].path == "docs/delivery/gates/GATE-HARN-1/2026-12-02-week1-acceptance.md"' \
      "$dir/target/ledger-check/report.json"
    return
  fi
  jq -e --arg name "$name" --arg plant "$plant" --arg step "$step" '
    .exit_code == 2 and .verdict.verdict == "Valid" and .verdict.met == false and
    .plan_plant == $plant and
    (.records[-1] | .tag == "summary" and .script == $name and .plant == $plant and
      .run_id == ("plant-" + $plant) and .faults == 0 and .skipped == 0 and
      .passed + .failed + .unexecuted == .denominator) and
    (if $name == "m1_ballast_battery" and $plant == "skip" then
       (.records[-1] | .passed == 3 and .failed == 0 and .unexecuted == 1) and
       (.records[-2] | .step == $step and .verdict == "unexecuted")
     else
       (.records[-1] | .first_failing == $step and .failed == 1) and
       ([.records[] | select(.step == $step and .verdict == "fail")] | length == 1)
     end)
  ' "$dir/validate_log.json" || return 1
  case "$name:$plant" in
    regime_register:*) hosted_regime_failure "$dir" "$plant" "$step" ;;
    m1_possession_grant:no_possession_check)
      jq -e '.proposed == true and .admitted == true and .refused == false and
        .usage_count == 1 and .registered == false' "$dir/work_without_possession.json" &&
      jq -e '(.records[-1] | .denominator == 6 and .passed == 5 and .unexecuted == 0) and
        any(.records[]; .step == "work_without_possession" and .child_exit == 0 and .verdict == "fail")' \
        "$dir/validate_log.json" ;;
    regime_hos_ptc_rows:wrong_threshold)
      jq -e '.event == "frr.regime.show/1" and .data.result.id == 236032 and
        .data.result.us_rule.signal.freight_mph == 50 and .data.result.us_rule.signal.passenger_mph == 60' \
        "$dir/steps/ptc_d2/envelope.json" ;;
    regime_hos_ptc_rows:domestic_copy)
      jq -e '.outcome == "loaded" and .row == 2110302 and .jurisdiction == "Us"' "$dir/foreign.json" &&
      jq -e 'any(.records[]; .step == "foreign" and .child_exit == 0 and .verdict == "fail")' "$dir/validate_log.json" ;;
    regime_audit_planted:*)
      python3 -IB e2e/lib/regime_audit.py check "$dir" "$plant" "${FRR_HARNESS_BIN:-${CARGO_TARGET_DIR:-target}/debug/frr-harness}" ;;
    micro_t2a_compile:*) hosted_micro_compile_failure "$dir" "$plant" "$step" ;;
    net_carrier_build:*)
      python3 -IB e2e/lib/test_net_carrier_build.py --check-capture "$dir" "$plant" "$step" "$rc" ;;
    net_sa_firewall_wiring:*)
      python3 -IB e2e/lib/test_net_sa_firewall.py --check-capture "$dir" "$plant" "$step" "$rc" ;;
    net_coverage_by_country:*)
      python3 -IB e2e/lib/test_net_coverage_by_country.py --check-capture "$dir" "$plant" "$step" "$rc" ;;
    net_rights_parity:*)
      python3 -IB e2e/lib/test_net_rights_parity.py --check-capture "$dir" "$plant" "$step" "$rc" ;;
    gen_roadbed_family:*|gen_isolation_roadbed:*)
      python3 -IB "e2e/lib/test_$name.py" --check-capture "$dir" "$plant" "$step" "$rc" ;;
    kernel_border_and_disruption_payloads:*)
      local field checksum
      case "$plant:$step" in
        clearance_split:apply_typed_events) field=physical_tick ;;
        duplicate:apply_typed_events) field=boundary_count ;;
        same_employee:apply_typed_events) field=employees ;;
        lose_tick:apply_typed_events) field=endpoints ;;
        alias_cause:apply_typed_events) field=cause ;;
        swap_table:compare_resume) field=swap ;;
        legacy:compare_resume) field=legacy ;;
        drop_cut:compare_resume) field=resumes ;;
        *) return 1 ;;
      esac
      checksum="$(sha256sum < "$dir/$step.json")" || return 1
      jq -e --arg step "$step" --arg sha "sha256:${checksum%% *}" '
        (.records[-1] | .bead == "BDX-0126" and .denominator == 3 and
         .passed == (if $step == "apply_typed_events" then 1 else 2 end)) and
        any(.records[]; .tag == "artifact_step" and .step == $step and
          .child_exit == 0 and .digest == $sha and .verdict == "fail")
      ' "$dir/validate_log.json" &&
      jq -e --arg plant "$plant" --arg field "$field" '
        .plant == $plant and .activated == 1 and .violations == 1 and
        .planned == 12 and .checked == .planned and (.cases | length) == .planned and
        (.errors | length) == 1 and .errors[0].case == "relief-40-disrupted" and
        .errors[0].field == $field and .errors[0].expected != .errors[0].actual
      ' "$dir/$step.json" ;;
    m1_gate_suite_3:*) hosted_store_failure "$dir" "$plant" "$step" ;;
    net_schema_purity:forbidden_dep)
      jq -e '.exit_code == 0 and .forbidden_in_closure == ["frr-ingest"] and
        .forbidden_in_dev_deps == []' "$dir/step2_closure_pure.json" ;;
    net_schema_purity:planted_accepted)
      jq -e '.exit_code == 0 and .violations == 0 and .checked_roots == ["frr-net-schema"] and
        .exact_findings == false and .rules == [] and .details == []' "$dir/step4_planted_ingest.json" ;;
    net_schema_purity:corrupt_golden)
      jq -e --slurpfile expected fixtures/net_schema/canonical_digests.json '
        .exit_code == 0 and .passed == 1 and .failed == 0 and .golden_valid and
        .golden_count == 12 and .computed_count == 12 and .digest_match == false and
        .computed == ($expected[0] | .link = ("0" * 64)) and .computed != $expected[0]
      ' "$dir/step5_golden_digests.json" ;;
    gen_mini_freeze:unversioned_edit)
      local sha
      sha="$(sha256sum < "$dir/edit.json")" || return 1
      [[ "$step" == edit ]] &&
      jq -e '. == {"status":"accepted"}' "$dir/edit.json" &&
      jq -e --arg digest "sha256:${sha%% *}" '
        (.records[-1] | .bead == "BD-0273" and .denominator == 5 and .passed == 3 and .unexecuted == 1) and
        any(.records[]; .step == "edit" and .tag == "artifact_step" and
          .verdict == "fail" and .child_exit == 0 and .digest == $digest)
      ' "$dir/validate_log.json" ;;
    gen_disclosure_draws:average_of_means)
      [[ "$step" == disclosures ]] &&
      python3 -IB e2e/lib/gen_disclosure_draws.py verify-average "$dir" ;;
    gen_shortline_worlds:tampered_card_loads)
      # physical_cards publishes the counts before asserting zero acceptances.
      # The planted loader trips that assertion in libtest (101), so require
      # the particular failure as well as the runner's unmet predicate (2).
      [[ "$step" == tampered_card ]] &&
      hosted_shortline_artifact "$dir" tampered_card tamper.json 4 101 &&
      jq -e --slurpfile report "$dir/tamper.json" \
            --rawfile diag "$dir/steps/tampered_card/producer.diag" '
        ($report == [{reality:"no-claim", synthetic:true, checked:3, loaded_cards:9,
          refused:false, rejected:[], card_refusal_code:null, refusal_exit:null}]) and
        any(.records[]; .step == "tampered_card" and .object == "tamper.json" and
          ({checked, loaded_cards, refused, rejected, card_refusal_code, refusal_exit}
            == ($report[0] | del(.reality, .synthetic)))) and
        ($diag | split("\n") as $lines |
          ($lines | index("test card_digest_mismatch_refused ... FAILED") != null) and
          all("davis", "tedb", "profile"; . as $card |
            $lines | index("MUTANT_ACTIVATED: mut-card-digest-skip (accepted substituted \($card):sl1-synthetic/v1)") != null) and
          contains("assertion `left == right` failed: a substituted physical card loaded\n  left: 3\n right: 0\n"))
      ' "$dir/validate_log.json" ;;
    gen_shortline_worlds:omit_card_citation)
      jq -e '
        .citation_errors == ["gen:shortline-mini/v1.comparison"] and
        .parent.physical == .physical and (.physical | length) == 3 and
        .mini == (.parent | del(.physical["profile:sl1-synthetic/v1"]))
      ' "$dir/card_citations.json" &&
      hosted_shortline_artifact "$dir" card_citations card_citations.json 5 0 ;;
    gen_shortline_worlds:requires_snapshot)
      jq -e --slurpfile original "$dir/shortline_layout.json" '
        .missing == "archive/week0_manifest.jsonl" and
        .built == ["shortline"] and .matched == ["shortline"] and
        .commitments == {"shortline": $original[0].world_digest}
      ' "$dir/clean_rebuild.json" &&
      hosted_shortline_artifact "$dir" clean_rebuild clean_rebuild.json 6 1 ;;
    gen_seal_generated:launcher_skips_seal)
      local cache_sha
      cache_sha="$(sha256sum < "$dir/withdrawn.json")" || return 1
      grep -Fq 'MUTANT_ACTIVATED: launcher_skips_seal (cached world admission)' \
        "$dir/steps/withdrawn/producer.diag" &&
      jq -e --arg hash "sha256:${cache_sha%% *}" --slurpfile before "$dir/launch.json" \
          --slurpfile after "$dir/withdrawn.json" '
        .plan_bead == "BD-0330" and .plan_self_test == false and
        (.records[-1] | .denominator == 7 and .passed == 2 and .unexecuted == 4) and
        (.records[2] | .step == "withdrawn" and .child_exit == 0 and .digest == $hash and
          .admitted and .stale and .refused == false and .exit == 0) and
        ($before[0] | .world == "gen:shortline/v1" and .admitted and .consumer == "BD-0330") and
        $after == [($before[0] + {stale:true, observed_code:null})]
      ' "$dir/validate_log.json" ;;
    gen_isolation_generated:leak_passes)
      jq -e '.trial | .copied and .issued == 1 and .delivered == 1 and .refusal == null' \
        "$dir/report_leak.json" &&
      grep -Fq 'MUTANT_ACTIVATED: mut-answer-key-leak ' "$dir/steps/report_leak/producer.diag" ;;
    gen_isolation_generated:wrong_refusal)
      jq -e '.trial | .refusal == {"family":"Authority","code":301,"exit":7} and
        .delivered_rows == 0 and .unchanged' "$dir/cross_firm_delivery.json" ;;
    gen_isolation_generated:unequal_twin_bytes)
      jq -e '.trial | .bytes_equal == false and .differences == ["actor_bytes"] and
        .receipts_equal and .receipts[0] == .receipts[1]' "$dir/twin_bytes.json" ;;
    gen_clean_checkout:*)
      jq -e --arg step "$step" 'any(.records[]; .step == $step and
        .child_exit == (if $step == "build_mini" then 1 else 0 end))' "$dir/validate_log.json" ;;
    ingest_parsers:*|m0_cab_cli:wrong_refusal)
      jq -e --arg step "$step" --arg plant "$plant" '
        any(.records[]; .step == $step and .tag == "cab_step" and
          ([.exit_code,.refusal_code] ==
            (if $plant == "wrong_repair" then [3,"RC-275"]
             elif $plant == "wrong_refusal" then [4,"RC-612"] else [0,null] end)))
      ' "$dir/validate_log.json" ;;
    m0_cab_capture_replay:omit_refusal|m0_cab_capture_pairs:extra_terminator)
      python3 -IB e2e/lib/cab_pairs.py check "$dir" "$name" "$plant" "$rc" ;;
    m1_kernel_closure:rule_disabled)
      jq -e '
        (.records[-1] | .bead == "BD-0095.3" and .denominator == 6 and
          .passed == 1 and .unexecuted == 4) and
        ([.records[] | select(.tag == "artifact_step" and .verdict != "unexecuted")
          | [.step,.verdict,.child_exit]] ==
            [["clean-tree","pass",0],["planted-tree-1","fail",0]])' "$dir/validate_log.json" &&
      jq -e '
        .check == "check-deps" and .fixture == "id57/reverse" and
        .violations == 0 and .details == [] and .ineligible == 0 and
        (.rules | index("Pure checker profile and kernel closure") == null) and
        (.closures | length == 1) and
        (.closures[0] | .root == "plan" and .eligible and .evidence == "captured" and
          any(.packages[]; startswith("frr-kernel@")))' "$dir/$step.json" ;;
    m1_ballast_battery:lost_obligation)
      jq -e '.passed == false and .lost_obligations > 0 and .orphan_publications == 0 and
        .fence_violations == 0' "$dir/restart.json" ;;
    m1_ballast_battery:surviving_mutant)
      jq -e '.passed == false and .report.summary.survived == 1 and
        .report.summary.killed == 4 and .report.summary.invalid_run == 0 and
        any(.report.mutants[]; .id == "mut-rt3-early-ack" and .activation > 0 and
            .verdict == "Survived")' "$dir/mutations.json" ;;
    m1_ballast_battery:skip) [[ ! -e "$dir/dry/receipt.json" ]] ;;
    m1_yard_battery:drop_replication)
      jq -e '.passed == false and .test_exit == 101 and .missing_enrolment == true and
        .failed == ["queues::ta4_endpoint_filter_plant_refused"] and
        .trials.endpoint.matched_growth > 0 and .trials.endpoint.yard.n == 256' "$dir/$step.json" ;;
    m1_yard_battery:one_fewer_receiving)
      jq -e '.passed == false and .test_exit == 101 and
        .failed == ["queues::po_yard_5_equal_server_control"] and
        .trials.control.equivalent == false and
        .trials.control.yard == .trials["missing-receiving"].yard and
        .trials.control.reference == .trials.mm8.reference and
        .trials.control.seconds_interval[0] > 120 and
        .trials.control.probability_interval[0] > 0.02' "$dir/$step.json" ;;
    m0_fa_money_core_admission:envelope_mismatch)
      jq -e '.ok == false and (.supported_size | contains("..40"))' "$dir/envelope.json" ;;
    *) return 1 ;;
  esac
}
