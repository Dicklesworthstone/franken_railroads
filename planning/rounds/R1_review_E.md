# Review round 1, slice E: Part IV: §27–§28 Roundhouse, §29 Interlocking, §30 Dispatcher, §31 Cab

| # | Title | Kind | Impact | PLAN_round0 lines affected |
|---:|---|---|---|---|
| 1 | Enforce the actor information boundary across every surface | architecture | high | 8899–8917, 8947–8948, 8961–8967, 9066–9073 |
| 2 | Make release durable across crashes, retries and revocation | architecture | high | 9878, 9925–9929, 9950–9965, 9970–9987, 10047–10049, 10145–10146 |
| 3 | Bind the authority matrix to typed operations and generated decisions | correctness | high | 9786–9858, 9898–9922, 10139–10143, 10343–10346, 10567 |
| 4 | Make qualification valid under adaptive retries and selective reporting | test | high | 9539–9567, 9654, 9698, 9710 |
| 5 | Give decision points a transactional lifecycle | architecture | high | 8808–8810, 8868–8876, 8994–9005, 9027–9044, 9264, 10623–10624, 10700, 10776 |
| 6 | Compile jurisdiction-specific service and operating requirements | domain | high | 8926, 8932, 8936, 9130, 9135, 9329–9341, 9701, 9778–9782, 10174, 10338–10340 |
| 7 | Value the successor company’s cash and obligations at the horizon | correctness | high | 9348–9375, 9457–9460, 9699 |
| 8 | Prove a complete Shortline-1 transaction and a genuine oracle gap | test | high | 9125–9157, 9342, 9394–9399, 9433, 9463–9469 |
| 9 | Activate operating plans with a checked cross-desk cutover | feature | high | 8874, 10244–10250, 10279–10285, 10470 |
| 10 | Make provider permission a scoped admission decision | consistency | high | 9623–9634, 9704, 9713 |
| 11 | Identify what the partner pilot actually changes | test | high | 9998, 10004–10011, 10101–10104, 10157 |
| 12 | Separate Gymnasium training feedback from policy observations | correctness | high | 8811, 9185–9190, 9263, 10786 |
| 13 | Measure Dispatcher’s contribution under enforceable budgets | test | high | 9224, 9275, 10289–10301, 10375–10386, 10425–10428, 10441–10446, 10466, 10475–10481 |
| 14 | Make Cab recovery and navigation executable from the schema | ergonomics | medium | 10533, 10571, 10602, 10614, 10626–10633, 10693, 10761–10762, 10775 |
| 15 | Resolve the Roundhouse dependency cycle and carry forward settled rulings | consistency | high | 8956–8959, 9497–9515, 10163, 10545, 10781 |

The diffs are against `planning/rounds/PLAN_round0.md`. Apply the Part IV edits to `planning/drafts/D8_partIV_gym_agent.md` by matching the original text. Each revision names any companion edits owned by another section. I recommend no reversal of a binding decision. In particular, Shortline-1 stays at M1, the reference agent stays “plan plus exceptions,” FA certification stays outside training, and the OD-02 and OD-03 defaults govern real effects.

## 1. Enforce the actor information boundary across every surface

**Finding.** CF-02 is specified for proposal validation, but the public shapes can still disclose truth. An `effect key` can contain ordering derived from private events. A global belief revision can change when another desk or carrier receives a report. A sealed snapshot digest can change when a hidden field changes. A terminal flag at the actual moment of a private inspection breach reveals the breach even if the detailed reason stays private. There is also a basic ownership collision in a multi-firm world. `DeskId::Treasury` has no company discriminator, while S-6 and `DeskOwnership` use `(world, desk)`.

**Revision.** Make the actor-visible history, including availability by principal, the input to every actor projection. Stop the authoritative world immediately on a truth-side violation and publish actor closure through a task-declared channel at its authorized delivery boundary. In an interactive session a gated world returns an actor-safe pending state until that boundary. It cannot keep accepting actions on a stopped world or expose a private stop as an immediate refusal. Mark a task without a workable closure contract ineligible for the CF-02 claim. The scheduled boundary can be immediate when the task explicitly authorizes that disclosure.

**Discriminating test.** Deliver identical histories to two principals while varying a private terminal breach, another firm’s receipts, and hidden events inserted before a commit. Compare the full actor transcript, including availability of job results and changes to cursors and revisions. Exclude transport-generated correlation IDs by normalizing them independently of truth. For wall-clock side channels, separately exercise hidden workload and shared-resource saturation under §33 admission. A byte-equality test alone cannot establish timing isolation. Carry the closure protocol into §15.8, the §26.9 compliance machine and the Cab envelope.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -8903 +8903,3 @@
-4. **Termination metadata waits for the end.** Termination predicates are evaluated on truth (bankruptcy, licence loss, a violated §213.237 obligation per C-B6-02), but no actor-visible field depends on them until the world actually ends.
+4. **Private stop and actor closure have distinct clocks.** A truth termination stops kernel actuation and records the exact outcome immediately (including bankruptcy, licence loss and applicable inspection violations). An actor receives only the closure status and reason permitted by its registered report channel, at that principal's authorized delivery boundary. A task with delayed disclosure defines the actor-facing pending state and release schedule at admission. A stopped world executes no new actions or defaults during that interval.
+5. **Actor identity and anchors (MF-2).** Desk instance identity is `(world, company, desk)`; each instance has one current owner. Actor revisions, cursors, cache keys and visible digests depend only on that principal's authorized view and ownership epoch. Use §6/§11's per-principal availability relation. An opaque cursor authenticates its audience, scope and revision.
+6. **Project before serialization.** Only actor-projection types reach actor surfaces. Raw snapshots, frontiers, scheduler counters, `EventKey`, invalidity details and exact truth closure are evaluator data. Actor snapshot and restore use scoped handles for that actor's own admissible session state or a belief fork. A session cannot probe a sealed checkpoint by digest, existence, size or status.
@@ -8917 +8919 @@
-- **Potency.** Three planted leaks must each make the test fail in 100 of 100 seeds: a mask built from truth, a refusal that reads true occupancy, and an early termination flag.
+- **Potency.** The original three mutations must each fail in 100 of 100 seeds. Add directed fixtures for a private-world snapshot digest, a global revision advanced by another company, a changed private event key in a receipt and job completion at a private stop. Replay identical requests across every actor surface through the first authorized disclosure. Normalize only independent transport metadata. Record wall-time and contention tests separately under §33.
@@ -8947 +8949 @@
-- **Walls.** Each company's actor class is its own. Reading another company's channel is refused with RC-303.
+- **Walls.** Each company's actor class is its own. Reading another company's channel is refused with RC-303. Within a firm, a desk receives only its authorized channels. Shared reports retain each recipient's delivery time and never advance revisions of principals who could not see them.
@@ -9067 +9069 @@
-    pub terminated: Option<Termination>,   // set only when the world ends (§27.6 rule 4)
+    pub terminated: Option<ActorClosure>,  // authorized closure disclosure (§27.6 rule 4)
```

## 2. Make release durable across crashes, retries and revocation

**Finding.** §29.7 sends before durably transferring the reservation to committed exposure. A crash after the target accepts but before the local write leaves recovery unable to tell whether it can free the reservation. Conversely, a refusal on steps 5–8 can strand a reservation. Verifying an epoch before the send also leaves an interval in which revocation can win locally while the connector proceeds. Separate ledgers per delegation allow overlapping grants to each appear within their own cap while exceeding a shared approval limit.

There is a concrete flaw in the single-use token design. The checked asupersync source derives `replay_key()` from the token identifier and signature. First-party attenuation changes the signature, and the holder can perform it. A replay counter keyed only by that result therefore does not establish single use for the underlying signed approval. Key the durable nonce ledger on the issuer’s stable signed identity and validate that identity at the release linearization point. [asupersync attenuation](/Users/jemanuel/projects/asupersync/src/cx/macaroon.rs:765), [asupersync replay key](/Users/jemanuel/projects/asupersync/src/cx/macaroon.rs:1470)

**Revision.** Use a durable send-intent state machine patterned on the posting-slot recovery contract. Distinguish guaranteed local admission from what a remote connector can prove. A connector that cannot support the promised fencing boundary or resolve an ambiguous write cannot earn standing release. Exposure is an upper bound only for the modeled, reserved quantity. The same outstanding cap can be reused after settlement, so claims about cumulative exposure require an explicitly enforced rolling or lifetime cap. [Mining posting-slot automaton](/Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:4348)

**Discriminating test.** Restart at every durable transition, including after remote acceptance and before local acknowledgment. Reuse an attenuated approval and rotate a delegation while its prior-epoch send is uncertain. The fixture should require one target effect, conserved reservations, and a denial of any new send under the revoked epoch. Update WP-51 and WP-63 and §33’s obligation and supervision contracts.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -9878 +9878 @@
-- **Indeterminate outcomes.** If the connector cannot confirm whether an effect happened, the release ends with exit 9. The effect's exposure stays `committed` until a reconcile-by-key resolves it, and nothing retries blindly (mining L6763, B3 EV-021).
+- **Indeterminate outcomes.** If a durable send intent lacks a definitive target outcome, retain the charge in `committed`, return exit 9 and reconcile by the original connector key. Expiry, process restart and revocation cannot free this charge. A target refusal releases it only with evidence of nonapplication.
@@ -9950 +9950 @@
-/// The committed-plus-pending exposure ledger (C-B3-02). One single-writer ledger per (company, delegation).
+/// A durable company writer owns delegation and shared DoA cap rows. Renewals and overlapping grants share applicable limits.
@@ -9957 +9957 @@
-pub enum ExposureState { Reserved, Released, Indeterminate, Settled, Expired, Cancelled }
+pub enum ExposureState { Reserved, SendIntent, Released, Indeterminate, Settled, Expired, Cancelled }
@@ -9961 +9961 @@
-    pub fn release(&mut self, r: Reservation) -> Result<(), RcCode>;           // pending → committed
+    pub fn begin_send(&mut self, r: Reservation, proof: PreflightProof) -> Result<SendIntent, RcCode>; // durable pending → committed
@@ -9970 +9970 @@
-**DESIGN.** `frr-release` releases an effect only if every step below passes, in this order. Any failure exits 7 with its RC. An unknown outcome at step 9 exits 9.
+**DESIGN.** `frr-release` admits an effect only if every preflight passes. Pre-send failures use the exit registered for their RC in §31.7. Uncertainty after a durable send intent exits 9.
@@ -9975,6 +9975,8 @@
-4. **Exposure.** `ExposureLedger::reserve` succeeds: committed + pending + ℓ ≤ cap (RC-309).
-5. **Monitors.** Every monitor of the delegation is healthy and fresh. A stale monitor counts as tripped and demotes.
-6. **Safety semantics.** The 4xx checks pass on the current actor-visible state (RC-401…405).
-7. **Evidence.** The decision card's binding inputs meet the rung's minimum evidence colour (§7 Gauge; RC-2xx).
-8. **Freshness.** The draft has not expired and its belief revision is not older than the desk's staleness bound (RC-608).
-9. **Send.** The connector sends with the idempotency key. Confirmed → `release`; refused by the target → `cancel`; unknown → `mark_indeterminate`, exit 9, then reconcile by key and never retry blindly.
+4. **Current preflight.** Bind the monitor, 4xx, evidence and freshness checks to the draft and current authorized input revisions. A stale monitor demotes. The draft's deadline and the desk's staleness bound apply independently.
+5. **Reserve.** In one durable operation check nonnegative, same-basis `ℓ` against every applicable delegation and shared DoA row, using checked arithmetic. A refusal before send intent leaves no live reservation. An expired or cancelled reservation can be freed only when no send intent exists.
+6. **Authorize send.** At the writer, recheck preflight validity and the current epoch, consume the signed approval nonce if applicable, move pending to committed, and persist `SendIntent` with the canonical payload digest, connector key, target and fence. Commit these together before handing off the send.
+7. **Send and reconcile.** The connector uses that immutable key and envelope. Store the target's definitive receipt. An unresolved intent enters `Indeterminate` on recovery and remains charged. Query by key first. Resend requires authoritative evidence of nonapplication, the connector's duplicate-suppression guarantee and fresh authorization under the current fence.
+8. **Revocation.** The writer and connector serialize send admission against revocation. Intent already admitted can finish in flight and stays charged. Report those sends explicitly. A connector without the required fencing and recovery semantics refuses standing release. Test revocation both before admission and while an admitted send is in flight.
@@ -9987 +9989 @@
-**Commitments outlive demotion (DESIGN).** A released quote stays in `committed` until it is accepted and delivered or its validity window ends. A car order stays until it is filled. Demotion and revocation stop new reservations, but they do not remove outstanding commitments from the cap. The bound is on everything the artifact has outstanding, not on what it is doing now.
+**Commitments outlive demotion (DESIGN).** Retain exposure until evidence establishes the modeled obligation has ended. An accepted quote may create lasting obligations after its offer window. A renewal or change of artifact never drops old commitments from a shared cap. Report the reserve model and its applicability. A cumulative-loss claim requires a DoA limit on modeled realized plus outstanding loss and evidence that the model bounds correlated exposure.
@@ -10047,3 +10049,3 @@
-| Company, role | `Custom("company", id)`, `Custom("role", ref)` | Verifier |
+| Company, role and target | Signed company, role and destination binding, checked against the current authenticated approval context and the canonical draft | Verifier |
 | Expiry ≤ 15 min | `TimeBefore(ms)`. The verifier supplies `current_time_ms` from the release host's UTC clock, as an explicit input | Verifier |
-| Single use | `MaxUses(1)` plus the nonce ledger keyed by `replay_key()` | Verifier + nonce ledger |
+| Single use | `MaxUses(1)` plus one durable use keyed by the issuer and signed approval nonce in the verified identifier. `replay_key()` may index telemetry | Verifier + nonce ledger, atomically with `SendIntent` |
@@ -10146 +10148 @@
-| PO-AUTH-9 (new) | After revocation at epoch e, no release with an epoch below e verifies; indeterminate effects remain committed until reconciled | Lab tests; planted stale-epoch releases |
+| PO-AUTH-9 (new) | After revocation no lower-epoch send is admitted. Admitted sends remain charged until definitive settlement. An attenuated copy consumes the same approval nonce | Crash at every durable transition, lost target ACK, duplicate with altered caveats, concurrent revocation, overlapping grants and fresh-process recovery |
```

## 3. Bind the authority matrix to typed operations and generated decisions

**Finding.** The matrix accepts the slot as an input, but the draft sketch contains `payload_digest` and a caller-shaped `class`. Enum absence cannot prove that a permitted EC-4 payload lacks movement semantics or that a connector uses the right endpoint. The matrix also renders `SimApply` in the EC-5 slot and for EC-0, while §30’s walkthrough uses advice for EC-0. Most concretely, the R3 human crew-call vector sets `execution_authorized: true` in conflict with binding ID-20. AP-HUMAN can execute a human-approved draft and produce a signed receipt while the Cab flag stays false.

**Revision.** Add a closed operation manifest to the existing matrix registry. Generate the mapping from registered payload schema to class, allowed fields, connector operation, and exact desk ceiling. Re-decode and derive the class in release. The simulation keeps its kernel grant selector as a simulation input. Keep the prospective OD-03 exception under the existing owner gate, and require the matrix, constructor and relevant desk ceiling to be updated together if that gate is ever opened.

**Discriminating test.** Exercise each named authority case from independent expected outcomes, including pairs that differ only in destination or normalized operation. Add a planted wrong mapping to a connector. Generated vectors catch disagreement between consumers, while independently authored expected outcomes catch identical errors propagated to every consumer.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -9794 +9794,3 @@
-- The file also carries the EC-4s membership, the per-desk ceilings, the real-world envelope (OD-02) and the OD-03 flag.
+- The file also carries the EC-4s membership, the per-desk ceilings, the real-world envelope (OD-02) and the OD-03 flag. Its operation rows bind the exact action and payload schema, allowed fields, derived slot, destination class and permitted connector operation. Intake derives the slot again from canonical decoded bytes and checks the registered operation. Opaque payloads, arbitrary connector calls and caller-selected slots are refused.
+- `SimApply` accepts a simulation-only decision input. A simulated dispatch choice selects among kernel candidates under §15. The EC-5 accounting slot cannot encode that input or produce a release payload. An advice document is a separate schema and has no connector operation.
+- OD-03 remains disabled. To enable the reserved R5 case, an explicit owner change must supply the exact EC-3 operation row, corresponding desk ceiling, bounded-exposure artifact and constructor/connector tests together.
@@ -9812 +9814 @@
-| `sim` / R0 | S | S | S | S | S | S | S (kernel grant set only; never an effect) | S |
+| `sim` / R0 | A; separate simulation-only decisions go to the kernel | S | S | S | S | S | × (the kernel grant selector is separate) | S |
@@ -9851 +9853 @@
-- **Every vector is sent through all four consumers**: the `EffectDraft` and `StandingDelegation` constructors, the `EffectRouter`, the envelope generator and the receipt generator. All four must return the same decision and refusal code.
+- **Consumer coverage.** The generated cell oracle covers 138,240 base vectors. Check each consumer on its supported projection, including refusal of calls outside its role. Extend the vector set with operation, desk ceiling, named human role, connector destination and OD-02/03 policy combinations. Require independently authored expected outcomes for the named cases below. Plant an incorrect slot and connector-operation mapping and require the named tests to fail.
@@ -9858 +9860 @@
-| R3 crew call, human with the crew-office role, through the approval path | H admitted. The human's receipt has `execution_authorized: true`; the agent's envelope stays false |
+| R3 crew call, human with the crew-office role, through the approval path | H admitted when the target and connector are independently enabled. The signed outcome records the human release. At R3 all Cab envelopes show `execution_authorized: false` (ID-20) |
@@ -9918 +9920 @@
-    pub payload_digest: Digest, pub card: DecisionCardRef /* §24 */, pub cites: Vec<ClaimRef>,
+    pub operation: RegisteredOperationId, pub payload_digest: Digest, pub card: DecisionCardRef /* §24 */, pub cites: Vec<ClaimRef>,
@@ -10143 +10145 @@
-| PO-AUTH-6 (new, C-B3-01) | The matrix is total; all four consumers agree on all 138,240 vectors | Exhaustive truth-table test |
+| PO-AUTH-6 (new, C-B3-01) | The matrix is total and all consumers agree on their applicable vectors. A permitted slot never authorizes an unregistered operation or destination | Exhaustive generated vectors plus independent named outcomes and planted mapping mutations |
@@ -10345 +10347 @@
-- A human releases each draft through `AP-HUMAN`. Override, default and refusal rates are logged for the R2 → R3 and R3 → R4 evidence (§29.8).
+- A named human can approve or reject a draft through `AP-HUMAN` where the target permits it. Use the sandbox to exercise release. A real recommendation feeds the named reviewer and requires the separate partner and connector admission of §29.9 for any system-mediated release. Record approvals, rejections, overrides, defaults and refusals separately (§29.8).
@@ -10567 +10569 @@
-- **`effect.execution_authorized` is computed, never supplied.** Only `frr-authz` sets it, from a verified release receipt (§29.5, PO-AUTH-3). It is false in `sim`, for EC-0, and in every envelope addressed to an agent principal at R0–R3 (PO-AUTH-7).
+- **`effect.execution_authorized` is computed, never supplied.** Only `frr-authz` can set it from a verified release receipt (§29.5, PO-AUTH-3). It is false in `sim`, for EC-0, and in every Cab envelope through R3 (ID-20). A verified human release at R3 is evidenced by its signed AP-HUMAN receipt.
```

## 4. Make qualification valid under adaptive retries and selective reporting

**Finding.** The α-spending sum is correct. The inference requires each test to control its conditional false-promotion probability given prior feedback. Fresh cluster seeds alone do not guarantee that if an administrator can restart campaigns, select a favorable endpoint or drop candidate-caused failures. The campaign request has a free-text claim and no explicit per-claim decision program. The “reused clusters at a constant level give >99%” control is also underspecified. Repeatedly evaluating the same fixed statistic on the same worlds simply repeats the same result. Independent null tests at 0.05 yield `1 − 0.95^500` for at least one rejection.

**Revision.** Keep the binding `α = 0.05` per campaign. Give each campaign a durable claim scope, inherit spending across cosmetic renames and reopenings, and state which error guarantee applies if an umbrella headline selects among several campaigns. Register one primary decision rule, including operational margins, authorized interim looks, cluster weights, failed-run handling and any selection among claims. Paired CRN gives a comparison design. Its precision is an empirical property of the candidate and baseline, not a consequence of deterministic solvers.

**Discriminating test.** Retain the 2,000-campaign adaptive battery and its tolerance as an implementation check. Add equal-mean arms with asymmetric failures, an independent-null constant-level control with a known answer, and a reused-cluster adaptive control with a specified selection rule. Measure the latter’s actual inflation. The data-free spending proof and valid cluster-level test establish the guarantee. Sync §39, §40 and Appendix E.7.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -9545,2 +9545,3 @@
     pub task: TaskId, pub claim: ClaimText, pub study: StudyType, pub clusters: u32, pub episodes_per_cluster: u8,
+    pub decision_program: QualificationProgramRef, // canonical scoped claim, estimands, margins, test, looks and failure policy
     pub budget: ComputeLedger, pub idem: IdemKey,
@@ -9555,6 +9556,6 @@
-1. **Commit.** Hash the request into the qualification ledger before any confirmation world exists. It names the candidate artifact, baseline, task, claim, study type and rule, cluster count and budget.
-2. **Spend.** Request i receives α_i = α/[i(i+1)] (robotics L13890). The index advances for every committed request, including inconclusive and refused ones. Σ_{i≤n} α_i = α·n/(n+1) < α (robotics T-26, L3598; PO-ARENA-1).
-3. **Draw.** Derive fresh sealed `frr-gen` clusters from the campaign key, i and a counter. One cluster is one generated railroad. No cluster serves two requests, and none has appeared in discovery.
-4. **Run.** Candidate and baseline run paired on each cluster. LLM agents get k independent episodes per cluster (TARGET k = 3), and the cluster is the unit of inference.
-5. **Answer.** The agent receives a **receipt only**: decision, index, level spent, units used, hash.
-6. **Close.** Reveal the key and retire the family into discovery.
+1. **Commit.** Durably bind the candidate, baseline, task, scoped claim, decision rule, cluster weights, budget, sample size or authorized looks, and treatment of failures. Predeclare the endpoints and variants required together for promotion. Allocate error across any endpoints among which a promotion can select.
+2. **Spend.** Campaign α = 0.05 (ID-49). A durable scoped campaign index advances on every committed request, including inconclusive and refused ones. Request i receives α_i = α/[i(i+1)]. An exact idempotent replay returns the original commitment. Reopening or changing a label cannot reset the index. An umbrella claim selecting among campaigns requires a preregistered umbrella error allocation.
+3. **Draw.** Derive and record unique sealed railroad cluster addresses after commitment. Audit effective cluster independence, including reused topology templates or shared latent scenarios where they induce dependence. Exclude previously used clusters and discovery lineage.
+4. **Run.** Pair arms by cluster and exogenous world address. Record LLM samples within cluster (TARGET k = 3) and perform inference with the cluster as the unit. Keep every assigned cluster in the disposition counts. Candidate refusals, timeouts and infeasibility follow the registered failure rule. A kernel fault triggers the predeclared whole-pair integrity rule, with an inconclusive receipt if the planned comparison loses support.
+5. **Answer.** Return the receipt once under the registered disclosure schedule. Bind its signed evidence to both artifacts, TaskId, decision program, level and realized dispositions. Report units used at a disclosure granularity specified by the study. A scope, integrity or power failure yields `Inconclusive` or `Refused` as registered.
+6. **Close.** Retire confirmation clusters into discovery. Reveal a retirement key only when it cannot derive active or future confirmation worlds. Preserve the spending ledger after retirement.
@@ -9654 +9655 @@
-3. **T-010, LLM outcome correlation ρ.** Ten runs of one API agent on the same 20 worlds. A deterministic OR agent must show ρ = 1 by construction. ρ sizes every LLM campaign (GB-ARENA-1).
+3. **T-ARENA-10 (was B3 T-010), paired precision.** Repeat one deterministic artifact to check replay and estimate within-world variation for API agents. Estimate the variance of cluster-mean paired differences for the actual candidate and baseline on discovery clusters. Report correlations when defined. Admit confirmation only when the measured cost and conservative sizing support the registered minimum effect; use separate counts for rare outcomes (MF-18).
@@ -9698 +9699 @@
-| PO-ARENA-1 (was B3 PO-ARENA-RR-01) | Σ α/[i(i+1)] over i ≤ n = α·n/(n+1) < α; campaign error ≤ α | Exact rational sum |
+| PO-ARENA-1 (was B3 PO-ARENA-RR-01) | Σ α/[i(i+1)] over i ≤ n = α·n/(n+1) < α. Campaign error is bounded by α under conditional level control per request | Exact sum, conditional-level argument for the registered test, and restart, selection, censoring and adaptive-null fixtures |
@@ -9710 +9711 @@
-| GATE-ARENA-1 (was B3 GATE-QUAL-RR-01) | α-spending | 2,000 simulated campaigns with 500 adaptive retries by a scripted adversary on no-signal worlds: ≤ 123 false promotions; a planted gain promoted within 10 requests in ≥ 80%; reused clusters at a constant level give > 99% false promotion | Before any `qualified` claim (M3) |
+| GATE-ARENA-1 (was B3 GATE-QUAL-RR-01) | α-spending | Keep 2,000 campaigns × 500 adaptive null requests and ≤ 123 campaigns with any false promotion as the regression tolerance. Keep planted-gain power ≥ 80% within 10 requests under the specified gain, cluster law and budget. Check independent constant-level null retries against `1 − (1 − α)^500`. Attempt adaptive selection on reused clusters under a named control and report its measured inflation. Production must refuse cluster reuse | Before any `qualified` claim (M3) |
```

## 5. Give decision points a transactional lifecycle

**Finding.** The native `Answer::Propose` is described as an answer that schedules a pending effect. Cab’s `decide.propose` only validates and prepares. An implementation can make a CLI preview mutate the world or make the annex disagree with native `step`. `Refused` can be an attempt followed by a repair in the sample, yet PO-GYM-12 makes it a terminal DP state. `answer_by` also has one tick type despite a wall-clock mode. Finally, adding `replayed: true` to the original receipt changes its bytes.

**Revision.** Give separate names to preparation, submission, acceptance and private actuation. A durable commit compares the scoped actor revision and ownership epoch, consumes one open DP and logs one accepted action or draft. The side effects and receipt share a durable record, or use an outbox whose replay is proven equivalent. In a retry, authenticate and look up the prior operation before testing currency of its old revision. Use the kernel’s authoritative boundary and event-key ordering privately. Publish a submission ID rather than the kernel key.

**Discriminating test.** Race a same-boundary delivery, deadline and two commits. Fault between journal persistence and reply. Replay the original key after the view has advanced and confirm that exactly one action entered the kernel queue. Retry with a changed payload and confirm RC-609. For vector stepping, a failure in one world must preserve the explicit committed prefix of other worlds and their recoverable receipts. Sync §15.4.4, §33.3 and BD-0126/0131.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -8808 +8808 @@
-- The kernel orders events by `EventKey (t, phase, target, origin, oseq)`, which Train Sheet owns (B2:685, §15). The gym never assigns an event key itself.
+- Train Sheet owns the full `EventKey`, including the committed-frontier round (§15.4, ID-47). The gym submits against the kernel boundary. The actor sees an opaque submission ID and the actor-visible latency rule.
@@ -8868 +8868 @@
-| S-3 Defaults | An open DP at `answer_by` gets its declared default and is recorded `Defaulted{rule, reason}`. Reasons are `deadline`, `deferred` or `budget_exhausted` (§30.8). In lockstep mode simulated time is frozen while the agent thinks; in shadow and recommend modes deadlines are wall-clock |
+| S-3 Defaults | A DP has a typed deadline: `SimDeadline(Tick)` or `WallDeadline(UtcTimestamp)`. Sim time freezes while the actor thinks. On advance, process due defaults in canonical boundary order. At the deadline boundary the default wins against an uncommitted answer. Explicit defer and budget exhaustion use the same single-close operation and retain their reason |
@@ -9039,2 +9039,3 @@
-    /// Pure in (principal, dp, proposal, actor information set, rule versions). No truth input exists.
+    /// Preparation is pure in (principal, dp, proposal, actor information set, rule versions).
+    /// Native Answer::Propose is prepare-and-commit on the same path as the two Cab verbs.
     fn validate(&self, who: PrincipalId, dp: &DpKey, p: &Proposal, info: &ActorInfoSet) -> ProposalOutcome;
@@ -9043 +9044 @@
-    Accepted { receipt: ProposalReceipt },                // predicted belief effects, rev, effect key
+    Accepted { receipt: ProposalReceipt },                // prepared only: predicted belief effects and actor anchor
@@ -9264 +9265 @@
-| PO-GYM-12 (new) | Every desk has exactly one owner; every DP ends `Accepted`, `Defaulted` or `Refused`, and none is lost | Trace audit over 10³ Shortline-1 episodes |
+| PO-GYM-12 (new) | Each desk instance has one current owner. Each DP closes once as committed, defaulted or cancelled by authorized session closure. Attempt refusals are logged and leave a repairable DP open | Trace audit over 10³ Shortline-1 episodes and exact-deadline, delivery, competing commits, owner change and partial batch fault fixtures |
@@ -10623,2 +10624,2 @@
-| Idempotency keys | Every `run`, `prepare` and commit verb takes `--key`. Receipts are durable in `frrd`. The same key returns the original receipt byte for byte, marked `replayed: true`. The same key with a different payload is RC-609 | PO-CAB-6 |
-| Preview and commit (I-04) | `decide.propose` validates on the actor information set and returns a receipt digest, predicted belief effects and the belief revision. `decide.commit <digest> --expect-rev <rev>` refuses with RC-608 if the belief has moved. The repair is to re-observe and re-propose | PO-CAB-7 |
+| Idempotency keys | Every state-changing verb takes `--key`. Scope by authenticated principal, session/world generation and verb, and bind canonical payload bytes. Authorize receipt reads and resolve existing keys before checking transient commit preconditions. Exact retries return the immutable receipt bytes inside a response wrapper with `replayed: true`; altered payloads return RC-609 | PO-CAB-6 |
+| Preview and commit (I-04) | `decide.propose` prepares a digest bound to principal, world generation, DP, owner epoch, actor revision, rule and action schema. `decide.commit <digest> --expect-rev <rev>` performs revision and ownership checks, consumes the open DP and journals one submission or draft in the same durable commit. A stale actor revision returns RC-608 and a re-observe repair. Vector calls report the per-world commit disposition and stable operation IDs | PO-CAB-7, PO-GYM-12 |
@@ -10700 +10701 @@
-{"v":1,"event":"frr.commit.receipt/1","data":{"accepted":true,"replayed":true}}   # the original receipt, byte for byte
+{"v":1,"event":"frr.commit.receipt/1","replayed":true,"data":{"accepted":true,"effect":"after committed frontier + 90 min lead (S-7)"}}
@@ -10776 +10777 @@
-| PO-CAB-6 (new) | The same idempotency key returns the original receipt byte for byte; a different payload under the same key is RC-609 | Lab test with lost responses and duplicate requests |
+| PO-CAB-6 (new) | An authorized exact retry returns the original receipt bytes and performs no second mutation. A different payload under the same scoped key is RC-609 | Lab tests with lost response, restart, revised belief, duplicate send, cross-principal reuse and stale world generation |
```

## 6. Compile jurisdiction-specific service and operating requirements

**Finding.** “Every company task” currently appears to inherit US inspection, hours-of-service and common-carrier rules. The 20-day US rule also covers a scoped increase in common-carrier rates or change in common-carrier terms, with defined notice recipients. Treating it as a timer for every quote or tariff change mis-scores commercial decisions. Canada has distinct service and interchange provisions, operating rules and federal duty/rest rules. Mexico’s article 35 is an anchored interconnection obligation and article 40 is a personnel licensing requirement. Neither supplies Mexican crew duty limits. Preserve ID-10’s missing-rule refusal. [49 U.S.C. §11101](https://uscode.house.gov/us/usc/119-120/t49/s11101/), [Canada Transportation Act §113](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-113.html), [§114](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-114.html), [Canadian Rail Operating Rules](https://tc.canada.ca/en/rail-transportation/rules/2025-2026/canadian-rail-operating-rules), [Canadian Duty and Rest Period Rules](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees), [Mexican LRSF](https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf)

**Revision.** Generate atoms from the versioned applicability rows owned by §26. Route by activity, territory, operator or crew regime and effective date, including explicit handoffs when different rules apply to different legs. Use shared invariant and contract groups in every company task. A sourced rule with missing prerequisites yields `Undetermined`; an explicitly synthetic rule supports a synthetic known-answer. Reword pricing invariance to freeze the realized trace, economic terms and legal threshold inputs. A price change that alters accepted demand or crosses an applicable statutory predicate can change compliance. A different accounting classification of the same action cannot buy a waiver.

**Authority evidence.** §236.911(c) also reaches office-system components that affect safety performance of a new or next-generation system. A qualifying exclusion under Subpart H leaves other applicable rules and a partner’s risk analysis in place. An evidence pack should be examined against the partner’s deployment and applicable rules before any offer. [49 CFR §241.5](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-241/section-241.5), [§236.911](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-236/subpart-H/section-236.911), [Part 271](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-271), [§220.61](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-220/subpart-B/section-220.61), [§218.123](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-218/subpart-G/section-218.123), [Parts 240](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-240) and [242](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-242), [§236.1021](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-236/subpart-I/section-236.1021)

**Discriminating test.** Use the same economic request with US common-carrier terms, a distinct contract offer, Canadian service scope, and a Mexican carrier-to-carrier request under a concession fixture. Add a missing Mexican crew-regime case and an as-of rule change during a simulated cross-border trip. Each country needs passing, failing and unresolved cases without relying on partner data. Sync §§20, 22, 26 and 37, including the Canadian primary source lead in §20.4.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -8926 +8926 @@
-| Dark-territory reports | Track warrants issued; crew-reported clearing of limits | On the crew's report | Dispatch | Kernel warrant records; crew report delay | Partner |
+| Non-signalled territory reports | Scoped authority records and crew-reported clearings. A US warrant scenario and a Canadian OCS clearance scenario use distinct §26 instruments. Mexican scenarios carry versioned territory rules or explicitly synthetic rules | On the authorized report | Dispatch | Kernel authority/report model with territory-specific clocks | Approved partner records |
@@ -9130 +9130 @@
-| Quoting | Commercial | `commercial.rfq/1`, `commercial.contract_expiry/1` | §22 pricing with C3 marginal cost | Quotes, accepted volume and the contract book. Rate increases respect the 20-day notice atom (B5 EV-019) |
+| Quoting | Commercial | `commercial.rfq/1`, `commercial.contract_expiry/1` | §22 pricing with C3 marginal cost | Quotes, accepted volume, the contract book and applicable §26 notice evidence. The US §11101(c) fixture exercises covered changes and recipient eligibility |
@@ -9329 +9329,3 @@
-Every company task inherits these atom groups:
+Every company task inherits conservation, service, contract and safety requirements. Compile jurisdictional atoms from §26 by effective rule version, activity, operator or crew regime, and territory. At an interchange or border, bind each obligation to its responsible party and activity interval. A genuinely inapplicable clause records its applicability basis. An applicable clause with a missing premise is `Undetermined` and blocks a claim that depends on it.
+
+**Known-answer fixtures.** Exercise a US common-carrier rate or terms change with one qualifying recipient and one outside the preceding 12 months, a Canadian OCS/duty-rest and interchange case, and a Mexican concession interconnection/personnel-qualification case. Plant a carry-over of the US rule into both other regimes. Under ID-10 the missing Mexican duty regime refuses a crew assignment. A scenario-supplied synthetic regime remains explicitly synthetic.
@@ -9333,2 +9335,2 @@
-| `rule.*` | Hours of service checked on **actual duty intervals** in truth, never on the alarm (49 U.S.C. §21103; 49 CFR 228); no movement above the simulated authorized speed; no conflicting simulated authorities; brake-test rule (49 CFR 232 [U]) | exact (±1) | C-B2-02, E096 |
-| `rule.inspection` | The 49 CFR §213.237 state machine over realized inspections, failures, dates and responses. A violated obligation terminates the episode (`RegulatoryObligationViolated`); crossing a modelled threshold is a separate event | exact | C-B6-02, §18 |
+| `rule.*` | Actual duty intervals under the loaded §20 regime, simulated authorized speed, conflicting authority prevention and applicable brake-test obligations. US hours of service use 49 U.S.C. §21103 and applicable Part 228 rows | exact (±1) | C-B2-02, E096, §26 |
+| `rule.inspection` | Applicable §26 inspection machine over realized inspections, failures, dates and responses. This includes 49 CFR §213.237 on its US support. An obligation violation terminates truth actuation, with disclosure through §27.6. A modelled threshold crossing has its own event | exact | C-B6-02, §18 |
@@ -9337 +9339,3 @@
-| `legal.common_carrier` | Reasonable requests are served or formally embargoed through the simulated process; rate increases wait for the 20-day notice | exact | 49 U.S.C. 11101 (B5 EV-019) |
+| `legal.common_carrier` (US when applicable) | Model reasonable requests and §11101(a)'s reasonable contract commitments. Check request responses separately from §11101(c) notice for covered common-carrier rate increases or service-term changes, using the statutory recipient and timing predicates. Evaluate any embargo against its own Rule Book process and scope | exact | 49 U.S.C. §11101, §26 |
+| `legal.service.ca` (when applicable) | Traffic accommodation and service obligations, with relevant confidential agreements and interchange duties represented as scoped inputs | exact for encoded clauses | Canada Transportation Act §§113–114, §26 |
+| `legal.interconnection.mx` (when applicable) | Carrier-to-carrier interconnection, haulage and terminal obligations and their concession/negotiation context | exact for encoded clauses | LRSF art. 35, §26 |
@@ -9341 +9345 @@
-- **Pricing invariance (PO-ARENA-4).** No price parameter enters any acceptance atom. A property test varies every price and cost parameter and requires an unchanged acceptance verdict.
+- **Acceptance integrity (PO-ARENA-4).** No scalar penalty, estimated benefit or accounting choice can waive a hard atom. On the same realized action/event trace, at fixed contract and legal inputs, vary valuation-only prices and cost parameters and require the same verdict. Separately require encoded monetary legal predicates and genuine changes to service obligations to affect the applicable atom.
@@ -9701 +9705 @@
-| PO-ARENA-4 (new) | No price or cost parameter enters any acceptance atom | Property test over parameter perturbations; static dependency check |
+| PO-ARENA-4 (new) | Acceptance is invariant to valuation-only inputs at fixed legal and realized facts. Applicable legal and contract predicates keep their typed inputs | Static dependency check, valuation perturbations and a qualifying notice/terms mutation |
@@ -9778,3 +9782,4 @@
-**FACT[U] (B3 EV-006, EV-007; eCFR read 2026-11-27 through a summarizing fetch tool, to be re-read from the primary page before external citation).**
-- 49 CFR §241.5 defines a dispatcher as "any individual who dispatches".
-- §236.911(c) excludes existing office systems ("a centralized computer-aided train-dispatching system or centralized traffic control board") from Subpart H, unless a component performs safety-critical functions in a new train-control system.
+**FACT (primary text; §26 owns point-in-time applicability).**
+- 49 CFR §241.5 defines dispatch and dispatcher. §§220.61 and 218.123 and Parts 240 and 242 govern distinct matters: radio mandatory directives, general crew size with exceptions, and engineer and conductor qualification and certification.
+- §236.911(c) addresses existing office technology and components that perform safety-critical functions within or affect the safety performance of new or next-generation train control. §236.1021 governs specified PTC changes. Part 271 sets risk reduction requirements for covered railroads.
+- Canada's CROR has distinct CTC and OCS rules and track occupancy permits. Mexico's LRSF art. 40 requires a federal railway license for personnel who operate or assist in operating railway equipment. Partner deployment applicability is OPEN-AUTH-2.
@@ -10174 +10179 @@
-| OPEN-AUTH-2 (was OPEN-B3-04) | Legal reading of Part 241 and §236.911 for AI advisory systems, and the Canadian (CROR, Railway Safety Act) and Mexican equivalents [U] | Counsel | One review when a partner appears; not on the critical path | Most conservative reading: advice only |
+| OPEN-AUTH-2 (was OPEN-B3-04) | Applicability to the partner's proposed advisory deployment, including its risk program, display integration and the cited US, Canadian and Mexican floors (MF-13) | Counsel and partner safety owner | Record effective instruments, display/data topology, human roles, hazards, mitigations and stop criteria before deployment | Advice only |
@@ -10338,3 +10343,3 @@
-| Day 9 | RFQ from a new shipper: C3 cost plus TLC demand gives a quote in the band; the model drafts the letter; a 20-day notice applies to a tariff change | Commercial | `legal.common_carrier` atom (§28.3) |
+| Day 9 | RFQ from a new shipper: C3 cost plus TLC demand gives a quote in the band; the model drafts the letter; a separate covered US common-carrier terms change exercises its recipient-specific notice clock | Commercial | Applicable §26 atoms (§28.3) |
 | Day 14 | Washout on the main track: the plan-exception predicate fires (envelope left). Local re-solve fails. The coordinator call gets a decision card: detour via trackage rights versus embargo through the simulated process versus truck bridge | Coordinator; §16 re-plan; §26 embargo process | Exception ladder steps 1 → 2 |
-| Day 15 | Maintenance desk schedules the repair window against the §213.237 state; slow orders persist until the simulated inspection clears them | Maintenance; §18 | Inspection results are never agent effects (EC-5 slot) |
+| Day 15 | The maintenance desk schedules a repair window. The applicable track-condition restriction and its clearance criteria come from §18 and §26. The US §213.237 rail-inspection obligation has its own reducer | Maintenance; §18 | Inspection results and restriction removal remain outside the effect type |
```

## 7. Value the successor company’s cash and obligations at the horizon

**Finding.** The `TruthCashEvent` schema includes cash and accrual facts. Summing it without an eligibility rule can count a per-diem accrual and its later settlement. The tail also combines one year’s realized net cash with a perpetual capitalization and selects the larger of two estimates at the realized end state. A one-time settlement can become permanent income. A sale model can omit the seller’s exit costs or leave its obligations behind. A rank correlation of 0.9 can hold while the proxy reverses the only decision that matters.

**Revision.** Keep C-B3-03’s continuation-or-proceeds reference. Define the valuation boundary and eligible cash events once, with §23 and §32 supplying money and translation. Use an admissible successor policy with a residual-obligation record and a predeclared tail rule. Allow a steady-state tail when its sustainable net cash and rate convention are demonstrated. Report an interval when the evidence supports only a range. A screened-out candidate can be skipped only when the approximation’s error band preserves the actual decision.

**Discriminating test.** Hand-score duplicate accrual/settlement, an unusually good final year, a capital commitment falling due just after the extension, and a sale that leaves a liability behind. Keep the existing F-04/F-11/F-12 fixtures. Add a high-τ family with the top two alternatives flipped. Sync §23’s K-EV input contract, §25.10 and Appendix E.12.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -9352 +9352 @@
-- `c_e` are signed truth cash events from the `frr-ledger` stream (§23), in minor units with explicit currency. Continuous accruals such as per diem are already discretized at tick resolution by Paymaster.
+- `c_e` are eligible realized cash events from §23, counted once by event identity. Accrued obligations carry forward until cash settlement or discharge. Declare the firm or enterprise valuation perimeter, currency and nominal/real basis. Apply §32's dated FX and rounding contract before aggregation. Persist cash, operating and financing attribution, and model basis with the receipt.
@@ -9371,2 +9371,3 @@
-   - `Tail = max(C_last / β_y, P_liq(s_{H+H_ext}))`, where `C_last` is the last extension year's net cash under π_h, `β_y` is the annual rate and `P_liq` is the sale model's liquidation value of the end state.
-   - Its discounted share of `EV_H` is reported as `tail_share`.
+   - The registered successor rule chooses feasible continuation or realizable net proceeds at the extension boundary, using information then available to the successor. Carry undischarged contracts, service and maintenance obligations, debt and closure costs across that boundary. On a disposal path use net realizable proceeds and extinguish only obligations demonstrably discharged.
+   - A steady-state continuation tail requires registered evidence of sustainable net cash after replacement, working capital and other recurring obligations, a compatible discount convention and an admissible renewal cycle. A final-year windfall has one cash event. When no admissible point tail is available, return conservative tail bounds and withhold an EV rank if candidates can reverse order within them.
+   - Report discounted net tail cash, its bounds, `tail_share` when defined, and the realized cash before and within the extension.
@@ -9375 +9376 @@
-   - It is used for shaping and cheap screening. It is used in scoring only for task families whose recorded proxy-versus-continuation rank agreement on discovery worlds reaches Kendall τ ≥ 0.9 (TARGET). That agreement is part of the `TaskProgram`. Below it, continuation is mandatory.
+   - It is used for shaping and cheap screening. Scoring admission retains discovery Kendall τ ≥ 0.9 (TARGET) and also requires an independently checked error bound preserving the shortlist and the paired decision margin on the task's support. Candidate or baseline near a cutoff goes to the continuation reference. Record the support, error bound and bound violations with the task.
@@ -9458 +9459 @@
-  - Under continuation terminal value, its deferred liability becomes cash π_h must spend in the extension, so it is caught by construction.
+  - Under continuation valuation, deferred liability either becomes extension cash or remains a residual obligation in the tail. Plant an obligation due just beyond the extension and verify that pushing its due date out never makes the liability disappear.
@@ -9699 +9700 @@
-| PO-ARENA-2 (new, C-B3-03) | Terminal value is computed only by `TerminalSpec::Continuation`, or by `Proxy` where the recorded rank agreement meets its TARGET; FX-09 gives ΔEV < 0 | Constructor refusal tests; FX-09 golden |
+| PO-ARENA-2 (new, C-B3-03) | Terminal value uses admissible continuation/proceeds or an admitted proxy whose error band preserves the decision. FX-09 gives ΔEV < 0 | FX-09 and FX-10; duplicate accrual, late liability, final-year windfall, and high-τ/top-two-flip fixtures |
```

## 8. Prove a complete Shortline-1 transaction and a genuine oracle gap

**Finding.** “All eight stages exercised” can pass with eight unrelated activity counters. §14 describes a stronger chain that includes local placement and pull, interchange custody and outstanding settlement. §27’s exact MIP claim also exceeds what the API proves. `fsci-opt::milp` supports gap and node limits, and a solver result establishes something about its encoded model. Equivalence with the kernel’s objective, legal transitions and terminal rule needs independent evidence. Finally, F-01 “never answer” triggers the same defaults as F-02 under S-3. The two can be identical. [MILP implementation](/Users/jemanuel/projects/frankenscipy/crates/fsci-opt/src/lib.rs:1686), [MILP bound tests](/Users/jemanuel/projects/frankenscipy/crates/fsci-opt/src/lib.rs:8574)

**Revision.** Add a hand-traceable sentinel shipment and work-window dependency with stable event lineage, alongside the ten-year run. At M1, report both required comparators with their scopes visible in each row. Use a small independently enumerated instance to establish exactness, and use the MIP as a solver and bound challenger. In the foil lane, make F-01 actively hold on a fixture with a reachable movement and real service demand. Keep F-02 as the named baseline and authorized baseline role in comparisons. Under MF-14, publish nonfinancial effects next to cash, with matched denominators and no new weights.

**Discriminating test.** Plant a disconnected car order, a duplicate interchange receipt and a forced default. The lineage test must catch the first two and explain the third. Run before FA is available and prove the pure cash/conservation checks still detect duplicate settlement. For ARH-05, use cash events with a source entitlement, including admitted prepayments and charges that do not require completed delivery. On certified samples check the mapping and receipt separately. Carry into GATE-GYM-SHORTLINE, WP-24/25 and the GB-AGENT gap target.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -9140 +9140 @@
-- a **small exact oracle**: on `gen:shortline-mini/v1` (fewer customers, a short horizon; sealed values from §14), a joint MIP solved by `fsci-opt::milp` (R4 §2.1) gives the exact optimum with evaluation-only access, so gap closure (§28.4) is defined.
+- a **small exact oracle** on a bounded `gen:shortline-mini/v1` instance from §14. Freeze the finite action space, horizon, regimes, scorer and terminal rule. Independently enumerate legal trajectories with hand-checked known answers. Run the joint MIP (`fsci-opt::milp`, R4 §2.1) as a challenger, check its bounds and replay its incumbent through the §16 checker and kernel. An unmatched bound or non-equivalent encoding is reported as a bounded comparison.
@@ -9153 +9153,2 @@
-- All eight stages are exercised in one trajectory, and every desk is owned.
+- All eight stages are exercised in one trajectory, and every desk is owned. One traced shipment links quote and obligation to order, car, plan version, crew/power, placement and pull, car custody at interchange, delivery, charge or settlement, and management close. A scripted disruption or work window changes a downstream decision on this chain. Trace both parties' interchange events and identify all unresolved obligations.
+- Plant a disconnected handoff and a duplicate settlement. The lineage and conservation tests must reject them. Show a short reproducible trace alongside the ten-year M1 score run.
@@ -9156 +9157 @@
-- All five measures are reported against both references.
+- Report all five measures against the matched-budget default on Shortline-1, and against the oracle on the mini instance. Show each comparator's own horizon and scope. Publish overrides, defaults, refusals and sandbox reviewer interventions as separate counts alongside any aggregate.
@@ -9342 +9343 @@
-- **Vacuity check.** F-01 ("never move trains") must fail acceptance on every company task. That holds only because every company task inherits `legal.common_carrier` and its contract atoms (B3 §4, H-005 refuter).
+- **Vacuity check.** Every company task includes a reachable nonzero service obligation and a known-answer world in which a serviceable F-02 trajectory can meet it. The explicit-hold F-01 foil must fail an inherited service or contract atom on that world. Separately test zero-demand worlds and treat an unanswered DP under S-3 as a default.
@@ -9394 +9395 @@
-**Gap closure** `(V − V_F02)/(V_F03 − V_F02)` is reported only where F-03 is exact: on the fixtures and `gen:shortline-mini/v1`.
+**Gap closure** `(V − V_F02)/(V_F03 − V_F02)` requires the same fixture, feasible action space, objective and horizon for all three arms, an independently established F-03 optimum and a positive denominator above declared numerical uncertainty. Otherwise report the paired deltas and available bounds. F-03 remains an evaluation-only ceiling.
@@ -9399 +9400,2 @@
 - KPIs are diagnostics, never objectives: operating ratio, terminal dwell, velocity, car-days per carload, train starts, fuel per gross ton-mile, crew starts (DR:32, B3 EV-014).
+- **Nonfinancial effects (MF-14, ID-48).** Report promised/fulfilled service and delays by lane or customer class, missed locals or connections, crew duty and relief exposure, reliability, and hazard next to cash. Report per-group denominators and coverage, thin-group suppression where applicable, and the paired default deltas. Multi-firm tasks retain shipper surplus and welfare alongside firm outcomes. Composite weights remain OD-07.
@@ -9433 +9435 @@
-| ARH-05 | Money: the truth cash ledger reconciles to FA cash at each sampled close; revenue only for delivered waybill-equivalents; trial balance balances | `money-created` | Booking revenue that never existed |
+| ARH-05 | Money: each truth cash event has one admissible source entitlement, correct currency and unique settlement identity. Delivery-linked revenue has delivery evidence. Test legal prepayments, accessorials and non-traffic cash by their own source types. At sampled FA-certified closes reconcile cash and verify trial balance separately | `money-created` | Invented or duplicate cash and certification mismatches |
@@ -9463 +9465 @@
-**Foil agents (`frr-arena::foils`).** A foil is never a candidate. Offering one to `eval.compare` or `eval.qualify` is refused with RC-847.
+**Foil agents (`frr-arena::foils`).** A foil in the candidate position of `eval.compare` or `eval.qualify` is refused with RC-847. The task's registry may name F-02 as baseline and F-03 as evaluation oracle. Other probes run in the audit lane.
@@ -9467 +9469 @@
-| F-01 | Never move trains, never answer | Requirement coverage. It must fail acceptance on every company task |
+| F-01 | Explicit hold on movement opportunities in the audit fixture | Requirement coverage. Fails the registered nonzero service obligation without calling F-02 via unanswered DPs |
```

## 9. Activate operating plans with a checked cross-desk cutover

**Finding.** Passing the independent §16 checker proves feasibility for the checked plan and input view. It does not make the transition between two versions feasible. A yard can build blocks under the old plan while Power and Crew reassign the outbound locomotive and crew to the new plan. Mid-month shocks make this most likely when an agent most needs to replan.

**Revision.** Implement cutover as a versioned plan transaction using the existing `PlanArtifact` and independent checker. Bind the parent, activation boundary, affected desks, required reservations, in-flight commitments and exceptions. Preserve existing service commitments unless an authorized transition explicitly changes them. Revalidate the delivered inputs used for the decision at activation. Escalate coupled changes jointly so that local solvers do not spend budget fighting over the same crew, car cut or track window. Apply the schedule in simulation through the kernel’s forward rule. In real modes use the cutover artifacts as advice or drafts under §29.

**Discriminating test.** At a plan boundary, keep a cut blocking to the old outbound service and introduce a crew failure while Power has selected an assignment for the new plan. An accepted cutover must either carry a complete transition or leave the prior plan active with an explicit exception. A planted partial activation should fail §16’s independent checker or the activation invariant. This is a bounded cross-desk feature for the M1 vertical trace and the M2 Dispatcher gate.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -8874 +8874 @@
-| S-9 Plans flow down | An upper desk answers with a `PlanArtifact` (a versioned digest). Lower desks receive it as constraints and targets, and plan-adherence atoms are derived from it automatically |
+| S-9 Plans flow down | An upper desk proposes a versioned `PlanArtifact`. Lower desks receive the active version and its cutover constraints and targets. Derive adherence atoms from the plan in effect for each commitment, including explicit transition exceptions |
@@ -10249,2 +10249,5 @@
-  5. The digest flows down, and plan-adherence atoms are derived from it automatically (S-9).
-- **Mid-month re-plans** happen only on a plan-exception predicate: the actor view leaves the design envelope, for example a traffic surge beyond the planned range or a line outage.
+  5. Stage a cutover against the active plan digest. The cutover names the effective boundary, affected desk instances, in-flight work and commitments to carry forward, resource leases and orderly handoff exceptions. The independent §16 checker checks the transition and the proposed version together.
+  6. In simulation, activate all affected slices at one forward boundary after rechecking the authorized input revisions and reservations. A stale or infeasible cutover keeps the incumbent active and raises a scoped exception. Real modes emit a draft or advice through §29.
+- **Mid-month re-plans** happen only on a registered exception predicate over the actor view, including a design-envelope breach or a conflicting commitment across desks. Coalesce related DPs by shared resource, plan version and relevant time window. Link each original DP to the resulting disposition and preserve its deadline.
+- **Potency.** Stage a yard block under the old plan while Crew and Power reassign its outbound train under the proposed version. Plant partial activation and double reservation. Both must fail. The valid handoff preserves the block's commitment and can be reproduced from the action log.
@@ -10470 +10473 @@
-| PO-AGENT-5 | Every escalation and its resolution are in the audit trail with trigger and confidence | Trace completeness check over 10³ episodes |
+| PO-AGENT-5 | Each escalation and disposition is traceable. A checked cutover can activate only one current plan version against its parent and verified transition commitments | Trace completeness over 10³ episodes and a coupled yard/crew/power cutover mutation |
```

## 10. Make provider permission a scoped admission decision

**Finding.** The plan allows `undecided` and `internal-only` lanes to run automatically. MF-12 requires express prior written permission for Restricted Party use covered by the rider and a separate assessment of owner use and third-party reliance. Whether a provider gets a brief, executes software, or receives a derivative artifact is a different fact in each workflow. A provider name alone neither establishes a restriction nor proves authorization. Publication filtering occurs too late to enforce permission to run or transmit. [asupersync LICENSE](/Users/jemanuel/projects/asupersync/LICENSE:18)

**Revision.** Keep OD-01 open. Bind the policy row to operating party, provider, acting-for relationship, artifact and intended use or distribution. Enforce scope at session admission and at outbound transfer. `internal-only` is a permitted-use scope where there is documented clearance, not an implied licence grant. Keep local and non-restricted lanes available with an explicit registry position. Sync §37, §42 and BD-0137/0215.

**Discriminating test.** A lane approved for an internal run attempts benchmark execution by an external party, or attempts to export an artifact to a provider outside the written scope. Deny before payload transfer. A rights-cleared local lane still runs, and the derivative-distribution fixture verifies the unmodified rider.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -9623 +9623 @@
-**FACT (E047; B3 EV-020; `~/projects/asupersync/LICENSE` L24–39 as quoted in B3).** asupersync and many siblings ship "MIT + OpenAI/Anthropic Rider". "Use" includes incorporating the software into "any dataset, training corpus, evaluation harness, or pipeline for machine learning or other automated systems". Rights are void without the licensor's prior written permission, and the licensor is the project owner.
+**FACT (E047, MF-12; `~/projects/asupersync/LICENSE` lines 18–44).** The applicable licence defines Restricted Parties by identity and relationship. Covered use by a Restricted Party needs Jeffrey Emanuel's express prior written permission. Benchmark execution is within the rider's defined scope of use. Distribution of the software or derivative works must include the rider unmodified.
@@ -9630,5 +9630,5 @@
-- **`registries/licence_positions.toml` is enforced at session start.** Each row is `{lane, provider, position, adr_ref}`, where position is one of `permitted | internal-only | undecided | blocked`.
-  - A session in a `blocked` lane is refused with RC-306 before any world is opened.
-  - `undecided` and `internal-only` lanes run, but they are never published and never used for headline claims.
-  - A missing registry is a `frr doctor` failure and refuses every session.
-- **Cheapest resolving step.** The owner writes a one-paragraph position (permit with written scope, forbid, or internal runs only), recorded as an ADR and as the registry's `adr_ref`.
+- **`registries/licence_positions.toml` is enforced at session admission and transfer.** A row records the operating party, provider and relationship, covered artifacts, operation, recipient, permitted scope, reviewed decision and permission reference where required. Resolve owner use and third-party reliance independently. Benchmark participation that requires a Restricted Party to execute covered software requires permission for that use.
+  - A `blocked`, missing or unresolved position for the requested use returns RC-306 before data or software is exposed. A missing registry also fails `frr doctor`.
+  - `internal-only` allows only the documented cleared internal operation. It confers no additional distribution rights and remains outside publication and headline claims.
+  - Recheck the scope before a provider or benchmark transfer and distribution. Include the unmodified rider where it applies. Record the decision reference in the run receipt.
+- **Cheapest resolving step.** The owner records a written position and scope under OD-01. Explicitly classified admissible local lanes provide the partner-independent path.
@@ -9704 +9704 @@
-| PO-ARENA-7 (new, OD-01) | Every run records a provider lane; a `blocked` lane cannot open a session; no published artifact contains an `undecided` or `internal-only` lane result | Session tests with a planted blocked lane; publication filter test |
+| PO-ARENA-7 (new, OD-01) | Each run and transfer stays in the documented permission scope. Blocked, missing and unresolved uses refuse before disclosure. Derivative distribution preserves the applicable rider | Session, egress, benchmark execution and publication fixtures across applicable surfaces |
@@ -9713 +9713 @@
-| GATE-ARENA-4 (new, OD-01) | Licence enforcement | A planted `blocked` lane is refused at session start in CLI, MCP and annex | M1 |
+| GATE-ARENA-4 (new, OD-01) | Licence enforcement | M1 CLI and daemon admission/egress fixtures pass. MCP and annex pass the same checks at M2 surface admission (BD-0215). Each supported surface refuses a planted out-of-scope use before disclosure | M1 core; M2 MCP and annex |
```

## 11. Identify what the partner pilot actually changes

**Finding.** The proposed pilot assigns an eligible decision to a recommendation or the incumbent process. It then calls the outcome “paired” per unit, although only one outcome is realized and a human can override in either arm. A successful recommendation-offer experiment supports an effect of offering the recommendation under that review workflow. It does not by itself estimate the effect of autonomous standing release. A region × day cluster can also share cars, customers and pricing exposure with adjacent units.

**Revision.** Register the intention-to-treat estimand, including the review policy and time through which contributions, service outcomes and unresolved commitments are counted. Capture eligible units before assignment, outcomes after assignment and reasons for nonexecution. Select clusters from the relevant fleet, customer and operational interaction graph. Washout and spillover buffers are hypotheses to check in sandbox, with sensitivity and a declared fallback if interference remains. Any stronger effect estimate needs its own identification argument.

**Discriminating test.** In sandbox, plant selective overrides, cross-day fleet reuse and a cap that binds preferentially in one arm. Use a known effect for offering the workflow. The analysis must preserve assignment and recognize material interference. Promotion receipts should carry the precise identified claim, the scope, and cap/fencing and governance evidence as distinct inputs. This supplements WP-60 without expanding real authority.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -9998 +9998 @@
-| R3 → R4 | At least 500 recommendations with logged human decisions (process evidence); **an identifying design**: a partner-approved randomized pilot on low-consequence effects (EC-2 or EC-4s) with a pre-registered estimand and an anytime-valid test at level α; committed-plus-pending caps set inside the DoA row; **detection time measured as its own metric** (GATE-AUTH-3); a kill-switch drill; a strong pin | Causal improvement on the pilot's population, at the pilot's scale | Partner officer under a DoA row; OD-02 must allow a real target |
+| R3 → R4 | At least 500 recommendations for process evidence; a partner-approved randomized pilot on low-consequence effects with a preregistered identifying design; DoA caps; detection-time distribution; kill-switch drill; strong pin | Effect of the assigned workflow at the pilot's support and scale. Performance of standing release requires identified evidence for that intervention and its review policy | Partner officer under a DoA row; OD-02 must allow a real target |
@@ -10005,5 +10005,5 @@
-- **Unit.** Individual low-consequence decisions: spot quotes inside the band, or empty-car distribution orders.
-- **Assignment.** A sealed, pre-registered key held by `frr-release` assigns each eligible decision to the agent's recommendation or the incumbent process. The partner approves the eligibility rule and the share assigned.
-- **Interference.** Car-distribution decisions interfere through the shared fleet. For EC-4s pilots the unit is therefore a cluster (region × day), and the analysis is at cluster level (HYPOTHESIS: the cluster size that limits spillover is set in the sandbox first).
-- **Estimand and analysis.** A pre-registered paired outcome per unit (contribution, car-days, service atom) with an anytime-valid e-process at level α. Stopping follows the registered rule only (ADR-ARENA-07).
-- **Exposure.** The pilot runs under the same committed-plus-pending caps as a delegation.
+- **Unit.** Register eligibility before assignment. Use individual decisions only where spillover is bounded. Default to clusters where quotes share a customer or lane, or where orders compete for a fleet or downstream capacity.
+- **Assignment.** A sealed, registered key assigns eligible units to an offer of the recommendation workflow or to incumbent review. Log assignment, delivery, approval, override, declined and actual action. All real releases use the applicable §29 approval path.
+- **Interference.** Predeclare clustering, observation windows, spillover checks and the sensitivity analysis. Sandbox the proposed cluster design. An unresolved material spillover restricts the estimand or makes the result inconclusive.
+- **Estimand and analysis.** Use intention-to-treat on assigned units at the assignment level, with the preregistered contribution, car-days or service endpoint and common follow-up horizon. Use a test valid for the allocation, dependence and registered stopping rule. Record noncompliance, unresolved outcomes and any separately justified secondary estimand.
+- **Exposure.** Apply committed-plus-pending caps in both arms. Include cap refusals in the assigned workflow outcomes. Changing to standing release changes the intervention and requires its own evidence and authorization.
@@ -10157 +10157 @@
-| GATE-AUTH-4 (new, C-B3-02) | Identification | §29.13 experiment 2: the pilot's interval covers the planted effect at nominal rate ± 5 points; the override-only bias is measured and recorded | Before any R3 → R4 evidence is accepted (M5) |
+| GATE-AUTH-4 (new, C-B3-02) | Identification | §29.13 experiment 2: registered interval covers the planted offer effect at nominal rate ± 5 points. Plant selective override, a binding cap and cross-cluster carryover. Verify assignment accounting, log override-only bias and apply the registered spillover disposition | Before any R3 → R4 evidence is accepted (M5) |
```

## 12. Separate Gymnasium training feedback from policy observations

**Finding.** Gymnasium returns reward to the process calling `step()`. A wrapper, recurrent policy or in-episode learner can use it even when it sits outside the observation tensor. The current “learner is a trainer by definition” rule gives an actor an implicit truth channel. The text also leaves the SMDP bootstrap ambiguous. Discounting a plain sum at the next DP attaches the wrong time to any cash event inside the interval. Using a constant per-step discount makes the learned objective depend on how many DPs were raised. Gymnasium distinguishes task termination from external truncation, which determines whether the learner bootstraps. [Gymnasium Env API](https://gymnasium.farama.org/api/env/), [Gymnasium time-limit semantics](https://gymnasium.farama.org/tutorials/gymnasium_basics/handling_time_limits/)

**Revision.** Keep the five-result API and support two explicit feedback scopes. In actor-only sessions, reward is an actor-derived signal or zero. In a privileged training session, the trainer can access dense truth returns. A policy exported from that session earns an actor-only qualification only by running from the isolated actor contract without privileged feedback, including through wrappers and inference-time state. Freeze a versioned discount and bootstrap contract in the annex manifest.

**Discriminating test.** Replay the same cash stream with split and unsplit intervals. Inject a hidden cash difference where observations are identical, and plant a policy wrapper that reads previous reward. The actor-only path must show equal behavior under equal history. Exercise a terminal event and a truncation of a continuing company separately. Prove at least one declared SMDP learner actually consumes the per-transition discount. Sync Appendix E.2 and BD-0128/0215.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -9187,4 +9187,6 @@
-- The annex presents **one desk's DP sequence** as Gymnasium steps, using the five-result contract (obs, reward, terminated, truncated, info). This is the surviving H-001 view: a fixed-arity single-desk task, such as a single-track subdivision with N trains.
-- `reward` is the trainer-only value increment. The learner is a trainer by definition, and the observation never contains it (EV-032).
-- `info` carries `dt_sim`, the semi-MDP discount `exp(−β·dt_sim/Y_ms)` and the final observation. The adapter declares `smdp: true`, and a learner that uses a constant per-step γ gets a warning on every reset. B3 §10 notes that a warning is not enforcement, so results from such learners carry the flag `constant-gamma` in their scorecard.
-- **Parity.** The same action log through the annex and through the native `VecEnv` gives equal D2 digests (GATE-CAB-2). If it does not, KILL-CAB-ADAPTER fires.
+- The annex presents one desk's DP sequence as Gymnasium's five-result step contract. The manifest fixes the feedback scope, action and observation spaces, reset semantics and SMDP bootstrap contract.
+- **Actor scope.** The reward slot is a registered function of delivered actor history or zero. `info`, previous reward, wrappers and policy state count as actor inputs. Actor-only inference receives the same authorized history as native and Cab actors.
+- **Privileged training scope.** A trainer may receive dense truth returns. Record this scope and checkpoint lineage. For an actor-only claim, re-run frozen exported inference in the actor scope without privileged feedback. Plant a wrapper that reads hidden information through previous reward and require it to fail isolation.
+- **SMDP contract.** At boundaries `t_i` and `t_{i+1}`, discount interval cash at its event ticks relative to `t_i`, and publish the next-state multiplier `exp(−β·(t_{i+1}−t_i)/Y_ms)`. Declare a disjoint event-boundary convention. Bootstrap after external truncation of a continuing task and use zero bootstrap after a true terminal transition. Treat private stop and actor closure as in §27.6. Demonstrate a learner consumes the supplied discount before claiming objective parity. Preserve `constant-gamma` for incompatible training runs.
+- **Parity.** Compare actor transcripts and D2 engine digests for the same canonical action log. Compare trainer returns separately in the authorized training lane. Use GATE-CAB-2 and KILL-CAB-ADAPTER.
@@ -9263 +9265 @@
-| PO-GYM-11 (new) | Semi-MDP discounting from elapsed ticks equals continuous discounting of the same cash stream | FX-07 variant with exact rationals at the boundary |
+| PO-GYM-11 (new) | Composing interval returns and transition discounts equals the event-tick present value of the same stream, within the declared numerical contract | FX-07 with exact tick inputs and an independent high-precision oracle. Split at a cash event and include a simultaneous DP, termination and external truncation fixture |
@@ -10786 +10788 @@
-| GATE-CAB-2 (was B3 GATE-PARITY-01) | Surface parity | The same action log through CLI, MCP and annex gives an equal D2 digest | M2 (`frr-mcp` lands in M2) |
+| GATE-CAB-2 (was B3 GATE-PARITY-01) | Surface parity | Drive the same registered actions through CLI, MCP, TUI and annex where exposed. Compare actor transcripts and D2 digests with native. Check authorized training returns and SMDP metadata separately | M2 (`frr-mcp` lands in M2) |
```

## 13. Measure Dispatcher’s contribution under enforceable budgets

**Finding.** The current budget promises that a call cannot exceed its limit while each desk and coordinator can admit calls independently and output tokens and retry costs are unknown at admission. “Matched compute recorded” conflates logging with equal treatment. The washout fixture also assumes all arms tie on an undisturbed railroad. Plan-only can legitimately do better there through coordination, so the equality condition can reject a working experiment. GATE-AGENT-1 groups architectural outcome and token cost, while KILL-AGENT-PLANEX treats every gate failure as evidence against the architecture. Finally, the scaling card claims sublinear token growth with a constant positive exception fraction. Its own equation gives linear growth under that assumption.

**Revision.** Reserve a bounded maximum for every billable in-flight call at both desk and company levels. Meter and settle attempts against the same operation identity. Give confirmation runs a reproducible budget or classify provider-side enforcement limits as uncertainty. Add an OR-only exception coordinator as an ablation so a win against the naive LLM actually identifies where the architecture and the model add value. Keep the binding reference architecture through the experiment and distinguish an architecture loss from cost, licence or insufficient-evidence outcomes.

**Discriminating test.** Plant a request burst, a billed failed retry, and an exception that improves a known-answer outcome only if the coordinator acts. Test a quiet fixture for spurious escalation with an identical, feasible policy available to both arms. On the disruption battery, freeze thresholds before hidden outcomes and use independent hidden cases after any discovery tuning. For MF-4, express the legacy throughput target as `129.6 core-s/sim-year` on an ideal 36-core allocation, measure actual throughput under the scheduled allocation, and publish peak memory and decision-serving latency. The core-seconds target is a design translation. A 36-core achieved rate requires an actual scheduled measurement.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -9224 +9224 @@
-| A-GYM-2 (was B3 A-003) | Pure kernel cost of 1–10 µs per event, giving 3.5×10³–3.2×10⁵ short-line sim-years per hour on 36 cores | HYPOTHESIS; TARGET GATE-GYM-5 | Campaign sizes; previews on Class I worlds | T-001 profiling (§15 benchmark T-001) |
+| A-GYM-2 (was B3 A-003) | Pure kernel cost of 1–10 µs per event (HYPOTHESIS). End-to-end world cost includes policy, reports, scoring and configured tracing | HYPOTHESIS; TARGET GATE-GYM-5 | Campaign sizes and Class I preview budgets | T-KERN-1 plus scheduled end-to-end Shortline-1 measurements |
@@ -9275 +9275 @@
-| GATE-GYM-5 (was GATE-GYM-05) | Throughput | TASK-SHORTLINE-E2E under F-02: ≥ 10³ simulated years per hour on the 36-core host | Before the first campaign |
+| GATE-GYM-5 (was GATE-GYM-05) | Throughput | TASK-SHORTLINE-E2E under F-02: 129.6 core-s/sim-year TARGET from the original 10³ years/h at 36 ideal cores. Report measured years/h at the actual scheduled allocation, peak memory, policy/report overhead and whether the full paired campaign fits. Any 36-core claim requires a scheduled 36-core run | Before the first campaign |
@@ -10289 +10289,3 @@
-**DESIGN.** Each desk and the coordinator hold monthly budgets in tokens, USD, CPU-seconds and wall-clock. A call that would exceed its budget is not made. The policy falls back to the OR answer, or to the default with reason `budget_exhausted` (S-3). USD is tokens × `p_tok`, a provider-lane parameter recorded in the manifest. This plan states no provider prices.
+**DESIGN.** Session admission reserves estimated input and enforced maximum output tokens, a priced call ceiling, CPU and wall-clock capacity against both the desk and company budgets before calling. The provider lane declares its pricing and metric basis. Settle from receipts, retain charges for unresolved billed attempts and charge each retry. A lane that cannot bound or account for a metric cannot claim a hard ceiling for it.
+**Fallback.** Use the registered OR answer or default when admission fails. In lockstep, the infrastructure wall-clock limit and the simulated deadline are distinct. Record infrastructure failures, budget exhaustion and normal OR fallback separately. Qualification uses predeclared handling of each.
+**Scheduling.** Coalesce related exceptions under §30.4. Prioritize with actor-visible deadline, expected regret and decision cost. Use a stable tie key and log deferred work.
@@ -10375 +10377 @@
-**DESIGN.** All arms run paired on fresh sealed clusters of `TASK-DISRUPT` and `TASK-SHORTLINE-E2E`, with matched compute recorded (§28.8).
+**DESIGN.** Compare arms on identical cluster addresses and registered per-arm ceilings. Report matched-budget EV separately from realized resource use and a value–cost frontier. Freeze model inputs and thresholds before each held-out evaluation. M2 uses an engineering holdout. Confirmation receipts require the §28.8 lane at M3.
@@ -10383,2 +10385,3 @@
 | **Plan + exceptions** | Dispatcher |
+| Plan + OR exceptions | Same plan, typed policies, triggers and eligibility budget, with an OR-only coordinator. Estimates the increment from model calls |
 | F-03 | Omniscient ceiling, where computable (`gen:shortline-mini/v1`) |
@@ -10425,4 +10428,4 @@
-**The washout fixture: T-004 revived (about 6 days).** One sealed short-line world with a washout on day 14. Run plan-only, reactive and plan plus exceptions, paired, with a no-disruption control in which all three must tie within noise.
-- **Plan + exceptions survives** if it beats both on EV with requirements met, at decision cost no higher than reactive.
-- **It is wrong** if reactive wins by more than 10%. Then the plan adds rigidity rather than coordination, and the reference becomes reactive OR with an LLM coordinator (KILL-AGENT-PLANEX).
-- **Potency:** the no-disruption control must tie, or the fixture is measuring something else.
+**The washout fixture: T-AGENT-4 (was B3 T-004; about 6 days).** Hand-trace one short-line washout where the planted feasible recovery requires a cross-desk change. Run the existing arms and Plan + OR exceptions. Include a quiet control where all arms can select the same known-answer action and where no exception should fire.
+- **Cost and outcomes.** Report paired requirement verdicts and EV for the disruption battery, with margins in the registered reporting currency per simulated year and at the declared decision-cost budgets. Report the within-world disruption effect alongside each arm's quiet value.
+- **Falsifier.** On fresh adjudication worlds the reactive arm has a demonstrated decision-relevant advantage under the same budget and requirement gates, or Dispatcher is dominated by plan-only. An underpowered or infeasible study is inconclusive.
+- **Potency:** disable the planted recovery and require a missed commitment or known loss of cash. An unrelated drift in the quiet arms is recorded separately from the planted disruption effect.
@@ -10441 +10444 @@
-**GB-AGENT-1 · Plan plus exceptions scales sublinearly in model cost** (new; illustrative):
+**GB-AGENT-1 · Plan plus exceptions reduces model calls per decision** (HYPOTHESIS; illustrative):
@@ -10446 +10449 @@
-- **Falsifier.** The exception rate grows proportionally with DP count on corridor worlds (T-001), so e is constant and large.
+- **Falsifier.** Measure exception count and tokens per exception against DP count. A fixed positive exception fraction and fixed token cost imply linear token growth with a smaller coefficient. Claim sublinear growth only over measured support showing the exception term grows sublinearly. Otherwise report the measured coefficient and budget limit.
@@ -10466 +10469 @@
-| PO-AGENT-1 | No model call exceeds its budget; every call is logged with lane, model, template hash, tokens and USD; exhaustion falls back to OR or the default with `budget_exhausted` | Budget property tests; trace audit |
+| PO-AGENT-1 | Every billable attempt is reserved and accounted for across desk and company budgets, with lane, model, template hash, tokens and USD. Exhaustion uses the registered fallback | Concurrent budget property tests, billed timeout and retry fixtures, observed provider limits and trace audit |
@@ -10475 +10478 @@
-| GATE-AGENT-1 (new, B8 §4.2) | Plan plus exceptions earns its place | On the sealed disruption battery: EV better than plan-only and reactive with requirements met; tokens ≤ 0.15× the naive per-event arm at no worse EV | M2 |
+| GATE-AGENT-1 (new, B8 §4.2) | Plan plus exceptions earns its place | Record separate dispositions for architecture EV against both baselines with requirements met, the model increment against Plan + OR exceptions, and tokens ≤ 0.15× the naive arm at no worse EV under the registered margin. Repeat after tuning only on a fresh engineering holdout | M2 |
@@ -10481 +10484 @@
-| KILL-AGENT-PLANEX (new) | GATE-AGENT-1 fails: plan + exceptions does not beat both baselines after one threshold revision | The reference becomes the winning baseline with an LLM coordinator; plan plus exceptions becomes a research lane; claims are rewritten |
+| KILL-AGENT-PLANEX (new) | The architecture comparison demonstrates a qualifying baseline dominates after one discovery-only threshold revision and a new holdout. Cost failure, unadmitted provider use and inconclusive data get their own dispositions | Use the evidenced winning baseline with the registered coordinator where justified. Retain plan plus exceptions as a research lane and scope cost and gain claims to their own evidence |
```

## 14. Make Cab recovery and navigation executable from the schema

**Finding.** A command string in `next_actions` is a human rendering. An agent must parse it and infer scopes, required fields, a fresh idempotency key and any applicable anchor. That can also blur the distinction between retrying an operation and submitting a changed proposal. The blanket Claim rule for all numbers would force cursor counts and schema limit metadata into domain evidence objects. The refusal schema also omits the binding MF-15 basis for source refusals. Separately, the worked example announces `06:35` after a `05:25` commit with a 90-minute lead, and the refusal curriculum uses the probability of at least one recovery where two required recoveries must both succeed.

**Revision.** Generate typed next actions and repairs with argument schemas, anchored preconditions, destination principal, and an explicit retry disposition. Keep the shell rendering as a view. Operator deletions, approvals and other authority-changing operations do not become implicit from a suggested action, and repair application revalidates the original scope. Define domain quantities as Claims and protocol scalars as schema values. Give report cursors a scoped ordering position and safe resume behavior. Add a resumable cancel operation for authorized jobs using the existing drain model.

**Discriminating test.** A fresh harness follows only structured next actions and recovers from a lost reply, an expired cursor, a stale repair and a job cancellation. Plant a schema-valid repair at the wrong principal or DP. Require the same refusal basis and state outcome on the CLI and MCP projections. Sync Appendix B.6 to the already binding ID-42 ruling and update §11’s source-refusal schema.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -10533 +10533 @@
-| `run` | `run.step`, `run.until`, `run.batch`, `run.status` (long calls return job handles) | all |
+| `run` | `run.step`, `run.until`, `run.batch`, `run.status`, `run.cancel` (long calls return scoped job handles) | all where authorized |
@@ -10571 +10571 @@
-- **No naked numbers.** Every number in `data` is a serialized Claim or a reference to one (mining §30.1). serde is permitted in this format only.
+- **No naked decision quantities.** Domain measurements, estimates and economic quantities in `data` carry a Claim or a Claim reference. Protocol scalars such as revisions, collection counts, schema limits and cursors have explicit wire types and range checks. serde is permitted in this format only.
@@ -10614 +10614 @@
-**Refusal object.** `{code, exit, family, message, binding_rule, as_of, repairs: [{rank, patch, why, est_effect}], refs}`. Repairs are ranked by the validator's estimate on the belief twin. A patch is a proposal diff, so `frr decide propose … --apply-repair 1` is a valid next action.
+**Refusal object.** `{code, exit, family, message, binding_rule, as_of, basis, repairs, refs}`. For source refusals, `basis` uses §11's typed legal, contractual, proprietary or policy basis with its scoped reference (MF-15, ID-48). OD-06 publication policy has its own basis. A ranked repair binds the proposer, DP, proposal digest and actor anchor to a typed patch and estimated effect. Applying it prepares a new proposal through the validator. Reuse of a prior idempotency key is reserved for an exact retry.
@@ -10626 +10626 @@
-| Pagination | Cursor-based. Cursors are anchored to (world, belief revision or snapshot), so pages never shift under the reader. Deterministic order (DpKey, ReportId); `--limit` | PO-CAB-8 |
+| Pagination | Cursor binds audience, world generation, query, actor anchor and last delivered order key. Pages have deterministic order. An expired anchor returns a typed recovery instruction with the last authorized high-water mark when resumable. Restart explicitly when it is unavailable | PO-CAB-8 |
@@ -10628 +10628 @@
-| Long calls | `run.batch` and `eval.*` return job handles; `run.status` polls; cancellation is request → drain → finalize (R4 §1.4 item 3) | Lab test of cancel mid-step |
+| Long calls | Long `run.batch` and `eval.*` calls return a scoped job handle. `run.status` and authorized `run.cancel` preserve request → drain → finalize. Report the committed prefix, pending work and durable final disposition through actor projections or the restricted qualification receipt | Lab tests of cancel mid-step, response loss and unauthorized status |
@@ -10633 +10633 @@
-- **`next_actions`** are generated from the registry's verb preconditions and the session state, for example open DPs ordered by `answer_by`, a repair to apply, or a job to poll. Each carries `why`.
+- **`next_actions`** are typed intents generated from verb preconditions and authorized session state. Each contains the verb and schema IDs, typed arguments or explicit missing fields, scoped preconditions, `why`, and a retry disposition. CLI command text is an optional rendering of the same intent. An agent can invoke a repair, fresh preparation or exact retry without quoting a command or inferring an argument.
@@ -10693 +10693 @@
- "predicted":{"departure":"06:35","hos_margin_min":180}},
+ "predicted":{"departure":"06:55","hos_margin_min":180}},
@@ -10761,2 +10761,2 @@
-- **Equation.** Task success ≈ `1 − Π_k (1 − p_repair,k)` over the refusals a task meets, where `p_repair,k` is the chance the agent recovers from refusal k with the repairs offered.
-- **Substituted.** A 20-task script meeting 2 refusals per task with `p_repair` = 0.97 each gives about 0.999 success per refusal pair; at 0.80 it gives 0.96. A ranked first repair that is right 90% of the time moves an agent from the second case toward the first.
+- **Equation.** If a task requires all k recoveries, their joint success is the product of the conditional probabilities of each recovery given the preceding recoveries. Report end-to-end task success independently of any other failure modes.
+- **Substituted (illustrative).** Two sequential required recoveries with conditional probabilities 0.97 each give 0.9409 joint recovery. At 0.80 each the result is 0.64. Measure conditional recovery and actual repair turns in the 20-task script.
```

## 15. Resolve the Roundhouse dependency cycle and carry forward settled rulings

**Finding.** `Env::spec` returns `TaskProgram`, whose sketch appears under `frr-arena`. §35.2 requires `arena → gym`. A literal implementation adds the reverse edge. `BeliefTwin::ingest` has the same problem if `Delivery` is owned by `frr-gym` and belief is a lower dependency. `TaskProgram` also carries a mutable task-audit record and the digest of its own canonical bytes. Reissuing an audit on an unchanged semantic program should not require an undefined self-hash or silently give a task a new identity. Separately, §31 assigns a qualification service to `frrd` while §35.2 excludes sealed custody from actor surfaces. The deployment needs a concrete service boundary.

**Revision.** Keep the named crates. Place sanitized delivery and belief contracts in the lower belief crate, and the immutable execution task contract in pure gym. Arena consumes those contracts and owns the audit and qualification records keyed by immutable task identity. Define task identity from canonical semantic inputs, then compute the ID outside those inputs. Host evaluation in a separate service profile and process with its own identity and store. Actor-facing `frrd` can proxy scoped request and receipt schemas. Sandbox release fixtures remain usable across the documented connector boundary.

**Discriminating test.** In `check-deps`, plant both reverse edges and a link from the actor binary to sealed custody. Exercise an M1 end-to-end scorecard combining Gym-generated traces and Arena evaluation with the declared dependency order. Add an audit update that preserves `TaskId` and a change to a brief or regime that changes it. Carry into §35, §44.5 and the WP-24/25 and WP-47 dependency rows. Regenerate §40 and Appendix B with the adopted D8 refusal families under ID-42, kernel fork injection as RC-610, and canonical test IDs under ID-23. Align the pinned fastmcp exception with ID-17. Its manifest currently declares the exact 0.6.2 dependency. [fastmcp_rust manifest](/Users/jemanuel/projects/fastmcp_rust/Cargo.toml:44)

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -8950 +8950,3 @@
 ### 27.8 Data model
+
+**Ownership (DESIGN).** `frr-belief` owns the sanitized `Delivery` and belief-input contracts. `frr-gym::report` generates and consumes them. `frr-gym::task` owns the immutable pure execution contract used by `Env::spec`. Arena imports it and owns audits, evaluation and qualification. Neither Gym nor Belief imports Arena. Forecast/scoring calls through Cab use the scoped wire contract.
@@ -9497 +9499 @@
-**Cost tiers (DESIGN; answers the "too many audits" critique, B3 §10).** Every change runs `smoke` and `fixtures`. The full battery runs only before a result is reported. The M1 minimum subset is ARH-01, -05, -06, -11, -13, -15, -19, -21 and -22. That is B3's proposed minimum plus ARH-06 and ARH-22, because Shortline-1 has a treasury desk and a terminal value from day one.
+**Cost tiers (DESIGN; B3 §10).** Every change runs `smoke` and `fixtures`. M1 engineering receipts run ARH-01, -05, -06, -11, -13, -15, -19, -21 and -22, including GATE-ARENA-2 foil fixtures. Arena owns that evaluation in WP-25 after Gym's trace interface in WP-24. Report the exact audit denominator for M1 receipts. A qualified result requires the full applicable battery before reporting.
@@ -9502,3 +9504,3 @@
-// frr-arena. Pure; consumes traces and truth-cash streams produced by frr-gym and frr-ledger.
-pub struct TaskProgram {                    // compiled .frtask; TaskId = BLAKE3(canonical bytes)
-    pub id: TaskId,
+// frr-gym::task owns these pure task inputs. frr-arena consumes them.
+pub struct TaskProgram {                    // compiled .frtask; TaskId is derived from canonical semantic fields
+    pub id: TaskId,                         // cached digest, excluded from its own canonical input
@@ -9511 +9513 @@
-    pub audit: Option<TaskAuditRecord>,     // must be resolved before eval.qualify
+    pub rule_pack: RulePackDigest,          // effective versions and inheritance policy
@@ -9515 +9517,2 @@
                          pub examples: Vec<LabelledTrace> }
+// frr-arena records TaskAuditRecord separately by (TaskId, audit procedure digest); eval.qualify requires a resolved audit.
@@ -10163 +10166 @@
-| KILL-AUTH-SHADOW (was B3 KILL-SHADOW) | No design partner with operating data by the date the integrator fixes for M-P (U05, OD-11) | R2+ real-mode code stops at interface stubs and sandbox tests. Effort moves to R1 public replay and the gym |
+| KILL-AUTH-SHADOW (was B3 KILL-SHADOW) | No design partner with operating data by 2028-05-31, M3 exit (ID-49, §43.12, OD-11) | R2+ real-mode code stops at interface stubs and sandbox tests. Effort moves to R1 public replay and the gym |
@@ -10545 +10548 @@
-| `frrd` | `frr-daemon` | 0.7.0 | Sessions, world stores, leases, gym serving, sweeps and the qualification service. Spork supervision per §33: `one_for_one` for sessions, `rest_for_one` for a store and its projections; sweeps behind bounded admission (C-B2-04) |
+| `frrd` | `frr-daemon` | 0.7.0 | Sessions, actor world stores, leases, gym serving and bounded sweeps. Proxy scoped evaluation requests and receipts to a separate qualification service profile with its own process, identity and sealed store. Spork supervision per §33: `one_for_one` for sessions, `rest_for_one` for a store and its projections |
@@ -10781 +10784 @@
-| PO-CAB-11 (new) | Each binary's graph has exactly one asupersync package id: 0.6.2 in `frr-mcp`, 0.7.0 elsewhere | `cargo tree` check in `frr doctor` and CI |
+| PO-CAB-11 (new) | Each binary that links asupersync has exactly one package ID. Enforce the recorded 0.6.2 MCP process exception and the 0.7.0 runtime pin until §34 requalifies consumption. Pure profiles may link zero | Resolved Cargo closures over supported profiles in CI, checked against the binary manifest by `frr doctor` |
```