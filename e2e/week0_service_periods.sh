#!/usr/bin/env bash
# BDX-0129. Run offline with W0_SECOND_ROOT and FRR_ARCHIVE_BIN set.
# W0_ARCHIVE_{INVENTORY,MANIFEST,STORE} and W0_RETAINED_MANIFEST may
# point to a retained December 2 cut. W0_OUT_ROOT must have free space.
# Repeat with E2E_PLANT=historic_gap in a fresh run. Verify either run
# with python3 -I e2e/lib/week0_service_periods.py verify <run-directory>.
set -euo pipefail
umask 077
HERE="$(cd "$(dirname "$0")" && pwd)"
source "$HERE/lib/week0_runner.sh"
export W0_INPUT_DIR="$PWD"
case "${E2E_PLANT:-}" in
  ""|historic_gap) ;;
  *) echo "unknown service-period plant" >&2; exit 3 ;;
esac
if [ -z "${W0_SECOND_ROOT:-}" ] || [ -e "$W0_RUN_DIR" ]; then
  echo "set W0_SECOND_ROOT and choose a fresh Week-0 run directory" >&2
  exit 3
fi

# One case per file in custody, per logical record in each independent
# population, then eight production comparisons and five adverse controls.
prefix='violations == 0 && checked == planned && planned > 0 && planned =='
w0_plan BDX-0129 \
  custody custody.json "$prefix 8" \
  historical historical.json "$prefix 3300" \
  affected affected.json "$prefix 1113" \
  effective_view effective_view.json "$prefix 13"

compare_service_step() {
  w0_artifact_step "$1" "$1.json" "$prefix $2" -- \
    python3 -I "$HERE/lib/week0_service_periods.py" "$1"
}
compare_service_step custody 8
compare_service_step historical 3300
compare_service_step affected 1113
compare_service_step effective_view 13
w0_finish
