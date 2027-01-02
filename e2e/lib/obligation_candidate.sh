#!/usr/bin/env bash
# Same build identity and toolchain for both halves of BDX-0049 and BD-0046.
set -euo pipefail
: "${RUNNER_TEMP:?}" "${GITHUB_SHA:?}" "${GITHUB_RUN_ID:?}" "${GITHUB_RUN_ATTEMPT:?}"
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
git diff --quiet HEAD --
batch="$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT"
export BUILD_SSD="$RUNNER_TEMP/frr-build" CARGO_TARGET_DIR="$RUNNER_TEMP/frr-build/target"
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$BUILD_SSD"
case "$(uname -sm)" in
  "Linux x86_64") host=linux; target=x86_64-unknown-linux-gnu
    checksum=b5456fc28e6a738961c9631fb8dc3435270044914e7376fe828a9b398107c745 ;;
  "Darwin arm64") host=macos; target=aarch64-apple-darwin
    checksum=753f22d9093470697dde0ea17649990794d8a497b5abf615e632c3e5d631169d ;;
  *) echo "unsupported reference host" >&2; exit 3 ;;
esac
rustup toolchain install 1.100.0 --profile minimal
tools="$RUNNER_TEMP/proof-tools"
mkdir "$tools"
curl --fail --location --retry 2 --output "$tools/rch.tar.gz" \
   "https://github.com/Dicklesworthstone/remote_compilation_helper/releases/download/v2.1.37/rch-v2.1.37-$target.tar.gz"
printf '%s  %s\n' "$checksum" "$tools/rch.tar.gz" | shasum -a 256 -c -
tar -xzf "$tools/rch.tar.gz" -C "$tools"
rch_bin="$(find "$tools" -type f -name rch -print)"
test -x "$rch_bin"
export PATH="${rch_bin%/*}:$PATH"
out="$RUNNER_TEMP/proof"
case "$1" in
  runtime-collect)
    out="$RUNNER_TEMP/runtime-inputs"
    rch exec -- cargo test --locked -p frr-harness --example obligation_evidence -- runtime::tests:: --show-output
    rch exec -- cargo build --locked -p frr-harness --example obligation_evidence
    "$CARGO_TARGET_DIR/debug/examples/obligation_evidence" runtime-collect "$GITHUB_SHA" "$batch" "$out"
    git diff --quiet HEAD --
    pin="$(shasum -a 256 "$out/inputs.json" | awk '{print $1}')"
    printf '%s=sha256:%s\n' "$host" "$pin" >> "$GITHUB_OUTPUT"
    ;;
  runtime-replay)
    out="$RUNNER_TEMP/runtime-inputs"
    rch exec -- cargo run --locked -p frr-harness --example obligation_evidence -- runtime-replay \
      "$GITHUB_SHA" "$batch" "$RUNNER_TEMP/runtime-review" \
      "$out/linux/inputs.json" "${LINUX_SHA:?}" "$out/macos/inputs.json" "${MACOS_SHA:?}"
    git diff --quiet HEAD --
    ;;
  collect)
    rch exec -- cargo test --locked -p frr-harness --example obligation_evidence -- --show-output
    rch exec -- cargo run --locked -p frr-harness --example obligation_evidence -- collect "$GITHUB_SHA" "$batch" "$out"
    pin="$(shasum -a 256 "$out/inputs.json" | awk '{print $1}')"
    printf '%s=sha256:%s\n' "$host" "$pin" >> "$GITHUB_OUTPUT"
    ;;
  replay)
    rch exec -- cargo build --locked -p frr-harness --bin frr-harness --example obligation_evidence
    export FRR_PROOF_BIN="$CARGO_TARGET_DIR/debug/examples/obligation_evidence"
    export FRR_HARNESS_BIN="$CARGO_TARGET_DIR/debug/frr-harness"
    args=("$GITHUB_SHA" "$batch" "$out/linux/inputs.json" "${LINUX_SHA:?}" "$out/macos/inputs.json" "${MACOS_SHA:?}")
    bash e2e/m0_obligation_evidence.sh "${args[@]}" || {
      rc=$?
      # Show the driver's first mismatch in the job, even when the runner
      # captured stderr. Keep the full inputs and run pack in the artifact.
      for step in controls transition negatives; do
        report="target/e2e/m0_obligation_evidence/$batch/$step.json"
        if test -f "$report"; then
          jq -ac --arg step "$step" 'select(.first_mismatch != null) | {step:$step,first_mismatch}' "$report" >&2 ||
            printf 'Unreadable report at %s\n' "$report" >&2
        fi
      done
      exit "$rc"
    }
    # An unrelated parent must fail before the transition. The runner
    # retains the pack and both unexecuted steps.
    rc=0
    E2E_RUN_ID="$batch-unrelated" bash e2e/m0_obligation_evidence.sh "${args[@]}" || rc=$?
    test "$rc" = 2
    log="target/e2e/m0_obligation_evidence/$batch-unrelated/log.jsonl"
    jq -es 'last | .denominator == 3 and .first_failing == "controls" and .unexecuted == 2' "$log"
    jq -e '.first_mismatch == "unrelated parent run"' "${log%/*}/controls.json"
    ;;
  *) exit 4 ;;
esac
