# Review round 2, slice D: §21 Yard Check, §22 Tariff, §23 Paymaster, §24 Train Order, §25 AFE, §26 Rule Book

| # | Title | Kind | Impact | `PLAN_round1.md` lines affected |
|---:|---|---|---|---|
| 1 | Apply source roles to evidence groups at each forecast origin | consistency | high | 6816, 7241–7251, 7305–7311, 7487 |
| 2 | Allocate net cash and offsets to the gross obligations they discharge | architecture | high | 8117–8131, 8142, 8478 |
| 3 | Keep the status quo visible when the railroad has to act | correctness | high | 8555, 8578–8580, 8654, 8743, 8751 |
| 4 | Check capital interactions and affordability on the whole selected program | architecture | high | 8892, 8916, 9078–9079 |
| 5 | Model branch exit as a sequence of dated rights and obligations | domain | high | 8942, 9280, 9288, 9436 |
| 6 | Recheck the operative instruments when an approved commercial draft is released | correctness | high | 9190, 9408 |
| 7 | Compute Canadian grain exposure from eligible movements and charge items | domain | high | 9277, 9368, 9386, 9410 |
| 8 | Gate each public commercial output on the engines it actually uses | architecture | high | 7897, 7995, 8020, 9419 |
| 9 | Require decision-specific evidence before using own-activity costs | consistency | high | 7570, 7646, 7652, 7986 |
| 10 | Correct the Mexican competition authority and seed the documented docket | domain | high | 9213, 9234–9235, 9283, 9435 |
| 11 | Separate scenario coverage from probability and equilibrium claims | correctness | high | 8578–8580, 8591–8592, 8636, 8645, 8658 |
| 12 | Require a nonempty compatible set before certifying identification | test | high | 6955–6961, 7143–7149, 7485 |
| 13 | Make the financial variance bridge work on signed and sparse traffic | correctness | medium | 8328, 8486 |
| 14 | Make the terminal-value agreement receipt acyclic | correctness | medium | 8976–8986 |

I read the full assigned range and checked the proposed deletions against the owning drafts. The hunk coordinates below are draft coordinates. The table uses the assembled plan coordinates. The zero-context hunks within each block are intended to be applied together. The revisions preserve the binding decisions, including the synthetic-first ladder, FA as the book of record, §28.4 as the terminal-value authority, and the R3 real-world ceiling. I verified the cited primary instruments and inspected the FA settlement source at `47a8b993`. The proposed fixtures, economics, and interfaces remain design work.

## 1. Apply source roles to evidence groups at each forecast origin

**Analysis.** §21 assigns a whole canonical source one role. §7.3, lines 1286–1288, explicitly permits the training and scoring roles to occupy different outcome groups in the same series. Under §21’s wording, the required seasonal-naive EP 724 comparator cannot use prior EP 724 outcomes while scoring a future one. Under an overly loose interpretation of §7.3, a portal copy or a revision of the target week could enter fitting under a different snapshot ID. Use the existing Waybill role plan at the grain it declares. Check the target’s dependency closure against the actual fit artifacts for the candidate and every comparator.

The effective-count formula also names the wrong variable for some tests. The autocorrelation of published dwell does not give the autocorrelation of paired CRPS differences or of coverage hits. The same weeks can provide materially different information about the two claims. §10.4–10.5 already governs inference. §21 should report its statistic-specific result and avoid implementing a parallel sample-size rule. Round 1 added common-support and dependence checks. The remaining change is to make those checks executable with the required comparator.

```diff
diff --git a/planning/drafts/D4_testtrack_yardcheck.md b/planning/drafts/D4_testtrack_yardcheck.md
--- a/planning/drafts/D4_testtrack_yardcheck.md
+++ b/planning/drafts/D4_testtrack_yardcheck.md
@@ -519 +519 @@
-- **DESIGN** · Every source has one role per method version. Record parity, blinded public comparisons (holdout validation), prospective scores, synthetic known answers and partner holdouts each support a specific claim type (§39.2). A row's claim type is enforced at construction and at the claim boundary, not only in its display label.
+- **DESIGN** · Each canonical outcome group has one role for the scored artifact under the Waybill `RolePlan` (§7.3, §11). Record parity, holdout validation, prospective scores, synthetic known answers and partner holdouts each support a specific claim type (§39.2). Enforce the type at construction and at the claim boundary.
@@ -944,11 +944,11 @@
-**DESIGN** · `RolePlan` assigns `Calibrate`, `Validate` or `Monitor` once to each canonical source per method version.
-Treat the EP 724 workbook, AgTransport copy and portal rendition of the same series as one source lineage for role purposes.
-Declare releases, slices and shared upstream evidence before fitting. Fit medians, lag models, preprocessing and
-hyperparameter choices obey the same dependency closure as learned weights. Mechanical parity can run on a fit source
-and yields a Record receipt. Qualification validation cannot cite that receipt as independent skill.
+**DESIGN** · Use the frozen Waybill `RolePlan` at the scored artifact and forecast origin (§7.3, §10.2).
+Resolve the workbook, AgTransport, portal and all revisions of the same target rows to their common outcome group.
+Declare releases, slices and shared upstream evidence before fitting. Check the dependency closure of fit medians, lag
+models, preprocessing, tuning and learned weights for both the candidate and its baselines. Mechanical parity on fit data
+yields a Record receipt. Independent skill requires its own eligible score receipt.
 
 | Example role | Assignment and reuse rule |
 |---|---|
-| Calibrate | **DESIGN** · R-1, NEI, PUWS, suitable commodity totals, selected Form 71/54 inputs and admitted terrain/crossing inputs for the public flow version. A lagged service feature from EP 724, if used for fitting, moves the entire canonical source to Calibrate in that version. |
-| Validate | **DESIGN** · EIS, WSDOT, and the sealed NAIP audit in the public flow/Fieldbook versions testing those quantities. A Form 54 or Form 71 holdout uses a companion method version assigning the corresponding canonical source to Validate, with its closure removed from fit. It registers the validation slices by state and year. |
-| Monitor | **DESIGN** · EP 724, Form 55, StatCan carloadings or ATTRAPI monthly series where the registered forecasting method has left that source in Monitor. Use alternative fit sources or documented public assumptions. A refit using monitored releases starts a new method version. |
+| Calibrate | **DESIGN** · Eligible R-1, NEI, PUWS, commodity, Form 71/54 and terrain slices for public flow. At a rolling origin, earlier resolved EP 724 groups can supply lagged features and seasonal-naive history if visible at that origin. Freeze the refit procedure before the first target period. |
+| Validate | **DESIGN** · EIS, WSDOT and sealed NAIP groups. For Form 54 or Form 71 register the state/year groups and buffers, remove their entire dependency closure from the evaluated fit, and identify the actual scored variant. An entire-source exclusion remains an admissible sensitivity. |
+| Monitor | **DESIGN** · Registered future groups in EP 724, Form 55, StatCan or ATTRAPI. Each forecast pins its own fit artifact and cut. Later use of a resolved group under the frozen refit procedure preserves its Monitor role and receipt at the earlier origin. Changing the procedure requires a new method version. |
@@ -1008,7 +1008,4 @@
-**DESIGN** · Dependence-adjusted count (MF-11). Twenty-six weeks is a descriptive exposure target, not a confirmation.
-Before the blind run, freeze the inference procedure and the dependence-adjusted information or precision each confirmatory
-score requires (GATE-EPI-6 and the single admission test in §10.5; §10.4 monitor assumptions). For a single weekly series with lag-\(k\) autocorrelation
-\(\rho_k\) of the scored outcome, an illustrative effective count is \(n_{\mathrm{eff}}=n/[1+2\sum_{k=1}^{n-1}(1-k/n)\rho_k]\);
-a yard panel adds diagnostic power but does not multiply independent replication. Report calendar weeks and the
-dependence-adjusted count. An unverified dependence contract or insufficient information yields descriptive scores and a
-pending confirmation receipt with its actual denominator.
+**DESIGN** · Dependence-adjusted precision (MF-11). Twenty-six weeks is an enrollment target. Consume the §10.4–10.5
+inference receipt under GATE-EPI-6. Compute information on the registered statistic and grouping: paired loss differences
+for comparator skill, coverage indicators for coverage. Report calendar weeks, groups and precision separately for each claim.
+Unsupported dependence or inadequate precision yields descriptive scores and a pending confirmation receipt.
@@ -1190 +1187 @@
-| PO-YC-5 (was B4 PO-B4-09) | **DESIGN** · Roles are unique per canonical source and method version, including its mirrors and fit closure. Fit and replay respect each principal's visibility cut (MF-2). | Attempt validation via calibrated data, a mirror, fitted parameters, a revised same-source slice and a future release. Plant a label published before the anchor but delivered to the principal after it; the fit refuses it. |
+| PO-YC-5 (was B4 PO-B4-09) | **DESIGN** · The scored target group and its aliases are excluded from candidate and comparator fit closure at each origin. Fit and replay respect each principal's visibility cut (MF-2). | Admit a prior visible EP 724 season for seasonal-naive. Refuse reuse of the target through a mirror, fitted parameter, published-but-late delivery or revision. Replay the earlier forecast after an eligible refit at a later origin. |
```

## 2. Allocate net cash and offsets to the gross obligations they discharge

**Analysis.** Round 1 correctly distinguished an earned amount from its payment. The resulting type can still address only one `EconomicLegRef` per cash event. In GB-FA-2, A owes B USD 1.20M and B owes A USD 0.35M. The USD 0.85M transfer settles the remaining balance after the offset. Booking the transfer once for each open item duplicates cash. Booking it against one arbitrary item leaves the other item incorrectly open. Fees, partial remittances and consolidated cash make this distinction consequential in both the gym and certificate replay.

Give cash a transfer identity and give each application its own target and amount. This is a pure fold over realized events under CF-06. FA has a related distinction in `SettlementGroupRequest`: the caller supplies the complete payment and explicit target selections, and `SettlementLegAllocation` carries the allocation. I checked those structs in source. Exposure through the pinned subprocess and the proposed external-subledger path still belongs in GATE-FA-5. [FA settlement group source](/Users/jemanuel/projects/franken_accounting/crates/fa/src/settlement_group.rs:39)

```diff
diff --git a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -604,8 +604,12 @@
 pub struct TruthEconomicEvent {              // the CF-06 truth stream: realized facts, never stored balances (was `TruthCashEvent`)
     pub id: EventId, pub firm: FirmId, pub at: Tick, pub valid: CivilDate,
-    pub source: TypedEventRef, pub leg: EconomicLegRef /* common economic reference shared by recognition and cash */,
+    pub source: TypedEventRef,
     pub kind: EconomicEventKind,
 }
 pub enum EconomicEventKind {
-    Recognized { amount: Money, coverage: TickRange },                                   // earned or incurred; moves no cash
-    CashMoved { signed_amount: Money, counterparty: PartyId, settlement: Option<SettlementId> },
-    NonCashResolution { amount: Money, reason: ResolutionReason /* Offset | Netting | WriteOff | … */ },
+    Recognized { leg: EconomicLegRef, amount: Money, coverage: TickRange },
+    CashMoved { transfer: CashTransferRef, signed_amount: Money, counterparty: PartyId, settlement: Option<SettlementId> },
+    CashApplied { transfer: CashTransferRef, allocation: SettlementAllocation },
+    NonCashResolution { allocation: SettlementAllocation, reason: ResolutionReason, basis: ResolutionEvidenceRef },
@@ -612,0 +617,4 @@
+pub struct SettlementAllocation {
+    pub id: AllocationId, pub leg: EconomicLegRef, pub amount_in_leg_currency: Money,
+    pub amount_in_transfer_currency: Option<Money>, pub fx: Option<FxLawRef>,
+}
@@ -614 +622 @@
-**DESIGN · Cash, recognition and settlement are distinct events.** The stream stays one typed event stream with a pure projection (CF-06; ID-21), but a recognized receivable is not cash. The old `TruthCashEvent { kind: Cash | Accrual }` let an implementer value an earned receivable as cash, value it again when paid, or drop it to protect the cash objective; car hire that accrues daily, nets at month-end and is paid next period had the same ambiguity. `Recognized` and `CashMoved` events of one obligation share an `EconomicLegRef`, so earnings, cash and open receivables follow three independently checkable schedules. `EconomicLegRef` and `EconomicEventKind` are in-repo types.
+**DESIGN · Cash, recognition and settlement are distinct events.** One realized transfer can be applied to multiple gross obligations, and an obligation can be paid in installments. Fold each application ID once against its `EconomicLegRef`. Conserve the transfer amount across applied cash, separately evidenced fees and any unapplied remainder. Match mutual offsets by a shared resolution reference and check both directions in the agreed currency. Preserve native amounts and the dated FX law. An unapplied balance remains visible, and a correction cites the application it reverses. This is a pure projection over CF-06 events.
@@ -616 +624 @@
-**DESIGN · What K-EV reads.** K-EV and every reward consume a typed **cash-only view** of the stream (`CashMoved` events), plus the §28.4 continuation, never the projection and never FA (B3:595; G-FA-8). The valuation selects the firm or consolidated perimeter up front. Internal cash transfers are matched by economic leg and settlement and eliminated at a consolidated perimeter, while each firm keeps its own cash view. Tax, FX and transaction costs that move cash stay in scope. A receivable open at the horizon contributes only through expected collectible proceeds in the registered §28.4 continuation. The decisive fixture is a shipment earned in one quarter, partly paid in the next and written off later; a two-carrier netting fixture covers the same boundary across §22, §23 and §28.
+**DESIGN · What K-EV reads.** Consume the `CashMoved` view and the §28.4 continuation (B3:595; G-FA-8). Match reciprocal cash by transfer identity and party/currency evidence for elimination inside the declared perimeter. Preserve external fees, taxes and FX cash flows. Open receivables contribute only through expected collectible proceeds under §28.4. Test the shipment earned in one quarter, partly paid in the next and later written off. In GB-FA-2 apply USD 0.35M of offset in both directions, then apply the USD 0.85M actual transfer once. Both gross items close and the consolidated internal cash is zero.
@@ -627 +635 @@
-    pub open_items: Vec<OpenItemRollForward>,          // opening + recognized − cash − non-cash resolutions = closing, per leg
+    pub open_items: Vec<OpenItemRollForward>,          // opening + recognized − cash applied − non-cash resolutions = closing, per leg
@@ -963 +971 @@
-| PO-FA-1 (B5 PO-FA-1) | Trial balances, scoped statement lines and applicable open-item roll-forwards agree with FA's certified results to the cent on sampled episodes; unsupported treatments are enumerated outside the certified scope | T-ECON-10 with a planted one-cent law difference, plus partial collection after close, a later write-off and a net two-carrier payment; earned-as-paid and duplicate-payment mutants must fail |
+| PO-FA-1 (B5 PO-FA-1) | Trial balances, scoped statement lines and applicable gross open-item roll-forwards agree with FA to the cent on sampled episodes. Report unsupported treatments outside the certified scope | T-ECON-10: one-cent mutation, collection after close, write-off, net settlement and one transfer applied to two open items with an unapplied remainder. Earned-as-paid, duplicate-transfer, over-allocation and unpaired-offset mutants must fail. GATE-FA-5 verifies how the pinned transport preserves the allocations. |
```

## 3. Keep the status quo visible when the railroad has to act

**Analysis.** G-DEC-2 insists on “do nothing.” G-DEC-9 refuses and never prices an alternative that violates a requirement. Both can be satisfied if the card keeps the literal no-op as a disclosed diagnostic and makes the economic baseline the minimum feasible response. A common-carrier duty, an expiring commitment, or a cash covenant can make these different alternatives. With the current schema, `AltStats` requires a mean even for a refused alternative. A fresh implementer can reasonably fill the field with zero, drop the affected paths, or fail to construct the card. Each outcome obscures why the railroad has to act.

For recourse, apply the same rule at each delivered-information node. A policy must specify one action that satisfies the applicable hard requirements over the compatible leaves. The labelled hindsight bound may know which leaf occurred, but it still must obey that leaf’s requirements. Retain a card with typed infeasibility and a repair path when no comparator is feasible. This follows B8 §1.3 and the spine’s requirements-first rule.

```diff
diff --git a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -1040 +1040,2 @@
-    pub alternatives: Vec<AltStats>,                     // always "do nothing" and, where relevant, "buy information first"
+    pub alternatives: Vec<AltStats>,                     // includes the literal no-op disposition and relevant study policies
+    pub baseline: Option<AltId>,                         // feasible continuation or minimum required response on the registered support
@@ -1063,3 +1064,3 @@
-pub struct AltStats { pub alt: AltId, pub mean: Money, pub p10_p50_p90: [Money; 3], pub cvar: Option<(Ratio, Money)>,
-                      pub regret_mean_max: (Money, Money), pub selection_freq: Option<Ratio>, pub evidence: EvidenceSummary,
-                      pub admissible: Admissibility /* Admissible | RefusedByRegime{regime} | RefusedByRequirement{req} */ }
+pub struct AltStats { pub alt: AltId, pub admissibility: AdmissibilityReceiptRef, pub evidence: EvidenceSummary,
+                      pub valuation: Option<AlternativeValuation>,   // absent on an infeasible or materially unresolved policy
+                      pub repair: Vec<PremiseRef> }
@@ -1139 +1140 @@
-- **Regret.** Per scenario, best-in-hindsight over the same set minus the chosen alternative (PO-DEC-4, was mining PO-PUSH-11: regret ≥ 0). Mean and maximum are shown. The comparator is labeled "best in hindsight (perfect foresight)"; it is a useful bound, not an implementable policy. Adaptive alternatives are compared on `StageInformationSet`-indexed policies (§24.5).
+- **Regret.** Per scenario use the best feasible hindsight action on the shared support, less the evaluated feasible policy (PO-DEC-4). Label the hindsight comparator as a perfect-foresight bound. Adaptive policies use §24.5 information sets. If a policy fails a hard requirement on an applicable leaf, retain that leaf and its reason and withhold the policy's aggregate rank. If a leaf lacks a feasible comparator, report that gap in the regret receipt.
@@ -1228 +1229 @@
-| G-DEC-2 (was mining G-HELM-2) | No "do nothing" alternative | Refuse the card |
+| G-DEC-2 (was mining G-HELM-2) | Missing literal no-op disposition, or an economic ranking without a feasible comparator on the same scope | Refuse the ranking. Show status quo, required response and reasons. When no comparator is feasible, emit an unranked card with the blocking obligations and repair paths. |
@@ -1236 +1237 @@
-| G-DEC-9 (new) | An alternative is not granted by the scenario's regime or violates a requirement | Mark `RefusedByRegime` or `RefusedByRequirement`; never price it |
+| G-DEC-9 (new) | A policy violates a requirement, lacks a regime grant or needs a materially unresolved premise on a compatible leaf | Mark the leaf and refuse the policy's rank. Test a mandatory service request where no-op is unavailable, an admissible minimum-service baseline, and a defer policy that misses a deadline in one leaf. Dropping the leaf or ranking the refusal at zero must fail. |
```

`AlternativeValuation` carries the existing mean, quantiles, CVaR, regret, and selection-frequency columns when their respective evidence requirements are met. Revision 11 gives those fields their weighting contract.

## 4. Check capital interactions and affordability on the whole selected program

**Analysis.** Round 1 fixed the triggering of cross-cluster bundles and required whole-program replay. The remaining instruction to use a residual “relative to … overlapping links” cannot be implemented uniquely. Suppose AB and BC each restore the same USD 10M of traffic, and ABC restores it only once. Exact AB and BC evaluations reveal neither the ABC value nor a valid pair of constant coefficients that pays USD 10M in all three cases. Picking one correction based on iteration order would make the answer depend on the solver encoding.

Use measured corrections only for the context they identify. Evaluate overlapping activated bundles together and give the resulting joint portfolio column exclusive ownership of the affected terms. At budget exhaustion the existing `CrossClusterDrift` outcome is appropriate. Apply the same full-program check to dated cash and feasibility. A late grant can make year-end cash positive while the first contractor payment breaks the floor. A scalar scenario NPV and annual budget cannot demonstrate liquidity. A compact cash table at contractual and binding event dates is sufficient. This preserves C-B5-01, the three-round search budget, and the existing 5% diagnostic.

```diff
diff --git a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -1377 +1377 @@
-5. **DESIGN · Cross-cluster bundles** are linking variables in the MIP (§25.7). Inclusion of candidate i is z_i = Σ x_{k,p} over the columns of its cluster that contain i, so two bundle members inside one column count correctly. y_B activates iff all distinct z_i in B are one. A bundle's correction is the residual relative to the value terms already credited by the chosen columns and by overlapping links, so two valid exact bundle evaluations cannot jointly pay the same benefit twice. After selection, the full selected program and the decision-relevant challengers, including overlapping bundles, are replayed on the same scenarios. A residual beyond the predeclared money and decision tolerance (default 5% of the combined value, retained) triggers re-solving (at most three rounds); an unbounded residual yields `Unresolved { CrossClusterDrift }`. The receipt carries both the exact selected-portfolio regret and the full-context value error; a repeated comparison against bundle points used to fit the surrogate is only an implementation check.
+5. **DESIGN · Cross-cluster bundles** use z_i = Σ x_{k,p} and y_B iff every distinct member is included. For an isolated link, bind the measured residual to the exact cluster-column tuple used to compute it on the common baseline. Where simultaneous links share a credited flow, resource or member, evaluate their joint portfolio context. A joint column replaces the participating cluster value terms and corrections for that context and excludes separate activation of those terms. Unchecked contexts can generate candidates only. Replay the selected full program and decision-relevant challengers on the same scenarios. Re-solve for a breached hard requirement, a decision reversal or a missed registered value tolerance. Keep the 5% combined-value diagnostic and the three-round design budget. Unbounded remaining error yields `Unresolved { CrossClusterDrift }`. Report full-context error and exact-case regret only where the comparator is established.
@@ -1401 +1401,2 @@
-- **DESIGN · Program.** Binaries x_{k,p} choose one portfolio p per cluster k, or none. Cross-cluster bundle variables y_B carry the residual interaction correction I_B, with y_B ≤ z_i for each distinct member i (z_i as defined in §25.5 step 5) and y_B ≥ Σ_{i∈B} z_i − (|B| − 1). Constraints: budget by year, a liquidity floor checked at the dates cash is required, CVaR_α, stage-gate recourse, precedences, exclusions and KPI soft constraints with shadow prices (B5 §9.7 step 4). Proceed, defer and stop variables are indexed by stage and by `StageInformationSet` (§24.5), not by scenario: leaves with the same delivered history share one action. A perfect-foresight solve, with recourse indexed by scenario, is separately labeled as a bound for the same finite problem.
+- **DESIGN · Program.** Binaries x_{k,p} choose one portfolio p per cluster k, or none. For a cross-cluster link use y_B ≤ z_i for each distinct member and y_B ≥ Σ_{i∈B} z_i − (|B| − 1), with value coefficients admitted by §25.5 step 5. Keep annual budgets, dated liquidity, CVaR_α, precedences, exclusions and KPI soft constraints with shadow prices (B5 §9.7 step 4). Proceed, defer and stop use the stage and §24.5 `StageInformationSet`. A separate leaf-indexed solve is a perfect-foresight bound for the same finite problem.
+- **DESIGN · Affordability receipt.** Carry firm/currency, opening cash, committed but unpaid uses, dated inflows and outflows, financing draws and the minimum cash/date for each applicable scenario. The whole-program replay checks the floor at each due date and the annual budget on its declared commitment or spend basis. Grants enter cash on their eligible receipt dates. Preserve the first violating leaf and due date and the next feasible stage choice. Keep a validated feasible incumbent if a re-solve exhausts the budget.
@@ -1563,2 +1564,2 @@
-| PO-CAP-2 (new) | Every forced bundle is jointly valued and receives one residual correction in context; no MIP solution relies on a surrogate value for a bundle; unresolved overlap cannot certify the program | Solver audit and exact portfolio replay with overlapping links and two bundle members inside the same cluster column |
-| PO-CAP-3 (new) | On cases with ≤ 6 candidates, enumeration of portfolios and feasible observation-indexed policies and the exact-value MIP select the same portfolio under a declared tie rule | Parity and potency: two leaves share the same stage history and have opposite optimal actions after revelation; a leaf-indexed mutant must violate nonanticipativity or exceed the feasible oracle |
+| PO-CAP-2 (new) | Each forced bundle has a joint valuation. An activated correction is justified in its exact column context. Unresolved overlap precludes certification | Keep the same-column member test. Plant two exact bundles with one shared USD 10M benefit (illustrative). Their joint value credits it once. Sum-of-pair corrections and context substitution must fail. |
+| PO-CAP-3 (new) | On cases with ≤ 6 candidates, enumeration and the exact-value MIP agree on feasible information-indexed policies under the tie rule and dated cash constraints | Keep the two-leaf revelation test. Add an early shared-possession payment and late grant. Each project alone and the year-end aggregate pass, but choosing both breaches the floor on the early due date and must be rejected or deferred. |
```

## 5. Model branch exit as a sequence of dated rights and obligations

**Analysis.** §25.8 treats sale, discontinuance, abandonment, and railbanking as choices in a real-option model. Their option value depends on the sequence, lead times, and control of each step. In the US, STB authorization and consummation are distinct. A financial-assistance process can affect whether and when the exit occurs. Interim trail use requires the applicable CITU/NITU process, an agreement, and the preserved possibility of restoring rail service. In Canada, §§141–146 distinguish a continued-operation transfer from the discontinuance process, including the plan, advertisement, negotiations, public offers where triggered, and notice to the Agency. The statute provides exceptions to the ordinary plan waiting period. [49 U.S.C. §§10903–10904](https://uscode.house.gov/us/usc/119-124/t49/s10903/) · [49 CFR §1152.27](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-X/subchapter-B/part-1152/subpart-C/section-1152.27) · [49 CFR §1152.29](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-X/subchapter-B/part-1152/subpart-C/section-1152.29) · [Canada Transportation Act, §§141–146](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/fulltext.html)

Mexico exposes a second valuation error. LRSF art. 14 specifies reversion for covered concession or assignment assets, in good operating condition and at no cost to the Nation. Art. 18 concerns assignment authorization and assumed obligations, and art. 20 preserves obligations contracted during the term. A bridge may therefore generate economic service until expiry, require renewal or handback work, and still have zero disposal proceeds to the concessionaire. Feed this as dated ownership and cash evidence into §28.4. A concession has its own legal path, so a US-style abandonment action cannot stand in for it. Unresolved title-specific facts should leave a clear question for the AFE desk. [LRSF, arts. 14 and 18–21](https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf)

```diff
diff --git a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -1427 +1427 @@
-- Each action is admissible only under its regime: US abandonment under §10903 with offers of financial assistance under §10904; Canadian discontinuance with the s.145 offer to governments (EV-025); railbanking semantics are OPEN-REG-7.
+- **DESIGN · Exercise available transitions.** Rule Book supplies a dated branch-rights state, permitted next steps and their documentary premises (§26.6–26.7). AFE exercises those steps at §24.5 information sets and carries service, possession, expenditure, deadlines and third-party decisions until the documented handover or termination. §28.4 receives the applicable right to continue or realize proceeds and the surviving obligations. The card shows the next feasible step, the party controlling it and the first possible effective date.
@@ -1765 +1765 @@
-- **Discontinuance.** ss.143–146, including the s.145 offer to governments (EV-025), are the Canadian branch-line actions of §25.8. Level-of-service complaints and final-offer arbitration are DK/U in B5 and stay OPEN (OPEN-REG-8).
+- **FACT / DESIGN · Canadian branch lines (Canada Transportation Act ss.141–146).** Distinguish a continued-operation transfer, subject to its own applicable provisions, from discontinuance. For the latter record the s.141 plan, the s.142 waiting rule and applicable exceptions, s.143 advertisement, s.144 negotiation, any s.145 public offer at no more than net salvage value, and s.146 notice. An offer or an incomplete transfer leaves the applicable next step open. Level-of-service complaints and final-offer arbitration stay OPEN (OPEN-REG-8).
@@ -1773 +1773,3 @@
-- **Abandonment, OFA and railbanking.** §10903 abandonment and §10904 OFA are actions for §25.8, admissible only under their rows. Railbanking semantics are OPEN-REG-7 (was B5 OPEN-7). Class exemptions certifying no local traffic for two or more years (49 CFR 1152.50) are cited from R5 §9, with search mechanics unverified.
+- **FACT / DESIGN · US branch lines (49 U.S.C. §§10903–10904, 16 U.S.C. §1247(d), 49 CFR §§1152.27 and 1152.29).** Distinguish abandonment authorization and consummation, discontinuance, OFA subsidy or sale, and interim trail use. Record the applicable deadlines and barriers, sponsor and carrier agreement state, reactivation condition, and evidence of the actual transition. An expired authority or a CITU/NITU without an agreement stays separately typed. Class-exemption admission under §1152.50 needs its own complete premises (OPEN-REG-7).
+- **FACT / DESIGN · Mexican concession lifecycle (LRSF arts. 14, 18, 20–21).** Distinguish assignment authorization, operative term, termination and handback. Value a covered asset subject to reversion with the documented operating-condition obligation and zero disposal proceeds to the concessionaire. Consider eligible movable equipment under its own terms, including applicable government purchase preference. Rights continuation, extensions, surviving obligations and any exception require the operative title and instruments.
+- **DESIGN · Branch-state fixtures.** Compare a US authorization with an open OFA or trail-use branch and a later consummation. Exercise a Canadian offer or transfer that changes the disposition and a Mexican covered bridge whose handback falls inside the continuation horizon. A permit-to-cash or free-salvage mutant must fail.
@@ -1921 +1923 @@
-| OPEN-REG-7 (was B5 OPEN-7) | Railbanking and OFA mechanics as action semantics | Rule Book + AFE | Read 16 U.S.C. 1247(d) and 49 U.S.C. 10904 | Actions disabled |
+| OPEN-REG-7 (was B5 OPEN-7) | Branch-exit docket, title, exemption and completion fixtures | Rule Book + AFE | Register primary instruments under §26.6–26.7 and rehearse the dated transitions on public dockets and synthetic cases | Show the supported next step and date. Leave any transition with unresolved premises unranked. |
```

## 6. Recheck the operative instruments when an approved commercial draft is released

**Analysis.** The frozen Rule Book bundle is essential for replay. The same bundle can become stale after drafting and before a real send. A court stay, revised order, or corrected effective date can arrive during the approval window even when the draft’s expiry, evidence color, and belief revision pass §29.7. Conversely, silently switching the instrument can change the offer a person approved. Keep the historical bundle and bind a current preflight receipt to it. A changed dispositive premise requires a new draft and applicable approval. The last send-admission check should compare the current authorized register revision, using the existing §29 fence. The system can verify its reviewed docket cursor. It cannot certify that every external event has already reached it.

This is a §29.7 handoff for a future authorized connector. The current real-world envelope remains R3 under OD-02 and ID-20.

```diff
diff --git a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -1675 +1675 @@
-- **DESIGN · One receipt per action.** One bundle is frozen per action, and the same receipt is used by Tariff (§22.8), Train Order (§24.1 item 8) and the release check. §29 still owns the release check and authority receipt.
+- **DESIGN · Draft bundle and release preflight.** Freeze the Rule Book bundle per action for Tariff (§22.8), Train Order (§24.1 item 8) and replay. Where §29 permits a release, preflight re-resolves the action and its covered performance dates under the current authorized register cut. Bind the preflight to the frozen draft digest, current register revision, reviewed docket cursor and dispositive predicate results. Stale or unresolved premises suspend send admission. A material change to authority, scope, conditions or price basis requires a new draft and applicable approval. §29.7 rechecks the register revision at durable send admission and owns its authority receipt.
@@ -1893 +1893 @@
-| PO-REG-2 (new, C-B5-04) | The resolved law status and valid interval decide operation; fixtures pass for an operative rule with proposed repeal, a vacated rule with remand pending, and §11102(c)'s two branches | Fixture suite, plus overlapping interim and final rate orders, a stayed order, a later correction visible only at a later cut, and a site-specific approval offered for the wrong movement |
+| PO-REG-2 (new, C-B5-04) | Operative status and valid interval determine application. Historical replay uses the frozen cut. Release preflight binds a current resolved bundle to the draft under §29 | Keep proposed-repeal, vacatur, two-branch, interim/final, correction and scope-mismatch fixtures. Deliver a material stay after approval and again between preflight and durable send admission. Both cases block the old draft and preserve its historical replay. |
```

## 7. Compute Canadian grain exposure from eligible movements and charge items

**Analysis.** The MRE formula and payout steps are already in the plan. The missing step is determining which movement, distances, tonnes, and charge items feed them. CTA §147 scopes the carrier, commodity and movement. §150(3)–(5) distinguishes reductions, excluded revenue items, dispatch payments that cannot reduce statutory revenue, and adjustments requiring an Agency determination. The same car movement can produce freight revenue, demurrage, and an incentive. Routing all three through gross sales can flip a simulated program’s payout tier. Also keep §149’s applicable single-car branch tariff restriction as an independent pricing predicate. A payout model cannot establish that a proposed rate is lawful. [Canada Transportation Act, §§147–151](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/fulltext.html)

The fixture also conflates the published and computed amounts. The CTA release states C$133,012. The regulator’s annual report gives a total of C$2,793,262. Applying 5% to the displayed excess yields C$133,012.50 and C$2,793,262.50. I could not retrieve the underlying order, so the exact payable amount and its rounding basis remain open. That does not prevent testing the formula to the cent and recording parity on the published fields. [CTA 2024–2025 release](https://www.canada.ca/en/transportation-agency/news/2025/12/maximum-grain-revenue-entitlements-for-crop-year-202420250.html) · [CTA 2025–2026 annual report](https://www.canada.ca/content/dam/cta-otc/about-us/documents/corporate-reports/annual-reports/cta_rapport_annual_report_2025_26_en.pdf)

```diff
diff --git a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -1762 +1762,3 @@
-  - **DESIGN · Engine.** Reproduce CTA's published 2024–25 eligible revenue, entitlement and payout from their inputs (PO-REG-4, was B5 PO-MONEY-5; GB-REG-1). Recompute the entitlement with scenario volume and distance, and send separate forecast liability, determination and cash timing to Paymaster (pack part 14, §23.8). Test at the entitlement, at exactly 1% excess, and just above 1%.
+  - **DESIGN · Movement and charge basis.** Resolve statutory carrier, grain, route and export eligibility under s.147. Build entitlement volume and haul inputs and the crop-year revenue bridge on their declared bases. Classify each charge or adjustment under s.150(3)–(5), preserving Agency-dependent characterizations and gaps. An unresolved material classification yields a conditional range. Tariff also evaluates applicable s.149 single-car rate and publication predicates independently of MRE.
+  - **DESIGN · Engine.** Reproduce the available CTA 2024–25 figures on their published basis (PO-REG-4, GB-REG-1). Recompute scenario entitlement from eligible tonnes, haul distance and the dated index. Send forecast liability, official determination and actual cash on their separate clocks to Paymaster (§23.8). Test at entitlement, exactly 1% excess and just above 1%.
+  - **DESIGN · Evidence.** Keep published values and their precision, computed payout and arithmetic basis, and the amount due under the order as three fields. An unavailable order leaves the due amount unverified.
@@ -1853 +1855 @@
-| T-ECON-13 (part 2 of 2; ID owned by §22; was B5 T-013) known answers (MRE, interswitching) | Engine correctness | Reproduction to rounding, including the payout (CPKC 2024–25: excess C$2,660,250, 5% penalty C$133,012.50) and interswitching eligibility before rate | The oracle is the regulator's own published output; the tier boundary (exactly 1% and just above) and an s.129 exclusion must change the result; the affected pricing and posting consumers are exercised too | M1, public |
+| T-ECON-13 (part 2 of 2; ID owned by §22; was B5 T-013) known answers (MRE, interswitching) | Engine correctness | Match pinned CTA published values on their own basis, check the statutory formula at exact precision, and require interswitching eligibility before rate execution | Exercise s.147 scope, s.150 revenue classification, payout tier, s.129 exclusion and the §22/§23 consumers. Record the public C$133,012 and the formula C$133,012.50 separately for the CPKC case. | M1, public |
@@ -1871 +1873 @@
-- **Known-answer use.** PO-REG-4 recomputes both determinations from CTA's published A–F inputs, and the payout from the regulation.
+- **Known-answer use.** PO-REG-4 recomputes both entitlements when the A–F inputs are pinned. The annual report prints a C$2,793,262 total for CPKC. The release, formula and order carry separate receipts. Confirm the order and its rounding basis before certifying the amount due.
@@ -1895 +1897 @@
-| PO-REG-4 (was B5 PO-MONEY-5) | The MRE engine reproduces CTA's 2024–25 CN and CPKC determinations from published A–F, and the SOR/2001-207 payout (excess, tier and penalty) | Known answer (T-ECON-13); tier cases at the entitlement, exactly 1% excess and just above 1%; a volume-and-distance change that moves the entitlement; Tariff and Paymaster consumers exercised |
+| PO-REG-4 (was B5 PO-MONEY-5) | The MRE engine resolves eligible movements and charge lines, reproduces entitlements with pinned A–F and computes the statutory payout | T-ECON-13 plus a mixed invoice: included linehaul, evidenced excluded demurrage, rebate and dispatch with distinct statutory treatment. Preserve the volume-and-distance and tier tests. A gross-invoice-total mutant must fail in Tariff and Paymaster. |
```

## 8. Gate each public commercial output on the engines it actually uses

**Analysis.** §22.10 lists US URCS, Canadian MRE, and Canadian interswitching as prerequisites for any public output, including a Mexican instrument pack. §22.15 would also refuse a prospecting evidence pack whose decision-evidence gate has not passed, despite §22.10 expressly delivering that pack before lift qualification. This can hold back the entire M2 wedge over an unrelated engine or a sample of facility transitions. B8 §4.3 gives each product its own evidence gate, and CF-05 scopes qualification to the claim. Extend the same dependency check down to the artifact and its material fields. For example, a comparison that uses Canadian interswitching needs that receipt, while a published Mexican instrument reference carries its own evidence and any gap in the payable rate.

Keep all the existing gates. §40’s mirrored rows at 12992–12993 and the WP-40 acceptance criterion should point to these scoped rules. The mutation test should fail a bundle that fills a missing result from an unrelated green gate.

```diff
diff --git a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -382 +382 @@
-- Gate on engine correctness: GATE-ECON-4 (was B5 GATE-T13, US part) plus PO-REG-4/5 (§26) before any output is public.
+- **DESIGN · Gate by material dependency.** Each rendered output declares its jurisdiction, artifact kind, version and required receipts. Published instrument evidence needs admitted source and scope receipts. An itemized computation needs its charge authority and applicable GATE-ECON-5 engine fixtures. A US R/VC result uses GATE-ECON-4. Canadian interswitching and MRE outputs use their respective PO-REG-5 and PO-REG-4 receipts under GATE-REG-2. A missing dependent field stays visibly unavailable. A comparison whose conclusion depends on it stays unqualified.
@@ -480 +480 @@
-| G-ECON-9 (new, B8 §4.3) | A public-product output whose engine or decision-evidence gate has not passed | Watermark `unqualified`; refuse release |
+| G-ECON-9 (new, B8 §4.3) | A computed or decision-qualified claim lacks one of its required receipts | Withhold that claim and retain independently admitted records and evidence packs under CF-05 and MF-10. Test a valid MX instrument pack with failed US URCS, a blocked R/VC field, and a prospect pack with no qualified service lift. |
@@ -505 +505 @@
-| GATE-ECON-4 (was B5 GATE-T13, US part) | URCS known-answer reproductions pass before any public tariff or regulatory output | M1 |
+| GATE-ECON-4 (was B5 GATE-T13, US part) | URCS known-answer reproductions pass before a public URCS reproduction or a conclusion that uses it | M1 |
@@ -1904 +1904 @@
-| GATE-REG-2 (regulatory half of B5 GATE-T13) | MRE and interswitching known answers pass, including the payout-tier and eligibility boundaries of PO-REG-4 and -5 and their pricing and posting consumers, before any public regulatory-intelligence output (E068 via B5) | M1–M2 |
+| GATE-REG-2 (regulatory half of B5 GATE-T13) | Record separate PO-REG-4 MRE and PO-REG-5 interswitching dispositions, including payout-tier and eligibility boundaries and applicable pricing/posting consumers. Require each passing disposition for any output that uses that engine (E068 via B5). | M1–M2 |
```

## 9. Require decision-specific evidence before using own-activity costs

**Analysis.** §22.2 says C2 ends at 0.5 utilization. §22.4.1 allows an audited gray zone through 0.7. G-ECON-1 only refuses above 0.7. PO-ECON-3 already contains the low-load counterexample: a missed connection or a new crew start can create a material discrete cost even while every resource is lightly loaded. Thus a gate that checks utilization alone admits the exact mutant the proof obligation requires it to reject.

Keep the existing thresholds as escalation defaults, and require a concrete admissibility receipt below them. The cheapest receipt is a checked separability witness. Where that is unavailable, reuse a registered comparison to C3 for the same intervention support, with an error allowance smaller than the decision margin. This preserves DR-5 and CF-08, leaves C2 arithmetic available as a diagnostic, and gives KILL-ECON-1 a viable fast path.

```diff
diff --git a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -55 +55 @@
-| H-003 own-activity costing (ABC) | **Refuted** as a decision model; becomes rung C2 (B5 §8) | C2 is valid only where every touched ρ_window ≤ 0.5 |
+| H-003 own-activity costing (ABC) | **Refuted** as a general decision model; becomes rung C2 (B5 §8) | Decision use follows the scoped admission rule in §22.4.1 and G-ECON-1. |
@@ -131 +131 @@
-| **C2** own activity | The movement's own simulated activity × C1 | Uncongested resources: every touched ρ_window ≤ 0.5 | Anything touching ρ_window > 0.7 (G-ECON-1) | ≤ simulator calibration color |
+| **C2** own activity | The movement's own simulated activity × C1 | Decision use within a checked separable scope or supported C3-equivalence envelope | Above ρ_window 0.7, or missing or out-of-scope admission (G-ECON-1) | ≤ simulator calibration color |
@@ -137 +137 @@
-The band 0.5 < ρ_window ≤ 0.7 is a gray zone. C2 is admissible there only when a C3 audit on the same resource class shows C2 within its band (GATE-ECON-1 fixture), else the card escalates to C3. ρ_window is utilization per resource × direction × time window, never daily average, because a siding 60% utilized on the day can be full in its four-hour directional peak (EV-005, DR:262).
+**DESIGN · C2 admission.** Measure utilization per resource × direction × time window (EV-005, DR:262). At all touched ρ_window ≤ 0.5, require a checked separability witness or a scoped C3 audit. In the band 0.5 < ρ_window ≤ 0.7, require a scoped C3 audit. The audit pins the plan, resource/window set, load range, perturbation and reachable crew, connection and fleet thresholds. Its error allowance must preserve the current decision margin. An unknown resource load, threshold crossing or out-of-scope query escalates to C3 or a DR-5 admitted bound. Standalone C2 components remain available for explanation.
@@ -471 +471 @@
-| G-ECON-1 (was B5 G-MONEY-1) | A decision touches a resource with ρ_window > 0.7 using a level below C3, with no admitted bounded approximation | Refuse the card |
+| G-ECON-1 (was B5 G-MONEY-1) | C2 used to rank a decision without §22.4.1 admission, or a congested decision lacks C3 or an admitted DR-5 bound | Escalate or return a typed unresolved decision. PO-ECON-3 must reject the low-load missed-connection and discrete-crew-start mutants through the same card path. |
```

## 10. Correct the Mexican competition authority and seed the documented docket

**Analysis.** The plan attributes the February 2026 preliminary competition action to ATTRAPI. The DOF extract identifies the Investigating Authority of the Comisión Nacional Antimonopolio (CNA) as issuer in IEBC-003-2023. The full public preliminary opinion describes CNA’s role in determining absence of effective competition for art. 36. The October 2025 transition notice dates installation of the new Pleno and resumption of the suspended proceedings. The primary documents support a dated authority row and a real preliminary-docket fixture. I did not locate a final dispositive order for this docket. [DOF preliminary extract](https://sidof.segob.gob.mx/notas/docFuente/5779467) · [CNA public preliminary opinion](https://www.antimonopolio.gob.mx/Micrositios/wp-content/uploads/2026/02/IEBC-003-2023-Dictamen-Preliminar-VP.pdf) · [DOF transition notice](https://dof.gob.mx/abrirPDF.php?anio=2025&archivo=27102025-MAT.pdf&repo=)

The technical distinction matters in Roadbed. A CNA preliminary finding, a qualifying competition determination under art. 36, an ATTRAPI instrument establishing a right and fixing conditions, and an art. 47 tariff-regulation instrument lead to different products. Art. 36’s length accounting also expressly includes kilometers of rights in the original title. Preserve separate ledgers for title rights and candidate additions so the fixture can detect that omission. [LRSF, arts. 36, 36 Bis and 47](https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf)

```diff
diff --git a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -1698 +1698 @@
-| Ley Reglamentaria del Servicio Ferroviario (arts. 35, 36, 36 Bis, 36 Ter, 46, 47 last amended 2025-07-16; latest reform DOF 2025-11-14, art. 5 only) | `InForce` | ATTRAPI February 2026 preliminary competition-related action: `PreliminaryAction`, not a final nationwide access order | E071; DR:54, DR:274; LRSF texto vigente read round 1 (diputados.gob.mx) |
+| Ley Reglamentaria del Servicio Ferroviario (arts. 35, 36, 36 Bis, 36 Ter, 46 and 47) | `InForce` | IEBC-003-2023: CNA Investigating Authority preliminary opinion issued 2026-02-03, extract published 2026-02-05. Register as `PreliminaryAction`. | E071; [LRSF](https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf); [DOF preliminary extract](https://sidof.segob.gob.mx/notas/docFuente/5779467) |
@@ -1719,2 +1719,2 @@
-- **Mexico (FACT / DESIGN).** The network is public property operated through concessions and assignments, which are Rights objects in Roadbed (E070). **FACT** (LRSF texto vigente, read round 1): art. 35 requires concessionaires and assignees to provide each other interconnection, haulage and terminal services for an agreed fee, with the Agency setting terms if they do not agree within 60 days. Art. 36 makes trackage rights mandatory when (i) stipulated in the concession or assignment title, (ii) agreed by the parties, or (iii) established by the Agency after "the authority empowered in matters of economic competition" determines an absence of effective competition "en un trayecto o ruta determinado". Every such right must state the track, products, length and origin and destination points, and a concessionaire's total trackage rights may not exceed the length of its own concessioned track. Art. 36 Bis has the Agency fix conditions and fees within 30 days after that competition resolution. The law names no competition body; which body currently holds that role is OPEN-REG-6.
-  - **DESIGN.** Distinguish the applicable interconnection arrangement, a right in a title, one established by agreement, and one established by Agency action following a route-specific competition determination. A preliminary case enters a hypothetical branch only: the February 2026 preliminary action is a `PreliminaryAction` docket record (DR:274; E071; DR:54). A loadable Roadbed right carries the operative title, agreement or order, grantee and host, track, products, endpoints, length, effectivity and scope restrictions; title amendments and the statutory length constraint are verified before a new right is admitted. In the synthetic fixture, an order admitting one commodity on one named relation leaves a second commodity or relation unresolved or outside scope.
+- **Mexico (FACT / DESIGN).** The network is public property operated through concessions and assignments (E070). Under LRSF art. 35, interconnection, haulage and terminal service terms are agreed or set by the Agency if the parties fail to agree within 60 calendar days. Art. 36 covers rights in a title, by mutual agreement, or established by the Agency after an applicable route-specific competition determination. Rights specify track, products, length and endpoints. Check the length limitation including kilometers in the initial title. Art. 36 Bis gives the Agency 30 calendar days from the competition resolution to hear the parties and set conditions and compensation. The CNA opinion for IEBC-003-2023 identifies CNA's competition role. Bind the authority and transition to the dated instruments.
+  - **DESIGN.** Preserve the historical COFECE docket and CNA succession. Keep preliminary opinion, qualifying final finding, scoped ATTRAPI right and art. 47 tariff instrument as distinct records. A hypothetical branch can simulate the preliminary proposals. Loading a right into Roadbed requires its operative title, agreement or order, parties, track, products, endpoints, length and dates. Test the actual preliminary record, a synthetic final finding awaiting the operative access instrument, an order valid for one product, and a title whose initial rights consume part of the statutory length limit.
@@ -1768 +1768 @@
-  - Concession duty, PTU profit sharing and implementation evidence are OPEN-REG-6 (was B5 OPEN-5), together with which body currently acts as the competition authority on trackage rights. Passenger use of freight concession corridors is a regime path: ATTRAPI's 2026–2030 program calls for more than 3,000 km of passenger lines, and federal policy contemplates passenger operations on freight concession corridors (DR:214).
+  - Concession duty, PTU profit sharing and instrument-specific implementation evidence are OPEN-REG-6 (was B5 OPEN-5). Passenger use of freight concession corridors remains a regime path (DR:214).
@@ -1920 +1920 @@
-| OPEN-REG-6 (was B5 OPEN-5) | Mexican concession duty, PTU, operative tariffs and catalogs, which body currently acts as "the authority empowered in matters of economic competition", and final access orders for specific cases | Rule Book with Roadbed and Tariff | Register primary Spanish instruments; test a title right, a product outside its scope, a competition finding awaiting an order, and an effective tariff supersession | Dated public instrument evidence and bounded decision economics; MXN certification follows GATE-FA-3 |
+| OPEN-REG-6 (was B5 OPEN-5) | Mexican concession duty, PTU, operative tariffs and catalogs, final findings and implementation orders by route and product | Rule Book with Roadbed and Tariff | Register the CNA succession and IEBC-003-2023 from the DOF. Verify finality, scope and effectivity in each actual instrument. Test title rights, an out-of-scope product, a finding awaiting an order and effective tariff supersession. | Dated public instrument evidence and bounded decision economics. MXN certification follows GATE-FA-3. |
```

## 11. Separate scenario coverage from probability and equilibrium claims

**Analysis.** §24 makes mean and quantile fields mandatory, and its branch type requires a point weight. But §22.7 deliberately permits large response sets whose probabilities are unidentified. Giving three shocks equal weights because three were enumerated can change expected value, CVaR, and the study-buy decision. A scenario campaign needs both a common support digest and an explicit description of what the weights mean. Elicited weights can still power a labelled conditional decision. With support alone, report feasible bounds, reversals, and worst-case regret. Whole-set conclusions depend on coverage of the admissible set.

Round 1 also retained “converged from tested starts” as a condition for a point ranking. Residuals show that the tested iterates satisfy the equilibrium equations to a tolerance. All registered starts can converge to the same solution while another feasible basin exists. Conversely, a bounded set with two equilibria can still yield an invariant ranking. Keep the convergence census and use the round-one joint-set decision test as the admission rule. This applies C-B5-02 without treating a solver diagnostic as evidence of equilibrium selection.

```diff
diff --git a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -1076,2 +1076,2 @@
-pub struct RegimeBranch { pub regime: RegimeId, pub status: RegimeStatusSnapshot, pub weight: Estimate<Ratio>,
-                          pub best_alt: AltId }        // a hypothetical regime enters only as a weighted branch (RegimeBasis::Hypothetical, §26.3; G-REG-1)
+pub struct RegimeBranch { pub regime: RegimeId, pub status: RegimeStatusSnapshot, pub weighting: WeightingRef,
+                          pub best_alt: Option<AltId> } // hypothetical branches retain their §26.3 basis and feasibility disposition
@@ -1121 +1121 @@
-pub struct ScenarioSet { pub index_version: u32, pub draws: Vec<(ScenarioId, ScenarioIndex, Weight)>, pub digest: Blake3 }
+pub struct ScenarioSet { pub index_version: u32, pub draws: Vec<(ScenarioId, ScenarioIndex)>, pub weighting: Weighting, pub digest: Blake3 }
@@ -1130 +1130,2 @@
-- **Each path is a registered generator** with provenance, version and color. Regime paths reference `RegimeVersion` branches (§26.3); their weights are elicited, docket-informed priors with color `Estimated` (B5 §9.9).
+- **DESIGN · Scenario support and weights.** Each path is a registered generator with provenance, version and color. Bind `Weighting` to the same scenario digest. Admit a named probability law, an explicitly elicited law or family of laws, or support-only coverage. Tag docket-informed priors `Estimated`. Mean, quantiles, CVaR, EVSI and a probabilistic flip rate name the admitted weighting basis, or remain unavailable. Support-only evaluation returns bounds, reversals and worst-case regret. Bootstrap selection stability is conditional on a resampling design that represents the registered draws.
+- **DESIGN · Weighting fixture.** Split one scenario into identical copies. Under a probability law split its mass among the copies. Under support-only evaluation deduplicate their meaning. Rankings and bounds must be invariant. A model that assigns equal probability per row as a fallback must fail.
@@ -1143 +1144 @@
-- **Equilibrium (DESIGN).** A point ranking needs `ConvergedFromTestedStarts` with a residual bound (§22.7). With `MultipleFixedPoints`, `Oscillating` or `Unresolved` (A-ECON-4), demand-induced value is carried into the decision interval, and a robust choice is reported only over the bounded joint response and equilibrium set; otherwise the card shows the witness or the unresolved interval and makes no point ranking (PO-ECON-9).
+- **Equilibrium (DESIGN).** Retain start and residual diagnostics from §22.7. A robust choice requires a bound on decision differences and requirements over the joint response and reachable equilibrium set, or an explicit selection mechanism with its own evidence scope. Report a model-conditional ranking under an assumed selection law. PO-ECON-9 exercises both a hidden basin reversing the result even though the tested starts converge, and multiple bounded equilibria that all preserve the same choice.
```

The valuation payload from revision 3 should encode these fields as conditional on the weighting receipt. §25 should use the same contract when computing CVaR or drawing a bootstrap sample. Confirmatory scenario counts should remain distinct from the number of rows used to cover a sensitivity set.

## 12. Require a nonempty compatible set before certifying identification

**Analysis.** §21 requires a certified outer bound or an equivalent-pair witness. It does not require a witness that the compatible set is inhabited. A solver can prove that no admissible state violates a tolerance simply because conflicting evidence makes the set empty. A timeout with no feasible incumbent is another distinct case. Conversely, an exhaustive proof that one model is incompatible can legitimately narrow the union when another model has a verified state. Give these three outcomes distinct dispositions before testing the width or ranking.

The permanent counterexample is a one-dimensional observation with one admitted row requiring \(x=0\) and another requiring \(x=1\), with tolerances too small for overlap. An “every feasible state agrees” check succeeds vacuously. Also preserve model-by-model ranges. A positive-width convex hull can be useful on the card, while its interior can contain values attained by no admissible model. This extends C-B4-01 and can run before expensive fitting.

```diff
diff --git a/planning/drafts/D4_testtrack_yardcheck.md b/planning/drafts/D4_testtrack_yardcheck.md
--- a/planning/drafts/D4_testtrack_yardcheck.md
+++ b/planning/drafts/D4_testtrack_yardcheck.md
@@ -659,3 +659,4 @@
     pub model: ModelFormId,
     pub feasible_range: Option<QuantityBounds>,
+    pub compatibility: CompatibilityReceipt, // Feasible(witness), ProvenEmpty(certificate), or Unresolved
     pub rank_and_scale: Option<RankDiagnostics>,
@@ -846,7 +847,7 @@
-3. **DESIGN** · Union the feasible ranges over admissible forms. Compute the pairwise difference in decision value and
-   binding requirements over the same configurations. An invariant action can be supported even if some coordinates vary.
-   If two indistinguishable configurations reverse a decision, surface the decision interval or an identified aggregate,
-   record the witness and refuse a point recommendation at that resolution.
-4. **DESIGN** · Classify likelihood identification against the requested tolerance. Use `Partial` for a supported but
-   insufficient range, `Unidentified` when witnesses show a structural ambiguity at the requested scope, and `Unresolved`
-   for inadequate analysis. Evaluate an allowed rollup with the same procedure.
+3. **DESIGN** · Check a feasible state against all admitted observation operators before certifying identification or a
+   decision. Carry a proof for each excluded empty form. An unresolved form remains in the certification scope, with any
+   checked outer bound. If every form is incompatible, return `Unresolved` with a scoped conflict InvestigationCase.
+   Preserve per-form ranges and compute paired decision differences and requirement checks on the same states. Label any
+   enclosing display interval. Return a reversal witness and a supported aggregate or range when the ranking varies.
+4. **DESIGN** · Classify against tolerance: `Partial` for an insufficient supported range, `Unidentified` for demonstrated
+   structural ambiguity, and `Unresolved` for inadequate analysis or incompatible evidence. Use the same checks for any rollup.
@@ -1188 +1189 @@
-| PO-YC-3 (was B4 PO-B4-07, amended) | **DESIGN** · Prior contraction alone grants no identification. Refuse shared shares and reversing point decisions with a precise alternative. | Permanent C-B4-01 fixtures, positive controls, and regenerated likelihood witness under the registered tolerance. |
+| PO-YC-3 (was B4 PO-B4-07, amended) | **DESIGN** · Identification requires a compatible witness, checked bounds and the registered model scope. Refuse unsupported shared shares and reversing point decisions. | Keep both permanent C-B4-01 fixtures and positive controls. Add disjoint exact observations, one empty and one feasible model, and an unexplored model after timeout. Vacuous-certification and timeout-as-empty mutants must fail. |
```

## 13. Make the financial variance bridge work on signed and sparse traffic

**Analysis.** §23.9 specifies LMDI as exact and order-independent without a domain. Its logarithmic terms need positive inputs, with defined limits for certain zeros. This plan explicitly includes incentive contra-revenue, property disposals, and new or lost traffic. A lane with no prior-period volume has no observed prior unit price. Substituting a small positive amount makes the reported price effect depend on that arbitrary choice. Dropping the lane can make a board miss a franchise loss.

Retain LMDI on its supported domain and add explicit entry, exit, sign-change and contra-revenue contributions. Keep the meaning of each adjustment and make the displayed bridge total reproduce the base and comparison statements exactly. An undefined OR denominator receives a typed result while the underlying cash and revenue figures remain usable.

```diff
diff --git a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -813 +813 @@
-- Variance bridges (revenue quality, OR walk) use the log-mean Divisia index, which is exact and order-independent (PO-FA-9, the pattern of mining PO-PUSH-10).
+- **DESIGN · Variance bridges.** Apply log-mean Divisia to matched cells with a defined positive-factor or documented limit case. Carry lane entry and exit, sign changes, contra-revenue and nonrecurring items as named signed contributions whenever a factor comparison is undefined. Use the existing variant registry to keep each amount in exactly one contribution. A zero or inadmissible OR denominator yields an undefined ratio and the underlying extensive amounts. Assign display rounding by one versioned rule so the rendered bridge closes exactly (PO-FA-9).
@@ -971 +971 @@
-| PO-FA-9 (mining PO-PUSH-10 pattern) | LMDI bridges sum exactly and are order-independent | Property tests over permutations |
+| PO-FA-9 (mining PO-PUSH-10 pattern) | The positive-domain LMDI layers and named signed contributions conserve the displayed change and are independent of input order | Permute cells, add a new and a lost lane, reverse a revenue sign, include contra-revenue and exhaust an OR denominator. Epsilon-imputation and dropped-cell mutants must fail. |
```

## 14. Make the terminal-value agreement receipt acyclic

**Analysis.** The Rust sketch embeds `RankAgreement` in `TerminalValueBasis` and embeds `TerminalValueBasis` in `RankAgreement`. Both fields are by value, so the types have infinite size. Boxing the recursive field would allow a replacement proxy to nominate another replacement proxy as its reference, which §28.4’s admission rule cannot accept. Give the reference basis its own two-case type, and keep the proxy as a consumer of a reference receipt. This preserves ID-19 and makes the invalid comparison unrepresentable. §35.2 can place the two shared types with the existing terminal receipt.

```diff
diff --git a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -1461,11 +1461,13 @@
-pub enum TerminalValueBasis {                             // which §28.4 path a receipt used; AFE's label, not a second estimator
+pub enum TerminalReferenceBasis {                         // shared §28.4 receipt contract
     ProductiveContinuation { handover: HandoverPolicyRef, extension_years: u16 },   // the reference (§28.4 item 1)
     RealizableProceeds { market: DisposalMarketRef },     // net realizable, inside the same estimator (§28.4 item 2)
-    ConditionAdjustedReplacementProxy { agreement: RankAgreement },                 // screening; scored only under §28.4 item 4
 }
-pub struct RankAgreement { pub reference: TerminalValueBasis /* Continuation or Proceeds */, pub kendall_tau: Ratio,
+pub enum TerminalValueBasis {
+    Reference(TerminalReferenceBasis),
+    ConditionAdjustedReplacementProxy { agreement: RankAgreement },
+}
+pub struct RankAgreement { pub reference: TerminalReferenceReceiptRef, pub kendall_tau: Ratio,
                            pub top1_agrees: bool, pub cases: u32,
                            pub decision_margin_preserved: bool,   // §28.4 item 4(c): the error bound preserves the shortlist and margin
                            pub held_out_challenge: EvidenceRef }  // decision-critical challenge cases, including both foils
-// AFE consumes the paired `TerminalValueReceiptRef` and its incremental decomposition (§24.3 `TerminalReport`).
-// The shared receipt type belongs in a lower pure value contract (placement is §35.2's call), so AFE need not depend on the arena.
+// AFE consumes the paired §28.4 receipt and its incremental decomposition (§24.3).
+// §35.2 places the schema in the lower pure value contract. Test that a reference receipt rejects a proxy,
```