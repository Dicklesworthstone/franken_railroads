# Review round 3, slice C: §15 Train Sheet, §16 Trip Plan, §17 Hump, §18 Section Gang, §19 Rail Mill, §20 Extra Board

| # | Title | Kind | Impact | `PLAN_round2.md` lines affected |
|---:|---|---|---|---|
| 1 | Wire M1 gates to the fixtures they require | test | high | 4554–4563, 5389–5390, 6221–6229, 7541–7542, 15410, 15471, 15713–15739, 15792–15793 |
| 2 | Separate actor acceptance from private event scheduling | architecture | high | 4438–4459, 4473–4478, 4741–4748 |
| 3 | Hold single-track direction until the last claim clears | correctness | high | 4624, 4675–4679, 5378 |
| 4 | Check resource continuity and reconcile the future run calendar at cutover | architecture | high | 5654–5663, 5674–5679, 5844–5852 |
| 5 | Give yard steps explicit reservation and completion inputs | architecture | high | 4341–4347, 4608, 5506, 5967–6030 |
| 6 | Preserve complete open duty facts and apply the correct monthly scope | domain | high | 7310, 7317–7320, 7378–7403, 7415–7419 |
| 7 | Implement Mexico’s verified inspection cadence | domain | high | 6605–6607, 6791 |
| 8 | Make the US continuous-testing annual report executable | domain | high | 6595–6599 |
| 9 | Preserve latent failure thresholds across degradation steps | correctness | high | 6485, 6750 |
| 10 | Account for interrupted work that consumes resources without completing scope | correctness | high | 6653, 6761 |
| 11 | Prove yard car-time with exact finite-window accounting | test | medium | 5116–5124, 6222 |
| 12 | Project EP 724 dwell using the carrier’s filed method | domain | medium | 6122, 6240 |
| 13 | Bind all four Rail Mill receipts to the same compiled artifact | test | medium | 6881–6888, 6924, 7149, 15798–15799 |
| 14 | Publish a measured T0 validity box with an actual gate producer | consistency | medium | 5061–5064, 5112, 5392, 15805–15807 |

I read lines 4220–7558 in full, checked the plan’s headings and relevant cross-references, and used the round 2 dispositions to distinguish new findings from adopted changes. The line numbers and deleted text below refer to `PLAN_round2.md`. The slice hunks map to D5 or D6 as indicated. Hunks in §§44–45 belong to the delivery integrator. The proposed contracts and fixture thresholds are design choices. No binding ruling needs reversal. I verified the cited rule text and inspected the Rail Mill tool source. Binary behavior and runtime qualification remain future evidence.

## 1. Wire M1 gates to the fixtures they require

**Analysis.** The round 2 graph passes its declared checks, but several edges lead to an earlier proxy for the required evidence. BD-0095 claims to compile the actual yard, maintenance and replay composition before BD-0100, BD-0103 and BD-0111 produce those interfaces. BD-0119 can file GATE-KERN-3 before its integrated transaction and restore tests exist. BD-0120 can file GATE-KERN-4 without BD-0115’s movement-envelope proof. BD-0175 can file GATE-YARD-1 without BD-0114’s kernel half of PO-YARD-2. BD-0121 also files the full company crew gate before the PO-CREW-9 pay reconciliation in BD-0174. I traced these dependencies through the actual bead rows. The proposed bead-edge additions leave all 269 existing beads acyclic.

Keep the early schema and dependency check in BD-0095. Compile the real interfaces in BD-0117. File the Shortline-1 company crew receipt with the company run, and keep the kernel HOS receipt with Train Sheet. For M1, the kernel truth-stop test can use a declared synthetic inspection breach before WP-49’s full reducer. The WP-24 twin fixture still checks actor equivalence. Scope the M1 HOS receipt to the US and synthetic boundary cases it actually executes. The Canadian profile requires a positive implementation and its own fixtures before GATE-CREW-4 admits it. The M1 Mexican missing-profile refusal already has a concrete expected outcome under ID-10.

**Patch.** D5 owns the schema witness and crew gate. The delivery integrator owns the remaining hunks and the corresponding §40 and §§44–45 registry updates.

```diff
@@ -4560,1 +4560,1 @@
-- **DESIGN (schema compilation witness; R2 review C item 1).** Before the solvers or yard algorithms exist, compile an import-only composition of the shared event and entity keys (`frr-core::key`), the shared service vocabulary (`frr-core::service`), the operating-plan input, the yard step, the crew journal, the maintenance reducer state and the injected replay implementation. Each shared nominal type resolves at its permitted owner in the §15.3 table and in §35.2. `WorldIdentity` references stay at the shared schema boundary, and world construction stays in Train Sheet. Two planted defects must fail: a leaf-to-kernel import fails the topology witness, and a second definition of `EventKey` fails the interface witness. BD-0095 carries this witness with the package-level check (ID-57).
+- **DESIGN (schema compilation witness).** BD-0095 compiles the shared keys, service vocabulary and operating-plan schema with a test `ReplayOracle` and installs the ID-57 dependency rule. BD-0117 compiles the actual yard step, crew journal, maintenance reducer state and kernel replay adapter together after their producer beads. Each shared nominal type resolves to its §15.3 and §35.2 owner. Use one core world-identity digest at the schema boundary and keep world construction in Train Sheet. The integrated witness must reject both a planted leaf-to-kernel import and a second nominal `EventKey`.
@@ -7541,2 +7541,2 @@
-| GATE-CREW-1 | Shortline-1 crew desk runs end to end with PO-CREW-1…9 green | M1 | No M1 exit |
-| GATE-CREW-2 | T-KERN-14 green with potency shown (guard mutation caught by `verify`; US-D exception passes) | M1 (with GATE-KERN-4) | No M1 exit |
+| GATE-CREW-1 | Shortline-1 crew desk runs end to end with PO-CREW-1…9 green, including the company-run pay reconciliation | M1, filed by BD-0175 | No M1 exit |
+| GATE-CREW-2 | T-KERN-14 US and synthetic M1 cases pass with potency shown: the guard mutation is caught by `verify`, the qualifying US-D control passes and a Mexican assignment without a loaded profile is refused. Canadian legal implementation and cross-border Canadian projections are checked under GATE-CREW-4 before that scope is admitted. | M1 (with GATE-KERN-4) | No M1 exit |
@@ -15731,3 +15731,3 @@
-| BD-0113 | test: unique keys, independent frontier monitor, forward assignment, zero-time caps, non-retroactive plan adoption | WP-22 | test | P0 | 0106, 0107 | Proves PO-KERN-1, PO-KERN-4, PO-KERN-5, PO-KERN-6, PO-PLAN-8 |
-| BD-0114 | test: conservation, custody, car-cycle accounting, capacity, circular wait, deadlock detection, progress class vs an enumerator; yard grants | WP-22 | test | P0 | 0108, 0111 | Proves PO-KERN-3, PO-KERN-7, PO-KERN-8, PO-KERN-9, PO-KERN-10, PO-PLAN-4, PO-PLAN-6, PO-PLAN-7, PO-YARD-2 (the kernel grant assert and the full §17.4 reserve-before-grant race, run alongside FX-KERN-8; BD-0101 proves the yard half) |
-| BD-0115 | test: no movement after must-stop; kernel duty logs verify | WP-22 | test | P0 | 0093, 0109 | Proves PO-KERN-18, PO-CREW-1, PO-CREW-2, PO-CREW-3 |
+| BD-0113 | test: frontier, atomic rollback and plan adoption across restore | WP-22 | test | P0 | 0106, 0107, 0111, 0112 | Proves PO-KERN-1, PO-KERN-4…6, PO-KERN-19 and PO-PLAN-8. Run FX-KERN-1…3, -6 and -7, including precommit cancel and fault injection. Produce the kernel half of FX-KERN-9 using the synthetic breach fixture; BD-0132 proves actor equivalence. |
+| BD-0114 | test: conservation, custody, car-cycle accounting, capacity, circular wait, deadlock detection, progress class vs an enumerator; yard grants | WP-22 | test | P0 | 0108, 0111 | Proves PO-KERN-3, PO-KERN-7…10, PO-KERN-20, PO-PLAN-4, PO-PLAN-6, PO-PLAN-7 and the kernel half of PO-YARD-2. Run FX-KERN-8 and the subcut and reservation race, including restore. BD-0101 proves the yard half. |
+| BD-0115 | test: validate movement envelopes against realized employee activity | WP-22 | test | P0 | 0093, 0109 | Proves PO-KERN-18 and PO-CREW-1…3 in the GATE-CREW-2 M1 scope. Exercise admission refusal, scored late disruption and a same-prefix admission defect. |
@@ -15737,3 +15737,3 @@
-| BD-0119 | gate: GATE-KERN-3 (blocking) | WP-22 | gate | P0 | 0113 | No M1 exit without it |
-| BD-0120 | gate: GATE-KERN-1 (M1), GATE-KERN-2, GATE-KERN-4, GATE-DET-INPUTS, GATE-DET-REPLAY | WP-22 | gate | P0 | 0016, 0114, 0116, 0117, 0118 | Kernel records filed. BD-0168 files GATE-KERN-5 from the actual daemon under saturation |
-| BD-0121 | gate: GATE-CREW-1, GATE-CREW-2 and GATE-REG-3 (HOS predicate) | WP-22 | gate | P0 | 0091, 0094, 0115 | Records filed; GATE-REG-3's HOS part runs BD-0088's rule rows through the WP-20 automaton and the kernel duty logs |
+| BD-0119 | gate: GATE-KERN-3 (blocking) | WP-22 | gate | P0 | 0113, 0114 | File the full scoped T-KERN-12 kernel fixture suite, frontier potency and the atomic rollback receipt. No M1 exit without it. |
+| BD-0120 | gate: GATE-KERN-1 (M1), GATE-KERN-2, GATE-KERN-4, GATE-DET-INPUTS, GATE-DET-REPLAY | WP-22 | gate | P0 | 0016, 0114, 0115, 0116, 0117, 0118 | File the kernel receipts, including the actual-duty and movement-envelope witness for GATE-KERN-4. BD-0168 files GATE-KERN-5 from the actual daemon under saturation. |
+| BD-0121 | gate: GATE-CREW-2 and GATE-REG-3 (HOS predicate) | WP-22 | gate | P0 | 0091, 0094, 0115 | File the applicable M1 rule rows, guard and factual-journal receipts. BD-0175 files the company GATE-CREW-1 receipt. |
@@ -15793,1 +15793,1 @@
-| BD-0175 | gate: GATE-GEN-SHORTLINE, GATE-GYM-SHORTLINE, GATE-PLAN-4, GATE-YARD-1, GATE-FA-7 | WP-32 | gate | P0 | 0084, 0172, 0174, 0268 | File the world-side and company receipts from the same run. Require the §27.10 sentinel shipment lineage, disruption, duplicate-settlement and disconnected-handoff mutations, plus the forced-default explanation |
+| BD-0175 | gate: GATE-GEN-SHORTLINE, GATE-GYM-SHORTLINE, GATE-PLAN-4, GATE-YARD-1, GATE-CREW-1, GATE-FA-7 | WP-32 | gate | P0 | 0084, 0114, 0172, 0174, 0268 | File the world-side and company receipts from the same run. Require both halves of PO-YARD-2, the PO-CREW-9 pay receipt, the §27.10 sentinel shipment lineage, disruption, duplicate-settlement and disconnected-handoff mutations, and the forced-default explanation. |
```

For the delivery integrator, add `0047, 0082` to BD-0101 for the independent queue harness and the named yard fixtures, `0103` to BD-0117 for the actual maintenance interface, and `0113` to BD-0132 for the kernel half of FX-KERN-9. Make WP-10 a direct prerequisite of WP-19 and record `BD-0101 ← BD-0047` in §45.1. Move the integrated composition acceptance sentence out of BD-0095 into BD-0117. Update the WP-20, WP-22 and WP-32 gate cells to file GATE-CREW-1 in WP-32. In BD-0104, name the local ownership and state tests as partial proofs of PO-MOW-3 and PO-ASSET-3. The actual possession race needs WP-22’s adapter and the actor-isolation case needs WP-24’s twin harness. The early proofs remain useful while those integrations are built.

## 2. Separate actor acceptance from private event scheduling

**Analysis.** §27.6 advances the actor’s clock after a private truth stop. §15 simultaneously validates `submit` against a kernel `Boundary`, and `AtTick` uses the truth frontier. An action can consequently be stale in a running twin and fresh in a frozen twin, or receive a different result after a lost reply. Returning the same ticket *shape* cannot establish transcript equality if the ticket or refusal depends on a private event key. This is a remaining CF-02 gap after the adopted truth-stop work.

Use the actor boundary to make acceptance and retry decisions. Use the private frontier only to assign an event key after acceptance. The split also gives deadline races and partial-batch recovery a single ordering rule. For an already accepted action whose private scheduling is too late, record the outcome in the private actuation ledger and let the declared reports carry the consequence. This keeps the existing prohibition on retroactive execution.

**Patch.** D5, with the actor receipt referenced from §§27 and 31.

```diff
@@ -4438,3 +4438,3 @@
-- A committed report delivery can schedule a forward `Decision` event (§15.8). `run_until` returns after committing that event. The returned `Boundary` carries the frontier and pins each decision point (DP) to the principal's delivered belief revision at that boundary, which is the information cut the agent answers against.
-- Retried answers reuse that DP identity and the §31 idempotency contract. A fault or budget boundary never exposes a provisional delivery or DP: the report sink reads committed deliveries only (§15.4.7).
-- Answers are submitted through `submit`. The earliest application point of any decision-originated effect is `(t, r+1, Grant)` for a grant, or `(t + latency, 0, φ)` when the desk declares an organizational latency.
+- A committed report delivery can schedule a forward `Decision` event (§15.8). `run_until` returns its private kernel `Boundary`. Roundhouse independently pins each outward DP to its actor-session clock, desk owner and recipient's delivered belief revision (§27.6), including cadences after a private stop.
+- The actor session resolves §31 idempotency before current-DP freshness on a retry. A new answer is validated and given a stable action ID against the actor boundary. Commit the accepted disposition and deduplicate its private submission by action ID. A budget or fault boundary exposes committed deliveries only (§15.4.7).
+- `submit` consumes accepted actions at the actual private kernel boundary. For a live world the earliest permitted key is in the next round or at the later valid requested tick. Fixed requested ticks already elapsed at private actuation yield a private timed-out outcome and no queue insertion. The actor receipt contains the action ID and actor disposition, with no private key or truth-frontier field.
@@ -4457,3 +4457,3 @@
-    /// Inserts accepted actions strictly after `self.frontier.last`. Refuses a stale boundary (RC-6xx).
-    /// On a truth-stopped world it holds them instead (below); the stop itself is never a refusal reason.
-    pub fn submit(&mut self, at: &Boundary, actions: &[AcceptedAction]) -> Result<Vec<ActuationTicket>, KernelFault>;
+    /// Trusted adapter only. `at` is the current private boundary, never an actor token.
+    /// Preflight a batch before mutation. Atomically record each new private outcome, queue insertion or hold with its stable action ID.
+    pub fn submit(&mut self, at: &Boundary, actions: &[AcceptedAction]) -> Result<Vec<ActuationTicket>, KernelFault>;
@@ -4476,1 +4476,1 @@
-- **Held effects.** `submit` on a stopped world accepts every action the running world would accept. It returns tickets of the same shape, with keys reserved after the stop frontier that never execute, and records each action as a `HeldEffect` with the private outcome `ActuationOutcome::HeldAtStop`. Refusals for other reasons (a stale boundary, a malformed action) are exactly those of a running world, so the kernel's `submit` behaves identically on Twin-A and Twin-B. At authorized closure, `close_held` marks each still-held effect `CancelledAtClosure` exactly once (D8 PO-GYM-12 counts the matching actor DPs). How any of this reaches the actor is D8's closure contract, not the kernel's.
+- **Held effects.** Every actor-accepted action is recorded under the same stable action ID. On a stopped world it enters the private held ledger with `HeldAtStop`, without allocating an event key or modifying the frozen queue. At authorized closure, `close_held` marks each held effect `CancelledAtClosure` exactly once. Extend FX-KERN-9 with a future cadence, an actor-stale answer, a fixed-tick answer and a lost-reply retry across restore. Both actor transcripts match through disclosure, and each new action has one private disposition.
@@ -4747,2 +4747,2 @@
-pub enum EffectTime { NextRound, AtTick(Tick) }      // AtTick must be > frontier.t; otherwise refused
-pub struct ActuationTicket { pub action: ActionId, pub key: EventKey }
+pub enum EffectTime { NextRound, AtTick(Tick) }      // proposal validates against the actor clock; insertion validates against the private frontier
+pub struct ActuationTicket { pub action: ActionId, pub key: Option<EventKey> }  // evaluation-only; None for holds and private timeouts
```

Register the timed-out disposition in the private outcome vocabulary and update PO-KERN-15 to compare actor receipts and private dispositions under their respective contracts.

## 3. Hold single-track direction until the last claim clears

**Analysis.** §15.7 admits a second train in the same direction if its other claims fit. `TrafficSegment` stores a single `TrainKey`, so it cannot represent both holders. If A’s clearance clears the only stored owner while B still occupies or has a valid reservation into the segment, an opposing request can see the segment as direction-free. If the implementation instead serializes every following train, the model can bias corridor capacity and the apparent value of a project. The earlier last-receiving-track race covers exclusive capacity. It does not exercise a shared grant with multiple owners.

Use the existing `GrantId` to represent each directional claim. Keep direction acquisition and release in the reservation transaction. A cheap safety fixture needs two same-direction trains in distinct units, an opposing request, and a cancellation or clearance across restore.

**Patch.** D5.

```diff
@@ -4624,1 +4624,2 @@
-pub struct TrafficSegment { pub units: Vec<UnitId>, pub direction_lock: Option<(Direction, TrainKey)> } // single track between control points
+pub struct TrafficSegment { pub units: Vec<UnitId>, pub direction_lock: Option<SegmentDirectionClaims> }
+pub struct SegmentDirectionClaims { pub direction: Direction, pub holders: BTreeSet<GrantId> }  // nonempty; reservation or occupied claim
@@ -4676,1 +4677,1 @@
-   - the direction lock is free or already held in the same direction; and
+   - the direction is free or matches every live claim. Add this grant's membership atomically. Remove only that membership on unused cancellation or actual tail clearance of the segment. Direction becomes free when the last member leaves; and
@@ -5378,1 +5379,1 @@
-| PO-KERN-20 (new, R1 review C item 3) | Reservation atomicity: one kernel transaction acquires every resource an individual move, cut or possession needs; two grants never both hold the last unit of a resource; a release frees only claims owned by the releasing grant; an expired unused reservation releases no occupied track | FX-KERN-8, PO-YARD-2, PO-MOW-3 race fixtures; an assign-after-grant mutation must fail |
+| PO-KERN-20 | Reservation atomicity: acquire every resource for an individual move, cut or possession in one transaction. Two grants cannot both acquire the last capacity. Each release affects only its own claim, and expiry cannot free occupancy. Opposing direction stays excluded until the last live same-direction claim clears. | FX-KERN-8, PO-YARD-2 and PO-MOW-3. Add a two-holder direction case with an opposing request, one unused cancellation, actual tail clearance and restore. Mutations that assign after grant, release direction on first clearance or free occupancy on expiry must fail. |
```

## 4. Check resource continuity and reconcile the future run calendar at cutover

**Analysis.** The dated capacity sweep catches overlapping claims. It can still accept two nonoverlapping jobs whose shared engine or crew cannot get between them in time. The instruction to include positioning leaves the checker without the endpoints or independent proof needed to catch an omitted move. A second gap appears after adoption. The committed frontier orders the old service-start event, but does not determine whether a queued, undispatched occurrence still has authority to start. Protecting all old events can dispatch superseded trains. Dropping them wholesale can strand cars, relinquish occupied track or erase a missed connection.

Pair the sweep with a per-resource continuity check. Bind a cutover disposition for each live commitment and queued occurrence. Check contingent claims jointly in every branch being certified, including a branch in which two independent contingencies both trigger. This lets an agent repair a precise problem such as an absent deadhead leg, an infeasible turnaround or an unresolved booked connection.

**Patch.** D5. Carry the cutover disposition into §30.4 and the integrated PO-PLAN-8 fixture in BD-0113.

```diff
@@ -5656,1 +5656,1 @@
-**DESIGN (resource-claim sweep).** Each executable occurrence compiles into dated half-open resource claims `[start, release)` for its crew, locomotives, tracks, switching leads, tests and every other required resource, including positioning, turnaround and any open commitment carried in across the horizon boundary. The checker sweeps starts and releases independently against capacity, touching only the resources that carry claims, and checks compatibility. For each conflict it returns the resource, the intersecting interval and the contributing occurrence IDs, which gives an agent an actionable repair (this engine, these two runs, this first overlap). An aggregate capacity certificate names the horizon and the resources it covers; aggregate planning stays available for horizons where no individual assignment is claimed. A claim of executable assignment requires the dated witnesses.
+**DESIGN (dated resource witness).** Compile each occurrence and surviving commitment into half-open capacity claims and a chronological chain for each assigned mobile resource. Each chain starts at its evidenced location and availability and joins each release location to the next start by a checked positioning leg and required turnaround, including crew duty, locomotive fuel and applicable rights. Sweep capacity with releases before starts at equal ticks. Report overloads with interval and contributing occurrences, and continuity failures with locations and earliest feasible start. Check jointly reachable contingency branches against the same capacities. An aggregate certificate remains available for horizons or unresolved branches without individual assignment evidence and states its exact coverage.
@@ -5678,2 +5678,2 @@
-   - **Cutover check (DESIGN; R2 review C item 3).** The §30.4 cutover checker sweeps the union of the surviving commitments and the proposed occurrences (§16.6 resource-claim sweep). The union and its capacity inputs are bound to the check receipt. At activation, the kernel rechecks against the currently affected leases before switching versions. A realized release feeds the ordinary resource event path.
-   - **PO-PLAN-1/8 fixture (cutover union).** The old plan's last local holds the only eligible engine and crew beyond the new plan's first scheduled departure. Each plan alone passes. The union fails and names both occurrence IDs. A revision that delays the departure until the resource release plus the applicable turnaround passes. Include an occurrence that crosses a service-day boundary and an open reservation at the activation cut.
+   - **Cutover check (DESIGN).** Bind to the receipt the union of surviving commitments and proposed occurrences, the dated resource witness and a disposition for each affected old occurrence: carry, supersede before start, or retire at its declared migration boundary. At activation recheck affected leases and commit the dispositions and new version atomically. A queued start validates its issued occurrence against that index. A superseded start credits no work, frees no occupied resource and retains its booked-service history. Realized releases use the existing resource event path.
+   - **PO-PLAN-1/8 fixture.** The old local and new departure each pass alone and fail together when they share the only eligible engine and crew. Also leave a nonoverlapping gap too short to reposition them and require the precise earliest feasible start. The repaired schedule passes. Across restore, a queued superseded start does no work, while a carried in-flight run retains its leases. Include an overnight run, an open reservation and a branch in which two independently triggered contingencies contend.
```

## 5. Give yard steps explicit reservation and completion inputs

**Analysis.** The round 2 leaf split is sound. The remaining signatures cannot implement its promised tests. `CarView` supplies a length, block and consist revision. It supplies neither the reservation the test is supposed to stub nor the executing key the yard needs to timestamp its outputs. Several delayed completions lack a job generation. `StaleJob` is classified as an integrity fault even though an outage can legitimately supersede an already queued completion. The type sketch also promises a core-only yard while its public events name `frr-plan::schema::ServiceRun`, and its job types name `frr_crew::AssignmentRef`. Finally, crate-scoped Rust visibility cannot make a constructor in `frr-core` callable by just one sibling crate. A composition test should check the real callable API and value ownership. [Rust Reference on visibility](https://doc.rust-lang.org/reference/visibility-and-privacy.html).

Expose a small read-only input for the yard. The kernel still owns all resource mutation and clock sequencing. Use a common completion token even on the fast path, so interrupted sort, inspection, assembly and local jobs all have the same retry semantics. Place the *value* definitions used by multiple pure leaves at the root, with compatibility re-exports where useful.

**Patch.** D5. Mirror the ownership changes in §35.2 and use the revised `YardInputs` in BD-0100 and BD-0111.

```diff
@@ -4341,1 +4341,2 @@
-| `EntityKey`, `EntityKind`, `Phase`, `EventKey`, `ConsistRevision` | `frr-core::key` (new module, a typed-ID module under spine §8's `frr-core` row) | Train Sheet. Only the kernel mints keys and consist revisions and assigns event order (ID-47). | Plain values: `Copy`, ordered, no constructor outside `frr-kernel` except in fixtures. `EntityKind` values are registered in `registries/entity_kinds.toml`. |
+| `EntityKey`, `EntityKind`, `Phase`, `EventKey`, `ConsistRevision`, `UnitId`, `SegId`, `GrantId`, `RailroadId` | `frr-core::key` | Train Sheet owns minting and committed ordering (ID-47). | Ordered values with checked construction or decode. The kernel mints through its own counters and checks world membership at admission. Lint checked construction to the minting, decoding and fixture sites. `EntityKind` values are registered in `registries/entity_kinds.toml`. |
+| `ServiceRun` and its component value types, `AssignmentRef` | `frr-core::service` | Trip Plan owns run expansion. Extra Board owns assignment records. | Re-export from the owning subsystem where its schema already uses the name. Yard imports the shared values, including the existing `YardId` and the registered `TrackId` and `BlockId`, without importing plan, crew or kernel behavior. |
@@ -5987,1 +5988,5 @@
-pub trait CarView { fn car(&self, k: EntityKey) -> Option<CarFacts>; fn train_consist(&self, t: EntityKey) -> Option<ConsistRevision>; }
+pub trait YardInputs {
+    fn car(&self, k: EntityKey) -> Option<CarFacts>;
+    fn train_consist(&self, run: ServiceRun) -> Option<ConsistRevision>;
+    fn receiving_grant(&self, train: EntityKey, track: TrackId) -> Option<GrantId>;
+}
@@ -5993,1 +5998,1 @@
-pub fn step(state: &YardState, cars: &dyn CarView, ev: &YardEvent, out: &mut YardOutputs) -> Result<(), YardFault>;
+pub fn step(state: &YardState, input: &dyn YardInputs, at: EventKey, ev: &YardEvent, out: &mut YardOutputs) -> Result<(), YardFault>;
@@ -5996,2 +6001,2 @@
-pub enum YardFault { UnknownTrack(TrackId), OverCapacity { track: TrackId, by_mm: u64 }, StaleJob { job: JobId, rev: u32 },
-                     MissingReservation { train: EntityKey } }   // the kernel adapter maps each to an RC-5xx integrity fault
+pub enum YardFault { UnknownTrack(TrackId), OverCapacity { track: TrackId, by_mm: u64 },
+                     MissingReservation { train: EntityKey } }   // RC-5xx for a current assignment with an invalid reservation
@@ -6015,1 +6020,2 @@
-- `CarTransition` records carry the committing key and the exact modeled times (§16.8). That record is a trace row, not an event. Planned offsets inside a batch are diagnostics until the corresponding state change commits. A stale completion after an interruption checks the job revision (`job_rev`), preserves completed work and releases only the claims still owned by that job.
+- `CarTransition` records carry the committing key and exact modeled times (§16.8). Planned offsets are diagnostic until the corresponding state change commits. Every delayed job completion, including the single-batch fast path, carries `(job: JobId, revision: u32, step: u16)`. A recorded superseded revision or an already committed step yields an empty delta and a private disposition. A never-issued token is an integrity fault. The interrupt transaction releases only its own unoccupied claims. Only a current completion can move cars, consume a grant or credit work.
+- In BD-0101, supply a valid named grant, no grant and a mismatched grant through the same `YardInputs` adapter used by Train Sheet. The full kernel fixture interrupts a cut, issues a replacement and delivers the old completion after restore. The old event must produce zero moves, releases and work credits.
```

In the same integration, move the `ServiceRun` definition from §16.4 to the stated core owner and re-export it. Move the `UnitId`, `SegId` and `RailroadId` declarations from §15.6 to that shared identity table’s implementation. Keep `IlId` local to the kernel. Apply the completion token to the delayed event variants in the §17.4 sketch, including `SortDone`, so the executable signature matches the prose.

## 6. Preserve complete open duty facts and apply the correct monthly scope

**Analysis.** The independent verifier is a round 2 improvement. Its open-interval type drops facts available in the closed record, including carrier, jurisdiction, job, release and cause. A `Deadhead { to }` alone also cannot distinguish transport to an assignment from transport to final release. When the next obligation becomes due during an open interval, the verifier has to wait for closure or infer a fact the guard may already have projected incorrectly.

The US monthly amount needs a distinct accounting key. FRA’s interpretation applies the 276-hour limit per railroad to an employee who voluntarily works for multiple railroads. It treats service across railroads separately for the consecutive-days obligation and resets the monthly count immediately at the applicable month boundary. A generic per-employee counter can therefore refuse a feasible call or fail to carry the correct consecutive-day history. Keep two other distinctions explicit. Section 21103(d) ties the wreck or relief allowance to emergency-related work and the end of the emergency. Section 228.19 has its own reportability and filing rules, including a conditional electronic-recordkeeping exception. A cap exception, a reportable instance and a filed report are distinct outcomes. [FRA final interpretations, §§IV.B, IV.C and V.C](https://www.govinfo.gov/content/pkg/FR-2012-02-29/html/2012-4732.htm), [49 U.S.C. §21103](https://uscode.house.gov/us/usc/119-124/t49/s21103/), [49 CFR §228.19](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-228/subpart-B/section-228.19).

**Patch.** D5. Carry the fixture into BD-0094 and T-KERN-14.

```diff
@@ -7310,1 +7310,1 @@
-| US-A1 | No duty in a calendar month after 276 h "in on-duty time, waiting or deadhead time, or other mandatory carrier service" | (a)(1) |
+| US-A1 | Apply the 276 h limit to the union of counted service intervals for the employee, carrier and calendar month. Split intervals at the pinned month boundary. Preserve cross-carrier service for US-A4 under its separate applicability. Record FRA enforcement-discretion cases separately from statutory pass status. | (a)(1); FRA 77 FR 12408 §§IV.B.7, IV.C, V.C |
@@ -7317,3 +7317,3 @@
-| US-C3 | Each instance beyond the (c)(1) limits is reported to the Secretary | (c)(3) |
+| US-C3 | Evaluate reportability independently of the cap and rest dispositions. Resolve the applicable §228.19 category and filing path, including the ordinary 30 days after calendar month-end and the evidence required for the electronic-recordkeeping exception. | (c)(3); 49 CFR §228.19(a), (b), (f), (h) |
 | US-C4 | If limbo plus on-duty time exceeds 12 h, additional off-duty time equal to the excess. In FRA's example (11.5 h + 3 h) that is 2.5 h. | (c)(4) |
-| US-D | Wreck or relief train crews may be on duty up to 4 additional hours in any 24-hour period during an emergency | (d) |
+| US-D | Up to 4 additional hours in any 24 elapsed hours for a covered wreck or relief train employee performing work related to the emergency. End the allowance when the track is cleared and the line is open to traffic. | (d) |
@@ -7401,1 +7401,4 @@
-pub struct OpenActivity { pub activity: ActivityKind, pub since: Tick, pub tour: TourId, pub location: LocRef }
+pub struct OpenActivity { pub facts: ActivityRecord, pub opened_by: EventKey }
+// Use the same factual fields for open and closed activities. In the view, `facts.to` is the evaluation tick, never a release fact.
+// Record transport purpose from the ordered movement instruction (to assignment, from assignment toward final release, or other).
+// Actual report, release, accommodation availability and qualifying-cause facts have their own committed keys and evidence.
@@ -7417,1 +7420,1 @@
-   - When a limbo cap would be exceeded, the verifier records either a violation or, where a US-C2 exception applies, a reportable instance with the exception reference.
+   - Record the raw elapsed quantities, cap disposition, any directly applicable exception, reportability and discharge separately. Test an open deadhead before and after month-end, voluntary service for two carriers, and an emergency that ends during the tour. The open-prefix result must agree with a replay cut at the same instant. Include exact-boundary controls and preserve ID-52's default limbo interpretation.
```

## 7. Implement Mexico’s verified inspection cadence

**Analysis.** Round 2 left Table 9 and §4.2 as hypotheses because the source response truncated before them. The definitive DOF publication exposes both. It also supplies an independently useful §4.1.1 automated-inspection branch. Table 9’s minimum spacing means two checks on the same day cannot satisfy the twice-weekly obligation. Its prior-year traffic predicate uses strict `> 10 MTB`; equal and greater-than fixtures distinguish implementations. A separate pre-use condition matters on an infrequently used siding and on excepted track. Applying the distinct class-6 inspection calendar to ordinary freight would add a source error. The definitive text was published May 24, 2024. Counting 180 calendar days starting the following day gives November 20, 2024, consistent with the existing catalog date. [DOF publication record](https://sidof.segob.gob.mx/notas/5728410), [Definitive NOM-003-ARTF-2023, §§1.2, 2.57, 4 and 13.1](https://sidof.segob.gob.mx/notas/docFuente/5728410).

**Patch.** D6. Add the known-answer cases to PO-MOW-1 and the WP-49/Rule Book handoff.

```diff
@@ -6605,3 +6605,7 @@
-**FACT / HYPOTHESIS / DESIGN (Mexico; R2 review C item 8).** Start with SRC-MX-010, NOM-003-ARTF-2023 (in force 2024-11-20 per the App. J registry entry; not re-read). FACT from the SIDOF text read 2026-11-27: §1.2 applies the standard to the general railway lines ("vías generales de comunicación ferroviaria") and to the concessionaires and assignees providing public rail transport, and excludes tracks inside an installation that are not part of the general system and isolated urban rapid-transit tracks. Sections 3.1.1–3.1.2 send inspection requirements to "numeral 4, Tabla 9". Chapter 5 is the separate class-6 chapter ("Especificaciones de seguridad para vías clase 6"), for speeds above 145 km/h for passengers and 125 km/h for freight, so any §5.x provision, including §5.16, sits under that higher-class applicability. **HYPOTHESIS (review-reported; §4 was truncated in the text read):** §4 Table 9 gives ordinary inspection cadence by track role and use, and §4.2 governs special-inspection applicability once Table 9 and §4.2 are transcribed, keep visual, geometry and internal-rail evidence typed, and never import a chapter-5 internal-inspection cadence into the ordinary freight profile, which would create a new classification error. **Fixture:** a main track, a siding and an installation track outside the rule's scope, followed by an event that opens a special-inspection case. A routine-inspection receipt must not silently discharge the special case. [NOM-003-ARTF-2023](https://sidof.segob.gob.mx/notas/docFuente/5728410)
-
-Round 1 text of this paragraph: "Canada and Mexico receive their own reviewed regime specifications." The two profiles above are that first step; OPEN-MOW-3 tracks transcription and fixture checks.
+**FACT / DESIGN (Mexico, SRC-MX-010).** The definitive NOM-003-ARTF-2023 was published 2024-05-24 and takes effect 2024-11-20 under §13.1. Section 1.2 covers the general railway system and specified operators, excluding installation tracks outside the system and isolated urban rapid transit. Sections 3.1.1–3.1.2 point to §4 and Table 9. Chapter 5, including §5.16, has its own class-6 applicability. [Definitive NOM-003-ARTF-2023](https://sidof.segob.gob.mx/notas/docFuente/5728410)
+
+- **FACT, Table 9.** For excepted and Class 1–3 main tracks and sidings, check one inspection per week with at least three days between inspections, or before use when used less than weekly. Passenger trains or prior-year traffic above 10 MTB trigger twice weekly with at least one day between inspections. Excepted track also requires the designated infrastructure personnel's pre-use inspection. Other excepted and Class 1–3 tracks require monthly inspection with at least 20 days between inspections. Class 4–5 tracks require twice weekly with at least one day between inspections. Preserve the §2.57 gross-tonnage basis and §4 actual visual coverage, including the separate traversal conditions for mains and sidings.
+- **FACT, §§4.1.1 and 4.2.** Covered Class 4–5 track and covered Class 3 passenger track have an additional automated inspection profile. The regular branches include annual inspection at or below 40 MTB and at least twice in a calendar year with at least 160 days between inspections above 40 MTB. Pin the passenger-only, interrupted-operation and excluded-section branches separately. Potentially damaging events require prompt special inspection of the affected track, including before operation where required by the applicable predicate. Accelerated or sudden deterioration triggers a joint special-inspection case.
+- **DESIGN.** Encode count, minimum spacing, pre-use, traversal and special-response obligations independently. Preserve visual, automated geometry, internal-rail and special evidence as distinct inputs. Leave unresolved calendar anchoring and special-response applicability explicit. Use the pinned scenario calendar for synthetic tests. Do not inherit the chapter-5 profile into ordinary freight.
+- **Fixture.** Compare 10 MTB exactly with one source-unit increment above it, a twice-weekly count with insufficient spacing, an infrequently used siding, an outside-scope installation track, and a post-event affected span with only a routine receipt. Exercise the automated branch independently so a visual receipt cannot satisfy it.
+
+OPEN-MOW-3 tracks independent transcription checks, calendar and operator evidence, and remaining branches.
```

The first deleted paragraph above needs its exact round 2 wording when applying the hunk. Its source line is reproduced here as the applyable replacement anchor.

```diff
@@ -6605,1 +6605,1 @@
-**FACT / HYPOTHESIS / DESIGN (Mexico; R2 review C item 8).** Start with SRC-MX-010, NOM-003-ARTF-2023 (in force 2024-11-20 per the App. J registry entry; not re-read). FACT from the SIDOF text read 2026-11-27: §1.2 applies the standard to the general railway lines ("vías generales de comunicación ferroviaria") and to the concessionaires and assignees providing public rail transport, and excludes tracks inside an installation that are not part of the general system and isolated urban rapid-transit tracks. Sections 3.1.1–3.1.2 send inspection requirements to "numeral 4, Tabla 9". Chapter 5 is the separate class-6 chapter ("Especificaciones de seguridad para vías clase 6"), for speeds above 145 km/h for passengers and 125 km/h for freight, so any §5.x provision, including §5.16, sits under that higher-class applicability. **HYPOTHESIS (review-reported; §4 was truncated in the text read):** §4 Table 9 gives ordinary inspection cadence by track role and use, and §4.2 governs special inspections after a potentially damaging event. DESIGN: encode covered network scope, ordinary inspection cadence and special-inspection applicability once Table 9 and §4.2 are transcribed, keep visual, geometry and internal-rail evidence typed, and never import a chapter-5 internal-inspection cadence into the ordinary freight profile, which would create a new classification error. **Fixture:** a main track, a siding and an installation track outside the rule's scope, followed by an event that opens a special-inspection case. A routine-inspection receipt must not silently discharge the special case. [NOM-003-ARTF-2023](https://sidof.segob.gob.mx/notas/docFuente/5728410)
+**FACT / DESIGN (Mexico, SRC-MX-010).** Apply the verified Table 9, §4.1.1 and §4.2 profiles and fixtures specified above, with §1.2 applicability and the distinct class-6 branch. [Definitive NOM-003-ARTF-2023](https://sidof.segob.gob.mx/notas/docFuente/5728410)
@@ -6791,1 +6791,1 @@
-| OPEN-MOW-3 (narrowed by R2 review C item 8) | **OPEN** Rule Book and Section Gang. Transcribe and independently fixture-check the scoped SRC-CA-019 and SRC-MX-010 branches in §18.5, including NOM-003-ARTF-2023 §4 Table 9 and §4.2, which round 2 could not read. Record regulator, version, track applicability, operator evidence and the remaining uncovered branches per functional. (Round 1: review Canadian and Mexican inspection regimes and evidence coverage by functional.) | Use declared synthetic rules or scoped legal unknowns until the applicable branch and its evidence pass. |
+| OPEN-MOW-3 | **OPEN** Rule Book and Section Gang. Independently fixture-check the verified Canadian and Mexican rows in §18.5, including NOM-003-ARTF-2023 Table 9 and §§4.1.1–4.2. Record the version, track applicability, calendar and tonnage bases, operator evidence and any uncovered branch per functional. | Use declared synthetic rules or scoped legal unknowns until the applicable branch and its evidence pass. |
```

## 8. Make the US continuous-testing annual report executable

**Analysis.** Round 2 correctly added field verification and explicitly deferred the unverified annual-report detail. The eCFR now supplies the missing grounding. Section 213.240(g) uses the end of the **calendar year**. Section 213.237(a) and (d) use an **owner-defined 12-month period**. Both use 45 days. Reusing one due date can pass every test whose owner’s period happens to end December 31. Section 213.240(c) also requires the mode to be recorded before the test begins, with a dated and located change record when switching mode during a test. This prevents accidentally crediting a retrospective declaration.

Keep these requirements in the same ledger and due-event interface already adopted. A single non-calendar-year fixture distinguishes the two reporting clocks. Keep the missed verification and the prescribed pending protection as separate findings, so a speed protection event cannot erase what happened at the verification deadline. [49 CFR §213.240(c), (e) and (g)](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-213/subpart-F/section-213.240), [49 CFR §213.237(a) and (d)](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-213/subpart-F/section-213.237).

**Patch.** D6.

```diff
@@ -6597,3 +6597,5 @@
-**DESIGN (continuous-test branch).** Treating a survey pass as a fully disposed inspection outcome omits the follow-up demand and can make a tester schedule look feasible while it has no field-verification capacity. Keep the ordered passage ledger (§18.4) and the §213.237 reducer, and add a scoped branch that carries test mode and purpose, actual coverage, indication key, severity class, suspect span, assigned field verifier, verification disposition, and applied or cleared protection. Each indication creates identifiable follow-up work, scheduled from the indication time against its applicable limit, which consumes the same qualified workers and possession resources as other §18 jobs, including when Track Time is scarce (§18.6). Keep any records or reports the pinned rule requires. Acquisition, disposition and delivered observation stay independent clocks. The pinned rule decides which inspection evidence credits which coverage, so fixtures for one method never admit another. An unimplemented applicable branch stays unqualified.
+**DESIGN (continuous-test branch).** Carry the test mode and purpose declaration before test start, plus the time and milepost of the start and any mode change (§213.240(c)). Keep actual coverage, indication key, severity, suspect span, qualified field verifier, verification disposition and protection events. Follow-up work uses the normal qualifying labor and possession resources (§18.6) and the indication-time clock. Record verification timeliness and pending protection independently. The pinned rule determines credit to inspection coverage. Acquisition, disposition and recipient delivery retain separate clocks.
+
+**FACT / DESIGN (annual report).** §213.240(g) requires an electing track owner to submit a report within 45 days after each calendar year-end. Generate an independent due event and keep per-segment owner, division, subdivision, segment ID and limits, length, track number, class, annual MGT, stop-and-verify and continuous test counts, defects and service failures. Bind the scope and filing evidence separately from §213.237(a)/(d)'s owner-defined window. [49 CFR §213.240(g)](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-213/subpart-F/section-213.240)
 
-**PO-MOW-1 fixture extension (R2 review C item 7).** Include a repaired service failure and another failure on subsequently relayed scope, a broken rail with unknown cause, two consecutive annual misses with the (d)(1) response, and a separate marking obligation under (e). On the continuous-test branch, restore service after an indication, miss the applicable field limit and require the prescribed pending protection. Repeat with a properly designated alternate-purpose test and with a timely field-verification control. A scan-completion-only implementation fails.
+**PO-MOW-1 fixture extension.** Preserve the repair-versus-relay, unknown-cause, two-year response and marking cases. In continuous testing, check a missed field limit with pending protection, a properly designated alternate-purpose test and a timely verification control. Use a non-calendar owner period, a test-mode change and a timely §213.237 filing with a missing §213.240(g) report. The missed calendar-year obligation must be detected independently.
```

## 9. Preserve latent failure thresholds across degradation steps

**Analysis.** Train Sheet pins stable draw addresses, but `DegradationLaw::advance` can still take a fresh draw per call. Adding an inspection, changing the partition of a passage stream or taking a finer epoch can change which latent failure a policy faces before any physical mechanism changes. Draw-key tests pass if every individual draw is stable. The resulting comparison still changes because one policy consumed a different sequence of opportunities. This can make an inspection plan appear valuable through bookkeeping alone.

For cards with a cumulative hazard or usage-life representation, keep the sampled threshold and accrued exposure on the installation and recurrence. Inspection may detect an existing defect and a physical intervention may change future evolution. Administrative cuts and no-information inspections leave the latent clock intact. Preserve existing empirical and transition-kernel forms, with a declared cadence and a narrower claim where the law lacks partition invariance.

**Patch.** D6.

```diff
@@ -6485,1 +6485,1 @@
-**DESIGN** Author cards as reviewable, versioned source rows with units, state meaning, support, provenance, missing uncertainty and calibration role. Compile them to content-addressed runtime artifacts. Each load checks the support of the complete query, including categorical regime, intervention history and the version pin. Out-of-support evaluations refuse by name or use a separately declared fallback card. The receipt records which path ran. (B6:592–632, CF-05, CF-07.)
+**DESIGN** Author versioned source rows with units, state meaning, support, provenance, uncertainty and calibration role. Compile them to content-addressed runtime artifacts and check categorical regime, intervention history and version support. Record refusal or the separately admitted fallback. For a usage-life or cumulative-hazard card, persist the mechanism, installation and recurrence identity, accrued exposure and one keyed threshold per latent transition. Advance against that threshold and place the crossing at its first supported tick. A new observation, checkpoint or administrative remap does not resample it. A real intervention updates the relevant law or clock only as the typed action specifies. A law with discrete cadence declares its canonical step and any limit on comparing different partitions. (B6:592–632, CF-05, CF-07, §15.10.)
@@ -6750,1 +6750,1 @@
-| PO-ASSET-2 (was B6 PO-DEG-2) | **DESIGN** Cumulative exposure is monotone and typed resets are bounded. Wear that removes active crack depth must pass. A global crack clamp or history reset on a map edit must fail. |
+| PO-ASSET-2 (was B6 PO-DEG-2) | **DESIGN** Cumulative exposure is monotone and typed resets are bounded. Wear that removes active crack depth passes. With one pinned threshold, compare one constant-regime exposure interval against the same interval split by a checkpoint, a zero-information inspection and a remap. Expect the same first supported crossing and successor draw identity. A global crack clamp, a redraw per `advance` or a history reset on a map edit fails. |
```

## 10. Account for interrupted work that consumes resources without completing scope

**Analysis.** §18.6 emits costs only for completed scope. A possession can consume paid setup and equipment time or incur material waste, then release without completing a usable length. Pricing only completed jobs lets a policy repeatedly reserve and abandon expensive windows without bearing their resource cost. Posting the full job at start creates the opposite error. CF-06 already provides the correct handoff: committed usage facts describe what was consumed, completed work describes the physical change, and Paymaster applies the accounting treatment.

The decisive case is a zero-completion mobilization followed by a resumed job. Both incurred quantities must survive replay. Only the completed physical scope changes installation history.

**Patch.** D6. Feed the two identities into §23’s existing detailed-event bridge.

```diff
@@ -6653,1 +6653,1 @@
-**DESIGN** Inspections, grinding, relaying, stabilization, turnout work and bridge work each carry a physical scope and a directed effect on supported track. A program can change both running capacity and the feasible use of yards, routes, crews and power. Track time includes approach, setup, clearances and release activities represented by the world. A work overrun occupies or closes resources until a valid simulated release. An interrupted job changes condition and emits costs only for its completed scope. Replay and retries identify that scope through immutable work completion IDs.
+**DESIGN** Inspections, grinding, relaying, stabilization, turnout work and bridge work carry a physical scope and a directed effect on supported track. A program can change capacity and the feasible use of yards, routes, crews and power. Track time includes approach, setup, clearances and release, and an overrun occupies resources until valid release. A completion ID changes condition only for its completed scope. Each committed work-attempt activity has its own usage identity and records actual labor, equipment time and material issued, returned or lost, including an attempt that completes zero scope. Replay and retry deduplicate each fact family. Tariff and Paymaster price and classify the realized quantities under CF-06.
@@ -6761,1 +6761,1 @@
-| PO-MOW-4 | **DESIGN** A partial job replay emits the same eligible condition changes and detailed cost identities. Reconcile totals through CF-06 after an interrupted run and a duplicate completion. |
+| PO-MOW-4 | **DESIGN** Mobilize and occupy a possession, interrupt before any completed scope, then resume and complete a partial relay. Charge realized quantities from both attempts once and change only the completed installation scope. Reconcile the detailed and summary ledgers after restore and duplicate usage and completion delivery. A completion-only cost reducer and an unconditional full-job debit both fail. |
```

## 11. Prove yard car-time with exact finite-window accounting

**Analysis.** Similar endpoint inventories do not bound the missing car-time. A long-staying car can straddle both ends while the arrival cohort consists of short visits. For a hand-check within the current warm-up and duration design, use a qualifying seven-day window with one carry-in car present throughout and one one-hour visit per day. Start and end inventory both equal one. The time-integrated inventory contains 175 car-hours. Arrival count times mean full sojourn contains seven. A perfectly implemented reducer could fail the 1% Little’s-law gate.

Use exact clipped visit intervals for conservation. Retain the uncorrected Little’s-law comparison as a steady-state diagnostic and test its 1% target where boundary corrections are small enough for the stated statistic. This also gives a useful regression for yards with zero arrivals or zero inventory.

**Patch.** D5.

```diff
@@ -5116,1 +5116,1 @@
-| TA-6 | T1 conservation | Cars, locomotives and crews conserved every event; Little's law per yard \|L − λW\|/L ≤ 1% over steady windows (defined below the table); mass-distance exact in kg·mm | Leaking one car per 10⁵ events is caught |
+| TA-6 | T1 conservation | Exact entity and mass-distance invariants at every event and exact finite-window yard car-time. Report the 1% Little's-law TARGET on registered steady windows eligible for the uncorrected diagnostic. | A leaked car, dropped carry-in and counted-after-close interval must each fail the corresponding exact witness. |
@@ -5119,1 +5119,1 @@
-**Steady window (DESIGN; TARGET values drafter-chosen; fresh-eyes fix 5).** TA-4, TA-6 and PO-YARD-3 score only steady windows. A window [t₀, t₁] is steady when all of these hold:
+**Steady window (DESIGN; TARGET values drafter-chosen).** TA-4 and the uncorrected Little's-law diagnostic use steady windows. TA-6 and PO-YARD-3 exact invariants apply to every window. A window [t₀, t₁) is eligible for the steady diagnostics when all of these hold:
@@ -5124,1 +5124,1 @@
-L is the time-average inventory over the window, λ the arrivals per unit time in the window, and W the mean full sojourn of the car-visits that arrive in the window, with visits still open at t₁ followed to completion. A window that fails any condition is reported as non-steady and is not scored. Car conservation (arrivals − departures = Δ inventory) is exact in every window, steady or not.
+Compare the inventory integral to the exact sum of each realized visit's overlap with [t₀, t₁), using one committed endpoint convention in both implementations. Also publish λW from full arrival-cohort sojourns, the clipped carry-in contribution and the after-end contribution from that cohort. Apply the uncorrected 1% relative TARGET only when L is positive, the cohort is resolved, and the sum of the two boundary contributions is at most 1% of the inventory integral. Report other windows as ineligible for that diagnostic and keep their exact receipts. Count arrivals − departures = Δ inventory in every window.
@@ -6222,1 +6222,1 @@
-| PO-YARD-3 | Car conservation per yard: arrivals − departures = Δ inventory (exact in every window); Little's law per yard \|L − λW\|/L ≤ 1% over steady windows as defined in §15.15 (warm-up, minimum length and inventory-drift conditions) | TA-6 |
+| PO-YARD-3 | Per yard, prove exact inventory balance and exact clipped car-time in every window. Report the Little's-law TARGET on its eligible support under §15.15. | TA-6, including equal endpoint inventories with a long carry-in, an arrival open at the end, and an empty window. |
```

## 12. Project EP 724 dwell using the carrier’s filed method

**Analysis.** OPEN-YARD-2 asks which visits are excluded. Inclusion is only one part of the observation operator. Union Pacific’s filed methodology starts and ends dwell on specified commercial and operating events, including constructive placement and interchange offering. It records an effective change to arrival and departure definitions. CPKC’s filing describes processed dwell and a US-only scope for its system calculation. The same physical visit can therefore yield different reportable times under different carrier methods. That difference can also occur while the car’s physical location stays fixed, which §16.8 correctly supports.

Reuse the event history already required for EP 787 and the physical-dwell reducer. Freeze the filed method before fitting. This avoids tuning a yard’s track count or sort rate to absorb a reporting-definition change. The public forecast can still be scored at its filed support when inputs for exact reconstruction are unavailable. [Union Pacific EP 724 methodology](https://www.stb.gov/wp-content/uploads/UP-Methodology-EP-724-03.01.22.pdf), [CPKC EP 724 methodology](https://www.stb.gov/wp-content/uploads/CPKC-Methodology.pdf), [STB rail service data and methodology changes](https://www.stb.gov/reports-data/rail-service-data/).

**Patch.** D5. Align §21’s observation-operator registration and §42’s OPEN-YARD-2 row.

```diff
@@ -6122,1 +6122,3 @@
-| Terminal dwell | Mean VisitDwell over car-visits at the named yard, using the EP 724 exclusion rules | EP 724 terminal dwell by named yard (`9z94-b4fw`) | Weekly × named yard (about 70) | Only after OPEN-YARD-2 fixes the definition |
+| Terminal dwell | Raw physical `VisitDwell` and a carrier-method EP 724 projection | EP 724 terminal dwell by named yard (`9z94-b4fw`) | Weekly × named yard (about 70) | Reconstruct only under the matched carrier, method revision, cohort and filing vintage |
+
+**DESIGN (EP 724 projection).** Yard Check pins the carrier method's start and stop events, exclusions, week assignment, yard membership, denominator and aggregation before fitting. Emit contribution rows referring to the underlying service events, as with §17.8's EP 787 projection. Test a physical visit ended for reporting by a constructive placement, a run-through exclusion and the same raw events under two applicable method revisions. Physical car-time remains a companion. A missing method field limits the exact reconstruction claim while a scoped forecast of the filed series remains eligible for its own gate.
@@ -6240,1 +6242,1 @@
-| OPEN-YARD-2 | Exact EP 724 terminal dwell definition: which cars and visits are excluded | Yard Check (§21) | Read the STB reporting instructions; 1 day | Model reports both raw and EP-724-rule dwell |
+| OPEN-YARD-2 | Carrier-by-vintage EP 724 dwell operator and access to its necessary event fields | Yard Check (§21) | Pin the filed methodology, check starts, ends, exclusions, denominator and week attribution on hand-traced visits, then measure reconstruction coverage | Raw physical dwell and explicitly scoped filed-series forecasts. Publish reconstructed EP 724 dwell for supported carrier-method vintages. |
```

## 13. Bind all four Rail Mill receipts to the same compiled artifact

**Analysis.** The four stages were adopted. The passport still has only the source-envelope hash as a common key. That permits a query of pack A, a reproduction using pack B and an independent comparison of consumer C to appear together under one source and use case. I checked `matdb-catalog`: its `--pack` selects a source directory and compiles the manifest during discovery. It does not read the `--out` file produced by the preceding command. The upstream pack code already has `MaterialPack::from_bytes_verified` for a caller-pinned artifact identity. This gives the external validator a direct verification path while preserving the no-linked-dependency posture. [Catalog implementation](/Users/jemanuel/projects/frankensim/xtask/src/matdb_pack/catalog.rs:393), [Pack identity verification](/Users/jemanuel/projects/frankensim/crates/fs-matdb/src/pack.rs:713).

Use a single receipt subject for the staged manifest and compiled artifact, resolved rows, consumer build and admitted support. The independent comparison still needs a disjoint fitting read set. The strongest cheap mutation swaps two internally valid packs built for the same source family. An ordinary corrupted-byte test misses that substitution.

**Patch.** D6, with the early gate proof assigned in §45.

```diff
@@ -6881,3 +6881,7 @@
-pub struct PackDelivery {
-    pub source_envelope_hash: ContentHash,
+pub struct PackDeliverySubject {
+    pub pack: PackManifestRef,       // source envelope and compiled artifact identity
+    pub rows: Vec<MaterialRowId>,   // canonical resolved order
+    pub consumer: BuildIdentity,
     pub use_case: ConsumerUseCaseRef,
+}
+pub struct PackDelivery {
+    pub subject: PackDeliverySubject,
@@ -6924,1 +6928,1 @@
-**DESIGN** For each property choose a fixture with the required applicable axes and repeat `--at` for a full point when needed. Query the actual compiled pack through the candidate consumer, with tests for correct row binding, units and support. Bind tool revision and toolchain, normalized artifact bytes, command inputs, exit status and accepted and refused outcomes to the receipt. Check that a missing-license manifest and a dimension-conflicting alias are rejected. Run the consumer with a materially distinct in-support input or known-answer perturbation to detect a disconnected lookup. The read-only source check establishes command and path availability. Binary and consumer receipts remain gates.
+**DESIGN** For each property choose full applicable axes and repeat `--at` as needed. Treat catalog results as source discovery and map them to the compiled artifact. In the admitted external tool lane, verify the pinned output bytes before decoding and query those bytes through the candidate consumer or its verified export adapter. Bind each stage to the delivery subject, domain and its supporting evidence. The rights receipt covers the subject's actual rows. Record tool revision, toolchain, command inputs, bytes, exit status and accepted and refused outcomes. Reject a missing-license manifest, dimensional conflict, disconnected lookup or a different valid pack under the original receipt.
@@ -7149,1 +7153,1 @@
-| PO-MAT-1 | **DESIGN** Source, manifest, compiler and compiled bytes remain pinned. Mutate one source literal under an old receipt and reject the result. |
+| PO-MAT-1 | **DESIGN** The four stage receipts agree on the source envelope, compiled artifact, resolved rows, consumer and admitted domain. Reject a mutated source literal, a substituted intact compiled artifact and a prior consumer's receipt. |
@@ -15798,2 +15802,2 @@
-| BD-0180 | test: pack pinning, scope, rights, upstream-absent build | WP-45 | test | P1 | 0178, 0179 | Proves PO-MAT-1, PO-MAT-2, PO-MAT-3, PO-MAT-8 |
-| BD-0181 | gate: GATE-MAT-1, GATE-MAT-3, GATE-MAT-2 (TARGET, non-blocking) | WP-45 | gate | P1 | 0180 | Records filed by the end of M2, or "not met" recorded |
+| BD-0180 | test: pack pinning, scope, rights, consumer binding and upstream-absent build | WP-45 | test | P1 | 0178, 0179 | Proves PO-MAT-1…5, PO-MAT-7 and PO-MAT-8 for the early coupon lane. If independent evidence is missing, prove the reused-fit refusal and file that stage as open. |
+| BD-0181 | gate: GATE-MAT-1, GATE-MAT-3 (eligible early checks), GATE-MAT-2 (TARGET, non-blocking) | WP-45 | gate | P1 | 0180 | File each evidenced stage and each applicable comparison by M2. Carry missing independent support and unrun sign, growth or CWR checks explicitly. Full numerical and operational promotion remains scoped to the relevant later receipts. |
```

## 14. Publish a measured T0 validity box with an actual gate producer

**Analysis.** §15 gives `rho_max_milli` a historical default of 800. TA-2’s accuracy requirement covers only `ρ ≤ 0.7`, and its mandatory refusal begins above `0.85`. A new implementation can accept 0.8 without any matching evidence. The 0.6 fallback has the same problem if the observed test fails there. The delivery graph adds a second gap: BD-0184 files the TA-2 validity box, but BD-0183 runs TA-3’s periodic max-plus checks. A periodic feasibility certificate cannot qualify a macro delay forecast under irregular arrivals.

Require positive evidence per named macro regime and interval. Make interpolation within a claimed interval an explicit tested design, and use the recorded fallback when support ends. The result helps an agent decide whether a cheap screen is sufficient or whether to spend its T1 evaluation budget.

**Patch.** D5 and the delivery integrator. Mirror GATE-KERN-6 in §40.

```diff
@@ -5061,3 +5061,3 @@
-pub struct ValidityBox { pub rho_max_milli: u16 /* set by TA-2; B2 default 800 */, pub periodic_only: bool,
-                         pub excluded_qois: QoiSet /* crew, connection and HOS QoIs are always excluded */,
-                         pub fitted_on: WorldSetDigest, pub dispatch_policy: PolicyId }
+pub struct ValidityBox { pub rho_ranges_milli: Vec<(u16, u16)> /* admitted intervals only */, pub periodic_only: bool,
+                         pub excluded_qois: QoiSet /* crew, connection and HOS QoIs are always excluded */,
+                         pub fitted_on: WorldSetDigest, pub dispatch_policy: PolicyId, pub agreement: AgreementReceiptRef }
@@ -5112,1 +5112,1 @@
-| TA-2 | T0 vs T1 | Mean delay within ±25% for ρ ≤ 0.7; T0 refuses for ρ > 0.85 | +15% meso service time is flagged at ρ = 0.5 |
+| TA-2 | T0 macro vs T1 | Retain the ±25% mean-delay TARGET through ρ = 0.7 on the registered support. Freeze policy, resource configuration, queue regime, fitted worlds, held-out worlds and a near-zero absolute tolerance before scoring. Admit a utilization interval only from its registered endpoint and interior evidence under that regime. Outside admitted intervals refuse with RC-241. Always refuse above 0.85. | Keep the +15% service-time challenger at ρ = 0.5 with a preregistered fixture whose induced delay error crosses the tolerance. Also query just inside, at and just outside the measured edge and in an untested policy regime. |
@@ -5392,1 +5392,1 @@
-| GATE-KERN-6 (was B2 GATE-TIER-02) | TA-2 validity box published; T0 refuses outside it (RC-241) | M2 | T0 withdrawn above ρ = 0.6 |
+| GATE-KERN-6 (was B2 GATE-TIER-02) | File the macro TA-2 support and refusal receipt, and the distinct TA-3 periodic feasibility and replay receipt. Expose each only on its tested support. | M2 | Retain a lower-utilization box through at most ρ = 0.6 where that scope passed. Otherwise refuse the macro query or refine to T1. |
@@ -15806,2 +15806,2 @@
-| BD-0183 | test: max-plus equals meso on deterministic periodic plans; GB-KERN-2 | WP-35 | test | P1 | 0182 | Proves PO-KERN-17. Independently enumerate the original constraints for the mixed-lag, same-period contradiction and tight no-recovery fixtures. Plant division by edge count on uncompiled input |
-| BD-0184 | gate: GATE-KERN-6 | WP-35 | gate | P1 | 0183 | Publish the applicable TA-2 macro validity box. The periodic checker refuses unsupported non-periodic input with RC-241 and distinguishes infeasible constraints from an exhausted computation budget |
+| BD-0183 | test: periodic max-plus equality and macro validity against meso | WP-35 | test | P1 | 0182 | Proves PO-KERN-17 with TA-3's mixed-lag, same-period contradiction, tight no-recovery and edge-count mutation cases. Separately run T-KERN-3/TA-2 on the frozen macro regime battery, including edge refusals and the potency control. Issue two typed receipts. |
+| BD-0184 | gate: GATE-KERN-6 | WP-35 | gate | P1 | 0183 | Publish the admitted TA-2 intervals or the scoped fallback. File the distinct TA-3 receipt. The periodic checker refuses unsupported non-periodic input with RC-241 and distinguishes infeasible constraints from exhausted computation budget. |
```