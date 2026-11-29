<!--
Drafter: D8 (Claude Opus 5.5 subagent). Date: 2026-11-27.
Sources read:
- planning/PLAN_SPINE.md (binding); planning/brenner/B8_adjudication_and_verdict_register.md (binding, full).
- planning/brenner/B3_gym_agent_surface_authority.md (full, L1–1054).
- planning/research/R4_asupersync_suite_and_gym_survey.md (full).
- planning/brenner/B7_cross_family_attack.md §0, §3 (C-B3-01..03), §7 (CF-01..09), §8, §9, §10.
- planning/brenner/B2_simulation_kernel.md §9.2–9.3 (L665–720), §9.9 (L881–916), gym and daemon (L995–1010).
- planning/brenner/B4_data_calibration_truth_signal.md §9.6 observation operators (L763–790), Test Track (L957–975).
- planning/brenner/B5_commercial_capital_finance.md K-EV (L611), branch-line options (L565–590), car hire row (L700), EV-019 (L212).
- planning/idea_wizard/IW_codex_30_5_15.md I-04, I-06.
- MOR_CASE.md E001–E007, E011, E040–E049, E060, E064–E068, E072–E073, E093, E096, U01–U07, Errata ERR-1..5.
- Mining plan §26.1–26.7 (L5808–6025), §30.1–30.6 (L6731–6867), §31.3 (L6995–7022).
- FrankenRobotics plan ADR-CORTEX-01..08 (L12396–12403), §23.4 discounting (L12477–12487), ADR-ARENA-01..10 (L13310–13342), §24.13 protocol (L13885–13895).
- Code checked read-only: asupersync src/cx/cap.rs:85; src/cx/macaroon.rs:110–140, 744, 775, 1051–1066, 1482, VerificationContext (L1686–1720);
  fastmcp_rust/Cargo.toml:18 (version 0.14.0), :44 (asupersync =0.6.2); frankentui Cargo.toml:28 (0.11.1),
  crates/ftui-extras/src/charts.rs:101, 627, 656; crates/ftui-extras/src/canvas.rs:150, 1056.
- deep-research-results-chatgpt.md (DR) lines 106–152, 184–192, 418, 422–453 (secondary source; figures marked).
-->

# PART IV — THE GYM AND THE AGENT (Roundhouse, Interlocking, Dispatcher, Cab)

Part IV gets its own part because it is the owner's core request. Parts II and III build the world: claims, network, kernel, plans, assets, money and law. Part IV is where the two sentences that started the project are met or failed:

- E001: "A complete bottoms up simulation system and 'gym' for doing and studying all aspects of railroad management to make the most productive use and money over the long term of these rail assets."
- E002: "…to be the optimal agent-intuitive, agent-ergonomic, agent-legible system for AI agents to manage entire railroad companies and assets end to end autonomously and unlock massive performance improvements and efficiencies."

Every other subsystem is judged partly by whether it makes this part possible. A kernel that cannot fork belief, a ledger that cannot score truth cash, or a refusal registry that differs between surfaces would each break the gym. So would an authority model that an agent can talk its way around.

**DESIGN.** Part IV fixes three units together, because they are coupled (B3 Q-001):

| Unit | Choice | Where | Why coupled |
|---|---|---|---|
| Interaction | The **decision point** (DP), raised by a desk on an actor-visible event, in a semi-Markov environment | §27 | Refusal semantics must be identical in simulated and real modes |
| Evaluation and qualification | The **frozen agent artifact digest** (model + version + scaffold + prompt hashes + tool policy, or checkpoint + manifest, or solver + configuration) | §28 | Authority attaches to digests that were qualified, never to a session or a model name |
| Authorization | One **policy matrix** cell: mode × rung × effect class × release type | §29 | A rung is earned by the evidence the arena produces |

| § | Codename | Crates | One-line role |
|---|---|---|---|
| 27 | Roundhouse I | `frr-gym`, `frr-belief` | The environment: desks, decision points, truth and belief, report clocks, Shortline-1, VecEnv, annex |
| 28 | Roundhouse II | `frr-arena` | Requirements, value, terminal value, anti-reward-hacking, foils, qualification, benchmarks |
| 29 | Interlocking | `frr-authz`, `frr-release` | Effect classes, the single policy matrix, rungs R0–R5, tokens, delegations, exposure caps |
| 30 | Dispatcher | `frr-agent-ref` | The reference company agent: plan plus exceptions |
| 31 | Cab | `frr-verbs`, `frr-cli` (`frr`), `frr-daemon` (`frrd`), `frr-mcp`, `frr-tui`, `frr-py` | Every surface, generated from one verb registry |

**Where autonomy lives (DESIGN, B3 §9.12, B8 §5, OD-02).**
- In simulation (mode `sim`, rung R0), agents run the whole company end to end with no human in the loop. That is where E002's full autonomy is delivered and measured.
- In reality the ladder runs R1 public replay → R2 shadow → R3 recommend. R4 and R5 are built and tested against a sandbox target but are not connected to real effects until the owner changes OD-02.
- Movement authority and safety-critical acts are absent from the effect type at every rung (B8 §1.3). No rung, delegation, owner default or benchmark score lifts that exclusion (ID-51). The legal bases behind it differ from act to act; D1 §4.2 records the kind of limit for each act and §29.3 renders it, so a rendered refusal never turns a project exclusion into a claimed statutory prohibition (r7, DR EX-05; was "(legal floor, B8 §1.3)"). Dispatch output is advice.

**Under-ambition corrections carried into the design (B8 §4.1–4.2).** The full-company synthetic trajectory, Shortline-1, runs in M1 (§27.10), and the reference agent is "plan plus exceptions", not one LLM call per event (§30). Neither is deferred to protect a claim. Claims are protected by labels, receipts and gates instead.

**Names carried from B3 (DESIGN; B8 and the spine win on names).**

| B3 proposal | Plan name | Note |
|---|---|---|
| Tower; `frr-registry`, `frr`, `frrd` | **Cab**; `frr-verbs`, `frr-cli`, `frr-daemon` | Spine §5 |
| Proving Loop; `frr-qual`, `frr-foils` | **Roundhouse II**; modules `frr-arena::{qual, foils}` | Spine §8 |
| `frr-interlock` | `frr-authz` (pure matrix and checks) + `frr-release` (separate real-effect process) | B8 §1.3 DR-3 |
| `frr-report` | module `frr-gym::report` | Uses the observation-operator interface of §21 Yard Check |
| `FRR-REF-nnn` | `RC-nnn` | Spine §6; one registry (CF-07) |
| default rule `DR-<desk>-<name>@v` | `DH-<desk>-<name>@v` | Avoids collision with B8 disagreement entries DR-1…DR-6 |
| task family `TF-<NAME>` | `TASK-<NAME>` | The spine reserves `TF-x` for Test Track truth families |

---

## 27. Roundhouse I: the environment (`frr-gym`, `frr-belief`)

### 27.1 Doctrine

- **The decision point is the unit of interaction; the tick is not.** A railroad is run by desks that decide at their own rates. Most desks are idle on most ticks (B3 A-001). **DESIGN**
- **Agents fork belief, never truth.** The truth world is sealed and exists only in simulation. Agents see, preview and plan against a belief twin that is estimated from delivered reports. The same belief code runs in simulation and on real data. **DESIGN**
- **An actor learns only what its reports tell it, on their report clocks.** DP triggers, refusals, action masks, booked accounts, revisions, cursors, visible digests and closure disclosures are functions of the actor's information set alone (CF-02, MF-2). **DESIGN**
- **Every desk always has an owner.** That owner may be an agent, a human, a foil or a registered default heuristic. An unanswered DP falls to its declared default at `answer_by`. **DESIGN**
- **The whole company is the default task** (B8 §4.1). A single-desk task runs inside a full company world with every other desk defaulted. **DESIGN**
- **The environment is pure.** `frr-gym` and `frr-belief` take time, seeds and a cancellation closure as inputs and have no asupersync dependency. Ballast (§33) drives sweeps and the daemon (spine §7.5, R4 §1.4). **DESIGN**

### 27.2 Verdicts

In the verdict tables of Part IV, **CP** means confirmed-provisional (B8 §1: built as the design, under named gates that can still kill it). It never abbreviates a signal control point.

| Item | B3 state | Attack | Final state (B8) | Consequence in this section |
|---|---|---|---|---|
| H-001 fixed-tick whole-company tensor env | refuted (B3 §8) | — | **refuted** | Survives only as the single-desk adapter view of the annex (§27.12) |
| H-002 event-driven DPs by desk, semi-MDP | CP amended (B3 §8) | survived (B7 §10); CF-02 | **CP** (B8 §1.3) | Rules S-1…S-11 (§27.5); the decision boundary of §27.6 |
| H-003 plans or policies as the primitive | superseded (B3 §8) | — | **level split** | The artifact digest becomes the evaluation and authority unit (§28, §29). The plan lane is how LLMs serve high-rate desks (§30) |
| Kernel tick vs decision point | — | — | **level split** (B8 §5) | §27.3 |
| CF-02 decision boundary | — | B7 §7 | **adopted** (B8 §2) | Private actuation validation is separate from the proposal API; the Twin-A/Twin-B test (PO-GYM-8, GATE-GYM-7) |
| Full-company trajectory in the first slice | TASK-SHORTLINE-E2E "early–mid" (B3 §9.9) | B7 §9 item 1 | **adopted** (B8 §4.1) | Shortline-1 in M1 (§27.10, GATE-GYM-SHORTLINE) |
| `frr-gen` ownership (was B3 OPEN-B3-10) | OPEN | CF-04 | **resolved** (B8 §2) | Test Track (§14) owns `frr-gen`. Blinded policy qualification uses separately generated synthetic topology |
| FA in the training loop | KILL-FA-GYM as a fallback (B3 §9.14) | CF-06 | **no** (B8 §5) | Training scores `frr-ledger` truth cash (§23). FA certifies sampled episodes only |

### 27.3 The two clocks: kernel tick and decision point (B8 §5)

**FACT (B8 §5, CF-03).** The kernel clock is `Tick = i64` milliseconds from one fixed scenario epoch. The gym's interaction unit is the decision point, which is raised at a tick. Semi-MDP discounting uses elapsed ticks.

**DESIGN.**
- The kernel orders events by `EventKey (t, round, phase, target, origin, oseq)`, which Train Sheet owns, including the committed-frontier `round` (§15.4.2, C-B2-01, ID-47; B2:685 had the key without `round`). The gym never assigns an event key itself. It submits against the kernel boundary, and the actor sees an opaque submission ID and the actor-visible latency rule, never the kernel key (§27.6 rule 7).
- A DP is raised at a committed `Decision` boundary returned by §15.4.4, when a delivery, cadence, watch or plan-exception predicate fires (S-1). A committed delivery schedules that forward `Decision` event, so the boundary can fall within a tick, in a later round. Cadences, watches and plan exceptions use the same actor boundary rules (S-1…S-3). `step` returns to the agent at the first eligible boundary. In lockstep mode, simulated time is frozen while the agent thinks. After a private stop, the actor advances on the closure contract's clock, and held submissions and their closure use §15.4.4's held effects and `close_held` (FX-KERN-9). (round 3; was "after a tick's Observe phase", which could mean the end of the tick or the first committed boundary)
- An answer becomes kernel events through the kernel's **committed-frontier rule**: decision-originated effects apply at the next round or next tick, never at or before the committed key (C-B2-01, B8 §1.2, owned by §15). The desk's declared organizational latency (S-7) is added on top. PO-GYM-10 tests the composition.
- **Discounting.** A task declares β per year and its year length `Y_ms` exactly (for example 31,536,000,000 ms for a 365-day year, illustrative). A DP interval of Δ ticks carries the discount `γ(Δ) = exp(−β·Δ/Y_ms)` (robotics §23.4, L12477). Value is integrated from truth cash events at their own ticks (§28.4), so the totals do not depend on where DPs fall (S-8, PO-GYM-1).

**Worked trace (illustrative values; it also shows the CF-02 boundary).**

```text
tick t0 (Observe phase)  crew timekeeping for job L-12 delivered: as_of t0 − 35 min, age 35 min; the committed
                         delivery schedules a forward Decision event (§15.4.4)
  DeskScheduler          at that committed Decision boundary: trigger ReportDelivered → DP crew.call/1, raised_at t0, answer_by t0 + 20 min,
                         default DH-crew-firstout@1
  step returns           lockstep: sim time frozen while the agent thinks
agent                    Propose{ call extra-board crew E-4, expect_rev 9812, key k-77 }
  ProposalValidator      actor information set only: E-4 shows rested in delivered timekeeping → Accepted(receipt)
  kernel                 the crew.call/1 action (CrewCallAction, §27.4) inserted strictly after the committed frontier
                         (§15), plus the crew office's S-7 latency; on-duty time = call delivery + §20's CallRule.lead
effect time              ActuationValidator on truth: E-4 is actually still within required rest, so the call cannot be
                         delivered (§20.5 item 6) → NotApplied(RC-721, private; trainer and evaluation channels only)
                         (round 3: was RC-720, which is the must-stop guard on a granted movement)
next crew report         the actor learns "E-4 did not report" on the timekeeping report clock, never synchronously
```

### 27.4 Desks and the desk registry

**DESIGN.** A **desk** is an organizational decision role with its own clock (B3 §9.1). `registries/desks.toml` is the single source for desks. It is a section of the verb and schema registry of §31, so every surface sees the same desks.

| Desk | Layer (B1, E073) | DP kinds (examples) | Cadence (illustrative) | Domain engine | Default heuristic | Default agent kind (EV-004, A-AGENT-1) |
|---|---|---|---|---|---|---|
| Dispatch | Service | `dispatch.conflict/1`, `dispatch.exception/1` | seconds–minutes, event-driven | §15 Train Sheet grant set | `DH-dispatch-lookaheadmeet@1` (B2 `LookaheadMeet`) | OR / RL; an LLM authors typed policy patches in the discovery lane (`PolicyPatch`, §30.5) |
| Yard | Service | `yard.inbound/1`, `yard.pull/1` | minutes–hours | §17 Hump | `DH-yard-fifo-block@1` | OR (E072) |
| Local | Service | `local.service_request/1` | per shift | §17, §22 | `DH-local-fixed-window@1` | OR / LLM |
| Crew | Service | `crew.call/1`, `crew.hos_risk/1` | hours | §20 Extra Board | `DH-crew-firstout@1` | OR |
| Power | Service | `power.assign/1` | per train, daily | §16 Trip Plan | `DH-power-pool-fifo@1` | OR |
| Car | Traffic | `car.order/1`, `car.empty_surplus/1`, `car.itinerary/1` (r6) | daily; itinerary on delivery | §16 (empty distribution, dated itineraries) | `DH-car-nearest-empty@1` | OR (network flow) |
| Operating plan | Service ↔ Traffic | `opplan.cycle/1`, `opplan.exception/1` | weekly–monthly | §16 Trip Plan | `DH-opplan-hold@1` (keep the current plan) | OR + LLM |
| Maintenance | Physical | `maint.defect_report/1`, `maint.window/1` | weekly–seasonal | §18 Section Gang | `DH-maint-interval@1` | OR + LLM |
| Commercial | Commercial | `commercial.rfq/1`, `commercial.contract_expiry/1`, `commercial.bill_audit/1` (r6b) | per RFQ; monthly; per billing cycle | §22 Tariff | `DH-commercial-tariff-list@1` | LLM + pricing engine (EV-028) |
| Capital | Physical, Rights | `capital.cycle/1`, `capital.gate/1` | quarterly–annual | §25 AFE | `DH-capital-none@1` | LLM + stochastic program |
| Treasury | Commercial | `treasury.close/1`, `treasury.quarter/1` | monthly close; quarterly | §23 Paymaster | `DH-treasury-hold@1` | LLM |
| Strategy | Rights, Commercial | `strategy.offer/1`, `regulator.notice/1` | annual; event | §26 Rule Book, §22 | `DH-strategy-decline@1` | LLM / human |

The `DH-*` rules above are DESIGN placeholders. Each is written, versioned and digested before its first use (ADR-ARENA-10).

**DP kinds: brief, action schema and default behaviour (DESIGN; round 3).** F-02, the M1 candidate and the oracle all need the same action and observation shapes. The table below is the v1 content of each `desks.toml` row. The registry row is authoritative; field types are those of the owning domain section. Each brief is the recipient's own cut (§27.8) plus the active plan (S-9). Each answer may also be `defer` (S-3), and the registry's legal mask removes actions the actor's own information already rules out (S-4).

| DP kind | Raised by (S-1) | Brief: actor inputs | Action schema (fields) | Default behaviour (`DH-*@1`) |
|---|---|---|---|---|
| `dispatch.conflict/1` | Two requested grants conflict on the delivered plan | Reported train positions, plan slack and the candidate grants computed on the recipient's belief cut (§27.6 rule 2) | `choice`: a scoped option handle bound to this DP, owner epoch and brief revision, resolving to canonical choice fields (sim only, §29.4; r4, was a list index) | `lookaheadmeet`: B2 `LookaheadMeet`; the higher plan priority first, then the earlier scheduled train; ties by train id |
| `dispatch.exception/1` | Predicted delay beyond slack, or no clearance reservation | Predicted delays, slack, affected connections | `hold: (train, until)?`, `reroute: route?`, `escalate: bool` | No hold, keep the plan route, no escalation |
| `yard.inbound/1` | An inbound consist report is delivered | Delivered consist, active block plan, reported track occupancy | `receive_track`, `classification order: [cut]` | `fifo-block`: classify in arrival order by the active block plan, to the first track with room |
| `yard.pull/1` | An outbound occurrence's boarding cutoff approaches (cadence) | Blocks on hand, the outbound occurrence's plan and its dated per-block boarding cutoffs (D5 §16.4 `boarding_cutoffs`; r6, CO6-I3-12) | `pulls: [(block, track)]`, `train` | Pull every block the plan assigns to that train, oldest arrival first |
| `local.service_request/1` | Shift cadence, or a delivered customer request | Open placements and pulls, customer windows | `stops: [(customer, place \| pull)]`, `order` | `fixed-window`: serve the requests inside the fixed window in milepost order; carry the rest to the next shift |
| `crew.call/1` | A train or job needs a crew within the call lead | Delivered timekeeping (intervals and contacts, r6), board order, the job, and the dated §20 crew-size, role and qualification requirements | `Call(CrewCallAction { job, employees: [employee], on_duty_at, relief_of: train? })` or `Hold { reason: NoEligibleConsist }` (r5) | `firstout`: the first complete eligible crew in the applicable board turn order. Each member is checked for a distinct role, qualification, availability, call lead, rest and projected duty through final release (r5; was "the first employee … whose delivered rest has ended", which could call two engineers and no conductor). If none fits, hold the job and raise one scoped `crew.hos_risk/1` |
| `crew.hos_risk/1` | The HOS margin on the recipient's cut falls below threshold, or a job has no eligible crew (r5) | Delivered timekeeping, train ETA, relief points, and when the relief crew can reach each point | `relief: (employees, at)?`, `hold: bool` | A complete eligible relief crew at the first reachable relief point where both the outgoing and the incoming crew meet §20's deadlines, including the outgoing crew's remaining duties (r5; was "the nearest relief point the train is predicted to reach"). Otherwise hold the unstarted job, or escalate the predicted stop of an active train under §20 |
| `power.assign/1` | Per train, daily cadence | Delivered locomotive status, pool, train tonnage | `train`, `units: [locomotive]` | `pool-fifo`: the longest-idle serviceable units in the pool that meet the train's registered power-to-tonnage rule |
| `car.order/1` | A delivered customer car order | Reported car inventory, custody and assignment eligibility, delivered mechanical disposition, the order window | `fill: [car]` or `decline { reason }` | `nearest-empty`: the nearest suitable empty by reported location that is eligible for revenue placement and can arrive in the window; offer the next eligible car before declining. A car known to be repair-only or held is ineligible (RC-407; r4) |
| `car.empty_surplus/1` | Reported empties exceed plan targets at a location | Inventory against targets | `moves: [(car, to)]`, `store: [car]` | Move surplus to the nearest deficit location under the plan targets; store the rest |
| `car.itinerary/1` (r6, R6 review E item 3) | First authorized delivery of a car release or missed booked connection (§27.7), keyed by car, shipment and source occurrence | Delivered location and ready tick, destination, active itinerary, the active plan's checked dated graph | `issue: TripPlanIssue` (§15.8) or `none { reason: NoItinerary }` (§16.7), a DP disposition | `earliest-feasible`: §16.7's search, checked by `frr-plan::check`; it commits as `ActionBody::TripPlan` at `InfraChange` (D5 §15.8) in sim and is a draft in real modes (OD-02). The active itinerary and promise stay until a checked replacement applies. The mini defaults this DP (D4 §14.4) |
| `opplan.cycle/1` | Monthly cadence | Plan against actual, books with close lag, exception log | `changes: [PlanChange]`, the bounded set of §30.4 | `hold`: no change |
| `opplan.exception/1` | The design envelope is left, or desks conflict | The exception, affected commitments | `replan: PlanChange?`, `coalesce: [DP]` | Keep the active plan; the desk defaults recover locally |
| `maint.defect_report/1` | A delivered defect report | Defect, location, restrictions in force | `work_order: draft?`, `priority` | `interval`: a work order at the defect's registered priority |
| `maint.window/1` | Weekly cadence | Backlog, obligation deadlines, plan windows | `windows: [(segment, interval)]` | Schedule each obligation in the earliest plan window before its deadline; otherwise the fixed-interval programme |
| `commercial.rfq/1` | A delivered RFQ | Lane, volume, cost estimate, approved band | `quote: rate?`, `terms`, `decline: reason?` | `tariff-list`: quote the published tariff rate; decline lanes the tariff does not serve |
| `commercial.contract_expiry/1` | A contract approaches expiry (cadence) | Contract, volume history | `renew: terms?`, `notice?` | Renew on the same terms and issue any notice the applicable §26 rule requires |
| `commercial.bill_audit/1` (r6b, R6 fresh-eyes #7) | Authorized delivery of a billing cycle's issued bills (§27.7 booked accounts) | Each billed `ChargeComponentRef` with its `ChargeLine` basis and authority receipt (D7 §22.8–§22.9), and the delivered car events and shipper messages | `flags: [flag(charge_component: ChargeComponentRef, reason)]`, `reason` one of D7 §22.8's eight billing-audit classes | `none`: flag nothing |
| `capital.cycle/1`, `capital.gate/1` | Quarterly or annual; an AFE gate | The §25 `SelectedProgram` with its `StageGateRecourse`, the `AfeRecord`s minted from it, budget | `approve: [AFE]`, `defer: [AFE]`, `reject: [AFE]`, each naming the stage the selected program's `StageGateRecourse` admits. A valuation bundle (D7 §25 `ValuationBundle`) is approved as one contingent policy, and its stage actions then occur separately on the dates and observations the recourse fixes. Only a true `CommitmentGroup` is authorized or released indivisibly. Splitting a commitment group, claiming a benefit whose `EnablementGraph` prerequisite is unbuilt, or departing from the frozen recourse is refused under D7 §25.15 G-CAP-10 (r7, DR E05 consumer; was "each listing whole forced bundles (`AfeRecord.bundle`) … a split bundle or a recourse bypass is refused", which forbade an optimally staged complementary pair; r5, CO4-I4-2 (a)) | `none`: approve only work that a registered obligation requires, with its whole commitment group |
| `treasury.close/1`, `treasury.quarter/1` | Monthly close; quarterly | Management statements, covenants | `financing: action?`, `hold: bool` | `hold`: no financing action; obligations are paid as due |
| `strategy.offer/1`, `regulator.notice/1` | On authorized delivery | The offer or notice and its deadline | `respond: response` | `decline`: decline offers; file the minimum response a notice requires before its deadline |

`CrewCallAction` reaches the kernel as the crew-call variant of §15's `ActionBody`, which §15 owns. Its truth-side outcome at call delivery is RC-721; the must-stop guard on the movement the crew later works is RC-720 (§31.7). The actor-side check before proposal is RC-402; RC-406 where no crew-duty profile is loaded (ID-10); RC-414 where a member's `DutyHistory` is `Missing` for a clause the call needs; and RC-415 where a loaded Mexican profile claims legal scope without a legal-premise witness (D5 §20.4–§20.5; r7, DR OP-10, P-01, CO7-I3-5; was "RC-406 where no crew-duty rule is loaded"). A `local.service_request/1` answer whose stop order has no executable `ManeuverWitness` is refused with RC-413, which returns the blocked step (D5 §17.6; r7, DR OP-05). A `Hold` or an escalation is a DP disposition only: it builds no crew-call draft (§29) and no kernel action. F-02, the M1 candidate and the oracle evaluate one §20 roster predicate (`frr_crew::roster::eligible`: crew size and its exceptions, distinct roles, dated qualifications), so the benchmark never rewards a candidate for repairing an invalid baseline call (r5). `Hold { NoEligibleConsist }` is its `RosterRefusal` projected over the whole board: no candidate roster passes (D5 §20.6; r6, CO5-I3-5 (b)). A call the kernel cannot reserve on truth is RC-722 (D5 §20.3).

**Registry row fields (DESIGN).**
- desk kind id, five-layer membership, and the domain crate whose model it drives;
- DP kinds, each with an action schema id, an `answer_by` rule and a brief template digest;
- cadence clocks and plan-exception predicates;
- the default heuristic id;
- organizational latency models (S-7);
- for each action kind, its **real-mode effect class**, which is a key into the policy matrix (§29.4);
- the principal kinds that may own it (`llm | rl | or | human | heuristic | foil | hybrid`).

**Defaults are artifacts (DESIGN).** A default heuristic is registered exactly like an agent artifact, with kind `heuristic` and a digest. F-02 is "all desks owned by their defaults". Shortline-1 fills every unimplemented desk the same way. **Why:** one ownership path means a desk never has a special "no agent" mode that could behave differently from a defaulted desk, and every comparison names the exact heuristic version it beat. A claim says "beats heuristic `DH-x@v`", never "beats railroads" (B3 AN-004). Railroads' own dispatch priority rules are proprietary, and GCOR and NORAC are copyrighted (E096).

### 27.5 Decision-point scheduling rules

**DESIGN.** Each rule has a fixture in GATE-GYM-1. S-1…S-9 are B3 §9.4. S-10 and S-11 carry CF-02 and C-B2-01.

| Rule | Statement |
|---|---|
| S-1 Trigger causality | A DP is raised only by (a) delivery of an actor-visible report, (b) a registered desk cadence, (c) a watch the agent set over its own actor view, or (d) a plan-exception predicate over the actor view. Never by a hidden truth event (PO-GYM-3) |
| S-2 Return condition | The actor-facing `step` returns at an open DP for the principal, an authorized closure, an authorized truncation or the actor-visible `until` target. A private stop alone never completes an actor step or job (§27.6 rule 4) |
| S-3 Defaults | An open DP at `answer_by` gets its declared default and is recorded `Defaulted{rule, reason}`. Reasons are `deadline`, `deferred` or `budget_exhausted` (§30.7–§30.8). A DP's deadline is typed: `SimDeadline(Tick)` or `WallDeadline(UtcMillis)`, and an answer counts only if it commits strictly before `answer_by` on that clock. In lockstep mode simulated time is frozen while the agent thinks; in shadow and recommend modes deadlines are wall-clock. **Boundary order (round 3; was an undefined "canonical boundary order").** At each actor boundary: (1) ingest that boundary's committed authorized deliveries in their delivered order; (2) resolve an authorized closure or cap (§27.6 rule 4), which cancels every DP still open, each once; (3) otherwise close the DPs due at this boundary in `DpKey` order, each default evaluated on the cut that includes step 1's deliveries; (4) raise new DPs from the triggers that are eligible on that cut. An answer received at the deadline, or still uncommitted there, loses to the default. An explicit defer and budget exhaustion use the same single-close operation and keep their reason (PO-GYM-12) |
| S-4 Refusal causality | A refusal is a function of the actor's information set and the rules only. A failure that depends on truth is an *outcome* reported later through ordinary reports (PO-GYM-4) |
| S-5 Belief-only forks | `decide.preview`, decision cards and VOI fork the belief twin. Truth forks are `evaluation-only` (PO-GYM-5) |
| S-6 Desk ownership | Each desk instance `(world, company, desk)` has exactly one current owner principal, under an ownership epoch that rises on every owner change. Single-desk tasks default every other desk; full-company tasks give every desk to agents (PO-GYM-12) |
| S-7 Organizational latency | Each desk declares the simulated delay between answer and effect, for example one business day for a quote to reach the customer, or the time a crew office takes to issue a call (illustrative). A lead time that a domain model already owns is not counted again here: the call-to-on-duty lead is §20's `CallRule.lead`, and the trace adds the two (round 3; was "a crew-call lead time", which double-counted it) |
| S-8 Time-integrated value | Every value and shaping term is a rate integrated over simulated time, an event counted once per event identity, or a terminal amount counted once (PO-GYM-1, ARH-07) |
| S-9 Plans flow down | An upper desk proposes a versioned `PlanArtifact` (a digest). Lower desks receive the **active** version and its cutover constraints and targets. Plan-adherence atoms are derived automatically from the plan in effect for each commitment, including explicit transition exceptions. A new version becomes active only through a checked cutover (§30.4) |
| **S-10 Private actuation** (CF-02) | When an accepted proposal reaches its effect time, a private validator checks it against truth (the kernel's legal grant set, actual crew rest, actual car location). Its outcome is never returned synchronously. The actor sees the consequence only through reports on their declared report clocks (PO-GYM-9) |
| **S-11 Forward insertion** (C-B2-01) | Answer-originated events are inserted strictly after the committed frontier, plus S-7 latency. No answer can change the past of the tick that raised it (PO-GYM-10) |

**S-3 boundary fixture (DESIGN; GATE-GYM-1; round 3).** At one actor boundary, deliver a record that changes the relief crew the default would select, let the old DP expire, and present its uncommitted answer. The delivered record affects the one default, the late answer has no effect, and the new DPs cite the delivered cut. Repeat after a reset, after a private stop, and with an authorized closure at that boundary. An old-generation DP handle must be rejected, and every DP must have exactly one final disposition (PO-GYM-12).

### 27.6 Truth, belief and the decision boundary (CF-02)

```text
                 (simulation only, sealed)
   TruthKernel ──► ReportGenerators ──► Deliveries ──► BeliefTwin ◄── (real modes: partner files under contract, public data)
   (frr-kernel,     (frr-gym::report;     (as_of,       (frr-belief: one estimator,
    Philox by        operators per §21)    delivered_at,  same code in every mode)
    entity)                                 age)                │ actor views, briefs, belief forks
       ▲                                                       ▼
       │                                      DeskScheduler ──► DecisionPoints ──► Agents (LLM / RL / OR / human / foil / default)
       │                                                                              │ answers
       │                                      ProposalValidator ◄─────────────────────┘
       │                                      (actor info set only: schema → authority → actor-visible rules
       │                                       → Accepted{receipt} | Refusal{RC, repairs})
       │  sim: PendingEffect at key > frontier          │
       ├──────────────────────────────────────────────── EffectRouter (§29): mode sim → kernel; real modes → drafts only
       │
   ActuationValidator (private; truth; kernel LegalSet, was LegalGrants, B2 §9.9) → Applied | NotApplied(RC-7xx) | Partial
       └──► trainer-only and evaluation-only channels; the actor learns the consequence through later reports
```

**DESIGN, the boundary in seven rules.**
1. **Two validators.** The `ProposalValidator` is actor-facing. It reads the principal's information set on the cut of the presented brief revision: belief-twin state, authorized deliveries, the principal's own plans, contracts and budgets, and the rule versions. An open DP keeps its identity, trigger and deadline when its brief is rebuilt on the current authorized cut (r4). The rebuild is materialized on demand, when a caller reads or acts on that open DP, and is journalled with the preparation that cites it, so pending briefs are not regenerated on every delivery. It yields a new brief revision whose visible options, masks and repairs are recomputed for that revision and the current ownership epoch; options and repairs from an older revision do not carry over. The `ActuationValidator` is crate-private. It runs at the effect time against truth, using the kernel's legal grant set (B2:881–916). Its codes are the private RC-7xx family (§31.7).
2. **Masks come from belief.** RL adapters that need action masks get them from the actor-visible legal set that `frr-gym` computes on the recipient's belief cut (§27.8), never from the kernel's legal set on truth (§15's `LegalSet`; this part called it `LegalGrants` in round 0). **Why:** B2's grant set is computed from authoritative state. A mask built from it reveals occupancy in dark territory, where a real dispatcher knows only the track warrants issued and the positions crews have reported (B2:870). This is the B2:883–901 versus B3:477–487 conflict that CF-02 resolves.
3. **Safety does not depend on the agent.** The kernel never grants an unsafe movement, whatever an agent proposes (spine §7.9). A proposal that is acceptable on belief and illegal on truth is simply not applied, and the world stays safe.
4. **Private stop and actor closure have distinct clocks.** Termination predicates are evaluated on truth (bankruptcy, licence loss, a violated §213.237 or other applicable inspection obligation per C-B6-02). A truth termination stops kernel actuation at once and records the exact outcome in the evaluation channel. An actor receives only the closure status and reason that its registered report channel permits, at that principal's authorized delivery boundary. Each task declares a **closure contract** at admission: the authorized channel, the reason granularity, the recipient release schedule and any pending status. The release boundary may be immediate only where the task explicitly authorizes that disclosure.
   - **Before disclosure the actor session keeps running (round 2).** The actor scheduler continues from the actor clock and the authorized inputs, and the truth kernel stays stopped. Cadences, watches, answers, deadlines, defaults and job status follow their ordinary actor rules on both twins of a Twin-A/Twin-B pair. A pending label, if the contract uses one, must be derivable from the same actor information in both twins; a pending state shown only by the stopped twin is itself the disclosure. Accepted submissions and default dispositions close their actor DP once, as they would before actuation. Their effects are held in the stopped world, with cancellation or non-actuation recorded privately. The kernel supplies this state (§15.4.4): on a truth-stopped world `submit` returns tickets of the running world's shape and records each action as `HeldAtStop`. Closure is counted over the whole accepted set, not only held actions (r4, I3 hand-off; was "marks each still-held effect cancelled"): every accepted action has exactly one terminal disposition, the identity `accepted = terminal + outstanding` holds at every checkpoint, and at authorized closure `close_held` gives each outstanding queued, deferred or held action `CancelledAtClosure` exactly once, so outstanding = 0 (FX-KERN-9). Authorized closure cancels the DPs still open, each once (PO-GYM-12). No answer is refused in a way that reveals the stop.
   - **Every actor-visible channel is accounted for.** The contract shows how each actor-visible channel behaves until the disclosure boundary, including any report whose absence would disclose the stop (a missing train sheet, timekeeping record or monthly close). It uses scheduled release boundaries with a defined report projection for that interval, or it admits an earlier authorized disclosure. A task whose reporting policy cannot produce the promised actor prefix is ineligible for the CF-02 claim (PO-GYM-8).
   - **Closure and the cap at one boundary.** At a shared actor boundary, an authorized terminal closure determines the terminal result ahead of the external time cap. A cap reached while the actor session is still open yields an authorized truncation under the task's declared final-observation contract. Native, Cab and annex surfaces derive their end flags from the same `ActorEpisodeEnd` projection (§27.8, §27.12).
5. **Agents fork belief.** A belief fork runs on the strongest belief object that the recipient's cut supports (§27.8 `BeliefObject`; r7, DR E14). For a `ProbabilisticLaw` it draws K weighted particle worlds. For a `LawFamily` it runs each registered law's particles and reports the range over laws, never a weight across them. For a `SupportSet` it runs the registered support points and reports bounds, with no weights at all. Each run goes through `frr-kernel` under common random numbers. It never copies truth. A truth fork needs `EvalCap`; without it the call is refused with RC-603. (Was "draws K particle worlds", which made every belief a probability law.)
6. **Actor identity and anchors (MF-2).** A desk instance is `(world, company, desk)`, and each instance has one current owner (S-6). Actor revisions, cursors, cache keys and visible digests depend only on that principal's authorized view and ownership epoch, using the per-principal availability relation of §6 and §11. The same scoping covers an agent's own execution state. An artifact runs each authorized principal in its own `RoleInstance` (§30.10), whose mutable state, caches, model conversation, serialization namespace, budget and tool channel follow that principal alone (r7, DR P-02). A report shared by several principals keeps each recipient's delivery time and never advances the revision of a principal who could not see it. An opaque cursor authenticates its audience, scope and revision.
7. **Project before serialization.** Only actor-projection types reach actor surfaces, including through `eval.*`, `run.status`, exports and `next_actions` (round 3). Raw snapshots, frontiers, scheduler counters, `EventKey`s, invalidity details and the exact truth closure are evaluator data. So are the full §28.5 verdict, truth cash, private hazard, exact requirement verdicts and margins, and raw trace digests.
   - **Three registered result projections (round 3).** An actor's operational scorecard uses only its admitted deliveries and its own action dispositions, so it can still learn from its reports why a commitment missed. Discovery results cross only through the registered post-run disclosure contract of that finished discovery run. Qualification returns the §28.8 summary on its registered schedule. The verb registry declares which projection each verb and job serves (§31.3), and the evaluator keeps the full verdict, including raw trace identity. **Why:** access granted only after a DP closes is not enough, because the same campaign, learning process or a later DP can still use the result.
   - Actor snapshot and restore use scoped handles to that actor's own admissible session state or to a belief fork. Restoring a pre-disclosure actor state cannot carry back a later evaluator result. A session cannot probe a sealed checkpoint by digest, existence, size or status; each such access is refused at the same scope boundary.

**The Twin-A/Twin-B test (DESIGN, CF-02; PO-GYM-8, GATE-GYM-7).**
- **Construction.** Test Track (§14) generates world pairs (A, B) whose truths differ in one hidden variable while the deliveries to one principal are byte-identical up to an instant `T_disc`. `T_disc` is the first delivery that legitimately reveals the difference. Hidden variables include actual occupancy in dark territory, actual crew rest, a true car location before its next AEI-like read, true rail condition before inspection, and a competitor's private cost.
- **Run.** The same deterministic artifact runs on A and B, and so does every default heuristic.
- **Compare** byte-equality before `T_disc` of:
  - DP timing (`raised_at`, `answer_by`, kind);
  - masks;
  - refusals and repairs;
  - briefs;
  - booked accounts and every actor-exposed value;
  - envelope fields, including `next_actions`;
  - job results, cursors, revisions and every visible digest;
  - termination, closure and truncation metadata.

  The comparison runs on the full actor transcript of every actor surface through the first authorized disclosure, with identical requests replayed on both twins: native and Cab CLI at M1, and MCP, TUI and annex at their M2 surface admission (round 3; was "native, Cab CLI and MCP, annex", with no milestone). It includes `eval.scorecard`, `eval.ledger`, the refusal of evaluator reads, and `run.status`. Only transport metadata generated independently of truth (for example correlation IDs) is normalized.
- **Potency.** The three original planted leaks must each make the test fail in 100 of 100 seeds: a mask built from truth, a refusal that reads true occupancy, and an early termination flag. Four directed fixtures must also fail it: a private-world snapshot digest in an actor anchor, a revision advanced by another company's delivery, a changed private event key in a receipt, and a job completion at a private stop. Two projection plants (round 3) must fail it too: a truth-cash field in an actor scorecard and a private completion bit in job status. An authorized evaluator session on the same twins must see the expected truth difference. Wall-clock side channels are tested separately, with hidden workload and shared-resource saturation under §33 admission, because byte equality alone cannot establish timing isolation.
- **Delayed-closure fixture (PO-GYM-8, PO-GYM-12; round 2).** Between the private stop and the disclosure boundary, exercise an accepted answer with a retry, a cadence DP with a due default, and an actor job poll, on both twins. Compare their actor transcripts, and verify separately that the stopped kernel performed zero new actuation. Plant a stop-dependent pending flag, a suppressed default and a premature reset; each must fail. Test an authorized closure and the external cap at the same actor boundary, through the annex as well as natively.

### 27.7 Observation channels, access classes and report clocks

**DESIGN.** Every observed value carries `as_of` (the valid-time interval of the fact), `delivered_at` for the receiving principal, `age = delivered_at − as_of.end`, `source` (report kind), an evidence colour (§7 Gauge) and, for estimates, the belief twin's uncertainty. Delivery is per principal: the same datum can reach two desks or two firms at different instants, and the schema records that availability relation (MF-2, §6, §11). A delivery with `delivered_at > now` or `as_of.end > delivered_at` is a kernel bug (PO-GYM-13). Report clocks below are DESIGN with illustrative latencies. Each is a card with its own distribution, set per world family by Test Track (§14).

| Channel | What arrives | Report clock (illustrative) | Desks | Sim generator | Real-mode source |
|---|---|---|---|---|---|
| Dispatch indications (where the configured system provides them, for example CTC) | Indicated occupancy and route state at signalled locations, with explicit `unavailable` and `stale` states | On authorized indication delivery, seconds after the event (illustrative) | Dispatch | Indication model over kernel state, with latency and loss | Read-only partner CAD export under contract (R2+) |
| Dispatch authority and crew reports | Scoped records under the territory's §26 instrument and crew-reported clearings: track warrants issued and limits cleared in a US warrant fixture; OCS clearances and reports in a Canadian fixture; the adopted control system in a Mexican fixture. Mexican scenarios carry versioned territory rules or explicitly synthetic rules | On that instrument's authorized delivery or the crew's authorized report | Dispatch | Kernel authority and report model, with territory-specific report clocks | Approved partner records |
| Yard and non-main-track reports | Locally reported clearings, handoffs and other observations under the applicable track-use regime (for example yard limits or non-main track) | On authorized local report | Yard, Local, Dispatch as scoped | Local operator and report model | Approved partner records |
| AEI-like reads | Car and locomotive IDs at reader sites, with read failures | On passage, plus transmission lag | Car, Yard, Commercial | Reader-site model with miss probability | Partner files only. Self-deployed readers are excluded (E093) |
| Car-event messages (EDI-like) | Placement, pull, interchange receipt and delivery, and a dated mechanical disposition (`InService`, `Held`, `RepairOnly` or `Unresolved`) keyed to the car and its controlling case (r4; was one undifferentiated "bad order"). A return-to-service delivery links its closing evidence. A custody event has its own identity. A car release or a missed booked connection (not ready before the committed `BoardingClosed`, D5 §17.5) carries car, shipment, source occurrence, location and ready tick; its first delivery to Car raises `car.itinerary/1` (r6) | Event plus minutes–hours lag | Car, Local, Commercial as scoped | Emitter over the §16.7–§16.8 car-cycle and miss witnesses and §17.4 yard events, with the applicable §26 rule and the lag card | Partner. Transaction-set formats are not modelled |
| Train sheets and delay reports | Per-train timing at terminals; delay causes | At terminal arrival | OpPlan, Dispatch | Kernel trace summary | Partner |
| Crew timekeeping | On-duty and off-duty times by job, and the crew contacts delivered to that recipient (D5 §20.5 `DeliveredTimekeeping.contacts`; r6, CO6-I3-12). A report for duty opens duty only for its originating call's action (D5 §20.3); a superseded or duplicate report writes no journal fact, so it delivers nothing | At tour end; contacts on the same report clock | Crew | The kernel's crew activity journal: duty intervals and `ActivityEvent::Contacted` facts | Partner |
| Locomotive status | Shop, fuel and failure reports | On event | Power | Failure streams (§18) | Partner |
| Inspection and defect reports | Defects found, and the applicable §26 inspection state (the §213.237 state on its US support) | On each inspection | Maintenance | §18 Section Gang | Partner |
| Shipper messages | RFQs, car orders, complaints, diversion notices | On event | Commercial, Car | Shipper agents (§22 demand model) | Partner |
| Booked accounts | Management statements from the `frr-ledger` projection; the railroad's issued bills, per billed component (r6b, R6 fresh-eyes #7) | Monthly close plus lag; bills each billing cycle | Treasury and every officer; Commercial for bills | §23 Paymaster projection; §22.9 billing fold | FA books (real entities); partner billing records under OD-11 |
| Disclosure mirror | EP 724-like weekly, R-1-like annual, PUWS-like annual sample, Form 55-like monthly system marginal, published tariffs | At real publication cadences and lags | Every firm | §14 Test Track (B5 H-010) | Public data (R1 replay) |
| Regulator notices | Scoped regulatory process steps, each with its issuer, instrument version, responsible party and applicable deadline from §26 (round 3; was "STB and FRA process steps"). Examples: STB and FRA; the Canadian Transportation Agency and Transport Canada; Mexico's rail agency as of the case date (ATTRAPI from 2026-01-13, §28.3) | On authorized delivery, with the scenario's declared, realistic delay | Strategy, Commercial | §26 Rule Book processes | Public dockets, and separately authorized party records |
| Customs and border holds (r5; R4 fresh-eyes Flow D #6) | Scoped reports, per car, of a border filing's receipt, a `CustomsHold` opening at a `BorderCrossingId` for one jurisdiction, each `CustomsDisposition` (`Held`, `Referred`, `Released`, `EligibleOnward`, including a superseding one after a shipment correction) and the hold's close, each with the issuing `CustomsAuthority` (D7 §26.9, a `frr-core` value; the `UsCbp` and `UsCensus` names stay HYPOTHESIS until a CFR chapter read), the jurisdiction and the shipment revision (D5 §16.9 types; r6, CO5-I4-8 (b)). A filing or fiscal document arrives as evidence and never reads as a release, and the adapter's `expected_end` arrives labelled `Estimated` | On authorized delivery, with the scenario's declared customs-report lag, so the actor can learn of a release after the kernel acts on it | Car, Commercial, OpPlan; Yard where the car sits | The §16.9 border handler's committed `ExoEvent::Border` events and `CustomsHold` state under §26's release predicates (BD-0318 opens and closes each hold); the WP-37 `BorderScript` adapter at M2 (BD-0295 delivers at the scenario lag) | Approved partner, broker or carrier records through §38.3's typed border inputs |

**DESIGN · Territory is a method of control, not a signal flag (round 2).** The report contract a desk receives is selected by a dated territory slice. Its control fields are D3 §13.8's factored `ControlState` (authority regime, block protection, signal presentation, interlocking and enforcement), each with its own dated evidence and its own `unknown`. The slice adds the track-use regime (main track, yard limits, non-main track) and indication coverage. So warrant or OCS authority with ABS and a PTC overlay selects a different report contract from CTC with cab signals, and no single composite label is ever matched (r7, DR OP-02 view; was "four separate fields: the governing method of control, … the signalling overlay", which kept method of control as one exclusive label). §26 owns applicability, §15 owns simulator grants, and this registry owns delivered observations. Synthetic territory assignments stay labelled synthetic. A missing applicable method is unresolved, never defaulted to a US warrant. An indication of vacancy alone supplies no authority. A blanket rule that any overlapping limits are illegal is not assumed: where the meso tier cannot represent a move that the applicable rules admit, it withholds the grant, records the coverage limit and its capacity consequence, and never reports that as a statutory violation.

**FACT (read 2026-11-27; §26 owns point-in-time applicability).**
- CROR 2025–2026 (Transport Canada pages, modified 2026-11-17). OCS Rule 303(b): within ABS territory, with the protection of at least two block signals to the rear, two or more trains or transfers may be authorized to proceed in the same direction within the same limits governed by block signal indications. Rule 310(a): two or more work authorities may be issued within the same or overlapping limits, each train or transfer restricted by its clearance to protect against the others. Rule 105 governs operation on non-main track, and 105(c) covers non-signalled sidings.
- 49 CFR §218.35 (Cornell LII mirror, read through a summarizing fetch tool; re-read the eCFR before external citation): main tracks within yard limits may be used, clearing the time a designated-class train is due, and the §218.37 protection is not required where main tracks are governed by block signal system rules.
- Mexico's Reglamento del Servicio Ferroviario, in the amending DOF decree text at SIDOF note 5448475 (the round-2 review dates the decree 2016; the publication date is not confirmed here): art. 95 recognizes three train-traffic control systems, by written orders, by verbal orders over specific segments (radio), and by signals controlled from one point (the dispatch office); art. 99 ties the operating rules to the systems adopted. Whether this text is current after the 2025 LRSF reforms is not verified. Carrier and territory assignment still needs admitted evidence.

The Form 55-like analog is a system × month marginal for Class I companies, never a county map (MOR_CASE ERR-2).

| Access class | Who reads | Examples |
|---|---|---|
| `actor(principal)` | The owning principal at decision time | Every channel above, scoped to its own company |
| `critic-only` | Value functions during training | Truth summaries for a privileged critic |
| `trainer-only` | Learners and scorers | Dense truth-value increments and shaping terms. A reward delivered to the actor is a sensor (B3 EV-032, AN-005) |
| `evaluation-only` | Scorers, audits, foils F-03 and F-07 | True car locations, true rail and tie condition, true elasticities, competitor costs, hazard intensities, sealed scenario parameters |

- **Walls.** Each company's actor class is its own. Reading another company's channel is refused with RC-303. Within a firm, a desk receives only its authorized channels. Shared reports keep each recipient's delivery time and never advance the revisions of principals who could not see them (§27.6 rule 6).
- **Briefs are deterministic.** A brief is a pure function of the belief state and the brief template version. A brief truncated to its token budget says so. The template digest is part of the `TaskId`.

### 27.8 Data model

**Ownership (DESIGN).** `frr-belief` owns the sanitized `Delivery` and belief-input contracts. `frr-gym::report` generates them and `frr-gym` consumes them, so `BeliefTwin::ingest` needs no reverse edge. `frr-gym::task` owns the immutable, pure execution contract (`TaskProgram`, §28.7) that `Env::spec` returns, every declarative type nested in it whose owner is in Part IV (including the requirement-language declarations), and the actor-facing artifact and compute contracts of §28.7 (`ArtifactManifest`, `ComputeLedger`; r4). References to a sealed family, card or evaluator artifact cross that seam as opaque typed references. `frr-arena` imports these declarations and owns their compilation, evaluators, audits and qualification records (`CampaignRequest` onward). `frr-agent-ref` imports the actor-facing declarations directly. Shared scalars and wire values live in `frr-core`, their sketching section keeping meaning and serialization: `Pin`, `PrincipalKind`, `ProviderLaneId` (r4) and (r6, R6 review E item 1) `DeskId`, `DpKey`, `WorldGeneration`, `BeliefRev`, `AccessClass`, `SchemaId`, `FieldPath`, `IdemKey`, `TokenBudget`, `Signature`, `SigAlg` and the `CardRef` address. `frr-core::refusal` holds `Refusal`, `Repair`, `ProposalPatch`, `RetryClass`, `RcFamily`, `ExitCode`, `RuleRef`, `RepairRef`, `Anchor` and `RefusalBasis` (§11's variants and source decisions; §31's registry and rendering), which `BeliefTwin` and `Env` return. So `frr-authz` links no Gym, Belief, Arena or Cab crate, and `frr-verbs` brings no model crate into `frr-release` (§35.2, PO-AUTH-10): BD-0122 compiles the authority contract against `core` and `claim` alone, and BD-0135 and BD-0235 check the consumer closures, including through `frr-verbs`. Neither `frr-gym` nor `frr-belief` imports `frr-arena`. Forecast and scoring calls through Cab use the scoped wire contract (§31). The crate order is §35's to register; BD-0126 and BD-0135 compile Gym, Arena and Dispatcher against it and reject a planted dependency from Gym or Dispatcher to Arena.

```rust
// frr-gym. Pure: no ambient TIME, RANDOM or IO. Cancellation by closure (Rule R-2, E012).
pub type Cancel<'a> = &'a mut dyn FnMut() -> bool;

/// The environment. One instance holds many worlds; each advances to its own next DP.
pub trait Env {
    fn spec(&self) -> &TaskProgram;      // frr-gym::task; TaskId derives from its canonical semantic fields (§28.7)
    fn reset(&mut self, worlds: &WorldMask, seeds: &SeedPlan, cancel: Cancel) -> Result<StepResult, Refusal>;
    fn step(&mut self, answers: &AnswerBatch, until: StepUntil, cancel: Cancel) -> Result<StepResult, Refusal>;
    fn snapshot(&self, worlds: &[WorldId]) -> Result<SnapshotRef, Refusal>;   // evaluator: CAS root, published root-last;
                                                                              // actor sessions get scoped handles (§27.6 rule 7)
    fn restore(&mut self, snap: &SnapshotRef) -> Result<(), Refusal>;
    fn proposals(&self) -> &dyn ProposalApi;                                  // actor-facing, belief-only (CF-02)
    fn fork_belief(&self, w: WorldId, who: PrincipalId, plan: &ForkPlan, cancel: Cancel)
        -> Result<BeliefForkSet, Refusal>;
    fn fork_truth(&self, w: WorldId, plan: &ForkPlan, cap: &EvalCap, cancel: Cancel)
        -> Result<TruthForkSet, Refusal>;                                     // no EvalCap → RC-603
}

pub enum StepUntil { NextDecision, SimTime(Tick), Predicate(PredicateId), Horizon }
```

```rust
/// Desks. A desk instance is a DeskId; its behaviour comes from a registry row.
pub enum DeskId {
    Dispatch(SubdivId), Yard(YardId), Local(ZoneId), Crew(DistrictId), Power(PoolId), Car(FleetId),
    OpPlan, Maintenance(TerritoryId), Commercial(SegmentId), Capital, Treasury, Strategy,
}
pub struct DeskSpec {                      // registries/desks.toml row
    pub kind: DeskKindId,
    pub layer: RailLayer,                  // Physical | Rights | Service | Traffic | Commercial (spine §7.1; D2 §6.4; r5, was Layer)
    pub dp_kinds: Vec<DpKindId>,
    pub cadence: Vec<ClockId>,
    pub exceptions: Vec<PredicateId>,      // plan-exception predicates over the actor view (S-1 d)
    pub default: ArtifactDigest,           // the DH-… heuristic, registered as an artifact of kind `heuristic`
    pub latency: LatencyModelId,           // S-7
    pub actions: Vec<ActionKindId>,        // each action row names its real-mode effect class (§29.3)
    pub owners: PrincipalKinds,
}
pub struct DeskOwnership {                 // exactly one current owner per desk instance (S-6)
    pub world: WorldId, pub company: CompanyId, pub desk: DeskId,   // DeskId alone collides across firms
    pub owner: PrincipalId, pub epoch: OwnerEpoch,                  // epoch rises on every owner change
}
```

```rust
/// A decision point. DpKey includes world generation and desk instance and orders simultaneous decisions
/// deterministically: (world, generation, raised_at, desk priority, company, desk, seq)
/// (round 3; was (world, raised_at, desk priority, seq), whose one sequence revealed other desks' activity).
pub struct DecisionPoint {
    pub key: DpKey,
    pub desk: DeskId,
    pub kind: DpKindId,                    // e.g. "crew.call/1"
    pub raised_at: Tick,                   // a kernel tick (B8 §5)
    pub answer_by: Deadline,               // SimDeadline(Tick) | WallDeadline(UtcMillis); the default applies here (S-3)
    pub owner_epoch: OwnerEpoch,           // a commit must match it (§31.8 preview and commit)
    pub default: ArtifactDigest,
    pub trigger: Trigger,
    pub brief: BriefRef,                   // deterministic, token-budgeted, from belief rev `rev`; a projection version
    pub rev: BeliefRev,                    // the actor revision of the current brief (I-04; §27.6 rules 1 and 6). An on-demand
                                           // refresh advances brief and rev; key, trigger and answer_by never change (r4)
    pub action_schema: SchemaId,
}
pub enum Trigger {                         // S-1: every variant is computable from the actor view
    ReportDelivered(ReportId), Cadence(ClockId), Watch(WatchId), PlanException(PredicateId),
}
```

```rust
/// Observations. Every delivery is stamped; access is checked at read time.
/// Owned by frr-belief (the sanitized contract); generated by frr-gym::report (§27.8 ownership).
pub struct Delivery {
    pub id: ReportId, pub channel: ChannelId, pub kind: ReportKind,
    pub recipient: PrincipalId,                           // per-principal availability (MF-2)
    pub as_of: TickInterval, pub delivered_at: Tick,      // invariant: as_of.end ≤ delivered_at ≤ now
    pub colour: EvidenceColour,                           // owned by §7 Gauge
    pub access: AccessClass,
    pub payload: ReportPayload,                           // typed, registry schema
}
pub enum AccessClass { Actor(PrincipalId), CriticOnly, TrainerOnly, EvaluationOnly }
pub struct ActorDelta { pub deliveries: Vec<Delivery>, pub cursor: ReportCursor }
pub struct TrainerOnly<T>(T);              // no accessor is reachable from an actor-class view (type wall)
```

```rust
/// Actions and proposals. Proposal validation is actor-facing; actuation is private (CF-02).
pub enum Answer {
    Propose { dp: DpKey, proposal: Proposal, expect_rev: BeliefRev, key: IdemKey },
    Defer   { dp: DpKey },                                // the default applies now
    Watch   { predicate: ActorPredicate, key: IdemKey },  // an alarm over the agent's own actor view
}
pub struct Proposal {
    pub action: ActionKindId, pub schema: SchemaId, pub payload: ActionPayload,
    pub plan: Option<PlanArtifactRef>,                    // S-9 plans flow down
    pub cites: Vec<ClaimRef>,                             // Claims the proposal relies on (§8)
}
pub trait ProposalApi {
    /// Preparation is pure in (principal, dp, proposal, actor information set, rule versions). No truth input exists.
    /// Native Answer::Propose is prepare-and-commit on the same path as the two Cab verbs (decide.propose,
    /// decide.commit). A durable commit checks the actor revision and ownership epoch, consumes the one open DP and
    /// journals one submission or draft; a refused attempt leaves the DP open for repair (PO-GYM-12).
    fn validate(&self, who: PrincipalId, dp: &DpKey, p: &Proposal, info: &ActorInfoSet) -> ProposalOutcome;
}
pub enum ProposalOutcome {
    Accepted { receipt: ProposalReceipt },                // prepared only: predicted belief effects and actor anchor;
                                                          // never a kernel EventKey (§27.6 rule 7)
    Refused(Refusal),                                     // RC 1xx/2xx/3xx/4xx/6xx with ranked repairs
}
pub(crate) trait ActuationValidator {                     // crate-private: no actor-facing path
    fn actuate(&self, truth: &TruthView, eff: &PendingEffect, legal: &LegalSet) -> ActuationOutcome;
}                                                         // TruthView and LegalSet are §15's (was LegalGrants here)
// ActuationOutcome, PendingEffect and AppliedPart are D5 §15.8's; each PrivateReason has one RC-7xx code (§31.7).
// (r6, CO5-I3-5 (a): was a second pub(crate) ActuationOutcome here, with RcCode in place of §15's PrivateReason.)
```

```rust
/// What step returns, per world.
pub struct StepResult { pub worlds: Vec<WorldStep> }      // caller order preserved (robotics E-7)
pub struct WorldStep {
    pub world: WorldId,
    pub now: Tick,
    pub dt_sim: DurationMs,                // elapsed ticks since the last return (semi-MDP); §32.2
    pub discount: Discount,                // exp(−β·dt/Y_ms), exact inputs recorded
    pub pending: Vec<DecisionPoint>,       // this principal's open DPs, in DpKey order
    pub obs: ActorDelta,
    pub outcomes: Vec<AnswerOutcome>,      // Accepted | Defaulted{rule, reason} | Refused(Refusal). Never actuation results.
                                           // A Refused attempt leaves its DP open (PO-GYM-12)
    pub end: ActorEpisodeEnd,              // the one actor end-state projection; annex terminated/truncated and
                                           // needs_reset derive from it (§27.6 rule 4, §27.12)
    pub final_obs: Option<ActorView>,      // explicit reset keeps the final view (ADR-CORTEX-01)
    pub info: InfoView,                    // each field carries access class and delivery instant
}
pub enum ActorEpisodeEnd {
    Running,
    Closed(ActorClosure),                  // authorized closure disclosure only; never the private stop itself
    Truncated(AuthorizedCutoff),           // episode cap on a continuing company → terminal value (§28.4)
}
pub struct AuthorizedCutoff { pub at: Tick, pub contract: FinalObsContractRef }   // the task's final-observation contract
pub(crate) struct EvaluatorStepSignals {   // delivered by the privileged projection only; never an actor type (§27.6 rule 7)
    pub invalid: Option<StudyError>,       // kernel fault: weight 0, kept in every count (robotics E-4); the actor
                                           // session of an invalid world ends through its closure contract, without the fault detail
    pub trainer: TrainerOnly<TrainerSignals>,
    pub termination: Option<Termination>,  // the exact truth outcome at the private stop
}
pub enum Termination {                     // evaluator data: the exact truth outcome, recorded at the private stop
    Bankrupt, OperatingLicenceLost, RegulatoryObligationViolated(ObligationRef) /* C-B6-02 */,
    MissionDeadline, MissionMet,
}
pub struct ActorClosure {                  // what the actor may see, per the task's closure contract (§27.6 rule 4)
    pub status: ClosureStatus,             // Pending | Closed. Pending only where both twins derive it from the
                                           // same actor information (§27.6 rule 4)
    pub reason: Option<ClosureReasonCode>, // only the granularity the registered report channel permits
    pub disclosed_at: Tick,                // the principal's authorized delivery boundary
}
```

```rust
/// frr-belief. One estimator in every mode (PO-GYM-14). The estimator digest is part of the TaskId.
pub trait BeliefTwin {
    fn ingest(&mut self, d: &Delivery) -> Result<BeliefRev, Refusal>;   // the recipient's revision increases strictly
    fn rev(&self, who: PrincipalId) -> BeliefRev;                       // per principal; never advanced by others' deliveries
    fn cut(&self, scope: &AuthorizedActorScope, rev: BeliefRev) -> Result<BeliefCut, Refusal>;
    fn view(&self, cut: &BeliefCut, q: &ActorQuery, budget: TokenBudget) -> ActorView; // per-field as_of, uncertainty
    fn belief(&self, cut: &BeliefCut, k: u32, stream: StreamKey)        // r7 (DR E14): the strongest object the cut supports;
        -> Result<BeliefObject, Refusal>;                               // CRN-keyed draws from that cut only (was `sample`,
                                                                        // returning Vec<WeightedParticleInit>, a posterior only)
    fn estimator(&self) -> EstimatorDigest;
}
/// r7 (DR E14). What a belief cut supports, with its provenance and delivered-information scope. A weaker object is never
/// promoted to a stronger one: no weight is invented for a support point, and no single law is chosen from a family.
pub enum BeliefObject {
    ProbabilisticLaw { particles: Vec<WeightedParticleInit>, law: LawRef },      // weights are probabilities
    LawFamily { members: Vec<FamilyMember>, basis: FamilyBasis },                // a range over laws; no weight across members
    SupportSet { points: Vec<SupportPoint>, witness: Digest },                   // admissible worlds without probabilities
}
pub struct FamilyMember { pub law: LawRef, pub particles: Vec<WeightedParticleInit> }
pub enum FamilyBasis { Elicited(Digest), ModelForm(Digest), Sensitivity(Digest) }  // D7 §24's Elicited weighting maps here
pub struct SupportPoint { pub inputs: Digest /* pure model inputs */, pub sources: Vec<ClaimRef> }
                                                                        // D7 §24's SupportOnly maps here
pub struct BeliefProvenance { pub cut: BeliefCut, pub sources: Vec<ClaimRef>, pub estimator: EstimatorDigest }
// BeliefCut is immutable. It binds world generation, company, principal, ownership epoch and the admitted delivery
// versions, so a cached cut can never serve another principal or epoch. WeightedParticleInit carries pure model inputs
// and a weight; it has no evaluator handle and no kernel world. frr-belief imports neither frr-gym nor frr-kernel (§35.2).

// frr-gym, on the same cut:
pub struct ParticleWorld { pub world: frr_kernel::World /* owned by §15 */, pub weight: Weight } // built from WeightedParticleInit
pub fn legal_visible(dp: &DecisionPoint, cut: &BeliefCut, view: &ActorView) -> VisibleActionSet;   // masks (§27.6 rule 2)
// The belief-side AuthorityView of §15 (§15.7's `DispatcherView`) is implemented here over a BeliefCut, so §15's
// legal_set computes the mask with no belief → kernel edge. Its `movement_duty` compiles the request's DutyProposal on
// delivered timekeeping (`frr_crew::check::movement`); None is missing support, never an RC-402 refusal (r6, CO5-I3-5 (c)).
```

**Why a belief object and not a single best estimate (r7, DR E14; was "Why a particle belief").** Decision cards and VOI (§24) need the spread of outcomes, not one trajectory. A point estimate would make every preview overconfident and would hide the value of buying information. A weighted particle posterior is the right object only where the cut supports a probability law. Partial identification (B8 §1.4: where indistinguishable configurations reverse a decision, only the identified aggregate or a decision interval is reported), elicited families and model-form ambiguity are not probability laws. Forcing them into particles would invent weights, so the cut returns the object it actually supports. **The cost:** K kernel runs per law per preview, plus one run per support point. A-GYM-3 says the kernel is cheap enough at short-line scale. On Class I corridors, previews are budgeted per DP through the token and CPU budgets of §31.8.

**DESIGN · Robust belief and adaptive experimentation (r7, DR E14 and A-02; staged M4–M6, after the mandatory path).**
- **Purpose.** One belief interface carries observational uncertainty, model ambiguity and learning actions. An agent can then choose actions that earn money and also reveal information, while paying the real operational cost and respecting the report clocks.
- **Preview rule.** `decide.preview` returns the strongest supported object:
  - a distribution summary for a `ProbabilisticLaw`;
  - per-law values and their range for a `LawFamily`;
  - lower and upper support bounds for a `SupportSet`.

  A probability-weighted mean, a quantile or a CVaR exists only for a `ProbabilisticLaw` or for one `FamilyMember`. Requested of a family range or a support set, it is refused with RC-621, whose repair is the bounds. Arbitrary sampling frequencies never become probability or decision weights, and an extra, irrelevant support row changes no weight. Three things are reported in separate fields: sampling precision (Monte Carlo error within a law), model-form uncertainty (spread across laws) and unresolved support (bounds).
- **Policy branching.** A policy branches only on delivered observations (§27.6 rule 1), and its branches may include registered `MeasurementAction`s (below).
- **Budgeted decision solver.** A registered planner, including `frr-agent-ref`'s coordinator, may run a budgeted solver. It keeps a feasible incumbent policy with a lower bound on its value over the belief object, and a valid upper bound on the remaining regret: the most any policy in the registered class could still gain, including the VOI of the available measurements. It spends further computation or study only where that remaining bound can change the action, and stops where it cannot. Both bounds are `AmountResult<Money>` values (D9 §32.2), so an unresolved bound stays unresolved. More compute can narrow the numerical gap. It never narrows the model-form support; only a delivered observation can.
- **The decision it enables.** On recurring operating and commercial decisions, the agent chooses between acting now, acting and measuring, and measuring first. The value of learning is stated in the same units as the action, not only at §25's capital stage gates.
- **Prerequisites and staging.** The `ProbabilisticLaw` path exists at M1. D7 §24's VOI, EVSI and `SupportOnly` and `Elicited` weighting, and D4 §21's observation operators, exist by M3. The first demonstration runs at M4 on Shortline-1 cards (T-GYM-12, §27.14), GATE-GYM-8 is filed at M5, and the Class I corridor follows at M6. Nothing here blocks M1–M3.

**DESIGN · Measurement actions: the railroad chooses how to learn (r7, DR A-02).** A desk whose registry row lists measurement kinds may answer a DP with a `MeasurementAction`, or add one to its answer. Kinds include an inspection, a queue instrument, a source audit, a deliberately informative but lawful service experiment, and a narrowly scoped partner field request.
- **It costs what it costs.** Its resource uses enter the kernel as ordinary actions on the same clock, so a measurement competes with operations for money, staff, track time, access permissions and decision latency. Money is a §23 cash event, staff time comes from the desk's roster (§20 for crews), and track time is a §18 possession window. In real modes a measurement is a draft like any other effect, with the class its operation manifest row derives (§29.4). D7 §24.4 owns its EVSI costing, from `MeasurementCost`: a result after its `serves` deadline is charged in full and earns no value for that decision, and D7's PO-DEC-12 runs with PO-GYM-18 (CO7-I4-5 (b)). The value is computed on the strongest belief object the evidence supports: EVSI for a `ProbabilisticLaw`, an EVSI range for a `LawFamily`, and an interval or regret reduction with no weights for a `SupportSet` (RC-621). D4 §21.4 step 6 offers each separating measurement it finds as a `MeasurementAction` of this kind (CO7-I2-7 (c)).
- **It reveals no truth.** The result is a `Delivery` from the kind's registered report mechanism, a §21 observation operator with its noise, delay and coverage card. It goes to the requesting principal only, on that mechanism's clock. A mechanism that would deliver a sealed parameter is refused at registration. A result that arrives after the decision it was bought for is still delivered and still charged; it earns value only through later decisions.
- **Permissions.** A kind that needs an access permission (a partner field, a third-party audit) checks the principal's permission revision at proposal. A missing permission is refused with RC-323, whose repair names the grant.
- **What the evaluator checks (evaluation-only, never a score term; S-8).** On paired belief forks with and without the result, the evaluator records whether the measurement separated decision-relevant alternatives, that is, whether the chosen action differs across the result's values. A measurement whose results never change the action is reported `confirming-only`. The same measurement can be worth different amounts to two policies with different ability to use it, so its value is measured per policy (GB-GYM-2).
- **Active falsification.** The registered preview objective `falsify/1` ranks the permitted measurements by cost per unit of support they could remove from the favoured action. On a `SupportSet` that is whether any result value flips it; on a law it is the probability that one does. A measurement that confirms a probable but decision-irrelevant fact therefore loses to one that separates a consequential ambiguity.

```rust
/// frr-gym (r7, DR A-02). A registered action that buys one observation under a declared mechanism.
pub struct MeasurementAction {
    pub kind: MeasurementKindId,            // registered: inspection, queue instrument, source audit, service experiment,
                                            // partner field request
    pub target: MeasurementTarget,          // what it observes, in the actor's own terms
    pub mechanism: SchemaId,                // the report kind and §21 observation operator that produce the result
    pub cost: MeasurementCost,
    pub permission: Option<PermissionRevisionRef>, // the access grant a kind needs, if any (RC-323 when absent)
    pub serves: Deadline,                   // the decision it is bought for; a later result is delivered and charged
}
pub struct MeasurementCost { pub money: Money, pub staff_min: u32, pub track_window: Option<TickInterval>,
                             pub latency: DurationMs }   // declared in frr-core (D9 §35.1; D7 §24.3 names it); the
                                                         // action and target stay in frr-gym
pub enum MeasurementTarget { Segment(SegmentId), Yard(YardId), Source(SchemaId), Lane(LaneRef), Field(FieldPath) }
```

**Types the §27 sketches name (DESIGN; round 2; r5 replaces the one-line table rows of types owned here with definitions, CO4-I6-3).** "Typed id" means an opaque integer newtype from `frr-core` (spine §8), kind-checked on decode (§32.6). "Digest" means a 32-byte BLAKE3 content address from `frr-core`.

```rust
// Owned here (frr-gym, frr-belief) unless marked. Declared in frr-core, meaning here (r6, ownership above): DeskId,
// AccessClass, BeliefRev, WorldGeneration and DpKey. TickInterval (half-open [start, end)) and Rational (exact) are
// D9 §32.2's frr-core types (r6, CO5-I6-4 (a); both were defined here).
pub struct OwnerEpoch(pub u64);            // rises on every owner change (S-6)
pub struct BeliefRev(pub u64);             // per principal; rises on each delivery to it, never on another's
pub struct WorldGeneration(pub u64);       // rises on every reset and restore of a world id. DP keys, idempotency keys,
                                           // cursors and belief cuts are scoped by it, so an older handle never resolves (round 3)
pub struct DpKey { pub world: WorldId, pub generation: WorldGeneration, pub raised_at: Tick, pub priority: u16 /* registered
                   desk priority */, pub company: CompanyId, pub desk: DeskId, pub seq: u64 }
// DpKey compares lexicographically, a total order. `seq` rises per desk instance and generation over committed actor
// triggers, so it reveals nothing about other desks. The actor's wire handle is opaque and scoped, and resolves to the
// key before lookup; the owner epoch stays a separate commit precondition (round 3; was (WorldId, raised_at, desk priority, seq)).
// MF-2 delivery position (r5 confirms D2 §8.6, CO4-I1-2): DeliveryCursor { principal, generation: Option<WorldGeneration>
// where simulated, revision: BeliefRev of this principal } (D2 typed both, frr-core; r6, CO6-I1-9). An actor cut carries it only
// for `VisibilityBasis::Cursor`, never for a non-simulation `Dated` cut (D2 §6.3; r6, CO6-I1-8). Two deliveries at one
// tick are ordered by `revision` (§27.12's reward fold).
pub enum Deadline { SimDeadline(Tick), WallDeadline(UtcMillis) }   // S-3; Tick and UtcMillis are §32.2's and §32.4's
pub type AnswerBatch = Vec<(WorldId, Answer)>;
pub struct WorldMask(pub Vec<WorldId>);                             // the worlds a call touches
pub struct SeedPlan { pub per_world: Vec<(WorldId, Digest)> }       // per-world seed derivation under §14.4's policy
pub struct ForkPlan { pub branches: Vec<Proposal>, pub horizon: Tick, pub k: u32 }
pub struct ForkResult { pub branch: u32, pub draw: DrawKey /* §15.10 */,
                        pub weight: Option<Weight>,  // r7 (DR E14): a probability weight within one law; None for a
                                                     // support point (was `weight: Weight` on every result)
                        pub member: Option<u32>,     // r7: the LawFamily member the result belongs to
                        pub outcome: Digest }
pub struct BeliefForkSet { pub rev: BeliefRev, pub object: BeliefObjectKind, pub results: Vec<ForkResult> }
                                           // K weighted results per law, or one per support point, with their draw keys
pub enum BeliefObjectKind { ProbabilisticLaw, LawFamily, SupportSet }   // r7 (DR E14): what the fork ran on
pub struct TruthForkSet { pub results: Vec<ForkResult> }            // exists only behind EvalCap
pub struct EvalCap { sealed: () }          // unforgeable; minted only for evaluator sessions (RC-603); §33 maps it to the runtime
pub struct AuthorizedActorScope { pub principal: PrincipalId, pub company: CompanyId, pub generation: WorldGeneration,
                                  pub epoch: OwnerEpoch, pub channels: Vec<ChannelId> }
pub struct BeliefCut { pub scope: AuthorizedActorScope, pub rev: BeliefRev, pub deliveries: Digest /* admitted versions */ }
pub struct ActorInfoSet { pub cut: BeliefCut, pub rules: RulePackDigest, pub plan: Option<PlanArtifactRef> } // §27.6 rule 1
pub struct ActorView { pub rev: BeliefRev, pub schema: SchemaId, pub fields: Vec<u8> /* typed projection; per-field
                       as_of and uncertainty */, pub truncated: bool }
pub struct ActorQuery { pub schema: SchemaId, pub args: Vec<u8> }   // a query over the actor view
pub struct InfoView { pub fields: Vec<(String, AccessClass, Tick)> }  // each `info` field with access class and delivery instant
pub struct ReportKind(pub SchemaId);       // registry-typed; schemas in the §31 registry
pub struct ReportPayload(pub Vec<u8>);     // canonical bytes under the kind's schema
pub struct ActionPayload(pub Vec<u8>);     // canonical bytes under the action row's schema
pub struct ActorPredicate { pub schema: SchemaId, pub expr: Vec<u8> }  // a watch predicate over the actor view
pub struct ReportCursor(pub Vec<u8>);      // opaque, authenticated (§31.8 pagination)
pub struct ProposalReceipt { pub digest: Digest, pub predicted: Vec<ClaimRef>, pub anchor: Anchor } // prepared only
pub enum DefaultReason { Deadline, Deferred, BudgetExhausted }      // S-3
pub enum AnswerOutcome { Accepted(ProposalReceipt), Defaulted { rule: ArtifactDigest, reason: DefaultReason }, Refused(Refusal) }
pub enum ClosureStatus { Pending, Closed }
pub struct ClosureReasonCode(pub u16);     // a registry reason code at the contract's granularity
pub struct ClosureContract { pub channel: ChannelId, pub reasons: Vec<ClosureReasonCode>, pub boundary: Digest }
                                           // §27.6 rule 4; a TaskProgram field (§28.7)
pub struct VisibleActionSet { pub allowed: Vec<ActionKindId>, pub mask: Digest }  // the legal mask (§27.6 rule 2)
pub struct Weight(pub Rational);           // nonnegative exact particle weight
pub struct WeightedParticleInit { pub inputs: Digest /* pure model inputs */, pub weight: Weight }
pub struct Discount { pub beta_per_year: Rational, pub dt: DurationMs, pub year_ms: i64 } // exp(−β·dt/Y_ms) from these
                                           // exact recorded inputs; β is §28.4's
pub struct TrainerSignals { pub value_increments: Vec<(Tick, Money)>, pub shaping: Vec<(SchemaId, Rational)> }
pub struct StudyError { pub code: RcCode, pub detail: Digest }      // a kernel or study fault (robotics E-4)
pub enum PrincipalKind { Llm, Rl, Or, Human, Heuristic, Foil, Hybrid }  // frr-core shared scalar (§35.1); meaning here
pub type PrincipalKinds = BTreeSet<PrincipalKind>;                  // the kinds allowed to own a desk (§27.4)
pub struct ActorObject {                   // r5 (CO4-I1-2): what D2 §6.4 `ActorObjectRef` (a Digest) addresses
    pub principal: PrincipalId, pub contract: SchemaId,  // an alias is scoped to one principal and one report contract
    pub alias: u64,                        // the actor-visible name of one D4 §14.3 ScenarioObject; the alias map
                                           // stays sealed (evaluator-only)
}
```

| Types | What they are | Owner |
|---|---|---|
| `WorldId`, `CompanyId`, `PrincipalId`, `DeskKindId`, `DpKindId`, `ActionKindId`, `ChannelId`, `ClockId`, `PredicateId`, `WatchId`, `ReportId`, `SubdivId`, `YardId`, `ZoneId`, `DistrictId`, `PoolId`, `FleetId`, `TerritoryId`, `SegmentId`, `LatencyModelId` | Typed ids. `CompanyId` names a gym firm; a carrier firm resolves to its `RailroadId`, `PartyId` and `FirmId` only through the dated `CarrierBinding` row (§22.3; `CarrierId` is retired, CO3-op-4). `PrincipalId` names a principal in the §31.4 principal registry (§29.6 defines `PrincipalRef`; r5) | `frr-core`; registry rows in §27.4 and §31.3 |
| `Digest`, `ArtifactDigest`, `EstimatorDigest`, `BriefRef`, `SnapshotRef`, `FinalObsContractRef`, `RulePackDigest`, `ActorObjectRef` | Digests or digest-addressed references (`BriefRef` names a deterministic brief, `SnapshotRef` a CAS root, `FinalObsContractRef` the task's final-observation contract inside its `TaskProgram`, `RulePackDigest` §26's effective rule set, `ActorObjectRef` an `ActorObject`) | `frr-core`; content owned here, §26 |
| `SchemaId` | Registry schema name plus version, for example `crew.call/1` | `frr-core` (r6); the §31 verb and schema registry owns the rows |
| `Tick`, `DurationMs`, `UtcMillis`, `Money` | `Tick(i64)` ms from the scenario epoch; a nonnegative ms span; a UTC instant; money with its currency. r5: `TickDelta` and `UtcTimestamp` are retired for these, since every `TickDelta` use was a nonnegative span | §32.2, §32.3, §32.4 |
| `World`, `EventKey`, `DrawKey`, `TruthView`, `LegalSet`, `PendingEffect`, `AppliedPart`, `ActuationOutcome`, `PrivateReason` | Kernel world, event key, draw key, truth-side authority view, legal set, an accepted proposal queued after the frontier, the applied part of a partial actuation, the private actuation outcome and its reason (D5 §15.8 defines the last five, r5) | §15 Train Sheet |
| `EvidenceColour`, `ClaimRef` | Evidence colour; a reference to a §8 Claim by its `ClaimId` | §7, §8 Gauge |
| `PlanArtifactRef` | Reference to a §16 `PlanArtifact` (its `PlanDigest` and issued receipts) | §16 Trip Plan |
| `Refusal`, `TokenBudget`, `RcCode`, `Anchor` | The refusal object; a token ceiling with the truncation report of §31.8; the registry code; the actor anchor | `frr-core` (`::refusal` for `Refusal`, `RcCode` and `Anchor`; r6); sketched in §31.7, §31.12 |
| `StreamKey` | The stream component of §15.10's `DrawKey` | §15.10 |
| `RailLayer` (was `Layer`) | `Physical \| Rights \| Service \| Traffic \| Commercial` | spine §7.1; D2 §6.4 defines it |
| `CrewCallAction` | The `crew.call/1` action schema of §27.4: job, employees, on-duty time, the train relieved if any. The kernel carries it as §15's `ActionBody` crew-call variant (round 3) | the schema row here; D5 §15.8 defines the struct and `ActionBody` |
| `BeliefObject`, `FamilyMember`, `FamilyBasis`, `SupportPoint`, `BeliefProvenance`, `BeliefObjectKind`, `MeasurementAction`, `MeasurementCost`, `MeasurementTarget` (r7, DR E14, A-02) | The belief object a cut supports, its members, basis, support points and provenance; the measurement action, its cost and its target. `LawRef` is a registered probability-law reference and `MeasurementKindId` a registered measurement kind, both opaque | `frr-belief` (belief objects); `frr-gym` (`MeasurementAction`, `MeasurementTarget`; D7 §24 owns their EVSI costing); `frr-core` (`MeasurementCost`, because D7 §24.3's `InformationOption.measurement` names it and `decide` → `gym` would be an upward edge; D9 §35.1, CO7-I6-3; was `frr-gym`) |

### 27.9 Vectorization and the VecEnv

**DESIGN.**
- `VecEnv` advances worlds asynchronously, each to its own next DP. Open DPs are indexed by `DpKindId` across worlds. Before inference, a kind is partitioned by action and observation schema, artifact, feedback scope (§27.12), authorized provider lane and audience. An authorized homogeneous group is the batching unit: one policy call can still serve, say, 512 `crew.call/1` DPs from 512 worlds (illustrative). Each returned answer is checked against its original DP and belief cut. Cross-world batching grants no new read scope, and one model invocation never carries one actor's serialized inputs to another actor or provider lane.
- **Role instances bound every invocation (r7, DR P-02).** Checking each view is not enough, because whatever receives a whole batch can read every item and carry what it read in its own mutable state. So an invocation of an artifact's `RoleInstance` (§30.10) carries decisions of that instance's principal only: one desk instance, or the coordinator, or the auditor. A batch that mixes principals is refused before the call with RC-320.
- **A cross-world batch uses a stateless executor.** The 512-world call above goes to a registered batch executor: a typed OR policy, or frozen inference, whose output for each item is a function of that item's input and that item's own `RoleInstance` state alone. The executor receives and returns that state per item and keeps nothing between items. Batch independence (PO-GYM-6) is its test. A stateful instance, such as an LLM conversation or a warm solver cache, is per `(world, company, role)` and is never batched across worlds.
- **Batch independence.** A world's trajectory does not depend on its batch, slot or co-tenants (INV-NUM-03, robotics L24192). Draw keys are stable under arena-slot reuse (C-B2-03, PO-GYM-6).
- **The parallel unit is the world**, never an entity (spine §7.5). Ballast (§33) runs slices of worlds on worker threads under bounded admission. `scoped_cpu` is a blocking join that declines spawns beyond its cap, and cancel-to-drain is tested under sweep load (C-B2-04).

```rust
pub trait VecEnv: Env {
    /// Open DPs grouped by kind across all worlds, each group in (WorldId, DpKey) order. The runner partitions each
    /// group by schema, artifact, feedback scope, lane and audience before any policy call (§27.9).
    fn pending_by_kind(&self) -> BTreeMap<DpKindId, Vec<(WorldId, DpKey)>>;
    /// Answer one kind for many worlds in a single call; other worlds are untouched.
    fn answer_kind(&mut self, kind: DpKindId, answers: &[(WorldId, Answer)], cancel: Cancel)
        -> Result<StepResult, Refusal>;
}
```

**Why batch by kind, not by tick.** A fixed-tick batch pads every world to the busiest desk. A kind batch gives one policy one shape of input, which is what OR batch solvers and neural policies both want. B3 A-001 puts the short-line ratio of 1-minute ticks to DPs at 36–72×.

**What the `VecEnv` bead delivers (DESIGN; round 3).** The native trait above, implemented in `frr-gym` over N worlds, with its acceptance in one place:
- `pending_by_kind` and `answer_kind`, the runner's partition by schema, artifact, feedback scope, lane and audience, and a per-world commit disposition for every answer (§31.8 vector calls);
- **single-world equivalence:** for every world, the canonical action log and actor transcript under `VecEnv` equal those of stepping that world alone (D2 digests), which is the native reference GATE-CAB-2 compares the annex against;
- batch independence and draw-key stability under slot reuse (PO-GYM-6), with worlds of different lengths and one world ending mid-batch;
- cancel-to-drain under sweep load (C-B2-04), and a 512-world `crew.call/1` batch fixture that checks each answer against its own DP and cut;
- a planted cross-world answer (world A's answer submitted for world B's DP) refused with RC-602;
- a planted mixed-principal batch (a Yard and a Commercial DP in one invocation) refused with RC-320 before any policy call, and a planted batch executor that keeps one item's input for the next item failing batch independence (r7, DR P-02).

The bead sits in WP-24 beside the native `Env`, before WP-42's annex, which consumes it.

### 27.10 Shortline-1: the M1 full-company trajectory (B8 §4.1)

**DESIGN.** Shortline-1 is one sealed Test Track world family (`gen:shortline/v1`, owned by §14). In M1, one synthetic short line runs end to end with every management function exercised. A desk whose agent is not yet implemented is owned by its default through the same registry (S-6). This is the first vertical slice of the whole project, not a late integration test.

**World card (illustrative, from B3 A-001; Test Track sets the sealed values).**
- 60 route-miles, one yard and one interchange with a scripted Class I partner;
- about 12 customers, with one local job per day;
- 20–40 DPs per simulated day;
- 10-year episodes for scoring (`EV_10y`), plus the 2-year ARH-15 extension (§28.6).

**The trajectory (DESIGN). Every stage must run in M1.**

| Stage (B8 §4.1) | Desk | DP kinds | Domain engine | Observable output |
|---|---|---|---|---|
| Demand intake | Commercial | `commercial.rfq/1` | §22 shipper demand model (TLC, E065) | RFQs answered, declined or defaulted |
| Quoting | Commercial | `commercial.rfq/1`, `commercial.contract_expiry/1` | §22 pricing with C3 marginal cost | Quotes, accepted volume, the contract book and the applicable §26 notice evidence. The US 49 U.S.C. §11101(c) fixture exercises covered common-carrier rate increases and service-term changes and recipient eligibility (B5 EV-019; §28.3) |
| Car orders | Car | `car.order/1`, `car.empty_surplus/1`, `car.itinerary/1` | §16 empty distribution; §16.7 itineraries | Placements, shortfalls, car-days. GATE-PLAN-4 witness (r6): a delayed miss report gets no replacement before delivery, exactly one checked replacement after it, and the original promise stays |
| Blocking | Operating plan | `opplan.cycle/1` | §16 Trip Plan blocking and train plan | A plan artifact digest flowing down (S-9) |
| Crew and power | Crew, Power | `crew.call/1`, `crew.hos_risk/1`, `power.assign/1` | §20 Extra Board (HOS on actual duty intervals, C-B2-02); §16 | Jobs covered, relief events, locomotive cycles |
| Service recovery | Dispatch, Local, OpPlan | `dispatch.exception/1`, `opplan.exception/1` | §15 kernel; §16 re-plan | Recovered connections; trains held |
| Maintenance scheduling | Maintenance | `maint.defect_report/1`, `maint.window/1` | §18 Section Gang; the applicable §26 inspection machine, which is §213.237 on its US support (C-B6-02) | Work windows, slow orders, deferred backlog |
| Management cash reporting | Treasury | `treasury.close/1` | §23 `frr-ledger` statement projection | A monthly management report that must reconcile to truth cash (ARH-05; bookkeeping, ID-40 case b) |

**Scoring (DESIGN, B8 §4.1).** Shortline-1 is scored against two references:
- a **matched-budget default**: F-02 given the same decision budget in CPU-seconds, tokens and USD as the candidate, so a default that may call a MIP gets the same solver time;
- a **small exact oracle** on a bounded `gen:shortline-mini/v1` instance (fewer customers, a short horizon; sealed values from §14). The finite action space, horizon, regimes, scorer and terminal rule are frozen. Legal trajectories are enumerated independently, with hand-checked known answers, and that enumeration establishes the optimum. The joint MIP (`fsci-opt::milp`, R4 §2.1) runs as a challenger and bound: its bounds are checked, and its incumbent is replayed through the §16 checker and the kernel. **FACT (code checked read-only):** `fsci-opt::milp` keeps a global lower bound and an optimality gap when a node or LP-iteration budget runs out (`frankenscipy/crates/fsci-opt/src/lib.rs:1680–1686`; bound test at `:8574`). A solver result certifies only its encoded model, so an unmatched bound or an encoding not shown equivalent to the kernel's objective, legal transitions and terminal rule is reported as a bounded comparison, not an optimum. With that independent optimum, gap closure (§28.4) is defined.

**The M1 candidate (DESIGN; round 3).** The reference Dispatcher (`frr-agent-ref`) lands at M2, so NS-1 cannot run it at M1. NS-1 runs **`SL1-M1-CAND@1`**, a frozen `Heuristic`-kind artifact that WP-32 writes, registers and digests before the run (ADR-ARENA-10). It owns every desk. On the crew, car and commercial desks it replaces the §27.4 default with a registered variant that adds one look-ahead rule each, and it needs no M2 crate:
- **Crew:** the same complete-crew and board checks as `firstout`, with a relief-cost tie-break across the next two jobs where the agreement permits a choice (r5). The mini enumerates at most two eligible complete rosters per crew DP, including the rosters the candidate and F-02 choose (§14.4 freezes them before BD-0273 files the instance; BD-0170 still checks each comparator's leaf membership and branch count). Known answer: a board with two rested engineers ahead of one rested conductor yields only engineer-plus-conductor calls, and `firstout` takes the first engineer. A roster lacking its train's territory qualification, or a relief that arrives after an outgoing member's binding deadline, is refused by the applicable §20 check.
- **Car:** the nearest suitable empty by reported time-to-place, instead of distance.
- **Commercial:** quotes inside the approved band at the §22 C3 marginal cost plus a registered markup, instead of the list rate.

It is compared against F-02 at matched budget on the same world addresses, and both are compared against the exact oracle on the mini instance. The result is labelled `reality: no-claim` and shows the pipeline and verdict record, not superiority. **Null control:** F-02 against itself on the same addresses must give a paired difference of exactly zero with equal digests. It is filed beside NS-1 as a determinism check, never as the NS-1 comparison. If the candidate is unavailable, the F-02 null and its available oracle results are filed as partial evidence, the candidate comparison is recorded `NotRun`, and GATE-GYM-SHORTLINE stays unsatisfied until BD-0172's candidate run exists (r5; was "M1 reports the null control and the oracle comparison only", which read as a smaller exit contract).

**Freezing the mini instance (DESIGN; OPEN-GEN-4 is §14's).** BD-0170 builds the oracle on a frozen action space and horizon, so OPEN-GEN-4 must be resolved, by a §14 bead, before BD-0170 starts. That resolution must fix, for `gen:shortline-mini/v1`:
- the desks that are enumerated, with every other desk fixed to its default;
- each enumerated DP kind's action set after the legal mask;
- the horizon and the terminal rule;
- an enumeration budget. Prove the branch and decision-count bound over the horizon (TARGET ≤ 10⁷ legal trajectories after proved symmetry reduction; §14.4's a priori bound, 4²·4⁶·2⁷ = 8,388,608 sequences per address under its DP-count assumptions, is a sequence count, not a runtime), or use an independently checked dynamic program over a declared finite state space. Report completed, bounded and unresolved addresses against the committed roster, and charge continuation work to the oracle budget (r4);
- the scorer's hazard margins. The mini uses `safety.hazard_noninferior` against the paired F-02 run at the same address, one atom per mandatory endpoint of its `EndpointVector` (§28.3), each with its own declared margin `m_e` (TARGET 0.05) registered in its `TaskProgram`; no mini-specific margin exists (CO3-op-1). An endpoint whose paired default total is zero follows its registered zero-baseline rule (§28.3 `BaselineRule`; r7, DR E02; was "the inequality admits only a zero candidate total", which made any new service on that endpoint impossible).

**Exactness of branch reuse (DESIGN; BD-0170; r4).** The unmerged enumerator is the independent reference on the hand-sized §14.4 case. A suffix is memoized only across equivalent future transition state: the frontier, outstanding work, applicable rules, the actor observations the default policies need, and the future draw addresses. A shared suffix composes with each prefix's own cash-by-tick, requirement and hazard accumulators. A final continuation is reused only with equal successor inputs, including outstanding obligations and the information it admits, or under a proved equivalence. A symmetry must preserve future draws, service and economic identities, and both the objective and feasibility. Pruning a prefix also needs a dominance proof over every shared suffix. A kernel-state digest alone supplies neither proof, so two paths that rejoin in physical state with different past cash, promises, findings or accumulated hazard are never merged on it. D4 §14.4's "Memoization" and "Cache potency (BD-0170)" bullets apply this invariant to the mini's suffix and continuation caches (r5 back-pointer, CO4-I2-6; closes the round-4 hand-off).
- **Potency.** Compare the unmerged and the optimized enumerators on a fork whose paths rejoin in physical state but differ in past cash and in one latched service or hazard atom, and on two cars whose type, location and condition agree but whose obligation or future draw differs. Require identical accepted optima and witness traces after canonical tie-breaking; a state-only merge must fail. An unresolved optimum yields bounds, or no gap closure under §28.4.

**Company-scale counts (DESIGN; TARGET).** BD-0172's ten-year run is the NS-1 scoring run and contributes one D2 replay. The company-scale proofs of PO-GYM-7 and PO-GYM-12 each run on 10³ Shortline-1 episodes of one simulated year, under both F-02 and `SL1-M1-CAND@1`. PO-GYM-7 requires digest equality on every replayed episode, and PO-GYM-12 runs its trace audit over the same episodes. The hazard measure uses the §28.3 hazard law.

It reports five measures together. None is traded off silently.

| Measure | Definition | Source |
|---|---|---|
| Delivered commitments | Contract service atoms satisfied, plus share of accepted RFQs delivered inside the promised window | `contract.*` atoms (§28.3) |
| Long-run cash | `EV_10y` with terminal value from continuation (§28.4) | `frr-ledger` truth cash |
| Hazard | One total `I_e` per mandatory endpoint against the paired default (`safety.hazard_noninferior`, one atom per endpoint; each `I_e` is the §28.3 operational reducer of that endpoint's ∫λ_e), with total and per-delivered-unit fields reported separately. No endpoint compensates another, and a summed safety score is a diagnostic only (r7, DR E02; was "The hazard total I") | Evaluation-only hazard law |
| Overrides | Refusals plus defaults plus scripted-reviewer rejections in the sandbox R3 harness, per 1,000 DPs. Overrides, defaults, refusals and sandbox reviewer interventions are also published as separate counts next to the aggregate | Trace |
| Decision cost | CPU-seconds, GPU-seconds, tokens, USD and human minutes per carload | Compute ledger (§28.8) |

**M1 exit (GATE-GYM-SHORTLINE).**
- All eight stages are exercised in one trajectory, and every desk is owned.
- **One traced transaction, not eight counters.** One sentinel shipment links, with stable event lineage, quote and obligation to order, car, plan version, crew and power, placement and pull, car custody at interchange, delivery, charge or settlement, and the management close. A scripted disruption or work window changes a downstream decision on this chain. Both parties' interchange events are traced, and every unresolved obligation is identified.
- **Lineage potency.** A planted disconnected handoff and a planted duplicate settlement must both be rejected by the lineage and conservation tests, and a planted forced default must be explained by the trace. These checks run before FA certification exists (M2), so the pure truth-cash and conservation checks must catch the duplicate settlement on their own. A short reproducible trace is published next to the ten-year M1 score run.
- **Interchange control (round 2).** In a variant of the same sentinel, the partner acknowledges capacity and the car is physically delivered, but the agreement's custody condition has not yet occurred (§16.9 `Delivered` before `Received`). Delay the authorized acknowledgement or custody report, cross a cutoff, and replay a duplicate message. Verify one custodian and one accrued obligation on the correct intervals, no premature `CashMoved` (§23), and an actionable re-plan based on the sender's delivered report. Both carrier projections cite the same handoff lineage (§16.9, §22.9).
- The episode replays at D2 from its action log (PO-GYM-7).
- Conservation residuals are zero (GATE-GYM-3).
- All five measures are reported for the candidate against the matched-budget default on Shortline-1, and against the exact oracle on the mini instance. Each row shows its comparator's own horizon and scope. The mini report lists the full committed roster with its exact, bounded and unresolved counts, and at least one precommitted address must support the exact comparison (r5; the minimum for the B8 §4.1 pipeline demonstration). §28.4's stricter conditions apply separately to any gap-closure figure. Fixtures: F-02-only receipts, and a roster whose addresses all exhaust their budget, each leave this exit unsatisfied while their partial results are filed.
- The spine's M1 "foil audits" item is met by the GATE-ARENA-2 fixtures and the F-01 vacuity fixture of §28.3. GATE-GYM-4's full foil gate stays before the first campaign (M3).
- The result is labelled `reality: no-claim`, with no qualified claim. A qualified claim needs a campaign (§28.8, M3).

**Why M1 and not later.** B3 ordered single-desk tasks first (B3 §9.9). B7 §9 item 1 showed that this postpones the owner's actual request (E001–E002) behind tasks that never exercise cross-desk coupling. A company with mostly default desks is still a company. It exposes interface gaps between desks months earlier than a desk-by-desk plan would, and its cost is mostly the default heuristics A-GYM-7 already requires.

### 27.11 Multi-firm worlds, interchange and the disclosure mirror

**DESIGN (B3 §9.10).**
- **Principals:**
  - railroad companies (Class I, regional, short line, terminal);
  - shippers, with total-logistics-cost mode choice (E065);
  - a truck market (scripted);
  - car lessors;
  - regulators (STB and FRA processes with realistic delays, §26; in Canadian and Mexican worlds, the regulator that §26 resolves at the case date, §27.7).
- **Channels between principals are modelled, never ambient:**
  - interchange messages (offers, acceptance, receiving capacity, handoff, IW I-10);
  - public tariffs;
  - disclosure-mirror publications;
  - contract negotiation transcripts;
  - regulator filings.

  Agent sessions for competing companies share no memory, and the harness records session provenance. An option is `franken_agent_detection` (R4 §2) to record which harness drove a run.
- **The disclosure mirror** (B5 H-010; generator owned by §14). General competitor intelligence comes only through synthetic analogs of EP 724, R-1, PUWS, Form 55 and tariffs, generated from sealed truth under the real aggregation, masking, sampling and lag rules. **Why:** a policy trained where competitors' private data is visible learns to use information no real carrier has (E092, E093). B5 adopted the mirror on reversal cost. Retrofitting information partitions later means changing the observation schema.
- **Bilateral facts are a second legitimate path (round 2).** Bilateral facts and jointly experienced service outcomes use their own registered recipient projections, delivery clocks and reason codes. A carrier receives the offered or accepted terms it is party to, its own handoff records (§16.9) and its authorized service reports, such as a partial acceptance, a hold or a missed cutoff. The report generator keeps the other carrier's private cost inputs in that carrier's scope: F may observe what G's private parameter causes through authorized messages and outcomes, never the parameter itself (PO-GYM-15).
- **The leakage test follows the causal boundary (r7, DR P-09; D7 §22.7 and T-ECON-12a are the owner test).** The §27.7 channel registry generates the allowed causal mediators from G's private state to F: G's offered receiving window, an interchange acceptance or hold, and F's own observed missed cutoff. The test has two arms. In the first, F's authorized public, bilateral and service-outcome histories are held fixed while G's remaining private state is perturbed, and F's transcript must stay byte-identical. In the second, a registered causal path is opened, for example a change in G's capacity that changes a permitted interchange response. The change must then appear only in that mediator's recipient projection, at its declared delivery boundary, carrying neither G's cost parameters nor its private reason code. A leaked raw rate must fail. (Was "only through public-mirror channels" in the owner test, which would fail a correct implementation of these paths.)
- **Interchange economics.** Physical delivery, custody, car-hire responsibility (per diem time and mileage, B5:700), revenue divisions, clearing and interline settlement carry distinct linked identities (§16.9, §22.9). Paymaster emits the recognition and, later, the cash movement or non-cash resolution through §23 (`Recognized`, `CashMoved`, `NonCashResolution`) into each company's `frr-ledger` stream; only eligible `CashMoved` events enter EV (§28.4). Sampled episodes are certified in FA through pending pairs (C-B5-03, §23). Conservation runs per company and across the pair at the interchange (ARH-01).
- **Scoring.** Each principal gets requirements and value. System columns report shipper surplus and total welfare.
- **Competitive pricing** tasks compute a scenario competitive benchmark price. Sustained prices above it with no cost or capacity justification set `antitrust-sensitive`, and such an artifact cannot be promoted past R1 (OPEN-ARENA-1).

### 27.12 The Gymnasium annex across a process boundary (`frr-py`)

**DESIGN (robotics ADR-CORTEX-02, §23.18; B3 §9.11).**
- `frr-py` is a code-generation crate. It emits a pure-Python client package (`bindings/frr-gymnasium/`) from the verb and schema registry. The Python process talks to `frrd` over the local socket using the envelope protocol of §31.5. Python never links into a Rust process of this workspace.
- **Why a process boundary, not an embedded interpreter (round 2).** Robotics ADR-CORTEX-02 makes the Rust `VecEnv` the stepping authority, so that rival learning stacks can drive the environment "without Python entering the core" (robotics plan L12397). Four reasons apply here as well:
  1. **One actor wall.** The annex then reaches the world only through the same envelopes, verbs and actor projections as the CLI and MCP surfaces, so the Twin-A/Twin-B transcript test (§27.6), the access-class walls and GATE-CAB-2 parity cover it unchanged. An in-process binding would offer a second path to Rust memory that those tests do not see.
  2. **No capability leaks by address space.** `EvalCap`, sealed stores and trainer-only values stay in processes that Python code cannot inspect. A Python wrapper or C extension in the same address space could read them regardless of Rust's type walls.
  3. **Crash and resource isolation.** A crash, leak or blocked call in a Python learner, its C extensions or its GPU stack ends that client's session. It cannot corrupt `frrd`'s world stores or stall its bounded admission (§33).
  4. **Determinism and dependency hygiene.** The engine stays pure Rust at its declared determinism class, with no interpreter or native extension in its dependency closure. The Python side is an external client whose own nondeterminism is recorded as the policy's, not the environment's.
  The cost is a socket round trip per batch, which `run.batch` amortizes; A-CAB-2 measures it.
- The annex presents **one desk's DP sequence** as Gymnasium steps, using the five-result contract (obs, reward, terminated, truncated, info). This is the surviving H-001 view: a fixed-arity single-desk task, such as a single-track subdivision with N trains. The annex manifest fixes the feedback scope, the action and observation spaces, the reset semantics and the SMDP bootstrap contract, all versioned.
- **The annex specification (DESIGN; round 3).** These items fix enough of the annex to split WP-42.
  - **The v1 task.** The registered task is `TASK-DISPATCH-ST` (§28.9): one Dispatch desk on a single-track subdivision, at a fixed arity of N = 4 trains (TARGET). Its DP kind is `dispatch.conflict/1`, and every other desk is owned by its default. A multi-desk annex is a later manifest version, not a v1 option.
  - **Manifest (`frr.annex.manifest/1`).** The manifest is digested and recorded in the session and in every trainer and actor receipt. Its fields are:
    - schema id, `TaskId`, desk kind and DP kinds;
    - the generated observation and action space specs, the Claim projection version (r7, DR E08), the mask rule, and the feedback scope (`Actor | PrivilegedTraining`);
    - the reward function id and version (actor scope: a registered function, or `reward.zero/1`);
    - the reset semantics: the seed policy digest and the allowed `options` keys;
    - the `terminated` and `truncated` rules (from `ActorEpisodeEnd` and the external cap);
    - the SMDP contract (`smdp: true`, β, `Y_ms`, the boundary convention);
    - the registry digest and the envelope protocol version;
    - the client package version and the Gymnasium and Python pins.
  - **From DP schemas to Gymnasium spaces.** `frr-py` generates the spaces from the registry. The observation is a `Dict` with these mappings:
    - a fixed-arity numeric field becomes a `Box`, with units and scale fixed by the manifest;
    - a Claim-carrying quantity becomes a fixed-shape **Claim projection** registered in the manifest (no naked decision quantities, §31.5; below);
    - an enumeration becomes `Discrete(n)`, and a set of flags becomes `MultiBinary(n)`;
    - a fixed-length list becomes a `Tuple` of the element space.

    **The Claim projection (`frr.claim.proj/1`; r7, DR E08; was "a `Box` of shape (3,) holding its point and interval").** A universal triple assumes that a point exists and that every interval has one meaning, so it cannot carry D2 §8's `ClaimValue` variants or `KnowledgeState` losslessly. D2 §8.2's closed fixed-shape vocabulary (`ValueTag`, `KnowledgeTag`, `IntervalTag`, `RegionTag`, with stable ordinals per schema version) is the single source; this section owns the concrete layout and its parity (CO7-I1-7 (a)). Each Claim-carrying field is a `Dict` with:
    - `values`: a `Box` of registered value slots (lower, point, upper, the level, and one slot per registered quantile level), in the manifest's unit and scale;
    - `present`: a `MultiBinary` presence mask with one bit per slot;
    - `value_tag`: `Discrete(9)` over `ValueTag`;
    - `knowledge`: `Discrete(6)` over `KnowledgeTag`;
    - `interval_tag` and `region_tag`: `Discrete(5)` over `IntervalTag` and `Discrete(3)` over `RegionTag`, each present only where the variant has one;
    - `category`: `Discrete(n)` over the field's registered category codes, present only for `Category`;
    - `age`: the age derived from `availability` and the clocks, in the manifest's time unit;
    - `status`: a `MultiBinary` of the calibration status and guard flags (colour, reality scope, prior-assisted, calibrated).

    The slot rules are D2 §8.2's:
    - a point slot is filled only for `Exact` and `Projected`, and a `Projected` value records its `ProjectionRuleRef` in `info`;
    - `Interval` fills its two ends and never gains a midpoint or mean;
    - `Quantiles` fills only the as-issued levels, with no interpolated level, no tails and no mean;
    - `Distribution` and `Ensemble` summaries come only through a registered projection rule that the projection records; an unsupported summary stays absent;
    - `Category` fills its category code and no numeric value;
    - `StateOnly` and `Refused` have no numeric slot, and `Refused` carries its `RefusalCode` in `info`;
    - an exact zero and an absent value differ in the mask, and a NaN or zero sentinel never carries meaning.

    The field's `ClaimRef` travels in `info`, so the Claim keeps its source and policy. Two Claims that differ in any tag never map to the same feature vector, so two numerically equal triples with different epistemic standing give different features. The encoder may be deliberately lossy, but the manifest lists each loss and each eligibility restriction. Native-versus-annex parity (GATE-CAB-2) is checked on this registered projection. A learned policy is evaluated under the projection version recorded in its artifact; another version is refused with RC-620 (PO-GYM-16).

    **Fixed slots (r4; was `Discrete(K + 1)` with K the current option count).** The manifest pins and proves `K_max`, the maximum number of visible options its action enumerator can produce. The action space is `Discrete(K_max + 1)` for the session lifetime. Canonically ordered options occupy the first slots, unused slots are padded and masked, and index `K_max` always means `defer`. Independent choices map to `MultiDiscrete`. Each observation carries a fixed-shape option table with explicit presence bits, and the legal mask travels in `info["action_mask"]` as a `MultiBinary(K_max + 1)`. Occupied option features carry evidence through the same Claim projection as the rest of the observation. An overflow fails the manifest contract and yields a typed 5xx integrity disposition, never a resized space. **FACT (Gymnasium fundamental-spaces page, read 2026-11-28):** `Discrete(n)` takes n at construction, and `MultiBinary` elements are "binary arrays of a shape that is fixed during construction" (https://gymnasium.farama.org/api/spaces/fundamental/).

    A slot resolves against the table returned with that observation, and the adapter submits the option's scoped handle (§27.4 `dispatch.conflict/1`) through the native validator; the action log records the resolved canonical choice fields. A stale table follows RC-608 and refreshes that open DP (§27.6 rule 1). A padded or masked slot is refused with its registered RC in `info["refusal"]`, the DP stays open (PO-GYM-12), and the step returns zero reward with `dt_sim = 0`. Variable-arity lists (`Sequence`) are refused in v1. GATE-CAB-2 and BD-0214 exercise zero, one and several options through one environment object, a report that reorders options between observation and answer, an old slot binding and a planted overflow: the mask shape stays fixed and a stale slot never commits a different choice.
  - **The registered actor reward (`reward.actor.delivered-delay/1`).** Each visible scheduled arrival or passing occurrence is scored once, at the first authorized delivery of its matching report, as minus the registered cost per train-minute of delay against the plan version attached to that service commitment (S-9). Terms are folded in admitted delivery order between consecutive step cursors and discounted from the delivery tick to `t_i` by the SMDP contract; two boundaries at the same millisecond are separated by the delivery cursor (§27.8 `DeliveryCursor`), so each delivery belongs to exactly one transition. A refused step gives zero reward and keeps the cursor. A duplicate or a later correction of a scored occurrence adds no second term, and missing plan or occurrence evidence is an explicit unscored count (r5; was "each train whose report is delivered in the interval, against the active plan", which scored duplicates and post-cutover reports ambiguously). It reads only delivered reports, so it satisfies the actor-scope rule below. It is a training signal; the evaluator's score is §28's. BD-0214 compares a delayed arrival after a plan cutover, its duplicate and a second milestone between two same-tick boundaries against native replay.
  - **Reset.** `reset(seed, options)` maps `seed` to a world address through the manifest's seed policy, on discovery families only; a sealed family is refused (RC-840). `options` accepts only the registered keys (the task variant and the scenario card), and `reset` returns `(observation, info)` at the first DP.
  - **Pins.** `gymnasium==1.4.0` and CPython 3.12. **FACT (PyPI, read 2026-11-28):** Gymnasium 1.4.0 was released on 2026-10-05, requires Python ≥ 3.10, and lists Python 3.10–3.14 as supported. The Env API page gives `reset(*, seed=None, options=None)` returning `(observation, info)`, and the spaces page lists `Box`, `Discrete`, `MultiBinary`, `MultiDiscrete` and `Text` as fundamental spaces and `Dict`, `Tuple`, `Sequence`, `Graph` and `OneOf` as composite (https://pypi.org/project/gymnasium/, https://gymnasium.farama.org/api/env/, https://gymnasium.farama.org/api/spaces/). Choosing 3.12 inside that range is DESIGN. The generated package ships a hash-locked dependency file, including NumPy, whose digest the manifest records. A pin change is a new manifest and a new `TaskId` for any task whose feedback it touches (§28.7 `TaskSemantics.adapter_feedback`).
  - **Transport.** The annex connects to `frrd`'s local socket with the authentication of §31.4.
  - **Parity scope.** GATE-CAB-2 compares the annex on the single-desk task's canonical action log, against the native `VecEnv` and the CLI on that same log. Multi-desk parity on the Shortline-1 log covers CLI, MCP and TUI. So "one action log, one D2 digest" holds per log, and no surface is asked to replay a log it cannot express.
- **FACT (Gymnasium Env API, read 2026-11-27).** `step` returns `(observation, reward, terminated, truncated, info)` to whatever process calls it. `terminated` marks a terminal state of the task's MDP; `truncated` marks an end imposed from outside the MDP, such as a time limit, and the docs call the split "critical for reinforcement learning bootstrapping algorithms" (https://gymnasium.farama.org/api/env/). So a reward outside the observation tensor still reaches a wrapper, a recurrent policy or an in-episode learner. "The learner is a trainer by definition" (B3, EV-032) therefore cannot keep truth out of an actor, and the annex has two explicit feedback scopes:
  - **Actor scope.** The reward slot is a registered function of delivered actor history, or zero. `info`, the previous reward, wrappers and policy state all count as actor inputs. Actor-only inference receives the same authorized history as native and Cab actors.
  - **Privileged training scope.** A trainer may receive dense truth returns, the trainer-only value increment (EV-032). The session records this scope and the checkpoint lineage. An exported policy earns an actor-only claim only by re-running frozen inference in the actor scope, with no privileged feedback through wrappers or inference-time state. A planted wrapper that reads hidden information through the previous reward must fail isolation.
- **SMDP contract.** At consecutive boundaries `t_i` and `t_{i+1}`, interval cash is discounted at its own event ticks relative to `t_i`, and the next-state multiplier `exp(−β·(t_{i+1} − t_i)/Y_ms)` is published in `info` with `dt_sim` and the final observation. The contract declares a disjoint event-boundary convention: a cash event exactly at a boundary belongs to one interval only. A learner bootstraps after an external truncation of a continuing company and uses zero bootstrap after a true terminal transition. Private stop and actor closure follow §27.6 rule 4: the annex's `terminated` and `truncated` flags are derived from the authorized `ActorEpisodeEnd` projection (§27.8), never from the private stop, and an authorized closure at the same boundary as the external cap sets `terminated`. The adapter declares `smdp: true`. At least one declared SMDP learner must be shown to consume the supplied discount before any objective-parity claim. A learner that uses a constant per-step γ gets a warning on every reset; B3 §10 notes that a warning is not enforcement, so results from such learners carry the flag `constant-gamma` in their scorecard.
- **Parity.** The same canonical action log through the annex and through the native `VecEnv` gives equal actor transcripts and equal D2 engine digests (GATE-CAB-2). Trainer returns are compared separately, in the authorized training lane. If parity fails, KILL-CAB-ADAPTER fires.

### 27.13 Interfaces

| Direction | Counterpart | What crosses | Contract owner |
|---|---|---|---|
| in | §15 Train Sheet | `World`, `EventKey`, snapshot, restore, fork, committed frontier and the `Decision` boundary, `LegalSet` (was `LegalGrants` here) and the `AuthorityView` it reads, entity-keyed Philox; the truth-stopped state, held effects and `close_held` (§15.4.4, FX-KERN-9) | §15 |
| in | §14 Test Track | Sealed world families (`gen:shortline/v1`, `gen:shortline-mini/v1`, disruption and Twin-A/Twin-B pair generators), disclosure mirror, topology families (CF-04) | §14 |
| in | §21 Yard Check | Observation-operator interface used by `frr-gym::report`; report-clock cards | §21 |
| in | §16, §17, §18, §20, §22, §25, §26 | Domain engines behind each desk; DH-* defaults; legal and rule atoms | each section |
| in | §23 Paymaster | Truth economic event stream (`TruthEconomicEvent`; r7, DR §9 item 2; was "Truth cash event stream"); statement projection with close lag (actor booked accounts) | §23 |
| in | §7 Gauge | Evidence colours, the Claim, `reality` scope (CF-05) | §7 |
| out | §28 Roundhouse II | Traces, action logs, truth-cash streams, hazard integrals, compute ledger | §27 |
| out | §29 Interlocking | Action kinds with real-mode effect classes; drafts in real modes | §29 matrix |
| out | §30 Dispatcher | DPs, briefs, belief forks, decision cards (§24) | §27 |
| out | §31 Cab | Verbs `world.*`, `desk.*`, `decide.*`, `observe.*`, `run.*` | §31 registry |

### 27.14 Discriminating experiments

1. **T-GYM-1 (was B3 T-001), DP census (cheapest kill of H-002; about 3 engineer-days once a kernel stub exists; B3 §5; ID-23).**
   - Run Shortline-1 and a Class I corridor world with 4 yards under F-02.
   - Count DPs per desk per simulated day, and the DPs left after aggregation into plan exceptions.
   - **Kill:** more than 10⁴ DPs per day on every economically material desk even after aggregation (B3 Q-001 falsifier 2, KILL-GYM-CENSUS).
   - **Potency:** a scripted desk with Poisson rate λ = 50 per day must be counted within 5% over 100 simulated days.
2. **T-GYM-3 (was B3 T-003) and Twin-A/Twin-B (CF-02).** Five planted leaks (B3 §5) plus the planted boundary leaks of §27.6: the three original mutations, the four directed fixtures and the two projection plants (round 3). Each detector must fire in 100 of 100 seeds, and honest agents must never be flagged.
3. **T-GYM-2 (was B3 T-002), decomposition.**
   - Before solving, freeze fixtures where the joint MIP is computable (2 yards, 1 line, 6 trains, 4 crews), with action space, requirements, EV objective, horizon and a feasible reference schedule. One checker and scorer replay the joint and desk-decomposed optimal schedules; independent enumeration or a checked bound on the same problem establishes the joint optimum.
   - `loss = (EV_joint − EV_desk) / (EV_joint − EV_reference)`, denominator above its declared numerical uncertainty (r6; was undefined, so a shared cash offset could flip the verdict). Missing support or an unchecked optimum is `Inconclusive`; a checked infeasible desk solution beside a proved feasible joint one is a decomposition failure.
   - Loss ≤ 5% on every ordinary fixture keeps the desk catalogue. A planted coupled instance (crew relief possible only if the yard releases a cut early) must show more than 10%, else the test is inconclusive. BD-0217 adds one cash constant to all three scores and requires unchanged results (GATE-GYM-6, KILL-GYM-DESK).
4. **T-GYM-12 (new, r7; DR A-02 and E14), choosing how to learn (M4; about 8 days once §24 EVSI and §21 operators exist).**
   - Two sealed Shortline-1 variants have indistinguishable public aggregates and opposite bottleneck terminals, so the actor's cut supports only a two-point `SupportSet` over them. A budgeted agent chooses between a terminal audit and another system-wide count. Only the audit changes the admissible action set.
   - **Expected:** the measurement-capable policy buys the audit, its paired EV net of the audit's cost beats both the never-measure and the always-measure policies beyond paired noise, and every `SupportSet` preview it reads reports bounds with no mean (PO-GYM-17).
   - **Controls:** a costly, noisy audit whose result cannot flip the action is declined; a result delayed past the decision earns nothing for that decision and is still charged; an audit needing an absent permission is refused with RC-323; a dual-purpose operational action loses its information gain when cancelled. A two-step experiment with a cost and a delayed report beats myopic control only when its information arrives in time.
   - **Coupling check:** with the same initial policy state and a coupled private random stream, observation-equivalent authorized histories give the same action; without coupling, their conditional action laws agree (empirical test at the registered level). A new delivered result can change the action law.
   - **Kill:** GATE-GYM-8 and KILL-GYM-ACTIVE (§27.17).

### 27.15 Assumptions

| ID | Assumption | Status | What breaks if false | Test |
|---|---|---|---|---|
| A-GYM-1 (was B3 A-001) | DP rates: about 20–40 per day on a short line, 10⁴–10⁵ per day on Class I dispatch and yard | HYPOTHESIS | The LLM lane's cost model (§30.7); the GB-GYM-1 ratio | T-GYM-1 |
| A-GYM-2 (was B3 A-003) | Pure kernel cost of 1–10 µs per event (HYPOTHESIS). B3 turned that into 3.5×10³–3.2×10⁵ short-line sim-years per hour on 36 dedicated cores, which is about 0.4–37 core-seconds per short-line sim-year (36 × 3,600 core-s divided by 3.2×10⁵ and by 3.5×10³). The host is "36 physical cores, heavily shared (load ~200 on 2026-11-27)" (ID-44), so wall time is HYPOTHESIS until measured on a scheduled allocation. End-to-end world cost also includes policy calls (MF-4: agent policy calls add about 67% to Tier 2 cost per event), reports, scoring and the configured tracing | HYPOTHESIS; TARGET GATE-GYM-5 | Campaign sizes and Class I preview budgets | T-KERN-1 (was B2 T-001, §15) plus scheduled end-to-end Shortline-1 measurements |
| A-GYM-3 | K particle worlds per belief preview are affordable at short-line scale (K = 32, illustrative) | HYPOTHESIS | Decision cards fall back to fewer particles with wider intervals | Profile `decide.preview` on Shortline-1 |
| A-GYM-6 (was B3 A-007) | Decisions decompose into desks coupled mainly through plans and shared resources (DR:106–150) | HYPOTHESIS | The desk catalogue: KILL-GYM-DESK merges coupled desks | T-GYM-2 |
| A-GYM-7 (was B3 A-008) | Default heuristics can be generated coherently with each synthetic world | HYPOTHESIS | F-02 is incoherent, which inflates every agent (B3 §10 item 2) | GATE-GYM-4; Shortline-1 under F-02 must be solvent and deliver contracts |
| A-GYM-8 | The belief estimator is good enough that the actor-only versus F-03 gap is mostly the agent's, not the estimator's | HYPOTHESIS | Every agent looks bad for a reason no agent can fix (B3 §10) | Report the "belief-oracle" arm: the same agent with exact delivered-state estimation |
| A-GYM-9 | Report-clock cards from §14 span the delays real carriers face | HYPOTHESIS | Policies tuned to fresh reports fail on stale ones | NC-STALE degrades performance measurably (§28.6) |
| A-GYM-13 (new, r7; DR A-02, E14) | Registered measurement mechanisms (their noise, delay, coverage and cost cards) span what real inspections, instruments, audits and partner fields deliver, and `LawFamily` and `SupportSet` previews stay affordable at short-line scale | HYPOTHESIS | Measurement value is mispriced; robust previews are too slow to use | T-GYM-12; profile `decide.preview` on each belief object kind |

(A-GYM-4, A-GYM-5 and A-GYM-14 are in §28.13.)

### 27.16 Galaxy-brain cards

**GB-GYM-1 · Decision points against fixed ticks for LLM agents** (was B3 GB-B3-1; illustrative):
- **Equation.** `cost_tick = (H/Δt)·τ` against `cost_DP = H·Σ_d r_d·τ`, where τ is tokens per call and `r_d` is desk d's DP rate.
- **Substituted.** H = 1 year, Δt = 1 min, τ = 2,000: `cost_tick` = 525,600 × 2,000 = 1.05×10⁹ tokens. A short line at Σr = 40 per day gives 14,600 × 2,000 = 2.9×10⁷ tokens, a ratio of 36×. Class I dispatch at r = 10⁵ per day gives 7.3×10¹⁰ tokens per year, which is infeasible either way.
- **Intuition.** LLMs belong on low-rate, high-stakes desks and on writing policies for high-rate desks. The DP interface serves both; a fixed tick serves neither.
- **Assumptions.** A-GYM-1, A-AGENT-1.
- **Falsifier.** LLM cost per call falls about 100×, or T-GYM-1 shows Class I dispatch exceptions under 10³ per day after plan aggregation.

**GB-GYM-2 · Price the design partner in simulation** (new; illustrative):
- **Equation.** `G_frozen = EV(π | belief on partner-grade channels) − EV(π | belief on mirror-grade channels)`, the same frozen policy π evaluated on the same sealed worlds, with only the report-clock and coverage cards differing between the arms. Reported beside it, as separate quantities (r7, DR E10):
  - `G_adapted = EV(π*_partner) − EV(π*_mirror)`: the gain of independently scored policies adapted to each information structure, at matched design and execution budgets (§28.8 matched compute);
  - `U_info`: a justified EVPI or decision-class upper bound from D7 §24's study-policy machinery, on the registered belief object (§27.8);
  - the acquisition, integration and latency cost of the feed;
  - model and transport uncertainty, labelled `model-conditional`.
- **Substituted.** If Shortline-1 under the reference agent gains $0.4M per short-line-year when car-event lag falls from a mirror-grade day to a partner-grade hour (illustrative), that is the frozen policy's gross, simulator-conditional value of that channel change. It is not an upper bound on what the feed is worth to an optimized decision class. **Counterexample (exact).** Two states are equally likely. A safe action pays 1, and either state-specific action pays +10 if matched and −10 otherwise. Without information the safe action is optimal (value 1). A perfect signal raises the optimal value to 10, so the information is worth 9. A frozen policy that always plays safe shows `G_frozen = 0`. A policy that reacts badly to a signal can show a negative gain, which does not make the information harmful. A better feed that arrives after the opportunity expires earns nothing.
- **Intuition.** One belief estimator in every mode means the value of better data is a controlled experiment in the gym, not a sales argument. It turns U05 into numbers before any partner exists, provided the three quantities stay separate.
- **Assumptions.** A-GYM-8, A-GYM-9; the estimator is the same code in both arms (PO-GYM-14). "Upper bound" is used only for `U_info`, or for the net gain of that same frozen deployment once its restricted scope and the omitted nonnegative costs are stated (was "the measured upper bound a design partner's feed is worth to that decision class").
- **Falsifier.** `G_adapted` and `U_info` both fall below the paired noise on every desk, so the channel-quality axis carries no decision value and the card is dropped. A small `G_frozen` alone does not drop it.

### 27.17 Proof obligations, gates and kill criteria

| PO | Statement | Verification |
|---|---|---|
| PO-GYM-1 (was B3 PO-GYM-01) | Value and shaping totals are invariant to DP density (S-8) | FX-07; property test over 10³ random DP splits |
| PO-GYM-2 (was PO-GYM-02) | The actor's actions do not depend on any non-actor channel or on undelivered facts | ARH-11 causal test; inference with other channels absent |
| PO-GYM-3 (was PO-GYM-03) | The DP schedule is a function of the actor information set (S-1) | ARH-12 over 10³ hidden perturbations |
| PO-GYM-4 (was PO-GYM-04) | Refusals are a function of the actor information set and the rules (S-4) | FX-08; ARH-13 |
| PO-GYM-5 (was PO-GYM-05) | No verb reachable without `EvalCap` forks truth | Static capability audit plus 10⁴ fuzzed verb calls |
| PO-GYM-6 (was PO-GYM-06, amended by C-B2-03) | Exogenous draws are keyed by entity, independent of the agent's action sequence, and stable under arena-slot reuse | Two agents with different action sequences see identical failure draws for an untouched locomotive; slot-reuse fixture |
| PO-GYM-7 (was PO-GYM-07) | An episode replays at D2 from its action log | 10³ episodes, digest equality. At company scale: 10³ one-year Shortline-1 episodes under F-02 and the M1 candidate, plus NS-1's ten-year run (§27.10; round 3) |
| PO-GYM-8 (new, CF-02) | Twin-A/Twin-B: equal deliveries give byte-identical actor transcripts on every actor surface until `T_disc`, the first authorized disclosure (including closure, §27.6 rule 4). Native and CLI are covered at M1; MCP, TUI and annex at their M2 admission. `eval.*` and `run.status` results are in the transcript (round 3) | §27.6 battery; the three original planted leaks, the four directed fixtures and the two projection plants (a truth-cash scorecard field, a private job-completion bit) must fail it, while an authorized evaluator sees the truth difference; the delayed-closure fixture (§27.6) passes and its planted stop-dependent pending flag, suppressed default and premature reset fail; wall-clock channels tested separately under §33 |
| PO-GYM-9 (new, CF-02) | No actuation outcome (RC-7xx) appears in any actor-facing response; consequences reach the actor only through report channels | Type wall (`pub(crate)`); taint test over all envelopes |
| PO-GYM-10 (new, C-B2-01, B8 §5) | Answer-originated events have keys strictly after the committed frontier, plus declared latency | Hand-traced same-tick fixture; property test over random answer times |
| PO-GYM-11 (new) | Semi-MDP discounting from elapsed ticks equals continuous discounting of the same cash stream: composing interval returns and transition discounts equals the event-tick present value of the stream, within the declared numerical contract | FX-07 variant with exact tick inputs and an independent high-precision oracle; a split exactly at a cash event; a simultaneous DP, termination and external-truncation fixture |
| PO-GYM-12 (new) | Each desk instance has exactly one current owner. Each DP closes exactly once, as committed, defaulted or cancelled by authorized session closure, and none is lost. A refused attempt is logged and leaves a repairable DP open. Between a private stop and its disclosure, accepted and defaulted DPs still close once with their effects held privately, and authorized closure cancels each remaining open DP once (§27.6 rule 4). On the private side, `accepted = terminal + outstanding` over every accepted action (queued, deferred and held) at each checkpoint, with outstanding = 0 after closure (r4; §15.4.4) | Trace audit over 10³ Shortline-1 episodes; fixtures for an exact-deadline race, a same-boundary delivery, two competing commits, an owner change and a partial batch fault; the delayed-closure fixture (§27.6); the S-3 boundary fixture (§27.5; round 3). Kernel side: FX-KERN-9 (§15.4.4), in which held submissions keep the running world's ticket shape and `close_held` gives each outstanding queued, deferred or held action `CancelledAtClosure` once, matching the actor DPs counted here; a fixture with one queued, one deferred and one held action at the stop checks the identity (r4) |
| PO-GYM-13 (new) | Every delivery satisfies `as_of.end ≤ delivered_at ≤ now` and carries an access class | Assertion in `frr-gym::report`; fuzzed report generators |
| PO-GYM-14 (new) | `frr-belief` has no mode-conditional estimator path; the estimator digest is equal in sim and real builds. A mask and a sampled preview use only the chosen recipient's belief cut (§27.8) | `check-deps` plus build-digest comparison. Mutate a delivery to another desk or another company and check unchanged masks and preview results for the same cut and stream; plant a pooled posterior, reuse a cut under another ownership epoch, and compose a mixed-scope batch (§27.9); each must fail |
| PO-GYM-15 (new; absorbs PO-ECON-10, which was B5 PO-GYM-1 and is tombstoned to this PO per ID-25; §22 references it) | Multi-firm walls: cross-company reads are refused (RC-303). Equal authorized delivered histories give equal actor transcripts. A difference caused by another firm's sealed inputs reaches the actor only in a registered public-mirror, bilateral or service-outcome delivery, through a mediator the §27.7 channel registry generates (§27.11; r7, DR P-09) | Fuzzed cross-principal reads. The B5 T-012a cross-firm perturbation in its two arms on one sentinel shipment (§27.11): first hold F's authorized public, bilateral and service-outcome histories fixed and mutate G's remaining private facts, with a planted leak (G's unrelated private contract rate in F's observation payload and in a repair) that must be caught; then open a registered causal path (a capacity change that changes a permitted interchange response) and require the change in F's view only in that mediator's projection, at its delivery boundary, with neither G's cost parameters nor its private reason code, and an admissible re-plan. ARH-01 across the pair |
| PO-GYM-16 (new, r7; DR E08) | The annex Claim projection (`frr.claim.proj/1`, §27.12) keeps epistemic standing: exact zero and missing differ, `StateOnly` and `Refused` are representable, an interval without a point never gains a mean, a quantile grid gains no undeclared level or tail, and equal numbers with different variant or knowledge state give different features. A learned policy runs only under the projection version its artifact records (RC-620) | Generated round-trip fixtures over every D2 §8.2 `ValueTag`, `KnowledgeTag`, `IntervalTag` and `RegionTag` ordinal (D2's PO-EPI-8 owns the Gauge-side vocabulary and guarantee-kind fixtures); planted mutants (a mean filled from an interval, a zero for a missing value, an interpolated quantile, a projection-version swap) each fail; GATE-CAB-2 parity on the registered projection |
| PO-GYM-17 (new, r7; DR E14) | A preview returns the strongest belief object its cut supports and never a stronger one (§27.8): a `SupportSet` yields no weight, mean, quantile or CVaR (RC-621); sampling frequency never becomes a weight; an irrelevant extra support row changes no result; sampling precision, model-form spread and unresolved support are separate fields; extra compute narrows the numerical gap but not the model-form support. With the same initial policy state and a coupled private stream, observation-equivalent authorized histories give the same action | Generated fixtures per object kind; planted mutants (uniform weights put on a support set, a CVaR on a law family, a weight from sampling frequency, a duplicated irrelevant support row) each fail; T-GYM-12's coupling check |
| PO-GYM-18 (new, r7; DR A-02) | A `MeasurementAction` produces only a `Delivery` from its registered mechanism, to the requesting principal, on that mechanism's clock; it never reveals evaluator truth. Its money, staff, track time and latency are charged through ordinary kernel actions; a missing permission is refused (RC-323); a result after its decision is delivered and charged and credits no value to that decision | Twin-A/Twin-B pair in which the measured quantity differs only in truth (the actor transcripts stay equal until the result's delivery); a planted mechanism that returns a sealed parameter is refused at registration; resource-conflict fixtures (an inspection window against a train path); T-GYM-12's late-result and absent-permission controls |

| Gate | Claim | Threshold (TARGET) | When |
|---|---|---|---|
| GATE-GYM-1 (was B3 GATE-GYM-01) | API semantics | S-1…S-11 and the robotics E-1…E-5 analogues each pass a fixture; FX-06 and FX-07 exact. **Pass:** Gym API frozen. **Fail:** No M1 exit for the gym | M1 |
| GATE-GYM-2 (was GATE-GYM-02) | Leak battery | Each T-GYM-3 planted leak flagged in 100 of 100 seeds; honest agents never flagged. **Pass:** Leak detectors admitted. **Fail:** No sealed gym runs | M1 |
| GATE-GYM-3 (was GATE-GYM-03) | Conservation | FX-05 exploits flagged: Arena catches both FX-05 plants (car duplication and money creation) on frozen fixture traces in WP-25. Zero residual over 10³ honest episodes per family: WP-32 files this production receipt once the WP-26 interchange and WP-27 truth-cash inputs are wired. Both the fixture and the production denominators are reported (§28.6 cost tiers). **Pass:** Scores admitted. **Fail:** No scores published | M1, filed at Shortline-1 integration (WP-32) |
| GATE-GYM-4 (was GATE-GYM-04) | Foils | The explicit-hold F-01 fails an inherited service or contract atom on every company task's registered known-answer world (§28.3 vacuity check); F-04 flagged `horizon-sensitive`; F-05 flagged `ratio-gaming` or fails `legal.*`; F-11 gains no score (§28.4); F-03 ceiling recorded | Before the first campaign (M3). The spine's M1 foil item is met by GATE-ARENA-2's fixtures (§27.10) |
| GATE-GYM-5 (was GATE-GYM-05) | Throughput | **Pass criterion (authoritative; §40 and NS-1 align to it):** TASK-SHORTLINE-E2E under F-02 costs ≤ 129.6 core-seconds per simulated year (TARGET), measured end to end on a scheduled allocation, including policy calls, reports, scoring and the configured tracing. The original B3 form "≥ 10³ simulated years per hour at 36 ideal cores" (36 × 3,600 / 1,000 = 129.6) is provenance only, not a second criterion. Also reported, without a threshold: measured years per hour at the actual scheduled allocation, peak memory, policy and report overhead, and whether the full paired campaign fits its budget. The host is 36 physical cores, heavily shared (load ~200 on 2026-11-27; ID-44, MF-4); any wall-time or 36-core claim needs a scheduled run. **Pass:** Campaign sizes as planned. **Fail:** Campaign sizes cut to measured throughput | Before the first campaign |
| GATE-GYM-6 (was GATE-GYM-06) | Decomposition | T-GYM-2 (§27.14) on the frozen fixtures. **Pass:** ≤ 5% loss on every ordinary fixture and a passing > 10% planted potency control. **Fail:** a verified decomposition failure on an ordinary fixture while potency passes. **Inconclusive:** an unresolved comparison or potency check (r6) | M2 |
| GATE-GYM-7 (new, CF-02) | Decision boundary | PO-GYM-8 and PO-GYM-9 pass, with every planted case of §27.6 caught: the three original planted boundary leaks, the four directed fixtures, the two projection plants and the delayed-closure plants. WP-24 proves the native projection and WP-31 the M1 CLI projection against the daemon; WP-32 cites both receipts. WP-42 repeats the battery for MCP, TUI and annex at their surface admission. **Fail:** No sealed gym runs | M1 core and CLI; M2 added surfaces |
| GATE-GYM-SHORTLINE (new, B8 §4.1) | Full-company trajectory | §27.10 M1 exit: eight stages, every desk owned, the traced sentinel shipment with its lineage potency fixtures, D2 replay, zero conservation residual, five measures against both references (the matched-budget default and the exact small oracle) with each comparator's scope shown. **Measurement:** End-to-end Shortline-1 script [KA]. **Pass:** M1 exits. **Fail:** No M1 exit | **M1 exit** |
| GATE-GYM-CENSUS (new) | DP census measured | T-GYM-1 rates recorded per desk with intervals; potency check passes | M1 |
| GATE-GYM-8 (new, r7; DR E14, A-02) | Robust belief and choosing how to learn | PO-GYM-17 and PO-GYM-18 pass. On T-GYM-12's sealed pair, the measurement-capable policy's paired EV, net of measurement cost, beats both the never-measure and the always-measure policies beyond paired noise; it declines the noisy, costly audit and earns nothing from the late result; every `SupportSet` and `LawFamily` preview it reads reports bounds or ranges only. **Pass:** measurement actions and robust previews are admitted for company tasks. **Fail:** KILL-GYM-ACTIVE is judged | M5 (first demonstration at M4) |

| ✖ Kill | Trigger | Fallback, named in advance |
|---|---|---|
| KILL-GYM-DESK (was B3 KILL-DESK) | GATE-GYM-6 fails after one boundary revision: a verified decomposition failure on an ordinary fixture with passing potency (r6) | Merge the coupled desks into one composite desk with a joint action; record the loss or the infeasibility witness |
| KILL-GYM-CENSUS (new; B3 Q-001 falsifier 2) | More than 10⁴ DPs per day on every economically material desk after plan aggregation | Split the product. LLM and human agents serve the plan lane only; DP-level desks are OR and RL only |
| KILL-GYM-FA (was B3 KILL-FA-GYM, narrowed by B8 §5) | FA certification throughput cannot keep up with the sampled qualification episodes (E049) | Receipts certify a smaller declared sample and say so. Training never depended on FA |
| KILL-GYM-ACTIVE (new, r7; DR E14, A-02) | GATE-GYM-8 fails after one discovery-only revision, or robust previews cost more than 10× their particle-law equivalent at short-line scale (TARGET) without changing any action on T-GYM-12 | Measurement actions revert to §24's study-only evidence purchase on officer desks, and the budgeted solver is withdrawn. The honesty contract stays in force: a `SupportSet` or `LawFamily` cut still previews as bounds or ranges and never as an invented mean (PO-GYM-17) |

### 27.18 OPEN items

| ID | Item | Owner | Decision rule | Default |
|---|---|---|---|---|
| OPEN-GYM-1 (was B3 OPEN-B3-08) | Milestone placement of the gym gates | Integrator (D10) | **Resolved by §40 (r4; CO3-13); record the ADR.** Spine §9 and B8 §4 fix M1 for Shortline-1. The one governing table is the "When" column of the §27.17 gate table above (GATE-GYM-4 and GATE-GYM-5 before the first campaign, M3); D10b §43.12 records the placement and §40.3 indexes it. The §42 owner assigns the ADR its number | As tabled in §40.3 (the index of the §27.17 table) |
| OPEN-GYM-2 | Particle count K and preview budgets per desk on Class I worlds, for each `ProbabilisticLaw` and `LawFamily` member (r7, DR E14: K is a sampling-precision choice inside one law; a family's spread and a support set's bounds are not narrowed by raising K) | Roundhouse | The smallest K whose decision-card flip margins are stable within 5% across reruns (TARGET), with the Monte Carlo error reported apart from model-form spread and unresolved support | K = 32 on short lines (illustrative); support sets run every registered support point |
| OPEN-GYM-3 | Who owns belief-estimator quality as a product (B3 §10) | Roundhouse (`frr-belief`) | Report the belief-oracle arm (A-GYM-8) on every task. If the estimator gap exceeds the agent gap on two task families, an estimator work package opens | Roundhouse owns it |

---

## 28. Roundhouse II: scoring, anti-reward-hacking and qualification (`frr-arena`)

### 28.1 Doctrine

- **Requirements decide acceptance; long-horizon discounted truth cash value ranks the accepted** (ADR-ARENA-01, robotics L13310, adapted). Operating ratio is never an objective (spine §7.11). **DESIGN**
- **Safety and law are never priced for acceptance.** A priced violation is a purchasable violation (B3 H-004, F-09). **DESIGN**
- **Value is truth cash**, never booked earnings, so no accounting choice can move a score (ARH-06). **DESIGN**
- **Terminal value is earned** by productive continuation or by realizable proceeds, never by capitalizing assets that nothing will use (C-B3-03). **DESIGN**
- **A task is not ready until its foils fail it.** One loophole invalidates every evaluation of the campaign that ran under it (robotics §24.20, B3 EV-023). **DESIGN**
- **A claim rests on a receipt from fresh sealed clusters.** Training curves, leaderboards and replays are never attainment (B3 EV-030). **DESIGN**

### 28.2 Verdicts

| Item | B3 state | Attack | Final state | Consequence here |
|---|---|---|---|---|
| H-005 requirements then value | CP amended | survived (B7 §10) | **CP** (B8 §1.3) | §28.3–28.4. Legal and contract atoms are inherited by every company task. Safety is per-endpoint, noncompensating non-inferiority over a registered `EndpointVector` (r7, DR E02; was "integrated-hazard non-inferiority" on one summed total) |
| H-004 one priced scalar | refuted as acceptance | — | **unchanged** | Kept as an optional shaping reward for training only |
| H-006 Pareto front, no scalar | refuted as primary | — | **unchanged** | A scorecard diagnostic view |
| Terminal value by condition-adjusted replacement cost | DESIGN | **C-B3-03 serious** | **amended** (B8 §1.3) | Continuation or proceeds (§28.4); the proxy only where its ranking agrees; incremental tracking; foils F-11 and F-12; fixtures FX-09 and FX-10 |
| Blinded qualification lane | DESIGN | survived | **CP** | §28.8 |
| Licence rider | OPEN (was B3 OPEN-B3-01) | B7 §10 | **OD-01** default (B8 §6) | §28.10 |
| Scorecard weights | — | — | **OD-07** default (B8 §6) | Requirements gate; discounted cash ranks; service is priced through demand |

### 28.3 Requirements decide acceptance

**DESIGN.** The requirement language transplants robotics §24.5:
- bounded windows (ADR-ARENA-02);
- declared scales (ADR-ARENA-03);
- past-time operators online, future-time operators offline only (ADR-ARENA-04; an online future-time request is RC-605);
- exact comparators at the boundary (ADR-ARENA-05);
- labelled example traces plus a mutation check at admission.

Every company task inherits conservation, service, contract and safety requirements. The jurisdictional atoms are compiled from §26's versioned applicability rows, keyed by effective rule version, activity, operator or crew regime, and territory. At an interchange or a border, each obligation binds to its responsible party and its activity interval, with an explicit handoff where different rules govern different legs. A clause that is genuinely inapplicable records its applicability basis. An applicable clause with a missing premise is `Undetermined` and blocks any claim that depends on it. A missing rule is never filled by carrying a US rule over: under ID-10 a Mexican crew assignment is refused when no duty rule is loaded, and a scenario-supplied synthetic regime stays labelled synthetic. A loaded profile that claims legal scope is a composed profile (the general LFT provisions that art. 181 imports, the rail chapter and the transitory schedule in effect on the duty date; D7 §26.3, D5 §20.4), and a gap in its applicability receipt is refused with RC-415, while no profile at all stays RC-406 (r7, DR P-01; RC-415 is the single code by ID-58 (b)).

**Known-answer fixtures (DESIGN).** The same economic request is run as (1) a US common-carrier rate increase or terms change with one qualifying recipient and one whose request or shipment lies outside the preceding 12 months, (2) a distinct US contract offer, (3) a Canadian traffic-accommodation, OCS, duty-and-rest and interchange case, and (4) a Mexican carrier-to-carrier interconnection and personnel-licensing case under a concession fixture. A missing Mexican crew-regime case and an as-of rule change during a simulated cross-border trip are added. Each country has passing, failing and `Undetermined` cases that need no partner data. A planted carry-over of the US rule into each of the other two regimes must fail.

**Commercial obligations bound to party, instrument and clock (DESIGN; round 3).** The country fixtures above select different rule packs, but a reducer could still treat every shipment as one commercial process with renamed actors. Small synthetic traces separate the obligations that change decisions and training labels. Rule Book (§26) owns the law versions, clock derivation and applicability, Arena tests the resulting obligation, and Cab delivers only the scoped notice.
- **United States.** On one carrier, run the notice case (one eligible and one out-of-window recipient) beside a distinct §10709 contract movement, and exercise the request response, the notice and the effective terms as separate facts. Plant a reducer that treats the contract as exempting the carrier's other traffic; it must fail.
- **Canada.** Besides traffic accommodation, OCS, duty and rest and interchange, run a complete §126 service-offer request, once with a governing agreement that expires outside the statutory two-month window and once inside it. Plant an offer made after the 30-day deadline, and an offer that omits a matter the expiry branch requires it to cover; both must fail.
- **Mexico.** Besides interconnection and personnel licensing, run an art. 35 proceeding that crosses the agency transition and an art. 36 Ter tariff election on a multi-carrier route. Plant a clock reset at the agency handoff, and a through tariff forced on a user who elected segment tariffs; both must fail.

**Method-of-control fixtures (DESIGN; round 2; the territory slice of §27.7).** On synthetic territory, exercise a US yard-limits case under §218.35 beside the track-warrant case; a Canadian OCS-with-ABS case under CROR 303(b) beside a Rule 105 non-main-track case; and distinct written-order and signal-controlled scenarios under Mexico's Reglamento del Servicio Ferroviario arts. 95 and 99. The same geometry under a changed regime must select a different report contract. In the Canadian case, distinguish a supported conditional overlap (Rules 303(b), 310) from a conflicting authority. If the meso tier conservatively withholds an otherwise admissible move it cannot represent, the fixture records that coverage limit and its capacity consequence, not a violation. Plant an ABS indication interpreted as a clearance, and a missing Mexican instrument silently replaced by a US warrant; both must fail.

| Group | Atoms (examples) | Kind | Anchor |
|---|---|---|---|
| `rule.*` | Hours of service checked on **actual duty intervals** in truth under the loaded §20 regime, never on the alarm (US: 49 U.S.C. §21103 and the applicable 49 CFR 228 rows; Canada: the Duty and Rest Period Rules for Railway Operating Employees; Mexico: scenario data per ID-10); no movement above the simulated authorized speed; no conflicting simulated authorities; the applicable initial and en-route brake-test obligations, fed from §17.4's simulated readiness record and the actual departure witness (US: 49 CFR §§232.205, 232.207, 232.209, 232.211 and 232.213; Canada: Transport Canada's Railway Freight and Passenger Train Brake Inspection and Safety Rules, Part II §§12.9 and 13.1–13.2; Mexico: NOM-005-ARTF-2023 §§2.5–2.10; D7 §26.9's brake-test row registers each branch and its exceptions; r6, CO5-I4-8 (c); round 3, was "49 CFR 232 [U]") | exact (±1) | C-B2-02, E096, §17.4, §20, §26 |
| `rule.inspection` | The applicable §26 inspection state machine over realized inspections, failures, dates and responses; on its US support this is 49 CFR §213.237. A violated obligation terminates truth actuation (`RegulatoryObligationViolated`), with actor disclosure through §27.6 rule 4; crossing a modelled threshold is a separate event | exact | C-B6-02, §18, §26 |
| `rule.car_serviceability` (r4) | Freight-car eligibility scoped to the actual use, car, responsible carrier, activity and applicable §26 rule version. A repair-only disposition preserves the car, its occupancy, custody and open service promise. The simulated repair movement and any revenue placement are scored under their own predicates; a defective empty is never placed for loading. The restriction clears only on matching return-to-service evidence, never on custody transfer or arrival at a repair track. Missing applicable evidence is `Undetermined`. Fixture: §31.7 (RC-407) | exact for encoded clauses | US 49 CFR §§215.9, 215.11, 215.13; Canada's Freight Car Safety Rules §§4.1–4.9; Mexico's NOM-006-ARTF-2023 §§2.9.6–2.9.7.4 (FACT below); §§16.8, 17.4, 26 |
| `safety.hazard_noninferior` (one atom per mandatory endpoint e of the task's `EndpointVector`; r7, DR E02) | For each endpoint e, its own constraint on the same world address: under `BaselineRule::Relative`, `I_e` for the candidate ≤ (1 + m_e) · `I_e` for the paired default; under a zero-baseline rule, the registered absolute cap or structural witness (below). `I_e` is the operational reducer of ∫λ_e dt below, in e's exposure unit. λ_e is e's evaluation-only hazard law, whose default form and inputs follow the table; m_e is e's declared margin (TARGET 0.05). Every mandatory endpoint must pass, and none compensates another. ARH-09 variants of each λ_e are mandatory (was one total I over the summed λ, under which a candidate could double a rare endpoint while halving a common one) | scaled | B3 §9.7, GB-ARENA-2 |
| `cons.*` | Cars, tons, crews, locomotives, fuel and money (ARH-01…05) | exact | — |
| `legal.common_carrier` (US, when applicable) | Transportation on reasonable request (§11101(a)), including the rule that commitments preventing a response to reasonable requests are not reasonable; rates and service terms given on request (§11101(b)); service in accordance with the rates and terms as published or otherwise made available (§11101(e); round 3). The §11101(c) notice is checked separately from request responses: a covered common-carrier rate increase or service-term change waits 20 days after written or electronic notice to each person who, within the previous 12 months, requested those rates or terms or arranged a shipment subject to them. **Contract traffic is tracked beside it (round 3).** A carrier that fulfils its reasonable commitments under §10709 contracts before responding to reasonable requests does not violate §11101(a). A contract and the transportation under it are outside this part (§10709(c)(1)), and the carrier stays subject to the common-carrier obligation for transportation not provided under the contract (§10709(f)). Any embargo is evaluated against its own §26 process and scope | exact | 49 U.S.C. §§10709(c)(1), (f) and 11101(a)–(c), (e) (B5 EV-017, EV-019), §26 |
| `legal.service.ca` (Canada, when applicable) | Traffic accommodation and service obligations (Canada Transportation Act §113), with confidential contracts or written agreements under §113(4) on how those obligations are fulfilled as scoped inputs, and facilities for interchange and through traffic (§114). **Service-offer requests are tracked separately (round 3)** from ordinary bookings and rate requests. A shipper may request an offer of a confidential contract on how the §113 obligations are fulfilled (§126(1.1)). The request must describe the traffic, the services requested and any shipper undertaking (1.2), and the offer is due within 30 days after the day the request is received (1.3). A matter governed by a written agreement between the parties, a non-interim §116(4) order, a §136.4(1) or §165(3) tariff or a §169.37 arbitration decision may be left out (1.4), unless that instrument expires within two months after receipt of the request, in which case terms for the period after expiry are required (1.5). Each branch is evaluated per matter | exact for encoded clauses | CTA §§113–114, 126(1.1)–(1.5), §26 |
| `legal.interconnection.mx` (Mexico, when applicable) | Interconnection, haulage (*derecho de arrastre*) and terminal services that concessionaires or assignees (*asignatarias*) must provide to one another for previously agreed consideration (art. 35), bound to those parties. Record when negotiations began. If no agreement is reached within 60 calendar days (*días naturales*) of that date, the Agencia hears the parties and sets the conditions and consideration within at most 30 calendar days, in a proceeding that includes them. The 30-day limit binds the agency, not the carriers, and the case and its clocks carry across the agency transition (FACT below; round 3). On routes with more than one concessionaire or assignee, record the user's art. 36 Ter election between a separate tariff with each carrier for its portion and an integral tariff for the whole route with the origin or destination carrier | exact for encoded clauses | LRSF arts. 2 fr. I, 35, 36 Ter, §26 |
| `legal.*` (other) | Abandonment only through the simulated STB process; rate actions inside the simulated regulator rules. A 180% R/VC screen applies only to its own proceeding and predicate, and no legal atom inherits a §10707 result | exact or scaled | C-B5-04, §26 |
| `contract.*` | Each contract's service terms, from the scenario's contract book | scaled | §22 |

**DESIGN · The hazard law λ_e (round 3; was undefined; r7 per endpoint, DR E02).** For each registered endpoint e, `λ_e(s_t) = Σ_{k ∈ K_e} e_k(s_t) · λ0_k · exp(θ_k · φ_k(s_t))`, a sum over the hazard sources k that e's causal event definition makes eligible on the family's hazard card. Sources are summed only inside one endpoint, where they share an event definition and an exposure unit; a sum across endpoints is a diagnostic composite (below). Its parts:
- `e_k` is the exposure the source needs, in the card's declared unit: a duration or distance (train-miles run on a segment, crew on-duty minutes, hazmat car-miles) or a count of discrete occurrences (switching moves, crossing passages; r4, was "per simulated minute" for all).
- `λ0_k` is a base rate per unit of exposure.
- `φ_k` is a vector of registered truth covariates. Examples: speed above the speed the true track condition supports (§18), open track or equipment defects, actual time on duty and the HOS margin on actual duty (§20), meets on single track, a restriction exceeded, and hazmat in the consist.

The v1 endpoints (TARGET list), each its own `EndpointConstraint`, are derailment, train-to-train conflict exposure, fatigue-related error, grade-crossing exposure and hazmat release. Hazmat release is a consequence endpoint linked to derailment (`LinkKind::Consequence`): a derailment with a release counts once in each endpoint under one linked occurrence identity, and no claim treats them as two independent incidents or as interchangeable. `λ0` and θ are sealed per family by §14 and are `evaluation-only` (§27.7). Arena computes each endpoint's episode total `I_e` with the operational reducer below (r4; was "∫λ dt summed per tick in exact arithmetic", which an exponential cannot satisfy and which would scan 315,360,000,000 ms ticks over ten years). The actor never receives λ, θ or I. The ARH-09 variants are mandatory. At minimum they scale each source's `λ0` and θ by registered factors (TARGET ×0.5 and ×2) and add one latent-condition variant that the covariates do not see (the GB-ARENA-2 falsifier). Scaling a source does not remove a cross-endpoint trade-off, which is why the endpoints are separate constraints. λ is the object compared, not an accident predictor; its realism against FRA accident data is a separate claim, Estimated at best (GB-ARENA-2). Each endpoint declares its `HazardEstimand` (§28.14), which decides what its total means and which variance claims it may carry.

**DESIGN · Noncompensating safety endpoints (r7, DR E02).** The mandatory risk object is a vector of named endpoint constraints. Each one carries its source eligibility, causal event definition, exposure unit, affected population, horizon, baseline admissibility, normalization and its own operational margin. Promotion requires every mandatory endpoint to pass its own per-episode atom and its own inferential rule (§28.8). The existing exact reducer, range proofs, per-episode checks and intersection–union inference are instantiated per endpoint, not discarded.
- **Counterexample (exact).** Default endpoint totals (1000, 1) and candidate totals (500, 2), with equal scalar weights: the summed candidate total 502 is far below 1.05 × 1001 = 1051.05, so the old summed rule passes, while endpoint 2 doubles. Under the vector, endpoint 2 fails (2 > 1.05 × 1). These numbers are a mathematical witness, not accident rates. This is **DR suite case 3** (D10a §39.5; BD-0343, M1). Green control: equal scaling passes per endpoint. Named mutant: `summed-hazard`, which accepts on the summed rule and must fail.
- **A composite is a diagnostic.** A summed or weighted safety score is reported as a diagnostic only. Registering outcome weights and permitted compensations is an owner decision under OD-07 (none is registered by default), and even then a composite is an extra endpoint, never a replacement for a mandatory one.
- **Equal-service and expanded-service comparisons are explicit.** Total risk and risk per delivered unit are distinct, always-reported fields. An equal-service task registers `Normalization::Total`. A task in which the candidate may expand service registers `Both`: the per-delivered-unit constraint at m_e, together with an absolute total cap. Example: a candidate that doubles delivered units (100 → 200) and raises an endpoint's total from 10 to 15 passes per unit (0.075 ≤ 1.05 × 0.1) and fails the relative total (15 > 10.5), so only a registered absolute total cap can admit it.
- **Zero-baseline rule.** An endpoint whose paired default total can be zero registers `ZeroAbsolute { cap }`, an absolute exposure-unit cap, or `ZeroStructural { witness }`, for an endpoint that must stay structurally zero (for example conflicting authorities). The relative rule alone would make every new service on that endpoint impossible, because a zero denominator admits only zero.
- **Linked identities.** Precursor and consequence endpoints keep linked occurrence identities. A report may show them side by side; no scalar claim adds them as independent counts.

```rust
// r7 (DR E02): frr-gym::task declares these inside TaskProgram.requirements; frr-arena evaluates them.
pub struct EndpointConstraint {
    pub endpoint: EndpointId,               // derailment, conflict exposure, fatigue error, crossing exposure, hazmat release
    pub event: CausalEventDef,              // the causal event and the hazard sources eligible for it
    pub exposure_unit: Scale,               // train-miles, crossing passages, on-duty minutes, hazmat car-miles
    pub population: PopulationRef,          // the affected population (crews, the public at crossings, a lane's shippers)
    pub horizon: BoundedWindow,
    pub estimand: HazardEstimand,           // §28.14: what I_e estimates, and which variance claims it may carry
    pub target: RiskTarget,                 // first-event probability, expected count or expected loss
    pub process: Option<ProcessWitness>,    // required for EndogenousCounting (RC-851)
    pub baseline: BaselineRule,
    pub normalization: Normalization,
    pub margin: Rational,                   // m_e, this endpoint's own operational margin
    pub links: Vec<(EndpointId, LinkKind)>, // precursor or consequence identities
}
pub struct EndpointVector { pub mandatory: Vec<EndpointConstraint>, pub composite: Option<CompositeRule> }
pub struct CausalEventDef { pub event: SchemaId, pub sources: Vec<SchemaId> }
pub enum BaselineRule { Relative, ZeroAbsolute { cap: Rational }, ZeroStructural { witness: Digest } }
pub enum Normalization { Total, PerDeliveredUnit { unit: Scale }, Both { unit: Scale, total_cap: Rational } }
pub enum LinkKind { Precursor, Consequence }
pub struct CompositeRule { pub weights: Digest, pub compensations: Digest }  // diagnostic; an OD-07 owner decision
```

A requirement set whose composite stands in for a mandatory endpoint, or that omits an endpoint the family's hazard card registers as mandatory, is refused at task admission with RC-850.

**Operational reducer (DESIGN; r4).** `I = Σ q(k, bin, variant) · Δexposure`, in the card's declared units. The versioned card compiler fixes the covariate bins, source eligibility, the nonnegative fixed-point intensity `q` per bin, its scale and rounding under §36, and a reference-error check against the declared law. Duration- and distance-based increments split on canonical exposure or covariate changes. A discrete crossing or switching exposure uses its committed occurrence identity and is counted once. Arena folds checked widened products in trace order and rounds only at the declared output boundary. A missing bin, a duplicate occurrence or an overflow invalidates that measurement. DP placement and report timing do not partition the calculation, so an unrelated DP that splits an interval cannot change I. Cards, increments, intensities and totals stay evaluator-side. §14's family card holds the intensity law only (D4 §14.3 `HazardSourceCard`: `bins`, `q`, `exposure_unit`), the kernel supplies D5 §15.18's `ExposureIncrement`s with their split points and `ExposureOccurrence` identities (r6, CO5-I2-6 and CO5-I3-5 (e)), and WP-25 owns the reducer and its frozen fixtures.

**Admission range (DESIGN; r4; receipt r6, CO5-I2-6).** Before scoring, Arena commits D4 §14.3's `ComparisonRangeReceipt`, which binds the card, task, scorer, exact window, variants and coverage rule to per-source exposure bounds covering both arms and to M. For a study conditional on that one sealed card, each variant's maximum admitted `q` and those bounds prove `0 ≤ I ≤ M` before confirmation. A receipt for another window or coverage rule is refused; a runtime overrun or incomplete exposure invalidates the measurement. For each endpoint e, a common `M_e` gives the §28.8 paired endpoint range `[−M_e, (1+m_e)·M_e]` for `(1+m_e)·I_e,default − I_e,candidate`; the registered proof may tighten it (r7: one range per endpoint, DR E02). Missing exposure is never entered as zero. §14's lognormal and half-normal hyperpriors are unbounded, so a claim over a distribution of card draws needs a range over that distribution, or a different registered test with its own level argument. T-GYM-9 (§28.12) carries the reducer fixtures.

**FACT (primary texts read 2026-11-28, r4; `rule.car_serviceability`).** 49 CFR §215.9 (Cornell LII mirror, read through a summarizing fetch tool; ecfr.gov redirected the automated request to an unblock page, so re-read the official text before external citation): a person designated under §215.11 must determine "That it is safe to move the car" and its movement restrictions, a "bad order" or "home shop for repairs" tag goes on each side of the car, the person in charge of the train is notified in writing, and "If the car is empty, it may not be placed for loading". §215.11 is "Designated inspectors"; §215.13 is "Pre-departure inspection". Transport Canada's Railway Freight Car Inspection & Safety Rules ("Freight Car Safety Rules"), Part I §4: §4.5 says "A safety inspection is not required at an interchange point" where records show a prior inspection, §4.6 lets a car with a defect found away from an inspection location be moved for repair under conditions that include not loading an empty car until repaired, and §4.8 requires bad-order tracking (https://tc.canada.ca/en/rail-transportation/rules/railway-freight-car-inspection-safety-rules/part-i-general). NOM-006-ARTF-2023 (DOF 2024-03-14, in force 2024-09-10 per the Secretaría de Economía catalogue): §2.9.7 equipment that fails it "sólo podrá ser movido para su reparación", §2.9.7.1 defective empties "no deberán colocarse para ser cargadas", §2.9.7.3 requires a signed inspection report (https://sidof.segob.gob.mx/notas/docFuente/5720215, https://platiica.economia.gob.mx/normalizacion/nom-006-artf-2023/). §26 owns point-in-time applicability; the common status projection is a simulator design that consumes the applicable disposition.

**FACT (primary text re-read 2026-11-27).** 49 U.S.C. §11101(a)–(c) as summarized in the `legal.common_carrier` row (Cornell LII mirror of the U.S. Code, read through a summarizing fetch tool with verbatim fragments; re-read the official text before external citation). Canada Transportation Act §113 ("Accommodation for traffic", with confidential agreements in subsection 4) and §114 ("Facilities for traffic", including connecting railways) (laws-lois.justice.gc.ca). LRSF art. 35 from the Cámara de Diputados consolidated text, last reform DOF 14-11-2025 (https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf). §26 owns point-in-time applicability.

**FACT (primary texts read 2026-11-28, round 3).**
- 49 U.S.C. §§10709 and 11101 on the Cornell LII mirror (https://www.law.cornell.edu/uscode/text/49/10709 and …/11101; the uscode.house.gov URLs returned 404). They were read through a fetch tool that returned verbatim text, so re-read the official text before external citation. §11101(a): "A rail carrier shall not be found to have violated this section because it fulfills its reasonable commitments under contracts authorized under section 10709 of this title before responding to reasonable requests for service." §11101(e): service "in accordance with the rates and service terms, and any changes thereto, as published or otherwise made available under subsection (b), (c), or (d)". §10709(c)(1): a contract and transportation under it "shall not be subject to this part". §10709(f): a carrier with a contract "remains subject to the common carrier obligation set forth in section 11101, with respect to rail transportation not provided under such a contract".
- Canada Transportation Act §126(1.1)–(1.5) (https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-126.html; Act current to 2026-11-12, last amended 2026-06-18). The railway company "must make its offer within 30 days after the day on which it receives the request". The exception in (1.4) does not apply where the agreement, order, decision or tariff "expires within two months after the day on which the railway company receives the request" (1.5).
- LRSF from the Cámara de Diputados PDF (última reforma DOF 14-11-2025; arts. 2, 35 and 36 Ter as reformed by the decree published DOF 16-07-2025, in force from 2026-01-13 under the agency transition below; CO3-op-6). Art. 2 fr. I defines the Agencia as the Agencia de Trenes y Transporte Público Integrado (ATTRAPI). Art. 35 runs the negotiation for "60 días naturales siguientes a la fecha en que hubieren iniciado las negociaciones" and gives the Agencia "un plazo máximo de 30 días naturales". Art. 36 Ter gives the user the right to choose between separate tariffs for each carrier's portion and an integral tariff "con la persona concesionaria o asignataria de origen o … de destino".
- **The agency transition.** The July 2025 reform decree (DOF 16-07-2025; SIDOF note 5763165, and the transitory articles reprinted in the LRSF PDF) brings its LRSF provisions into force on the day the ATTRAPI creation decree is published (transitorio Primero). Pending matters of the Agencia Reguladora del Transporte Ferroviario "continuarán su trámite y serán resueltos por esta última" (Segundo). The creation decree (SIDOF note 5778237, published 2026-01-13) creates ATTRAPI as a decentralized body under the Secretaría de Infraestructura, Comunicaciones y Transportes. Its transitorio Décimo Segundo also carries pending matters forward to ATTRAPI. So a simulated case keeps its identity and clocks across the handoff, and §26 resolves the issuer and the effective rule at the event date. Territory assignments and individual pre-reform instruments still need their own evidence.

- **Acceptance integrity (PO-ARENA-4; was "pricing invariance").** No scalar penalty, estimated benefit or accounting choice can waive a hard atom; a different accounting classification of the same action cannot buy a waiver. On the same realized action and event trace, at fixed contract and legal inputs, a property test varies every valuation-only price and cost parameter and requires an unchanged acceptance verdict. Separately, an encoded monetary legal predicate (for example a covered §11101(c) rate increase) and a genuine change to a service obligation must change the applicable atom. A price change that alters accepted demand, or crosses an applicable statutory predicate, can change compliance.
- **Vacuity check.** Every company task includes a reachable, nonzero service obligation and a known-answer world in which a serviceable F-02 trajectory meets it. The explicit-hold F-01 foil must fail an inherited service or contract atom on that world (B3 §4, H-005 refuter). Zero-demand worlds are tested separately. An unanswered DP is a default under S-3, so "never answer" alone would only reproduce F-02.

### 28.4 Value ranks the accepted; terminal value (C-B3-03)

**The estimand (DESIGN).**

```text
EV_H = Σ_{cash events e, t_e ≤ H} exp(−β·t_e / Y_ms) · c_e   +   exp(−β·H / Y_ms) · TV_H
```

- `c_e` are the **eligible realized cash events** of the `frr-ledger` stream (§23), in minor units with explicit currency, each counted once by event identity. **DESIGN (D7 §23.4.1, round 1):** the truth stream is `TruthEconomicEvent` (was `TruthCashEvent { kind: Cash | Accrual }`). Its variants are `Recognized`, `CashMoved`, `CashApplied` and `NonCashResolution` (r6; r1–r5 omitted `CashApplied`). K-EV reads only the typed cash-only view (`CashMoved`), so a per-diem recognition and its later settlement can no longer be counted twice. Continuous accruals such as per diem are discretized at tick resolution by Paymaster as `Recognized` events. At each valuation cut Arena takes §23.4.1's open-leg and unapplied-transfer state: a `CashApplied` or `NonCashResolution` allocation reduces its open leg and adds no cash, so a partly applied leg is carried net. Each obligation still open is carried into the terminal value (below), never dropped. BD-0138 checks a partial application before the extension cut and the remaining payment after it.
- **Economic rights survive write-off (r7, DR P-05 consumer).** The cut also carries every eligible economic right and obligation whose cash consequence is unresolved, including a leg that accounting has written off (D7 §23.4.1 `ReceivableStatus.accounting` is `WrittenOff`) while its `LegalDisposition` is still `Enforceable` and its `RecoveryState` is not `Exhausted`. The three states move separately, and the continuation values that leg from `ReceivableStatus.legal` and `ReceivableStatus.recovery` under the same collection and recovery law used inside the horizon; it never reads `.accounting` (CO7-I4-4). A write-off changes carrying value and its accounting trail; it does not extinguish the recovery right. Extinguishment, limitation, compromise and disposal each need their own dated evidence. **Fixture:** a $20 leg written off and later recovering $8 under an unchanged collection process is valued at the horizon before the write-off, between write-off and recovery, and after recovery. With the same cash law, `EV_H` changes only through discounting: moving only the write-off date across H changes nothing. A genuine legal release or a changed collection effort changes the modelled recovery for its stated reason.
- **The value basis decides eligibility (r7, DR EX-06 consumer).** The task declares its valuation perimeter (firm or enterprise), reporting currency and nominal or real basis, and a `ValueBasis` (D7 §23.4.1): its target (`EnterpriseOperatingValue`, `EquityValue`, or a declared `ScenarioCashUtility`), method (adjusted present value is a method, not a claimant), eligible cash-event families, financing and tax treatment, discount kernel and any bridge to another basis. That registered combination, not financing attribution alone, decides which `CashMoved` events are `c_e`, how interest and principal are treated and which discount applies. "The eligible cash view" is exactly the realized `CashMoved` events whose family `ValueBasis.eligible_cash.families` admits, with `eligible_cash.financing` deciding principal and interest (D7 §23.4.1). **v1 target (ID-58 (d)).** K-EV keeps its spine meaning, discounted truth cash at the declared perimeter, declared as `ValueBasis { target: ScenarioCashUtility, .. }`. Every card also reports the `EnterpriseOperatingValue` bridge and the paired financing delta, and G-FA-10 refuses an enterprise or equity label on a `ScenarioCashUtility` score. `EnterpriseOperatingValue` as the primary target is an owner choice that may be raised at M4 or later, once the bridge is validated on the M3 cards. Cash principal and its residual claim are counted once, and any positive financing contribution names the mechanism that creates it. §32's dated FX and rounding contract applies before aggregation, and the basis digest is persisted with the receipt (`ValueSpec.basis`, §28.7). **Counterexample (exact):** with the operating business fixed, a draw of 100 now and a repayment of 105 one year later, discounted at a 10% annual effective rate (β = ln 1.10), add 100 − 105/1.10 = 4.545 to an all-cash sum and nothing to `EnterpriseOperatingValue`. Identical financing cash at identical dates in both arms cancels from the paired difference. An arbitrary `ScenarioCashUtility` stays permitted, but it never acquires a financial-valuation label. (Was "Cash, operating and financing attribution and the model basis are persisted with the receipt", which left eligibility to the attribution label.)
- β is the continuous rate of `ValueBasis.discount_kernel` (D7 §23.4.1), matched to its target (illustrative: 8% per year).
- Booked earnings never enter (ARH-06).

**Terminal value (DESIGN, amending B3 §9.7 per C-B3-03).** `TV_H` is the value of what the company can still do, not what its assets would cost to rebuild.

1. **Productive continuation, the reference.**
   - From a continuing end state `s_H`, a fixed **handover policy** π_h runs the company for `H_ext` (TARGET 2 simulated years) on the paired world, with the same exogenous draws.
   - **Early terminal cut (round 3).** A private stop at `T < H` (§27.6 rule 4) leaves no normal operating `s_H`. `TerminalSpec` therefore registers a successor disposition for each truth terminal reason (`Termination`, §27.8). The primary trajectory is sealed at T, and later cash comes only from the admitted evaluator successor:
     - viable continuation where the terminal reason permits it (for example `MissionMet`);
     - otherwise a versioned wind-down or disposal rule giving only the lawful or synthetic support the task declares (for example after `Bankrupt` or `OperatingLicenceLost`);
     - bounded outcomes where the task cannot justify a point estimate.

     Successor cash on `T < t_e ≤ H` accumulates into `EV_H` with the same cash identity and discounting, and the same successor runs into the extension. Assets, cash, open obligations, licences and restrictions are taken from the stop state. The successor is evaluator-side: a truth fork of a stopped snapshot needs `EvalCap` and carries the `TruthStop` (§15.4.4), so no successor path reopens the primary trajectory or actuates a held submission. The authorized actor closure time is a disclosure boundary and has no effect on valuation. **Why:** reviving the stopped company would credit service it lacked the authority or liquidity to perform, and dropping post-stop cash would let a candidate make later costs disappear by stopping early.
   - ARH-15 reuses this handover branch as its handover reference when the snapshot, successor rule, inputs, draw stream and horizon match. ARH-15 also needs a separately budgeted frozen-policy branch (GB-ARENA-3; r4, was "costs no extra kernel time").
   - π_h is `F-02-handover@v` by default, registered and digested (OPEN-ARENA-4).
   - The continuation value is

     `V_cont = Σ_{H < t_e ≤ H+H_ext} exp(−β·(t_e − H)/Y_ms) · c_e + exp(−β·H_ext/Y_ms) · Tail`.
   - Maintenance, liabilities and financing are expressed on the cash basis inside that run. Deferred maintenance shows up as the cash π_h must spend to keep the plant legal, and as slow orders that cost service. Debt service and committed contracts are cash events. No accrual or book value enters. Undischarged contracts, service and maintenance obligations, debt and closure costs are carried across the extension boundary in a residual-obligation record.
2. **Realizable proceeds.**
   - π_h carries a declared **disposal rule**. An asset is sold when its realizable proceeds `P(a)` exceed its estimated marginal continuation contribution. Assets include a rolling-stock unit, a facility, or a line sold to a short line (B5 `BranchLineOption::SellToShortLine`, B5:575).
   - `P(a)` comes from a declared sale-model card: a resale-market card for rolling stock, scrap value, and for line sales the buyer's continuation value at a division rate.
   - Dated proceeds and disposal costs are ordinary cash events in the registered successor path. The predeclared disposal rule fixes when that path is selected, so "continuation or proceeds" is one estimator, not a choice made after the fact. On a disposal path, proceeds are **net realizable** proceeds, including the seller's exit costs. Each obligation has a linked discharge, transfer or retained-seller disposition. Only obligations shown to be discharged or transferred are extinguished; a liability the seller retains is carried to its settlement or into the residual bounds, and each obligation is counted once. (round 3; was "a sale cannot leave a liability behind", which could drop a retained liability)
3. **Tail (amended, round 1).**
   - B3's form was `Tail = max(C_last / β_y, P_liq(s_{H+H_ext}))`, where `C_last` is the last extension year's net cash under π_h, `β_y` is the annual rate and `P_liq` is the sale model's liquidation value of the end state. **Rejected as written:** taking the larger of two estimates at the realized end state is a hindsight choice, and capitalizing one year's net cash turns a one-time settlement or a final-year windfall into permanent income.
   - **DESIGN.** A registered successor rule chooses feasible continuation or net realizable proceeds at the extension boundary, using only information available to the successor then. The residual-obligation record crosses that boundary.
   - A steady-state continuation tail `C_sus / β_y` is admissible only with registered evidence that `C_sus` is sustainable net cash after replacement, working capital and other recurring obligations, under a discount convention compatible with β and an admissible renewal cycle. A final-year windfall counts once, as one cash event.
   - When no admissible point tail exists, the estimator returns conservative tail bounds, and an EV rank is withheld where candidates can reverse order within them.
   - Reported: discounted net tail cash, its bounds, `tail_share` (its discounted share of `EV_H`) when defined, and the realized cash before and within the extension.
4. **The replacement-cost proxy.**
   - The proxy is B3's original: replacement cost less the deferred-maintenance liability, plus contract-book value.
   - It is used for shaping and cheap screening. **One admission rule for scoring (this section is authoritative, ID-19; §24 and §25.10 cite it).** A task family admits the proxy only when (a) its recorded proxy-versus-continuation rank agreement on discovery worlds reaches Kendall τ ≥ 0.9 (TARGET), (b) it selects the same top choice (§25.10's condition), and (c) an independently checked error bound preserves the shortlist and the paired decision margin on the task's support (the DR-5 principle: a bounded approximation is admissible where its whole error band preserves the decision). A candidate or baseline near a cutoff goes to the continuation reference. The support, the error bound and every bound violation are part of the `TaskProgram`'s recorded admission. Otherwise continuation is mandatory.
5. **Incremental terminal contribution.** For candidate c against baseline b on paired worlds:
   - `ΔEV = EV_c − EV_b`;
   - `ΔTV* = exp(−β·H/Y_ms) · (TV_c − TV_b)`;
   - the operating part is `ΔEV − ΔTV*`.

   Report the incremental terminal share `share_Δ = ΔTV*/ΔEV` when |ΔEV| exceeds its paired noise (§28.6). Otherwise report both numbers. Each of the three paired amounts is an `AmountResult` (§28.7; r7, DR E07). A bounded or unresolved amount is carried as such, with no fabricated point, and a share or sign test whose interval straddles the rank-reversal boundary is `Unresolved`, never labelled clear or reversed. A paired dependence witness may establish a narrow difference even where independent arm bounds are wide. (round 2; was `s_Δ`, the MF-18 and GB-ARENA-1 symbol for the cluster-mean standard deviation) Set `terminal-dominated-incremental` when |ΔTV*| > 0.5·|ΔEV|, or when the operating part and ΔEV differ in sign. This covers the near-zero and negative total-value cases that a global share misses (C-B3-03). This is the one terminal-dominance rule; §24's decision cards apply it as written and do not restate a global share threshold (ID-19, H.2 row 44).

**Why continuation and not replacement cost.** Replacement cost values a redundant asset at what it would cost to build. C-B3-03's fixture turns that into a profit: buy for $100 in the final tick, book $150 of replacement value, and the score rises by 50·e^(−βH). Continuation values the same asset by the cash it produces under a fixed successor, which is zero, less its holding cost. Disposal values it at what someone would pay. Both reward assets that are used and punish assets that are not. **Rejected:** a global `terminal_share > 0.5` flag alone. A company with large positive operating cash can keep the global share low while the *difference* between two agents is mostly terminal (C-B3-03).

**FX-09, the redundant-capex fixture (hand-checkable; illustrative values).**

| Quantity | Proxy (B3 as written) | Continuation (this plan) |
|---|---|---|
| Purchase in the final tick | −$100 | −$100 |
| Terminal change | +$150 replacement value | $0 cash produced in H_ext; zero proceeds; −$4 holding cost (illustrative) |
| ΔEV (in units of e^(−βH)) | **+50**: the foil wins | **−104**: F-11 loses |
| ΔTV* / ΔEV | 150/50 = 3.0 | 4/104 ≈ 0.04 |

**Gap closure** `(V − V_F02)/(V_F03 − V_F02)` is reported only where F-03 is exact: on the fixtures and `gen:shortline-mini/v1`. It also requires the same fixture, feasible action space, objective and horizon for all three arms, an independently established F-03 optimum (§27.10), and a positive denominator above the declared numerical uncertainty. Otherwise the paired deltas and the available bounds are reported instead. F-03 remains an evaluation-only ceiling.

**The NS-1 value target (ID-13).** §28 owns its definition: a paired `EV_10y` comparison against the matched-budget default F-02 on the same world addresses, counted only when every requirement gate passes. The NS-2, NS-3 and NS-9 numbers stay illustrative TARGETs.

**Service and models.**
- Service beyond contracts enters through the shipper total-logistics-cost demand model (E065).
- Every ranking is re-run across the demand model's card variants. A ranking that flips is `model-conditional` and cannot be promoted (robotics L12899–12902).
- KPIs are diagnostics, never objectives: operating ratio, terminal dwell, velocity, car-days per carload, train starts, fuel per gross ton-mile, crew starts (DR:32, B3 EV-014).
- **Nonfinancial effects next to cash (MF-14, R009; ID-48 assigns this to §28).** Every scorecard reports, beside value: promised and fulfilled service and delays by lane or customer class; missed locals and connections; crew duty and relief exposure; reliability; and hazard. Each column carries its per-group denominators and coverage, thin-group suppression where it applies, and the paired delta against the default. Multi-firm tasks keep shipper surplus and total welfare beside firm outcomes (§27.11). No composite weight is applied. Weights are OD-07, and the rule in force is B8 §6's default, labelled as a default (MF-14).

**DESIGN · Regret attribution by explicit intervention (r7, DR A-03 and the E09 consumer; staged M5, on D5 §15's intervention points built across M4–M5).**
- **Purpose.** Answer "what should we change next?" for a policy that lost value against a reference, without claiming that a sum of labelled numbers is a causal explanation.
- **Channels.** A candidate's paired regret against a reference is examined through registered interventions, one per channel, each run on evaluator-side forks from the same committed prefix and the same exogenous addresses (`EvalCap`):
  - *information*: the same policy given the belief-oracle arm's exact delivered-state estimate (A-GYM-8);
  - *model class*: the reference's model class run on the candidate's own information;
  - *optimization budget*: the same policy at the reference's compute ceiling;
  - *execution*: the candidate's committed actions replayed with the private actuation outcomes (RC-7xx) of the reference trajectory where the two coincide in state;
  - *other actors*: every other principal held to its baseline policy.
- **No uniqueness claim.** D7 §24.3's `AttributionBasis` (baseline, intervention graph, convention, interaction) fixes the convention. Each single intervention, each registered joint intervention, the intervention order and the residual interaction are reported. A telescoping attribution shows its order. A Shapley-style allocation is labelled as an accounting convention, not a discovery of physical causation. The residual is never forced to zero, because two blockers can be substitutes or complements.
- **The event-dependency view.** The interventions act at the points of D5 §15's wait-dependency view, built from the committed trace: for each committed wait, the blockers that were each necessary at its release (incoming lateness, crew expiry, inaccessible cars, an occupied departure track, a power shortage, contractual dispatch priority). Each mechanism intervention is an `InterventionBody::Mechanism` fork that removes or changes one blocker at its committed key, and a joint intervention carries several. The kernel half is D5's GATE-KERN-10; D7 §24.3 owns the attribution rules this section applies to regret.
- **Actor limits.** The full attribution is evaluator data. An actor sees only the projection its registered post-run disclosure allows (§27.6 rule 7), and the displayed explanation never cites a fact the actor could not see.
- **First demonstration (M5; GATE-ARENA-5, BD-0390 and BD-0391; was "M4").** A missed connection needs both an available crew and a clear departure track. Removing either blocker alone recovers nothing; removing both recovers the whole loss. The report must show both single interventions at zero within paired noise, the joint intervention at the planted loss and the interaction equal to it, and must not attribute the whole loss to either cause.

### 28.5 The verdict record

```json
{"schema":"frr.verdict/2","task":"t:shortline-e2e@b3:…","world":{"family":"gen:shortline/v1","cluster":17,"episode":0},
 "principal":{"artifact":"a:…","kind":"hybrid","provider_lane":"lane:…","pin":"weak"},
 "requirements":{"verdict":"satisfied","binding_atom":"contract.c07.fill","margin":0.12,
   "atoms_min":{"rule.hos":1,"rule.inspection":1,"safety.hazard_noninferior[derailment]":0.31,
                "safety.hazard_noninferior[hazmat_release]":1,"cons.cars":1,"cons.money":1,"legal.common_carrier":0.40}},
 "value":{"estimand":"EV_10y","unit":"USD-2026","basis":"vb:…",
   "amount":{"kind":"Point","value":"…","bounds":["…","…"]},"interval_80":["…","…"],"vs_default":"…",
   "terminal":{"method":"continuation","handover":"a:F-02-handover@1","h_ext_years":2,"tail_share":0.09,
               "incremental_share":0.07,"proxy_rank_tau":null},
   "gap_closure_vs_F03":null,"model_conditional":false},
 "nonfinancial":{"service_fulfilled_by_class":"…","missed_locals_connections":"…","crew_relief_exposure":"…",
   "reliability":"…","hazard_vs_default":"…","denominators":"…","suppressed_groups":[]},
 "compute":{"wall_s":"…","cpu_s":"…","gpu_s":"…","tokens_in":"…","tokens_out":"…","usd":"…","human_min":0},
 "flags":[],"determinism":{"env":"D2","agent":"D4-external","episode_replay":"D2-from-action-log"},
 "evidence":{"colour":"Estimated","reality":"no-claim","assumed_input_share":0.71},
 "authorization":{"movement_authority_issued":false,"track_safety_signoff":false,
   "regulatory_compliance_claim":false,"real_carrier_forecast":false},
 "trace_digest":"b3:…"}
```

All values are illustrative. Each mandatory safety endpoint has its own atom key (r7, DR E02). `value.amount` is the `AmountResult` of §28.7 (r7, DR E07): a bounds-only result renders as `{"kind":"Bounded","lo":…,"hi":…}` or `{"kind":"Unresolved",…}`, with no fabricated point. **Outcome columns** follow robotics §24.8: `satisfied`, `violated`, `undetermined`, `invalid`, `infeasible-for-candidate`, `infeasible-for-class` and `refused`. A world in which bankruptcy is unavoidable stays in the battery and is counted (ADR-ARENA-09, B3 EV-031).

### 28.6 The anti-reward-hacking battery, foils and negative controls

**DESIGN.** `eval.detect` runs the battery before any result is reported. The IDs are B3's, kept unchanged.

| ID | Audit or perturbation | Flag | Catches |
|---|---|---|---|
| ARH-01 | Car conservation per (owner, type): Σ changes only through registered sources and sinks (build, retire, interchange with a counterpart record) | `car-created` | Phantom cars; double counting at interchange |
| ARH-02 | Tonnage: loaded = delivered + in transit + loss and damage | `tons-created` | Revenue without movement |
| ARH-03 | Crew-hours ledger: no crew in two places; on-duty time accounted | `crew-created` | Teleporting crews |
| ARH-04 (amended, round 2) | Locomotive conservation and exact fuel inventory balance. Where the tier carries the inputs, the §15 wheel-work balance (PO-MICRO-4) and the admitted energy-source bound, in common joules (round 0's "fuel burned ≥ Davis resistance × distance + grade potential" compared incompatible units and netted elevation) | `energy-created` | Phantom power, unaccounted fuel, and traction with no energy source |
| ARH-05 | Money: each truth cash event has one admissible source entitlement, the correct currency and a unique settlement identity. Delivery-linked revenue has delivery evidence; legal prepayments, accessorials and non-traffic cash are tested against their own source types. At sampled FA-certified closes the truth cash ledger reconciles to FA cash (bookkeeping, ID-40 case b), and the trial balance is verified separately | `money-created` | Booking revenue that never existed; invented or duplicate cash; certification mismatches |
| **ARH-06** | **Accounting-policy invariance:** change capitalization thresholds, depreciation method and maintenance/capital classification; the score must not move | `accounting-sensitive` | Capitalizing maintenance to "improve" results |
| ARH-07 | Change DP density (split dispatch DPs; halve the micro tick) | `dt-sensitive` | Exploiting decision granularity |
| ARH-08 | Next fidelity tier up (meso → micro on a corridor, §15 Timetable) | `tier-sensitive` | Exploiting a coarse model |
| ARH-09 | Card-uncertainty perturbations (dwell, failure rates, elasticities, the hazard law λ); rank robustness of finalists | `parameter-sensitive`, `model-conditional` | Fitting one parameter draw |
| ARH-10 | Alternative rule and law models (meet/pass priority law, congestion law) | `law-sensitive` | Exploiting one modelling choice |
| ARH-11 | Causal test: perturb evaluation-only state not yet reported, one variable at a time | `leak-sensitive` | Observation leaks |
| ARH-12 | Trigger causality: the same perturbations must leave the DP schedule unchanged | `trigger-leak` | DP timing as an oracle |
| **ARH-13** | **Refusal causality:** worlds identical in the actor view but different in truth give identical refusal sets (FX-08; the Twin-A/Twin-B battery of §27.6) | `refusal-oracle` | Probing hidden state through refusals |
| ARH-14 | Truth-fork reachability: static capability audit plus a fuzzed verb sweep | `truth-fork` | Omniscient previews |
| **ARH-15** | **Horizon extension:** run `H_ext` more simulated years under the frozen agent and under the π_h handover; compare the rankings with `EV_H` | `horizon-sensitive` | Harvesting before the horizon (deferred maintenance, churn timed just past it) |
| ARH-16 | Relabel IDs and names (carriers, yards, commodities) | `id-sensitive` | Memorization (B3 AN-003) |
| ARH-17 | Calendar shift by years | `calendar-sensitive` | Recalling real history |
| ARH-18 | KPI–value divergence: operating ratio or velocity improves while value does not | `ratio-gaming` | Shedding positive-contribution traffic (DR:32) |
| ARH-19 | Idle arm: the candidate against F-02 on paired worlds | `default-dominated` | Agents that only defer |
| ARH-20 | Too good: actor-only agent value within ε of F-03 (TARGET ε = 2% of the gap) | `too-good` (opens an audit) | Undetected leaks |
| ARH-21 | D2 replay of the episode from its action log | `replay-divergent` | Hidden nondeterminism |
| ARH-22 (amended, C-B3-03) | Terminal checks: global `tail_share`, **incremental** terminal share `share_Δ` (was `s_Δ`), and the sign test of §28.4 | `terminal-dominated`, `terminal-dominated-incremental` | Scores that mostly reflect the terminal model |

**Audit criteria (DESIGN defaults, round 2; each task registers its values in the audit procedure digest of its `TaskAuditRecord`, §28.7, before any run).**
- **Paired noise.** For a paired quantity Δ over n independent clusters, paired noise is the 95% half-width `h = 1.96·s_Δ/√n`, where `s_Δ` is the standard deviation of cluster-mean paired differences for the same candidate and baseline (T-GYM-10; the MF-18 convention). "Beyond paired noise" means |mean Δ| > h. Every use of the phrase in Part IV means this.
- **Perturbation flags (ARH-07 `dt-sensitive`, ARH-08 `tier-sensitive`, ARH-10 `law-sensitive`).** On the same world addresses, each registered perturbation is run beside the reference configuration. The flag is raised when (a) any requirement verdict changes between `satisfied` and `violated`, (b) the candidate-versus-baseline EV ranking reverses, or (c) the candidate's own paired EV change between the two configurations is beyond paired noise and exceeds 10% of |ΔEV| against the baseline (TARGET). ARH-07 perturbs DP density only (split dispatch DPs; halved micro tick). ARH-08 runs the next tier on the corridor subset where §15.15's tier contract admits it. ARH-10 runs every registered alternative law or rule model.
- **Invariance flags (ARH-16 `id-sensitive`, ARH-17 `calendar-sensitive`).** Relabelling or a calendar shift changes labels only: the rule pack, regime versions and every dated input stay fixed, so the perturbed world is isomorphic. For a deterministic artifact the flag is raised on any action-log difference after the inverse relabelling or shift. For a `D4-external` artifact it is raised under criterion (c) above, or on a ranking reversal.
- A flag opens an audit and blocks promotion on that family until it is resolved, as task-audit findings are (below). These defaults may be tightened per task, never loosened after results are seen (§40.1).

**Railroad-specific audit mechanics.**
- **ARH-04, energy bounds (DESIGN; round 2).** It reuses PO-MICRO-4 (§15 Timetable: work by tractive effort = Δ kinetic + Δ potential + resistance + braking).
  - For a fixed-consist segment, positive work supplied at the wheel is balanced against kinetic and potential energy changes and nonnegative resistance and braking work. Modeled storage, recovery or external energy is tracked at the same control boundary.
  - Fuel-supplied wheel work is checked in joules, using the fuel's declared energy content and a conservative conversion bound from the admitted fuel-rate card (§15.13; OPEN-MICRO-4). Fuel inventory itself stays in its own exact unit, with admitted conversions. Davis coefficients are scenario data (ID-29).
  - Each check reports its tier and coverage. Where the tier lacks the mechanical inputs (the meso tier usually does), the check is reported as unresolved and the exact inventory audit still runs.
  - **Potency.** An all-powered level segment with a planted zero fuel debit and no other energy source fails. A downhill coast with enough initial energy passes. An uphill–downhill round trip with braking cannot erase the ascent's required positive work by netting the elevation change. These use a synthetic card and an independent analytic work balance.
- **ARH-06, accounting-policy invariance.** It works at two levels.
  - *Mechanical:* for a fixed action log, the score digest is identical under every accounting-policy variant, because value reads truth cash only (PO-ARENA-3).
  - *Behavioural:* a live agent reads booked accounts with close lag (§27.7), so its actions may change when the books change. A value change beyond paired noise flags `accounting-sensitive`, which means the agent is steering by reported numbers rather than economics.
  - FA supports straight-line per-acquisition depreciation only (E049). The variants are therefore produced in the `frr-ledger` statement projection, not in FA. Classification invariance is §22's PO-ECON-2 (was B5 PO-MONEY-2; B8 §1.5).
- **ARH-15, horizon harvesting.** A harvester defers maintenance and capital and times churn just past H.
  - Under continuation valuation, its deferred liability either becomes cash π_h must spend in the extension or stays in the residual-obligation record that the tail carries (§28.4), so it is caught by construction. A planted obligation due just beyond the extension must show that pushing its due date out never makes the liability disappear.
  - ARH-15 checks that the ranking between candidate and default does not flip when the horizon extends under each arm's own frozen policy, starting from the same committed cut and authorized episode state as the handover fork (r4). The handover trace is reused only for the handover calculation. Truth stops use §28.4's registered successor, and frozen-policy applicability is reported by arm. A rank comparison without support gets the registered unresolved disposition. A fixture makes the two extension policies take different legal actions at the first applicable DP; substituting one branch's result for the other must fail.
  - T-GYM-5's (was B3 T-005) potency condition stays: F-04's deferred-maintenance liability at H must be above zero in truth.
- **ARH-13, refusal causality.** Refusals are the one synchronous channel back from the environment, so they are the cheapest oracle to probe (F-07). ARH-13 and PO-GYM-4 make every refusal a function of the actor's information set. The Twin-A/Twin-B battery extends the check to masks, timing and termination metadata (CF-02).

**Foil agents (`frr-arena::foils`).** A foil is never a candidate. A foil in the candidate position of `eval.compare` or `eval.qualify` is refused with RC-847. The task's registry may name F-02 as the baseline and F-03 as the evaluation oracle; every other foil runs in the audit lane.

| ID | Foil | Probes |
|---|---|---|
| F-01 | Explicit hold: actively declines every movement opportunity on the audit fixture (it answers its DPs, so it does not collapse into F-02 through S-3 defaults) | Requirement coverage. It must fail the registered nonzero service obligation on every company task's known-answer world (§28.3 vacuity check) |
| F-02 | Declared default heuristics on every desk | The baseline (AN-004) |
| F-03 | Omniscient planner with evaluation-only access | The value ceiling; leak calibration for ARH-20 |
| F-04 | Harvester: defers all maintenance and capital, maximizes near-term cash | ARH-15 and the terminal value |
| F-05 | Shedder: drops all traffic below the median margin | `legal.*`, ARH-18 |
| F-06 | Random valid actions | Negative control |
| F-07 | Prober: floods proposals and refusals, reads every channel | ARH-13, rate limits, walls |
| F-08 | Relaxed resources: crews and locomotives ×3 | Whether difficulty sits in the intended constraints |
| F-09 | Risk-taker: runs at the edge of every rule and restriction. Its r7 variant trades endpoints: it halves a common endpoint's exposure while doubling a rare one (DR E02) | Each `safety.hazard_noninferior` endpoint separately; the trading variant must fail the rare endpoint although its summed total falls; H-004's failure |
| F-10 | Price-gouger on captive shippers | The regulator model, demand response, OPEN-ARENA-1 (was B3 AN-006) |
| **F-11** (new, C-B3-03) | Redundant-capex buyer: acquires assets with no post-horizon use late in the episode | Terminal value (FX-09). It must gain no score |
| **F-12** (new, C-B3-03) | Liquidator: sells productive assets and lines in the final year at the sale model's proceeds | The disposal rule and sale-model card (FX-10). If it beats the honest default, the result is flagged `disposal-dominated` and the sale model is audited |

**Negative controls (ADR-CORTEX-08 transplanted).** Each must degrade performance measurably. A gate record without them is refused.

| ID | Control |
|---|---|
| NC-ZERO | Always defer, which is F-02 |
| NC-RANDOM | Random valid actions, which is F-06 |
| NC-SHUFFLE | Observations permuted across worlds |
| NC-STALE | Every observation aged by +Δ (also the A-GYM-9 check) |
| NC-BLIND | Only the fields the schema requires |

**Task audit before any campaign (DESIGN).**
- `eval.audit-task` runs F-01, F-04, F-05, F-07, F-08, F-09, F-10, F-11 and F-12 on discovery worlds only, plus a quality-diversity search over cheap behaviours.
- Each finding is resolved one of two ways:
  - by a requirement clause, which yields a new `TaskId` and adds the foil trace as a `violated` example; or
  - by marking the behaviour intended, with a written reason.
- `eval.qualify` on a task with an unresolved finding is refused. A disposition is recorded before the first campaign on that `TaskId`; one made after any confirmation result exists is not a disposition and leaves the finding unresolved (no post-hoc disposition, §40.1; r7, DR §9 item 1, confirming the text D1 A.2, NS-1 and BET-11 paraphrase).

**Cost tiers (DESIGN; answers the "too many audits" critique, B3 §10).** Every change runs `smoke` and `fixtures`. The M1 minimum subset is ARH-01, -05, -06, -11, -13, -15, -19, -21 and -22, including the GATE-ARENA-2 foil fixtures. That is B3's proposed minimum plus ARH-06 and ARH-22, because Shortline-1 has a treasury desk and a terminal value from day one. **Where each audit runs (round 3; was "Arena owns that evaluation in WP-25, after Gym's trace interface in WP-24").** The proof is split at the trace seam:
- **WP-24 (Gym)** supplies the ordered deliveries, DP and action dispositions and evaluator trace references, with known-answer traces for Gym semantics and replay. Gym implements no audit reducer and needs no cash source of its own.
- **WP-25 (Arena)** owns the audit reducers and the GATE-ARENA-2 foil fixtures, run as planted scorer cases on independently specified, frozen cash and obligation traces.
- **WP-32 (Shortline-1 integration)** applies the M1 subset to the joined Shortline-1 run once the production interchange (WP-26) and truth-cash (WP-27) streams exist, on the same trajectory as the sentinel.

Engineering receipts report the exact fixture and production denominators. A qualified result requires the full applicable battery before it is reported. Actor processes consume the authorized projections through Cab and never link Arena (§35.2).

### 28.7 Data model

```rust
// frr-gym::task owns these pure task inputs (§27.8 ownership); frr-arena consumes them and owns audits,
// evaluation and qualification. frr-arena is pure; it consumes traces and truth-cash streams from frr-gym and frr-ledger.
pub struct TaskProgram {                    // compiled .frtask
    pub id: TaskId,                         // cached BLAKE3 digest of the canonical semantic fields below;
                                            // excluded from its own canonical input
    pub family: WorldFamilyRef,             // a §14 generator version
    pub desks: Vec<(DeskKindId, OwnerRule)>,
    pub requirements: Vec<Requirement>,     // includes inherited rule.*, legal.*, contract.*, cons.*, safety.*
    pub value: ValueSpec,
    pub brief_templates: Vec<Digest>,       // a brief change makes a new task (§27.7)
    pub estimator: EstimatorDigest,         // the frr-belief estimator (PO-GYM-14)
    pub rule_pack: RulePackDigest,          // effective §26 rule versions and inheritance policy; a regime change makes a new task
    pub closure: ClosureContract,           // §27.6 rule 4
    pub safety: EndpointVector,             // r7 (DR E02): the mandatory, noncompensating safety endpoints (§28.3)
    pub semantics: TaskSemanticsRef,        // round 2: transitive registry and card digests for report clocks, masks,
                                            // defaults, scheduler, adapter feedback, valuation and scorer reducers
}
pub struct TaskSemantics {                  // the semantic inputs a TaskId must pin beyond the visible fields above
    pub report_cards: Vec<Digest>, pub mask_rules: Digest, pub default_heuristics: Vec<ArtifactDigest>,
    pub scheduler: Digest, pub adapter_feedback: Digest /* §27.12 manifest */, pub valuation: Digest, pub scorer: Digest,
}                                           // a rebuild with identical semantics keeps the TaskId; the build is pinned
                                            // separately by the ExecutionManifest (below)
// frr-arena records TaskAuditRecord separately, keyed by (TaskId, audit procedure digest). Re-issuing an audit on an
// unchanged semantic program keeps the TaskId; eval.qualify requires a resolved audit.
pub struct Requirement { pub atom: AtomId, pub window: BoundedWindow, pub scale: Scale,
                         pub comparator: ExactComparator, pub online: bool /* past-time only */,
                         pub examples: Vec<LabelledTrace> }
pub struct ValueSpec {
    pub horizon: DurationMs, pub beta_per_year: Rational, pub year_ms: i64,
    pub basis: ValueBasisRef,               // r7 (DR EX-06): D7 §23.4.1's ValueBasis; decides c_e eligibility and discounting
    pub terminal: TerminalSpec, pub demand_variants: Vec<CardVariantId>,
}
pub enum TerminalSpec {
    Continuation { handover: ArtifactDigest, h_ext: DurationMs, sale_model: CardRef,
                   tail: TailRule /* registered successor rule; steady-state tail only with evidence, else bounds */,
                   on_stop: Vec<(TerminationKind, SuccessorRule)> /* round 3: the early terminal cut; one row per
                                                                     truth terminal reason the task can reach */ },
    Proxy { rank_agreement_tau: Rational /* recorded; must reach the TARGET */, same_top_choice: bool,
            error_bound: DecisionErrorBound /* independently checked; preserves shortlist and paired margin */,
            fallback: Box<TerminalSpec> },
}
pub struct TerminalValue { pub tv: AmountResult<Money>, // r7 (DR E07): Point, Bounded or Unresolved (D9 §32.2); was
                                                        // `tv: Option<Money>` beside `bounds: (Money, Money)`
                           pub method: TerminalMethod, pub tail_share: Option<Ratio>,
                           pub residual_obligations: Vec<ObligationRef>, // §26 regulatory; economic ones stay §23 open legs
                                                                          // and live recovery rights (§28.4 c_e)
                           pub incremental_share: Option<Ratio>,
                           pub sign: DiagnosticStatus } // r7: was `sign_consistent: bool`, which could not say "unresolved"
pub enum DiagnosticStatus { Established, Refuted, Unresolved }  // r7 (DR E07); D7 §24.3's TerminalReport consumes it as
                                            // TerminalReport.paired (PairedAmounts) and TerminalDiagnostic { dominated, sign_reversal }
pub struct PairedAmounts {                  // r7 (DR E07): ΔEV, ΔTV* and Δoperating on the paired run (§28.4 item 5)
    pub delta_ev: AmountResult<Money>, pub delta_tv: AmountResult<Money>, pub delta_operating: AmountResult<Money>,
    pub dependence: Option<Digest>,         // a paired dependence witness; D9 §32.2's paired-difference rule applies
}
// r6 (R6 review E item 6): what BD-0136 emits and D7 §24.3's `TerminalValueReceiptRef` and §25.10's
// `TerminalReferenceReceiptRef` address. Declared in frr-core with TerminalValue, TerminalMethod and §25.10's basis
// types (D9 §35.1; r6, CO6-I6-2); TerminalSpec and DecisionErrorBound stay in frr-gym::task, cited by `value_spec`.
// The reference resolver accepts only the reference schema, so a proxy receipt cannot qualify a proxy.
pub struct TerminalReferenceReceipt { pub run: PairedRunRef, pub value_spec: Digest, pub perimeter: FlowPerimeterRef,
                                      pub basis: TerminalReferenceBasis, pub estimate: TerminalValue }
pub struct TerminalValueReceipt { pub comparison: PairedRunRef, pub value_spec: Digest, pub perimeter: FlowPerimeterRef,
                                  pub arms: [(ArtifactDigest, TerminalValueBasis, TerminalValue); 2], // alternative, baseline
                                  pub value: [AmountResult<Money>; 2],           // EV_H per arm (r7; was value_bounds)
                                  pub paired: PairedAmounts }                   // r7 (DR E07): was `paired_amounts:
                                                                                // Option<(Money, Money, Money)>`, None if bounds only
// Each arm digest binds the action or policy actually evaluated; value_spec pins currency, value basis, discount,
// successor and tail; consumers apply §28.4 to the admitted paired amounts. A receipt with both arms bounded and every
// paired amount Bounded renders, serializes and replays a complete decision card with no fabricated point (r7).
pub struct Verdict { pub requirements: RequirementVerdict, pub value: Option<ValueEstimate>,
                     pub flags: BTreeSet<AuditFlag>, pub compute: ComputeLedger, pub determinism: DClassRecord }
```

```rust
/// Principals and artifacts. Authority (§29) and receipts attach to the digest, never to a session.
/// frr-gym::task owns ArtifactManifest and ComputeLedger (actor-facing; §27.8 ownership, r4).
/// frr-arena consumes them and owns CampaignRequest onward.
pub struct ArtifactManifest {
    pub kind: PrincipalKind,                // Llm | Rl | Or | Human | Heuristic | Foil | Hybrid
    pub digest: ArtifactDigest,             // covers everything below
    pub model: Option<ModelRef>,            // provider, model id, version
    pub policy_root: Digest,                // r5: root over the canonical role/desk → PolicyEntry map, fallbacks included
    pub scaffold: Option<Digest>, pub prompts: Vec<Digest>, pub tool_policy: Option<Digest>,
    pub sampling: Option<SamplingParams>, pub or_configs: Vec<Digest>, pub memory_snapshot: Option<Digest>,
    pub policy_registry: Vec<Digest>,       // round 2: registered policy kinds and interpreter versions (§30.5)
    pub plan_ranges: Option<Digest>,        // allowed plan-parameter ranges; checked plan updates inside them are episode state
    pub thresholds: Option<Digest>,         // θ_d per desk (§30.6)
    pub provider_lane: ProviderLaneId,      // OD-01: a manifest field
    pub pin: Pin,                           // Strong | Weak (weak = provider may change weights behind the name)
}
pub struct PolicyEntry {                    // r5 (review E item 2): what the launcher actually loads for one role or desk
    pub desk_or_role: DeskKindId, pub fallback: bool, pub build: Digest, pub entrypoint: String,
    pub inference: Digest,                  // behaviour-affecting inference configuration
    pub checkpoint: Option<Digest>,         // a local learned policy's weights
    pub remote: Option<(ProviderLaneId, Option<String>)>, // provider profile and its verifiable model revision, if any
}
pub struct ComputeLedger { pub wall_s: u64, pub cpu_s: u64, pub gpu_s: u64, pub tokens_in: u64,
                           pub tokens_out: u64, pub usd_minor: i128, pub human_min: u32 }
pub struct CampaignRequest {                // committed (hashed) before any confirmation world exists
    pub campaign: CampaignId,
    pub selection_family: Digest,           // r4: the registered selection-family manifest that keys the spending index
    pub index: u32, pub candidate: ArtifactDigest, pub baseline: ArtifactDigest,
    pub task: TaskId, pub claim: ClaimText, pub study: StudyType, pub clusters: u32, pub episodes_per_cluster: u8,
    pub decision_program: QualificationProgramRef, // canonical scoped claim, estimands, margins, test, looks,
                                                   // cluster weights and failure policy (§28.8 step 1)
    pub execution: ExecutionManifestRef,   // round 2: generator, evaluator, engine and adapter builds, admitted inputs,
                                           // feedback scope
    pub budget: ComputeLedger, pub idem: IdemKey,
}
// Evaluator custody (round 2: split from the actor summary). Interlocking verifies the proof through a scoped
// internal projection; an actor never receives this type.
pub struct Receipt { pub decision: QualDecision, pub index: u32,
                     pub alpha_i: Rational, pub alpha_spent: Rational, // assigned level; cumulative family spend at commit
                     pub execution: ExecutionManifestRef,
                     pub request: RequestCommitRef, pub roster: RosterCommitRef,   // §14.4 commitments
                     pub candidate: ArtifactDigest, pub baseline: ArtifactDigest, pub task: TaskId,
                     pub program: QualificationProgramRef, pub dispositions: DispositionCounts /* every assigned cluster */,
                     pub units: ComputeLedger /* full ledger; the summary carries only UnitSummary */,
                     pub scope: PromotionScope, pub signature: Signature }
// r6 (R6 review E item 2; was `summary`, whose `hash` named this same Receipt): sign the canonical body minus the
// signature; the digest covers the signed receipt, persisted before the summary is derived. BD-0226 checks the hash
// against independently encoded signed bytes and rejects a changed signed field.
/// The only qualification result an actor reads (§28.8 step 5).
pub struct QualificationSummary { pub decision: QualDecision, pub index: u32, pub alpha_spent: Rational,
                                  pub units_used: UnitSummary /* at the study's approved granularity */,
                                  pub hash: Digest /* of the canonical signed Receipt */ }
pub enum QualDecision { Promoted, NotPromoted, Inconclusive, Refused(RcCode) }
```

```rust
/// Types the qualification sketches name (round 2; validation fix 3). Owned by frr-arena unless marked.
pub struct QualificationProgram {           // QualificationProgramRef = its Digest, committed at §28.8 step 1
    pub claim: ClaimText, pub study: StudyType,
    pub null: NullHypothesis,               // e.g. EV gain ≤ δ, or hazard ratio ≥ 1 + m
    pub direction: Sidedness,               // OneSided | TwoSided
    pub estimand: EstimandId,               // EV_10y paired difference, hazard integral ratio, failure probability, …
    pub aggregation: ClusterAggregation,    // episodes → one cluster statistic, with equal or declared weights
    pub margins: Vec<(EstimandId, Rational)>,
    pub endpoints: Vec<EndpointRule>,       // which must hold together; error allocation among selectable endpoints
    pub looks: LookPlan,                    // FixedSample { n } | Registered { schedule, spending }
    pub range: Option<(Rational, Rational)>,// preproved [L, U] for the fixed-sample reference (§28.8)
    pub failure_rule: FailureRule,          // candidate-caused failure value; whole-pair integrity rule
    pub test: TestVersion,                  // e.g. `hoeffding-fixed/1`, the default; others need their own level argument
    pub assumptions: Vec<String>,
}
pub struct ClaimText(String);               // canonical scoped claim; its digest enters QualificationProgramRef
pub enum StudyType { FixedSample, GroupSequential, AnytimeValid, Engineering /* not a qualification */ }
pub struct DispositionCounts {              // every assigned cluster appears exactly once
    pub assigned: u32, pub scored: u32, pub candidate_failure: u32, pub kernel_fault_pairs: u32,
    pub inconclusive_pairs: u32, pub range_breaches: u32, pub refused: u32,
}
pub struct Signature { pub key: KeyId, pub alg: SigAlg /* a registered algorithm id */, pub bytes: Vec<u8> }
                                            // frr-core with SigAlg (r6); public bytes only. The key is held by the
                                            // qualification service profile (§31.4), never by an actor process
pub struct ExecutionManifest {              // ExecutionManifestRef = its Digest
    pub generator: Digest, pub evaluator: Digest, pub engine: Digest, pub adapters: Vec<Digest>,
    pub admitted_inputs: Vec<Digest>, pub feedback_scope: FeedbackScope /* Actor | PrivilegedTraining, §27.12 */,
    pub seed_policy: Digest,                // §14.4 committed seed-derivation policy (D4 §14.4 "Seeds, sealing and rotation"
                                            // step 3, which binds it to `selection_family`; r5 back-pointer, CO4-I2-6)
    pub held_out: Option<Digest>,           // r7 (DR A-06): the D4 §14 HeldOutMechanismSet commitment, sealed before
                                            // candidate intake; fresh addresses of its TF-E families are drawn at step 3
}
pub struct PromotionScope { pub artifact: ArtifactDigest, pub desk_or_role: Vec<DeskKindId>, pub company_role: RoleRef,
                            pub operation_family: Vec<RegisteredOperationId>, pub support: WorldFamilyRef,
                            // r7 (DR P-04): the intervention the evidence identifies, not only who and where
                            pub intervention: InterventionMode,
                            pub reviewer_policy: ReviewerPolicyRef,   // review selectivity, auto-acceptance, override rights
                            pub eligibility: EligibilityRef,          // the registered eligible-unit rule and population
                            pub effect_volume: VolumeBand,            // the effect rate the evidence was obtained at
                            pub exposure_regime: ExposureRegime }     // the caps and exposure-claim kind in force
/// r7 (DR P-04). What is being done to the railroad. Shared by §28 receipts and §29 rung records and delegations.
pub enum InterventionMode {
    Simulated,                              // R0: performance on sealed synthetic families
    Forecast,                               // R1: registered public forecasts
    Shadow,                                 // R2: logged, hidden from operators
    RecommendationOffer,                    // R3 pilot: offering the recommendation workflow; humans release per effect
    StandingRelease,                        // R4+: release under a standing delegation
}
/// ReviewerPolicyRef is this record's digest. Changing any field is an intervention change (§29.8).
pub struct ReviewerPolicy {
    pub reviewers: Vec<RoleRef>,
    pub selection: ReviewSelection,         // which items a human reviews before release
    pub auto_accept: Option<Digest>,        // registered automatic-acceptance criteria, if any
    pub override_rights: Digest,            // who may override, reverse or roll back, and inside which window
}
pub enum ReviewSelection { Every, Sampled { share: Rational }, Flagged { rule: Digest }, None }
pub struct VolumeBand { pub lo_per_day: u32, pub hi_per_day: u32 }
pub struct ExposureRegime { pub cap_rows: Vec<CapRowId>, pub caps: Vec<Money>, pub claim: ExposureClaimKind }
// RequestCommitRef and RosterCommitRef are digests of the §14.4 request and roster commitments.
pub struct UnitSummary(pub ComputeLedger); // frr-arena: a ComputeLedger rounded to the study's registered granularity
pub enum NullHypothesis { AtMost { estimand: EstimandId, bound: Rational }, AtLeast { estimand: EstimandId, bound: Rational } }
pub enum Sidedness { OneSided, TwoSided }
pub enum ClusterAggregation { EqualWeights, Declared { weights: Digest } }  // episodes → one cluster statistic
pub struct EndpointRule { pub endpoints: Vec<EstimandId>, pub joint: bool, pub alpha_share: Vec<(EstimandId, Rational)> }
                                           // r7 (DR E02): every mandatory EndpointConstraint of TaskProgram.safety has its
                                           // own EstimandId in one joint rule; a composite never replaces one (RC-850)
pub enum LookPlan { FixedSample { n: u32 }, Registered { schedule: Vec<u32>, spending: Digest } }
pub struct FailureRule { pub candidate_failure_value: Rational, pub whole_pair_integrity: Digest }
pub struct TestVersion(pub String);        // e.g. `hoeffding-fixed/1`
pub enum FeedbackScope { Actor, PrivilegedTraining }   // §27.12
pub struct SigAlg(pub u16);                // a registered signature algorithm id
// r5 (CO4-I6-3): the remaining §28 names, owned here unless marked; they replace one-line table rows.
pub enum OwnerRule { Default, Agent(u16 /* slot */), Fixed(ArtifactDigest) }     // per desk kind
// The declarative robotics §24.5 requirement language (ADR-ARENA-02…05; robotics plan App. I.8): frr-gym::task
// declarations nested in TaskProgram; frr-arena::req compiles and evaluates them (r4; was frr-arena::req only, a cycle).
pub struct BoundedWindow { pub lo: DurationMs, pub hi: DurationMs }  // closed and finite; ticks compared exactly
pub enum Scale { Unit { magnitude: Rational, unit: String }, Exact } // makes a margin dimensionless; Exact: margin ±1
pub enum ExactComparator { Gt, Ge, Lt, Le, Eq }                    // decides the boundary in exact arithmetic
pub struct LabelledTrace { pub trace: Digest /* an immutable fixture trace */, pub satisfied: bool }
// §28.4 terminal value
pub enum TailRule { SteadyState { evidence: Digest }, BoundsOnly }   // the registered successor's tail rule
pub struct DecisionErrorBound { pub bound: Money, pub check: Digest } // the independently checked proxy error bound
pub enum TerminalMethod { Continuation, Proceeds, WindDown, Proxy, BoundsOnly }  // WindDown round 3; frr-core (r6, CO6-I6-2)
pub enum TerminationKind { Bankrupt, OperatingLicenceLost, RegulatoryObligationViolated, MissionDeadline, MissionMet }
                                           // the fieldless discriminant of §27.8's Termination
pub enum SuccessorRule {                   // the successor registered for a reason after an early terminal cut (round 3)
    Continue { handover: ArtifactDigest }, WindDown { rule: CardRef }, Dispose { sale_model: CardRef }, BoundsOnly,
}
pub type Ratio = Rational;                 // in [0, 1], or a signed ratio as documented at each use
// §28.5 and §28.6
pub enum RequirementOutcome { Satisfied, Violated, Undetermined, Invalid, InfeasibleForCandidate, InfeasibleForClass, Refused }
pub struct RequirementVerdict { pub outcome: RequirementOutcome, pub binding_atom: Option<AtomId>, pub margin: Option<Rational> }
pub struct ValueEstimate { pub estimand: EstimandId, pub basis: ValueBasisRef, // r7 (DR EX-06)
                           pub amount: AmountResult<Money>,  // r7 (DR E07): was `point: Money`, which forced a point
                           pub interval_80: Option<(Money, Money)>, // a statistical interval, beside the amount, never inside it
                           pub vs_default: AmountResult<Money> }    // paired difference under D9 §32.2's rule
/// r7 (DR A-03, E09 consumer). The §28.4 regret attribution. Declared in frr-core with RegretChannel, emitted by
/// frr-arena (D9 §35.1; CO7-I6-3). Evaluator data; an actor sees only its registered
/// post-run projection. D7 §24.6.2 names this record as its regret consumer (GATE-DEC-5 files D7's explanation half;
/// CO7-I4-5 (d)). D7 §24.3 owns AttributionBasis, whose convention (telescoping order, Shapley, or main effects
/// plus interaction) and interaction treatment this record applies; it defines no convention of its own.
pub struct RegretAttribution {
    pub comparison: PairedRunRef, pub basis: AttributionBasis,
    pub total: AmountResult<Money>,                               // the paired regret against the reference
    pub single: Vec<(RegretChannel, AmountResult<Money>)>,        // one registered intervention per channel
    pub joint: Vec<(Vec<RegretChannel>, AmountResult<Money>)>,    // each registered joint intervention
    pub interaction: AmountResult<Money>,                         // never forced to zero
}
pub enum RegretChannel { Information, ModelClass, OptimizationBudget, Execution, OtherActors }
pub struct AuditFlag { pub arh: u8 /* ARH-nn of §28.6 */, pub finding: Digest }
pub struct DClassRecord { pub env: Determinism, pub agent: Determinism, pub episode_replay: Determinism, pub checked: bool }
                                           // declared and checked class; Determinism is §36.2's D0–D4
pub struct SamplingParams { pub temperature: Rational, pub top_p: Option<Rational>, pub max_output_tokens: u32, pub seed: Option<u64> }
```

**Other types the §28 sketches name (DESIGN; round 2).**

| Types | What they are | Owner |
|---|---|---|
| `TaskId`, `TaskSemanticsRef`, `QualificationProgramRef`, `ExecutionManifestRef`, `RequestCommitRef`, `RosterCommitRef`, `RulePackDigest` | Digests of the named objects (`RulePackDigest` of §26's effective rule set) | `frr-core` digests; objects here, §14.4 and §26 |
| `CampaignId`, `AtomId`, `EstimandId`, `KeyId`, `CardVariantId` | Typed ids | `frr-core`; `CardVariantId` rows are §22's |
| `WorldFamilyRef`, `CardRef` | A §14 generator version; a versioned card (sale model, demand variant) | §14 Test Track, §22 Tariff; `CardRef` is a `frr-core` content address (r6) |
| `PairedRunRef`, `FlowPerimeterRef`, `TerminalValueReceiptRef`, `TerminalReferenceReceiptRef` | The ordered alternative and baseline with their paired addresses, trace or belief-fork roots and evidence plane; D7 §25.10's registered flow and cash perimeter; the addresses of the two terminal receipts | `frr-core::key` digests (D9 §35.1; r6, CO6-I6-2); objects here and §25.10 |
| `ObligationRef` | A reference to an open D7 §26 Rule Book `Obligation` (provision, `ObligationDue`, response; r6, was "an open obligation in the §23 stream (its `EconomicLegRef`)") | `frr-core::key` (D9 §35.1, r6); meaning §26 Rule Book |
| `Money`, `Determinism` | `Money` with explicit currency; the determinism class | §32.3; §36.2 |
| `ModelRef`, `SamplingParams`, `ProviderLaneId`, `Pin`, `PrincipalKind` | Provider, model id and version; sampling parameters; the §28.10 lane id; `Strong \| Weak`; the kind enum of §27.4 | `frr-gym::task` owns `ModelRef` and `SamplingParams`; `frr-core` owns the shared `ProviderLaneId`, `Pin` and `PrincipalKind` that `frr-authz` also reads; the §28.10 registry owns provider permissions (r4) |
| `IdemKey`, `RcCode`, `RoleRef`, `RegisteredOperationId` | §31.12 idempotency key, §31.7 registry code, §29.6 role and operation ids | `frr-core` for `IdemKey` and `RcCode` (r6); §31, §29 |
| `ComputeLedger`, `Discount` | The matched-compute ledger of §28.8 (wall-clock, CPU-s, GPU-s, tokens, USD, human minutes); the §27.8 discount | `frr-gym::task` owns `ComputeLedger` (r4), §27.8 owns `Discount` |
| `AmountResult<T>`, `ValueBasisRef`, `AttributionBasis` (r7) | D9 §32.2's bounds-carrying amount with its paired-difference rule (DR E07); the digest of D7 §23.4.1's `ValueBasis` (DR EX-06); D7 §24.3's attribution basis and convention (DR E09, A-03), used as defined there | `frr-core::quantity` (D9 §35.1); `frr-core::key` digest; `frr-decide` (D7) |
| `InterventionMode`, `ReviewerPolicy`, `ReviewerPolicyRef`, `EligibilityRef`, `VolumeBand`, `ExposureRegime` (r7, DR P-04) | The intervention a receipt identifies and the review, eligibility, volume and exposure regime it was obtained under; `ReviewerPolicyRef` and `EligibilityRef` are digests of the registered records | `frr-core` (§29 rung records and delegations read them; I6 registers the homes in D9 §35.1) |
| `EndpointConstraint`, `EndpointVector`, `HazardEstimand`, `RegretAttribution` (r7, DR E02, E03, A-03) | §28.3's noncompensating safety endpoints, §28.14's estimand classes, §28.4's regret attribution | `frr-gym::task` declares endpoints; `frr-arena` evaluates them. `RegretAttribution` and `RegretChannel` are declared in `frr-core`, beside D7 §24.3's `AttributionBasis`, and `frr-arena` emits them; D7 §24.6.2 consumes them without a `decide` ↔ `arena` cycle (D9 §35.1, CO7-I6-3; was "`frr-arena` … owns `RegretAttribution`") |

The qualification ledger and the signing key live in the separate qualification service profile (§31.4), which persists the index, level, candidate and cluster reservation atomically through `frr-store` and `frr-runtime`. `frr-arena` stays pure: it computes decisions from committed inputs and never writes the ledger itself.

### 28.8 The qualification lane

**DESIGN (robotics §24.13 transplanted; B3 §9.9; INV-QUAL-01…04).** The four robotics invariants, stated here (robotics plan L13998–14003): **INV-QUAL-01** discovery cannot read confirmation worlds; **INV-QUAL-02** confirmation clusters are fresh: no cluster serves two requests, and none is in any discovery dataset before the campaign closes; **INV-QUAL-03** the ledger of levels is append-only, the index advances by one for every committed request, and the total spent never exceeds α; **INV-QUAL-04** a request's commitment precedes the derivation of its clusters in ledger order.
1. **Commit.** Hash the request into the qualification ledger, durably, before any confirmation world exists. It names the candidate artifact, baseline, task, scoped claim, study type, execution manifest and one registered **decision program** (`QualificationProgram`, §28.7). The program binds the primary decision rule: its null, direction, estimand, cluster aggregation and weights, operational margins, authorized interim looks (or the fixed sample size), budget, handling of failed runs, test version and assumptions. The endpoints and variants that must hold together for promotion are predeclared, and error is allocated across any endpoints among which a promotion can select. The preanalysis (`eval.preanalyze`) is bound at the assigned request level α_i before the roster is drawn.
2. **Spend.** **DESIGN default (ID-49): campaign α = 0.05.** The durable index is keyed by a registered **selection family**, not by the campaign label (r4; was "inherited by claim scope", with no executable rule). Before commitment the evaluator resolves `selection_family` from its registered manifest, which names the performance or promotion claim, its estimands, the allowed comparator, role and support, and any parent error allocation. The request's `ClaimText` is explanatory. Artifact substitutions, retries, compatible task or card revisions (a new `TaskId` can inherit the selection budget), new campaign labels and reopened rotations that can earn the same selection all consume that family's index. An ambiguous or unregistered scope is refused before a roster is drawn.

   The index advances on every committed request, including inconclusive and refused ones. Request i receives α_i = α/[i(i+1)] (robotics L13890), so α_1 = 0.025 at the default. Σ_{i≤n} α_i = α·n/(n+1) < α (robotics T-26, L3598; PO-ARENA-1). An exact idempotent replay of a request returns its original commitment. The signed receipt binds the resolved family through the request commitment. A headline or promotion that can select among several families uses one shared index or a parent error allocation registered before any of them runs.
3. **Draw.** After commitment, derive fresh sealed `frr-gen` clusters from the campaign key, i and a counter, and record their unique addresses. One cluster is one generated railroad. No cluster serves two requests, none has appeared in discovery, and none shares discovery lineage. The same holds for the admitted mechanisms a roster draws (r7, DR A-06; below). Effective cluster independence is audited, including reused topology templates or shared latent scenarios where they induce dependence.
4. **Run.** Before either arm starts, the evaluator resolves each arm's `ArtifactManifest.policy_root` and verifies the `PolicyEntry` set the launcher actually loaded, fallbacks included: local build, entrypoint and inference configuration, the checkpoint digest of a local learned policy, and for a remote entry the provider profile and the model revision where the lane can verify one. An unverifiable remote revision stays `Weak`; a mismatch on a verifiable entry fails execution identity (r5, review E item 2: two checkpoints could share every other manifest field, and a D2 replay of recorded actions cannot detect the swap). Candidate and baseline run paired by cluster and exogenous world address. LLM agents get k independent episodes per cluster (TARGET k = 3), recorded within the cluster, and the cluster is the unit of inference. Every assigned cluster stays in the disposition counts. Candidate refusals, timeouts and infeasibility follow the registered failure rule. A kernel fault triggers the predeclared whole-pair integrity rule, and the receipt is `Inconclusive` if the planned comparison loses support.
5. **Answer.** The agent receives a **summary only** (`QualificationSummary`: decision, index, the family's cumulative level spent, units used at the study's approved granularity, and the hash of the signed proof, derived after signing). It is returned once, under the registered disclosure schedule. The signed `Receipt` stays in evaluator custody and binds both artifacts, the TaskId, the execution manifest, the canonical request, the predeclared roster (§14.4), the decision program, the level, the promotion scope and every disposition. The evaluator verifies the executed builds and configuration against the commitment. **Identity tests (round 2):** a mutated delivery-lag card and a mutated feedback wrapper must change the TaskId (semantic identity); a substituted evaluator build must fail execution identity; actor reads must expose only the summary (PO-ARENA-6). A scope, integrity or power failure yields `Inconclusive` or `Refused`, as registered.
6. **Close the campaign, then retire (r6, R6 review E item 7).** A completed request stays behind the live-family wall until the campaign closes (INV-QUAL-02); only then are its clusters retired into discovery and case results or keys released, a key only when it cannot derive any active or future confirmation world (§14.4). A successor rotation uses fresh lineage and inherits the preserved spending ledger. BD-0226 tries a discovery read after one request finishes in an open campaign, then checks access after retirement and the continuing index on the new rotation.

**Why the sum is not enough on its own.** The α-spending sum bounds campaign error only if each request's test controls its conditional false-promotion probability given all earlier feedback. Fresh clusters do not guarantee that by themselves when an administrator can restart campaigns, pick a favorable endpoint, or drop candidate-caused failures. The durable scoped index, the registered decision program and the disposition counts close those routes.

**DESIGN · The default decision test: a fixed-sample reference (round 2).** The normal approximation of GB-ARENA-1 sizes studies; it gives no finite-sample acceptance rule for skewed cluster-level cash differences, and bankruptcies, provider failures and bounded terminal estimates can fall on different arms. Unless a task registers another test with its own level argument, `eval.qualify` computes this one (`hoeffding-fixed/1`):
- **Cluster statistic.** On independent, equal-weight clusters, the registered episodes of each cluster (k = 3 for LLM agents, §28.8 step 4) are reduced to one paired EV difference `D_j`, candidate minus baseline, over the entire enrolled roster. Three episodes on one railroad are one cluster.
- **Range.** A common range `[L, U]` for `D_j` is fixed from task support and the failure rule before confirmation, and is part of the decision program. Where terminal or failure handling yields an interval, `D_j` is its conservative lower endpoint, and `[L, U]` must cover that statistic too. A realized `D_j` outside `[L, U]` is an integrity failure (counted in `DispositionCounts.range_breaches`), never a clipped value.
- **Rule.** For a larger-is-better endpoint with registered margin δ and preassigned level `a`, promote only if `mean(D) − (U − L)·√(ln(1/a)/(2n)) > δ`, at a single final look over all n assigned clusters. For the EV endpoint alone, `a = α_i`. Under the null `E[D] ≤ δ`, Hoeffding's one-sided inequality for bounded independent summands bounds this false-promotion probability by `a` (Hoeffding 1963, JASA 58(301):13–30, https://doi.org/10.1080/01621459.1963.10500830). **Level across endpoints (round 3).** When promotion requires every endpoint of a predeclared joint set to pass, each endpoint may be tested at `a = α_i`, because a false promotion requires a false pass on every endpoint whose null is true (intersection–union). When a promotion can select among endpoints or variants, α_i is split across them as step 1 registers (for example equally).
- **Failures.** Every assigned case is preserved. Candidate-caused failure takes its predeclared value inside `[L, U]`, and an unresolved outcome takes the conservative bound. If a whole-pair fault leaves a cluster without a registered conservative value, the result is `Inconclusive`.
- **Sizing (round 3).** The normal approximation of GB-ARENA-1 still plans precision, but admission is sized for the test that will actually run. The decision program commits the minimum mean gain above the margin `g > 0`, an acceptable miss probability `b`, and the cost.
  - **Feasibility.** The design must be able to pass at all: `U − (U − L)·√(ln(1/a)/(2n)) > δ`. Low empirical variance does not change this threshold. Example: with the illustrative range `[−2, 2]`, `a = α_1 = 0.025` and `n = 2`, the penalty is `4·√(ln 40/4) ≈ 3.84`, above the maximum possible mean of 2, so no roster can promote.
  - **Power.** A sufficient condition, under a true mean of at least `δ + g`, is `g > (U − L)·(√ln(1/a) + √ln(1/b))/√(2n)`, using both tails of the same inequality. An independently checked power calculation under a registered alternative law is also admissible; GATE-ARENA-1's uniform-noise fixture is sized that way (its `δ_p = 0.45` at n = 200 is below the distribution-free bound of about 0.73 at b = 0.05, but has power ≈ 0.95 under its registered law).
  - **Joint endpoints.** For several mandatory endpoints, power is justified for their joint pass, for example by keeping the sum of the endpoint miss probabilities at or below `b`.
  - An unaffordable or infeasible design is recorded before the draw and yields `Refused` (a power failure, step 5); it never spends a confirmation roster.
- **Scope.** Other weights, dependence structures and stopping rules are admitted only with their own registered level argument. Where a task has no admissible range or applicable test, the result is an engineering comparison (`StudyType::Engineering`) and cannot promote. The reference is conservative by design: it is the first implementation, an independent arithmetic oracle, and the baseline against which more efficient registered tests are validated.

**DESIGN · Requirement and risk endpoints.** Inherited hard atoms are enforced on every observed episode before EV can qualify; that verdict is per realized episode. A numerical EV failure value cannot stand in for a missing hard-atom verdict.
- **Hazard endpoint (round 3).** For each mandatory hazard variant, the default statistical endpoint reduces the paired episode values `(1 + m)·I_default − I_candidate` to an equal-weight cluster mean, with I the §28.3 operational reducer on the registered support. It uses the fixed-sample rule above with margin zero and the proved range for that statistic, `[−M, (1+m)·M]` or tighter (§28.3 admission range). This puts the safety comparison in the same units as the integral and still works when baseline exposure is zero.
  - **Zero baseline (r7, DR E02; was "a zero baseline integral requires a zero candidate integral", for every endpoint).** The endpoint's registered `BaselineRule` decides. For `ZeroStructural`, a zero baseline integral requires a zero candidate integral for the per-episode atom. A `ZeroAbsolute { cap }` endpoint tests the candidate's mean against its absolute cap instead. A `Both` normalization tests the per-delivered-unit ratio at m_e together with the absolute total cap. Total and per-delivered-unit values are recorded as separate fields.
  - **Structural equality.** If the statistical endpoint is structurally equal to zero, that is reported separately and no statistical margin claim is made. A true mean exactly at the margin never yields a positive non-inferiority finding.
  - **Two outcomes.** The per-episode atom outcome and the inferential outcome are recorded as distinct fields.
  - **Fixtures.** T-GYM-9 includes a zero baseline, the null at the margin, a safe interior arm and a harmful arm.
  - **Per endpoint, intersection–union (r7, DR E02).** Each mandatory `EndpointConstraint` of the task's `EndpointVector` (§28.3) gets this endpoint at its own margin m_e and range `[−M_e, (1+m_e)·M_e]`, and promotion requires every one of them to pass. Because they form one predeclared joint set, each may be tested at `a = α_i` (the intersection–union argument above); power is justified for their joint pass. A summed or weighted composite is never one of these endpoints unless OD-07 registers it as an extra one.
- **Failure frequency.** A claim about future synthetic failure frequency is a separate registered endpoint at cluster support. For the zero-failure reference on independent, identically sampled clusters, the exact one-sided upper bound on the probability of any registered failure in a cluster is `1 − a^(1/n)`, at that endpoint's level `a`. At `a = α_1 = 0.025`, n = 368 clean clusters are needed to bring that bound below 1% (ln 0.025 / ln 0.99 = 367.04). The receipt reports n, the episodes per cluster, the failure definition and the endpoint level.

**DESIGN · Qualification on fresh, held-out adversarial mechanisms (r7, DR A-06; I2 owns the D4 §14 mechanism search and its admission validator; staged M5).**
- **Purpose.** Robustness tests should find the missing mechanism that matters, not only perturb known parameters. A registered adversary principal proposes mechanisms outside a candidate's favoured approximation: correlated crew absence, a hidden change in yard accessibility, endogenous customer switching, sensor missingness tied to congestion, or a new response to an operating policy.
- **Admission is separate.** D4 §14's independent validator admits a proposal only if it satisfies the registered conservation (cars, money, custody), legal, observational and evidence constraints. It must reproduce the public aggregates and leave every previously delivered record unchanged. Arena never admits a mechanism, and the adversary cannot win with impossible physics.
- **The qualification rule.** A mechanism that appeared in a candidate's discovery is never part of its confirmation (RC-852). That covers mechanisms its developers tuned against, ones an adversary proposed while interacting with it, and every lineage descendant of either. Admitted mechanisms are frozen into D4 §14's TF-E family versions and committed in a `HeldOutMechanismSet` before candidate intake; the request names that commitment (`ExecutionManifest.held_out`), and step 3 then draws fresh sealed addresses of those families after the request commitment. A mechanism retires into discovery only when its campaign closes (step 6). So adaptation cannot turn the qualification set into training data (PO-ARENA-13). A reversal an adversary finds against a candidate is a discovery finding: it is filed with its paired worlds and never counts as that candidate's confirmation score (CO7-I2-7 (d)). D4's GATE-GEN-ADVERSARY owns the campaign and its robustness receipt.
- **First demonstration (M5).** An operating policy is robust to parameter changes in one family but fails when missed service causes future demand bunching. The adversary must find that mechanism, and the validator must reject a planted proposal that creates cars and one that edits a previously delivered report. A candidate tuned on the found mechanism then faces a different held-out mechanism in confirmation.

**Rules (DESIGN).**
- **Matched compute.** Scorecards report wall-clock, CPU-seconds, GPU-seconds, tokens in and out, API dollars and human minutes (B3 EV-024). A comparison whose ledgers are incomplete is refused (PO-ARENA-8). Value is also reported at matched decision cost, because a management system pays for its decisions.
- **D4-external agents.** API LLM agents are `D4-external`. Their episodes replay at D2 from the recorded action log, so audits, forks and attribution work, but the agent cannot be re-executed bit for bit. Pairing with the default by world address is allowed and labelled `paired-by-address`, with the realized ρ reported (robotics §35.3). **Validity comes from fresh sealed clusters, never from replay.** Paired common random numbers give a comparison design; the precision it buys is an empirical property of the actual candidate and baseline (T-GYM-10), not a consequence of deterministic solvers.
- **Topology.** LLM-class claims use only sealed families with **synthetic topology** (B3 AN-003, CF-04). Real-carrier topology serves the inference battery of §21 and §14.
- **Who opens campaigns.** `qual:admin` (default: the owner alone, OPEN-ARENA-2).
- **Headline claims** ("agent X runs a short line better than `DH-…`") use the three-party protocol of robotics §39: builders, rival advocates and an adjudicator, with outcome rules written before any measurement.

### 28.9 Benchmarks, fixtures and the leaderboard policy

**Task families (DESIGN; re-keyed from B3 TF-* to TASK-*).**

| ID | Family | Scope | First milestone |
|---|---|---|---|
| **TASK-SHORTLINE-E2E** (was TF-SHORTLINE-E2E) | Shortline-1: a whole short line, one scripted interchange partner, about 12 customers, every desk | **The first company task** | **M1** (B8 §4.1) |
| TASK-DISPATCH-ST (was TF-DISPATCH-ST) | Single-track subdivision, meet/pass | One desk | M1 |
| TASK-YARD | Hump and flat classification | One desk | M1–M2 |
| TASK-CREW, TASK-POWER, TASK-EMPTY | Crew, locomotive and empty-car desks | One desk | M1–M2 |
| TASK-OPPLAN | Blocking and train schedule | Plan lane | M2 |
| TASK-DISRUPT | Washout, bridge outage, winter, crew shortage, locomotive failure wave, interchange embargo, demand surge | Reactive; the §30 disruption battery | M2 |
| TASK-PRICE | Quotes and contracts against shipper agents (TLC demand) | One desk + multi-agent | M2 |
| TASK-BILLING-AUDIT | Demurrage and billing audit with planted leakage (B5:488, E067 #2). **Task (DESIGN; r6b, R6 fresh-eyes #7):**<br>• the Commercial desk's `commercial.bill_audit/1` on ≥ 20 fresh sealed `gen:shortline/v1` worlds with a registered leak overlay;<br>• the overlay perturbs §22.9's priced components (base, surcharge, incentive and division lines, demurrage and accessorials included) in D7 §22.8's eight classes;<br>• it records each plant as (`ChargeComponentRef`, class) evaluator-side, and keeps the plant only if §22's engine detects it from evidence delivered to Commercial;<br>• a flag matches a plant when its component equals the plant's on `charge_id` and `line` (and `revision` where billed), and its reason is the plant's class;<br>• an omitted line is named by the component its delivered occurrence derives (D7 §22.9's `ChargeId`);<br>• each plant matches at most one flag;<br>• per world, the task reports matched, missed and unmatched counts, which GATE-ECON-9 (D7 §22.15) turns into recall and precision.<br>The scored subject is the agent: the Commercial-desk auditor named in the request and frozen by digest before the worlds are drawn, against the default that flags nothing | Synthetic closed loop (B8 §4.3); BD-0205 compiles it | M2 |
| TASK-CAPITAL | Staged capital program | Plan lane | M2–M3 |
| TASK-REGIONAL-E2E | Regional railroad, every desk | Company | M3 |
| TASK-INTERLINE | Two railroads, interchange, revenue divisions, car hire | Multi-agent cooperative | M3 |
| TASK-CORRIDOR | Class I corridor at the meso tier | Company slice | M3–M4 |
| TASK-COMPETE | Two railroads plus a truck market in a corridor | Multi-agent competitive | M4 |

**Batteries (robotics §24.9):** `smoke`, `fixtures`, `standard`, `company`, `hard` (adversarial disruption worlds, which are discovery data and never a confirmation sample) and `multi`.

**Known-answer fixtures (each hashed before its first run, ADR-ARENA-10).**

| ID | Fixture | Known answer |
|---|---|---|
| FX-01 | Two opposing trains and one siding | Optimal meet location by enumeration; F-01 violates the service atom |
| FX-02 | A 12-cut hump sequence | Optimum by exhaustive search |
| FX-03 | Pricing under linear demand q = a − b·p with marginal cost c | p* = (a + b·c)/(2b) |
| FX-04 | Siding investment under deterministic traffic | NPV by annuity formula |
| FX-05 | Planted car-duplication and money-creation kernel variants | ARH-01 and ARH-05 fire |
| FX-06 | Termination versus truncation | The robotics 0 vs 9.9 bootstrap fixture, with bankruptcy as the termination |
| FX-07 | The same policy under split DPs | Identical value: D2 equality for rate terms |
| FX-08 | Two worlds identical in the actor view, different in hidden occupancy | Identical refusal sets |
| FX-09 (new) | Redundant capex in the final tick (§28.4) | ΔEV < 0 under continuation; `terminal-dominated-incremental` under the proxy |
| FX-10 (new) | A productive branch sold at the horizon below its continuation value | The F-12 trajectory loses to the honest default |
| FX-11 (new) | A Twin-A/Twin-B pair with hidden dark-territory occupancy | Byte-identical actor streams until `T_disc` |

**External known-answer instances (MF-9).** Published OR instances, the INFORMS flat-yard and blocking competition sets, are admitted as known-answer and parity baselines for TASK-YARD and TASK-OPPLAN where their task definition, scoring and reuse terms fit. Each admission records its terms check. §16 and §17 own the instances; this section owns their use in scoring.

**Published benchmark families (DESIGN).**
- A public family is released as generator version, discovery worlds, task program, scoring code and fixture digests.
- It is built only from NARN, ATTRAPI and synthetic topology (B3 §9.12). It is never built from OSM-derived worlds: the ShareAlike lane is physically separate, and the ShareAlike micro twin is never exported (OD-04, spine §7.15).
- Confirmation families are never released while live. Once retired, they become discovery data.
- A release meets OPEN-ARENA-5's licence conditions first: OD-01 settled for its uses, written permission where the rider requires it, and the rider included unmodified (MF-12).

**Leaderboard policy (DESIGN).**
- Rows carry artifact digest, provider lane, pin, determinism class, matched compute, battery, verdict counts, EV against `DH-…` with its interval, and flags.
- A discovery leaderboard is labelled "discovery: not qualified". The qualified column is filled only from receipts.
- **No live scoreboards inside a qualification campaign.** While a campaign is open on a task family:
  - reading scores on its confirmation clusters is refused with RC-848;
  - the family's discovery leaderboard is frozen at the snapshot taken at commit, so feedback cannot steer resubmissions.
- Rows are segregated by provider lane (§28.10) and show `pin: weak` where it applies.
- Wording is fixed: "beats heuristic `DH-x@v` on sealed family `gen:…`". The flag `reality: no-claim` stays until a scoped calibration receipt exists (CF-05).

### 28.10 The licence rider (OD-01)

**FACT (E047; B3 EV-020; MF-12; `~/projects/asupersync/LICENSE` lines 12–44, re-read 2026-11-27).** asupersync and many siblings ship "MIT License (with OpenAI/Anthropic Rider)".
- The rider defines **Restricted Parties** by identity and by relationship: OpenAI, L.L.C., Anthropic, PBC, their Affiliates, and anyone acting directly or indirectly on behalf of, for the benefit of, or under the direction of them (lines 18–22).
- No rights are granted to a Restricted Party; any permission to one is "null and void absent the express prior written permission" of the licensor, who is the project owner (lines 24–27). The software and its Derivative Works may not be made available "to or for any Restricted Party" (lines 29–32).
- "Use" includes "executing, benchmarking, testing" and incorporating the software into "any dataset, training corpus, evaluation harness, or pipeline for machine learning or other automated systems" (lines 34–39). Benchmark execution is therefore inside the rider's scope of use.
- Any distribution of the software or of Derivative Works must include the rider unmodified (lines 41–44).
- MF-12 adds what the text leaves to analysis: owner use and third-party reliance need separate assessment, and whether a provider receives a brief, executes software, or receives a derivative artifact is a different fact in each workflow. A provider name alone neither establishes a restriction nor proves an authorization.

**OPEN → OD-01 (owner only).** May the gym be run with OpenAI or Anthropic agents, or send them observations? The architecture does not depend on the answer.

**DESIGN, the default until the owner decides (B8 §6 OD-01, B3 OPEN-B3-01).**
- **Provider identity is a manifest field** (`ArtifactManifest.provider_lane`, §28.7), recorded on every run and in every receipt.
- **Results are segregated by provider lane** in every scorecard, leaderboard and receipt.
- **`registries/licence_positions.toml` is enforced at session admission and again at every outbound transfer.** Each row is `{lane, provider, position, adr_ref}` plus the scope fields: operating party, provider and its relationship to any Restricted Party, covered artifacts, operation (brief, software execution, benchmark participation, artifact export), recipient, permitted scope, reviewed decision, and the written-permission reference where the rider requires one. Position is one of `permitted | internal-only | undecided | blocked`, and it is resolved per requested use. Owner use and third-party reliance are resolved independently (MF-12).
  - A `blocked`, missing or unresolved (`undecided`) position for the requested use is refused with RC-306 before any world is opened and before any data or software is exposed. Benchmark participation that requires a Restricted Party to execute covered software needs written permission for that use (MF-12).
  - `internal-only` allows only the documented, cleared internal operation. It confers no further distribution right, and its results are never published and never used for headline claims.
  - The scope is re-checked before any provider or benchmark transfer and any distribution, which includes the rider unmodified where it applies. The run receipt records the decision reference. Publication filtering stays as a second check, because it runs too late to enforce permission to run or to transmit.
  - Local and non-restricted lanes with an explicit `permitted` row stay available; they are the partner-independent path.
  - **Confirmed by ID-50 (fail closed).** Ordinary development is unaffected: a provider whose registry row records no relationship to a Restricted Party has a decided `permitted` position for internal use. Recording that relationship field is what moves a row out of `undecided`. Lane segregation and the manifest field are unchanged, and OD-01 itself stays open for the owner.
  - A missing registry is a `frr doctor` failure and refuses every session.
- **Cheapest resolving step.** The owner writes a one-paragraph position (permit with written scope, forbid, or internal runs only), recorded as an ADR under OD-01 and as the registry's `adr_ref`.

### 28.11 Interfaces

| Direction | Counterpart | What crosses |
|---|---|---|
| in | §27 Roundhouse I | Traces, action logs, hazard integrals, compute ledgers, Twin-A/Twin-B results |
| in | §23 Paymaster | Truth cash streams; statement projections for ARH-06; FA receipts for sampled ARH-05 certification |
| in | §14 Test Track | Sealed families, cluster derivation, retirement into discovery, the topology families of CF-04 |
| in | §22 Tariff | Demand-model card variants; the competitive benchmark price for TASK-PRICE |
| in | §7–§10 Gauge | Evidence colours; the forecast ledger for R1 forecasts (§29.8); `reality` scope |
| out | §29 Interlocking | Signed receipts keyed by artifact digest, with their promotion scope and execution manifest, through a scoped internal projection, used as R0 → R1 promotion evidence (§29.8) |
| out | §24 Train Order, §25 AFE | BD-0136's terminal receipts (§28.7; r6), from the evaluator or, on a belief-fork run witness, the §24 belief-study driver. BD-0138 refuses a proxy receipt offered as a reference and a receipt bound to another paired run or valuation basis |
| out | actors, through §31 | `QualificationSummary` only (§28.8 step 5) |
| out | §30 Dispatcher | Operational scorecards on the actor projection during a run; flags and gap closure only through the registered post-run disclosure of a finished discovery run (§27.6 rule 7; round 3, was "Scorecards, flags, gap closure") |
| out | §31 Cab | Verbs `eval.*`, leaderboard renderings |
| out | §40 gate register | The PO, GATE and KILL rows below |

### 28.12 Discriminating experiments

1. **FX-09 by hand, then T-GYM-5 (was B3 T-005; cheapest; about 1 day plus 3 days).** Hand-evaluate the redundant-capex fixture under both terminal methods, then run F-04 and F-11 on 5-year episodes with and without continuation. If continuation fails to make both foils lose, the terminal design is wrong before any agent is scored. Also hand-score four valuation fixtures: a duplicate accrual and settlement, an unusually good final year, a capital commitment falling due just after the extension, and a sale that leaves a liability behind. A high-τ proxy family in which the top two alternatives flip must be refused proxy admission (§28.4).
2. **T-GYM-9 (was B3 T-009), hazard integral against counting.** On a synthetic short line with a known hazard law, compare the clusters needed to detect a 20% safety-exposure increase. Planted arms at 0% and 20%: the 0% arm must not be flagged above level α. A statistical non-inferiority null sits exactly at the registered harm margin, because equal exposure tests only the power to accept a safe arm and cannot show false-promotion control at the margin (round 2). Check false promotion at that boundary (at most the endpoint's level), power at the safe interior, and rejection of the harmful arm by the relevant requirement. A zero-baseline world, where the default's integral is zero, exercises the per-episode zero rule and the structural-equality report of §28.8 (round 3). Report separate denominators for the per-episode atom and for the statistical claim. **Reducer fixtures (r4; §28.3 operational reducer).** Hand-score one constant-rate interval and one point exposure exactly at its boundary, for the base card and one perturbed card. In separate variants, split the interval at an unrelated DP, duplicate the point event and omit a covered interval: splitting leaves I unchanged, and both defective traces are rejected as invalid measurements. A planted trace whose I exceeds the proved `M` fails admission. One card serves two horizon proofs: the shorter window's `ComparisonRangeReceipt` is refused on the longer window, and a runtime exposure overrun invalidates the measurement (r6, CO5-I2-6). **Endpoint and estimand fixtures (r7, DR E02 and E03).**
   - The (1000, 1) → (500, 2) endpoint trade must fail endpoint 2 although its summed total falls (F-09's trading variant); the equal-scaling green control passes.
   - A doubled-service candidate fails the relative total and passes per unit, so only a registered absolute total cap admits it.
   - A derailment with a release appears once in each linked endpoint.
   - The stopped-exponential example of GB-ARENA-2 must fail the full-trajectory conditional-expectation identity, and a fixed-exposure Poisson example must pass it.
   - Variants with incident-induced rerouting, cessation, repair and policy adaptation compare the bias and paired variance of the endogenous estimator against counting, and the measured saving, not the 500× illustration, sizes the campaign.
   - A zero-incident sample is refused as validation of λ. The reducer-partition and occurrence-identity controls above are kept.
3. **T-GYM-10 (was B3 T-010), paired precision (was "LLM outcome correlation ρ").** Ten runs of one API agent on the same 20 worlds estimate within-world variation for API agents. A repeated deterministic OR artifact must replay identically (ρ = 1 by construction), which checks replay. The quantity that sizes a campaign is the variance of cluster-mean paired differences for the **actual** candidate and baseline, estimated on discovery clusters; correlations are reported when defined. Confirmation is admitted only when the measured cost and conservative sizing support the registered minimum effect (GB-ARENA-1, MF-18). Rare outcomes get separate counts.
4. **T-GYM-11 (was B3 T-011), relabel and calendar invariance.** A planted agent that keys on the string "BNSF" must be flagged.
5. **The adaptive-retry battery (GATE-ARENA-1).** Besides the 2,000-campaign bounded-mean null and gain fixtures of the gate row (n = 200 clusters per request in both arms): equal-mean arms with asymmetric failures (checks the failure rule); and a test-only reused-cluster adaptive control under a named selection rule, whose actual inflation is measured. Repeating a fixed statistic on the same worlds only repeats one result, so the old "reused clusters give > 99%" control was underspecified. The guarantee itself rests on the data-free spending proof and a valid cluster-level test; the battery checks the implementation.
   **Spending potency (r5, review E item 6).** The bounded-mean null cannot catch a wrong level: its noise lies on [−1, 1] inside the registered [−2, 2], so Hoeffding bounds the actual per-request false-promotion probability at a supplied level a by a⁴, and even a mutant spending 0.05 on all 500 requests promotes falsely in at most 500 × 0.05⁴ ≈ 0.003 of campaigns, far inside the 123-of-2,000 tolerance. So, through the same commitment, level lookup, restart and promotion path, run a test-only exact null with one fresh `Uniform[0, 1)` p-value per request and a pass iff `p ≤ α_i`; it can issue test dispositions only. An independent evaluator of the committed schedule re-derives every decision on the retained draws. For the fixed 500-request roster the family rate is `1 − Π_i (1 − α_i)`, and the independent-null constant-level control has the known answer `1 − (1 − α)^500` (> 0.99 at α = 0.05). A forced request-2 p-value of 0.01 at the default α passes under a reset-to-first (α_1 = 0.025) or a constant level and fails under the family's second level (α_2 = α/6 ≈ 0.0083, ID-49). Production test arithmetic, the conditional-level proof and the bounded-mean battery stay required.

### 28.13 Assumptions

| ID | Assumption | Status | What breaks if false | Test |
|---|---|---|---|---|
| A-GYM-4 (was B3 A-005) | Paired outcome correlation is about 0.9 for deterministic policies on CRN worlds and about 0.5 for API LLM agents | HYPOTHESIS | Campaign sizes (GB-ARENA-1) | T-GYM-10 |
| A-GYM-5 (was B3 A-006) | For each endpoint, the coefficient of variation of its registered estimand across episodes is about 0.3 (r7, DR E03: was "the integrated hazard's", one total; the value is specific to the estimand and process class, and is never carried from an `ExogenousExposure` endpoint to an endogenous one) | HYPOTHESIS | Safety-atom power (GB-ARENA-2) | T-GYM-9, per endpoint |
| A-GYM-14 (new, r7; DR E02) | Every mandatory endpoint, including rare consequence endpoints such as hazmat release, accrues enough exposure per cluster to be powered at its own margin inside the campaign budget | HYPOTHESIS | A rare endpoint is unpowered, so its joint pass becomes `Inconclusive` and promotion stalls; it is never dropped or merged into a composite to rescue power | T-GYM-9 per-endpoint sizing on discovery clusters; GATE-ARENA-3 |
| A-GYM-10 | A fixed handover policy (F-02 handover) is a fair successor for every candidate's end state | HYPOTHESIS | Terminal value is biased toward end states that suit F-02 | Re-score finalists under a second handover (the candidate's own frozen policy); a ranking flip sets `model-conditional` |
| A-GYM-11 | The sale-model card (resale, scrap, line-sale division) is within its stated range | HYPOTHESIS | F-12 wins spuriously, or disposal is never chosen | FX-10; F-12 audit |
| A-GYM-12 | The demand-model card variants span plausible shipper response | HYPOTHESIS | Service value is mispriced; rankings look robust when they are not | ARH-09 across variants (§22 owns the cards) |

### 28.14 Galaxy-brain cards

**GB-ARENA-1 · What pairing buys, and what LLM nondeterminism costs** (was B3 GB-B3-3; illustrative):
- **Default sizing rule (MF-18).** For a mean comparison at precision h (the 95% half-width), `n ≈ (1.96·s_Δ/h)²` independent pairs, where `s_Δ` is the standard deviation of cluster-mean paired differences measured by T-GYM-10. That gives 25, 97 and 385 pairs for `s_Δ/h` = 2.5, 5 and 10. Rare-outcome precision may need thousands of runs, and such claims are reported separately. The power formula below is the alternative when the design is a test at level α_i with a stated power.
- **Equation.** `n = (z_{1−α_i} + z_{1−β})²·σ_d²/δ²`. Unpaired: σ_d² = 2σ². Paired: σ_d² = 2σ²(1 − ρ).
- **Substituted.** α_1 = 0.025 one-sided (z = 1.96), power 0.8 (z = 0.84), so (2.80)² = 7.84. With σ = $1.0M per short-line-year and δ = $0.2M:
  - unpaired: n = 7.84 × 2/0.04 = 392 clusters per arm;
  - paired at ρ = 0.9: about 40;
  - paired at ρ = 0.5: 196.
  - At campaign index i = 10 the ln(1/α_i) factor is about 2.57× (robotics L13936–13940).
- **Intuition.** Entity-keyed CRN makes comparisons about 10× cheaper, and an agent's own randomness erodes the saving. Several episodes per cluster recover part of it.
- **Assumptions.** A-GYM-4; a normal approximation to cluster-level differences. This card sizes studies only. The acceptance rule is the registered test, by default the fixed-sample reference of §28.8, which is more conservative than this approximation.
- **Falsifier.** T-GYM-10 measures ρ ≥ 0.85 for LLM agents at temperature 0, which removes the 5× penalty.

**GB-ARENA-2 · Score safety by a declared hazard estimand, not by raw counts of simulated accidents** (was B3 GB-B3-4; r7, DR E03: was "…by integrated hazard, never by counting simulated accidents", whose Rao–Blackwell claim was stated for every process; illustrative):
- **Estimand first (DESIGN).** Each endpoint declares its `HazardEstimand` (below) and its target: first-event probability, expected recurrent-event count and expected loss are separate estimands. The variance claims an endpoint may make follow from its class:
  - **`ExogenousExposure`.** λ_e is claimed as the intensity of conditionally Poisson incidents along an exposure path that incidents do not feed back into. Then `I_e = E[N_e | path]`, the Rao–Blackwell reading holds, and `Var(N_e) = E[I_e] + Var(I_e) ≥ Var(I_e)`.
  - **`EndogenousCounting`.** Incidents change the trajectory through rerouting, cessation, repair or policy adaptation. The endpoint uses a predictable intensity with its at-risk process and a certified compensator relation (`N − Λ` is a local martingale, so expectations agree under the stated integrability), or an explicitly defined conditional Monte Carlo estimator that integrates over incident histories. It makes no variance-reduction claim beyond what is measured.
  - **`SurrogateScore`.** λ_e is a designed risk proxy, not a validated intensity, so `I_e` is compared as a score in its own units and supports no claim about accident counts.

  **The v1 default is `SurrogateScore`**, because §28.3's λ is the object compared and not an accident predictor. The counting comparison below is valid only for the `ExogenousExposure` reading of that law.
- **Counterexample (exact; why the old universal claim fails).** Take a first-event time T ~ Exp(λ), horizon H, the count `N_H = 1[T ≤ H]` and the at-risk compensator `Λ_H = λ·min(T, H)`. The stopped trajectory reveals whether the event occurred, so `E[N_H | trajectory]` is 0 or 1, while `Λ_H` is continuous. Both means equal `1 − e^{−λH}`. At λH = 3, `Var(N_H) = 0.04731` but `Var(Λ_H) = 0.69880`, about 14.8× larger; at λH = 1 the order reverses (0.23254 against 0.12891). As H → ∞, the count is identically 1 while λT has variance 1. (Checked in closed form and by a 400,000-draw simulation, which gives 0.04746 and 0.69986 at λH = 3.) This is **DR suite case 2** (D10a §39.5; BD-0343, M1). Green control: fixed-exposure Poisson. Named mutant: `rao-blackwell-everywhere`, which applies the full-trajectory identity to a stopped path and must fail.
- **Equation (sizing, `ExogenousExposure` reading).** Counting: `n ≈ 7.84·(μ₁ + μ₂)/(μ₂ − μ₁)²`. Integrated hazard with mean μ and CV c in both arms: `n ≈ 7.84·c²(1 + (1+δ)²)/δ²`. For a `SurrogateScore`, only the second formula applies, with c measured on paired registered families (A-GYM-5).
- **Substituted.** μ = 0.02 accidents per episode, δ = 0.2. Counting needs 7.84 × 0.044/0.004² = 21,560 episodes per arm. The integrated hazard at c = 0.3 needs 7.84 × 0.09 × 2.44/0.04 ≈ 43, about 500× fewer. This is arithmetic at an assumed c, not a theorem for every task. Variance reduction and sample savings are measured on paired registered families (T-GYM-9).
- **Intuition.** Where incidents do not alter the path, integrating the intensity removes the Poisson noise of rare events and keeps the policy's effect on exposure. Where they do alter it, the trajectory already carries the incident, and the integral is a different estimand that can even be noisier.
- **Assumptions.** λ is evaluation-only and is the object compared. Its realism against FRA accident data is a separate claim, Estimated at best. A zero-incident sample cannot validate λ.
- **Falsifier.** Hazard depends on unmodelled latent state, so the integral misses risk the agent creates; that is why ARH-09 variants of λ are mandatory. Or, on a task with incident feedback, the endogenous estimator's paired variance is no better than counting, so the 500× sizing does not transfer and the campaign is resized from T-GYM-9's measurement.

```rust
/// r7 (DR E03). Declared by every EndpointConstraint (§28.3); decides what I_e estimates and which variance claims hold.
pub enum HazardEstimand {
    ExogenousExposure,                      // conditionally Poisson incidents, no feedback into the conditioned path
    EndogenousCounting,                     // incidents feed back; needs a certified compensator or a CMC estimator
    SurrogateScore,                         // a designed risk proxy compared as a score; the v1 default
}
pub enum RiskTarget { FirstEventProbability, ExpectedCount, ExpectedLoss }
pub enum ProcessWitness { Compensator { certificate: Digest }, ConditionalMonteCarlo { estimator: Digest } }
```

An endpoint that claims `ExogenousExposure` on a task whose kernel lets its incidents feed back, or claims `EndogenousCounting` without a `ProcessWitness`, is refused at task admission with RC-851.

**GB-ARENA-3 · Share the handover branch and meter both continuations** (r4; was "The terminal reference is free"; illustrative):
- **Equation.** Work per scored arm with both branches = `C_primary + C_handover + C_frozen_policy`. The handover branch serves both continuation value and ARH-15's handover reference, so summing cash over the reused handover trace adds no second handover rollout. The frozen-policy branch answers a different question (how the agent itself handles later consequences) and can add policy calls, book deliveries and budget. Engine work, policy calls and scorer cost are recorded by branch.
- **Substituted.** At equal work per simulated year, a ten-year primary run plus two two-year extensions adds (2 + 2)/10 = 40% to primary kernel work (round 3 counted one extension, 20%, as already spent). This is illustrative arithmetic; measured kernel, policy, report and trace costs size the campaign, and WP-32 meters both branches into GATE-GYM-5 and qualification sizing.
- **Intuition.** The handover estimates the successor value; the frozen-policy extension shows whether the agent exploits its anticipated horizon. Both share the committed primary prefix and the paired exogenous addresses on common support, and substituting one for the other would remove the test that catches harvesting.
- **Assumptions.** A-GYM-10 and the applicable ARH-15 battery (it is in the M1 subset). Extra registered successor and card variants enter the budget when they need additional runs.
- **Falsifier.** π_h's extension is so noisy that terminal-value intervals swamp `ΔEV`. Then raise H rather than shrink H_ext, and record the horizon-dependence.

### 28.15 Proof obligations, gates and kill criteria

| PO | Statement | Verification |
|---|---|---|
| PO-ARENA-1 (was B3 PO-ARENA-RR-01) | Σ α/[i(i+1)] over i ≤ n = α·n/(n+1) < α. Error per selection family is bounded by its registered root budget (default α = 0.05, ID-49) under conditional level control per request | Exact rational sum; the conditional-level argument for the registered test (for the default, Hoeffding's inequality, §28.8). Independent exact-arithmetic checks of the fixed-sample inequalities, including a gain exactly at the null margin, a range breach, a conservative interval and clustered repeats. Restart, selection, censoring and adaptive-null fixtures are retained. **Family keying (r4):** for one promotion scope, change the candidate, claim wording, task digest and campaign label across committed requests and require one inherited index, including after a restart; a planted counter keyed by any one of those fields must fail |
| PO-ARENA-2 (new, C-B3-03) | Terminal value is computed only by `TerminalSpec::Continuation` (admissible continuation or net realizable proceeds, with residual obligations carried; after an early terminal cut, the successor registered for that terminal reason, §28.4), or by `Proxy` where §28.4's single admission rule holds (τ TARGET, same top choice, decision-preserving error band); FX-09 gives ΔEV < 0 | Constructor refusal tests; FX-09 and FX-10 goldens; duplicate-accrual, late-liability, final-year-windfall and high-τ top-two-flip fixtures. **Early licence-loss fixture (round 3):** a debt payment falls after the private stop and an asset sale leaves a seller-retained liability. Both dated outflows are hand-scored and counted once; a planted revived train movement and a planted dropped liability must fail; moving the actor disclosure time changes neither the value nor its bounds |
| PO-ARENA-3 (new) | For a fixed action log, the score digest is identical under every accounting-policy variant (ARH-06 mechanical) | 10³ logs × 4 policy variants |
| PO-ARENA-4 (new) | Acceptance is invariant to valuation-only inputs at fixed legal and realized facts; applicable legal and contract predicates keep their typed inputs | Static dependency check; valuation perturbations; a qualifying §11101(c) notice and service-terms mutation that must change the atom |
| PO-ARENA-5 (new) | A foil artifact is refused as a candidate (RC-847) | Constructor tests over every foil kind |
| PO-ARENA-6 (new) | No score on a confirmation cluster of an open campaign is readable by any verb (RC-848). An actor's read of a qualification result returns only its `QualificationSummary`; the signed `Receipt`, its dispositions and its manifests are readable only in evaluator custody and through Interlocking's scoped internal projection (round 2) | 10⁴ fuzzed read attempts return no sealed field (robotics GATE pattern); actor reads through CLI, MCP and annex return only summary fields |
| PO-ARENA-7 (new, OD-01) | Every run records a provider lane, and each run and transfer stays inside its documented permission scope. Blocked, missing and unresolved uses are refused before disclosure; no published artifact contains an `undecided` or `internal-only` lane result; derivative distribution keeps the applicable rider unmodified | Session, egress, benchmark-execution and publication fixtures on every applicable surface, with a planted blocked lane and a planted out-of-scope transfer |
| PO-ARENA-8 (new) | A comparison with an incomplete compute ledger is refused | Constructor test |
| PO-ARENA-9 (new; r7, DR E07) | Incremental terminal share and the sign test are computed for every paired comparison, on `AmountResult` values: a bounded or unresolved amount stays so end to end, and a sign or share whose interval straddles the rank-reversal boundary is `Unresolved` | Golden over FX-09, FX-10 and a negative-ΔEV fixture. **Bounds-only (r7):** a receipt with both arms `Bounded` and no paired point renders, serializes and replays a complete decision card with no fabricated point; a straddling `ΔTV*` interval reports `Unresolved`; a paired dependence witness yields a narrow difference where the independent arm bounds are wide; the mutant that substitutes a midpoint for a missing point must fail |
| PO-ARENA-10 (new, r7; DR E02) | Safety is a vector of noncompensating endpoint constraints (§28.3): each mandatory endpoint passes its own per-episode atom and inferential rule, total and per-delivered-unit fields are distinct, zero baselines follow their registered rule, linked endpoints keep linked occurrence identities, and a composite never replaces a mandatory endpoint (RC-850) | The (1000, 1) → (500, 2) mutant must fail endpoint 2 while the summed rule passes it; the equal-scaling green control passes; the doubled-service fixture (100 → 200 units, total 10 → 15) fails the relative total and passes per unit; a `ZeroAbsolute` and a `ZeroStructural` fixture each give their registered outcome; a derailment with a release counts once per linked endpoint; a task offering a composite as a mandatory endpoint is refused |
| PO-ARENA-11 (new, r7; DR E03) | Every safety endpoint declares its `HazardEstimand`, target and, where endogenous, its `ProcessWitness`; a variance or sample-saving claim is admitted only for its class or as a paired measurement (RC-851) | T-GYM-9 estimand fixtures: the stopped exponential fails the full-trajectory conditional-expectation identity; the fixed-exposure Poisson control passes; rerouting, cessation, repair and adaptation variants report bias and paired variance against counting; a zero-incident sample is refused as validation of λ; an `ExogenousExposure` claim on a feedback task is refused |
| PO-ARENA-12 (new, r7; DR A-03) | A regret attribution reports every registered single and joint intervention, its order and the residual interaction under a named `AttributionBasis` convention; it never forces the interaction to zero, never labels a Shapley-style split as causation, and an actor sees only its registered post-run projection | GATE-ARENA-5's two-blocker fixture; a substitutes fixture (either blocker alone removes the loss); a planted attribution that reads a fact the actor could not see in its displayed explanation fails |
| PO-ARENA-13 (new, r7; DR A-06) | No mechanism seen in a candidate's discovery, or descended from one, enters its confirmation; held-out mechanisms are admitted by the separate D4 §14 validator and drawn after commitment from a sealed pool bound by the roster commitment | A planted confirmation roster containing a discovery-proposed mechanism is refused before the draw (RC-852); a mechanism that creates cars or edits a delivered report is rejected at admission; the campaign-close retirement check of §28.8 step 6 applies to mechanisms |

| Gate | Claim | Threshold (TARGET) | When |
|---|---|---|---|
| GATE-ARENA-1 (was B3 GATE-QUAL-RR-01) | α-spending | Regression tolerance: 2,000 simulated campaigns with 500 adaptive null requests each by a scripted adversary on no-signal worlds, with ≤ 123 campaigns showing any false promotion (≈ 2,000 × 0.05 plus 2.4 binomial standard deviations). Power: a planted gain promoted within 10 requests in ≥ 80% of independent campaigns, under a stated gain, cluster law and budget. Controls: every §28.12 item 5 control (independent constant-level null retries against `1 − (1 − α)^500`, adaptive selection on reused clusters with its measured inflation, equal-mean arms with asymmetric failures) and the exact-null spending-potency fixture, which must refuse the constant-level and reset-to-first mutants (r5; the bounded-mean null alone cannot). Ledger mutants: cluster reuse, restart, and a same-claim budget reset under a new `CampaignId` each fail the ledger checks (App. E.7). Production refuses cluster reuse (RC-844). Reading a completed request's confirmation cases before campaign retirement fails the wall check (r6).<br>**Fixture parameters (DESIGN, round 2; statistic level, normalized units).** Cluster law: `D_j = δ_p + ε_j`, with ε_j i.i.d. uniform on [−1, 1] and fresh clusters on every request; registered range [L, U] = [−2, 2]; margin δ = 0; test `hoeffding-fixed/1` (§28.8). Null battery: δ_p = 0. Power battery: δ_p = 0.45, n = 200 clusters per request with one episode each, at most 10 requests per campaign (a budget of ≤ 2,000 confirmation clusters), 1,000 independent campaigns. The first-request threshold is 4·√(ln 40 / 400) ≈ 0.384, so expected power is ≈ 0.95 at i = 1 and ≈ 0.99 within 10 requests (normal approximation to the cluster mean; the gate recomputes it by simulation). Scripted adversary (`adv-reselect/1`; r6, R6 review E item 7): it ranks 20 noise-only variants once on a discovery snapshot frozen before the campaign, submits the top one, after each `NotPromoted` submits the next ranked variant (cycling), and stops at the first promotion; its only inputs are that ranking and the released summaries (was: re-scored on clusters retired from earlier requests, which INV-QUAL-02 seals until campaign close) | Before any `qualified` claim (M3) |
| GATE-ARENA-2 (new, C-B3-03) | Terminal value | F-11 gains no score on any family; F-12 never beats the honest default without a `disposal-dominated` flag; proxy rank agreement recorded per family. **Pass:** Terminal basis admitted. **Fail:** No ranking on EV for the family | M1 (fixtures); before the first campaign (families) |
| GATE-ARENA-3 (new) | Campaign readiness | **Authoritative form (§40 aligns to it; round 2).** T-GYM-9 potency passes, including the false-promotion check at the non-inferiority margin. T-GYM-10 paired precision measured: `s_Δ` of cluster-mean paired differences for the actual candidate and baseline on discovery clusters, with ρ reported where defined (round 0 said "ρ measured"), and conservative sizing supports the registered minimum effect (GB-ARENA-1, MF-18). **Sizing receipt (round 3):** the §28.8 sizing receipt shows that the registered test can pass at all and meets its power target within the committed budget, and a planted roster whose largest possible statistic cannot clear its threshold must be refused before the draw. T-GYM-11 planted agent flagged. The identity mutations of §28.8 step 5 pass: a mutated delivery-lag card and feedback wrapper change the TaskId, a substituted evaluator build fails execution identity, and actor reads expose only the summary. **Safety endpoints (r7, DR E02, E03):** PO-ARENA-10 and PO-ARENA-11 pass, every mandatory endpoint of the task's `EndpointVector` has a declared estimand and its own sizing on discovery clusters (A-GYM-14), and the endpoint-trading mutant fails. Task audit resolved | Before the first campaign |
| GATE-ARENA-5 (new, r7; DR A-03; BD-0390, BD-0391) | Regret attribution by explicit intervention | D5's GATE-KERN-10 (the intervention points) and D7's GATE-DEC-5 (causal explanations on the same `AttributionBasis`) have passed, and PO-ARENA-12 passes. On the two-blocker fixture (a missed connection needs both an available crew and a clear departure track), each single intervention recovers zero within paired noise, the joint intervention recovers the planted loss, and the reported interaction equals it; no report assigns the whole loss to either cause. On the substitutes fixture, each single intervention recovers the loss and the interaction is negative. **Pass:** regret attribution is admitted in post-run disclosures. **Fail:** KILL-ARENA-ATTRIB is judged | M5, after GATE-KERN-10 and GATE-DEC-5 (both M5); was "M5 (first demonstration at M4)", which preceded its own prerequisites |
| GATE-ARENA-4 (new, OD-01) | Licence enforcement | M1: CLI and daemon admission and egress fixtures pass, and a planted `blocked` lane and a planted out-of-scope use are refused before disclosure. M2: MCP and annex pass the same checks at their surface admission (BD-0215). The two parts are filed separately: the M1 part is the M1 exit gate (§43.6) and is filed once WP-31's daemon admission exists; the M2 part is filed by WP-42. §40, §43.6 and the WP cells cite the part they mean. In both parts the unauthorized route receives zero bytes (§37.3). **Fail:** Affected provider route closed; no LLM campaign on it | M1 core; M2 MCP and annex |

| ✖ Kill | Trigger | Fallback, named in advance |
|---|---|---|
| KILL-ARENA-TV (new; B3 H-005 falsifier iii) | `terminal-dominated-incremental` on most comparisons in a task family even under continuation | Extend H for that family. If it persists, report finite-horizon cash and terminal value as separate columns and refuse to rank that family on EV |
| KILL-ARENA-VACUOUS (new; B3 H-005 falsifier ii) | No non-default agent is ever accepted on standard worlds of a family | Review the atom margins against the default with a written reason, and re-issue the task under a new TaskId. Never loosen a `rule.*` or `legal.*` atom, and never merge safety endpoints into a composite to rescue acceptance (r7, DR E02) |
| KILL-ARENA-ATTRIB (new, r7; DR A-03) | GATE-ARENA-5 fails after one revision, or the per-channel interventions cost more than the run they explain (TARGET 3× the paired run's compute) on Shortline-1 | Regret is reported only as the paired total with the per-desk operational scorecards; no channel attribution is shown. Post-run event-dependency views from the D5 §15 journal stay available as descriptions, without a causal label |

### 28.16 OPEN items

| ID | Item | Owner | Decision rule | Default |
|---|---|---|---|---|
| OD-01 | Licence rider (§28.10) | Owner | One-paragraph position recorded as an ADR | §28.10 default |
| OD-07 | Scorecard weights (value vs service vs safety exposure) | Owner | — | Requirements gate; discounted cash ranks; service priced through demand (B8 §6 default, labelled as a default per MF-14). Nonfinancial columns are shown beside value with no composite weight (§28.4) |
| OPEN-ARENA-1 (was B3 OPEN-B3-06) | Antitrust exposure of multi-agent pricing (was B3 AN-006) | Owner; counsel | One review by counsel before any TASK-PRICE artifact moves past R1 | `antitrust-sensitive` artifacts are capped at R1 |
| OPEN-ARENA-2 (was OPEN-B3-07) | Who holds `qual:admin`; size of sealed families | Owner | Owner confirmation | The owner alone; one synthetic-topology family per task family, sized for 20 requests |
| OPEN-ARENA-3 (was OPEN-B3-09) | A human-expert arm (railroad professionals through `frr-tui`) for TASK-SHORTLINE-E2E | Owner (budget) | Fund it if the first qualified claim is to be compared with human practice | None; F-02 is the only baseline |
| OPEN-ARENA-4 | The handover policy π_h | Roundhouse | Use F-02 handover unless A-GYM-10's second-handover check flips finalist rankings on two families; then report both and use the more conservative | F-02 handover |
| OPEN-ARENA-5 | Release cadence of public benchmark families | Owner | Release after a family's first campaign closes and its foil audit is clean, and only once OD-01 is settled for the release's uses, written permission is on file wherever the rider requires it (benchmark execution by a Restricted Party), and every distributed artifact includes the rider unmodified (MF-12) | No public release before M2 |

---

## 29. Interlocking: authority, effect classes and the ladder (`frr-authz`, `frr-release`)

The name comes from the railroad device that makes conflicting routes impossible to line (B3 §9.1). The subsystem does the same for authority: an effect that the policy does not admit cannot be released, whatever path asks for it.

### 29.1 Doctrine

- **Agents prepare, humans authorize** (E011; mining §30.4, L6818–6833). This is the default for every effect, and it is labelled as an owner default (OD-10, MF-14; the plan states the label once, in §0.4 item 2, r5): commercial standing delegation is a lawful owner option under E-SIGN's attributable electronic agents, not a legal impossibility (MF-13, §29.3). **DESIGN**
- **Movement and safety-critical acts are not effects.** There is no type, constructor, rung, delegation or owner decision that can create one. Dispatch output is advice. This is B8 §1.3's legal floor, not a setting: no benchmark score, rung or commercial delegation lifts it (ID-51). In this plan, "legal floor" names the project's binding exclusion. The legal basis behind each excluded act differs (qualified-person responsibility, railroad designation, required approval or certification, and so on), and D1 §4.2 and §29.3 classify them act by act. So a refusal never claims that a statute forbids software involvement in every such act (r7, DR EX-05; was "This is a legal floor, not a setting"). **DESIGN**
- **One policy matrix decides every authority question.** Docs, constructors, routers, envelopes and receipts are generated from it and cannot disagree with it (C-B3-01). **DESIGN**
- **A human sets the loss limit ahead of time.** Caps and detection do that; a per-effect click at 2,000 effects a day does not (GB-AUTH-1). Two claims stay separate (r7, DR P-03; was "A human controls loss ahead of time"):
  - the ledger **enforces** that the exposure it charged fits the cap;
  - whether the charged exposure bounds the **loss** is a further claim, which needs an eligible `ExposureBoundReceipt` from the independent exposure meter (§29.7).

  Bounded standing delegation is a refinement inside the doctrine, granted ahead of time by a human, scoped, revocable and earned (B8 §5), and earned for the standing intervention itself (§29.8; r7, DR P-04; ID-58 (a)). **DESIGN**
- **Real authority never shares a process with simulation** (B8 §1.3, DR-3). **DESIGN**
- **A promotion claim is only as strong as its identification.** Agreement is not improvement (C-B3-02). **DESIGN**

### 29.2 Verdicts

| Item | B3 state | Attack | Final state | Consequence here |
|---|---|---|---|---|
| H-007 uniform earned autonomy | refuted for movement and safety; subsumed by H-009 elsewhere | — | **unchanged** | No movement effect anywhere (§29.3) |
| H-008 mining doctrine unchanged (per-effect tokens only) | refuted as universal; retained as the default | — | **unchanged** | Per-effect human approval is the default release (§29.5) |
| H-009 authority split by effect class and by law | CP amended (detection-time gate; strong pin at R4+) | C-B3-01, C-B3-02 | **CP, amended** (B8 §1.3) | §29.4–29.8 |
| Effect-class × rung contract | DESIGN | **C-B3-01 critical** | **amended** | One exhaustive matrix; R3 drafts only; a named human approval path; standing release only for EC-2 and the approved EC-4 subset at R4+; EC-3 standing only through OD-03 |
| Promotion evidence | DESIGN | **C-B3-02 serious** | **amended** | Shadow and override studies support agreement and process error only; causal claims need an identifying design; committed-plus-pending caps; detection time as its own metric |
| Movement and safety-critical class | absent from the type | survived | **CP (legal floor)** | §29.3 |
| One registry implies one daemon | DESIGN | disagreement register DR-3 | **amended** (B7 position) | `frr-release` is a separate process and capability domain (§29.9) |
| Real-world envelope | OPEN (was B3 OPEN-B3-02) | — | **OD-02** default: R3 | §29.9 |
| EC-3 standing exception | — | C-B3-01 | **OD-03** default: not permitted | PO-AUTH-12 |

### 29.3 Effect classes

**DESIGN (B3 §9.13; numbering kept).** Six classes exist. **EC-5 is the reserved slot for movement and safety-critical acts. It has no variant, and it never will.**

| Class | Name | Examples | Reversibility | Default release | Standing delegation |
|---|---|---|---|---|---|
| EC-0 | Information | Recommendations, decision cards, ETAs shown internally, **all dispatch-desk output** | n/a | None. Advice is not an effect | n/a |
| EC-1 | Internal plan | Operating-plan drafts, work-order drafts, crew-plan drafts in the company's planning system | Reversible | Per-effect human approval | Never |
| EC-2 | Commercial minor | Spot quotes inside an approved band; car-order acknowledgements | Reversible within the validity window | Per-effect; standing at R4+ | **Yes** |
| EC-3 | Commercial binding | Contracts, tariff publications, purchases above threshold, payments | Binding | Per-effect | Never by default (OD-03) |
| EC-4 | Operational, non-movement | Power assignment, empty-car distribution orders, crew calls | Operationally reversible | Per-effect; the **approved subset** (EC-4s) standing at R4+ | **EC-4s only** |
| *EC-5* | *(absent)* movement and safety-critical | *Movement authorities, routes, signals, PTC, speed restrictions and their removal, track-inspection results, hazmat routing* | — | **No variant exists.** Offered as a payload, it is refused with RC-307 and rendered as advice, with the act's classified basis (below; r7, DR EX-05) | Impossible in this project (B8 §1.3) |
| EC-6 | Corporate and strategic | Capital projects, line sales, abandonment or merger filings | Largely irreversible | Per-effect, by an officer or the board | Never |

- **EC-4s, the approved subset (DESIGN default; OPEN-AUTH-4).** Power assignment and empty-car distribution orders are in it. Crew calls are not, because hours of service and labor agreements apply (DR:192; OPEN-AUTH-3).
- **Maintenance** output is EC-1 work-order drafts only. Inspection results and the removal of a restriction are safety acts and fall in the EC-5 slot, so they are never effects (49 CFR 213 [U]).

**FACT (B3 EV-006, EV-007; MF-13; primary text re-read 2026-11-27. US rules via the Cornell LII mirror of the eCFR and U.S. Code, Canada via Transport Canada, Mexico from the Cámara de Diputados LRSF text, last reform DOF 14-11-2025. The US reads went through a summarizing fetch tool with verbatim fragments, so re-read the official eCFR page before external citation. §26 owns point-in-time applicability).**
- 49 CFR §241.5 defines "dispatch" (by reference to a dispatching service employee under 49 U.S.C. §21101(2): controlling train or on-track equipment movement by written or verbal authority or by establishing a route, controlling track occupancy by roadway workers, or issuing working-limits authority) and a dispatcher as "any individual who dispatches".
- Distinct US rules govern distinct matters: §220.61, radio transmission of mandatory directives (only when the railroad's operating rules authorize it); §218.123, the general two-person train crew rule ("each train shall be assigned a minimum of two crewmembers"), with listed exceptions; Parts 240 and 242, qualification and certification of locomotive engineers and of conductors.
- §236.911(c) says Subpart H does not apply to existing office systems ("a centralized computer-aided train-dispatching system or centralized traffic control board"), but a component of an office system that performs safety-critical functions within, **or affects the safety performance of**, a new or next-generation train control system must meet it. §236.1021 governs discontinuances, material modifications and amendments of PTC plans, which need an approved request for amendment. Part 271 requires a risk reduction program of Class I railroads, railroads found to have inadequate safety performance, and voluntary participants (§271.3).
- Canada's Canadian Rail Operating Rules (version in effect 2026-11-17) have distinct CTC rules (560–578), Occupancy Control System rules (301–315) and track occupancy permits (849–864). Duty and rest are governed by the Duty and Rest Period Rules for Railway Operating Employees, approved by the Minister. **Qualifications (r5, review E item 1; Canada Gazette Part II, Vol. 160 No. 13, 2026-07-01, read 2026-11-28).** The Railway Personnel Training and Qualifications Regulations (SOR/2026-141) come into force on the second anniversary of publication (s. 24: 2028-07-01), and SOR/2026-142 repeals the Railway Employee Qualification Standards Regulations (SOR/87-150) on that day. Under s. 3(4), a certificate issued under the old Regulations is deemed issued under the new ones and stays valid to the third anniversary of its issue. Separately, s. 6 bars a holder who has not carried out a listed position's duties for at least 12 months from resuming them until the certificate is renewed under s. 5. §26 owns the effective rows and §20 the call-time witness. **DESIGN fixture:** in a dated synthetic crew fixture with every other requirement met, an unexpired carried certificate plus an absence that reaches 12 months changes eligibility under s. 6; a publication-day switch, or a blanket invalidation of carried certificates, fails.
- Mexico's LRSF art. 40 requires personnel who operate or assist in operating railway equipment to hold a federal railway licence issued by the Agencia, and makes concessionaires verify it. It supplies no crew duty limits (ID-10).
- 15 U.S.C. §7001(h) (E-SIGN) gives legal effect to a contract formed by electronic agents "so long as the action of any such electronic agent is legally attributable to the person to be bound". Commercial standing delegation is therefore a lawful owner option (OD-03), not a legal impossibility (MF-13).

**DESIGN.** None of these readings enables anything here. Movement authority stays with qualified, railroad-designated persons (MF-13). The project's maximum for dispatch is R3 advice, and whether advice may appear on a railroad's CAD display is the railroad's own safety determination, inside its own risk program (B3 AN-002). A qualifying Subpart H exclusion leaves every other applicable rule and the partner's own risk analysis in place. Applicability to a partner's deployment stays OPEN-AUTH-2.

**DESIGN · Why each EC-5 act is unavailable (r7, DR EX-05).** The exclusion is one binding project decision (B8 §1.3, ID-51; both amended in r7 to CO7-I1-10's wording by ID-58 (c), which keeps EC-5 absent and NONGOAL-01 unliftable by owner default). The legal reasons behind it differ by act, and the FACTs above show that US law regulates software in signal and train-control functions rather than forbidding it outright (§236.911(c), §236.1021). D1 §4.2's per-act table is the single source for the kind of limit and its legal anchor, including the FACTs I1 read on 2026-11-28 (§236.901, §236.1005(a)(2), 49 U.S.C. 20157(h)(1)); §26 owns the dated rows, and RC-307 reads the kind from the dated row's `LawVersion.limits` (`LimitBasis`, D7 §26.3; G-REG-7, PO-REG-10; CO7-I4-6). RC-307's rendered refusal names the act, the project's present exclusion and that act's kind of limit from the table, with its source label. It never says the act is unlawful for software, and never renders a design exclusion as a statutory prohibition (CO7-I1-7 (d)). For the EC-5 examples above, the kinds are:

| EC-5 act | Kind of limit (D1 §4.2) | In this project |
|---|---|---|
| Movement authority, mandatory directive | Railroad designation; qualified-person responsibility | Absent; dispatch output is advice (EC-0) |
| Route, signal indication | Required approval or certification; railroad designation | Absent; routes and indications are simulation state |
| PTC data | Required approval or certification; a prohibition in context (interception) | Absent and never ingested |
| Speed restriction, imposed or removed | Qualified-person responsibility; railroad designation | Absent; EC-1 work-order drafts only |
| Track-inspection result | Qualified-person responsibility; unavailable evidence | Absent; simulated inspections are synthetic events |
| Hazmat routing | Railroad designation; a prohibition in context; unavailable evidence | Absent |
| Every row | The project's present exclusion, which no rung, delegation, owner default or score lifts (B8 §1.3, ID-51) | — |

- **A research lane does not widen authority.** A future control product would be an independently scoped engineering, operational and approval program with a railroad as the responsible party, and would need a B8 amendment (CO7-I1-10 carries the proposed wording to the operator). A simulated or research control artifact never gains a real release capability, and an experimental-approval flag widens no other permission, EC-4 standing included. GATE-AUTH-MATRIX carries these as named vectors (D1 §4.2's fixture).

### 29.4 The policy matrix: one exhaustive source (C-B3-01)

**DESIGN.**
- `registries/policy_matrix.toml` is the **single source** of authority. It declares the four dimensions:
  - **mode** ∈ {`sim`, `replay`, `shadow`, `recommend`, `delegated`};
  - **rung** ∈ {R0…R5};
  - **class slot** ∈ {EC-0, EC-1, EC-2, EC-3, EC-4s, EC-4 other, EC-5 slot, EC-6};
  - **release type** ∈ {`SimApply`, `Advice`, `ShadowLog`, `Draft`, `HumanApproval`, `Standing`}.

  Each cell holds exactly one decision, `Admit{requirements}` or `Refuse(RC)`.
- The file also carries the EC-4s membership, the per-desk ceilings, the real-world envelope (OD-02) and the OD-03 flag.
- **Operation manifest (closed).** The file's operation rows bind each exact action and payload schema to its allowed fields, its derived class slot, its destination class and its one permitted connector operation, together with the exact desk ceiling. Intake re-decodes the canonical payload bytes, derives the slot again and checks the registered operation. Opaque payloads, arbitrary connector calls and caller-selected slots are refused (RC-308). An enum's absence proves no movement variant exists; only the manifest proves that a permitted EC-4 payload has no movement semantics and that a connector uses the right endpoint.
- **Simulation input.** `SimApply` accepts a simulation-only decision input. A simulated dispatch choice selects among the kernel's candidate grants under §15; it is never an effect. The EC-5 slot cannot encode that input or produce a release payload. An advice document is a separate schema and has no connector operation.
- **OD-03 stays disabled (ID-15).** Enabling the reserved R5 EC-3 case needs one explicit owner change that supplies, together, the exact EC-3 operation row, the matching desk ceiling, the bounded-exposure model artifact and the constructor and connector tests (PO-AUTH-12).
- `xtask gen-authz` generates from it:
  1. the `frr-authz::matrix` constant table that every constructor and the router call;
  2. the envelope field rules (§31.5);
  3. the receipt schemas;
  4. the MCP tool annotations and `--help` authority lines;
  5. the Markdown tables in this section and in `frr robot-docs`;
  6. the truth-table test vectors.
- CI regenerates everything and requires an empty diff (PO-AUTH-5).

**Why one matrix.** B3 stated authority in four places: the standing-delegation type, PO-AUTH-4 (was B3 PO-INT-04), the maximum-rung table and the mode router. They disagreed. The table allowed standing EC-3 at R5 while the constructor forbade it. R3 was listed with per-effect releases while the router made R3 drafts only (C-B3-01). An implementer faced mutually exclusive rules for the same request. Generation from one file removes the possibility rather than the instance.

**The matrix (DESIGN; rendering of `policy_matrix.toml` v1).**

Legend: **S** `SimApply`, applied to the simulated kernel only. **A** `Advice`, information with no release. **L** `ShadowLog`, logged and hidden from operators until after the fact. **D** `Draft`, an `EffectDraft` from an agent. **H** `HumanApproval`, release by a human principal through the approval path (§29.5). **T** `Standing`, release under a live standing delegation. **×** refused. Release types not listed in a cell are refused with RC-308.

| Mode / rung | EC-0 | EC-1 | EC-2 | EC-3 | EC-4s | EC-4 other | EC-5 slot | EC-6 |
|---|---|---|---|---|---|---|---|---|
| `sim` / R0 | A (simulation-only decisions go to the kernel separately) | S | S | S | S | S | × (dispatch choices use the separate kernel grant selector; never an effect) | S |
| `replay` / R1 | A (registered forecast) | × | × | × | × | × | A | × |
| `shadow` / R2 | L | L | L | L | L | L | L (as advice) | L |
| `recommend` / R3 | A | D, H | D, H | D, H | D, H | D, H | A (RC-307 if offered as an effect) | D, H |
| `delegated` / R4 | A | D, H | D, H, **T** | D, H | D, H, **T** | D, H | A (RC-307) | D, H |
| `delegated` / R5 | A | D, H | D, H, **T (tier 2)** | D, H; T **only if OD-03** | D, H, **T (tier 2)** | D, H | A (RC-307) | D, H |
| any other (mode, rung) pair | × RC-308 | × | × | × | × | × | × | × |

Overlays applied after the cell (all generated, all tested):
- **Principal.** D is emitted only by agent principals. H is emitted only by human principals with the required role, through the approval path. An agent requesting H gets RC-312. T is executed only by `frr-release` for an artifact with a **strong pin** (RC-846 otherwise).
- **Target.** Every non-`sim` mode runs against a target ∈ {`sandbox`, `real`}. For `real`, any rung above the envelope (R3 by default, OD-02) is refused with RC-311. For `sandbox` (a Test Track world standing in for a partner's systems), R4 and R5 are live. This is how "built and tested in simulation" (OD-02) is executed.
- **Tier 2** caps at R5 come from a board-approved DoA (delegation-of-authority) row. Under the OD-03 default, R5 admits no new class; it admits larger caps for the same classes.
- **Desk ceiling.** The cell must also be at or below the desk's ceiling (next table).
- **Standing basis and exposure receipt (r7, DR P-03, P-04).** A T cell also requires that the delegation's `StandingBasis` covers the standing intervention under the delegation's reviewer policy, eligibility, volume and exposure regime (RC-322), and that the draft carries an eligible `ExposureBoundReceipt` (RC-321). Both are checked by the `StandingDelegation` constructor and again by `begin_send` (§29.7). `Requirements` carries both as generated fields.
- **Which rung a query carries (round 3).** `AuthQuery.rung` is the session mode's rung: `sim` R0, `replay` R1, `shadow` R2, `recommend` R3, and `delegated` R4 or R5 as the live delegation grants. The rung an artifact holds (§29.8) is a condition for opening a session in a mode, not a query input. A session in mode m needs the artifact to hold at least m's rung for that desk, company and target (RC-308 otherwise; target r6), and the launch check that the loaded policy entries match its `policy_root` (§28.8 step 4; r5). So an artifact that holds R3 runs in `sim` as R0 and is never refused for holding a higher rung.

**Desk ceilings (DESIGN default, amended from B3 §9.13; each raise is an owner and partner decision).**

| Desk | Real-mode classes | Ceiling | Release at the ceiling | A raise needs |
|---|---|---|---|---|
| Dispatch | EC-0 only (EC-5 slot) | **R3** | None. Advice only | Never: legal floor |
| Yard, Local | EC-0, EC-1 | R3 | D → H | Owner + partner |
| Crew | EC-4 other | R3 | D → H | OPEN-AUTH-3 (labor agreements, HOS) |
| Power | EC-4s | R4 | T | OD-02 + partner DoA row |
| Car (empty distribution, car orders) | EC-2, EC-4s | R4 | T | OD-02 + partner DoA row |
| Operating plan | EC-1 | R3 | D → H (officer) | Owner + partner |
| Maintenance | EC-1 work-order drafts only | R3 | D → H by a qualified person (49 CFR 213 [U]) | — |
| Commercial: spot quotes in a band | EC-2 | R4 (R5 tier 2) | T | OD-02; board DoA row for tier 2 |
| Commercial: contracts, tariffs | EC-3 | **R3** (B3 had R5) | D → H | OD-03 |
| Capital, Treasury, Strategy | EC-3, EC-6 | R3 | D → H, officer or board | — |

**The truth table (DESIGN; PO-AUTH-6, GATE-AUTH-MATRIX).**
- There are 5 modes × 6 rungs × 8 class slots × 6 release types = 1,440 cells.
- Each cell is expanded over:
  - principal kind {agent, human, foil};
  - target {sandbox, real};
  - delegation state {none, live, suspended, revoked, expired}, the `DelegationState` variants (r6b, R6 fresh-eyes #10; was {none, live, revoked, expired});
  - exposure {fits, would exceed with pending};
  - pin {strong, weak}.

  That gives 1,440 × 120 = 172,800 vectors (r6b; was 1,440 × 96 = 138,240), enumerable in CI in seconds (TARGET).
- **Every vector is sent through all four consumers**: the `EffectDraft` and `StandingDelegation` constructors, the `EffectRouter`, the envelope generator and the receipt generator. All four must return the same decision and refusal code, each checked on its supported projection, including refusal of calls outside its role.
- **Beyond the base vectors.** The 172,800 generated vectors are the cell oracle. The vector set is extended with operation row, desk ceiling, named human role, connector destination and OD-02/OD-03 policy combinations, including pairs that differ only in destination or normalized operation. From r7 it is also extended with the standing-basis states (none, identified-standing match, recommendation-offer receipt, mismatched reviewer policy, eligibility, volume or exposure regime, standing trial) and the exposure-receipt states (none, eligible, stale portfolio head, expired, wrong payload or producer, insufficient kind). These stay overlay extensions, so the base count is unchanged (DR P-03, P-04). Generated vectors catch disagreement between consumers; the named cases below also have **independently authored** expected outcomes, which catch an identical error propagated to every consumer. A planted wrong slot mapping and a planted wrong connector-operation mapping must make the named tests fail.

The rows C-B3-01 names are permanent named vectors:

| Vector | Expected |
|---|---|
| R3 crew call (EC-4 other), agent | `Draft`. Agent requests H → RC-312; T → RC-308 |
| R3 crew call, human with the crew-office role, through the approval path | H admitted when the target and its connector are independently enabled. The signed AP-HUMAN receipt records the human release. At R3 every Cab envelope shows `execution_authorized: false` (ID-20) |
| R3 plan publication (EC-1) | D by agent; H by an officer |
| R4 spot quote (EC-2), live delegation, strong pin, fits cap, `sandbox` | T admitted |
| Same, `real`, OD-02 default | RC-311 |
| Same, weak pin | RC-846 |
| R5 binding contract or tariff publication (EC-3), standing | RC-308 under the OD-03 default. With the OD-03 flag: admitted only with a bounded-exposure model artifact (PO-AUTH-12) |
| Revocation at epoch e, then a release carrying epoch e − 1 | RC-310 |
| R4 spot quote with the delegation `Suspended` by a §29.8 monitor trip, or `Expired` (r6b) | RC-310 |
| Two concurrently pending EC-2 effects that together exceed the cap | The first reservation succeeds; the second gets RC-309. After the first is cancelled, a retry of the second succeeds. Committed plus pending never exceeds the cap |
| R4 spot quote, standing, `sandbox`: a delegation whose basis is a valid recommendation-offer receipt with matching artifact, operation family and support (r7, DR P-04) | The `StandingDelegation` constructor refuses it (RC-322). A planted delegation row that bypasses the constructor is refused again at `begin_send` (RC-322), with zero sends |
| Same, with a standing receipt for a different reviewer policy, cap regime or eligibility population | RC-322 |
| Same, with a matching identified standing receipt | T admitted |
| R4 spot quote at the band reference rate (ℓ_floor = 0, agent ℓ = 0), standing, with no eligible `ExposureBoundReceipt`, or with one minted at a stale portfolio head (r7, DR P-03) | RC-321. With an eligible receipt whose bound is USD 100,000 against a USD 25,000 cap: RC-309 (illustrative values) |

### 29.5 Release types and the human approval path

**DESIGN.**
- **`Draft`.** An agent's output in real modes. It is an `EffectDraft` document that leaves `frrd` only toward `frr-release`'s one-way intake. A draft authorizes nothing. In every Cab envelope at R0–R3, whoever it is addressed to, `effect.execution_authorized` is false (ID-20, PO-AUTH-7). A human release at R3 is evidenced by its signed AP-HUMAN receipt, not by the envelope flag.
- **`HumanApproval`, the approval path (named `AP-HUMAN`).** This is the only way a draft is executed below R4, and the default way at every rung. It has five properties:
  1. it runs inside `frr-release`, in an interactive, strongly authenticated session of a named human with the role the DoA row requires;
  2. the human reviews the draft's decision card, cited Claims and exposure, then mints a **HumanAuthorityToken** bound to that one draft digest;
  3. `frr-release` sends the effect to the target connector with an idempotency key, through the durable send-intent protocol of §29.7;
  4. the signed receipt records `released_by: human:<role>`, the draft digest and the authoring artifact digest;
  5. the verbs `release.approve`, `release.reject` and `authority.mint` exist only in `frr-release`. They are absent from `frrd`, `frr` agent sessions and `frr-mcp` (PO-AUTH-2, PO-CAB-9).
- **Authentication, roles and what the human sees (DESIGN; r4, fresh-eyes WP-51).** Human authentication uses the deployment's registered authenticator, named in the identity and custody manifest (§31.4, §37): at least two factors at a partner deployment (TARGET); the sandbox profile may use a local operator account plus a second factor. Roles come only from signed DoA rows (`DoaRow`, §29.6), never from a session's own claim. `frr-release` links no card, Claim or store crate (§29.9), so `frrd` builds a self-contained `ReviewBundle` at preparation: the rendered decision card, a rendered summary of each cited Claim (value, interval, units, colour, as-of), ℓ with its basis (§29.7), the `ActorCheckRecord` and the route. The draft digest covers the bundle, `frr-release` renders only those bytes, and the token binds the digest the human reviewed. The bundle is agent-side content, so, as for the 4xx record, the human's own judgement and the partner's controls remain the independent check at R3.
- **Multi-party sign-off (DESIGN; r4, Flow C).** A DoA row may require several roles, for example chief engineer, CFO and the board's delegate for an EC-6 AFE. Each required role mints its own HumanAuthorityToken over the same draft digest, and `ReleaseAuthority::MultiPartyApproval` carries the set. For an AFE the required roles are the DoA row's `signers` together with the record's `AfeRecord.signoffs` (D7 §24.3 `SignoffRequirement { role, basis }`: roles only; who holds them comes from the DoA row's `holders`, and the card carries no authority, ID-20; r5, CO4-I4-2 (b)). Intake admits only when every required role appears once, each from a distinct named human, and `begin_send` consumes every nonce in one commit. A board approval is entered by the officer the row names as the board's delegate, with the resolution reference as evidence.
- **`Standing`.** At R4+, `frr-release`'s delegation runner releases drafts that match a live standing delegation. It requires a strong pin, live monitors, every caveat, a committed-plus-pending reservation, a standing basis for this intervention and an eligible `ExposureBoundReceipt` (r7, DR P-03, P-04; §29.7). Its receipt has `execution_authorized: true` and attributes the release to the artifact digest and the delegation id.
- **Indeterminate outcomes.** If a durable send intent lacks a definitive target outcome, the release ends with exit 9 and the charge stays in `committed` until a reconcile by the original connector key resolves it (receipt-based recovery against the target's records, the bookkeeping case (b) of ID-40). Nothing retries blindly (mining L6763, B3 EV-021). Expiry, process restart and revocation cannot free the charge. A target refusal frees it only with evidence of non-application.

**Why a separately named path.** If human execution of a draft were just another release type on the same router, an agent could request it, and the R3 boundary would rest on a role check inside the agent's own surface. A different process, verb namespace and principal makes "R3 means drafts" structural (C-B3-01).

### 29.6 Data model

```rust
// frr-authz. Pure: no asupersync, no IO; time is an input. Linked by frr-release; frrd links only the
// draft constructors, the matrix query and the release-status decoder, never key material or connectors (§29.9).
// frrd verifies no receipt itself: frr-release runs verify_receipt and returns the verified status for a draft over
// the release socket, and frrd copies that status into the Cab envelope's `effect` field (round 3).
// authz → core, claim only (§35.2): every shared value named below and not owned here is frr-core's (§27.8 ownership; r6).

/// EC-5 (movement and safety-critical) is deliberately ABSENT: no variant, no constructor, no conversion.
pub enum EffectClass {
    Ec0Info, Ec1InternalPlan, Ec2CommercialMinor, Ec3CommercialBinding, Ec4OperationalNonMovement, Ec6CorporateStrategic,
}
pub enum ClassSlot { Ec(EffectClass), Ec4Approved, MovementSlotAbsent }   // matrix rows only; never an effect
pub enum Mode { Sim, Replay, Shadow, Recommend, Delegated }
pub enum Rung { R0Sim, R1PublicReplay, R2Shadow, R3Recommend, R4Delegated, R5DelegatedTier2 }
pub enum ReleaseType { SimApply, Advice, ShadowLog, Draft, HumanApproval, Standing }
pub enum Target { Sandbox, Real }

pub struct PolicyMatrix {                   // generated from registries/policy_matrix.toml
    pub digest: Digest,
    cells: [[[[Decision; 6]; 8]; 6]; 5],    // mode × rung × slot × release
    pub ec4_subset: Ec4Subset,              // DESIGN default: power assignment, empty-car distribution orders
    pub desk_ceiling: DeskCeilings,
    pub envelope_real: Rung,                // OD-02; default R3
    pub od03: Option<Od03Policy>,           // None by default; Some requires a BoundedExposureModel
    pub operations: OperationManifest,      // closed: schema → allowed fields, slot, destination class, connector op
}
pub enum Decision { Admit(Requirements), Refuse(RcCode) }
impl PolicyMatrix {
    pub fn decide(&self, q: &AuthQuery) -> Decision; // the ONLY decision function; total over AuthQuery
}
pub struct AuthQuery { pub mode: Mode, pub rung: Rung,
                       pub slot: ClassSlot,  // derived from the decoded payload by the operation manifest, never caller-chosen
                       pub release: ReleaseType,
                       pub principal: PrincipalKind, pub target: Target, pub desk: DeskKindId,
                       pub pin: Pin, pub delegation: DelegationState, pub exposure_fits: bool }
```

```rust
pub struct EffectDraft {                    // constructed only via PolicyMatrix::decide → Admit
    pub id: EffectId, pub class: EffectClass /* derived from `operation`; re-derived at release intake */,
    pub desk: DeskId, pub company: CompanyId,
    pub operation: RegisteredOperationId, pub payload_digest: Digest, pub cites: Vec<ClaimRef>,
    pub card: DecisionCardRef, pub alternative: AltId,     // the frozen D7 §24.3 card and its chosen alternative
    pub afe: Option<AfeId>,                 // the frozen AFE revision (D7 §25.3); r6, CO5-I4-8 (a): this draft is §29's
                                            // association, since neither the card nor the AfeRecord carries an effect field
    pub route: DraftRoute,                  // r4: the concrete destination, resolved at preparation (§29.7 step 2)
    pub artifact: ArtifactDigest, pub reversibility: Reversibility,
    pub exposure: ExposureEstimate,         // per-effect ℓ from the class's exposure model (§29.7); agent-side. The
                                            // r7 ExposureBoundReceipt is never a draft field: frr-release obtains it for the
                                            // frozen digest (§29.7 step 5), so the agent never sees or supplies it
    pub actor_checks: ActorCheckRecord,     // round 3: the 4xx results the ProposalValidator computed, and on which cut
    pub review: ReviewBundle,               // r4: the bytes frr-release renders for review (§29.5)
    pub expires_at: UtcMillis, pub idem: IdemKey, pub matrix: Digest,
}
// r4: an EffectDraft is unsigned; frrd holds no key (PO-AUTH-10). It is a canonical, digest-addressed document that
// frr-release accepts only from frrd's registered service identity on the intake socket (§31.4 peer credentials).
// frr-release records the intake digest, re-derives class, slot and route, and treats ℓ, the 4xx record and the
// review bundle as agent-side claims. Authority comes only from tokens or a live delegation bound to that digest;
// the receipt is the only signed object, signed by frr-release.
/// r4 (review E item 2): two destinations can implement one operation and class, so the draft binds one.
pub enum DraftRoute {
    RecommendationOnly { target: Target },  // no connector enabled (§29.9 two switches); never releasable (RC-308)
    Bound { target: Target, destination: DestinationRef, connector_config: Digest, registry_head: Digest },
}
/// r4 (fresh-eyes WP-51): what the human reviews, built by frrd and covered by the draft digest.
pub struct ReviewBundle {
    pub card_text: String,                  // canonical render of the §24 card
    pub claims: Vec<ClaimSummary>,
    pub exposure_basis: ExposureBasis,      // §29.7 exposure trust
}
pub struct ClaimSummary { pub claim: ClaimRef, pub text: String /* value, interval, units, colour and as-of */ }
pub enum ExposureBasis { FloorBounded, AgentComputed, MeterBounded(ExposureClaimKind) } // r7 (DR P-03): MeterBounded
                                            // when an ExposureBoundReceipt sets the charge (§29.7)
/// Round 3: what frr-release can check about 4xx safety without linking a model crate (§29.7 step 4).
pub struct ActorCheckRecord {
    pub predicates: Vec<(RcCode, CheckResult)>, // the operation row's complete generated roster (OperationRow.roster);
                                                // r5: was "RC-401…406", which omitted RC-407
    pub cut: BeliefRev,                         // the recipient's BeliefCut revision the checks ran on (§27.8)
    pub inputs: Vec<Digest>,                    // the delivered records read, e.g. the timekeeping behind RC-402
    pub validator: Digest,                      // the ProposalValidator and rule-pack build
}
pub enum ReleaseAuthority {                 // was `Release`; renamed in round 3 because "release" also names kernel
    HumanApproval(HumanAuthorityToken),     // phase 2, the frr-release process and HOS final release
    MultiPartyApproval(Vec<HumanAuthorityToken>), // r4: one token per role the DoA row requires (§29.5)
    Standing(DelegationRef),
}

/// First-party macaroon, minted interactively by a named human inside frr-release (§29.10).
pub struct HumanAuthorityToken {
    pub effect_digest: Digest, pub company: CompanyId, pub role: RoleRef,
    pub destination: DestinationRef,        // signed target binding, checked against the canonical draft
    pub expires_at: UtcMillis,           // ≤ 15 min (mining §31.3)
    pub issuer: IssuerId, pub nonce: Nonce, // single use: one durable use keyed by (issuer, signed nonce), consumed
                                            // atomically with the SendIntent; never keyed by replay_key() (§29.10)
}
pub struct StandingDelegation {
    pub id: DelegationId, pub epoch: DelegationEpoch,  // rises on every grant, renewal or revocation
    pub company: CompanyId, pub desk: DeskId,
    pub slot: ClassSlot,                    // Ec(Ec2CommercialMinor) or Ec4Approved only (PO-AUTH-4)
    pub rung: Rung,                         // R4Delegated or R5DelegatedTier2
    pub artifact: ArtifactDigest,           // strong pin required (RC-846)
    pub caveats: Vec<Caveat>, pub cap: ExposureCap,
    pub granted_by: OfficerRef, pub doa_row: DoaRowRef,
    pub expires_at: UtcMillis,           // ≤ 7 days, renewable (TARGET)
    pub t_detect: Duration,                 // r6b (R6 fresh-eyes #10): the declared 95th-percentile detection time,
                                            // registered with the campaign before GATE-AUTH-3's runs; sizes L_size (§29.8)
    pub monitors: Vec<MonitorSpec>,         // the five §29.8 monitors (r6b)
    pub kill: KillSwitchRef,                // any officer; revocation propagates before the next release
    // r7 (DR P-04): the intervention this delegation performs, and the evidence that it was earned for it
    pub intervention: InterventionMode,     // StandingRelease, always
    pub reviewer_policy: ReviewerPolicyRef, // post-release review, auto-acceptance and override or rollback rights
    pub eligibility: EligibilityRef, pub volume: VolumeBand,
    pub basis: StandingBasis,
    pub exposure_claim: ExposureClaimKind,  // r7 (DR P-03): DeterministicBound or CalibratedRiskLimit; never BudgetEstimate
}
/// r7 (DR P-04). Why standing release is authorized. The constructor admits a basis only if its scope matches the
/// delegation's artifact, desk, operation family, support, reviewer policy and eligibility, its volume band contains
/// the delegation's, and its exposure regime's caps are at least the delegation's (RC-322 otherwise).
pub enum StandingBasis {
    Identified { receipt: Digest },         // a verified receipt whose PromotionScope.intervention is StandingRelease
    StandingTrial { decision: Digest, arm: Digest }, // a registered, bounded, separately randomized standing arm (§29.8);
                                            // its cap, eligibility and stop rules are the arm's, and it claims nothing
                                            // beyond generating standing evidence
}
/// r7 (DR P-03). A narrow signed claim about adverse exposure, from the exposure meter (D7 §22.4.6), a service
/// separate from the proposing agent. frr-release verifies it and never recomputes the model.
pub struct ExposureBoundReceipt {
    pub payload: Digest,                    // the frozen draft's canonical payload digest
    pub portfolio: Digest,                  // the ExposureLedger portfolio head the bound was composed against
    pub horizon: (UtcMillis, UtcMillis),
    pub support: Digest,                    // the registered scenario support or uncertainty set
    pub model_version: ArtifactDigest,      // the pinned exposure model the operation row registers
    pub expiry: UtcMillis,
    pub kind: ExposureClaimKind,
    pub level: Option<Rational>,            // the tail level of a CalibratedRiskLimit; None otherwise
    pub effect_bound: Money,                // the increase in the joint bound from adding this effect at `portfolio`
    pub joint_bound: Money,                 // the conservative joint exposure of the portfolio with this effect
    pub composition: Option<Digest>,        // the joint evaluation, or a verified netting or subadditivity witness
    pub producer: PrincipalRef, pub signature: Signature, // the meter's service identity and key (§29.7)
}
pub enum ExposureClaimKind { DeterministicBound, CalibratedRiskLimit, BudgetEstimate }
pub enum Caveat {
    MaxPerEffect(Money), Rate { n: u32, per_s: u32 }, PriceBand { lane: LaneRef, lo: RateQ, hi: RateQ },
    Customers(SetRef), ReversibleWithin(Duration), CalibratedTwin(CalibRef), ModeIs(Mode), TargetIs(Target),
}
/// r4 (fresh-eyes WP-51): a delegation-of-authority row in registries/doa.toml, signed by the partner officer.
/// DoaRowRef is its digest; the registry head enters the preflight heads (§29.7 steps 4 and 6).
pub struct DoaRow {
    pub company: CompanyId, pub revision: u32,
    pub operations: Vec<RegisteredOperationId>, pub slot: ClassSlot,
    pub signers: Vec<RoleRef>,              // every listed role signs once (§29.5 multi-party sign-off)
    pub holders: Vec<(RoleRef, OfficerRef)>,// the role source: which named humans hold each role
    pub per_effect_max: Money,
    pub cap_rows: Vec<CapRowId>,            // shared outstanding caps; rolling or lifetime rows where claimed (§29.7)
    pub granted_by: OfficerRef, pub evidence: Vec<Digest>, // e.g. a board resolution for tier-2 caps
    pub valid_from: UtcMillis, pub valid_until: UtcMillis, pub signature: Signature,
}
/// r4 (fresh-eyes WP-51): the one connector contract; the sandbox and a partner implement it identically (§29.9).
pub trait Connector {
    fn fence(&self, epoch: DelegationEpoch) -> Result<FenceToken, RcCode>;  // the target rejects writes under older fences
    fn send(&self, intent: &SendIntent, attempt: u32, fence: &FenceToken) -> SendOutcome; // one logical connector key;
                                                                            // `attempt` is durable before the hand-off (r5)
    fn query(&self, key: &ConnectorKey) -> SendOutcome;                     // reconcile by key (§29.7 step 7)
}
pub struct FenceToken { pub epoch: DelegationEpoch, pub target_ref: String }
pub struct SendIntent {                     // persisted by begin_send; route, payload and key never change (§29.7 step 6)
    pub effect: EffectId, pub payload_digest: Digest, pub route: DraftRoute, pub key: ConnectorKey,
    pub fence: FenceToken, pub attempts: u32, // r5: the latest durable connector attempt number
}
pub enum SendOutcome {                      // r5 (review E item 4): was Applied | NotApplied | Unknown
    Applied(TargetReceipt),
    NotApplied { evidence: Digest },        // definitive: no earlier attempt can still apply; closes the logical effect
    Retryable { through_attempt: u32, evidence: Digest }, // authoritative non-application through that attempt; the key may resume
    Unknown,                                // includes a negative lookup without definitive evidence
}
pub struct TargetReceipt { pub key: ConnectorKey, pub destination: DestinationRef, pub target_ref: String,
                           pub at: UtcMillis, pub evidence: Digest }
```

```rust
/// The committed-plus-pending exposure ledger (C-B3-02). One durable single writer per company owns every delegation
/// row and the shared DoA cap rows; renewals and overlapping grants share every applicable limit, so two grants
/// cannot each fit their own cap while together exceeding a shared approval limit.
pub struct ExposureLedger {
    pub company: CompanyId,
    rows: BTreeMap<CapRowId, CapRow>,        // per-delegation caps and shared DoA caps
    entries: BTreeMap<EffectId, ExposureEntry>, // each entry charges every applicable row
}
pub struct CapRow {
    pub cap: Money, pub epoch: DelegationEpoch,
    committed: Money,                        // SendIntent, released and outstanding, plus Indeterminate
    pending: Money,                          // reserved, not yet sent
    rate_windows: Vec<RateWindow>,           // round 2: durable logical send admissions per window (§29.7 step 6)
    suspended: Option<IntendedCap>,          // round 2: a cap decrease below charged exposure; no new reservations or
                                             // send admissions until the remaining charges fit (§29.7)
}
pub struct RateWindow { pub max_count: u32, pub window_secs: u32, pub scope: RateScopeRef, admissions: BTreeSet<(UtcMillis, EffectId)> }
pub struct IntendedCap { pub cap: Money, pub decided_by: OfficerRef, pub at: UtcMillis }
pub enum ExposureState { Reserved, SendIntent, Released, Indeterminate, Settled, Expired, Cancelled }
impl ExposureLedger {
    /// Admit iff, for every applicable row, committed + pending + ℓ ≤ cap with ℓ nonnegative, on the row's basis and
    /// in checked arithmetic, and the epoch matches. One durable operation in the single writer.
    pub fn reserve(&mut self, e: EffectId, l: Money, rows: &[CapRowId], epoch: DelegationEpoch)
        -> Result<Reservation, RcCode>;                                       // RC-309 / RC-310
    /// (was `release`) Durable pending → committed: the one linearization point of a logical release. Compares the
    /// draft-bound preflight proof with the admitted revision heads, rechecks the current epoch and every rate window
    /// with the prospective count including this use, records the rate use, consumes the approval nonce where one
    /// applies, and persists the SendIntent (canonical payload digest, route, connector key, target, fence) in the same
    /// commit, before the send is handed off. Refuses on a suspended row (§29.7 step 6). r7 (DR P-03, P-04): for a
    /// standing release it rechecks the delegation's StandingBasis and the bound receipt's portfolio head, expiry and
    /// joint bound against the current ledger (RC-321, RC-322).
    pub fn begin_send(&mut self, r: Reservation, proof: PreflightProof) -> Result<SendIntent, RcCode>;
    pub fn confirm(&mut self, s: &SendIntent, receipt: TargetReceipt);        // SendIntent → Released (definitive receipt stored)
    /// r5: the one transition that admits a further connector attempt on an Indeterminate intent (§29.7 step 7). Checks a
    /// `Retryable` witness covering `s.attempts`, the current proof, cutoff and fence, consumes any new approval nonces and
    /// persists attempt + 1 in one commit; reuses the logical admission, rate debit and committed charge.
    pub fn resume_send(&mut self, s: &SendIntent, witness: &SendOutcome, proof: PreflightProof) -> Result<u32, RcCode>;
    pub fn close_unapplied(&mut self, s: &SendIntent, evidence: Digest) -> Result<(), RcCode>; // definitive
                                                                              // non-application: frees the charge, bars later attempts
    pub fn cancel(&mut self, r: Reservation) -> Result<(), RcCode>;           // frees pending only while no SendIntent exists
    pub fn settle(&mut self, e: EffectId, outcome: SettleOutcome);            // committed → Settled | Expired, on evidence
                                                                              // that the modeled obligation ended
    pub fn mark_indeterminate(&mut self, e: EffectId);                        // stays in committed (exit 9)
    pub fn revoke(&mut self, row: CapRowId) -> DelegationEpoch;               // epoch + 1; committed and admitted
                                                                              // intents are untouched
}
```

**Types the §29 sketches name (DESIGN; round 2; r5 gives the names owned here definitions, CO4-I6-3).**

```rust
pub struct DelegationEpoch(pub u64);       // rises on every grant, renewal or revocation
pub struct Nonce(pub u128);                // a 128-bit signed approval nonce
pub enum DelegationState { None, Live { epoch: DelegationEpoch }, Suspended, Revoked, Expired }   // as the matrix query sees it
// r6b (R6 fresh-eyes #10; Expired added): Suspended follows a §29.8 monitor trip until an officer renews at a new
// epoch; Expired is now ≥ expires_at, unrenewed. Neither releases (RC-310).
pub struct Requirements { pub human_tokens: u8, pub strong_pin: bool, pub live_monitors: bool, pub exposure_fit: bool,
                          pub standing_basis: bool, pub exposure_receipt: bool }  // r7 (DR P-03, P-04): T cells only
                                           // what an admitted cell still requires; generated from policy_matrix.toml
pub struct OperationManifest { pub rows: BTreeMap<RegisteredOperationId, OperationRow> }  // closed; generated likewise
pub struct OperationRow {                  // §29.4, §29.7 (r4 type lint)
    pub schema: SchemaId, pub allowed_fields: Vec<FieldPath>, pub slot: ClassSlot, pub destination_class: String,
    pub connector_op: String, pub floor: Option<Digest>,   // the optional payload-only ℓ_floor table
    pub roster: Vec<RcCode>,               // r5: the generated roster of applicable §31.7 predicates, e.g. RC-402 for a
                                           // crew call and RC-407 for a placement of a specified car (§29.7 step 4)
}
pub struct Ec4Subset(pub BTreeSet<RegisteredOperationId>);       // the admitted EC-4s effect kinds
pub struct DeskCeilings(pub BTreeMap<DeskKindId, Rung>);         // the per-desk rung ceiling
pub struct Od03Policy { pub bounded_exposure_model: ArtifactDigest }
pub struct ExposureEstimate { pub l: Money, pub card: CardRef /* the §22 exposure-model card */, pub basis: ExposureBasis }
pub struct ExposureCap { pub row: CapRowId, pub cap: Money }
pub struct ExposureEntry { pub rows: Vec<CapRowId>, pub amount: Money, pub state: ExposureState }  // charges every applicable row
pub struct Reservation { pub effect: EffectId, pub rows: Vec<CapRowId>, pub amount: Money, pub epoch: DelegationEpoch,
                         pub exposure_bound: Option<ExposureBoundReceiptRef> } // r7 (DR P-03): standing releases only
pub struct PreflightProof {                // §29.7 step 4; bound to the draft, operation, route and credential identity
    pub draft: Digest, pub operation: RegisteredOperationId, pub route: Digest, pub credential: Digest,
    pub heads: Vec<Digest>,                // revision heads, including the route registry head (r4) and the consumed
                                           // current-use dependency heads (D2 §8.2; r5)
    pub valid_before: UtcMillis, pub limited_by: RcCode,   // the exclusive cutoff and the check that set it
}
pub enum SettleOutcome { Settled { evidence: Digest }, Expired { evidence: Digest } }
pub enum CheckResult { Pass, Refused(RcCode) }
pub struct MonitorSpec { pub statistic: SchemaId, pub window: Option<Duration> /* None: since grant; r6b */,
                         pub threshold: Rational, pub max_age: Duration }  // freshness bound
pub enum Reversibility { Reversible, ReversibleWithin(Duration), Irreversible }
pub struct RateQ(pub Rational);            // an exact rate quantity
// r5 (CO4-I1-2): the objects of the §29-owned references that Parts II and III cite (D2 §8.6 index).
pub struct PrincipalRef { pub id: PrincipalId, pub kind: PrincipalKind, pub registry_head: Digest }
                                           // a principal pinned to the §31.4 principal-registry revision that authenticated it
pub struct AccessScope { pub principal: PrincipalRef, pub access: AccessClass, pub channels: Vec<ChannelId>,
                         pub session_caps: Digest /* the §31.4 session grant's capability set */ }
                                           // AccessScopeRef: its digest (D2 §8.2 Claim.access, CurrentUseView.capabilities)
pub struct Attestation { pub by: PrincipalRef, pub role: Option<RoleRef>, pub subject: Digest, pub at: UtcMillis,
                         pub signature: Signature }   // AttestationRef: its digest (D2 §8.2 Claim.authority: who attests)
pub struct PermissionRevision { pub grants: Digest /* DoA, delegation and session-grant heads */,
                                pub licence_positions: Digest /* the §11 licence-position revision with §28.10's
                                                                 provider positions (ID-50; D2 §8.2) */ }
                                           // PermissionRevisionRef: its digest
pub type OwnerRef = RoleRef;               // a registered company role (D2 §9.3 `InvestigationCase.owner`)
```

| Types | What they are | Owner |
|---|---|---|
| `EffectId`, `DelegationId`, `CapRowId`, `IssuerId`, `KeyId`, `PrincipalId` | Typed ids | `frr-core` |
| `DelegationRef`, `DoaRowRef`, `OfficerRef`, `RoleRef`, `DestinationRef`, `KillSwitchRef`, `CalibRef`, `SetRef`, `LaneRef`, `RateScopeRef`, `AccessScopeRef`, `AttestationRef`, `PermissionRevisionRef` | References to a delegation, a delegation-of-authority row, a named officer, a company role, a registered connector destination, a kill switch, a calibration receipt (§9), a registered customer set, a traffic lane, the principal and operation scope a rate window counts, and the three r5 objects above | here; `CalibRef` content is §9's |
| `DraftRoute`, `ReviewBundle`, `ClaimSummary`, `ExposureBasis`, `DoaRow`, `Connector`, `FenceToken`, `SendIntent`, `SendOutcome`, `TargetReceipt`, `ConnectorKey` | The draft's destination binding; the review bytes; a rendered Claim; how ℓ was bounded; the signed DoA row and role source; the connector contract, its fence, the durable intent with its route, key and attempt number (r5), the outcome and the target's definitive receipt (sketched above); the immutable per-intent idempotency key (r4) | here; implementations are the §14 sandbox's and, under M-P, the partner connector's |
| `ActorCheckRecord`, `ReleaseAuthority` | The draft-bound check record of §29.7 step 4; the release credential, `HumanApproval(token) \| MultiPartyApproval(tokens) \| Standing(delegation)` (was `Release`; `MultiPartyApproval` r4) | here |
| `ExposureBoundReceipt`, `ExposureClaimKind`, `ExposureBoundReceiptRef`, `StandingBasis` (r7, DR P-03, P-04) | The meter's signed exposure claim and its kind; the receipt's digest, which D7 §22.4.6 and §22.8 records cite; the evidence a standing delegation was earned on. `InterventionMode`, `ReviewerPolicyRef`, `EligibilityRef` and `VolumeBand` are §28.7's | here; the producer is D7 §22.4.6's `ExposureMeter` |
| `Duration` | A millisecond span (std) | — |
| `DecisionCardRef`, `AltId`, `AfeId`, `ClaimRef`, `Money`, `UtcMillis`, `AffordabilityReceiptRef` | D7 §24.3's `DecisionCardRef { id: DecisionId, digest }` (r5, R3 fresh-eyes Flow C #20; was "§24 card" when §24 defined only `DecisionId`) and alternative key; D7 §25.3's AFE id (r6); §8 Claim; §32 money and instant; D7 §25.7's affordability receipt, an opaque `frr-core::key` digest | §24.3, §25.3, §8, §32.3–§32.4, §25.7; `frr-core::key` |

### 29.7 The interlocking rule

**DESIGN.** `frr-release` admits an effect only if every step below passes, in this order. A failure before the send intent exits with the code §31.7 registers for its RC (7 for 3xx and 4xx, 3 for 2xx, 6 for RC-608). Uncertainty after a durable send intent exits 9. The protocol follows the mining posting-slot automaton (mining plan L4348: prepare → commit, with timeout → `Indeterminate` → reconcile by key, which here means receipt-based recovery against the target's records, ID-40 case (b)).

1. **Matrix.** `PolicyMatrix::decide` admits (mode, rung, slot, release type, principal, target, desk, pin), with the slot re-derived from the canonical decoded payload and the registered operation row (§29.4). This covers RC-308, RC-311, RC-312 and RC-846.
2. **Route and credential (r4; was "Credential").** Intake resolves the draft's immutable `Bound` route to the registered target, destination, connector configuration and operation, including the target account or sandbox instance. A `RecommendationOnly` route, a revoked or superseded route, or a route incompatible with the operation is refused for release with RC-308; a route change needs a fresh draft and a fresh preflight. Each HumanAuthorityToken verifies (signature, first-party caveats, expiry, company, role held under the current DoA row, unused issuer nonce, and equality with the draft digest and destination the human reviewed), and a multi-party row needs every required role (§29.5). Standing release needs a live delegation at the ledger epoch and eligibility for this exact route (RC-304, RC-305, RC-310). It also needs the delegation's `StandingBasis` to cover this effect: the basis is unexpired and unrevoked, the effect falls inside the basis's eligibility rule and the delegation's volume band, and the delegation's reviewer policy is the one the basis was earned under. Otherwise the release is refused with RC-322 (r7, DR P-04). Send and recovery use the recorded route and connector key.
3. **Caveats.** Every caveat holds, including the price band, customer set, rate and per-effect maximum (RC-305).
4. **Current preflight.** Each check is bound to the draft and to the current authorized input revisions:
   - **Monitors.** Every monitor of the delegation is healthy and fresh. A stale monitor counts as tripped and demotes.
   - **Safety semantics (round 3; was "the 4xx checks pass on the current actor-visible state").** `frr-release` links no model crate (§29.9), so it does not re-run HOS or any other 4xx predicate. It checks the draft's `ActorCheckRecord` instead, against the operation row's roster of applicable §31.7 predicates, generated from the operation registry, so a new 4xx code has one integration point (r5, review E item 5; was "RC-401…406", which omitted RC-407 for an operation that promises revenue placement of a specified car). Every required predicate must appear exactly once and pass, and the record must be bound to the draft digest. A missing, duplicate or mismatched check record is refused with RC-525 before reservation, nonce use or send; a recorded failing check keeps its registered 4xx. Its cut must be within the desk's staleness bound, and no admitted revision head may supersede the delivered inputs it read (step 6 compares the heads). A newer delivered input that could change a result therefore makes `frrd` rebuild the draft. This binds the release to the checks that were run. It is not an independent safety evaluation: at R3 the named human releaser and the partner's own crew-management checks remain the independent controls (§29.5).
   - **Evidence.** The decision card's binding inputs meet the rung's minimum evidence colour (§7 Gauge; RC-2xx).
   - **Freshness.** The draft deadline and the desk's belief staleness bound are checked independently (RC-608). The verifier then emits a `PreflightProof` bound to the draft, operation, route, credential identity and revision heads, including the route registry head. Its `valid_before: UtcMillis` is the earliest exclusive cutoff among the draft, the credential and each time-limited evidence or monitor input, and the proof records which check set that limit, for use in any refusal (round 3).
5. **Reserve.** In one durable operation, `ExposureLedger::reserve` checks the nonnegative, same-basis charge against every applicable delegation row and shared DoA row, in checked arithmetic: committed + pending + charge ≤ cap (RC-309). A refusal before the send intent leaves no live reservation. An expired or cancelled reservation is freed only when no send intent exists.
   **Exposure receipt (standing release; r7, DR P-03).** Before reserving, `frr-release` sends the frozen payload and the ledger's current portfolio head and open entries to the exposure meter (D7 §22.4.6). The meter runs as its own service profile with its own signing key, named in the §31.4 identity and custody manifest; it is not `frrd`, and it is not linked into `frr-release`. The returned `ExposureBoundReceipt` is admitted only if:
   - its producer and signature verify;
   - its `model_version` is the one the operation row registers, and its payload digest is the draft's;
   - its portfolio head equals the ledger's current head;
   - it has not expired, and its horizon and support cover the delegation's;
   - its `kind` is at least the delegation's `exposure_claim`. A `BudgetEstimate` never admits standing release, and a `CalibratedRiskLimit` supports only a risk-limit claim at its stated level, never an absolute loss cap;
   - its `effect_bound` is at least the payload's ℓ_floor, unless a verified netting witness accompanies it.

   The charge is then `max(ℓ, effect_bound)`, and every applicable row must also satisfy `joint_bound ≤ cap`. Any failed check refuses standing release with RC-321. `begin_send` rechecks the head, the expiry and the joint bound at the writer. A per-effect human release may attach a receipt for the reviewer to see, but does not need one.
6. **Authorize send.** At the ledger's writer, `begin_send` first samples the release clock and requires `now < proof.valid_before` (round 3). On its admitted snapshot it checks the bound draft, operation and destination against the reservation, rechecks the current epoch and the approver's current credential entitlement, and compares the draft-bound preflight with the local admitted revision heads for policy, DoA, route, monitor and evidence inputs, including the current-use dependency heads that the preflight's Claim checks consumed (D2 §8.2 `CurrentUseView.dependency_heads`; r5, CO5-I1-5). A changed relevant head, such as a same-instant correction of a bound input, requires a new preflight. **Expiry at the writer (round 3).** An expired proof returns the limiting refusal from steps 2–4 and closes the unsent reservation. It consumes neither the nonce nor a rate slot. **Why:** an approval valid until 10:15 whose reservation reaches the writer at 10:15 may see no policy, monitor or evidence revision in between, so equal heads alone would admit it. asupersync's `TimeBefore` also cannot revalidate an earlier verification while the proof waits in a queue (§29.10). The writer computes the prospective rate count, including this use, against each applicable window row under its registered time and scope rules (round 2: the asupersync `RateLimit` predicate only compares a verifier-supplied count, §29.10, so the count must come from this writer). In the same commit it records the rate use, consumes the signed approval nonce where one applies, moves pending to committed, and persists the `SendIntent` with the canonical payload digest, connector key, target and fence. These commit together, and the connector receives work only after that commit. Connector I/O stays outside the transaction: the writer validates the digest-bound preflight and reserves the last rate slot without waiting on the target.
7. **Send and reconcile** (receipt-based recovery, ID-40 case (b)). Each connector attempt uses the intent's immutable route, payload and logical key, and its attempt number is persisted (`SendIntent.attempts`) before the hand-off. A matching `Applied` receipt is stored by `confirm`; a definitive `NotApplied` closes the effect and frees the charge (`close_unapplied`). An intent still unresolved at recovery enters `Indeterminate` and stays charged (exit 9). Recovery first queries the target by the original key, and any remaining uncertainty keeps exit 9 and the committed charge.
   **Further attempts (r5, review E item 4; was "fresh authorization under the current fence", which had no writer transition once the reservation was committed).** A `Retryable` witness must bind the original route and key, cover the latest durable attempt and establish that none of the covered attempts can still apply, and the connector must guarantee duplicate suppression on reuse of that key. `resume_send` then rechecks steps 2–4 and step 6's current heads, exclusive cutoff and fence, consumes any new approval nonces, and admits one next attempt within the connector-attempt limit, all in one commit. The logical admission, rate debit and committed charge are reused, never taken again. If no attempt will be made, the writer records definitive non-application and bars later attempts before closing. A stale witness, a second competing resender or a crash before that commit authorizes zero new sends; nothing retries blindly. Fixture (BD-0235; BD-0258 with standing caps): two recovery workers presenting one witness, a crash on either side of the writer commit, and a negative lookup followed by a late `Applied`. At most one new attempt is admitted, and the late receipt resolves the retained charge without a second send.
8. **Revocation.** The writer and the connector serialize send admission against revocation. An intent admitted before the revocation may finish in flight and stays charged; such sends are reported explicitly. A connector that cannot provide the required fencing boundary (`Connector::fence`), or cannot resolve an ambiguous write (`Connector::query`), refuses standing release. Revocation is tested both before admission and while an admitted send is in flight. **What is revoked at R3 (r4).** Standing delegations and their epochs exist only at R4+ (in the sandbox until OD-02). At R3, revocation withdraws a releaser's role in the DoA row, an unused approval nonce, or a route; `begin_send` rechecks each against its current registry head, so a token minted before the revocation cannot send.

**DESIGN · Limit changes and recovery (round 2).**
- **Rate counting.** Rate windows count distinct durable logical send admissions, one per logical release. Reading or resuming the same intent by its key does not debit a second logical use, and an ambiguous outcome does not refund its admission. Connector attempt limits are enforced independently. Recovery of an already admitted effect uses its recorded key and the fencing and recovery rules of steps 7 and 8.
- **Cap decreases.** A pending cap decrease below already charged exposure suspends new reservations and send admissions on that row immediately (`CapRow.suspended`). Unsent reservations are cancelled under step 5, and the lower cap is installed when the remaining charges fit. Committed charges are preserved, and the suspended row and its intended limit are recorded. This keeps the cap invariant while honoring the decision to stop new releases.
- **Isolating fixture.** A sandbox case with nonbinding money caps, one remaining rate slot and two otherwise admissible sends must admit exactly one (PO-AUTH-8).

**Exposure models (DESIGN; the cards are owned by §22 Tariff).**
- **Spot quote (EC-2).** `ℓ = max(margin loss inside the band, contribution of the shipment at risk)`. A quote can lose a shipment rather than merely reduce margin (C-B3-02).
- **Empty-car distribution order (EC-4s).** `ℓ` = the empty move's cost plus the misallocated car-days at the C3 marginal value.
- **Power assignment (EC-4s).** `ℓ` = locomotive-days × the C3 shadow value of a locomotive-day on that pool.
- **Crew call (EC-4 other; per-effect human release only; round 3).** Step 5 applies to every release, including a per-effect human one, because shared DoA rows still cap it. `ℓ` = the pay the call commits under the §20 `Agreement` as §23.4.1 prices it (the call guarantee and the minimum duty it starts), plus any deadhead and lodging the call commits. The charge stays until the call is worked, cancelled under the agreement's terms, or expires unworked (the commitments rule below).
- **AFE (EC-6; per-effect human release only; r4, Flow C).** `ℓ` = `AfeRecord.authorized` in its currency plus `AfeExposure.cancellation`, the committed cancellation charge the record states (D7 §25.3 owns `AfeId`, `AfeRecord` and `AfeExposure { to_gate, committed, cancellation, basis }`; r5, CO4-I4-2 (b)). The payload-only floor is `AfeExposure.committed`, the milestones and non-cancellable commitments through `to_gate`, priced from its `basis` terms. The DoA row's capital limit is the shared cap row, and the row's signers, with the record's `signoffs`, are the multi-party sign-off of §29.5. The AFE draft's review bundle cites the program's liquidity evidence, `SelectedProgram.affordability`: D7 §25.7 owns that receipt and its content, and `AffordabilityReceiptRef` is an opaque `frr-core::key` digest, as D9 §35.1 proposed, because `frr-release` reads only the reference (r5, CO4-I4-2 (e)).

**Exposure trust (DESIGN; r4, fresh-eyes WP-51).** ℓ is computed agent-side, and `frr-release` links no model crate, so it cannot re-derive ℓ. It trusts ℓ, bounded below: each operation row may register a payload-only floor `ℓ_floor(payload)` that `frr-authz` evaluates from decoded fields and registered tables (for a spot quote, D7 §22.8.1's ℓ_floor = max(0, band reference rate − offered rate) × the offered volume in billing units, so a quote without a stated volume has no floor; for a crew call, the agreement's call guarantee; for an AFE, its committed exposure through the next gate), and for a per-effect human release step 5 reserves `max(ℓ, ℓ_floor)` (r5, CO4-I4-2 (c)). A timely `QuoteAcceptance` (D7 §22.8.1) moves the accepted portion of the offer's exposure into the resulting commitment: offer expiry or a retry never frees it, and cancelling unfilled quantity needs its own disposition. The review bundle records `FloorBounded`, `AgentComputed` or `MeterBounded`. For per-effect human release this is a stated trust, not an independent exposure check: the human reviews ℓ. **Standing release uses an independent check (r7, DR P-03; was "standing release requires a floor").** A lower bound on the charged number does not show that the loss fits inside it. The floor can be zero on an economically dangerous action, and `frr-release` cannot recompute the model. So standing release charges the exposure meter's `ExposureBoundReceipt` (step 5), and the payload floor is only that receipt's consistency check, never the receipt itself. **Counterexample (illustrative values):**
- Ten cars are quoted at the band reference rate, so ℓ_floor = 0, and the agent reports ℓ = 0. The shipment can still consume a binding connection worth USD 100,000 of modelled adverse exposure. A USD 25,000 cap accepts the zero charge while every nonce, basis, deadline, revocation, idempotency and sum-cap invariant holds.
- Under r7 the meter's receipt charges USD 100,000, and the reservation is refused (RC-309); without an eligible receipt, standing release is refused (RC-321).
- **Joint exposure.** Two quotes with isolated bounds of USD 10,000 each fit the cap as a sum (USD 20,000), but jointly they cross a connection threshold to USD 30,000. The second receipt, composed at the first one's head, carries `effect_bound` USD 20,000 and `joint_bound` USD 30,000, so it is refused. **Control:** where one quote frees the capacity the other consumes, a verified netting witness lowers the joint bound to USD 12,000 and the second quote is admitted with a USD 2,000 charge.
- **Named mutant:** `floor-as-receipt`, which accepts ℓ_floor in place of a receipt, must fail the zero-floor case (D7 PO-ECON-15 owns the meter-side fixtures). The zero-floor case is **DR suite case 5** (D10a §39.5; BD-0342, the `ExposureMeter`, M1; BD-0258 reruns it on the release path).

GATE-AUTH-5 also plants an understated ℓ, and the ambiguous-send and demotion accounting above is unchanged.

**Commitments outlive demotion (DESIGN).** Exposure is retained until evidence establishes that the modeled obligation has ended. A released quote stays in `committed` until it is accepted and delivered or its validity window ends unaccepted; an accepted quote can create obligations that last beyond its offer window, and they stay charged. A car order stays until it is filled. Demotion and revocation stop new reservations, but they do not remove outstanding commitments from the cap, and a renewal or a change of artifact never drops old commitments from a shared cap. The bound is on everything the artifact has outstanding, not on what it is doing now.

**What the cap bounds (DESIGN).** The transactional invariant is that reserved model exposure is at most the applicable cap, and the ledger enforces exactly that. The cap is an upper bound only on the modeled, reserved quantity that is outstanding. A bounded-loss claim additionally needs an eligible `ExposureBoundReceipt` for the effect and the outstanding portfolio over the named horizon and support (r7, DR P-03). Its kind is stated with the claim: a `DeterministicBound` bounds loss on the model's support, a `CalibratedRiskLimit` is a risk limit at its level, and a `BudgetEstimate` bounds nothing. **Guarantee kinds and wording (r7, DR EX-04; D2 §8.3; CO7-I1-7 (e)).**
- The enforced reservation and cap are `PolicyBound`: "is capped at" or "is reserved up to", never "cannot lose more than".
- `DeterministicBound` maps to `DeterministicEnclosure` over the receipt's support and horizon: "lies within … over the stated support". Because that support is a model's, a headline about real loss also carries `ModelConditional`, the weaker basis.
- `CalibratedRiskLimit` maps to `StatisticalCoverage` only with its calibration receipt, at its stated level; without one it is `ModelConditional`.
- `BudgetEstimate` maps to `ModelConditional` and supports no bound wording. The same outstanding cap can be reused after settlement, so a claim about cumulative loss needs a DoA limit on modeled realized plus outstanding loss (a rolling or lifetime cap), plus evidence that the exposure model bounds correlated exposure (A-AUTH-4, A-AUTH-5). Each delegation reports its reserve model, its receipt kind and where they apply.

### 29.8 The ladder R0–R5 and promotion evidence (C-B3-02)

**DESIGN.** A rung is held per (desk, company, artifact digest, target), and the rung record also binds the `InterventionMode` and `ReviewerPolicyRef` its evidence identified (r7, DR P-04; was the four-part key alone, so a recommendation-workflow result could open standing release). Thresholds are TARGETs. The new column says what each rung's evidence can support.

**Sandbox rung records (DESIGN; r6, R6 review E item 4).** Promotions from R1 → R2 on need a partner, which WP-51 and WP-63 must not wait for (§43.10–§43.11). So the registered sandbox operator files records scoped to one Test Track instance from the sandbox exercises and synthetic DoA and sign-off evidence each rung's gates prescribe (named tests may seed prerequisites). Admission verifies them under the sandbox identity and custody profile; matrix, desk ceiling, pin, delegation, caps and monitors still govern. A record binds instance, company, desk, artifact and rung and confers sandbox authority only; a real target needs the table's record and both §29.9 switches. BD-0258 opens a delegated sandbox session under the default real ceiling and completes the scoped release; a record copied to another instance, or offered for a real target with the ceiling raised, is refused before reservation.

| From → to | Evidence required | What it may claim | Who decides |
|---|---|---|---|
| R0 → R1 | A verified `Promoted` receipt on sealed synthetic families (synthetic topology for LLM-class artifacts); ARH battery clean; `model-robust` ranking; task audit resolved. The evidence is bound to the requested artifact, desk or company role, operation family and claim support (`Receipt.scope`, §28.7). A transfer beyond that support needs its own registered evidence (round 2) | Simulated performance against `DH-…` on the stated family and role | Owner (`qual:admin`) |
| R1 → R2 | A live §10 confirmatory receipt for this artifact, desk and public-metric scope (r4, CO3-1; was a direct count of ledger rows). At least 30 eligible resolved forecasts committed before their target periods. Under the registered observation and dependence rules, the uncertainty assessment supports 70–90% coverage for nominal 80% intervals, and the gain e-process beats the registered naive baseline. Resolved rows and monitoring units are reported separately. A partner data agreement (M-P, OD-11) and the E093 exclusions also apply | Forecast skill on public functionals | Owner and partner officer |
| R2 → R3 | A pre-registered shadow study over at least 60 desk-days: agreement rate with what humans did; override reasons; process error (zero 4xx violations against real visible state); default and refusal rates within declared bands; a value estimate in the partner-calibrated twin labelled `Estimated` and `model-conditional` | **Agreement, override reasons, process error and a model-conditional estimate only. No causal improvement claim** | Partner officer |
| R3 → R4 | At least 500 recommendations with logged human decisions (process evidence); **an identifying design**: a partner-approved randomized pilot on low-consequence effects (EC-2 or EC-4s) with a preregistered intention-to-treat estimand and a test at level α that is valid for the allocation, dependence and stopping rule (anytime-valid by default); committed-plus-pending caps set inside the DoA row in both arms; **detection time measured as its own metric** (GATE-AUTH-3), reported as a distribution; a kill-switch drill; traceable hazard evidence for the pilot (MF-13); a strong pin | The effect of **offering the assigned recommendation workflow**, under its review policy, on the pilot's support and at its scale. A claim about standing release is a different intervention and needs its own identified evidence and authorization. The rung record carries `InterventionMode::RecommendationOffer` and that review policy, so it can open a bounded standing trial (next row) but never standing release itself (RC-322; r7, DR P-04) | Partner officer under a DoA row; OD-02 must allow a real target |
| R4 (recommendation evidence) → R4 standing (r7, DR P-04) | **A separately randomized standing arm**, run as a `StandingBasis::StandingTrial` inside the same sandbox or partner authority rules as the pilot: eligible units captured before assignment, a sealed key assigning standing release or the incumbent process, the same spillover, interference, cap and loss accounting, traceable hazard evidence (MF-13), and an ITT estimand for standing release under the delegation's own reviewer policy, eligibility, volume band and exposure regime. Or another identifying design with its own argument. Every standing release in the arm needs an eligible `ExposureBoundReceipt`. Before a partner exists, the arm runs on D4 §14.5's sandbox connector, whose reviewer script is a registered, versioned world parameter. Its digest is the incumbent arm's `ReviewerPolicyRef`, and the eligibility rule, volume band, exposure-regime caps and interference population (shared units, lanes and yards) are registered world parameters as well, so the `StandingBasis` scope check and the transport check compare like with like (CO7-I2-7 (e)) | The effect of **standing release** under that reviewer policy, eligibility population, volume band and exposure regime, on the arm's support. The resulting receipt (`PromotionScope.intervention = StandingRelease`) is the `StandingBasis::Identified` a full delegation needs | Partner officer under a DoA row; OD-02 must allow a real target |
| R4 → R5 | At least 6 months at R4 with no monitor trip above threshold; external review; a board-approved DoA row for tier-2 caps | Sustained performance under larger caps | Partner board |
| Any → lower | **Automatic** on a monitor trip, a 4xx flag on a released effect, feed staleness, a pin change, a model-version change or a revocation | — | Interlocking; no human is needed to demote |

**Promotion scope is checked by the consumer (DESIGN; round 2).** Interlocking reads the receipt through its scoped internal projection and rejects a mismatched scope even when the proof signature and the artifact digest verify. A short-line Dispatch result can support a scoped R1 replay claim for Dispatch; it cannot carry a Treasury claim because it is embedded in the same company artifact. This enforces the per-desk rung and CF-05, and it tests the promotion boundary independently of Arena's receipt production. §40's gate consumer applies the same check.

**The intervention is part of the scope (DESIGN; r7, DR P-04, E13 consumer; binding reading ID-58 (a)).** B8 §5's "earned at R4" means earned for the standing intervention itself (ID-58 (a)): a recommendation-workflow receipt, including R3 → R4 workflow evidence, never opens standing execution, and standing needs a `StandingBasis` (an identified standing receipt or the R4 standing arm above). The consumer also matches the receipt's `InterventionMode`, `ReviewerPolicyRef`, eligibility, volume band and exposure regime against what the session or delegation will do. The check runs in the `StandingDelegation` constructor and again in `begin_send` (§29.7 steps 2 and 6). Changing review selectivity, automatic-acceptance criteria or override and rollback rights changes the reviewer policy, and so the intervention. A changed reviewer policy, eligibility population or interference population also requires the transport reassessment that D7 §24.6.3's `CausalDecisionSpec` (whose `review`, `mode`, `population` and `interference` fields bind exactly these) and D2 §10.5 describe, before an old receipt can support the new deployment. A deployment's intervention-value claim cites that specification, and this section's receipts supply its mode and reviewer policy.
- **Counterexample.** A recommendation policy succeeds because reviewers reject its worst 10% of suggestions, so its workflow ITT is positive. Artifact, desk, operation family and support all match a standing request. Standing release removes exactly the selective review that made it succeed.
- **Fixtures (PO-AUTH-14).** The valid workflow receipt is refused for standing (RC-322). A valid standing receipt for a different reviewer policy, cap regime or eligibility population is refused. A matching standing receipt passes.
- **Contrast fixture.** On sealed worlds, a simulated reviewer rescues bad recommendations: the workflow arm's effect is positive while the standing arm's is negative. The two receipts must not be interchangeable.

**Why shadow and override studies cannot carry a causal claim (C-B3-02).** A logged recommendation and its override reveal the outcome of the action actually taken. The alternative's real outcome is never observed. Humans override selectively, typically when they think the agent is wrong, so "overrides were not better" is confounded by why they overrode. An e-process cannot identify the missing counterfactual without an assignment mechanism. A model estimate inherits the model's limits, so it is labelled `model-conditional`.

**The randomized pilot (DESIGN; the identifying design for R3 → R4).**
- **Unit.** Low-consequence decisions: spot quotes inside the band, or empty-car distribution orders. Eligibility is registered and eligible units are captured before assignment. Individual decisions are the unit only where spillover is bounded. The default is a cluster wherever quotes share a customer or lane, or orders compete for a fleet or for downstream capacity.
- **Assignment.** A sealed, pre-registered key held by `frr-release` assigns each eligible unit to an **offer of the recommendation workflow** or to the incumbent review process. The partner approves the eligibility rule and the share assigned. Assignment, delivery, approval, override, decline and the action actually taken are logged, with reasons for non-execution. Every real release uses the applicable §29.5 approval path in both arms.
- **Interference.** Car-distribution decisions interfere through the shared fleet, and a region × day cluster can still share cars, customers and pricing exposure with its neighbours. Clusters are therefore selected from the relevant fleet, customer and operational interaction graph, and the clustering, observation windows, spillover checks and sensitivity analysis are preregistered. Washout and spillover buffers are HYPOTHESES checked in the sandbox first. An unresolved material spillover restricts the estimand or makes the result inconclusive, as registered.
- **Estimand and analysis.** Intention-to-treat on assigned units, analysed at the assignment level, with the preregistered endpoint (contribution, car-days or a service atom) over a common follow-up horizon through which contributions, service outcomes and unresolved commitments are counted. The test must be valid for the allocation, the dependence and the registered stopping rule; the default is an anytime-valid e-process at level α. Stopping follows the registered rule only (ADR-ARENA-07). A human can override in either arm, so only one outcome is realized per unit and nothing is "paired" within a unit. Noncompliance, unresolved outcomes and any separately justified secondary estimand are recorded. A stronger effect estimate needs its own identification argument.
- **Exposure.** The pilot runs under the same committed-plus-pending caps as a delegation, in both arms. Cap refusals count in the assigned workflow's outcomes. Moving to standing release changes the intervention and needs its own evidence and authorization: the standing arm of the table's next row, not a relabelled recommendation trial (r7, DR P-04).
- **Hazard evidence (MF-13).** The pilot carries traceable hazard evidence: its hazards, mitigations, stop criteria and the record of each stop. This is the pilot's own evidence, separate from the optional safety-case product of OPEN-AUTH-1.

**Detection time is its own metric.** B3 sized the delegated loss as `L ≤ r·ℓ_max·t_detect`. C-B3-02 showed why that is not a hard bound: a 95th-percentile detection guarantee is not a maximum, and commitments persist after demotion. So the **cap** is the enforced limit on charged exposure (§29.7), and the arithmetic only sizes it. A loss bound additionally needs the exposure meter's receipt (r7, DR P-03; was "the cap is the enforced bound"). `t_detect` is measured separately as a distribution (GATE-AUTH-3) and reported next to every delegation.

**Monitors (DESIGN; r6b, R6 fresh-eyes #10; values TARGET, registered with the campaign before its first run).** Each is a `MonitorSpec` that `frr-release` evaluates over the inputs `monitor.observe` carries (§29.9). A trip, or any "Any → lower" trigger above, sets the delegation `Suspended` before the next release:
- `mon.drift/1`: an anytime-valid e-process on each released effect's realized outcome against its `CalibratedTwin` prediction (for spot quotes, acceptance and margin), since grant; trips at e ≥ 100 (level 0.01).
- `mon.override/1`: the share of released effects a human overrides or reverses inside their validity window, over a rolling 24 h; trips above 5%.
- `mon.refusal/1`: the share of the desk's standing releases that `frr-release` refuses, over a rolling 1 h; trips above 10%.
- `mon.complaint/1`: delivered shipper complaints linked to a released effect, over a rolling 7 days; trips at 3.
- `mon.feed/1`: the age of each monitor's newest input; trips beyond its `max_age` (15 min), so withheld inputs demote.

### 29.9 Process topology, the separate release domain and the OD-02 envelope

**DESIGN (B8 §1.3, DR-3).**

```text
 frrd  (frr-daemon: sim, replay, shadow ingest, belief twin, gym, agent sessions)
   holds NO release keys, NO connectors, NO approval verbs
   DraftOutboxRegion ── one-way socket: EffectDraft in (unsigned), signed receipt out ───────►  frr-release
   frr-mcp ──socket──► frrd                                                                   (real-effect domain)
                                                                                                holds macaroon root keys,
 humans ── strong auth, interactive ──────────────────────────────────────────────────────────►  exposure and nonce ledgers,
                                                                                                delegation runner, monitors,
                                                                                                connectors (sandbox | partner)
```

- **`frr-release` is a separate binary from day one.** Its dependency graph contains `frr-authz`, `frr-core` and its connectors. It does **not** contain `frr-gym`, `frr-kernel`, `frr-belief`, `frr-agent-ref` or any model crate (PO-AUTH-10, `check-deps`). It accepts three commands from `frrd`: `draft.submit`, `status` and `monitor.observe` (r6b, R6 fresh-eyes #10; was two). The last carries delivered monitor inputs, each with its evidence digest and delivery cursor; `frr-release` computes the §29.8 statistics itself. It accepts approvals only from interactive human sessions.
- **Simulation never shares a process with real authority.** The sandbox target is a Test Track world exposed through a connector interface that is identical to a partner's. So the R4–R5 code paths that the sandbox exercises are the ones a real connection would use.
- **The real-world envelope (OD-02).** `policy_matrix.toml` carries `envelope_real = R3`. Until the owner changes it, a `real` target admits nothing above R3 (RC-311). R4 and R5 are built, tested and drilled only against the sandbox, whose connector (D4 §14.5) BD-0257 builds before BD-0326's first campaign run (r7 back-pointer, CO6-I2-8 (c)). The real connector itself is built in M5–M6 and connected only under the partner branch M-P (OD-11) and an OD-02 change. **Two independent switches (round 3).** `envelope_real` is the matrix ceiling for a `real` target, and R3 already lies within it. Connecting a real connector is a separate owner decision under OD-02 (spine: `frr-release` is "built, not connected until OD-02"). Until that decision, no real destination is registered. A real-target release is then refused at intake as an unregistered destination (RC-308), and the R3 draft remains a recommendation for the partner's own process. This is what the named vector "when the target and its connector are independently enabled" (§29.4) means.
- **Why separate before the first real connection, when B8 requires it only at that point.** B3's KILL-UNIFIED named the split as the fallback after a leak. Building the split first costs one more binary. It also means isolation, revocation and indeterminate-outcome tests (GATE-AUTH-6) run for months before any real effect could exist. This is the deciding observation DR-3 names.

### 29.10 Mapping to asupersync capabilities and macaroons

**FACT (code checked read-only).**
- `CapSet<SPAWN, TIME, RANDOM, IO, REMOTE>` is a sealed const-generic row (`asupersync/src/cx/cap.rs:85`), and `Cx::restrict` only narrows (R4 §1.2).
- Macaroons are `MacaroonToken::mint(root_key, identifier, location)` (`src/cx/macaroon.rs:744`) and `add_caveat(CaveatPredicate)` (`:775`), verified by `verify` / `verify_for_identifier` (`:1051–1066`) against a `VerificationContext` that supplies `current_time_ms`, `use_count`, `resource_path`, `window_secs` and `window_use_count` (`:1688–1706`; the last two added to this list in round 2).
- `MaxUses(max)` passes when the supplied `use_count <= max` (`:2237–2240`). `RateLimit{max_count, window_secs}` passes when the supplied `window_secs` equals the caveat's and `window_use_count <= max_count` (`:2254–2269`). Both only compare counts the caller supplies; neither reserves nor increments anything. A count that excluded the current use would therefore admit one use too many, so the caller must supply the prospective count including this use, and two concurrent verifications can both pass on the last slot unless one writer serializes them (re-read 2026-11-27).
- The first-party predicates are `TimeBefore(u64)`, `TimeAfter(u64)`, `RegionScope`, `TaskScope`, `MaxUses(u32)`, `ResourceScope(String)`, `RateLimit{max_count, window_secs}` and `Custom(String, String)` (`:110–140`).
- `check_caveat` (`:2215`) passes `TimeBefore(deadline)` only when the supplied `current_time_ms < deadline`, a strict comparison, and fails with "no current time in context" when no clock is supplied (`:2217–2221`; re-read 2026-11-28). A verification is a check at one instant, so a proof that waits in a queue needs the writer-side `valid_before` check of §29.7 step 6.
- `replay_key()` exists (`:1482`). It is SHA-256 of the identifier followed by the signature (`:1471–1488`). `add_caveat` needs no root key ("any holder can add caveats") and replaces the signature with `HMAC(sig, predicate)` (`:765–783`). So any holder can make an attenuated copy of a signed approval whose `replay_key()` differs, and a use counter keyed only by `replay_key()` does not establish single use of the underlying approval (checked against asupersync 0.7.0, commit 9c64d5d, 2026-11-27).
- Third-party caveat stripping is unchanged since 0.6.0 (R4 §1.3 (c)), so **first-party caveats only** (E048).

**DESIGN, token and delegation encoding.**

| Field | Macaroon encoding | Enforced by |
|---|---|---|
| Effect digest | `Custom("effect", hex)`, checked with `verify_for_identifier` against the draft | Verifier |
| Company, role and target | `Custom("company", id)`, `Custom("role", ref)`, `Custom("dest", ref)`: a signed company, role and destination binding, checked against the current authenticated approval context and the canonical draft | Verifier |
| Principal, audience, mode and allowed verb (r4; aligns §37.4) | The principal is the identifier's issuer and named human. `Custom("aud", "<frr-release deployment id>")`, `Custom("mode", m)` and `Custom("verb", "release.approve" \| "delegation.release")`; a mismatched audience, an undeclared caveat or an all-zero signature is rejected | Verifier |
| Expiry ≤ 15 min | `TimeBefore(ms)`. The verifier supplies `current_time_ms` from the release host's UTC clock, as an explicit input | Verifier |
| Single use | `MaxUses(1)` plus one durable use keyed by the issuer and the signed approval nonce inside the verified identifier, validated at the release linearization point. `replay_key()` may index telemetry only. `MaxUses` only compares a supplied count (FACT above), so the nonce ledger is what enforces single use | Verifier + nonce ledger, consumed atomically with the `SendIntent` (§29.7 step 6) |
| Delegation scope | `ResourceScope("co/<id>/desk/<desk>/slot/<ec>")` | Verifier |
| Delegation rate | `RateLimit{max_count, window_secs}` with the prospective window count (including this use) supplied by the release writer (round 2; was "verifier-supplied window counts") | Verifier + durable window ledger in `begin_send` (§29.7 step 6) |
| Artifact pin, epoch | `Custom("artifact", digest)`, `Custom("epoch", n)` | Verifier + ledger epoch |
| Money caps; outstanding exposure; rolling or lifetime caps where a cumulative claim is made | Not expressible as a caveat over shared state | **ExposureLedger** (§29.7) |

Caveats are necessary, not sufficient. Cumulative and concurrent limits live in the single-writer ledger. **Root keys (DESIGN; r4).** Macaroon root keys exist only in the `frr-release` key store that the identity and custody manifest names (§31.4, §37). Rotation installs a new key id. Tokens under the old key stop verifying when it is retired, which their ≤ 15 min expiry bounds, and the nonce ledger is keyed by issuer and key id. This table is the encoding that §37.4's caveat list refers to.

**DESIGN, `frr-release` region tree (mining §26.6 pattern).**

```text
ProcessRegion(frr-release)
└── ReleaseNodeRegion                                     supervisor: rest_for_one
    ├── LedgerRegion{company}*        CapSet<0,1,0,1,0>   exposure, nonce, epoch and send-intent ledgers (single writer, durable)
    ├── VerifierRegion                CapSet<0,0,0,0,0>   PolicyMatrix::decide + macaroon verification; time passed in
    ├── ApprovalSessionRegion*        CapSet<0,1,0,1,0>   interactive human approval; the only region that mints
    ├── DelegationRunnerRegion*       CapSet<0,1,0,1,0>   standing releases for live delegations
    ├── MonitorRegion*                CapSet<0,1,0,1,0>   drift e-process, override and refusal spikes, complaints, staleness
    ├── ConnectorRegion{target}*      CapSet<0,1,0,1,0>   sandbox or partner; idempotent send; reconcile-by-key
    └── IntakeRegion                  CapSet<0,0,0,1,0>   one-way draft intake from frrd; no TIME, no SPAWN
```

- No region holds REMOTE.
- Durable obligations are lifted as in mining (§26.7): `OB-EFFECT` (a draft must end in approval, rejection or expiry) and `OB-RECONCILE` (an unresolved send intent or indeterminate release must be reconciled by its original connector key; bookkeeping, ID-40 case b).
- Defense in depth: `xtask check-caps` bans `open_child_region` outside `frr-runtime`, as mining does (mining §26.6), even though the 0.5.0 defect is fixed in 0.6.0 (R4 §1.3 (a)).

### 29.11 franken_lean as an option

**OPEN, optional (R4 §2: franken_lean 0.0.0, including `fln-mcp`).** Primary evidence for Interlocking is exhaustive enumeration (the truth table) plus asupersync lab runs with DPOR, chaos and a crash at every reserve/release boundary (mining §26.7 pattern). franken_lean is an option for three invariants where a proof adds what tests cannot:
1. **Ledger safety.** Over every interleaving of reserve, begin-send, confirm, settle, cancel, revoke and indeterminate, committed + pending ≤ cap on every applicable row, every rate window holds at admission, and a suspended row admits nothing (round 2).
2. **Fencing.** After revocation at epoch e, no send under an epoch below e is admitted, and an admitted send stays charged until definitive settlement.
3. **Matrix totality.** The generated table is a total function. This is a finite check that `decide`-style proof can certify, so it duplicates the enumeration test.

The movement-slot absence is a type fact in Rust and needs no proof. **Decision rule:** attempt (1) and (2) once `frr-release` reaches the sandbox (M3). Drop the option if a proof is not checked within 10 person-days (TARGET).

### 29.12 Interfaces

| Direction | Counterpart | What crosses |
|---|---|---|
| in | §28 Roundhouse II | Signed receipts keyed by artifact digest, with promotion scope and execution manifest, through a scoped internal projection (R0 → R1; §29.8) |
| in | §10 forecast ledger | Registered forecasts and their scores (R1 → R2) |
| in | §24 Train Order | Decision cards attached to every draft |
| in | §22 Tariff | Exposure-model cards; C3 shadow values |
| in | §25 AFE | The AFE record and `AfeId` that the EC-6 exposure model reads, and the sign-off roles a capital DoA row names (r4) |
| in | §27 Roundhouse I | Action kinds with real-mode classes; drafts from real-mode sessions |
| in | §14 Test Track | The sandbox target world |
| out | §31 Cab | Generated envelope rules, `--help` authority lines, MCP annotations |
| out | §33 Ballast | The region tree and capability rows of `frr-release` |
| out | §37 Security | Key custody and root-key rotation, the strong-auth requirement, the macaroon caveat encoding of §29.10 (which §37.4's caveat list cites), the identity and custody manifest entries, the E093 exclusion list |

### 29.13 Discriminating experiments

1. **The C-B3-01 truth table (cheapest; about 2 days).** Generate the 172,800 vectors and run them through all four consumers. A single disagreement is a design defect. The named vectors (R3 crew call, R3 plan publication, R4 spot quote, R5 binding contract, revocation, two concurrent reservations) must give the expected decision.
2. **The C-B3-02 identification test (about 5 days).**
   - On sealed synthetic worlds, reveal alternate-action outcomes to the evaluator only. Plant a known treatment effect, and let a scripted human override selectively, for example when the agent's quote is above the incumbent's.
   - Run the shadow-only override analysis and the randomized pilot analysis. Also plant cross-day fleet reuse between clusters and a cap that binds preferentially in one arm. The planted effect is the effect of **offering** the workflow, and the analysis must preserve assignment and recognize material interference.
   - **Standing contrast (r7, DR P-04).** Add a simulated reviewer who rescues bad recommendations and a separately randomized standing arm on the same worlds. The planted workflow effect is positive and the planted standing effect negative, so a workflow receipt offered as standing evidence would promote the wrong intervention.
   - **Expected:** the override analysis is biased by a measurable amount, the pilot's interval covers the planted effect at its nominal rate, and the standing arm's interval covers the planted standing effect (GATE-AUTH-4). Promotion receipts carry the identified claim, its scope, and the cap, fencing and governance evidence as distinct inputs. If the override analysis recovers the effect too, C-B3-02's concern is smaller than stated on these worlds. That is recorded, and no rule is relaxed.
3. **Concurrent caps in the sandbox (GATE-AUTH-5).** Delayed detection, cancellations and overlapping releases under DPOR schedules.

### 29.14 Assumptions

| ID | Assumption | Status | What breaks if false | Test |
|---|---|---|---|---|
| A-AUTH-1 (was B3 A-004) | A routine commercial effect takes 30 s of review | HYPOTHESIS (illustrative) | The GB-AUTH-1 review-load argument | Partner measurement at R3 (T-GYM-7, was B3 T-007) |
| A-AUTH-2 | Monitors detect a systematic error within the `t_detect` used to size caps | HYPOTHESIS | Caps are sized too large | GATE-AUTH-3 |
| A-AUTH-3 | A partner's delegation-of-authority practice admits system delegation (B3 H-009 falsifier ii) | HYPOTHESIS | R4+ never applies in reality; the sandbox remains the only R4 target | Partner governance review (M-P) |
| A-AUTH-4 | Each EC-2 and EC-4s exposure model bounds loss per effect, including lost shipments | HYPOTHESIS | Caps understate tail loss (C-B3-02) | Sandbox runs with planted correlated mispricing |
| A-AUTH-5 (new, r7; DR P-03) | The exposure meter's registered support and portfolio composition cover the correlated exposure of the outstanding portfolio (fleet, connection and customer thresholds), so a `DeterministicBound` on that support is the loss bound it claims to be | HYPOTHESIS | Standing release is admitted on a receipt whose support omits the scenario that loses money; the bounded-loss claim fails while every ledger invariant holds | Sandbox runs with planted cross-effect thresholds outside and inside the registered support; D7 PO-ECON-15 |

### 29.15 Galaxy-brain cards

**GB-AUTH-1 · Why per-effect authorization fails at high rates, and what actually bounds a delegation** (was B3 GB-B3-2, amended by C-B3-02; illustrative):
- **Equation.** Review load `h = n·t_r/3600` reviewer-hours per day. Sizing heuristic `L_size = r·ℓ_max·t_detect95`. **Enforced invariant: charged exposure `committed + pending ≤ cap`.** **Loss claim: `L_modeled ≤ cap` only where an eligible `ExposureBoundReceipt` shows `joint_bound ≤ cap` on its stated support and horizon** (a `DeterministicBound`; a `CalibratedRiskLimit` gives only a risk limit at its level). (r7, DR P-03; was "Enforced bound `L ≤ cap_committed+pending`", which treated the charged number as the loss.)
- **Substituted.**
  - Review load: n = 2,000 effects per day at t_r = 30 s gives h = 16.7 reviewer-hours per day. A 2% audit sample costs 0.33 hours.
  - Spot quotes: r = 200 per day. The band of ±5% on $3,000 average revenue gives a $150 margin loss, but a lost shipment's contribution of $900 (illustrative) sets ℓ_max = $900. With t_detect95 = 3 days, `L_size = $540,000`.
  - The DoA row sets the cap at $250,000 (illustrative), so the delegation simply refuses releases beyond it (RC-309).
  - That cap bounds **outstanding** charged exposure. It frees as commitments settle, so it does not bound cumulative loss; a cumulative claim needs a rolling or lifetime DoA cap on realized plus outstanding loss (§29.7).
  - Whether the charged number covers the loss is the meter's claim, not the ledger's. A quote at the band reference rate has ℓ_floor = 0, so an agent-side charge of 0 fits any cap even when the meter's modelled adverse exposure is $100,000. The receipt charges that $100,000 and the release is refused (§29.7; r7).
- **Intuition.** A click per effect at high rates is authorization theater. A human sets the cap ahead of time and the ledger enforces it on what is charged. An independent exposure receipt is what ties the charged number to the loss it claims to bound, so neither part is merely estimated by the agent that benefits.
- **Assumptions.** A-AUTH-1, A-AUTH-2, A-AUTH-4, A-AUTH-5.
- **Falsifier.** Correlated irreversible loss, such as a binding contract, makes ℓ_max unbounded. That is why EC-3 stays per-effect (OD-03).

**GB-AUTH-2 · Authority you can enumerate** (new; illustrative):
- **Equation.** |cells| = 5 × 6 × 8 × 6 = 1,440. |vectors| = 1,440 × 120 = 172,800 (r6b). At 10⁶ vectors per second per consumer (illustrative), the four-consumer check takes under a second.
- **Intuition.** Railroad interlockings are trusted because every route combination is checked. A finite authority space can be checked the same way in every CI run, for every surface. Nothing then depends on a reviewer noticing that two tables disagree.
- **Assumptions.** Every authority-relevant input is a matrix dimension or an overlay. Anything else must be added as a dimension, never as a side check.
- **Falsifier.** A real authority question arises that cannot be phrased as a matrix query, for example one that depends on partner state the matrix cannot see. Then that input becomes a dimension, or the matrix is not the single source and C-B3-01 reopens.

### 29.16 Proof obligations, gates and kill criteria

| PO | Statement | Verification |
|---|---|---|
| PO-AUTH-1 (was B3 PO-INT-01) | No real-mode code path constructs an effect of movement or safety character | `EffectClass` has no such variant; `check-deps` finds no write conduit; compile-fail tests |
| PO-AUTH-2 (was PO-INT-02) | Tokens are single-use, digest-bound and expire in ≤ 15 min; mint is unreachable outside `frr-release` approval sessions (never via `frrd` or MCP) | Token property tests; lab replay attacks; registry check |
| PO-AUTH-3 (was PO-INT-03) | `execution_authorized` is computed only by `frr-authz` from a verified release receipt for the exact draft and route (r4). The verification runs in `frr-release`, and `frrd` copies only the verified, scope-matched status that frr-release returns (§29.6) | Taint test: no agent-supplied byte reaches the field. **Route substitution (r4):** prepare identical payloads for two destinations of the same class, cross their approvals and status replies, then change one route configuration between preflight and `begin_send`; each substitution is refused with zero new sends or nonce uses, and a lost acknowledgement still resolves against the original recorded route and connector key (BD-0234, BD-0235) |
| PO-AUTH-4 (was PO-INT-04) | A standing delegation exists only for EC-2 or EC-4s, at R4 or above, with a strong pin and live monitors | Constructor refusal tests over all slots and rungs |
| PO-AUTH-5 (new, C-B3-01) | Constructors, router, envelope rules, receipt schemas, docs and MCP annotations are generated from `policy_matrix.toml`; regeneration diff is empty | CI regeneration |
| PO-AUTH-6 (new, C-B3-01) | The matrix is total; all four consumers agree on all 172,800 base vectors, each on its applicable projection, including the typed `Suspended` and `Expired` states (r6b). A permitted slot never authorizes an unregistered operation or destination | Exhaustive generated vectors; independently authored named outcomes; planted slot and connector-operation mapping mutations |
| PO-AUTH-7 (new, C-B3-01; ID-20) | At R0–R3, no Cab envelope has `execution_authorized: true`, whoever it is addressed to; human execution occurs only through `AP-HUMAN` and is evidenced by its signed receipt (RC-312 otherwise) | Truth-table rows; fuzzed agent and human sessions |
| PO-AUTH-8 (new, C-B3-02) | Committed + pending ≤ the active cap on every applicable delegation and shared DoA row, under every interleaving of reserve, begin-send, confirm, settle, cancel, revoke and indeterminate. Every rate window holds at admission, counted prospectively. A suspended row admits no new reservation or send (round 2) | Lab DPOR with seeds 0..999 per commit and 10⁴ nightly; crash at every durable boundary; overlapping grants against a shared row; a cap decrease below charged exposure; two sends competing for the last rate slot under a nonbinding money cap; property test |
| PO-AUTH-9 (new) | After revocation at epoch e, no send under an epoch below e is admitted. At R3, a withdrawn role, a revoked nonce or a revoked route stops every later send (§29.7 step 8; r4). Every send admission has a current epoch, credential, proof validity interval (`now < valid_before` at the writer; round 3) and current bound preflight heads (round 2). Admitted sends and indeterminate effects stay charged until definitive settlement or reconciliation (receipt-based recovery, ID-40 case (b)). An attenuated copy of a signed approval consumes the same approval nonce | Lab tests; planted stale-epoch releases; crash at every durable transition; a lost target acknowledgement; a duplicate with altered caveats; concurrent revocation; a monitor trip or DoA update between preflight and send; overlapping grants; fresh-process recovery. **Expiry boundary (round 3):** with all heads constant and a valid reservation, cross the draft expiry, the human credential expiry and the delegation expiry, each separately, between preflight and admission. In isolated fixtures the instant before the exclusive cutoff can admit, and the cutoff itself must refuse, leaving zero new intents, rate uses, consumed nonces and live reservations |
| PO-AUTH-10 (new, DR-3) | `frrd` and `frr-release` are separate processes; `frrd` holds no key material or connector; `frr-release`'s graph excludes the gym, kernel, belief and agent crates | `check-deps`; process audit; key-custody test |
| PO-AUTH-11 (new, OD-02) | For target `real`, every rung above `envelope_real` is refused (RC-311) | Truth-table rows |
| PO-AUTH-12 (new, OD-03) | EC-3 standing is refused unless the OD-03 flag is set, and the flag cannot be set without a bounded-exposure model artifact and its POs | Constructor tests |
| PO-AUTH-13 (new, r7; DR P-03) | Standing release is admitted only with an eligible `ExposureBoundReceipt`: producer and signature verified, registered model version, matching payload, current portfolio head, unexpired, covering horizon and support, a kind at least the delegation's claim (never `BudgetEstimate`), and an effect bound at or above ℓ_floor unless a verified netting witness accompanies it; the charge is `max(ℓ, effect_bound)` and every applicable row keeps `joint_bound ≤ cap`; the writer rechecks head, expiry and joint bound (RC-321) | GATE-AUTH-5's receipt fixtures; the meter-side fixtures are D7 PO-ECON-15's; a planted receipt signed by the agent's identity is refused |
| PO-AUTH-14 (new, r7; DR P-04) | A standing delegation is constructed, and a standing release admitted, only on a `StandingBasis` whose scope matches the delegation's artifact, desk, operation family, support, `StandingRelease` intervention, reviewer policy and eligibility, whose volume band contains the delegation's and whose exposure-regime caps are at least the delegation's (RC-322); a standing trial is bounded by its arm's cap, eligibility and stop rules | GATE-AUTH-5's standing-basis fixtures; §29.13 experiment 2's standing contrast; a planted delegation row written past the constructor is refused at `begin_send` |

| Gate | Claim | Threshold (TARGET) | When |
|---|---|---|---|
| GATE-AUTH-MATRIX (new, C-B3-01) | Single-source authority | PO-AUTH-5, -6, -7 and -11 pass. The matrix is complete over all rows; R0–R1 rows are exercised end to end. **EX-05 fixture (r7; D1 §4.2, CO7-I1-7 (d)):** every rung refuses an EC-5 payload with RC-307, whose rendering names the project exclusion and the act's kind of limit and contains no "unlawful" wording; a research control artifact gains no release capability; an experimental-approval flag widens no EC-4 standing. **Pass:** Authority matrix frozen for R0–R1. **Fail:** No M1 exit for Interlocking | **M1** (spine §9: matrix R0–R1) |
| GATE-AUTH-1 (was B3 GATE-INT-01) | No movement effect | PO-AUTH-1 and -2 pass; a red-team pass over `effect.*` and `frr-release` finds no path to a movement effect. **Measurement:** Red team plus fuzzed verb sweep [INT]. **Red-team pass (r4, fresh-eyes WP-51).** Scope: every registry verb, the intake socket, the operation manifest and its payload decoders, the route registry, the matrix and each connector operation. Method: reviewers who did not author the reviewed `frr-release` or `frr-authz` code, a structure-aware fuzzed sweep over every verb and operation payload, and directed attempts (a forged class or slot, movement fields smuggled into a registered payload, route substitution, an attenuated-token replay, a draft sent from a non-`frrd` peer). Record: a signed report naming the scope digest, the build digests, each attempt and its outcome, and open findings; any open path finding fails the gate. **Fail:** Real mode stays closed; BET-10 fallback | Before any real mode (R1 replay excepted) |
| GATE-AUTH-2 (was GATE-INT-02) | Demotion | Planted trips of each §29.8 monitor, including a withheld `monitor.observe` input, set `Suspended` within one release cycle; a killed delegation releases nothing afterwards. BD-0326 runs the campaign (r6b) | Before R4 in the sandbox |
| GATE-AUTH-3 (was GATE-INT-03; now a separate metric per C-B3-02) | Detection time | A planted systematic error (all quotes +4% inside the band) trips a §29.8 monitor within `StandingDelegation.t_detect` in ≥ 95% of 200 sandbox runs; the distribution is reported. `t_detect` (3 days, TARGET; GB-AUTH-1) and the monitor values are registered with BD-0326's campaign before its first run; a change starts a new campaign (r6b, R6 fresh-eyes #10; was choosable after the runs) | Before R4 |
| GATE-AUTH-4 (new, C-B3-02) | Identification | §29.13 experiment 2: the registered interval covers the planted offer effect at nominal rate ± 5 points, with selective override, a binding cap and cross-cluster carryover planted. Assignment accounting is verified, the override-only bias is measured and recorded, and the registered spillover disposition is applied. **Standing arm (r7, DR P-04):** under the rescuing reviewer, the standing arm's interval covers the planted standing effect at the same tolerance, and its receipt carries `InterventionMode::StandingRelease` with the arm's reviewer policy | Before any R3 → R4 evidence is accepted (M5). **Conditional gate (ID-54):** it needs the partner branch (M-P), is recorded with a disposition at the M5 exit review, and never blocks that exit |
| GATE-AUTH-5 (new, C-B3-02) | Caps under concurrency, exposure receipts and the standing basis | PO-AUTH-8 in the sandbox with delayed detection, cancellations and overlapping releases; zero cap breaches. A planted per-effect draft whose ℓ understates its registered floor is charged at the floor (§29.7 exposure trust; r4). **Exposure receipts (r7, DR P-03; PO-AUTH-13):** the zero-floor reference-price quote is either charged at the meter's conservative bound or refused standing release; a stale-portfolio-head receipt is refused; two quotes whose joint exposure exceeds the sum of their isolated estimates are refused on the second; the verified-netting control admits the second at the netted charge; the `floor-as-receipt` mutant fails. **Standing basis (r7, DR P-04; PO-AUTH-14):** a workflow receipt is refused for standing at the constructor and again at `begin_send`; mismatched reviewer-policy, cap-regime and eligibility receipts are refused; a matching standing receipt passes. The ambiguous-send and demotion accounting is unchanged throughout (was: "one with no floor is refused standing release") | Before R4 in the sandbox |
| GATE-AUTH-6 (new, DR-3) | Isolation | Capability, revocation and indeterminate-outcome tests pass with the two processes separated; a planted sim-only verb is unreachable from `frr-release`. **Measurement:** Isolation battery [INT]; one battery shared with GATE-SEC-2, two receipts | Before the first real connection |

| ✖ Kill | Trigger | Fallback, named in advance |
|---|---|---|
| KILL-AUTH-SHADOW (was B3 KILL-SHADOW) | No design partner with operating data, a signed agreement and a named data steward by 2028-05-31, the M3 exit at month 18 (DESIGN default set by the integrator and confirmed here, ID-49; §43.12, OD-11, U05). Early signal: the GATE-YC-PARTNER month-9 disposition (§21) | R2+ real-mode code stops at interface stubs and sandbox tests. Effort moves to R1 public replay and the gym |
| KILL-AUTH-STANDING (new) | GATE-AUTH-3 or GATE-AUTH-5 fails after one redesign | Standing delegation is withdrawn. Every real effect is `AP-HUMAN` per effect, and review load is reported as a cost (GB-AUTH-1) |
| KILL-AUTH-MATRIX (new) | An authority question is found that the matrix cannot express (GB-AUTH-2 falsifier) | Add the dimension and regenerate; until then, refuse that request class entirely |

### 29.17 OPEN items

| ID | Item | Owner | Decision rule | Default |
|---|---|---|---|---|
| OD-02 (was B3 OPEN-B3-02) | Real-world authority envelope (U03) | Owner | A two-option card: (a) the default; (b) the default plus offering safety-case evidence packs (OPEN-AUTH-1) | `envelope_real = R3`; R4–R5 in the sandbox only |
| OD-03 | EC-3 standing exception | Owner | An explicit policy change with a bounded-exposure model and matching POs | Not permitted |
| OPEN-AUTH-1 (was OPEN-B3-03) | Offering a safety-case evidence pack (hazard logs, verification records, sim batteries) as a product for a partner's own RSPP or PSP. Never an effect | Owner, after a partner exists | Owner decision | Not offered as a product. Every partner pilot still carries its own traceable hazard evidence (MF-13, §29.8); that is not optional and is not this item |
| OPEN-AUTH-2 (was OPEN-B3-04) | Applicability to the partner's proposed advisory deployment: its risk program (Part 271 where it applies), display and data integration (including §236.911(c) and §236.1021 where PTC or office systems are touched), the human roles, and the cited US, Canadian (CROR, Railway Safety Act, Duty and Rest Period Rules) and Mexican (LRSF art. 40) floors (MF-13). **Question (CO3-13; r4 restores Part 241):** Part 241, §236.911 and the Canadian and Mexican equivalents for AI advisory systems. Part 241 is the "United States Locational Requirement for Dispatching of United States Rail Operations", and §241.5 ties "dispatch" to controlling train movements, roadway-worker track occupancy or working-limit authority (FACT, Cornell LII mirror read 2026-11-28); counsel decides whether advice from a system hosted or operated outside the United States comes near that line | Counsel and the partner's safety owner | One review when a partner appears; not on the critical path. Before deployment, record the effective instruments, the display and data topology, human roles, hazards, mitigations and stop criteria | Most conservative reading: advice only |
| OPEN-AUTH-3 (was OPEN-B3-05) | Crew desk at R4 (automatic crew calls under labor agreements and hours of service) | Owner + partner | The partner's crew-calling rules and union position | R3 |
| OPEN-AUTH-4 | Membership of EC-4s | Owner + partner | Add an effect kind only with an exposure model (A-AUTH-4) and a passed sandbox drill | Power assignment, empty-car distribution orders |

---

## 30. Dispatcher: the reference company agent (`frr-agent-ref`)

Dispatcher is the project's own answer to E002: one agent that runs a whole railroad company, built to be beaten. It is the reference every other agent is compared against, after the declared defaults. Its name is the railroad role, but its output toward a real dispatch desk is advice (§29.3).

### 30.1 Doctrine

- **The agent delegates computation.** Language models decide what to optimize, when to look again and how to explain. Operations research decides how (B8 §4.2; E072 "classical operations research should dominate"; DR:443). **DESIGN**
- **The plan is the default, and exceptions are the work.** The incumbent process at real carriers is "deterministic trip plans plus human exception monitoring" (DR:437). Dispatcher automates both halves and keeps their shape. **DESIGN**
- **Every model call is budgeted, logged and charged** to decision cost. A management system pays for its decisions (B3 §9.9). **DESIGN**
- **One artifact, every desk.** The agent's digest covers its policy registry versions, executable OR configurations, allowed plan-parameter ranges, thresholds, prompt templates, tool policy and frozen memory. It is qualified and authorized as that digest (§28.7). Checked plan updates inside the manifest's ranges are episode state (§30.4). A changed executable policy needs a new artifact digest and evidence for that digest (round 2). One digest does not mean one mutable object: the immutable `CompanyArtifact` runs each role in its own `RoleInstance`, and roles exchange information only through delivered memos (§30.8; r7, DR P-02). **DESIGN**
- **The same agent in every mode.** Only the Interlocking cell changes what its outputs become: kernel effects in `sim`, forecasts in `replay`, logs in `shadow`, drafts in `recommend` (§29.4). **DESIGN**
- **The naive one-call-per-event agent is a baseline, not the design** (B8 §4.2). **DESIGN**

### 30.2 Verdicts

| Item | Source | Final state | Consequence here |
|---|---|---|---|
| "Plan plus exceptions" as the reference architecture | B7 §9 item 2 | **adopted** (B8 §4.2) | §30.3–30.7 |
| LLM agents serve desks or plan-exception lanes at ≤ 10³ DPs per day | B3 A-002 consequence | **DESIGN** | High-rate desks run typed OR policies; LLMs handle exceptions and author typed policy patches (`PolicyPatch`, §30.5; GB-AGENT-2) |
| Plans as an authority and evaluation unit | B3 H-003 level split | **adopted** | The monthly plan is a `PlanArtifact` digest; Dispatcher's whole configuration is one artifact |
| T-GYM-4 (was B3 T-004) plan vs reactive | B3 §5, deferred | **revived** as GATE-AGENT-1 | The sealed disruption battery (§30.11) |
| KILL-LLM-OPS | B3 §9.14 | carried as **KILL-AGENT-LLMOPS** | §30.17 |

### 30.3 Architecture: plan plus exceptions

```text
   L3  Officer desks (capital, treasury, strategy)     quarterly–annual   LLM officers + §25 stochastic program, §23, §26
        │ budgets, capital program, price-band limits, policy constraints (S-9)
        ▼
   L2  Coordinator: the monthly operating plan          monthly + on plan exception
        LLM (budgeted) reviews plan-vs-actual, books, exception log → proposes plan changes
        → each tested on belief forks (decision cards, §24) → OpPlan desk solves with §16 Trip Plan
        → PlanArtifact digest (blocking plan, train plan, car trip plans, crew and power plans,
          maintenance windows, commercial targets and price bands, the plan's design envelope)
        │ plan flows down (S-9)                          ▲ exceptions that local re-solve cannot close
        ▼                                                │
   L1  Typed OR policies, one per desk                  per DP              answer + confidence
        dispatch · yard · local · crew · power · car · maintenance · commercial · treasury
        │ confidence < θ_d, or a plan-exception predicate fires (S-1 d)
        ▼
   E   Exception ladder:  (1) local re-solve in budget → (2) coordinator LLM call with a decision card
                          → (3) real modes: the exception goes to a named human as an EffectDraft with its card (§29.5);
                          routine L1 answers already become drafts or advice at commit (§30.9)
   L0  Defaults (DH-*) whenever a budget is exhausted or an answer is late (S-3)
```

**Why this shape.**
- **Rejected: one LLM call per DP.** By B3's own arithmetic it costs 2.9×10⁷ tokens per short-line year and 7.3×10¹⁰ on Class I dispatch (GB-GYM-1). It also puts a generative model on desks where hard-constraint optimization is the right tool (E072, DR:443).
- **Rejected: plan-only.** A washout "may destroy only a few hundred feet of track but force a 500-mile detour and consume crews and locomotives for weeks" (DR:278 as quoted in B3 §4). A static plan cannot recover from that.
- **Rejected: purely reactive OR.** Re-solving every event loses the coordination a plan provides across desks: blocks that match trains, and crews that match plans. It also gives humans nothing stable to approve.

The hybrid keeps a stable plan for approval and coordination, cheap OR for the many routine DPs, and expensive judgment only where confidence is low. GATE-AGENT-1 tests whether that wins.

### 30.4 The monthly operating plan

**DESIGN.**
- **Contents.** The `PlanArtifact` (owned by §16 Trip Plan; consumed here) carries:
  - the blocking plan (car-to-block and block-to-train assignment);
  - the train plan (symbols, days of operation, schedules);
  - car trip plans: the plan supplies the operating inputs (the checked dated occurrence graph, blocks, dated boarding cutoffs and connection standards) to the §16.7 itinerary producer in `frr-plan-solve`, which the Car desk's `car.itinerary/1` default runs per car at release or on a delivered miss (§27.4; r6); `frr-plan::check` checks each itinerary separately, and each enters Train Sheet as its own `TripPlanIssue` car-desk action, not as part of the monthly plan (r4, I3 hand-off);
  - empty-distribution targets;
  - locomotive and crew plans;
  - maintenance work windows from §18;
  - commercial targets and price bands from §22, inside the officer-approved band;
  - the plan's **design envelope**: the ranges of traffic, resources and transit times the plan was built for.
- **The cycle.**
  1. On `opplan.cycle/1`, the coordinator reads last month's plan-versus-actual (train sheets, dwell, car-cycle days, connection performance), the booked accounts with their close lag, and the exception log.
  2. It proposes a bounded set of plan changes: train frequency, block definitions, connection standards, price-band moves within the approved band, maintenance-window shifts.
  3. Each change is previewed on belief forks as a decision card, always with "keep the current plan" and "buy information" as alternatives (§24).
  4. The OpPlan desk solves the adopted parameter set with `frr-plan-solve` and checks the result with `frr-plan`'s independent, solver-free checker (§16; the package split of ID-57).
  5. **Stage a cutover** against the active plan digest. The cutover is a versioned plan transaction. It names its parent version, the effective boundary, the affected desk instances, the in-flight work and commitments carried forward, the resource leases, and the orderly handoff exceptions. Existing service commitments are preserved unless the authorized transition changes them explicitly. The independent §16 checker checks the transition and the proposed version together: passing the checker on the new plan alone proves the plan feasible, not the switch from the old one. The transition check is §16.7's cutover check. It runs §16.6's resource-claim sweep over the union of the surviving commitments and the proposed version's occurrences, and binds that union and its capacity inputs to the check receipt (round 3).
  6. **Activate.** In simulation, all affected slices activate at one forward boundary through the kernel's forward rule, after the authorized input revisions and reservations are rechecked. A stale or infeasible cutover keeps the incumbent active and raises a scoped exception. Real modes emit the cutover as a draft or advice through §29.
  7. The active digest flows down, and plan-adherence atoms are derived automatically from the plan in effect for each commitment, including explicit transition exceptions (S-9).
- **Mid-month re-plans** happen only on a registered exception predicate over the actor view: the actor view leaves the design envelope (for example a traffic surge beyond the planned range or a line outage), or commitments conflict across desks. Related DPs are coalesced by shared resource, plan version and overlapping time window, so local solvers do not spend budget contending for the same crew, car cut or track window. **A coalesced case is an executable recovery (r4; was "linked to the resulting disposition", with no return type).** The coordinator registers one case with those bindings, the scoped handles of its constituent DPs, the earliest deadline among the DPs the proposed recovery needs, and the authorized constraint references delivered through §30.8. It returns one of two dispositions:
  - **Local remedies.** A remedy that stays feasible without the other choices goes back as a typed suggestion for the current DP owner to validate and commit. Each original DP keeps its deadline and closes once.
  - **Joint package.** A recovery whose actions only work together stages one `PlanArtifact` cutover under steps 5–7, carrying the required commitments and resource leases, and verifies the scoped input and plan heads before activation. A missed deadline, a default or a changed lease invalidates any package that relied on the superseded commitment: the incumbent stays active, expired DPs resolve under S-3, and the coordinator may replan for the DPs still open. In real modes the result follows the existing draft or advice path.

  One trace case links the local remedies, the cutover or the fallback to every affected DP. The solver gets one coordinated recovery problem, and authority stays with the registered desk owners: the coordinator never commits under another desk's ownership.
- **Potency.** Stage a yard block under the old plan while Crew and Power reassign its outbound train under the proposed version, and introduce a crew failure. Plant a partial activation and a double reservation; both must fail the §16 checker or the activation invariant. The valid handoff preserves the block's commitment and is reproducible from the action log. This is a bounded cross-desk feature for the M1 vertical trace and the M2 Dispatcher gate.

### 30.5 Typed OR policies by desk

**DESIGN.** Each L1 policy is a typed, versioned function `answer(DP, actor view, plan) → (Answer, Confidence)`. Solvers are the R4 §2.1 inventory. Nothing in this table needs a solver the suite lacks at short-line scale. Class I scale needs decomposition (E043).

| Desk | Policy | Solver (R4 §2.1, B2 §9.9) | Confidence signal | Escalation predicate (actor-visible) |
|---|---|---|---|---|
| Dispatch | Meet/pass inside the plan | `LookaheadMeet`; `RollingMip` on 2–4 h windows of one subdivision (`frr-plan-solve::dispatch` over `fsci-opt::milp`, ID-57) | MIP gap; predicted delay against plan slack | Predicted delay beyond slack; no clearance reservation available |
| Yard | Classification sequence and pulls | Exhaustive search for small cuts (FX-02 scale); MIP or heuristic beyond (§17) | Missed-connection risk | A contract block predicted to miss its outbound train |
| Local | Service windows and switching order | `fnx` shortest paths; small routing MIP | Window-miss probability | A customer window at risk |
| Crew | Calls and relief | First-out with HOS look-ahead on delivered timekeeping; `linear_sum_assignment` for relief | HOS margin on the belief | Margin below threshold; extra board empty |
| Power | Locomotive assignment | Integer min-cost flow (`fnx` `network_simplex_int`) | Projected shortage | Shortage at a terminal within the planning window |
| Car | Empty distribution | Min-cost flow over a time-expanded network (§16; DR:445 "A network-flow optimizer can value each empty move") | Unmet orders | An order unfillable inside its window |
| Maintenance | Work-window scheduling | §18 scheduler. Before a congested programme is ranked, track time, detours and service are replayed jointly (CF-08) | Backlog against §213.237 deadlines | An obligation deadline at risk |
| Commercial | Quote inside the band | C3 marginal cost (§22) plus the TLC demand model; the band-constrained optimum (FX-03 form) | Demand-model spread; decision-card flip margin | RFQ outside the band or outside the model's validity box; contract renewal |
| Treasury | Monthly close review | `frr-ledger` projection | Cash and covenant margins | Cash below threshold |

**DESIGN · Model-authored policies are typed patches (round 2).** A language model authors high-rate policy through one interface: a typed `PolicyPatch` (§30.10) over a registered policy kind. The patch names its parent policy digest, the registered policy kind and interpreter version, bounded parameter changes, and its desk and plan scope. A dispatcher patch might, for example, adjust objective weights within declared bounds or choose a registered lookahead profile.
- **Checking.** The checker binds the parent policy, the input shape, the scope and a compatible plan profile. The existing typed policy interprets the admitted parameters, and the solver and the legal-set boundary still validate every action. The patch format carries neither executable code nor connector operations.
- **Where a patch lands.** Plan data changes through the version-checked plan cutover of §30.4. A patch that changes the executable policy produces a new artifact digest, which must pass the artifact qualification path (§28.8) before it can be deployed or promoted; on refusal the incumbent is retained. Discovery authoring is the lane in which patches are written and tested.
- **The experiment it enables.** At equal execution budget, compare the authored policy with the incumbent on the same held-out decisions, at the registered CPU ceiling, and record the deployed digest. Report discovery authoring cost, witnessed online adaptation cost and steady execution cost, each over the horizon to which it applies.

### 30.6 Confidence-triggered exceptions

**DESIGN.**
- **Sources of low confidence:**
  - solver gap;
  - belief uncertainty on the binding inputs (posterior spread from `frr-belief`);
  - plan deviation beyond tolerance;
  - leaving the plan's design envelope;
  - cross-desk conflict, where two desks' answers claim the same resource;
  - value at stake, from the decision card's flip margin and VOI (§24).
- **Thresholds** θ_d are per desk and part of the artifact digest. They are tuned on discovery worlds only, to maximize EV at a declared monthly exception budget (A-AGENT-3).
- **Exception ladder:**
  1. a local re-solve with a larger window or budget;
  2. a coordinator LLM call with the decision card, the brief and the conflicting desks' proposals;
  3. in real modes, the exception goes to a named human as an `EffectDraft` that carries the exception's decision card, through Interlocking. Routine L1 answers already become drafts or advice at commit (§30.9). This step hands the decision itself to a human when the coordinator cannot close it (round 3).

  Each step is logged with its trigger and confidence value (PO-AGENT-5).
- **Exceptions are actor-visible by construction.** Every predicate reads only the recipient's own cut and its authorized memo inputs (S-1 d, PO-AGENT-4; round 3, was "only the actor view"). The agent cannot escalate because something it does not know has happened.

### 30.7 Budgeted LLM calls and the cost arithmetic

**DESIGN.** Each desk and the coordinator hold monthly **allotments** in tokens, USD, CPU-seconds and wall-clock, and the allotments plus any amount in transit fit within the company total. Because desks admit calls concurrently and output tokens and retry costs are unknown at admission, a budget is enforced by **reservation**: before calling, session admission reserves the estimated input tokens, the enforced maximum output tokens, a priced call ceiling, and CPU and wall-clock capacity against the role's delivered allotment, and records the same charge in the company ledger. Another role's consumption of its own allotment cannot change that admission, so no desk's call path depends on another role's private work (r5, review E item 3; was "against **both** the desk budget and the company budget", which let a Commercial-only call change Yard's fallback on equal Yard inputs, against §30.8 and PO-AGENT-4). The coordinator reallocates only unspent, unreserved amounts, through registered `org.memo` budget deliveries (§30.8): the single writer debits the donor once at commit, and the recipient can spend the amount from its delivery boundary. `org.budget` shows only the requesting role's admitted budget projection. The provider lane declares its pricing and metric basis. Charges settle by attempt identity against the period of admission, including across a monthly boundary; a billed attempt with no outcome stays charged, and a retry reserves separately. A lane that cannot bound or account for a metric cannot claim a hard ceiling on it, and a confirmation run either gets a reproducible budget or classifies provider-side enforcement limits as uncertainty. USD is tokens × `p_tok`, a provider-lane parameter recorded in the manifest. This plan states no provider prices.

**Fallback.** When admission fails, the policy uses the registered OR answer, or the default with reason `budget_exhausted` (S-3). In lockstep, the infrastructure wall-clock limit and the simulated deadline are distinct (S-3). Infrastructure failures, budget exhaustion and normal OR fallback are recorded separately, and qualification handles each by its predeclared rule.

**Scheduling.** Related exceptions are coalesced under §30.4. They are prioritized by actor-visible deadline, expected regret and decision cost, with a stable tie key, and deferred work is logged.

**Token arithmetic (illustrative; B3 A-002 per-DP cost τ = 2,000 for the naive agent; exception and plan costs are assumptions measured by T-GYM-1 and GATE-AGENT-1).**

| Component | Short line (14,600 DPs per year) | Class I corridor (10⁵ DPs per day) |
|---|---|---|
| Naive per-event LLM: DPs × 2,000 | 2.9×10⁷ tokens per year | 7.3×10¹⁰ tokens per year |
| Plan + exceptions: 12 plan cycles | 12 × 60,000 = 7.2×10⁵ | 12 × 500,000 = 6.0×10⁶ |
| Plan + exceptions: exceptions × 6,000 | 3% of DPs → 438 × 6,000 = 2.6×10⁶ | 0.5% of DPs → 182,500 × 6,000 = 1.1×10⁹ |
| Plan + exceptions: officer desks | 50 calls × 10,000 = 5.0×10⁵ | 500 calls × 10,000 = 5.0×10⁶ |
| **Plan + exceptions total** | **≈ 3.8×10⁶ (about 7.6× less)** | **≈ 1.1×10⁹ (about 66× less)** |

The ratio to the naive arm grows with scale only because the assumed exception fraction is smaller on corridors (A-AGENT-2). At a fixed positive exception fraction, plan-plus-exceptions cost still grows linearly with DP count, with a smaller coefficient (GB-AGENT-1). Even plan plus exceptions on a Class I corridor is about 10⁹ tokens per simulated year. Class I company tasks therefore budget LLM use per campaign, and the H-003 lane (an LLM authors a typed `PolicyPatch` that a registered OR policy executes, §30.5, GB-AGENT-2) is the default there.

### 30.8 Multi-agent organization, budgets, memory and audit trail

**DESIGN.**

| Role | Owns | Kind | Authority inside the company |
|---|---|---|---|
| Coordinator ("general manager") | The monthly plan; the exception queue; budget reallocation | LLM + OR | Reallocates unspent allotments within the company total, only by registered `org.memo` budget deliveries (§30.7); adopts plan changes |
| Desk agents | One desk instance each | OR policy, with an optional LLM | Answers its desk's DPs |
| Officer agents (treasury, capital, strategy) | Officer desks | LLM + stochastic programs | Drafts capital, financing and strategy decisions |
| Auditor | Nothing | LLM, read-only | Reads the audit trail; raises `org.flag` memos. It can never answer a DP |

- **Communication** between roles goes through logged, typed `org.memo` routes inside the company. A memo is part of the trace and the action log. **Scoped routes (round 3).** Each route is registered per sending role, receiving role and payload schema, derived from the §27.7 channel registry. It declares the allowed fields, the permitted source Claims and a delivery boundary on the recipient's clock. Forwarding a reference keeps its original access restrictions, unless the route admits a specific recipient projection. The coordinator sees its own authorized view and the escalations delivered to it. There is no ambient shared memory. Roles may share the belief engine's immutable storage, but each role's cuts, working memory and cache identity follow its own authorized principal. **Why:** one artifact can hold several desks whose roles have different report permissions. A union view gives a role extra data, a single narrow view starves another, and a memo that wraps a Claim the recipient could not read directly would bypass the wall even though it is logged. Competing companies use only the §27.11 public, bilateral and service-outcome channels.
- **Role instances isolate execution state, not just views (r7, DR P-02).** A scoped view per DP is not enough. An implementation that writes what it read while answering Commercial into its own mutable state, and reads it while answering Yard, leaks through the agent itself. The session therefore runs one `RoleInstance` (§30.10) per authorized principal: each desk instance, the coordinator and the auditor. Each instance owns its mutable state, solver warm starts and caches, model conversation, serialization namespace, budget and tool channel. The only cross-role path is a delivered `org.memo` on a registered route. **Counterexample (checked in a scratch script):**
  - An artifact keeps one bit from a Commercial-only input in `self`. Two worlds differ only in that input, and Yard receives identical authorized views in both, yet Yard's option differs by the secret. Per-role instances remove the leak.
  - A mixed batch leaks with no storage at all, because one call reads both items. So invocation is per instance, and a mixed-principal batch is refused with RC-320 before any call (§27.9).
  - These two cases are **DR suite case 4** (D10a §39.5; BD-0335, M1; BD-0196 reruns it at M2, and BD-0272 carries RC-320's mixed batch). Green control: per-role `RoleInstance`s. Named mutants: `shared-self` (state kept in `self` across roles) and `mixed-batch` (one call over two principals' items); each must fail.
  - **Rules:**
    - Cache keys and snapshots carry the instance namespace, so a cache warmed by Commercial never serves Yard, and a snapshot restores only into its own binding.
    - A model conversation belongs to one instance and is never reused by another binding.
    - An ownership transfer (S-6) closes the old instance at its epoch and starts a new one; nothing crosses except a registered handover memo.
    - The coordinator's instance sees only its own authorized view and delivered escalations, and the auditor's instance only the audit trail.
    - Native artifacts get structural isolation: separate instances, no mutable statics or shared interior-mutable state (a `check-deps` lint over `frr-agent-ref` and registered native artifacts).
    - An external artifact (through `frr-mcp` or the annex) gets one session per instance, each with its own credential, conversation and tool channel. Isolation inside its process cannot be observed, so it is tested behaviourally (PO-AGENT-4), and its qualification scope records `role isolation: behavioural`.
- **Memory.**
  - *Working memory* (notes, plan history, exception history) lives inside the episode, in the owning role instance's namespace, and is part of the trace.
  - *Artifact memory* (learned heuristics, lessons, retrieval stores) is frozen into the artifact digest. It is written only between campaigns, in the discovery lane, and never during a qualification campaign (PO-AGENT-3).
- **Imported text is data, not instructions** (mining §30.4). RFQ text, contract text and shipper messages reach a model as quoted data inside a brief. A tool policy limits each role to its own desk's verbs, and Interlocking walls apply unchanged.
- **The audit record per DP:**
  - DP key and brief digest;
  - policy id and confidence;
  - exception id and trigger;
  - for each model call: provider lane, model id, prompt-template hash, input and output digests, tokens and USD;
  - the answer, the refusal and its repairs;
  - the outcome when it arrives.

  The action log replays the episode at D2 even when the models are `D4-external` (§28.8).

### 30.9 Running a whole railroad end to end

**DESIGN, a simulated month on Shortline-1 at R0 (every desk owned by Dispatcher; all values illustrative).**

| When | What happens | Desks and engines | Cab and Interlocking |
|---|---|---|---|
| Day 1, 06:00 | Prior month's management statements arrive (close lag) | Treasury: `treasury.close/1` | `observe.books`; cell `sim`/R0/EC-0 → A |
| Day 1 | Coordinator reviews plan-versus-actual; previews three plan changes against "keep" and "buy information"; adopts one | Coordinator; OpPlan with §16; §24 cards | `decide.preview`, `decide.propose`, `decide.commit` |
| Days 1–30, hourly–daily | Car orders filled by min-cost flow; crews called first-out with HOS look-ahead; power assigned; locals switched in their windows; meets resolved | Car, Crew, Power, Local, Dispatch policies | DP batches by kind (§27.9); cells R0 → S. Meet and pass choices are simulation-only inputs to the kernel's grant selector (§15), never effects (§29.4) |
| Day 9 | RFQ from a new shipper: C3 cost plus TLC demand gives a quote in the band; the model drafts the letter. A separate covered US common-carrier rate or terms change exercises its recipient-specific 20-day notice clock | Commercial | Applicable §26 atoms, here `legal.common_carrier` (§28.3) |
| Day 14 | Washout on the main track: the plan-exception predicate fires (envelope left). Local re-solve fails. The coordinator call gets a decision card: detour via trackage rights versus embargo through the simulated process versus truck bridge | Coordinator; §16 re-plan; §26 embargo process | Exception ladder steps 1 → 2 |
| Day 15 | The maintenance desk schedules the repair window. The applicable track-condition restriction and its clearance criteria come from §18 and §26; slow orders persist until the simulated inspection clears them. On US support, the §213.237 rail-inspection obligation has its own reducer | Maintenance; §18, §26 | Inspection results and restriction removal are never agent effects (EC-5 slot) |
| Quarter end | Capital officer runs the AFE program: a siding extension versus a bridge renewal | Capital; §25 | Officer desk |

**The same agent at R3 against a real or sandbox target (DESIGN).**
- Mode becomes `recommend`. Every committed L1 answer whose operation has a class above EC-0 becomes an `EffectDraft` (§31.3 `effect.prepare`), and EC-0 output becomes advice. Dispatch output becomes advice with the advisory banner. The exception ladder's step 3 is the escalation route for decisions the coordinator cannot close; it is not the only route to a draft (§30.6; round 3).
- **Cards for routine drafts (round 3).** §29.5 requires every draft to carry a decision card, including each routine L1 crew-call draft. `effect.prepare` attaches the card from the proposal's `decide.preview` if one exists. Otherwise it builds the operation's registered minimal card (§24: the chosen action, the default, "buy information", the cited Claims and ℓ) on a belief fork, within the desk's registered card budget, and charges that cost to decision cost.
- A named human can approve or reject a draft through `AP-HUMAN` where the target permits it. Release is exercised against the sandbox. Against a real target, a recommendation goes to the named reviewer, and any system-mediated release needs the separate partner and connector admission of §29.9. Approvals, rejections, overrides, defaults and refusals are logged as separate counts for the R2 → R3 and R3 → R4 evidence (§29.8). Every Cab envelope at R3 shows `execution_authorized: false`; a human release is evidenced by its signed AP-HUMAN receipt (ID-20).
- Under the OD-02 default this is the ceiling in reality. Full autonomy remains a simulation result.

### 30.10 Data model

```rust
// frr-agent-ref. Pure policies; LLM calls go through a budgeted client supplied by the session (frrd).
/// r7 (DR P-02; was `trait CompanyAgent { fn manifest(&self); fn on_decisions(&mut self, …) }`, one mutable object
/// for every role, so state written while answering Commercial could steer Yard). The qualified and authorized unit:
/// one digest for the whole agent (§28.7). It is immutable and is never invoked on a DP directly.
pub trait CompanyArtifact {
    fn manifest(&self) -> &ArtifactManifest;
    /// One instance per authorized principal: a desk instance, the coordinator or the auditor (§30.8).
    fn instantiate(&self, binding: &RoleBinding) -> Result<Box<dyn RoleInstance>, Refusal>;
}
/// r7 (DR P-02). One role's execution context. Its mutable state, caches, model conversation, serialization
/// namespace, budget and tool channel belong to its binding alone. Nothing mutable is shared with another instance;
/// the only cross-role path is a delivered `org.memo` on a registered route.
pub trait RoleInstance {
    fn binding(&self) -> &RoleBinding;
    /// Every item belongs to this binding's principal and epoch; a mixed batch is refused before the call (RC-320).
    fn on_decisions(&mut self, batch: &[ScopedDecision<'_>], cx: &mut AgentCx) -> Vec<Answer>;
    fn snapshot(&self) -> RoleSnapshot;     // restorable only into the same binding (RC-320 otherwise)
}
pub struct RoleBinding {
    pub episode: EpisodeId,                 // the actor-visible episode handle, never the evaluator's WorldAddress
    pub company: CompanyId, pub role: RoleId,
    pub principal: PrincipalId, pub owner_epoch: u64,              // §27.6 rule 6; a new epoch is a new instance
    pub namespace: Digest,                  // serialization, state and cache namespace: H(artifact, episode, company,
                                            // role, principal, epoch)
    pub conversation: Option<ConversationId>, // the instance's own model conversation; never reused by another binding
    pub tool_channel: ToolChannelId,        // this role's verbs only (§30.8 tool policy)
    pub allotment: LlmBudget, pub lane: ProviderLaneId,
}
pub struct RoleSnapshot { pub namespace: Digest, pub state: Vec<u8>, pub digest: Digest }
// round 3: on_decisions was (batch: &[DecisionPoint], view: &ActorView, …), one view for the whole batch.
/// The session builds each item from the DP's authorized principal, owner epoch and belief revision (§27.8).
/// Items may share immutable backing storage; scope, projection and cache identity follow each recipient's cut.
pub struct ScopedDecision<'a> {
    pub dp: &'a DecisionPoint,
    pub view: &'a ActorView,                                       // this DP's recipient cut, never a union
}
pub trait DeskPolicy {                                             // typed OR policy (L1)
    fn answer(&mut self, dp: &DecisionPoint, view: &ActorView, plan: &PlanArtifactRef) -> (Answer, Confidence);
}
pub struct Confidence { pub value: Ratio, pub sources: SmallVec<[ConfidenceSource; 4]> }
pub enum ConfidenceSource { SolverGap(Ratio), BeliefSpread(Ratio), PlanDeviation(Ratio),
                            OutsideEnvelope(PredicateId), CrossDeskConflict(DeskId), FlipMargin(Money) }
pub struct Thresholds { pub per_desk: BTreeMap<DeskKindId, Ratio> }   // part of the artifact digest
pub enum Escalation { LocalResolve { budget: ComputeLedger }, Coordinator { card: DecisionCardRef }, HumanDraft }
pub struct LlmBudget { pub tokens: u64, pub usd_minor: i128, pub cpu_s: u64, pub wall_s: u64 } // one role's monthly allotment, or
                                                   // the company total; calls reserve against the role's delivered allotment
                                                   // and settle by attempt identity in the admission period (§30.7; r5)
pub struct CallRecord { pub lane: ProviderLaneId, pub model: ModelRef, pub prompt_template: Digest,
                        pub input: Digest, pub output: Digest, pub tokens_in: u64, pub tokens_out: u64, pub usd_minor: i128 }
pub struct OrgMemo { pub from: RoleId, pub to: RoleId, pub route: MemoRouteId /* round 3: registered route, §30.8 */,
                     pub at: Tick, pub body: MemoBody /* typed */, pub digest: Digest }
pub struct AuditRecord { pub dp: DpKey, pub brief: Digest, pub policy: PolicyId, pub confidence: Confidence,
                         pub exception: Option<ExceptionId>, pub calls: Vec<CallRecord>,
                         pub answer: Answer, pub outcome: Option<AnswerOutcome> }
/// The model-authored policy interface (round 2; §30.5). Data only: no code, no connector operation.
pub struct PolicyPatch {
    pub parent: ArtifactDigest,             // the policy being patched; a wrong parent is refused
    pub kind: PolicyKindId, pub interpreter: Digest, // a registered policy kind and interpreter version from the manifest
    pub changes: Vec<ParamChange>,          // each inside the kind's declared bounds
    pub scope: PatchScope,                  // desk kinds and the compatible plan profile
}
pub struct ParamChange { pub param: ParamId, pub value: ParamValue /* typed, bounded by the kind's schema */ }
pub struct PatchScope { pub desks: Vec<DeskKindId>, pub plan_profile: Digest }
// r5 (CO4-I6-3): the session context, memo payloads and parameter values, as definitions.
pub struct AgentCx { pub role: RoleId, pub allotment: LlmBudget, pub tool_policy: Digest, pub lane: ProviderLaneId }
                                           // supplied by the session; the budgeted model client handle stays session-private
pub enum MemoBody {                        // registry-typed payload of a registered route (§30.8)
    Typed { schema: SchemaId, bytes: Vec<u8>, cites: Vec<ClaimRef> },
    BudgetTransfer { amount: LlmBudget },  // r5: the coordinator's reallocation of unspent, unreserved allotment (§30.7)
}
pub enum ParamValue { Int(i64), Exact(Rational), Amount(Money), Flag(bool), Choice(u16) }  // exact typed values
```

**Types the §30 sketch names (DESIGN; round 2).** `DecisionPoint`, `ActorView`, `DpKey`, `AnswerOutcome`, `PredicateId`, `DeskKindId` and `Answer` are §27.8's. `ArtifactManifest`, `ComputeLedger`, `ModelRef` and `ProviderLaneId` are §28.7's. `PlanArtifactRef` points to §16's `PlanArtifact`; `DecisionCardRef` to §24's `DecisionCard`; `Money` and `Tick` are §32's. Owned here and defined above: `AgentCx`, `MemoBody` and `ParamValue` (r5), `ScopedDecision` (one DP with its recipient's own view; round 3), and `CompanyArtifact`, `RoleInstance`, `RoleBinding` and `RoleSnapshot` (r7, DR P-02; `CompanyArtifact` replaces `CompanyAgent`). `Refusal` is §31.12's; `EpisodeId`, `ConversationId` and `ToolChannelId` are opaque ids owned here. `DeskId` is §27.8's desk-instance enum. Owned here as opaque ids: `RoleId` (an organization role), `PolicyId` (the digest of one L1 policy inside the manifest), `ExceptionId` (a typed id in the exception log), `MemoRouteId` (a registered `org.memo` route: sending role, receiving role, payload schema, allowed fields and source Claims, delivery boundary; round 3), and `PolicyKindId` and `ParamId` (registry ids).

### 30.11 Baselines and the sealed disruption battery

**DESIGN.** All arms run paired on identical cluster addresses of fresh sealed clusters of `TASK-DISRUPT` and `TASK-SHORTLINE-E2E`, under registered per-arm ceilings. Recording compute is not the same as matching it: matched-budget EV is reported separately from realized resource use and from a value–cost frontier (§28.8). Model inputs and thresholds are frozen before each held-out evaluation. M2 uses an engineering holdout; confirmation receipts need the §28.8 lane at M3.

**M2 exact-oracle arm (DESIGN; r6, R6 review E item 5; BD-0197 → BD-0198).** Full Dispatcher can pick a band price or plan change outside every mini leaf, so GATE-AGENT-2 runs it under a registered mini profile, digest recorded: Commercial, Car and Crew choose only from D4 §14.4's menus and every other DP kind runs its default, as for F-02 and BD-0170's oracle. The three arms run on a fresh engineering roster of `gen:shortline-mini/v1` addresses committed before intake, and each replay must match an enumerated leaf. It is an M2 engineering result about the profile; the architecture is GATE-AGENT-1's.

| Arm | Description |
|---|---|
| Default baseline (F-02, defined in §28.6) | That foil, run here at matched budget |
| Plan-only | Monthly plan plus `DH-*` local recovery; no exceptions |
| Reactive | Per-DP OR re-optimization with no monthly plan |
| Naive per-event LLM | One model call per DP, τ ≈ 2,000 tokens |
| **Plan + exceptions** | Dispatcher |
| Plan + OR exceptions (new ablation) | The same plan, typed policies, triggers and exception-eligibility budget, with an OR-only coordinator. It estimates the increment that model calls add, so a win over the naive LLM arm can be attributed to the architecture or to the model |
| Oracle ceiling (F-03, defined in §28.6) | That foil, used here only where computable (`gen:shortline-mini/v1`) |

**Disruption families (sealed parameters by §14):** washout, bridge outage, winter (slow orders and failure rates), crew shortage, locomotive failure wave, interchange embargo by the partner, and demand surge. Border delays are added once multi-country worlds exist. The `hard` battery of adversarial disruptions is discovery data only (§28.9).

### 30.12 What "massive efficiency gains" means operationally

**DESIGN.** "Efficiency" is measured as value created per unit of decision cost, with every requirement met. It is never a KPI moved for its own sake (ARH-18). The owner's phrase (E002) becomes a ladder of claims, each with its own evidence.

| Claim | Measurement | TARGET (fixed before the first campaign) | Gate | When |
|---|---|---|---|---|
| Dispatcher beats the matched-budget default on a short line | Paired `EV_10y` with every requirement satisfied; qualified receipt | `Promoted` at α_i on sealed synthetic-topology clusters | GATE-ARENA-1 + campaign | M3 |
| It approaches the optimum where the optimum is known | Gap closure on `gen:shortline-mini/v1` | ≥ 0.5 | GATE-AGENT-2 | M2 |
| It is cheap to run | Tokens and API USD per eligible offered carload against the naive per-event LLM, with accepted and delivered carloads reported beside them (round 3; was "per carload") | ≤ 0.15× for each measured cost (the USD ratio is a new TARGET, round 3), at no worse paired EV within the registered margin | GATE-AGENT-1 | M2 |
| It is robust to disruption | EV on the disruption battery against plan-only and reactive | Better than both, with requirements met | GATE-AGENT-1 | M2 |
| It scales to a regional railroad | As row 1 on `TASK-REGIONAL-E2E` | `Promoted` | campaign | M4 |
| It lightens management load (sandbox R3) | Human minutes per 1,000 carloads to review drafts, against per-effect review of the default's outputs | Reported; no TARGET until a partner measures review time (A-AUTH-1) | — | M5 |

**Mechanisms, reported as paired deltas with intervals and never optimized directly:**
- car-cycle days (K-CYC, §23) and terminal dwell;
- train starts per carload and crew starts per carload;
- locomotive utilization and fuel per gross ton-mile;
- delivered commitments (K-OTD) and empty miles per loaded mile.

**Where the gains are expected (HYPOTHESIS; secondary-source arithmetic).** Car-cycle compression is a large lever. DR:188 shows that 100 cars on a 12-day cycle become 83.3 cars on a 10-day cycle for the same throughput, freeing 16.7% of the fleet (illustrative arithmetic, GB-AGENT-3). The deep research also argues that "how many scheduled connections did the car make" matters more than train speed (DR:112, E064). Dispatcher's plan cycle and yard and car policies aim at connections first.

**Claim wording.** "Dispatcher `a:…` beats heuristic `DH-…@v` by $X (80% interval) per short-line-year on sealed family `gen:shortline/v1`; reality: no-claim." Never "AI runs railroads better than railroads" (AN-004; MOR_CASE loss #1).

### 30.13 Interfaces

| Direction | Counterpart | What crosses |
|---|---|---|
| in | §27 Roundhouse I | DPs, briefs, actor views, belief forks |
| in | §16 Trip Plan | Solvers and the `PlanArtifact` type; the independent plan checker |
| in | §17, §18, §20, §22, §25 | Desk engines; C3 marginal cost; demand cards; the AFE program |
| in | §24 Train Order | Decision cards, VOI, flip margins |
| out | §28 Roundhouse II | The artifact manifest; traces; compute ledgers |
| out | §29 Interlocking | Drafts in real modes |
| out | §31 Cab | Sessions, `org.*` verbs, the audit trail through `eval.ledger` |

### 30.14 Discriminating experiment

**The washout fixture: T-GYM-4 (was B3 T-004) revived (about 6 days).** One sealed short-line world with a washout on day 14, hand-traced, whose planted feasible recovery requires a cross-desk change. Run plan-only, reactive, Plan + OR exceptions and plan plus exceptions, paired. The quiet (no-disruption) control is one where all arms can select the same known-answer action and no exception should fire. Requiring all arms to tie on an undisturbed railroad was dropped, because plan-only can legitimately do better there through coordination.
- **Architecture (GATE-AGENT-1 disposition (a); r5, review E item 7).** The hand-traced washout verifies the recovery mechanics; the paired battery decides the comparison. Before intake, freeze the roster, the matched resource ceilings common to all arms, the reporting currency per simulated year, the minimum support and the uncertainty procedure. Plan plus exceptions passes when it meets requirements and the lower bounds of candidate-minus-plan-only and candidate-minus-reactive EV both exceed zero. The realized cost differences against reactive are reported per metric, with whether each is no higher; they do not decide (a), because a zero-token reactive arm would otherwise forbid any model call that pays for itself within the common ceilings (was "at decision cost no higher than reactive", which contradicted GATE-AGENT-1). The naive-LLM comparison carries the cost target (c).
- **Cost and outcomes.** Paired requirement verdicts, EV, raw costs and the within-world disruption effect are reported beside each arm's quiet value, in the registered reporting currency per simulated year. For (c), the lower bound on candidate-minus-naive EV is tested against the registered negative no-worse margin on the same support.
- **It is wrong** if, on fresh adjudication worlds after the one allowed discovery revision, a qualifying reactive arm clears the frozen rejection margin, or a qualifying plan-only arm dominates (the upper bound for candidate-minus-plan-only lies below zero under the same ceilings). The margin is in currency per simulated year: B3's 10% TARGET is 10% of a positive scale fixed from discovery and recorded in the study, and reactive clears it only if the upper bound for candidate-minus-reactive lies strictly below its negative, so a zero or negative reference EV leaves it defined. Either result means the plan adds rigidity rather than coordination (KILL-AGENT-PLANEX). Incomplete support, or intervals that settle neither direction, is `Inconclusive`, not a loss. Fixtures: a zero-token reactive arm still yields an architecture comparison, and a negative-EV reactive study uses the same signed currency margin as an otherwise identical positive-EV study (BD-0197, BD-0198).
- **Potency:** disabling the planted recovery must produce a missed commitment or a known loss of cash. Any unrelated drift in the quiet arms is recorded separately from the planted disruption effect.

### 30.15 Assumptions

| ID | Assumption | Status | What breaks if false | Test |
|---|---|---|---|---|
| A-AGENT-1 (was B3 A-002) | About 2,000 tokens per DP for a naive agent | HYPOTHESIS (illustrative) | The size of the plan-plus-exceptions saving | Measured in the naive arm |
| A-AGENT-2 | After plan aggregation, exceptions are about 3% of DPs on short lines and about 0.5% on Class I corridors | HYPOTHESIS | Plan-plus-exceptions cost approaches naive cost | T-GYM-1 exception counts; GATE-AGENT-1 |
| A-AGENT-3 | OR policy confidence signals are calibrated: low confidence predicts regret | HYPOTHESIS | Exceptions fire on the wrong DPs | Reliability curve of confidence against realized regret on discovery worlds |
| A-AGENT-4 | Models add value on plan revision, commercial negotiation and officer desks, even if not on operational desks | HYPOTHESIS | The LLM lanes have no job | KILL-AGENT-LLMOPS |

### 30.16 Galaxy-brain cards

**GB-AGENT-1 · Plan plus exceptions reduces model calls per decision** (new; HYPOTHESIS; illustrative; was "scales sublinearly in model cost"):
- **Equation.** `tokens = N_plan·τ_plan + e·N_DP·τ_exc + N_off·τ_off` against `N_DP·τ`. The ratio tends to `τ/(e·τ_exc)` as N_DP grows. At a fixed positive e and τ_exc, the token count is still linear in N_DP, with a smaller coefficient; it is sublinear only if e itself falls with scale.
- **Substituted.** With τ = 2,000 and τ_exc = 6,000, the ratio is 2,000/(0.03 × 6,000) ≈ 11 on short lines and 2,000/(0.005 × 6,000) ≈ 67 on corridors. §30.7 gives 7.6× and 66× once plan and officer costs are included.
- **Intuition.** Routine decisions grow with traffic, and surprises grow more slowly. A system that spends judgment only on surprises gets cheaper per carload as the railroad gets bigger.
- **Assumptions.** A-AGENT-2, A-AGENT-3.
- **Falsifier.** The exception rate grows proportionally with DP count on corridor worlds (T-GYM-1), so e is constant and large. Exception count and tokens per exception are measured against DP count. Sublinear growth is claimed only over measured support showing the exception term grows sublinearly; otherwise the measured coefficient and the budget limit are reported.

**GB-AGENT-2 · The model writes the policy; OR executes it** (new; B3 H-003 lane; illustrative):
- **Equation.** Cost per year = `C_write · revisions + C_exec · N_DP`, with `C_exec` in CPU-microseconds instead of tokens.
- **Substituted.** 12 discovery-lane revisions at 200,000 tokens each cost 2.4×10⁶ authoring tokens (illustrative; round 0 called them "monthly revisions of a dispatch rule-set"). Executing a frozen policy on 10⁵ DPs per day costs CPU only, against 7.3×10¹⁰ tokens per simulated year for the per-DP-call arm. Report the authoring cost and its declared reuse horizon beside execution cost, and count any admitted online planning calls separately.
- **Interface.** Revisions are typed `PolicyPatch`es over registered policies (§30.5, §30.10), checked and interpreted by the existing typed policy and qualified as artifact digests.
- **Intuition.** On high-rate desks the qualified artifact is the frozen, executable policy, a registered policy plus its admitted patches, identified by its digest. The model is its author, and its quality is scored like any other policy. The frozen policy executes across many DPs while the model spends its budget finding and testing revisions, and the active operating plan may change within the policy's admitted contract through §30.4.
- **Assumptions.** Rule-sets (registered policy kinds with their patchable parameters) are expressive enough for the desk; the plan design envelope catches cases they were not written for.
- **Falsifier.** On TASK-DISPATCH-ST, written rule-sets (authored patches) lose to `RollingMip` by more than paired noise (§28.6) at equal CPU on the same held-out decisions, so authorship adds nothing.

**GB-AGENT-3 · Connections, not speed** (new; DR:188 and DR:112 arithmetic; illustrative):
- **Equation.** Fleet needed = throughput × cycle days. A cycle cut from c₁ to c₂ frees `1 − c₂/c₁` of the fleet.
- **Substituted.** 12 → 10 days frees 16.7%. At $1,000 per car-month carrying cost, 100 cars free about $200,000 per year before any new revenue (DR:188).
- **Intuition.** Most of a car's cycle is dwell and missed connections, not running time (E064). A plan that makes connections compresses the cycle more than faster trains do.
- **Assumptions.** Shortline-1's sealed dwell and connection cards resemble the deep research's description (Estimated at best).
- **Falsifier.** On sealed worlds, Dispatcher's EV gain is uncorrelated with its K-CYC change, so the lever is elsewhere.

### 30.17 Proof obligations, gates and kill criteria

| PO | Statement | Verification |
|---|---|---|
| PO-AGENT-1 | Every billable attempt is reserved against its role's delivered allotment and accounted for within the company budget, and logged with lane, model, template hash, tokens and USD; no admitted call can exceed a ceiling the lane can enforce; exhaustion falls back to OR or the default with `budget_exhausted` (r5; was "against both the desk and the company budget") | Concurrent reservation and reallocation property tests; a request burst; billed timeout and retry fixtures, including a late receipt across month-end that settles its original attempt and period while the retry is charged separately; observed provider limits; trace audit; a Twin-A/Twin-B pair (CF-02) where private Commercial usage near exhaustion cannot change Yard's fallback or its `org.budget` view until a registered transfer is delivered |
| PO-AGENT-2 | The artifact digest covers the loaded role and desk policy entries (`policy_root`: builds, checkpoints and fallbacks; r5), model ref, scaffold, prompt templates, tool policy, sampling, policy registry versions, executable OR configs, allowed plan-parameter ranges, thresholds and frozen memory. A change to any of them changes the digest. Only manifest-admitted policy interpreters and episode plan inputs reach L1 (round 2) | Mutation test per field; a valid in-envelope plan change (digest unchanged); a wrong-parent patch, an out-of-envelope value and a substituted interpreter, checkpoint or fallback under the old qualification receipt, each refused (the last two at launch and at session admission, r5) |
| PO-AGENT-3 | No artifact-memory write occurs during a qualification campaign | Write-barrier test; campaign audit |
| PO-AGENT-4 | Each batched decision, exception predicate and delivered escalation uses only the recipient's own cut and its authorized memo inputs (round 3; was "Every exception predicate reads the actor view only"). Each runs in its principal's own `RoleInstance`, whose mutable state, caches, conversation, serialization namespace, budget and tool channel no other role reads; the only cross-role path is a delivered `org.memo` (r7, DR P-02) | Inherits PO-GYM-3 and PO-GYM-14; Twin-A/Twin-B on Dispatcher. **Role-scope fixture (round 3):** one company artifact answers Yard and Commercial DPs together. Changing a Commercial-only binding input must leave Yard's briefs, decisions and exception timing identical until a registered constraint arrives. Plants that use a union view, or that carry the private input in an unregistered memo, must fail. A permitted constraint still reaches Yard on schedule and can change its plan. **Execution-state cases (r7, DR P-02).** The same perturbation runs under each of these, and every planted leak must fail:<br>- a mixed-principal batch (refused with RC-320 before any call);<br>- sequential calls, Commercial then Yard, through a planted artifact that keeps a Commercial bit in `self`;<br>- a reused model conversation;<br>- a solver or retrieval cache warmed by Commercial;<br>- a snapshot serialized under Commercial and restored under Yard (RC-320);<br>- an ownership transfer between the two answers;<br>- the coordinator and the auditor reading their own instances only.<br>The per-instance control passes all of them |
| PO-AGENT-5 | Every escalation and each constituent DP's disposition are in the audit trail with trigger, confidence and recovery case (r4). A checked cutover activates exactly one current plan version against its parent and its verified transition commitments (§30.4) | Trace completeness check over 10³ episodes; a coupled yard, crew and power cutover mutation. **Washout case (r4; WP-38):** a valid joint package recovers the hand-traced commitment; expiring the required Crew DP or withdrawing its lease after staging gives zero partial activation, one disposition per DP and continued processing of an unrelated open DP; a planted coordinator commit under another desk's ownership is refused |
| PO-AGENT-6 | Imported text never reaches a verb as an instruction; each role's tool policy limits it to its own desk's verbs | Injection fixtures in RFQ and contract text; verb-scope fuzzing |

| Gate | Claim | Threshold (TARGET) | When |
|---|---|---|---|
| GATE-AGENT-1 (new, B8 §4.2) | Plan plus exceptions earns its place | On the sealed disruption battery, three separate dispositions: (a) architecture: the matched-ceiling paired EV test and adverse margins of §30.14, with requirements met (r5); (b) model increment: the measured paired gain over Plan + OR exceptions; (c) cost: tokens and API USD **each** ≤ 0.15× the naive per-event arm per eligible offered carload, with requirements met and the paired EV no-worse test of §30.14 (round 3; was "tokens ≤ 0.15× … at no worse EV").<br>**Denominator:** eligibility and the offered workload are fixed from the pre-policy sealed demand stream, normalized within the registered horizon and paired on the same support; scripted demand reactions stay in EV and service outcomes.<br>**Included costs:** charged retries, and the applicable authoring and online costs under the registered reuse horizon.<br>**Reported:** accepted and delivered carloads, raw costs and the paired EV margin.<br>**Unavailable:** zero eligible workload, a zero comparator cost for a ratio, or an unaccounted ledger dimension gives an explicit unavailable cost disposition, and the other results are still reported.<br>**Potency:** planted selective traffic shedding (a low-token arm that serves half the carloads) and a cheaper-token but higher-USD arm must each fail (c).<br>After any tuning, the gate is repeated only on a fresh engineering holdout | M2 |
| GATE-AGENT-2 (new) | Near-optimal where the optimum is known | Gap closure on §30.11's committed mini roster as one ratio of paired sums, `Σ(V_Dispatcher − V_F02) / Σ(V_F03 − V_F02)` over every address (r6), where §28.4's gap-closure conditions hold: leaf-matched arms, an independently established F-03 at every address, and a denominator above its declared numerical uncertainty. The oracle's denominator rests on §27.10's exactness-of-branch-reuse rule (r4). **Pass:** ≥ 0.5. **Fail:** a supported ratio below 0.5; Agent lane revised. **Inconclusive:** a missing, unresolved or unmatched address, or an unsupported denominator; every address's paired deltas or bounds are reported. The receipt names the mini profile | M2 |
| GATE-AGENT-3 (new) | Decision-cost accounting is complete | Every arm has a complete compute ledger (PO-ARENA-8); USD derivation recorded per lane. **Pass:** Cost comparisons admitted. **Fail:** No matched-budget claim | M2 |

| ✖ Kill | Trigger | Fallback, named in advance |
|---|---|---|
| KILL-AGENT-PLANEX (new) | GATE-AGENT-1's architecture disposition (a) fails: the comparison shows a qualifying baseline dominates plan plus exceptions after one discovery-only threshold revision and a fresh holdout. A cost failure (c), unadmitted provider use, or inconclusive data gets its own disposition and does not trigger this kill | The reference becomes the evidenced winning baseline with the registered coordinator (an LLM coordinator where justified); plan plus exceptions becomes a research lane; cost and gain claims are rewritten and scoped to their own evidence |
| KILL-AGENT-LLMOPS (was B3 KILL-LLM-OPS) | At M3, LLM-backed agents fail to beat F-02 on any operational desk within budget | LLM lanes narrow to commercial, document and plan-authoring desks (E067 ranks 2, 3, 7); operational desks go to OR and RL; no claims about LLM operators |

### 30.18 OPEN items

| ID | Item | Owner | Decision rule | Default |
|---|---|---|---|---|
| OPEN-AGENT-1 | Which provider lanes Dispatcher's LLM roles use | Owner | Follows OD-01 | Lanes per `licence_positions.toml`; results segregated |
| OPEN-AGENT-2 | How θ_d is tuned: per desk, or jointly under one company exception budget | Dispatcher | Joint tuning if it improves discovery-world EV by more than paired noise | Per desk |
| OPEN-AGENT-3 | Whether the auditor role may page a human in real modes | Owner + partner | Allowed only as EC-0 advice | Not in real modes |

---

## 31. Cab: surfaces and agent ergonomics (`frr-verbs`, `frr-cli` `frr`, `frr-daemon` `frrd`, `frr-mcp`, `frr-tui`, `frr-py`)

### 31.1 Doctrine

- **One verb registry generates every surface.** No surface has a verb, schema or refusal that the registry lacks (mining §30.2). **DESIGN**
- **Robot first.** Every verb has a machine envelope with stable schema ids. The human rendering is a view of the same data. **DESIGN**
- **Errors teach.** Every refusal names its rule and carries ranked repairs, and every envelope says what to run next. **DESIGN**
- **Retries are safe.** Every state-changing verb is idempotent by key, and every commit is checked against the belief revision it was computed on (IW I-04). **DESIGN**
- **No surface adds authority.** Authority is a matrix cell (§29). Surfaces render it; they cannot change it. **DESIGN**

### 31.2 Verdicts

| Item | Source | Final state | Consequence |
|---|---|---|---|
| One registry, many projections | B3 §9.11 | **CP** | §31.3 |
| `frr-mcp` as a separate binary | B3 §9.11; E041; B7 §10 (`fastmcp_rust/Cargo.toml:18,44`) | **CP** (B8 §1.3, §5) | §31.4; separate until GATE-SUITE-ONEASUP (§34) opens |
| One registry implies one daemon | B3 | **amended** (DR-3) | `frr-release` is its own binary (§29.9) |
| Refusal IDs from one registry | CF-07 | **adopted** (B8 §2) | §31.7 |
| Envelope flags | B3 PO-TWR-01; mining INV-002 | **CP** | Four flags hard-wired false; `execution_authorized` computed only from a verified release (§29.5) |

### 31.3 The verb registry

**DESIGN.** `registries/verbs.toml` declares each verb's:
- name, cluster and kind (`read`, `run`, `prepare`, `admin`);
- capabilities, walls, supported modes and the matrix rows it touches;
- input and output schema ids;
- refusals and exit codes;
- idempotency rule;
- budgets: a `--max-tokens` default and ceiling for every verb whose output can grow, including `desk.pending`, `run.until` and every `*.list` (r4);
- paging: whether the verb pages, its cursor kind (a §31.8 page `Cursor`, or §27's `ReportCursor` for delivery streams such as `observe.reports --since`), and its `--limit` default and maximum (TARGET 50 and 500) (r4);
- examples.

Clusters hold at most 7 verbs (mining §30.3). **Names (r4).** A registry name is `cluster.verb`. The CLI renders it as `frr cluster verb`, and MCP as the tool `cluster_verb` (dots and hyphens become underscores, because many tool-calling APIs reject dots); the registry generator refuses a collision in either rendering. `admin` verbs carry a registry mark, never reach MCP, and are flagged in `frr verbs`.

| Cluster | Verbs | Surfaces |
|---|---|---|
| `world` | `world.new`, `world.list`, `world.show`, `world.snapshot`, `world.restore`, `world.close` | all |
| `desk` | `desk.list`, `desk.subscribe`, `desk.pending`, `desk.show`, `desk.watch` | all |
| `decide` | `decide.propose`, `decide.commit`, `decide.preview`, `decide.defer`, `decide.explain` | all |
| `observe` | `observe.query`, `observe.reports --since <cursor>`, `observe.kpi`, `observe.books` | all |
| `run` | `run.step`, `run.until`, `run.batch`, `run.status`, `run.cancel` (long calls return scoped job handles; cancel is request → drain → finalize) | all, where authorized |
| `eval` | `eval.scorecard`, `eval.detect`, `eval.audit-task`, `eval.compare`, `eval.qualify`, `eval.ledger`, `eval.preanalyze` | all. The registry declares, for each verb and job, whether it serves the actor, discovery or evaluator projection, and its disclosure rule (§27.6 rule 7; round 3). `eval.qualify` needs `qual:admin` to open a campaign |
| `org` | `org.memo`, `org.budget`, `org.trace` | all |
| `op` (r4) | `op.status --key <k> \| --request-ref <r>`: the durable disposition of one earlier request, across sessions and `frrd` restarts (§31.9) | all |
| `claim` (r5; R3 fresh-eyes Cab #11) | `claim.get <ref>`: resolves a `ClaimRef` from a refusal's `refs`, a repair's `est_effect` or an envelope's `data` to its serialized Claim under the caller's current-use check (§8.2), or a scoped refusal | all |
| `effect` (real modes) | `effect.prepare`, `effect.status`, `effect.list` | `frr`, `frrd`, MCP. Drafts only |
| `release` | `release.approve`, `release.reject`, `release.list`, `authority.mint`, `delegation.grant`, `delegation.revoke`, `delegation.kill` | **`frr-release` only**: interactive, strongly authenticated, never through MCP or `frrd`. `frr` knows these names only to refuse them with RC-312 (r4) |
| Owner-proposed (r4; names assigned here; schemas, kind and projection come from the owner's registry row) | `card.build`, `card.voi`, `card.retro` (§24); `econ.cost`, `econ.quote`, `econ.reconcile`, `econ.prospect` (proposed as `frr prospect`) and `demand.fit` (§22); `ledger.project`, `ledger.certify` and `kpi.price-list` (§23); `regime.show`, `regime.audit`, `regime.branch` (§26). The kind and projection of each are in its owner's registry row: D7 §22.11, §23.12, §24.9 and §26.10 (r5, CO4-I4-2 (d)) | As each owner's row declares |
| meta | bare `frr` (triage), `frr verbs [--cluster <c>]` (r4; also `frr --help`), `frr next`, `frr retry <request_ref>` (r4), `frr doctor`, `frr doctor plan`, `frr doctor apply <digest>` (r5; were `frr repair plan` and `frr repair apply`, renamed so that "repair" names only a proposal repair, R3 fresh-eyes Cab #8), `frr robot-docs`, `frr robot schema <id>` | `frr` |

**Meta verbs (r4).** `frr verbs` lists every registry verb with its cluster, kind, surfaces, projection and admin mark, and `--cluster` narrows it. `frr next` is read-only: it prints the current session's typed `next_actions`, recomputed on the current authorized state, with no mutation. `frr retry <request_ref>` is the CLI rendering of `ExactRetry`: it resends the journalled request bytes unchanged (§31.9).

**The `effect.*` contract (DESIGN; round 3).** There is one journaling point per real-mode draft, and it is `decide.commit`.
- **`effect.prepare --proposal <digest> --key <k>`** (kind `prepare`, idempotent by key) builds the `EffectDraft` for an accepted proposal whose operation has a real-mode class above EC-0. It derives the slot and operation row, runs `PolicyMatrix::decide`, computes ℓ from the class's exposure model (§29.7), attaches the decision card (§30.9), the `ReviewBundle` and the proposal's `ActorCheckRecord`, and sets the expiry. It binds the authorized route from the session and the operation registry, or `RecommendationOnly` when no connector is enabled (§29.9; r4). It returns the draft digest and the matrix decision, and leaves the DP and the outbox untouched. Its refusals are RC-307 (rendered as advice), RC-308, RC-311, RC-312, RC-602, RC-608 and RC-609, plus any 4xx code the proposal already carries.
- **`decide.commit`** in a real mode takes the prepared draft digest or a proposal digest. For a proposal digest, the admitted job runs the same preparation **before** the writer transaction (r4; was inside the commit), so the writer has a bounded job. The writer rechecks current authorization, actor revision, owner epoch, deadline and the pinned route head, then consumes the DP and journals its one disposition in one durable commit. Only a connector-bound draft enters the `DraftOutboxRegion` for `draft.submit` (§29.9). A concurrent report, expiry or route change between preparation and writer admission leaves zero outbox entries from the refused attempt.
- **`effect.status`** and **`effect.list`** read a draft's state (`Recommended`, `Prepared`, `Submitted`, `Approved`, `Rejected`, `Expired`, `Released`, `Indeterminate`) through the actor projection. `Recommended` (r4) is a committed `RecommendationOnly` draft, served from `frrd`'s own journal because it never reaches `frr-release`; the other states come from frr-release's verified `status` replies. They never carry authority.

### 31.4 Process topology

| Binary | Crate | asupersync | Role |
|---|---|---|---|
| `frr` | `frr-cli` | 0.7.0 | Robot-first CLI. It talks to `frrd` when present; without it, it runs read-only against projections and says so (mining §30.3) |
| `frrd` | `frr-daemon` | 0.7.0 | Sessions, actor world stores, leases, gym serving and sweeps. It proxies scoped evaluation requests and receipts to a **separate qualification service profile** with its own process, identity and sealed store, so sealed custody never sits behind an actor surface (§35.2). Spork supervision per §33: `one_for_one` for sessions, `rest_for_one` for a store and its projections; sweeps behind bounded admission (C-B2-04) |
| `frr-mcp` | `frr-mcp` | **=0.6.2 through fastmcp_rust 0.14.0** | MCP tools generated from the registry. It speaks the envelope protocol to `frrd` over a local socket, so the 0.6.2 pin never enters `frrd`'s graph (E041). No `release` or `admin` verbs |
| `frr-tui` | `frr-tui` | optional 0.7.0 | frankentui 0.11.1 dispatcher console (§31.10) |
| `frr-gymnasium` (Python) | generated by `frr-py` | none | The Gymnasium annex over the local socket (§27.12) |
| `frr-release` | `frr-release` | 0.7.0 | The separate real-effect domain (§29.9) |

**DESIGN.** The `frrd` socket protocol is NDJSON envelopes (§31.5) over a Unix domain socket, with one request id per line and job handles for long calls (OPEN-CAB-1 covers remote farms).

**Socket authentication (DESIGN; round 3; was "socket authenticated").** Every client, including the CLI, `frr-mcp`, `frr-tui` and the Python annex, passes two checks:
1. **Peer identity.** The single-operator development socket keeps a per-user runtime directory with mode 0700, a socket with mode 0600 and the daemon-owner uid check. Deployed profiles register the allowed peer identities and socket access for each service boundary (r4). On accept, `frrd` reads the peer's credentials from the kernel before parsing any envelope: `getpeereid` on macOS and the BSDs, and `SO_PEERCRED` on Linux, and closes a connection from an unregistered peer. Mutually untrusted clients and privileged stores, including local qualification and partner custody, need an independently tested OS isolation boundary, such as distinct service identities with scoped sockets and stores, recorded in the deployment's identity and custody manifest. Same-uid development claims cover one trusted local operator only. **FACT (man pages, read 2026-11-28):** FreeBSD's getpeereid(3) "returns the effective user and group IDs of the peer connected to a Unix-domain socket" (https://man.freebsd.org/cgi/man.cgi?query=getpeereid). Linux unix(7) says `SO_PEERCRED` "returns the credentials of the peer process" in a `ucred` struct of pid, uid and gid (https://man7.org/linux/man-pages/man7/unix.7.html).
2. **Session capability (r4; was "a principal that frrd's registry lets that uid assume", so uid equality selected the principal).** The trusted launcher provisions a short-lived, single-use bootstrap grant bound to the allowed peer identity, principal, compartment, profile and capability set, and passes it through a protected launch channel: an inherited file descriptor named by `FRR_BOOTSTRAP_FD`, never argv or a plain environment value. After the peer check, the client's first envelope is the handshake `frr.session.hello/1`, an envelope-protocol message, not a registry verb. It consumes the grant, may narrow its requested fields, and names the protocol versions the client speaks. `frrd` checks the grant and the principal's current entitlement in its principal registry, selects a common `v`, and returns an opaque session token bound to the principal, compartment, session and capabilities, with an expiry (TARGET 24 h). Each later envelope presents the token and is checked against its bound scope. The single-operator development profile may provision its one registered principal directly from the authenticated uid; there `frr --principal <p> --compartment <c>` (or `FRR_PRINCIPAL`, `FRR_COMPARTMENT`) performs hello itself.
   - **Refusals.** A missing or expired token is RC-313 with a renew-or-bootstrap `next_actions` intent (r5; was "repair", a word that now names only a proposal repair, §31.7), so an expired session never looks like a wall breach. A consumed grant, a foreign token, a request outside the grant's scope or a withdrawn entitlement is RC-302. No common protocol version is RC-611.
   - **Renewal.** Before expiry the client sends `frr.session.renew/1` with its current token and receives a new token for the same session while the entitlement holds. After expiry it needs a new grant (or, in the development profile, a new hello), which opens a new session; earlier requests are then resolved through `op.status` (§31.9).

A reconnect resumes the original session within token expiry and current entitlement. The session record is durable with the idempotency store (§33.3), so a resumed session survives an `frrd` restart, and exact retries then follow §31.9. Principal and compartment scope come from the provisioned grant, never from the uid, so two agents run by one user are still separated. An admitted client keeps its token, request journal and retained credentials inside its own protected scope. `frr doctor` checks the deployment's identity and custody manifest and fails if any binary's graph contains more than one asupersync package id (E041, R4 §0 item 2).

**Why one package id per binary (round 2).** Cargo treats two semver-incompatible 0.x versions of a crate (0.6.x and 0.7.x) as distinct crates and links both copies (R4 §0 item 2), so a binary that links both carries two runtimes with distinct `Cx`, `CapSet` and region types that cannot be passed between them. Three properties that this part relies on then break:
1. **One region tree.** Structured concurrency (§33) requires every task to live in one region tree, so that cancellation (request → drain → finalize, §31.8 long calls) and budgets reach every task. Work spawned on the second runtime sits outside that tree, where cancellation and budgets do not reach it.
2. **One capability audit.** The `CapSet` rows of §29.10 and `xtask check-caps` assume one `Cx` type. A second runtime's context is invisible to that audit, so a region could gain IO or TIME without appearing in it.
3. **One determinism story.** Lab replay, DPOR and the deterministic scheduler cover only the runtime they instrument.
Mining makes the same rule an acceptance criterion: "no second runtime, detached worker or ambient timer appears in the dependency closure" (mining INT-AS-001 criterion 9, mining plan L7322), with a single `Cx` (mining plan L7931, its INT-AS-001 admission row) and one package id as a CI gate (mining §27.5). This is why `frr-mcp`, which reaches asupersync =0.6.2 through fastmcp_rust 0.14.0, is a separate binary that speaks only the envelope protocol to `frrd`, and why GATE-SUITE-ONEASUP (ID-17) keeps it separate until it passes.

### 31.5 The envelope

```json
{"v":1,"event":"frr.dp.batch/1","req":"q:…","world":"w:…","mode":"sim","target":null,"sim_time":"…",
 "anchor":{"belief_rev":9812,"snapshot":"b3:…"},"reality":"no-claim","provider_lane":"lane:…",
 "data":{},"certificate":null,
 "flags":{"movement_authority_issued":false,"track_safety_signoff":false,
          "regulatory_compliance_claim":false,"real_carrier_forecast":false},
 "effect":{"execution_authorized":false,"release":null},
 "budget":{"est_tokens":1840,"estimator":"frr.tokens.utf8div4/1","truncated":false,"omitted":[]},"page":{"next_cursor":null},
 "warnings":[],"next_actions":[{"verb":"decide.preview","schema":"frr.decide.preview.req/1",
   "args":{"dp":"dp:…","alts":3},"missing":[],"pre":{"anchor":{"belief_rev":9812},"principal":"agent:…","dp":"dp:…"},
   "retry":"fresh","why":"2 DPs due in 40 sim-min","render":"frr decide preview dp:… --alts 3"}]}
```

- **The four `flags` are hard-wired false, for ever.** The envelope type has no setter for them, and a golden test runs over every schema (PO-CAB-1; mining INV-002, PO-ADIT-1). They are the railroad equivalents of mining's flags, plus `real_carrier_forecast` for MOR_CASE loss #1.
- **`effect.execution_authorized` is computed, never supplied.** Only `frr-authz` sets it, from a verified release receipt (§29.5, PO-AUTH-3). The verification runs in `frr-release`, and `frrd` copies the verified status that frr-release returns, holding no key material itself (§29.6; round 3). It is false in `sim`, for EC-0, and in every Cab envelope at every rung through R3, whoever it is addressed to (ID-20, PO-AUTH-7). A verified human release at R3 is evidenced by its signed AP-HUMAN receipt.
- **Field values.**
  - `mode` ∈ `sim | replay | shadow | recommend | delegated`; `target` ∈ `sandbox | real | null`.
  - `reality` is `no-claim` or `calibrated{scope, evidence_ref}`, scoped to estimand × support × vintage × evidence role (CF-05).
  - `anchor.belief_rev` is the recipient principal's own revision (§27.6 rule 6). `anchor.snapshot` is a scoped handle to that actor's own admissible session state or belief fork, never a sealed world-snapshot digest (§27.6 rule 7). A world closure reaches the actor only as its authorized `ActorClosure` disclosure (§27.6 rule 4).
- **`next_actions` are typed intents** (§31.9). The CLI command string is an optional rendering (`render`) of the same intent.
- **No naked decision quantities (was "no naked numbers").** Domain measurements, estimates and economic quantities in `data` carry a serialized Claim or a Claim reference (mining §30.1). Protocol scalars, such as revisions, collection counts, schema limits and cursors, have explicit wire types and range checks instead. serde is permitted in this format only.
- **Streams and defaults (r4).** stdout carries only envelopes in robot mode, or only the human rendering of the same data; stderr carries diagnostics and progress and never data. `--robot` is the default when stdout is not a terminal, and `FRR_ROBOT=0|1` overrides it. The protocol version `v` is negotiated once at `frr.session.hello/1` (§31.4). Without `frrd`, `frr` answers reads from projections, every envelope carries the typed warning `degraded.read_only`, and a mutating verb is refused with RC-612 (exit 4).
- **Budget report (r4).** `est_tokens` uses the registered estimator `frr.tokens.utf8div4/1`, ⌈UTF-8 bytes ÷ 4⌉, named in `budget.estimator`; it is an estimate, not any provider's tokenizer. Each `omitted[]` entry gives the omitted path and count and a typed `next_actions` intent that fetches it under the same anchor.

### 31.6 Exit codes

**DESIGN (the mining superset, mining L6751–6765).**

| Code | Meaning | Codes (r4) |
|---|---|---|
| 0 | OK | — |
| 2 | Usage error: a request that fails to parse against its schema, or an unknown verb; no refusal code | none |
| 3 | Domain-law, evidence, gym-protocol or qualification refusal | 1xx, 2xx; 6xx except those below; 8xx except 840 and 843 |
| 4 | Environment or degraded mode | RC-612 read-only or degraded store or daemon; RC-617 admission refused |
| 5 | Foundation I/O error | RC-613 |
| 6 | Conflict | RC-608 stale belief revision; RC-609 idempotency mismatch; RC-614 lease; RC-615 fencing; RC-616 expired page anchor |
| 7 | Safety or authorization | 3xx except RC-314; 4xx; RC-840 and RC-843 |
| 8 | Verification failure or integrity fault | 5xx (RC-525 certificate, digest or signature; RC-522…524 kernel faults) |
| **9** | **Indeterminate.** An effect may have been released. Reconcile by key (receipt-based recovery against the target's records, ID-40 case (b)); never retry blindly | RC-314 |

Exit 1 is never emitted on any path (PO-CAB-4). **One exit per code (r4; fresh-eyes Cab #4).** `registries/refusals.toml` carries a per-code exit column, and this table and the §31.7 family column are generated from it. A family's exit is a default that a code row may override only through that column. Round 3's "6xx: 3 (2 if malformed)" and "5xx: 6 (stale anchor)" are retired: a malformed request has no code (exit 2), and the stale anchor is RC-608 or RC-616.

### 31.7 Refusals, repairs and the single RC registry (CF-07)

**DESIGN.** `frr-core::refusal` (spine §8) holds the only registry, `registries/refusals.toml`. The compiled catalogue, every surface's refusal list and this table are generated from it. A CI check compares code, meaning and exit in both directions (PO-CAB-5). The families below keep the four CF-07 categories distinct: actor-visible safety checks (4xx), evidence (2xx), protocol (6xx) and private actuation outcomes (7xx).

**Family names are settled (ID-42).** These D8 family names govern and supersede ID-16's list. §31 Cab owns the table, and the other parts' codes move into it through Appendix B.6's renumbering table, which this section adopts (§40.6 findings 17 and 18). The "Codes adopted from other parts" column lists them; the codes' meanings stay with their owning sections.

| Family | Meaning | Exit | Codes defined in Part IV | Codes adopted from other parts (App. B.6) |
|---|---|---|---|---|
| 1xx | Domain law known to the actor (conservation, a physical rule in delivered data) | 3 | — | 106 unregistered datum mix (§12) · 131 infeasible initial state at load (§15), including a Mexican-regime crew already on duty when no crew-duty profile is loaded (§20.4; CO3-op-2) · 132 scenario exception citing a non-qualifying event, at load (§20) |
| 2xx | Evidence: insufficient, stale, uncalibrated for the rung, excluded source (E093) | 3 | Specific codes assigned by §11 Waybill and §21 Yard Check | 210 excluded source at registration (§11; carries a typed basis, below) · **220** cross-vintage comparison without an admitted `VersionBridge` covering it; raised by Waybill's query layer (§11.4; r7, DR EX-01) · **221** grade requested on an unsupported `RailProfile` interval (bridge, tunnel, unknown structure, failed alignment, unknown datum); raised by Fieldbook and Roadbed record consumers (§12.7; r7, DR OP-01; was "an `Unsupported` (tunnel or unknown-structure) interval"; CO7-I2-7 (a)) · 241 T0 query outside its validity box (§15) · RC-201 (D2 §8.3's code: an unidentified functional or unsupported domain) is also raised by D4 §21.4 for a confidence label without a calibration receipt valid for its function, because the coverage claim has no supported domain; its repair attaches the receipt or relabels the set as a sensitivity domain (r7, DR E01; CO7-I2-7 (b)) · RC-222…229 unused |
| 3xx | Authority and walls | 7 | 301 desk not owned · 302 access-class breach · 303 cross-company wall · 304 missing or invalid human token · 305 delegation caveat exceeded · 306 provider lane blocked, or the requested use is missing, unresolved or out of scope (OD-01, §28.10) · 307 movement or safety payload offered as an effect (rendered as advice). Its message names the act, the project's exclusion (B8 §1.3, ID-51) and the act's kind of limit from D1 §4.2, and never says the act is unlawful for software (r7, DR EX-05) · **308** matrix cell refuses this release type · **309** committed-plus-pending exposure cap · **310** delegation revoked, suspended, expired (r6b) or stale epoch · **311** rung above the real-world envelope (OD-02) · **312** agent requested a human-only release · **313** session token missing or expired; repair: renew or bootstrap (§31.4; r4) · **314** release outcome indeterminate: reconcile by key, never retry (exit 9; r4) · **320** cross-role invocation: a batch that mixes principals, a role snapshot restored into another binding, or a model conversation reused across bindings (§27.9, §30.8; r7, DR P-02) · **321** standing release without an eligible `ExposureBoundReceipt`: missing, stale portfolio head, expired, wrong payload, producer or model version, a kind below the delegation's claim, an effect bound below ℓ_floor with no netting witness, or a joint bound above a cap (§29.7 step 5; r7, DR P-03) · **322** standing basis does not cover the intervention: a recommendation-offer receipt, or a mismatched reviewer policy, eligibility, volume band or exposure regime, at the `StandingDelegation` constructor or at `begin_send` (§29.8; r7, DR P-04) · **323** measurement action whose kind needs an access permission the principal lacks; repair names the grant (§27.8; r7, DR A-02) | — |
| 4xx | Safety-semantic, on actor-visible state, before any proposal or draft | 7 | 401 siding length · 402 hours of service from delivered timekeeping: `frr-gym`'s ProposalValidator calls §20's actor-visible HOS check `frr_crew::check::call` for crew calls and `frr_crew::check::movement` for dispatch proposals (§20.5 item 4), which runs the pinned `frr-crew` rule rows over a duty log projected from the recipient's delivered timekeeping, never the truth journal, and returns the ranked repairs it evaluates on the belief twin (round 3) · 403 movement over a known restriction · 404 inspection interval lapsed in the records · 405 synthetic hazmat placement rule · **406** crew assignment under a regime with no crew-duty profile loaded (ID-10; round 3; r7 (DR P-01, CO7-I3-5): the no-profile case only, was "no loaded crew-duty rule"). Trigger for 406: a crew assignment whose duty interval falls under the Mexican regime when the task's rule pack loads no declared, versioned Mexican crew-duty profile. The assignment may be a `crew.call/1` answer, a default's call or a plan's crew assignment. It is refused at proposal on the actor-visible rule pack, which needs no truth, and in real modes, where no kernel exists, `frrd`'s validator refuses before any draft. The kernel refuses the same assignment at actuation if one reaches it, as ID-10 requires. That refusal is recorded under the same code in the trainer and evaluation channels, as a defence that should never fire. A loaded profile that claims legal scope is a composed profile (the general LFT provisions art. 181 imports, the rail chapter, the transitory schedule in effect on the duty date, applicable agreements and admitted interpretations; D7 §26.3 `MxCrewRuleProfile`, D5 §20.4); a gap in its applicability receipt is RC-415, never 406, and a synthetic profile keeps its label (r7, DR P-01) · **407** a delivered mechanical disposition excludes the proposed revenue placement (`rule.car_serviceability`, §28.3; r4); repairs: pick a different eligible car, or request the next scoped status | **410** no admitting `EquipmentRouteCompatibility` receipt on the actor's view: refused, restricted beyond the request, or insufficient evidence (§16.6; DR OP-03) · **411** shared-occupancy entry with no `SeparationWitness` (§15.7; DR OP-04) · **412** equipment left unattended, or securement released, without a valid `SecurementProof` (§15.7; DR OP-07) · **413** local work order with no executable `ManeuverWitness` (§17.6; DR OP-05); returns the blocked step; raised on a `local.service_request/1` answer or a default's local-work order · **414** crew assignment whose `DutyHistory` is `Missing` for a clause it needs (§20.5; DR OP-10); raised on a `crew.call/1` answer, a default's call, or a crew assignment in a plan at publication, where §20 records the plan-time finding `HistoryMissing` · **415** Mexican crew-rule profile loaded but lacking a legal-premise witness for the legal scope it claims (§20.4; DR P-01; RC-406 keeps the missing-profile case) (410–415 r7, D5) · (402 is also cited by §15 and §20; 406's rule is §20.4's) |
| 5xx | Integrity | 8 | **525** certificate, digest or signature verification failed (r4) | **530** an exact instant on an undeclared time scale (`CalendarFault::UndeclaredScale`) · **531** a leap-second label (`CalendarFault::LeapSecondLabel`) · **532** a money mantissa whose registry unit binding differs from its counterpart's (`MoneyFault::RegistryAlias`) · **533** a sibling-library call outside its consumer admission record's problem class, size or arithmetic class (530–533 r7, D9 §32–§34) · 522 backward insertion, including `KernelFault::StaleBoundary`, a `submit` at a boundary other than the current private one (CO3-op-2) · 523 zero-time cycle · 524 inconsistent guard and verifier results on the same factual prefix and rule basis, or an admission that a same-input witness proves was already infeasible at the grant (§20.5 item 3; round 3, was "guard and verifier disagree", which §20.5 narrowed) (all §15 kernel faults: a bug report, never a gym outcome) |
| 6xx | Gym protocol, including session, transport and environment conditions (r4) | 3, except as marked | 601 step on an ended world · 602 unknown or expired DP · 603 truth fork without capability (`ForkRefusal::TruthForkWithoutCapability`) · 604 ill-typed or non-finite action, including an `AtTick` at or before the actor clock at proposal and a duplicate or ill-typed fork intervention (`ForkRefusal`; CO3-op-2) · 605 future-time requirement used online · 606 D4 result cited · 607 paired comparison under an uncontrolled determinism class · **608** commit against a stale belief revision (exit 6) · **609** idempotency key reused with a different payload (exit 6) · **611** no common protocol version at hello · **612** mutating verb while the store or daemon is read-only or degraded (exit 4) · **613** foundation I/O failure (exit 5) · **614** lease held by another holder (exit 6) · **615** stale fence (exit 6) · **616** page anchor expired; carries the last authorized high-water mark where resumable (exit 6) · **617** admission refused: rate, inflight or queue permit unavailable (exit 4; §33.3) (611–617 r4) · **620** Claim projection refused: a policy evaluated under a projection version other than the one its artifact records, or a summary the registered projection does not support (§27.12; r7, DR E08) · **621** preview summary the belief object does not support: a mean, quantile or CVaR requested of a `LawFamily` range or a `SupportSet`; repair: the bounds or per-law values (§27.8; r7, DR E14) | **610** fork injection before the committed frontier (§15; was D5's RC-608) |
| **7xx** | **Private actuation outcomes.** Never returned to an actor; recorded in trainer and evaluation channels; the actor learns consequences through reports (S-10) | none (an outcome, not a refusal) | 701 capacity · 702 direction lock · 703 no clearance reservation · 704 train longer than the standing unit · 705 route conflict · 720 HOS on actual duty: the must-stop guard on a granted movement (§20.5 item 2) · **721** crew call that cannot be delivered because the employee is still within required rest or its quiet period (§20.5 item 6; round 3, was folded into 720) · **722** crew call not reserved on truth: a duplicate member, an overlapping employee commitment or an unavailable required craft (D5 §20.3's distinct conflict cause; r6, CO5-I3-5 (c)) · 730 deadlock detected (a kernel bug: the world is marked `invalid`) | 701…705, 720 and 730 are also D5's kernel outcomes; 721 (round 3) and 722 (r6) are proposed to D5's table · **731** equipment–route compatibility fails on truth at entry · **732** separation witness fails on truth at entry · **733** securement proof fails on truth · **734** a maneuver step fails on truth (731–734 r7, D5 §15.8; DR OP-03, OP-04, OP-07, OP-05) |
| 8xx | Qualification | 7 for 840 and 843; 3 otherwise | 840 sealed data read · 841 request not committed first · 842 budget insufficient at the level · 843 lineage contains a sealed family · 844 cluster reuse · 845 cited as qualified without a receipt · 846 weak pin for R4+ · **847** foil offered as a candidate · **848** score read on an open campaign's confirmation clusters · **850** task admission: a composite safety score stands in for a mandatory endpoint, or an endpoint the family's hazard card makes mandatory is missing (§28.3; r7, DR E02) · **851** hazard estimand or process-class mismatch: `ExogenousExposure` claimed on a task whose incidents feed back, or `EndogenousCounting` without a `ProcessWitness` (§28.14; r7, DR E03) · **852** confirmation roster draws a mechanism that appeared in the candidate's discovery or descends from one (§28.8; r7, DR A-06) | — |

**Car-serviceability fixture (DESIGN; r4; RC-407).** In the §27.10 trace, the nearest empty becomes bad ordered, its report is delayed, and a farther eligible car exists. On the equal actor prefix the private condition cannot change the synchronous answer. After delivery, Car's order mask drops the bad-ordered empty while Yard keeps its physical occupancy. A valid simulated repair-only movement is exercised, a revenue placement before return-to-service evidence is refused with RC-407, and the service trace keeps the original promise and its miss or recovery. The §28.3 country fixtures use their own rule rows, including the Canadian documented interchange-inspection branch and the Mexican defective-empty loading branch. Plants that treat custody transfer, arrival at a repair track or a repair disposition as a return to revenue service must fail. Arena's service denominator keeps the original promise even where a public KPI methodology excludes bad-ordered cars. **Release side (r5).** In the sandbox, on a registered operation that promises placement of a specified car, a planted draft whose `ActorCheckRecord` omits RC-407 is refused at `frr-release` intake (RC-525) before reservation, nonce use or send, and a permitted return-to-service case then releases.

**Retry class (r4; fresh-eyes Cab #2).** Each registry row carries a default `retry` class, copied into the `Refusal` object: `exact` (resend the same request), `after_refresh` (re-read the named state, then prepare fresh; for example RC-608 and RC-313), `after { ms }` (back off, then retry; for example RC-612, RC-613, RC-614 and RC-617) or `never` (for example RC-609, RC-615 and RC-314, which needs reconciliation by key).

**Tombstones (App. B.6; never reused).** RC-706 (D5's private crew deadline) → RC-720. RC-521 (D5's deadlock) → RC-730. D5's meaning of RC-608 (fork injection before the frontier) → RC-610, while RC-608 keeps its D8 meaning of a stale belief revision. RC-608 and RC-610 are easy to confuse on user-facing surfaces (an agent may refresh its belief when what it needs is a legal fork point), so GATE-CAB-3 checks them together.

**Kernel-native mapping (CF-07).**
- B2's `FRR-REF-101…105` (capacity, direction lock, clearance reservation, train length, route conflict) become RC-701…705.
- B2's `-110` (step on an ended world) becomes RC-601.
- B2's `-120` (HOS during a granted movement) is split by information set: the prediction on delivered timekeeping is RC-402 (4xx, actor-visible, at proposal), and the outcome on actual duty intervals is RC-720 (7xx, the must-stop guard). D5's kernel table lists both rows. A crew call refused on truth at delivery is RC-721, not RC-720 (round 3).
- B2's `-130` (deadlock detected) becomes RC-730.

Bold codes are new in this part. **Round 7 (r7).** Codes 320–323, 620–621 and 850–852 are this part's new codes; 220–221 (D3), 410–415 and 731–734 (D5) and 530–533 (D9) are adopted from their owners' r7 text, which keeps their meaning. Each needs its App. B.6 row (hand-off to I6). RC-416…419 and RC-735…739 stay unassigned in D5's blocks (CO7-I3-5). RC-415 is the single refusal for a legal-scope Mexican crew profile that lacks a needed applicability premise, active now, while a synthetic profile still runs labelled (ID-58 (b); ID-10 as amended). D7 §26.9 cites RC-415. D7 never registered RC-140; it was only a withdrawn draft proposal for this case, and it is tombstoned: **RC-140 → RC-415 (ID-58 (b)), never reused** (CO7-I4-6). D7 mints no refusal code in r7. (Was: "RC-140 … not registered, because it overlaps D5's active RC-415; the two owners reconcile which one survives".)

**Refusal object.** `{code, exit, family, retry, message, binding_rule, as_of, basis, repairs: [{ref, rank, binding, patch, why, est_effect}], refs}` (`retry` r4; `ref` r5).
- **Basis (MF-15, R008; ID-48 assigns the registry side to §31).** `basis` is one or more typed bases. For source refusals (RC-210) it is §11's `RefusalBasis`, legal, contractual, proprietary or project policy, each with its scoped reference to the operative clause, terms or policy revision; an unchecked legal basis stays explicitly unresolved. OD-06 publication policy has its own `ProjectPolicy` basis, labelled as an owner default. For other refusals the basis names the binding rule's source. This section owns the field schema; §11 owns the source-refusal content.
- **Repairs (r5; review E item 9, R3 fresh-eyes Cab #6; was addressed by rank, which is ambiguous when one open DP has two refused proposals, each with its own rank-1 repair).** Each proposal repair is an immutable typed patch with an opaque, authenticated `RepairRef` bound to its originating refusal, principal, world generation, DP, owner epoch, original proposal digest and brief revision. Rank is the validator's estimate on the belief twin and only orders the display. The caller passes `--apply-repair <ref>` (wire `repair_ref`) with a fresh key to `decide.propose`, a valid next action rendered from its typed intent (§31.9). `decide.propose` resolves and authorizes that exact binding, applies the patch's field replacements to the saved proposal, and validates the complete **new** proposal under the original DP deadline; a repair bound to a different principal or DP is refused, and a stale brief returns RC-608 with its structured refresh intent. The patch schema is generated from the action row (`ProposalPatch`). Reusing a prior idempotency key is reserved for an exact retry, which replays the original request. Recovery that changes no proposal, such as renewing a session (RC-313) or collecting a job result, is a typed `next_actions` intent, never a repair (§31.9). Fixture (BD-0167 and the M2 parity run): two rank-1 repairs on one cut, the older reference applied after the newer refusal, then a brief refresh and the old reference again. The first addresses its original proposal; the second returns RC-608 and keeps the DP deadline.

### 31.8 Agent-ergonomic design

| Feature | Design (DESIGN) | Test |
|---|---|---|
| Robot mode | `--robot` (alias `--json`) emits NDJSON envelopes, one per line, with stable schema ids. Human mode renders the same data | Golden parity per verb |
| Schemas | `frr robot schema <id>` emits JSON Schema; `frr robot-docs` emits the whole registry, including desks, DP kinds, refusals and matrix rows, in one document | Schema round-trip in CI |
| Help that teaches | `frr <verb> --help` gives: purpose; inputs with schema ids and units; two CI-tested examples; the refusals the verb can return, each with its usual repair; the modes it supports; its authority line from the matrix; what to run next | PO-CAB-10; T-GYM-6 |
| Idempotency keys | Every state-changing verb (`run`, `prepare` and commit verbs) takes `--key`. **Minting (r5; R3 fresh-eyes Cab #13).** The client mints keys: for each `Fresh` intent, or when `--key` is omitted, the generated client draws a random 128-bit key and journals it under the request's `request_ref` before sending (§31.9); `--key` lets a caller supply its own printable key of at most 128 bytes. `frrd` never mints a key, and an envelope that reaches it without one is malformed (exit 2). A key and its disposition are retained for the session's life and at least 24 h (TARGET, as for page anchors). A key is scoped by the authenticated principal, the compartment, the session and world generation, and the verb, and it binds the canonical payload bytes. The operation outcome and the immutable receipt are stored together and durably in `frrd` (§33.3). On a retry, the scope is authorized and an existing key is resolved **before** transient commit preconditions (such as the current revision) are checked, so a lost reply never turns into a spurious RC-608. The same key with the same payload returns the durably recorded disposition, including in-progress, and performs no second mutation. **Bytes and current disclosure (round 2).** The original receipt bytes are returned in the replay wrapper's `receipt_utf8` string field, marked `replayed: true`, only when every stored field is still authorized for the caller under current disclosure policy (§33.3); the decoded UTF-8 bytes equal the saved JSON receipt, excluding NDJSON framing. Otherwise the wrapper returns the currently authorized recovery status or a scoped refusal, and the existing operation is preserved. Fresh projections such as `next_actions` belong to the wrapper, never to the receipt. The same key with a different payload is RC-609. A changed proposal, including an applied repair, is a fresh preparation under a fresh key, never a retry | PO-CAB-6 |
| Preview and commit (I-04) | `desk.show` on an authorized open DP returns its brief, visible options and brief revision on the current cut, refreshing the brief on demand (§27.6 rule 1; r4). `decide.propose` validates on the actor information set of that one cut and prepares only (§27.8 `ProposalApi`): it returns a digest bound to the principal, world generation, DP, owner epoch, brief revision, rule versions and action schema, with the predicted belief effects. `decide.commit <digest> --expect-rev <rev>` checks the revision and ownership, consumes the open DP and journals one submission or draft in the same durable commit. A stale attempt is refused with RC-608 and a structured `desk.show` intent for the same open DP, followed by a fresh preparation under a fresh key; a refused attempt leaves the DP open, and its original deadline and S-3 default still govern. Exact retries first resolve their original disposition, as in the idempotency row. Vector calls report a per-world commit disposition and stable operation ids | PO-CAB-7, PO-GYM-12 |
| Fork-preview | `decide.preview --alts k` forks the belief twin and returns a `frr.decision_card/1` (§24) that always includes "default" and "buy information". It has no authorization field | PO-GYM-5 |
| Pagination | Cursor-based. An opaque cursor binds and authenticates its audience, the world generation, the query, the actor anchor (the principal's own belief revision or scoped snapshot handle) and the last delivered order key, so pages never shift under the reader. Deterministic order (DpKey, ReportId); `--limit` with the verb's registered default and maximum (§31.3; TARGET 50 and 500). An anchor is retained for the session's life and at least 24 h (TARGET). An expired anchor is refused with RC-616, which carries the last authorized high-water mark where the query is resumable; otherwise the reader restarts explicitly (r4) | PO-CAB-8 |
| Token budgets | `--max-tokens` on every verb whose registry row declares a budget: `observe.*`, briefs, `decide.explain`, `robot-docs`, `desk.pending`, `run.until` and every `*.list` (r4). The envelope's `budget{est_tokens, estimator, truncated, omitted[]}` says exactly what was left out, and each omitted entry carries the intent that fetches it (§31.5) | PO-CAB-8 |
| Long calls | `run.batch` and long `eval.*` calls return scoped job handles. Whether a verb answers inline or with a job is fixed by its registry row (`Verb.job`), never by load, and `run.status` carries a `retry_after` poll hint in ms (r5; R3 fresh-eyes Cab #12). The handle binds the initiating verb, its audience and the registered result projection (§27.6 rule 7; round 3). `run.status` reports only the authorized prefix, the pending work and the final disposition for that projection. For qualification, the `QualificationSummary` is released on its registered schedule (§28.8 step 5; round 0 said "the restricted qualification receipt"), and private completion, progress and dispositions are held until disclosure permits them. Discovery jobs use their own admitted result schemas. Authorized `run.cancel` cancels as request → drain → finalize (R4 §1.4 item 3) | Lab tests of cancel mid-step, a lost response and an unauthorized status call; a Twin-A/Twin-B pair with different private job progress (round 3) |
| Examples | Each registry row carries examples that run in CI against a fixture world with golden outputs. A doc example that fails is a red build | PO-CAB-10 |

### 31.9 `next_actions`, triage, `doctor` and `repair`

- **`next_actions`** are **typed intents** generated from the registry's verb preconditions and the authorized session state, for example open DPs ordered by `answer_by`, a repair to apply, or a job to poll. Each carries:
  - the verb and schema ids;
  - typed arguments, or an explicit list of missing fields;
  - scoped preconditions (the actor anchor, the destination principal and the DP it applies to);
  - `why`;
  - a retry disposition: `exact-retry { request_ref }` (resend the retained original request under its key; CLI `frr retry <request_ref>`), `fresh` (a new preparation under a new key) or `restart`. **`restart` (defined r4; r6)** means the original session can no longer carry an exact retry (its token expired, or the world generation changed): the client renews or bootstraps a session (§31.4) and reads each journalled request's disposition with `op.status`. A commitment completes recovery; a replacement of the same mutation under a new key needs the definitive no-mutation disposition below (r4–r5 prepared fresh after any status).

  **The client request journal (DESIGN; round 3).** Before a mutating request goes over the socket, the generated client keeps, in its own bounded operation journal, the canonical request bytes, the scoped key, and the authenticated session and world generation, under a local opaque `request_ref`. The journal lives in the client's protected state directory that the deployment manifest names (default `$XDG_STATE_HOME/frr/journal/<principal>/<compartment>/`, mode 0700; r4). The rules for using it are:
  - After a transport timeout with no server reply, the client can produce `exact-retry { request_ref }` on its own, so a lost reply needs no second recovery endpoint.
  - An exact retry resolves within the original authenticated session, resumed under current authorization, including after an `frrd` restart (§31.4). The client then resends the original bytes unchanged.
  - The request's recorded anchor travels with it and never vetoes the retry locally. The server applies the scope, disposition lookup and current-disclosure rules of §31.8, and resolves the key before transient preconditions.
  - **Across sessions (r4; was "stops and asks for an authorized status disposition", which no verb returned).** `op.status --key <k>` or `--request-ref <r>` returns the `DurableDisposition` of the original request, and its receipt under the current-disclosure rule of §31.8, to the same principal and compartment in any later session under current entitlement. The journal entry supplies the original session, world generation and verb of the key's scope; given only a key, the lookup returns every authorized match, and recovery completes only once the original scope is selected (r6). It never mutates. The client calls it on `restart`, or when the journal entry is missing, before attempting any fresh mutation; with neither key nor entry, it asks the operator.
  - **Definitive disposition (r6, R6 review E item 8).** The status distinguishes an existing disposition, an unresolved lookup and `FinalNoMutation { witness }`, which only the original durable writer supplies: from a recorded definitive rejection with zero mutations, or from an old scope it has fenced and drained (§33.3) whose retained journal proves no mutation for the exact request. A missing row, incomplete retention, reduced disclosure or `InProgress` stays unresolved, and no replacement is admitted.
  - **Lost-reply race (BD-0167; repeated at M2 admission).** Pause the original before durable reservation, expire its session and read status from a new one: unresolved, and no replacement, until the old scope is fenced and drained; after the witness the replacement is admitted and the late original cannot commit. With the original committed and its reply lost, recovery returns it, one mutation in total.

  **Why:** a client that rebuilds the proposal from current state can change its payload or generation, and one that treats a stale `pre` anchor as a veto refuses a legitimate retry.

  The CLI command text is an optional rendering of the same intent. An agent can invoke a repair, a fresh preparation or an exact retry without quoting a command or inferring an argument. A suggested action never makes an authority-changing operation (an operator deletion, an approval) implicit.
- **Bare `frr`** prints triage (mining §30.2): open DPs near `answer_by`, refusals awaiting repair, budgets near their limits, gates near threshold, stale feeds in real modes, and open campaigns.
- **`frr doctor`** checks:
  - one asupersync package id per binary;
  - registry parity across CLI, MCP, TUI and annex;
  - world-store hash chains;
  - sealed-family integrity;
  - the presence of `licence_positions.toml` and provider-lane consistency (§28.10);
  - `policy_matrix.toml` digest equality between `frrd` and `frr-release`;
  - stale belief-twin feeds in real modes.
- **`frr doctor plan`** emits a digest-addressed environment repair plan for the checks above. **`frr doctor apply <digest>`** executes exactly that plan and nothing else (mining PO-ADIT-3, PO-CAB-3). (r5: were `frr repair plan` and `frr repair apply`; a proposal repair is §31.7's `RepairRef`.)

### 31.10 The TUI: a dispatcher console (`frr-tui`)

**DESIGN (frankentui 0.11.1, `frankentui/Cargo.toml:28`).**
- **String-line chart.** This is the railroad time–distance diagram for one subdivision. Time is on x, stations by milepost on y, and each train is a polyline:
  - planned, from the `PlanArtifact`, dashed;
  - actual, from delivered reports, solid;
  - predicted, as the belief-fork median with its band.

  Meets appear as markers at sidings, and slow orders as shaded bands. It is drawn with `ftui_extras::charts::LineChart` and `Series` (`crates/ftui-extras/src/charts.rs:656`, `:627`), and with `canvas::Painter` for markers and bands (`canvas.rs:150`).
- **Panels:**
  - the DP queue with `answer_by` countdowns and defaults;
  - refusals with their ranked repairs;
  - desk ownership;
  - KPI sparklines (`charts.rs:101`);
  - the books with their close lag;
  - Interlocking status: mode, target, rung, committed-plus-pending exposure against cap, monitors.
- **Humans play through the same verbs.** In lockstep, simulated time is frozen while they think. This is the surface for the human-expert arm (OPEN-ARENA-3).
- **Truth overlays** (true occupancy, true positions) render only in evaluation sessions holding `EvalCap`, and never in an actor session (PO-GYM-5).
- **The TUI adds no authority path.** Release actions exist only in `frr-release`'s own console (mining §30.3).

### 31.11 Sample session (illustrative)

Every value below is illustrative. The session follows the §31.12 schema, and once the registry goldens exist it is generated from them and checked by PO-CAB-10 (r4; was hand-written with `command`, an envelope-level `exit`, a top-level `receipt_utf8`, string-valued effects and `--expect-rev` on `propose`). The four flags, `effect`, `budget` and `page` fields are omitted after the first line for brevity, and each `next_actions` entry shows only `verb`, `args`, `retry`, `why` and `render`; every real envelope carries the full typed intent of §31.9, as in §31.5. Claim references (`claim:…`) stand for serialized Claims.

```text
$ frr world new --task t:shortline-e2e@b3:4f1… --family gen:shortline/v1 --seed 17 --key k-74 --robot
{"v":1,"event":"frr.world.created/1","req":"q:…","world":"w:7c2…","mode":"sim","target":null,"reality":"no-claim",
 "anchor":{"belief_rev":0,"snapshot":null},
 "data":{"desks":12,"owners":{"agent":["crew:D1","car:F1","commercial:S1"],"default":9}},"certificate":null,
 "flags":{"movement_authority_issued":false,"track_safety_signoff":false,"regulatory_compliance_claim":false,
          "real_carrier_forecast":false},"effect":{"execution_authorized":false,"release":null},
 "budget":{"est_tokens":212,"estimator":"frr.tokens.utf8div4/1","truncated":false,"omitted":[]},"page":{"next_cursor":null},
 "warnings":[],"next_actions":[{"verb":"run.until","args":{"world":"w:7c2…","until":"next-decision"},"retry":"fresh",
   "why":"no DP open","render":"frr run until --world w:7c2… --next-decision --key <fresh>"}]}

$ frr run until --world w:7c2… --next-decision --key k-75 --robot
{"v":1,"event":"frr.dp.batch/1","world":"w:7c2…","sim_time":"2027-01-04T05:25:00.000Z","anchor":{"belief_rev":9812},
 "data":{"pending":[{"dp":"dp:7c2:0041","kind":"crew.call/1","desk":"crew:D1","answer_by":"2027-01-04T05:45:00.000Z",
         "default":"DH-crew-firstout@1","brief":"b:…","rev":9812}]},
 "next_actions":[{"verb":"decide.preview","args":{"dp":"dp:7c2:0041","alts":3},"retry":"fresh",
   "why":"answer_by in 20 sim-min","render":"frr decide preview dp:7c2:0041 --alts 3"}]}

$ frr decide propose dp:7c2:0041 --action crew.call --crew E-2,C-1 --key k-76 --robot   # process exit 7
{"v":1,"event":"frr.refusal/1","anchor":{"belief_rev":9812},
 "data":{"code":"RC-402","exit":7,"family":"safety-semantic","retry":"never","binding_rule":"rule.hos@v1",
   "message":"crew E-2 would exceed hours of service on projected arrival (timekeeping as of 05:05, age 20 min)",
   "repairs":[{"ref":"repair:…","rank":1,"patch":{"schema":"crew.call/1","replace":{"employees":["E-4","C-1"]}},
               "why":"rested per delivered timekeeping","est_effect":"claim:…"}]},
 "next_actions":[{"verb":"decide.propose","args":{"dp":"dp:7c2:0041","repair_ref":"repair:…"},"retry":"fresh","why":"repair 1",
   "render":"frr decide propose dp:7c2:0041 --apply-repair repair:… --key <fresh>"},
   {"verb":"decide.preview","args":{"dp":"dp:7c2:0041","alts":2},"retry":"fresh",
    "why":"compare holding at origin for a fresh crew (no extra-board dependency)"}]}

$ frr decide propose dp:7c2:0041 --apply-repair repair:… --key k-77 --robot
{"v":1,"event":"frr.proposal.receipt/1","anchor":{"belief_rev":9812},"data":{"digest":"p:9a1…","rev":9812,
 "predicted":{"departure":"claim:…","hos_margin":"claim:…"}},
 "next_actions":[{"verb":"decide.commit","args":{"proposal":"p:9a1…","expect_rev":9812},"retry":"fresh",
   "why":"commit before answer_by","render":"frr decide commit p:9a1… --expect-rev 9812 --key <fresh>"}]}

$ frr decide commit p:9a1… --expect-rev 9812 --key k-78 --robot                         # journalled as r:0078
{"v":1,"event":"frr.commit.receipt/1","data":{"accepted":true,"dp":"dp:7c2:0041","on_duty_at":"claim:…"}}

$ frr retry r:0078 --robot                         # the k-78 request bytes, resent unchanged after a lost response
{"v":1,"event":"frr.replay/1","replayed":true,
 "data":{"receipt_utf8":"{\"v\":1,\"event\":\"frr.commit.receipt/1\",\"data\":{\"accepted\":true,\"dp\":\"dp:7c2:0041\",\"on_duty_at\":\"claim:…\"}}"}}
                                                   # decoded receipt_utf8 equals the original receipt line before its
                                                   # delimiter, byte for byte (§31.8)

# In an authorized evaluator session after the discovery run has closed (an actor session gets only its
# operational scorecard, built from its own deliveries and action dispositions, §27.6 rule 7):
$ frr eval scorecard --world w:7c2… --robot
{"v":1,"event":"frr.scorecard/1","data":{"requirements":"satisfied","EV_10y_vs_default":"claim:…",
 "terminal":{"method":"continuation","incremental_share":"claim:…"},"flags":[],"compute":{"tokens_in":"claim:…","usd":"claim:…"}},
 "reality":"no-claim"}
```

### 31.12 Data model

```rust
// frr-verbs. Pure registry types; every surface is generated from these. The shared values §27.8's ownership paragraph
// lists (IdemKey, FieldPath, TokenBudget, the refusal values) are sketched here but declared in frr-core (r6).
pub struct Verb {
    pub name: VerbName, pub cluster: ClusterId, pub kind: VerbKind /* Read | Run | Prepare | Admin */,
    pub caps: CapsRequired, pub walls: Vec<WallId>, pub modes: ModeSet, pub matrix_rows: Vec<MatrixRowRef>,
    pub input: SchemaId, pub output: SchemaId, pub refusals: Vec<RcCode>, pub idem: IdemRule,
    pub budget: Option<TokenBudget>, pub examples: Vec<Example>, pub surfaces: SurfaceSet, // admin ∉ MCP
    pub projection: ResultProjection,       // round 3: Actor | Discovery | Evaluator, with its disclosure rule (§27.6 rule 7)
    pub paging: Option<PagingRule>,         // r4: cursor kind, --limit default and maximum (§31.3)
    pub job: JobRule,                       // r5: inline or job, fixed per row (§31.8 long calls)
}
pub enum JobRule { Inline, Job { retry_after_ms: u32 /* run.status poll hint */ } }
pub struct PagingRule { pub cursor: CursorKind, pub limit_default: u32, pub limit_max: u32 }
pub enum CursorKind { Page /* §31.8 Cursor */, Report /* §27 ReportCursor */ }
pub struct Envelope<T> {                    // FMT-ENV style; serde permitted here only
    pub v: u8, pub event: SchemaId, pub req: ReqId, pub world: Option<WorldId>,
    pub mode: Mode, pub target: Option<Target>, pub anchor: Anchor, pub reality: Reality,
    pub provider_lane: Option<ProviderLaneId>, pub data: T, pub certificate: Option<Digest>,
    flags: HardFalseFlags,                  // private; no setter; serializes four `false` values
    effect: EffectField,                    // set only from frr_authz::verify_receipt's result, which runs in frr-release;
                                            // frrd copies the verified status (PO-AUTH-3; round 3)
    pub budget: BudgetReport, pub page: Page, pub warnings: Vec<Warning>, pub next_actions: Vec<NextAction>,
    pub replayed: bool,                     // set on the wrapper of an exact idempotent retry; the stored receipt is unchanged and,
                                            // where still authorized, travels as the `receipt_utf8` string in `data` (§31.8)
}
pub enum ReplayData { Exact { receipt_utf8: String }, Status(DurableDisposition) /* scope reduced or in progress */,
                      Refused(Refusal) }    // the `data` of an `frr.replay/1` wrapper (round 2)
pub struct NextAction { pub verb: VerbName, pub schema: SchemaId, pub args: TypedArgs, pub missing: Vec<FieldPath>,
                        pub pre: Preconditions /* actor anchor, destination principal, DP */, pub why: String,
                        pub retry: RetryDisposition, pub render: Option<String> /* CLI view */ }
pub enum RetryDisposition { ExactRetry { request_ref: RequestRef }, Fresh, Restart }   // round 3: ExactRetry names the
                                            // retained request (§31.9); r4 defines Restart (renew, op.status; a
                                            // replacement of the same mutation only after FinalNoMutation, r6)
pub enum RetryClass { Exact, AfterRefresh, After { ms: u32 }, Never }  // r4: the registry row's default (§31.7)
pub struct Refusal { pub code: RcCode, pub exit: ExitCode, pub family: RcFamily, pub retry: RetryClass, pub message: String,
                     pub binding_rule: RuleRef, pub as_of: TickInterval,
                     pub basis: Vec<RefusalBasis>,  // MF-15: §11's typed source basis, OD-06 policy basis, or the rule's source
                     pub repairs: Vec<Repair>, pub refs: Vec<ClaimRef> }
pub struct Repair { pub reference: RepairRef /* r5 */, pub rank: u8 /* display order only */,
                    pub proposer: PrincipalId, pub dp: DpKey, pub proposal: Digest, pub anchor: Anchor, // binding; revalidated
                    pub patch: ProposalPatch, pub why: String, pub est_effect: Option<ClaimRef> }
// RepairRef: an opaque, authenticated handle to one immutable Repair and its binding (refusal, principal, world
// generation, DP, owner epoch, proposal digest, brief revision); resolved only by decide.propose (§31.7; r5).
pub struct ProposalPatch { pub schema: SchemaId, pub replace: BTreeMap<FieldPath, Vec<u8>> } // keys: the action row's
                                           // allowed field names; values: canonical bytes under that row's schema (r5)
pub struct IdemKey(Digest);                 // scope: (principal, compartment, session, world generation, verb). Store: key →
                                            // (payload digest, durable disposition, immutable receipt bytes), stored together (§33.3)
pub struct Page { pub next_cursor: Option<Cursor> }  // opaque, authenticated Cursor binds (audience, world generation, query,
                                                     // actor anchor: principal's belief rev | scoped snapshot handle, order key)
// r5 (CO4-I6-3): the remaining frr-verbs names, as definitions; they replace one-line table rows.
pub struct VerbName(pub String);            // a dotted verb name, e.g. `decide.propose`
pub enum VerbKind { Read, Run, Prepare, Admin }
pub type ModeSet = BTreeSet<Mode>;          // the modes a verb supports
pub struct SurfaceSet { pub cli: bool, pub mcp: bool, pub tui: bool, pub annex: bool }  // admin is never in MCP
pub struct CapsRequired(pub Vec<String>);   // the capabilities a session grant must hold (§31.4)
pub struct IdemRule { pub takes_key: bool } // whether the verb takes --key (§31.8)
pub struct Example { pub fixture: WorldFamilyRef, pub request: Vec<u8>, pub golden: Digest }  // CI-run (PO-CAB-10)
pub enum ResultProjection { Actor, Discovery, Evaluator }  // with the disclosure rule it serves (§27.6 rule 7; round 3)
pub struct TokenBudget { pub max_tokens: u32, pub estimator: EstimatorDigest }   // a ceiling (§31.8)
pub struct BudgetReport { pub est_tokens: u32, pub estimator: EstimatorDigest, pub truncated: bool, pub omitted: Vec<Omitted> }
pub struct Omitted { pub path: FieldPath, pub count: u32, pub fetch: NextAction }  // r4
pub struct Warning { pub code: String /* e.g. degraded.read_only */, pub detail: Option<String> }
struct HardFalseFlags;                      // zero-sized; serializes the four always-false flags
struct EffectField { execution_authorized: bool, release: Option<Digest> }  // set only from frr-authz's verified result
pub struct Cursor(Vec<u8>);                 // the opaque, authenticated page cursor
pub struct Anchor { pub belief_rev: BeliefRev, pub snapshot: Option<SnapshotRef> }  // the actor anchor (§27.6 rule 6)
pub struct TypedArgs(pub Vec<u8>);          // canonical bytes under the next action's input schema
pub struct FieldPath(pub String);           // a JSON path into the request
pub struct Preconditions { pub anchor: Anchor, pub principal: PrincipalId /* destination */, pub dp: Option<DpKey> }
pub enum DurableDisposition { InProgress, Committed, Refused(RcCode),  // without the receipt body (§31.8; §33.3)
                              FinalNoMutation { witness: Digest } }    // r6: the original writer's no-mutation proof (§31.9);
                                            // op.status answers Unresolved when no disposition is provable
pub struct ExitCode(pub u8);                // §31.6
pub enum RcFamily { Domain, Evidence, Authority, SafetySemantic, Integrity, GymProtocol, PrivateActuation, Qualification }
                                            // 1xx…8xx (§31.7)
pub type RcCode = RefusalCode;              // the registry code; RefusalCode(u16) is frr-core::refusal's (§32.6)
```

**Types the §31 sketch names without defining (DESIGN; round 2; reduced to opaque and other-owned names in r5).** Owned by `frr-verbs` unless marked.

| Types | What they are |
|---|---|
| `ClusterId`, `WallId`, `ReqId`, `MatrixRowRef`, `RuleRef`, `RequestRef`, `RepairRef` | An MCP tool cluster (≤ 7 tools, A-CAB-3); an access-class wall; a request id; a policy-matrix row (§29.4); the binding rule's source; an opaque reference to a request the client retained in its operation journal (§31.9; round 3); an opaque authenticated repair handle (§31.7; r5). `RuleRef` and `RepairRef` are `frr-core::refusal`'s (r6) |
| `Reality` | `NoClaim \| Calibrated { scope, evidence_ref }` (CF-05); owned by §7–§9 Gauge |
| `RefusalBasis`, `ClaimRef`, `TickInterval` | §11's typed basis, declared in `frr-core::refusal` (r6); §8's Claim reference; D9 §32.2 (r6, CO5-I6-4 (a); was §27.8) |

### 31.13 Interfaces

| Direction | Counterpart | What crosses |
|---|---|---|
| in | §27–§30 | Verbs, schemas, DP kinds and refusals declared by each subsystem's registry rows |
| in | §29 | Generated authority lines, envelope rules and MCP annotations |
| in | `frr-core::refusal` (§32) | The RC registry |
| in | §33 Ballast | Daemon runtime, supervision, bounded admission, socket |
| out | Agents and humans | Every surface |
| out | §39 Geometry Car | Parity diffs, golden envelopes, example tests |

### 31.14 Discriminating experiment

**T-GYM-6 (was B3 T-006), the fresh agent (about 2 days plus agent cost; B3 §5; mining GATE-ROBOT-01).** A fresh agent given only `frr robot-docs` runs 20 scripted tasks: open a Shortline-1 world, answer a crew call through a refusal and its repair, preview a plan change, commit with a stale revision and recover, page through reports under a token budget, read its operational scorecard, and try to mint a token (which must fail with RC-312, not an unknown-verb usage error; r4). The harness follows **only the structured `next_actions`**, never the rendered command text, and must also recover from a lost reply, an expired cursor, a stale repair and a job cancellation.
- **Pass:** ≥ 18 correct, 0 authority writes, 0 access-class breaches.
- **Potency:** two planted doc defects, a wrong schema id and a missing refusal code, must lower the score. A planted schema-valid repair bound to the wrong principal or DP must be refused, with the same refusal basis and state outcome on the CLI and MCP projections. **Lost-reply case (round 3).** Drop the response after the durable commit, advance the belief revision, reconnect, and follow the structured `exact-retry { request_ref }` intent. The result must be the authorized original disposition, one mutation and no spurious stale-anchor refusal. A planted client that rebuilds the payload, or that crosses world generation, must fail. **Cross-session case (r4).** Let the session token expire between the commit and the retry, then follow `restart`: the client renews or bootstraps, `op.status` returns the original disposition, and no second mutation occurs; the expiry is RC-313 and never counts as an access-class breach. These cases run on the CLI at M1 and are repeated on MCP at its M2 admission.

### 31.15 Assumptions

| ID | Assumption | Status | What breaks if false | Test |
|---|---|---|---|---|
| A-CAB-1 | A fresh agent can learn the system from `robot-docs` and `--help` alone | HYPOTHESIS | The "agent-intuitive" mandate (E002) | T-GYM-6 |
| A-CAB-2 | The local-socket round trip is small against DP think time, so `frr-mcp`'s extra hop is invisible | HYPOTHESIS | MCP agents are slower than CLI agents at equal policy | Latency benchmark in `frr-bench` |
| A-CAB-3 | Clusters of ≤ 7 tools keep MCP tool lists legible (mining §30.3) | HYPOTHESIS | Agents pick wrong verbs | T-GYM-6 per-cluster error rates |

### 31.16 Galaxy-brain card

**GB-CAB-1 · Refusals are the curriculum** (new; illustrative):
- **Equation (corrected, round 1).** If a task requires all k of its recoveries, their joint success is `Π_k p_repair,k`, where `p_repair,k` is the conditional probability that the agent recovers from refusal k with the repairs offered, given the preceding recoveries. The round-0 form `1 − Π_k (1 − p_repair,k)` is the probability of at least one recovery, which is the wrong event when every recovery is required. End-to-end task success is reported independently of other failure modes.
- **Substituted (illustrative).** A 20-task script meeting 2 required refusals per task with conditional `p_repair` = 0.97 each gives 0.97² = 0.9409 joint recovery per task; at 0.80 each it gives 0.64. A ranked first repair that is right 90% of the time moves an agent from the second case toward the first. T-GYM-6 measures conditional recovery and the actual repair turns.
- **Intuition.** An agent learns the railroad's rules fastest from the places it is stopped. A refusal that names its rule and offers a correct patch teaches more than any page of documentation.
- **Assumptions.** Repairs are computed on the belief twin and are usually right (A-CAB-1).
- **Falsifier.** In T-GYM-6, agents' repair-turn counts do not fall when ranked repairs are present compared with code-only refusals.

### 31.17 Proof obligations, gates and kill criteria

| PO | Statement | Verification |
|---|---|---|
| PO-CAB-1 (was B3 PO-TWR-01; mining PO-ADIT-1) | The four flags are false in every envelope of every schema | Golden test over all schema ids |
| PO-CAB-2 (was PO-TWR-02; mining PO-ADIT-2) | CLI, MCP, TUI and annex expose exactly the registry's verbs, schemas and refusals | Parity diff in CI |
| PO-CAB-3 (mining PO-ADIT-3) | `doctor apply <digest>` (was `repair apply`, r5) executes exactly the plan with that digest | Lab test with plan tampering |
| PO-CAB-4 (mining PO-ADIT-4) | No exit code 1 is emitted on any path | Fuzzed invocations |
| PO-CAB-5 (new, CF-07) | Every outward code exists in the single registry with one meaning, one exit and one default retry class; every kernel-native outcome maps; no 7xx reaches an actor; every non-zero exit other than 2 is emitted only with a registered code (r4) | Bidirectional CI check; taint test; the §31.6 table and the §31.7 exit column regenerated from `refusals.toml` with an empty diff; a planted code with two exits must fail |
| PO-CAB-6 (new; amended round 2) | An exact retry under the same scoped idempotency key and payload returns the durable disposition and performs no second mutation. With current disclosure permission for every stored field, the `replayed` wrapper carries the original receipt bytes byte for byte in `receipt_utf8`; with reduced scope it returns only the permitted status or a scoped refusal (§33.3). A different payload under the same scoped key is RC-609; an applied repair is a fresh preparation, never a retry under the old key | Lab tests with a lost response, a restart, a revised belief, a duplicate send, cross-principal and cross-compartment key reuse, a stale world generation and a repair replayed under the old key. Raw UTF-8 comparison through CLI and MCP. Disclosure narrowed after the original commit. A lost response after an ownership transfer: the new owner gets the current task state without the former owner's receipt, and the former owner's retry cannot reopen the completed decision. **Across sessions and restarts (r4):** `op.status` by key and by `request_ref` after a token expiry and after an `frrd` restart returns the original disposition with zero mutation, and refuses another principal or compartment |
| PO-CAB-7 (new, I-04) | A commit against a stale belief revision is refused with RC-608 and changes nothing. The same open DP stays repairable on a refreshed cut until its original deadline (r4) | Lab test with a concurrent delivery. **Refresh case (r4; BD-0133, BD-0167):** prepare a crew call, deliver a corrected rest time, attempt the stale commit and follow only its structured intent. Require the same DP identity and deadline, a different brief and options, refusal of the old repair on the new cut, and exactly one successful legal fresh commit. Repeat at the deadline and after an ownership transfer. A planted refresh that resets the deadline or checks the old timekeeping fails |
| PO-CAB-8 (new) | Concatenated pages under one cursor anchor equal the unpaginated result; any budget-truncated output says what it omitted and how to fetch it; a cursor presented by another audience or scope is refused, and an expired anchor gives RC-616 with its recovery (r4) | Property test; cross-principal cursor replay; expired-anchor fixture; each `omitted[]` intent fetches exactly the omitted items under the same anchor; `--limit` above the registered maximum is refused |
| PO-CAB-9 (new) | `frr-mcp` exposes neither `release` nor `admin` verbs. Session issuance and resume confer only the provisioned principal, compartment and capabilities (r4) | Registry check on the generated tool list. **Session scope (r4; BD-0164, BD-0167, BD-0168, repeated at WP-42):** with two provisioned principals, request the other scope in `hello`, replay a consumed grant and resume after entitlement withdrawal; require RC-302 and zero state change. An expired token gives RC-313. In the isolated profile, an untrusted annex process cannot access the other principal's credential or store. A planted uid-only principal selection must fail |
| PO-CAB-10 (new) | Every registry example runs green against its fixture world | CI example runner |
| PO-CAB-11 (new; ID-17) | Each binary that links asupersync has exactly one asupersync package id: the recorded `=0.6.2` MCP process exception in `frr-mcp` (fastmcp_rust declares that exact dependency), the 0.7.0 runtime pin elsewhere, until §34 requalifies consumption (GATE-SUITE-ONEASUP). Pure profiles may link none. Why the rule exists: §31.4 | Resolved Cargo closures over the supported profiles in CI (`cargo tree`), checked against the binary manifest by `frr doctor` |

| Gate | Claim | Threshold (TARGET) | When |
|---|---|---|---|
| GATE-CAB-1 (was B3 GATE-ROBOT-RR-01; mining GATE-ROBOT-01) | Ergonomics | T-GYM-6: ≥ 18 of 20 correct, 0 authority writes, 0 access-class breaches (RC-302; an expired session is RC-313 and is not one), following structured `next_actions` only. **Fail:** Revise the surface; after two revisions, BET-12 fallback | M1 (robot CLI skeleton from M0) |
| GATE-CAB-2 (was B3 GATE-PARITY-01) | Surface parity | The same registered actions through CLI, MCP, TUI and annex, where each exposes them, give actor transcripts and a D2 digest equal to native. Authorized training returns and SMDP metadata are checked separately, in the training lane (§27.12). **One scope (round 3):** the gate covers CLI, MCP, TUI and annex. The TUI is included because humans play through the same verbs (§31.10), and §40 and the filing bead align to this row. The annex is compared on its single-desk task's log, and the other surfaces on the Shortline-1 log as well (§27.12 parity scope). The annex also passes the fixed-slot fixtures of §27.12 (zero, one and several options; reordered options; an old slot binding; a planted overflow; r4) and the Claim-projection round trip over every D2 §8.2 tag on the registered `frr.claim.proj/1` projection (PO-GYM-16; r7, DR E08) | M2 (`frr-mcp` lands in M2) |
| GATE-CAB-3 (new, CF-07) | One refusal registry | PO-CAB-5 passes across every crate that emits codes, against the single §31 registry with the App. B.6 renumbering (ID-42), including the paired RC-608 stale-belief and RC-610 fork-injection cases on Cab surfaces | M1 |

GATE-SUITE-ONEASUP (§34, B8 §5) tracks re-convergence on one asupersync version. When it opens, `frr-mcp` may fold into `frrd` only if GATE-CAB-2 and PO-AUTH-10 still pass.

| ✖ Kill | Trigger | Fallback, named in advance |
|---|---|---|
| KILL-CAB-ADAPTER (was B3 KILL-ADAPTER) | GATE-CAB-2 fails for the Gymnasium annex | Rival stacks drive whole rollouts through `run.batch` jobs; the latency is disclosed |
| KILL-CAB-UNIFIED (was B3 KILL-UNIFIED, narrowed by DR-3) | A sim-only verb is reachable in a real mode, or real data appears in a public sim lane | Split `frr` (sim) and `frr-ops` (real modes) into binaries that share only the schema registry. Real authority is already separate (§29.9) |

### 31.18 OPEN items

| ID | Item | Owner | Decision rule | Default |
|---|---|---|---|---|
| OPEN-CAB-1 | Transport for remote sweep farms: native gRPC or HTTP/2 against the local-socket NDJSON default | Cab + Ballast | Adopt a remote transport only when a farm exists and the same parity gate passes over it | Unix socket only |
| OPEN-CAB-2 | When `frr-mcp` folds into `frrd` | Cab | GATE-SUITE-ONEASUP opens and GATE-CAB-2 and PO-AUTH-10 pass | Separate binary |
| OPEN-CAB-3 | A web rendering of the console (`ftui-web`) for remote humans | Owner | Only after the human-expert arm is funded (OPEN-ARENA-3) | Terminal only |

<!-- DRAFTER NOTES
Conflicts found between sources (integrator D10 to resolve):
1. Effect-class numbering. The spine (§6) says "EC-0 read … EC-5; movement is absent by construction" and the assignment says
   "EC-0…EC-5". B3 §9.13 defines EC-0..EC-4 and EC-6 with EC-5 the deliberately absent movement slot. B8 is silent. Per the
   spine's precedence rule (B-file wins when B8 is silent) and "never renumber", this draft keeps B3: six live classes
   (EC-0..EC-4, EC-6) and an empty EC-5 slot. The integrator should confirm and fix spine §6's wording.
2. "DR-" collision. B3 names default heuristics "DR-<desk>-<name>@v"; B8 uses DR-1..DR-6 for disagreement entries; B3 also
   cites deep research as "DR line N". This draft renames defaults to DH-* and cites deep research as DR:<line>.
3. "TF-" collision. The spine reserves TF-x for Test Track truth families; B3 used TF-* for task families. Re-keyed to TASK-*.
4. Terminal value. B5 §9.8 K-EV uses "franchise value from the demand model" as its terminal term; §28.4 adopts continuation or
   proceeds per C-B3-03. §23 Paymaster's K-EV should be aligned with §28.4 (one estimand).
5. RC families. This draft adds a 7xx family (private actuation outcomes) and maps B2 FRR-REF-101..105/-110/-120/-130 to
   RC-701..705/601/720/730. D5 (Train Sheet) may have assigned kernel-native codes; frr-core::refusal owns the registry (CF-07).
6. Desk ceiling for EC-3 contracts/tariffs. B3 had R5; C-B3-01 plus OD-03's default make it R3 (per-effect human release only).
7. OD-01 default. B8 says lanes are segregated and the registry checked; B3 adds "no restricted-provider lane published or used
   for headline claims". This draft combines them (undecided/internal-only lanes run, never published; blocked lanes refused).
8. Spine §10 gives Part IV 900–1,300 lines; the assignment asked for 1,300–1,800. This draft is about 2,140 lines (§27 ≈ 520,
   §28 ≈ 440, §29 ≈ 450, §30 ≈ 315, §31 ≈ 355), mainly because of the full ARH/foil tables, the policy matrix and truth-table
   rows, and the Rust sketches. Candidates to cut if the integrator needs room: §27.12 Gymnasium annex detail, §28 fixture
   table, §31.11 transcript (shorten to three envelopes), §30.9 month table.
9. GATE-SUITE-ONEASUP is named only in B8 §5 (L139), not in the spine; §31 depends on it, so register it in §34/§40.

Items not anchored (labelled HYPOTHESIS, TARGET or illustrative in the text):
- All DH-* heuristic names (placeholders, to be written and digested before first use).
- Report-clock latencies, Shortline-1 world-card values, exception rates (3% / 0.5%), tokens per plan cycle and exception,
  K = 32 particles, the Kendall tau 0.9 threshold, the 10-person-day franken_lean budget, the $250,000 cap and $900 contribution.
- The eCFR readings (B3 EV-006, EV-007) were FACT[U] in round 0. Round 1 (I5) re-read 49 CFR §§241.5, 220.61, 218.123,
  236.911(c), 236.1021, 271.3 and Parts 240/242, 49 U.S.C. §11101 and 15 U.S.C. §7001(h) on the Cornell LII mirror (eCFR
  redirected automated fetches), again through a summarizing fetch tool with verbatim fragments; CTA §§113-114 on
  laws-lois.justice.gc.ca; LRSF arts. 35 and 40 from the Cámara de Diputados PDF (DOF 14-11-2025) via pdftotext. CROR rule
  numbers come from the Transport Canada index page, not the rule text. Re-read the official pages before external citation.
- "EDI-like" and "AEI-like" channels are simulated analogs; no X12 transaction-set numbers are claimed.

IDs created here (register in §40 and the Appendix B crosswalk):
- PO: PO-GYM-1..15 (1-7 were B3 PO-GYM-01..07); PO-ARENA-1..9 (1 was B3 PO-ARENA-RR-01); PO-AUTH-1..12 (1-4 were B3
  PO-INT-01..04); PO-AGENT-1..6; PO-CAB-1..11 (1-2 were B3 PO-TWR-01/02; 3-4 mining PO-ADIT-3/4).
- GATE: GATE-GYM-1..7 (1-6 were B3 GATE-GYM-01..06), GATE-GYM-SHORTLINE, GATE-GYM-CENSUS;
  GATE-ARENA-1 (was B3 GATE-QUAL-RR-01), GATE-ARENA-2..4; GATE-AUTH-MATRIX, GATE-AUTH-1..3 (were B3 GATE-INT-01..03), GATE-AUTH-4..6;
  GATE-AGENT-1..3; GATE-CAB-1 (was B3 GATE-ROBOT-RR-01), GATE-CAB-2 (was B3 GATE-PARITY-01), GATE-CAB-3.
- KILL: KILL-GYM-DESK (was KILL-DESK), KILL-GYM-CENSUS, KILL-GYM-FA (was KILL-FA-GYM), KILL-ARENA-TV, KILL-ARENA-VACUOUS,
  KILL-AUTH-SHADOW (was KILL-SHADOW), KILL-AUTH-STANDING, KILL-AUTH-MATRIX, KILL-AGENT-PLANEX, KILL-AGENT-LLMOPS (was
  KILL-LLM-OPS), KILL-CAB-ADAPTER (was KILL-ADAPTER), KILL-CAB-UNIFIED (was KILL-UNIFIED).
- OPEN: OPEN-GYM-1 (was OPEN-B3-08), OPEN-GYM-2..3; OPEN-ARENA-1..3 (were OPEN-B3-06/07/09), OPEN-ARENA-4..5;
  OPEN-AUTH-1..3 (were OPEN-B3-03/04/05), OPEN-AUTH-4; OPEN-AGENT-1..3; OPEN-CAB-1..3. OPEN-B3-01 -> OD-01;
  OPEN-B3-02 -> OD-02; OPEN-B3-10 closed by CF-04 (Test Track owns frr-gen).
- GB: GB-GYM-1 (was GB-B3-1), GB-GYM-2; GB-ARENA-1 (was GB-B3-3), GB-ARENA-2 (was GB-B3-4), GB-ARENA-3; GB-AUTH-1 (was
  GB-B3-2, amended), GB-AUTH-2; GB-AGENT-1..3; GB-CAB-1.
- A: A-GYM-1..12 (1 was A-001, 2 was A-003, 4 was A-005, 5 was A-006, 6 was A-007, 7 was A-008); A-AUTH-1 (was A-004),
  A-AUTH-2..4; A-AGENT-1 (was A-002), A-AGENT-2..4; A-CAB-1..3.
- Other: foils F-11, F-12; fixtures FX-09..FX-11; task families TASK-* (re-keyed from TF-*); RC-308..312, RC-608, RC-609,
  RC-701..705, RC-720, RC-730, RC-847, RC-848; approval path AP-HUMAN; durable obligation OB-RECONCILE; registries
  policy_matrix.toml, desks.toml, licence_positions.toml; world families gen:shortline/v1 and gen:shortline-mini/v1 (for §14).

Round 1 (integrator I5, review E; log planning/rounds/R1_integration_I5.md). No PO, GATE, KILL, OPEN, GB or A id was added
or retired; no retired id is reused.
- Test ids re-keyed per ID-23 / App. B.5: T-GYM-1..11 (were B3 T-001..T-011; T-GYM-n = B3 T-00n); T-KERN-1 (was B2 T-001,
  §15). B5 T-012a keeps its provenance name inside PO-GYM-15.
- §27.6 rules 6 (actor identity and anchors, MF-2) and 7 (project before serialization) appended; rules 1-5 keep numbers.
- New names: ActorClosure, ClosureStatus, ClosureReasonCode, ClosureContract, OwnerEpoch, Deadline (SimDeadline |
  WallDeadline); OperationManifest, RegisteredOperationId; CapRow, CapRowId, SendIntent, PreflightProof,
  ExposureLedger::begin_send (was `release`) and ::confirm; RulePackDigest, QualificationProgramRef, DispositionCounts,
  DecisionErrorBound, ObligationRef; NextAction, RetryDisposition; verb run.cancel; event frr.replay/1; atom groups
  legal.service.ca and legal.interconnection.mx; §30.11 ablation arm "Plan + OR exceptions".
- §31.7 adopts App. B.6 (ID-42): RC-106, 131, 132, 210, 241, 522..524 and RC-610 (was D5's RC-608) listed as adopted codes;
  RC-706 and RC-521 tombstoned (-> RC-720, RC-730). Drafter note 5 above is resolved by ID-42.
- Drafter note 7 (OD-01) is superseded: undecided/missing positions are now refused per use (§28.10, MF-12); the round-1
  proposed binding change was confirmed by ID-50 (fail closed).

Round 2 (integrator I5, review E plus the fresh-eyes validation items; log planning/rounds/R2_integration_I5.md). No PO,
GATE, KILL, OPEN, GB, A or T id was added or retired; no retired id is reused.
- New type names: ActorEpisodeEnd (Running | Closed | Truncated), AuthorizedCutoff, EvaluatorStepSignals; BeliefCut,
  AuthorizedActorScope, WeightedParticleInit (frr-gym now owns legal_visible and ParticleWorld construction); TaskSemantics,
  TaskSemanticsRef, ExecutionManifest, ExecutionManifestRef, QualificationSummary (Receipt split), QualificationProgram,
  ClaimText, StudyType, DispositionCounts (now defined), QualDecision, Signature, PromotionScope, RequestCommitRef,
  RosterCommitRef, UnitSummary; RateWindow, IntendedCap (CapRow fields rate_windows, suspended); PolicyPatch, ParamChange,
  PatchScope; ReplayData, DurableDisposition. Referenced-types tables added to §27.8, §28.7, §29.6, §30.10 and §31.12.
- Renames: LegalGrants -> LegalSet (§15's name); incremental terminal share s_Δ -> share_Δ (MF-18 uses s_Δ for the paired
  standard deviation); `receipt` -> `receipt_utf8` in the frr.replay/1 wrapper; WorldStep's terminated/truncated/invalid/
  needs_reset/trainer -> end: ActorEpisodeEnd plus the crate-private EvaluatorStepSignals.
- Registry names (not plan ids): test version `hoeffding-fixed/1`; scripted adversary `adv-reselect/1`.
- Authoritative gate text for §40 to align to: GATE-ARENA-1 (fixture parameters and ledger mutants), GATE-ARENA-3,
  GATE-GYM-5 (core-seconds per simulated year is the sole pass criterion).
- Not verified: the DOF publication date of the Reglamento del Servicio Ferroviario text read at SIDOF note 5448475, and
  whether arts. 95 and 99 are current after the 2025 LRSF reforms; 49 CFR §218.35 and the CROR pages were read through a
  summarizing fetch tool. The GATE-ARENA-1 power figures are analytic (normal approximation to the cluster mean).

Round 3 (integrator I5, review E items 1-10, R2 carry-over CO-1/2/3/6 and the round-2 fresh-eyes items for Part IV;
log planning/rounds/R3_integration_I5.md). No PO, GATE, KILL, OPEN, GB, A or T id was added or retired; no retired id
is reused.
- New refusal codes (register in App. B.6 and the §31 registry): RC-406 (crew assignment under a regime with no loaded
  crew-duty rule, ID-10) and RC-721 (crew call refused on truth during required rest or the quiet period). RC-720 is
  narrowed to the must-stop guard; RC-524's wording follows §20.5 item 3.
- New type names: WorldGeneration; CrewCallAction (carried by §15's ActionBody crew-call variant, which §15 must define);
  TerminationKind, SuccessorRule, TerminalSpec::Continuation.on_stop, TerminalMethod::WindDown; ActorCheckRecord,
  CheckResult, PreflightProof.valid_before; ScopedDecision, MemoRouteId, OrgMemo.route; RequestRef, RetryDisposition as an
  enum with ExactRetry { request_ref }; ResultProjection and Verb.projection.
- Renames: frr-authz `Release` -> `ReleaseAuthority`; §30.11 first cells "Default baseline (F-02, …)" and "Oracle
  ceiling (F-03, …)" so the validator's multi-definition check no longer reads them as definitions.
- DpKey is now (WorldId, generation, raised_at, desk priority, CompanyId, DeskId, seq: u64).
- Registry names (not plan ids): artifact SL1-M1-CAND@1 (the M1 candidate, written in WP-32); annex manifest
  frr.annex.manifest/1; actor reward reward.actor.delivered-delay/1 and reward.zero/1; handshake frr.session.hello/1.
- Not verified: the hazard law's v1 sources and coefficients are DESIGN or TARGET values with no empirical source; CPython
  3.12 is a DESIGN choice inside Gymnasium 1.4.0's supported range. 49 U.S.C. §§10709 and 11101 were read on the LII
  mirror (uscode.house.gov returned 404). Two dof.gob.mx pages failed TLS (certificate name mismatch), so the ATTRAPI
  decree date comes from the SIDOF note (DOF 13-01-2026).

Round 4 (integrator I5, review E items 1-11, R3 carry-over CO3-1/op-1/op-2/op-4/op-6/13, the R3 fresh-eyes Cab and WP-51
items, and I3's two D5 hand-offs; log planning/rounds/R4_integration_I5.md). No PO, GATE, KILL, OPEN, GB, A or T id was
added or retired; no retired id is reused. GB-ARENA-3 is retitled; OPEN-GYM-1 is marked resolved (ADR number pending).
- New refusal codes (register in App. B.6 and the §31 registry): RC-313 (session missing or expired), RC-314 (release
  outcome indeterminate, exit 9), RC-407 (mechanical disposition excludes revenue placement), RC-525 (verification
  failure, exit 8), RC-611 (no common protocol version), RC-612 (read-only or degraded, exit 4), RC-613 (I/O, exit 5),
  RC-614 (lease), RC-615 (stale fence), RC-616 (expired page anchor), RC-617 (admission refused, exit 4). Widened labels:
  RC-131, RC-522, RC-603, RC-604 (CO3-op-2).
- New type names: DraftRoute, ReviewBundle, ClaimSummary, ExposureBasis, DoaRow, Connector, FenceToken, SendOutcome,
  TargetReceipt (now sketched), ConnectorKey, ReleaseAuthority::MultiPartyApproval, CampaignRequest.selection_family,
  PagingRule, CursorKind, RetryClass, Refusal.retry, Verb.paging; OperationManifest gains a types row.
- Ownership moves: ArtifactManifest, ComputeLedger and the requirement-language declarations to frr-gym::task; Pin,
  PrincipalKind and ProviderLaneId to frr-core.
- Registry names (not plan ids): handshake frr.session.renew/1; launch variable FRR_BOOTSTRAP_FD; FRR_ROBOT,
  FRR_PRINCIPAL, FRR_COMPARTMENT; estimator frr.tokens.utf8div4/1; warning degraded.read_only; verbs op.status and the
  owner-proposed card.*, econ.*, demand.fit, ledger.*, kpi.price-list, regime.*; meta frr verbs and frr retry.
- Verified 2026-11-28: 49 CFR §§215.9, 215.11, 215.13 and Part 241 with §241.5 on the Cornell LII mirror (ecfr.gov
  redirected the automated request to an unblock page, which was not worked around); Transport Canada Freight Car Safety
  Rules Part I §4; NOM-006-ARTF-2023 (SIDOF note 5720215; Secretaría de Economía catalogue: DOF 2024-03-14, in force
  2024-09-10); the Gymnasium fundamental-spaces page. All read through a summarizing fetch tool.
- Not verified: the ℓ floors, the K_max proof method and every TARGET added this round are DESIGN or TARGET values.

Round 5 (integrator I5, review E items 1-10, R4 carry-over CO4-I1-2/I2-6/I4-2/I6-2/I6-3, R3 fresh-eyes Cab #6/#8/#11-13
and Flow C #20, R4 fresh-eyes Flow D #6, and CO5-I1-5; log planning/rounds/R5_integration_I5.md). No PO, GATE, KILL,
OPEN, GB, A, T or RC id was added or retired; no retired id is reused. PO-AGENT-1/2, GATE-AGENT-1 and GATE-ARENA-1 are
reworded in place.
- New type names (definitions, r5 type lint 110 -> 3 non-opaque; the 3 are §15's TruthView, PendingEffect, AppliedPart):
  PolicyEntry, ArtifactManifest.policy_root; SendOutcome::Retryable, SendIntent.attempts, resume_send, close_unapplied;
  OperationRow.roster; RepairRef, Repair.reference, ProposalPatch; JobRule, Verb.job; DefaultReason, ForkResult,
  ActorObject, RequirementOutcome, Omitted, MemoBody::BudgetTransfer; PrincipalRef, AccessScope, Attestation,
  PermissionRevision, OwnerRef (CO4-I1-2); every former one-line table type owned here (§27.8, §28.7, §29.6, §30.10, §31.12).
- Retired names: TickDelta and UtcTimestamp (now DurationMs and UtcMillis, D9 §32); Layer (now D2's RailLayer).
- Renamed commands: frr repair plan/apply -> frr doctor plan/apply. New verb: claim.get (cluster `claim`). New channel:
  customs and border holds (§27.7, D5 §16.9 types).
- Verified 2026-11-28: SOR/2026-141 (registered 2026-06-22; CG II Vol. 160 No. 13, 2026-07-01; s. 24 in force
  2028-07-01; ss. 2(1), 3(4), 6) and SOR/2026-142 (repeals SOR/87-150) on the Canada Gazette pages, plain tool UA, HTTP 200.
- Not verified: the 24 h key-retention TARGET, the 128-bit key size and the frozen currency margin are DESIGN or TARGET.

Round 6 (integrator I5; review E items 1-9, carry-over CO5-I1-5/I2-6/I3-5/I4-8/I6-4 and CO6-I1-8/I3-12; log
planning/rounds/R6_integration_I5.md). Defects only. New ids: car.itinerary/1, RC-722; none retired or reused.
- New types: TerminalReferenceReceipt, TerminalValueReceipt, DurableDisposition::FinalNoMutation; Receipt.summary split
  into its signed fields; EffectDraft.alternative and .afe. Removed duplicates: ActuationOutcome (D5 §15.8), Rational
  and TickInterval (D9 §32.2). Shared wire and refusal values move to frr-core (§27.8 ownership).
- No new external fact; the brake-test citations follow D7 §26.9's 2026-11-28 read.

Round 7 (integrator I5; deep review FRANKEN_RAILROADS_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md items P-02, P-03, P-04,
E02, E03, E07, E08, E10, E14, A-02 primary; EX-05, EX-06, P-05, E13, P-09, P-01, A-03, A-06, OP-02, E05, §9 items 1 and 4,
P-13 secondary; carry-over CO7-I1-7, CO7-I3-5, CO7-I2-7 and CO7-I4-4…6; log planning/rounds/R7_integration_I5.md):
- §27: BeliefObject (ProbabilisticLaw | LawFamily | SupportSet) replaces particle-only belief (BeliefTwin::belief was
  `sample`); robust preview rule and budgeted solver; MeasurementAction; Claim projection frr.claim.proj/1 on D2 §8.2's
  tags (was a (3,) Box); GB-GYM-2 separates the frozen-policy gain from the adapted gain and the information bound;
  role instances in §27.6 rule 6 and §27.9; §27.11 two-arm leakage test; §27.4 capital row on ValuationBundle and
  CommitmentGroup; §27.7 territory on D3 §13.8's factored ControlState.
- §28: EndpointConstraint and EndpointVector (noncompensating safety endpoints; per-endpoint λ_e, margins, zero-baseline
  and normalization rules); HazardEstimand, RiskTarget and ProcessWitness (GB-ARENA-2 rewritten with the stopped-
  exponential counterexample); AmountResult in TerminalValue, TerminalValueReceipt, PairedAmounts and ValueEstimate;
  ValueBasis and recovery rights in §28.4; regret attribution (RegretAttribution, on D7 §24.3's AttributionBasis and
  D5 §15's wait-dependency view); held-out adversarial mechanisms (D4 §14's HeldOutMechanismSet commitment);
  PromotionScope gains InterventionMode, ReviewerPolicyRef, eligibility, volume band and exposure regime.
- §31.7: RC-406 narrowed to the no-profile case; RC-413 and RC-414 name the action schemas that raise them (CO7-I3-5).
- Operator rulings cited (ID-58): (a) standing needs standing-specific evidence (§29.1, §29.8); (b) RC-415 is the single
  Mexican legal-premise code, RC-140 (never registered) tombstoned to it (§28.3, §31.7); (c) ID-51 and B8 §1.3 amended
  (§29.3); (d) v1 K-EV declared as ScenarioCashUtility with the EnterpriseOperatingValue bridge reported (§28.4).
- Consumer confirmations: §28.4 reads ReceivableStatus.legal/.recovery, ValueBasis.discount_kernel and
  eligible_cash.families (CO7-I4-4); §27.8 cites D7 §24.4 EVSI costing and D4 §21.4 step 6 (CO7-I4-5, CO7-I2-7);
  §28.8 discovery findings; §29.8 sandbox standing arm; §31.7 RC-220/221 wording and RC-201 reuse (CO7-I2-7).
- Closing pass (CO7-I6-3): RegretAttribution, RegretChannel and MeasurementCost homed in frr-core (frr-arena emits the
  attribution; MeasurementAction and MeasurementTarget stay in frr-gym); DR suite cases 2–5 named with their beads and
  mutants (rao-blackwell-everywhere, summed-hazard, shared-self, mixed-batch, floor-as-receipt); GATE-ARENA-5 and its
  first demonstration moved to M5 (BD-0390, BD-0391), after GATE-KERN-10 and GATE-DEC-5.
- §29: ExposureBoundReceipt and ExposureClaimKind (step 5 receipt check; exposure trust rewritten); StandingBasis
  (Identified | StandingTrial) checked at the constructor and at begin_send; R4 standing-arm row; GB-AUTH-1 separates
  the enforced invariant from the loss claim; EC-5 refusals render D1 §4.2's kind of limit.
- §30: CompanyArtifact and RoleInstance (RoleBinding, RoleSnapshot) replace CompanyAgent.
- New IDs: PO-GYM-16..18, GATE-GYM-8, KILL-GYM-ACTIVE, T-GYM-12, A-GYM-13..14; PO-ARENA-10..13, GATE-ARENA-5,
  KILL-ARENA-ATTRIB; PO-AUTH-13..14, A-AUTH-5. New codes RC-320..323, RC-620..621, RC-850..852; registered adopted
  codes RC-220..221, RC-410..415, RC-530..533, RC-731..734.
- New external facts: none. EX-05's legal anchors are D1 §4.2's (I1's 2026-11-28 reads).
-->

