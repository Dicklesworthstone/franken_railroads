# Round 4 integration log: I4 (§22–§26)

Integrator I4, 2026-11-28. Review integrated: `planning/rounds/R4_review_D.md` (slice D, items 1–10), plus the R3 fresh-eyes D7 items, the VALIDATION_round3 residuals, the R3 carry-over rows addressed to D7, and three coordinator messages relaying hand-offs from I3, I1 and I5.

**Edited file.** Only `planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md` (§22 Tariff, §23 Paymaster, §24 Train Order, §25 AFE, §26 Rule Book), edited in place with the Edit tool. The file went from 2,809 lines (end of round 3) to 2,997.
- No section was deleted. A heading diff against the D7 slice of `PLAN_round3.md` shows all 101 headings still present, with none added.
- An ID diff against the same slice shows that no ID was lost.
  - Two IDs were minted: **PO-FA-11** (§23.16) and **G-CAP-10** (§25.15). Neither occurs in `PLAN_round3.md`, so neither reuses a retired ID.
  - The other new strings in the diff are citations of existing owner IDs: GATE-CREW-4, GATE-MOW-2, OPEN-MOW-3, PO-ASSET-8 and T-KERN-1b, each defined in D5, D6 or D10.
- Code fences are balanced (48). Every table row has the same column count as its header, and no table code span contains an unescaped pipe. Checked with the scratch scripts `lint/tablecheck.py` and `lint/lintcmp.py`.
- **Steady state.** Changes replace text rather than append to it, and history is compressed to "was …" or "rN" notes. Examples:
  - The two T-ECON-13 rows are merged into one owner row plus a pointer.
  - The US OFA fixture bullet is rewritten in place.
  - "Round 2 summarized the offer clock only" becomes "(r2 …)".
  - `world_key` is kept only as an "(r3: …)" note.
  - The r3 placement of `PricingInput` in `frr-ledger` is kept only as a "was" comment.
  - The drafter notes gain one "Round 4 additions" paragraph and one round-4 cross-draft block.

**Binding context read.** PLAN_SPINE, B8, MOR_FOLD_IN (MF-1…MF-18), INTEGRATION_DECISIONS (ID-1…ID-57), my R3 log, `R3_validation_fresh_eyes.md`, `VALIDATION_round3.md`, `R3_carryover.md`, `R4_carryover.md`, and `R4_integration_I1.md`, `_I3.md` and `_I5.md` (their hand-off sections). Read-only checks: D1 §1.3(a) and NS-10; D5 §15.4.5, §15.18, §16.6, §16.9 and §20.4; D6 §18.3 and §18.5–§18.7; D8 §29.5, §29.7 and §31.3; D10b BD-0146/0148/0201/0203/0210/0230/0231/0283/0284/0287.

**Out of scope.** Review item 5 (freezing the flow-holdout denominator) targets D4 §21 Yard Check, which belongs to I2. It was not applied.

## 1. Review items in scope

| ID | Item | Decision | What changed | Why |
|---|---|---|---|---|
| R4-D 1 | Make the pricing and ledger contracts compile in dependency order | Wholeheartedly | §22.8.1 crate-edge DESIGN: `PricingInput` moves to `frr-econ::pricing` (r3 note kept), so `econ → ledger` and `interchange → ledger` hold with no reverse edge. `QuoteId`, `QuoteRef`, `RfqId`, `ContractRef` and `TariffItemRef` are placed in `frr-core::key`, and so are `AfeId`, `ScheduleRef`, `LeaseRef` and `FacilityRef`; `CustodyIntervalRef` goes in `frr-core::service` (also settles CO3-12 (4)). §23.4.1's source list is rewritten: §18 facts are quantity-only and enter through `PricingInput::Usage` | The r3 layout made `frr-ledger` name an `frr-econ` input, which is a cycle under §35.2. The reviewer's ordering is the only one that compiles |
| R4-D 2 | Carry charge components and revisions through recognition and settlement | Wholeheartedly | New `ChargeComponentRef { charge_id, line, revision }` (§22.3 table, §23.4.1). `Revenue`, `CarHire`, `Interline` and `SettlementLine` carry `component`. Amendments apply by signed difference, once per revision; a conflicting revision opens a conflict. Known answer: USD 100 linehaul + USD 12 FSC, USD 80 collected, then a USD 3 reduction, leaves USD 29 open. Replaying the reduction also leaves USD 29, and the USD 80 receipt is preserved | Without a revision key a replayed adjustment double-counts, and an FSC line cannot be settled apart from its linehaul. The arithmetic was checked |
| R4-D 3 | Bind cross-cluster cash and resource effects to the same policy as value | Wholeheartedly | §25.3 gains `ColumnCoefficients { value, cash, resources, requirements }` and `CrossBundleLink::{Correction, Replacement}`, with a `CompositionWitnessRef` required for a scalar value-only correction. §25.5/§25.7 "Isolated link" text binds the joint replay to the column tuple, the policies, the scenario digest and one baseline. PO-CAP-2 is extended. Known answer: cash 100, floor 20, spends 30 + 30, joint spend 25, leaves 15; a value-only correction wrongly leaves 40. The PO-CAP-2 content dropped in a first draft ("No MIP solution relies on a surrogate value", solver audit and exact portfolio replay) was restored | A correction that adjusts only value lets the MIP buy an unaffordable pair. The arithmetic was checked |
| R4-D 4 | Make car-order acknowledgement atomic and preserve accepted quote terms | Wholeheartedly | New `QuoteAcceptance` (§22.8.1), committed once per authenticated, timely acceptance. It freezes the offer version, the order and service windows and the cars authorized. Step 4 is one committed operation keyed by `(origin RailroadId, shipper PartyId, CarRequestId)` plus the request digest. The §29.7 exposure transfer and the WP-26 fixture are added. "Tariff is the only minting owner" and the copy-authority rationale were restored after a first-draft drop | A lost acknowledgement, retried, must not mint a second shipment, and expiry of an accepted offer must not cancel orders already made under it |
| R4-D 5 | Freeze the flow holdout denominator | Out of scope (I2, D4 §21) | — | Not my section |
| R4-D 6 | Separate scenario rows from random-draw identity | Wholeheartedly | `ScenarioDraw { id, index, draw_world, independent_unit }` (§24.5) replaces the r3 `draws` pair, and `world_key` is retired to an "(r3: …)" note. The Draw-identity DESIGN binds the row-to-draw mapping and the independent-unit manifest into the scenario digest, and aliases share both their draw and their independent unit. The spine §7.7 stream-key note is kept | Two rows that share a draw were counted as independent evidence |
| R4-D 7 | Make Canadian Prairie interswitching a dated, separately priced branch | Somewhat | §26.3 adds two register rows. The first covers historical s.127(2.1), (5), s.127.1(1.1) and s.127.2: `Expired` from 2025-03-20, FACT from the TC page and the BIA 2023 ss.436–451. The second covers Bill C-39 as a `ProposedRule` docket with only a `RegimeBasis::Hypothetical` branch. §26.4 adds the Prairie-branch DESIGN, and PO-REG-5 is extended | Adopted the dated branch and the typed rate gap. Two parts were **not** adopted as FACT. The CTA's straight-line distance reading, the "Zone 5" name and R-2023-178 stay HYPOTHESIS, because otc-cta.gc.ca failed (ECONNRESET, TLS) and was not worked around. The sunset is refined: the reviewer's text would key it to royal assent, but C-39 cl. 214(3) sets it at the fourth anniversary of the access provisions' commencement |
| R4-D 8 | Give the Mexican border fixture a scoped fiscal-document predicate | Somewhat | §26.8 adds a FACT block on RMF 2026 rules 2.7.7.1.1, .1.2 and .1.5 and RGCE 2026 rule 1.9.11 (SAT PDFs), the §38.3 predicate DESIGN and the BD-0192 known answer. §26.3 adds a register row | Adopted, and refined against the verified text in three places: (a) the exchange-list timing (after the pedimento, at least 30 minutes before crossing, repeatedly modifiable); (b) the 2.7.7.1.5 foreign-carrier exception; (c) value zero and own RFC for the own-means traslado. The reviewer's summary had none of these |
| R4-D 9 | Carry US financial-assistance purchase restrictions past closing | Wholeheartedly | §26.7 adds Post-sale restrictions, verified against 49 U.S.C. §10904(f)(4)(A) and 49 CFR 1152.27(i)(1)–(3). These cover the 2-year and 5-year clocks from consummation, affiliate transfer needing prior approval under 10901, 10902 or 11323, and pre-consummation affiliate substitution. It adds Subsidy (§10904(f)(4)(B), 1152.27(j): one year unless mutually extended, 60-day notice, the replacement-subsidy branch and Board vacatur within 10 days) and a DESIGN Handover rule (§25.8 gate and §28.4 successor). The US fixtures bullet is replaced in place by the extended case list | An OFA buyer's immediate resale would otherwise show up as a phantom return |
| R4-D 10 | Make fuel valuation invariant to event and transfer splits | Somewhat | §23.4.1 "Exact minor units": a frozen cumulative rule R(k) = ρ(B·k/Q), with R(0) = 0 and R(Q) = B, and each issue valued as R(k₁) − R(k₀). The partition control (PO-FA-1) is a three-unit lot costing one cent, which under floor gives 0, 0, 1 | Adopted the cumulative law. ρ is a pinned `RoundingLaw` parameter with floor as default, rather than the reviewer's fixed rule, so a scenario can pin a policy's rounding. Round-to-nearest gives 0, 1, 0 and stays invariant to splits |

Totals for items in scope: 6 wholeheartedly (1, 2, 3, 4, 6, 9), 3 somewhat (7, 8, 10), 0 disagree. Item 5 is out of scope.

## 2. Proposed changes to binding decisions

None. Every change sits inside existing binding decisions:
- CF-06: §18 is quantity-only; pricing happens once, in §22–§23.
- ID-56: T-ECON-13 has one owner row, in §22.
- ID-40: the only "reconcil" wording added is in the GATE-FA-7 held block and in `econ.reconcile`, both case (b) bookkeeping.
- ID-20: the card holds sign-off roles only; DoA stays in D8 §29.5.
- MF-10: the GATE-REG-1 fail is scoped to blocked scopes.
- MF-7: the OPEN-FA-2 dimensions were adopted.

## 3. Validation items (R3 fresh-eyes, D7)

| Item | Status | Where |
|---|---|---|
| Fix 1, Flow C: `AfeId`, the AFE record and the selected-program type | Done | §25.3: `AfeId(pub Blake3)` = H(program digest, candidate, stage). `AfeRecord { id, program, candidate, stage, bundle, scope, encoding, authorized, exposure, schedule, acquisitions, signoffs, card, effect }`. `SelectedProgram { program, columns, active_links, recourse, replay, affordability, solver, omitted, coverage, afes }`, with `SolverBound` and `OmittedContextBound` now defined |
| Fix 1: one capex emitter keyed by asset and work, and retirement keyed by vintage | Done | §23.4.1: `MowCapex { maintainer, property_account, work: WorkKey, asset, units, amount, afe: Option<AfeId> }` is the only emitter for work-backed CIP. `Capital { Cip }` covers AFE acquisition lines only. `CapitalFlow::Retirement { installation, vintage: PropertyUnitRef }` books at original cost under `GroupDepreciation`. The `PropertyUnit` vintage register is new. Flow C breaks 11–14 are closed |
| Fix 1: a PO that CIP → in-service equals the renewal lineage | Done | **PO-FA-11** (§23.16). Every `Capital { InService }` cites a committed completion (`MappingLineage::Renewal`/`Initial`, D6 §18.3) or an AFE acquisition line, and moves that completion's share of the job's CIP. A closed job leaves zero CIP. I6 has already wired it into BD-0148 |
| Fix 1: one renewal encoding rule | Done | §25.4: `RenewalEncoding::Ec6Afe` applies only when the registered AFE or delegation threshold requires it, or when the renewal joins a forced bundle. Otherwise the renewal stays `Ec1Program`. Paymaster's `classify_work` under `UnitsOfProperty` is the same either way, so the encoding changes authority, not accounting |
| Fix 1: who prices the work (§18.6 against §23.4.1) | Done | §23.4.1: §18 is quantity-only (CF-06), and Paymaster builds `MowCapex`/`MowOpex` after `classify_work`. "Already priced" is removed |
| Fix 1: `capital.cycle/1` respects forced bundles | Done on D7's side | **G-CAP-10** (§25.15) refuses any release, AFE or desk action that splits a forced bundle or bypasses stage recourse. `AfeRecord.bundle` names the members. D8's verb is I5's (hand-off) |
| Fix 1: undefined `PropertyAccount`, `MowCategory`, `MaintainerRef`, `MowScheduleRef` | Done | `PropertyAccount(pub AccountFamilyId)` is defined in §23.4.1. The other three are D6 §18.6's (I3 defined them) and D7 cites them by name |
| Fix 1: §18 → §25 producer and world-change variant | Done on D7's side | §25.11 In row consumes `renewal_needs` (`RenewalNeed`, scoped by `AssetId`/`InstallationId`), and `WorkScope { Existing, New }` replaces `Vec<NetObjectRef>` (Flow C break 3). `CapitalProjectRef { afe, revision, digest }` is defined for D5 §15.4.5 `Construct`. The §25.11 Out row sends AFE work orders to §18 |
| Fix 1: TASK-CAPITAL bead | Confirmed | BD-0283 exists in D10b. No D7 change |
| Fix 1: M2 renewal values against default priors | Done | §25.4 "Default priors (DESIGN)": M2 renewal values rest on §18's default empirical priors (BD-0102) and are not claims until PO-ASSET-8/-9 and GATE-MOW-2/-3 pass in WP-49 |
| Fix 6: EC-6 exposure and sign-off inputs | Done on D7's side | `AfeRecord.authorized` and `AfeExposure { to_gate, committed, cancellation, basis }` feed D8 §29.7's ℓ. `signoffs: Vec<SignoffRequirement { role, basis }>` (§24.3) feeds §29.5. The model and the multi-party token are I5's |
| Fix 7: three §213.237/§213.240 predicates for BD-0230 | Done | §26.9 table: `us.213_240.e.field_verification`, `us.213_237.d.service_failure_notice` and `us.213_240.g.annual_report`. Each row gives the trigger and scope key, the clock, what satisfies it and what never does. The rows are authored in BD-0284, consumed by BD-0230 and run as FX-MOW-1…6 by BD-0231. The §26.11 compliance-fixture row adds the cross-discharge mutant |
| Fix 7: one owner for `WindowValuation` | Done | §22.4.5. Tariff owns it. The request takes `Vec<MowScheduleRef>`, and the single duals-only refusal site is verified by PO-ECON-13. §25 and G-CAP-7 cite it |
| §1.3 items 5 and 7 (program object; split replay ownership) | Done | §22.4.5 "One owner for each part": Section Gang owns the program and schedule, and Tariff owns the joint valuation |
| Flow C break 20 (`DecisionCardRef`, `DecisionClass`, `PossessionPlan`) | Done | §24.3 adds `DecisionCardRef { id, digest }` and `DecisionClass` with `CapitalProgram { classes: BTreeSet<CapitalDecisionClass> }`, since one program spans several additivity classes. `CapitalCandidate.class` is new. `PossessionPlan { windows: Vec<WorkWindow>, program }` uses D6's `WorkWindow` |
| Flow C break 19 (verbs missing from the §31 registry) | Done | §22.11, §23.12, §24.9 and §26.10 now use the D8 §31.3 names and supply each verb's kind and projection (see I5 hand-offs) |

### 3a. VALIDATION_round3 residuals (my sections)

| Residual | Status |
|---|---|
| MULTI-DEF T-ECON-13 (§22 and §26) | Fixed. §22.12 is the one owner row, holding both parts (URCS, and the Canadian MRE and interswitching known answers including the CPKC C$133,012 / C$133,012.50 and C$2,793,262 / C$2,793,262.50 fields). §26.11 keeps a prose pointer that describes the part run there. No content was lost |
| ID-40 lines in D7 (§22.4.4 reconciliation line, the §24 In/Out rows, `DecisionCard.reconciliation`) | Checked. All are case (b): decision cost against FA certified actual. The r4 additions add only GATE-FA-7's "reconciled to truth cash" (case b) and `econ.reconcile` |

### 3b. R3 carry-over

| Row | Status |
|---|---|
| CO3-5 (Canadian interswitching, SOR/88-41 ss.2–6) | Closed in R3 (§26.4 receipt-to-settlement design; D5 §17.4 delivered). No r4 change apart from the Prairie branch beside it |
| CO3-op-6 (LRSF amendments in force 2026-01-13) | Satisfied. The §26.3 LRSF row and both "in force 2026-01-13" statements in §26.6 date the amendments correctly, and no D7 text dates them to July 2025 (grep) |
| CO3-12 (1) held register text | Done (see 3c) |
| CO3-12 (2) GATE-CAP-1 surrogate-error fail | Done. The fail is coverage `Unresolved { SurrogateFailed { err } }` plus "heuristic, unbounded" (G-CAP-3), unless exact enumeration replaces the surrogate. "Fragile" stays for selection frequency only |
| CO3-12 (3) KILL-ECON-3 against BET-8 | Closed. I1's BET-8 now cites KILL-ECON-3's consequence, so no D7 change was needed |
| CO3-12 (4) key placement | Done. The §22.3 table and §22.8.1 both place `QuoteRef` and friends in `frr-core::key`, minted by `frr-econ::quote`. Registration in D9 §35.1 is I6's |
| CO3-12 (5) FX-MOW-6 | Done. Cited in the §26.9 §213.240 row, in the predicate table's header and in GATE-REG-3 |
| CO3-12 (6) GATE-ECON-7 first disposition | Done. GATE-ECON-7 carries the BD-0146 M1 exit disposition |
| CO3-12 (7) type lint (D7 141/143 at r3) | See §4 |

### 3c. Held blocks adopted (CO3-12 (1))

- **Fully adopted, verbatim or near-verbatim (12):**
  - GATE-FA-7, GATE-ECON-9, GATE-FA-4, GATE-DEC-1, GATE-DEC-3, GATE-FA-3, GATE-FA-5 and GATE-CAP-3;
  - KILL-DEC-1 and GATE-CAP-4 (their Measurement text);
  - GATE-ECON-7 (its Fail text plus the BD-0146 M1 exit);
  - OPEN-FA-2, merged with the existing row (benchmark dimensions: payload, book size, cold or warm state and concurrent load; MF-7, BD-0209).
- **Adopted with correction (4):**
  - **GATE-ECON-1.** The held fail pointer "See KILL-ECON-1" was **not** adopted. KILL-ECON-1 fires on the T-ECON-2 flip rate, not on externality recovery, so the row states its own fail.
  - **GATE-ECON-8.** Pass and Fail were clarified against the §22.12 knee comparison.
  - **GATE-REG-1.** The held "No regulatory output" fail is scoped to "no regulatory output that cites a blocked scope", and independently admitted rows stay releasable (MF-10, G-ECON-9).
  - **GATE-REG-3.** FX-MOW-6 is added beside FX-MOW-1…5 and the PTC exception fixture, with "Fail: owner milestone blocked for that machine".
- **Result.** All 16 held blocks are adopted. D10a §40.3 and §42.2 can reduce them to "owner row" (I6).

### 3d. I3 hand-offs (CO4-I3-1, CO4-I3-2)

| Hand-off | Applied |
|---|---|
| §23.4.1 quantity-only from §18; `MowCapex`/`MowOpex` built in §23 | Yes. The source list is rewritten, "already priced" is removed, and the comment on `MowCapex` says Paymaster builds it after `classify_work` |
| `PropertyAccount` and the `UnitsOfProperty` classification in D7 | Yes. `PropertyAccount`, `WorkClass` and `classify_work` are in §23.4.1 |
| Retirement keyed by the retired installation's vintage | Yes. `CapitalFlow::Retirement { installation, vintage: PropertyUnitRef }`, with the `PropertyUnit` register |
| Use D6 §18.6's names | Yes: `MowCategory`, `MaintainerRef`, `MowScheduleRef`, `MaintenanceProgramRef`, `CompletedWorkId`, `WorkAttemptId`, `WorkScopeRef`, `RealizedIntervention` and `RenewalNeed` |
| §22 `WindowValuation`: one owner, takes `MowScheduleRef`, single refusal site | Yes (§22.4.5, PO-ECON-13) |
| §22.9 `Delivered`/`Received` are workflow evidence and point to `CustodyTransfer` | Yes. The §22.9 mapping table states that neither triggers car hire by itself, and that the boundary is the one `UsageEvent::CustodyTransfer` per (car, lineage) of D5 §16.9 |
| §25 consumes `renewal_needs`; EC-1/EC-6 rule; `CapitalProjectRef`; default priors | Yes (§25.3, §25.4, §25.11) |
| §26 NOM-003 §4.3.6 turnout clauses | Yes. §26.9 Canadian and Mexican track-inspection row: weekly main-track, monthly other-track and semiannual component tasks as independent obligations, with D6's turnout fixture |
| §26 Canadian ss.7.6–7.10 | Yes. The §26.9 duty-and-rest row registers ss.7.1 and 7.6–7.10 as separate clauses, with the D5 §20.4 extension fixture (the 4 h boundary is not "more than 4 hours") |
| §26 operating-leg rights evidence (D5 §16.6 Rights row co-supplier) | Yes. New §26.10 Out row to §12 and §16: dated STB, CTA and Mexican instruments with `LawVersionId`/`DeterminationRef`, permitted traffic and activity, and validity |

### 3e. I1 hand-offs

| Hand-off | Applied |
|---|---|
| §22.5 "What C3 recommends instead": siding-only counterfactual | Yes. At μ = 30: 15.125 against 24.000 train-h/day, 8.875 × $1,500 = $13,312.50, plus $14,000, gives a break-even of $27,312.50/day; a $25,000 quote loses $2,312.50/day. The 6.25 train-h/day saving (30.25 → 24.0) screens the bundle but does not price the quote. Arithmetic checked; consistent with D1 §1.3(a) and NS-10 |
| Four-arm comparator-swap fixture | Yes. In §22.5, and in §25 "Siding-only counterfactual" (BD-0201). It must fail, because G-DEC-7's same-scenario rule cannot catch it |

### 3f. I5 hand-offs (CO4-I5-5)

| Part | Applied |
|---|---|
| (a) Car-serviceability applicability rows | Yes. §26.9 machine row and §26.3 register row cover 49 CFR §§215.9, 215.11 and 215.13; TC Freight Car Safety Rules Part I §§4.1–4.9 (with the interchange-inspection branch); and NOM-006-ARTF-2023 §§2.9.6–2.9.7.4 (with the defective-empty loading branch). §26.10 Out row to D8 `rule.car_serviceability` (RC-407) |
| (b) AFE record: authorized amount, cancellation charge, sign-off roles | Yes. `AfeRecord.authorized`, `AfeExposure { to_gate, committed, cancellation, basis }` and `signoffs: Vec<SignoffRequirement>` (roles only, ID-20) |
| (c) Payload-only exposure floor | Yes. §22.8.1 step 2: ℓ_floor = max(0, band reference − offered) × offered volume, evaluated by `frr-authz` from decoded fields; a quote without volume gets per-effect human release only |
| (d) Verb registry rows | Yes. `econ.cost`/`quote`/`reconcile`/`prospect` and `demand.fit` (§22.11); `ledger.project`/`certify` and `kpi.price-list` (§23.12); `card.build`/`voi`/`retro` (§24.9); `regime.show`/`audit`/`branch` (§26.10). Each row gives its kind and projection. `econ.reconcile` keeps its name under ID-40 (b) |
| (e) `DecisionCardRef` | Yes. `DecisionCardRef { id: DecisionId, digest: Blake3 }` (§24.3), the PO-DEC-2 card digest |

## 4. Binding-compliance fixes and type lint

- **CF-06.** The r3 §23.4.1 sentence "§18 emits capex, opex, retirement … as signed minor-unit amounts" violated "Section Gang states quantities, never money". Fixed via CO4-I3-1.
- **ID-56.** Two T-ECON-13 rows existed. Merged into one owner row.
- **MF-10.** The held GATE-REG-1 fail would have blocked all regulatory output. Scoped to the blocked scopes.
- **ID-20.** `SignoffRequirement` carries roles and basis only. Who holds the roles and how they sign stays in D8 §29.5's DoA row.
- **Type lint** (`lint/typelint.py`, non-opaque/opaque undefined names in D7 code; the same regexes in `lint/lintcmp.py` against the D7 slice of `PLAN_round3.md`, with the other drafts at their current state):
  - **Before:** r3 baseline 141/143 as reported in CO3-12; 174/141 when measured against today's other drafts.
  - **After:** 163/148.
  - **Resolved (15):** `AfeId`, `Basis`, `BranchAction`, `ClusterPortfolios`, `CostEnsemble`, `CrossBundleLink`, `DecisionClass`, `Portfolio`, `PossessionPlan`, `PropertyAccount`, `RetireRule`, `SignoffRequirement`, `StageGate`, `StageGateRecourse`, `WorldKey`.
  - **Newly flagged non-opaque (2):** `Ec6Afe` and `Never`, both false positives (unit enum variants followed by ` }`).
  - **Newly flagged opaque (9):**
    - handed off: `AffordabilityReceiptRef`, `CompositionWitnessRef` and `ReferenceClassRef`;
    - D6 §18 IDs used by name: `AssetId`, `InstallationId`, `RenewalNeedId` and `WorkScopeRef`;
    - `frr-core::key` or `frr-ledger` opaque keys stated in prose: `ScheduleRef` and `PropertyUnitRef`.
  - `PricingGap`/`GapKind`, `SolverBound` and `OmittedContextBound` were defined because the D7 text already named them without a definition.

## 5. What I could not verify

- **otc-cta.gc.ca** returned ECONNRESET and a TLS failure on every page, and was not worked around. The CTA straight-line distance reading, the "Zone 5" name and determination R-2023-178 (2023-09-18) therefore stay HYPOTHESIS. They come from search snippets only.
- **mcmillan.ca** returned 403 for its interswitching article PDF. Not worked around, not used.
- **Bill C-39.** The committee-amendment text (reported 2026-11-25) was not retrieved. D7 uses the first-reading clauses 208–214, and the row says to re-check them before any current-service use.
- **NOM-006-ARTF-2023.** The DOF publication date (2024-03-14) and effectivity (2024-09-10) come from I5's catalogue read. The SIDOF text I read does not print them.
- **Read by I3, not re-read by me:** TC Duty and Rest ss.7.1 and 7.6–7.10, and NOM-003-ARTF-2023 §4.3.6. Both are labelled as I3's reads in the rows.
- **49 CFR §§215.11 and 215.13.** I read §215.9 in full (GovInfo CFR 2025 XML). The §215.11 and §215.13 titles come from I5. The rows cite their scope, not their text.
- **Later SAT modifications** to RMF/RGCE 2026 after the 2025-12-27/28 publications were not checked. The row leaves this to the quarterly audit.

## 6. Hand-offs to other owners (not edited; also appended to R4_carryover.md as CO4-I4-1…5)

**I3 (D5 §15, D6 §18):**
- **§15 `UsageEvent` work variants.** Name the variants for §18's committed work-attempt usage, completion and retirement facts. They carry `WorkScopeRef`, `WorkAttemptId`/`CompletedWorkId`, asset and installation, `MowCategory` and `MaintainerRef`. §23.4.1 prices them through `PricingInput::Usage` and `classify_work`. Suggested names: `WorkAttempt`, `WorkCompleted`, `Retirement`.
- **`PropertyUnit` opening register.** Seeded from the §18 registry at scenario start (`source: None`).
- **`RealizedIntervention`.** Cite the `AfeRecord`/`CapitalProjectRef` it executes. §18 consumes the §25.11 Out AFE work orders.
- **D6 §18.6.** Its sentence "the duals-only refusal is implemented once, in §22's valuation request" is consistent with §22.4.5. Cite PO-ECON-13.

**I5 (D8):**
- **G-CAP-10.** `capital.cycle/1` and `capital.gate/1` act on `SelectedProgram` and whole forced bundles (`AfeRecord.bundle`).
- **EC-6.** §29.7's ℓ reads `AfeRecord.authorized` plus `AfeExposure.cancellation` (committed, to the next gate). §29.5's multi-party sign-off reads `AfeRecord.signoffs: Vec<SignoffRequirement>`.
- **Spot-quote floor.** §29.7 should cite §22.8.1's ℓ_floor formula. The accepted-portion exposure transfer comes from `QuoteAcceptance`.
- **Verb registry rows.** Supplied in §22.11, §23.12, §24.9 and §26.10. The undefined `AffordabilityReceiptRef` is the §29/§25 affordability receipt, so name its owner.

**I6 (D9, D10a, D10b):**
- **Registers.** Register PO-FA-11 and G-CAP-10. PO-FA-11 is already cited in BD-0148. G-CAP-10 needs a bead in BD-0199 or BD-0200, or in the D8 `capital.*` verb bead.
- **`frr-core::key`.** Register `QuoteId`, `QuoteRef`, `RfqId`, `ContractRef`, `TariffItemRef`, `AfeId`, `ScheduleRef`, `LeaseRef` and `FacilityRef`, and `CustodyIntervalRef` in `::service`.
- **Crate edges.** Confirm the `capital → ledger` edge and the §35.2 reverse-closure check.
- **Beads.** A `WindowValuation` bead in WP-26 or WP-49. BD-0201 for review items 3 and 6 and the comparator-swap fixture. BD-0203 for the PO-REG-5 Prairie and C-39 cases. BD-0192 for the fiscal fixture. BD-0148/0210 for the fuel partition control. BD-0284 for the predicate table. BD-0283 TASK-CAPITAL is confirmed.
- **Index.** Index the new type names (drafter notes, Round 4 additions).
- **D10a.** Shorten the 16 held rows to "owner row". `ReferenceClassRef` and `CompositionWitnessRef` need owners (proposed: `frr-capital`).

**I2 (D3):**
- §12.7 and App. J SRC-CA-014 should point to the dated §26.4 Prairie branches, keeping the straight-line reading as HYPOTHESIS.
- §12.7's operating-leg witness consumes the §26.10 rights evidence.

**I1 (D1):** none required (BET-8 already follows KILL-ECON-3). Optional: a glossary row for "Prairie extended interswitching".

## 7. Verification sources read this round (read-only; no large downloads; no header spoofing)

All read 2026-11-28:
- **Canada:**
  - Transport Canada, "Extended interswitching" page;
  - Budget Implementation Act, 2023, No. 1, ss.436–451 (Justice Laws), and CTA s.127.1 point-in-time (2023-06-22);
  - Bill C-39, first-reading text and LEGISinfo;
  - CTA annual report PDF (publications.gc.ca, TT4-95-2024), consulted for the interswitching context;
  - TC *Railway Freight Car Inspection & Safety Rules* Part I.
- **United States:**
  - 49 U.S.C. §10904 (GovInfo USCODE-2023 PDF);
  - 49 CFR 1152.27 (GovInfo CFR 2025 PDF);
  - 49 CFR §215.9 (GovInfo CFR 2025 XML).
- **Mexico:**
  - SAT RMF 2026 and RGCE 2026 PDFs;
  - NOM-006-ARTF-2023 (SIDOF 5720215).

## 8. Structural versus polish

About **60% structural, 40% polish** by edit volume:
- **Structural:**
  - Flow C as a whole: `AfeRecord`, `SelectedProgram`, the one capex emitter, keyed `CapitalFlow`, the vintage register, PO-FA-11, G-CAP-10 and the renewal encoding rule;
  - the dependency-order fix (item 1), charge components (item 2), the cross-bundle coefficients (item 3), atomic acceptance (item 4) and draw identity (item 6);
  - the single `WindowValuation` site and the three predicates.
- **Polish:**
  - register rows and FACT blocks (items 7, 8 and 9, car serviceability);
  - the held-block adoptions;
  - verb registry rows;
  - the T-ECON-13 merge;
  - history compression and wording.
- **Steady state.** No section was added. The structural changes fill gaps that blocked implementers; they do not widen scope. I expect round 5 to need only cross-draft wiring from these names, not new D7 structure.
