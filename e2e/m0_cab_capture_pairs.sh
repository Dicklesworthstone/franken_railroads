#!/usr/bin/env bash
# BDX-0057. Set E2E_PLANT=extra_terminator to break the candidate's setup envelope.
set -euo pipefail
umask 077
[[ $# -eq 0 ]] || exit 4
case "${E2E_PLANT:-}" in ""|extra_terminator) ;; *) exit 4 ;; esac
HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"
HELPER="$HERE/lib/cab_pairs.py"
FRR_BIN="${FRR_BIN:-${CARGO_TARGET_DIR:-$E2E_REPO/target}/debug/frr}"
case "$FRR_BIN" in /*) ;; *) FRR_BIN="$PWD/$FRR_BIN" ;; esac
export FRR_BIN
[[ -x "$FRR_BIN" && ! -e "$E2E_RUN_DIR" && ! -L "$E2E_RUN_DIR" ]] || exit 3
mkdir -p "$(dirname "$E2E_RUN_DIR")"
mkdir "$E2E_RUN_DIR"

e2e_plan --spec - < <(python3 -IB "$HELPER" plan)
e2e_artifact_step pairs pairs.json 'child_exit == 0 && ok == true' -- python3 -IB "$HELPER" pairs
e2e_finish
