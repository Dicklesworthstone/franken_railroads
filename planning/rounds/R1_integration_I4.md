# Round 1 integration log: I4 (§22–§26)

Integrator I4, 2026-11-27. Review integrated: `planning/rounds/R1_review_D.md` (GPT-family, slice D, items 1–20).
File edited in place (and only this one): `planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md` (§22 Tariff, §23 Paymaster,
§24 Train Order, §25 AFE, §26 Rule Book). No section was deleted, and every round-0 heading and ID is still present. Where a change
replaces round-0 wording, the round-0 rule is either kept as a labelled default or diagnostic, or summarized next to the new text.

Binding context read: PLAN_SPINE, B8, MOR_FOLD_IN (MF-1…MF-18), INTEGRATION_DECISIONS (ID-1…ID-49), MOR_CLAIMS (C088, C089, C092,
C107, C108), the D10a §40.6 table and App. B.5, and the D10b App. H.2.3 table. Sibling logs R1_integration_I1, I3 and I5 were read for
handoffs that target D7.

Review items 7 and 13 target §21 Yard Check, which belongs to I2. They are out of scope and were not applied.

**Counts (18 in-scope items): 12 wholeheartedly agree, 6 somewhat agree, 0 disagree.**

## 1. Review items in scope

| Review | Item | Decision | What changed (D7, section) | Reason |
|---|---|---|---|---|
| D | 1. Freeze posting generations and recover ambiguous settlements safely | Wholeheartedly agree | §23.4.3: frozen `PostingManifest` with balanced `SourcePostingGroup`s; the idempotency key gains the part and generation (`…:p<k>of<n>:g<gen>`); FA identity is `vid = H(book‖principal_scope‖key)`. §23.5.3 and §23.5.5: a timeout yields `Indeterminate`, never `Planned`; `ProvenAbsent` needs a verified FA read plus a fenced writer; an atomic `PostBatch` is used only where GATE-FA-5 proves it applies. §23.6: new `PendingPair`, `PairSide`, `PartOutcome` and `PairState::Indeterminate` / `Voided { neutralization }`, with CAS on the pair version. §23.16: new FA-RAIL-ACC-18 (ambiguous and multipart outcomes) and neutralization obligations | A retry after a lost acknowledgement could post twice or split a group across the FA limits (128 rows, 32 legs, 8192 bytes). Retries are now keyed to a frozen manifest, and an unknown outcome is never treated as absent |
| D | 2. Give cash, accrual and settlement distinct event semantics | Wholeheartedly agree | §23.4.1: `TruthCashEvent` becomes `TruthEconomicEvent` with `Recognized`, `CashMoved` and `NonCashResolution` events that share an `EconomicLegRef`. §23.4.2 `project()` signature. §23.9, §23.12 and §22.6: K-EV and the reward read a typed cash-only view plus the §28.4 continuation (ID-19), with the firm or consolidated perimeter declared up front. §22.9 and §22.11 now use `EconomicLegRef`. §23.6 "where it runs": training emits cash only on the simulated payment event. PO-FA-1 extended (partial collection after close, later write-off, net two-carrier payment, earned-as-paid mutation) | Round 0 let an accrual be valued as cash and then again when paid. CF-06 is kept: one typed event stream, a pure projection, and no training-loop double-entry ledger (ID-21). FA remains the book of record. Not a reversal |
| D | 3. Enforce what the capital program can know at each stage | Wholeheartedly agree | §24.5 and §25.3: `StageInformationSet` on every adaptive policy (nonanticipativity). §24.6 and §25.7: perfect-foresight values are labelled as bounds, not policies. §25.8: least-squares Monte Carlo fits on discovery paths and scores on separate paired paths. New G-DEC-11 (anticipative recourse) and G-CAP-9 (scenario-indexed stage-gate recourse) | Round 0 allowed a stage-2 decision to condition on information that arrives later. A best-in-hindsight comparator remains as a labelled bound |
| D | 4. Stop C3 on a decision bound and price each consequence once | Somewhat agree | §22.4.2 steps 1 and 3–5 rewritten: pairing on §15.10 `DrawKey`s (ID-46); one economic component and one pricing basis per consequence; composite rates declare what they displace; a fixed final look by default; admission only when the paired decision interval lies inside one decision region; `Indeterminate` at the cap. §22.3 `AdmittedErrorEnvelope`. DR-5 bounded approximation rewritten. Arithmetic corrected to 128 / **39** / 13 and labelled HYPOTHESIS. PO-ECON-3, KILL-ECON-1, KILL-ECON-2, GATE-ECON-1, GATE-ECON-2 and GATE-ECON-8 amended (false decisions, valid admissions, unresolved cases and core-seconds on the same tasks; a narrow interval with poor coverage fails) | **Agree** with the stopping rule, single pricing and the error envelope. 128 × 0.3 = 38.4 rounds up to 39, so the reviewer is right. **Kept** the round-0 ρ_CRN ≥ 0.7 test in GATE-ECON-2 and T-ECON-4 as a labelled diagnostic beside the reviewer's decision-resolution measure, because it is still the cheapest early signal for KILL-ECON-2. Round-0 "C2 + R" in KILL-ECON-1 conflicted with G-ECON-2 and ANTI-05, so it was removed |
| D | 5. Value the study policy the railroad can actually execute | Somewhat agree | §24.4: EVSI by a frozen follow-up policy scored on independent paired draws; the nested-MC bias is explained (Rainforth et al., ICML 2018); certified zero; attainable-study receipt; buy rule; EVPI only as `evpi_bound` for upper-bound discards. §24.3 schema fields. GB-DEC-1 recomputed (threshold 3.50/24.77 ≈ 0.1413; first positive EVSI above a ≈ 0.8587; break-even a = 1 − 2.70/24.77 ≈ 0.8910; table 0.016, 0.264, 0.400, 1.131, 1.750). PO-DEC-1, PO-DEC-6 and GATE-DEC-1 amended | **Agree** with the substance and the arithmetic, which I recomputed. **Kept** the χ² test over K closed-form problems and the conjugate known-answer toys in GATE-DEC-1 and PO-DEC-1 next to the exact fixtures, because they test the simulation estimator, which the exact fixtures do not reach |
| D | 6. Resolve U.S. commercial applicability for the specific action and movement | Wholeheartedly agree | §22.8 and §26.3–§26.5: applicability is resolved per action and movement (common carriage under 49 U.S.C. §11101(a)/(c)/(d); contracts under §10709(c)(1)/(f); EP 661 and 72 FR 45384 for fuel surcharges, "applicable only to regulated traffic"; Part 1333 demurrage §§1333.1–.5; §11102(c)(1) reciprocal switching; §10707(d)(1)(A) "less than 180 percent"). `ScreenResult` gains `Unresolved` | Verified on uscode.house.gov, govinfo and eCFR/LII. A rule now applies only when its scope predicate is proved for the movement |
| D | 8. Find enabling bundles from route feasibility and audit the whole portfolio | Somewhat agree | §25.3: AND/OR `RoutePrerequisite { Candidate, Existing, All, Any }`. §25.5 step 5: inclusion z_i = Σ x_{k,p}; corrections relative to value already credited; replay of the full program and challengers, including overlapping bundles. GATE-CAP-2 now covers every cross-cluster bundle residual. A-CAP-3 census | **Agree** with route-derived bundles and the whole-portfolio replay. **Kept** the round-0 5%-of-combined-value re-solve trigger (at most three rounds, then `Unresolved { CrossClusterDrift }`) as the DESIGN default. The reviewer replaced it with a decision-margin test but set no default, which would leave the trigger unspecified |
| D | 9. Resolve a dated bundle of applicable law, orders and approvals | Wholeheartedly agree | §26.3: `RegimeVersion { instruments, actions, cut, scope, basis }`, `RegimeBasis { Recorded, Hypothetical }`, `Applicability { Applies, OutsideScope, Unresolved }` and `resolve()`. Current-use and historical freshness separated. §24.3, §24.5 and §24.8 cite `RegimeVersion` | One statute row could not represent a docket order or approval in force on a date. Hypothetical regime paths stay labelled and are never shown as recorded law |
| D | 10. Require an independent capacity outcome and validate year-type compression | Somewhat agree | §25.4 new R006 DESIGN paragraph (predeclared capacity outcome); §25.12 capacity-outcome experiment; new **GATE-CAP-4 (proposed)** and G-CAP-8. §25.6 compute paragraph relabelled HYPOTHESIS (MF-4, ID-44): 585 core-s per portfolio; 101 core-days is the whole 56-portfolio cluster campaign (56 × 13 × 200 × 20 × 3 core-s), not one portfolio. Year-type compression is keyed on carry-over state (OPEN-CAP-2) | **Agree** with the outcome record and the compression test. I checked the arithmetic (8,736,000 core-s ≈ 101.1 core-days). GATE-CAP-4 is a new gate, so it is marked *proposed* until D10a §40 registers it and D9 WP-57 links it |
| D | 11. Model Canadian grain payouts and interswitching as distinct proceedings | Somewhat agree | §26.3, §26.4 and §26.6: MRE payout and penalty under CTA s.150(2)/(6) and SOR/2001-207 ss.2–4 (5% or 15% of the whole excess at the 1% tier; WGRF; the 10-day decision and 30-day payment clocks). Interswitching eligibility under s.127(2)/(4), s.127.1(1)/(3), long-haul s.129 eligibility and exclusions, the **s.134(2)** distance limit and the s.135(1)(a) rate component. R-2025-197 interim tables. FACT block for the R-2025-214 release, with arithmetic (CPKC excess C$2,660,250; penalty C$133,012.50; total C$2,793,262.50). T-ECON-13 | **Agree** with the separation. **Corrected:** the 1,200 km / 50% limit is in s.134(2), not s.129. The R-2025-214 date (17 or 19 December 2025) is left unresolved in the §26.3 row; only the canada.ca release was readable. "Within 30 days" became "no later than 30 days" (s.4(3)) |
| D | 12. Make Mexican access and tariffs executable at instrument scope | Wholeheartedly agree | §26.3, §26.4 and §26.6: LRSF arts 35, 36, 36 Bis, 36 Ter, 40, 46 and 47 read from the current consolidated text (last reform DOF 2025-11-14, art. 5 only); ATTRAPI as the regulator; trackage and interconnection as scoped determinations (`TrackageBasis`, `SwitchingPredicate::CompetitiveService { necessity }`). §22.7.4 and §22.9 cite them. OPEN-REG-6 keeps the current competition authority open | Verified on the Cámara de Diputados PDF. Access rights now follow the instrument and order that created them |
| D | 14. Resolve charge authority before computing an invoice | Wholeheartedly agree | §22.8: authority-first DESIGN; `ItemizedCharge` / `ChargeLine` with `ChargeAuthorityReceiptRef`; U.S. demurrage under Part 1333; new PO-ECON-11 and G-ECON-10. §26.3 Part 1333 row. OPEN-REG-4 rewritten (applicability fixtures, governing instrument, PO-ECON-11; OD-11 and E093 kept) | A charge computed before its governing rule, payer and notice are pinned cannot be audited. Part 1333 was read on eCFR |
| D | 15. Qualify demand-sensitive decisions over joint response and equilibrium sets | Somewhat agree | §22.7.2: `AdmissibleResponseSet` and `EquilibriumStatus { ConvergedFromTestedStarts, MultipleFixedPoints, Oscillating, Unresolved }`. §24.6 model-conditional rankings re-evaluated over the joint set (an interior reversal counts), plus the equilibrium bullet. New PO-ECON-9 | **Agree.** **Kept** A-ECON-4's round-0 "converges within 10 iterations for most capital cases" as a falsifiable assumption with its census, because it gives the default iteration budget its test |
| D | 16. Separate interchange custody, billing, incurred amounts and payment | Wholeheartedly agree | §22.9: `CarHire { owner, liable_party, custody: CustodyIntervalRef, terms }`; `SettlementPath::SeparatelyQuoted { segments: Vec<BillingSegmentRef> }`; car hire with time and mileage components; Rule 11 segments; identity and handoff DESIGN; new PO-ECON-12 and OPEN-ECON-3 | Verified on CN eBusiness (Rule 11: one payer per segment; one invoice per carrier), the Railinc ISS manual (Rule 11 Notification Parent Waybill and Child Revenue Waybills linked by N8A) and the Railinc car-hire page ("time and mileage"; CHARM; CHDX). The car-hire row cites DR:104 and is labelled FACT[U] (D1:105) |
| D | 17. Ship prospecting evidence early and measure incremental lift separately | Wholeheartedly agree | §22.10: dated facility and service evidence; M2 evidence packs; lift measured only after GATE-ECON-10. GATE-ECON-6 amended; GATE-ECON-10 row added to §22.15 (MF-10; minted in D10a App. B); new KILL-ECON-3 | The evidence pack has value before any lift claim, and MF-10 requires the time-cut label audit first |
| D | 18. Use §28.4 for terminal value and keep the signed contribution | Wholeheartedly agree | §24.3: `TerminalReport { receipt, baseline, delta_ev, discounted_delta_terminal, delta_operating, share_of_incremental: Option<SignedQuotient>, status }`. The `terminal-dominated-incremental` rule is cited from §28.4. §25.10: `AfeTerminalInputs { perimeter, markets }`; `RankAgreement` with `decision_margin_preserved` and `held_out_challenge`; the sign-reversal rule. All of §24 and §25.10 cite §28.4 and define nothing of their own (ID-19) | A share of a contribution whose sign can flip is undefined. Keeping ΔEV, ΔTV* and the operating part signed makes it well defined |
| D | 19. Complete the operating-rule fixtures before they qualify the gym | Wholeheartedly agree | §26.9: violations versus dated response obligations (`Obligation` gains `opened_by`, `extent`, `satisfied_by`, `outcome`); a terminating violation follows the §27.6 rule 4 closure contract. US HOS row defers to §20.4. Canadian duty and rest is a FACT with Transport Canada effectivity; Mexico refuses under ID-10. The §213.237 row was re-read (shorter interval for Class 4–5 and qualifying Class 3; "whichever interval is longer" with a 5-year limit for other Class 3; targets 0.1 / 0.09 / 0.08; (c), (d)(2), (g), (h)). §236.0(c)(2)/(d)(2) shared predicates; OPEN-REG-12 rewritten; OPEN-REG-8 cites Transport Canada; EP 787 comparisons pin each carrier's methodology (STB PR 26-10). §23.9 keeps K-OTD and K-ISP as versioned metrics | Verified on LII, eCFR, Transport Canada and STB. The round-0 §213.237 text gave the 0.09/0.08 targets only for Class 4–5 and left out the ordinary Class 3 branch. That is corrected |
| D | 20. Correct the FA scale evidence and benchmark the actual posting path | Wholeheartedly agree | §23.3 FACT row: the README's 4,174 → 40,473 is a forensic procedure-query vertex scan, and posting throughput is unmeasured (MF-7). FD-FA-RAIL-2 restated as a direct posting benchmark. T-ECON-9 (B5 T-009) times preparation and codec cost, direct FA publication, end-to-end bridge publication and verification separately on the pinned binary, counting durable committed parts and certified episodes, including failures and retries. A-FA-2 and OPEN-FA-2 restated | MF-7 binds. The pinned FA README was read directly |
| D | 7. Yard Check evidence types (§21) | Out of scope | None | Belongs to I2 |
| D | 13. Coverage scoring and prospective eligibility (§21) | Out of scope | None | Belongs to I2 |

## 2. Cross-draft defect rows fixed in D7

**D10a §40.6 "Cross-draft consistency findings"**

| Row | Finding | Fix in D7 |
|---|---|---|
| 9 | FD-FA-RAIL-2 cites the 4,174 → 40,473 vertex scan as posting-cost evidence (MF-7) | §23.3 FACT row and FD-FA-RAIL-2 now call it a forensic procedure-query scan, used only to choose book sizes. Posting cost is measured directly (T-ECON-9, GATE-FA-1, A-FA-2) |
| 12 | GATE-ECON-6 has no label audit before a lift claim (MF-10) | GATE-ECON-10 row added to §22.15; GATE-ECON-6 runs only after it; §22.10 decision-evidence DESIGN |
| 20 | PO-ECON-10 duplicates PO-GYM-15 (ID-25) | PO-ECON-10 tombstoned → PO-GYM-15 in §22.15. §22.7 and the T-ECON-12a row now reference §27; the drafter note records the resolution |
| 29 | Bare B-file test IDs (ID-23) | Every bare B5 `T-0nn` in D7 was re-keyed to `T-ECON-n` with "(was B5 T-0nn)" provenance: T-ECON-1, 2, 4–11, 12a, 12b, 13 and 14. A grep finds no bare B-file test IDs left |

**D10b App. H.2.3 "Conflicts to fix"**

| Row | Finding | Fix in D7 |
|---|---|---|
| 20 | "Per-post cost grows with book size" (MF-7) | The sentence is gone. §23.3 states that per-post scaling is unmeasured, and A-FA-2 is a HYPOTHESIS tested by direct measurement |
| 21 | FD-FA-RAIL-2 evidence is the scan growth (MF-7) | FD-FA-RAIL-2 is a direct posting-cost measurement (V34; TARGET p99 ≤ 2 s at 10⁵ entries on the registered workload), as the row asks (its BD-0209 cross-reference is D10b's) |
| 22 | OPEN-FA-2 says "the cause of FA's O(n) per-post growth" (MF-7) | OPEN-FA-2 now asks whether rail posting shows material book-size growth at all; the default is "unmeasured" |
| 37 | The computed flag "lives on §29's release receipt" (ID-20) | §24.1 and the §24.2 verdict row: the flag lives on the Cab envelope (§31), computed only by `frr-authz` (§29); there is no field on the card. The drafter note records ID-20 |
| 39 | K-EV and terminal value "of §25.10" (ID-19) | §23 and §24 cite §28.4 as the only definition. §25.10 supplies only `AfeTerminalInputs` and the rank-agreement test and defines nothing of its own |
| 44 | Proxy admission rule (τ alone vs τ plus the same top choice; "share > 0.5") (ID-19) | §24.3 and §25.10 cite §28.4's single rule (τ, the same top choice and a decision-preserving error bound). The signed `share_of_incremental` replaces "share > 0.5" (item 18) |
| 47 | "FACT (DR:270)" for MRE figures (D1:105 rule) | The MRE figures are now FACT from a cited primary source, the CTA release of 2025-12-19 on R-2025-214 (canada.ca, read round 1). DR:270 is kept as provenance. FACT is used only where the primary source was read; the determination's own text stays unread (§5) |

**ID-48 MOR assignment to my sections:** R006 → §25 AFE. Added the §25.4 predeclared capacity-outcome DESIGN, the §25.12 experiment, **GATE-CAP-4 (proposed)** and G-CAP-8.

## 3. Binding-compliance fixes nobody asked for

| Binding rule | Fix |
|---|---|
| ID-28 (HOS mapping) | The §26.9 HOS row and the §26.3 §21103 row now defer to §20.4 instead of restating "276 h/month, 30 h/month limbo". I added a §26.3 instrument row for FRA's 77 FR 12408 interpretation and 49 CFR Part 228, versioned separately from the statute so that §20.4's reading is pinned. It cites I3's verification and I3's proposed amendment P1 to ID-28 item 2 without adopting it. Sourced emergency exceptions were added to the fixture column |
| MF-13 (legal floors) | §26.3 row for 49 CFR 240.201, 242.101/105, 218.123, 220.61, 236.1005/1021, LRSF art. 40, E-SIGN §7001(h) and Part 271, per MOR C088. Doctrine item 10 aligned |
| MF-4 / ID-44 (compute) | The §25.6 per-portfolio cost and the campaign figures are labelled HYPOTHESIS in core-seconds, to be measured on a scheduled allocation |
| MF-7 (FD-FA-RAIL asks) | §23.11 now has MXN as P0 (FD-FA-RAIL-1); party kind `Carrier` and document kinds `Waybill`, `InterlineSettlement`, `CarHireStatement` and `DemurrageInvoice` (FD-FA-RAIL-8); cross-book translation, consolidation and pairing (FD-FA-RAIL-9); and direct posting scale (FD-FA-RAIL-2), ranked per ID-22 |
| Spine §7.12 / G-ECON-2 / ANTI-05 | KILL-ECON-1's round-0 consequence "use C2 + R" added URCS to a decision sum. It now reads "retire routine C3 calls within qualified C2 or bounded-approximation support; retain URCS as a side view". Following I1's handoff A6 and D1 NS-10, PO-ECON-8 now mutates the URCS row for C2 as well as C3 |
| D1:105 (FACT[U]) | The DR:104 car-hire row is labelled FACT[U] |
| ID-40 ("reconciliation") | All ten D7 uses are case (b) (comparison against a certified external value). None needed rewording |
| ID-46 | §22.4.2 pairing uses `DrawKey` |
| MF-2 / §27.6 rule 4 (I5 handoffs E-1 and E-6) | §26.9 states that a terminating violation is evaluated on truth and its actor disclosure follows the task's closure contract, so a machine `Step` is an evaluation-channel record. §28.3's atoms compile from the same versioned rows |
| D2 §9.2–§9.3 (I1 handoff A5) | §24.4 records a certified zero-EVSI as a D2 §9.3 irrelevance-finding stability witness. Candidate studies come from D2 §9.2's unused-evidence register, so a probe is priced once |
| Internal pointers | The drafter-note pointer to §23.12 was corrected to §23.11. The ID-list line points to §22.15 for GATE-ECON-10 |

## 4. Proposed changes to binding decisions

**None.** Each of these was checked and is not a reversal:
- `TruthEconomicEvent` refines CF-06 / ID-21. It keeps one stream, a pure projection and no training-loop double-entry ledger.
- The KILL-ECON-1 rewording enforces spine §7.12 and G-ECON-2, and matches I1's BET-4 rewrite.
- The ID-28 rows defer to §20.4. Whether to amend ID-28 item 2 is I3's proposal P1, and I take no position on it here.
- GATE-CAP-4 is a new gate under ID-48. It is labelled *proposed* only because §40 has not registered it yet.

## 5. What I could not verify

- **R-2025-214.** Every otc-cta.gc.ca page failed (certificate error, then a timeout).
  - The figures come from the canada.ca CTA release dated 2025-12-19.
  - A French index snippet lists the determination as 2025-12-17, so the date is unresolved in the §26.3 row.
  - The release gives the penalty as C$133,012. I could not confirm that the determination's own text states it.
- **The final 2026 interswitching determination.** Only the R-2025-197 interim rates (Canada Gazette, 13 Dec 2025) were confirmed. The redetermination wording was seen only in search-result text.
- **The current Mexican competition authority.** It stays under OPEN-REG-6.
- **EP 661.** I could not check whether the decision itself excludes contract traffic explicitly. 72 FR 45384 says "applicable only to regulated traffic", and the full decision text is OPEN-REG-5.
- **FA `PostBatch`.** I did not establish whether it covers the external-subledger path. D7 conditions atomic batches on GATE-FA-5.
- **MF-13 CFR sections.** These were taken from MF-13 and MOR C088 (binding), not re-read this round.
- **EP 787.** I did not read the §1251 regulatory text. D7 relies on STB PR 26-10 (carrier-specific methodology; weekly reporting from 2026-07-08).
- **§213.237(d)(2) and (g)/(h) wording.** It was read through a summarizing fetch of LII, not eCFR directly.
- **77 FR 12408.** I relied on I3's full govinfo read and did not re-read it.
- **CN Rule 11.** The CN help page does not use "junction" or "gateway". The gateway fallback comes from CN's separate published-price page. RIC 6007-O was confirmed by title only.
- **Compute figures.** The arithmetic was checked, but the 3 core-s per simulated year is B5's illustrative 1 µs/event and is unmeasured (HYPOTHESIS).

## 6. Handoffs to other owners (not edited; flagged)

| Owner | Item |
|---|---|
| D8 §28.4 (I5) | About D8:675, "FACT (D7 §23.4.1): TruthCashEvent carries both kinds" is now stale. D7 has `TruthEconomicEvent` (`Recognized` / `CashMoved` / `NonCashResolution`), and K-EV reads the cash-only view. The per-diem accrual line should match |
| D10a §40 register | Row 485, KILL-ECON-1, still reads "C2 + R"; align it with D7. Register GATE-CAP-4 (proposed), G-CAP-8, G-CAP-9, G-DEC-11, G-ECON-10, FA-RAIL-ACC-18 and PO-ECON-11/12. Update the GATE-FA-5 row to ACC-01…18 and note PO-ECON-8's C2 extension |
| D10a App. B.5 | Add T-ECON-1, 2, 4–11, 12a, 12b, 13 and 14 to the test-ID table |
| D9 §35 WP-57 | Link GATE-CAP-4 (it lists only GATE-CAP-1…3). The §35.2 placement of the shared terminal receipt also needs confirming |
| D1 BET-4; D10b App. E.3/E.4/E.5 | Sync with the §22.4.2 stopping rule and the GATE-ECON-1/2/8 reporting |
| §29 (D8) | Confirm ID-20: `frr-authz` sets the flag on the Cab envelope |
| §18 (D6) and §20 (D5) | Fixture companions for the added §213.237 cases and the Canadian duty-and-rest effectivity |
| §21 (I2) | The PTC continuation, absent-evidence and scope-mismatch cases under PO-REG-7 |
| D2 §9.2–§9.3 | Confirm the cross-reference from §24.4 |
