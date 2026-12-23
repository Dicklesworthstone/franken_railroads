# What does the extra delivery earn?

**BDX-0065 · DESIGN · synthetic data.** Run `bundle-cash` on the evaluator
side. It executes the [operating day](execute-bundles.md) separately for
each requested investment, prices completed shipments and reconciles the
cleared transfers against the outstanding bills. Keep the output private.
The desk does not get to see later movements or customer balances.

## Compare investments

Use the matching native `xtask` executable. These commands preserve the
shipped terms and create new reports under the scratch drive.

```sh
umask 077
bin="${XTASK_BIN:-target/debug/xtask}"
src=fixtures/shortline/bundle-cash.json
out=$(mktemp -d "$BUILD_SSD/scratch/collections.XXXXXXXX") || exit 1
"$bin" bundle-cash --scenario "$src" > "$out/day.json" || exit 1
jq '.comparison | {status, ranking, first_gap,
    staged_and_early: .deltas[6]}' "$out/day.json"
```

The default cell compares all 16 investments to mask 0 with immediate
reports and submission. Set `study.lag_ms` to 0, 1 or 2 and
`study.wait_ms` to 0 or 1 to use a different cell. Each history runs the
same decision rule on its own observations. To isolate a failure, replace
`study` with a pair. For example, close the staging track on both days.
Both days record the same outside event. Only the mask 0 control is
exempt from scheduling a staging move. Requesting a staging closure for
mask 5 (feeder and early capacity only) returns exit 2 and no statement.
Mask 6 below pays for a real staging attempt even when the track is closed.

```sh
jq '.study = {kind:"pair", arm:{mask:6, lag_ms:0, wait_ms:0, denial:"stage_track"}}' \
  "$src" > "$out/blocked.json"
"$bin" bundle-cash --scenario "$out/blocked.json" > "$out/blocked.report.json" || exit 1
jq '{cost:.arms[1].journal.intervention_cents,
     refusal:.arms[1].journal.refusals,change:.comparison.deltas[1]}' \
  "$out/blocked.report.json"
```

The physical input digest fixes the timetable, engine and crew roster,
capacity prices, terminal handling and fuel rates. The two operating
accounts open with 200,000 and 40,000 US cents. Both days end at
39,600,000 ms. Preparation remains payable if a movement fails. Actual
crew calls, fuel, switching, loading, unloading, the return and any
backlog are priced once. Each order left over incurs an unpaid 1,800-cent
charge at close. No separate cancellation, study or financing fee is
authorized in this day. The warning experiment's utility units have no
place in this ledger.

An actual unload links the shipment, promise, service and car to its
contract. Orders 100 and 102 belong to customer 81. Order 101 at the
same site belongs to customer 82. Order 103 is the follow-on for customer
83. A missing or different crosswalk invalidates the input. The pricer
uses the actual placement and completion clocks for detention. An explicit
free movement earns zero. A missing price or unsupported currency leaves
the affected earnings unresolved. Inspect `comparison.first_gap` before
using a result. No conversion is assumed.

For per-ton rates, `weight_kg` must match the committed unload before
rounding or applying the minimum. Try the follow-on shipment with its
90,000 kg payload and a 100-ton minimum.

```sh
jq '.terms.contracts[3].rate.linehaul =
    {basis:"per_ton", weight_kg:90000, minimum_tons:100, cents:95}' \
  "$src" > "$out/tonnage.json"
"$bin" bundle-cash --scenario "$out/tonnage.json" > "$out/tonnage.report.json" || exit 1
jq '.arms[0].journal.invoices[] | select(.order == 103) |
    {unloaded_kg:.source.unloaded_kg, linehaul:.pricing.lines[0]}' "$out/tonnage.report.json"
```

This bills 9,500 cents. Changing the declared load to 89,999 kg would
leave the price unchanged, but the command refuses the inconsistent
weight with exit 2. The same check applies to the original shipments.

An index adjustment applies to the whole linehaul amount. Round once to
the nearest cent, with half cents going to the even cent. For example,
applying an index of 7/8 to 9,500 gives 8,312.5 cents, which rounds to
8,312. Rounding the adjusted per-ton rate first would give 8,300.

```sh
jq '.terms.contracts[3].rate.escalator =
    {base:8,current:7,excludes_fuel:true}' "$out/tonnage.json" > "$out/indexed.json"
"$bin" bundle-cash --scenario "$out/indexed.json" > "$out/indexed.report.json" || exit 1
jq '.arms[0].journal.invoices[] | select(.order == 103) |
    .pricing.lines[0].amount_cents' "$out/indexed.report.json"
```

Each destination setout supports one switching unit per delivered car.
The charge must match the service, order and event in the work records.
A second unit for the same setout fails. The operating day has no evidence
of separate storage, lifts or other handling. Quoting those services
leaves a pricing gap. The invoice keeps the known lines and withholds
its total and collection.

Two separate rows quoting the same switch produce one
`duplicate_service` gap. Missing prior notice for detention and a missing
linehaul rate also leave explicit gaps. In each case the completed
delivery stays in the service comparison. No unsupported amount becomes
cash or contributes to a point estimate of the change in earnings.

## Read the changes

Each delta is the intervention less the control, in USD cents except for
volume and order identifiers. `cash_cents` counts cleared transfers.
`net_cents` subtracts incurred expenses from supported earnings. The
break-even investment adds the incremental up-front purchase back to
the net change. A negative value means even a free purchase would lose
money on that basis. The order and customer maps show where the gain or
loss arose. Each shared charge splits equally in whole cents by original
order. The residue and costs with no named orders stay in `unallocated`.
Add that bucket to **either** the order view **or** the customer view.
The reconciliation checks the original order and customer IDs even if a
customer had no activity. For example, the exchange below keeps customer
83 and order 103 at zero on both sides.

Only a complete cell gets rankings, all tied winners and signed
interaction terms. Sum the coefficients for every subset of a mask,
including zero, to recover its level. A prefix or an unresolved cell
cannot establish a winner.

## Check the collection clock

The following controls are authored settlement examples. They make no
claim that the train allocator selected these exchanges.

```sh
jq '.study = {kind:"substitution", reverse:false, delay:false}' "$src" > "$out/swap.json"
jq '.study.reverse = true' "$out/swap.json" > "$out/opposite.json"
jq '.study.delay = true' "$out/swap.json" > "$out/late.json"
for name in swap opposite late
do
  "$bin" bundle-cash --scenario "$out/$name.json" > "$out/$name.report.json" || exit 1
  jq '.comparison.deltas[1] | {gained,displaced,volume,cash_cents,net_cents}' "$out/$name.report.json"
done
```

| Collection example | Change in cars | Change in cash | Change in earnings less costs | New open receivable |
| --- | ---: | ---: | ---: | ---: |
| Collect 110 for 101, lose 150 for 102, pay 10 | 0 | −50 | −50 | 0 |
| Collect 150, lose 110, pay 10 | 0 | +30 | +30 | 0 |
| Collect the new 110 after close | 0 | −160 | −50 | 110 |
| Collect 110, lose 150, waive both fees | 0 | −40 | −40 | 0 |

Both sides collect 75 for order 100. The first three examples incur the
same unpaid fee of seven. Three cents go to each of 100 and 102 and one
stays unallocated. For the last row, set `terms.example.switch_cents`
and `terms.example.unpaid_cents` to zero in `swap.json`. A waived fee
creates no bill or transfer. Both fields remain required.
Ordinary receipts arrive in two tranches at 38,000,000 and 39,000,000 ms.
The first applies half rounded down. A correction reopens one cent a
millisecond later, then reapplies it at the next tick. Neither operation
moves cash. A delayed receipt is scheduled for 41,000,000 ms.

```sh
jq '.through = "first_collection"' "$out/swap.json" > "$out/cut.json"
"$bin" bundle-cash --scenario "$out/cut.json" > "$out/saved.json" || exit 1
jq '.arms[1].allocation.total' "$out/saved.json"
jq --slurpfile saved "$out/saved.json" '.resume = $saved[0]' "$out/swap.json" > "$out/resume.json"
"$bin" bundle-cash --scenario "$out/resume.json" > "$out/resumed.json" || exit 1
cmp "$out/swap.report.json" "$out/resumed.json"
```

At the cut the substitute has 92 cents received, 95 receivable and two
unapplied. Each pending cent belongs to its original transfer. The
statement and the independent replay check the transfer ID, party,
movement time, original amount and remaining balance. Moving one cent
between customers fails even if total cash stays the same.
The replay derives the correction and reapplication times from the
collection terms. It catches a late reapplication even if the journal
and statement agree and no closing balance changes.
The audit also checks the USD management basis, the non-authoritative
label, scheduled closes and the ordered settlements for each period.
Reopening a paid bill and settling it in the same tick leaves a row
with zero net change. The transfers and corrections remain visible.
Restart reconstructs and checks the entire prefix before
finishing. A changed balance, policy or clock invalidates the checkpoint.

For batch verification, run `e2e/m1_bundle_cash.sh` with matching
`XTASK_BIN` and `FRR_HARNESS_BIN`. Its independent fold checks raw events,
periods, owner allocations and counterfactual changes across six cells
and 96 operating arms. The unresolved pricing case reuses the 16
corresponding operating days and checks each order again. The final
replay derives each command and scenario from the declared study,
checks all 252 child records (including nine expected refusals) and
recomputes the results from their saved streams.
The 165 steps include 12 paired studies, the collection examples,
failed services, unsupported prices, restart, invalid inputs and planted
errors. Run `python3 -IB e2e/lib/test_bundle_cash.py -v` for isolated
checks of price rounding, unsupported terms and settlement events.
The runner retains private child streams separately. The synthetic study
supplies no real-carrier forecast, accounting authority or ten-year gate
evidence.
