# Review round 1, slice D: §21 Yard Check, §22 Tariff, §23 Paymaster, §24 Train Order, §25 AFE, §26 Rule Book

| # | Title | Kind | Impact | Plan lines affected |
|---:|---|---|---|---|
| 1 | Freeze posting generations and recover ambiguous settlements safely | architecture | high | 7542–7561, 7580–7591, 7612–7615, 7643–7647, 7846–7849 |
| 2 | Give cash, accrual, and settlement distinct event semantics | correctness | high | 7515–7538, 7651–7656, 7845 |
| 3 | Enforce what the capital program can know at each stage | correctness | high | 7981–7996, 8256–8259, 8279, 8404–8405 |
| 4 | Stop C3 on a decision bound and price each consequence once | correctness | high | 7089–7103, 7403–7407, 7429–7430 |
| 5 | Value the study policy that the railroad can actually execute | correctness | high | 7901, 7955–7959, 7968–7974, 8070–8088, 8108–8119 |
| 6 | Resolve U.S. commercial applicability for the specific action and movement | domain | high | 7145, 7245–7250, 7391, 7728, 7904, 8532–8534, 8560–8566 |
| 7 | Make Yard Check evidence types enforceable at the claim boundary | consistency | high | 6329–6330, 6404–6406, 6531–6544, 6555–6581, 6710–6714, 6810–6848, 6932–6936 |
| 8 | Find enabling bundles from route feasibility and audit the whole portfolio | architecture | high | 8229–8236, 8256, 8402–8404, 8413 |
| 9 | Resolve a dated bundle of applicable law, orders, and approvals | architecture | high | 8449–8450, 8471–8501, 8688–8699 |
| 10 | Require an independent capacity outcome and validate year-type compression | test | high | 8223, 8240–8252, 8341, 8413–8415, 8429 |
| 11 | Model Canadian grain payouts and interswitching as distinct proceedings | domain | high | 7249, 7680, 8536, 8571–8575, 8672–8676, 8700–8701, 8721 |
| 12 | Make Mexican access and tariffs executable at instrument scope | domain | high | 8537–8546, 8576, 8725 |
| 13 | Score the coverage an agent will get and enforce prospective eligibility | test | high | 6494–6508, 6557–6559, 6756–6767, 6782–6785, 6932–6935 |
| 14 | Resolve charge authority before computing an invoice | feature | high | 7218–7242, 7248, 7411, 8515, 8723 |
| 15 | Qualify demand-sensitive decisions over joint response and equilibrium sets | correctness | high | 7164, 7172, 7189, 7409, 8010–8011 |
| 16 | Separate interchange custody, billing, incurred amounts, and payment | domain | high | 7263–7286, 7290, 7412, 7439–7440 |
| 17 | Ship prospecting evidence early and measure incremental lift separately | feature | medium | 7304–7308, 7422–7425, 7431 |
| 18 | Use §28.4 for terminal value and retain the signed contribution | consistency | high | 7148, 7712, 7900, 7951–7952, 7964, 8305–8320 |
| 19 | Complete the operating-rule fixtures before they qualify the gym | domain | high | 8622–8635, 8703, 8727–8731 |
| 20 | Correct the FA scale evidence and benchmark the actual posting path | test | medium | 7480, 7759, 7793, 7803–7806, 7877 |

Line numbers refer to `PLAN_round0.md`. Revisions 7 and 13 belong to `D4_testtrack_yardcheck.md`. The other revisions belong to `D7_tariff_paymaster_trainorder_afe_rulebook.md`. Where two revisions touch the same paragraph, the diffs use the order shown. Companion references identify changes for owners of other slices. The review proposes no reversal of a binding ruling. New tolerances, proof formats, and workflow choices below are **DESIGN** or **TARGET**. I checked the named FA interfaces in source at `b91345bc`. Performance and conformance remain implementation tests.

## 1. Freeze posting generations and recover ambiguous settlements safely

Two independent problems can corrupt a book even when each posting passes FA admission. Partitioning gross rows by party can put a debit in one part and its credit in another. Also, re-running partitioning after a timeout can change `p1of2` into `p1of3`. FA then sees a different identity for arguably the same obligation. Changing the posting principal can have the same effect. FA’s external-subledger path also tracks feed and batch consumption, so rebuilding a Workpaper under a new feed key can defeat that protection.

Freeze the event cut, balanced parts, and FA identities before submission. For two-book settlement, persist and verify the complete expected receipt set per side. A timeout plus an empty lookup is insufficient if the writer could still publish. Otherwise the bridge can reverse a real payable while the other side is still committing. This extends the B8 saga and CF-06 without adding another GL. FA’s registry documents same-book `PostBatch` semantics and its external-detail source confirms the separate feed identity. Applicability of batching to the exact external-subledger path belongs in the pinned acceptance suite. [FA posting verbs](/Users/jemanuel/projects/franken_accounting/registries/verbs.toml:268) · [FA external-subledger identity](/Users/jemanuel/projects/franken_accounting/crates/fa-journal/src/external_subledger.rs:704)

```diff
@@ -7554,0 +7555,3 @@
+pub struct PostingManifest { pub generation: GenerationId, pub cut: EvidenceCutId, pub partition: PartitionPolicyId,
+    pub principal: PrincipalScopeRef, pub parts: Vec<PreparedPartRef>, pub digest: Blake3 }
+// A prepared part pins exact intent bytes, the FA idempotency key, feed/batch identity and expected gross legs.
@@ -7560,2 +7563,3 @@
-- **Deterministic overflow partitioning.** If a summary exceeds 128 rows, 32 legs or 8 KiB, `summarize` splits by the first dimension in `order` that separates the rows, packing canonical-ID-sorted values greedily into parts. It is a pure function of the row *set* and the policy version, so row order cannot change the result, and the parts fold exactly to the unpartitioned total (PO-FA-4). A row set that no dimension can split within limits is refused, never truncated.
-- **Idempotency key grammar.** `frr1:<book>:<slot_kind>:<entity>:<family>:<period>:p<k>of<n>:g<gen>` (B5 §9.11 item 5, extended with the part index). FA's identity rule is vid = H(book ‖ principal_scope ‖ idempotency_key) (R3 §1.3), so a duplicate post is a point conflict. `gen` increments only through a supersession record.
+- **DESIGN · Deterministic overflow partitioning.** Pack canonical, individually balanced source posting groups before folding their detail rows. Use the declared dimension order where it preserves balance. Check each part against the pinned FA encoder and validator for balance, unit/entity rules, rows, legs and bytes. Check exact event membership and gross-leg conservation across parts. An indivisible group that cannot fit returns a typed workpaper exception.
+- **DESIGN · Idempotency key grammar.** Keep `frr1:<book>:<slot_kind>:<entity>:<family>:<period>:p<k>of<n>:g<gen>`. Persist the entire manifest before the first FA call. Both transports resume the same prepared bytes, principal and feed/batch identities. An identical retry recovers the recorded outcome; changed content at the same identity is a conflict. Late source events and partition changes enter an explicitly reviewed correction or supersession, after the prior generation has a verified disposition.
+- **DESIGN · Publication.** Use an atomic same-book `PostBatch` where GATE-FA-5 proves the pinned path supports the intended members. Otherwise persist each part's disposition and expose the slot as incomplete until all expected receipts verify. Keep one live generation per logical slot; an accepted partial generation blocks a replacement Original.
@@ -7586,1 +7590,1 @@
-            │timeout  ─▶ Indeterminate ─reconcile by key─▶ Committed | Planned
+            │timeout  ─▶ Indeterminate ─verify by pinned identity─▶ Committed | ProvenAbsent | Indeterminate
@@ -7591,1 +7595,1 @@
-One token per slot and at most one live `Original` per slot (PO-FA-2). Replaying the outbox after any crash leaves FA unchanged (PO-FA-3).
+**DESIGN** · One token per logical slot and at most one live Original per manifest part (PO-FA-2). Recovery publishes any intended missing parts at most once and preserves every previously published part, workpaper and receipt (PO-FA-3). A stale FA plan can be refreshed against the same approved intent only if its admitted effects still match.
@@ -7613,1 +7617,1 @@
-| FA-RAIL-ACC-15 | Partition limits: 128 rows → 1 part; 129 → 2; 33 legs → 2; 8,193 bytes → 2; row order permuted | Identical parts; parts fold to the total |
+| FA-RAIL-ACC-15 | For splittable groups, exercise 128/129 rows, 32/33 legs and 8,192/8,193 encoded bytes; permute event order and include a debit/credit pair split by party | Identical balanced parts, exact gross totals and event membership. Force an oversized indivisible group and verify typed refusal |
@@ -7645,3 +7649,3 @@
-3. **Reconcile by receipt, never by local belief.** After a crash, timeout or restart, each side is read from FA by its idempotency key and its receipt verified. Local state alone never moves a pair to `Settled`.
-4. **Compensate only under review.** If one side commits and the other is refused or unavailable past the deadline, the pair enters `CompensationRequired`. The bridge prepares a compensation plan (a `Reversal` in the committed book, or a corrected re-post of the failed side at `g+1`) and a human reviews it with the evidence triple. Nothing is reversed automatically.
-5. **Certification requires both verified receipts** (G-FA-4). A sampled-episode certificate that contains any pair not in `Settled` reports it as unresolved and fails PO-FA-5.
+3. **DESIGN · Reconcile by manifest.** After restart, verify each expected FA receipt against book, principal, intent and generation. Persist each transition with a compare-and-set on the pair version. One verified side and a potentially in-flight opposite side remain indeterminate. An absence proof requires a verified FA basis and a fenced or drained writer for that submission.
+4. **DESIGN · Compensate under review.** On a deadline breach, open a work item. Admit a reversal or corrected repost only after the opposite submission has a definitive disposition and the reviewer has the current receipt set. Verify that disposition again at execution. Bind replacement and reversal receipts to the original pair.
+5. **DESIGN · Certify a terminal disposition.** A settled pair has the complete verified receipt set for both sides. A void has verified neutralization of every published part and definitive disposition of every remaining part. A void is reported with its own lineage; it cannot certify a settlement.
@@ -7849,1 +7853,1 @@
-| PO-FA-5 (C-B5-03) | No reachable pair state reports `Settled` or certifies with fewer than two verified receipts; resume by key after any interruption reaches the same pair state | FA-RAIL-ACC-14; model check of `PairState` |
+| PO-FA-5 (C-B5-03) | Settlement requires both complete verified side manifests; a void requires complete neutralization and absence evidence | FA-RAIL-ACC-14 and GATE-FA-6: kill after FA commit before receipt, retry through the fallback, interrupt a multipart side, race retry with compensation, and deliver a delayed receipt after a deadline |
```

Carry the multipart and indeterminate cases into §40’s existing FA acceptance receipts. In the schema, replace `PairSide.receipt` with a side manifest and part-indexed verification results.

## 2. Give cash, accrual, and settlement distinct event semantics

`TruthCashEvent` currently includes accruals, while rewards read `TruthCashEvent`s and statement projection accepts those same events. That leaves an implementer free to value an earned receivable as cash, value it a second time when paid, or omit the receivable to preserve the cash objective. A similar ambiguity arises when car hire accrues daily, is netted at month-end, and is paid in the next period. Minimizing this distinction makes Shortline-1 easier to build and easier to game.

Keep CF-06’s one typed event stream and pure projection. Give it explicit cash and recognition semantics, link both to a common economic reference, and require valuations to declare the firm boundary. The decisive fixture is a shipment earned in one quarter, partly paid in the next, and written off later. It should move earnings, cash, and receivables on three independently checkable schedules. Add a two-carrier netting fixture to cover the same boundary across §22, §23, and §28.

```diff
@@ -7515,4 +7515,9 @@
-pub struct TruthCashEvent {                  // the training truth (CF-06): cash and accrual facts, never balances
-    pub id: EventId, pub firm: FirmId, pub at: Tick, pub valid: CivilDate, pub kind: CashKind /* Cash | Accrual */,
-    pub amount: Money, pub counterparty: Option<PartyId>, pub source: TypedEventRef,
-}
+pub struct TruthEconomicEvent {              // CF-06: realized facts, no stored balances
+    pub id: EventId, pub firm: FirmId, pub at: Tick, pub valid: CivilDate,
+    pub source: TypedEventRef, pub leg: EconomicLegRef, pub kind: EconomicEventKind,
+}
+pub enum EconomicEventKind {
+    Recognized { amount: Money, coverage: TickRange },
+    CashMoved { signed_amount: Money, counterparty: PartyId, settlement: Option<SettlementId> },
+    NonCashResolution { amount: Money, reason: ResolutionReason }, // includes offsets and write-offs
+}
@@ -7521,1 +7526,1 @@
-K-EV and every reward read `TruthCashEvent`s, never the projection and never FA (B3:595; G-FA-8).
+**DESIGN** · K-EV and the reward consume a typed cash-only view of the stream, plus §28.4 continuation. Select the firm or consolidated perimeter up front. Match internal cash transfers by economic leg and settlement to eliminate them at a consolidated perimeter while retaining each firm's own cash view. Tax, FX and transaction costs that move cash remain in scope. A terminal receivable contributes only through expected collectible proceeds in the registered continuation.
@@ -7527,1 +7532,1 @@
-pub fn project(events: &[TruthCashEvent], policy: &PolicySet, basis: ReportingBasis, period: Period) -> ProjectedStatements;
+pub fn project(events: &[TruthEconomicEvent], policy: &PolicySet, basis: ReportingBasis, period: Period) -> ProjectedStatements;
@@ -7651,1 +7656,1 @@
-**Where it runs.** In training the projection settles both sides of an interline charge at once, because truth is one event stream. The pending-pair machinery runs in the certification lane (two sampled firms, two fresh books) and in every real book.
+**DESIGN · Where it runs.** Training derives both sides from the same recognized agreement, then resolves open balances and emits cash only on the simulated payment event. The pending-pair machinery runs in the certification lane and in real books. Accounting publication and cash payment have distinct receipts and times.
@@ -7845,1 +7850,1 @@
-| PO-FA-1 (B5 PO-FA-1) | Projection trial balance = FA certified trial balance to the cent on sampled episodes | B5 T-010 with a planted one-cent law difference |
+| PO-FA-1 (B5 PO-FA-1) | Trial balances, scoped statement lines and applicable open-item roll-forwards agree to the cent on sampled episodes; unsupported treatments are enumerated outside the certified scope | T-010 plus partial collection after close, a later write-off, and a net two-carrier payment; mutate earned-as-paid and duplicate-payment handling and require failure |
```

§28.4 and the §23 interfaces should consume the typed cash view. `EconomicLegRef` and `EconomicEventKind` are proposed in-repo types. The projection ceiling and FA’s book-of-record role stay intact.

## 3. Enforce what the capital program can know at each stage

The program chooses “proceed, defer or stop per stage and scenario.” That formulation lets a solver stop precisely in scenarios where a future overrun will occur, even when those scenarios share an identical observation history at the commitment date. The model can then report an attractive value for a policy no CFO can implement. Branch-option least-squares Monte Carlo has the corresponding problem if it fits and scores exercise decisions on the same paths or reads latent future arrivals as state.

Key recourse to delivered information, with complete scenario identity reserved for evaluation. Also distinguish the gap of the finite MIP supplied to the solver from the gap to the full network optimum. The local `fsci-opt` result exposes a best bound, gap, and limit status for the supplied problem. Those fields do not measure missing columns or surrogate error. [FrankenSciPy `MilpResult`](/Users/jemanuel/projects/frankenscipy/crates/fsci-opt/src/lib.rs:1394)

```diff
@@ -7994,0 +7995,3 @@
+/// Recourse groups alternatives by evidence delivered to the decision principal at the gate.
+pub struct StageInformationSet { pub gate: StageGateId, pub principal: RoleRef,
+    pub delivered_history: EvidenceCutId, pub members: Vec<ScenarioId> }
@@ -8256,2 +8259,2 @@
-- **Program.** Binaries x_{k,p} choose one portfolio p per cluster k, or none. Cross-cluster bundle variables y_B carry the measured interaction correction I_B with y_B ≤ x for each member's cluster choice and y_B ≥ Σ members − (|B| − 1). Constraints: budget by year, liquidity floor, CVaR_α, stage-gate recourse (proceed, defer or stop per stage and scenario), precedences, exclusions and KPI soft constraints with shadow prices (B5 §9.7 step 4).
-- **Scale.** At most 200 binaries by construction, within `fsci-opt` MILP reach (dense rows, no presolve; E043). A greedy-plus-Lagrangian fallback reports its optimality gap. Nothing in v1 needs Class I-scale MIP without decomposition (E043).
+- **DESIGN · Program.** Choose portfolio columns and enforce the cross-cluster links of §25.5, budgets by year, liquidity, CVaR, precedence, exclusions and priced KPI constraints. Admission checks liquidity at the dates cash is required. Proceed, defer and stop variables are indexed by stage and delivered-information set. Leaves with the same history share one action. A perfect-foresight solve is separately labeled as a bound for the same finite problem.
+- **TARGET · Scale.** Count portfolio, linking and recourse binaries together against the 200-binary target. Measure `fsci-opt` before using this target as a capacity promise. Report the checked feasible incumbent, solver status, and verified finite bound for the supplied model when available. The greedy-plus-Lagrangian fallback can report a gap only with a valid bound on that same problem. Label omitted columns, recourse approximation and interaction error separately.
@@ -8279,1 +8282,1 @@
-- Valuation is least-squares Monte Carlo over the scenario index with the prospect-arrival process as a state variable.
+- **DESIGN** · Fit a least-squares Monte Carlo exercise policy on discovery paths, then score it on separate paired paths against static and feasible adaptive baselines. Only arrived prospect evidence delivered by the gate enters exercise state. Specify the future arrival process in the scenario generator.
@@ -8404,1 +8407,1 @@
-| PO-CAP-3 (new) | On cases with ≤ 6 candidates, brute-force enumeration and the MIP select the same portfolio when the surrogate is replaced by exact values | Parity test |
+| PO-CAP-3 (new) | On cases with ≤ 6 candidates, enumerate portfolios and feasible observation-indexed policies and compare with the exact-value MIP under a declared tie rule | Parity and potency: two leaves share the same stage history and have opposite optimal actions after revelation. A leaf-indexed mutant must violate nonanticipativity or exceed the feasible oracle |
```

§25.3’s `StageGateRecourse`, §24’s regret output, and Appendix E.5 should reference this information-set contract. Best-in-hindsight regret remains useful when its comparator is explicitly labeled as such.

## 4. Stop C3 on a decision bound and price each consequence once

An estimate with `SE < |mean − threshold|` can still have substantial sign error, and repeated checking makes the nominal error harder to interpret. A convincing CRN correlation for total annual cost can also coexist with unusable precision for a quote that turns on a specific terminal window. Separately, §22 can charge train-hour delay, crew and locomotive clocks, penalties, and shipper retention twice if the train-hour rate already embeds the latter components. Finally, a convex fitted curve is convex by construction. That is no evidence that the simulator’s complete intervention response is convex near a path or operating-plan change.

Use the paired decision difference as the estimation unit. Keep separate cost and revenue changes, lock the pricing basis, and use a fixed final look by default. A multi-look scheme earns early stopping only through a registered error rule. The maintenance replay required by CF-08 remains mandatory. For §22.5’s illustrative variance, the whole-pair counts are 128, 39, and 13 after rounding upward. The worst useful test is a near-threshold case in which several early looks favor the wrong action.

```diff
@@ -7089,1 +7089,1 @@
-1. **Pair.** Build two scenarios from one state: base, and base plus the counterfactual (add the traffic, drop the shipment, change the plan, add the siding). Both arms share every Philox stream key `(world, stream, stable_entity_key, ordinal)` (spine §7.7; C-B2-03), so a given train's dwell, failure and weather draws are identical in both arms.
+1. **Pair.** Build both arms from one state and share the §15.10 latent-life DrawKeys wherever stream meaning and entity identity correspond. Preserve exogenous draws across arms, allow different realized event times and draw use, and report shared and arm-specific coverage. Qualify variance reduction on the paired decision difference.
@@ -7091,5 +7091,5 @@
-3. **Difference.** Compute Δ total system cost per replication: delay train-hours × resource-specific delay cost, car-days, crew starts and recrews, locomotive hours, fuel, missed connections, service-commitment penalties and the demand response through the TLC model (§22.7). Report the mean, the paired SE and ρ_CRN.
-4. **Attribute.** Split the externality by resource × window using the kernel's delay attribution (owned by §15; B5 OPEN-10, carried as OPEN-ECON-5). This is what makes C3 a cost that charges the *causing* train, where ABC charges the *suffering* train (GB-ECON-1).
-5. **Stop.** Stop at the first `reps` where the SE of Δ is below the decision-relevant margin (the distance from the decision threshold), or at a compute cap, in which case the card shows `Indeterminate{se}`.
-
-Arithmetic for affordability (A-ECON-1, was B5 A-001; illustrative): with σ of annual system cost $2.0M per cluster and a target SE of $0.25M, unpaired runs need (2.83/0.25)² = 128 replications per arm; CRN with ρ = 0.7 needs 38; with ρ = 0.9, 13. GATE-ECON-2 tests ρ_CRN ≥ 0.7.
+3. **Difference.** Compute C3 at a declared firm or network perimeter and show Δ revenue and Δ retained demand alongside Δ cost. Each realized consequence has one economic component and one pricing basis. A composite train-hour rate declares the crew, equipment and service components it displaces. Use aligned terminal continuation or demonstrate that unfinished flows and obligations cancel at the horizon.
+4. **Attribute.** Use the kernel's resource × window attribution for diagnosis. Preserve an unattributed or interacting residual when it cannot identify unique causes. The paired total is primary. In multi-carrier runs show the affected firms' costs and the joint total, with internal transfers eliminated at the joint perimeter.
+5. **Stop.** Freeze the comparator, material margin, pair schedule, family error budget and compute cap before evaluation. Use one final look by default, or a registered group-sequential or anytime-valid procedure with an applicable error guarantee. Admit a sign or ordering only when the paired decision interval, widened for material model uncertainty, lies wholly inside one decision region. At the cap return `Indeterminate` with the interval, pairs consumed and next useful evaluation.
+
+**HYPOTHESIS / illustrative arithmetic (A-ECON-1).** Equal arm SDs of $2.0M and target paired-mean SE of $0.25M require 128 unpaired replications per arm, 39 paired replications at ρ = 0.7, or 13 at ρ = 0.9. GATE-ECON-2 records ρ_CRN and measures core-seconds and probability of resolving the predeclared decision margin at matched budget.
@@ -7099,2 +7099,2 @@
-- **Meta-model.** A convex `MarginalCostSurface` per resource × direction × window, fitted from paired runs. Queries inside its trust region return C3; outside it the estimator falls back to paired runs, and if the budget is exhausted the card refuses (G-ECON-4).
-- **Bounded local approximation (DR-5 synthesis).** When the surface is convex in the load λ, the exact discrete increment of k trains obeys k·D′(λ) ≤ ΔD ≤ k·D′(λ+k). Adding the surface's own fit band gives an **analytic whole band** [ΔC_lo, ΔC_hi]. The approximation is admitted only if the decision is the same at both ends of the band: for accept/reject, the contribution has the same sign at both ends; for a ranking, no pair of alternatives swaps anywhere inside the joint band. If the band straddles, the estimator escalates to paired runs (G-ECON-8). It never reports the approximate decision.
+- **Meta-model.** A `MarginalCostSurface` is a candidate screen until a decision-valid error envelope is admitted for its query support. Bind the trust region to plan, topology, resource, window, perturbation size and demand regime. Outside support or without admitted error bounds, fall back to paired runs or return a typed unresolved result.
+- **Bounded local approximation (DR-5).** For a convex reference or admitted convex approximation, use endpoint slope bounds for the finite increment. Widen by the error of the increment, including both endpoint errors when only level errors are available, and by affected-resource, price and response terms. Include explicit topology, regime and plan-change exclusions. Admit an action only if the whole joint decision interval preserves the ordering and requirements. Use held-out multi-resource and nonconvex regime changes to test the envelope itself, not the convexity of its fitted representation.
@@ -7403,1 +7403,1 @@
-| PO-ECON-3 (was B5 PO-MONEY-3) | On worlds with all ρ_window < 0.3, C3 = C2 within MC SE | Property test on Test Track worlds |
+| PO-ECON-3 (was B5 PO-MONEY-3) | On the declared low-load separable control, C3 and C2 are equivalent within a predeclared economic margin; low utilization alone grants no equivalence | Exact control plus a low-load counterexample with a missed connection or discrete crew start. Inject a duplicated delay component and a zero-margin repeated-look case |
@@ -7429,2 +7429,2 @@
-| KILL-ECON-1 (was B5 KILL-COST-1; the Q-001 falsifier) | B5 T-002 shows a value-weighted flip rate < 2% between R/C2 and C3 across the ρ range | Drop C3 from pricing; use C2 + R. Keep C3 for capital only if §25's interaction tests show interactions |
-| KILL-ECON-2 (was B5 KILL-CRN-1) | ρ_CRN < 0.3 and cluster evaluation exceeds 24 core-hours for k = 10 | Capital cards drop to "screening only" on queueing or flow meta-models; pricing uses C2 plus a surface fitted from unpaired runs with a widened band |
+| KILL-ECON-1 (was B5 KILL-COST-1; the Q-001 falsifier) | B5 T-002 supports a value-weighted flip rate < 2% in a registered pricing class at adequate precision | Retire routine C3 calls within qualified C2 or bounded-approximation support; retain URCS as a side view and C3 as the reference and escalation path |
+| KILL-ECON-2 (was B5 KILL-CRN-1) | Retain the ρ_CRN < 0.3 and 24 core-hour cluster diagnostic; separately report the decision-resolution rate at budget | Capital uses labeled screens where the reference is unaffordable. Pricing may use an unpaired surface only with the same decision-preserving admission proof. G-ECON-1 and the CF-08 paired maintenance requirement still apply |
```

Synchronize BET-4, §40, and Appendix E.3. Use GATE-ECON-1/2/8 to record false decisions, valid admissions, unresolved cases, and core-seconds on the same registered tasks. A narrow band with poor coverage is a failed estimator.

## 5. Value the study policy that the railroad can actually execute

Maximizing noisy conditional means creates positive selection bias. For a study with an irrelevant signal and two actions with true value zero, the mean of the simulated maximum can be positive even with many outer replications. The outer SE can shrink around that biased answer. A second issue is timing. A traffic count delivered after a grant expires leaves a different feasible decision, and a letter of intent can itself alter demand or commitment. A scalar “delay cost” and the original action set cannot capture either case.

Use exact summation on small discrete cases. In larger cases, build a policy on one sample, then score its realized value on separate scenarios. Compare a lower bound for that policy with a valid upper bound on the immediate alternative set before marking the study worth buying. Treat unattainable costs and turnaround times as assumptions. The corrected GB-DEC-1 arithmetic uses its displayed $26.38M throughout. Its threshold is `3.50/24.77`, and its break-even accuracy at $0.4M is approximately `0.8910`. The small exact example and the uninformative-study negative control are stronger tests than a generic unbiasedness assertion. [Rainforth et al., *On Nesting Monte Carlo Estimators*](https://proceedings.mlr.press/v80/rainforth18a.html)

```diff
@@ -7901,1 +7901,1 @@
-5. **Buy information on expected sample information, not perfect information** (C-B5-02; B8 §1.5). EVPI is shown only as an upper bound. Its one legitimate use is to discard: if EVPI is below a study's cost, no version of the study can pay.
+5. **Buy information on expected sample information** (C-B5-02; B8 §1.5). EVPI bounds the pure information gain on the same opportunity set and value basis. Time, market commitments and any effects of acquiring information belong in the comparison of feasible policies.
@@ -7959,0 +7960,2 @@
+// The study receipt additionally pins delivery, expiry, the follow-up policy digest,
+// independent evaluation support, and separate net-value bounds and Monte Carlo precision.
@@ -7968,4 +7970,4 @@
-- **Estimator (mining §22.4).** Preposterior analysis: VOI(o) = E_y[max_a E(U | a, y)] − max_a E(U | a). It is computed by nested Monte Carlo with common random numbers on the shared scenario index, and reports its Monte Carlo SE. The status is `Indeterminate` when the sign of net VOI (EVSI − cost − delay cost) is unresolved at 2·SE.
-- **The zero check runs first.** If no outcome of the study can flip the choice, EVSI is zero and the card says "no study result changes the choice" (mining GB-29 pattern). This is the cheapest correct answer, and GB-DEC-1 shows it is not rare.
-- **A study is a likelihood, not a label.** Every `InformationOption` carries a `StudyLikelihood`: a confusion matrix by state for discrete studies, or an error distribution for continuous ones, with its own provenance and color. An `Assumed` likelihood triggers the "decision rests on assumption X" banner (G-DEC-5, was mining G-HELM-5).
-- **Buy rule (C-B5-02).** Buy when EVSI − cost − delay cost > 0 at 2·SE. EVPI is reported only as `evpi_bound`; using it to buy or rank studies is refused (G-DEC-8).
+- **DESIGN · Estimator.** Compute pure EVSI as E_y[max_a E(U | a, y)] − max_a E(U | a) on an unchanged opportunity set. Sum exactly for finite discrete inputs where practical. For simulation, learn a follow-up rule on discovery draws, freeze it, and evaluate it on independent paired draws. Report its policy value, MC precision, and the bound or unresolved gap to the best achievable policy. Maximizing estimates on evaluation draws supplies no lower bound.
+- **DESIGN · Zero check.** Certify zero pure EVSI when exact enumeration or conservative bounds prove a common optimal action over all eligible study outcomes. Otherwise report no observed flip with its evaluation coverage or continue the evaluation.
+- **DESIGN · Attainable study.** Pin the likelihood, delivery distribution, missing/out-of-window result, principal, validity, cost and available follow-up actions. Re-evaluate feasibility at the delivery time, including lost booked capacity, expired offers and foregone cash. Treat purchase options that themselves change rights or commitments as interventions with information, costed on the same scenario set.
+- **DESIGN · Buy rule.** Recommend the frozen study policy only if its conservative net value exceeds that of the best eligible immediate or defer policy on the stated basis. Report lower and upper bounds, an assumed-input banner where applicable, and `Indeterminate` when the sign is unresolved. Use EVPI for an upper-bound discard on the scope it actually bounds.
@@ -8073,4 +8075,4 @@
-- **The decision threshold.** S1 alone beats the pair only if the posterior P(congested) falls below (29.88 − 26.4)/(29.88 − 5.11) = **0.1405** (C-B5-02, using the rounded $26.4M; the unrounded value gives 0.1413).
+- **The decision threshold.** S1 alone beats the pair when posterior P(congested) < (29.88 − 26.38)/(29.88 − 5.11) ≈ **0.1413**.
 - **A symmetric study with accuracy a.** A "congested" signal keeps the pair. A "not congested" signal has probability 0.5 and leaves posterior P(congested) = 1 − a.
-  - At a = 0.80 the posterior is 0.20 > 0.1405: the choice does not change, so **EVSI = 0**.
-  - In general EVSI(a) = 0.5 × max(0, 3.48 − 24.77 × (1 − a)) $M.
+  - At a = 0.80 the posterior is 0.20 > 0.1413 and **EVSI = 0**.
+  - For a ≥ 0.5, EVSI(a) = 0.5 × max(0, 3.50 − 24.77 × (1 − a)) $M.
@@ -8081,5 +8083,5 @@
-| 0.86 | 0.14 | 0.006 | No |
-| 0.88 | 0.12 | 0.25 | No |
-| 0.892 | 0.108 | 0.40 | Break-even (C-B5-02: about 89.2%) |
-| 0.95 | 0.05 | 1.12 | Yes |
-| 1.00 | 0 | 1.74 (= EVPI with the rounded pair value) | Yes |
+| 0.86 | 0.14 | 0.016 | No |
+| 0.88 | 0.12 | 0.264 | No |
+| ≈0.8910 | ≈0.1090 | 0.400 | Break-even |
+| 0.95 | 0.05 | 1.131 | Yes |
+| 1.00 | 0 | 1.750 | Yes |
@@ -8088,1 +8090,1 @@
-- **What the card shows.** `evpi_bound` $1.75M; `evsi` by the study's registered likelihood; the minimum accuracy for any value (a > 0.8595); the break-even accuracy; status `Zero{reason: "no study result changes the choice"}` at a = 0.80.
+- **What the card shows.** EVPI $1.75M, EVSI by likelihood, first positive pure EVSI above a ≈ 0.8587, break-even accuracy ≈ 0.8910, and certified zero pure EVSI at a = 0.80. This fixture assumes unchanged alternatives and immediate delivery.
@@ -8108,1 +8110,1 @@
-| PO-DEC-1 (was mining PO-HELM-1) | VOI ≥ 0 in expectation; the estimator is unbiased on conjugate toys | Known-answer tests |
+| PO-DEC-1 (was mining PO-HELM-1) | Pure EVSI is nonnegative on a common opportunity set; the exact estimator matches the oracle and the simulation receipt distinguishes policy evaluation from optimization error | Exact ties with an irrelevant signal, an informative signal, delayed or missing delivery, and independent evaluation of a frozen follow-up rule |
@@ -8113,1 +8115,1 @@
-| PO-DEC-6 (new, C-B5-02) | EVSI ≤ EVPI; GB-DEC-1 gives EVSI = 0 at a = 0.80 and break-even at a = 0.8918 ± 0.0005 | Known-answer fixture |
+| PO-DEC-6 (new, C-B5-02) | Pure EVSI ≤ EVPI on the same opportunity set; GB-DEC-1 gives EVSI = 0 at a = 0.80 and break-even at a = 1 − 2.70/24.77 | Exact fixture using the displayed input values |
@@ -8119,1 +8121,1 @@
-| GATE-DEC-1 (was mining GATE-HELM-02) | The Monte Carlo VOI estimator recovers closed-form EVSI on K discrete problems: χ² test of the K standardized deviations of the 100-seed means at α = 0.01 | M1 |
+| GATE-DEC-1 (was mining GATE-HELM-02) | Exact fixtures match the oracle. The simulated buy rule meets predeclared false-buy and detection tolerances on independent seeded cases at matched budget. Require potency against EVPI substitution and same-sample maximization on the irrelevant-signal case | M1 |
```

Update §24.10’s experiment row, G-DEC-6/8, §40, and Appendix E.4 to point to this gate. §21.4’s separating measurements and the partner-data experiment should use the same study-policy receipt.

## 6. Resolve U.S. commercial applicability for the specific action and movement

`is_regulated` is too coarse to decide notice, rate-case jurisdiction, service duty, fuel rules, or demurrage. Section 11101(c) covers increases in common-carrier rates and changes to common-carrier service terms, with a defined recipient population. A price decrease with unchanged terms is a useful negative control. §10707’s 180% threshold can answer a market-dominance screen for a specific rate proceeding. It cannot measure captive share, as K-FR presently assumes. Under §11102(c), the practicable/public-interest and competitive-service findings are distinct. Model the statutory branches and keep adjudicated findings bound to an actual proceeding or simulated determination. [49 U.S.C. §11101](https://uscode.house.gov/us/usc/119-120/t49/s11101/) · [§10707](https://uscode.house.gov/us/usc/119-120/t49/s10707/) · [§10709](https://uscode.house.gov/us/usc/119-120/t49/s10709/) · [§11102](https://uscode.house.gov/us/usc/119-120/t49/s11102/) · [EP 788 proposal](https://www.govinfo.gov/content/pkg/FR-2026-01-09/html/2026-00241.htm) · [STB fuel-surcharge findings](https://www.stb.gov/reports-data/economic-data/)

```diff
@@ -7145,1 +7145,1 @@
-**The OR trap (FACT for the arithmetic, E061, EV-010; reproduced by B7 §10).** Revenue 100, opex 60: OR 60%, operating income 40. Drop a shipment with revenue 10 and fully avoidable variable cost 7.5 (its own ratio is 75%). Opex becomes 52.5 on revenue 90: **OR 58.3%, operating income 37.5**. The ratio improves and the company is worse off by 2.5. In regulated common-carrier service this foil is also unlawful, because a carrier must provide transportation "on reasonable request" (49 U.S.C. §11101; EV-019). The agent's action space is therefore price, terms and service, with the 20-day rate-change notice as a latency (§22.8).
+**The OR trap (FACT for the arithmetic, E061, EV-010; EV-019 for the legal predicate).** Revenue 100, opex 60: OR 60%, operating income 40. Dropping revenue 10 with avoidable cost 7.5 gives opex 52.5 on revenue 90: **OR 58.3%, operating income 37.5**. When the fixture stipulates a reasonable common-carrier request under §11101(a), declining it solely to improve OR breaches the service requirement. Use §26.5 to resolve applicability and notice for each commercial alternative.
@@ -7245,2 +7245,2 @@
-- **Tariffs and contracts are different types.** Contract transportation is not subject to Part A rate regulation (EV-017), so every regulatory engine takes an `is_regulated` predicate, and the contract book is bilateral (§22.7.4).
-- **Fuel surcharge.** An index-linked program with lag, strike and step. For regulated traffic a surcharge computed as a percentage of the base rate is refused, and so is "double-dipping" (a surcharge plus an index escalator that already includes fuel). Both rules are FACT per B5 EV-022, which relied on the STB archived release and the 2007 Federal Register notice without reading the full decision text (OPEN-REG-5 reads it). Fuel-surcharge revenue is always reported separately (K-ORx; DR:100).
+- **DESIGN · Applicability.** For each movement and charge, resolve the effective instrument and the specific predicate bundle from Rule Book. Keep separate outcomes for common-carrier duty, notice, §10707 jurisdiction, EP 661 and demurrage. Scope any §10709 contract treatment to its covered transportation and retain the bilateral contract book.
+- **FACT / DESIGN · Fuel surcharge.** Where EP 661 applies, refuse a rate-percentage surcharge or a duplicative fuel-inclusive rate increase on the same traffic. Test both checks and a fuel-excluded escalator. Require dated index, lag, strike and step inputs and itemize FSC separately for K-ORx. OPEN-REG-5 completes movement-specific scope review against the decision itself.
@@ -7250,1 +7250,1 @@
-- **Notice latency.** Common-carrier rate changes wait 20 days after notice (EV-019). The gym enforces it as action latency on `Tariff.notice`.
+- **DESIGN · Notice latency.** For the increases and service-term changes covered by §11101(c), activate the change after the statutory interval from evidenced written or electronic notice to the applicable prior-12-month recipients. A publication timestamp alone supplies insufficient delivery evidence. Exercise a rate decrease with unchanged terms, staggered notices, a missing recipient and agricultural publication under §11101(d).
@@ -7391,1 +7391,1 @@
-| G-ECON-5 (was B5 G-MONEY-5) | `FscBasis::PctOfLinehaul` on traffic with `is_regulated = true` | Refuse (EP 661) |
+| G-ECON-5 (was B5 G-MONEY-5) | Scoped EP 661 applicability plus a base-rate percentage or duplicate fuel component on the same traffic | Refuse with the cited predicate; unresolved applicability yields an evidence request |
@@ -7728,1 +7728,1 @@
-| K-FR franchise | Retained share of the TLC-feasible market; captive share (R/VC > 180%) shown as regulatory exposure | URCS side view | Harvest captive shippers | K-FR captive share trend; demand response ranges (§22.7) |
+| K-FR franchise | Retained share of the TLC-feasible market; exposure to limited alternatives is bounded from dated rights and feasible service chains | Scoped URCS R/VC side view where applicable | Harvest shippers with limited alternatives | Trend in access to feasible alternatives; demand response ranges (§22.7) |
@@ -7904,1 +7904,1 @@
-8. **Every alternative must be legal in the scenario's regime.** An alternative that the regime does not grant is refused rather than priced. Example: refusing regulated common-carrier traffic is not an alternative, because 49 U.S.C. §11101 requires service "on reasonable request" (EV-019). The commercial alternatives are price, terms and service, with the 20-day notice latency.
+8. **Every alternative must be legal in the scenario's regime.** Query §26 for the action, movement, evidence and effective date. A reasonable request within §11101(a) creates a service duty. A covered rate increase or service-term change uses the §11101(c) notice receipt. Material unresolved predicates block a point recommendation and provide a repair path.
@@ -8533,2 +8533,2 @@
-  - the "practicable and in the public interest" branch, which after *Grand Trunk* requires a finding of inadequate service (EV-015, quoting FR 2026-00241);
-  - the statute's alternative competitive-service branch, which B5 dropped. Its exact text has not been read in this pass, so its fields stay OPEN (OPEN-REG-9) and no paraphrase is cited as FACT.
+  - **FACT** · Practicability and public interest form one statutory branch. Carry the inadequate-service finding required by the operative interpretation identified under C-B5-04 and EP 788; retain its date and authority.
+  - **FACT** · The alternative concerns necessity to provide competitive rail service under §11102(c)(1). **DESIGN** · Require its own finding in the proceeding, and track the Board's separate power concerning conditions and compensation. OPEN-REG-9 covers adjudicatory applicability and fixtures.
@@ -8560,1 +8560,1 @@
-- **What the screen says (FACT, EV-003; C-B5-04).** §10707(d)(1)(A) supplies a no-market-dominance result in a rate proceeding where the carrier proves R/VC below 180%. Above the threshold the engine returns `ThresholdMet` and nothing more. What follows in a rate case (qualitative market-dominance analysis, then a rate methodology) is OPEN-REG-1 (was B5 OPEN-3).
+- **FACT (EV-003; C-B5-04).** §10707(d)(1)(A) supplies a no-market-dominance result where the carrier proves R/VC < 180% in the scoped rate proceeding. At exactly 180% or higher return `ThresholdMet` with further findings required. Keep missing proof or a disputed movement basis unresolved. OPEN-REG-1 owns later rate-case methodology.
@@ -8563,2 +8563,2 @@
-- **Common carriage (EV-019).** In regulated common-carrier service the action space is price, terms and service, with rate changes effective 20 days after notice. "Refuse marginal traffic" is not an action (G-DEC-9).
-- **Contracts (EV-017).** Transportation under a §10709 contract "shall not be subject to this part". `Contract` is a distinct type and the regulatory engines take an `is_regulated` predicate.
+- **FACT / DESIGN · Common carriage (EV-019).** Evaluate reasonable-request service duty under §11101(a) and notice separately under §11101(c). Apply the notice recipient and effective-date tests in §22.8. Preserve the agriculture publication predicate of §11101(d).
+- **FACT / DESIGN · Contracts (EV-017).** Resolve a qualifying §10709 instrument for its covered movement. Preserve common-carrier duties for transportation outside that contract under §10709(f), and applicable safety, notice and billing predicates under their own instruments.
```

Also replace `is_regulated` and the single `regulated: bool` result in §22/§26 interfaces with a scoped applicability receipt. Change the `CompetitiveService` payload to carry a proceeding-scoped finding and update OPEN-REG-9’s default to unresolved until a finding is supported. The Part 1144 and 1145 statuses and the planted stale-row fixture stay under ID-27 and ID-41.

## 7. Make Yard Check evidence types enforceable at the claim boundary

The central register already corrects public “reconciliation” labels, but D4 still exports `ReconciliationReport` and names public gates reconciliation. A display rename leaves constructors and consumers free to treat a proxy inversion, an out-of-family public holdout, and partner agreement as interchangeable. A single report can contain all those results if each row’s evidence contract and consumer rule are enforced. This implements ID-12/40 and MF-1 directly in the owning subsystem. The mining report remains a valid workpaper pattern. [Mining Touchstone](/Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:4057)

```diff
@@ -6330,1 +6330,1 @@
-- **DESIGN** · Reconcile extensive quantities and inventory boundaries first. Publish the evidence cut, definitions, residuals, uncertainty and unexplained gaps. Derived ratios follow reconciliation.
+- **DESIGN** · Check physical balances and compare aligned extensive quantities before deriving ratios. Publish the evidence cut, definitions, residuals, uncertainty and unexplained gaps. Reserve partner reconciliation for authorized operating-record comparisons.
@@ -6404,2 +6404,2 @@
-**DESIGN** · `frr-recon::ident` owns the functional query and its identifiability report. Yard Check owns the scoring and
-reconciliation evidence envelopes. `RolePlanId`, snapshots, source slices and lane closure are Waybill/Gauge types.
+**DESIGN** · `frr-recon::ident` owns the functional query and its identifiability report. Yard Check owns the typed comparison receipts. `RolePlanId`, snapshots, source slices and lane closure are Waybill/Gauge types.
+Use §39.2 claim kinds and the §8 admission contract for every receipt.
@@ -6531,1 +6531,1 @@
-pub struct ReconciliationReport {
+pub struct YardCheckReport {
@@ -6540,1 +6540,1 @@
-    pub qualification: Vec<ScopedScoreReceipt>,
+    pub qualification: Vec<YardCheckRow>, // §39.2 claim kind + functional scope + verified evidence receipt
@@ -6555,1 +6555,1 @@
-#### As-of fit, reconciliation and observation models
+#### As-of fit, balance checks and observation models
@@ -6567,1 +6567,1 @@
-4. **DESIGN** · Use a ledger of identities, uncertainty and observation residuals. Reconcile each balance at the right scope.
+4. **DESIGN** · Use a ledger of identities, uncertainty and observation residuals. Check each balance at its declared scope.
@@ -6577,1 +6577,1 @@
-| R1 Linear reconciliation | Reconcile extensive quantities with weighted constraints, nonnegativity, and explicit nuisance/measurement error. Report pre/post residuals and covariance. | An unresolved gross error refuses commit at affected support. Report the bound on any quantity whose scope is incomplete. |
+| R1 Linear fit | Fit extensive quantities with weighted constraints, nonnegativity and explicit nuisance/measurement error. Report pre/post residuals and covariance. | An unresolved gross error refuses commit at affected support. Report the bound on any quantity whose scope is incomplete. |
@@ -6581,1 +6581,1 @@
-**DESIGN** · These level names refer to Yard Check reconciliation. Interlocking authority rungs are governed by §29.
+**DESIGN** · These are Yard Check fit levels. Interlocking authority rungs are governed by §29.
@@ -6711,2 +6711,2 @@
-| L2 Out-of-family public holdouts | **DESIGN** · Reconciliation | Seal STB EIS base-year segment counts, WSDOT FGTS tiers, and a NAIP-audited sample. Use frozen held-out states and years as additional tests. Preserve what each population and source measures. |
-| L3 Prospective public scoring | **DESIGN** · Prospective reconciliation | Register predictions before releases for EP 724, Form 55 and the eligible StatCan and ATTRAPI monthly series. Match to released observations through dated definitions and identities. |
+| L2 Out-of-family public holdouts | **DESIGN** · Holdout validation | Seal STB EIS base-year segment counts, WSDOT FGTS tiers, and a NAIP-audited sample. Use frozen held-out states and years as additional tests. Preserve what each population and source measures. |
+| L3 Prospective public scoring | **DESIGN** · Prospective scoring | Register before the target period starts under §10.2 for EP 724, Form 55 and eligible StatCan and ATTRAPI monthly series. Match releases through dated definitions and identities. |
@@ -6810,4 +6810,5 @@
-#### Reconciliation reports
+#### Yard Check reports
 
 **DESIGN** · Adapt Touchstone's `ReconciliationCertificate` and InvestigationCase workflow (mining §20.5–20.11,
-lines 4057–4207). A Yard Check report is a replayable record for a declared cut. Each rendered measure names its definition,
+lines 4057–4207). A Yard Check report is a replayable record for a declared cut. Its rows carry known answer, parity, holdout validation, prospective scoring, partner reconciliation, or performance.
+Bind each kind to its validated receipt constructor. Public serialization rejects a partner-reconciliation label or receipt and applies the §8 scope and role checks after deserialization. Each rendered measure names its definition,
@@ -6834,2 +6835,2 @@
-**DESIGN** · Register forecasts before the release, then attach released-series scores. A simulation or reconciliation
-posterior remains a model-derived comparator and carries its own provenance. Paymaster is the only accounting handoff
+**DESIGN** · Register forecasts at the §10.2 cutoff and attach released-series scores. A fitted or simulated
+posterior remains a model-derived comparator and carries its own provenance. Paymaster is the only accounting handoff
@@ -6848,1 +6849,1 @@
-| Paymaster, Rule Book and Cab (§§23, 26, 31) | Definition registry, authorized report inputs, relevant rule versions and verb contract. | Replayable reconciliation reports, rule-conditioned observations, investigation workpapers and common refusal codes. |
+| Paymaster, Rule Book and Cab (§§23, 26, 31) | Definition registry, authorized report inputs, relevant rule versions and verb contract. | Replayable Yard Check reports, rule-conditioned observations, investigation workpapers and common refusal codes. |
@@ -6936,1 +6937,1 @@
-| GATE-YC-NEI | Reconciliation | **TARGET** · Proxy admitted on verified public rows with the declared species, denominator, vintage and conversion. County GTM promotion additionally needs independently supported scale and an independent county-integral transfer test at the pre-registered loss tolerance. | Before each county claim |
+| GATE-YC-NEI | Parity and holdout validation | **TARGET** · Proxy admission requires a parity receipt for verified rows, species, denominator, vintage and conversion. County GTM promotion additionally needs independently supported scale and a separate county-integral holdout at the registered loss tolerance. | Before each county claim |
```

Under PO-YC-1, plant an otherwise valid public score mislabeled as partner reconciliation and verify refusal through both typed construction and wire decode. Revision 13 corrects the remaining public gate rows. Also normalize the residual public “reconciliation” wording at 6382 and §10.5 to comparison or holdout validation, respectively.

## 8. Find enabling bundles from route feasibility and audit the whole portfolio

A minimal hitting set answers a different question from general route enablement. Suppose one required clearance can be achieved by `A` or by the pair `B` and `C`, then a second restriction requires `D`. The minimal portfolios are `{A,D}` and `{B,C,D}`. A simple “hit each blocked segment” reduction can admit `{B,D}` or omit `{B,C,D}`. Connectivity, axle load, permissions and possession schedules can also make a superset infeasible.

Use bounded enumeration or a route certificate with explicit AND/OR prerequisites. Let it generate candidates, then independently check the full portfolio. In the MIP, a member’s inclusion is a sum over all chosen columns containing it. Counting distinct members correctly matters when multiple members sit in one column. Overlapping bundle corrections also need a residual relative to the terms already counted, or two valid exact bundle evaluations can jointly overpay the same benefit.

```diff
@@ -8231,3 +8231,3 @@
-3. **Newly-feasible-path bundles (C-B5-01).** For each flow in the demand baseline, Roadbed and Trip Plan compute the feasible route set with and without each candidate set. A minimal candidate set that makes a new route feasible for a flow (and no proper subset does) becomes a bundle. The search is a minimal hitting set over the blocking segments of each new route. It is exact for small route sets and capped at bundles of size ≤ 5 (TARGET), with overflow reported as `BundleBudgetExceeded`.
+3. **DESIGN · Newly feasible paths (C-B5-01).** For each registered flow and route scope, enumerate inclusion-minimal enabling sets using route prerequisites with AND and OR structure. Validate each against the full dated rights and Trip Plan checker, including exclusions and precedences. A hitting-set implementation is admissible for independently sufficient monotone fixes. Record routes explored, bound on subset size, and certificate or unresolved reason when the route or bundle search is incomplete. The size ≤ 5 target is a resource limit, with overflow reported as `BundleBudgetExceeded`.
 4. **Clusters.** Cut the remaining graph into clusters of at most 10 candidates (TARGET), splitting larger groups by mutual exclusion and precedence. **No cut may separate a forced bundle's members unless the bundle is registered as a cross-cluster link** (G-CAP-2).
-5. **Cross-cluster bundles** are evaluated jointly as linking variables in the MIP (§25.7). After selection, each one is re-evaluated in the context of the selected program. A correction that moves by more than 5% of the combined value triggers re-solving (at most three rounds), then `Unresolved { CrossClusterDrift }`.
+5. **DESIGN · Cross-cluster bundles.** Define inclusion for candidate i as z_i = Σ x_{k,p} over its cluster's columns containing i. Activate y_B iff all distinct z_i in B are one. Corrections are relative to the value terms already credited by the chosen columns and overlapping links. Replay the full selected program and decision-relevant challengers, including overlapping bundles, against the same scenarios. Apply the predeclared money/decision tolerance and the existing three-round re-solve limit. Unbounded residuals yield `Unresolved { CrossClusterDrift }`.
@@ -8236,1 +8236,1 @@
-**Why structural bundles rather than more random triples.** A random sample of held-out triples catches a serial chain only if it happens to sample that triple; with 10 candidates there are 120 triples. A chain is visible in the network structure before any simulation runs: the three links are the only way to create a path. Generating bundles from that structure makes the joint evaluation certain, at the cost of one route-feasibility pass.
+**DESIGN · Why structural bundles.** Ten candidates have 120 triples. A held-out sample can miss the only enabling chain. A route certificate identifies its prerequisites before replay, while bounded search and explicit coverage disclose when that discovery is incomplete.
@@ -8402,2 +8402,2 @@
-| PO-CAP-1 (C-B5-01, permanent) | On the serial-chain fixture, the bundle generator finds {A, B, C} from path analysis alone, including when the links sit in three clusters, and the program selects it at budget ≥ $3M | Fixture in CI forever (GB-CAP-2) |
-| PO-CAP-2 (new) | Every forced bundle is evaluated jointly; no MIP solution relies on a surrogate value for a bundle | Solver audit test |
+| PO-CAP-1 (C-B5-01, permanent) | Discover and select GB-CAP-2's serial chain under its existing budget, including across three clusters; also discover {A,D} and {B,C,D} in an AND/OR fixture | Exhaustive route and feasibility oracle on small cases; poison one apparent route with an exclusion |
+| PO-CAP-2 (new) | Each forced bundle is jointly valued and receives one residual correction in context; unresolved overlap cannot certify the program | Solver audit and exact portfolio replay with overlapping links and two bundle members inside the same cluster column |
@@ -8413,1 +8413,1 @@
-| GATE-CAP-1 (was B5 GATE-CAP-01, amended) | Surrogate error on held-out triples **and on every forced bundle** ≤ 10% of the portfolio value range; selection frequency ≥ 0.8 over 200 bootstraps, else "fragile" | M2 |
+| GATE-CAP-1 (was B5 GATE-CAP-01, amended) | Count every forced bundle's direct evaluation. Measure surrogate error ≤ 10% of the portfolio value range on held-out triples and unfit bundle contexts. Report selection frequency over 200 bootstraps and flag < 0.8 as fragile | M2 |
```

Appendix E.5 should use the same `z_i` definition and qualify its hitting-set shorthand. Include both exact selected-portfolio regret and full-context value error in the receipt. A repeated comparison against bundle points used to fit the surrogate is an implementation check.

## 9. Resolve a dated bundle of applicable law, orders, and approvals

One `LawVersionId` plus a list of dockets cannot represent an action governed by a statute, a generally applicable rule, an interim rate order, and a site-specific approval. A generic `InForce` check also conflicts with operative interim determinations. The freshness rule applies equally to historic replay and release as written, so reconstructing an old case might require an anachronistic verification record.

Keep B8’s law/docket split. Resolve a bundle of effective instruments at valid time using only versions visible at the principal’s evidence cut. Attach present-day verification as a distinct current-use receipt. A new court or agency action can invalidate use of a live bundle without rewriting what a past decision-maker saw. Pin applicability and missing premises rather than forcing a yes/no answer out of `operative`.

```diff
@@ -8449,2 +8449,2 @@
-5. **In the gym, regimes are the rules of the game.** An action such as "petition for switching" exists only if an `InForce` regime grants it. Planning uses regime-path scenario branches with elicited, docket-informed weights of color `Estimated` (B5 §9.9).
-6. **Freshness is enforced.** Every row has a source URL, retrieval date and digest, and must have been verified within 90 days before any card cites it (PO-REG-1; G-REG-1). Rows with open dockets are also re-verified after each docket event (§26.3).
+5. **DESIGN · In the gym, regimes are the rules of the game.** An action needs the applicable bundle of operative instruments and findings, which can include an interim order within its effectivity. Hypothetical actions live in explicitly simulated regime branches with estimated weights.
+6. **DESIGN · Freshness.** Current-use citations require the existing 90-day verification window and a reviewed disposition of material docket events. Historical reconstruction uses archived versions visible to its principal at the decision anchor and carries archive completeness and uncertainty.
@@ -8491,3 +8491,7 @@
-pub struct RegimeVersion { pub law: LawVersionId, pub actions: Vec<DocketActionId>, pub as_known_at: RecordTime } // what a card cites
-/// Operative status depends on LawStatus only. A DocketAction can create a scenario branch; it never changes `operative`.
-pub fn operative(law: &LawVersion, at: CivilDate) -> bool;
+pub struct RegimeVersion { pub instruments: Vec<LawVersionId>, pub actions: Vec<DocketActionId>,
+    pub cut: EvidenceCutId, pub scope: ApplicabilityScope, pub basis: RegimeBasis }
+pub enum RegimeBasis { Recorded, Hypothetical { branch: RegimePathId } }
+pub enum Applicability { Applies { proof: PredicateReceiptRef }, OutsideScope, Unresolved { missing: Vec<PremiseRef> } }
+/// Temporal operation is determined by the resolved LawVersion and its valid time.
+/// Orders, stays or vacaturs change operation through a sourced successor LawVersion.
+pub fn operative(law: &LawVersion, at: CivilDate) -> bool;
@@ -8499,2 +8503,3 @@
-- `verified_on` must be within 90 days of any citing card (PO-REG-1, was B5 PO-REG-1; G-REG-1).
-- Rows whose dockets are `Open` or `UnderReview` are also re-verified after every recorded docket event, because a 90-day window is too slow near a decision (A-REG-1).
+- **DESIGN** · Retain effective interval, known/delivered cut, and verification history. A current-use citation requires verification within 90 days plus a resolved docket cursor. A historic card binds the archived cut and discloses unresolved intervals.
+- **DESIGN** · A material docket event suspends dependent current-use predicates until the reviewed effect is recorded. Preserve the historical row and action record. Require explicit coverage for operative interim orders, territorial and party scope, amendments, stays and expiry.
+- **DESIGN** · Freeze one bundle per action and use the same receipt through Tariff, Train Order and the release check. A conflict, out-of-scope approval or missing dispositive instrument returns a typed unresolved result.
@@ -8698,1 +8703,1 @@
-| PO-REG-2 (new, C-B5-04) | `operative` depends only on `LawStatus`; fixtures pass for an operative rule with proposed repeal, a vacated rule with remand pending, and §11102(c)'s two branches | Fixture suite |
+| PO-REG-2 (new, C-B5-04) | The resolved law status and valid interval decide operation. Preserve operative plus proposed repeal, vacated plus remand pending, and §11102(c)'s two branches | Add overlapping interim and final rate orders, a stayed order, a later correction visible only at a later cut, and a site-specific approval offered for the wrong movement |
```

Apply the same semantics to G-REG-1/2 and PO-REG-1 in §26.14. §24.8 should use Gauge’s principal visibility, not merely the date a document appears in a public archive. §29 still owns the release check and authority receipt.

## 10. Require an independent capacity outcome and validate year-type compression

ID-48 assigned R006 to AFE. The draft measures portfolio regret on exact synthetic cases and proposes an EIS count hindcast, but counts at one observed traffic level do not measure the throughput, queue, or service attainable near a constraint. The year-type test also compares value “within 2 SE.” That criterion is easier to pass when the estimator is noisy, and fleet, crew, work backlog, and asset state can carry value across year boundaries.

Put a capacity-outcome admission record next to the existing value gate. Predeclare one consequence tied to the choice, such as completed trains within a service window, and its eligible population, independent observation, loss tolerance, and decision margin. Use public observations at their native support and keep causal intervention claims conditional on an identifying design. For year-type compression, start with a checkpoint input keyed by material carry-over state. Admit cached or compressed transitions only on paired full-path equivalence and decision agreement. The 101 core-day figure is the illustrative B5 cluster campaign, including 56 portfolios and 13 replications. It is not a per-portfolio cost. [Audited MOR finding R006](/Users/jemanuel/projects/franken_railroads/MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md:323) · [B5 workload arithmetic](/Users/jemanuel/projects/franken_railroads/planning/brenner/B5_commercial_capital_finance.md:310)

```diff
@@ -8223,0 +8224,2 @@
+
+**DESIGN · Predeclared capacity outcome (R006; ID-48).** Before opening labels for a real-corridor ranking, register the binding capacity consequence, support, time window, eligibility, independent reference, loss tolerance and material decision margin. Example targets include completed movements at a declared service standard or held-train hours over a dated window. A dated EIS count validates that count; any capacity-effect claim needs its own outcome support. Keep internal screens and their evidence-gap worklists when outcome admission is unresolved.
@@ -8240,1 +8242,1 @@
-**Per-portfolio cost (A-CAP-1, was B5 A-003).** One corridor cluster is about 2.9×10⁶ events per simulated year, about 3 s per simulated year on the pure kernel. Year-type decomposition simulates 15 year-types (5 demand levels × 3 disruption regimes) once each, with 13 CRN replications: 15 × 13 × 3 s = **585 core-s per portfolio**. The naive 20-year × 200-scenario design is about 101 core-days per cluster and is infeasible (B5 A-003).
+**HYPOTHESIS · Per-portfolio cost (A-CAP-1, B5 A-003, MF-4).** At the illustrative 3 core-s per simulated year, 15 year-types × 13 replicates cost 585 core-s per portfolio if boundary reuse qualifies. B5's roughly 101 core-days is 56 portfolios × 13 replicates × 200 scenarios × 20 years × 3 core-s. Measure cost including rollover, policy calls and receipts on a scheduled allocation. Record core-seconds per portfolio and actual wall time separately.
@@ -8248,1 +8250,1 @@
-| **Total (illustrative)** | **≈ 84–94** | **≈ 13.7–15.3** | Budget wall-clock 4–8× slower at the observed machine load (B5 A-003 caveat) |
+| **Total (illustrative HYPOTHESIS)** | **≈ 84–94** | **≈ 13.7–15.3** | Measure wall time and queue wait on the scheduled allocation (MF-4, ID-44) |
@@ -8341,1 +8343,1 @@
-| Year-type validity (was B5 OPEN-6) | A-CAP-1 decomposition | Year-type values within 2 SE of full 20-year runs on two clusters | Plant a fleet carry-over effect that crosses year boundaries | M2 |
+| Year-type validity (was B5 OPEN-6) | A-CAP-1 compression conditional on end-state carry-over | On paired full-path checks, the error interval lies inside a predeclared cash and physical-outcome equivalence margin; feasibility and ranking agree on decision-critical alternatives | Plant a fleet shortage and deferred renewal crossing a year boundary. A cache keyed only by year type must fail | M2 |
@@ -8415,0 +8418,2 @@
+| GATE-CAP-4 (proposed, R006) | Before an external real-corridor ranking, link the §21 flow support receipt, pass the independently scored predeclared capacity outcome, and preserve feasible ordering over the admissible flow, infrastructure and demand worlds. Otherwise retain an internal screen and report the separating evidence | Per ranking |
@@ -8429,1 +8434,1 @@
-| OPEN-CAP-2 (was B5 OPEN-6) | Year-type decomposition validity (A-CAP-1) | AFE | T-005 on two clusters with full 20-year runs | Decomposition with 2 SE check |
+| OPEN-CAP-2 (was B5 OPEN-6) | Year-type compression validity (A-CAP-1) | AFE | Paired full paths with registered boundary state and the §25.12 tolerances | Full paths on material cases; compressed values enter labeled screens until qualified |
```

`GATE-CAP-4` is a proposed new ID. Register it in §40 and link WP-57 and R006 to it. Synthetic M2 cards and model-conditional public case studies can proceed under their existing labels. The gate is for presenting a ranking as a real-corridor result.

## 11. Model Canadian grain payouts and interswitching as distinct proceedings

The grain entitlement is an outcome-dependent amount, and the statute specifies what happens if a prescribed carrier exceeds it. A hard constraint can therefore discard a feasible strategy or misvalue a change in tonnes and haul length that changes the entitlement. The regulation supplies the missing penalty rule. It is 5% of the excess when the excess is at most 1% of entitlement and 15% of the excess above that threshold condition. The rate is applied to the whole excess, which creates a discontinuity at the tier boundary. For CPKC’s published 2024–25 excess of C$2,660,250, the 5% tier implies C$133,012.50 penalty and C$2,793,262.50 total. This is a cash consequence, with any board-imposed revenue cap modeled as its own policy. [Canada Transportation Act, s. 150](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-150.html) · [Payout regulation](https://laws-lois.justice.gc.ca/eng/regulations/SOR-2001-207/FullText.html) · [CTA determination series](https://otc-cta.gc.ca/eng/agency-determinations-related-maximum-revenue-entitlement) · [CTA published results](https://otc-cta.gc.ca/eng/statistics-maximum-revenue-entitlement-western-grain)

Interswitching also needs an eligibility decision that is separate from rate lookup. Section 127(4) provides a case-specific deemed-distance branch. Long-haul interswitching has its own exclusions and order, so knowing its first-30-km rate component does not establish eligibility. Use the pinned interim tables as a historical known answer and verify the operative order for each service date. [Canada Transportation Act, s. 127](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-127.html) · [s. 129](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-129.html) · [s. 135](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-135.html) · [CTA interswitching](https://otc-cta.gc.ca/eng/interswitching)

```diff
@@ -7249,1 +7249,1 @@
-- **Canadian grain MRE.** The maximum revenue entitlement is a portfolio constraint with a shadow price in pricing, not only an after-the-fact accrual: both carriers landed within 0.6% of their 2024–25 entitlement (AN-004, interpretation HYPOTHESIS; DR:270). The engine lives in §26; pricing reads its determination and its dual.
+- **Canadian grain MRE.** Price the scenario-dependent revenue, entitlement and payout jointly by prescribed carrier and crop year (§26.6). A voluntary board limit can be a portfolio constraint with a scoped dual. At a tier boundary use finite differences or paired pricing comparisons that reflect the actual payout.
@@ -7680,1 +7680,1 @@
-| 14 | Canada MRE | C (CA) | MRE engine (§26) and its pricing dual | Revenue-contra Adjusting with Workpaper; `EFFECTIVE BETWEEN` crop year | FD-FA-RAIL-12 |
+| 14 | Canada MRE | C (CA) | §26 entitlement, excess, penalty and payment schedule, with forecast-to-determination true-up | Named reviewed accounting policy and Workpaper for recognition; separate actual payout event | FD-FA-RAIL-12 |
@@ -8536,1 +8536,1 @@
-- **Canada.** Regulated interswitching applies where the origin or destination is "within a radius of 30 km of an interchange" (s.127(2)). The per-car rate is set "no later than December 1 of every year" and may not fall below variable cost (s.127.1). For long-haul interswitching, "for the first 30 km, the rate is to be the interswitching rate" (s.135(1)(a)) (all EV-020). Whether a redetermination can change 2026 rates retroactively is OPEN-REG-3 (was B5 OPEN-11).
+- **FACT / DESIGN · Canada.** Under s.127, evaluate the continuous movement, actual interchange, geometric radius and any case-specific s.127(4) deeming order. Keep radius eligibility separate from authorized rate-table distance, zone and shipment inputs. Long-haul interswitching uses the separate s.129 eligibility and exclusions and the dated order; apply the s.135 first-30-km rate component only after those checks. The annual rate-setting and variable-cost provisions are under s.127.1. Keep historical and redetermined amounts distinct until the order resolves their effectivity (OPEN-REG-3).
@@ -8572,3 +8572,3 @@
-  - The engine reproduces CTA's published 2024–25 determinations from their inputs (PO-REG-4, was B5 PO-MONEY-5; GB-REG-1). The penalty size is unverified (R3 §3.8) and stays a parameter (OPEN-REG-2).
-  - Tariff prices against the MRE as a portfolio constraint with a shadow price (§22.8); Paymaster accrues the excess (pack part 14, §23.8). Whether MRE outcomes cluster across years is OPEN-REG-2 (was B5 OPEN-4).
-- **Interswitching rates.** The engine reproduces the 2026 interim tables (PO-REG-5, was B5 PO-MONEY-6).
+  - **FACT** · SOR/2001-207 ss.2–4 set the penalty at 5% of excess up to and including 1% of entitlement, and 15% of excess when that threshold is exceeded. Following the Agency decision or order, the excess and applicable penalty are payable to the Western Grains Research Foundation within 30 days after receipt.
+  - **DESIGN** · Reproduce the CTA 2024–25 eligible revenue, entitlement and payout; recompute entitlement with scenario volume and distance, and send separate forecast liability, determination and cash timing to Paymaster (§23.8). Test at entitlement, exactly 1% excess, and just above 1%. Keep the multi-year clustering hypothesis OPEN-REG-2.
+- **DESIGN · Interswitching rates.** Reproduce the pinned R-2025-197 interim tables and test s.127(4) deeming, a s.129 exclusion, and a change of operative order before rate execution (PO-REG-5).
@@ -8673,3 +8673,3 @@
-- **FACT (DR:270).** Crop year 2024–25: CN's MRE was C$1.4605bn against C$1.4546bn of actual revenue; CPKC's MRE was C$1.0643bn against C$1.0669bn actual.
-- **Arithmetic.** CN was C$5.9M under its entitlement. CPKC was C$2.6M over, so s.150(2) applies: it pays out the excess plus any regulated penalty (penalty size unverified, OPEN-REG-2).
-- **Why it matters for pricing.** Both carriers ended within 0.6% of the cap (CN 0.40% under, CPKC 0.24% over). A pricing agent on a Canadian synthetic carrier must therefore treat the MRE as a constraint with a shadow price (§22.8): above the cap, an extra dollar of regulated grain revenue is paid back with a penalty.
+- **FACT · CTA R-2025-214 and published series.** Crop year 2024–25: CN was under its entitlement and CPKC reported C$1,066,938,687 against C$1,064,278,437.
+- **Arithmetic.** CPKC excess C$2,660,250 attracts the 5% tier, giving C$133,012.50 penalty and C$2,793,262.50 total payout.
+- **DESIGN · Pricing fixture.** Change eligible revenue alone, then change eligible tonnes and haul distance with revenue. The second case recalculates entitlement. Compare both sides of the statutory penalty tier with the board's optional hard-limit policy.
@@ -8721,1 +8721,1 @@
-| OPEN-REG-2 (was B5 OPEN-4) | MRE penalty size and clustering across years | Rule Book | Collect five or more CTA determinations and the regulation text | Penalty as a parameter |
+| OPEN-REG-2 (was B5 OPEN-4) | Clustering of MRE outcomes across years and the decision value of a tighter policy limit | Rule Book | Check comparable CTA determinations and evaluate attainable scenarios under the verified payout rule | Use the regulation for payout and mark any clustering hypothesis as unqualified |
```

Include the eligibility and payout boundaries in PO-REG-4/5 and GATE-REG-2. Those tests should exercise the affected pricing and posting consumers as well as the rule arithmetic.

## 12. Make Mexican access and tariffs executable at instrument scope

The current text has three access bases but gives each almost the same effective representation. Articles 35, 36, and 36 Bis distinguish interconnection arrangements, the basis for mandatory trackage rights, and the proceeding following a competition finding. The latter must lead to a scoped order before Roadbed can expose a usable right. Article 36 also specifies the right’s route, products, length and endpoints. A national competition headline is insufficient for admitting a specific shipment or route.

Article 46 supplies a concrete starting point for Tariff’s Mexico module. Register and date applicable maximum freight tariffs and separate charges. Preserve the statutory treatment of mutually agreed tariffs and the Agency’s ability to request them. This is a useful M2 public instrument/evidence product even while specific rates, concession duty and PTU inputs are missing and FA cannot yet certify MXN. [Cámara de Diputados, LRSF arts. 35, 36, 36 Bis, 46 and 47](https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf)

```diff
@@ -8537,1 +8537,1 @@
-- **Mexico.** The network is public property operated through concessions and assignments. Concessionaires and assignees must permit trackage rights contained in their titles or mutually agreed, and the agency may impose rights after a competition determination (E071; DR:54). Concessions and assignments are Rights objects in Roadbed (E070). The February 2026 preliminary action is a `PreliminaryAction` docket record and can only open a branch (DR:274).
+- **FACT / DESIGN · Mexico.** Under LRSF arts. 35, 36 and 36 Bis, distinguish the applicable interconnection arrangement, a trackage right in a concession or assignment, one established by agreement, and one established by Agency action following the competent competition authority's route-specific determination. A preliminary case enters a hypothetical branch. A loadable Roadbed right carries the operative title, agreement or order, grantee and host, track, products, endpoints, length, effectivity and applicable scope restrictions. Verify title amendments and the statutory length constraint before admitting a new right.
@@ -8546,1 +8546,3 @@
-pub enum TrackageBasis { InTitle, Agreed, ImposedAfterCompetitionDetermination }   // MX (E071)
+pub enum TrackageBasis { InTitle(InstrumentRef), Agreed(AgreementRef),
+    ImposedAfterCompetitionDetermination { finding: DeterminationRef, order: OrderRef } }
+// The Mexico access resolver joins the selected basis to a dated scope and returns a §12 Rights reference.
@@ -8576,1 +8578,1 @@
-- **Mexico.** Concession duty, PTU profit sharing and ATTRAPI tariff registration are OPEN-REG-6 (was B5 OPEN-5), including whether COFECE's successor acts on trackage rights. Passenger use of freight concession corridors is a regime path: ATTRAPI's 2026–2030 program calls for more than 3,000 km of passenger lines, and federal policy contemplates passenger operations on freight concession corridors (DR:214).
+- **FACT / DESIGN · Mexico.** Under LRSF art. 46 register the operative maximum freight tariff and the applicable published catalog, rules and charges for diverse services. Treat mutually agreed tariffs under their own statutory exception and preserve their availability to the Agency on request. Bind parties, service, scope, currency, authority and effective dates. Persist a typed gap when the applicable filing, private agreement or transitional instrument is missing. Concession duty, PTU and implementation evidence remain OPEN-REG-6. Passenger use of freight concession corridors stays a regime-path scenario (DR:214).
@@ -8725,1 +8727,1 @@
-| OPEN-REG-6 (was B5 OPEN-5) | Mexican concession duty, PTU, ATTRAPI tariff registration, and whether COFECE's successor acts on trackage rights | Rule Book | One pass over ATTRAPI and DOF sources (Spanish) | Parameters unset; Mexico decision economics only |
+| OPEN-REG-6 (was B5 OPEN-5) | Mexican concession duty, PTU, operative tariffs and catalogs, and competent authority and final access orders for specific cases | Rule Book with Roadbed and Tariff | Register primary Spanish instruments and test a title right, a product outside its scope, a competition finding awaiting an order, and an effective tariff supersession | Dated public instrument evidence and bounded decision economics; MXN certification follows GATE-FA-3 |
```

Extend §22.10’s product manifest with Mexican instrument coverage and visible gaps. In the synthetic fixture, an order admitting one commodity on one named relation must leave a second commodity or relation unresolved or outside scope. Preserve the exclusion of confidential inputs and any rights requiring evidence beyond the public documents.

## 13. Score the coverage an agent will get and enforce prospective eligibility

An estimator can win every common-case comparison by abstaining on the hardest eligible corridor groups. Reporting the abstention rate helps, but the plan leaves that rate out of admission. Also, a globally good crosswalk can hide an individual terminal’s definition change. A yard may then appear to have a successful prospective forecast only because it inherits the predecessor’s history and favorable comparisons.

Keep the registered common-case comparison and B8’s lowest-baseline rule. Add a coverage floor and a service-level comparison that charges the actual fallback or declared abstention loss on every enrolled case. Freeze the parent fit cut for each principal and each baseline. Apply §10’s before-period-start rule to forecasts and validate continuity per series. Keep 26 weeks as a descriptive exposure target. Confirmatory status needs the registered dependence-adjusted precision and §10.4 assumptions. [STB rail service data](https://www.stb.gov/reports-data/rail-service-data/) · [STB EP 724 portal](https://opendata.stb.gov/explore/assets/ep724-public-data/api/)

```diff
@@ -6508,0 +6509,2 @@
+// The registered score rule binds the principal visibility cut, eligible denominator,
+// group-level coverage floors, and fallback or abstention loss on the enrolled cases.
@@ -6557,3 +6559,3 @@
-1. **DESIGN** · Freeze the evidence and segmentation versions at the first-known cut. Resolve candidates against Roadbed
-   flow-change nodes including junctions, terminal limits, industry connections and border interfaces.
-   Keep unmatched and multiply matched records with their dispositions. Hard joins need measured precision and defined support.
+1. **DESIGN** · Freeze evidence, segmentation and the §6/§11 visibility cut for the decision principal and baselines. Resolve candidates against Roadbed flow-change nodes including junctions, terminal limits, industry connections and border interfaces.
+   Keep unmatched and multiply matched records with their dispositions. Hard joins need measured precision and defined support.
+   A cell published before an anchor but delivered to the principal after it is ineligible for that principal's fit and replay.
@@ -6756,2 +6758,3 @@
 **DESIGN** · Compare against the **lowest** baseline error on common cases. Report individual baseline scores, the intersecting
-sample, candidate coverage of the full eligible sample, and uncertainty at the grouped unit. For the B4 relative-improvement
+sample, candidate coverage of the full eligible sample, and uncertainty at the grouped unit. Also score the candidate plus its frozen fallback on the full enrolled support versus the comparable baseline service. Predeclare coverage floors by material regime and the fallback or abstention loss. A refusal can be correct while its service remains underqualified.
+For the B4 relative-improvement
@@ -6763,2 +6766,2 @@
-**DESIGN** · Prospective registration freezes the prediction, baseline, input cut and case identifiers before publication
-(§10 Gauge). Score first eligible releases, track later revisions in a separate versioned score column, and keep missing or
+**DESIGN** · Prospective registration freezes the prediction, baseline, input cut and case identifiers before the target period begins (§10.2). Later registrations use the separately declared nowcast scope.
+Score first eligible releases, track later revisions in a separate versioned score column, and keep missing or
@@ -6784,2 +6787,2 @@
-   Report denominators and coverage gaps for each mirror and metric. Injected cell, identity and unit changes must be caught.
-   If a series remains unmapped, keep history replay pinned and start new prospective registrations on proven successor keys.
+   Report denominators and coverage gaps per mirror, metric and series. Aggregate equality is the migration audit. Series continuity additionally needs its own identity, lag, comparability and definition receipt. Catch injected cell, identity, unit and carrier-method changes.
+   Keep unmapped history pinned and register successor series under new keys until continuity is independently supported.
@@ -6932,3 +6935,3 @@
-| GATE-YC-HOLD-01 (was B4 GATE-B4-HOLD-01, amended) | Reconciliation | **TARGET** · Held-out R-SC Form 54 sampled-support MALE ≤0.35, nominal 80% coverage 72–88%, class accuracy ≥0.65, and ≥15% relative improvement on the lowest common-case baseline MALE. Report ordinal agreement and group uncertainty. Require an independent transfer audit before extending. | M2 |
-| GATE-YC-HOLD-02 (was B4 GATE-B4-HOLD-02, amended) | Reconciliation | **TARGET** · Independent EIS base-year counts, ≥30 matched segments with corridor denominators. Trains/day MALE ≤0.40 and nominal 80% coverage 70–90%. Show improvement over the proportional baseline and compare all eligible baselines under the common-case rule. | M2 |
-| GATE-YC-PROSP-01 (was B4 GATE-B4-PROSP-01) | Prospective reconciliation | **TARGET** · ≥26 weeks of registered named-yard EP 724 dwell forecasts, CRPS skill ≥0.10 against seasonal-naive, nominal 80% coverage 72–88%. Scope receipts by series, dates and effective coverage. | M2 |
+| GATE-YC-HOLD-01 (was B4 GATE-B4-HOLD-01, amended) | Holdout validation | **TARGET** · Held-out R-SC Form 54 sampled-support MALE ≤0.35, nominal 80% coverage 72–88%, class accuracy ≥0.65, and ≥15% improvement on the lowest common-case baseline MALE. Require registered group coverage and fallback-loss criteria, group uncertainty, ordinal agreement and an independent transfer audit before extending. | M2 |
+| GATE-YC-HOLD-02 (was B4 GATE-B4-HOLD-02, amended) | Holdout validation | **TARGET** · Independent EIS base-year counts, ≥30 matched segments, and adequate predeclared corridor-group coverage. Trains/day MALE ≤0.40 and nominal 80% coverage 70–90%. Compare all eligible baselines, including the proportional baseline where MF-6 admits it, and enforce the fallback-loss criterion. | M2 |
+| GATE-YC-PROSP-01 (was B4 GATE-B4-PROSP-01) | Prospective scoring | **TARGET** · ≥26 registered named-yard EP 724 weeks, CRPS skill ≥0.10 against seasonal-naive, and nominal 80% coverage 72–88%. Report persistence as the secondary baseline. Confirmatory status requires the predeclared dependence-adjusted precision and GATE-EPI-6 eligibility; otherwise issue descriptive scores with the precision shortfall. | M2 |
```

Extend PO-YC-5/6 with three planted passes that should fail. One reveals a label to the principal only after the anchor, one drops the worst corridor while improving the common-case score, and one replicates a carrier-week across many yards. Align §§10, 17, 40 and BD-0190 with the same receipt and thresholds.

## 14. Resolve charge authority before computing an invoice

An itemized subtotal is reproducible even when the wrong tariff version, contracting party, date or index was selected. Demurrage is the strongest early test. Part 1333 distinguishes serving-carrier agreements, tariff-based liability with actual notice before placement, qualifying Class I intermediary arrangements, and Class I invoice information and machine-readable access. A recorded constructive placement alone supports neither the correct payer nor a valid billed day. This feature improves the synthetic billing desk and makes the M2 public product able to identify exactly which terms or evidence a user must supply. [49 CFR Part 1333, §§1333.2–1333.5](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-X/subchapter-D/part-1333)

```diff
@@ -7218,1 +7218,1 @@
-DESIGN, B5 §9.2 and §9.4, re-homed into `frr-econ`. Every engine is a pure function of (pricing instrument, index series, shipment or car events, regime determinations) and returns an itemized charge in which every rule application is cited.
+**DESIGN** · Resolve authority per charge before computing it. Pin the applicable carrier, leg, party, event date, governing instrument version and precedence evidence, eligibility, effective notice, index vintage, units and rounding law. The pure engine consumes that receipt and outputs exact itemized charges or a typed missing-premise result. Surface competing instruments and the evidence needed to resolve them. Keep a published-tariff comparison available on its declared terms when the customer's actual payable amount requires private evidence.
@@ -7241,2 +7241,3 @@
-pub struct ItemizedCharge { pub lines: Vec<ChargeLine { rule: RuleCite, basis_qty: Qty, amount: Money }>,
-                            pub total: Money /* == Σ lines exactly */, pub regulated: bool }
+pub struct ItemizedCharge { pub lines: Vec<ChargeLine>, pub total: Money /* == Σ lines exactly */ }
+pub struct ChargeLine { pub authority: ChargeAuthorityReceiptRef, pub rule: RuleCite,
+    pub event_basis: Vec<TypedEventRef>, pub basis_qty: Qty, pub amount: Money }
@@ -7248,1 +7249,1 @@
-- **Demurrage engine.** Inputs are tariff rules plus car placement events (kernel events in the gym; design-partner data only in reality, since E093 excludes portal scraping). Output is an invoice in which every constructive-placement day is justified by an event and a rule (PO-ECON-11). The billing-rule regime is 49 CFR Part 1333, OPEN until read (OPEN-REG-4, was B5 OPEN-2).
+- **FACT / DESIGN · U.S. demurrage.** Resolve the applicable agreement or serving-carrier tariff under Part 1333. For tariff liability use evidence of actual written or electronic notice before placement. Model the qualifying Class I intermediary joint-notice and termination branches and their billed-party effect. Keep actual placement, constructive placement, notification, release, free time, credits and dispute events distinct. For applicable Class I invoices validate §§1333.4–.5 information and machine-readable access. Use generated gym events or authorized partner records under OD-11 and E093.
@@ -7411,1 +7412,1 @@
-| PO-ECON-11 (new) | Every billed demurrage day is justified by a placement event and a rule; invoice total = Σ justified lines exactly | Property test on synthetic invoices |
+| PO-ECON-11 (new) | Every billed day has the governing rule, payer, applicable notices, event interval, calendar and exact charge derivation | Known answers and mutations: late notice, constructive placement without evidenced notification where required, changed payer, disputed event correction, overlapping tariff versions, and stale index vintage |
@@ -8515,1 +8516,1 @@
-| 49 CFR Part 1333 (demurrage) | Not seeded until read | — | OPEN-REG-4 (was B5 OPEN-2) |
+| 49 CFR Part 1333 (demurrage) | Seed §§1333.2–.5 from the dated eCFR text | — | OPEN-REG-4 for scope and carrier-specific fixtures |
@@ -8723,1 +8724,1 @@
-| OPEN-REG-4 (was B5 OPEN-2) | 49 CFR Part 1333 demurrage billing rules | Rule Book | Fetch Part 1333 through LII (B5 notes eCFR blocks automated clients) | Not seeded |
+| OPEN-REG-4 (was B5 OPEN-2) | Part 1333 applicability fixtures and carrier-specific calendar, notice, credits and dispute terms | Rule Book and Tariff | Register the dated eCFR text and effective governing instrument; run PO-ECON-11 | Synthetic closed loop and scoped public workpapers; unresolved payer or charge premises remain visible |
```

Extend GATE-ECON-5’s known-answer set to cover ambiguity and correct refusals as well as successful computations. Repeatedly reproducing one tariff’s examples gives weak evidence for cross-carrier comparisons.

## 15. Qualify demand-sensitive decisions over joint response and equilibrium sets

Testing both ends of each elasticity range can miss an interior reversal. For a simple adversarial fixture, let the value difference be an illustrative `1 − 8(x − 0.5)²` or its negative over `x ∈ [0,1]`. Its sign at both endpoints is opposite the sign in the middle. Capacity thresholds, switching and stockout behavior can create analogous regimes. Also, one successful damped iteration from one starting point does not distinguish a unique equilibrium from selection of one of several. Dropping unresolved demand terms from a point ranking in §24.6 can then make a choice appear robust precisely when the unresolved terms would reverse it.

Search the admissible joint response set, use monotonicity or feasible bounds where established, and report a decision envelope when computation is insufficient. Keep endpoints as useful explanatory views and show an actionable witness that would flip the decision. This extends C-B5-02 and connects it to §21’s feasible-perturbation work.

```diff
@@ -7164,1 +7164,1 @@
-- **DESIGN consequence.** Policy elasticities (price, reliability, frequency) are `SensitivityRange`s until an independent anchor narrows them (GATE-ECON-7). Every card that uses demand response reports its result at both ends of every range and flags any ranking reversal (PO-ECON-9). A point elasticity without an anchor is refused (G-ECON-7).
+- **DESIGN consequence.** Keep unanchored price, reliability and frequency coefficients in an admissible joint set with constraints and provenance. Show endpoint diagnostics and search for reversals over jointly feasible values, including interior regimes and admissible equilibria. Whole-set ranking needs certified or conservative bounds. A budget-limited search produces a partial witness or unresolved interval (GATE-ECON-7, PO-ECON-9).
@@ -7172,1 +7172,1 @@
-- **Equilibrium.** Capital and service-plan cards iterate service → TLC → traffic → service with damping and report `EquilibriumStatus { Converged{iters}, Oscillating, MultipleFixedPoints }` (A-ECON-4). Non-convergence is shown on the card, never hidden.
+- **DESIGN · Equilibrium.** Iterate service → TLC → traffic → service from registered low/high and decision-relevant initial conditions. Record residual tolerance, resulting fixed points, iterates capped or oscillating, and scope of any uniqueness proof. Use reachable trajectories where the commercial contract specifies adjustment dynamics. Report alternative values across supported equilibria or an unresolved range when the search cannot bound them.
@@ -7189,1 +7189,1 @@
-pub enum EquilibriumStatus { Converged { iters: u16 }, Oscillating { amplitude: Money }, MultipleFixedPoints { n: u8 } }
+pub enum EquilibriumStatus { ConvergedFromTestedStarts { residual: ResidualBound }, MultipleFixedPoints { witness: EvidenceRef }, Oscillating { witness: EvidenceRef }, Unresolved }
@@ -7409,1 +7409,1 @@
-| PO-ECON-9 (new, C-B5-02) | A card using demand response reports both ends of every range and flags rank reversals | GB-ECON-4 fixture must flag |
+| PO-ECON-9 (new, C-B5-02) | A card shows endpoint diagnostics and reports a robust choice only on a bounded joint response and equilibrium set | GB-ECON-4, equal-sign endpoints with an interior reversal, and two admissible fixed points with opposite rankings |
@@ -8010,2 +8010,2 @@
-- **Model-conditional rankings.** Every ranking is re-run across the demand model's card variants. A ranking that flips is `model-conditional` and cannot be promoted (B3:596).
-- **Equilibrium.** If `EquilibriumStatus` is not converged (A-ECON-4), demand-induced value is shown as a range and excluded from the point ranking.
+- **Model-conditional rankings.** Re-evaluate rankings and binding requirements over the joint response and equilibrium set from §22.7. A reversing witness yields `model-conditional` and a separating measurement or observable flip condition.
+- **Equilibrium.** Carry unresolved demand-induced value into the decision interval. A point ranking survives only if its ordering and requirements hold over that interval. Otherwise return the certified partial order, an attainable study, or unresolved status.
```

Change the §24.3 `equilibrium` field comment and A-ECON-4’s experiment to reflect the search and residual contract. Report resolution rate at matched budget alongside success on the exact fixtures.

## 16. Separate interchange custody, billing, incurred amounts, and payment

A car can have one custodian while its equipment compensation follows an agreement with separate time, mileage, and exception terms. The shipment can also have one physical journey and multiple revenue bills, or one through bill divided among carriers. Using a neighbor’s receipt as the direct conservation target for current-period car-hire accrual conflates two clocks. Open items, dispute or offset, and FX can break that equality without breaking the economics.

CN’s public Rule 11 materials verify separate invoice segments and published gateway pricing in a carrier implementation. Railinc’s public ISS manual documents linked notification and revenue waybills, and its public mileage-allowance material distinguishes privately owned cars. Those sources are enough to design an interoperable synthetic task. Applicability, detailed terms, and rates should be instrument inputs. [CN Rule 11 shipping instructions](https://www.cn.ca/en/ebusiness/content/help-files/ebusiness-helpfiles-shipping-instructions/patterns-blocks/rule-11) · [CN gateway pricing](https://ecprod.cn.ca/velocity/newhelp/POWCarloadFrontendPublic/english/GetCarloadPrice_PublishedRule11Price.shtml) · [Railinc ISS manual](https://public.railinc.com/sites/default/files/documents/ISS_FrontMatter_UserManual.pdf) · [Railinc car hire](https://public.railinc.com/products-services/car-hire) · [Railinc private-car mileage tariff](https://public.railinc.com/resources/national-tariffs/ric-6007-o)

```diff
@@ -7266,1 +7266,1 @@
-    CarHire { owner: PartyId, hours: u64, miles_mm: i128, rate: CarHireRateRef },   // per diem: time plus mileage
+    CarHire { owner: PartyId, liable_party: PartyId, custody: CustodyIntervalRef, terms: EquipmentCompensationRef },
@@ -7275,1 +7275,1 @@
-pub enum SettlementPath { SeparatelyQuoted /* each carrier bills its own segment: "Rule 11", HYPOTHESIS */,
+pub enum SettlementPath { SeparatelyQuoted { segments: Vec<BillingSegmentRef> }, // linked to one physical shipment
@@ -7281,1 +7281,1 @@
-| Car hire and per diem | The carrier in possession pays the car owner for time and mileage on a foreign car; private-car mileage allowances; empty-return rules decide who captures equipment economics (DR:104) | The economics are FACT at the level of DR:104. The rate structure (hourly plus mileage components) and its industry rules are HYPOTHESIS [DK], so gym rates are sealed synthetic draws (OPEN-ECON-4) |
+| Car hire and per diem | Resolve the liable party, equipment ownership and applicable agreement or tariff. Support time and mileage components, private-car allowance, a documented exception, and an unpaid/disputed amount | Public Railinc materials distinguish car-hire and private-car mileage programs. Detailed applicability and rates remain instrument-specific; gym rates are sealed synthetic draws (OPEN-ECON-4) |
@@ -7285,1 +7285,1 @@
-| Rule 11 and junction settlements | `SettlementPath::SeparatelyQuoted`: each carrier quotes and bills its own segment to a junction | **HYPOTHESIS**: B5 and R3 carry it as [DK/U]; no source in the inputs defines it (OPEN-ECON-3) |
+| Rule 11 and junction settlements | `SettlementPath::SeparatelyQuoted` carries distinct carrier billing segments, their payer and rate basis, and a common shipment reference. A movement can have a separate segment bill even when no joint through rate is available | **FACT** for documented CN gateway pricing and invoice segments; Railinc ISS documents linked notification and revenue waybills. Full commercial eligibility and operational terms stay OPEN-ECON-3 |
@@ -7290,1 +7290,2 @@
-- **No double counting.** A shipment is one economic movement; carrier legs reference it and never copy it, so counting each carrier's handled traffic as a shipment is impossible by construction (PO-ECON-1; DR:102).
+- **DESIGN · Identity and counting.** Retain one parent shipment across carrier legs, a unique charge identity per eligible billing segment, and separate custody, accrued charge, clearing and payment records. Network shipment totals count parents; each carrier's handled volume counts its own legs at its declared scope.
+- **DESIGN · Close the handoff.** Agree both sides' interval boundaries and event IDs before changing custody; record failed or duplicate handoffs with their original references. Emit accepted economic legs into §23. Verify clearing and later corrections against the original billing records and settlement manifest.
@@ -7412,1 +7413,1 @@
-| PO-ECON-12 (new, I-10) | Each foreign car-hour is attributed to exactly one carrier in possession; Σ car-hire accruals = Σ owner receipts | Conservation test across a two-carrier world |
+| PO-ECON-12 (new, I-10) | Custody intervals do not overlap and gaps are explicit. Contractually eligible charges match reciprocal accruals at the same transaction basis; opening balances, offsets, cash and adjustments roll to closing balances | Two carriers, a duplicated handoff, a border delay, a disputed interval, netting across month-end, and a cross-currency payment with explicit FX |
@@ -7439,1 +7440,1 @@
-| OPEN-ECON-3 (new) | The definition and current practice of "Rule 11" and junction settlements | Tariff | A primary source (industry rule text or an STB decision) read and registered | `SeparatelyQuoted` stays HYPOTHESIS |
+| OPEN-ECON-3 (new) | Rule 11 applicability, valid segments and dispute/cancellation semantics | Tariff | Admit free carrier and Railinc documentation with rights review; verify movement-specific terms independently | Use the documented billing-segment pattern and synthetic commercial terms |
```

Check §16.9’s handoff and §23.6’s settlement supervision against this identity model. A useful end-to-end agent fixture has a parent shipment, two independently priced bills, one border hold, a challenged charge, and a later corrected payment. Each desk should be able to explain the same movement from its own authorized evidence.

## 17. Ship prospecting evidence early and measure incremental lift separately

GATE-ECON-6 can pass when an analyst merely reports a contact-changed rate and a false-match rate, even if every changed contact is worse. D7 omits the MF-10 label audit that §40 already records. Its kill also contradicts the binding direction to ship an evidence pack whenever labels cannot support lift. These issues affect the M3 program gate, which can use external decision changes as evidence of product value.

Split the observed facility state from the recommendation outcome. A dated siding is evidence for a siding. A verified serving relationship or later transition requires its own label. Enroll candidates before review, include missed or stale matches and unresolved labels, and compare a worklist against the existing facility search or manual workflow at a declared effort budget. Preserve a useful next action with the source, age and uncertainty visible.

```diff
@@ -7306,2 +7306,3 @@
-- Feedback: analyst confirmations and false matches are recorded and improve the shared facility record (I-13).
-- Gate on decision evidence: GATE-ECON-6, which measures how often the pack changed whom the user contacted or what they offered, and the false-match rate.
+- **DESIGN · Dated evidence.** Record facility identity, physical connection, usable transload and verified service as distinct dated claims. Give each a source, join witness, status and next verification action. Feedback versions the shared record and preserves the frozen evaluation labels.
+- **DESIGN · Evidence pack.** Ship M2 packs on admitted dated inputs with match class and field-level gaps. Missing verified transitions leave lift unqualified (MF-10).
+- **DESIGN · Decision evidence.** Enroll prospects and freeze labels under GATE-ECON-10. Compare a fixed-budget worklist with the existing lookup or analyst baseline on common cases. Record beneficial contact or offer changes, false positives, misses, unknown labels and analyst effort. Keep evidence of changed actions distinct from prospective conversion.
@@ -7422,1 +7423,1 @@
-| GATE-ECON-6 (new) | Industrial prospecting: contact-changed rate and false-match rate reported on ≥ 50 registered prospects with analyst confirmation | M2 |
+| GATE-ECON-6 (new) | Industrial prospecting: after GATE-ECON-10, compare on ≥ 50 registered prospects and pass predeclared beneficial-decision, false-match and coverage thresholds against the fixed-budget baseline. Report all eligible, reviewed, verified and unresolved denominators | M2 |
@@ -7425,0 +7427,1 @@
+| GATE-ECON-10 (MF-10; §40) | Time-cut facility-service label audit: freeze pre-cut features and identities, independently verify later transitions, and require the pre-registered minimum verified transitions before any lift claim | Before claiming lift |
@@ -7431,1 +7434,1 @@
-| KILL-ECON-3 (new) | GATE-ECON-5 or GATE-ECON-6 fails at M3 | That product becomes test fixtures only; effort moves to the synthetic billing-audit task and the M3 interchange work |
+| KILL-ECON-3 (new) | GATE-ECON-5 or GATE-ECON-6 fails at M3 | Suspend the affected qualification, retain admitted public evidence packs and reproducible workpapers at their declared scope, and move incremental development to the synthetic billing audit and M3 interchange |
```

Use the existing GATE-ECON-10 ID in §40, WP-37’s related work, and the seed beads. Keep interface correctness, a beneficial decision change, and measured predictive lift as different receipt fields. A blinded stale-connection and a recently reactivated facility give the label audit cheap potency checks.

## 18. Use §28.4 for terminal value and retain the signed contribution

ID-19 explicitly makes §28.4 authoritative, but Tariff, Paymaster, and Train Order still point to §25.10 as the definition. AFE then implements a second version with its own terminal basis and simplified prose. The card also encodes `share_of_incremental` as a `Ratio`, even though §28.4 needs negative, greater-than-one, and near-zero cases. For example, an illustrative `ΔEV = −2`, `ΔTV* = +5` has a signed quotient of `−2.5`, and terminal value is materially masking the operating loss.

Use the one continuation and disposal implementation. Ensure productive proceeds enter once, within the registered cash perimeter and handover. Keep absolute signed amounts and a status even when the quotient is undefined. AFE can continue to test replacement-cost screening on its own decision classes.

```diff
@@ -7148,1 +7148,1 @@
-- The gym reward and every card objective is K-EV, discounted truth cash value with the terminal value of §25.10 (spine §7.11; B3 §9.7). OR appears on cards as a reported KPI with a shadow price on the KPI price list (§23.9).
+- The gym reward and every card objective use §28.4 K-EV, discounted truth cash plus its registered continuation and disposal estimator. OR appears as a reported KPI and, where constrained, on the §23.9 price list.
@@ -7712,1 +7712,1 @@
-| K-EV economic value | Σ δ^t FCF_t from truth cash + δ^T·TV_T (§25.10) | — | End-of-horizon deferral; redundant capex near the horizon (C-B3-03) | Terminal-value foils; terminal share of incremental value (PO-FA-7) |
+| K-EV economic value | §28.4 discounted truth cash plus the registered terminal estimator | — | End-of-horizon deferral; redundant capex near the horizon (C-B3-03) | Terminal-value foils; signed incremental terminal contribution (PO-FA-7) |
@@ -7900,1 +7900,1 @@
-4. **Requirements decide acceptance; K-EV ranks the accepted** (spine §7.11). Every alternative is ranked on discounted truth cash value with the terminal value of §25.10. OR and other KPIs appear only as priced soft constraints (§23.9). Safety is never priced (G-DEC-1, was mining G-HELM-1).
+4. **Requirements decide acceptance; K-EV ranks the accepted** (spine §7.11). Rank on the §28.4 value contract. Report KPIs and price registered soft constraints under §23.9. G-DEC-1 enforces hard requirements.
@@ -7951,2 +7951,3 @@
-pub struct TerminalReport { pub basis: TerminalValueBasis /* §25.10 */, pub share_of_total: Ratio,
-                            pub share_of_incremental: Option<Ratio> /* vs do-nothing; None when |ΔEV| ≈ 0, flagged */ }
+pub struct TerminalReport { pub receipt: TerminalValueReceiptRef, pub baseline: AltId,
+    pub delta_ev: Money, pub discounted_delta_terminal: Money, pub delta_operating: Money,
+    pub share_of_incremental: Option<SignedQuotient>, pub status: TerminalDiagnostic }
@@ -7964,1 +7965,1 @@
-**Why `share_of_incremental`.** C-B3-03 showed that a global terminal share can stay below 0.5 while the *difference* between alternatives comes mostly from terminal value (a redundant asset bought in the last tick). The card therefore reports terminal value's share of each alternative's increment over doing nothing. Above 0.5 the card is labeled `terminal-dominated` for that alternative, mirroring ARH-22 (B3:598).
+**DESIGN** · Report the three signed paired amounts against a declared feasible baseline. Apply §28.4's absolute terminal-dominance and sign-reversal rules. Suppress the quotient when the baseline difference is inside its paired noise and retain the signed amounts. Test negative total increments, cancellation near zero and a productive asset sold at the horizon.
@@ -8317,2 +8317,2 @@
-- **Reference.** Productive continuation runs the end-of-horizon state forward for `extension_years` under a fixed handover policy (ARH-15's +2-year extension with F-02 handover is the gym's instance, B3:640). Maintenance, liabilities and financing are reconciled to the cash-flow basis. Assets with no continuation use are worth their realizable proceeds, which can be zero.
-- **Proxy admission.** The condition-adjusted replacement proxy is cheaper. It is admitted for a decision class only when its ranking agrees with the reference on that class's calibration cases: Kendall τ ≥ 0.9 and the same top choice (TARGET). Otherwise the reference is used (G-CAP-5).
+- **DESIGN · Reference (ID-19).** Use the §28.4 terminal receipt for the fixed handover, continuation, realizable disposal and tail. Count proceeds and associated obligations once. AFE supplies the registered flow perimeter and market inputs and consumes the paired receipt and its incremental decomposition.
+- **TARGET · Proxy admission.** For cheaper AFE screening, require the §28.4 agreement conditions, Kendall τ ≥ 0.9 and the same top choice on the declared decision class, plus a held-out decision-critical challenge including the two foils. Any uncertainty that can change a final choice escalates to the reference (G-CAP-5).
```

Change the §25.10 type sketch into AFE inputs and diagnostics referencing the §28.4 receipt. Put the shared receipt fields in an existing lower pure value contract under §35.2. AFE should have no dependency on the arena merely to consume a terminal value result.

## 19. Complete the operating-rule fixtures before they qualify the gym

The §213.237 summary omits the different inspection interval for Class 3 track without scheduled passenger or hazmat service. It also risks treating an invalid search as a successful inspection or a first reportable target miss as an immediate terminal obligation breach. Those errors can reverse decisions about renewal, work windows and track availability. The Canadian duty and rest text is publicly available, including freight effectivity. Register it by applicability and leave fixture implementation with Extra Board. The Mexican scenario fallback from ID-10 still applies.

Use the same dated rule receipts in Fieldbook inference, Train Sheet and Yard Check. An observed crossing field such as `tracksignaled` is evidence about an observation with uncertainty. A permitted speed and an FRA continuation approval have different evidentiary roles. This distinction matters even with a correct regulatory predicate. [49 CFR §213.237](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-213/subpart-F/section-213.237) · [49 CFR §236.0](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-236/section-236.0) · [Transport Canada freight duty and rest rules](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees)

```diff
@@ -8626,1 +8626,1 @@
-A violation of an obligation terminates the episode. Crossing a modeled threshold is a separate `ThresholdEvent` (C-B6-02). Compliance constrains the kernel's grant set and the requirement gate; it never produces an effect, because movement and safety are not effect classes (spine §7.10).
+**DESIGN** · A realized violation of a required operating obligation terminates the episode under C-B6-02. An observed trigger opens a separately dated response obligation. Track due time, applicable extent, satisfying evidence and deadline outcome. The first reportable failure-rate miss therefore opens a reporting obligation; an overdue required response is a violation. Compliance constrains the simulated grant set and requirement gate under §29's authority boundary.
@@ -8630,4 +8630,4 @@
-| US hours of service | §20 Extra Board, `frr-crew` | 49 U.S.C. §21103: 12 h on duty, 10 h off, 6/7-day rules, 276 h/month, 30 h/month limbo (B2:20, W1). Checked on actual duty intervals, relief and rest classifications; the emergency provision for wreck or relief train crews is an explicit scenario input (C-B2-02) | A regular crew at exactly 12 h whose continuation crosses the limit must fail; an expiry alarm alone is not compliance (C-B2-02) |
-| Canadian and Mexican duty and rest | §20 | Not anchored | OPEN-REG-8, OPEN-REG-11 |
-| §213.237 rail inspection | §18 Section Gang, `frr-mow` | Interval "shall not exceed … 370 days … or … 30 million gross tons … whichever is shorter" for Class 4–5 and qualifying Class 3 track; target 0.1 service failures per mile-year for Class 4–5 (0.09 with scheduled passenger trains or a hazmat route, 0.08 with both); two consecutive misses force a 10-MGT interval or a downgrade to Class 2 (B6:237–239); 45-day notification after a missed target and single-failure treatment for certain short segments (C-B6-02) | The four C-B6-02 hand-run cases: an interval breach, a first reportable target miss, two consecutive misses, a lone failure where one count exceeds the rate; each checks the operator's required response |
-| Signal and PTC predicates | §13 Fieldbook (inference prior, a disjunction with an error channel; B4 A-012) and §15 Train Sheet (grant set) | §236.0(c)(2): a block signal system where freight is permitted ≥ 50 mph (passenger ≥ 60) "unless an FRA approved PTC system … is installed"; §236.0(d)(2): ≥ 80 mph requires PTC (B4:367–368), with the continuation-approval exception (C-B4-03) | An authorized-exception case must not be flagged (PO-REG-7); exact exception wording OPEN-REG-12 |
+| US hours of service | §20 Extra Board, `frr-crew` | Use §20.4 and ID-28 as the authoritative mapping of §21103 and verify actual intervals | Include threshold continuation, monthly total with mandatory service and limbo, 30-hour counted limbo scope, and sourced emergency exceptions |
+| Canadian and Mexican duty and rest | §20 | **FACT** · Transport Canada's Duty and Rest Period Rules publish the freight effectivity by part. **DESIGN** · Rule Book supplies applicable provisions to §20; Mexico uses the scenario-supplied instance or refusal under ID-10 | Canadian effectivity, applicable role and duty/rest rollover; missing Mexican scenario rule refuses assignment |
+| §213.237 rail inspection | §18 Section Gang, `frr-mow` | **FACT** · Encode the 370-day/30-MGT shorter interval branch and the distinct ordinary Class 3 branch with its five-year outer limit. Use designated segments, applicable targets, notification clock, short-segment exception, and remedial scope under (a)–(d). Incorporate plug-rail and invalid-search responses under (c), (g) and (h) | Keep all four C-B6-02 cases; add ordinary Class 3, invalid search before expiry, stale segment redesignation, and prior-location plug-rail exposure. Preserve the distinction between a due response and its breach |
+| Signal and PTC predicates | §13 Fieldbook, §15 Train Sheet and §21 Yard Check | **FACT / DESIGN** · Share the dated §236.0(c)(2) and (d)(2) predicates and scope of any FRA approval. Carry authorized speed, train type, coverage and continuation facts separately from observed signal fields | Test freight 50 mph, passenger 60 mph, and the §21 continuation, absent-evidence and scope-mismatch cases under PO-REG-7 |
@@ -8731,1 +8731,1 @@
-| OPEN-REG-12 (new, C-B4-03) | Exact wording of the §236.0(d)(2) continuation-approval exception | Rule Book + Fieldbook | Read the eCFR text | Exception as a scenario input |
+| OPEN-REG-12 (new, C-B4-03) | Evidence binding an applicable §236.0(d)(2) continuation approval to the cited territory and operating conditions | Rule Book + Fieldbook | Register the dated eCFR predicate, approval and operating scope and run PO-REG-7 | Scoped synthetic approval fixtures; missing documentary premises remain unresolved |
```

Give §18 and §20 the companion fixture references and update OPEN-REG-8 to cite the Transport Canada primary instrument. In §23.9, retain K-OTD and K-ISP as versioned metric definitions. For comparisons with EP 787, pin each carrier’s published reporting methodology and time support. The Board’s release explicitly allows carrier-specific reporting flexibility, so the gym should test a common algorithm on the metric semantics a carrier actually reports. [STB service-data reporting decision](https://www.stb.gov/news-communications/latest-news/pr-26-10/)

## 20. Correct the FA scale evidence and benchmark the actual posting path

The plan already labels linear posting growth a hypothesis in one place, but §23.3 and the upstream ask promote a vertex scan into evidence of per-post scaling. The pinned README describes a forensic procedure query. The read result justifies a direct posting benchmark and tells us which book sizes to include. It does not establish the cost of a writer transaction, whether batching is profitable, or whether rotating books helps.

Measure preparation and codec cost, direct FA publication, full bridge publication, and verification separately on the pinned binary. Count durable committed parts and certified episodes, including failures and retries. Keep MF-7’s MXN and scale asks at their assigned priority and distinguish the samples by jurisdiction. [Pinned FA README and source anchor](/Users/jemanuel/projects/franken_accounting/README.md:16)

```diff
@@ -7480,1 +7480,1 @@
-| Warm checkpoint reads: "the vertex scan still grew from 4,174 to 40,473 rows" between 1,000 and 10,000 entries (`README.md:18–24`; B7 C-B5-03). V34 performance is UNPROVEN (R3 §1.14) | Per-post cost grows with book size. Post monthly summaries only; gate scale per jurisdiction (GATE-FA-1..3) |
+| The pinned README reports 4,174 → 40,473 vertices scanned by a forensic procedure query at 1,000 and 10,000 entries. Posting throughput remains unmeasured in that comparison (MF-7) | Keep monthly summaries. Benchmark the actual writer separately for each certification jurisdiction |
@@ -7759,1 +7759,1 @@
-| FD-FA-RAIL-2 | Per-post cost at scale (V34): p99 ≤ 2 s at 10⁵ entries; the README RED status and the 4,174 → 40,473 scan growth are the evidence | **P0** | Certification at volume; any real Class I book | * |
+| FD-FA-RAIL-2 | Directly measure FA posting at scale (V34); TARGET p99 ≤ 2 s at 10⁵ entries on the registered workload | **P0** | Certification at volume; any real Class I book | * |
@@ -7793,1 +7793,1 @@
-| B5 T-009 FA certification throughput: one synthetic railroad, 10 years × monthly summaries into a fresh FA book, per jurisdiction | H-008 vs H-009; KILL-FA-1 | H-008 infeasible (≥ 20 min per episode at 3,600 posts); H-009 feasible (≥ 20 episodes/week) | Time a single-entry baseline, so the harness measures FA and not the bridge | M1 spike; M2 gate |
+| B5 T-009 FA certification throughput at the pinned rev and registered allocation, per jurisdiction | H-008 vs H-009; KILL-FA-1 | Report direct FA publication and end-to-end certification separately at several book sizes, with single and admitted batch paths | Compare timed commits, writer contention, recoveries and full verified receipts. Retain p50/p99, counts, payload and workpaper size, queue delay, core-seconds and wall time | M1 spike; M2 gate |
@@ -7804,1 +7804,1 @@
-| A-FA-2 (new) | FA per-post cost grows about linearly with book size (mining GB-28 form, HYPOTHESIS) | Annual book rotation (OPEN-FA-3) stops being a sufficient mitigation | FA-RAIL-ACC-16 at several book sizes |
+| A-FA-2 (new) | HYPOTHESIS · Book size materially affects directly measured per-post cost under the rail workload | If the dominant cost is payload, validation or queueing, book rotation may give little benefit | FA-RAIL-ACC-16 across book sizes holding payload and environment fixed, plus a separate payload-size sweep |
@@ -7877,1 +7877,1 @@
-| OPEN-FA-2 (= mining OPEN-BULL-2) | The cause of FA's O(n) per-post growth: defect or inherent | Paymaster with FA | Upstream analysis of the warm-read growth in `docs/NEGATIVE_EVIDENCE.md` | Treat as inherent |
+| OPEN-FA-2 (= mining OPEN-BULL-2) | Whether rail posting exhibits material book-size growth and what accounts for it | Paymaster with FA | Measure actual posting first; use the forensic scan evidence to investigate the read path separately | Preserve the subprocess seam and monthly summaries; posting scale remains unqualified |
```

GATE-FA-1/2 should specify the p99 denominator as eligible, durably published posting attempts on the registered workload, with refusals, timeouts, recovered commits, and certified episodes reported separately. Carry that definition into Appendix F and §40. This gives implementation agents a benchmark they can reproduce without treating an upstream query result or an illustrative cost as a passed integration gate.