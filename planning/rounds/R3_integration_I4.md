# Round 3 integration log: I4 (§22–§26)

Integrator I4, 2026-11-28. Review integrated: `planning/rounds/R3_review_D.md` (GPT-family, slice D, items 1–10).

**Edited file.** Only `planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md` (§22 Tariff, §23 Paymaster, §24 Train Order, §25 AFE, §26 Rule Book), edited in place with the Edit tool. The file went from 2,625 to 2,809 lines.
- No section was deleted. Every heading of the round-2 file is still present (checked by a heading diff), and one subsection was added: §22.8.1.
- No new IDs were minted and no retired ID was reused. New content lives in new types and in expanded rows under existing IDs. The drafter-notes comment lists the round-3 additions.
- Where a change replaces round-2 wording, the old rule is kept as a labelled default, a history note or a diagnostic. Examples: the round-2 `Fuel` shape is kept as a comment; B5's stale-rate expectation is kept as a HYPOTHESIS; the χ² check is kept in GATE-DEC-1.
- Code fences and comment blocks are balanced, and every table row has the same column count as its header. Two pre-existing §23.3 rows had unescaped pipes inside code spans, and those pipes are now escaped.

**Binding context read.** PLAN_SPINE, B8, MOR_FOLD_IN (MF-1…MF-18), INTEGRATION_DECISIONS (ID-1…ID-57), my R2 log (`R2_integration_I4.md`), `R2_validation_fresh_eyes.md`, `VALIDATION_round2.md`, `R2_carryover.md`, `R3_carryover.md`, R3 review A item 7 (the source of CO3-5) and `R3_integration_I5.md`.

**Out of scope.** Review item 4 targets §21 Yard Check (D4) and BD-0188, which belong to I2 and D10. It was not applied.

**Counts (9 in-scope items): 8 wholeheartedly agree, 1 somewhat agree, 0 disagree.** Also applied:
- the fresh-eyes validation items (§3, including the coordinator's fix 3 for Flow A);
- the VALIDATION_round2 residuals (§3a);
- R2 carry-over CO-8 and CO-9 (§3b);
- R3 carry-over CO3-5 and CO3-8 (§3c);
- the three I5 companion edits (§3d);
- the I3 hand-offs from R3_integration_I3 §9 (§3e).

## 1. Review items in scope

| Review | Item | Decision | What changed (D7, section) | Reason |
|---|---|---|---|---|
| D | 1. Value the capital policy that will actually run | Wholeheartedly agree | **§24.5:** new `StageInformationSet { gate, principal, observable_digest, witnesses }`, with a doc comment and a round-2 note. The Information-sets bullet now covers construction, freeze, refusal and one scenario set. **§25.5/§25.7:** `PortfolioValueOracle::value(&self, s, policy: &StageGateRecourse, set, tier)`; `PortfolioEval` gains `policy_digest`, `scenarios: ScenarioSetDigest`, `leaves`, `valuation` and `terminal` (`se` is kept). The "DESIGN · Program" bullet is rewritten as sub-bullets, and PO-CAP-3 is rewritten | Round 2 valued a portfolio under a policy other than the stage-gate recourse it executes. The value must be for the policy that runs, on observables only (nonanticipativity, G-DEC-11). This is consistent with ID-19, since terminal value stays §28.4's |
| D | 2. Derive freight bills from commercial triggers and stable charge identities | Wholeheartedly agree | **§22.9:** new `ChargeId(Blake3)`; `CommercialTrigger { charge, shipment, occurrence, authority, evidence, revision, supersedes }`; `BillableOccurrence { Linehaul { scope, unit }, Accessorial, Incentive }`; `BillingSegmentRef` gains `from`/`to`. "No double counting" and "Close the handoff" become "DESIGN · Billing basis" and "DESIGN · Close and settle", which keep all of the old content. **§22.15:** PO-ECON-1 is rewritten, with its property tests kept. **§23.4.1:** the "Waybill movement" row becomes the `CommercialTrigger` row, and `Revenue` and `Interline` carry `charge_id` | A bill keyed by movement events double-counts on replay and revision. A stable charge identity with explicit supersession makes billing idempotent, which fresh-eyes Flow A item 1 also needed |
| D | 3. Separate fuel acquisition, consumption and payment | Wholeheartedly agree | **§23.4.1:**<br>- the three-stage text is rewritten;<br>- new `PricingInput { Usage, Commercial, Supply }`, `SupplyReceipt` and `FuelFlow { Acquired, Issued }`;<br>- `Recognized.opens: Option<PaymentTerms>` decides whether an open item exists;<br>- a scoped `PricingGap` with the `price_episode` dispatcher;<br>- "DESIGN · Fuel stock and attribution" (Acquire, Issue, Group), "Fuel valuation" and the fuel fixture (100 L at CAD 2; 80 + 20 + 100 = 200).<br>**§23.4.2:** `PolicyKind::FuelInventory`. **§23.4.3:** posting rows for `Fuel { Acquired \| Issued }`. **"When cash moves":** the fuel row. **§23.16:** PO-FA-1 adds the fuel fixture and a payable-on-burn mutant. The round-2 `Fuel` shape and the CO-8 sentence are kept | Burning fuel is not buying it. Round 2 created a payable on consumption, so inventory and supplier terms could not be modelled. A gap is now scoped to the episode it blocks. "Never priced at zero" is kept (CF-06) |
| D | 4. Enroll physical incidents and measurement lineage in flow holdouts | Out of scope (I2; BD-0188 is D10's) | None | Targets §21 (D4) |
| D | 5. Put the legal clocks and cash obligations into branch exit | Wholeheartedly agree | **§26.7 US:** FACT from the GovInfo 2025 text of 1152.27/.29 (two clocks, terms, and the (c)(1)(ii) and (c)(1)(iv)(D) escrow formulas). The DESIGN makes intent and offer separate actions, sends escrow to liquidity and keeps the fair-market-value floor. **§26.6 Canada:** full FACT sub-bullets for ss.145–146.1 (with the CAD 600,000 s.146.1 illustration), and a rewritten DESIGN. **§26.7 Mexico:** arts. 11, 14, 18 and 20–21, with a new art. 11 FACT. New "Branch-state fixtures (OPEN-REG-7)" for US, CA, MX and a mutant (BD-0201). **§25.8:** "Rule Book supplies" is split by country, and AFE exercises pass surviving obligations to Paymaster and §28.4. **§23.4.1/§23.4.3:** `StatutoryFlow::BranchDiscontinuanceCompensation` and its posting row. **§26.3:** the CTA ss.141–146.1/Schedule I row; the 1152.27/.29 row now cites GovInfo 2025 vol. 8, and its pending marker is removed | Branch exit was a status label. The statutes create dated clocks and cash obligations that change the AFE decision. All of them were re-read in primary text (§7) |
| D | 6. Make the EVSI gate executable from one known-answer contract | Somewhat agree | **§24.3:** `InformationOption` now carries `weighting`, `by_law: Vec<StudyLawValue>` and `witnesses: Vec<StudyWitness>`. New `StudyLawValue { law_digest, evsi: Option<…>, evpi_bound: Option<…>, attainable_net_bounds }`, `StudyWitness { ChangesFeasibleAction, ReversesRanking, NarrowsBound }` and `StudyOutcomeRef`. **§24.4:** the Buy rule is rewritten as six sub-bullets: positive conservative net advantage, no buy at exactly zero, the same policy across an elicited family, comparator optimization error, support-only witnesses, and EVPI only as a bound under G-DEC-8. **§24.13:** GATE-DEC-1 is TARGET, with exact points a = .80, .86, 1 − 2.70/24.77, .95 and 1, the irrelevant-signal tie, and late delivery. It requires 100 campaigns, a false-buy UB ≤ .10 and a detection LB ≥ .80 by one-sided exact binomial with familywise .01, and it keeps χ² as an estimator check and the potency mutants. **§24.10:** the suite row is aligned | The type gap is real: a `SupportOnly` set cannot fill `Estimate<Money>`. The exact oracle settles the 0.8910 vs 0.8918 conflict, and I verified the arithmetic (EVSI(.86) = 0.016; the first positive EVSI is above 0.8587). "Somewhat" because the 100/.10/.80 numbers are synthetic defaults, not evidence-based. They are labelled TARGET, as the reviewer says. I also added a typed home (`StudyWitness`) for the support-only witnesses that the review's diff named without a type |
| D | 7. Distinguish Mexican registered maxima from applicable tariffs | Wholeheartedly agree | **§22.10:** "Mexico coverage" is rewritten as sub-bullets: three things with three receipts, typed gaps, separate dispositions, the confidential lane, and the WP-40 delivery note. **§26.6 Mexico:** the FACT is rewritten from a re-read of arts. 36 Ter, 46 and 47. It covers registrant roles (concessionaires, assignees, permit holders), diverse-service catalogs and change registration, the negotiated-rate exception's named parties, and art. 47's tariff for the requesting user within 30 calendar days. The DESIGN adds registrant role, rendering rules, gaps, product and four fixtures. **§26.4 docket:** split into preliminary opinion, publication (DOF No. 029/2026, 2026-02-05), finding (1,768 of 1,772, counted from the DOF text), later steps (CNA notices published 2026-11-18, including an order of 2026-11-11 admitting evidence) and what the artifacts support. **§26.3 LRSF row:** the date is confirmed, and issuance, publication and procedural notices are registered separately | Verified against the LRSF texto vigente, the DOF issue PDF, the CNA investigation index and the CNA list notices. Generalizing the concessionaire–user exception to every registrant would apply an unsupported rule |
| D | 8. Give the regulatory audit a pass condition independent of the number of defects found | Wholeheartedly agree | **§26.3 "Register audit":** denominator and dispositions; the stale rate becomes a HYPOTHESIS and a diagnostic; Part 1145 stays a planted error (ID-41) as a separate potency fixture. The fetch text keeps the `frr-src` details. Status derivation now covers evidence, unchanged digest, changed digest and history, and failures add the docket-event suspension. **§26.11 T-ECON-11** and **§26.14 GATE-REG-1:** pass conditions with the stale and stay mutants | A gate that passes on finding defects is not a gate. Byte-identical law text with a separate stay is already modelled (`LawStatus::Stayed`), so the audit should use it. ID-41 is preserved |
| D | 9. Close the continuous-testing annual report through the owning reducer | Wholeheartedly agree | **§26.3 §213.240 row:** FACT from GovInfo CFR 2025 vol. 4, with the eCFR of 2026-11-25 and FRA's 2026-10-14 PRA notice; the pending marker is removed (CO-9). **§26.9 §213.240 machine:** the (g) text is quoted, with its nine report fields. A new DESIGN adds a filing obligation keyed by owner and calendar year with a segment roster, due 45 days after year-end, satisfied only by its own filing evidence. There are three new fixtures, and a mutant that discharges the filing from field verification must fail. **Cross-draft comment:** CO-9 is marked resolved | I verified (g) myself on GovInfo (85 FR 63389) and found the PRA burden row "(g) Annual reports to FRA". D6 §18.5 and BD-0231 are I3's and D10's |
| D | 10. Keep operating ratio defined at zero expense and close the variance bridge | Wholeheartedly agree | **§23.9:** a zero numerator with a positive admissible denominator gives OR = 0. The OR walk adds the symmetric arithmetic bridge outside the positive expense domain (expense piece ΔE_k·(1/R₀+1/R₁)/2; revenue piece −ΔR_k·(E₀+E₁)/(2R₀R₁)), with the exactness identity, the undefined case for R only, the worked example and a scope note (K-EV is unchanged). **§23.16 PO-FA-9:** the fixture is (0,100) → (20,200), requiring OR 0 and 0.10 and a bridge of +0.15 and −0.05, plus a zero-expense mutant | I verified the arithmetic and the exactness of the two-order average algebraically. This is a reporting change only, so spine §7.11 is untouched |

## 2. Proposed changes to binding decisions

**None.** No adopted item reverses PLAN_SPINE, B8, MOR_FOLD_IN or INTEGRATION_DECISIONS. I checked the closest cases:
- **Item 3 (`Recognized.opens`, scoped `PricingGap`).** It keeps CF-06 (quantity, then price, then cash; no money in the kernel) and ID-21 (pure projection). A gap still never prices at zero.
- **Item 8.** B5's stale-rate expectation is not a binding ruling: B8, the spine, MF and ID do not contain it. ID-41 (Part 1145 as a planted, labelled error) is preserved verbatim in intent.
- **Item 6.** G-DEC-8 is unchanged, and ID-20 (no authorization field on cards) is untouched by the new types.
- **Item 10.** K-EV still reads cash under §28.4 (spine §7.11). Only a reporting calculation changed.
- **Fresh-eyes Flow A.** `CommitmentState` is retired in favour of §16.9's machine, and Tariff's `CarrierId` is retired. Neither is a binding decision, and §16.9 already owned physical handoff execution.

## 3. Validation items (R2 fresh-eyes)

The coordinator's fix 3 (Flow A, §22) is logged here, as instructed.

| Report item | Decision | What changed (D7) |
|---|---|---|
| Flow A 1: linehaul revenue has no producer type | Applied | `CommercialTrigger` and `ChargeId` (§22.9), and `price()` gets a revenue path through `PricingInput::Commercial` (§23.4.1) |
| Flow A 2: nothing creates a shipment or turns a quote into a car order | Applied | New §22.8.1 with:<br>- `ShipperMessage`, `CarrierReply`, `Rfq`, `QuoteOffer`, `CarRequest`, `ShippingInstructions` and `ShipDestination` (`frr-demand::message`, so the pure leaf `demand` does not depend on `econ`);<br>- `Quote`, `ShipmentId` (minted only by Tariff at the Car desk's acknowledgement; H(origin `RailroadId`, acknowledging `EventKey`)) and `ShipmentRecord`;<br>- the 8-hop chain to `CarOrder`. `CarOrder` needs `shipment` and `site` (I3) |
| Flow A 3: `TripPlan` has no path into the kernel | Interface stated (I3 owns it) | §22.8.1 states what D7 needs from I3: shipment per car on the trip plan; the committed car → (trip plan, revision, shipment) join; `InterchangeId`; lineage and attempt on handoff events; acknowledgement, refusal and expiry events; the `CarOrder` fields |
| Flow A 4: bead order (BD-0169 → BD-0097; WP-26 → WP-27) | Hand-off (I6) | Recorded in §22.8.1 and the round-3 dependency comment |
| Flow A 5: four shipper names | Applied | §22.3 "Commercial identities: one key per thing":<br>- `PartyId` is the legal party;<br>- `ShipperSiteId` is the site key (D5's `CustomerId` is the same key; renaming it is I3's);<br>- `ShipperSite.party: Vec<Timed<PartyId>>` (§22.7.2);<br>- D5's `ServicePromise.recipient: PartyRef` becomes `PartyId` (I3), and the FA posting dimension is renamed `FaPartyRef` |
| Flow A 6: three carrier names | Applied | `RailroadId` is the one operating-carrier key. `CarrierId` is retired, and `CarrierBinding { railroad, party, firm, valid }` binds it to party and firm. `Tariff.issuer: PartyId`, `ChargeAuthorityReceipt.carrier: RailroadId` |
| Flow A 7: two handoff state machines | Applied | §22.9 "One handoff state machine": §16.9's machine is the only one, and a table maps each `CommitmentState` value to a §16.9 state. `CommitmentState` is retired, and expiry and a timed border hold are an I3 hand-off |
| Flow A 8: handoff key dropped; `HandoffAttemptId`/`AgreementId` undefined | Applied | `InterchangeId(u32)` (replaces `InterchangeRef`); `HandoffLineageId` and `HandoffAttemptId { interchange, offered_by, ordinal }` are defined; `AgreementId` → `InterchangeAgreementId`, which avoids the clash with the crew labour agreement |
| Flow A 9: the custody trigger sits where the kernel cannot read it | Applied | `CustodyTriggerRef { interchange, rule_version, digest }`; the rule lives in `frr-plan::schema` (I3), and `InterchangeAgreement.custody` pins it by digest |
| Flow A 10: car-hire keys and units change at each step | Applied | One `CarHire` shape: `TypedEvent::CarHire { charge_id, car: EntityKey, owner, liable: RailroadId, custody, held_ms, loaded_mm, empty_mm, billed, amount }`. The owner comes from the equipment registry, and rounding is applied once per billable occurrence through `ConversionLawId` (§32) |
| Flow A 11: who creates economic legs | Applied | Paymaster derives legs from priced events. Tariff emits triggers and `ChargeId`s and no longer "emits legs" (§22.11, §23.4.1) |
| Flow A 12: `SettlementId` and digest undefined | Applied | §22.9: `SettlementTerms`, `ClearingRef { house, cycle }`, `SettlementId` = H(agreement, version, clearing, ordinal), `SettlementStatement`, `SettlementLine` and `SettlementDigest`. §23.6: `PendingPair.digest: SettlementDigest`, and unequal digests go to the dispute path (C-B5-03: equal digests prove intent only) |
| Flow A 13: crate graph vs pricing contract | Applied, with a D9 hand-off | §22.8.1 "Crate edges": the contract types are in `frr-ledger` and the IDs in `frr-core::key`, so `frr-ledger` depends on neither `econ` nor `interchange`. The needed `interchange → ledger` edge is requested from D9 (§35.2) |
| Flow A 14: demurrage has two owners; no M1 pricing bead | Applied, with an I6 hand-off | One owner, `frr-econ::pricing`. M1 components are named: `frr-econ::pricing` (engines, `price_episode`); `::quote`, `::shipment` and `::billing`; `frr-interchange::charges` and `::settle`. M2 items stay in BD-0203 and WP-40. The beads (a new WP-26 M1 bead that absorbs BD-0143's demurrage) are I6's |
| Flow A 15: §40 differs (GATE-FA-6) | D7 side applied; §40 is D10a's | GATE-FA-6 now cites FA-RAIL-ACC-14 and -18. §40 cites only -14 (hand-off) |
| Flow A 16: `BoundKind` defined twice | Applied | D7's type is renamed `LocalBoundKind`, with a comment pointing to §16.4's type. (`PlanCertificate` money is I3's) |
| Fix 3, remainder: §22.11 rows | Applied | New In/Out rows for §16 and §15.18 and the §27 desks; the §23 row is rewritten around `ChargeId` |
| §1.5 item 8: PO-FA-7's unstated threshold | Applied | PO-FA-7 adds a threshold with four parts:<br>- the GATE-FA-4 paired 2 SE criterion;<br>- a TARGET precision floor, paired SE ≤ 0.25 × the planted book-valued effect, so a noisy estimator cannot pass;<br>- a TARGET count of 10³ paired one-year Shortline-1 episodes per foil, matching §27.10's company-scale battery and pre-registered (I5 left PO-FA-7's count to D7);<br>- an exact M1 cash-only fixture |
| Fix 4 / Flow B 7: crew-call exposure model | I5 owns ℓ; D7 prices it | See §3d item 2 |
| Flow B 9 and fix 6: `HosClause` vs `LawVersionId` vs `ComplianceMachine` | Applied (D7 side) | §26.9: `HosClause.rows` (now present in D5 §20) is what `ComplianceMachine::rows()` returns. §20's `verify()` must be `step` folded over duty events, or say where it differs (an I3 hand-off) |
| Flow B 17: was the LFT read? | Applied | §26.3 LFT row seeded `InForce` from the texto vigente (last reform DOF 2026-05-14), with FACT sub-bullets for arts. 246–255. The chapter sets no numeric duty or rest limit (art. 252), so the Mexican rule stays scenario-supplied (ID-10; OPEN-REG-11). §26.9 now says the articles were read. D5's citation of arts. 248 and 252 matches |
| Part 228 "to be seeded when read" | Partly applied | §228.19 is seeded from GovInfo 2025 vol. 4 (I3 read it for D5 US-C3, and I fetched and checked it). The rest of Part 228 is seeded section by section when read |
| Bloat B5: HOS restated in seven places | Applied in D7 | The §26.9 US-HOS row now points to §20.4 for the statute mapping and keeps only what its fixtures need. Every reading is kept in full: ID-28 item 1, ID-52 with its "even when below 12 h" clause, and the literal reading as a planted defect |
| Bloat B6: verdict tables twice | Not applied in D7 | The choice between generating App. B.2 and trimming section tables belongs to App. B's owner (D10). D7's verdict tables carry plan consequences in their own column, so trimming them now would lose content |
| Bloat B3: round-history annotations | Not applied | This is a plan-wide policy that needs an App. K change log. D7 follows the file's existing convention, and new text uses short "(round 3; …)" markers |
| Bloat B1/B2 (§40.3, §42.2) and fix 2 (§40 rows) | Hand-off (D10a) | §40's GATE-ECON-8 drops the owner's condition: zero decision errors among admitted approximations, with false decisions, valid admissions, unresolved cases and core-seconds reported, and a narrow interval with poor coverage failing. §40's GATE-FA-6 cites only -14 |

## 3a. VALIDATION_round2 residuals (my sections)

| Residual | Decision | Note |
|---|---|---|
| MULTI-DEF `T-ECON-13` in §22 and §26 | No change | This is the intentional two-part split under ID-56. Both rows carry "part 1 of 2" and "part 2 of 2; ID owned by §22" |
| "reconcil*" lines needing an ID-40 check: L8404, 8409, 8430, 8455, 8705, 8709, 9536, 9691 (all §22–§24) | Checked | All are ID-40 case (b) bookkeeping: the §22.4.4 reconciliation line, decision cost vs certified actual vs URCS view. §22.4.4 already says so. L8709's `frr econ reconcile` verb is now marked explicitly (§3d item 3) |

## 3b. R2 carry-over

| Row | Decision | What changed |
|---|---|---|
| CO-8 (the site of a `train = None` fuel event) | Applied after I3 resolved it (coordinator message) | I3 added `site: FuelSite { Yard(YardId) \| Terminal(TerminalId) \| OnLine(UnitId) }` to `UsageEvent::Fuel` (D5 §15.18). It is the kernel's own position record, and the kernel splits a burn at each site change. D7 §23.4.1 now attributes train-less fuel through `site`, not a position lookup:<br>- the input contract, the pricing-table row, the "Inputs" and "Site" bullets and the `FuelAttribution::CostCentre` comment show `Fuel { loco, train, ml, pad, site, during }` and the new `UsageEvent::Refuel`;<br>- the `train = None` bullet maps `Yard`/`Terminal` to the registered cost centre;<br>- `OnLine(u)` maps to the cost centre the rule registers for that authority unit. Round 2's "origin terminal" default needed the movement origin, which the event does not carry, so it becomes a per-unit registration;<br>- the pinned `FuelCostCentreRule` is kept;<br>- `PricingGap` applies only when `site` does not map to a cost centre.<br>A "CO-8 history" sub-bullet keeps the round-2 alternatives and records that the gap rule did not depend on the choice. The round-2 cross-draft comment is marked resolved |
| CO-9 (§213.240(g)) | Applied as the coordinator ruled | The §26.3 row is FACT and cites "GovInfo CFR 2025 annual edition" as primary text, with the "pending primary-source re-verification" marker removed. §26.9 cites GovInfo 2025 too. The round-2 cross-draft note is marked "CO-9 resolved". I3 has since adopted the annual report in D6 §18.5, citing the same GovInfo text, so D6 and D7 agree. The round-3 dependency comment records this |

## 3c. R3 carry-over

| Row | Decision | What changed |
|---|---|---|
| CO3-5 (Canadian interswitching, SOR/88-41 ss.2–6) | Applied this round | **§26.3:** a new SOR/88-41 register row. **§26.4:** FACT bullets for ss.2–6 (the s.7 facts are re-read), and a new "DESIGN · From eligibility to service and settlement" in five steps. Rule Book supplies the applicability receipt. Tariff selects the charge per movement, with an s.6 zero-charge `ChargeLine` that carries its reason. The settlement verifier checks the s.6 reason and keeps the empty leg's activity. Hump keeps the inventory and work (I3 hand-off). s.4 comparability is covered, and there are fixtures |
| CO3-8 (= CO-9) | Applied | As CO-9 above |
| CO3-7 (I1 glossary) | For I1 | The settled names are listed below |

The names for I1 (CO3-7):
- `PartyId` and `ShipperSiteId`;
- `RailroadId`, with `CarrierBinding`; `CarrierId` is retired;
- `InterchangeId`, `HandoffLineageId`, `HandoffAttemptId` and `InterchangeAgreementId`;
- `ShipmentId`, `QuoteRef`/`RfqId` and `ChargeId`;
- `SettlementId` and `SettlementDigest`.

## 3d. I5 companion edits

| I5 item | Decision | What changed |
|---|---|---|
| 1a. §26 entries for 49 U.S.C. §10709(c)(1) and (f), and §11101(e) | Applied | The §26.3 §11101 row adds (e), quoted. The §10709 row quotes (c)(1) and (f). Both are labelled FACT (LII mirror), read by I5 and re-read by me on LII on 2026-11-28, and both say "re-read the official text before any external citation" (uscode.house.gov returned 404 to I5) |
| 1b. CTA s.126(1.1)–(1.5) | Applied | New §26.3 row, Justice Laws (Act current to 2026-11-12). It covers (1.1) offer request, (1.11), (1.2), (1.3) 30 days, (1.4) exceptions and (1.5) the two-month expiry rule. I read the page myself |
| 1c. LRSF art. 36 Ter | Applied | The §26.3 LRSF row carries art. 36 Ter's text (reformed DOF 2025-07-16), read from the texto vigente |
| 1d. Mexican agency transition | Applied | New §26.3 row. It covers transitorios Primero and Segundo of the DOF 2025-07-16 decree, and the ATTRAPI creation decree (dated 2025-12-31, published 2026-01-13, vespertina) with transitorios Primero, Cuarto (abrogates the 2016 ARTF decree) and Décimo Segundo. It states that dof.gob.mx failed TLS for I5, so the 2026-01-13 date rests on SIDOF only. **New consequence, recorded in the LRSF row:** under transitorio Primero's second paragraph, the July 2025 LRSF amendments took effect on the day the ATTRAPI decree was published (2026-01-13 per SIDOF), not on 2025-07-17 |
| 2. §23.4.1: price the crew-call exposure ℓ (D8 §29.7) | Applied | New "DESIGN · Pricing a crew call's committed exposure ℓ". The pure, non-posting `price_call_exposure(call: &CrewCallAction, agreement: &Agreement, ctx: &PricingContext) -> Result<Money, PricingGap>`:<br>- takes its quantities from the §20 `Agreement` (guaranteed start and minimum duty, deadhead, lodging);<br>- takes its rates from `PayRateTable` and a pinned lodging `RateTableRef`;<br>- returns a nonnegative, same-basis result (§32.3 `FxReceipt`);<br>- refuses the reservation on any gap, so ℓ is never zero;<br>- emits no `TypedEvent` (CF-06, ID-21).<br>A fixture equates ℓ with the `CrewPay` of the guaranteed-minimum duty |
| 3. ID-40 check on `frr econ reconcile` | Kept the name, marked | The verb renders the §22.4.4 reconciliation line: decision cost by level vs FA certified actual vs URCS side view. That is bookkeeping, ID-40 case (b). The §22.11 Cab row now says so, and it adds that a check against public data would be a parity or holdout verb |

## 3e. I3 hand-offs (R3_integration_I3 §9, "I4 (D7)")

| I3 note | Decision | What changed (D7) |
|---|---|---|
| §16.9 now has `Expired { at }` and `HandoffRefusal::BorderHold { expected_end }`; close "Two round-2 details have no state in §16.9 yet" (`CutoffMissed` → `Expired`) | Applied | **§22.9 "One handoff state machine":**<br>- the machine adds `→ Expired { at }` and names D5's `HandoffState` (`frr-core::service`);<br>- the `CutoffMissed` row maps to `Expired { at }` with the committed `InterchangeExpired { attempt }`;<br>- the `Refused` row names `HandoffRefusal { … BorderHold { expected_end } }` and `InterchangeRefused`;<br>- the `BorderHold { until }` row maps to `BorderHold { expected_end }`.<br>The open sentence is replaced by "Closed in round 3", which keeps what round 2 lacked and retires the interim attributes rule |
| `CustodyTriggerRef` should point to D5 §16.9 `CustodyTrigger` | Applied | **§22.9 code:** a comment says `CustodyTriggerRef` names `CustodyTrigger` (`frr-plan::schema`) by `(interchange, rule_version)`, with `digest` = H(canonical `CustodyTrigger`). The custody bullet quotes `CustodyTrigger { interchange, rule_version, on: CustodyOn }` |
| `TripPlanAttached` carries `shipment`; `CarOrder` carries `site` and `shipment`; use the single IDs | Applied and checked | **§22.8.1:** step 4 records the delivered `CarOrder`. A new "Delivered by I3 in round 3" paragraph lists:<br>- `TripPlan.shipment`;<br>- `TripPlanAttached { car, trip, revision, shipment, at }`;<br>- `HandoffPoint::Interchange(InterchangeId)` and `TripLeg.handoff`;<br>- the six §17.4 `Interchange*` events;<br>- the `CarOrder` fields.<br>I checked that D5 uses the §22.3 keys: `ShipperSiteId` (site) with `PartyId` (legal party, `ServicePromise.recipient`), `RailroadId` (carrier) and `ShipmentId` (shipment). No `CustomerId` field remains in D5, only "was" notes |
| LFT status: D7 §26 says "not yet read" | Applied | Every "not yet read" and "not yet seeded" is gone. The §26.3 LFT row and the §26.9 duty-and-rest row record both reads: arts. 248 and 252 by D5 on 2026-11-27, and arts. 246–255 by D7 on 2026-11-28. OPEN-REG-11 now says the chapter is read and sets no numeric limit |
| CO-8 (`site: FuelSite`) | Applied | See §3b |
| §26.9 and D6 §18.5 cite the same GovInfo text for §213.240(g) | Noted | See §3b CO-9 |
| (Also found) §20 `verify()` vs `ComplianceMachine` | Closed | **§26.9:** D5 §20.5's `HosMachine` is the HOS `ComplianceMachine`, and `verify` is the fold of `step`, with an equality test. The I3 hand-off is marked delivered |

## 4. Binding-compliance fixes nobody asked for

- **ID-40 sweep.** I swept the whole of D7, including all new round-3 text, for "reconcil*". Every use is case (a) or (b), and there are no violations. The only change is the explicit marker on `frr econ reconcile`.
- **ID-41.** Item 8's rewrite keeps Part 1145 labelled as a planted error, in §26.3 and in T-ECON-11.
- **Part 1333 primary text.** This row was not raised by a reviewer, but it carried a "pending the 90-day primary-source re-verification" marker. I read §§1333.1–1333.5 on GovInfo CFR 2025 (title 49 vol. 9, edition 2025-10-01). The quoted §1333.2 and §1333.3 wording matches. The §26.3 row and the §22.8 engine heading now cite GovInfo, and the marker is removed.
- **Formatting.** Two §23.3 table cells had unescaped `|` inside code spans, which split the columns. They are now escaped, with no text change.

## 5. What I could not verify

- **Official US Code text** of 49 U.S.C. §10709 and §11101(e). Only the LII mirror was read: I5 got a 404 from uscode.house.gov, and I did not retry it. Both rows say to re-read the official text before external citation.
- **The ATTRAPI decree date on dof.gob.mx.** I5's fetch failed TLS. The 2026-01-13 date rests on SIDOF note 5778237 and its source document, and that dependence is stated in the row. The date also fixes when the July 2025 LRSF amendments took effect, so the same dependence applies there.
- **CNA disposition.** No dispositive instrument in IEBC-003-2023 was located (CNA index fetched 2026-11-28). The docket is treated as preliminary.
- **Still unread from earlier rounds:** 16 U.S.C. §1247(d) and 49 U.S.C. §§10903–10904 (OPEN-REG-7); the R-2025-214 date (17 or 19 Dec 2025) and the final 2026 interswitching determination; the D3 straight-line radius, left as HYPOTHESIS.
- **Part 228** beyond §228.19.
- **Synthetic numbers, not facts.** They are labelled TARGET: GATE-DEC-1's 100 campaigns, false-buy ≤ .10, detection ≥ .80 and familywise .01; PO-FA-7's 0.25 precision floor and 10³ episodes.

## 6. Handoffs to other owners (not edited)

These are also recorded in D7's new "CROSS-DRAFT DEPENDENCIES OPENED IN ROUND 3" comment.

**I3 (D5 §15–§17, §20; D6 §18.5).** All of these were delivered during round 3 (R3_integration_I3 §6 and §9), and D7 now cites them (§3e):
- `CustomerId` → `ShipperSiteId`, `PartyRef` → `PartyId` and `InterchangeRef` → `InterchangeId`;
- `CarOrder.shipment` and `CarOrder.site`, and the TripPlan interface of §22.8.1;
- `HandoffLineageId` and `HandoffAttemptId` on §16.9 events;
- committed acknowledgement, refusal and expiry events, plus an explicit expiry and a timed border hold;
- the custody trigger in `frr-plan::schema` (`CustodyTrigger`);
- a quantity-only refuelling occurrence in §15.18 (`Refuel`) and CO-8's `site: FuelSite`;
- Hump inventory and work for both interswitching legs (CO3-5);
- D6 §18.5's §213.240(g) filing obligation;
- §20 `verify()` vs `ComplianceMachine::step` (`HosMachine`).

One small residual remains for I3 (round 4 carry-over candidate). D6 §18.5 has the separate per-calendar-year (g) obligation, its nine-field report record, and a fixture with a timely §213.237 filing but a missing (g) report. It does not yet list two of review D item 9's three fixtures: a timely filing that omits a required segment, and a complete, timely report (D7 §26.9 lists all three). It also does not list the mutant that discharges the filing from field verification.

**D9 (I6):**
- register the §22.3 newtypes in `frr-core::key`;
- grant the `interchange → ledger` edge (§35.2).

**D10/D10a/D10b (I6):**
- a new M1 pricing bead in WP-26 that absorbs BD-0143's demurrage; BD-0169 → BD-0097; WP-26 → WP-27;
- BD-0142–0145 on both pricing paths, and BD-0211 (item 2);
- BD-0147/0148, BD-0175 and BD-0210 (item 3);
- WP-39, BD-0199/0201/0202 and App. E.5 → §25.7 (items 1 and 5);
- App. E.4 GB-DEC-1 (3.50; break-even 1 − 2.70/24.77) and BD-0150–0152 (item 6);
- WP-40's gate column (item 7);
- BD-0231's §213.240(g) fixtures (item 9);
- §40's GATE-FA-6 should cite -14 and -18;
- §40's GATE-ECON-8 should carry the owner's full condition.

**I1:** the CO3-7 glossary alignment (names in §3c).

**I5:** none outstanding. The crew-call ℓ is priced, and PO-FA-7's count is set in D7.

## 7. Verification sources read this round (all read-only; small scratch files under the session scratchpad `i4r3_dl/`)

- **GovInfo CFR 2025 annual edition (edition date 2025-10-01):**
  - title 49 vol. 4: §213.240 (full) and §228.19;
  - vol. 8: §§1152.27 and 1152.29;
  - vol. 9: §§1333.1–1333.5.
- **eCFR versioner, §213.240** (2026-11-25).
- **Federal Register, FRA PRA notice of 2026-10-14** (OMB 2130-0010), FR-2026-10-14/2026-20995.
- **LII, 49 U.S.C. §10709 and §11101** (2026-11-28).
- **Justice Laws:**
  - CTA s.126 (Act current to 2026-11-12);
  - CTA ss.141–146.1 and Schedule I;
  - SOR/88-41 ss.2–7.
- **Cámara de Diputados texto vigente:**
  - LRSF arts. 11, 21, 36 Ter, 46 and 47, plus the DOF 2025-07-16 decree's transitorios;
  - LFT arts. 246–255 (last reform DOF 2026-05-14).
- **SIDOF:**
  - note 5778237 and its source document (the ATTRAPI creation decree);
  - DOF issue No. 029/2026 of 2026-02-05 (PDF), which contains the IEBC-003-2023 extract.
- **CNA:**
  - the investigation index (avisos de la Autoridad Investigadora);
  - the list notices (ldnlist) published 2026-11-10 to 2026-11-20, three of them in IEBC-003-2023 on 2026-11-18.
- **Plan drafts, read-only:**
  - D5 §20.4/§20.6 (`HosClause.rows`, `Agreement` rule kinds, US-C1, US-C3);
  - D8 §27.10 (company-scale counts) and §29.7 (the crew-call ℓ).
