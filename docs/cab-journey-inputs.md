# Cab inputs for the three M1 journeys

The operator can inspect the command grammar offline with `frr run until --help`,
`frr robot-docs --section verbs` and `frr robot schema frr.run.until.input/2`.
Each example includes literal tokens and the decoded input. Give the next
process those tokens as distinct arguments. The displayed command is POSIX
shell text, with quoting for opaque values. No client needs to evaluate it.

At M0, a well-formed write reaches RC-612 (exit 4). A read may exit 0 with
`served=false` and a null result. Neither outcome demonstrates a session.
A reserved action such as `frr release approve d:x --bad` still returns
RC-312 (exit 7). A malformed ordinary input exits 2 before dispatch.

## Request a world and a stop

These are **HYPOTHESIS** spellings for slot zero, the maintenance stops and
the two answers. The [fixtures](../crates/frr-cli/tests/fixtures/m1_journey_inputs.json)
supply syntactically valid examples. In a served session use the actual
registered task, committed seed, authorized policy and returned identifiers.

```sh
frr world new \
  --task t:shortline-e2e-mini@b3:4247f869feb9b27c39bd5637c61bd1b0b92abf7c8320887a7b48af8a71950a17 \
  --family gen:shortline-mini/v1 --seed 17 \
  --slot-0 artifact:b3:ddf1f439d055ae1191842d3226a4fb1952446e29af70b7c3376b5b589bdc81df \
  --key mini-03 --robot
frr run until --world w:701 --next-decision --key mini-04 --robot
frr run until --world w:701 --until horizon --key mini-05 --robot
frr eval scorecard --world w:701 --robot
```

A task uses `t:<name>@b3:<digest>`, with 64 lowercase hex digits. The binding
is exactly one of `{"artifact":"b3:<digest>"}` and `{"session":"caller"}`.
The second uses `--slot-0 caller` for an authenticated session. The task
defines the 12 desks. The argument cannot grant a desk, authenticate the
caller or register a task. The scorecard remains an evaluator read.

In the corpus, mini runs use seed 17 with SL1-M1-CAND@1. The full runs
use seed 43 with the F-02 bundle, and the race and onboarding use the
caller. The digest vectors are BLAKE3 of the UTF-8 prefix
`Cab input fixture: ` (including the space) and one of `BDX-0030 mini`,
`BDX-0030 full`, `SL1-M1-CAND@1`, `F-02 bundle`, `onboard proposal`, without
a newline. They identify example bytes only. A repeated seed starts a
distinct request with a fresh write key and a different world identity.

## Inspect and answer the maintenance decision

```sh
frr run until --world w:803 --until pending:maint.window/1 --key full-17 --robot
frr desk pending --world w:803 --desk maintenance --robot
frr decide propose dp:803:0072 --action maint.start-work/seg:S12/win:W5 --key k1 --robot
frr decide propose dp:803:0072 --action maint.request-possession/seg:S12/win:W5 --key k2 --robot
frr decide commit dp:803:0072 --expect-rev 8024 --key k2 --robot
frr run until --world w:803 --until window-end:win:W5 --key full-22 --robot
```

Choose one stop. The valueless switch encodes `until="next-decision"`.
The three `--until` arguments select the horizon, the first pending
maintenance window, or the end of a named window. No default stop is
inferred. The maintenance answers split into `action`, `segment` and
`window`. Segment and window identifiers each take 1–64 letters, digits,
dots, underscores or hyphens after their respective prefixes. Asking to
start work before possession is deliberately premature. Only an actor with
the world state can rule on it. The two uses of `k2` belong to different
verbs within the principal, compartment, session and world generation.

## Preview, repair and commit

```sh
frr desk show dp:7c2:0041
frr decide preview dp:7c2:0041 --alts 3
frr decide propose dp:7c2:0041 --action crew.call --crew E-2,C-1 --key k-76
frr decide propose dp:7c2:0041 --apply-repair repair:A974 --key k-77
frr decide commit p:69aecd044c9fd6017b80b8b28092caeee430222515e1d8d81136226701bf41e7 --expect-rev 9811 --key k-78
frr op status --key k-78
frr op status --request-ref r:0078
```

Preview counts are positive integers. Crew order survives as an array.
A repair carries only its `repair_ref` and decision context. A proposal
digest and a decision ID occupy separate fields. Both wire commit forms
require an unsigned 64-bit `expect_rev`. Old revisions and repair references
reach the actor for a freshness check when service is available. For a
new intent, replace the final `<fresh>` token with a new key. For a
transport retry use `frr retry` with the journal reference. It preserves
the original request bytes. A status lookup keeps its existing selector.

## Version and test boundary

The eleven changed inputs moved to /2 because of newly required fields,
typed integers, ordered arrays and mutually exclusive forms. Their /1
schemas remain available by ID. Output and event versions stay at /1.
The [registry](../registries/verbs.toml) retains the historical flag lists
for that schema generation. Use the current forms for new submissions.
A bare M0 probe, including the historical revisionless decision-key check,
has no submittable input. A draft missing a write key needs journaling at
submission. The disconnected client never mints a key.

For the batch verifier, use same-revision `frr`, `frr-harness` and the
`frr-cli` example `journey_inputs`. Set `FRR_BIN`, `FRR_HARNESS_BIN` and
`FRR_JOURNEY_BIN` if they are outside the default debug target paths.
Run `bash e2e/m1_cab_journey_inputs.sh` for all 40 steps. Repeat with
`E2E_PLANT=wrong_until_arm` in a fresh output directory. The second run
should exit 2 at `typed_inputs` with `mini_04.input.until` changed from
`next-decision` to `horizon`. An unavailable binary is a runner fault.
