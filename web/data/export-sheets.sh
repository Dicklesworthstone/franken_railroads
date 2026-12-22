#!/usr/bin/env bash
# Exports the two train sheets the website replays, with the README's
# "Reproduce the crew comparison" command. Output names must be new.
set -euo pipefail
cd "$(dirname "$0")/../.."
run() {
  rch exec -- cargo xtask run-physical --card shortline-mini/v1 --seed 42 \
    --operation haulage --freight fixtures/shortline/retimed-freight.json \
    --equipment fixtures/shortline/replay-equipment.json --crew web/data/meet-duties.json \
    --power fixtures/shortline/power-pool.json --fuel fixtures/shortline/replay-fuel.json \
    --crew-pay fixtures/shortline/replay-crew-pay.json "$@"
}
run --train-sheet web/data/normal-crew.json --report web/data/normal-run.json
run --possessions fixtures/shortline/replay-work.json \
  --train-sheet web/data/held-crew.json --report web/data/held-run.json
