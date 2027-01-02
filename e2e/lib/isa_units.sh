#!/usr/bin/env bash
# Named unit tests whose beads require both reference ISAs (x86_64 Linux and
# AArch64 macOS). The self-hosted lane's macOS job logs return BlobNotFound
# and rch is saturated, so the hosted pair in isa-units.yml is the readable
# record. Each row prints `ISA_UNIT <bead> ok|FAILED: <args>`; every row runs
# even after a failure. Remove a row when its bead closes, and the workflow
# when the lane's macOS logs are readable again.
set -euo pipefail
: "${RUNNER_TEMP:?}" "${GITHUB_SHA:?}"
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
git diff --quiet HEAD --
export BUILD_SSD="$RUNNER_TEMP/frr-build" CARGO_TARGET_DIR="$RUNNER_TEMP/frr-build/target"
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$BUILD_SSD"
# Same pinned rch release and checksums as obligation_candidate.sh.
case "$(uname -sm)" in
  "Linux x86_64") target=x86_64-unknown-linux-gnu
    checksum=b5456fc28e6a738961c9631fb8dc3435270044914e7376fe828a9b398107c745 ;;
  "Darwin arm64") target=aarch64-apple-darwin
    checksum=753f22d9093470697dde0ea17649990794d8a497b5abf615e632c3e5d631169d ;;
  *) echo "unsupported reference host" >&2; exit 3 ;;
esac
rustup toolchain install 1.100.0 --profile minimal
tools="$RUNNER_TEMP/isa-tools"
mkdir "$tools"
curl --fail --location --retry 2 --output "$tools/rch.tar.gz" \
   "https://github.com/Dicklesworthstone/remote_compilation_helper/releases/download/v2.1.37/rch-v2.1.37-$target.tar.gz"
printf '%s  %s\n' "$checksum" "$tools/rch.tar.gz" | shasum -a 256 -c -
tar -xzf "$tools/rch.tar.gz" -C "$tools"
rch_bin="$(find "$tools" -type f -name rch -print)"
test -x "$rch_bin"
export PATH="${rch_bin%/*}:$PATH"
echo "ISA_HOST $(uname -sm) $(rustc -vV | grep '^host:') commit $GITHUB_SHA"

rc=0
run() {
  local bead="$1"
  shift
  echo "::group::$bead: cargo test $*"
  if rch exec -- cargo test --locked "$@"; then
    echo "ISA_UNIT $bead ok: $*"
  else
    echo "ISA_UNIT $bead FAILED: $*"
    rc=1
  fi
  echo "::endgroup::"
}

run frr-neo.1.2 -p frr-src --test custody
run frr-neo.1.2 -p frr-src --features fetch --test custody
run frr-neo.1.3 -p frr-core --test taint_lattice
run frr-neo.1.3,frr-neo.5.2 -p frr-src --test taint
run frr-neo.1.3 -p xtask --test lic
run frr-neo.1.4 -p frr-src --test roles
run frr-neo.8.1 -p frr-src --test drift -- --nocapture
run frr-neo.5.4 -p frr-ingest --features fixture-adapter --test evidence_cut
run frr-ily.1.1 -p frr-crew --lib hos::tests
run frr-rv4.1.2 -p frr-regime --test bundle
run frr-rv4.1.3 -p frr-regime --test clauses
run frr-rv4.1.3 -p frr-cli --test regime
run frr-u6r.1 -p frr-kernel --test frontier_queue
# BD-0102 close evidence: the test prints all 40 default-prior card versions to stderr.
run frr-dqw.1 -p frr-degrade --test condition -- --exact default_prior_label_present --nocapture
run frr-lye.10 -p frr-claim --test recipe_known_answers
run frr-lye.5.1 -p frr-claim --test po_epi_05
run frr-lye.5.2 -p frr-claim --test po_epi_10
run frr-lye.5.3 -p frr-claim --test po_epi_13
run frr-hxt.6 -p frr-micro --test fx_kern_13_m1
# BDX-0056/0057. The general e2e job is Linux only. Capture each ISA's
# original sessions, samples and validation on the same default feature set.
cab_root="$RUNNER_TEMP/cab-captures"
mkdir "$cab_root"
export FRR_BIN="$CARGO_TARGET_DIR/debug/frr" FRR_HARNESS_BIN="$CARGO_TARGET_DIR/debug/frr-harness"
if rch exec -- cargo test --locked -p frr-harness --test runner -- --exact runner_cab_digest_audit --nocapture \
    2>&1 | tee "$cab_root/digest-audit.log" &&
    grep -Fq 'test result: ok. 1 passed; 0 failed; 0 ignored;' "$cab_root/digest-audit.log"; then
  echo "ISA_UNIT frr-rlt.13,frr-rlt.14 ok: runner_cab_digest_audit"
else
  echo "ISA_UNIT frr-rlt.13,frr-rlt.14 FAILED: runner_cab_digest_audit"
  rc=1
fi
if rch exec -- cargo build --locked -p frr-cli -p frr-harness --bin frr --bin frr-harness; then
  shasum -a 256 "$FRR_BIN" "$FRR_HARNESS_BIN"
  for case_id in replay:omit_refusal pairs:extra_terminator; do
    name="m0_cab_capture_${case_id%:*}"
    for plant in "" "${case_id#*:}"; do
      id="control-$GITHUB_SHA"
      if [[ -n "$plant" ]]; then id="plant-$plant"; fi
      dir="$cab_root/$name/$id"
      result=0
      E2E_OUT_ROOT="$cab_root" E2E_RUN_ID="$id" E2E_PLANT="$plant" bash "e2e/$name.sh" || result=$?
      if ! python3 -IB e2e/lib/cab_pairs.py check "$dir" "$name" "$plant" "$result"; then
        echo "Cab capture failed on $name/$id (exit $result)" >&2
        rc=1
      fi
    done
  done
else
  rc=1
fi
git diff --quiet HEAD -- || rc=1
exit "$rc"
