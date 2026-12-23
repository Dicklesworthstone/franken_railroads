# Should the Shortline desk buy a delay warning?

**DESIGN · synthetic Shortline control · BDX-0062.** At a price of 15 utility
units, decline an 80% accurate warning. Increasing accuracy to 90% at the
same price makes it worth buying. The desk must decide before it knows
whether the staged car will be reported in time.

Use a current `xtask` executable from the checkout. The input to the built-in
study is the exact, unedited car-order fixture.

```sh
bin="${XTASK_BIN:-target/debug/xtask}"
"$bin" report-warning --scenario fixtures/shortline/car-orders.json |
  jq '.calibration.warnings[] | {
    accuracy_twentieths: .study.driver.forecast.sensitivity,
    gross: .result.gross_gain, net: .result.net_gain,
    buy: .result.buy, instructions: .result.recommendation
  }'
```

## Reading a decision

The evaluator runs 16 investments and four response rules against each
of three possible report lags. It checks the assignment receipts against
fresh books, including the deferred order and the replay. Unreachable
responses leave 48 distinct strategies among the 64 encodings.

| Policy | Lag 0 | Lag 1 | Lag 2 | Mean under (10, 3, 7)/20 | Worst regret |
| --- | ---: | ---: | ---: | ---: | ---: |
| Extra feeder and mill places, submit now (mask 5) | 40 | 40 | 40 | 40 | 40 |
| Stage car 3 and add a mill place, wait once if missing (mask 6) | 80 | 70 | −30 | 40 | 70 |
| Best attainable in each state | 80 | 70 | 40 | 64.5 | 0 |

Both fixed policies win on expected value. Lower worst regret selects
mask 5. The remaining tie breakers are numeric mask and rule encoding.
With half the mass at lag 0 and the rest split between lags 1 and 2, the
staging strategy earns `75 − 100 × P(lag 2)`. It wins below 7/20, ties
there and loses above it.

A perfectly delivered bit isolating lag 2 reaches the full-information
bound. Isolating lag 0 yields 60 and isolating lag 1 yields 44.5. A
symmetric 80% warning yields 54.7 before charges. Its break-even price
is 14.7 with zero latency cost. The comparison keeps integer numerators
and denominators through the strict positive-net purchase test.

## Change the quote

Supply a JSON study to `report-warning --scenario`. For example, a fee
of 14.6 on either message gives 0.1 net benefit with this study.

```json
{
  "source_sha256": "18d803261fdaa649d9a50fdac19718db6a0c707f8cd0a519a906f1fe5197ab5e",
  "law": [10, 3, 7],
  "driver": {
    "forecast": {"kind": "late_warning", "sensitivity": 16, "specificity": 16},
    "issued_ms": -3, "delivered_ms": -2, "expires_ms": 0, "licensed": true
  },
  "fee_tenths": [146, 146],
  "latency_tenths": 0,
  "mapping_budget": 4096
}
```

* Rates are twentieths. The other driver kinds are `blind`,
  `isolate_prompt`, `isolate_next`, `isolate_late` and `full`. Each
  takes only its kind. The respective class orders are `none`,
  `ordinary, warning` for each binary driver, and `green, amber, red`.
* Fees follow emitted classes, including when the purchase is feeder
  capacity. Latency is a separate charge in tenths. A missing price
  (`null`) for a reachable message leaves the result unresolved.
* The investment happens at −1 ms. A licensed message delivered at that
  instant precedes investment. Expiry at that instant disqualifies it.
  Late, absent, expired and unlicensed messages yield the blind fallback.
* A missing or null law selects a worst-regret fallback with no expected
  value. An all-zero law is invalid. A zero-weight class supplies no
  instruction. The comparison needs 64 fixed policies, 4,096 ordered
  pairs per binary signal, or three sets of 64 for the separable full
  bound. A smaller budget returns `unresolved` without a recommendation.

## Use only the selected instruction

Keep the report in the evaluator. The hypothetical `classes` still show
what the signal could do even when the desk declines the quote. Only
`result.recommendation` describes the selected policy. An unpaid forecast
has one instruction keyed by `none`. A purchased forecast selects by the
public message received before investment. Commit that mask once.

Mask bits buy feeder capacity (1), staging (2), mill capacity (4) and
late mill capacity (8). At opening, pair the selected rule with the
delivered stock observation. For example, after an ordinary message
and mask 6 the desk might see no report yet.

```sh
printf '%s\n' '{"rule":{"if_reported":"submit_now","if_missing":"defer_once"},"observation":{"cursor_ms":0,"car_3":"unreported"}}' |
  "$bin" decide-order --stdin
```

The desk defers the first submission of order 101 to tick 1. The order's
reported time stays at zero. A later report cannot revise that decision.
Never pass the full study, lag, future receipt or payoff to the desk.

The objective rewards distinct fills and charges the selected mask and
actual wait. It excludes customer economics and real operating costs.
No carrier forecast, revenue estimate or movement authority follows.
With matching native binaries, run `e2e/m1_report_warning.sh` to exercise
the scenarios, price boundaries, refusals and planted errors.

The 36 steps include 18 native commands and 17 altered results. The
last step reopens the saved inputs and streams and checks each command,
elapsed time, result and running count. Three requests should fail
because of an invalid frequency, an empty probability law or a changed
scenario digest. Each must return exit 2, no report and the exact
diagnostic for that request. An older executable can also return exit 2
for an unknown command. That adds one failure to the log and leaves
the refusal count unchanged.

The calibration check binds each signal to its forecast, permission
and delivery time. It checks the probability law for every noisy quote.
At the crossing, both fixed strategies must earn 1,600/40 and remain
in the tie set. With no probability weights, the reliable strategy alone
limits worst regret to 40. Run `python3 -IB e2e/lib/test_report_warning.py -v`
for the isolated calibration and record checks.
