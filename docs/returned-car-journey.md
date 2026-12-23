# A second order for a returned Shortline car

**DESIGN · synthetic M1 example.** The mill reports car 1 empty at yard 3. Two accepted orders need it for the same train. The operator can inspect which order got the car, when the train actually carried it, and when the second invoice was earned.

## Run the example

From the workspace root, run this against the current source.

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/returned-car-journey.json --until-ms 100000000
```

For a pause and fresh-process resume with a matching native executable, use a fresh output directory. This keeps the snapshot on the same machine as the CLI.

```sh
runner="${XTASK_BIN:-target/debug/xtask}"
casefile=fixtures/shortline/returned-car-journey.json
out="$(mktemp -d "${BUILD_SSD:?}/scratch/returned-car.XXXXXXXX")"
"$runner" run-freight --scenario "$casefile" --until-ms 47000000 --checkpoint "$out/decision.json"
"$runner" run-freight --scenario "$casefile" --until-ms 100000000 --resume "$out/decision.json"
```

To miss the decision by one millisecond, change only the first car's **report delay** in a separate input. The first unloading finish stays fixed.

```sh
jq '(.unloading.jobs[] | select(.car == 1) | .report_lag_ms) = 11899998' "$casefile" |
  "$runner" run-freight --scenario /dev/stdin --until-ms 100000000
```

## What to look for

| Horizon in ms | Expected observation |
| ---: | --- |
| 35,100,003 | Car 1 has shed its 90,000 kg payload. Its release is still undelivered. |
| 46,999,999 | The reported empty reaches inventory at yard 3. |
| 47,000,000 | Request 81 wins one place on `mill-return`. Request 82 remains unfilled. The car leaves free inventory. |
| 47,000,001 | The same requests replay with one total reservation. The mill spot is occupied. |
| 49,999,999 | The new payload is on the car. The shipping instruction is backed by completed spot work. |
| 50,000,000 | Boarding closes. The car is still external until the switch commits. |
| 57,600,000 | Train 61 is due to depart with locomotive 501. Inspect `departure_event` for actual movement. |
| 100,000,000 | The second terminal arrival, setout, unloading and report should be visible. Car 1 returns to stock at yard 2. |

At a report delay of 11,899,997 ms the first release and allocation share a tick. The Yard event precedes Decision in the same round. Raising the delay by one millisecond leaves two orders in backlog. A report that arrives later cannot rewrite that earlier decision. The loading reservation must be ready **before** the train's cutoff.

- `returned.orders` holds planning results. The event keys beside it and `returned.destination` show actual work. The first-cycle rows in `unloading.cars` and `onward` retain their history. `unloading.inventory` is the current reported cut. The top-level capacity rows include the return reservation.
- Use `commercial.released_cars` by order, shipment and car. The two linehaul legs for car 1 are `1:17:8:1:linehaul` and `1:17:81:1:linehaul`. The original 60,000 and 20,000 cent applications reduce only the first. Arrival earns freight, completed detention earns demurrage, and neither creates cash. The fixture implies 415,500 cents gross freight earnings including car 2 and 90,000 cents closing cash. Unpriced fuel leaves cost and margin unknown.
- `fuel` carries the entire physical journal and residual fuel. Crew and power in `returned` are the next stage of the same fleet. The costs use all executed stages once. The initial trip measures in `terminal_service` describe the original orders.
- Single-cycle snapshots keep v3. A returned-car scenario requires v4, with the original input digest and a checked decision, release, assignment and physical prefix. A changed source, incompatible version, or altered checkpoint fails before a new checkpoint is published.

## Boundary

One local reload at a completed customer site, a single adjacent dated service, and one new customer spot are supported. The car already occupies the loading yard. The route uses the synthetic owner carrier, one powered locomotive, dry level track, notch 8, a 16,000 mm/s speed limit and the existing Shortline force model. Earlier occupations, maintenance windows, duty history, turnaround and fuel still constrain the move. This example requires executed crews, named power and metered fuel. It does not model a new positioning leg, ongoing reallocation, real tariffs or company-scale acceptance. `compare-freight` takes single-cycle inputs only.

Other in-process callers can use `run_freight::returned::DeliveredSupply::allocate` with dated capacity, a delivered inventory row, release and decision keys, and observed orders. The caller owns the evidence cut and the physical execution. The returned order book supports idempotent retries.
