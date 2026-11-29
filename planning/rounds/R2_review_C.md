# Review round 2, slice C: §15 Train Sheet, §16 Trip Plan, §17 Hump, §18 Section Gang, §19 Rail Mill, §20 Extra Board

| # | Title | Kind | Impact | `PLAN_round1.md` lines affected |
|---:|---|---|---|---|
| 1 | Make the pure crate graph buildable | architecture | high | 3927, 3967–3977, 4101–4102, 4974–4979, 5052–5072, 5154–5162 |
| 2 | Check the actual crew record independently of the movement guard | correctness | high | 4355, 6649–6654, 6663–6664, 6780, 6787 |
| 3 | Check operating plans as executable resource schedules | architecture | high | 4976–4981, 5113–5117, 5124–5127 |
| 4 | Commit yard batches at the moments their cars become usable | correctness | high | 5378–5382, 5543 |
| 5 | Bind brake-test evidence to the departing consist | feature | high | 5372, 5384–5385 |
| 6 | Implement EP 787 from reportable events and preserve physical car state | domain | high | 5140, 5153, 5163, 5199–5201, 5331, 5426, 5458, 5469–5473, 5563 |
| 7 | Correct the US rail-inspection reducer and model continuous-test follow-up | domain | high | 5901–5906, 5913–5917 |
| 8 | Give Canadian and Mexican track inspection distinct rule paths | domain | high | 5917, 6101 |
| 9 | Implement Canadian crew clocks and accommodation explicitly | domain | high | 6605–6609, 6679–6682 |
| 10 | Encode timetable dependencies by period lag | correctness | high | 4537–4551, 4796 |
| 11 | Prove D0 on committed state and outcomes as well as event order | test | high | 4076, 4108–4109, 4458–4469 |
| 12 | Make conservative timing bounds enforceable by type and reference event | correctness | high | 4499–4503, 4512 |
| 13 | Require whole-cell evidence for hard decisions using physics tables | test | high | 6270–6275, 6304 |
| 14 | Advance the R335V pack with a verified specimen-level acquisition path | feature | medium | 6337–6339, 6478 |

The line numbers and diff context refer to the 15,786-line round-one assembly. D5 owns §§15–17 and §20, and D6 owns §§18–19. The hunks are proposed edits to those drafts, with cross-section synchronization called out where needed. No binding decision is reversed. Revision 1 applies ID-52 to text that still awaits the ruling. Revisions 7 and 8 correct or extend the rule specifications under B8’s existing inspection design.

## 1. Make the pure crate graph buildable

**Analysis.** ID-52 already settled the solver package split, but §15 describes it as proposed and §16 still offers the feature-gated layout as a live option. The remaining architectural defect goes deeper than solver dependencies. `DrawKey` lives in `frr-core::rng` and contains an `EntityKey` declared under `frr-kernel::queue`. Section Gang stores the committed `EventKey` even though the kernel depends on Section Gang’s leaves. The lifecycle sketch in §16 embeds `frr_yard::Stage`, which in turn uses the wait vocabulary declared in the same §16 sketch. An implementer following these ownership cues can create reverse edges or duplicate nominal types to get the workspace to compile.

**Rationale.** Put the shared value types at the graph root and leave each subsystem in charge of its behavior. Train Sheet still owns entity minting and event order under ID-47. Hump still owns terminal stages. The kernel owns the runtime car lifecycle. Trip Plan owns the itinerary and checker. An import-only composition through BD-0095 is enough to expose a reverse edge before implementation of the solvers or yard algorithms.

```diff
diff --git a/planning/rounds/PLAN_round1.md b/planning/rounds/PLAN_round1.md
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -3927 +3927 @@
-| `frr-kernel`, `frr-dispatch`, `frr-cars`, `frr-power` | `frr-kernel` (modules `queue`, `frontier`, `authority`, `legal`, `entity`, `baseline`) | Integer baselines `FifoPriority` and `LookaheadMeet` stay in the kernel. `RollingMip` uses floats and fsci-opt, so it lives with the solvers: `frr-plan-solve::dispatch` under the proposed crate split (§16.4), or `frr-plan::dispatch` behind the `solve` feature until the operator rules on it. |
+| `frr-kernel`, `frr-dispatch`, `frr-cars`, `frr-power` | `frr-kernel` (modules `queue`, `frontier`, `authority`, `legal`, `entity`, `baseline`) | Integer baselines `FifoPriority` and `LookaheadMeet` stay in the kernel. `RollingMip` lives in `frr-plan-solve::dispatch` under ID-52 (§16.4). |
@@ -3967 +3967 @@
-// frr-kernel::queue
+// frr-core shared identity and ordering types. Train Sheet owns their semantics and mints the keys (ID-47).
@@ -3971 +3971 @@
-pub struct ArenaHandle { index: u32, generation: u16 }   // storage only; never in keys or draws (C-B2-03)
+// ArenaHandle remains private storage in frr-kernel and never enters keys or draws (C-B2-03).
@@ -4101,2 +4101,3 @@
-- **DESIGN (dependency closure; PO-KERN-2).** The gate is checked on the **transitive package closure** rooted at `frr-kernel`, under every shipped application feature selection, including a combined gym-and-solver build. The kernel depends only on solver-free schema and checker code (§16.4). The proposed package split that makes this structural is in §16.4.
+- **DESIGN (dependency closure; PO-KERN-2, ID-52).** Check the transitive package closure rooted at `frr-kernel` under every shipped feature selection, including the combined gym-and-solver build. The kernel imports the solver-free `frr-plan` schema and checker. The package split is specified in §16.4.
 - **DESIGN (replay without a cycle; D10b §44.5, BD-0095).** `frr-plan::schema` defines a `ReplayOracle` trait. `frr-kernel` implements it, and the caller (`frr-macro`, `frr-gym` or `frr-agent-ref`) injects it into the decomposition code. No Cargo edge runs from the planning crates to `frr-kernel`.
+- **DESIGN (schema compilation witness).** Compile an import-only composition for the shared event and entity IDs, the operating-plan input, yard handlers, crew journal, maintenance reducer and injected replay implementation. Resolve shared nominal IDs at their permitted owners in §35.2. Keep `WorldIdentity` references at the shared schema boundary and world construction in Train Sheet. A planted leaf-to-kernel import and a second definition of `EventKey` must fail the topology and interface witnesses, respectively.
@@ -5052,5 +5053,4 @@
-- **ID-31 layout (binding today).** `frr-plan` has three modules with a one-way dependency: `schema` and `check` (integer-only, no external deps), then `solve` behind a feature.
+- **DESIGN (ID-31 as amended by ID-52).** `frr-plan` owns `schema`, the solver-free integer checker and `ReplayOracle`. `frr-plan-solve` imports `frr-plan` and owns the engines, `dispatch` (`RollingMip`) and `decomp`.
 - **Why a feature is not enough (FACT, Cargo feature unification; R1 review C item 6).** Cargo builds one copy of `frr-plan` per binary with the union of the features every dependent asks for. A gym or agent binary that links both `frr-kernel` and the solvers therefore compiles `frr-plan` with `solve` on, and `fsci-opt` and `rand` (fsci-opt `Cargo.toml:19`) enter the kernel's transitive package closure. PO-KERN-2's dependency-closure check (§15.5) fails in exactly the binaries that matter.
-- **DESIGN (proposed, pending the operator's ruling on spine §8 and ID-31).** Split the package. `frr-plan` becomes the solver-free crate: `schema`, the integer checker and the `ReplayOracle` trait, with no solver feature, no optional solver dependency and no kernel dependency. A downstream crate `frr-plan-solve` imports it and owns the float engines, the `dispatch` solver (`RollingMip`) and `decomp`. The application (`frr-macro`, `frr-gym` or `frr-agent-ref`) supplies the §44.5 replay implementation. The algorithms and user-facing commands are unchanged. §§34-35, §44.5 and BD-0095 would carry the package-level check.
-- **If the operator keeps the module split,** PO-KERN-2 must be restated as a source-level rule (no `use` of solver modules from kernel code), and the plan must say that combined binaries link solver code into the kernel's closure.
+- **DESIGN (application composition).** The trusted caller supplies the §44.5 replay implementation. The package has no optional solver edge. Retain the algorithms and command contracts described below and enforce the package-level check in §§34–35, §44.5 and BD-0095.
 - **The package boundary is checked, not assumed.** The dependency-closure gate (PO-KERN-2) runs under every shipped application feature selection, including a combined gym-and-solver build.
@@ -5072 +5072 @@
-**What is built in-repo (DESIGN; R4:256 gap).** `frr-plan::decomp` provides:
+**What is built in-repo (DESIGN; R4:256 gap).** `frr-plan-solve::decomp` provides:
@@ -5154 +5154 @@
-    ReleasedLoaded { since: Tick }, InTerminal { yard: YardId, stage: frr_yard::Stage }, OnTrain { train: EntityKey },
+    ReleasedLoaded { since: Tick }, InTerminal { yard: YardId, stage: frr_yard::Stage }, OnTrain { train: EntityKey }, // CarPhase is kernel runtime state.
@@ -5160,2 +5160,3 @@
                            pub leg: Option<u8> }
+// frr-core shared wait vocabulary. Hump owns Stage, and Trip Plan imports only the shared reporting types it consumes.
 pub enum WaitCause { AwaitingClassification, AwaitingBlock { connection: ConnId, missed: bool }, AwaitingCrew,
```

Synchronize the two engine-table cells at 5065–5066 and the crew pairing reference at 6724 to `frr-plan-solve::decomp`. Register the shared value types in §35.2’s foundation row. Keep the storage handles and arena implementation private to the kernel.

## 2. Check the actual crew record independently of the movement guard

**Analysis.** Round one introduced a per-employee activity journal and allowed a late disruption to defeat a previously valid stopping envelope. The proof still asks for two incompatible outcomes. Section 15.9 requires the resulting violation to be recorded, then says PO-CREW-1 requires every kernel-produced log to pass. Section 20.5 labels any guard/verifier disagreement an integrity fault, although the guard checks a proposed envelope and the verifier checks realized events. Both also receive a projected `DutyLog`. Sharing that projection can hide the exact error the independent verifier should detect. If actual securement is classified as limbo upstream, two separately written reducers can agree on the wrong result.

**Rationale.** Verify classification from the common factual journal, and compare answers only on equivalent inputs. The permanent test needs three distinguishable outcomes: a compliant run, a correctly reported violation after a declared late disruption, and an admission defect when the disqualifying facts were available before the grant. This prevents a bad run from being discarded as an integrity failure simply because it hurts the policy’s score. Section 26 and §27 already own the truth stop and its actor-visible release.

```diff
diff --git a/planning/rounds/PLAN_round1.md b/planning/rounds/PLAN_round1.md
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -4355 +4355 @@
-4. **Hands the log to an independent verifier.** `frr-crew::hos::verify` runs online at every `Crew` phase and offline in the harness. PO-KERN-18 requires the guard never to let a train move past the deadline. PO-CREW-1 requires that the verifier never finds a violation in any kernel-produced log.
+4. **Hands the factual journal to an independent verifier.** `frr-crew::hos::verify` classifies and checks actual activities online and in the harness (§20.5). PO-KERN-18 covers admissible envelopes and the response to a defeated envelope. PO-CREW-1 covers the verifier's ability to distinguish compliant operation from a realized violation, which goes through the truth stop and actor closure in §§26–27.
@@ -6654 +6654 @@
-pub mod verify { pub fn verify(log: &DutyLog, r: &HosRegime, ex: &[HosException], v: &Variants) -> VerifyReport; } // backward-looking; independent
+pub mod verify { pub fn verify(journal: ActivityJournalView<'_>, r: &HosRegime, ex: &[HosException], v: &Variants) -> VerifyReport; } // factual prefix, including open activity through the evaluation key
@@ -6663,2 +6663,4 @@
-   - It is written separately from `plan`, sharing only the schema (PO-CREW-8).
-   - A disagreement between guard and verifier is a kernel integrity fault (RC-524, 5xx integrity), never a silent pass.
+   - The verifier independently classifies the factual journal under the pinned rule rows, including activity purpose, location, release, evidence and the evaluation cut. It does not import the guard's classifier, cached projection or counters (PO-CREW-8).
+   - RC-524 is for inconsistent results on the same factual prefix and rule basis or an admitted request that a same-input witness proves was already infeasible. An exogenous change after a valid admission can defeat the envelope. Record that change and the realized legal outcome, including any violation, through §§26–28.
+   - In T-KERN-14, vary the placement of a disruption relative to the grant. Before the grant, an infeasible envelope is refused. After a valid grant, a declared response may produce a scored violation. A mutation that feeds both paths a journal projection misclassifying securement as limbo must fail.
+   - Compare against a full factual-journal replay and independently authored expected clause outcomes. Keep the verifier's interval inputs and findings sealed.
@@ -6780 +6782 @@
-| PO-CREW-1 (was B2 PO-CREW-01, amended C-B2-02) | Every kernel-produced duty log (each regime's projection of the activity journal, §20.5) passes `verify` under its regime and declared variants: no on-duty period beyond the limit plus any active qualifying extension; no start without required rest including excess rest; days rule and monthly caps respected. The B7 continuation fixture is prevented by the guard and flagged by `verify` when the guard is disabled. | T-KERN-14; 10⁶ random rosters and disrupted runs; mutation build |
+| PO-CREW-1 (was B2 PO-CREW-01, amended C-B2-02) | Verify actual operating, final-release, rest, consecutive-day and monthly intervals under the pinned clauses and declared variants. Feasible control logs pass. Every planted or realized violation has the correct employee, clause, first violating cut and disposition. The B7 continuation is prevented in the normal build and flagged when the guard is disabled. | T-KERN-14; 10⁶ random rosters and disrupted runs; known-answer controls and planted defects |
@@ -6787 +6789 @@
-| PO-CREW-8 | `verify` shares no code with `plan` or the kernel guard except the schema; they agree on 10⁶ random logs and disagree only on planted defects | Dependency gate; differential test |
+| PO-CREW-8 | `verify` shares the factual schema and pinned rule data with `plan`, and independently classifies activities and checks obligations. Where predictions and outcomes are compared, match their factual inputs and cuts. | Dependency gate; independent clause fixtures and full-journal differential test; shared misclassification mutation |
```

Align BD-0094’s agreement criterion with the same-prefix comparison and §28’s outcome handling.

## 3. Check operating plans as executable resource schedules

**Analysis.** A service can independently pass the checks for power, crew, a departure track and a connection while consuming the same locomotive or crew as another overlapping service. A quiet month can hide this defect until a plan cutover: a new plan alone is feasible, an unfinished incumbent run alone is feasible, and their union is infeasible. Section 30.4 already calls for a checked cross-desk cutover. The missing part in §16 is the concrete representation the checker sweeps. A second implementation trap is `OperatingPlan` embedding a certificate that refers back to the plan digest. Section 16.7 describes a canonical body, but §16.4 gives that body no separate type.

**Rationale.** Compile templates into dated run occurrences and check occupancy in one resource schedule, with the old commitments still in force represented explicitly. This gives an agent actionable output such as a particular engine, the two conflicting runs, and the first overlap. Use a sparse endpoint sweep on touched resources. Retain aggregate planning for horizons where individual assignments are not claimed. This is the railroad equivalent of the mining certificate’s separation between the proposed schedule and the evidence attached to it. [FrankenMining plan §15.2](/Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:2240)

```diff
diff --git a/planning/rounds/PLAN_round1.md b/planning/rounds/PLAN_round1.md
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -4976,6 +4976,9 @@
-pub struct OperatingPlan {
+pub struct OperatingPlan { pub body: OperatingPlanBody, pub certificate: PlanCertificate }
+pub struct OperatingPlanBody {
     pub id: PlanId, pub version: u32, pub valid: (Tick, Tick), pub world: WorldIdentity,
+    pub expected_incumbent: PlanVersionRef, pub activation: ActivationPolicy,
     pub services: Vec<TrainService>, pub blocking: BlockingPlan, pub standards: Vec<ConnectionStandard>,
     pub locals: Vec<LocalService>, pub power: PowerPlan, pub crew: Option<frr_crew::CrewPlanRef>,   // §20
-    pub empty: EmptyDistributionPolicy, pub certificate: PlanCertificate,
+    pub empty: EmptyDistributionPolicy,
 }
+// PlanDigest hashes the canonical body. The package encoder binds the certificate by digest afterward.
@@ -5113 +5116,5 @@
 | Conservation | Each car has at most one active trip plan; flows balance at every time-expanded node | — |
+
+**DESIGN (dated execution witness).** In the checked horizon, expand service templates into stable run occurrences with issued plan, service, operating date and occurrence identity. Bind the calendar revision and the ambiguity rule for local times. A trip leg names a concrete carrying occurrence and its cutoff. A contingent run names its release condition and available fallback, with the contingency carried into the receipt.
+
+**DESIGN.** Compile each executable occurrence into dated half-open resource claims covering crew, locomotive, track, switching lead, test and other required resources, including positioning, turnaround and an open commitment carried in at the horizon boundary. Independently sweep starts and releases against capacity and check compatibility. For each conflict return the resource, intersecting interval and contributing occurrence IDs. An aggregate capacity certificate names the horizon and resources it covers. A claim of executable assignment requires dated witnesses.
@@ -5127 +5134,3 @@
    - Cars released after adoption get trip plans under the new plan version. Dispatched service runs, reservations and in-flight legs stay pinned to their issued versions. They change only at a declared migration boundary (keep, or re-plan at the next yard), with a recorded disposition for each affected commitment. A migration preserves the original service promise and the attempt history (§16.4, §16.8).
+   - The §30.4 cutover checker sweeps the union of surviving commitments and proposed occurrences. Bind this union and its capacity inputs to the check receipt. At activation, recheck against the current affected leases before switching versions. A realized release feeds the ordinary resource event path.
+   - **PO-PLAN-1/8 fixture.** An old plan's last local holds the only eligible engine and crew beyond the new plan's first scheduled departure. Each plan alone passes. The union fails with both occurrence IDs. A revision that delays the departure until resource release and the applicable turnaround passes. Include an occurrence crossing a service-day boundary and an open reservation at the activation cut.
```

## 4. Commit yard batches at the moments their cars become usable

**Analysis.** One `SortStart` and one `SortDone` are economical, but a single completion event cannot make cars available on different sides of a departure cutoff. If a car sorts at 09:55, its cutoff is 10:00, and the last car in the cut sorts at 10:05, stamping every car at 10:05 fabricates a miss. Backdating the first car’s trace row looks better in the KPI while leaving the simulated resource unavailable at 10:00. This can reverse a choice between retiming a departure, adding sort capacity and protecting a connection. The existing TA-4 queue test can pass all three implementations.

**Rationale.** Batch across intervals where nobody can act on an intermediate result. Materialize a kernel event where a completed subcut becomes eligible to affect a cutoff, resource release, interruption or other committed outcome. Give the fast path an independent small per-car reference, with named denominator and output equivalence in T-KERN-1b. Round one’s reserve-before-grant change governs acquisition. This change governs when the reserved movement actually changes the world.

```diff
diff --git a/planning/rounds/PLAN_round1.md b/planning/rounds/PLAN_round1.md
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -5378,5 +5378,7 @@
 **Event granularity (DESIGN).**
-- Events are per train, cut or job. They are never per car. Humping a 100-car train is one `SortStart` and one `SortDone`; the handler computes the per-car push sequence and track assignments internally.
-- Each car still gets an exact `CarTransition` record (§16.8). That record is a trace row, not an event.
-- This keeps yard events inside A-KERN-1's budget. Per-car events would multiply terminal events by about the average cut size.
-- HYPOTHESIS: per-cut timing loses no decision-relevant detail at the T1 tier. The check is TA-4, and TA-1D-style decision tests on yard plans.
+- Events are normally per train, cut or job. Compile the push or switching sequence into coalescible subcuts. Commit a subcut at the first modeled point when its completion can change track availability, outbound eligibility, labor, a scheduled interruption, an applied restriction or another committed outcome. Only committed cars can be pulled or reassigned.
+- `CarTransition` records carry the committing key and exact modeled times (§16.8). Planned offsets inside a batch are diagnostics until a corresponding state change commits. A stale completion after interruption checks the job revision, preserves completed work and releases only claims still owned by that job.
+- Keep a single `SortStart`/`SortDone` fast path when intermediate completion is immaterial. Finer events are admitted on the affected operation when the equivalence witness fails. Meter total work per car and per simulated day in T-KERN-1b.
+- **HYPOTHESIS.** This batching preserves decisions on the admitted yard class. Compare with an independently stepped per-car fixture under TA-1D-style tests and keep TA-4 for the queue law.
+- **PO-YARD-2 fixture extension.** Two cars in one cut become separately eligible on opposite sides of a booked cutoff. The first connects where pull resources are available. The second misses. Insert a lead outage between them, then restore mid-cut and compare availability, held occupancy, connection history and paid work. Both an all-at-cut-end mutation and a backdated-trace-only mutation must fail.
```

Apply the witness to the same batch transition contract used by local spot and pull jobs. A single `Spot` or `Pull` can represent a one-car job.

## 5. Bind brake-test evidence to the departing consist

**Analysis.** `AirTestDone { outbound }` tells the kernel that a job completed at some point. It cannot determine whether the evidence still covers the train after a block swap, changes in motive power, time off air, or an interchange. These situations change test or documentation obligations and can make inspection labor or yard time the binding resource. The US and Mexican instruments distinguish initial, intermediate and continuity tests. The Canadian instrument distinguishes No. 1, No. 1A and continuity tests, and §12.9 expressly conditions certain interchange or entry treatment on records accessible to the locomotive engineer. Neither the test name nor a successful timer can establish eligibility to use a previous record. [US Class I test](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-232/subpart-C/section-232.205) · [US Class II test](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-232/subpart-C/section-232.209) · [US Class III test](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-232/subpart-C/section-232.211) · [Transport Canada brake-test requirements](https://tc.canada.ca/en/rail-transportation/rules/2022-2023/railway-freight-passenger-train-brake-inspection-safety-rules/part-ii-brake-test-requirements-0) · [Mexico NOM-005-ARTF-2023 §§2.5–2.8](https://sidof.segob.gob.mx/notas/docFuente/5711432)

**Rationale.** A compact state machine is enough to make the test affect departure, bad-order handling and yard staffing. Timetable can continue to own braking physics. The kernel checks simulated readiness against the actual consist revision. A failed test creates rework or a set-out through Hump and Section Gang, preserving the remaining valid evidence where the pinned rule allows it. This also makes §28’s existing brake-test requirement auditable.

```diff
diff --git a/planning/rounds/PLAN_round1.md b/planning/rounds/PLAN_round1.md
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -5372 +5372,2 @@
-    AirTestDone { outbound: ServiceRun }, TrainReady { outbound: ServiceRun },
+    AirTestDone { outbound: ServiceRun, tested: ConsistRevision, result: BrakeTestReceiptRef },
+    TrainReady { outbound: ServiceRun, checked: ConsistRevision, release: BrakeReadinessRef },
@@ -5384,2 +5385,7 @@
 **Phase placement (DESIGN).**
 - Yard work runs at phase 5, after `Grant` (4) and before `Crew` (6) in the same tick.
+- **Brake readiness (DESIGN).** Hump schedules inspection resources and records test kind, performed scope, result, qualified role, location, event key and evidence. Train Sheet owns consist revisions, brake-pipe connection and off-air history. Rule Book resolves the requirements and any permissible carryover at the simulated departure. A readiness receipt references the current consist, the applicable obligations and the discharged portions of each. Recompute after a relevant change and recheck at movement entry.
+- **DESIGN.** Delay for an eligible test, re-test, handle a failed car through the §18 recovery path, or apply a separately admitted exception when the pinned rule permits it. Keep tested blocks, subsequent hookups and transfers as distinct evidence. An unknown rule branch produces a support gap. The M1 synthetic profile exercises the same state machine and uses declared synthetic durations.
+- **FACT (initial rule sources).** US 49 CFR §§232.205, .209 and .211, Canadian Brake Inspection and Safety Rules Part II §§11–15, and Mexico's NOM-005-ARTF-2023 §§2.5–2.8 provide jurisdiction-specific test branches. Canada's §12.9 specifies conditional acceptance of certain documented earlier tests at interchange or entering Canada. Register these branches and their applicable exceptions through §26.
+- **DESIGN (fixture).** Complete a test, then change the consist before departure. An intact eligible block with admissible history can satisfy the applicable inherited part. Reorder the block or remove its supporting evidence and require the correct new test. A stale completion or generic `AirTestDone` boolean must fail. Add Canada entry cases with and without accessible records and a separately pinned Mexican intermediate-test case.
+- **DESIGN (receipts).** Feed the existing §28 brake-test requirement from the simulated readiness record and actual departure witness. Report missing work and predicted wait to a desk on its declared delivery clock.
```

## 6. Implement EP 787 from reportable events and preserve physical car state

**Analysis.** Two gaps survived the round-one separation of original promise, placement and custody. First, `ConstructivelyPlaced` is still a mutually exclusive `CarPhase`. The same car can have an active constructive-placement notice and physically occupy a named yard track awaiting a local. The enum and the lifecycle diagram leave ambiguous which state the capacity and dwell reducers should read. Second, the codified EP 787 text resolves OPEN-YARD-3 more precisely than the preamble alone. For an interline shipment, an offer at the designated interchange is the delivering carrier’s delivery event for this measure. The receiving carrier’s OETA starts from reported, confirmed physical interchange delivery with the necessary documents. The OETA denominator is eligible shipments moved in manifest service during the reporting week. ISP includes carrier-cancelled planned spots and pulls and has separate rules for timely orders on constructively placed cars and qualifying spot-on-arrival cars ready by cutoff. [Final 49 CFR §§1251.1–1251.2 text](https://www.federalregister.gov/documents/2026/05/08/2026-09189/updating-class-i-rail-carrier-reporting-requirements#p-453)

**Rationale.** Keep one physical car state and independent facts for notices, carrier service promises, offers, physical handoffs and custody. This lets an agent see exactly which eligible event drove the metric and lets the accounting reducer apply its own trigger. A proper weekly cohort also catches a policy that improves a reported percentage by deferring late cars beyond the measurement cut.

```diff
diff --git a/planning/rounds/PLAN_round1.md b/planning/rounds/PLAN_round1.md
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -5140 +5140 @@
-order ─► empty assigned ─► empty in transit ─► placed (actual | constructive) ─► loading ─► released loaded
+order ─► empty assigned ─► empty in transit ─► physically spotted ────────────► loading ─► released loaded
@@ -5153 +5153 @@
-    ConstructivelyPlaced { customer: CustomerId, since: Tick }, Placed { customer: CustomerId, since: Tick }, Loading,
+    Placed { customer: CustomerId, since: Tick }, Loading,
@@ -5163 +5163,3 @@
 ```
+
+**DESIGN.** A constructive placement is a `PlacementNotice` in the service event history, with car, customer, attempt, physical location, cause, time and evidence. It can coexist with any eligible physical waiting state. Bad order also retains physical location and the service commitment. Only physical transitions change occupancy. Scope carrier promises to shipment and responsible carrier leg. Keep the end-to-end customer promise as a separate commitment where issued.
@@ -5200,2 +5202,3 @@
   - A declared interchange rule names the custody trigger. The custody transfer is applied **once** per car and handoff lineage, with distinct physical, custody and commercial receipts, so a retried interchange cannot send the same handoff through car hire twice.
   - A rejected or expired offer leaves the existing custodian recorded.
+  - **DESIGN.** Preserve the effective offer-to-interchange event, the confirmed physical handoff with its documentation, and the custody-transfer event under one attempt lineage. An internal draft offer is a distinct event. §17.8 and §22 choose the qualifying event for each reporting or commercial rule.
@@ -5426 +5429 @@
-  - Cars that cannot be spotted because the customer cannot receive them are *constructively placed* (`CarPhase::ConstructivelyPlaced`). Physical location, the inability to spot, its cause, the constructive notice and any order-in are recorded as **separate facts**. A constructive placement is emitted only under its declared rule and evidence. A car may be constructively placed while it physically waits for service in a yard, so a constructive placement never counts as a physical spot.
+  - A qualifying constructive placement is issued as a service notice under its declared rule. Record the physical location, inability or instruction to defer spotting, cause, notice and later order-in as separate facts. The car continues to occupy its actual track and contribute to the relevant inventory and dwell until it physically moves.
@@ -5458 +5461 @@
-| Original-ETA performance | Share of manifest cars delivered no more than 24 h after the original promise (`ServicePromise`, §16.4) | EP 787 OETA (49 CFR Part 1251) | US Class I, manifest traffic | §17.8 EP 787 projection |
+| Original-ETA performance | Eligible manifest shipments delivered by OETA plus 24 h, divided by eligible manifest shipments moved in the week | EP 787 OETA (49 CFR Part 1251) | US Class I system, eligible domestic manifest shipments | §17.8 EP 787 projection |
@@ -5469,5 +5472,6 @@
-- **FACT (STB final rule, Docket EP 787, 91 FR 25141, 2026-05-08; preamble read 2026-11-27).** The rule applies to Class I carriers. It took effect 2026-06-07, with initial reporting due 2026-07-08.
-  - **OETA.** The original ETA is the one the carrier provides when the shipper releases the shipment, with documentation. It may change only at the shipper's request or after a shipper failure. A car is on time if it arrives no more than 24 h after the OETA, and an early arrival counts as on time. A constructive placement counts as delivery. The measure covers manifest traffic only and excludes bad-order, cross-border, unit-train and intermodal traffic. Acts of God and embargoes are not excluded.
-  - **ISP.** Measured per car. Shipper-caused misses are excluded. A constructively placed car is measured from its order-in. A car may be ordered into a later window, so one car can produce several data points. Carriers document their service-window methods.
-- **DESIGN.** A versioned §21 projection implements OETA and ISP as a **US Class I reporting projection**, with the manifest scope, the communicated baseline, the window, the exclusions and the order-in rules. Numerator and denominator are checked against the carrier's documented method and the filing vintage. The original-promise and physical-service model (§16.4, §17.6) stays usable in all three countries; EP 787 is one projection of it. §22's commercial rules apply to the same events, and private timing is accounted for through §27.
-- **Fixture.** Miss a carrier-caused connection, revise the ETA, stage the car constructively, then miss a valid order-in and retry the interchange. The model must keep the original OETA miss, record the eligible ISP attempt and transfer custody exactly once.
+- **FACT (STB final rule, Docket EP 787, 91 FR 25141, codified §§1251.1–1251.2).** Class I weekly reporting took effect 2026-06-07, with initial reporting due 2026-07-08.
+  - **OETA.** Scope to eligible manifest shipments moving only within the US, excluding cars placed in bad order during shipment and the other exclusions in the final rule. Use eligible shipments moved in the week as the denominator. Arrival by OETA plus 24 h qualifies, including early arrival. At a shipper release, pin the carrier's documented communicated ETA. For the receiving carrier's interline leg, pin the ETA at the reported and confirmed physical interchange delivery with required documentation. For the delivering carrier, the qualifying offer at the designated interchange is delivery. Actual placement at the designated destination or eligible constructive placement at a convenient local yard can also be delivery. An ETA amendment requires a qualifying shipper request or failure to make cars available for pickup. Retain embargo and weather cases in the eligible population.
+  - **ISP.** Count eligible car-level spots or pulls scheduled for the week, by operating division and system. Include carrier-cancelled planned service other than customer-requested cancellation, qualifying spot-on-arrival cars ready at the local yard before cutoff, and timely orders into the window after constructive placement. Apply the customer-caused-miss treatment and the distinct ISP bad-order exclusion after serving-yard arrival. Preserve later eligible attempts on the same car.
+- **DESIGN.** The §21 projection versions the filing method, week, division crosswalk and revision cut. Emit contribution rows keyed by carrier, shipment or attempt, week, qualifying event and reason. Preserve pending outcomes in the cohort and apply the carrier's pinned methodology and vintage before a parity claim. The program's physical-service and commercial reducers use their own eligible events.
+- **Fixture.** A domestic interline car is offered before the cutoff, confirmed physically later, and transferred in custody once despite retry. The delivering and receiving carriers use the distinct qualifying events. A second eligible shipment moves during the week without timely delivery and stays in the denominator. Separately, keep an eligible spot in a carrier-cancelled window as a failure and a subsequent order-in as a new attempt. A constructive notice must leave physical yard inventory intact.
+- **Source.** [Codified reporting text in the final rule](https://www.federalregister.gov/documents/2026/05/08/2026-09189/updating-class-i-rail-carrier-reporting-requirements).
@@ -5563 +5567 @@
-| OPEN-YARD-3 (definitions and dates resolved per ID-32 by direct docket citation; residual open) | EP 787 metric definitions and first reporting dates. Resolved: 91 FR 25141 (2026-05-08), effective 2026-06-07, first reporting 2026-07-08, OETA and ISP definitions (§17.8). Residual: the verbatim regulatory text of 49 CFR §§1251.1-1251.2 and each carrier's documented service-window method. | Yard Check | Read §§1251.1-1251.2 in the eCFR and the first carrier filings; 1 day | EP 787 projection per §17.8, labelled with the preamble reading |
+| OPEN-YARD-3 (ID-32) | The final §§1251.1–1251.2 text and dates are resolved. Carrier methodology, window rules and reporting vintages remain open per carrier. | Yard Check | Pin the method and filed vintage, then reproduce an eligible registered example under §17.8 | Rule-text projection on fixtures. Carrier parity waits for the matching method, inputs and filing. |
```

Update §17.2’s source row at 5331 to say the codified text was checked, and keep §16’s carrier methodology question open at its stated scope.

## 7. Correct the US rail-inspection reducer and model continuous-test follow-up

**Analysis.** The cited two-consecutive-year remedy is §213.237(d)(1). Paragraph (e) governs marking defective rail. The relay exclusion applies to particular failures on rail subsequently replaced through a qualifying relay, with repair of the failure excluded from that treatment. Section 213.240 also allows continuous rail testing under a separate procedure. In that mode the scan, suspect indication, qualified field verification and resulting remedial action can have separate clocks. Treating the survey pass as a fully disposed inspection outcome omits demand for follow-up and can make a tester schedule look feasible while it has no field-verification capacity. [49 CFR §213.237](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-213/subpart-F/section-213.237) · [49 CFR §213.240](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-213/subpart-F/section-213.240)

**Rationale.** Keep the existing ordered passage ledger and §213.237 reducer. Add a scoped continuous-test branch that creates identifiable follow-up work on indication and consumes the same qualifying worker and possession resources as other §18 jobs. Preserve acquisition, disposition and delivered observation independently. This gives maintenance planning a reason to compare inspection methods and avoids admitting one through fixtures for another.

```diff
diff --git a/planning/rounds/PLAN_round1.md b/planning/rounds/PLAN_round1.md
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -5901,5 +5901,4 @@
-- (a) The rate is calculated within 45 days of the end of the defined 12-month period. Rail replaced through relay is excluded; a service-failure repair rail is not a relay.
-- (b) A change of segment designation requires FRA approval or conditional approval, which FRA gives or withholds within 30 days. The prior designation stays in effect until then; after approval the owner sets the effective date and notifies FRA.
+- (a) The rate is calculated within 45 days of the end of the defined 12-month period. Exclude a failure on rail replaced by qualifying relay since the occurrence. Repair of the service-failure defect does not qualify as a relay.
+- (b) FRA reviews designation changes or new designations within 30 days of receipt and issues a written determination. After approval or conditional approval, the track owner establishes the effective date and advises FRA and affected railroad employees in writing.
 - (c) Other Class 3 track is inspected "at least once each calendar year, with no more than 18 months between inspections, or at least once every 30 mgt, whichever interval is longer, but in no case may inspections be more than 5 years apart". Plug rail must be tested and may not have accumulated more than 30 mgt since its last test; plug rail that does not comply is operated at Class 2 speeds.
-- (d) The owner informs FRA within 45 days of the end of the period when a rate is missed. (d)(2) gives the single-failure rule.
-- (e) After misses in two consecutive years, the owner either reduces the tonnage interval to 10 mgt or drops to Class 2 in "the area where the greatest number of service failures is occurring".
+- (d) A rate miss requires notice within 45 days of period end. The two-consecutive-year response is under (d)(1): a 10 mgt test interval or Class 2 until the target rate is achieved, applied to the area with the greatest count of service failures. The single-failure treatment is under (d)(2). Paragraph (e) requires visible marking of defective rail, with a placement alternative for inaccessible surfaces.
@@ -5913,2 +5912,2 @@
-4. **DESIGN** Count realized service failures using the paragraph (j) definition and the affected designation. Handle the paragraph (a) relay exclusion with the physical successor and work evidence. A local service-failure repair does not qualify as a relay. Reproduce the owner-defined reporting period and denominator, and apply the single-failure rule before setting the period's result.
-5. **DESIGN** Record the §213.237(a) calculation, due 45 days after the end of the defined 12-month period. If the result is a reportable miss, check the (d) notice against that same period-end deadline (45 days). For two consecutive annual misses, apply the (e) response (a 10 mgt tonnage interval or Class 2) to the area with the greatest number of service failures. Record calculation, notification and remedial evidence separately, and pin each through checkpoints and administrative remapping, so future response obligations survive both. A missed calculation is its own obligation failure even in a period with no service failures.
+4. **DESIGN** Record all break occurrences and their as-of cause evidence. Count the §213.237(j)(3) subset of broken rails with one of its specified causes. Carry unknown cause as unresolved. For the relay exclusion, join each failure to the subsequently relayed physical scope and retain the reason for each exclusion. Preserve the designated track-mile denominator across a mapping edit. Apply the (d)(2) single-failure rule after classification and exclusions.
+5. **DESIGN** Record the §213.237(a) calculation and any (d) notice against the period-end deadline. For two consecutive annual misses, apply the (d)(1) response with its geographic scope and verified disposition. Keep calculation, notification, remedy and (e) marking as separate evidence. Preserve them through checkpoints and remapping. A missed calculation remains a failure in a period with no service failures.
@@ -5916 +5915,7 @@
 
+**FACT (§213.240).** The track owner can elect continuous rail testing for the stated internal inspection requirements. The rule distinguishes test purpose, suspect indication, qualified interpretation and field verification. Subject to the rule's branches, suspect locations have 84 h or 36 h verification limits, a separated broken-rail indication calls for immediate protection, and an overdue suspect location requires prescribed protection pending verification. A duly designated non-compliance-purpose test has the specific exemptions in (e)(6). [49 CFR §213.240](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-213/subpart-F/section-213.240)
+
+**DESIGN.** Carry test mode and purpose, actual coverage, indication key, severity class, suspect span, assigned field verifier, verification disposition and applied or cleared protection. Schedule follow-up checks from the indication and keep the required annual reporting evidence. The pinned rule decides which inspection evidence credits which coverage. An unimplemented applicable branch stays unqualified. Schedule verification as work with real simulated resources, including when Track Time is scarce.
+
+**PO-MOW-1 fixture extension.** Include a repaired failure and another failure on subsequently relayed scope, a broken rail with unknown cause, two consecutive misses, and a separate marking obligation. On the continuous-test branch, restore after indication, miss the applicable field limit, and require the prescribed pending protection. Repeat with a properly designated alternate-purpose test and a timely field verification control. A scan-completion-only implementation fails.
+
```

Synchronize §26.9, the service-failure glossary entry and the FX-MOW witness text in §39.5. The existing §213.237 gate remains scoped to its admitted branches.

## 8. Give Canadian and Mexican track inspection distinct rule paths

**Analysis.** Section 13 and Appendix J already pin Canadian and Mexican track standards for inference. Section 18 leaves both regimes abstract. The next useful step is a pair of small executable profiles with distinct time semantics. Canada’s Track Safety Rules Part II, Subpart F §5.2 uses a class and traffic matrix plus limits on elapsed days, calendar-year counts and winter counts. Section 5.8 handles missed coverage through a valid search, a class reduction that restores compliance, or removal from service. Mexico’s NOM-003-ARTF-2023 §4 Table 9 and §4.2 govern routine inspection cadence and special inspections. Section 5.16 is under the separate higher-class chapter. Importing its internal-inspection cadence into the ordinary freight profile would create a new classification error. [Transport Canada Subpart F](https://tc.canada.ca/en/rail-transportation/rules/2022-2023/rules-respecting-track-safety/subpart-f) · [Mexico NOM-003-ARTF-2023](https://sidof.segob.gob.mx/notas/docFuente/5728410) · [Mexican standards catalogue](https://platiica.economia.gob.mx/normalizacion/nom-003-artf-2023/)

**Rationale.** Share the factual passage, coverage, test and work records. Let each instrument produce its own obligations, clearing evidence and calendar anchors. One Canadian winter-count case and one Mexican ordinary-track outage case will exercise much more cross-border behavior than a broad rules registry whose executable path is wholly American.

```diff
diff --git a/planning/rounds/PLAN_round1.md b/planning/rounds/PLAN_round1.md
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -5917 +5917,6 @@
-**DESIGN** The §213.237 reducer shares regime references with the Rule Book lanes for defect remedies, geometry and bridges. Its event stream includes class transitions and qualifying restrictions. Model coverage for a jurisdiction is explicit. Canada and Mexico receive their own reviewed regime specifications. Until those are available, a synthetic world declares its operating rules and a public scenario yields scoped unknowns for legal questions. (E096, C-B6-02, B8 §1.6.)
+**DESIGN** Share the §18.4 passage ledger, actual coverage, work events, versioned applicability and the due-event interface. Rule Book owns each jurisdiction's clauses. Section Gang emits its obligation instances and simulated class or restriction changes on the same kernel frontier. A rule profile with a missing applicable branch remains unknown at that scope. Synthetic profiles remain identified as synthetic.
+
+**FACT / DESIGN (Canada).** Start with SRC-CA-019, Transport Canada Track Safety Rules Part II, Subpart F §5, effective 2023-05-31. Encode the class and annual traffic matrix, applicable track and new-rail exceptions, separate elapsed-day and calendar-year limits, winter inspection count, and §5.8 missed-coverage responses. Keep sidings, crossovers and yard tracks on their applicable branches. In a class and traffic band with a winter requirement, plant a full annual count with no qualifying winter search and a passing elapsed-day witness. The winter obligation must still be detected. [Transport Canada Subpart F](https://tc.canada.ca/en/rail-transportation/rules/2022-2023/rules-respecting-track-safety/subpart-f)
+
+**FACT / DESIGN (Mexico).** Start with SRC-MX-010, NOM-003-ARTF-2023 §1.2, §4 Table 9 and §4.2 on ordinary freight track, effective 2024-11-20. Encode covered network scope, ordinary inspection cadence by role and use, and the applicability of a special inspection after a potentially damaging event. Keep visual, geometry and internal-rail evidence typed. Keep §5.16 under its higher-class applicability. Fixture: a main track, a siding and an installation track outside the rule's scope, followed by an event that opens a special-inspection case. A routine-inspection receipt must not silently discharge the special case. [Final NOM-003-ARTF-2023](https://sidof.segob.gob.mx/notas/docFuente/5728410)
@@ -6101 +6106 @@
-| OPEN-MOW-3 | **OPEN** Rule Book. Review Canadian and Mexican inspection regimes and evidence coverage by functional. | Use declared synthetic rules or explicitly scoped legal unknowns. |
+| OPEN-MOW-3 | **OPEN** Rule Book and Section Gang. Transcribe and independently fixture-check the scoped SRC-CA-019 and SRC-MX-010 branches above. Record regulator, version, track applicability, operator evidence and remaining uncovered branches per functional. | Use declared synthetic rules or scoped legal unknowns until the applicable branch and evidence pass. |
```

## 9. Implement Canadian crew clocks and accommodation explicitly

**Analysis.** The Canadian sketch’s generic `RollingCap { window: Tick }` leaves an implementer free to subtract 168 or 672 hours from each tick. The instrument defines a duty-day anchor, and Transport Canada’s application document describes using the previous six or 27 duty days plus the current duty period. It also expressly says a reset break leaves the cumulative calculation in force. The plan’s summary omits the remote home-terminal accommodation branch, and away-terminal final release can precede room availability. Without those facts, the agent can call a relief crew too early even though every recorded tour is within the individual duty limit. [Transport Canada Duty and Rest Period Rules §§3, 7–10](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees) · [Transport Canada application document, §§8–10](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees-application-document)

**Rationale.** Give the calendar reducer named input events and a basis per clause. Retain day anchors and adequate prehistory at the scenario boundary. Current Transport Canada source text supports this scoped implementation. Carrier fatigue-management procedures still need their own evidence. ID-10’s Mexican missing-profile refusal remains the governing decision for that separate jurisdiction.

```diff
diff --git a/planning/rounds/PLAN_round1.md b/planning/rounds/PLAN_round1.md
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -6605,2 +6605,3 @@
-  - Rest: s.8.1 (12 h at home), s.8.2-8.3 (10 h in accommodation away from home), s.8.4 (8 h undisturbed).
-  - Cumulative limits: s.9.1 (60 h in any 7 days) and s.9.2 (192 h in any 28 days). s.9.3 covers reset-break exceedances, with quarterly reports and emergency limits. s.10.1 requires a freight reset break (32 h, including two 8 h night periods).
+  - Rest: s.8.1 requires 12 h at the ordinary home terminal. Sections 8.2–8.3 require 10 h in accommodation at a remote home terminal or away from home. Section 8.4 requires 8 h undisturbed within the rest period. Under s.3.1 and the application document Q8.4, an away employee whose room is unavailable starts the minimum rest when a room becomes available.
+  - Cumulative limits: ss.9.1–9.2 specify 60 h in seven days and 192 h in 28 days. Use the s.3.1 day anchor and the application document's previous six or 27 days plus current duty period. Retain the running duty history through reset breaks. Encode s.9.3's return-home and emergency branches separately, with their applicable scope and reporting.
+  - The freight reset break under s.10.1 must begin within any consecutive seven days. Section 3.1 requires at least 32 h free from duty including two undisturbed eight-hour periods within the 22:00–08:00 night windows.
@@ -6609 +6610,4 @@
-- The same primitives as the US (maximum duty, minimum rest, cumulative limits) cover most of it. The duty-period definition, home and away rest, rolling 7- and 28-day windows and the reset break need their own clause types (`HosRule` gains `RollingCap`, `RestByLocation` and `ResetBreak`; HYPOTHESIS that no further types are needed).
+- **DESIGN.** Give `RollingCap` a named window basis. Store the Canadian duty-day anchor, its governing time basis, the per-day history, terminal class, final release, rest-facility arrival, room availability and undisturbed intervals. Evaluate minimum rest and reset break separately from cumulative duty and retain their own deadline witnesses. Register the application document as a separately versioned interpretation source.
+- **T-KERN-14 fixture.** Put duty across a time-zone change, with an off-midnight duty-day anchor and a valid reset break. The cumulative count must still include eligible pre-break duty and the appropriate US history under the Canadian projection. Delay away lodging after final release, then compare to an ordinary home release and a remote-home case. A UTC-midnight bucket, clear-on-reset, or start-rest-at-tie-up mutation must fail.
+- **DESIGN.** Import enough history to reconstruct the complete anchored window and outstanding rest obligations. Where history is insufficient, record the missing support under GATE-CREW-4.
+- **Sources.** [Transport Canada Rules](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees) and [application document](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees-application-document).
```

## 10. Encode timetable dependencies by period lag

**Analysis.** The current CSR contains a weight and no period lag. A bare recurrence `x(k+1) = A ⊗ x(k)` makes every raw edge cross one period. GB-KERN-2 requires both same-cycle activities and a fleet-return constraint spanning two or three departures. For an illustrative loading step of 8 h in the current period and a 44 h return feeding a loader two periods later, the constraint circuit takes 52 h across **two** periods. Treating both arcs as lag one happens to give 26 h in this instance, but it also gives 26 h when the return lag changes to three, where the correct circuit value is \(52/3\) h. A second issue is calling \(\lambda=T\) robust stability. A critical circuit with zero slack can carry an initial delay indefinitely. An exact oracle should show that trajectory. [Goverde’s periodic max-plus model](https://www.sciencedirect.com/science/article/abs/pii/S0191261506000208)

**Rationale.** State the raw precedence constraints first, then use the existing integer CSR and Karp solver as a normalized fast path. An independent small direct unroll checks both the reduction and meso. This repairs the fleet-sizing example and makes TA-3 discriminate between an incorrect compiler and an incorrect event kernel.

```diff
diff --git a/planning/rounds/PLAN_round1.md b/planning/rounds/PLAN_round1.md
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -4540 +4540,5 @@
 - Lifted `fs-tropical` Karp is the small-case oracle (≤ 256 nodes).
+- **DESIGN (source graph).** Each precedence arc stores `(predecessor, successor, elapsed_ticks, period_lag)`. It means `x[i,k] >= x[j,k-lag] + elapsed_ticks`. Scheduled release times are lower bounds and the initial history is pinned. An admitted zero-lag subgraph must be acyclic after any explicitly verified equivalence collapse.
+- **DESIGN (normalization).** Propagate within-period dependencies in topological order. For the first-order CSR fast path, eliminate zero-lag dependencies and augment the state for earlier periods. Preserve the source-arc witness. A raw circuit with positive total lag contributes `sum(elapsed_ticks) / sum(period_lag)` to the cycle bound. Use checked widened arithmetic for accumulated lengths and rational comparisons.
+- **DESIGN (two receipts).** Check the issued timetable's phase offsets against every original arc for its declared period. Report critical-cycle slack and the recovery trace from a declared perturbation separately. Zero slack is an eligible boundary case for periodic feasibility and gives no promise of delay absorption.
+- **TA-3 fixture.** Directly unroll an 8 h same-period activity and a 44 h return dependency with lag two and three. Include a separate 8 h loading constraint, pinned release history, and a critical zero-slack case. Exact expectations are 26 h and 52/3 h for the fleet circuit. The direct unroll, normalized CSR and meso agree. A mutation dropping arc lags or the release lower bound must fail.
@@ -4796 +4800 @@
-- **Equation.** x(k+1) = A ⊗ x(k), with λ = the maximum cycle mean. A plan of period T is stable iff λ ≤ T, and the slack is T − λ.
+- **Equation.** The minimum feasible period is bounded by the largest circuit ratio λ = Σ elapsed ticks / Σ period lag on the admitted fixed-order graph. A specified phase timetable must satisfy every original precedence constraint at period T. T − λ is cycle slack, and recovery is checked on the pinned delayed trajectory (§15.14).
```

Regenerate Appendix E.8 from §15.14 and keep PO-KERN-17’s exact comparison. The fixtures can land before choosing a large-graph algorithm under OPEN-KERN-7.

## 11. Prove D0 on committed state and outcomes as well as event order

**Analysis.** The rolling trace hashes the consumed key and payload. A change that omits a final custody update, fuel debit or duty-journal write can leave those exact keys and payloads intact. A restore/continue test can also miss the discrepancy if it only compares later trace digests and no later event reads the changed field. Section 36 already requires canonical replay and resumability. This revision supplies the missing contents of the evidence and a mutation that isolates the blind spot.

**Rationale.** Retain cheap sequential event hashes. At declared proof checkpoints, compare canonical state and required reducer outcomes alongside the input trace. In the focused harness, an independent canonical scan checks any incremental digest. Bound the checkpoint and hash work under MF-5 and T-KERN-1b. This catches state loss without requiring a full-state write on every event.

```diff
diff --git a/planning/rounds/PLAN_round1.md b/planning/rounds/PLAN_round1.md
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -4076 +4076 @@
-    trace: TraceDigest,                  // rolling BLAKE3 over (key, payload digest); checkpoint every 4,096 commits; full event bytes only on demand (MF-5)
+    trace: TraceDigest,                  // rolling BLAKE3 over consumed event keys and payload digests
@@ -4109 +4109,2 @@
 - **DESIGN.** Retained bytes per run are metered against a budget declared in the campaign card. A sampled interval is reproduced from its pinned checkpoint, and its digest must match the sampled-trace digest at the run's determinism class. Full event rows and per-car diagnostic rows need an explicit campaign storage admission; otherwise they are refused. Required accounting and compliance evidence (duty logs, usage, private outcomes) is kept through its registered reducers and replay receipts, never dropped by sampling. §33 owns the gate (GATE-RT-3) and §39 co-owns it.
+- **DESIGN (state and outcome witnesses).** A D0 receipt carries separate trace, canonical semantic state and required output digests at registered comparison cuts, including a terminal cut. State covers pending work, outstanding actions, obligations and other future-relevant records, with cache representation outside the semantic encoding. Outputs cover required usage, journal, private outcome and report records. Hash at bounded cuts. The proof harness checks any optimized digest against an independent full canonical scan. Meter the added work and bytes separately in T-KERN-1b.
@@ -4458 +4459 @@
-**The D0 gate (T-KERN-4, GATE-KERN-2).** Identical trace digests are required across:
+**The D0 gate (T-KERN-4, GATE-KERN-2).** Matching event trace, canonical state and required output digests are required at the registered proof cuts across:
@@ -4469 +4470,2 @@
 - (iii) backward insertion. This one must be caught by the frontier monitor even though digest parity still passes (§15.4.7).
+- (iv) omit a terminal custody write or change a duty quantity while leaving all consumed events identical. Event-trace equality must still pass. The state or output witness must fail and name the first differing comparison cut and record family.
```

Link PO-DET-3 and GATE-DET-REPLAY to the existing bounded checkpoints and this additional witness.

## 12. Make conservative timing bounds enforceable by type and reference event

**Analysis.** Round one adopted outward rounding and a distinction between point estimates and enforced bounds. The Rust sketch still exposes a tuple of raw `Tick` values, and the prose does not say which event starts the headway or occupancy clock. A producer can provide “time until tail clear after head entry” while a consumer interprets the same integer as “time since grant.” If entry is delayed, the second interpretation can release a following move early even with perfect outward rounding. The `run` field has a second ambiguity: an expected travel duration is suitable for arrival prediction, while a conservative upper duration is needed for reasoning about a future clearance or a binding deadline.

**Rationale.** Encode the use, bound direction and reference event in the released schema. Tail release still requires the realized clearance witness. This adds little state, makes §15.7’s checks straightforward to build, and preserves the quantizer and table-revision design already adopted.

```diff
diff --git a/planning/rounds/PLAN_round1.md b/planning/rounds/PLAN_round1.md
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -4499,5 +4499,9 @@
-// Each row value is typed by its semantics (R1 review C item 8): a point estimate (predicted run time, energy, fuel)
-// or an enforced conservative bound (minimum headway, occupancy, stopping and securement time) with its rounding
-// direction and units.
-pub struct RunTimeTable { pub quantum_ms: u32 /* 1,000 */, pub rows: Vec<(TableKey, Tick /* run */, Tick /* headway */,
-                          i64 /* J at wheel */, i64 /* fuel mL */)>, pub producer: ProducerManifest, pub digest: Blake3 }
+pub struct RunTimeRow {
+    pub expected_run: ExpectedDurationMs, pub wheel_j: i64, pub fuel_ml: i64,
+    pub bounds: Vec<EnforcedTimingBound>,
+}
+pub enum EnforcedTimingBound {
+    MinSeparation { from: MovementMilestone, to: MovementMilestone, min_ms: Tick },
+    MaxDuration { from: MovementMilestone, to: MovementMilestone, max_ms: Tick },
+}
+pub struct RunTimeTable { pub quantum_ms: u32, pub rows: Vec<(TableKey, RunTimeRow)>, pub producer: ProducerManifest, pub digest: Blake3 }
@@ -4512 +4516,3 @@
-  - **Enforced bounds** (minimum headway time, conservative occupancy, stopping and securement times) round **outward**, in the safe direction, after the declared model error is added. Nearest rounding would turn a 1.49 s minimum into a 1 s permission. Direction and units are typed in the row schema.
+  - **Enforced bounds.** Round a required separation upward after covering model error. Round conservative upper bounds on elapsed occupancy, stopping or securement upward when checking time by which completion can be guaranteed. The row and consumer agree on the exact start and end milestones, its support, and the world and profile revisions. Physical claims remain held until the realized release event.
+  - **DESIGN.** A following-move bound that refers to another train's passage keys the relevant predecessor and follower properties or carries a conservative admitted envelope over that predecessor class. Keep the compact travel rows for ordinary estimates. Store sparse enforced entries by use and report their measured memory cost under A-KERN-5.
+  - **PO-MICRO-3 fixture extension.** Delay entry after grant while keeping the same table row. A bound beginning at head entry moves with the actual entry. An expected-arrival substitution, a grant-as-origin mutation, and a release at the predicted clearance before the tail clears must each fail.
```

## 13. Require whole-cell evidence for hard decisions using physics tables

**Analysis.** Round one correctly added off-node and regime-face checks. Finite probes can still all pass while an unsampled interior point crosses a decision threshold. A smooth bump between probes is a constructed negative control. The more practical issue is an uncertainty set that touches a validity hole even though its center and nominal path stay inside one admitted cell. A single empirical interpolation error estimate cannot certify hard feasibility in either case.

**Rationale.** Keep the existing error decomposition and distinguish a computed enclosure from sampled evidence. An enclosure can qualify a bounded numerical use if its support and derivation are checked. Sampled error can qualify a scoped prediction or ranking under its own evidence rules. Near a hard threshold, invoke a qualified oracle or empirical fallback for the affected query. This gives North American scenarios useful coverage without upgrading coupon-scale or manufactured results beyond their measured domain.

```diff
diff --git a/planning/rounds/PLAN_round1.md b/planning/rounds/PLAN_round1.md
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -6270,3 +6270,3 @@
 pub struct SurfaceError {
     pub numerical: NumericalErrorSpec,
-    pub interpolation: ErrorEnvelopeRef,
+    pub interpolation: InterpolationEvidence, // SampledError | CertifiedEnclosure, with domain and method receipt
@@ -6304 +6304,5 @@
 **DESIGN** Admission is per decision and table cell (R1 review C item 13). Sign and interpolation tests at the nodes can pass while an interior point is unsafe or the decision reverses under the joint uncertainty. So each admission binds the artifact, the intended decision, the consumer and the fallback identities. Off-node interior points and both sides of each regime face are checked against a pinned oracle. The supported joint input and discrepancy envelope is propagated into feasibility and decision regret. When admissible errors change feasibility or exceed the declared regret tolerance, refine the affected cell, use the pinned empirical card, or report the ordering as unresolved. Shared causes of uncertainty are preserved across alternative actions, so they are not counted as independent.
+
+**DESIGN** A hard comparison over a cell requires a domain-wide enclosure of the relevant numerical error and explicit treatment of model discrepancy on the claimed support. Accept a checked enclosure method appropriate to that law, such as a proven bound on residual variation plus the probe covering radius. Sampled error retains its sampled support. Check all cells intersected by the admitted joint input set, including regime faces and holes. Apply the pinned fallback or a qualified decision-specific oracle when the comparison intersects unsupported scope or cannot be separated from the hard threshold.
+
+**PO-MAT-6 potency extension.** Plant an interior response excursion between all registered probes that crosses a hard threshold, and a joint uncertainty set that spans a hole while its nominal point is supported. A probe-only admission must fail both. A well-separated analytic control passes with a checked whole-cell bound. Record whether refusal, refinement or the fallback served the query.
```

## 14. Advance the R335V pack with a verified specimen-level acquisition path

**Analysis.** Round one left its data-availability statement as a hypothesis because the article was inaccessible. The Delft-hosted author copy confirms the data are available on request. Table 3 identifies four fatigue-growth coupons, with specimens 1 and 3 at load ratio \(R=0.1\) and 2 and 4 at \(R=0.5\). This gives Rail Mill a concrete same-ratio holdout design. Each proposed holdout is still only one coupon in a narrow specimen domain. The paper’s statement establishes an acquisition route, while trace availability, the rights grant, common measurement support and a successful physical check remain open. [Schotsman et al., Table 3 and Data availability](https://pure.tudelft.nl/ws/portalfiles/portal/231214858/1-s2.0-S0013794424008208-main.pdf)

**Rationale.** Turn the broad data lead into a request with precise specimen IDs and a predeclared fit rule. Start at one ratio, where two identified traces can make a cheap decisive test, and retain the existing R1 alternate. This strengthens the owner’s early frankensim deliverable without asking the M1 operating path to wait for an upstream dependency or third-party data.

```diff
diff --git a/planning/rounds/PLAN_round1.md b/planning/rounds/PLAN_round1.md
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -6339 +6339,3 @@
-   - **Parallel path (DESIGN; R1 review C item 13).** In parallel with the R4 reproduction, check the availability and rights of whole identified coupon traces, and start the R1 reference audit. **HYPOTHESIS (reported by the review; not verified, the article PDF was not reachable on 2026-11-27).** The R4 paper's data-availability statement offers the data on request. A public figure or fit enables a reproduction receipt only. For an independent check, reserve a whole compatible coupon before refitting, or obtain compatible independently measured data. Freeze specimen, lot, orientation, load ratio, fitted interval, transformations and disjoint evaluation read sets. A separately tested stress ratio is a different domain, and a different steel in the same plot is a different material; neither answers the same-material question. Keep R4's independent status open if a trace and its rights do not clear, and advance the first candidate with a complete passport.
+   - **FACT.** The paper's Data availability statement offers data on request. Table 3 identifies R335V fatigue-growth specimens 1 and 3 at \(R=0.1\), and 2 and 4 at \(R=0.5\). [Schotsman et al., author copy](https://pure.tudelft.nl/ws/portalfiles/portal/231214858/1-s2.0-S0013794424008208-main.pdf)
+   - **Parallel path (DESIGN).** Continue the R4 reproduction and R1 reference audit. Seek whole identified coupon traces, geometry and acquisition or reduction metadata, plus a rights decision for the specific fit, sealed evaluation and release artifacts. Preregister one same-ratio fit and held-out coupon before reading the evaluation trace. Score only common supported \(\Delta K\) and specimen conditions. Fit preprocessing, reference normalization, tolerances and supported-interval selection use training evidence or a protocol fixed before access.
+   - **DESIGN.** The held-out result is a scoped, within-study physical check with a specimen denominator. A second stress ratio requires its own receipt. Retain published fits and plotted comparisons as reproduction evidence, and keep the independent stage open when trace identity, support, rights or the physical comparison fails.
@@ -6478 +6480 @@
-| OPEN-MAT-7 (narrowed by R1 review C item 13) | **OPEN** Rail Mill. Establish specimen-level separability for the R4 holdout and a compatible reference for R1, and run the pinned compiler and consumer in the admitted lane. Run the parallel path of §19.6 step 2: request whole identified coupon traces and their rights (the review reports a data-on-request statement, unverified), and start the R1 reference audit at the same time. | Use R4 as the first candidate, with R1 the alternate. Keep delivery statuses receipt-driven. A reproduction receipt does not count as the independent check. |
+| OPEN-MAT-7 | **OPEN** Rail Mill and Waybill. The R4 source offers data on request. Resolve trace availability, same-ratio common support, specimen separation and rights under §19.6 step 2. Continue the compatible R1 reference audit and run the pinned compiler and consumer in the admitted lane. | R4 first, R1 alternate. Advance delivery only on the four scoped passport receipts. |
```