#!/usr/bin/env bash
# BD-0007.3 self-test fixture: step `check` fails its predicate, so `after` is
# recorded unexecuted and the run exits 2.
set -euo pipefail
source "$(cd "$(dirname "$0")/../../lib" && pwd)/week0_runner.sh"
w0_plan BD-0007.3 \
  produce r.json 'violations == 0' \
  check r.json 'rows >= 10' \
  after r.json 'violations == 0'
w0_artifact_step produce r.json 'violations == 0' -- sh -c 'printf "{\"violations\": 0, \"rows\": 3}" > r.json'
w0_artifact_step check r.json 'rows >= 10'
w0_artifact_step after r.json 'violations == 0'
w0_finish
