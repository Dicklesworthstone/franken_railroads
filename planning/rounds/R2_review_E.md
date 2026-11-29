# Review round 2, slice E: Part IV: §27–§28 Roundhouse, §29 Interlocking, §30 Dispatcher, §31 Cab

| # | Title | Kind | Impact | `PLAN_round1.md` lines affected |
|---:|---|---|---|---|
| 1 | Keep actor sessions coherent after a private stop | architecture | high | 9577, 9613, 9631–9632, 9796–9804 |
| 2 | Enforce release rate and freshness at the durable send boundary | correctness | high | 10793–10795, 10869, 10964–10965 |
| 3 | Give qualification an executable statistical reference | test | high | 10324, 10331, 10434, 10481 |
| 4 | Bind masks, previews and batches to the recipient’s belief cut | architecture | high | 9816–9825, 9833, 10005 |
| 5 | Model dispatch territory by governing method and delivered evidence | domain | high | 9640–9641, 10070 |
| 6 | Bind qualification evidence to executable semantics and promotion scope | architecture | high | 10264–10268, 10307–10318, 10328, 10812 |
| 7 | Make bilateral interchange a legitimate, testable disclosure path | correctness | high | 9889, 9915–9916, 10006 |
| 8 | Give model-authored desk policies an executable contract | feature | high | 11008, 11280–11281, 11297 |
| 9 | Make Cab retries preserve bytes and respect current disclosure rules | ergonomics | medium | 11463, 11543–11548, 11633 |
| 10 | Audit traction work and fuel in compatible units | correctness | medium | 10186, 10206 |

The hunks are independently based on [D8_partIV_gym_agent.md](/Users/jemanuel/projects/franken_railroads/planning/drafts/D8_partIV_gym_agent.md). Its lines 21–2238 match all 2,218 assigned lines of [PLAN_round1.md](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:9443) byte for byte. The tests below are proposed acceptance fixtures. The read-only review verified plan text, cross-references, cited source material and illustrative arithmetic.

## 1. Keep actor sessions coherent after a private stop

Round one separated private termination from authorized closure. The current text still asks the session to present a pending state *between* those two events. If only the stopped twin shows `Pending`, the status is itself the disclosure. Holding answers can produce the same leak. Suppose both actors submit an identical answer after one twin has privately stopped and before the closure report is due. If the continuing twin consumes its DP and returns an ordinary acceptance while the stopped twin leaves its DP open, the two transcripts diverge. A cadence DP, an actor-visible default or an early job completion exposes the same gap without asking for termination status.

The smallest executable design is to keep processing the **actor’s existing decision lifecycle** from its authorized inputs and actor clock. Keep the truth kernel stopped. The actor-side acceptance closes a DP once and still means submission, as it already does before actuation. Roundhouse’s private side can record the non-actuation and avoid touching truth. Admit delayed closure only for tasks whose registered reporting policy can produce the promised actor prefix. A task unable to do so can use an independently authorized earlier disclosure or forgo the CF-02 claim. Separating evaluator diagnostics from the actor return type also prevents `invalid`, trainer data or reset behavior from reopening the same channel. Gymnasium’s caller consumes both end flags, so native and annex need the same explicit end-state projection. [Gymnasium Env API](https://gymnasium.farama.org/api/env/)

```diff
diff --git a/planning/drafts/D8_partIV_gym_agent.md b/planning/drafts/D8_partIV_gym_agent.md
@@ -155,1 +155,1 @@
-| S-2 Return condition | `step` returns when at least one DP is open for the principal, or at termination, truncation or the `until` target |
+| S-2 Return condition | The actor-facing `step` returns at an open DP for the principal, authorized closure, an authorized truncation or the actor-visible `until` target. A private stop alone cannot complete an actor step or job (§27.6 rule 4) |
@@ -191,1 +191,3 @@
-4. **Private stop and actor closure have distinct clocks.** Termination predicates are evaluated on truth (bankruptcy, licence loss, a violated §213.237 or other applicable inspection obligation per C-B6-02). A truth termination stops kernel actuation at once and records the exact outcome in the evaluation channel. An actor receives only the closure status and reason that its registered report channel permits, at that principal's authorized delivery boundary. Each task declares a **closure contract** at admission: the channel, the reason granularity, the release schedule and the actor-facing pending state. Between the private stop and that boundary the stopped world executes no new actions or defaults. The session presents the declared pending state; it never refuses immediately in a way that reveals the stop, and answers submitted in the interval are held, never executed, and close as cancelled by authorized closure (PO-GYM-12). The release boundary may be immediate only where the task explicitly authorizes that disclosure. A task without a workable closure contract is ineligible for the CF-02 claim (PO-GYM-8).
+4. **Private stop and actor closure have distinct clocks.** Termination predicates are evaluated on truth (bankruptcy, licence loss, a violated §213.237 or other applicable inspection obligation per C-B6-02). A truth termination stops kernel actuation at once and records the exact outcome in the evaluation channel. At admission, the **closure contract** fixes the authorized channel, reason granularity, recipient schedule and any pending status. The release boundary may be immediate where the task explicitly authorizes it.
+   Before disclosure, the actor scheduler continues from the actor clock and authorized inputs. Cadences, watches, answers, deadlines, defaults and job status follow their ordinary actor rules on both twins. A pending label, if used, must be derivable from the same actor information in both. Accepted submissions and default dispositions close their actor DP once. Their effects are held in the stopped world, with cancellation or non-actuation recorded privately. Authorized closure cancels still-open DPs once (PO-GYM-12).
+   The contract must show how each actor-visible channel behaves until the disclosure boundary, including any report whose absence would disclose the stop. Use scheduled release boundaries with a defined report projection for that interval, or admit an earlier authorized disclosure. A task with an unworkable schedule is ineligible for the CF-02 claim (PO-GYM-8). At a shared actor boundary an authorized terminal closure determines the terminal result ahead of the external time cap. A cap reached while the actor session is still open yields an authorized truncation under the task's declared final-observation contract.
@@ -209,2 +211,3 @@
   The comparison runs on the full actor transcript of every actor surface (native, Cab CLI and MCP, annex) through the first authorized disclosure, with identical requests replayed on both twins. Only transport metadata generated independently of truth (for example correlation IDs) is normalized.
 - **Potency.** The three original planted leaks must each make the test fail in 100 of 100 seeds: a mask built from truth, a refusal that reads true occupancy, and an early termination flag. Four directed fixtures must also fail it: a private-world snapshot digest in an actor anchor, a revision advanced by another company's delivery, a changed private event key in a receipt, and a job completion at a private stop. Wall-clock side channels are tested separately, with hidden workload and shared-resource saturation under §33 admission, because byte equality alone cannot establish timing isolation.
+- **Delayed-closure fixture (PO-GYM-8, PO-GYM-12).** Between the stop and disclosure, exercise an accepted answer with a retry, a cadence DP with a due default, and an actor job poll on both twins. Compare their actor transcripts and verify separately that the stopped kernel performed zero new actuation. Plant a stop-dependent pending flag, a suppressed default and a premature reset. Test closure and the external cap at the same authorized boundary through the annex as well.
@@ -374,9 +377,10 @@
-    pub terminated: Option<ActorClosure>,  // authorized closure disclosure only (§27.6 rule 4)
-    pub truncated: bool,                   // episode cap on a continuing company → terminal value (§28.4)
-    pub invalid: Option<StudyError>,       // kernel fault: weight 0, kept in every count (robotics E-4)
-    pub needs_reset: bool,
+    pub end: ActorEpisodeEnd,              // annex flags and needs_reset derive from this projection
     pub final_obs: Option<ActorView>,      // explicit reset keeps the final view (ADR-CORTEX-01)
-    pub trainer: TrainerOnly<TrainerSignals>,
     pub info: InfoView,                    // each field carries access class and delivery instant
 }
+pub enum ActorEpisodeEnd { Running, Closed(ActorClosure), Truncated(AuthorizedCutoff) }
+pub(crate) struct EvaluatorStepSignals {    // delivered by the privileged projection only
+    invalid: Option<StudyError>,           // kernel fault: weight 0, kept in every count (robotics E-4)
+    trainer: TrainerOnly<TrainerSignals>,
+}
 pub enum Termination {                     // evaluator data: the exact truth outcome, recorded at the private stop
```

## 2. Enforce release rate and freshness at the durable send boundary

The monetary cap and the authorization nonce have a named serialization point. The rate caveat still reads like a check against a counter supplied by the verifier. In the checked asupersync source, `VerificationContext` supplies the window length and use count. `RateLimit` compares those values with the caveat. It does not reserve or increment a counter. Two drafts can therefore pass preflight with one use left while both fit the monetary cap. The same issue applies to a feed or monitor revision that changes between preflight and send admission. [asupersync verification context](/Users/jemanuel/projects/asupersync/src/cx/macaroon.rs:1688), [rate predicate](/Users/jemanuel/projects/asupersync/src/cx/macaroon.rs:2254)

Put the **prospective rate count** and the release-owned revision heads in the existing ledger writer’s transaction. The writer can validate a digest-bound preflight and reserve the last rate slot without moving connector I/O into that transaction. Use one durable admission per logical release. Recovery of an already admitted effect uses its recorded key and the existing fencing and reconciliation rules. Also define what a cap decrease does when the existing commitments exceed the proposed limit. Immediate suspension and delayed installation preserve the current cap invariant while honoring the decision to stop new releases. A sandbox case with nonbinding money caps, one rate slot and two otherwise admissible sends isolates the defect.

```diff
diff --git a/planning/drafts/D8_partIV_gym_agent.md b/planning/drafts/D8_partIV_gym_agent.md
@@ -1371,3 +1371,4 @@
-6. **Authorize send.** At the ledger's writer, `begin_send` rechecks the preflight validity and the current epoch, consumes the signed approval nonce where one applies, moves pending to committed, and persists the `SendIntent` with the canonical payload digest, connector key, target and fence. These commit together before the send is handed to the connector.
+6. **Authorize send.** At the ledger's writer, `begin_send` compares the draft-bound preflight with the local admitted revision heads for policy, DoA, monitor and evidence inputs, checks their freshness at admission, and rechecks the current epoch. A changed relevant head requires a new preflight. The writer computes the prospective rate count, including this use, against each applicable window row under its registered time and scope rules. In the same commit it records the rate use, consumes the signed approval nonce where one applies, moves pending to committed, and persists the `SendIntent` with the canonical payload digest, connector key, target and fence. The connector receives work after that commit.
 7. **Send and reconcile.** The connector uses that immutable key and envelope and stores the target's definitive receipt (`confirm`). An intent still unresolved at recovery enters `Indeterminate` and stays charged (exit 9). Recovery first queries the target by key. A resend needs authoritative evidence of non-application, the connector's duplicate-suppression guarantee, and fresh authorization under the current fence; nothing retries blindly.
 8. **Revocation.** The writer and the connector serialize send admission against revocation. An intent admitted before the revocation may finish in flight and stays charged; such sends are reported explicitly. A connector that cannot provide the required fencing boundary, or cannot resolve an ambiguous write, refuses standing release. Revocation is tested both before admission and while an admitted send is in flight.
+**DESIGN · Limit changes and recovery.** Count distinct durable logical send admissions in rate windows. Reading or resuming the same intent by key does not debit a second logical use, and an ambiguous outcome does not refund its admission. Connector attempt limits are enforced independently. A pending cap decrease below already charged exposure suspends new reservations and send admissions on that row immediately. Cancel unsent reservations under step 5 and install the lower cap when remaining charges fit. Preserve committed charges and record the suspended row and intended limit.
@@ -1447,1 +1448,1 @@
-| Delegation rate | `RateLimit{max_count, window_secs}` with verifier-supplied window counts | Verifier |
+| Delegation rate | `RateLimit{max_count, window_secs}` with the prospective window count supplied by the release writer | Verifier + durable window ledger in `begin_send` (§29.7 step 6) |
@@ -1542,2 +1543,2 @@
-| PO-AUTH-8 (new, C-B3-02) | Committed + pending ≤ cap on every applicable delegation and shared DoA row, under every interleaving of reserve, begin-send, confirm, settle, cancel, revoke and indeterminate | Lab DPOR with seeds 0..999 per commit and 10⁴ nightly; crash at every durable boundary; overlapping grants against a shared row; property test |
-| PO-AUTH-9 (new) | After revocation at epoch e, no send under an epoch below e is admitted. Admitted sends and indeterminate effects stay charged until definitive settlement or reconciliation. An attenuated copy of a signed approval consumes the same approval nonce | Lab tests; planted stale-epoch releases; crash at every durable transition; a lost target acknowledgement; a duplicate with altered caveats; concurrent revocation; overlapping grants; fresh-process recovery |
+| PO-AUTH-8 (new, C-B3-02) | Committed + pending ≤ the active cap on every applicable delegation and shared DoA row under reserve, begin-send, confirm, settle, cancel, revoke and indeterminate. Every rate window holds at admission. A suspended row admits no new sends | Lab DPOR with seeds 0..999 per commit and 10⁴ nightly, crash at every durable boundary, overlapping grants, a decrease below charged exposure and two sends competing for the last rate slot with a nonbinding money cap |
+| PO-AUTH-9 (new) | After revocation at epoch e, no send under an epoch below e is admitted. Every admission has current bound preflight heads. Admitted sends and indeterminate effects stay charged until definitive settlement or reconciliation. An attenuated copy of a signed approval consumes the same approval nonce | Lab crashes at every durable transition, a lost target acknowledgement, a duplicate with altered caveats, stale epoch, concurrent revocation, a monitor trip or DoA update between preflight and send, overlapping grants and fresh-process recovery |
```

## 3. Give qualification an executable statistical reference

Round one correctly established conditional level control, fresh clusters, preregistration and retention of candidate-caused failures. It left a fresh implementation agent to choose what a request actually computes. The normal approximation in GB-ARENA-1 is useful for planning power. It gives no finite-sample acceptance rule for a skewed distribution of cluster-level cash differences, particularly when bankruptcies, provider failures and bounded terminal estimates occur on different arms.

Ship a conservative fixed-sample reference for synthetic tasks with provable bounds. Define the cluster statistic on the entire enrolled roster. Predeclare the result assigned to candidate-caused failure and either bound the value of unresolved outcomes conservatively or return `Inconclusive`. Hoeffding’s one-sided bound on a bounded cluster statistic gives a concrete first implementation and an independent arithmetic oracle. It will often be too conservative for production workloads. That makes it useful as a reference against which more efficient registered methods can be validated. Where the task has no admissible bounds or applicable test, the result remains an engineering comparison. [Hoeffding’s original paper](https://doi.org/10.1080/01621459.1963.10500830)

The hard requirement verdict remains per realized episode. A population claim about failure probability is an additional claim. For example, with zero failures and independent identically sampled clusters, an exact one-sided upper bound is `1 − α_i^(1/n)`. At the plan’s first-request level of 0.025, it takes 368 clean clusters to put that upper bound below 1%. Three episodes on each railroad still count as one cluster. T-GYM-9 also needs a non-inferiority null **at the declared harm margin**. Equal exposure tests power to accept a safe arm. It cannot establish false-promotion control at the margin.

```diff
diff --git a/planning/drafts/D8_partIV_gym_agent.md b/planning/drafts/D8_partIV_gym_agent.md
@@ -902,1 +902,1 @@
-1. **Commit.** Hash the request into the qualification ledger, durably, before any confirmation world exists. It names the candidate artifact, baseline, task, scoped claim, study type, and one registered **decision program**: the primary decision rule with its operational margins, the authorized interim looks (or the fixed sample size), the cluster weights, the budget, and the handling of failed runs. The endpoints and variants that must hold together for promotion are predeclared, and error is allocated across any endpoints among which a promotion can select.
+1. **Commit.** Hash the request into the qualification ledger, durably, before any confirmation world exists. It names the candidate artifact, baseline, task, scoped claim, study type and one registered **decision program**. The program binds its null, direction, estimand, cluster aggregation and weights, operational margins, authorized looks or fixed sample size, budget, failure handling, test version and assumptions. Predeclare the endpoints and variants that must hold together. Allocate error across endpoints among which promotion can select. Bind the preanalysis at the assigned request level before drawing the roster.
@@ -909,1 +909,4 @@
 **Why the sum is not enough on its own.** The α-spending sum bounds campaign error only if each request's test controls its conditional false-promotion probability given all earlier feedback. Fresh clusters do not guarantee that by themselves when an administrator can restart campaigns, pick a favorable endpoint, or drop candidate-caused failures. The durable scoped index, the registered decision program and the disposition counts close those routes.
+
+**DESIGN · Fixed-sample reference.** On independent equal-weight clusters with a common preproved range [L,U], reduce the registered episodes within each cluster to one paired EV difference. Where terminal or failure handling gives an interval, use its conservative lower endpoint, with bounds that cover that statistic too. For the registered mean-gain margin δ, promote on the EV endpoint only if `mean(D) − (U−L)·sqrt(log(1/α_i)/(2n)) > δ`, at the single final look (Hoeffding, 1963). Choose L and U from task support and the failure rule before confirmation. A range breach is an integrity failure. Preserve every assigned case and return `Inconclusive` if a whole-pair fault leaves the test without a registered conservative result. Admit other weights, dependence structures and stopping rules through their own level argument. Use GB-ARENA-1 for sizing.
+**DESIGN · Requirement and risk endpoints.** Enforce inherited hard atoms on each observed episode before EV can qualify. A claim about future synthetic failure frequency is a separate registered endpoint at cluster support. For the zero-failure independent identical-cluster reference, use the exact upper bound `1−α_i^(1/n)` on the probability of any registered failure in a cluster. Report `n`, the number of episodes per cluster and the failure definition.
@@ -1012,1 +1015,1 @@
-2. **T-GYM-9 (was B3 T-009), hazard integral against counting.** On a synthetic short line with a known hazard law, compare the clusters needed to detect a 20% safety-exposure increase. Planted arms at 0% and 20%: the 0% arm must not be flagged above level α.
+2. **T-GYM-9 (was B3 T-009), hazard integral against counting.** On a synthetic short line with a known hazard law, compare the clusters needed to detect a 20% safety-exposure increase. Keep the 0% and 20% arms and add a statistical non-inferiority null exactly at the registered margin. Check false promotion at that boundary, power at the safe interior, and rejection of the harmful arm by the relevant requirement. Report separate denominators for the per-episode atom and the statistical claim.
@@ -1059,1 +1062,1 @@
-| PO-ARENA-1 (was B3 PO-ARENA-RR-01) | Σ α/[i(i+1)] over i ≤ n = α·n/(n+1) < α. Campaign error is bounded by α (0.05, ID-49) under conditional level control per request | Exact rational sum; the conditional-level argument for the registered test; restart, selection, censoring and adaptive-null fixtures |
+| PO-ARENA-1 (was B3 PO-ARENA-RR-01) | Σ α/[i(i+1)] over i ≤ n = α·n/(n+1) < α. Campaign error is bounded by α (0.05, ID-49) under conditional level control per request | Exact rational sum and the registered test's level argument. Check the fixed-sample inequalities independently, including a gain at the null margin, a range breach, a conservative interval and clustered repeats. Retain restart, selection, censoring and adaptive-null fixtures |
```

## 4. Bind masks, previews and batches to the recipient’s belief cut

The current trait scopes `view` and `legal_visible` by principal but leaves `sample(k, stream)` unscoped. That allows two implementations both consistent with the sketch. One samples the requesting desk’s posterior. The other samples a company-wide posterior that has seen a different desk’s report. For example, a new inspection can change Maintenance’s posterior and leave Dispatch’s raw reports and revision unchanged. A preview that samples the pooled posterior nevertheless tells Dispatch about the inspection. There is also a type-level reverse edge. The sketch-owned `frr-belief` trait accepts the higher `frr-gym::DecisionPoint`, even though §35.2 grants `gym → belief`. [Dependency DAG](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:12215)

Use an immutable recipient-specific cut for both views and sampling. Keep the action mask’s DP-specific rules in Gym and construct runnable particles there from pure, weighted initialization inputs. Cuts bind identity, ownership epoch and admitted evidence versions, so cache reuse can preserve isolation and deterministic replay. Vectorization still groups by DP kind. Within a group, the runner must partition by input shape, artifact and authorized batch scope before inference. Cross-world vectorization can reuse one authorized model invocation without sending one actor the serialized inputs of another actor or provider lane. The decisive test is to mutate a nonrecipient delivery and check both the **preview distribution** and the **mask** with the same cut and stream.

```diff
diff --git a/planning/drafts/D8_partIV_gym_agent.md b/planning/drafts/D8_partIV_gym_agent.md
@@ -394,10 +394,12 @@
 /// frr-belief. One estimator in every mode (PO-GYM-14). The estimator digest is part of the TaskId.
 pub trait BeliefTwin {
-    fn ingest(&mut self, d: &Delivery) -> Result<BeliefRev, Refusal>;   // the recipient's revision increases strictly
-    fn rev(&self, who: PrincipalId) -> BeliefRev;                       // per principal; never advanced by others' deliveries
-    fn view(&self, who: PrincipalId, q: &ActorQuery, budget: TokenBudget) -> ActorView; // per-field as_of, uncertainty
-    fn legal_visible(&self, who: PrincipalId, dp: &DecisionPoint) -> VisibleActionSet; // masks (§27.6 rule 2)
-    fn sample(&self, k: u32, stream: StreamKey) -> Vec<ParticleWorld>;  // CRN-keyed draws from the posterior
+    fn ingest(&mut self, d: &Delivery) -> Result<BeliefRev, Refusal>;
+    fn cut(&self, scope: &AuthorizedActorScope, rev: BeliefRev) -> Result<BeliefCut, Refusal>;
+    fn view(&self, cut: &BeliefCut, q: &ActorQuery, budget: TokenBudget) -> ActorView;
+    fn sample(&self, cut: &BeliefCut, k: u32, stream: StreamKey) -> Result<Vec<WeightedParticleInit>, Refusal>;
     fn estimator(&self) -> EstimatorDigest;
 }
+// BeliefCut is immutable and binds world generation, company, principal, owner epoch and delivered inputs.
+// WeightedParticleInit carries pure model inputs and weight. It has no evaluator handle or kernel world.
+// frr-gym constructs ParticleWorld from those inputs and computes legal_visible(dp, view) on the same cut.
 pub struct ParticleWorld { pub world: frr_kernel::World /* owned by §15 */, pub weight: Weight }
@@ -411,1 +413,1 @@
-- `VecEnv` advances worlds asynchronously, each to its own next DP. The batching unit for learning and inference is **all open DPs of one `DpKindId` across worlds**. One policy call can serve, say, 512 `crew.call/1` DPs from 512 worlds (illustrative).
+- `VecEnv` advances worlds asynchronously, each to its own next DP. Index open DPs by `DpKindId` across worlds. Before inference, partition a kind by action and observation schema, artifact, feedback scope and authorized lane and audience. An authorized homogeneous group can still serve 512 `crew.call/1` DPs from 512 worlds in one policy call (illustrative). Check each returned answer against its original DP and cut. Cross-world batching grants no new read scope.
@@ -583,1 +585,1 @@
-| PO-GYM-14 (new) | `frr-belief` has no mode-conditional estimator path; the estimator digest is equal in sim and real builds | `check-deps` plus build-digest comparison |
+| PO-GYM-14 (new) | `frr-belief` has no mode-conditional estimator path and the estimator digest is equal in sim and real builds. A mask and a sampled preview use only the chosen recipient cut | `check-deps` plus build-digest comparison. Mutate a delivery to another desk or company and check unchanged masks and preview results for the same cut and stream. Plant a pooled posterior, reuse a cut under another owner epoch and compose a mixed-scope batch |
```

## 5. Model dispatch territory by governing method and delivered evidence

The current observation table offers CTC indications and a “dark-territory” channel. That is too coarse a distinction for the work the gym wants to measure. Canadian OCS can operate with an ABS overlay, and CROR Rule 105 addresses non-main track, including non-signalled sidings. CROR also describes certain overlapping authorizations subject to prescribed protection. A blanket assumption that any overlapping limits are illegal would make a conservative simulator’s capacity choice look like a regulatory finding. In the US, 49 CFR §218.35 supplies a distinct yard-limits case on main track, and the provision itself recognizes a block-signal case. In Mexico, article 95 of the *Reglamento del Servicio Ferroviario* recognizes written-order, verbal segment-control and centralized signal-control systems. Article 99 ties operational rules to the systems adopted. That is substantially more concrete than a generic Mexican placeholder, while actual carrier or territory assignment still needs admitted evidence. [Transport Canada OCS Rules](https://tc.canada.ca/en/rail-transportation/rules/2025-2026/canadian-rail-operating-rules/occupancy-control-system-ocs-rules), [CROR Rule 105](https://tc.canada.ca/en/rail-transportation/rules/2025-2026/canadian-rail-operating-rules/switches), [49 CFR §218.35](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-218/subpart-C/section-218.35), [Mexico’s 2016 amending decree, articles 95 and 99](https://sidof.segob.gob.mx/notas/docFuente/5448475)

Use §26’s effective rule instrument and territory assignment to select the reporting contract. Carry the signalling overlay and indication availability separately. That allows M1 to support conservative synthetic fixtures and leaves an honest route to richer capacity modeling. A solver can withhold a grant outside modeled support and report that model limitation. The same result cannot establish a statutory violation. The only real-mode data path in this change is the existing authorized, read-only partner record path.

```diff
diff --git a/planning/drafts/D8_partIV_gym_agent.md b/planning/drafts/D8_partIV_gym_agent.md
@@ -218,2 +218,4 @@
-| Dispatch indications (CTC territory) | Unit occupancy and route state at control points | seconds after the event | Dispatch | Kernel occupancy, with indication latency | Partner CAD export under contract (R2+) |
-| Dark-territory (non-signalled) reports | Scoped authority records and crew-reported clearings: track warrants issued and limits cleared in a US scenario; OCS clearances in a Canadian scenario. Each uses its own §26 instrument. Mexican scenarios carry versioned territory rules or explicitly synthetic rules | On the crew's authorized report | Dispatch | Kernel authority and report model, with territory-specific report clocks | Approved partner records |
+| Dispatch indications | Indicated occupancy and route state where the configured system provides them, with explicit unavailable and stale states | On authorized indication delivery | Dispatch | Indication model over kernel state, with latency and loss | Read-only partner CAD export under contract (R2+) |
+| Dispatch authority and crew reports | Scoped records using the territory's §26 instrument, such as track warrants in a US warrant fixture, OCS clearances and reports in a Canadian fixture, or the adopted system in a Mexican fixture | On that instrument's authorized delivery or crew report | Dispatch | Kernel authority and report model with territory-specific clocks | Approved partner records |
+| Yard and non-main-track reports | Locally reported clearings, handoffs and other observations under the applicable track-use regime | On authorized local report | Yard, Local, Dispatch as scoped | Local operator and report model | Approved partner records |
+**DESIGN.** Resolve the governing method of control, track-use regime, signalling overlay and indication coverage as separate fields on a dated territory slice. §26 owns applicability, §15 owns simulator grants, and this registry owns delivered observations. Keep synthetic territory assignments labelled synthetic. A missing applicable method is unresolved. An indication of vacancy alone supplies no authority.
@@ -648,1 +650,3 @@
 **Known-answer fixtures (DESIGN).** The same economic request is run as (1) a US common-carrier rate increase or terms change with one qualifying recipient and one whose request or shipment lies outside the preceding 12 months, (2) a distinct US contract offer, (3) a Canadian traffic-accommodation, OCS, duty-and-rest and interchange case, and (4) a Mexican carrier-to-carrier interconnection and personnel-licensing case under a concession fixture. A missing Mexican crew-regime case and an as-of rule change during a simulated cross-border trip are added. Each country has passing, failing and `Undetermined` cases that need no partner data. A planted carry-over of the US rule into each of the other two regimes must fail.
+
+**DESIGN · Method-of-control fixtures.** On synthetic territory, exercise a US yard-limits case under §218.35 alongside the warrant case, a Canadian OCS-with-ABS case under CROR 303(b) alongside a Rule 105 non-main-track case, and distinct written-order and centralized-signal scenarios under Mexico's Reglamento del Servicio Ferroviario arts. 95 and 99. An identical geometry and a changed regime select different report contracts. In the Canadian case, distinguish a supported conditional overlap from a conflicting authority. If the meso tier conservatively withholds an otherwise admissible move it cannot represent, record that coverage limit and its capacity consequence. Plant an ABS indication interpreted as a clearance and a missing Mexican instrument silently replaced by a US warrant.
```

The first hunk’s final paragraph belongs below the complete observation table ending at “Regulator notices.” In D8, insert it after that row to preserve Markdown table rendering. This is a layout adjustment to the hunk’s insertion point.

## 6. Bind qualification evidence to executable semantics and promotion scope

The current `TaskProgram` hashes visible fields, including brief and estimator digests. An implementation can still change a report-lag card, the action-mask rule, the default heuristic invoked by a desk, an annex wrapper or a scorer reducer without an obvious change to any field in that sketch. A `Promoted` receipt could then appear to cover two materially different experiments. Conversely, merely rebuilding equivalent code need not create a new scientific task. Freeze both the **semantic inputs** and the **actual execution manifest**. For custody, use §14.4’s existing committed roster, seed policy and evaluator build. That resolves the seam without designing a second sealing protocol. [Test Track sealing contract](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:3648)

The receipt sketch also contains exact dispositions while the actor protocol promises a summary. Give them separate wire types. An evaluator or authorized Interlocking reviewer can check the signed evidence. An actor gets the registered summary once. Bind promotion use to the evidence scope, including the desk or company role and operation class. A short-line Dispatch result might support a scoped R1 replay claim. It cannot carry a Treasury claim by virtue of being embedded in the same company artifact. This enforces the existing per-desk rung and CF-05 rules.

```diff
diff --git a/planning/drafts/D8_partIV_gym_agent.md b/planning/drafts/D8_partIV_gym_agent.md
@@ -842,5 +842,6 @@
     pub value: ValueSpec,
     pub brief_templates: Vec<Digest>,       // a brief change makes a new task (§27.7)
     pub estimator: EstimatorDigest,         // the frr-belief estimator (PO-GYM-14)
     pub rule_pack: RulePackDigest,          // effective §26 rule versions and inheritance policy; a regime change makes a new task
     pub closure: ClosureContract,           // §27.6 rule 4
+    pub semantics: TaskSemanticsRef,        // transitive registry and card digests for reports, masks, defaults, scheduler, adapter feedback, valuation and scorer
@@ -885,12 +886,15 @@
 pub struct CampaignRequest {                // committed (hashed) before any confirmation world exists
     pub campaign: CampaignId, pub index: u32, pub candidate: ArtifactDigest, pub baseline: ArtifactDigest,
     pub task: TaskId, pub claim: ClaimText, pub study: StudyType, pub clusters: u32, pub episodes_per_cluster: u8,
     pub decision_program: QualificationProgramRef, // canonical scoped claim, estimands, margins, test, looks,
                                                    // cluster weights and failure policy (§28.8 step 1)
+    pub execution: ExecutionManifestRef,   // generator, evaluator, engine and adapter builds, admitted inputs and feedback scope
     pub budget: ComputeLedger, pub idem: IdemKey,
 }
-pub struct Receipt { pub decision: QualDecision /* Promoted | NotPromoted | Inconclusive | Refused */,
-                     pub index: u32, pub alpha_spent: Rational, pub units_used: ComputeLedger, pub hash: Digest,
-                     pub candidate: ArtifactDigest, pub baseline: ArtifactDigest, pub task: TaskId,
-                     pub program: QualificationProgramRef, pub dispositions: DispositionCounts /* every assigned cluster */,
-                     pub signature: Signature }
+// Evaluator custody. Interlocking verifies the proof through a scoped internal projection.
+pub struct Receipt { pub summary: QualificationSummary, pub execution: ExecutionManifestRef,
+                     pub request: RequestCommitRef, pub roster: RosterCommitRef, // §14.4
+                     pub candidate: ArtifactDigest, pub baseline: ArtifactDigest, pub task: TaskId,
+                     pub program: QualificationProgramRef, pub dispositions: DispositionCounts,
+                     pub signature: Signature }
+pub struct QualificationSummary { pub decision: QualDecision /* Promoted | NotPromoted | Inconclusive | Refused */,
+    pub index: u32, pub alpha_spent: Rational, pub units_used: UnitSummary, pub hash: Digest }
@@ -906,1 +910,1 @@
-5. **Answer.** The agent receives a **receipt only**: decision, index, level spent, units used, hash. It is returned once, under the registered disclosure schedule, and its signed evidence binds both artifacts, the TaskId, the decision program, the level and the realized dispositions. Units used are reported at the granularity the study specifies. A scope, integrity or power failure yields `Inconclusive` or `Refused`, as registered.
+5. **Answer.** The agent receives `QualificationSummary` once on the registered schedule, with units at its approved granularity and a hash of the signed proof. The proof binds both artifacts, the TaskId, execution manifest, canonical request, predeclared roster, decision program, level and every disposition. The evaluator verifies the executed build and configuration against the commitment. Mutate a delivery-lag card and a feedback wrapper to test semantic identity, substitute the evaluator build to test execution identity, and verify that actor reads expose only the summary (PO-ARENA-6). A scope, integrity or power failure yields `Inconclusive` or `Refused`, as registered.
@@ -1390,1 +1394,1 @@
-| R0 → R1 | A `Promoted` receipt on sealed synthetic families (synthetic topology for LLM-class artifacts); ARH battery clean; `model-robust` ranking; task audit resolved | Simulated performance against `DH-…` on the stated family | Owner (`qual:admin`) |
+| R0 → R1 | A verified `Promoted` receipt on sealed synthetic families (synthetic topology for LLM-class artifacts), clean ARH battery, `model-robust` ranking and resolved task audit. Bind the evidence to the requested artifact, desk or company role, operation family and claim support. A transfer beyond that support needs its own registered evidence | Simulated performance against `DH-…` on the stated family and role | Owner (`qual:admin`) |
```

Have §40’s gate consumer reject a mismatched scope even when the proof signature and artifact digest verify. That tests the promotion boundary independently of Arena’s receipt production.

## 7. Make bilateral interchange a legitimate, testable disclosure path

PO-GYM-15 says a change to firm G’s sealed parameters can affect firm F’s actor stream *only* through the public mirror. But this same section permits interchange acceptance and receiving-capacity messages, and §16.9 already distinguishes agreement, physical delivery and custody. If G accepts less traffic, F may legitimately learn that its offer was partly accepted, or later that its car missed a connection. A test that demands public-mirror-only mediation either rejects those behaviors or encourages stripping useful information from the gym. The confidentiality obligation is causal. F cannot observe G’s private parameter directly. It can observe the authorized messages and service outcomes the parameter causes. [Trip Plan handoff state machine](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:5198), [Tariff interchange economics](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:7847)

Test both directions on the same sentinel shipment. First freeze the authorized delivered history and mutate the receiving carrier’s sealed fact. The sender’s transcript must stay equal. Then let the simulator deliver a valid acceptance, hold or missed-cutoff report, and verify that the sender can re-plan from it at the right time with an admissible reason. Use the existing custody and accounting contracts to prevent a physical arrival, a custody transfer, a recognition and a cash settlement from collapsing into one event. This also corrects the current wording that describes interchange economics as cash events irrespective of settlement state.

```diff
diff --git a/planning/drafts/D8_partIV_gym_agent.md b/planning/drafts/D8_partIV_gym_agent.md
@@ -467,1 +467,2 @@
 - **Lineage potency.** A planted disconnected handoff and a planted duplicate settlement must both be rejected by the lineage and conservation tests, and a planted forced default must be explained by the trace. These checks run before FA certification exists (M2), so the pure truth-cash and conservation checks must catch the duplicate settlement on their own. A short reproducible trace is published next to the ten-year M1 score run.
+- **Interchange control.** In a variant of the same sentinel, the partner acknowledges capacity and the car is physically delivered, but the agreement's custody condition has yet to occur. Delay the authorized acknowledgement or custody report, cross a cutoff and replay a duplicate message. Verify one custodian and one accrued obligation on the correct intervals, no premature `CashMoved`, and an actionable re-plan based on the sender's delivered report. Both carrier projections cite the same handoff lineage (§16.9).
@@ -493,2 +494,2 @@
-- **The disclosure mirror** (B5 H-010; generator owned by §14). Competitors are known only through synthetic analogs of EP 724, R-1, PUWS, Form 55 and tariffs, generated from sealed truth under the real aggregation, masking, sampling and lag rules. **Why:** a policy trained where competitors' private data is visible learns to use information no real carrier has (E092, E093). B5 adopted the mirror on reversal cost. Retrofitting information partitions later means changing the observation schema.
-- **Interchange economics.** Car hire (per diem time and mileage, B5:700), revenue divisions and interline settlement are cash events in each company's `frr-ledger` stream. They are certified in FA through pending pairs for sampled episodes (C-B5-03, §23). Conservation runs per company and across the pair at the interchange (ARH-01).
+- **The disclosure mirror** (B5 H-010; generator owned by §14). General competitor intelligence uses synthetic analogs of EP 724, R-1, PUWS, Form 55 and tariffs under the real aggregation, masking, sampling and lag rules. Bilateral facts and jointly experienced service outcomes use their own registered recipient projections, delivery clocks and reason codes. A carrier receives the offered or accepted terms it is party to, its handoff records and its authorized service reports (E092, E093). The report generator keeps the other carrier's private cost inputs in its own scope.
+- **Interchange economics.** Physical delivery, custody, car-hire responsibility, division, clearing and settlement carry distinct linked identities (§16.9, §22.9). Paymaster emits recognition and later cash movement or noncash resolution through §23. Only eligible `CashMoved` enters EV. Sampled episodes certify in FA through pending pairs (C-B5-03). Conservation runs per company and across the pair (ARH-01).
@@ -584,1 +585,1 @@
-| PO-GYM-15 (new; absorbs PO-ECON-10, which was B5 PO-GYM-1 and is tombstoned to this PO per ID-25; §22 references it) | Multi-firm walls: no read of another company's actor channel succeeds (RC-303); perturbing firm G's sealed parameters changes firm F's actor stream only through public-mirror channels; conservation holds across each interchange | Fuzzed cross-principal reads; the B5 T-012a cross-firm perturbation, with a planted leak (G's contract rate in F's observations) that must be caught; ARH-01 across the pair |
+| PO-GYM-15 (new; absorbs PO-ECON-10, which was B5 PO-GYM-1 and is tombstoned to this PO per ID-25; §22 references it) | Cross-company reads are refused (RC-303). Equal authorized delivered histories imply equal actor transcripts. A difference caused by another firm's sealed inputs reaches the actor only in a registered public, bilateral or service-outcome delivery. Conservation holds across each interchange | Fuzz cross-principal reads. In B5 T-012a first freeze F's authorized history and plant G's unrelated private contract rate in F's payload and repair. Then let an authentic acceptance or missed cutoff reach F on schedule. Require the legitimate change in F's view, and apply ARH-01 across the pair |
```

## 8. Give model-authored desk policies an executable contract

The reference architecture promises that a language model can author high-rate policies and typed OR code can execute them. The plan never specifies what the model produces. GB-AGENT-2 compounds the ambiguity by budgeting 12 monthly rule-set revisions while describing the rule-set itself as the qualified artifact. A monthly plan update can be an ordinary action of a frozen artifact. Substituting a different high-rate evaluator changes the executable policy and its evidence.

Start with typed parameter patches over registered policies. A dispatcher patch might adjust objective weights within declared bounds or choose a registered lookahead profile. The checker should bind the parent policy, input shape, scope and compatible plan profile. The existing solver and legal-grant boundary continue to validate every action. This gives the owner a real high-rate policy-authoring surface and a clean experiment: at equal execution budget, compare an authored policy with the existing policy on the same held-out decisions. Use the existing version-checked plan cutover for plan data. Admit revised executables through the artifact qualification path. Report discovery authoring cost, witnessed online adaptation cost and steady execution cost on the horizons to which each applies.

```diff
diff --git a/planning/drafts/D8_partIV_gym_agent.md b/planning/drafts/D8_partIV_gym_agent.md
@@ -1586,1 +1586,1 @@
-- **One artifact, every desk.** The agent's digest covers its OR configurations, thresholds, prompt templates, tool policy and frozen memory. It is qualified and authorized as that digest (§28.7). **DESIGN**
+- **One artifact, every desk.** The agent's digest covers its policy registry versions, executable OR configurations, allowed plan parameter ranges, thresholds, prompt templates, tool policy and frozen memory. It is qualified and authorized as that digest (§28.7). Checked plan updates inside the manifest are episode state. A changed executable policy needs an artifact digest and evidence for that digest. **DESIGN**
@@ -1858,2 +1858,3 @@
-- **Substituted.** 12 monthly revisions of a dispatch rule-set at 200,000 tokens each is 2.4×10⁶ tokens per year. Executing them on 10⁵ DPs per day costs CPU only, against 7.3×10¹⁰ tokens for per-DP calls.
-- **Intuition.** On high-rate desks the qualified artifact is the rule-set. The model is its author, and its quality is scored like any other policy.
+- **Substituted.** 12 discovery-lane revisions at 200,000 tokens each cost 2.4×10⁶ authoring tokens (illustrative). Executing a frozen policy on 10⁵ DPs per day costs CPU, against 7.3×10¹⁰ tokens per simulated year for the per-DP-call arm. Report the authoring cost and its declared reuse horizon beside execution cost. Count any admitted online planning calls separately.
+- **DESIGN · Authoring interface.** The model submits a typed `PolicyPatch` with a parent digest, registered policy kind, bounded parameter changes and their desk and plan scope. The existing typed policy checks and interprets the admitted parameters. The patch format carries neither executable code nor connector operations. Run fixture and held-out comparisons at the registered CPU ceiling, record the deployed digest and retain the incumbent on refusal.
+- **Intuition.** A frozen high-rate policy can execute across many DPs while the model spends its budget on finding and testing revisions. The active operating plan may change within the policy's admitted contract through §30.4.
@@ -1875,1 +1876,1 @@
-| PO-AGENT-2 | The artifact digest covers model ref, scaffold, prompt templates, tool policy, sampling, OR configs, thresholds and frozen memory. A change to any of them changes the digest | Mutation test per field |
+| PO-AGENT-2 | The artifact digest covers model ref, scaffold, prompt templates, tool policy, sampling, policy registry versions, executable OR configs, allowed plan parameter ranges, thresholds and frozen memory. Only manifest-admitted policy interpreters and episode plan inputs reach L1 | Mutation per field, a valid in-envelope plan change, a wrong-parent patch, an out-of-envelope value and a substituted interpreter under the old qualification receipt |
```

## 9. Make Cab retries preserve bytes and respect current disclosure rules

Round one correctly identified that a replay flag cannot be inserted into an immutable receipt. The sample now nests the original as a parsed JSON object. That representation preserves the object’s fields but does not specify the original bytes. A gateway can reorder keys, normalize escapes or serialize the number fields differently. There is also a control conflict. §33.3 says recovered results go through **current disclosure policy**, while §31.8 promises the original bytes after authorizing “the receipt read.” A partial redact-and-replay cannot satisfy byte equality. Returning the earlier receipt after loss of its disclosure scope cannot satisfy the §33 rule. [Ballast session and retry contract](/Users/jemanuel/projects/franken_railroads/planning/drafts/D9_partV_substrate.md:306)

Keep the immutable result and a separately projected envelope. On a permitted replay, return a typed UTF-8 string representing the exact stored receipt. On a scope change, return only the result status that the caller is currently entitled to see. Keep the idempotency entry intact and ensure there is no second mutation under either path. A lost response after an ownership transfer is a useful test. The new owner can receive the current task state without acquiring the former owner’s receipt, and the former owner’s retry cannot reopen a completed decision.

```diff
diff --git a/planning/drafts/D8_partIV_gym_agent.md b/planning/drafts/D8_partIV_gym_agent.md
@@ -2041,1 +2041,1 @@
-| Idempotency keys | Every state-changing verb (`run`, `prepare` and commit verbs) takes `--key`. A key is scoped by the authenticated principal, the session and world generation, and the verb, and it binds the canonical payload bytes. Receipts are durable in `frrd`. On a retry, the receipt read is authorized and an existing key is resolved **before** transient commit preconditions (such as the current revision) are checked, so a lost reply never turns into a spurious RC-608. The same key with the same payload returns the original immutable receipt bytes, byte for byte, inside a response wrapper marked `replayed: true`, and performs no second mutation. The same key with a different payload is RC-609. A changed proposal, including an applied repair, is a fresh preparation under a fresh key, never a retry | PO-CAB-6 |
+| Idempotency keys | Every state-changing verb (`run`, `prepare` and commit verbs) takes `--key`. Its scope is authenticated principal, compartment, session, world generation and verb, and it binds canonical payload bytes. Store operation outcome and immutable receipt together (§33.3). After scope authorization, resolve the key before transient commit preconditions. For the same payload, return the durably recorded disposition, including in-progress. Return original receipt bytes in the replay wrapper's `receipt_utf8` field only when every stored field remains authorized. Its decoded UTF-8 bytes equal the saved JSON receipt excluding NDJSON framing. Otherwise return the authorized recovery status or a scoped refusal and preserve the existing operation. Fresh projections such as `next_actions` belong to the wrapper. A different payload under the same scoped key is RC-609. A changed proposal, including an applied repair, requires a new key | PO-CAB-6 |
@@ -2121,6 +2121,6 @@
 $ frr decide commit p:9a1… --expect-rev 9812 --key k-78 --robot
 {"v":1,"event":"frr.commit.receipt/1","data":{"accepted":true,"effect":"after committed frontier + 90 min lead (S-7)"}}
 
 $ frr decide commit p:9a1… --expect-rev 9812 --key k-78 --robot        # retried after a lost response
-{"v":1,"event":"frr.replay/1","replayed":true,"receipt":{"v":1,"event":"frr.commit.receipt/1","data":{"accepted":true,…}}}
-                                                                        # wrapper; "receipt" is the original bytes, byte for byte
+{"v":1,"event":"frr.replay/1","replayed":true,"receipt_utf8":"{\"v\":1,\"event\":\"frr.commit.receipt/1\",\"data\":{\"accepted\":true,\"effect\":\"after committed frontier + 90 min lead (S-7)\"}}"}
+                                                                        # decoded receipt_utf8 equals the original receipt line before its delimiter
@@ -2211,1 +2211,1 @@
-| PO-CAB-6 (new) | An authorized exact retry under the same scoped idempotency key and payload returns the original receipt bytes byte for byte, inside a `replayed` wrapper, and performs no second mutation; a different payload under the same scoped key is RC-609; an applied repair is a fresh preparation, never a retry under the old key | Lab tests with a lost response, a restart, a revised belief, a duplicate send, cross-principal key reuse, a stale world generation and a repair replayed under the old key |
+| PO-CAB-6 (new) | An exact retry returns the durable disposition and performs no second mutation. With current disclosure permission, the wrapper preserves exact receipt bytes. With reduced scope it returns only the permitted status or refusal. A different payload under the same scoped key is RC-609. An applied repair is a fresh preparation | Lab tests with lost response, restart, revised belief, duplicate send, cross-principal and cross-compartment reuse, stale generation and repair under the old key. Compare raw UTF-8 through CLI and MCP, and narrow disclosure after the original commit |
```

## 10. Audit traction work and fuel in compatible units

ARH-04 compares “fuel burned” with Davis resistance times distance plus grade potential. Fuel in a mass or volume unit cannot be compared directly to mechanical work in joules. There is also a false-pass case even after unit conversion. Over a round trip that returns to the same elevation, net potential change cancels. If the train climbs under power and brakes on the descent, totaling only resistance and net potential can omit the positive work required on the climb. An agent or kernel could appear to pass while giving the train free propulsion. Conversely, a downhill coast that spends potential energy should not be flagged for using no traction. Train Sheet already specifies a wheel-work balance in PO-MICRO-4 and separate fuel-rate cards. Reuse those contracts. [Train Sheet energy balance](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:4868), [FRA freight train resistance study](https://railroads.dot.gov/elibrary/resistance-freight-train-forward-motion-volume-ii-implementation-and-assessment)

For admission, exact fuel conservation remains independent of mechanical fidelity. Where the tier supports the requisite terms, check wheel work on contiguous segments and then require an admitted energy-source budget for that work. Keep braking losses and any modeled storage explicit. At tiers lacking the energy support, report the coverage gap while still enforcing the exact inventory checks. This gives an honest path to fuel-value claims without putting fine-scale energy models on M1’s critical path.

```diff
diff --git a/planning/drafts/D8_partIV_gym_agent.md b/planning/drafts/D8_partIV_gym_agent.md
@@ -764,1 +764,1 @@
-| ARH-04 | Locomotive conservation; fuel mass balance; fuel burned ≥ the physics lower bound (Davis resistance × distance + grade potential) | `energy-created` | Trains moving without fuel or power |
+| ARH-04 | Locomotive conservation and exact fuel inventory balance. Where the tier carries the inputs, check §15 wheel-work balance and the admitted energy-source bound in common joules | `energy-created` | Phantom power, unaccounted fuel and traction with no energy source |
@@ -784,1 +784,4 @@
-**The three railroad-specific audits.**
+**Railroad-specific audit mechanics.**
+- **ARH-04, energy bounds (DESIGN).** Reuse PO-MICRO-4. For a fixed-consist segment, balance positive work supplied at the wheel against kinetic and potential energy changes and nonnegative resistance and braking work. Track admitted storage, recovery or external energy at the same control boundary if modeled. Use declared energy content and a conservative conversion bound to check fuel-supplied wheel work in joules. Keep fuel inventory in its own exact unit, with admitted conversions. Report tier and coverage. Where the mechanical inputs are unsupported, show the unresolved check and retain the exact inventory audit.
+- **Potency.** An all-powered level segment with a planted zero fuel debit and no other energy source fails. A downhill coast with enough initial energy passes. An uphill–downhill round trip with braking cannot erase the ascent's required positive work by netting the elevation change. Use a synthetic card and an independent analytic work balance.
+
```