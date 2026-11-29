# Review round 6, slice E: Part IV: §27–§28 Roundhouse, §29 Interlocking, §30 Dispatcher, §31 Cab

| # | Title | Kind | Impact | `PLAN_round5.md` lines affected |
|---:|---|---|---|---|
| 1 | Put shared wire types below their consumers | architecture | high | 13646–13705, 13809–13822, 14541–14543, 14986–15035, 15181–15218, 16140–16185 |
| 2 | Remove the signed qualification receipt’s self-reference | correctness | high | 14504–14516, 14615 |
| 3 | Register the Car desk’s existing itinerary action and delivery trigger | consistency | high | 13461, 13483–13484, 13590, 15524 |
| 4 | Give sandbox sessions a sandbox authority record | consistency | high | 14920–14925, 15266–15277, 15309–15310 |
| 5 | Run the M2 exact-oracle gate on the mini’s actual action space | test | high | 15706, 15727, 15810 |
| 6 | Publish the terminal receipts consumed by Train Order and AFE | architecture | high | 14240, 14260–14279, 14460–14465, 14725–14738 |
| 7 | Keep confirmation clusters sealed between requests | correctness | high | 14608–14616, 14746–14747, 14803 |
| 8 | Require a definitive disposition before re-keying a Cab request | correctness | high | 16013–16019, 16181, 16209–16211 |
| 9 | Define the loss that decides the desk-decomposition gate | test | high | 14070–14072, 14131, 14138 |

I reviewed the full assigned range and checked the affected interfaces against the binding decisions, the round-5 dispositions and carry-over, and the cited work packages and beads. The proposed edits preserve the binding rulings. Hunk coordinates refer to [D8_partIV_gym_agent.md](/Users/jemanuel/projects/franken_railroads/planning/drafts/D8_partIV_gym_agent.md), whose old text matches the cited round-5 plan lines.

## 1. Put shared wire types below their consumers

§35.2 permits `frr-authz` to import `core` and `claim`. Yet `EffectDraft` needs Gym’s `DeskId` and Cab’s `IdemKey`, `ActorCheckRecord` needs Gym’s `BeliefRev`, `AccessScope` needs Belief’s `AccessClass`, and `DoaRow` needs Arena’s `Signature`. Cab also embeds Gym’s `DpKey` in `Preconditions` and `Repair`. Following those sketch locations literally gives BD-0122 an authority crate that needs later crates, closes reverse edges from `authz` to Gym and Cab, and puts model contracts in the `frr-release` closure through `frr-verbs`. Round 4 moved the shared task declarations and scalar types. The concrete fields added or spelled out since then expose a separate dependency defect.

Put the existing shared values and references in `frr-core`, with their semantics and serialization rules still specified in their current sections. The full `Refusal` and repair value need the same treatment because both `BeliefTwin` and `Env` return them. §11 keeps ownership of source-refusal meaning. Record the type homes in §35.1, and have BD-0122 compile the authority contract against its declared lower dependencies. BD-0135 and BD-0235 can check the actual consumer closures, including the path through `frr-verbs`. [Crate DAG and mechanical enforcement](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:17068) · [Round-4 type placement](/Users/jemanuel/projects/franken_railroads/planning/rounds/R4_integration_I5.md:49)

```diff
--- a/planning/drafts/D8_partIV_gym_agent.md
+++ b/planning/drafts/D8_partIV_gym_agent.md
@@ -1659,6 +1659,12 @@
 ```rust
 // frr-authz. Pure: no asupersync, no IO; time is an input. Linked by frr-release; frrd links only the
 // draft constructors, the matrix query and the release-status decoder, never key material or connectors (§29.9).
 // frrd verifies no receipt itself: frr-release runs verify_receipt and returns the verified status for a draft over
 // the release socket, and frrd copies that status into the Cab envelope's `effect` field (round 3).
+// Shared Rust type homes (§35.1). The sketches in §§27–31 specify these shapes and semantics; each has one definition:
+// frr-core owns DeskId, DpKey, WorldGeneration, BeliefRev, AccessClass, SchemaId, FieldPath, IdemKey, Signature and SigAlg.
+// CardRef crosses as a shared content address; its card stays with its domain owner. Signature carries public bytes only.
+// frr-core::refusal owns the shared Refusal, Repair, ProposalPatch, RetryClass, RcFamily and ExitCode values and their
+// RuleRef, RepairRef and Anchor fields. The shared RefusalBasis uses §11's variants and typed evidence references;
+// §11 owns source decisions and §31 owns the envelope and registry rendering. BD-0122, BD-0135 and BD-0235 check these closures.
 
```

## 2. Remove the signed qualification receipt’s self-reference

`Receipt` embeds `QualificationSummary`, and `QualificationSummary.hash` is defined as the digest of that same signed `Receipt`. BD-0225 cannot implement a normal sign-then-hash writer from that definition. A placeholder hash would change the signed bytes once filled. Hashing a silently reduced object would give the actor and verifier different definitions of receipt identity. This affects the actual R0 → R1 promotion input, independently of the spending arithmetic tested in round 5.

Store the hash-free decision fields in the signed receipt. Derive the actor summary after signature verification and digest the completed canonical receipt. Explicitly bind both the request’s assigned level and the cumulative spend so “level spent” has a single interpretation at request 2 and later. BD-0226 can verify the actor hash by independently encoding the retained receipt and changing one signed field in a negative control. [Qualification receipt and spending rules](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:14504)

```diff
--- a/planning/drafts/D8_partIV_gym_agent.md
+++ b/planning/drafts/D8_partIV_gym_agent.md
@@ -1177,10 +1177,15 @@
-pub struct Receipt { pub summary: QualificationSummary, pub execution: ExecutionManifestRef,
+pub struct Receipt { pub decision: QualDecision, pub index: u32,
+                     pub alpha_i: Rational, pub alpha_spent: Rational, // assigned level; cumulative family spend at commit
+                     pub execution: ExecutionManifestRef,
                      pub request: RequestCommitRef, pub roster: RosterCommitRef,   // §14.4 commitments
                      pub candidate: ArtifactDigest, pub baseline: ArtifactDigest, pub task: TaskId,
                      pub program: QualificationProgramRef, pub dispositions: DispositionCounts /* every assigned cluster */,
                      pub units: ComputeLedger /* full ledger; the summary carries only UnitSummary */,
                      pub scope: PromotionScope, pub signature: Signature }
+// Sign the versioned canonical receipt body, excluding only the signature field. The receipt digest covers the
+// canonical signed receipt. Persist it before deriving the actor summary; the actor hash is absent from the signed body.
+// BD-0226 verifies the summary hash against independently encoded signed bytes and rejects a changed signed field.
 /// The only qualification result an actor reads (§28.8 step 5).
 pub struct QualificationSummary { pub decision: QualDecision, pub index: u32, pub alpha_spent: Rational,
                                   pub units_used: UnitSummary /* at the study's approved granularity */,
                                   pub hash: Digest /* of the signed Receipt */ }
```

## 3. Register the Car desk’s existing itinerary action and delivery trigger

§16.7, the §15.8 `TripPlanIssue` consumer, and §30.4 all require a separate Car desk action at release or after a delivered miss. The authoritative v1 desk registry gives Car only `car.order/1` and `car.empty_surplus/1`. Neither accepts an itinerary. The §27.7 channels also fail to specify the missed connection as a delivery to Car. BD-0097 can produce a checked itinerary, but BD-0126 has no registered transition that lets the Car default submit it. A direct call from the kernel would bypass the actor boundary, and bundling it into placement or the monthly plan would violate the existing separation. Either interpretation compromises the M1 `GATE-PLAN-4` witness.

Register the decision and its authorized report trigger on the existing Car desk. Reuse the §16.7 producer and the §15.8 payload. In the mini, the new DP follows the existing rule that every kind outside the three enumerated kinds runs its default. In the M1 witness, delay the miss report and verify no replacement appears before delivery, one checked replacement applies after delivery, and the original promise survives. [Itinerary producer, checker, and witness](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:6827) · [M1 full-plan gate](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:7079)

```diff
--- a/planning/drafts/D8_partIV_gym_agent.md
+++ b/planning/drafts/D8_partIV_gym_agent.md
@@ -132 +132 @@
-| Car | Traffic | `car.order/1`, `car.empty_surplus/1` | daily | §16 (empty distribution) | `DH-car-nearest-empty@1` | OR (network flow) |
+| Car | Traffic | `car.order/1`, `car.empty_surplus/1`, `car.itinerary/1` | daily; itinerary on delivery | §16 (empty distribution and dated itineraries) | `DH-car-nearest-empty@1`; §16.7 earliest feasible itinerary for `car.itinerary/1` | OR (network flow) |
@@ -155 +155,2 @@
 | `car.empty_surplus/1` | Reported empties exceed plan targets at a location | Inventory against targets | `moves: [(car, to)]`, `store: [car]` | Move surplus to the nearest deficit location under the plan targets; store the rest |
+| `car.itinerary/1` | First authorized delivery of a car release or missed booked connection, keyed by car, shipment and source occurrence | Delivered car location and readiness, destination, active itinerary if any, and the checked dated graph of the active operating plan | `Issue(TripPlanIssue)` (§15.8) or the §16.7 `NoItinerary` diagnosis as a DP disposition | Run §16.7's earliest-feasible search and independent checker. In sim, issue the checked reference through normal commit and `InfraChange`; in real modes return itinerary advice. Keep any existing itinerary and service promise until a checked replacement applies. The mini defaults this DP (§14.4) |
@@ -261,2 +262,3 @@
 | Car-event messages (EDI-like) | Placement, pull, interchange receipt and delivery, and a dated mechanical disposition (`InService`, `Held`, `RepairOnly` or `Unresolved`) keyed to the car and its controlling case (r4; was one undifferentiated "bad order"). A return-to-service delivery links its closing evidence. A custody event has its own identity | Event plus minutes–hours lag | Car, Local, Commercial as scoped | Emitter over the §16.8 car-cycle and §17.4 yard events, with the applicable §26 rule and the lag card | Partner. Transaction-set formats are not modelled |
+| Car itinerary triggers | Release or missed booked connection, with car, shipment, source occurrence, delivered location and ready tick (§16.7–§16.8) | On authorized car-event delivery, using the same lag card | Car | Projection of the committed car-cycle release or missed-connection witness | Scoped partner car-event records where available |
 | Train sheets and delay reports | Per-train timing at terminals; delay causes | At terminal arrival | OpPlan, Dispatch | Kernel trace summary | Partner |
```

## 4. Give sandbox sessions a sandbox authority record

§29.4 says R4 and R5 are live in the sandbox and also requires an artifact to hold the mode’s rung before opening a session. §29.8 supplies only partner promotion paths for those rungs. R3 → R4 requires partner approval and OD-02 permission for a real target. Yet §43.10 requires the M6 sandbox demonstration under the default real ceiling and without making the partner branch a main-ladder dependency. As written, WP-63 can pass isolated matrix vectors but cannot open the normal delegated session needed to exercise its demo and gates.

Scope the existing rung record to its target and let the sandbox operator establish a rung through the registered sandbox process. Use synthetic DoA, monitors, and evidence in the normal admission and release paths. Check that the same scoped record fails real admission even when the test configuration raises the real ceiling. This tests the separation itself, independently of the default ceiling check. [Rung ladder](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:15266) · [M6 delivery and exit](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:18894)

```diff
--- a/planning/drafts/D8_partIV_gym_agent.md
+++ b/planning/drafts/D8_partIV_gym_agent.md
@@ -1596 +1596,4 @@
-- **Which rung a query carries (round 3).** `AuthQuery.rung` is the session mode's rung: `sim` R0, `replay` R1, `shadow` R2, `recommend` R3, and `delegated` R4 or R5 as the live delegation grants. The rung an artifact holds (§29.8) is a condition for opening a session in a mode, not a query input. A session in mode m needs the artifact to hold at least m's rung for that desk and company (RC-308 otherwise), and the launch check that the loaded policy entries match its `policy_root` (§28.8 step 4; r5). So an artifact that holds R3 runs in `sim` as R0 and is never refused for holding a higher rung.
+- **Which rung a query carries.** `AuthQuery.rung` is the session mode's rung: `sim` R0, `replay` R1, `shadow` R2, `recommend` R3, and `delegated` R4 or R5 as the live delegation grants. Session admission checks the artifact's held rung for the desk, company and target (RC-308 otherwise) and verifies the loaded `policy_root` (§28.8 step 4). The held rung is an admission condition; the matrix query uses the session rung. An artifact with an R3 record runs in `sim` as R0.
+- **Sandbox rung evidence (DESIGN).** For WP-51 and WP-63 the registered sandbox operator files target-scoped rung records against the Test Track instance, using the sandbox exercises and synthetic DoA and sign-off evidence prescribed by the corresponding rung and gate. Named tests may seed the prerequisite sandbox records. Admission verifies the records under the sandbox identity and custody profile, and the normal matrix, desk ceiling, pin, live delegation, caps and monitors still govern.
+- A sandbox record binds the instance, company, desk, artifact and rung. Its issuer and target scope confer sandbox authority only. Real admission requires the independently earned §29.8 record and both §29.9 switches.
+- BD-0258 opens a delegated sandbox session under the default real ceiling and completes the scoped release. A record copied to another sandbox instance or presented for a real target with the ceiling raised is refused before reservation.
```

## 5. Run the M2 exact-oracle gate on the mini’s actual action space

BD-0198 files `GATE-AGENT-2` from BD-0197, whose specified battery is `TASK-DISRUPT` and `TASK-SHORTLINE-E2E`. The existing mini run exercises `SL1-M1-CAND@1`. Its oracle enumerates a discrete quote menu, a bounded set of car placements and complete crew rosters, and defaults every other DP kind. Full Dispatcher can choose a continuous band price or run a plan change that is absent from those leaves. BD-0198 therefore lacks a Dispatcher result on the required support. Passing it with the disruption receipt, the M1 candidate, or a Dispatcher action rounded into a nearby oracle leaf would answer a different question.

Have BD-0197 run a declared mini profile of the frozen Dispatcher, using the registered options as the inputs to its three desk policies and the same default rules as the comparator. Freeze the M2 roster and a single aggregation before scoring. Use a ratio of paired sums on the full fixed roster, so an unresolved address stays visible and cannot silently select an easier denominator. This is an M2 engineering result about the restricted profile. The full architecture remains the subject of `GATE-AGENT-1`. [Frozen mini and same-action-space check](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:4690) · [BD-0197 and BD-0198](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:19568)

```diff
--- a/planning/drafts/D8_partIV_gym_agent.md
+++ b/planning/drafts/D8_partIV_gym_agent.md
@@ -2377 +2377,3 @@
 **DESIGN.** All arms run paired on identical cluster addresses of fresh sealed clusters of `TASK-DISRUPT` and `TASK-SHORTLINE-E2E`, under registered per-arm ceilings. Recording compute is not the same as matching it: matched-budget EV is reported separately from realized resource use and from a value–cost frontier (§28.8). Model inputs and thresholds are frozen before each held-out evaluation. M2 uses an engineering holdout; confirmation receipts need the §28.8 lane at M3.
+
+**M2 exact-oracle arm (BD-0197 → BD-0198).** Before intake, commit a fresh engineering roster of `gen:shortline-mini/v1` addresses, the frozen Dispatcher artifact and the mini policy profile. This profile supplies the §14.4 action menu to Dispatcher's Commercial, Car and Crew policies and fixes every other DP kind to its registered default. Record the profile's digest. Run it, F-02 and BD-0170's independent oracle on the same addresses. Verify each policy's complete replay against an enumerated leaf; a band price outside the menu or a non-default plan change fails that check.
@@ -2481 +2483 @@
-| GATE-AGENT-2 (new) | Near-optimal where the optimum is known | Gap closure ≥ 0.5 on `gen:shortline-mini/v1`, where §28.4's gap-closure conditions hold (independently established F-03, positive denominator above numerical uncertainty). Otherwise paired deltas and bounds are reported and the gate is inconclusive. The oracle's denominator rests on §27.10's exactness-of-branch-reuse rule (r4). **Fail:** Agent lane revised | M2 |
+| GATE-AGENT-2 (new) | Near-optimal where the optimum is known | On §30.11's committed mini roster, require accepted and leaf-matched policy arms and an exact independent optimum at every address (§27.10 and §28.4). Divide the sum of Dispatcher-minus-F-02 EV by the sum of F-03-minus-F-02 EV. **Pass:** the denominator is above its declared numerical uncertainty and gap closure is ≥ 0.5. **Fail:** a supported ratio is below 0.5; revise the agent lane. **Inconclusive:** missing, unresolved or unmatched address, or unsupported denominator; report every address and its paired deltas or bounds. The receipt names the mini profile | M2 |
```

## 6. Publish the terminal receipts consumed by Train Order and AFE

§24.3 requires a `TerminalValueReceiptRef` for the paired valuation. §25.10 also requires a `TerminalReferenceReceiptRef` whose resolved basis can only be continuation or proceeds. It says §35.2 houses the lower receipt contract. §35.2 does not place it, and §28.7 defines only the score-side `TerminalValue`, which cannot resolve either reference and carries neither the paired identity nor the distinct reference basis. BD-0136 can calculate a number, but the M2 consumers have no specified object to verify. AFE could consequently accept a proxy-produced receipt as the reference used to qualify that same proxy.

Have BD-0136 emit both addressed records from the existing estimator. Use a reference-specific body for the reference path, and pin the paired inputs, comparable valuation basis, and amounts or bounds. Give §24’s belief study the same contract with a belief-scoped run witness, so it can build a card without accessing evaluation-only truth. The remaining cash-stream terminology needs one correction at the same seam. §23.4.1’s `CashApplied` changes open legs without moving cash. If Arena carries the gross leg after a partial application, it overstates the residual obligation at the extension cut. [DecisionCard terminal consumer](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:11985) · [AFE reference consumer](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:12569) · [Paymaster event model](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:11302)

```diff
--- a/planning/drafts/D8_partIV_gym_agent.md
+++ b/planning/drafts/D8_partIV_gym_agent.md
@@ -911 +911 @@
-- `c_e` are the **eligible realized cash events** of the `frr-ledger` stream (§23), in minor units with explicit currency, each counted once by event identity. **DESIGN (D7 §23.4.1, round 1):** the truth stream is `TruthEconomicEvent` (was `TruthCashEvent { kind: Cash | Accrual }`). Its variants are `Recognized`, `CashMoved` and `NonCashResolution`. K-EV reads only the typed cash-only view (`CashMoved`), so a per-diem recognition and its later settlement can no longer be counted twice. Continuous accruals such as per diem are discretized at tick resolution by Paymaster as `Recognized` events. They carry forward as obligations until cash settlement or discharge, and an obligation still open at a boundary is carried into the terminal value (below), never dropped.
+- `c_e` are the **eligible realized cash events** from §23.4.1's typed `CashMoved` view of `TruthEconomicEvent`, counted once per event identity, in minor units with explicit currency. Paymaster records per-diem accruals as `Recognized` at tick resolution. At each valuation cut take the realized open-leg and unapplied-transfer state from §23.4.1, including `CashApplied` and `NonCashResolution`. Carry each remaining obligation into the successor or bounds. An application changes the open item and adds zero cash. BD-0138 checks a partial application before the extension cut and a remaining payment after it.
@@ -1134,2 +1134,13 @@
                            pub incremental_share: Option<Ratio>, pub sign_consistent: bool }
+// Shared value records in frr-core; §25.10 specifies TerminalReferenceBasis, TerminalValueBasis and RankAgreement.
+// The Ref types address the two versioned bodies by digest. A reference resolver requires the reference schema.
+pub struct TerminalReferenceReceipt { pub run: PairedRunRef, pub value_spec: Digest, pub perimeter: FlowPerimeterRef,
+                                      pub basis: TerminalReferenceBasis, pub estimate: TerminalValue }
+pub struct TerminalValueReceipt { pub comparison: PairedRunRef, pub value_spec: Digest, pub perimeter: FlowPerimeterRef,
+                                  pub arms: [(ArtifactDigest, TerminalValueBasis, TerminalValue); 2], // alternative, baseline
+                                  pub value_bounds: [(Money, Money); 2],
+                                  pub paired_amounts: Option<(Money, Money, Money)> } // ΔEV, ΔTV*, Δoperating
+// PairedRunRef binds the ordered alternative and baseline, their paired addresses and trace or belief-fork roots,
+// and their evidence plane. The alternative digests bind the actual evaluated actions or policies.
+// The value-spec digest also pins the reporting currency, discount, successor and tail inputs.
+// Bounds-only comparisons omit the point decomposition. The consumer applies §28.4 to admitted paired amounts.
 pub struct Verdict { pub requirements: RequirementVerdict, pub value: Option<ValueEstimate>,
@@ -1402,2 +1413,3 @@
 | in | §14 Test Track | Sealed families, cluster derivation, retirement into discovery, the topology families of CF-04 |
+| out | §24 Train Order, §25 AFE | BD-0136's scoped terminal receipt contract, used by the evaluator and the belief-study driver with their respective run witnesses. AFE's proxy agreement resolves the reference schema only. BD-0138 refuses a proxy receipt presented as a reference and a valid receipt bound to a different paired run or valuation basis |
 | in | §22 Tariff | Demand-model card variants; the competitive benchmark price for TASK-PRICE |
```

## 7. Keep confirmation clusters sealed between requests

`INV-QUAL-02` withholds confirmation clusters from discovery until campaign close. §14.4 requires family retirement before disclosure, and §28.9 freezes the live family’s discovery leaderboard. As written, the `GATE-ARENA-1` adversary selects its next variant using clusters retired from earlier requests in the same live campaign. BD-0225 and BD-0227 must either admit a read that the confirmation wall forbids or run a different adversary from the one in the gate. This is independent of the adopted round-5 exact-null spending fixture. The model plan’s protocol places retirement at campaign close too. [Test Track rotation](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:4600) · [Robotics qualification protocol](/Users/jemanuel/projects/franken_robotics/COMPREHENSIVE_PLAN_FOR_FRANKEN_ROBOTICS.md:13885)

A legal adaptive adversary can react to each released summary and choose among variant scores on admitted discovery material from before the campaign. Keep the reused-cluster adversary as the existing test-only negative control. Explicitly test that a completed request stays sealed, then reopen a fresh rotation after campaign close under the same spending index.

```diff
--- a/planning/drafts/D8_partIV_gym_agent.md
+++ b/planning/drafts/D8_partIV_gym_agent.md
@@ -1287 +1287 @@
-6. **Close.** Retire the confirmation clusters into discovery. A retirement key is revealed only when it cannot derive any active or future confirmation world. The spending ledger is preserved after retirement.
+6. **Close the campaign and retire its confirmation family.** A completed request retains the live-family wall until campaign closure and retirement. Release case-level results or key material only after retirement, and reveal a key only when it cannot derive any active or future confirmation world (§14.4). A successor rotation uses fresh lineage and inherits the spending ledger. BD-0226 attempts a discovery read after one request finishes while the campaign is open, then verifies authorized access after retirement and the continuing index on the new rotation.
@@ -1474 +1474 @@
-| GATE-ARENA-1 (was B3 GATE-QUAL-RR-01) | α-spending | Regression tolerance: 2,000 simulated campaigns with 500 adaptive null requests each by a scripted adversary on no-signal worlds, with ≤ 123 campaigns showing any false promotion (≈ 2,000 × 0.05 plus 2.4 binomial standard deviations). Power: a planted gain promoted within 10 requests in ≥ 80% of independent campaigns, under a stated gain, cluster law and budget. Controls: every §28.12 item 5 control (independent constant-level null retries against `1 − (1 − α)^500`, adaptive selection on reused clusters with its measured inflation, equal-mean arms with asymmetric failures) and the exact-null spending-potency fixture, which must refuse the constant-level and reset-to-first mutants (r5; the bounded-mean null alone cannot). Ledger mutants: cluster reuse, restart, and a same-claim budget reset under a new `CampaignId` each fail the ledger checks (App. E.7). Production refuses cluster reuse (RC-844).<br>**Fixture parameters (DESIGN, round 2; statistic level, normalized units).** Cluster law: `D_j = δ_p + ε_j`, with ε_j i.i.d. uniform on [−1, 1] and fresh clusters on every request; registered range [L, U] = [−2, 2]; margin δ = 0; test `hoeffding-fixed/1` (§28.8). Null battery: δ_p = 0. Power battery: δ_p = 0.45, n = 200 clusters per request with one episode each, at most 10 requests per campaign (a budget of ≤ 2,000 confirmation clusters), 1,000 independent campaigns. The first-request threshold is 4·√(ln 40 / 400) ≈ 0.384, so expected power is ≈ 0.95 at i = 1 and ≈ 0.99 within 10 requests (normal approximation to the cluster mean; the gate recomputes it by simulation). Scripted adversary (`adv-reselect/1`): after each `NotPromoted`, resubmit whichever of 20 noise-only variants scores best on its own discovery clusters, including clusters retired from earlier requests; stop at the first promotion | Before any `qualified` claim (M3) |
+| GATE-ARENA-1 (was B3 GATE-QUAL-RR-01) | α-spending | Regression tolerance: ≤ 123 of 2,000 simulated campaigns show any false promotion over 500 adaptive null requests per campaign (≈ 2,000 × 0.05 plus 2.4 binomial standard deviations). Power: ≥ 80% of 1,000 independent campaigns promote the planted gain within 10 requests. Run every §28.12 item 5 control, including the test-only reused-cluster adversary and exact-null spending check. Cluster reuse, a restart that resets the index, and a same-claim reset under a new `CampaignId` fail the ledger checks (App. E.7); production refuses reuse with RC-844. Reading a completed request's confirmation cases before campaign retirement also fails the wall check.<br>**Fixture parameters (DESIGN).** `D_j = δ_p + ε_j`, ε_j i.i.d. uniform on [−1, 1], 200 fresh one-episode clusters per request, `hoeffding-fixed/1`, range [−2, 2] and margin 0. Null uses δ_p = 0; power uses δ_p = 0.45 and ≤ 2,000 clusters per campaign. The first threshold is ≈ 0.384, with normal-approximation power ≈ 0.95 at request 1 and ≈ 0.99 within 10 requests; verify by simulation. `adv-reselect/1` initially selects the highest-ranked of 20 noise-only variants on its frozen discovery snapshot. On `NotPromoted` it selects the next ranked variant, cycling if needed. It stops on `Promoted`. Its inputs are the pre-campaign discovery ranking and the registered summaries | Before any `qualified` claim (M3) |
```

## 8. Require a definitive disposition before re-keying a Cab request

The round-4 cross-session fix lets a new session recover a **committed** result. The unresolved case still has no rule. `restart` tells the client to call `op.status` and then prepare fresh. `DurableDisposition` includes `InProgress`, and the read-only lookup can also miss a request that has reached the old connection but has yet to reserve its durable key. A fresh session and key defeat the original idempotency scope. BD-0167 can pass the existing fixture, which drops the response after commit, while a delayed original request and its replacement each create a world or start a job.

Keep `op.status` read-only. Let a known commitment end recovery, and hold a fresh attempt until the durable writer proves the original mutation could never commit. Where the old scope can be retired, that proof comes from the existing fence and drain boundary. An ambiguous lookup, missing retained history, or inaccessible record leaves recovery unresolved. Add a fixture that pauses the old request immediately before durable reservation and expires its session. Verify the replacement can proceed only after the old scope is fenced, and that the late original cannot then mutate. [Cab recovery](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:16013) · [Durable session writer](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:16728)

```diff
--- a/planning/drafts/D8_partIV_gym_agent.md
+++ b/planning/drafts/D8_partIV_gym_agent.md
@@ -2684 +2684 @@
-  - a retry disposition: `exact-retry { request_ref }` (resend the retained original request under its key; CLI `frr retry <request_ref>`), `fresh` (a new preparation under a new key) or `restart`. **`restart` (defined r4)** means the original session can no longer carry an exact retry (its token expired, or the world generation changed): the client renews or bootstraps a session (§31.4), resolves each journalled request with `op.status`, and only then prepares fresh.
+  - a retry disposition: `exact-retry { request_ref }` (resend the retained original request under its key; CLI `frr retry <request_ref>`), `fresh` (a new preparation under a new key) or `restart`. When the original scope can no longer carry an exact retry, `restart` opens or renews a session (§31.4) and reads the old disposition. A commitment completes recovery. A replacement for the same logical mutation under a new key requires the definitive no-mutation disposition below.
@@ -2690 +2690,3 @@
-  - **Across sessions (r4; was "stops and asks for an authorized status disposition", which no verb returned).** `op.status --key <k>` or `--request-ref <r>` returns the `DurableDisposition` of the original request, and its receipt under the current-disclosure rule of §31.8, to the same principal and compartment in any later session under current entitlement. The journal entry supplies the original session, world generation and verb of the key's scope; given only a key, the lookup covers that principal and compartment's sessions and returns every match. It never mutates. The client calls it on `restart`, or when the journal entry is missing, before attempting any fresh mutation; with neither key nor entry, it asks the operator.
+  - **Across sessions.** `op.status --key <k>` or `--request-ref <r>` reads the original disposition and any currently disclosable receipt for the same principal and compartment. A journal entry supplies the original session, world generation, verb and key. A key-only query returns all authorized matches and requires selecting the original scope before recovery can complete. With neither key nor entry, ask the operator.
+  - **Definitive disposition.** The status response distinguishes an existing disposition, an unresolved lookup, and `FinalNoMutation { witness }`. Only the original writer can supply that witness, from a definitive recorded rejection with zero mutations or from a durably fenced and drained old scope whose retained journal proves no mutation for the exact request. A missing row, incomplete retention, reduced disclosure or `InProgress` leaves the result unresolved. `op.status` reads these facts without changing them.
+  - **Lost-reply race (BD-0167; repeat at M2 admission).** Pause the original before durable reservation, then expire the session and read status from a new session. Require unresolved status and no fresh mutation until the old scope is definitively fenced and drained. After the no-mutation witness, admit the fresh request and verify the old request cannot commit. Repeat with the original already committed and the reply lost; the original disposition is recovered with one mutation total.
```

## 9. Define the loss that decides the desk-decomposition gate

T-GYM-2 and `GATE-GYM-6` specify 5% and 10% thresholds without defining the objective, denominator, or how the scorer establishes a joint optimum. BD-0217 repeats those thresholds. Even with a verified maximization result, a decomposition gap of 4 can meet 5% when the joint value is 100 and fail when a decision-independent cash flow of −100 makes that same optimum zero. The optimization and the architecture are identical in the two cases. A solver’s claimed optimum also needs to match the scored feasible set, as §27.10 already requires for the mini.

Freeze one independently scored feasible reference for each small fixture, alongside the action space, horizon and requirement rules. Normalize by the joint improvement over that reference. That preserves both thresholds and makes the comparison invariant to a shared cash offset. Make a missing reference, unchecked joint optimum, or failed positive control inconclusive. A validated ordinary fixture showing excess decomposition loss after revision can then decide `KILL-GYM-DESK`. The fixture runner and filer are BD-0217 and BD-0218. [Original experiment and owner gate](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:14070) · [Delivery wiring](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:19591)

```diff
--- a/planning/drafts/D8_partIV_gym_agent.md
+++ b/planning/drafts/D8_partIV_gym_agent.md
@@ -742,2 +742,3 @@
-   - On fixtures where the joint MIP is computable (2 yards, 1 line, 6 trains, 4 crews), compare desk-decomposed optimal agents with the joint optimum.
-   - Loss ≤ 5% keeps the desk catalogue. A planted coupled instance (crew relief possible only if the yard releases a cut early) must show more than 10% (GATE-GYM-6, KILL-GYM-DESK).
+   - Freeze the small fixtures (2 yards, 1 line, 6 trains, 4 crews), action space, requirements, EV objective, horizon and a feasible reference schedule before solving. Replay the joint and desk-decomposed schedules under the same checker and scorer. Establish the exact joint optimum by independent finite enumeration or a checked bound on the identical scored problem.
+   - For feasible schedules compute `loss = (EV_joint − EV_desk) / (EV_joint − EV_reference)`. Require a denominator positive above the declared numerical uncertainty. Missing support, an unchecked optimum or an unresolved denominator yields `Inconclusive`. A checked infeasible desk solution on an ordinary fixture with a proved feasible joint solution is a decomposition failure.
+   - Require loss ≤ 5% on every ordinary fixture and > 10% on the planted crew–yard coupling. BD-0217 also adds the same fixed cash amount to all three scores and requires the loss and disposition to stay equal. A planted control that cannot establish the > 10% contrast leaves the test inconclusive.
@@ -1809 +1810 @@
-| GATE-GYM-6 (was GATE-GYM-06) | Decomposition | T-GYM-2: ≤ 5% loss on unplanted fixtures; > 10% on the planted coupled instance | M2 |
+| GATE-GYM-6 (was GATE-GYM-06) | Decomposition | Apply §27.14 T-GYM-2 on the frozen fixtures. Pass only with ≤ 5% loss on every ordinary fixture and a passing > 10% potency control. An ordinary fixture's verified decomposition failure fails the gate when potency passes. An unresolved comparison or potency check is inconclusive | M2 |
@@ -1816 +1817 @@
-| KILL-GYM-DESK (was B3 KILL-DESK) | GATE-GYM-6 fails after one boundary revision | Merge the coupled desks into one composite desk with a joint action; record the loss |
+| KILL-GYM-DESK (was B3 KILL-DESK) | After one boundary revision, GATE-GYM-6 records a verified decomposition failure on an ordinary fixture with passing potency | Merge the coupled desks into one composite desk with a joint action; record the loss or infeasibility witness |
```