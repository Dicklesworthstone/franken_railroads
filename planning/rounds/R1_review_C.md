# Review round 1, slice C: §15 Train Sheet, §16 Trip Plan, §17 Hump, §18 Section Gang, §19 Rail Mill, §20 Extra Board

| # | Title | Kind | Impact | `PLAN_round0.md` lines affected |
|---:|---|---|---|---|
| 1 | Implement FRA’s published duty-tour interpretation | domain | high | 6123–6156, 6280–6286, 6316–6320 |
| 2 | Commit each event atomically against its executing key | architecture | high | 3661–3681, 3713–3722, 3746–3751 |
| 3 | Reserve the receiving track before committing the movement | architecture | high | 3837–3864, 4962–4971, 5518–5521 |
| 4 | Derive movement deadlines from individual duty and feasible stopping plans | correctness | high | 3985–3994, 4394, 6177–6195 |
| 5 | Bind plan approval to the checked inputs and the incumbent revision | architecture | high | 4633–4648, 4708–4724, 4863–4864 |
| 6 | Certify full-model bounds and isolate solver dependencies | correctness | high | 3754–3756, 4651–4674, 4869–4873 |
| 7 | Preserve stochastic identity when branches create different entities | correctness | high | 4004–4043, 4050–4066 |
| 8 | Compile conservative timing bounds and replay dynamic table changes | correctness | high | 4125–4145, 4485–4486, 4527 |
| 9 | Use one duty record with jurisdiction-specific projections | domain | high | 6060–6061, 6139–6145, 6160–6174, 6317–6318 |
| 10 | Account for rail exposure at the crossing that incurred it | architecture | high | 4315, 5269, 5467–5471, 5623 |
| 11 | Preserve the original service promise and separate placement from custody | feature | high | 4619–4622, 4756–4767, 4789, 5008–5010, 5040 |
| 12 | Qualify yard decisions with mechanism tests and complete inventory | test | high | 4241, 4986–4987, 5042–5072, 5119–5122 |
| 13 | Make rail material delivery verifiable at the specimen and query level | test | medium | 5855, 5887–5892, 5942–5946 |
| 14 | Qualify planning shortcuts by selection regret and admit real benchmark leads | test | medium | 4796–4811, 4872–4874 |
| 15 | Budget the integrated workload and apply the binding trace and runtime rules | consistency | high | 3548–3551, 3737, 4263–4269, 4288–4304, 4390 |

The hunks quote the round-0 plan. D5 owns §§15–17 and §20, and D6 owns §§18–19. Line ranges refer to the original integrated plan. The proposed gates and test fixtures are design changes. Repository checks establish source contracts, and primary-source checks establish the cited regulatory or reporting facts.

## 1. Implement FRA’s published duty-tour interpretation

**Explicit amendment to integration decision ID-28, item 2.** Preserve item 1’s 276-hour accounting. Replace item 2’s literal reading of the 30-hour cap as a software rule with FRA’s published interpretation. In its example, 11½ hours on duty followed by 3 hours of final-release deadhead and waiting contributes **2½ hours** to the 30-hour cap. Round 0 leaves the under-12-hour case open and supplies no corresponding test. A policy could consequently look cheaper by routinely relieving crews just short of 12 hours and shifting the delay into transportation. FRA also retained the fresh-start interpretation of the prior 24 hours and defined consecutive days using elapsed time after final release. Those choices matter for broken service and for starts on opposite sides of midnight. [FRA final interpretations, 77 FR 12408, §§IV.A, IV.B, V.D.1](https://www.govinfo.gov/content/pkg/FR-2012-02-29/html/2012-4732.htm), [49 U.S.C. §21103](https://uscode.house.gov/us/usc/119-124/t49/s21103/), [49 CFR Part 228](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol4/xhtml/CFR-2025-title49-vol4-part228.html)

Pin the agency interpretation as a separate Rule Book instrument with its effective date. The useful oracle has three outputs for the same tour: 14½ hours toward US-A1, 2½ hours toward US-C1 before any qualifying exclusion, and 2½ hours of US-C4 additional rest. Run it alongside a tour that straddles the month boundary, an interim-release case and a qualifying direct delay. An exception, a recorded exceedance and a timely report discharge distinct obligations. Update the §26 interpretation pin, §42 open-item index and T-KERN-14 fixture manifest when adopting the ID-28 amendment.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ §20.4 US instance
-**The US instance (FACT; 49 U.S.C. §21103, LII text read 2026-11-27).**
+**The US instance (FACT for the statute and published FRA interpretation; DESIGN for the reducer).** Pin 49 U.S.C. §21103, 49 CFR Part 228 and the applicable FRA interpretation as separately versioned instruments in §26. [FRA final interpretations, 77 FR 12408](https://www.govinfo.gov/content/pkg/FR-2012-02-29/html/2012-4732.htm)
@@ §20.4 US clause table
-| US-A3 | At least 10 consecutive hours off duty during the prior 24 hours | (a)(3) |
-| US-A4 | After starting an on-duty period on each of 6 consecutive days: 48 consecutive hours off at the home terminal. A seventh day only if the sixth day's final period ended away from home, then 72 h at home. Collective bargaining, pilot programs and waivers can vary this. | (a)(4) |
-| US-B | Duty starts at report and ends at final release. Deadhead to an assignment is on duty; deadhead from it to final release is limbo. Interim rest away from a designated terminal, or under 4 h at one, is on duty. Interim rest of at least 4 h with food and lodging is not on duty when a casualty, track obstruction, act of God, or unforeseeable derailment or major equipment failure prevents reaching the designated terminal. | (b)(1)-(7) |
-| US-C1 | No more than 30 h per calendar month spent "waiting for deadhead transportation" or "in deadhead transportation from a duty assignment to the place of final release, following a period of 12 consecutive hours on duty", "not including interim rest periods". It was 40 h in the first year after enactment. | (c)(1) |
+| US-A3 | Check 10 consecutive hours off in the 24 hours before a fresh tour begins. Within the resulting 24-hour tour window, enforce both the consecutive and broken-service duty budgets under FRA's fresh-start interpretation. | (a)(3), FRA IV.A |
+| US-A4 | A new start within 24 elapsed hours of the prior final release continues the series. After six consecutive days require 48 hours off at the home terminal. Apply the statutory return-home, qualifying agreement, pilot and waiver branches on their own evidence. A permitted seventh day requires 72 hours at home under the applicable branch. | (a)(4), FRA IV.B |
+| US-B | Preserve report, release from assignment, interim release and final release. Deadhead to an assignment counts as duty. Final-release deadhead is limbo. A qualifying interim release at the designated terminal suspends accrual without starting a new tour. For an alternative location under (b)(7), evaluate the stated cause, duration and facilities. Count short or nonqualifying interim periods as required. | (b)(1)–(7), 49 CFR §228.5 |
+| US-C1 | For the 30-hour calendar-month cap, accrue the waiting and final-release deadhead portion after 12 elapsed hours of the duty tour, excluding qualifying interim release from the tour clock, under FRA's published interpretation. Split charged intervals at calendar-month boundaries. Preserve the historical 40-hour rule only for its dated effective window. | (c)(1), FRA V.D.1 |
@@ §20.4 interpretation flags
-**Interpretation flags (OPEN, not FACT).**
-- Two readings need FRA interpretation, and the verifier carries both as declared variants until resolved (OPEN-CREW-5):
-  - how "following a period of 12 consecutive hours on duty" in (c)(1) applies when on-duty time ends below 12 h;
-  - which yard roles fall within §21101(5).
-- Results report which variant they used.
+**Interpretation flags (DESIGN / OPEN).**
+- Use FRA's published freight interpretation as the default for US-C1. Retain the literal reading only as a labelled sensitivity and planted verifier defect. Yard-role applicability under §21101(5) remains OPEN-CREW-5. Report the legal instrument and any scenario variant.
+- T-014 reproduces FRA's 11.5 h duty plus 3 h limbo example, a qualified interim release, a calendar-month rollover, and fresh tours starting immediately before and at the 24 h final-release boundary. A qualified US-C2 exclusion applies to the cap branch while US-C4 additional rest remains due. Record any applicable excess-service report obligation and its discharge.
@@ §20.11 GB-CREW-3
-**GB-CREW-3. Limbo time costs rest and, after a 12-hour duty, a capped monthly budget.**
+**GB-CREW-3. Limbo time costs rest and can consume a capped monthly budget even after a shorter duty period.**
@@ §20.11 example
-  - The first case's treatment under (c)(1) is an interpretation flag (OPEN-CREW-5).
+  - In the first case, 1.5 h also accrues under US-C1 before any applicable US-C2 exclusion. The full 2.0 h accrues toward US-A1.
@@ §20.13 open items
-| OPEN-CREW-1 (was B2 OPEN-5) | Time zone of the HOS calendar month and the definition of a day boundary | Extra Board + Rule Book (§26) | eCFR 49 CFR 228 plus FRA interpretations; 2 hours | Home-terminal local time, flagged |
+| OPEN-CREW-1 (was B2 OPEN-5) | Time-zone basis for the US HOS calendar month | Extra Board + Rule Book (§26) | Check the regulation and carrier timekeeping basis with a cross-zone month boundary fixture. The US-A4 elapsed day follows FRA IV.B. | Home-terminal local month, labelled synthetic pending review |
@@ §20.13 role coverage
-| OPEN-CREW-5 | Interpretation of US-C1 "following a period of 12 consecutive hours on duty"; which yard roles fall within §21101(5) | Rule Book | FRA interpretations under 49 CFR 228 | Both variants carried; conservative variant default |
+| OPEN-CREW-5 | Which yard roles fall within §21101(5) | Rule Book | Check covered activity and mixed service under 49 CFR Part 228 and effective FRA interpretations | Conservative synthetic coverage, with the role basis reported |
```

## 2. Commit each event atomically against its executing key

The frontier fixes the original ordering defect, but the handler signature lets a handler change the world before a fallible scheduling request, overflow check or invariant check. A valid predecessor at tick `t−1` also cannot be the reference for a handler executing the first event at `t`. A child scored against that predecessor can land behind its own parent. The queue monitor can detect this eventually, while the world may already contain the parent’s partial writes. The same gap matters at the actor boundary. A delivery in `Observe` and a later `Decision` need a precise information cut when additional deliveries land between them.

Give a handler an event-local transaction over touched state. Commit the world delta, queue changes, keys, usage and staged reports together. The transaction can use a staged delta or undo journal and need only touch the affected records. Preserve the sealed snapshot, world-as-parallel-unit and B8’s monotone frontier. Extend GATE-KERN-3 and §36’s resumability witness with cancellation and fault injection immediately before commit.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ §15.4.3 key assignment
-**DESIGN.** The world stores `Frontier { last: EventKey }`, the key of the last committed event. Every key the kernel assigns is strictly greater than `last`. Handlers do not choose keys. They request `(t′, phase′)`, and the kernel assigns the key by this rule:
+**DESIGN.** The world stores the last committed key. Before dispatch the kernel verifies `executing_key > last`. Assign a handler's children against `executing_key`. Assign external insertions against the committed boundary. Use an explicit empty frontier at initialization. Handlers request `(t′, phase′)` and the kernel assigns the key by this rule:
@@ §15.4.4 report and decision cut
-- `run_until` stops at a `Decision`-phase event when the report sink has raised a decision point (DP) (§15.8). The returned `Boundary` carries the frontier.
+- A committed report delivery can schedule a forward `Decision` event. `run_until` returns after committing that event. Its boundary carries the frontier and pins each DP to the principal's delivered belief revision at that boundary. Answer retries use that DP identity and the §31 idempotency contract. A fault or budget boundary cannot expose a provisional delivery or DP.
@@ §15.5 handler interface
-    fn apply(w: &mut World, ev: &Event, fx: &mut Effects) -> Result<(), KernelFault>;
+    fn prepare(view: &EventView, ev: &Event, txn: &mut EventTxn) -> Result<(), KernelFault>;
 }
+// EventTxn owns staged writes to touched state and the Effects below. Only the
+// kernel can commit it. Preflight keys, counters, caps and touched invariants.
@@ §15.4.7 independent monitor
 **DESIGN (PO-KERN-4).** A `FrontierMonitor` in `frr-harness` subscribes to the commit stream and asserts `key_n > key_{n-1}` for every commit. It shares no code with the queue or the key-assignment function.
+
+**DESIGN.** Commit the consumed event, touched state, child keys, origin counters, usage, staged observations and frontier as one unit. The report sink reads committed deliveries only. In T-012 plant a first event at a new tick that requests a same-tick earlier-phase child, then a handler that stages a custody write before emitting an invalid child. The first child must land in the next round of its parent. The second transaction must leave the prior canonical checkpoint, queue and published outputs intact and yield an invalid private run receipt. Exercise cancellation and restore at that prior checkpoint.
```

## 3. Reserve the receiving track before committing the movement

§17 currently grants a train into a yard and assigns its receiving track later. Two requests can both appear legal against a view with one remaining track. A related race at a work window can open a possession while a train still occupies one of its spans or holds an approach lock. Event phase order establishes which event wins. It does not prove the winning event checked all the resources it needs. A single ownership contract also gives agents a more useful answer than generic congestion: for example, a delivered report can identify a receiving track short by a measured length or a work window waiting for tail clearance.

Use one kernel reservation transaction for the resources needed by an individual move, cut or possession. The planning crates still propose their own work. Include disjunctive waits in the progress oracle so a wait-for cycle with another viable receiving track or a scheduled, independent unlock remains distinguishable from the closed ring in FX-KERN-4. Maintain changed-resource wait indexes and keep the full scan in the harness.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ §15.7 clearance reservation
-pub struct ClearanceReservation { pub unit: UnitId, pub for_train: TrainKey }   // two-phase reserve then commit, as kernel data
+pub struct ClearanceReservation { pub unit: UnitId, pub for_train: TrainKey, pub grant: GrantId }
@@ §15.7 grant checks
-4. **PTC and windows.** No unit in the request lies in an active work window or beyond a PTC-enforced limit.
+4. **PTC and windows.** Check the simulated enforcement envelope and current restriction revisions at entry. In one transaction acquire the move's route conflicts, physical track slot and usable clearance or receiving capacity. Acquire a cut's downstream space, crew, engine and lead where its declared operation requires them. Revalidate the reservation at use. Tail clearance or a typed cancellation releases only claims still owned by that grant. Expiration of an unused reservation releases no occupied track.
+
+**DESIGN.** The legal set lists individual candidates against one view. Joint use requires conflict checking against the accumulating transaction or serialized private rechecks. Progress diagnosis uses resource quantities, alternative requests and independent scheduled releases. A wait-for SCC supplies a candidate for the bounded oracle. Certify blockage only when every admissible escape is blocked in the declared scope. Report `Unknown` above the scope cap and retain periodic independent checks even when no grant occurs.
@@ §17.4 receiving-track phase
-- A train granted into the receiving yard at t is therefore assigned a receiving track at the same tick. If the receiving yard is full, the train is held on the main.
+- Before a receiving grant commits, §15 reserves a named receiving track with sufficient usable length and the associated approach resources. The Yard phase consumes that reservation and records assignment. An unserved inbound retains its current approach occupancy. The same rule covers pull and assembly destinations.
+- PO-YARD-2 includes two simultaneous inbound requests for one track, a free but too-short alternative, and a scheduled independent clearance. Check one successful grant, exact held length and an auditable hold cause. Mutate the implementation to assign after grant and require fixture failure.
@@ §18.6 possession activation
 **DESIGN** Inspections, grinding, relaying, stabilization, turnout work and bridge work each carry a physical scope and a directed effect on supported track. A program can change both running capacity and the feasible use of yards, routes, crews and power. Track time includes approach, setup, clearances and release activities represented by the world. A work overrun occupies or closes resources until a valid simulated release. An interrupted job changes condition and emits costs only for its completed scope. Replay and retries identify that scope through immutable work completion IDs.
+
+**DESIGN** A requested window may fence new conflicting simulated entries under the declared plan. Start work only after §15 atomically grants the possession against actual clearance and protection. Keep committed occupancy until the tail clears. If clearance is late, the schedule waits, shifts or becomes infeasible under its declared policy. PO-MOW-3 races a possession against a late tail release and a different overlapping restriction. An overrun retains protection until its own release.
```

## 4. Derive movement deadlines from individual duty and feasible stopping plans

`on_duty_since + limit` ignores the more restrictive employee, accumulated duty, a projected mandatory-service limit, qualification expiry and the scope of an emergency provision. “Stop in place” also hides braking and securement time. A scheduled movement can straddle a deadline, and an event in `Movement` can precede the `Crew` event at that same tick. An independent verifier reading only closed intervals can miss both until the next state change.

Compute a conservative stopping and securement envelope at admission and again on consequential changes. Keep the operating deadline separate from the final-release deadline and classify actual work independently of the physical stop. FRA explicitly distinguishes legitimately waiting for transportation from performing securement duties on a train after the duty limit. A disruption that invalidates the simulated plan should leave a physical and duty record for evaluation. [FRA securement final rule, hours-of-service discussion](https://www.govinfo.gov/content/pkg/FR-2015-08-06/html/2015-19002.htm)

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ §15.9 crew step
-2. **Schedules a must-stop deadline, not an alarm.** For each on-duty crew it keeps `deadline = on_duty_since + max_on_duty (+ any active emergency allowance)`.
-   - The private legal-set check refuses any movement that cannot be completed to a stopping point, with securement, by the deadline (RC-706).
-   - At `deadline − securement_time` the train stops where it is if it has not already stopped clear.
-   - A train can always stop in place (A-KERN-10), so the guard is always satisfiable. A stop on the main is a real consequence: the train occupies its unit until relieved.
-3. **Moves the crew to limbo correctly.** Time awaiting or in deadhead transportation to final release is neither on duty nor off duty (§21103(b), (c)). The relief crew's deadhead *to* the train is on duty for the relief crew.
+2. **Admits a movement with a feasible stopping envelope.** Extra Board returns activity-specific limits for each required employee from the actual tour, duty balances, applicable rule version and exception evidence. Use the earliest binding limit for the relevant operation. Include braking and the remaining required work of the outgoing crew.
+   - Check a conservative time to a permitted stop and a viable securement or relief plan before committing a grant. Recheck at movement entry and at any event invalidating its assumptions. A same-tick movement cannot outrun its deadline by sorting before the Crew phase. Private deadline outcome uses RC-720.
+   - When the plan changes, retain physical occupancy until actual clearance. If an exogenous disruption defeats the admitted envelope, execute the declared simulated response and record realized motion, work and applicable violations. Preserve their private evidence for scoring and deliver reports on their own clocks.
+3. **Classifies subsequent activities under the applicable regime.** In US train service, qualifying waiting and deadhead to final release are limbo. Actual securement by the outgoing crew is duty. The relief crew's deadhead to the assignment is its own duty.
@@ §15.20 stopping assumption
-| A-KERN-10 (new) | A train can always stop in place, so the must-stop guard is satisfiable | Rule data review. State limits on blocked grade crossings, and stops on bridges or in tunnels, are **HYPOTHESIS** constraints not yet modeled. | The must-stop guard plans earlier stopping points; crossing-blockage rules become rule data (§26) |
+| A-KERN-10 (new) | The admitted braking, stopping, securement and relief envelope is conservative for the declared scenario class | Compare conservative bounds to the micro oracle on a long consist under a late restriction. Evaluate any location constraints only under admitted rule data. | Admit shorter moves, earlier stops or scheduled relief. Keep unresolved operating support explicit. |
@@ §20.5 guard and verification
-2. `plan::deadline` gives the must-stop tick. The kernel's private legal-set check refuses movements that cannot end, secured, by that tick (RC-706). The train stops in place at `deadline − securement` (PO-KERN-18).
-3. `verify::verify` runs online at every `Crew` phase and offline in the harness.
+2. The guard returns a start decision, activity-specific deadlines and their clause witnesses for each required employee. Train Sheet couples them to the movement envelope in §15.9. Check projected mandatory activity through final release where the clause counts it.
+3. `verify::verify` independently consumes actual activity transitions and the open interval through the evaluated tick. Schedule due checks even in an idle world. Check the incremental verifier against a full-log replay in the harness.
@@ §20.5 T-014 extension
   - with an active qualifying US-D exception for a relief-train crew, the same continuation must pass.
+
+- Add a two-member crew whose limiting member has exhausted an earlier binding budget, a regular crew near a wreck that does not qualify for US-D, a deadline and movement at the same tick, and a late disruption requiring relief. The fixture must fail a mutant that checks the average member, attributes securement to limbo or waits for the next closed interval.
```

## 5. Bind plan approval to the checked inputs and the incumbent revision

The current `CheckReceipt` binds a world and a view kind. Two different snapshots of one world can have the same identity and view kind while disagreeing on live resources or on the plan already in force. A previously checked draft can therefore overwrite a newer one at its future effect time. The payload also contains its certificate, whose `plan` digest and subsequently filled `execution` field create ambiguity about what was checked. This is especially costly for agents that prepare alternative plans in parallel and retry after a timeout.

Hash a canonical proposal body and let immutable check and execution receipts refer to it. Use an explicit expected-incumbent revision and planned activation time. At effect time keep in-flight commitments attached to their issued versions until a valid migration. Give the actor an independently checkable, belief-scoped proposal receipt and a normal delivery path for the later activation outcome. This extends CF-02 and gives §30’s `PlanArtifact` one implementable owner.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ §16.4 certificate identity
-pub struct CheckReceipt { pub checker: CheckerVersion, pub plan: PlanDigest, pub world: WorldIdentity,
-                          pub view: ViewKind /* Truth | Belief(principal) */, pub passed: bool, pub violations: Vec<Violation> }
+pub struct CheckReceipt { pub checker: CheckerVersion, pub plan: PlanDigest, pub world: WorldIdentity,
+                          pub input: CheckInputDigest, pub expected_incumbent: PlanVersionRef,
+                          pub activation: Tick, pub view: CheckViewRef /* truth checkpoint or principal + delivered belief revision */,
+                          pub passed: bool, pub violations: Vec<Violation> }
@@ §16.4 certificate contract
 **Why `frr-plan::schema` is split from the solvers (DESIGN).**
+
+- `PlanDigest` hashes the canonical proposal body including its expected incumbent and activation policy. `PlanArtifact` references that body and immutable receipts. The check input pins the relevant network, rule, resource and delivered-fact revisions. Execution evidence references the exact issued artifact, comparator, scenario manifest and evaluation run. A later execution receipt leaves the checked proposal digest stable.
@@ §16.7 commit
-   - `decide.commit` publishes a `PlanArtifact` (B3 S-9). Its `OperatingPlan` is adopted by a `PlanAdopted` event at `InfraChange` at the declared effective tick. This is strictly forward of the frontier (§15.4.3) and never retroactive (PO-PLAN-8).
-   - Cars released after adoption get trip plans under the new plan. Cars in flight migrate by a declared rule (keep, or re-plan at the next yard).
+   - `decide.commit` records the accepted `PlanArtifact` and schedules an activation attempt strictly forward at `InfraChange`. At that point compare the expected incumbent and recheck affected truth dependencies and transition invariants. Commit `PlanAdopted` and switch versions atomically on success. Otherwise retain the incumbent and record a private stale or infeasible activation. Deliver outcomes under CF-02. A repeated submission of the same action reuses its receipt and schedules no second activation.
+   - Cars released after adoption get new-version trip plans. Pin dispatched service runs, reservations and in-flight legs to their issued versions. Change them at a declared migration boundary with recorded dispositions for each affected commitment. A migration preserves the original service promise and attempt history (§16.8).
@@ §16.14 adoption proof
-| PO-PLAN-8 | Plan adoption is never retroactive | Frontier check (PO-KERN-5) |
-| PO-PLAN-9 | Every published plan carries a passing `CheckReceipt` on truth or on the declared belief view | Publication refusal test |
+| PO-PLAN-8 | Adoption is strictly forward, atomic, conditional on the incumbent revision and idempotent | Race two future replacements of the same incumbent across snapshot/restore. Exactly one may replace that revision. Include duplicate delivery and an incompatible in-flight reservation. |
+| PO-PLAN-9 | Every published artifact has a passing receipt for its exact body, activation and declared check inputs | Mutate body, view revision, incumbent and activation independently. Pair equal-delivery worlds with different hidden activation feasibility until authorized disclosure. |
```

## 6. Certify full-model bounds and isolate solver dependencies

Two independent failure modes can make a solver green while the operating plan is wrong. First, the LP optimum of a restricted column pool is generally an **upper** bound on the full LP’s optimum in minimization. A restricted model with a service costing 100 can report a zero gap while an omitted feasible service costs 60. `fsci-opt::milp` reports bounds for the model it receives. The checked `network_simplex_int` API returns status, cost and indexed flows, with no dual potential field. A residual-network check can certify the simple flow; coupled lengths, car types, pool eligibility and window constraints need a suitably expanded or constrained formulation and its own proof. [Column-generation pricing and lower-bound formulation](https://pubsonline.informs.org/doi/full/10.1287/opre.2023.0398), [Network simplex result and API](/Users/jemanuel/projects/franken_networkx/crates/fnx-algorithms/src/network_simplex_int.rs:69), [MILP contract](/Users/jemanuel/projects/frankenscipy/crates/fsci-opt/src/lib.rs:1686)

Second, `frr-plan::schema` is a Rust module, and a Cargo feature on the enclosing crate can be unified across normal dependencies. The §44.5 callback solves the cycle. It does not enforce PO-KERN-2 in a binary that links both solver and kernel. **Proposed amendment to the spine §8 crate map and ID-31’s module split.** Make `frr-plan` the solver-free schema and checker crate, and put engines and decomposition in one downstream `frr-plan-solve` crate. This adds a package boundary to enforce the stronger binding purity requirement. Keep the injected `ReplayOracle`, current algorithms and user-facing commands. Update §§34–35, §44.5 and BD-0095 with the package-level check. [Cargo feature unification](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification), [fsci-opt manifest](/Users/jemanuel/projects/frankenscipy/crates/fsci-opt/Cargo.toml:19)

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ §15.5 purity boundary
-- **FACT (checked).** `fsci-opt` depends on `rand` (`frankenscipy/crates/fsci-opt/Cargo.toml`). Within frankenscipy only `fsci-conformance` declares asupersync. So float solvers stay in `frr-plan` behind a feature, and the kernel depends only on `frr-plan`'s schema and checker modules (§16.4).
+- **FACT (checked).** `fsci-opt` depends on `rand`. **DESIGN.** The kernel depends on solver-free `frr-plan`. `frr-plan-solve` owns the float engines and sits downstream. Check the transitive package closure rooted at `frr-kernel` under each shipped application feature selection, including a combined gym and solver build.
@@ §16.4 package boundary
-- So `frr-plan` has three modules with a one-way dependency: `schema` and `check` (integer-only, no external deps), then `solve` behind a feature.
+- `frr-plan` owns `schema`, the integer checker and `ReplayOracle`. `frr-plan-solve` imports it and owns the engines, `dispatch` solver and decomposition. The application supplies the §44.5 replay implementation. The solver-free check and schema package has no solver feature, optional solver dependency or kernel dependency.
@@ §16.5 flow model
-| Aggregated car routing on the service network | Integer min-cost flow with service capacities in cars or mm | same | same | same |
+| Aggregated car routing on the service network | Integer min-cost flow on exchangeable single-commodity strata with one consistent capacity unit. Preserve shared length, mass, type eligibility and connection constraints in coupled rows or in a checked full plan after repair. | Simplex on the supported flow subproblem. Coupled routing uses decomposition or a small exact model. | Report supported strata and coupling size. | Exact for the encoded flow. Attach a separate full-plan feasibility receipt. |
@@ §16.5 pricing and witnesses
-- (3) price-and-branch: an integer master over generated columns with `fsci-opt::milp`, giving a feasible incumbent plus an LP bound;
+- (3) price-and-branch: an integer master over generated columns with `fsci-opt::milp`, giving a candidate incumbent. Check it against the full model. Certify a full-model lower bound only with a verified dual and exhaustive pricing, a valid bound covering omitted columns, or an independently verified Lagrangian or relaxation witness. Record the model digest, objective units, numerical tolerance, bound direction and scope. An exhausted pricing budget can return a feasible incumbent with unknown global gap.
@@ §16.5 independent flow certificate
 It is gated by KILL-PLAN-COLGEN.
+
+**DESIGN.** For `network_simplex_int`, certify balance, capacities and the widened objective from returned edge flows. Independently verify supplied residual potentials on every residual arc or check for negative-cost cycles on the residual graph. Keep the solver status distinct from the certificate. Test an omitted improving column, a feasible but suboptimal flow, and a consist that fits in car count and exceeds millimetre capacity. The checker must reject the claim each mutant would have promoted.
@@ §16.14 decomposition gate
-| GATE-PLAN-3 | Column generation reaches gap ≤ 2% on synthetic Class I-scale blocking and locomotive instances within its declared time budget | M4 | KILL-PLAN-COLGEN |
+| GATE-PLAN-3 | Within the declared budget, verified full-instance incumbent and lower bound reach gap ≤ 2% on registered synthetic Class I-scale blocking and locomotive instances. Declare the relative gap denominator and an absolute tolerance for zero-scale objectives. Publish evaluated instances, missing witnesses and unresolved gaps. | M4 | KILL-PLAN-COLGEN |
```

## 7. Preserve stochastic identity when branches create different entities

The Philox packing can be injective and still pair the wrong exogenous inputs. Branch A can create a spare train before a freight service that both branches will run, then branch B creates the shared service first. Per-kind mint order shifts the freight service’s serial, or gives the spare train the other arm’s freight-service draw. Neither the unrelated draw nor arena-slot reuse fixture catches this. The result weakens paired estimates across §§16, 22 and 25 precisely when the alternatives change fleet, schedule or topology. The checked `fs-rand` implementation supplies a Philox core and known-answer vectors, while the identity contract remains the caller’s responsibility. [Philox core and tests](/Users/jemanuel/projects/frankensim/crates/fs-rand/src/philox.rs:31)

Pin a comparison namespace and logical IDs for common physical items and exogenous opportunities. Give truly intervention-specific creations distinct identities. Preserve visit ordinals for endogenous mechanisms, with the coupling claim limited to comparable visits. §36 already calls for immutable mappings across branches. This revision specifies how to build and test that mapping at the point where Train Sheet mints entities.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ §15.10 keyed draws
 **DESIGN (key).** The draw key is `(world, stream, stable_entity_key, ordinal)` (spine §7.7).
+
+**DESIGN.** For paired runs, `world` is the stochastic comparison namespace and seed. The world identity still includes the scenario and intervention manifests. Assign shared opportunities and physical items canonical logical identities before branch-local execution. Examples include a demand arrival's scenario opportunity, an existing locomotive's physical lifetime and a fixed Roadbed measure bucket. The comparison manifest maps these identities to exact, checked addresses. Genuine branch-only creations use a disjoint namespace derived from the declared intervention and its logical creation identity. Detect collisions and range exhaustion before use. Persist the mapping with the snapshot and action log. Event handles or sequential mint order alone cannot establish a shared stochastic identity.
@@ §15.10 potency table
 | **Arena-slot stability** (PO-KERN-11) | Branch A scraps car X at t₁ and builds car Y, reusing X's slot. Branch B scraps nothing until t₂. Every car common to both branches draws identically. | A mutation that keys draws on `ArenaHandle` must fail |
+| **Creation-order stability** (PO-KERN-11, PO-KERN-14) | Insert an unrelated creation before an opportunity common to both arms, and permute creation order at the same tick. Compare the common opportunity's draws and the unaffected local commit sequence. Verify distinct addresses for independent replacements. | Per-kind sequential mint keying for stochastic opportunities and branch-address reuse must each fail. |
@@ §15.11 fork discipline
-  - PO-KERN-13: `restore(snapshot(w))` is byte-identical to `w`.
+  - PO-KERN-13: resnapshotting the restored world yields the same canonical bytes, including the stochastic identity map, outstanding actions and frontier. Continue both runs to check the same subsequent commit digest.
```

## 8. Compile conservative timing bounds and replay dynamic table changes

One table serves two purposes in the current design. It predicts travel times and supplies minima for enforced headway. Rounding both to the nearest second can turn a 1.49-second minimum into a 1-second permission. Half-even limits individual rounding error. It gives no route-level unbiasedness guarantee when a route repeatedly uses the same row. On-demand compilation from live slow orders also conflicts with the claim that D0 replay starts from fixed table digests unless the derived rows are pinned or recorded.

Give predicted durations and enforced bounds distinct semantics in the row. Commit a table revision or a declared conservative fallback before any dependent movement uses it. Treat unknown combinations of concurrent restrictions, low adhesion and consist changes as visible support gaps. This retains the existing Timetable variants and makes DR-2’s meet-plan tests stronger. ID-29 also already rules for scenario-supplied or publicly fitted Davis coefficients. The implementation default should say so independently of the explanatory numerical example.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ §15.13 table mechanics
-- **The key (B2 RA-1).** `(segment, train class, entry state, exit state)` plus a restriction index. The restriction index carries slow orders from §18 as discrete speed caps, and rows are compiled on demand and memoized.
+- **The key (B2 RA-1).** `(segment, train class, entry state, exit state)` plus a canonical restriction profile and the applicable adhesion class. The profile resolves overlapping caps over the actual coverage. Precompile common profiles and memoize immutable rows. Key or conservatively bound any additional state used in enforced limits.
@@ §15.13 quantization and identity
-  - Values are rounded to the nearest 1,000 ms, ties to even, so the error is at most half a quantum per segment and unbiased.
-  - Per-route accumulated rounding is reported, and TA-1 sees it.
-  - The quantum makes table digests robust to float noise across producers. A remaining flip shows up as a digest mismatch. The produced table, not the producer run, is the meso input.
-- **Content addressing (PO-MICRO-2).** The world identity includes every table digest. Any table change makes a new world.
+  - Point estimates may use nearest-quantum half-even rounding. Enforced minimum time and conservative occupancy, stopping and securement time bounds round outward in the safe direction after including the declared model error. Direction and units are typed in the row schema.
+  - Report per-route signed accumulation and its envelope. TA-1D tests repeated-row bias and a meet that changes at a cutoff. A sub-quantum underestimate of a minimum must fail PO-MICRO-3.
+  - Compare producer bytes within the declared determinism class. Train Sheet consumes admitted bytes without regenerating the producer during D0 replay.
+- **Content addressing (PO-MICRO-2).** Pin the initial table set in world identity. A genuinely new profile uses a precompiled row, a declared conservative admitted fallback, or a forward immutable table-revision event whose bytes or artifact digest are recorded in the replay input. Fail closed for unsupported controlled moves. Test two overlapping restrictions, clearance of just one, and a cold-cache restore.
@@ §15.13 licensing default
-- **OPEN-MICRO-3 (licence).** B6:530 says modern Davis coefficient sets are copyrighted [U]. B2 cites the RP-548 coefficients through a public DOT repository paper (W3). The plan uses the formula and coefficients as model parameters with that citation and does not redistribute the RP-548 text. The licence position is checked before export (§37).
+- **OPEN-MICRO-3 (licence; ID-29).** Keep W3's cited formula and arithmetic here as an explanatory reference. Runtime coefficients are scenario-supplied or fitted against admitted public sources. Ship a declared synthetic card where needed for fixtures. Admission of a published coefficient set requires Waybill's source-specific rights decision before it becomes a packaged default.
@@ §15.22 quantization proof
-| PO-MICRO-3 | Quantization error ≤ half a quantum per row, ties to even, unbiased over a route | Property tests |
+| PO-MICRO-3 | Point-estimate rounding is bounded per row. Enforced limits round conservatively. Report cumulative route error and its direction. | Fractional-quantum bounds, repeated rows, overlapping restrictions and a planted unsafe nearest-rounding mutant |
```

## 9. Use one duty record with jurisdiction-specific projections

Canada already has a primary rule source. Its application is structurally different from the US model. The Canadian rules include deadheading and time waiting for a recrew or transport in the duty-period definition, specify distinct rest conditions at home and away, and impose 7- and 28-day cumulative limits with specific exceptions. Canadian §7.4 expressly includes duty performed in the United States when calculating maximum duty. A model that stores only a preclassified US `Limbo` interval or resets the employee at a border cannot express these rules faithfully. [Transport Canada Duty and Rest Period Rules, §§3, 7–10](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees)

Mexico also has a primary source lead. Federal Labour Law art. 248 permits collective contracts to define train service on one- or two-direction trips, and art. 252 addresses service-dependent scheduling and start times. Those provisions alone leave the numerical duty and rest profile unresolved. Preserve ID-10’s missing-regime refusal. The same activity schema supports a future Mexican module without cloning US values or closing the `OPEN` item prematurely. This gives the project a useful three-country capability before any carrier-specific qualification: the agent can explain exactly which history and facts drive an assignment or make it unresolved. [Mexico’s Federal Labour Law, arts. 248 and 252](https://www.diputados.gob.mx/LeyesBiblio/pdf/LFT.pdf)

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ §20.2 rule evidence
-| Canadian freight duty and rest rules in force since May 25, 2023; CROR revised November 17, 2026 | **FACT (secondary)**; rule *content* **HYPOTHESIS/OPEN** | DR:272; R5:311; E096 |
-| Mexican crew duty rules | **OPEN** | none in inputs |
+| Canadian freight duty and rest rules | **FACT** for the applicable published instrument and its phased effective dates. **OPEN** for unencoded branches and carrier-specific evidence. | Transport Canada Duty and Rest Period Rules, Parts A–D |
+| Mexican crew duty rules | **OPEN** for a complete operational regime. Federal Labour Law supplies specific scheduling and collective-agreement predicates. | LFT arts. 248 and 252; ID-10 governs the missing-rule refusal |
@@ §20.4 Canadian and Mexican instances
-**The Canadian instance (HYPOTHESIS for structure, OPEN for values).**
-- FACT (DR:272, secondary): Transport Canada's freight duty and rest rules took effect May 25, 2023.
-- Their text is not in the inputs. The CA regime is therefore a schema instance whose clauses are all `Opaque` or `Open` until the rules are read and registered (OPEN-CREW-2).
-- HYPOTHESIS: the same primitives (maximum duty, minimum rest, cumulative limits) suffice, plus clause types for any fatigue-management obligations.
-- No CA-regime output is used on a real network until its clauses are FACT (GATE-CREW-4).
-
-**The Mexican instance (OPEN).** No source in the inputs (OPEN-CREW-3). Mexican crews in scenarios run a scenario-declared regime labeled synthetic.
+**The Canadian instance (FACT for published text; DESIGN for implementation).** Register the freight effective dates and encode the Part C normal duty, end-of-duty transportation and waiting, home/away rest and accommodation, cumulative duty and reset-break branches. Preserve the duty-start time-zone rule and US duty history under §7.4. Represent the nighttime fitness and mitigation, emergency, extension and reporting branches as explicit applicable predicates. Mark each unencoded or unsupported branch unresolved. An applicable unresolved branch blocks that scoped legal claim under GATE-CREW-4. [Transport Canada Duty and Rest Period Rules](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees)
+
+**The Mexican instance (OPEN).** Register LFT arts. 248 and 252 as source leads with their actual scope. A synthetic Mexican assignment needs a declared, versioned rule profile. With no applicable rule loaded, refuse the assignment under ID-10. For later legal qualification, resolve the relevant labor instruments, operator agreement and permissions against the assignment. [Ley Federal del Trabajo](https://www.diputados.gob.mx/LeyesBiblio/pdf/LFT.pdf)
@@ §20.5 jurisdiction-neutral inputs
 pub struct DutyLog { pub employee: EmployeeRef, pub intervals: Vec<DutyInterval> }  // contiguous, non-overlapping (PO-CREW-2)
+
+// Persist a factual activity journal with employee, activity, interval, carrier,
+// duty tour, job, jurisdiction and location, release/accommodation and cause evidence.
+// DutyLog is a versioned projection for verification or an explicitly named pay basis.
+
+**DESIGN.** Preserve employee history across a boundary and evaluate each applicable regime on its own scope. Import sufficient pre-episode history for the longest applicable window, or record insufficiency. Check one US train employee and one covered Canadian railway employee with equivalent post-assignment transport. Verify the distinct projections and the Canadian cross-border duty accumulation. Include a resting employee on a changed call, and a Mexican assignment with the rule profile absent.
@@ §20.13 source and admission work
-| OPEN-CREW-2 | Canadian duty and rest rule clauses | Extra Board | Read and register the Transport Canada rules text; 1 day | All CA clauses `Opaque`; synthetic regime |
-| OPEN-CREW-3 | Mexican crew duty rules and authority | Extra Board | Source search (ATTRAPI, labor law); 1-2 days | Synthetic regime |
+| OPEN-CREW-2 | Canadian branch implementation and applicable carrier evidence | Extra Board + Rule Book | Register the source version and pass targeted Part C and cross-border fixtures before extending claim scope | Declared synthetic profile for uncovered clauses |
+| OPEN-CREW-3 | Mexican crew duty rule set and authority | Extra Board + Rule Book | Review Federal Labour Law, applicable rail instruments and the agreement for the service under study | Scenario-supplied and labelled synthetic. Refuse assignment if the rule is absent. |
```

## 10. Account for rail exposure at the crossing that incurred it

§18 receives period `kg·mm` and axle-pass summaries, while §213.237 needs passing gross mass over a specific rail length since a valid search. A train traversing two miles gives twice the mass-distance of the same train traversing one mile and can contribute the same passing mass at each point it crosses. Even exact monthly totals can assign exposure to the wrong installation when an inspection, a partial relay or a plug-rail transfer falls within the month. This can move an inspection due date or invert a renewal ranking.

Keep the common track ledger and emit ordered, spatially resolved passage increments only at boundaries where condition or duties depend on them. Use exact accumulation and preserve a crossing’s relative order to valid search and work events. The Rule Book projection should represent the different paragraph (c) branch for other Class 3 track, a partial invalid search and the independent deadlines for calculating and reporting a miss. Transport Canada’s own track-inspection rules provide a separate Canadian implementation lead. [49 CFR §213.237](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-213/subpart-F/section-213.237), [Transport Canada Rules Respecting Track Safety](https://tc.canada.ca/en/rail-transportation/rules/2022-2023/rules-respecting-track-safety)

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ §15.18 Section Gang interface
-| §18 Section Gang | in / out | In: `SpeedRestriction{segment, mph, interval, cause}` and `TrackTimeWindow{segment, start, dur}` (B6:703), converted at the boundary to `Restriction` (mm/s) and `WorkWindow` over units via span coverage. `FrictionState` for adhesion. Out: usage per span (axle passes, gross kg·mm per period) for degradation (CF-03 exact accumulator). Joint replay for congested maintenance ranking (CF-08). |
+| §18 Section Gang | in / out | In: restrictions in mm/s, track-time requests and `FrictionState`, pinned to versioned span coverage. Out: ordered passage deltas for condition and regulatory boundaries, plus exact period gross kg·mm and axle summaries. Joint replay governs congested maintenance ranking (CF-08). |
@@ §18.4 exposure basis
 **DESIGN** Tier C evaluates condition and exposure at declared epochs and at consequential events such as inspection, repair, renewal, weather regime change or the onset of an operating restriction. Section Gang uses the scenario's `i64` millisecond clock. It consumes exact traffic summaries with widened `i128` mass-distance in kg·mm. Million gross tons (MGT) denotes a million short tons in the US reporting convention used here. Conversion and rounding occur at the declared card or reporting boundary, with the original basis retained. (CF-03, B6:454–460.)
+
+**DESIGN** For each required physical interval, preserve the realized passage ID, ordered crossing witness, track slot, coverage, crossing mass, axle basis and mapping revision. Project onto the in-force installation and designation. Accumulate passed mass per covered interval for MGT deadlines and distance-weighted mass for usage. Split at partial search, work and mapping boundaries. Coalesce a consist or a series of deltas only when doing so preserves all threshold crossings and their order relative to inspections and work. If position or intra-consist timing cannot resolve a binding threshold, refine that witness or retain insufficiency.
@@ §18.5 executable obligation branches
-2. **DESIGN** Advance calendar and traffic clocks for each covered interval. Use realized traffic and validate performed searches over their actual coverage. Preserve uncovered intervals and the previous search history. Apply the paragraph (c) branch for the track, and account for a plug rail's prior exposure and inspection history where applicable.
-3. **DESIGN** For an invalid search, open the paragraph (h) response with the applicable deadline. Close it only on evidence of a valid search, the required speed reduction, or replacement of the affected rail as specified. A speed reduction imposes its own continuing simulated constraint. It leaves the search history intact.
+2. **DESIGN** Compile both paragraph (c) branches from pinned Rule Book rows. Other Class 3 track uses the later of the rule's calendar and tonnage intervals, subject to its absolute five-year ceiling. A changed segment designation requires the approval and effective-date evidence under (b). Treat a plug rail as a physical installation with transferable prior test and exposure history. A plug-rail speed response has its own clause and lifecycle.
+3. **DESIGN** Open the paragraph (h) response for the exact length on which the qualified operator could not conduct a valid search. Require evidence of a timely valid search, the paragraph (h)(2) speed cap, or replacement of the affected rail. A speed cap keeps its continuing constraint and the prior valid-search clock. The obligation checks run even when neither a train nor a new inspection report arrives.
@@ §18.5 annual deadlines
-5. **DESIGN** A reportable miss triggers the required notice and its deadline. A second consecutive annual miss triggers the applicable inspection-interval reduction or track-class response for the specified area. Record calculation, notification and response evidence separately. Future response obligations survive a replay checkpoint and administrative remapping.
+5. **DESIGN** Record the §213.237(a) calculation due 45 days after the defined 12-month period. If the result is a reportable miss, check the (d) notice against that same period-end deadline. For two consecutive misses apply the required response to the area with the greatest number of service failures. Pin calculation, notification and remedial evidence separately through checkpoints and remapping.
@@ §18.11 reducer fixture
-| PO-MOW-1 (was B6 PO-DEG-4) | **DESIGN** Evaluate realized obligations, termination and response evidence independently of hazard. Mutate valid coverage, notification, short-segment treatment and designation history. |
+| PO-MOW-1 (was B6 PO-DEG-4) | **DESIGN** Evaluate realized obligations and consequences independently of hazard. Put identical period GTM on opposite sides of an inspection, an installation change and a tonnage boundary. Include a partial invalid search with a continuing cap, an unapproved designation change, a plug rail with prior exposure and a period with a missed calculation but no service failures. The period-only reducer must fail. |
```

## 11. Preserve the original service promise and separate placement from custody

The current plan can improve compliance by revising the ETA after a miss. It can also count a constructive placement as a successful physical spot or accidentally send the same handoff through car hire twice. The STB has resolved the benchmark lead in ID-32. EP 787’s final rule became effective June 7, 2026, with initial reporting July 8, 2026. Its OETA calculation uses the communicated original baseline subject to specific shipper-related exceptions. Its ISP rules distinguish constructive placement, reordering, customer-caused misses and reporting eligibility. Use that as a **US Class I reporting projection**. Keep the original-promise and physical-service model usable across all three countries. [EP 787 final rule, 91 FR 25141 and 49 CFR Part 1251](https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm)

An agent needs both the historical promise and the best current forecast. The same immutable events can drive service outcomes, demurrage and custody while letting each consumer apply its own eligibility rules. Apply §22’s commercial rules to the events and account for private timing through §27. This resolves the open definition lead while leaving §21 to qualify coverage and forecasting value.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ §16.4 trip-plan identity
 pub struct TripPlan { pub car: EntityKey, pub shipment: ShipmentId, pub legs: Vec<TripLeg>,
                       pub planned_delivery: Tick, pub built_at: Tick, pub plan: PlanId, pub revision: u16 }
+// TripPlan is the current executable itinerary. A separate ServicePromise
+// references shipment, recipient, original communicated ETA/window, source
+// event and authorized amendments. Prediction revisions preserve the promise.
@@ §16.8 service outcomes
-| Placement (actual or constructive) | Placement within the requested window | Demurrage clock (B5:450 `DemurrageRule { placement: Actual \| Constructive }`, §22) |
+| Placement (actual or constructive) | Record physical spotting, attempted spotting and constructive notice under distinct event kinds. Score the governing window against the eligible event and retain the original promise. | §22 evaluates the applicable demurrage clock on the eligible placement and notice history. |
@@ §16.9 custody
-- **Handoff state machine (DESIGN; IW I-10).** `Offered → Acknowledged → Delivered (on interchange track) → Received (custody transfer)`, or `→ Refused { cause: ReceivingCapacity | Eligibility | Embargo | BorderHold }` followed by a re-plan.
+- **Handoff state machine (DESIGN; IW I-10).** `Offered → Acknowledged → Delivered (physical) → Received (custody transfer)`, or `→ Refused { cause: ReceivingCapacity | Eligibility | Embargo | BorderHold }` followed by a re-plan. Identify each attempt and its cars, cutoff, capacity reservation and receiving/carrier acknowledgement. A declared interchange rule identifies the custody trigger. Apply the transfer once per car and handoff lineage, with distinct physical, custody and commercial receipts. A rejected or expired offer leaves the existing custodian recorded.
@@ §17.6 placement
-  - Cars that cannot be spotted because the customer cannot receive them are *constructively placed* (`CarPhase::ConstructivelyPlaced`).
-  - Whether the demurrage clock starts is decided by the tariff's `DemurrageRule { placement: Actual | Constructive }` (B5:450), priced in §22.
-  - Missed windows and unfilled pulls are recorded per stop.
+  - Record physical location, inability to spot, cause, constructive notice and any order-in as separate facts. Emit a constructive placement only under its declared rule and evidence. A car may be constructively placed while physically awaiting service in a yard.
+  - §22 evaluates demurrage from the applicable notice, placement, release and exception rules. Preserve the physical spot or pull attempt and its cause even when the commercial clock runs.
+  - Give each eligible scheduled spot or pull attempt a service-window ID. Record missed windows, unfilled pulls, customer-caused exceptions, bad order, reorders and subsequent outcomes against the original attempt and any new attempt.
@@ §17.8 reporting projection
 **The dwell gaming foil (DESIGN; DR:154).**
+
+- **FACT / DESIGN.** EP 787 defines US Class I OETA and ISP reporting in Part 1251, effective June 7, 2026, with initial reporting July 8. Implement a versioned §21 projection with the applicable manifest scope, communicated baseline, window, exclusion and order-in rules. Check numerator and denominator against the carrier method and filing vintage. Fixture: miss a carrier-caused connection, revise the ETA, stage the car constructively, then miss a valid order-in and retry the interchange. The model retains the original miss, records the eligible ISP attempt and transfers custody once. [EP 787 final rule](https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm)
```

## 12. Qualify yard decisions with mechanism tests and complete inventory

A weekly mean can forecast well under several incompatible mechanisms. A yard with an undersized receiving track and a yard with adequate receiving track but a slow trim lead can match that mean and disagree about which project to fund. The current T-005 decision rule admits complexity from a variance or tail miss without showing that the extra mechanism fixes the decision. TA-4 also needs a defined reference for general M/G/c. Start with exact M/M/c and M/G/1 subcases and use an independently implemented simulation for the general case. This gives M1 a cheap executable oracle and M2 a fair capacity test.

The structural dwell potency case is backwards. With a zero connection standard, waiting for the first scheduled departure can still be structural. Freeze the eligible opportunity from the plan actually in force and test a downstream constraint that prevents service even with an additional nominal departure. In the gaming companion, count open visits and relevant held-short backlog so a policy cannot reduce completed-visit dwell by avoiding admission. Keep the named-yard projection aligned with the STB’s reporting support. The separately filed CP and KCS series ending and the corporate event are distinct facts. [STB terminal dwell definitions and series transition](https://opendata.stb.gov/pages/average-terminal-dwell-time-visualization-multi-series-new/), [STB rail service data and methodology notices](https://www.stb.gov/reports-data/rail-service-data/)

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ §15.15 TA-4
-| TA-4 | T1 yard vs M/G/c | Steady-state mean wait within the 95% CI over 200 replications | One server fewer in T1 is flagged |
+| TA-4 | T1 yard versus independent queue references | Use Erlang C for M/M/c and Pollaczek–Khinchine for M/G/1 under their assumptions. For general M/G/c use an independently written reference simulation, a registered warm-up, uncertainty and a decision-calibrated equivalence margin. Report eligible replication counts and both uncertainty estimates. | Plant one fewer server in a workload with a hand-checked effect greater than the margin. Also retain an equal-server control. |
@@ §17.5 dwell attribution
-- **Structural versus excess (DESIGN).** BowlStructural is the time until the *first* departure carrying the block that the car could have made under the connection standard. Everything after that first feasible departure is excess, labeled by cause. Frequency decisions act on structural dwell; reliability and capacity decisions act on excess dwell (GB-YARD-1).
+- **Structural versus excess (DESIGN).** Pin the first eligible planned departure and cutoff under the standard in force when the car joins the plan. Attribute only waiting before that opportunity to structural bowl wait, while preserving actual inspection, sorting, assembly and testing stages. Attribute later waiting to realized causes. If the plan has no service opportunity, record unserved demand with its elapsed time. Replanning appends a new opportunity and preserves the earlier miss.
@@ §17.8 inventory and censoring
 - A planted policy that moves cars from bowl to staging must lower named-yard dwell *and* be flagged by complex car-hours (PO-YARD-6). This is a reward-hacking test in the B3 ARH family.
+- For an episode window, integrate at-risk car-time across the full complex, including staging, repair and visits open at either end. Report queued inbound cars held short on the approach as a companion with its own boundary. Publish the starting inventory, arrivals, exits and ending inventory. A foil that moves admission or departures past the horizon must fail the inventory and service witnesses even if completed-visit dwell improves.
@@ §17.9 public comparison
-  - Fit sort and server rates on 2 years and forecast held-out weeks against a persistence baseline.
-  - Potency: shuffled week labels. If no parameterization beats persistence, B2 F-Q3 holds for yards, and dwell outputs stay `Estimated` with no scoped claim.
+  - Fit candidate models on an as-of training window and compare on common held-out weeks with §21's seasonal-naive baseline and secondary persistence comparator. Report coverage, observation grain and residual tails only at supported grain. Run a blocked or shuffled-label control. A mean-only public series can score the mean forecast at its own support.
@@ §17.9 series lineage
-- **Identity drift (FACT, B4 EV-011).** The CP and KCS yard series ended 2025-05-02 at the CPKC merger. Named-yard identity is versioned like Roadbed lineage, and a drift detector flags renamed or merged series before any fit.
+- **Identity drift (FACT / DESIGN).** The STB portal records separate CP and KCS contributions through the report week ending May 3, 2025. Record the source's reporting-week convention and revision vintage independently of corporate dates. Version the yard and series crosswalk like Roadbed lineage and audit renamed, merged or restated series before fitting. [STB terminal dwell portal](https://opendata.stb.gov/pages/average-terminal-dwell-time-visualization-multi-series-new/)
@@ §17.10 model choice
-**T-005 decides the yard model form.** Its three outcomes are:
-- queue-only adequate;
-- combinatorial needed: the level fits but the variance or tail does not;
-- no discrimination (F-Q3).
+**T-005 stages the yard model decision.** First score public weekly forecasts at their registered support. Then compare queue-only and queue plus combinatorial on sealed, intervention-labelled facilities with similar mean dwell and different binding resources. Compare receiving denial, queue spillback, connection misses and the regret of choosing among frequency, sort and track changes. Promote per decision class when the challenger fixes a consequential failure on independent cases. If the evidence cannot distinguish the mechanisms, record F-Q3 and retain the simpler model and the decision interval.
@@ §17.10 structural potency
-- **Potency.** With a planted yard where every bowl wait is excess (connection standard set at zero), the frequency remedy must show no structural gain.
+- **Potency.** Put a ready car at its first eligible booked opportunity and block its outbound with a declared disabling resource. Add advertised departures that share the disabled resource. Preserve the original missed opportunity and attribute the added wait to that resource. A matched unblocked headway-only fixture must show the structural gain.
@@ §17.13 yard gates
-| GATE-YARD-3 | Named-yard dwell prospective gate (§21): beats persistence on registered holdout weeks | M2+ | `reality: no-claim` for yard dwell |
-| KILL-YARD-QUEUE | Queue-only yards are replaced by queue plus combinatorial sub-model for any yard class where T-005 finds level fits but variance or tail does not | M2 | — |
+| GATE-YARD-3 | Named-yard dwell defers to §21 GATE-YC-PROSP-01 at the same support and with its registered comparator and dependence-adjusted count | M2+ | `reality: no-claim` for yard dwell |
+| KILL-YARD-QUEUE | Queue plus combinatorial replaces queue-only for a named decision class when T-005 shows a consequential queue-only decision failure and the challenger repairs it on the matched independent mechanism cases | M2 | Retain declared uncertainty where model form is unresolved |
```

## 13. Make rail material delivery verifiable at the specimen and query level

The R335V paper is a credible first candidate. It publishes two stress-ratio fits and plots their growth data. Its data availability statement directs readers to request the data. The public paper therefore puts fit reproduction within reach today, while a truly disjoint measured coupon comparison depends on obtaining traces and clearing their rights. A separately tested stress ratio is a different domain, and a different steel appearing in the plot is a different material. Neither automatically answers the proposed same-material question. B8’s early deliverable still requires a real consumer and an independent physical check. Give the work an explicit parallel path so the pack tool, consumer and R1 alternative can advance while trace provenance remains open. [Schotsman et al., §§3.2.5 and Data availability](https://research.tudelft.nl/files/231214858/1-s2.0-S0013794424008208-main.pdf)

The lowest-cost functional check uses a rate at a declared reference intensity, a distinct exponent and their fitted domain. It catches dependency disconnection and a Pa-versus-MPa mistake without converting a coupon fit into a site-life forecast. For runtime use, admit surfaces per decision and table cell. Sign and interpolation tests at nodes can pass with an unsafe interior or a reversed decision under the joint uncertainty. Freeze how the 5% out-of-regime target is scored before seeing results, reuse §28’s confidence policy and retain the B8 demotion rule per link.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ §19.5 response-surface admission
 **DESIGN** The receipt is bound to a canonical payload digest that excludes the receipt wrapper itself. Axis keys carry units, origin and supported interpolation semantics. Distinguish observed support, grid nodes, accepted cells and holes. Use predeclared interpolation only when the full query lies inside an admitted cell and the local error envelope preserves the intended comparison. Crossings of physical regimes or discontinuities use explicit subdomains. Make missing coefficients, insufficient specimen scope and out-of-domain conditions typed refusals. Do not fill unsupported nodes by nearest neighbor.
+
+**DESIGN** For each admission, bind the artifact, intended decision, consumer and fallback identities. Check off-node interior points and both sides of a regime face against a pinned oracle. Propagate the supported joint input and discrepancy envelope into feasibility and decision regret. When admissible errors change feasibility or exceed the declared regret tolerance, refine the affected cell, use the pinned empirical card or report the ordering unresolved. Preserve shared causes of uncertainty across alternative actions.
@@ §19.6 first candidate
-2. **DESIGN** For the independent check, freeze a compatible separately measured coupon or a demonstrably separate specimen trace and refit from the remaining specimens. Freeze the fit and evaluation read sets. The published plot alone cannot prove which coupon observations fed a published fit. If specimen traces cannot be separated, use an independent record or move to the alternate candidate without counting R4 as delivered.
+2. **DESIGN** In parallel with the R4 reproduction, check availability and rights for whole identified coupon traces and start the R1 reference audit. The R4 paper offers data on request. A public figure or fit enables a reproduction receipt. For an independent check, reserve a whole compatible coupon before refitting, or obtain compatible independently measured data. Freeze specimen, lot, orientation, load ratio, fitted interval, transformations and disjoint evaluation read sets. Keep R4's independent status open if a trace and its rights do not clear. Advance the first candidate with a complete passport.
@@ §19.6 consumer fixture
 4. **DESIGN** Change an admitted material rate in a deliberately authored test pack and observe the predicted change in growth life. Refuse a ratio or \(\Delta K\) outside declared support. Carry accepted and refused outcomes in the same pack passport.
+
+   **DESIGN** Exercise the pinned compiled bytes through the actual lookup and consumer. Express the law using a normalized rate at a declared reference \(\Delta K\) and the dimensionless ratio to that reference. Round-trip the reported MPa√m basis to Pa√m. Plant a unit-scale error, a substituted row from the other load ratio and a disconnected read. Preserve a known-answer reproduction even while independent measurement remains open.
@@ §19.8 qualification manifest
 **DESIGN** Freeze common observation clocks, data, fitting budgets, action space and policy compute budgets. Compare the strongest matched empirical baseline with the candidate, and carry fixed-cycle and regulatory-minimum foils. A Truth oracle is an evaluation ceiling. Share exogenous draws within each pair. Document the mechanism and parameter read sets before unsealing. A parameter sweep of the candidate alone counts as one model family.
+
+**DESIGN** Register the family weights, comparator, cost units, matched eligible set, denominator for the 5% target and an absolute margin for near-zero comparator cost. Use §28's paired confidence and stopping rules. Preserve family-level and opposite-sign results even if a pooled result passes. Keep eligibility failures and excess regime-specific regret in the admission decision. When the registered evidence is insufficient to distinguish a pass from a failure, leave the tested link at its prior status under the existing §19.8 rule.
```

## 14. Qualify planning shortcuts by selection regret and admit real benchmark leads

A rank correlation of 0.6 can coexist with selecting the wrong plan. Even agreement on the top candidate in one synthetic network can hide failures near the yard capacity knee or in a different disruption regime. §16.1 already commits to ranking plans by replay, and §40 currently grants a static ranking permission based on the correlation alone. Give the cheap objective a measurable job: screening down to a shortlist at a matched budget. A cutoff earns that use when the retained candidates preserve feasibility and bounded selection regret against complete small-case replay, including an equally cheap heuristic selector. Replay the finalists for the final decision. This preserves static diagnostics and improves the agent’s cost-quality tradeoff.

MF-9 identifies real benchmark leads. The INFORMS archive names 2019 integrated blocking and shipment-path optimization, 2022 hump block-to-track assignment and 2024 flat-yard switching. These are three different tasks. Match decisions, objective, constraints and input version for each. Public availability establishes a lead, while Waybill still needs task-specific permission and redistribution evidence. [INFORMS Railway Applications Section benchmark archive](https://connect.informs.org/railway-applications/new-item3/problem-repository16), [Worked MineLib parity gate](/Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:2631)

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ §16.10 external benchmarks
-- **(b) External parity.** On published benchmark instance sets for railroad blocking and for hump-yard sequencing, the plan reports the gap to the best-known published solutions.
-  - **HYPOTHESIS [U].** Such sets exist in the OR literature, for example competition data sets from the INFORMS Railway Applications Section. None is named, checked or licence-verified in this plan's inputs.
-  - Before any parity claim, each set is registered in Waybill with its licence and tagged [V] or [V-S] by R5's convention (OPEN-PLAN-1).
+- **(b) External parity (MF-9).** Verified archive leads are INFORMS RAS 2019 integrated blocking and shipment paths, 2022 hump block-to-track assignment and 2024 flat-yard switching. Evaluate each on its own task. [INFORMS RAS archive](https://connect.informs.org/railway-applications/new-item3/problem-repository16)
+  - Before parity, register exact inputs, scoring, constraints, eligible comparators and the rights decision for use and redistribution in Waybill. Run the independent checker and compare objectives on matching cases only. Distinguish a best-known result from a proved optimum. Until admission, retain the benchmark as a lead and use internal exact fixtures.
@@ §16.11 selection test
-- **Expected under the design.** Spearman rank correlation ≥ 0.6 (TARGET), and agreement on the top candidate.
-- **If not.** KILL-PLAN-STATIC fires. Static objectives may only generate candidates, and every published ranking requires kernel evaluation.
-- **Potency.** A planted plan that minimizes handlings by sending every car through one yard past its knee must rank well statically and badly in the kernel. If both rankings agree on it, the kernel's yard congestion is not working (§17.7).
+- **Expected under the design.** Register shortlist size, evaluation budget, policy-relevant regret margin and disruption strata before scoring. The shortlist must contain a requirements-passing plan within that margin of the best plan found by all-candidate replay on these small cases. Compare it against an equally budgeted baseline shortlist. Publish Spearman ≥ 0.6 and top-plan agreement as diagnostics, with paired uncertainty across worlds.
+- **If the decision test fails.** KILL-PLAN-STATIC disables unattended static pruning in that scope. Keep candidate generation and replay ranking. Use held-out seeds for the decision test, with matched budgets and predeclared handling of ties and feasibility failures.
+- **Potency.** In the hand-traced overload fixture, the cheapest-handlings plan sends more cars through a yard than it can release by the cutoff. Its service violation and selected-plan regret must be visible even if the rest of the candidate order agrees.
@@ §16.14 static ranking gate
-| GATE-PLAN-5 | T-PLAN-1 part 2: rank correlation ≥ 0.6 between static and kernel rankings | M2 | KILL-PLAN-STATIC |
+| GATE-PLAN-5 | T-PLAN-1 part 2 passes the registered feasibility, shortlist regret and matched-budget comparison. Report rank correlation and top-plan agreement. Use kernel replay to rank the finalists. | M2 | KILL-PLAN-STATIC |
```

## 15. Budget the integrated workload and apply the binding trace and runtime rules

At 5.9 million events per simulated day, a 100-pair, one-year continental campaign is **200 replication-years**. At the stated targets it budgets approximately 240 or 133⅓ core-hours for meso, before additional work. The current 100-replication-year row prices half that campaign and assumes 16 effective cores. Kernel throughput also depends on the amount of work per event. A cut-sized event can process many cars, and a replay can hide significant verifier or observation work if a benchmark counts only queue commits. Price event counts, cut work and privately generated outputs separately. Keep campaign wall time conditional on the measured allocation and retain the existing M1 and M2 per-event targets under ID-33.

The work here is small and closes recorded integration discrepancies. MF-3 and ID-11 make causality and replay the reasons for rejecting entities as tasks. MF-5 and ID-48 require a bounded default trace. §33 already reserves interactive and finalizer capacity. Saturate the sweep’s allocation while testing those reserves. Reuse the same run for GATE-KERN-5 and GATE-RT-1, and update §40’s benchmark workload descriptions accordingly. [B8 adjudication](/Users/jemanuel/projects/franken_railroads/planning/brenner/B8_adjudication_and_verdict_register.md), [Integration decisions](/Users/jemanuel/projects/franken_railroads/planning/INTEGRATION_DECISIONS.md), [MOR fold-in](/Users/jemanuel/projects/franken_railroads/planning/MOR_FOLD_IN.md)

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ §15.2 task-tier evidence
-- **H-004 (tasks on LabRuntime).**
+- **H-004 (tasks on LabRuntime; MF-3 and ID-11).** Causal ordering, D0 trajectory determinism and replay decide the entity-as-task verdict. The spawn-cost estimates below refute the task tier. R4's fiber-tier overhead estimate of 2.7–6.9 s per 10⁷ children leaves the causal and replay objections binding.
@@ §15.5 tracing default
     trace: TraceDigest,                  // rolling BLAKE3 over (key, payload digest); checkpoint every 4,096 commits
@@ §15.5 persisted trace contract
 **Purity rules (DESIGN, enforced by dependency gate and lints; PO-KERN-2).**
+
+- **Bounded trace default (MF-5, ID-48, GATE-RT-3).** Retain canonical replay inputs, action log, required external streams, checkpoints, summaries and explicitly bounded trace samples. Meter retained bytes. Reproduce a sampled interval from its pinned checkpoint and compare its digest. Full event and per-car diagnostic rows require an explicit campaign storage admission. Keep required accounting and compliance evidence through their registered reducers and replay receipts.
@@ §15.16 runtime admission
-- One asupersync region per sweep. `map_reduce` with **bounded admission** feeds world jobs into a `scoped_cpu` team (worker cap = core budget) or into `spawn_blocking_drained`.
+- One asupersync region per sweep. `map_reduce` with **bounded admission** feeds world jobs into measured `scoped_cpu` or `spawn_blocking_drained` capacity. Charge the joining thread and hold admission through actual retirement. Keep §33's interactive and finalizer reservations available under full sweep admission.
@@ §15.16 integrated responsiveness
-  - daemon responsiveness for an interactive gym step while a sweep holds every core.
+  - daemon responsiveness while the admitted sweep allocation is saturated, including a full queue and the admitted worst noninterruptible handler, reducer or micro call.
@@ §15.17 core budgets
-| Subdivision gym world (40 trains/day) | ≥ 250 sim-days/s/core | ≥ 4,000 sim-days/s on 16 effective cores | 3,800 events/day × 1 µs = 3.8 ms/sim-day (A-KERN-3) |
+| Subdivision gym world (40 trains/day) | ≤ 4 ms core time/sim-day | Report measured scaling over scheduled allocations | 3,800 events/day × 1 µs = 3.8 ms core time/sim-day before integrated overhead |
@@ §15.17 paired campaign denominator
-| Continental study, 100 replication-years on 16 effective cores | ≤ 7.5 h | ≤ 4.2 h | 100 × 72 min / 16; 100 × 40 min / 16 |
+| Continental study, 100 independent pairs with one replication-year per arm | 240 core-hours meso budget, HYPOTHESIS | About 133.3 core-hours meso budget, HYPOTHESIS | 200 × 72 or 40 core-minutes. Measure campaign wall time on the scheduled allocation. Report inference, replay and output costs separately. |
@@ §15.17 benchmark receipt
-It counts actual queue memory and handler work, and checks daemon responsiveness during the sweep.
+Report whole simulated days, actual event mix, processed cars and cuts, report and verifier work, micro calls, peak memory and retained bytes. Include the normal bounded-output run and a targeted diagnostic trace run. Publish CPU time per simulated day and measured wall time on the declared allocation, plus interactive latency and cancel-to-retirement tails. An event-count improvement earns credit only when the workload, required outputs and decision agreement are preserved.
@@ §15.20 host assumption
-| A-KERN-6 (was A-009) | 36 cores, about 16 effective under contention (load about 200 on 2026-11-27) | Host telemetry | Budgets rescale linearly |
+| A-KERN-6 (was A-009) | The host had 36 physical cores and was heavily shared (load about 200 on 2026-11-27). Available throughput is HYPOTHESIS until measured. | T-KERN-1 on a recorded scheduled allocation with host, affinity and concurrent load in its receipt | Keep core-seconds per unit of work. Re-estimate wall time, memory limits and admission from measured scaling. |
```