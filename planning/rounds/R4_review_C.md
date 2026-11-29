# Review round 4, slice C: §15 Train Sheet, §16 Trip Plan, §17 Hump, §18 Section Gang, §19 Rail Mill, §20 Extra Board

| # | Title | Kind | Impact | Plan lines affected |
|---:|---|---|---|---|
| 1 | Bind movement rights to the carrier actually operating the train | correctness | high | 4974–5003, 5589, 6044–6058 |
| 2 | Test HOS admission against the activity it would actually authorize | test | high | 7924–7938, 7993–8008, 8125 |
| 3 | Apply custody on the agreement’s qualifying event | consistency | high | 6186–6209, 6284 |
| 4 | Specify who builds, checks and issues each car itinerary | architecture | high | 5936–5952, 6091–6095, 6290–6294 |
| 5 | Give every accepted action a terminal private disposition | correctness | high | 4754–4779, 5774 |
| 6 | Make yard pulls respect track access and car order | feature | high | 6357–6388, 6406–6411, 6481–6487 |
| 7 | Represent inspection coverage at the component the rule names | domain | high | 7052–7064, 7088–7093 |
| 8 | Encode Canada’s activity-specific duty extensions | domain | high | 7848, 7861–7864, 8133 |
| 9 | Qualify the physics values the runtime actually consumes | correctness | high | 7505–7511, 7655 |
| 10 | Carry scheduled release times into the compiled max-plus recurrence | architecture | medium | 5418–5433 |
| 11 | Give maintenance usage one quantity-only contract into Paymaster | consistency | medium | 7137–7145, 7176–7181 |
| 12 | Fix the queue comparison window before observing inventory | test | medium | 5506–5516, 6674–6680 |

The diffs use the assembled round-3 text and its line numbers. Apply §§15–17 and §20 in `D5_trainsheet_tripplan_hump_crew.md`, and §§18–19 in `D6_sectiongang_railmill.md`. The companion edits identify the consumers and verification beads that need to follow the owner changes. The revisions preserve the binding rulings, including ID-10, ID-52, ID-57 and the simulation authority boundary. The counterexamples are proposed known-answer fixtures. I checked the cited regulatory text and selected sibling source contracts, and left implementation and runtime qualification to the named gates.

## 1. Bind movement rights to the carrier actually operating the train

§12.7 already distinguishes the operator, the commercial carrier, the dispatcher and the handoff. §16.6 reduces them to an operator-level `may_operate` check that includes haulage, and §15.7 never says which dated right is checked before a grant. That permits two incompatible implementations. One can allow a tenant’s train under a haulage agreement. Another can reject a valid shipment itinerary because the tenant lacks operating rights on a leg that the host is supposed to run. Both distort locomotive and crew demand, which then distorts the economics of the same route. Mexico gives an explicit test case. LRSF art. 2 distinguishes *paso*, under which the holder runs its train with its crew, from *arrastre*, under which the other concessionaire supplies power and crew. [Cámara de Diputados, Ley Reglamentaria del Servicio Ferroviario, art. 2](https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf)

Compile the existing Roadbed leg witness into a compact movement input. The checker verifies an entire itinerary against dated permissions. The kernel checks only the spans and scope of the requested grant and rechecks before use. A repair can then name the affected leg, the missing predicate and the carrier that could actually perform it. This also catches a service whose operating right exists at departure but expires before a later entry. The M1 fixture can use declared synthetic instruments. The real-network test can reuse PO-NET-17’s evidence without building another rights engine.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -4999,3 +4999,4 @@
 3. **Crew.** The movement has a feasible stopping envelope: a conservative time to a permitted stop, plus a viable securement or relief plan, ends before the earliest binding activity-specific deadline of every required employee (§15.9, §20.5).
 4. **PTC, windows and the reservation transaction (R1 review C item 3).**
    - At entry, check the simulated enforcement envelope and the current restriction revisions. No unit in the request lies in an active work window or beyond a PTC-enforced limit.
+   - The requested units must form an ordered continuation from the train's current position under its issued operating leg. Check each unit's mapped span and direction, the actual operating carrier, the permitted action and traffic, and the applicable time interval against the leg's pinned rights witness (§12.7). Use the same predicate at grant and entry on the corresponding view. If permission expires before an unused entry, hold or replan and retain existing occupancy until actual release.
@@ -5589 +5590 @@
-| §12 Roadbed | in | `SpanRef`, `lineage_root`, rights layer (`may_operate`, dispatcher of record). The kernel mints scenario-local `UnitId`/`SegId` with versioned `ResourceCoverage` (CF-01). |
+| §12 Roadbed | in | `SpanRef`, `lineage_root`, dispatcher of record and a frozen projection of §12.7's operating-leg witness. Preserve the operating and commercial carriers, ordered spans and direction, action and traffic scope, validity and instrument receipt. The kernel mints scenario-local `UnitId`/`SegId` with versioned `ResourceCoverage` (CF-01). |
@@ -6046 +6047 @@
-| Rights | Every service leg runs only where its operator `may_operate` (owned, trackage or haulage rights; E070) at the plan's valid time | §12 Roadbed |
+| Rights | Check every dated traversal against the §12.7 operating-leg witness, including direction, permitted traffic and activity, and the permission interval at the claimed traversal. Haulage is carried on the host's operating leg with the host's crew and power. Local service and changes of operator require their own scoped evidence. Findings name the occurrence, the affected span and the missing or expired predicate. | §12 Roadbed and §26 Rule Book supply the frozen evidence. Trip Plan consumes it as data. |
```

**Verification wiring.** BD-0098 checks the plan predicate and BD-0114 checks its grant-time counterpart. Use identical geometry and shipper terms in four cases: tenant-operated trackage rights, host-operated haulage, an overhead permission used for a local move, and a right expiring before actual entry. Check that the first two debit the operating carriers’ resources and that the last two cannot commit the requested move. Pass a frozen input through the existing pure boundary and preserve the solver-free dependency closure.

## 2. Test HOS admission against the activity it would actually authorize

§20.5 item 7 says that any violation-free factual prefix must make `plan::deadline` permit a start. A crew five hours into a required ten-hour rest is a counterexample. Its rest has been compliant so far, and a new covered assignment at that cut would violate the start rule. The converse also fails. A prior violation remains in the journal even after the employee regains eligibility. The current oracle can therefore reject a correct guard in both directions. It also equates a latest legal completion with the first violating tick, which differ by one tick for an inclusive duration limit. FRA’s fresh-start interpretation supports evaluating a specific report-for-duty transition against its preceding rest. [FRA, 77 FR 12408, §IV.A](https://www.govinfo.gov/content/pkg/FR-2012-02-29/pdf/2012-4732.pdf)

Use the existing factual journal to supply an explicit candidate continuation. The forward guard still predicts and the verifier still classifies independently. In the differential test, both evaluate the same facts, variants and candidate. Compare new findings induced by that candidate, and test a fixed-duration bound at its actual inclusive or exclusive boundary. This fixes the contract without weakening RC-524 or rewriting the scoring treatment for disruptions.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -7924,3 +7924,9 @@
 pub mod plan {   // forward-looking; the kernel guard (§15.9) and `check` use it
-    pub fn deadline(log: &DutyLog, r: &HosRegime, ex: &[HosException], at: Tick) -> DutyDeadlines;
+    pub fn deadline(prefixes: &[ActivityJournalView<'_>], proposed: &DutyProposal,
+                    r: &HosRegime, ex: &[HosException], v: &Variants) -> DutyDeadlines;
+}
+// One factual prefix per required employee, cut at the same committed key.
+// `suffix` uses the journal's activity vocabulary and includes the required work through final release.
+pub struct DutyProposal {
+    pub at: EventKey, pub suffix: Vec<ActivityRecord>,
 }
@@ -8007 +8013,4 @@
-7. **"Agree", for PO-CREW-8 and BD-0094 (round-2 fresh-eyes fix 6, §1.4 #4).** On the same factual prefix, cut at the same `EventKey`, with the same regime rows, exceptions and `Variants`, the forward and backward paths agree when, for every required employee and every applicable clause: (a) if `verify` finds no violation through the cut, `plan::deadline` permits the start and each margin it reports equals `verify`'s margin for that clause; (b) if `verify` finds a violation, `plan::deadline` at the cut refuses the start or gives a binding deadline at or before `verify`'s `first_violating` tick, under the same clause; and (c) the earliest binding deadline of `plan` equals the earliest time at which `verify`, continuing the open activity without new facts, would first find a violation, with the same clause. Agreement is checked on the corpus of PO-CREW-1 (10⁶ random rosters and disrupted runs) plus the clause fixtures, and the paths must disagree on each planted defect. Any same-prefix disagreement is RC-524 (§15.8; D8 §31.7), never a silent pass.
+7. **"Agree", for PO-CREW-8 and BD-0094.** Pin the same prefix key, clause versions, exceptions, variants and candidate activity suffix for each employee. The independent verifier replays the prefix and, in the fixture, that exact suffix as hypothetical committed activities. Compare applicable start findings and margins by employee and clause. Attribute findings to the prefix or to the proposed transition and continuation. A past finding remains in the record and affects a new start only through an applicable outstanding obligation.
+   - Compare each declared deadline with independently verified completions at the boundary and the adjacent representable ticks. Record the last legal completion separately from the first violating cut, and preserve all tied binding clauses. Start eligibility and continuation limits are distinct queries.
+   - Include a compliant employee still in required rest, an otherwise eligible employee with a historical violation, and a duration that ends exactly at an inclusive limit. Keep the PO-CREW-1 corpus (10⁶ random rosters and disrupted runs), the independent clause fixtures and the planted classifier defects.
+   - RC-524 applies to a demonstrated disagreement on the same candidate and rule basis, including an already-infeasible grant. A change of facts after admission follows the scored disruption path in item 3.
@@ -8125 +8134 @@
-| PO-CREW-8 (amended by R2 review C item 2; "agree" defined by round-2 fresh-eyes fix 6) | `verify` shares only the factual schema and pinned rule data (`frr-crew::hos`) with `plan`, `check` and the kernel guard, and independently classifies activities and checks obligations. Where predictions and outcomes are compared, their factual inputs and cuts are matched (same-prefix comparison), and they agree in the sense of §20.5 item 7: equal margins while compliant, a binding deadline no later than the first violating tick under the same clause, and the same earliest binding deadline and clause. `verify` and the fold of `HosMachine::step` give the same report. Round 1: agree on 10⁶ random logs and disagree only on planted defects. | Dependency gate (`verify` imports neither `plan` nor `check`); independent clause fixtures and full-journal differential test on the PO-CREW-1 corpus; shared-misclassification mutation (securement as limbo in both paths must be caught) |
+| PO-CREW-8 (amended by R2 review C item 2) | `verify` shares only the factual schema and pinned rule data (`frr-crew::hos`) with `plan`, `check` and the kernel guard. Its independent classification, candidate start and continuation findings, margins and binding clauses agree under the contract in §20.5 item 7. `verify` and the fold of `HosMachine::step` give the same report. | Dependency gate and independent clause fixtures on the PO-CREW-1 corpus. Catch shared misclassification of securement as limbo, automatic permission from a clean prefix and confusion between the last legal tick and first violation. |
```

**Verification wiring.** Replace BD-0094’s copied definition with the §20.5 item 7 pointer. BD-0092 produces the factual inputs and forward query. BD-0093 keeps the independent implementation. BD-0115 exercises the same test against an actual simulated movement grant.

## 3. Apply custody on the agreement’s qualifying event

§16.9 supports `PhysicalDelivery`, `ConfirmedReceipt` and `DeliveryWithDocumentation`, but its enum says that the delivering carrier retains custody at `Delivered` and that `Received` always transfers it. With delivery at 09:00 and confirmation at 11:00, an agreement selecting physical delivery must close the delivering carrier’s custody interval at 09:00. A confirmation-based agreement on the same physical trace must use 11:00. Moving `Received` to 09:00 would destroy the confirmation witness that the US reporting projection needs. The STB rule independently anchors the delivering carrier’s result to a qualifying offer and the receiving carrier’s OETA to reported and confirmed physical delivery with documentation. [STB final rule, 49 CFR §§1251.1–1251.2](https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm)

Keep the one physical handoff machine adopted in round 3. In the same event transaction, let the pinned trigger create a receipt indexed by car and lineage. The key gives retries exactly-once behavior. The committing event gives accounting the correct boundary even when a whole cut has a common offer and cars have different qualifying evidence.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -6186 +6186 @@
-- **Handoff state machine (DESIGN; IW I-10; amended by R1 review C item 11; the only one, per round-2 fresh-eyes Flow A #7).** `Offered → Acknowledged → Delivered (physical, on the interchange track) → Received (custody transfer)`, or `→ Refused { cause: ReceivingCapacity | Eligibility | Embargo | BorderHold }` followed by a re-plan, or `→ Expired` when the cutoff passes without delivery. D7 §22.9 retired its round-2 `CommitmentState` and maps each of its states onto this machine with one economic reading (`Accepted` and `CapacityReserved` → `Acknowledged`; `CutoffMissed` → `Expired`; `InCustodyTransfer` → `Delivered`; `Handed` → `Received`; `BorderHold { until }` → `Refused { cause: BorderHold }`).
+- **Handoff state machine (DESIGN; IW I-10; sole physical workflow).** `Offered → Acknowledged → Delivered (physical, on the interchange track) → Received (confirmed receipt)`, or `→ Refused { cause: ReceivingCapacity | Eligibility | Embargo | BorderHold }` followed by a re-plan, or `→ Expired` when the cutoff passes without delivery. D7 §22.9 maps the retired commitments to these workflow events. Custody and economic consequences use the committed qualifying evidence under the pinned agreement, below.
@@ -6193,2 +6193,2 @@
-    Delivered { at: Tick },                           // physical; car hire stays with the delivering custodian
-    Received { at: Tick },                            // custody transfer: one UsageEvent::CustodyTransfer per car and lineage
+    Delivered { at: Tick },                           // actual physical delivery
+    Received { at: Tick },                            // confirmation of receipt
@@ -6207 +6207,4 @@
-  - A declared interchange rule names the custody trigger (`CustodyTrigger`, above). The custody transfer is applied **once** per car and handoff lineage (`HandoffLineageId`), with distinct physical, custody and commercial receipts, so a retried interchange cannot send the same handoff through car hire twice.
+  - Pin the `CustodyTrigger` at attempt admission. `PhysicalDelivery` credits the physical event. `ConfirmedReceipt` credits the confirmation linked to that delivery. `DeliveryWithDocumentation` credits the commit that completes the join of delivery and required documentation for the same car and attempt. A document received later can complete that join and carries its own event key.
+  - On the qualifying commit, atomically switch current custody, close the old interval and open the new one, and emit one `UsageEvent::CustodyTransfer` per `(car, HandoffLineageId)`, citing the attempt and qualifying key. The receipt index survives restore and retries. Reject a candidate transfer whose expected delivering custodian or lineage differs from the current record.
+  - Physical delivery, confirmation, documentation, custody, reporting and commercial charge evidence retain their own event identities. The economic reducer reads the committed custody interval under §22.9, including when custody changes before workflow confirmation.
+  - **Fixture.** Deliver at 09:00, receive the required documents at 10:00 and confirm at 11:00. Replay with each trigger and restore before confirmation. Expect one custody boundary per car at 09:00, 10:00 or 11:00 respectively. Repeat with pre-filed documentation, a mismatched attempt and a duplicate receipt.
@@ -6284 +6287 @@
-| PO-PLAN-7 | Each car has exactly one custodian at every tick | Kernel invariant |
+| PO-PLAN-7 | Each car has exactly one custodian at every tick. Each handoff lineage transfers a car once on the event selected by its pinned custody trigger. | Kernel invariant and the §16.9 delayed-confirmation and documentation fixture across restore. |
```

**Companion edits.** In §22.9, make the `Delivered` and `Received` rows describe workflow evidence and point to `CustodyTransfer` for car-hire interval boundaries. Keep §17.8’s OETA triggers intact. BD-0114 can prove the kernel invariant with the scripted M1 connector. BD-0228 should consume that witness in the M3 bilateral settlement fixture.

## 4. Specify who builds, checks and issues each car itinerary

The round-3 action and usage event give the itinerary a path into and out of the kernel. The producer is still underspecified. BD-0097 names blocking, empty distribution, power and locals, while GATE-PLAN-4 requires trip plans end to end. `TripPlan.plan` also holds only a `PlanId` while §16.7 promises an exact version check. A plan with no linehaul legs cannot use its first `ServiceRun` as a substitute. A plan with a carried occurrence from a previous version needs to distinguish the revision that issued the itinerary from the revision that issued that occurrence.

The M1 producer can be a deterministic earliest-arrival search over the checked dated occurrences already needed by §16.6. Use the car’s delivered location and availability as the initial state, the booked cutoff as the condition to board, and the operating-leg witness from revision 1 on each carrier segment. The independent checker can walk the proposed legs in linear time. The gym gets an actionable `NoItinerary` reason, such as the earliest next service after a missed cutoff, and can keep the previous promise and attempt history.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -5936,3 +5936,3 @@
 pub struct TripPlan { pub car: EntityKey, pub shipment: ShipmentId, pub legs: Vec<TripLeg>,
-                      pub planned_delivery: Tick, pub built_at: Tick, pub plan: PlanId, pub revision: u16,
+                      pub planned_delivery: Tick, pub built_at: Tick, pub plan: PlanVersionRef, pub revision: u16,
                       pub promise: ServicePromiseId }
@@ -6094 +6094,5 @@
-   - **Car trip plans (round-2 fresh-eyes Flow A #3).** A car's trip plan enters the kernel as a separate car-desk action, `ActionBody::TripPlan(TripPlanIssue)` (§15.8, §15.18), not as part of the `OperatingPlan`. At actuation the kernel checks that the referenced `TripPlan` belongs to the plan version in force and that `replaces` names the car's current trip plan; otherwise the issue is a private stale outcome and the car keeps its current itinerary. The conservation row of §16.6 (at most one active trip plan per car) holds at every commit. Solvers and desks may issue trip plans at car cadence without changing the plan digest.
+   - **Car trip plans (DESIGN).** BD-0097 builds the M1 itinerary producer in `frr-plan-solve`. At release or on a delivered miss, the Car desk's default searches the checked dated occurrence graph from the car's delivered location and ready tick to the designated destination. A boarding edge requires the correct block and eligibility by its pinned cutoff. A transfer requires the applicable connection and carrier-handoff witness. Select earliest planned delivery, breaking ties by ordered occurrence keys. If no route is admitted, return the first missing connection or handoff and the earliest eligible next occurrence where one exists.
+   - `frr-plan::check` independently walks each proposed itinerary against the same dated input. Check car and shipment, start location and time, carrying block, cutoff, interline eligibility and destination. An empty leg list is valid only when a declared local service completes the itinerary, with its own checked location and window. The receipt pins the itinerary bytes, the input cut and the full issuing `PlanVersionRef`. A carried leg can name a run from an earlier version only through the cutover disposition index.
+   - The checked artifact enters Train Sheet as `ActionBody::TripPlan(TripPlanIssue)` (§15.8, §15.18). At actuation require the checked issuing version in force, the eligible occurrence dispositions and `replaces` equal to the active itinerary. A stale issue leaves the current itinerary in place and records a private outcome. At most one itinerary is active per car. The original promise and attempt history survive a replan, and individual issues leave the operating-plan digest intact.
+   - **M1 witness.** A booked cutoff is missed, the default computes and attaches the next feasible itinerary and the original promise remains. Reject a substituted plan version with the same `PlanId`, a changed car or shipment, and a faster route whose boarding cutoff has already passed.
```

**Verification wiring.** Name the producer in BD-0097 and the itinerary predicate in BD-0096/0098. Have BD-0113 exercise the private stale-issue case and BD-0175 require the end-to-end miss and replan for GATE-PLAN-4. §30.4 can describe monthly plans as supplying the operating inputs for the per-car producer.

## 5. Give every accepted action a terminal private disposition

FX-KERN-9 covers submissions **after** a truth stop. A different case already has an accepted action queued when the stop commits. Its event remains in the frozen queue and it never becomes a `HeldEffect` under the current `submit` rule. `close_held` only closes actions in that ledger. The run can therefore end with an accepted action that has neither an actuation result nor a cancellation receipt. An action deferred at actuation can fall through the same gap. That breaks the stated one-disposition invariant and makes evaluation counts depend on whether the action was accepted one event before or one event after the stop.

Persist a small status index by `ActionId`. A queued key is a scheduling receipt, deferral and hold are intermediate status, and a terminal disposition answers whether the action ever took effect. The frozen queue can remain available for evaluation while the private index closes the affected IDs. The actor’s acceptance and closure views still follow §27.6.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -4756,7 +4756,7 @@
     /// because keys referenced to a superseded frontier are a backward insertion. Preflights the whole batch before any
-    /// mutation, then atomically records, per stable action ID, exactly one new private outcome, queue insertion or
-    /// hold. A resubmitted action ID returns its recorded ticket and changes nothing. Keys go strictly after
+    /// mutation, then atomically records one private status and original ticket per stable action ID. Each status
+    /// names queued work, a hold or a terminal disposition. A resubmitted action ID returns its recorded ticket. Keys go strictly after
     /// `self.frontier.last`. On a truth-stopped world actions are held (below); the stop is never a refusal reason.
     pub fn submit(&mut self, at: &Boundary, actions: &[AcceptedAction]) -> Result<Vec<ActuationTicket>, KernelFault>;
-    /// Privileged (frr-gym's evaluator side). At authorized closure, marks every still-held effect cancelled, once.
+    /// Privileged (frr-gym's evaluator side). At terminal world closure, closes all outstanding accepted actions once.
     pub fn close_held(&mut self, closure: ClosureRef) -> Result<HeldSummary, KernelFault>;
@@ -4776,2 +4776,5 @@
 - **While stopped.** Truth time does not advance and no handler runs. The pending queue, including `Observe` deliveries already scheduled before the stop, is frozen and retained intact (`frozen_queue`), for the evaluation record and for `frr-gym`'s closure-contract projection; the kernel neither delivers nor drops those deliveries. `run_until` returns at once with `StopReason::Ended { terminated: true }` at the stop's frontier, without work or fault, and only to `frr-gym`'s privileged side.
-- **Held effects (amended by R3 review C item 2).** Every actor-accepted action is recorded under its stable action ID. On a stopped world it enters the private held ledger as a `HeldEffect` with `ActuationOutcome::HeldAtStop`, without allocating an event key or modifying the frozen queue; its ticket carries `key: None`. Acceptance, retry and staleness are decided on the actor side (§15.4.4 bullets above), so the two twins' actor transcripts cannot diverge through the kernel. At authorized closure, `close_held` marks each still-held effect `CancelledAtClosure` exactly once (D8 PO-GYM-12 counts the matching actor DPs). How any of this reaches the actor is D8's closure contract, not the kernel's. Was (round 2): held actions received keys reserved after the stop frontier, and the kernel's stale-boundary refusal was required to behave identically on both twins.
+- **Private action lifecycle (DESIGN).** Persist the original ticket and current status under each action ID. A queued or deferred action names its one next scheduled attempt. An action first submitted after a truth stop enters `HeldAtStop` with `key: None`. A truth stop retains the tickets and event keys for actions queued earlier, and their events stay in the frozen queue. The evaluator can see that those outstanding IDs were frozen at the stop.
+- At authorized terminal world closure, `close_held` gives every outstanding queued, deferred or held ID `CancelledAtClosure` exactly once, with its last status and closure witness. Earlier applied, rejected and timed-out outcomes retain their original terminal dispositions. Closure leaves the frozen queue intact. A resumable budget or cancellation boundary leaves outstanding IDs open.
+- Actor acceptance, retries, staleness and disclosure follow §27.6. Private status, scheduled keys, pending counts and cancellation reasons remain in the evaluation channel. Persist the status index and closure results in the snapshot and required-output witness (§15.5).
+- **FX-KERN-9 extension.** Before the stop, queue an action for a later tick and defer a second action with a recorded retry key. Submit a third after the stop. Restore, retry the first action ID and repeat terminal closure. All three outstanding IDs close once, no frozen event executes, the original tickets replay and actor transcripts agree through authorized disclosure. The running twin applies the same valid actions on its schedule.
```

**Verification wiring.** In PO-KERN-15, retain the equal-delivery actor comparison and replace “exactly one private disposition” with “one original ticket, a legal private status history and exactly one terminal disposition by terminal closure.” BD-0113 owns the stopped-world fixture and BD-0132 owns the actor comparison. The scorer can check the count identity `accepted = terminal + outstanding` at checkpoints and require `outstanding = 0` at terminal closure.

## 6. Make yard pulls respect track access and car order

`TrackState.cars` records order, but `PullStart` names only source tracks and a destination. A pull can pass the length and reservation checks while extracting cars buried behind another cut on a single-ended track. The yard can then promise a connection that requires a real rehandle, hide work from Paymaster and overstate the value of extra departures relative to additional switching capacity. Hump and flat yards can model this with ordered cut operations and declared access ends, consistent with the layouts and trim-end operations in FRA’s yard design manual. The proposed simplification is a T1 design choice. [FRA, Railroad Classification Yard Technology Manual, Volume I](https://rosap.ntl.bts.gov/view/dot/32572)

Compile and check only the declared access end, the face of the track being pulled, and the resources required for that cut. An order witness prevents a delayed job from reusing a stale view of the track. Existing subcut commits still handle the moments when resource availability changes. This adds a check proportional to the cut being moved and avoids a switching-move simulator for ordinary yard studies.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -6359 +6359,5 @@
-pub struct TrackSpec { pub id: TrackId, pub role: TrackRole, pub clear_mm: u64, pub unit: UnitId /* authority unit, yard limits */ }
+pub struct TrackSpec { pub id: TrackId, pub role: TrackRole, pub clear_mm: u64, pub unit: UnitId,
+                       pub access: Vec<(TrackEnd, LeadId)> }
+pub enum TrackEnd { A, B } // scenario-local orientation. TrackState.cars is ordered from A to B.
+pub struct CutAccess { pub track: TrackId, pub end: TrackEnd, pub cut: CutId,
+                       pub expected_order: Blake3 } // selected end and exact ordered car membership
@@ -6409 +6413,2 @@
-    PullStart { from: SmallVec<[TrackId; 8]>, to: TrackId }, AssembleDone { outbound: ServiceRun, done: JobToken },
+    PullStart { from: SmallVec<[CutAccess; 8]>, to: TrackId, enter: TrackEnd },
+    AssembleDone { outbound: ServiceRun, done: JobToken },
@@ -6484,2 +6489,4 @@
 - An unserved inbound keeps its current approach occupancy and is held on the main, with an auditable hold cause delivered in reports (for example, "receiving track short by *n* mm" or "awaiting scheduled clearance"). The same rule covers pull and assembly destinations.
+- **Ordered cut access (DESIGN).** In the combinatorial yard, a pull must remove a contiguous prefix from A or suffix from B through an admitted lead. Validate the ordered members and destination insertion end in the same transaction as the existing claims. A buried cut requires an explicit blocking-cut move to a feasible destination and a later pull. Charge the actual added moves and preserve their effects on availability and space. Recheck the expected order when the operation begins. Report the blocking cut or lead on the yard report clock.
+- A queue-only yard can still produce aggregate diagnostics. An executable plan that depends on access or rehandling requires the ordered witness, or carries a scoped insufficiency until that yard class supports the witness.
 - **PO-YARD-2 fixture.** Two simultaneous inbound requests for one track, a free but too-short alternative, and a scheduled independent clearance. Check exactly one successful grant, the exact held length and an auditable hold cause. A mutation that assigns after the grant must fail the fixture (FX-KERN-8 is the kernel-side twin).
```

**Verification wiring.** In BD-0101, place cuts A and B in that order from the sole accessible end. Pulling B fails even with enough destination length. Moving A to available staging makes B eligible and records the extra work. With a declared opposite lead and its own claim, B is directly accessible from the other end. BD-0114 repeats the first case across restore with a changed track order and checks that a stale access witness cannot consume a current reservation.

## 7. Represent inspection coverage at the component the rule names

§18.5 has span-level coverage and a strong distinction between a valid search and a diagnostic observation. Two verified requirements need a more specific witness. US §213.237(f) requires internal inspection equipment capable of detecting defects in the portion enclosed by joint bars. Mexico’s NOM-003 §4.3.6 adds turnout inspections by track role and a semiannual specified component examination for main-track switches. Neither a valid-looking coverage interval nor a passing Table 9 count proves those facts. An optimizer can otherwise save qualified labor and possession time by substituting a general inspection for the component work. The existing asset taxonomy already contains welds, joints and turnouts, so this uses the same obligation reducer. [49 CFR §213.237(f)–(j)](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-213/subpart-F/section-213.237) · [NOM-003-ARTF-2023, §4.3.6](https://sidof.segob.gob.mx/notas/docFuente/5728410)

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -7057,2 +7057,3 @@
 - (e) Marking of defective rail: "highly visible marking on both sides of the web and base", with placement on or next to the head where the web and base are inaccessible. **Correction (R2 review C item 7):** round 1 assigned the two-consecutive-year response to paragraph (e); it is (d)(1).
+- (f) **FACT.** Inspection equipment must be capable of detecting defects in the region enclosed by joint bars. **DESIGN.** Bind equipment capability to the method revision and join the tested coverage to the dated joint asset. If capability is absent or unsupported at a covered joint, preserve the rest of the search evidence and evaluate the unresolved or invalid length under (g)–(h) as applicable. A covered joint with and without the capability witness is an independent PO-MOW-1 fixture.
 - (g)–(h) Before the time or tonnage limit expires, the owner does one of three things where a valid search could not be conducted: conducts a valid search, reduces speed to 25 mph until a valid search ((h)(2)), or replaces the rail. (i) requires a qualified operator. (j)(3) defines a service failure.
@@ -7090,3 +7091,4 @@
 - **§4.2 special inspections.** After fires, floods, landslides, severe storms, earthquakes or other events that may have damaged the track, the affected section is specially inspected "lo más rápido posible, inclusive antes de la operación de trenes en el tramo". In cases of accelerated or sudden deterioration the concessionaire or assignee orders joint special inspections.
-- **DESIGN.** Encode count, minimum spacing, pre-use, traversal and special-response obligations as independent obligations on the shared ledger. Keep visual, automated rail-seat, geometry, internal-rail and special-inspection evidence as distinct typed inputs, so a visual receipt never satisfies the automated branch and a routine receipt never discharges a special case. Pin the passenger-only, interrupted-operation and excluded-section branches of §4.1.1 separately. Leave calendar anchoring of "week" and "month" and the applicability predicate of a special response explicit where the text does not fix them, and use the pinned scenario calendar in synthetic tests. Never import a chapter-5 internal-inspection cadence into the ordinary freight profile, which would create a new classification error.
+- **§4.3.6 turnout inspections (FACT).** Main-track switches are inspected at least weekly, and switches on other tracks at least monthly. The provision also specifies a semiannual inspection at main-track switch points involving removal and examination of the named rods, connection bar and bolts.
+- **DESIGN.** Encode count, minimum spacing, pre-use, traversal, special response and turnout tasks as independent obligations on the shared ledger. Keep visual, automated rail-seat, geometry, internal-rail and special-inspection evidence as distinct typed inputs. A turnout task names the installed turnout, the applicable track role, the actual work and the inspection evidence. Pin the passenger-only, interrupted-operation and excluded-section branches of §4.1.1 separately. Keep unresolved calendar and special-response predicates explicit, with a pinned synthetic convention for fixtures. Apply chapter 5 only on its own track-class support.
 - **Fixture.** A main track, a siding and an installation track outside the rule's scope. Compare 10 MTB exactly with one source-unit increment above it; plant a twice-weekly count whose two inspections are less than one day apart; an infrequently used siding that needs its pre-use inspection; and an event that opens a special-inspection case on an affected span that then has only a routine receipt. Exercise the automated branch independently, including the 160-day spacing, an interrupted-operation re-inspection and a 180 m tangent exclusion. Each must be detected on its own branch.
+- **Turnout fixture.** Give a main-track turnout timely Table 9 inspections and timely weekly turnout checks, but omit the semiannual component task. The latter alone remains open. Repeat with a completed component witness and an adjacent turnout whose ID must not discharge the first one's obligation.
```

**Verification wiring.** Put the US fixture in BD-0231’s PO-MOW-1 suite. Register the Mexican turnout clauses through Rule Book and require the turnout fixture before admitting that functional under OPEN-MOW-3. Missing real component records yield a scoped unknown. The fixture needs only the synthetic inspection ledger and covered asset identities.

## 8. Encode Canada’s activity-specific duty extensions

§20.4 identifies the Canadian branches but leaves a fresh implementer to infer what the end-of-duty extension permits, when extra rest starts accruing, and which hours count in the cumulative ledger. A single “extended duty deadline” could authorize more train operation when the applicable extension covers only waiting for a recrew or transport. Conversely, a generic 16-hour cap could reject a properly classified 17-hour duty period made up of 12 hours operating and five hours of eligible end-of-duty waiting and deadheading. Transport Canada’s application document uses that 17-hour example and explicitly includes the end-of-duty hours in cumulative duty. The emergency report clock is anchored to the end of the emergency. [Transport Canada duty and rest rules, §§7.6–7.11](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees) · [Transport Canada application document, §§7.6–7.10](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees-application-document)

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -7848 +7848,4 @@
-  - s.7.1: a 12 h maximum duty period. Extensions: s.7.6 (+45 min, administrative), s.7.7 (end-of-duty deadheading or waiting, with a rest extension), s.7.8 (+4 h, emergency) and s.7.9. s.7.2-7.3 add night-time mitigations. s.7.10 requires an emergency report within 3 business days.
+  - **FACT.** s.7.1 sets a 12 h maximum. s.7.6 allows up to 45 min for administrative work and briefing the next crew. s.7.7 covers end-of-duty deadheading and waiting for a recrew or transport. When duty exceeds the normal maximum by more than 4 h under that branch, apply the shorter of the excess over 12 h and the extension to 08:00 to the subsequent minimum rest. The eligible activity still counts in cumulative duty. ss.7.2–7.3 add night-time mitigations.
+  - **FACT.** s.7.8 allows up to 4 h in an emergency with the specified subsequent rest adjustment. A further extension under s.7.9 requires the stated safety predicate, the s.7.8 rest and fatigue-plan mitigation. s.7.10 requires reporting within 3 business days after the emergency ends.
+  - **DESIGN.** The forward guard and independent verifier check the activity, clause and evidence for each extension. A waiting or deadhead extension gives no additional operating margin. Compute the rest start from the applicable release or accommodation facts and the 08:00 boundary under the pinned interpretation and civil clock. Preserve gross duty and the cumulative contribution independently of the subsequent rest adjustment.
+  - **Fixture.** Use identical 12 h operating prefixes, followed by 4 h eligible waiting, 5 h eligible waiting and deadhead, or additional operation. The first does not trigger the s.7.7 rest adjustment. The second counts 17 h of duty and uses the prescribed shorter rest extension. The third cannot use s.7.7. Exercise the 08:00 branch independently, and check an emergency report against the emergency end rather than the employee's release.
```

**Verification wiring.** BD-0233 is presently a gate with upstream rule-row work. Give WP-50 explicit implementation and fixture work feeding that gate, covering the new boundary cases and the existing anchored-day, accommodation and cross-border cases. File GATE-CREW-4 from an actual CA verifier run with clause and fixture denominators. Retain the M1 US and synthetic scope and the ID-10 Mexican missing-profile refusal.

## 9. Qualify the physics values the runtime actually consumes

§19.5 requires a whole-cell numerical enclosure for hard decisions and §19.4 verifies that the consumer used the exact compiled **material pack**. There is a second artifact downstream. Section Gang can compile the admitted physics surface into an integer runtime card. Rounding a cell boundary inward can leave a hole where the admitted generator had coverage. Rounding two nearby outputs to one value can erase a threshold crossing even if the generator’s enclosure is exact. A pack swap test and an offline surface test both pass in that situation.

Bind the card bytes and conversion law to the **surface admission** receipt. Check the domain and composed error on the executable representation. This retains all four pack delivery stages, keeps the converter off the operational critical path and supports sparse, precompiled enforcement.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -7511 +7511,4 @@
-**DESIGN** Keep offline artifacts immutable. The runtime imports only admitted surface values, domains, errors and provenance through §18. A generator can change its grid or implementation offline without implicitly changing a running episode. New surfaces get new identities and new card admission receipts.
+**DESIGN** Keep offline artifacts immutable. Bind the §18 runtime card admission to the generated `ResponseSurface` digest, the compiled runtime card digest, the conversion and interpolation revisions, the pin for the fallback and the admitted post-conversion domain. Preserve this binding in the world manifest or the accepted input stream. A changed surface or codec has its own admission receipt.
+
+**DESIGN** Check the error and support of the representation the consumer executes. The whole-cell numerical enclosure includes output conversion, runtime interpolation arithmetic and rounding. A quantized input bin is eligible only when the entire preimage used for a hard decision lies in admitted support. Model discrepancy remains a separate term. A hard comparison whose composed enclosure crosses its threshold takes the declared fallback, refinement or unresolved disposition.
+**Fixture (PO-MAT-6).** Compile a surface whose high-precision enclosure separates the result from a threshold but whose runtime quantization interval straddles it. Also compile a supported nominal input with a bin touching a validity hole. An offline-only certificate must fail both. A well-separated fixture must pass through the actual `frr-degrade` reader, and a substituted card with an intact receipt for a different digest must fail before use.
```

**Verification wiring.** Have the WP-45 card producer supply the exact bytes and the transform receipt. The PO-MAT-6 harness needs both the offline witness and a read using the actual §18 consumer. Keep that test with the §19.5 surface qualification and the §18 runtime-link admission. GATE-MAT-2’s narrow coupon-scale deliverable still uses the four-stage passport on its own support.

## 10. Carry scheduled release times into the compiled max-plus recurrence

Round 3 has the correct lag graph and calls for a release-bound mutation. The published API still gives `propagate` only a matrix, `d0` and a period count. An autonomous recurrence can remember an initial value and still lose the scheduled release in every later period. A simple case has a task released every 24 h and a second task constrained to follow it by 8 h. With no lagged incoming arcs, the second task’s absolute times are 8, 32 and 56 h. A homogeneous matrix with no release input can return ε after initialization. Its cycle calculation can still be correct. The equations below implement the existing scheduled-release requirement and preserve the split between cycle feasibility and delay propagation. [Goverde, railway timetable stability analysis using max-plus system theory](https://doi.org/10.1016/j.trb.2006.02.003)

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -5421 +5421,2 @@
 - **TA-3 fixture (lags).** Directly unroll an 8 h same-period activity and a 44 h return dependency with lag two, then lag three. Include a separate 8 h loading-track constraint, a pinned release history and a critical zero-slack case. The exact fleet-circuit expectations are 26 h and 52/3 h. The direct unroll, the normalized CSR and meso agree. A mutation that drops arc lags or the release lower bound must fail. These fixtures can land before the large-graph algorithm is chosen under OPEN-KERN-7.
+- **Release-only control.** A task released at offset 0 in each 24 h period has a successor with an 8 h lag-zero constraint and no incoming prior-period arc. The successor occurs at 8, 32 and 56 h from the epoch for periods 0–2. A release applied only during initialization fails.
@@ -5425,3 +5426,6 @@
-pub struct PeriodicGraph { pub n: u32, pub arcs: Vec<PrecedenceArc>, pub release: Vec<Option<Tick>> /* lower bounds */,
+pub struct PeriodicGraph { pub n: u32, pub arcs: Vec<PrecedenceArc>, pub release: Vec<Option<Tick>> /* offsets from period origin */,
                            pub history: Vec<Vec<Tick>> /* pinned initial periods, one row per lag depth */ }
-pub fn normalize(g: &PeriodicGraph) -> Result<(MaxPlusCsr, ArcWitness), MaxPlusRefusal>;      // zero-lag elimination + state augmentation
+pub struct NormalizedPeriodic { pub csr: MaxPlusCsr, pub witness: ArcWitness,
+                               pub release_path: Vec<Option<Tick>> /* release offsets after zero-lag closure */,
+                               pub initial_history: Vec<Tick> /* ordered augmented absolute-tick state */ }
+pub fn normalize(g: &PeriodicGraph) -> Result<NormalizedPeriodic, MaxPlusRefusal>;
@@ -5433 +5437,3 @@
-pub fn propagate(a: &MaxPlusCsr, d0: &[Tick], periods: u32) -> Vec<Vec<Tick>>;      // d(k+1) = A ⊗ d(k) on the normalized form
+pub fn propagate(g: &NormalizedPeriodic, epoch: Tick, period: Tick, periods: u32)
+    -> Result<Vec<Vec<Option<Tick>>>, MaxPlusRefusal>;
+// Absolute-tick step k = max(CSR times the prior augmented state, epoch + k*period + release_path).
```

The normalization propagates release offsets along lag-zero paths in topological order. Augmented history rows receive no release injection. Use the original graph and CSR cycle witness for λ, and check epoch arithmetic before constructing output ticks. BD-0183 should compare the release-only fixture through direct unroll, CSR and meso. Update Appendix E.8’s homogeneous recurrence so that a reader cannot implement a second definition.

## 11. Give maintenance usage one quantity-only contract into Paymaster

§18.6 correctly gives work-attempt usage and completion separate identities. §18.7 still instructs Section Gang to publish signed minor currency units. An implementer can follow that row and have the maintenance reducer price the same labor and materials again when §23 reads the physical inputs. The opposite failure is just as costly for policy evaluation. A work attempt can be dropped because it produced no change to the asset register. One typed quantity interface gives both consumers the original physical facts and leaves monetary conversion with the owner that has the rates and books.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -7176 +7176 @@
-| Paymaster (§23) | **DESIGN** Emit detailed capex, opex, retirement, property quantity and realized casualty events. Include work and asset IDs, effective dates, book or entity context, signed amounts in minor units with currency, and maintainer where supported. |
+| Paymaster (§23) | **DESIGN** Emit quantity-only work-attempt usage, completed scope, retirement, property and realized casualty facts. Include the applicable attempt-usage or completion identity, asset and installation, committed key, quantity and unit, maintainer and paying-entity evidence. Preserve the physical basis for capex and opex classification. Pricing and classification occur once in the §22–23 composition. Paymaster carries the resulting signed minor units, currency and book context. |
@@ -7181 +7181,3 @@
 **DESIGN** CF-06 gives Paymaster the sole bridge contract. Maintainer is a detail dimension where admissible. Hash the typed event identity and carry it into the source batch so retries cannot double count. Paymaster owns summary keys and deterministic overflow partitioning, and reconciles summaries to the detailed event stream. Training uses the truth cash stream and the pure statement projection. FA alone produces book-of-record postings and accounting certification in its separate lane. Depreciation policy and group treatment belong to Paymaster. (E049, B8 §§1.5 and 2.)
+
+**DESIGN** PO-MOW-4 uses the same physical trace under two pinned rate inputs. The attempt and completion identities, asset state and physical quantities must match. The priced output changes by the hand-computed rate difference, including the attempt that completed zero scope. A missing applicable rate yields the §23 pricing gap for the affected quantity.
```

**Verification wiring.** BD-0231 already owns PO-MOW-4. Run the additional case through the pure usage-to-priced-event adapter and statement projection, using declared fixture rates. The adapter test can check the source fact and pricing receipt without introducing FA into the simulation loop.

## 12. Fix the queue comparison window before observing inventory

TA-4 currently requires the “steady window” that §15.15 screens using realized endpoint inventories. That conditions the comparison on a queue outcome. A slower implementation can accumulate a backlog, fail the endpoint test and disappear from the reported sample. An implementation can also appear equivalent after its difficult replications are dropped, even if the denominator and the CI for the remaining replications are reported. The exact finite-window identity added in round 3 is useful in precisely those discarded runs.

Freeze the warm-up and scoring window using the registered queue law or a separate pilot. Enroll the same replication addresses for each arm, and retain their full disposition. Use the endpoint screen for the uncorrected Little’s-law diagnostic only. GB-YARD-2 needs the related distinction between its standalone Erlang-C calculation and its coupled yard. Receiving occupancy includes downstream waiting in the coupled yard. The arithmetic with a supplied mean occupancy is useful as a screening illustration, while the model with endogenous blocking needs its own evidence.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -5506,4 +5506,5 @@
-**Steady window (DESIGN; TARGET values drafter-chosen; fresh-eyes fix 5; amended by R3 review C item 11).** TA-4 and the uncorrected Little's-law diagnostic use steady windows. TA-6 and PO-YARD-3's exact invariants apply to every window. A window [t₀, t₁) is eligible for the steady diagnostics when all of these hold (was: "TA-4, TA-6 and PO-YARD-3 score only steady windows", over a closed window [t₀, t₁]):
-- it starts after a registered warm-up of max(48 simulated hours, 20 mean sojourn times) following the last change in arrival law, plan version, shift pattern or capacity, and contains no such change;
-- it lasts at least max(7 simulated days, 50 mean sojourn times);
-- its start and end inventories differ by at most max(2 cars, 2% of the time-average inventory).
+**Steady window (DESIGN; existing TARGET values).** TA-4 freezes the half-open window and replication roster from the declared stationary fixture and a reference mean sojourn from the analytic case or a separate pilot. Keep the warm-up of max(48 simulated hours, 20 reference mean sojourn times) and a duration of at least max(7 simulated days, 50 reference mean sojourn times). A registered change of arrival law, plan version, shift pattern or capacity starts a new regime.
+- Retain every enrolled replication address and its disposition. Report open waits, follow-up coverage and noncompletion by arm. A confirmation receipt needs the registered denominator and uncertainty and cannot pass by excluding a high-backlog or unfinished arm. Use the same predeclared wait estimator and follow-up convention for both implementations.
+- The uncorrected Little's-law diagnostic additionally requires start and end inventories within max(2 cars, 2% of the time-average inventory), plus the cohort and boundary conditions below. TA-6 and PO-YARD-3's exact invariants still apply to every window.
+- **TA-4 potency extension.** On a matched workload, plant a missing receiving server that causes growing inventory, while the reference remains within the endpoint tolerance. A post-run endpoint filter that excludes the mutant's replications cannot yield a passing receipt. The equal-server control still passes.
@@ -6675 +6676 @@
-- **Equation.** Receiving occupancy per inbound train is T = inspection + W_sort + τ_h. Offered load a = λ·T Erlangs on c receiving tracks. Probability of waiting is Erlang C(c, a); the system is stable only if a < c.
+- **Equation.** The illustration uses T = inspection + W_sort + τ_h and offered receiving load a = λ·T. A standalone M/M/c receiving fixture with exogenous exponential occupancy of mean T has waiting probability Erlang C(c, a) when a < c. In the coupled yard, T and realized queueing depend on downstream congestion, so a computed this way is a screening diagnostic.
@@ -6678 +6679 @@
-  - λ = 54/day (+12.5%, ρ_hump = 0.9): W_sort = 9 × 0.25 = 2.25 h, T = 3.65 h, a = 8.2 > 8. **The receiving yard is unstable.** The held-train queue on the main grows without bound until inbound volume falls.
+  - λ = 54/day (+12.5%, ρ_hump = 0.9): W_sort = 9 × 0.25 = 2.25 h, T = 3.65 h, a = 8.2 > 8. The standalone receiving approximation is over capacity. Measure sustained backlog growth, throughput and spillback in the coupled-yard experiment before concluding which resource binds.
```

**Verification wiring.** BD-0101 runs the fixed-roster comparison and the endpoint-filter mutant. Keep PO-YARD-5’s existing margins and minimum replication count. §17.10’s mechanism experiment can then use the realized throughput and backlog to test where the receiving, sort and departure constraints actually bind.