# Round 7 integration log: I4 (D7: §22 Tariff, §23 Paymaster, §24 Train Order, §25 AFE, §26 Rule Book)

Integrator I4 (n = 4), 2026-11-28. Source: the external GPT-family deep review, `FRANKEN_RAILROADS_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md` (cited "DR <item>"). I followed R7_common.md and R7_contract.md. The only draft edited was `drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md`, and only with the Edit tool. D7 grew from 3,341 lines to 3,896. A backup of the r7 starting state is in the scratchpad (`r7/i4/D7_r7_start.md`). Every edit is marked "r7 (DR <item>)" and keeps a short "was" note where the old meaning matters.

Two verification subagents ran under the verbatim rules: LFT and SCJN, and AASB 7, PCAOB and FAF. I read the US law myself. No subagent edited D7.

## 1. Verdict counts

- **Wholeheartedly agree: 21.** EX-03, EX-05, E04, E05, E06, E07, E09, E10, P-03, P-05, P-06, P-07, P-09, P-10, P-11, A-01, A-02, A-03, A-04, A-05, and §9 item 3.
- **Somewhat agree (adopted with corrections): 6.** EX-01, EX-06, E13, E14, P-01, P-08.
- **Disagree: 0.** Some sub-claims were rejected or narrowed; each is stated in its row below.

## 2. Items

| ID | Decision | What changed (D7) | Reason (calculation or source) |
|---|---|---|---|
| EX-06 value claimant and financing basis | Somewhat | §23.4.1 "Whose value, on which basis": `ValueBasis { target, method, eligible_cash, financing_tax, discount_kernel, bridge }`, `ValueTarget`, `ValuationMethod` (APV is a method, not a claimant), `EligibleCashRule`, `FinancingMechanism`, `CashFamily`, `ValueBasisRef`, and the eligible-cash-view bullet. §25.1 item 8 and §25.9 declare it on every capital card. New G-FA-10 and PO-FA-12 | 100 − 105/1.10 = 50/11 ≈ 4.545 (exact Fraction; the continuous β = ln 1.1 gives the same), and a matched 5% kernel gives 0. **Correction:** identical financing cash cancels in paired differences, so this is not a general observed exploit. Policy-dependent facility draws (§25.7 liquidity floor) do not cancel, and G-FA-10 covers them. v1 K-EV keeps the spine meaning as `ScenarioCashUtility` (ruled ID-58 (d)) |
| E04 Δhazard × consequence | Wholeheartedly | §25.1 item 6 rewritten: paired discounted network loss plus incremental cash governs, and the product is an admitted screen only with a decision-preserving error bound. G-CAP-6 amended; PO-CAP-9 added | e^−0.1 − e^−0.2 = 0.0861067, an error of 16.1% against Δh = 0.1. The low-hazard case (0.002 against 0.001) gives 0.000998501, an error of 0.15%. Discounted first-failure loss with c = 100 and r = 0.10 is 17.2788 against 9.0635, a difference of 8.2153 against Δh·c = 10. D6 states no product (I3, CO7-I3-4 (d)) |
| E05 valuation bundles and commitment groups | Wholeheartedly | §25.3: `ValuationBundle` (was `ForcedBundle`), `EnablementGraph`, `CommitmentGroup`, `CommitmentBasis` and `CommitmentGroupId`. `AfeRecord.valuation` and `.commitment` replace `.bundle`. Benefit timing follows the `EnablementGraph`. New design block "Valuing together is not committing together". The Selected-program and Proof bullets, §25.5 step 2 and G-CAP-10 are rewritten; PO-CAP-10 added | Commit both: −1 − 5 + ½·12 = 0. Staged: −1 − 0.2 + ½·(12 − 5) = 2.3. A plus study without B: −1.2. The blanket G-CAP-10 refused exactly the policy that §25.7's recourse finds. I5 already applied the `capital.cycle/1` consumer |
| E06 native-unit flip boundary | Wholeheartedly | §24.3 `FlipBoundary { axis, direction, tie, kind, domain, bound, witness }` replaces `FlipCondition`, with `StressAxisRef`, `AxisUnit`, `AxisValue`, `CrossingDirection`, `TieConvention`, `FlipKind` (§9.3's three kinds) and `FlipWitness`. `DecisionCard.flips` and `InformationOption.flips_if` are retyped. §22.3 "What would flip it" names native-unit boundaries. PO-DEC-9 added and G-DEC-12 added | Direct schema contradiction with D2 §9.3 and PO-EPI-11. I followed I1's D2 text as the semantic authority. D2's `FlipWitnessRef` addresses a whole `FlipBoundary`, so the witness field is a `FlipWitness` value |
| E07 bounds-only results | Wholeheartedly | `TerminalReport.paired: PairedAmounts` (D8 §28.7). `TerminalDiagnostic` is a struct of two `DiagnosticStatus` fields. `ValueDecomp` fields are `AmountResult<Money>` under a `DecompAggregate`. `DecisionCard.value_decomp` is optional per alternative, and so is `PortfolioEval.decomp`. §25's `UnresolvedReason` is renamed `CoverageGapReason` to free D9's frr-core name. New design block, PO-DEC-10 and G-DEC-12 | A bounds-only receipt could not render without fabricated points. D9 §32.2's `AmountResult` is used, not redefined |
| E09 decomposition semantics | Wholeheartedly | `ValueDecomp { basis: AttributionBasis, identification, aggregate, total, …, interaction }`, plus `AttributionBasis { baseline, intervention_graph, convention, interaction }` (the contract's shape), `AttributionConvention` and `InteractionTreatment`. PO-DEC-5 amended | V(a,b) = ab: order (a, b) gives (0, 1), order (b, a) gives (1, 0) to the labels, Shapley gives ½ and ½, and main effects give 0 and 0 with an interaction of 1. "Sums exactly" holds for every split, so it was no semantic constraint |
| E10 frozen-policy feed gain | Wholeheartedly | §22.7.4 (was the design-partner bullet) and §24.4 "A frozen policy's gain is not the channel's value". G-DEC-8 extended | Two states, a safe action pays 1, matched actions pay ±10: the no-information optimum is 1, perfect information gives 10, so VOI = 9, while the frozen safe policy gains 0. GB-GYM-2 (I5) matches |
| E13 causal transportability | Somewhat | §24.6.3 `CausalDecisionSpec` (the review's name, which D2 §10.5 cites), with `IdentificationBasis` and `ModelDisagreement`; `DecisionCard.causal`; a §25.4 link. G-DEC-13, PO-DEC-11 (which also proves D2 §10.5's fixture) and GATE-DEC-6 (M4) added | **Narrowed:** a robustness certificate is scoped to the admissible causal models, and the refusal is required from M2 for real-corridor intervention claims. The full disagreement product is staged at M4. Observational equivalence does not imply intervention equivalence |
| E14 robust belief and adaptive experiments (D7 part) | Somewhat | §24.4 maps the D8 belief objects onto the §24.5 bases and cites RC-621 | The robust belief layer and the budgeted solver are I5's (D8 §27.8). D7 only consumes them: no invented particle weights, and no CVaR on a support set |
| A-02 choose how to learn (EVSI costing) | Wholeheartedly | `InformationOption.measurement: Option<MeasurementCost>` and `.dual_purpose`; §24.4 "Measurement actions and dual-purpose operations"; PO-DEC-12 | Same frozen-policy rule, full resource cost, permission feasibility, a late result charged with no value for its decision, and dual-purpose gain counted only on taken paths. D6 §19.8's `StudyPlan` is consistent (I3, CO7-I3-4 (e)) |
| A-01 decision validity atlas | Wholeheartedly | §24.6.1 `DecisionAtlas`, `AtlasRegion`, `AtlasCoverage` and `RegionCertificate`; GATE-DEC-4 (M4), KILL-DEC-2 and OPEN-DEC-4 | Disconnected regions are kept, there is no universal distance, and a sampled atlas never carries a continuous certificate |
| A-03 causal explanations | Wholeheartedly | §24.6.2 consumes D5 §15.11 `InterventionBody::Mechanism` and `WaitDependency`. GATE-DEC-5 (M5, after D5 GATE-KERN-10) is the attribution half; KILL-DEC-2 shared | The joint-blocker witness is V(a,b) = ab. Shapley is labelled an accounting convention. D8 `RegretAttribution` uses `AttributionBasis` (I5) |
| A-04 reliability products | Wholeheartedly | §22.8.2 `ReliabilityProduct`, `RiskTreatment`, `PortfolioRule`, `ReliabilityProductId`, `ReliabilityProductRef`, `DeliveryEvent`, `CustodyHandoff`, `DisruptionPriority` and `CapacityReservation`; `ServiceLevel.product`. G-ECON-11, GATE-ECON-11 (M5) and KILL-ECON-4 added | E[L] = 200 in every case. CVaR₀.₉ is 1,000 if the failures are exclusive, 1,100 if independent and 2,000 if correlated, while the sum of standalone CVaR₀.₉ is always 2,000. D5 `ClaimSource::Reservation { product, term }` was confirmed (I3) |
| A-05 inverse design | Wholeheartedly | §25.4.1 `DesignTarget`, `DesignMove`, `ConstructiveWitness` (D5 §16.6's list) and `DesignAlternative`. GATE-CAP-5 (M5), KILL-CAP-3 and OPEN-CAP-5 added | Every move is constructive, or it is refused rather than scored. The demonstration is solved exhaustively (the added-customer case) |
| P-01 Mexican labor composition | Somewhat | §26.3: rows for LFT art. 181 and arts. 58–69, the 2026-05-01 decree transitorios, and SCJN 242875 (HYPOTHESIS). `LegalInstrumentKind::{Transitory, CollectiveAgreement, Interpretation}`, `MxCrewRuleProfile`, `MxApplicabilityReceipt`, `ProfileScope` and `MxLegalPremise` (RC-415's premise list). The LFT rail row's inference is corrected. §26.9's Mexican design block and PO-REG-9 fixtures are added; OPEN-REG-11 and G-REG-8 are rewritten; the unanchored list is updated | Verified FACTs below. 2026: 48 h ordinary + 9 h overtime = 57 (61 if art. 68's +4 is unphased, which is HYPOTHESIS). 2027: 46 + 9 = 55 (59). **Corrections:** the transitory tables state no unit; art. 68 phasing and the daily spread of the phased overtime are unread; SCJN 242875 was not readable; no universal 8 h cap is imposed. Aligned to the amended ID-10 and ID-58 (b) (RC-415) |
| P-03 exposure receipt producer | Wholeheartedly | §22.4.6 `ExposureMeter`: its own service profile and key, `joint_bound` and `effect_bound` per D8 §29.7. §22.8.1 floor text; PO-ECON-15 | A zero floor against $100,000 of modelled exposure and a $25,000 cap. Joint $15k + $15k → $60k, so the second receipt has `effect_bound` $45k. D8's twin fixture (10k + 10k → 30k) is kept |
| P-05 recovery after write-off | Wholeheartedly | §23.4.1 "Unresolved receivables"; `ReceivableStatus { accounting, legal, recovery }`, `AccountingStatus`, `LegalDisposition` and `RecoveryState`. PO-FA-13 added; FD-FA-RAIL-18 added (renumbered from 17, which is I6's EX-03 ask) | Recovering 8 at 1.5 years at 10% is worth 6.934273 whatever the write-off date. AASB 7 ¶35F(e) and ¶35L read (FACT) |
| P-06 penalties counted once | Wholeheartedly | §22.4.2 step 3; GB-ECON-5 rewritten; PO-ECON-14 | A certain $100 penalty: C3 + CVaR = 200 and the mean-excess premium is 0 (§6 "First" suite item 11) |
| P-07 settlement modes | Wholeheartedly | §23.6 `SettlementTopology { ControlledTwoBook, FederatedAttested, LocalOnly }`, `SettlementStatus` (four independent states), `StatementAgreement`, `CounterpartyAttestation` and `PaymentEvidence`. G-FA-11 and PO-FA-15 added | No command touches an uncontrolled book |
| P-08 assertion-specific evidence | Somewhat | §23.5.2 `AssertionSupport`, `FinancialAssertion`, `SupportItem` and `EvidenceOrigin`. G-FA-3 amended; PO-FA-14 added | Adopted on design merit. PCAOB AS 1105 could not be read (Cloudflare 403), so the plan cites it only as HYPOTHESIS |
| P-09 leakage boundary | Wholeheartedly | §22.7.4 T-ECON-12a has two arms on the §27.11 channel registry; the §22.12 row was rewritten | A legitimate mediator changes F's view only in its projection, at its delivery boundary |
| P-10 variance and SD | Wholeheartedly | GB-ECON-2 wording and an arithmetic bullet; App. E fixture hand-off | Base 1,246.2935 / 2,146.2935 mi. SD halved: 1,113.4090 / 1,413.4090 mi, a benefit of $1,026.0384. Variance halved: 1,121.1129 / 1,421.1129 mi, a benefit of $1,015.2529. Dray −$200: 1,103.4364 mi |
| P-11 demurrage clock law | Wholeheartedly | §22.8.1 "Demurrage clock law": elapsed milliseconds between resolved instants, 86,400,000 ms per charge day, and civil-day tariffs as separate instruments. PO-ECON-11 extended | Review case: 13:00Z → 12:30Z is 71.5 h elapsed and 1 day, while the civil labels say 72.5 h and 2 days. Spring forward: the 48 h boundary is 2026-03-09 09:00 EDT. Fall back: the 48 h boundary is 2026-11-02 07:00 EST, and an 08:00 release has 49 h elapsed and 1 day where the labels give 0. D4 §14.4 cites the law without restating it (I2) |
| §9 item 3 KILL-ECON-1 against BET-4 | Wholeheartedly | KILL-ECON-1's trigger is the decision-value test, and the flip rate is diagnostic only | Aligned to D1 BET-4's verdict rule |
| EX-01 FAF release record | Somewhat | §22.7.1 "FAF vintages": the FAF5.7 pin stays; FAF5.7.1 (2025-08-15) and FAF 6 (2026-07-31) are candidates; re-admission needs D3 §11.4's `VersionBridge` (PO-SRC-13; RC-220) | D7's plain request to bts.gov got 403 and no workaround was tried. The facts are FACT through amended ID-4, on I2's Internet Archive read. The label is "FAF 6", not "FAF6.0" |
| EX-03 FA money core | Wholeheartedly | §23.3 EX-03 row; FD-FA-RAIL-17 mirrored in §23.11 (I6's ask) | Read at FA `f32c64a6` (local clone): `publish = false`, `#![no_std]`, `#![forbid(unsafe_code)]`, `Amount { unit: UnitId, mantissa: i128 }`, `UnitId(pub u32)`, and a gcd-normalized `SignedRate`. The adapter is I6's (D9 §32.2) |
| EX-05 exclusion versus legal impossibility | Wholeheartedly | §26.1 item 10 sub-bullets; `LawVersion.limits` and `LimitBasis`; §26.3 FACT rows for 236.901, 236.1005(a)(2) and (a)(4), 20157(h)(1), and Part 213 (§§213.5(a), 213.7(a)–(b), 213.233(a), (d)); kinds of limit on the MF-13 row. G-REG-7 and PO-REG-10 added; §26.10 Out row | Read with a plain client on 2026-11-28 (eCFR versioner 2026-11-01; GovInfo USCODE-2024). EC-5 stays absent. Aligned to the amended ID-51 and MF-13 (ID-58 (c)) |

## 3. Counterexample, green control and named mutant per correction

| Item | Counterexample | Green control | Named mutant (must fail) | Obligation |
|---|---|---|---|---|
| EX-06 | Draw 100 and repay 105 at β = ln 1.10: `ScenarioCashUtility` +50/11, `EnterpriseOperatingValue` 0 | Identical financing in both arms cancels; the equity-to-enterprise bridge closes exactly | `all-cash-as-enterprise` | PO-FA-12 |
| E04 | Hazards 0.2 against 0.1: the failure probability falls by 0.0861, not 0.1, and the discounted loss by 8.215, not 10 | The low-hazard limit, accurate to 0.15% | `hazard-product-ranks` | PO-CAP-9 |
| E05 | Committing the staged pair now is worth 0, and the staged policy 2.3 | A alone under the recourse passes G-CAP-10 | `split-forced-bundle`, requalified onto a `CommitmentGroup` | PO-CAP-10 (§6 item 12) |
| E06 | Siding fixture: 1.5 h and 90 min must be one boundary | Tonnage, date and rights-category axes round-trip | A duration under a money unit; a witness promoted to a bound; the farther reversal reported as the flip | PO-DEC-9 |
| E07 | Both arms `Bounded`, and the card must still render | A paired witness narrows ΔEV to sign-definite | `midpoint-fill` | PO-DEC-10 |
| E09 | V(a,b) = ab: the ordered labels move, the total does not | Shapley ½ and ½; main effects 0 and 0 with an interaction of 1 | `silent-interaction` | PO-DEC-5 |
| E10 | A frozen always-safe policy gains 0 while VOI = 9 | The adapted-policy gain and the EVPI bound are reported separately | An upper-bound claim on a frozen gain (G-DEC-8) | G-DEC-8 |
| E13 | Two mechanisms are observationally equal with opposite intervention responses | A randomized identifying fixture | Promotion on the predictive pass; receipt reuse after a review-policy change | PO-DEC-11 |
| A-02 and E14 | A delayed two-step experiment wins only when timely | A cancelled dual-purpose action earns no information value; a costly noisy audit is not bought | A missing permission must make the option infeasible | PO-DEC-12 |
| A-01 | A disconnected decision region | An exhaustive atlas | `monotone-threshold` | GATE-DEC-4 |
| A-03 | Crew and track joint blocker: either fix alone recovers 0, both recover L | The joint intervention is named | `single-cause` | GATE-DEC-5 |
| A-04 | A nominally profitable product with a failing capacity witness | Portfolio CVaR known answers | Stacked CVaR; standalone CVaR summed as a book charge | GATE-ECON-11, G-ECON-11 |
| A-05 | A runaround with no `ManeuverWitness` (suite case 8) | The exhaustive added-customer case | `non-constructive-move` | GATE-CAP-5 |
| P-01 | A scenario-only 12 h a day, 60 h a week profile claimed as legal scope | A 2026 diurna week of 46 h ordinary and 8 h overtime with a rest day | `rail-chapter-only`; art. 59's body-only 40 h | PO-REG-9, RC-415 |
| P-03 | A zero floor against $100k of exposure | Verified netting | `floor-as-receipt` | PO-ECON-15 |
| P-05 | Write off 20, recover 8 | A dated `Released` disposition | `open-legs-only` | PO-FA-13 |
| P-06 | A certain $100 penalty is charged 200 | Mean-excess premium 0 | `c3-plus-cvar` | PO-ECON-14 (§6 item 11) |
| P-07 | A CAD statement plus a bank reference, with no control over the counterparty book | One interline month under all three topologies | `reverse-uncontrolled` | PO-FA-15 |
| P-08 | A historic invoice reused with a substituted rate | A relevant interline statement | `origin-only` | PO-FA-14 |
| P-09 | A planted raw leak; an early delivery | A correct arm-2 mediator | Raw-leak and early-delivery cases | T-ECON-12a with PO-GYM-15 |
| P-10 | "Variance halved" computed with σ halved | Var = σ² checked on stored fields | σ halved under a variance label | App. E fixture (I6) |
| P-11 | 71.5 h elapsed against 72.5 h by civil labels | UTC and explicit-offset forms agree; the existing known answers hold | `civil-label-subtraction` | PO-ECON-11 |
| EX-05 | Any act worded "prohibited by law for software" | The PTC data act renders the exclusion plus certification | `exclusion-as-prohibition` | PO-REG-10, G-REG-7 |
| EX-01 | An unchanged flow under a changed zone partition | Aggregate agreement on common support | A FAF5-to-FAF 6 difference read as a demand change without a bridge | §22.7.1 fixture; RC-220 |

## 4. Carry-over applied

**R6 rows.**
- CO6-I2-8 (a): SRC-US-095, -096 and -097 are named in §22.10 Inputs.
- CO6-I6-7: the URCS M1 interpreter is BD-0141 in §22.10 and in T-ECON-13's When column.

**I1 hand-offs.**
- CO7-I1-5 (a): `FlipBoundary` now cites D2 §9.3 instead of restating it. `FlipKind` has the three kinds, and `FlipWitness` resolves the `FlipWitnessRef` recursion.
- CO7-I1-5 (b): the §22.3 native-unit boundaries.
- CO7-I1-5 (c), (e): the names exist.
- CO7-I1-5 (d): the eligible cash view, confirmed in §23.4.1.
- CO7-I1-6 (a): `CausalDecisionSpec` is kept, and PO-DEC-11 owns D2 §10.5's fixture, including the promotion mutant.
- CO7-I1-6 (b): the §26.1 item 10 kinds of limit, the register rows for 236.901, 236.1005(a)(2) and 20157(h)(1), and the Part 213 qualified-person rows (read).
- CO7-I1-11: no rename, so no D2 change is needed. The §24.6.3 anchors cite D2 §10.5.

**I3 hand-offs.**
- CO7-I3-3:
  - the separate dated Mexican rows, the receipt, and the RC-415 premise list (`MxLegalPremise`);
  - SCJN 242875 stays HYPOTHESIS;
  - the fixture values match, including the synthetic-only pass;
  - OP-07: §26.9 securement row for 232.103(n), (n)(1), (2), (5), (6)–(8) and (11)(i) (FACT, read 2026-11-28);
  - OP-05: §26.9 shove-protection row for 218.99 (FACT), with CA and MX rows as carrier data labelled synthetic;
  - CO6-I4-13 needed no D7 action.
- CO7-I3-4:
  - (a): GATE-DEC-5 is the attribution gate at M5, after GATE-KERN-10;
  - (b): `ReliabilityProductRef { id, revision, digest }` and `term` are confirmed;
  - (c): the witness list is in `ConstructiveWitness`;
  - (d): E04 is consistent;
  - (e): the `StudyPlan` consistency sentence is in §24.4.

**I5 hand-offs.**
- CO7-I5-6:
  - (a): §22.4.6 is aligned to §29.7 step 5, with `effect_bound` and `joint_bound`;
  - (b): late measurement results are charged with no value;
  - (c): the belief mapping and RC-621;
  - (d): `RegretAttribution` consumes `AttributionBasis`;
  - (e), (f): confirmed.
- CO7-I5-9: one code. RC-415 is active. RC-140 was never registered and is tombstoned to RC-415 (ID-58 (b)).

**I2 hand-offs.**
- CO7-I2-4 (a): §22.7.1 cites the `VersionBridge`, PO-SRC-13, RC-220 and the "FAF 6" label.
- CO7-I2-4 (b): no change asked.
- CO7-I2-8 (information): §22.7.1 now also cites D3 §11.4's FACT block. "FAF6.0" appears nowhere in D7.

**Information rows received after the hand-offs.** CO7-I5-14 confirms that D8 applied CO7-I4-4 to CO7-I4-6:
- the §28.4 reads of `ReceivableStatus.legal` and `.recovery`, of β, and of the eligible cash view;
- ID-58 (d);
- the RC-140 tombstone in §31.7;
- RC-307 reading `LimitBasis`;
- GATE-ARENA-5 now requires GATE-DEC-5 (both M5).

No D7 change was needed.

## 5. Proposed changes to binding decisions, and their status

1. **Spine §7.11 (EX-06):** should v1 K-EV become `EnterpriseOperatingValue`? I proposed keeping K-EV as a declared `ScenarioCashUtility` with the bridge reported. **Ruled ID-58 (d):** K-EV stays, with no spine change, and the switch is an owner choice at M4 or later. D7 §23.4.1 cites it.
2. **ID-10 (P-01):** a composed legal-scope Mexican profile, with the scenario default labelled synthetic. **Ruled:** ID-10 amended; RC-415 is the one refusal (ID-58 (b)). D7 §26.3, §26.9, G-REG-8 and OPEN-REG-11 match.
3. **ID-51 and MF-13 (EX-05):** name the kind of limit, and keep the exclusion. **Ruled:** amended (ID-58 (c)). D7 §26.1 item 10 cites it.
4. **ID-4 (EX-01):** **Ruled:** amended after I2's verification. D7 §22.7.1 matches.

No open binding proposal remains from I4.

## 6. Hand-offs raised (R7_carryover.md)

- **I6:**
  - CO7-I4-1: the exposure meter bead.
  - CO7-I4-3: App. E GB-ECON-2 σ/variance fixture, the GB-ECON-5 index, and KILL-ECON-1/GB-ECON-1 index regeneration.
  - CO7-I4-6: App. B.6 RC-140 tombstone.
  - CO7-I4-7: twelve bead requests with milestone, upstream and the gate or PO each files.
  - CO7-I4-8: register rows.
  - CO7-I4-9: §35.1 homes, the `CoverageGapReason` rename, FD-FA-RAIL-17 and -18, and the EX-03 FACT.
- **I5:**
  - CO7-I4-4: §28.4 and §28.7 confirmations.
  - CO7-I4-5: the reply to CO7-I5-6, plus E10, P-09 and E13.
  - CO7-I4-6: the RC-140 tombstone and RC-307 wording from `LimitBasis`.
- **I2:** CO7-I4-2: FAF version bridge. This is now satisfied by I2's CO7-I2-4.
- **I3:** CO7-I4-10: the reply to CO7-I3-3 and CO7-I3-4.
- **I1:** CO7-I4-11: the reply to CO7-I1-5 and CO7-I1-6, including Part 213 and the [U] status in D1 §4.2.
- **Operator:** CO7-I4-12: the spine §7.11 question. This is now ruled by ID-58 (d).

## 7. IDs and codes

- **New:**
  - G-ECON-11; PO-ECON-14, PO-ECON-15; GATE-ECON-11; KILL-ECON-4;
  - G-FA-10, G-FA-11; PO-FA-12 to PO-FA-15; FD-FA-RAIL-18 (FD-FA-RAIL-17 is mirrored from I6);
  - G-DEC-12, G-DEC-13; PO-DEC-9 to PO-DEC-12; GATE-DEC-4 to GATE-DEC-6; KILL-DEC-2; OPEN-DEC-4;
  - PO-CAP-9, PO-CAP-10; GATE-CAP-5; KILL-CAP-3; OPEN-CAP-5;
  - G-REG-7, G-REG-8; PO-REG-9, PO-REG-10.
- **Retired or removed:** none.
- **Collision check:** run against every draft and PLAN_round6b. I found one collision, FD-FA-RAIL-17 (I6 used it in D9), and fixed it by renumbering mine to 18.
- **Refusal codes:** none minted from RC-140…149 or RC-250…259. RC-140 is tombstoned to RC-415 and never reused.
- **ID-40 "reconcil":** new uses are bookkeeping only: the record path, local ledger and cash reconciliation, all case (b). Four non-bookkeeping uses were reworded ("agrees", "bridge view", "closes exactly").

## 8. Lint

I ran `i6_rules_r3.py` with all eleven drafts and `--own` D7. **RESULT: FAIL (3), on R10, R11 and R14.**
- **D7's own results:** R15 type lint 0 undefined non-opaque (158 opaque), R16 0 hits, fences balanced (64), and table columns consistent.
- **What fails:** all 26 D7 findings are the new IDs above, which lack beads (R11), §40.3 index rows (R14), §42.2 rows, or a gate bead (R10 for GATE-ECON-11). These are I6's to register (CO7-I4-7, CO7-I4-8).
- **Not D7-specific:** other drafts' new r7 IDs fail the same rules (D4, D5, D6, D8, D9).

## 9. Could not verify

- **PCAOB AS 1105:** pcaobus.org returned a Cloudflare 403. The P-08 cite is HYPOTHESIS.
- **SCJN tesis aislada 242875:** sjf2.scjn.gob.mx returned a bot challenge. Its content, isolated status and category scope are HYPOTHESIS, and a profile relying on it is `Unresolved` and refused under RC-415 for legal scope.
- **LFT decree:**
  - the transitory tables' unit (read as weekly hours);
  - whether art. 68's 4 h extension is phased;
  - how the phased overtime distributes across days.
- **BTS FAF pages:** they returned 403 to D7 as well. The facts stand through ID-4 on I2's Internet Archive read, not on D7's own read.
- **Part 213:** that a speed limit is one of the remedial actions under §213.7 authority; the defect-specific sections were not re-read.
- **Shove and securement:** the CROR and Mexican shove-protection and securement rows were not read.
- **Illustrative figures:** all are synthetic, not facts. They include the meter's $100,000 and $60,000 figures, the reliability-product $1,000 promises, and the A-05 and A-01 demonstrations.

## 10. Structural versus polish

About 65% structural: changed semantics, types and guards. This covers FlipBoundary, AmountResult on cards, AttributionBasis, valuation bundles against commitment groups with G-CAP-10, ValueBasis, RecoveryState, settlement topologies, assertion-specific support, the exposure meter, C3-once penalties, the demurrage clock law, the composed Mexican profile and LimitBasis.

About 25% new staged expansions with gates and kills: A-01, A-03, A-04, A-05, E13 and the A-02 costing.

About 10% polish: E10 wording, KILL-ECON-1 alignment, the P-10 arithmetic, the EX-01 labels, the EX-03 row and the ID-40 wording.

## 11. Files

- **Edited:**
  - `drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md`;
  - `rounds/R7_carryover.md` (rows CO7-I4-1 to CO7-I4-12 appended);
  - this log.
- **Scratch, all under `scratchpad/r7/i4/`, small, nothing deleted:**
  - `D7_r7_start.md` (backup);
  - `calc_r7.py` and `calc_r7.out`;
  - `lint_final.txt`;
  - `va_lft/` (LFT PDF and text, decree, SCJN challenge page);
  - `vb_std/` (AASB 7; 403 pages);
  - `vc_us/`, `vd_213/` and `ve_op/` (eCFR and USC extracts).

  The 4 MB LFT PDF is the largest. All can be removed at the operator's discretion; I removed none.

## 12. Closing pass (CO7-I6-4)

**Home cells, (a).** These now match D9 §35.1. No meaning changed.
- §24.3: `AttributionBasis`, `AttributionConvention`, `InteractionTreatment`, `InterventionGraphRef` and `MechanismId` now read `frr-core`, with a "was" note.
  - The reason: D8 §28.4's `RegretAttribution` holds the basis, so a `frr-decide` home would make a `decide`↔`arena` cycle.
  - The §24 crate line names these exceptions.
  - `FlipBoundary`, `DecisionAtlas` and `CausalDecisionSpec` stay in `frr-decide`, as §35.1 says.
- §23.4.1: `ValueBasisRef` is a `frr-core::key` digest. `ValueBasis` stays in `frr-ledger`.
- §22.8.2: `ReliabilityProductRef` is marked `frr-core::key`. `ReliabilityProductId` already was. `ReliabilityProduct` stays in `frr-econ`.

**Pointer, (d).**
- The FD-FA-RAIL-17 row (it was line 1859 and is now 1863) cites "D9 §32.3 and §34.2".
- The §23.3 EX-03 row made the same error: it said "D9 §32.2's `Money`", but `Money` is declared in D9 §32.3. It now cites §32.3, the adapter binding, and §34.2's `fa-money-core` row.
- Both carry a "was" note.

**Placements, (b).** I checked each one against D10b's bead rows and D10a's §6 suite table.

These cells said something different from the placement, so I edited them:
- **§22.4.6 milestone.** It said "an I6 hand-off (CO7-I4-1)". It now cites BD-0342 (WP-26, M1), upstream BD-0144 only. BD-0258 reruns these fixtures downstream.
- **PO-FA-12.** It said "in BD-0148's fold fixtures". It now cites BD-0340 on BD-0148's fold, suite item 17.
- **PO-DEC-9.** It cited BD-0149 and BD-0151 as the provers. It now cites BD-0341, with BD-0149, BD-0151 and BD-0344 upstream.
- **PO-DEC-12.** It said "With D8 PO-GYM-18" and gave no milestone. It now reads M2 (BD-0369, upstream BD-0150 to BD-0152). BD-0379 (M4) is downstream, so there is no cycle.
- **KILL-DEC-2.** It had one joint trigger. Now each half is filed with its own gate: the atlas half with BD-0375 at M4, and the explanation half with BD-0393 at M5.
- **PO-CAP-10 and the §25.3 "item 12" line.** Suite item 12 is BD-0338 (M1, WP-28), with I6's `no-stop-option` mutant. BD-0201 (M2) reruns it on a `CommitmentGroup`.

These cells only gained bead citations:
- PO-ECON-14: BD-0339.
- PO-ECON-15: BD-0342.
- PO-FA-13: BD-0340.
- PO-FA-14 and PO-FA-15: BD-0340, as M2 obligations proved early at M1.
- PO-DEC-10: BD-0341, suite items 18 and 13.
- PO-DEC-11: BD-0368, with BD-0376 and BD-0377 for the product.
- PO-REG-9 and PO-REG-10: BD-0360 (WP-17, M1), upstream of BD-0121.
- GATE-ECON-11 and KILL-ECON-4: BD-0385 to BD-0387.
- GATE-DEC-4: BD-0374 and BD-0375.
- GATE-DEC-5: BD-0392 and BD-0393, with GATE-KERN-10 as BD-0389.
- GATE-DEC-6: BD-0376 and BD-0377.
- GATE-CAP-5 and KILL-CAP-3: BD-0394 and BD-0395.

**(c).** The GB-ECON-2 σ/variance mutant now points to D10b App. E.11. It was "I6 hand-off, CO7-I4-3".

**I agree with the three placements flagged for care.**
- **BD-0369 does not depend on BD-0379.** My CO7-I4-7 (5) edge was cyclic.
- **BD-0360 is in WP-17 at M1.** My request was inconsistent: I asked for M1 but named WP-40 and BD-0206, which are M2 work.
- **BD-0338 is suite case 12 with `no-stop-option`.** This matches D7's 2.3, 0 and −1.2.

**One question for I6 (not edited; HYPOTHESIS).** Placement (8) drops the upstream "I3's §16 reservation bead" that I asked for. No D10b bead names an implementation of `frr-plan`'s `ClaimSource::Reservation` before BD-0385. BD-0386 tests it afterwards. WP-67 extends `frr-plan`, so BD-0385 may already carry it; it would help if I6 said which bead does.

**Lint.** `--own D7`: **RESULT: PASS** (previously FAIL (3), before I6 registered the new IDs).
- R15 type lint: D7 has 0 undefined non-opaque types (158 opaque).
- R16: 0 hits.
- Fences are balanced (64), and no table rows have mismatched columns.

**Files.** I edited D7 and this log with the Edit tool. I wrote no scratch files and deleted nothing.
