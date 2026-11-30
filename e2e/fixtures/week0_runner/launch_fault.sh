#!/usr/bin/env bash
# BD-0007.3 self-test fixture: the producer of step `produce` does not exist,
# a runner_fault with phase `launch`; the run exits 3.
set -euo pipefail
source "$(cd "$(dirname "$0")/../../lib" && pwd)/week0_runner.sh"
w0_plan BD-0007.3 \
  produce r.json 'violations == 0' \
  after r.json 'violations == 0'
w0_artifact_step produce r.json 'violations == 0' -- frr-w0-no-such-producer --out r.json
w0_artifact_step after r.json 'violations == 0'
w0_finish
