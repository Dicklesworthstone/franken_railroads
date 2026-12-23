# Paired Shortline planning benchmark (BDX-0068)

**DESIGN · synthetic · evaluator only · reality no-claim.** The benchmark
executes prebuilt native commands. No operating decision waits for
advice. Each trial has a fresh operating book and an isolated evaluator.
A negative target result is valid evidence. It leaves reuse disabled.

## Run the reference pair

On each reference host, use the same clean source revision, pinned
toolchain and build profile. Set `XTASK_BIN` and `FRR_HARNESS_BIN` to the
corresponding prebuilt executables. Set `FRR_BENCH_BUILD_REVISION` to the
full commit from their build record. This is a declaration of provenance.
The runner also captures the actual binary digest, checkout revision,
build directory, compiler version, allocation limits and load. A dirty
source, unknown build profile or missing revision binding cannot earn
an enable recommendation. Replay checks that the clean flag agrees with
the captured Git status digest, that the comparison still requires exact
answers and that the resource limits and timing method match the plan.

Run `bash e2e/m1_bundle_bench.sh` once on x86_64 Linux and once on arm64
macOS. Point `E2E_OUT_ROOT` at protected storage with enough room. Keep
both entire run directories, including the validated harness logs. For
the cross-host check run the following with both directories available.

```sh
python3 -IB e2e/lib/bundle_bench.py pair "$LINUX_RUN" "$MAC_RUN"
```

The check replays each host's raw journal and native stream captures,
then checks common bindings. Host samples stay separate. It never changes
application defaults. A favorable report still requires both validated
logs and independent revision verification by FoggySpring.

## Frozen design

The first step writes all requests and input digests before timing starts.
The first 20 paired requests warm the host. The 1,000 measured requests
use exactly 200 of each assigned stream. The campaign rotates the order of
solo, foreground plus cold advice and foreground plus reuse. Standalone
cold and reuse jobs alternate first position. Each job covers the same
96 masks and clocks. Every process starts empty. A warm prefix exists
within a comparison only.

| Assigned stream | Foreground request and concurrent comparison |
| --- | --- |
| Repeat | Ordinal 32 has exactly the same input as 0. The ordinary cache can retain it. |
| Edit | After 0, ordinal 1 adds one feeder place. The later shortage must move to order 102. |
| First | Each foreground request gets a new car 4 report time. The shadow begins its pinned full roster with no entries. |
| Bypass | Ordinal 64 repeats 0 with retention explicitly set to zero. |
| Evict | Ordinal 32 follows an evicted copy of 0. A 100,000-byte cache replaces entries in insertion order. |

The optional request field `evict_oldest: true` enables that last policy
for `bundle-reuse`. It removes the shortest sufficient prefix only after
the new payload can be stored. An oversized insertion leaves earlier
entries intact. With the option absent, a full cache still falls back to
cold work. The ordinary ceiling is 64 MiB of retained cache storage.

For the full-capacity run the checker subtracts the compact report,
attempts, scenario digest and original input bytes for each distinct
projection from the retained total. This gives the fixed allocation for
96 slots on that platform. The checker uses that same allocation for
the reduced-capacity run. It walks the inputs in order, removes the
oldest entries until each new projection fits and checks every hit,
eviction, peak and final byte count. Bypass must retain zero bytes.

Each paired request launches three foreground commands, two concurrent
full comparisons and two standalone full comparisons. Only one advisory
job may be active, with no backlog. No compilation, remote queueing,
input creation, post-run hashing or oracle work enters a latency sample.
The timer starts before native process creation and ends after exit and
pipe drain. Input and output IO, process launch and contention are included.
Each child has a 30-second deadline. The journal preserves real elapsed
time and raw exit. A timeout contributes its deadline as a lower bound.
A rank reaching that bound is marked censored. Missing, failed or skipped
samples suppress ranks. Any incomplete required series blocks speed credit.
A semantic failure disables advice and explicitly records remaining skips.

The controls independently check all 96 native plans, compare each complete
protected result to them, and bind the exact bytes of each measured stream
to that control. Every distinct foreground response is independently
checked and compared across the paired conditions. Separate probes cover
a cancelled advisory child, a rejected second job, a report delivered at
the order's timestamp and contention for the last feeder place. The child
launch log checks that the foreground ran exactly once. Keep
`bench-evidence/children.tsv` with the captures. The reviewer matches each
launch to its parent process, start time, command and input in launch
order, including the advisory child that starts before the foreground.
Both children must finish before the next condition begins. The reviewer
reads the warmup and measured draws against one continuous launch record.
Each file must match its digest and the predeclared request order. The
16 controls, 140 warmup children and 7,000 measured children account for
7,156 launches on each complete host. A missing, repeated or extra launch
invalidates the comparison, even at the boundary between the two files.
Only the three planned reuse requests may supply reuse controls. An
additional entry cannot replace the reference grid with a single
foreground assignment.

The reviewer also repeats the four interference checks against the raw
outputs. The `mutants` step changes copies of the recorded cancellation
to exercise missing children, a duplicated worker, a false normal exit,
the wrong process, a substituted executable, an altered child duration,
a zero step duration, a false launch count and a relaxed comparison.
All nine must fail at the corresponding check.

The summary reports `raw_exit_2` separately from `refused`. A shadow must
return an unresolved result for the pinned input with no published output
to count as a refusal. A missing command is a failed run.

For each condition the report gives nearest-rank p50, p95 and p99, including
paired differences. The decision uses integer comparisons. Each foreground
rank must be at most 1.05 times solo. Reuse requires a whole-job p95 at
most 0.90 times cold, no p99 regression, complete exact coverage and the
retention bound. Foreground interference disqualifies the affected shadow.
The report distinguishes `cold_only`, `disable_shadow` and `reuse_candidate`.
Both hosts must independently qualify for the latter.

Run `python3 -IB e2e/lib/test_bundle_bench.py` to exercise the seven named
negative controls, missing data, censored ranks and host mismatches. These
synthetic unit inputs confer no benchmark credit. Set
`FRR_BENCH_PLANT=false_fast_path` for an explicitly red harness run.
