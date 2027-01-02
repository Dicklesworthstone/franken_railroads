#!/usr/bin/env bash
# BD-0103. Run the production desk and possession state machine on a scripted clock.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"

bin="$(dirname "$FRR_HARNESS_BIN")"
driver="${FRR_MOW_HARNESS:-$bin/examples/mow-harness}"
negative="$driver"
case "${E2E_PLANT:-}" in
  "") ;;
  no_possession_check) negative="${FRR_MOW_PLANT_BIN:-$bin/examples/mow-harness-no-possession}" ;;
  *) echo "unknown possession plant" >&2; exit 3 ;;
esac
scenario="$E2E_REPO/fixtures/mow/possession_basic.toml"
registry="$E2E_REPO/registries/refusals.toml"
if [[ ! -r "$scenario" || ! -r "$registry" || ! -x "$driver" || ! -x "$negative" ]]; then
  echo "missing possession scenario, refusal register or driver" >&2
  exit 3
fi
e2e_plan --spec - <<'PLAN'
{
  "bead": "BD-0103",
  "breakdown": {
    "setup": "Synthetic crew and track with a scripted clock, no Cab or kernel"
  },
  "steps": [
    {
      "step": "scenario_digest",
      "kind": "artifact_step",
      "object": "scenario_digest.json",
      "required": true,
      "predicate": "child_exit == 0 && blake3 == \"83b48d561551151e1787cf41015a4902ce0468db71903d0625423a59bf766780\"",
      "record": [
        "blake3"
      ]
    },
    {
      "step": "window_proposed",
      "kind": "artifact_step",
      "object": "window_proposed.json",
      "required": true,
      "predicate": "child_exit == 0 && proposed == true && spot_repair == true && alternatives == 5 && len(proposal_digest) == 64",
      "record": [
        "proposal_digest",
        "prior",
        "asset",
        "mapping",
        "proposed",
        "alternatives",
        "spot_repair"
      ]
    },
    {
      "step": "grant_work_release_order",
      "kind": "artifact_step",
      "object": "grant_work_release_order.json",
      "required": true,
      "predicate": "child_exit == 0 && ordered == true && len(states) == 4 && usage_count == 2",
      "record": [
        "ordered",
        "states",
        "ticks",
        "attempt_at",
        "complete_at",
        "possession",
        "attempt_id",
        "work_id",
        "usage_count"
      ]
    },
    {
      "step": "work_without_possession",
      "kind": "artifact_step",
      "object": "work_without_possession.json",
      "required": true,
      "predicate": "child_exit == 0 && proposed == true && refused == true && registered == true && admitted == false && exit == 7 && usage_count == 0",
      "record": [
        "proposed",
        "refused",
        "admitted",
        "registered",
        "code",
        "registry_code",
        "exit",
        "usage_count"
      ]
    },
    {
      "step": "usage_digests",
      "kind": "artifact_step",
      "object": "usage_digests.json",
      "required": true,
      "predicate": "child_exit == 0 && usage_count == 2 && attempt == \"36a6aec384484d401969d3a9569f65f44730f933c901268e49f63ff86b95f43e\" && completion == \"d9cb2be2fa06e3ed118af4347903d7d1cca475d07dbec47b374e072fba221c84\"",
      "record": [
        "attempt",
        "completion",
        "usage_count"
      ]
    },
    {
      "step": "replay_digest",
      "kind": "artifact_step",
      "object": "replay_digest.json",
      "required": true,
      "predicate": "child_exit == 0 && equal == true && len(original) == 64 && len(replay) == 64",
      "record": [
        "equal",
        "original",
        "replay"
      ]
    }
  ]
}
PLAN
for step in scenario_digest window_proposed grant_work_release_order \
            work_without_possession usage_digests replay_digest; do
  exe="$driver"
  if [[ "$step" == work_without_possession ]]; then
    exe="$negative"
  fi
  e2e_artifact_step "$step" "$step.json" sha256 -- \
    "$exe" "$step" "$scenario" "$registry" "$E2E_RUN_DIR"
done
e2e_finish
