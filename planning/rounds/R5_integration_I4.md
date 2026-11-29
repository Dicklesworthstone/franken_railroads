# Round 5 integration log: I4 (§22–§26)

Integrator I4, 2026-11-28. Review integrated: `planning/rounds/R5_review_D.md` (slice D, items 1–12; items 3 and 12 target D4 and are out of scope). Also integrated: the R4 fresh-eyes items assigned to D7, the VALIDATION_round4 residuals, the R4 carry-over rows addressed to D7, and five coordinator messages relaying hand-offs from the fresh-eyes validator, I1, I5, I3 and I2.

**Edited file.** Only `planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md` (§22 Tariff, §23 Paymaster, §24 Train Order, §25 AFE, §26 Rule Book), edited in place with the Edit tool. The file went from 2,997 lines and 529 KB (end of round 4) to 3,317 lines and 616 KB.
- **No section deleted.** A heading diff against the round-4 backup shows the same 101 headings, in order, with none added.
- **No ID lost or minted.** An ID diff against the backup finds no lost ID. The only new ID string is PO-DET-2, a citation of D5's existing ID. No retired ID is reused.
- **Tables and fences.** Code fences are balanced (48), and every table row has its header's column count (`lint/tablecheck.py`).
- **Growth.** About 320 lines. Most of it is content that was mandated or verified this round:
  - the §22.8.1 signatures and the Shortline-1 instrument book;
  - definitions required by the type lint;
  - the customs, brake-test, Subpart F, duty-and-rest and qualification register rows, each with its verified quotes and known answers.
- **Steady state.** Changes replace text rather than append to it, and duplicates were merged:
  - the second `CommercialTrigger` accessorial row was folded into the existing row;
  - `ReleaseVerdict` was dropped in favour of `RuleVerdict` plus D5's `CustomsDisposition`;
  - the §22.9 `BorderHold` rows were rewritten in place to D5 §16.9's `CustomsHold`;
  - `effect_drafts` left the card instead of gaining a second freeze rule.

  History is kept as "was …" or "rN" notes. The drafter notes gain one "Round 5 additions" paragraph and one round-5 cross-draft block.

**Binding context read.**
- PLAN_SPINE, B8, MOR_FOLD_IN (MF-1…MF-18) and INTEGRATION_DECISIONS (ID-1…ID-57).
- My R4 log.
- `R4_validation_fresh_eyes.md`: §1.2, §3.2 and §6.
- `VALIDATION_round4.md`.
- `R4_carryover.md` and `R5_carryover.md`.
- The hand-off sections of `R5_integration_I1.md`, `_I3.md` and `_I5.md`.

Read-only checks against sibling drafts D2, D3, D4, D5, D6, D8, D9 and D10b, against `fsci-opt` at `60b91bf1a`, and against `franken_accounting` at `a9b50b3e`.

**Counts.** 10 items in scope: **10 wholeheartedly, 0 somewhat, 0 disagree.** Items 3 and 12 are out of scope.

## 1. Review items in scope

| ID | Item | Decision | What changed | Why |
|---|---|---|---|---|
| R5-D 1 | Freeze the card and AFE before constructing effect drafts | Wholeheartedly | §24.1 step order: draft after freeze. §24.3: `effect_drafts` removed from the card; `DecisionCardRef { id, digest }` moved to `frr-core::key`. §24.9 Out §29 row: §29 associates the frozen card, the alternative and the AFE revision. PO-DEC-2 gains the freeze-then-draft control, with BD-0200/BD-0283. §25.3: `AfeRecord` loses its card and effect fields, and the association is documented in a comment, with the binding order stated | A card that names its own effect drafts cannot be frozen before they exist. That circular digest blocked ID-20's sign-off order |
| R5-D 2 | Test capital liquidity at each executable cash checkpoint | Wholeheartedly | §25.3: `CashCheckpoint { at, sequence, basis }` and `ColumnCoefficients.cash` keyed by checkpoint. §25.7: the affordability receipt checks every ordered checkpoint, not period sums. PO-CAP-3 gains the intra-period control | A period-end sum hides an intra-period shortfall that a real treasury would hit |
| R5-D 4 | Give two-book settlement a recovery path when both sides partially post | Wholeheartedly | §23.6 saga: per-part outcomes, so both sides can partially post. It records verified receipts per part, queries an ambiguous commit before any retry, and compensates by completing the missing part or reversing a published one under review. Each pair gets one terminal disposition. FA-RAIL-ACC-18 is extended: kill after the FA commit before the receipt is read, retry through the fallback transport, interrupt a multipart side, race a retry against compensation, and deliver a receipt late. GB-FA-2's "With it" walk-through uses `CompensationRequired { failed }` with the verified part kept in its `PartOutcome` row (r4's form kept as a note) | Without it a partial two-book post could be retried into a double booking or left half-posted |
| R5-D 5 | Give the M1 cash statement two independent accounting checks | Wholeheartedly | GATE-FA-7 rewritten as one deliverable with two independent reductions: (i) cash conservation from the opening state and `CashMoved`; (ii) applications, unapplied funds and leg roll-forwards against the full truth stream. The opening state and book calendar are pinned. The reviewer's 100/60/40/30, 10/20 two-month known answer is adopted (cash 140 both months; open leg 30 then 0; unapplied 10 then 0) | Projecting twice could pass with the same missing opening amount. A write-off changes open items without a cash event |
| R5-D 6 | Verify and orient the capital solver bound before reporting a gap | Wholeheartedly | `SolverBound { status, model, incumbent: Option, upper_value: Option<(Money, Blake3)> }`. The TARGET·Scale FACT was re-read in `fsci-opt/src/lib.rs` `MilpResult` (lines 1396–1420 at `60b91bf1a`): `mip_dual_bound` is a floating *lower* bound on the minimization objective, with nonfinite sentinels. DESIGN: the raw status is kept as diagnostics, the incumbent is replayed independently, and only a checked upper value bound in K-EV units is reported | With a −K-EV objective, treating the raw bound as a value bound can falsely certify a ranking |
| R5-D 7 | Require a movement-specific basis for regulated U.S. fuel surcharges | Wholeheartedly | §26.5 rewritten from the govinfo official edition of 84 FR 46602 (EP 661 Sub-No. 2, read 2026-11-28). `FscProgram.fuel_basis`; G-ECON-5; a §22.8 pricing bullet; the EP 661 register row; OPEN-REG-5 narrowed to the original decision text | EP 661 applies only to regulated traffic and needs a movement-related basis. A `PctOfLinehaul` surcharge there must be refused |
| R5-D 8 | Model Mexico's concession duty on its own revenue and payment clocks | Wholeheartedly | Verified from SIDOF note 4907228 and the Cámara de Diputados texto vigente (last reform DOF 07-11-2025), not from the SAT link the reviewer gave. §23.4.1 concession row (bimonthly clock and perimeter); pack part 15; the §26.6 DESIGN (holder, title, anniversary, revenue lines, currency, calendar); OPEN-REG-6 narrowed; the LFD art. 232-B register row | The duty is a statutory flow with its own base and calendar. Booking it as an operating cost loses both |
| R5-D 9 | Make Canada's branch grain-rate comparison executable | Wholeheartedly | §26.6 quotes s.149(2)'s 3% test from Justice Laws (Act current to 2026-11-12). The rate predicate resolves the nearest main-line grain delivery point by straight-line distance at the service date. BD-0203 control: a point nearer in a straight line versus one nearer by track, arithmetic checked. §22.8 pointer | Without a resolved comparator point the 3% test could not run, or ran on the wrong distance |
| R5-D 10 | File FA transport capability by path and binary | Wholeheartedly | Verified in FA `settlement_group.rs` at `a9b50b3e`. §23.4.3 `Publication`; FA-RAIL-ACC-17 rewritten as the candidate-pin arm; GATE-FA-5 files the FA-RAIL-ACC-01…18 dispositions by pinned binary, transport, member shape and unit support, with BD-0212 | One "FA supports X" verdict hid capability differences between the CLI, the library path and the pinned binary |
| R5-D 11 | Give tariff arithmetic and observed user benefit separate dispositions | Wholeheartedly | §22.10 lines; GATE-ECON-5 has two dispositions (engine and user-class) on one receipt; KILL-ECON-3 reads the user-class disposition only | Engine correctness was standing in for decision evidence (MF-10) |
| R5-D 3 | (D4 §21) | Out of scope | Not applied | I2's section |
| R5-D 12 | (D4 §21) | Out of scope | Not applied | I2's section |

## 2. Proposed changes to binding decisions

None. Every change sits inside existing binding decisions:
- **CF-06.** §18 stays quantity-only. `classify_work` and `price_work` take exactly D5 §15.18's three work variants, and the opening register takes only the physical basis from D6.
- **ID-20.** The card holds no authorization field. Since `effect_drafts` left it, D8 §29 associates the card with effects.
- **ID-10.** Mexico's crew duty stays scenario-supplied. GATE-FA-3 runs on `gen:shortline-mx/v1`, whose crew rule is labelled synthetic.
- **ID-40.** Two "reconcil" lines are new against the backup. One is GATE-FA-7's "reconciled to truth exactly by two independent reductions", which is case (b) bookkeeping, projection cash against truth cash. The other is the `ReconciliationLine` definition added for the type lint: the existing §22.4.4 line of decision cost against certified actual, also case (b).
- **ID-41.** The planted Part 1145 row is untouched.
- **MF-10.** GATE-ECON-5 separates engine correctness from user benefit.
- **MF-13.** Its rows are unchanged.

No MOR or ID violation was found in §22–§26 this round.

## 3. Validation items

### 3a. R4 fresh-eyes items assigned to D7 (coordinator message 1)

- **#1 · Commercial front end and the BD-0277 contract** (§1.2 items 1–13, §3.2 #7, §6 fix 1):
  - **Items 1–3 and 10 (missing beads and producers).** §22.8.1 names the producers. I6 delivered them in r5 as BD-0300 (front end), BD-0301 (ledger pricers), BD-0302 (Part 1333, EP 661 and §11101 rows) and BD-0303 (instrument book). BD-0277 now depends on BD-0143 and BD-0300–0303.
  - **Item 4 (no signatures).** §22.8.1 gives `EpisodePricingInput`, `EpisodePricing`, `price_episode`, `price`, `price_charge`, `price_interchange`, `price_divisions`, `price_crew`, `price_work` and `fuel_fold`.
  - **Item 5 (gap type).** `PricingGap.competing: Vec<Blake3>` lists the competing instruments.
  - **Items 6–8 (numbers, types, instruments).** The Shortline-1 instrument book has drafter-chosen values and known answers:
    - tariff: USD 1,200.00 and 1,440.00;
    - contract escalator: USD 1,135.20;
    - spot exposure floor: USD 500;
    - fuel surcharge: 5 steps and USD 10.00, where the truncating mutant's 4 steps and USD 8.00 must fail;
    - demurrage: USD 200 and 400.

    §23.4.1 adds `PricingContext`, `RateTablePin` and `PricingFamily`.
  - **Item 9 (input after its consumer).** OPEN-REG-4 gets an M1 calendar default.
  - **Item 11 (thin acceptance).** It now has the known answers above.
  - **Item 12 (two demurrage routings).** Demurrage has one routing, merged into the existing `CommercialTrigger` row.
  - **Item 13 (no trigger attribute).** `CarrierClass` selects the §1333.3 branch: Shortline-1 is `ClassIII`, and a second run uses `ClassI`.
- **#7 · Cross-currency interline settlement** (§3.2 #13, §6 fix 7):
  - **Design (DESIGN).** The statement currency is `SettlementTerms.currency`, and each book remeasures under its dated `FxReceipt` (D9 §32.3).
  - **Milestones.** M2 certifies same-currency pairs only. The USD–CAD pair is a PO-ECON-12 truth-fold case at M1 and becomes certification at M3.
  - **Related fixes.** §3.2 #12: `Ccy` → `Currency`. §3.2 #15: `CustodyTransfer` carries `lineage` and `attempt`. §3.2 #11: a §23.6 dispute is keyed by `ChargeComponentRef`, not `ChargeId`.
- **#9 · WP-61** (§1.6, §6 fix 9):
  - §23.7 lists WP-61's task-bead needs and an FD-FA-RAIL-1/-9 ask-tracking bead.
  - GATE-FA-3 is measurable, with a TARGET threshold, a scope, a definition of "landed" and the re-pin rule. It now names `gen:shortline-mx/v1` (D4 §14.4) as its world family (CO5-I2-5 (d)).
  - KILL-FA-2 and OPEN-FA-7 are aligned with it.
- **#2 · Customs rows and release predicates** (§3.2 #1–#4 and #6, §6 fix 2):
  - **Register rows.** §26.3 has rows for Canada (Customs Act ss.2(1), 12(1), 31, 32(1)–(2); RIGR ss.3, 21) and the US (19 CFR 123.91; 15 CFR 30.4(b)(2)(iv)). They are FACT from Justice Laws and LII, read 2026-11-28.
  - **Types.** §26.9 adds `CustomsStep`, `CustomsPredicate` and `CustomsAuthority`, plus the "Border customs release" machine row.
  - **§22.9 table.** It maps the retired `BorderHold` to D5 §16.9's `CustomsHold` (`HandoffRefusal::CustomsHeld { hold }`).
  - **§26.10.** A row carries the customs predicates.
- **#4 · Canadian base duty-and-rest clauses** (§3.2 #8, §6 fix 4):
  - **Read.** ss.2.1, 3.1, 7.1, 7.4, 7.11, 8.1–8.4, 9.1–9.3 and 10.1 were read in full on the Transport Canada page (modified 2026-04-29). Two corrections came from that read: s.9.3 item 2 holds the 112 h figure, and the reset-break wording is now quoted.
  - **Registered.** Each clause is a `LawVersion` clause row, with known answers that §20 runs.
  - **Contiguity.** The s.8.4 known answer marks the contiguity reading HYPOTHESIS.
- **Other D7 items.** PO-ECON-1's items are now specified: one live liability per billable occurrence, and linked corrections. §3.2 #14: §22.3 keeps `InterchangeId`, and a crossing without a custody transfer is not an interchange (BD-0192).

### 3b. VALIDATION_round4 residuals (my sections)

- **IDs.** The validator lost no IDs in §22–§26, and no section over 20 lines lacks a label.
- **ID-40.** Of the 23 "reconcil" lines flagged for a manual check, those in §22–§26 are L9501, L9506, L9569 (§22.4.4), L10016, L10979 and L11179. All are the decision-cost reconciliation line against certified actuals: case (b) bookkeeping, unchanged. The two new lines this round are covered in §2.

## 4. R4 carry-over

| Row | Disposition |
|---|---|
| CO4-I3-1 | **Confirmed.** D5 §15.18 names `UsageEvent::WorkAttempt`, `WorkCompleted` and `Retirement`. §23.4.1 now cites them, and `price_work`/`classify_work` take exactly those three variants (any other is a `PricingGap`) |
| CO4-I3-2 | **Confirmed.** D6 §18.6's `WindowValuation` takes `MowScheduleRef`, matching §22.4.5 |
| CO4-I5-5 | **Confirmed.** D8 `rule.car_serviceability` reads the §26.9 serviceability rows |
| CO4-I6-2 | **Applied.** GB-ECON-5 and drafter notes 16 and 18. The deny-listed IDs AN-005, GATE-HELM-01 and GATE-FA-01 now appear only inside "was" notes (R16 and R23: 0 hits) |
| CO4-I6-3 | **Applied.** Type lint below (§7) |
| CO4-I6-5 | **Applied.** §22.1 item 7 and §23.1 item 7 cite D1 §0.4 item 2 for the owner-default label (OD-10, MF-14) |
| CO4-I6-6 (e) | **Applied.** PO-FA-11 timing at M1 in §25.4, with BD-0148. I6 to mirror |

## 5. Hand-offs received

### I1 hand-offs (coordinator message 2; CO5-I1-4)

- **(a) Applied.** §22.1 item 7 and §23.1 item 7 cite D1 §0.4 item 2 for the owner-default label.
- **(b) Applied.** Rule Book supplies the operative instrument behind D2 §8.6's `TimeBound::Unbounded { witness }` where an instrument sets an unbounded endpoint. §26.3's `LawVersion.valid` comment says the witness cites the row's operative instrument. §22.3's `CarrierBinding` row says an open-ended binding cites the instrument or registry row that leaves it open.
- **(c) Applied.** The CTA straight-line radius stays HYPOTHESIS in §26.4, aligned with D2 §6.4, and the two drafts change the label together.

### I5 hand-offs (coordinator message 3; CO5-I5-3)

- **Applied: the qualification row.** §26.3 has one register row for SOR/87-150, SOR/2026-141 and SOR/2026-142.
  - **Instruments.** Canada Gazette Part II, Vol. 160, No. 13, 2026-07-01; both registered 2026-06-22.
  - **SOR/2026-141.** s.24 brings it into force on 2028-07-01. Also quoted: s.2(1), the six positions; s.3(4), carry-forward to the third anniversary of issue; s.6, renewal after at least 12 months without the duties.
  - **SOR/2026-142.** s.1 repeals SOR/87-150, and s.2 puts that in force the same day.
  - **Statuses.** SOR/87-150 is `InForce`, with a successor `Repealed { 2028-07-01, by SOR/2026-142 }`. SOR/2026-141 and SOR/2026-142 are each `NotYetEffective { 2028-07-01 }`.
  - **Known answers.**
    - A certificate issued 2026-03-01 is valid to 2029-03-01.
    - A call on 2028-06-30 resolves to SOR/87-150, and one on 2028-07-01 to SOR/2026-141.
    - Last duties on 2027-07-15 mean refusal on 2028-08-01 without an s.5 renewal.
    - A switch on the publication day fails.
  - **Verification.** D7 re-read the Gazette pages.
- **Applied: customs authority names.** §26.9 `CustomsAuthority { Cbsa, UsCbp, UsCensus, MxCustoms }`, named in the customs register rows.
  - **Cbsa** is FACT: Customs Act s.2(1), "Agency means the Canada Border Services Agency".
  - **UsCbp and UsCensus** follow the CFR chapter assignments. The names alone are HYPOTHESIS until re-read.
  - **MxCustoms** is not re-read.

  D8 §27.7's customs channel reports these names.

### I3 hand-offs (coordinator message 4; CO5-I3-3, CO5-I3-4)

**CO5-I3-3 (§26 rows that D5 and D6 cite).**
- **Brake tests: applied.** There is a new §26.3 register row and a new §26.9 machine row. FACT, re-read by D7 2026-11-28:
  - **US:** §232.207(a), the 1,000-mile Class IA limit, where the most restrictive car or block governs. §232.213(a), the extended-haul limit of up to 1,500 miles.
  - **Canada:** TC Part II §§13.1–13.2 (No. 1A makeups, en-route lifts, filed transfers within 30 miles/50 km, the 24 h lifted-block exception) and §12.9.
  - **Mexico:** NOM-005-ARTF-2023 §2.6 (1,600 km), §2.9 (designated long-haul, 2,400 km) and §2.10 (transfer, ≤ 32 km).
  - **Design.** The due point is computed per car or block. Designations and filed transfers are evidence rows. Known answers are included.
- **TC Subpart F for BD-0284: applied.** §§5.2 item 1 ("three years after the inspection"), 5.3–5.6, 5.8, 9.1–9.3 (10 mph) and 2.3 were re-read (page modified 2025-10-06). They form a §26.3 register row and the §26.9 track-inspection row. The `ca.subpart_f.category` predicate routes segments to the §5.2 matrix, §5.5, §9.1, §9.2 or the §2.3 pre-use check. Known answers are synthetic: a new-rail inspection anchor of 2026-05-01 gives a due date of 2029-05-01 or 100 MGT, and an install-date anchor fails.
- **TC Duty and Rest: applied.**
  - **Read.** ss.5, 7.2, 7.3, 7.6, 7.7 and 7.10 were re-read by D7 (page modified 2026-04-29). s.3.1 has no "business day" definition (checked). ss.7.8–7.9 are kept as I3's read.
  - **Clause rows.** ss.5, 7.1, 7.2–7.3 and 7.6–7.11.
  - **Two DESIGN reading rows,** which are not `LawVersion`s:
    - the business calendar, `BusinessCalendarRef`, now owned in the §26 opaque index;
    - the 08:00 reading of ss.7.7–7.8.
  - **Known answers** come from D5 §20.4: 10 h versus 10 h 01 min, one measure versus two, the three 08:00 cases, and Thursday → Tuesday or Wednesday.
  - **Base clauses.** Their rows were already applied for fresh-eyes #4.
- **SOR/87-150 ss.2 and 5(1): applied.** Re-read on Justice Laws (current to 2026-11-12).
- **SOR/2026-141: applied.** Added s.2(2) (certificate requirement) and s.5(1)(c) (renewal within 12 months of expiry), re-read on the Gazette page. The clause rows now list SOR/2026-141 ss.2(1), 2(2), 3(4), 5, 6 and 24 and SOR/2026-142 s.1.
- **No recognition row.** No cross-border recognition instrument was read, so D5 §20.6's conservative default stands, and the row says so.
- **`Jurisdiction`: applied.** One definition in §26.3, with a comment listing every user.
- **`Violation` → `ComplianceViolation`: applied.** It is now defined (provision, extent, tick, evidence, terminating) and distinct from D5's `PlanViolation`, `HosViolation` and the `ViolationDisposition::Violation` variant.

**CO5-I3-4 (commercial and capital links).**
- **(a) Applied.** The §22.9 mapping table rewrites `Refused` to D5's `HandoffRefusal::CustomsHeld { hold: CustomsHoldId }`. The `BorderHold` row now states:
  - a `CustomsHold` is kernel state per car and jurisdiction, under `WaitCause::CustomsHold`;
  - an `Acknowledged` attempt stays open, and is refused only when the receiver refuses because of the hold;
  - the release closes the hold under §26.9's customs predicates;
  - `expected_end` is a forecast, never a release.

  The r3 closure note records the r5 move.
- **(b) Applied.** OPEN-REG-8 is due at M3 with WP-50, following D5 §20.4. M1 runs Canadian-shaped cases on `RegimeScope::Synthetic` with no legal claim. App. D's row is I6's to move.
- **(c) Applied.** See CO4-I3-1 above.
- **(d) Applied.** §23's capital lifecycle gains an "Opening register" bullet:
  - one `PropertyUnit` with `source: None` per in-service installation in D6 §18.6's registry;
  - physical basis only, with cost and account from Paymaster's pinned seed policy;
  - a missing seed is a scoped `PricingGap`, never a zero-cost vintage.
- **(e) Applied.** §25.11's In row from §18 names `RealizedIntervention.source = InterventionSource::Afe { project, scope }` (D6 §18.6).

### I2 hand-offs (coordinator message 5; CO5-I2-5)

- **(a) Applied.**
  - **HYPOTHESIS kept.** The CTA straight-line reading stays HYPOTHESIS, with a note that every CTA fetch by I1 and I2 failed again.
  - **Zone wording.** The zone 4A and 4B bullets now quote RIR s.7(2)(d)–(e) ("wholly or partly within 40 km or less"), re-read on Justice Laws, current to 2026-11-12.
  - **4A control.** A 39–43 track-km siding reaches 4A. A centroid-only implementation (41 km) or a far-end-only one (43 km) returns 4B and fails.
  - **Where it appears.** In §26.4's fixtures and in PO-REG-5.
- **(b) Applied, with a different variant spelling.** `Jurisdiction` is the single §26.3 definition. It is kept as `{ Us, Ca, Mx }` (UpperCamelCase), matching D3's own `SourceJurisdiction { Us, Ca, Mx, … }` and D9's `Currency { Usd, Cad, Mxn }`; prose keeps "US | CA | MX". The lint needs only the type name, which now resolves for D3 §11.3 and §12.5 and for D5. The comment records that D10a's `ScopeAxis::Jurisdiction` is a selector, not this type. D5 and D9 write `shaped_on: Some(CA)` in prose; making that `Some(Ca)` is optional polish for I3 and I6. I count this as applied: the request was the definition, and the spelling follows the plan's existing enums.
- **(c) Applied.** §26.4 adds M0 rule-receipt stubs:
  - **What they are.** A frozen, hand-authored set of `ScopedRuleReceipt` values under one manifest digest.
  - **Coverage.**
    - the s.111 witness, with and without car-holding evidence;
    - the 28 km radius, and the 30 km straddle (`Unresolved`);
    - an s.127(4) order, for the right shipper and the wrong one;
    - the 4A pair and the 4B control;
    - a US trackage right that expires before one leg;
    - LRSF *paso* and *arrastre*.
  - **No legal claim.** Each stub names a fixture `LawVersionId`, never a register row, so no current use can resolve to it.
  - **M1 rerun.** At M1, WP-17's `resolve` recomputes every stub, and BD-0041's fixtures rerun. A changed verdict fails, and the M0 result is reported as superseded.
- **(d) Applied.** GATE-FA-3 and the §23.7 WP-61 bullet cite `gen:shortline-mx/v1` (D4 §14.4; BD-0308).

## 6. Additional changes outside the review (sync and lint)

- **Type-lint definitions in §22–§26.** Named shapes that lacked a definition are now defined, using the round-4 comments as their variants. Examples: `Jurisdiction`, `LegalInstrumentKind`, `TextPolicy`, `DocketKind`, `DocketStatus`, `ApplicabilityScope`, `ObligationDue`, `ResponseKind`, `DeadlineOutcome` and `ThresholdEvent`.
- **The opaque index** above §22.1 assigns an owner to every opaque name D7 uses.
- **AffordabilityReceiptRef.** The note now records that I5 settled it as an opaque `frr-core::key` digest whose content §25.7 owns (CO5-I5-7 (b)).

## 7. Binding-compliance fixes and type lint

- **Type lint.** Command: `i6_rules_r3.py` R15 over D1–D10b with `--own` D7. The scope is undefined names in the plan's ```rust blocks, split into non-opaque and opaque.
  - **Before (round-5 start):** D7 had **126** non-opaque and **148** opaque.
  - **After:** **0** non-opaque and **151** opaque. Every opaque name is assigned in the D7 opaque index.
  - **Renames to avoid plan-wide collisions:**
    - `Side` → `EntrySide`;
    - `AccessClass` → `DisclosureAccess`;
    - `Granularity` → `DisclosureGranularity`;
    - `TrackageBasis` → `TrackageFeeBasis`;
    - `Eligibility` → `InterchangeEligibility`;
    - `Instrument` → `LegalInstrumentKind`, so it collides neither with D3 §12.5's `Instrument(InstrumentRef)` variant nor with FA's `InstrumentKind`;
    - `Due` → `ObligationDue`;
    - `Violation` → `ComplianceViolation`.
  - **Replaced with the owners' types:**
    - `SignedQuotient` → D9 `Rational`;
    - `Color` → D2 `EvidenceColour`;
    - `Estimate` → D2 `ClaimValue`;
    - `TickRange` → D2 `Bounds<Tick>`;
    - `ValidTime` → D2 `ValidWindow`;
    - `Ccy` → D9 `Currency`.
  - **Opaque count.** It rose by 3 net: `ConversionLawId`, `PayCalendarRef`, `RateTableRef` and `UnitId` were added, and `EffectDraftRef` left the sketches.
- **Final runs.**
  - R15: every file is 0 non-opaque.
  - R3: RESULT PASS.
  - R16 deny-list: 0.
  - R23 deny-list (`i6_rules_r4.py`): 0, PASS.
  - `tablecheck.py`: 48 fences balanced, 101 headings, 0 bad rows.
- **R29 (I6's newer `i6_rules_r5.py`).** It reports producer candidates for D7's modules and registries:
  - `frr-demand::message`;
  - `frr-econ::billing`, `::quote` and `::shipment`;
  - `frr-interchange::charges` and `::settle`;
  - `frr-ledger::metric`;
  - the `frr` registries `account_families`, `cost_centres` and `posting_dims`;
  - FA's own registries `account_types`, `evidence_policy`, `exit_codes`, `units` and `verbs`.

  These need producer-map rows, plus an exemption for FA-owned registries. That is an I6 matter (CO5-I4-6).
- **Other owners.** R14 flagged OPEN-INF-9 (D3) mid-run, and it passes now.

## 8. What I could not verify

- **US customs authority names.** `UsCbp` (19 CFR chapter I) and `UsCensus` (15 CFR Part 30) follow the CFR chapter assignments but were not re-read. The names are HYPOTHESIS; the filing rules themselves are FACT.
- **Mexican customs authority.** The `MxCustoms` authority's name was not re-read from the RGCE.
- **CBP rail release and hold rules** for rail entries were not read and stay HYPOTHESIS. The 15 CFR Part 30 exemptions were not read.
- **eCFR.** The official eCFR redirected to a block page. It was not worked around, and LII was used instead.
- **CTA.** otc-cta.gc.ca failed again (ECONNRESET and TLS), as it did for I1 and I2. The straight-line radius reading stays HYPOTHESIS.
- **TC s.8.4.** Whether the 8 undisturbed hours must be contiguous is HYPOTHESIS; the conservative reading is the default and the piecewise reading is the sensitivity.
- **Read by I3, not re-read by D7:** TC ss.7.8–7.9; 49 CFR §§232.205, 232.209 and 232.211; NOM-005 §§2.5, 2.7 and 2.8. NOM-005's effectivity was not re-read either.
- **§232.213's further conditions** for an extended-haul designation were not read, and the known answer says "assumed met".
- **Transport Canada URL.** The old Duty and Rest URL returned 404, so I used the current page, the one D5 cites.
- **Justice Laws.** The SOR/88-41 full-text page reset the connection once, and the per-page view was used instead. This was a transient error, not a refusal.

## 9. Hand-offs to other owners

These were not edited by me. They are also appended to `R5_carryover.md` as CO5-I4-1…9.

**I6 (D10a, D10b, D9 registries):**
- **CO5-I4-1, delivered:** I6 already landed BD-0300–0303 and the BD-0277 edges in r5. **Still open:** BD-0145's acceptance adds three cases:
  - the border hold under `CustomsHold`, with no charge;
  - a challenged component keyed by `ChargeComponentRef`, with its corrected payment (§23.6);
  - the USD–CAD truth-fold case (PO-ECON-12).

  BD-0212 states its same-currency scope at M2 and the M3 cross-currency certification case, and files GATE-FA-5 by path and binary (FA-RAIL-ACC-17).
- **CO5-I4-2, WP-61:**
  - task beads besides BD-0308: Mexican books and chart import (the OPEN-FA-7 default), the `frr-fa-bridge` MXN amounts and remeasurement, pack part 15 with OPEN-REG-6's rows, and the M5 analytical MXN close (BD-0256);
  - an FD-FA-RAIL-1/-9 ask-tracking bead on BD-0239's pattern;
  - BD-0255's acceptance fails on a missed GATE-FA-3 threshold instead of "or the current certification gap recorded".
- **CO5-I4-3, gates:**
  - BD-0148 proves PO-FA-11 at M1 (CO4-I6-6 (e)) and GATE-FA-7's cash-conservation reduction without FA, with the 100/60/40/30 known answer; BD-0175 requires both reductions on the integrated run;
  - BD-0208 files GATE-ECON-5's two dispositions;
  - BD-0203 carries the s.149 straight-line-versus-track control;
  - PO-CAP-3's intra-period cash-checkpoint control goes to its proving bead.
- **CO5-I4-4, Rule Book beads:**
  - BD-0304 extends to the §26.9 rows for ss.5 and 7.2–7.3 and cites the business-calendar and 08:00 reading rows, which BD-0287 also consumes;
  - BD-0284 authors the Subpart F rows and `ca.subpart_f.category` with their known answers;
  - a WP-17 or WP-50 bead seeds the §26.9 brake-test rows before D5's en-route brake fixture;
  - a WP-17 bead reruns BD-0041's PO-NET-17 fixtures on `resolve` at M1, and BD-0041 consumes the §26.4 M0 stub manifest;
  - App. D's OPEN-REG-8 row is due at M3 (D10a:1084, :1133).
- **CO5-I4-5, keys and index:**
  - `DecisionCardRef` goes in `frr-core::key` (D9 §35.1);
  - the new D7 type names go in `_ID_INDEX`;
  - D9 §32.6/§35.1 places `Blake3` (the plan's content digest, `frr-core::key`) and `MmrRoot(Blake3)`; D7 §22 defines both only so the type lint resolves;
  - optional: write `Some(Ca)` for `shaped_on` in D9 prose.
- **CO5-I4-6, R29 producer map:** rows for the D7 modules and registries listed in §7, and an exemption for FA-owned registries.

**I3 (D5, D6):**
- **CO5-I4-7, border and crew links:**
  - D5 §16.9's border handler evaluates §26.9 `CustomsPredicate`, and `BorderInput.issuer` resolves to a `CustomsAuthority`;
  - D5 §20.3–§20.4 clause types cite the §26.9 rows for ss.5, 7.2–7.3 and 7.6–7.11 and the two reading rows;
  - D5 §16's brake readiness record cites the §26.9 brake-test rows;
  - D6 §18.5 can cite the §26.9 Subpart F rows and `ca.subpart_f.category`;
  - no recognition row is registered, so D5 §20.6's default stands;
  - optional: write `Some(Ca)`.

**I5 (D8):**
- **CO5-I4-8, D8 links:**
  - §29 associates the frozen card, the alternative and the AFE revision (D7 §24.3, §25.3; `AfeRecord` no longer carries card or effect fields);
  - §27.7's customs reports use `CustomsAuthority` (UsCbp and UsCensus names HYPOTHESIS);
  - §28.3's brake-test `rule.*` can cite the §26.9 brake row;
  - D7's `AccessClass` is now `DisclosureAccess` (no D8 change).

**I2 (D3) and I1 (D2):**
- **CO5-I4-9:**
  - D3: the §26.4 M0 stub set exists for PO-NET-17, and the zone 4A wording now quotes RIR s.7(2)(d);
  - D3 and D5: `Jurisdiction` is `{ Us, Ca, Mx }`;
  - D2 §6.4: unchanged, since the straight-line reading stays HYPOTHESIS in both drafts.

## 10. Verification sources read this round

All reads were read-only, with no large downloads and no header spoofing.

- **Transport Canada:**
  - Duty and Rest Period Rules page, modified 2026-04-29;
  - Brake Inspection Rules Part II, modified 2025-10-06;
  - Rules Respecting Track Safety Subpart F, modified 2025-10-06.
- **Justice Laws:** Customs Act; SOR/86-873; SOR/87-150 (current to 2026-11-12); SOR/88-41 s.7 (current to 2026-11-12); CTA s.149.
- **Canada Gazette Part II, 2026-07-01:** SOR/2026-141 and SOR/2026-142.
- **LII:** 49 CFR §§232.207 and 232.213; 19 CFR 123.91; 15 CFR 30.4.
- **SIDOF:** NOM-005-ARTF-2023 (docFuente 5711432); LFD note 4907228.
- **Cámara de Diputados:** LFD texto vigente.
- **govinfo:** 84 FR 46602.
- **Code:** `fsci-opt/src/lib.rs` at `60b91bf1a`; `franken_accounting` `settlement_group.rs` at `a9b50b3e`.

## 11. Structural versus polish

About **60–65% structural, 35–40% polish** by edit volume.
- **Structural:**
  - the card-freeze order and the removal of `effect_drafts` (item 1);
  - cash checkpoints (item 2);
  - the two-book recovery saga (item 4);
  - GATE-FA-7's two reductions (item 5);
  - the oriented solver bound (item 6);
  - the EP 661 movement basis (item 7);
  - the concession-duty clock (item 8);
  - the executable s.149 predicate (item 9);
  - path-and-binary FA filing (item 10);
  - the split GATE-ECON-5 (item 11);
  - the §22.8.1 signatures and the instrument book with known answers;
  - the customs model and its alignment to D5 §16.9;
  - the M0 stub set;
  - the opening-register seed.
- **Polish:**
  - type-lint definitions and renames;
  - register rows that carry verified quotes for clauses other drafts already model (brake tests, Subpart F, duty and rest, qualification);
  - citations and back-pointers;
  - history compression.

**Steady-state verdict.** §22–§26 are **near steady state.** The review's defects were real, but they were all in contracts at the seams: card and effect ordering, cash timing, ambiguous commits, solver-bound orientation, and filing granularity. None required new D7 scope, and every one was fixed by replacing text. What remains is wiring owned by others: I6's beads (CO5-I4-1…6) and the cross-owner type and citation syncs (CO5-I4-7…9). I expect the next D7 pass to be mostly polish, unless a new primary read changes a register row: the CTA guidance, CBP rail release rules, or the RGCE authority name.
