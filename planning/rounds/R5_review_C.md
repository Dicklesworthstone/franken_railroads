# Review round 5, slice C: §15 Train Sheet, §16 Trip Plan, §17 Hump, §18 Section Gang, §19 Rail Mill, §20 Extra Board

| # | Title | Kind | Impact | Round 4 plan lines affected |
|---:|---|---|---|---|
| 1 | Pass the full duty proposal through movement admission | architecture | high | 5209–5210, 5229, 8292–8294 |
| 2 | Reserve employees when a simulated call commits | correctness | high | 8103, 8469 |
| 3 | Make en-route brake obligations part of route feasibility | domain | high | 6791–6794 |
| 4 | Give the plan checker and yard one boarding cutoff | correctness | high | 6337, 6829 |
| 5 | Encode the continental battery as executable cases | correctness | high | 5719, 5734–5737 |
| 6 | Make the checker’s permitted HOS dependency explicit | consistency | high | 6572, 18079 |
| 7 | Give interchange documentation a committed producer | architecture | high | 6496–6497, 6718–6720, 6759 |
| 8 | Anchor Canadian rail inspection to the qualifying event and track category | domain | high | 7385 |
| 9 | Make Canadian night-duty mitigation an executable condition | domain | high | 8191 |
| 10 | Distinguish US protected rest from availability to report | domain | medium | 8177, 8353, 8472 |
| 11 | Measure the continental event-rate and annual budgets directly | test | medium | 5843, 6073 |
| 12 | Score coupon predictions on the measurement’s actual support | test | medium | 7882–7883 |

I read all 3,775 lines of the assigned slice and used the rest of the plan for interface and verification checks. The patches quote the assembled text and use the corresponding line offsets in D5 and D6. Bead and registry handoffs are called out where their owners need to mirror the change. The new fixture values and boundary conventions are proposed designs. This was a static plan and source review, so the fixtures, benchmarks, and physical comparisons still need execution. No binding ruling is proposed for reversal.

## 1. Pass the full duty proposal through movement admission

Round 4 fixed the definition of guard–verifier agreement in §20.5. Two consumers still cannot carry out that agreement. `AuthorityView` returns one optional deadline per train, and `check::movement` takes one `envelope_end`. Two proposals can share that endpoint while assigning different amounts of operation, securement, and transport to the same employee. One can fail its operating limit while the other is admissible. An optional scalar also leaves missing evidence indistinguishable from a fully evaluated request with no binding limit.

Bind the crew result to the requested movement, the proposed factual activity suffix, and the view that supplied the facts. Train Sheet can build on the same forward guard on truth that Gym uses on delivered information. The actor cannot supply a purportedly checked suffix. The independent verifier keeps its factual inputs and classification. Extend BD-0115 with the equal-endpoint counterexample and run the same request through the actor adapter with equal delivered inputs in both twins.

```diff
--- a/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
+++ b/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
@@ -526,2 +526,2 @@
-    fn crew_deadline(&self, t: TrainKey) -> Option<Tick>;   // earliest binding activity-specific deadline over the required
-                                                            // employees (§15.9); from delivered timekeeping (actor) or the duty log (truth)
+    fn movement_duty(&self, request: &AuthorityRequest) -> Option<frr_crew::DutyDeadlines>;
+    // Some: this request and its DutyProposal were evaluated at this view cut. None: required evidence is missing.
@@ -546 +546 @@
-3. **Crew.** The movement has a feasible stopping envelope: a conservative time to a permitted stop, plus a viable securement or relief plan, ends before the earliest binding activity-specific deadline of every required employee (§15.9, §20.5).
+3. **Crew.** For this request and cut, require a complete stopping and duty witness. Compare each required employee's start and projected activity milestones with that employee's applicable limits, including a permitted stop, securement or relief, and final release where counted. Honor each clause's inclusive or exclusive boundary (§20.5 item 7). Truth must establish the witness before grant and recheck it at entry. The actor's view distinguishes an established refusal from missing support. BD-0115 gives two movements the same final-release tick and different operating-stop ticks on opposite sides of an inclusive operating limit. Only the earlier stop is admissible. A one-deadline or one-endpoint adapter fails.
@@ -2596,3 +2596,3 @@
-    /// The same check for a movement's crew envelope on delivered timekeeping (a dispatch proposal).
-    pub fn movement(view: &DeliveredTimekeeping, crew: &CrewConsist, envelope_end: Tick, r: &HosRegime,
-                    ex: &[HosException]) -> Result<DutyDeadlines, HosRefusal>;
+    /// Gym compiles the candidate on the delivered cut. Truth compiles it separately. Both use the §20.5 forward query.
+    pub fn movement(view: &DeliveredTimekeeping, proposed: &DutyProposal, r: &HosRegime,
+                    ex: &[HosException], v: &Variants) -> Result<DutyDeadlines, HosRefusal>;
```

## 2. Reserve employees when a simulated call commits

The dated operating-plan checker rejects overlapping crew assignments. A tactical call can still succeed twice on the same employee before either on-duty event starts. Both histories are clean at call time. PO-CREW-2 can catch the collision after it happens, but the model has already told two assignments to expect the same employee. This biases the measured value of an extra board and lets an agent commit a consist with a missing craft.

Treat a future crew call as a capacity commitment under the existing kernel reservation transaction. Keep §20.5’s actual-duty journal for work that takes place. Test the race before duty begins and after restore. BD-0115 already owns integrated PO-CREW-2 evidence. Use the existing private actuation and report path for failures, with a distinct conflict cause for Cab if that cause is serialized.

```diff
--- a/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
+++ b/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
@@ -2407 +2407,2 @@
-- **Crew-call shape (round-2 fresh-eyes §4.2 #12).** A call is a `CrewCallAction` (§15.8; D8 §27.4 `crew.call/1`): the job (`AssignmentRef`), the employees, the requested on-duty time and the train relieved, if any. The kernel carries it as `ActionBody::CrewCall` and actuates it in the `Crew` phase: on truth it is delivered, or it is a private RC-721 outcome when a called employee is still within required rest or its quiet period (§20.5 item 6).
+- **Crew-call shape (DESIGN).** `CrewCallAction` (§15.8, `crew.call/1`) names the job, employees, requested on-duty time and optional relieved train. In the `Crew` phase, validate the whole assignment and atomically reserve each named employee under the call's action ID before delivering the call. The reservation uses the checked report-through-release interval, including applicable positioning and turnaround. Reject duplicate members, an overlapping employee commitment, or an unavailable required craft as private non-actuation. RC-721 covers a call blocked by protected rest (§20.5 item 6).
+- Keep the reservation in the snapshot. At report for duty, recheck its owner and actual eligibility before opening any duty interval. Cancellation or supersession releases only that call's unused claims. Once duty starts, actual release ends the active assignment. A retry returns the recorded disposition. The actor receives ordinary call or hold reports on their own clocks.
@@ -2773 +2774 @@
-| PO-CREW-2 | Duty logs are contiguous and non-overlapping per employee; no employee is in two places (B3 ARH-03) | Property tests |
+| PO-CREW-2 | Duty logs are contiguous and non-overlapping per employee. Future crew-call reservations are exclusive per employee over overlapping intervals, and reserve the whole required crew atomically (B3 ARH-03). | Property tests and BD-0115: race two calls sharing one employee while neither has started duty. Only one reserves; the losing call leaves its other employee unreserved. Restore, cancel or supersede the winner and deliver its queued report-for-duty event. The stale event starts no duty and releases no replacement claim. |
```

## 3. Make en-route brake obligations part of route feasibility

§17.4 gives Hump an initial readiness receipt and an entry recheck. It supplies no contract for the distance a given test history can cover. An entry check on the next unit can pass even if the train would reach the inspection limit before any usable test location. A single “last tested” field for the train can also hide an older test on a car picked up en route.

The US Class IA rule uses the qualifying-test location of each car and has an extended-haul branch. Mexico has distinct Class IA, designated long-haul and transfer branches. Canada’s No. 1A is an applicability branch for specified operations and pickups, with evidence-dependent exceptions. The similarly named tests require different inputs. Feed the same obligation and test-location witness into §16.6’s feasibility checker and §15.7’s simulated movement checks. Leave the M1 fixture synthetic and require rule-specific fixtures when claiming a jurisdictional branch. [US 49 CFR Part 232](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol4/xhtml/CFR-2025-title49-vol4-part232.html) · [Transport Canada Part II](https://tc.canada.ca/en/rail-transportation/rules/2022-2023/railway-freight-passenger-train-brake-inspection-safety-rules/part-ii-brake-test-requirements-0) · [Mexico NOM-005-ARTF-2023](https://sidof.segob.gob.mx/notas/docFuente/5711432)

```diff
--- a/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
+++ b/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
@@ -2108 +2108 @@
-  - A readiness receipt (`BrakeReadiness`) references the current consist revision, the applicable obligations and the discharged portion of each. It is recomputed after any relevant consist change and rechecked at movement entry.
+  - A readiness receipt (`BrakeReadiness`) references the current consist revision and pinned rule, plus the applicable obligations and their discharge evidence. For distance-based obligations Train Sheet keeps traveled distance from each car's qualifying test, using a shared block record only where the evidence covers the whole block. At departure, consist change and movement entry, resolve the next binding time, distance or operation predicate. Check the planned or granted path through the next eligible test stop, including its location, qualified labor and test capacity (§16.6, §15.7). A new consist revision does not restart a surviving car's distance clock. An unevidenced exception or unavailable test stop yields the scoped shortfall below.
@@ -2111 +2111,2 @@
-  - **DESIGN (fixture).** Complete a test, then change the consist before departure. An intact eligible block with admissible history satisfies the applicable inherited part. Reorder the block, or remove its supporting evidence, and the correct new test is required. A stale completion or a generic `AirTestDone` boolean must fail. Add Canada-entry cases with and without records accessible to the engineer, and a separately pinned Mexican intermediate-test case.
+  - **FACT (en-route branches).** US §232.207 uses a 1,000-mile limit from the last qualifying Class I or IA test for any car, subject to §232.213. Mexican NOM-005 §§2.6, 2.9 and 2.10 distinguish the 1,600 km Class IA branch, the designated long-haul branch with a 2,400 km limit and formation and inspection requirements, and the transfer branch through 32 km. Canadian Part II §§13.1–13.2 ties No. 1A to specified makeups, en-route lifts and filed local transfers, with prior-test and brake-status conditions for lifted blocks. Rule Book pins these branches and their supporting evidence separately.
+  - **DESIGN (fixture).** Keep the intact-block, reorder, missing-evidence, stale-completion, Canada-entry and Mexican intermediate-test cases. Add a car with an older qualifying test to an otherwise ready consist. The proposed route may reach a staffed test stop at the applicable limit and may not first reach it beyond the limit. Replay a restore after pickup. Exercise Mexican designated and undesignated long-haul cases at the same distance and Canadian lifts with and without the qualifying brake-status evidence. A single train-wide test timestamp and an exception inferred from route length must each fail.
```

## 4. Give the plan checker and yard one boarding cutoff

§16.6 says every leg respects the connection standard. §16.7 says boarding requires the pinned cutoff. §17.5 describes arrive-to-ready time without specifying how to compare it with the boarding cutoff or which committed event proves readiness. A car arriving at 09:40, with a 15-minute connection standard, a 09:50 cutoff, and a 10:00 departure, should fail the proposed boarding edge. A departure-based checker accepts it. A trace-based checker can also credit a car whose planned sort completed before cutoff but whose subcut actually committed later.

Keep the quantile as the planning allowance, pin the occurrence cutoff independently, and score the realized connection from actual committed eligibility and carriage. BD-0098 can run the arithmetic fixture. BD-0101 and BD-0175 can prove that the same rule survives batching and flows through miss and replan.

```diff
--- a/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
+++ b/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
@@ -1654 +1654 @@
-| Connections | Every trip leg respects the connection standard at its yard | §17.5 |
+| Connections | For the named outbound occurrence and block, check eligibility against its booked cutoff. For an arriving transfer, require projected arrival plus the pinned arrive-to-ready standard to fit by the cutoff, and apply any later readiness or handoff constraint. A car already ready uses its evidenced ready tick. Check the destination leg and carrying occurrence on the same dated graph. | §17.5 |
@@ -2146 +2146,2 @@
-- **Connection standards (DESIGN; §16.4).** The standard at yard Y for an (inbound, outbound) pair is a declared quantile of simulated arrive-to-ready time for cars on that pair. Its basis is recorded, for example "p85 over 200 CRN worlds at plan version 7". A standard that is too tight raises excess dwell. One that is too loose wastes connections the yard could have made.
+- **Connection standards (DESIGN; §16.4).** Pin the arrive-to-ready quantile and its basis for each pair. Ready means the named car can be pulled for the named outbound block after its required inbound work and committed sort or release. The booked occurrence supplies its cutoff separately from departure time. Pin the cutoff convention on the plan. In the M1 fixture a ready commit at the cutoff tick qualifies only if it precedes the committed cutoff-close event. A later commit at that same tick misses. Credit a made connection only when the eligible car actually leaves on its booked occurrence. A tighter standard risks misses and excess dwell. A looser one removes feasible planned connections.
+- **Fixture (BD-0098, BD-0101, BD-0175).** For a 09:40 arrival, 15-minute standard, 09:50 cutoff and 10:00 departure, refuse the boarding edge. Advance arrival so the projected edge passes, then replay two cars whose subcuts commit on opposite sides of the same-tick cutoff-close event. Preserve both original attempt outcomes at replan. Departing on a later run does not repair a booked miss.
```

## 5. Encode the continental battery as executable cases

The border case requires two consecutive capacity states, but `DisruptionCase` has one duration and loss. Its region field also leaves it unclear whether a washout closes one span or every route in that region. The temporary crew and power option carries a region alone. T0 excludes crew and HOS quantities, so a shortcut that turns this option into a generic capacity uplift could put it first without any model of the constraint it relieves.

Put ordered effects and their exact targets into the card. Admit an aggregate crew-and-power effect only under a separately evidenced resource configuration. Otherwise the query takes the existing validity-box exit, preserving the T1 refinement trigger and the CO4 T-KERN-11 work. BD-0191 and the border end-to-end witness can verify the two boundary transitions and catch a region-wide closure substituted for a single affected resource.

```diff
--- a/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
+++ b/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
@@ -1036 +1036 @@
-- **Disruption battery (§43.7) and alternatives.** Each case is one region with these parameters: a washout (single-track segment, 72 h, 100% capacity loss); a bridge outage (14 days, 100% loss, detour admissible); a border-gateway closure (48 h at 100% loss, then 72 h at 50%); and winter on a mountain corridor (21 days, 30% capacity loss, running times +20%). Each case compares four alternatives: do nothing, reroute through the nearest admissible alternative gateway or corridor, hold or embargo the affected flows, and add temporary crew and power on the detour.
+- **Disruption battery (§43.7) and alternatives.** Pin the affected spans or gateway and half-open effect phases relative to case start. A washout closes one single-track segment for 72 h. A bridge outage closes its supported route for 14 days, with detours allowed. A border closure has 100% gateway loss on [0 h, 48 h), 50% loss on [48 h, 120 h), and baseline capacity thereafter. Mountain winter applies 30% capacity loss and +20% running time on its named spans for 21 days. Retain do-nothing, admissible reroute, hold or embargo, and temporary crew and power on the detour. The last option binds a dated package of extra assignments and power capacity. T0 may credit that package only through a TA-2 receipt for the changed resource configuration and the same QoI. Otherwise use RC-241 and the existing refinement path. BD-0191 checks both transition ticks and verifies that a closure on one span leaves a separate route in the region available.
@@ -1051,4 +1051,6 @@
-pub struct DisruptionCase { pub kind: DisruptionKind, pub region: RegionId, pub start: Tick, pub duration: Tick,
-                            pub capacity_loss_milli: u16, pub running_time_factor_milli: u16 }
+pub struct DisruptionCase { pub kind: DisruptionKind, pub region: RegionId, pub start: Tick,
+                            pub target: DisruptionTarget, pub phases: Vec<DisruptionPhase> }
+pub enum DisruptionTarget { Spans(Vec<SpanRef>), Gateway(InterchangeId) }
+pub struct DisruptionPhase { pub from_offset: Tick, pub to_offset: Tick,
+                             pub capacity_loss_milli: u16, pub running_time_factor_milli: u16 }
 pub enum DisruptionKind { Washout, BridgeOutage, BorderGatewayClosure, MountainWinter }
-pub enum ScreenAlternative { DoNothing, Reroute { via: Vec<RegionId> }, HoldOrEmbargo, AddCrewAndPower { region: RegionId } }
+pub enum ScreenAlternative { DoNothing, Reroute { via: Vec<RegionId> }, HoldOrEmbargo, AddCrewAndPower { region: RegionId, package: CrewPowerPackageRef /* §15.14 card record of dated §16 power and §20 crew additions */ } }
```

## 6. Make the checker’s permitted HOS dependency explicit

§16.6 calls `frr_crew::check::plan` and `check::regime_loaded`, while PO-PLAN-2 and BD-0096 prohibit the import. Section 44.5 already records the one-way `frr-plan` → `frr-crew` package edge for `CrewPlanRef`. The actual discrepancy is the module rule and its bead. Leaving them contradictory invites either a duplicated HOS checker or a checker that silently omits the dated HOS predicate.

Permit the two named pure entry points. Keep the package-level ID-57 check and the independently authored plan checker. BD-0096 owns the positive build. BD-0098 should retain the negative solver-import check and test a plan that fails solely on a crew predicate. This is a one-line owner change and a one-line bead acceptance change.

```diff
--- a/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
+++ b/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
@@ -1889 +1889 @@
-| PO-PLAN-2 | The checker shares no code with the solvers | Dependency gate: `check` imports only `schema` and `frr-core` |
+| PO-PLAN-2 | The checker is independent of solver code. It imports its schema, `frr-core`, and the pure `frr_crew::check::{plan, regime_loaded}` entry points and their value types for §16.6. | BD-0096 compiles that path using the existing one-way crew edge. BD-0098 rejects a planted solver import under ID-57 and a plan whose sole failure is a dated crew predicate. |
```

## 7. Give interchange documentation a committed producer

Round 4 correctly put custody on the agreement’s qualifying event. The new `DeliveryWithDocumentation` path still refers to a document commit that the phase-5 event vocabulary cannot produce. Also, the delivery and confirmation events refer to a mutable `CutId`. If an operator splits the cut between offer and confirmation, reading the cut’s current membership can credit the wrong car. The existing 09:00/10:00/11:00 test needs a real event and stable subjects to expose either failure.

Add a documentary event next to delivery and confirmation. Freeze the admitted members by car and lineage. Keep the agreement rules and economic consequences in their existing owners. BD-0100 supplies the event through the yard adapter. BD-0114 can run the existing three-clock fixture plus a split-cut and cross-attempt control. The §22.9 settlement consumer still reads committed custody.

```diff
--- a/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
+++ b/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
@@ -1813,2 +1813,2 @@
-  - Each attempt is identified, with its cars, cutoff, capacity reservation and the receiving carrier's acknowledgement.
-  - **Custody on the qualifying event (r4; was "applied once per car and lineage" with `Received` as the transfer).** A declared interchange rule names the custody trigger (`CustodyTrigger`, above), pinned at attempt admission. `PhysicalDelivery` credits the physical event. `ConfirmedReceipt` credits the confirmation linked to that delivery. `DeliveryWithDocumentation` credits the commit that completes the join of delivery and required documentation for the same car and attempt. A document received later can complete that join and carries its own event key.
+  - Each attempt pins its admitted `(car, HandoffLineageId)` members, cutoff, applicable documentary requirements, capacity reservation and acknowledgement. Delivery and confirmation receipts identify the actual members covered within that roster. A cut ID locates the movement. Membership comes from the pinned roster and the committed evidence for those members.
+  - **Custody on the qualifying event (DESIGN).** Pin `CustodyTrigger` at attempt admission. `PhysicalDelivery` credits the physical event. `ConfirmedReceipt` credits confirmation linked to that delivery. For `DeliveryWithDocumentation`, the Yard adapter commits `InterchangeDocumentation` (§17.4) for evidenced members on the attempt and applies the pinned document predicates. Match delivery and documentary evidence by car, lineage and attempt. The commit supplying the final required evidence effects the transfer. Pre-filed evidence can satisfy the documentary side at delivery. A duplicate, mismatched attempt or member added to the cut after admission cannot complete the join. Extend BD-0114's restore fixture with a split cut and documentation covering only one admitted car.
@@ -2035,3 +2035,5 @@
     InterchangeDelivered { cut: CutId, to: RailroadId, attempt: HandoffAttemptId },
     InterchangeReceived { cut: CutId, from: RailroadId, attempt: HandoffAttemptId },
+    InterchangeDocumentation { attempt: HandoffAttemptId, car: EntityKey,
+                               lineage: HandoffLineageId, evidence: EvidenceRef },
 }
@@ -2076 +2078 @@
-- **Interchange:** `InterchangeOffered`, `InterchangeAcknowledged`, `InterchangeRefused`, `InterchangeExpired`, `InterchangeDelivered`, `InterchangeReceived` (the acknowledgement, refusal and expiry events added in round 3, so each §16.9 transition is a committed event).
+- **Interchange:** `InterchangeOffered`, `InterchangeAcknowledged`, `InterchangeRefused`, `InterchangeExpired`, `InterchangeDelivered`, `InterchangeReceived` and `InterchangeDocumentation`. Documentation records qualifying evidence for the §16.9 join without changing physical occupancy or advancing the workflow by itself.
```

## 8. Anchor Canadian rail inspection to the qualifying event and track category

Transport Canada §5.2.1 measures the three-year new-rail interval from the qualifying inspection. The plan omits that anchor. Starting at installation can move a possession forward by months, while starting at record delivery can move it late. Subpart F also gives yard rail its own tests and speed response. Treating the yard exclusion in §5.2.1 as an exemption from rail-flaw inspection misses §9. That would make adding yard capacity look cheaper while understating the work and the restrictions it creates.

Use the existing installation and search receipts as anchors and extend PO-MOW-1 through BD-0231. Rule Book’s BD-0284 supplies the Canadian rows and the category predicate. The same architecture also handles §5.6’s joint-bar capability condition using the component witness already added for the US branch. [Transport Canada Subpart F](https://tc.canada.ca/en/rail-transportation/rules/2022-2023/rules-respecting-track-safety/subpart-f)

```diff
--- a/planning/drafts/D6_sectiongang_railmill.md
+++ b/planning/drafts/D6_sectiongang_railmill.md
@@ -375 +375,3 @@
-**FACT / DESIGN (Canada; R2 review C item 8).** Start with SRC-CA-019, Transport Canada *Rules Respecting Track Safety*, Part II Subpart F (2022 version, in effect 2023-05-31 per the App. J registry entry; the page read on 2026-11-27 states no effective date). FACT from the page: §5.2 sets minimum rail flaw inspections by track class (1–5) and annual tonnage band (< 5, 5–15, > 15–35, > 35–80, > 80 MGT), from "once every 2 years" to five times annually, with Class 1 not applicable. Each frequency also carries a maximum number of days between inspections (annually 500, twice annually 300, three times 250, four times 200, five times 175), a minimum count per calendar year, and a minimum count in the winter period of November 15 to March 31 (one for three and four times annually, two for five times). §5.2.1 excludes yard track and inactive track, and excludes new rail that is ultrasonically inspected over its full length with all defects removed within 6 months of installation, in which case the next search is due after 100 MGT or three years, whichever comes first. §§5.3–5.4 raise the frequency for listed rail weight and car loading combinations, and §5.5 requires annual inspection of sidings and crossovers where track speed is 25 mph or greater. §5.8 says that when a valid search cannot be made, before the limits expire the railway conducts a valid search, reduces the class of track "to bring the track into compliance" until one can be made, or removes the rail from service. Yard track rail flaw inspection is in §9. DESIGN: encode the class and traffic matrix, the exceptions, the separate elapsed-day, calendar-year and winter-count obligations, and the §5.8 responses, with sidings, crossovers and yard tracks on their own branches. **Fixture:** in a class and traffic band with a winter requirement, plant a full annual count with no qualifying winter search and a passing elapsed-day witness. The winter obligation must still be detected. [Transport Canada Subpart F](https://tc.canada.ca/en/rail-transportation/rules/2022-2023/rules-respecting-track-safety/subpart-f)
+**FACT (Canada, SRC-CA-019).** Transport Canada *Rules Respecting Track Safety*, Part II Subpart F (2022 version, effective 2023-05-31 per App. J). Section 5.2 varies rail-flaw inspection from biennial to five times annually by class and annual tonnage (< 5, 5–15, > 15–35, > 35–80, > 80 MGT). Class 1 is outside that table. The annual through five-per-year rows specify maximum intervals of 500, 300, 250, 200 and 175 days and separate calendar-year counts. The winter period runs November 15 through March 31, with one required inspection in the three- and four-per-year rows and two in the five-per-year row. Under §5.2.1, qualifying new rail has full ultrasonic coverage and removal of all defects within six months of installation. Its next continuous search is governed by the earlier of 100 MGT or three years after the qualifying inspection. Yard and inactive track are outside the §5.2 matrix. Sections 5.3–5.4 add rail-weight and car-loading predicates, §5.5 covers sidings and crossovers at 25 mph or greater, and §5.6 requires joint-bar detection capability. Under §5.8 a missed segment needs a valid search, a class reduction that restores compliance, or removal from service before the applicable limit. Section 9 requires annual continuous searches on Category 1 yard track and on rail lighter than 100 lb in Category 2 leads. When a required yard inspection cannot be performed, the §9.3 maximum is 10 mph. [Transport Canada Subpart F](https://tc.canada.ca/en/rail-transportation/rules/2022-2023/rules-respecting-track-safety/subpart-f)
+**DESIGN.** Pin category, coverage and method in the existing inspection ledger. Keep elapsed days, calendar-year counts and winter counts as independent obligations. Start the new-rail clock and post-search exposure on the exact qualifying coverage. Install date, report delivery and adjacent rail replacement leave that anchor intact. Route yard track through §9 and inactive track through its own pre-use check (§2.3). Reuse the joint-capability witness at §5.6 with Canadian rule and response data.
+**Fixture (PO-MOW-1, BD-0231).** Keep the passing annual-count and elapsed-day case with a missing winter search. Install rail, wait five months, perform and document the qualifying search, then cross the inspection-based calendar limit or the tonnage limit first in separate runs. Add a missed Category 1 yard inspection and counterpart Category 2 leads below and at the rail-weight threshold. A class-only lookup, a clock keyed to installation, or a yard exclusion that suppresses the §9 response must fail.
```

## 9. Make Canadian night-duty mitigation an executable condition

The plan requires every applicable Canadian branch to be encoded before qualification but currently summarizes §§7.2–7.3 as “night-time mitigations.” These provisions change whether a long job can be staffed with the available crew and mitigations. Section 7.2 uses the scheduled end and duration, plus a fitness report. Section 7.3 has different minimum mitigation counts, and a Karolinska Sleepiness Scale score of 7 is an important boundary. A score of 7 meets the §7.2 maximum and triggers the two-measure rule during the specified period under §7.3.

Use restricted rule evidence for compliance and keep §20.7’s experimental alertness model out of that predicate. Wire the targeted fixtures into WP-50 and BD-0233, with findings released under the existing report contract. [Transport Canada Duty and Rest Period Rules](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees) · [Transport Canada application document](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees-application-document)

```diff
--- a/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
+++ b/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
@@ -2495 +2495,3 @@
-  - s.5 sets fitness-for-duty obligations (sleep and a sleepiness-scale check).
+  - **FACT.** Section 5 sets fitness-for-duty obligations. For a duty period scheduled for more than 10 h and scheduled to end in the 00:01–06:00 window, §7.2 requires the fitness report under the company's fatigue management plan, with at least 5 h sleep in the preceding 24 h, at least 12 h in 48 h, and a Karolinska Sleepiness Scale score of 7 or lower. Section 7.3 requires at least one applicable mitigation during the window for a covered employee and at least two for an employee whose score is 7 or higher during the window.
+  - **DESIGN.** Pin scheduled end and duration, the duty-start time basis, the declared fatigue management plan, and the qualified fitness and mitigation evidence. Check the §7.2 predicate at assignment. Check the realized §7.3 mitigations on the actual interval, with evidence for each credited measure. Preserve the fact that triggers each check when the actual end differs from the schedule. Keep underlying person-level evidence restricted under §20.1. The §20.7 policy diagnostic supplies no compliance evidence.
+  - **Fixture (GATE-CREW-4, WP-50 and BD-0233).** Compare exactly 10 h with more than 10 h ending at 05:30. On the covered job, test a valid §7.2 report and a score of 7 during the mitigation window with one and two distinct eligible measures. Also test a missing report and the same scheduled job ending late in realization. A single generic mitigation flag and an actual-end-only applicability check must fail.
```

## 10. Distinguish US protected rest from availability to report

Item 6 treats every rest end as a communication barrier and adds call lead after it. FRA distinguishes protected off-duty periods under §21103(e) from the 48- or 72-hour home-terminal availability constraint under §21103(a)(4). It also distinguishes disruptive carrier contacts from authorized replies and optional information. A single `rest_end + lead` can delay a legally eligible relief crew, and a verifier with no factual contact event cannot independently review a disrupted rest period.

Keep the conservative first-out behavior available as a declared call policy. Give the guard and verifier factual contact evidence and evaluate call delivery and report-for-duty eligibility on their own conditions. The US-C1 limbo interpretation under ID-52 remains the operative reading. [49 U.S.C. §21103](https://www.govinfo.gov/content/pkg/USCODE-2023-title49/html/USCODE-2023-title49-subtitleV-partA-chap211-sec21103.htm) · [FRA final interpretations, 77 FR 12408, §§IV.C and V.A](https://www.govinfo.gov/content/pkg/FR-2012-02-29/pdf/2012-4732.pdf)

```diff
--- a/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
+++ b/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
@@ -2481 +2481 @@
-| US-E | No communication with the employee during statutory rest, qualifying interim rest or additional rest, except in an emergency | (e) |
+| US-E | Protect the statutory minimum off-duty interval, qualifying interim rest and US-C4 additional rest from disruptive carrier contact, subject to the emergency notification provision and the pinned FRA interpretation. The US-A4 home-terminal availability interval has its own predicate. | (e), FRA 77 FR 12408 §§IV.C, V.A |
@@ -2657 +2657 @@
-6. **The quiet period (US-E)** is enforced on calls. A call cannot be delivered during statutory, qualifying interim or additional rest. The earliest on-duty time is therefore rest end plus `CallRule.lead` (§20.3), and the turnaround at an away terminal includes both. On truth, a call that cannot be delivered for this reason is a private outcome, RC-721 (§15.8; D8 §31.7). Its actor-side prediction is RC-402 from `check::call`.
+6. **Call contact and report eligibility (DESIGN).** Record realized contact with employee, time, initiator, channel, purpose and applicable callback or emergency evidence on the factual journal. Evaluate whether the contact interrupts protected rest under US-E, and whether the employee has earned every required rest and is eligible at report-for-duty. Apply `CallRule.lead` from eligible delivery and enforce any separate agreement rule. A declared default may wait for the employee to be fully available before calling. Ordinary prohibited contact yields private RC-721, with RC-402 on the prediction path. The independent verifier distinguishes a disrupted interval followed by sufficient new protected rest from an early report after the disruption.
@@ -2776 +2776 @@
-| PO-CREW-5 | No call is delivered during a quiet period (US-E) except under a qualifying emergency; an undeliverable call on truth is the private RC-721 outcome, and its actor-side prediction is `check::call`'s RC-402 | Trace check |
+| PO-CREW-5 | Evaluate US-E contact and report-for-duty eligibility independently from actual facts. A prohibited call on truth is RC-721 and its actor-side prediction is RC-402. | T-KERN-14: authorized same-topic callback and disruptive carrier-contact controls, with and without a new qualifying rest interval. Exercise contact after protected rest but before US-A4 availability returns, where the fixture agreement allows contact. An early report still fails. |
```

## 11. Measure the continental event-rate and annual budgets directly

ID-33 keeps both planning targets. The current table uses “i.e.” as if one implied the other on the production workload. At 6.5 million events per day, an illustrative rate of 1.1 µs/event uses about 43.50 core-minutes over 365 simulated days. A job can meet the event-rate target while missing the study budget. A light fixture can do the reverse.

Read both from the same production receipt and record the two outcomes. The annual time needs the registered workload’s required run-side output and verifier work, since those costs are part of getting a usable replay. Keep the 72-minute fallback scoped to a demonstrated rate and event count. This gives BD-0193 and BD-0244 an acceptance rule without assuming dedicated host cores or changing ID-33’s thresholds.

```diff
--- a/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
+++ b/planning/drafts/D5_trainsheet_tripplan_hump_crew.md
@@ -1160 +1160 @@
-| Meso event cost, synthetic continental | ≤ 2 µs/event, i.e. ≤ 72 min/sim-year/core | **≤ 1.1 µs/event, i.e. ≤ 40 min/sim-year/core** | 40 min × 60 / 365 / 5.9×10⁶ = 1.114 µs |
+| Meso event cost, synthetic continental | ≤ 2 µs/event (about 72 core-min/sim-year at the reference event count) | **≤ 1.1 µs/event and ≤ 40 core-min/sim-year on the production workload** | The reference count is 365 × 5.9×10⁶ events. Use the measured count and total charged core time for the production receipt. |
@@ -1390 +1390 @@
-| GATE-KERN-8 (new, C-B2-04; ID-33; held text adopted r4, CO3-11) | Synthetic continental T1 ≤ 1.1 µs/event (≤ 40 min per simulated year per core) on the production continental workload (§15.14, `scn:continental-aggregate/v0`), with the actual event count, workload digest and scheduled allocation on the receipt. Pass: 40-min budget; the measured performance scope is admitted | M2 (BD-0193, BD-0244) | Continental studies budget from the measured cost and its uncertainty, and say so. The 72 min/sim-year figure is used only on a workload where GATE-KERN-1's 2 µs floor was demonstrated (was: "budget 72 min/sim-year and say so") |
+| GATE-KERN-8 (new, C-B2-04; ID-33; held text adopted r4, CO3-11) | On the registered production T1 workload (§15.14), record the actual committed event count, workload digest, scheduled allocation and measured core time for the year, including its required bounded outputs and verifier work (§15.17). File separate outcomes for ≤ 1.1 µs per committed event and ≤ 40 core-minutes per completed year. Admit the 40-minute budget only when both pass. A fixture receipt at 6.5 million events/day and 1.1 µs/event passes the rate and fails the annual budget. | M2 (BD-0193, BD-0244) | Budget from measured work and its uncertainty. Use the 72-minute projection only when the demonstrated GATE-KERN-1 rate and the workload's measured count support it. |
```

## 12. Score coupon predictions on the measurement’s actual support

The Schotsman paper reports growth rate averaged over a fixed ΔK step. Section 19.6 compares five point predictions against a trace but supplies no rule for mapping those points to averaged observations. Five evaluation positions can even land in the same measurement bin. Two evaluators can then reach different conclusions on identical source data, or a campaign can count one measured observation several times. This matters because the narrow coupon result is the proposed independent physical check for GATE-MAT-2.

Keep the five preregistered positions and existing tolerance. Resolve them to distinct eligible measurements using support metadata that excludes measured rates. Pass the prediction through the documented measurement reduction before scoring, preserving the one-coupon denominator. If that reduction is unavailable, the published curve still supports the existing reproduction lane. The new requirement concerns the eligible comparison operator and can be tested with authored data before any requested trace arrives. [Schotsman et al., methods and Table 3](https://pure.tudelft.nl/ws/portalfiles/portal/231214858/1-s2.0-S0013794424008208-main.pdf)

```diff
--- a/planning/drafts/D6_sectiongang_railmill.md
+++ b/planning/drafts/D6_sectiongang_railmill.md
@@ -872,2 +872,2 @@
-   - **Evaluation points (DESIGN; r4, fresh-eyes §1.2 #5).** Before reading the held-out trace, fix five \(\Delta K\) points, log-spaced across the intersection of the fit specimens' and the held-out specimen's supported \(\Delta K\) ranges at the same load ratio, excluding the first and last 10% (in \(\log\Delta K\)) of that intersection, where threshold and near-instability effects enter. Fewer than three admissible points leaves the comparison unresolved, not passed.
-   - **Comparison tolerance (TARGET, drafter-chosen; r4, fresh-eyes §1.2 #4).** At every evaluation point, \(|\log_{10}(\widehat{da/dN}/(da/dN)_{\mathrm{obs}})| \le \log_{10}2 + u\), where \(u\) is the declared instrument and digitization term in \(\log_{10}\) units from the extraction receipt, and the median residual is within \(\pm 0.15\) decades. A factor of two is ordinary Paris-region scatter; this is not GATE-ASSET-5's ±30% growth-life target, which applies to published growth-life cases. The tolerance is frozen with the read sets and can only be tightened after unsealing.
+   - **Evaluation support (DESIGN).** Before opening the held-out rate values, freeze the five log-spaced \(\Delta K\) positions over the same-ratio common support with the first and last 10% of its log range excluded. Use training evidence and rate-blind holdout support metadata. Resolve each position to its uniquely covering measured interval under a pinned half-open convention. Keep only whole measured intervals inside the admitted comparison support, and deduplicate positions sharing an interval. The Schotsman growth rates are reported over fixed \(\Delta K\) steps. Apply the documented reduction to both the prediction and the observation on the same interval. Fewer than three distinct eligible intervals, unresolved observation support, or unavailable reduction metadata leaves the independent check unresolved. Keep the published-fit reproduction on its own declared reference operator.
+   - **Comparison tolerance (TARGET, drafter-chosen).** For each eligible interval the signed log-rate residual must have magnitude \(\le \log_{10}2 + u\), where \(u\) is the preregistered instrument and digitization term in log-rate units. The median signed residual must lie within \(\pm 0.15\) decades. Freeze the threshold and reduction with the read sets. Report the planned positions, distinct scored intervals and coupon count separately. GATE-ASSET-5 retains its ±30% growth-life target on its own cases. A fixture that maps five positions to two measured intervals must remain unresolved. A second fixture checks that a midpoint prediction cannot substitute for a different interval-average prediction.
```