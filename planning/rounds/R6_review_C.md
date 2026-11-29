# Review round 6, slice C: §15 Train Sheet, §16 Trip Plan, §17 Hump, §18 Section Gang, §19 Rail Mill, §20 Extra Board

| # | Title | Kind | Impact | PLAN_round5.md lines affected |
|---|---|---|---|---|
| 1 | Remove reverse type imports from the planning and yard schemas | architecture | high | 5124–5130, 5400, 5442–5447, 6585–6595, 6704, 7344–7347 |
| 2 | Give each boarding cutoff a dated producer and a committed close event | correctness | high | 6611–6612, 6625, 6656–6658, 7200, 7260, 7335 |
| 3 | Bind a queued crew report to its originating call | correctness | high | 8706, 8981 |
| 4 | Supply the tonnage rating the M1 checker consumes | architecture | high | 5990–5994, 6187, 6781 |
| 5 | Preserve restriction identity and applicability at the kernel boundary | correctness | high | 5405–5406, 5529, 5565–5577, 8035 |
| 6 | Calculate the §213.237 rate on designated track length | domain | high | 7893, 7917–7918 |
| 7 | Carry realized crew contact into the independent HOS verifier | correctness | high | 8951, 8996–9001 |
| 8 | Require a growth-life result for the growth-life gate | test | high | 8158, 8510, 8585 |

Hunk coordinates refer to `PLAN_round5.md`. The matching text belongs to D5 for §§15–17 and §20, and D6 for §§18–19. The revisions preserve the binding rulings. Proposed fixture values and implementation choices are identified as **DESIGN**.

## 1. Remove reverse type imports from the planning and yard schemas

**Analysis.** Round 5 added the `ReplayOracle` signature, but its request names `WorldIdentity` and `EventBudget` from the kernel declarations, and its response names the kernel’s `TraceDigest`. The operating-plan body and check receipt also name `WorldIdentity`, despite §15.5 explicitly specifying a core digest at that boundary. The same problem reaches `BorderScript` through `RangeSpec` and the empty-car policy through `OwnerClass`. Separately, Hump uses `WeekTime` from Trip Plan, while Trip Plan uses Hump’s `LocalService`. BD-0095’s schema compilation can succeed as written only if the builder invents placements or duplicates types.

The repair follows the existing shared-value rule. Put the values needed on both sides in `frr-core`, keep the kernel’s structured world identity internal, and use its canonical digest in planning. BD-0095 should compile the concrete schema with the test oracle and `frr-kernel` absent from its dependency closure. BD-0117 remains the integrated witness. This closes the new signature’s imports under ID-57 and leaves replay injection as already adjudicated.

```diff
--- a/planning/rounds/PLAN_round5.md
+++ b/planning/rounds/PLAN_round5.md
@@ -5124,1 +5124,3 @@
-| `DrawKey`, `StreamId` | `frr-core::rng` | ID-46 | Contains `EntityKey` from `frr-core::key` |
+| `DrawKey`, `StreamId`, `StreamNamespace`, `RangeSpec` | `frr-core::rng` | Train Sheet (§15.10), ID-46 for `DrawKey` | `DrawKey` contains `EntityKey`. Replay and `BorderScript` use the shared namespace and range values. |
+| `EventBudget` | `frr-core::time` | Train Sheet (§15.16) | Integer execution limits shared by the replay request and kernel. BD-0095 compiles the schema with this type. |
+| `OwnerClass`, `WeekTime`, `LocalService`, `IndustryStop` | `frr-core::service` | Trip Plan and Hump (§16.4, §17.6) | Shared data for car pools and local service. Trip Plan and Hump import the same declarations. |
@@ -5400,1 +5402,1 @@
-pub struct EventBudget { pub max_events: u64, pub max_tick: Option<Tick> }
+pub struct EventBudget { pub max_events: u64, pub max_tick: Option<Tick> } // declared in frr-core::time
@@ -5442,6 +5444,5 @@
-pub struct StreamNamespace(pub u32);      // a registered stream namespace (§15.10)
-pub enum RangeSpec { Uniform { lo: i64, hi: i64 }, LogUniform { lo: i64, hi: i64 }, Discrete(Vec<i64>) }   // integer milli units
+pub struct StreamNamespace(pub u32);      // frr-core::rng, registered (§15.10)
+pub enum RangeSpec { Uniform { lo: i64, hi: i64 }, LogUniform { lo: i64, hi: i64 }, Discrete(Vec<i64>) }   // frr-core::rng, integer milli units
 pub enum SnapshotRefusal { ForeignWorld, Schema { found: u32 }, Decode }
-pub enum OwnerClass { Railroad(RailroadId), Private, Pool }
+pub enum OwnerClass { Railroad(RailroadId), Private, Pool }  // frr-core::service
 pub enum HandlingKind { Humped, FlatSwitched, Trimmed, Interchanged, Placed, Pulled }
-pub struct IntervalMilli { pub lo: i64, pub hi: i64, pub level_milli: u16 }
@@ -6585,1 +6586,2 @@
-pub struct ReplayRequest { pub world: WorldIdentity, pub incumbent: OperatingPlan, pub candidates: Vec<OperatingPlan>,
+// Shared types resolve through frr-core. The kernel adapter resolves the canonical WorldIdentity digest.
+pub struct ReplayRequest { pub world: Blake3, pub incumbent: OperatingPlan, pub candidates: Vec<OperatingPlan>,
@@ -6591,5 +6593,6 @@
-                           pub determinism: DClass, pub trace: TraceDigest }
+                           pub determinism: Determinism, pub trace: Blake3 /* committed trace digest */ }
 pub struct PairedEstimate { pub mean_milli: i64 /* candidate − incumbent, paired over worlds */, pub ci: IntervalMilli, pub worlds: u32 }
-pub enum ReplayRefusal { BudgetExhausted { completed_worlds: u32 }, Unchecked(PlanVersionRef), WorldMismatch { expected: WorldIdentity } }
+pub struct IntervalMilli { pub lo: i64, pub hi: i64, pub level_milli: u16 }
+pub enum ReplayRefusal { BudgetExhausted { completed_worlds: u32 }, Unchecked(PlanVersionRef), WorldMismatch { expected: Blake3 } }
 pub struct OperatingPlanBody {
-    pub id: PlanId, pub version: u32, pub valid: (Tick, Tick), pub world: WorldIdentity,
+    pub id: PlanId, pub version: u32, pub valid: (Tick, Tick), pub world: Blake3 /* canonical WorldIdentity digest */,
@@ -6685,1 +6688,1 @@
-pub struct CheckReceipt { pub checker: CheckerVersion, pub plan: PlanDigest, pub world: WorldIdentity,
+pub struct CheckReceipt { pub checker: CheckerVersion, pub plan: PlanDigest, pub world: Blake3 /* same digest as OperatingPlanBody.world */,
@@ -6704,1 +6707,1 @@
-pub struct WeekTime(pub u32);             // ms since Monday 00:00 on the plan's pinned calendar; < 7 days
+pub struct WeekTime(pub u32);             // frr-core::service, ms since Monday 00:00 on the pinned calendar, < 7 days
@@ -7344,4 +7347,5 @@
+// LocalService and IndustryStop are declared in frr-core::service and imported by both frr-plan and frr-yard.
 pub struct LocalService { pub symbol: ServiceSymbol, pub home: YardId, pub days: u8, pub on_duty: WeekTime,
                           pub stops: Vec<IndustryStop>, pub max_cars: u16, pub assignment: AssignmentRef /* frr-core::service */ }
 pub struct IndustryStop { pub customer: ShipperSiteId, pub tracks: Vec<TrackId>, pub capacity_mm: u64,
                           pub window: (WeekTime, WeekTime), pub switch_time: IntQuantileTable }
```

## 2. Give each boarding cutoff a dated producer and a committed close event

**Analysis.** Round 5 correctly distinguishes cutoff from departure and specifies what happens on either side of a same-tick close. The authoritative service template and `RunOccurrence` still have no cutoff field. `TripLeg.cutoff` is populated only after the itinerary builder has had to make the boarding decision. Hump’s event list also lacks the close event that BD-0101 and BD-0175 must observe. An implementation can let the itinerary producer choose the cutoff, or close all boarding at departure, and still implement every listed event.

Use an explicit cutoff for each pickup block at its service stop. Expand it alongside the dated run, check the itinerary’s copied tick against that expansion, and have Hump retain the committed close key. The stop index distinguishes repeated calls at the same yard. The static checker can conservatively refuse an equal-tick prediction without evidence of the ordering. The realized path compares committed keys.

```diff
--- a/planning/rounds/PLAN_round5.md
+++ b/planning/rounds/PLAN_round5.md
@@ -6611,2 +6611,3 @@
 pub struct RunOccurrence { pub run: ServiceRun, pub calendar: CalendarRevisionRef, pub local_time_rule: AmbiguityRule,
+                           pub boarding_cutoffs: Vec<(u16 /* stop index */, BlockId, Tick)>,
                            pub contingent: Option<Contingency /* release condition and available fallback */> }
@@ -6625,1 +6626,2 @@
-pub struct StopPlan { pub at: NodeRef, pub arrive: Option<WeekTime>, pub depart: WeekTime, pub work: Vec<StopWork> }
+pub struct StopPlan { pub at: NodeRef, pub arrive: Option<WeekTime>, pub depart: WeekTime, pub work: Vec<StopWork>,
+                      pub boarding_cutoffs: Vec<(BlockId, WeekTime)> /* exactly one per PickUp block */ }
@@ -6657,2 +6659,3 @@
                      pub run: ServiceRun,                                   // the concrete dated carrying occurrence (§16.6)
+                     pub board_at_stop: u16,                               // index in the carrying service's stops
                      pub cutoff: Tick, pub planned_depart: Tick, pub planned_arrive: Tick, pub handoff: Option<InterchangeId> }
@@ -7200,1 +7203,2 @@
     AssembleDone { outbound: ServiceRun, done: JobToken },
+    BoardingClosed { outbound: ServiceRun, stop: u16, block: BlockId },
@@ -7260,1 +7264,1 @@
-- **Pull and assemble:** `PullStart`, `AssembleDone`.
+- **Pull and assemble:** `BoardingClosed`, `PullStart`, `AssembleDone`.
@@ -7335,1 +7339,2 @@
-- **Fixture (BD-0098, BD-0101, BD-0175; r5).** For a 09:40 arrival, 15-minute standard, 09:50 cutoff and 10:00 departure, refuse the boarding edge. Advance arrival so the projected edge passes, then replay two cars whose subcuts commit on opposite sides of the same-tick cutoff-close event. Preserve both original attempt outcomes at replan. Departing on a later run does not repair a booked miss.
+- **Cutoff producer (DESIGN).** BD-0096 expands the pickup cutoff with the occurrence's pinned calendar and ambiguity rule, using the same service-week rollover as departure. It rejects missing or duplicate pickup cutoffs and closes after departure. BD-0097 and the checker consume that dated row. The checker rejects a substituted itinerary cutoff, and a readiness forecast equal to the cutoff requires a checked ordering witness. The kernel's WP-22 yard adapter schedules BD-0100's `BoardingClosed` from the dated row, strictly forward. A close for a superseded occurrence has no effect. A live close commits once per (run, stop, block), preserving the close key and the readiness commits ordered before it through restore.
+- **Fixture (BD-0098, BD-0101, BD-0175).** For a 09:40 arrival, 15-minute standard, 09:50 cutoff and 10:00 departure, refuse the boarding edge and reject an itinerary that substitutes 10:00 as the cutoff. Advance arrival so the projected edge passes, then replay two cars whose subcuts commit on opposite sides of the same-tick `BoardingClosed` event. Preserve both original attempt outcomes at replan. Departing on a later run does not repair a booked miss.
```

## 3. Bind a queued crew report to its originating call

**Analysis.** §20.3 reserves crew members under the call’s action ID. PO-CREW-2 then requires a queued report from a cancelled or superseded call to leave any replacement reservation untouched. `ReportForDuty { employee }` cannot identify which call it represents. Suppose call A is cancelled after its report is queued, and call B reserves the same employee for the same job and report tick. Looking up the employee’s current reservation lets A’s report start B’s duty. Running the existing race with different report times can miss the defect.

Carry the existing action ID in the queued event and compare it to the snapshotted reservation owner. This supplies the input to the already-adopted race test.

```diff
--- a/planning/rounds/PLAN_round5.md
+++ b/planning/rounds/PLAN_round5.md
@@ -8706,1 +8706,1 @@
-- Keep the reservation in the snapshot. At report for duty, recheck its owner and actual eligibility before opening any duty interval. Cancellation or supersession releases only that call's unused claims. Once duty starts, actual release ends the active assignment. A retry returns the recorded disposition. The actor receives ordinary call or hold reports on their own clocks. §20.5's activity journal records only work that takes place.
+- Keep the reservation in the snapshot. The kernel queues each `ReportForDuty` with the originating call's action ID. At report, the event must match the current unused claim for that employee and action, and actual eligibility must still hold. A superseded delivery or duplicate makes no journal write and releases no claim. Cancellation or supersession releases only that call's unused claims. Once duty starts, actual release ends the active assignment. A retry returns the recorded disposition. The actor receives ordinary call or hold reports on their own clocks. In BD-0115, restore with the old and replacement reports for the same employee, job and tick still queued. Only the replacement can open duty, exactly once.
@@ -8981,1 +8981,1 @@
-pub enum DutyEvent { CallDelivered { action: ActionId }, ReportForDuty { employee: EmployeeRef },
+pub enum DutyEvent { CallDelivered { action: ActionId }, ReportForDuty { employee: EmployeeRef, action: ActionId },
```

## 4. Supply the tonnage rating the M1 checker consumes

**Analysis.** The WP-16 → WP-18 dependency is already present. The artifact it refers to still exports travel time, energy and timing bounds only. A running-time row for a representative train class cannot supply the maximum gross mass for the assigned consist. The decision-class table also still assigns tonnage rating exclusively to T2b. BD-0096 therefore has no defined input for its M1 hard feasibility check. Using a successful run-time lookup as the check would let a previously compiled class row admit a heavier or weaker consist.

Have BD-0085 emit a separate rating row in the same frozen table. At M1 its support is the declared Shortline-1 configurations. The existing constant-grade case provides a cheap discriminator. At the illustrative minimum of 11 m/s, its two powered locomotives supply approximately 363.6 kN against 360.9 kN of resistance. Isolating one locomotive while retaining the same gross train mass reduces power-limited effort at that speed to about 181.8 kN. These values follow from the §14.4 synthetic card and do not introduce an operating standard.

```diff
--- a/planning/rounds/PLAN_round5.md
+++ b/planning/rounds/PLAN_round5.md
@@ -5990,3 +5990,8 @@
 pub struct RunTimeTable { pub quantum_ms: u32 /* 1,000 */, pub rows: Vec<(TableKey, RunTimeRow)>,
                           pub bounds: Vec<(TableKey, BoundUse, EnforcedTimingBound)>,   // sparse, sorted by (key, use)
+                          pub tonnage: Vec<TonnageRatingRow>,  // included in the canonical table digest
                           pub producer: ProducerManifest, pub digest: Blake3 }
+pub struct TonnageRatingRow { pub traversal: TableKey, pub basis: Blake3,
+                              pub supported_gross_kg: Vec<u64>, pub max_admitted_gross_kg: Option<u64> }
+// basis pins the profile, physical makeup and powered units, loading family, control policy and service minimum.
+// The upper mass is rounded down if necessary. It applies only on the listed support.
@@ -5997,1 +6002,2 @@
 - **The key (B2 RA-1; amended by R1 review C item 8).** `(segment, train class, entry state, exit state)` plus a **canonical restriction profile** and the applicable **adhesion class**. Round 0 used a restriction index carrying slow orders from §18 as discrete speed caps, compiled on demand. The profile resolves overlapping caps over their actual coverage. Common profiles are precompiled and immutable rows are memoized. Any additional state used in an enforced limit is either keyed or conservatively bounded.
+- **M1 tonnage producer (DESIGN, BD-0085).** Compile the declared Shortline-1 makeup and load cases using T2a and the pinned traversal support. Admit a ceiling only over supported masses whose checked traversal meets the declared service minimum, including any required start on grade. BD-0096 checks the rating basis and the planned mass on each required traversal, and reports missing support as a finding. In the §14.4 constant-grade control, declare 11 m/s as the synthetic sustaining-speed requirement. Two powered locomotives with the 2,760 t gross consist pass, and the same consist with one locomotive isolated fails. A lookup that accepts either case solely because the travel-time row exists fails.
@@ -6187,1 +6193,2 @@
-| Train makeup, length, DP placement, tonnage rating | T2b oracle, then T1 | T2b |
+| M1 Shortline-1 synthetic tonnage feasibility | T2a rating on its declared support, then T1 | T2a-table |
+| Train makeup, length, DP placement, and refined tonnage rating outside the M1 support | T2b oracle, then T1 | T2b |
```

## 5. Preserve restriction identity and applicability at the kernel boundary

**Analysis.** Section Gang’s `SlowOrder` identifies the source order, exact coverage, movement selector and clearing condition. The kernel’s `UnitRestriction` keeps a unit bitset and a cap, and its change event names only a unit. Two overlapping orders can target one unit yet apply to different traffic, or one can clear while the other remains in force. The grant checker cannot reconstruct either decision from the declared projection, and the Timetable profile compiler cannot reconstruct partial-span coverage from the unit set.

Keep the covered span slices and selector on the projected row. Apply or clear by source revision, and use the same applicable restrictions for the grant check and table profile. This makes §15.13’s existing overlapping-restriction and single-clearance fixture exercise the information the real adapter receives.

```diff
--- a/planning/rounds/PLAN_round5.md
+++ b/planning/rounds/PLAN_round5.md
@@ -5405,2 +5405,3 @@
 pub enum NetEvent { GrantCommit { grant: GrantId }, UnitRelease { unit: UnitId, train: TrainKey },
-                    WindowOpen { window: u32 }, WindowClose { window: u32 }, RestrictionChange { unit: UnitId } }
+                    WindowOpen { window: u32 }, WindowClose { window: u32 },
+                    RestrictionApplied { row: u32 /* immutable UnitRestriction payload index */ },
+                    RestrictionCleared { source: SlowOrderId, revision: Blake3 } }
@@ -5529,1 +5531,3 @@
-pub struct UnitRestriction { pub units: BitSet<UnitId>, pub max_mm_s: u32, pub from: Tick, pub to: Option<Tick>, pub cause: RestrictionCause }
+pub struct UnitRestriction { pub source: SlowOrderId, pub revision: Blake3, pub network_version: TwinVersionRef,
+                             pub coverage: Vec<(UnitId, SpanRef)> /* intersected slices */, pub applies_to: MovementClassSet,
+                             pub max_mm_s: u32 /* zero prohibits passage */, pub from: Tick, pub to: Option<Tick>, pub cause: RestrictionCause }
@@ -8035,1 +8035,1 @@
-**DESIGN** Condition can yield a proposed restriction, and a verified rule predicate can require one in the simulated world. Train Sheet constructs the legal simulated grant set and applies the most restrictive applicable cap or no-passage outcome for each movement and interval. Timetable converts the restriction into running-time and headway inputs for Train Sheet. Ending one slow order leaves other restrictions in force. Require the corresponding clearing event where a repair, reinspection or explicit rule response is needed. Submit every effect through the §15 committed frontier with forward event ordering. (C-B2-01, C-B6-02.)
+**DESIGN** Condition can yield a proposed restriction, and a verified rule predicate can require one in the simulated world. Each `SlowOrder` revision projects its covered slices and movement selector into §15.6 under its ID and canonical digest. Train Sheet filters the active rows by the requested movement, traversed coverage and applicable interval before taking the minimum cap or refusing passage. Timetable uses those same filtered slices for the running-time and headway profile. A unit-wide cached cap is valid only for all-movement, whole-unit coverage. Require a matching clearing event for repair, reinspection or a rule response. Apply and clear at the forward §15 committed frontier, and clear only the named revision. In §15.13's overlapping-restriction fixture, give the two orders distinct selectors and partially overlapping coverage. Clearing one must leave the other effective on exactly its original scope, including after restore. (C-B2-01, C-B6-02.)
```

## 6. Calculate the §213.237 rate on designated track length

**Analysis.** §18.5’s reducer prose and 49 CFR §213.237(a) use the designated segment’s track length. `AnnualRateResult` instead offers `tested_miles_milli` as its only denominator field. An implementer using the record as written can turn an invalid search into a separate false annual rate miss. For an illustrative 25-mile Class 4 designation without either special service predicate, two included failures give 0.08 per track-mile. Dividing by 15 validly searched miles gives approximately 0.133 and wrongly triggers the notice path. The invalid ten miles still have their own search disposition. The federal threshold is also precise enough that a rounded `rate_milli` should serve reporting only. [49 CFR §213.237(a), (d), (g)–(h), official 2025 annual edition](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol4/xhtml/CFR-2025-title49-vol4-part213.html)

```diff
--- a/planning/rounds/PLAN_round5.md
+++ b/planning/rounds/PLAN_round5.md
@@ -7893,1 +7893,3 @@
-pub struct AnnualRateResult { pub window: ReportingWindowRef, pub failures: u32, pub tested_miles_milli: u64, pub rate_milli: u32 }
+pub struct AnnualRateResult { pub window: ReportingWindowRef, pub designation: InspectionDesignationRef, pub failures: u32,
+                              pub designated_track_mm: u64, pub tested_miles_milli: u64 /* coverage diagnostic */,
+                              pub rate_milli: u32 /* display only */ }
@@ -7917,1 +7919,2 @@
-4. **DESIGN** (amended by R2 review C item 7). Record every break occurrence with its as-of cause evidence. Count the paragraph (j)(3) subset: broken rails whose cause is one of the specified internal defects (compound fissure, transverse fissure, detail fracture or vertical split head), against the affected designation. Carry an unknown cause as unresolved, never silently in or out. For the paragraph (a) relay exclusion, join each failure to the subsequently relayed physical scope and its work evidence, and keep the reason for each exclusion. A local service-failure repair does not qualify as a relay. Reproduce the owner-defined reporting period, and preserve the designated track-mile denominator across a mapping edit. Apply the (d)(2) single-failure rule after classification and exclusions, before setting the period's result.
+4. **DESIGN** (amended by R2 review C item 7). Record every break occurrence with its as-of cause evidence. Count the paragraph (j)(3) subset: broken rails whose cause is one of the specified internal defects (compound fissure, transverse fissure, detail fracture or vertical split head), against the affected designation. Carry an unknown cause as unresolved, never silently in or out. For the paragraph (a) relay exclusion, join each failure to the subsequently relayed physical scope and its work evidence, and keep the reason for each exclusion. A local service-failure repair does not qualify as a relay. Use the pinned designation's exact track length for the owner-defined reporting period and preserve it across a mapping edit. Compare the count and the exact denominator against the rule's rational threshold before display rounding. Zero or unsupported denominator yields insufficient evidence. Apply the (d)(2) single-failure rule after classification and exclusions, before setting the period's result.
+   - **PO-MOW-1 control (BD-0231).** On a 25-mile Class 4 designation with the 0.10 target, two countable failures give 0.08 even when only 15 miles were validly searched. Keep the independent invalid-search response for the other ten miles. A tested-mile denominator or a denominator that changes under an administrative split fails.
```

## 7. Carry realized crew contact into the independent HOS verifier

**Analysis.** Round 5 separates protected-rest contact from report eligibility. The input to `HosMachine` still contains opening, closing and due events only. A lawful employee-initiated callback and a disruptive carrier-originated contact can produce identical `ActivityRecord` intervals. The verifier would either give both cases the same result, or rely on rest intervals already interpreted by the guard, defeating PO-CREW-8. §20.5 item 6 asks for the factual contact record but provides no event or prefix field for it.

Add a keyed point fact to the existing activity journal and its delivery projection. It carries the initiator and context from which the verifier can independently classify the contact. Use BD-0094’s existing callback and disruption controls with identical interval records.

```diff
--- a/planning/rounds/PLAN_round5.md
+++ b/planning/rounds/PLAN_round5.md
@@ -8951,1 +8951,2 @@
-pub struct DeliveredTimekeeping { pub recipient: PrincipalId, pub as_of: Tick, pub reported: Vec<ActivityRecord> } // the recipient's cut (§27.8), never truth
+pub struct DeliveredTimekeeping { pub recipient: PrincipalId, pub as_of: Tick, pub reported: Vec<ActivityRecord>,
+                                  pub contacts: Vec<CrewContact> } // only contacts delivered to this recipient (§27.8)
@@ -8996,6 +8997,13 @@
 pub enum ActivityEvent { Opened { facts: ActivityRecord, key: EventKey }, Closed { to: Tick, key: EventKey },
+                         Contacted(CrewContact),
                          Due { clause: ClauseId, key: EventKey } }
+pub struct CrewContact { pub employee: EmployeeRef, pub carrier: RailroadId, pub at: EventKey,
+                         pub initiator: ContactInitiator, pub channel: u16, pub purpose: u16,
+                         pub related_contact: Option<EventKey>, pub evidence: Option<EvidenceRef> }
+pub enum ContactInitiator { Employee, Carrier }
+// The kernel commits realized contacts as journal point facts. Channel and purpose codes are pinned rule data.
+// Verification folds them in EventKey order with the interval transitions. A contact does not create a duty interval.
 // It reads the factual prefix, including the open activity through the evaluation key, and classifies it itself
 // (R2 review C item 2). Was (round 1): `verify(log: &DutyLog, …)` on the guard's projection; why that failed: §20.1.
 pub struct ActivityJournalView<'a> { pub employee: EmployeeRef, pub closed: &'a [ActivityRecord],
+                                     pub contacts: &'a [CrewContact],
                                      pub open: Option<OpenActivity>, pub through: EventKey /* evaluation cut */ }
```

## 8. Require a growth-life result for the growth-life gate

**Analysis.** BD-0178 now correctly tests the Schotsman published-fit reproduction and an analytic Paris integral. Its acceptance still calls that evidence T-ASSET-4 for GATE-ASSET-5. The existing test compares rates on coupon support and checks a closed-form plate case. T-ASSET-4 in B6 §8 asks for a detectable-to-critical life in MGT under a specified rail loading history. A wrong cycles-to-MGT mapping can pass both of BD-0178’s stated numerical tests and then move an inspection interval.

A concrete published reproduction candidate exists. ORD-88/13 Table 29 gives 52.0 MGT for the nominal contact position under its model inputs. The report explains that its model was calibrated using a field point. Register that baseline as **reproduction** evidence, subject to reconstructing the inputs and rights clearance. Keep the coupon passport and the operational fallback. This adds the missing observable to the existing WP-45 work and keeps the ±30% threshold. [FRA/Volpe ORD-88/13, Table 29 and §6.1](https://rosap.ntl.bts.gov/view/dot/8796/dot_8796_DS1.pdf)

```diff
--- a/planning/rounds/PLAN_round5.md
+++ b/planning/rounds/PLAN_round5.md
@@ -8158,1 +8158,1 @@
-| GATE-ASSET-5 (was B6 GATE-INTERVAL) | **TARGET** Match the eligible T-ASSET-4 (was B6 T-004) published growth-life cases within ±30% before using physics growth life in the rail integrity kernel. Label same-model reproduction and independent comparison separately. Use literature-range priors until admitted. |
+| GATE-ASSET-5 (was B6 GATE-INTERVAL) | **TARGET** Before using physics growth life in the rail integrity kernel, require a nonempty frozen roster of eligible T-ASSET-4 published detectable-to-critical life cases on the proposed support (§19.8). Each scored life must be within ±30% of its matched published life in MGT. Record same-model reproduction and independent comparisons on their own evidence basis. An empty roster, a missing eligible case or an out-of-tolerance life leaves the link unadmitted. Use literature-range priors until admitted. |
@@ -8510,1 +8510,2 @@
-**DESIGN** Use T-ASSET-3 (was B6 T-003) for sign and rank (GATE-ASSET-3), T-ASSET-4 for scoped crack-growth life (GATE-ASSET-5, numeric part in GATE-MAT-3), and T-ASSET-5 for supported CWR comparison (GATE-ASSET-4); BD-0241 files the first and last from BD-0299's runs (WP-53; r5, CO4-I6-1). Label a model with the report's fitted inputs running against its own outputs as reproduced. An independent check must have distinct evidence for the intended output, with compatible applicability and rights. If support is inadequate, preserve the reproduction and narrow the claim.
+**DESIGN** Use T-ASSET-3 (was B6 T-003) for sign and rank (GATE-ASSET-3), T-ASSET-4 for scoped crack-growth life (GATE-ASSET-5, numeric part in GATE-MAT-3), and T-ASSET-5 for supported CWR comparison (GATE-ASSET-4). BD-0241 files the first and last from BD-0299's WP-53 runs. An independent check needs distinct evidence for the intended output, with compatible applicability and rights. If support is inadequate, preserve the reproduction and narrow the claim.
+**DESIGN (T-ASSET-4 life receipt, BD-0178).** Before scoring, register each source case with its detectable and critical crack endpoints, geometry, material and load history, cycles-to-MGT conversion, reference life, support and rights receipt. The first reproduction candidate is the nominal-contact 52.0 MGT result in ORD-88/13 Table 29, subject to reconstructing the stated inputs. Compare predicted and reference MGT under the same case and label a run on the report's fitted inputs as reproduction. The §19.6 coupon-rate receipt and closed-form Paris check remain separate numeric checks. A mutant that changes only the load-cycle-to-MGT mapping enough to exceed ±30% fails the life check even when both coupon checks pass.
@@ -8585,1 +8586,1 @@
-| GATE-MAT-3 (rescoped r5, CO4-I6-1) | **DESIGN** The numeric checks that BD-0181 files at M2: T-ASSET-4's numeric and scope checks, which feed `GATE-ASSET-5`; B6's manufactured check targets of 1% for the appropriate Hertz and handbook rainflow examples, with mathematical and evidence claims distinguished; and the closed-form Paris check against its own target (§19.6 step 3). The sign-and-rank and CWR comparisons are filed with `GATE-ASSET-3` and `GATE-ASSET-4` by BD-0241 (WP-53). Fail: ASSET gates cannot pass. (Held register text adopted r4, CO3-11. Was (r4): the row named all three T-ASSET comparison tests as feeding `GATE-ASSET-3…5`, two of which no bead in BD-0181's closure runs.) |
+| GATE-MAT-3 (rescoped r5, CO4-I6-1) | **DESIGN** BD-0181 files the M2 numerical dispositions for the T-ASSET-4 life receipt, B6's 1% Hertz and handbook rainflow controls, and §19.6's closed-form Paris target. The growth-life scope passes only on the life receipt required by GATE-ASSET-5. File an unsupported or failed growth-life scope explicitly and retain empirical priors there. The sign-and-rank and CWR comparisons are filed separately with GATE-ASSET-3 and GATE-ASSET-4 by BD-0241 (WP-53). |
```