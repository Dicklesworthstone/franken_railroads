# Which changes fill the third order?

**BDX-0060 · DESIGN · synthetic Shortline.** The protected
`order-bundles` command compares plans for orders 100, 101 and 102.
A fill reserves a car on a plan. To check actual custody and delivery,
continue to the [operating day](execute-bundles.md). To compare incurred
costs and cleared receipts, use the [cash comparison](bundle-cash.md).

## Inspect one decision

Use a matching prebuilt `xtask`. Keep the report in evaluator storage
because it contains future events and alternative assignments.

```sh
umask 077
bin="${XTASK_BIN:-target/debug/xtask}"
out=$(mktemp -d "$BUILD_SSD/scratch/shortline-orders.XXXXXXXX") || exit 1
"$bin" order-bundles --scenario fixtures/shortline/car-orders.json > "$out/plans.json" || exit 1
jq '.cells[] | select(.lag_ms == 1 and .wait_ms == 0) |
    {winners, minimal, repair: (.repairs[] | select(.mask == 7))}' "$out/plans.json"
```

Add the bit values to select a combination.

| Bit | Change |
| ---: | --- |
| 1 | Add one empty-feeder place. |
| 2 | Stage car 3 at the mill before opening. |
| 4 | Add one early loaded place. |
| 8 | Add one late loaded place. |

The query starts from mask 7. It stages car 3, adds a feeder place and
adds an early loaded place. The desk submits order 101 at tick 0, one
millisecond before the staging report arrives. The only one-bit repair
is to **remove staging**, leaving mask 5. This fills 101 and reassigns
102. Alternatively, hold mask 7 fixed and submit at tick 1. That restores
the third fill for a one-millisecond report lag. A two-millisecond lag
still leaves the desk waiting for the report.

## Read the alternatives

Each of six cells fixes the reporting lag and the first submission time
for order 101. Compare all 16 masks within a cell. Timing changes between
adjacent cells are reported separately.

| Report available at submission | Successful masks | Inclusion-minimal masks | Strict marginal increases |
| --- | ---: | --- | ---: |
| Yes | 9 | 5, 6, 9, 10 | 12 of 76 |
| No | 3 | 5, 9 | 5 of 76 |

A minimal mask has no smaller successful subset. A nearest edit changes
the fewest bits from the selected failing mask and can include removals.
The report retains all ties. Costs are unknown, so this comparison
cannot identify the cheapest choice.

To see why a fill count can hide a service loss, inspect the feeder
change at opening.

```sh
jq '.cells[0].changes[] | select(.add == 1 and .target_mask == 1) |
    {net, gained, displaced}' "$out/plans.json"
```

Order 101 gains a car and 102 loses one. The net is zero. With timely
reports and all four changes, adding just the single and pair effects
overstates the result by three orders. Summing every subset coefficient,
including the baseline, recovers three fills.

## Recheck a saved comparison

`order-bundles` also accepts the saved JSON from `compare-car-orders`.
It compares each context with a fresh replay. Reordering the rows is
allowed. A missing, duplicated or altered context returns exit 2 with
`status` set to `unresolved`, the reason naming the context, and no cells.
An unknown command can also exit 2. It counts as a failed call.

`python3 -IB e2e/lib/test_order_bundles.py -v` checks the record reader
and small service examples. The protected `e2e/m1_order_bundles.sh` run
checks 96 reconstructions and 456 strict comparisons. Its 124 native
calls include 117 separate assignment replays, even when several edits
reach the same mask. The verifier reopens every input and both output
streams and checks the counts after each step.
