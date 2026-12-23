# Shortline comparison reuse (BDX-0067)

**DESIGN · synthetic · evaluator only · reality no-claim.** The normal
allocator and desk keep their cold behavior. One protected comparison can
opt in to reusing a completed projection. Nothing survives the command.
A result is neither an operating instruction nor a reservation.

## Run a comparison

With the same prebuilt `xtask` used for the native commands, put this request
in a file and run `xtask bundle-reuse --scenario request.json`.

```json
{
  "schema": "frr.shortline-reuse-request/v1",
  "view": "grid",
  "mode": "validate",
  "retained_bytes": 67108864,
  "profile": false
}
```

| View | Cold command on `fixtures/shortline/car-orders.json` | Ordinal in `visit` |
| --- | --- | --- |
| `grid` | `compare-car-orders` | `32*lag_ms + 16*wait_ms + mask` |
| `interactions` | `order-bundles` | same 96 inputs, then all six interaction tables |
| `policies` | `order-timing` | `12*mask + 3*encoding + lag_ms` |

Only `schema` and `view` are required. Omit `mode` or select `off` for the
original result, without an envelope or profiler. The original fixture bytes
are also a direct cold grid request. With `reuse`, the result is under
`result` alongside work, coverage and budget. With `validate`, every hit
also runs a fresh complete book and checks all retained fields. A failed
seal or comparison clears the entries and ends the job with status
`unresolved`, the first differing location and exit 2. Discard the job and
return to cold operation. No partial answer or ranking is published.

For either opt-in mode, `visit` must permute the entire selected roster
once, or be absent for forward order. The output always uses the cold
ordering. `max_arms` defaults to 96 or 192. `masks_per_slice` defaults to 16
for each lag/wait or rule/lag pair. Larger limits clamp to those ceilings.
A hit still consumes one arm. The first exhausted limit stops work with
exit 2, a missing count and reason `work_budget`. The incumbent stays
unchanged. Invalid requests, including caller-supplied access claims, fail
with exit 2 and no report.

## What can be shared

The report for order 100 can already name an unavailable car's future
report time. With staging and lags 1 and 2 the opening desk input can be
identical, yet these protected reports differ. An extra feeder place can
move the shortage from 101 to 102. Neither matching observations nor a
successful subset justifies copying the next choice.

The evidence cut commits to the entire scenario. A changed input therefore
restarts before order 100, including assignment, projection and retry.
A digest locates a candidate. Exact scenario bytes and all scope fields
must still match. They bind the pinned world, schema, service graph, dated
capacity, window and eligibility, inventory reports, prefix and later
orders, cutoff, cursor, submission, policy version, actor and permission.
Rule encodings only share the protected book when the independently
selected action and its full input agree. The actor view, rule, subsequent
observations and experiment identity are always produced for this arm.
Mutable books are never retained. All interactions and policy aliases are
computed after restoring canonical order.

`retained_bytes` caps the incremental entry array and owned input and
sealed JSON payloads at 64 MiB. This is an accounting bound on retained
cache data. Process RSS also includes allocator overhead, temporary
serialization, the cold book, diagnostics and full result. Zero bytes
disables storage. An insertion that will not fit leaves earlier entries
intact and records a cold fallback. Work avoided is `reused - compared`
protected reconstructions. A validation hit saves zero reconstructions.

## Evidence and limits

A preliminary aarch64 macOS debug profile of the original 96-arm cold grid
used three warmups and 24 measured fresh processes. All 27 outputs were
byte-identical (SHA-256
`99e7a51806dd6e0d51fe172015bf38521af5a19d286cf91c21931771372a83eb`).
On that contended machine wall p50/p95 was 1291/2384 ms (CV 0.341).
A separate 659-sample main-thread profile weighted by thread CPU deltas
attributed 26.71% to serialization, 25.91% to report projection, 9.19% to
construction, 8.93% to assignment and 4.57% to parsing. The grid command
does no interaction analysis. The original output contains 64 distinct
scenario byte strings. For 16 inputs without staging, three lag labels
each produce identical protected work. These observations identify which
computation to test. They give no evidence of a latency reduction.

For stage diagnostics use `view=interactions` and `profile=true`. Compare
zero storage with the same stream in reuse and validation modes. Stderr
reports nanoseconds for scenario parsing, preparation, batch submission,
projection, interaction analysis and a separate serialization to a sink.
Only actual grid assignments contribute to `measured_arms`. Policy runs
time serialization only. Timings exclude some orchestration and do not sum
to end-to-end duration. Keep diagnostic timing off for latency trials.

Run `bash e2e/m1_bundle_reuse.sh` with `XTASK_BIN` and `FRR_HARNESS_BIN` set
to the matching prebuilt executables. Preserve the protected run directory.
The script checks native controls with the independent assignment, timing
and interaction oracles before comparing complete shuffled and reversed
outputs. Two zero-arm requests measure the empty table on that host. The
192-slot table must cost twice as much as the 96-slot table. Neither may
publish a result. The verifier then counts the exact UTF-8 input and
compact projection bytes for each insertion. On the policy roster it
derives the submission from the delivered observations and excludes the
actor and world labels that are rebuilt after lookup. It predicts each
hit, fallback, work counter and byte total before reading the logged
decisions. The partial-capacity run must retain old entries across failed
insertions and record zero evictions.

The plan declares 35 steps and 29 native children. Four invalid requests
and four work-budget stops (including the two empty tables) must return
exit 2. The log preserves every raw exit 2 and counts a refusal only
after checking the expected error or unresolved report. An unknown
command therefore fails the case without earning refusal credit.
The final step reconstructs every request and checks the saved
command, input bytes, stream paths and digests, exit, positive duration,
observations and running counts. This replay launches no additional
children. Nine edits to a copy of the cold-grid record exercise those
checks. Three more controls alter the partial run to report free storage,
an eviction, or an early bypass. Each must fail at the intended field.
Set `FRR_REUSE_PLANT=slot_fanout` to propagate that defect to the runner.
The Rust tests also force collisions, scope changes, failed insertions
and stale payloads. Run `python3 -IB e2e/lib/test_bundle_reuse.py -v` for
hand-counted unit tests of the verifier.

Reuse remains **off by default**. No paired speed or interference result
has been established. Enabling it would require full exact coverage on
both reference hosts, compliant memory, at least 10% lower whole-job p95,
no p99 regression and foreground p50, p95 and p99 each at most 1.05 times
solo. A hit count alone cannot qualify it.
