#!/usr/bin/env bash
# BD-0007.3 self-test fixture: three steps whose predicates hold (exit 0).
# Under E2E_PLANT=forge_summary it also writes its own summary line, which the
# runner's summary then duplicates, so the log is invalid (exit 3).
set -euo pipefail
source "$(cd "$(dirname "$0")/../../lib" && pwd)/week0_runner.sh"
w0_plan BD-0007.3 \
  one a.json 'violations == 0' \
  two b.json 'rows == 7 && status == "ok"' \
  three c.json 'len(items) == 2 && child_exit == 0'
w0_artifact_step one a.json 'violations == 0' -- sh -c 'printf "{\"violations\": 0}" > a.json'
w0_artifact_step two b.json 'rows == 7 && status == "ok"' -- sh -c 'printf "{\"rows\": 7, \"status\": \"ok\"}" > b.json'
w0_artifact_step three c.json 'len(items) == 2 && child_exit == 0' -- sh -c 'printf "{\"items\": [1, 2]}" > c.json'
if [ "${E2E_PLANT:-}" = "forge_summary" ]; then
  printf '{"tag":"summary","denominator":3,"passed":3,"failed":0,"skipped":0,"unexecuted":0}\n' >> "$W0_RUN_DIR/log.jsonl"
fi
w0_finish
