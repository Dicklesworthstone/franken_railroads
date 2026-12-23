# Can the Shortline deliver a third order?

**DESIGN · BDX-0064 · synthetic, no real-carrier claim.** The desk can
reserve a place even if the assigned engine will fail. Use
`execute-bundles` to follow each reserved car through its actual switches,
crew calls, fuel debits, loading, unloading and release. The output contains
private evaluator information. The desk only sees its delivered observation.

## Run a day

Use a current `xtask` executable. These examples keep the original order file
unchanged and put every new input and report in a fresh directory.

```sh
bin="${XTASK_BIN:-target/debug/xtask}"
day=fixtures/shortline/execute-bundles.json
out=$(mktemp -d "$BUILD_SSD/scratch/shortline.XXXXXXXX") || exit 1
"$bin" execute-bundles --scenario "$day" > "$out/base.json"
jq '.case.mask = 6' "$day" > "$out/staged.json"
jq '.case.denial = "early_crew"' "$out/staged.json" > "$out/held.json"
for name in staged held
do
  "$bin" execute-bundles --scenario "$out/$name.json" > "$out/$name.report.json" || exit 1
done
jq '{case,staged,fills:.decision.timing.distinct_fills,delivered,backlog,
     refusals,return_status:.follow_on.status,cash:.obligations.cash,
     unpaid:.obligations.unpaid}' "$out/base.json" "$out/"*.report.json
```

The `world` is fixed. A case chooses an integer mask from 0 through 15, a
stock report lag of 0, 1 or 2 ms, a first submission time of 0 or 1 ms for
order 101, and a denial. A wait changes the submission time only. Order
101 remains reported at opening. Order 100, its retry and both attempts
for 102 retain their source times.

| Bit | Change | Purchased resource |
| ---: | --- | --- |
| 1 | F | One additional place on the empty feeder |
| 2 | S | A pre-opening move of car 3 from yard 1 to yard 2 |
| 4 | E | One additional place on the first loaded train |
| 8 | L | One additional place on the later loaded train |

With immediate reports and submission, compare mask 0 with masks 5, 6,
9 and 10. Mask 0 leaves 101 short. The other four controls must deliver
100, 101 and 102. When car 4 is released in time, order 103 buys its own
loaded movement back to the mill from a separate budget. Check
`follow_on.release` against `follow_on.decision` before counting that order.

## Read the clock and accounts

The order receipt keeps its original relative times. Add `opening_ms`
(21,600,000) to convert those offsets to the operating clock. Preparation
starts at 17,000,000 and the day ends at 39,600,000 ms. The generated
`shortline-mini/v1` topology uses seed 42. Yard 1 is the generated yard.
Yards 2 and 3 are the first and third customer spurs. This mapping fits
the unchanged departure and arrival windows. Carrier 101 in the timetable
uses synthetic operator 1. Each of five dated duties has its own engine,
engineer, conductor and maximum consist. Track reservations extend until
the rear clears. The engine meters powered head travel and omits idling
and yard fuel.

Orders 100 and 102 belong to customer 81. Order 101 at the same site
belongs to 82. A separate agreement permits the released car to serve
customer 83 at site 19. Inspect `deliveries[].source` for the original
order, shipment, promise, site and customer. An actual unload establishes
eligibility for settlement. The cash journal records committed resources,
work and unpaid backlog in synthetic US cents. It does not price sales or
record collections. The utility units in [the warning study](report-warning.md)
are a separate measure.

Use `none` for normal operation. The failure controls are `stage_track`,
`feeder_power`, `early_power`, `early_crew`, `late_crew`, `late_fuel`,
`late_track`, `terminal_closed`, `finish_at_cutoff`, `late_report` and
`return_power`. A control needs a matching service or car in that case.
A denied resource can leave the first booking intact and its cost payable.
For example, mask 9 with an isolated tank keeps two loaded cars on train
53 after pickup. No departure, setout or delivery can be credited to it.

## Resume and check

Use `before_report`, `after_reservation` or `after_feeder` as the cursor.
The complete saved report binds the state. A fresh day reconstructs the
prefix and compares every field before committing the suffix once.

```sh
jq '.through = "after_feeder"' "$out/staged.json" > "$out/pause.json"
"$bin" execute-bundles --scenario "$out/pause.json" > "$out/saved.json"
jq --slurpfile saved "$out/saved.json" '.resume = $saved[0]' "$out/staged.json" > "$out/resume.json"
"$bin" execute-bundles --scenario "$out/resume.json" > "$out/resumed.json"
cmp "$out/staged.report.json" "$out/resumed.json"
```

For batch verification, use `e2e/m1_execute_bundles.sh` with the repository
runner and matching native `xtask` and `frr-harness` executables. The plan
enrolls the reference, a reference integrity check, 96 investment cases,
12 denial cases, three recovery cursors, seven invalid inputs, fourteen
planted output defects and a final coverage check. The integrity check
alters the 98 reference runs in eight ways. For example, it substitutes
another investment's output together with its correct digest. Coverage
rebuilds the scenarios and checks the command order, captured streams and
results of all 224 child processes, including seven expected refusals.
The checks match unloads to their arriving train and catch
simultaneous use of one loading or unloading spot by two cars. A missing
executable leaves the corresponding cases unverified.
