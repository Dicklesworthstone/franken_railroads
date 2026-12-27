#!/usr/bin/env bash
# BD-0081.1. Measure a fresh native backlog, then independently replay
# the five stored decisions. A fresh measurement never replaces a filing.
set -euo pipefail
case "${E2E_PLANT:-}" in
  ""|no_host|merged_kinds) ;;
  *) echo "unknown GATE-SUITE-3 plant" >&2; exit 3 ;;
esac
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
absolute() {
  case "$1" in /*) printf '%s' "$1" ;; *) printf '%s/%s' "$PWD" "$1" ;; esac
}
XTASK_BIN="$(absolute "${XTASK_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/xtask}")"
FRR_BENCH_BIN="$(absolute "${FRR_BENCH_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/frr-bench}")"
export XTASK_BIN FRR_BENCH_BIN
basis=ledger
if [[ -n "${FRR_SUITE3_FIXTURE:-}" ]]; then basis=isolated-test-only; fi
plan='
{
  "bead":"BD-0081.1",
  "breakdown":{"basis":"'"$basis"'","gate":"GATE-SUITE-3"},
  "steps":[
    {"step":"backlog-bench","kind":"artifact_step","required":true,"object":"backlog-bench.json",
     "predicate":"child_exit == 0 && schema == \"frr.bench.backlog/1\" && len(host.host) > 0 && host.scheduled_cores > 0 && host.load_milli >= 0 && host_contended != null && measurements.appends_per_second_milli > 0 && measurements.query_p50_ns > 0 && measurements.query_p99_ns >= measurements.query_p50_ns && len(measurements.backlog) == 64",
     "record":["host_contended","workload","host","failure"]},
    {"step":"record-suite-parity","kind":"artifact_step","required":true,"object":"record-suite-parity.json",
     "predicate":"child_exit == 0 && key == \"suite-parity\" && record_matches == true && decided == true && undeclared_keys == 0 && template_violations == 0 && path_violations == 0 && unresolved_links == 0 && violations == 0",
     "record":["key","source","source_sha256","decision","record_matches","replay_sha256","failure"]},
    {"step":"record-crash-cuts","kind":"artifact_step","required":true,"object":"record-crash-cuts.json",
     "predicate":"child_exit == 0 && key == \"crash-cuts\" && record_matches == true && decided == true && undeclared_keys == 0 && template_violations == 0 && path_violations == 0 && unresolved_links == 0 && violations == 0",
     "record":["key","source","source_sha256","decision","record_matches","replay_sha256","failure"]},
    {"step":"record-isolation","kind":"artifact_step","required":true,"object":"record-isolation.json",
     "predicate":"child_exit == 0 && key == \"isolation\" && record_matches == true && decided == true && undeclared_keys == 0 && template_violations == 0 && path_violations == 0 && unresolved_links == 0 && violations == 0",
     "record":["key","source","source_sha256","decision","record_matches","replay_sha256","failure"]},
    {"step":"record-reopen","kind":"artifact_step","required":true,"object":"record-reopen.json",
     "predicate":"child_exit == 0 && key == \"reopen\" && record_matches == true && decided == true && undeclared_keys == 0 && template_violations == 0 && path_violations == 0 && unresolved_links == 0 && violations == 0",
     "record":["key","source","source_sha256","decision","record_matches","replay_sha256","failure"]},
    {"step":"record-backlog","kind":"artifact_step","required":true,"object":"record-backlog.json",
     "predicate":"child_exit == 0 && key == \"backlog\" && record_matches == true && decided == true && undeclared_keys == 0 && template_violations == 0 && path_violations == 0 && unresolved_links == 0 && violations == 0",
     "record":["key","source","source_sha256","decision","record_matches","replay_sha256","failure"]},
    {"step":"key-file","kind":"artifact_step","required":true,"object":"key-file.json",
     "predicate":"child_exit == 0 && schema_errors == 0 && violations == 0 && len(active) == 5",
     "record":["key_sha256","active","failure"]},
    {"step":"uses-files","kind":"artifact_step","required":true,"object":"uses-files.json",
     "predicate":"child_exit == 0 && violations == 0 && resolved == true && use_count >= 0",
     "record":["checked","use_count","commit","scope","failure"]}
  ]
}'
e2e_plan --spec - < <(printf '%s\n' "$plan")
for step in backlog-bench record-suite-parity record-crash-cuts record-isolation \
    record-reopen record-backlog key-file uses-files; do
  e2e_artifact_step "$step" "$step.json" sha256 -- python3 -I "$here/lib/m1_gate_suite_3.py" "$step"
done
e2e_finish
