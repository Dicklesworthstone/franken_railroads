# Interlocking authority

Generated from `registries/policy_matrix.toml` by `cargo xtask gen-authz`. BLAKE3 `e995ff5bbc317d74b80bce3254c36005e813710a8ced709a46b4fee3fba5b960`.

The real target stops at **R3**. EC-3 standing release is **disabled**. A cell lists the paths a principal can request. The desk, target, role, payload, live delegation and exposure checks still apply.

S applies a simulation input. A returns advice. L records a shadow event. D produces an unsigned draft. H requires human approval. T requires standing authority. An em dash excludes all paths.

| Mode | Rung | EC-0 | EC-1 | EC-2 | EC-3 | EC-4s | EC-4 other | EC-5 slot | EC-6 |
|---|---|---|---|---|---|---|---|---|---|
| sim | R0 | A | S | S | S | S | S | — | S |
| replay | R1 | A | — | — | — | — | — | A | — |
| shadow | R2 | L | L | L | L | L | L | L | L |
| recommend | R3 | A | D, H | D, H | D, H | D, H | D, H | A | D, H |
| delegated | R4 | A | D, H | D, H, T | D, H | D, H, T | D, H | A | D, H |
| delegated | R5 | A | D, H | D, H, T | D, H | D, H, T | D, H | A | D, H |

Every other mode and rung pairing refuses the request. Movement and safety acts have no effect class. Dispatch selectors choose kernel candidates in simulation. Advice has no connector.

Cab computes `execution_authorized` from a release status for this draft and route. It stays false through R3, including after a human approval.

## Desk limits

| Desk | Classes | Ceiling | Path |
|---|---|---|---|
| Dispatch | EC-0 only (EC-5 slot) | R3 | advice only |
| Yard, Local | EC-0/EC-1 | R3 | D -> H |
| Crew | EC-4 other | R3 | D -> H |
| Power | EC-4s | R4 | T |
| Car | EC-2/EC-4s | R4 | T |
| Operating plan | EC-1 | R3 | D -> H (officer) |
| Maintenance | EC-1 work-order drafts only | R3 | D -> H by a qualified person |
| Commercial spot quotes in a band | EC-2 | R4 (R5 tier 2) | T |
| Commercial contracts and tariffs | EC-3 | R3 | D -> H |
| Capital, Treasury, Strategy | EC-3/EC-6 | R3 | D -> H officer or board |

## Registered operations

| ID | Schema | Desk | Slot | Destination | Allowed fields |
|---|---|---|---|---|---|
| 1 | `dispatch.conflict.action/1` | Dispatch | EC-0 | selector | choice |
| 2 | `dispatch.exception.action/1` | Dispatch | EC-0 | selector | escalate, hold?, reroute? |
| 3 | `yard.inbound.action/1` | Yard | EC-1 | simulation | classification_order, receive_track |
| 4 | `yard.pull.action/1` | Yard | EC-1 | simulation | pulls, train |
| 5 | `local.service.request.action/1` | Local | EC-1 | simulation | order, stops |
| 6 | `crew.call.action/1` | Crew | EC-4 other | simulation | employees, job, on_duty_at, relief_of? or hold |
| 7 | `crew.hos.risk.action/1` | Crew | EC-4 other | simulation | hold, relief? |
| 8 | `power.assign.action/1` | Power | EC-4s | simulation | train, units |
| 9 | `car.order.action/1` | Car | EC-2 | simulation | fill or decline |
| 10 | `car.empty.surplus.action/1` | Car | EC-4s | simulation | moves, store |
| 11 | `car.itinerary.action/1` | Car | EC-2 | simulation | issue or none |
| 12 | `opplan.cycle.action/1` | Operating plan | EC-1 | simulation | changes |
| 13 | `opplan.exception.action/1` | Operating plan | EC-1 | simulation | coalesce, replan? |
| 14 | `maint.defect.report.action/1` | Maintenance | EC-1 | simulation | priority, work_order? |
| 15 | `maint.window.action/1` | Maintenance | EC-1 | simulation | windows |
| 16 | `commercial.rfq.action/1` | Commercial | EC-2 | simulation | quote, terms or decline |
| 17 | `commercial.contract.expiry.action/1` | Commercial | EC-3 | simulation | notice?, renew or notice |
| 18 | `commercial.bill.audit.action/1` | Commercial | EC-3 | simulation | flags |
| 19 | `capital.cycle.action/1` | Capital | EC-6 | simulation | approve, defer, reject |
| 20 | `capital.gate.action/1` | Capital | EC-6 | simulation | approve, defer, reject |
| 21 | `treasury.close.action/1` | Treasury | EC-3 | simulation | financing?, hold |
| 22 | `treasury.quarter.action/1` | Treasury | EC-3 | simulation | financing?, hold |
| 23 | `strategy.offer.action/1` | Strategy | EC-6 | simulation | respond |
| 24 | `regulator.notice.action/1` | Strategy | EC-6 | simulation | respond |
| 25 | `replay.forecast/1` | Dispatch | EC-0 | registered-forecast | cut, prediction, registration |
| 26 | `replay.advice/1` | Dispatch | EC-5 slot | advice | advice, cut |
