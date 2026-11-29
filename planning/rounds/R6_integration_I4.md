# Round 6 integration log: I4 (§22–§26)

Integrator I4, 2026-11-28. Review integrated: `planning/rounds/R6_review_D.md` (slice D, items 1–9; item 5 targets D4 §21 and is out of scope). Also integrated: the VALIDATION_round5 residuals in my range, the six R5 carry-over rows addressed to D7, and three coordinator messages relaying R6 carry-over rows CO6-I1-7, CO6-I2-4, and the late CO6-I5-7 and CO6-I3-13.

**Edited file.** Only `planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md` (§22 Tariff, §23 Paymaster, §24 Train Order, §25 AFE, §26 Rule Book), edited in place with the Edit tool. The start-of-round backup is in the session scratchpad (`i4r6/D7_r6_start.md`).
- **Size.** 3,317 → 3,340 lines (+23) and 616,046 → 628,200 bytes (+12.2 KB), including the late hand-offs. Round 5 grew by about 320 lines.
- **No section deleted.** A heading diff against the backup shows the same 101 headings, in order, with none added.
- **No ID lost or minted.** An ID diff against the backup finds no lost ID. Every new ID string cites an existing ID: BD-0070, BD-0144, BD-0206, BD-0308, BD-0309, BD-0310–BD-0315, BD-0317, PO-EPI-3, WP-30, WP-55, WP-62, CO5-I6-1, CO6-I1-7, CO6-I2-4, CO6-I3-13 and CO6-I5-7. No retired ID is reused.
- **Tables and fences.** Code fences are balanced (48), and every table row has its header's column count (`lint/tablecheck.py`: 0 bad rows).
- **Steady state.** Each fix replaces the defective text: a field, a variant, a sentence or a cell. History is kept as short "r6, review D item n: r5 said …" notes. The drafter notes gain one "Round 6 additions" paragraph and no new cross-draft block, because the cross-draft rows are CO6-I4-* in `R6_carryover.md`.

**Binding context read.**
- PLAN_SPINE, B8, MOR_FOLD_IN (MF-1…MF-18) and INTEGRATION_DECISIONS (ID-1…ID-57).
- My R5 log.
- `VALIDATION_round5.md`.
- `R5_carryover.md` and `R6_carryover.md`.

Read-only checks against sibling drafts D2 (§6.3, §6.4, §6.6, §8.6), D3 (§12.5, §12.7), D9 (§35.1, §35.2), D10a (§40.3, App. D) and D10b (§45 bead rows).

**Counts.** 8 items in scope: **8 wholeheartedly, 0 somewhat, 0 disagree.** Item 5 is out of scope. Three items (3, 7 and 9) were adopted with small form adjustments, which are explained in the table.

## 1. Review items in scope

| ID | Item | Decision | What changed (D7) | Why |
|---|---|---|---|---|
| R6-D 1 | Correct the Mexican trackage-rights length calculation | Wholeheartedly | §26.4 Mexico:<br>• The "Length limit" FACT is re-quoted from LRSF art. 36 third paragraph (reformed DOF 2025-07-16; re-read 2026-11-28 from the Cámara de Diputados PDF).<br>• A second FACT cites CNA IEBC-003-2023's preliminary opinion, §6.1.4.3 and Cuadro 139 (pp. 326–327 of 599, read): the ceiling is concessioned track plus original-title rights, with agreed rights deducted. For Ferromex, 8,162.3 + 2,284.5 = 10,446.8, less 647.9 = 9,798.9 (arithmetic checked). It is labelled preliminary ("aplicación restrictiva"); the operative instrument controls.<br>• The operative-rights sentence now resolves title and amendments, original-title km and existing or proposed rights as separate operands; an unresolved length or instrument leaves the admission unresolved.<br>• New fixtures: the Cuadro 139 parity test, and a synthetic 100 / 20 / 10 km title where a further 110 km meets the test and 111 km exceeds it.<br>• Drafter note annotated | Round 2 read initial-title rights as *consuming* the limit, so Roadbed would reject rights the published calculation passes. The CNA table is new primary evidence and supplies a numerical oracle. This reverses a round-2 FACT reading, not a binding decision (§2) |
| R6-D 2 | Give the capital oracle a portfolio that can span clusters | Wholeheartedly | §25.3:<br>• Every `InterventionCandidate` kind carries a `CandidateId` (`OperatingChange { id, plan }`, `Maintenance { id, program }`, `Commercial { id, change }`).<br>• `NetworkCapitalProgram.candidates` is the frozen catalog.<br>• `PortfolioValueOracle::value` takes the catalog, and `PortfolioEval.catalog: Blake3` binds its digest.<br>• `Portfolio` loses `cluster`; a comment states local, replacement and whole-program membership.<br>• PO-CAP-8 is extended with the BD-0201 control: the three-cluster replay resolves all member IDs; an operating-only alternative reaches the same oracle; a catalog substitution invalidates the replay | A mandatory `ClusterId` could not describe a joint replacement or the whole-program replay, and non-capital kinds had no address, so I-11's comparison could not enter the oracle. `PortfolioEval.catalog` is the concrete form of the reviewer's "bind the frozen catalog in the replay digest" |
| R6-D 3 | Carry the division agreement from billing into pricing | Wholeheartedly (form adjusted) | §22.8.1:<br>• `price_divisions` takes `division: &ThroughDivision`.<br>• The Commercial dispatch bullet is rewritten: one division across all covered legs; registered terms select the lines; Σ = divisible through amount (PO-ECON-1); missing terms give a scoped `PricingGap`; separately quoted bills stay independent; BD-0145 control with two triggers on one clearing cycle under different agreement versions.<br>§22.9:<br>• `JointThroughRate { authority, division }`.<br>• `CommercialTrigger.division: Option<ThroughDivision>`.<br>• New `ThroughDivision { clearing, agreements }` (`frr-interchange::charges`), with the billing fold's coverage check | Neither the trigger nor the path identified the agreement, so a later agreement could silently replace frozen division terms, and a three-carrier bill could be divided more than once. Form: the reviewer's diff kept `clearing` on the path, added `agreements` beside it, and also defined `ThroughDivision { clearing, agreements }`. I used the one struct in all three places, so the clearing cycle has a single source. Nothing is lost |
| R6-D 4 | Carry statutory payment deadlines into Paymaster | Wholeheartedly | §23.4.1:<br>• `TypedEvent::Statutory` gains `obligation: Blake3` (liable entity, provision, covered period, scope, instalment) and `terms: Option<PaymentTerms>`.<br>• `TermsRule::OrderDate` → `StatutoryDue { due, witness }`.<br>• The cash-timing row is rewritten: MRE due ≤ 30 days after receipt, with written notice at payout; s.146.1 instalments; an unresolved due date is a scoped gap; only realized transfer emits `CashMoved`.<br>§23.4.3: both statutory rows' cash cells.<br>§26.6:<br>• The MRE FACT adds SOR/2001-207 s.4(2)–(3), re-read.<br>• The Engine DESIGN sends forecast, determination, receipt and due date under one obligation, with the PO-REG-4 consumer control (issued Dec 19, received Dec 22, due Jan 21; a Jan 10 transfer falls in January's cash; a withheld receipt gives a gap; a replayed order gives one obligation and one transfer; arithmetic checked).<br>§26.10 Paymaster Out row | r5 paid MRE "on the order date", the wrong clock under s.4(3). It also gave Paymaster no obligation identity, so periods or instalments could merge and cash could land in the wrong affordability checkpoint |
| R6-D 6 | Require the full long-haul interswitching determination before pricing | Wholeheartedly | §26.4 Canada:<br>• The FACT quotes s.129(3)(a) in full (interchange in Canada, reasonable direction) and adds s.135(1)(b) and (2) (remainder rate from comparable local-carrier revenue per tonne-km; not below its average), re-read on Justice Laws, current to 2026-11-12.<br>• DESIGN: a payable amount needs the dated order and its full scoped rate; a verified first-30-km component is shown on its own basis with a typed gap.<br>• `AccessRemedy::LongHaulInterswitching { eligibility, order: Option, first_30km: Option, full_rate: Option }`.<br>• PO-REG-5 adds the first-component-only versus complete-order pair | r5 directed Tariff to check the order but gave the remedy no field for it or for the total rate, so a charge could be computed from the first 30 km alone |
| R6-D 7 | Represent support-only studies and capital programs without probabilities | Wholeheartedly (form adjusted) | §24.3: `InformationOption.support_net_bounds: Option<Bounds<Money>>` (D2 §8.6 `Bounds`, with open sides expressible), and `VoiStatus { …, Indeterminate { se: Option<Money> }, SupportOnly }`. §24.4: the support-only bullet is rewritten.<br>§25.3:<br>• `SurrogateValidated.selection_freq: Option<Ratio>`.<br>• `cvar: Option<(Ratio, Money)>`.<br>§25.7:<br>• The CVaR bullet: `Some` under SupportOnly leaves the requirement unresolved and withholds ranking; `None` allows support-only bounds and maximum regret; BD-0201 runs both.<br>• The Robustness bullet: selection frequency, mean regret and DRO only under an admitted basis; maximum regret always.<br>• The Constraints line refers to the CVaR bullet.<br>GATE-CAP-1: selection frequency only under an admitted resampling design | The types forced an implementer to invent a statistic or emit an invalid card on a path §§24.5 and 25.7 permit. Form: `Indeterminate.se` is `None` for exact or bound-based results, and the `cvar` comment points to §25.7 rather than restating it |
| R6-D 8 | Make write-off recovery replayable under the projection ceiling | Wholeheartedly | §23.4.1:<br>• The `Correction` comment covers `CashApplied` or `NonCashResolution` allocations on the same leg.<br>• The conservation bullet adds the same-leg, currency and reversible-amount checks and an idempotent replay; reversing an application restores unapplied cash, and reversing a noncash resolution reopens the leg.<br>• The Recovery bullet: reopen part of the write-off, then `CashApplied`, with the BD-0148 control (write off 20, recover 8 → 8 cash, 12 written off, 0 open; replays change nothing; arithmetic checked).<br>§23.4.2: the Ceiling bullet now reads "no book-posting, book-period or journal-correction API".<br>G-FA-5 row (§23.16) rewritten.<br>For consistency: doctrine item 4 and the `project` doc comment now say "no book periods, no journal corrections" | r5's lint banned any exported reversal type, including the ledger's own `ResolutionReason::Correction`, and its recovery cited a write-off through a variant that reversed only applications. The fix keeps CF-06/ID-21: economic allocations are projection inputs, and FA period law stays behind the bridge |
| R6-D 9 | Put the Canadian engine acceptance at its actual milestone | Wholeheartedly (citation adjusted) | §22.12:<br>• T-ECON-13 When: "Part 1: M1 (BD-0144; GATE-ECON-4 filed by BD-0146). Part 2: M2 (BD-0206 after BD-0203; GATE-REG-2 filed by BD-0208)".<br>• "(§26.15)" → "(§26.14)".<br>§26.14:<br>• GATE-REG-2 When: "M2 (BD-0208 after BD-0206)".<br>• The M0 stub set and its BD-0310 rerun keep their own PO-NET-17 receipts and are not GATE-REG-2 evidence.<br>• The round-0 sentence is kept as a parenthetical | r5's "M1" preceded its producer (BD-0203 at M2). Citation: the reviewer cited BD-0146 for part 1. D10b shows that BD-0144 runs the URCS known answers and BD-0146 files GATE-ECON-4, so both are cited. The round-0 history is compressed, not dropped |
| R6-D 5 | (D4 §21, KILL-YC-6) | Out of scope | Not applied | I2's section |

## 2. Proposed changes to binding decisions

None. Item 1 reverses the round-2 D7 FACT reading of LRSF art. 36 ("initial-title rights count against the limit"). That reading was never an ID, MF or B8 decision, so it is recorded here as a reversal on new primary evidence (the CNA's published Cuadro 139 calculation, plus the re-read statute), not as a binding change.

Compliance checks on this round's edits:
- **CF-06 and ID-21 (item 8).** `frr-ledger` stays a pure projection. G-FA-5 now bans book-posting, book-period and journal-correction APIs. Economic allocation reversals are projection inputs.
- **ID-40.** The "reconcil" count is 14 before and after. No new occurrence was added, and all 14 are case (b) bookkeeping (§3).
- **ID-56.** T-ECON-13 stays one owner row with two parts. Only its When cell and the section pointer changed.
- **ID-20.** No authorization field was added to cards or AFE types.
- **ID-41.** The planted Part 1145 row is untouched.
- **MF-10.** Unchanged: GATE-ECON-5 keeps its two dispositions.

No MOR or ID violation was found in §22–§26 this round.

## 3. Validation items

VALIDATION_round5 reports no lost IDs and no unlabelled sections for D7. Its only references in my range are the ID-40 "reconcil" occurrences at PLAN_round5 L10265, L10313, L10351, L10376, L10941, L11950, L12028 and L12168. These map to D7 lines 117, 165, 203, 228, 793, 1802, 1880 and 2020 at round start (D7 line = PLAN line − 10148).

| Residual | Status |
|---|---|
| ID-40 wording at the eight lines above | **Checked; compliant; no edit.** Each is case (b) bookkeeping: the §22.4 reconciliation line (decision cost against certified actual, and against the URCS view), `econ.reconcile`, and the §22/§24 interface rows that carry those lines. Re-checked after all edits: 14 "reconcil" hits before and after, all case (b) (receipt-based recovery from B8, reconcile-by-manifest, and GATE-FA-7's projection-to-truth reduction included) |
| Lost IDs and unlabelled sections | **None reported, and none introduced** (ID diff and heading diff above) |

## 4. R5 carry-over

| Row | Status | Reason |
|---|---|---|
| CO5-I1-4 | **Already applied** (r5) | (a) §22.1 and §23.1 item 7 cite D1 §0.4 item 2. (b) §26.3 supplies the operative instrument behind `TimeBound::Unbounded { witness }`. (c) The CTA straight-line HYPOTHESIS stays aligned with D2 §6.4. All are still present (spot-checked) |
| CO5-I5-3 | **Already applied** (r5) | SOR/87-150, SOR/2026-141 and SOR/2026-142 register rows with the dated statuses and known answers. `CustomsAuthority` names the authority on the customs rows. Still present |
| CO5-I2-5 | **Already applied** (r5) | (a) The CTA straight-line reading stays HYPOTHESIS, with the zone 4A/4B pair. (b) `Jurisdiction` is defined once in §26.3 as `{ Us, Ca, Mx }`. (c) The M0 rule-receipt stubs. (d) GATE-FA-3 cites `gen:shortline-mx/v1`. Still present. The r6 edit (b) under CO5-I6-1 below updates the stub-rerun bead |
| CO5-I3-3 | **Already applied** (r5) | Brake-test, TC Subpart F, TC Duty and Rest, SOR/87-150 and SOR/2026-141/-142 clause rows; `Jurisdiction`; `ComplianceViolation`. Still present |
| CO5-I3-4 | **Already applied** (r5) | (a) `CustomsHeld`/`CustomsHold` mapping. (b) OPEN-REG-8 at M3. (c) `WorkAttempt`, `WorkCompleted`, `Retirement`. (d) Opening register `source: None`. (e) `InterventionSource::Afe`. Still present |
| CO5-I6-1 | **Applied** (r6) | (a) The §23.7 WP-61 bullet is rewritten in place to cite the delivered beads: BD-0312 and BD-0313 (WP-61), BD-0308 in WP-55 (r5's WP-15 would close a WP cycle), BD-0314 (WP-55), BD-0315 (WP-62) and BD-0311 (WP-41). BD-0275 reads BD-0311 at its cutoff without a blocking edge (§44.4 rule 23).<br>(b) The §26.4 stub rerun is BD-0310 in WP-30.<br>(c) The GATE-REG-1 When cell now matches D10a §40.3: "Before the first affected M2 regulatory output, on its cited register revision".<br>(d) Crate homes confirmed against D9 §35.1: `Blake3`, `MmrRoot`, `DecisionId` and `DecisionCardRef` in `frr-core::key`; `Jurisdiction` and `CustomsAuthority` in `frr-core`; `CustomsStep`, `CustomsPredicate`, `LegalInstrumentKind` and `ComplianceViolation` in `frr-regime`; `PricingContext`, `RateTablePin` and `PricingFamily` in `frr-ledger`; `CashCheckpoint`, `SolverBound` and the other §25.3 types in `frr-capital`. The `kernel` → `regime` edge is confirmed in D9 §35.2 (BD-0318 on BD-0317's rows). §22.3's comment now cites "(D9 §35.1)". Three other stale "I6 hand-off" notes were replaced the same way: §22.8 commercial keys "registered in D9 §35.1", and "BD-0145's acceptance carries them" and "BD-0148 carries them", both checked in D10b.<br>(e) BD-0317 is cited in the §26.10 Interfaces "Out" row for §16.9, §38.3 and D8 §27.7 (the row the CO calls §26.9's). BD-0317 keeps D7's statuses: the EEI exemptions and the US release predicate are HYPOTHESIS, and the US predicate returns `Unresolved`. It does not restate that the UsCbp and UsCensus names are HYPOTHESIS (optional CO6-I4-7) |

## 5. Hand-offs received

### I1 hand-offs (coordinator message; CO6-I1-7)

Checked first against D2 r6: §6.4 line 173 (Canadian arm at M2; Paymaster checks the projection's retained activity), §6.6 `PO-EPI-3` (BD-0070 at M1 fixed receipts; BD-0206 continuation at M2; BD-0208 consumes it), and §6.3 `InformationCut::Actor.delivery: Option<DeliveryCursor>` (absent for `Dated`).
- **(a) Applied.** In §26.4's "From eligibility to service and settlement" block, the retention sentence moved out of the settlement-verifier bullet into its own role bullet. That bullet reads: "Paymaster's pure truth-cash projection (§23.4, not FA certification) keeps the empty leg's cost-bearing activity". Car hire and other obligations stay separately scoped. The Fixtures bullet adds that BD-0206 runs the continuation natively at M2 (`PO-EPI-3`), and that BD-0070 checks only Gauge's scope and provenance on fixed receipts at M1.
- **(b) Applied.** The GATE-REG-2 owner row reads: "PO-REG-5's disposition consumes BD-0206's `PO-EPI-3` Canadian continuation receipt".
- **(c) Applied (optional).** §24.8's retrospective card names its cut as "D2 §6.3 `InformationCut::Actor` on a `Dated` visibility relation, with no delivery cursor". A historical decision is a non-simulation cut, which matches D2 §6.3's `Dated` rule.

### I2 hand-offs (coordinator message; CO6-I2-4)

Checked first against D3 r6: §12.5 `Restriction::LocalServiceOnly { industries }`, `EndpointRelation { basis: EndpointBasis, origin, destination }` and `EndpointBasis { OperatingLeg, Shipment }` (D3:978–983); `ValidSpan { window: ValidWindow, start_basis, end_basis }` (D3:899); and §12.7 "Endpoint binding" (D3:1247), including the destination-only substitution in BD-0041 and BD-0310.
- **(a) Applied.** In §26.4 Mexico, the loadable-right sentence cites D3 §12.5's `EndpointRelation` and `LocalServiceOnly` restrictions. The permission witness carries the checked instrument's track, products, length and endpoint relation (D3 §12.7). The one-commodity, one-relation fixture names the relation as an `EndpointRelation`, with D3's destination-only substitution as its endpoint control.
- **(b) Applied.** §26.10's rights-evidence row now states validity "as a Gauge `ValidWindow` with a basis per endpoint (D3 `ValidSpan`)". The old "validity interval" did not state a single basis, but the coordinator asked for the row to match.

### Late hand-offs (coordinator message after I5 and I3 finished; CO6-I5-7, CO6-I3-13)

**CO6-I5-7 (D7 §24.3, §25.10).** Checked first against D8 r6: §28.7 defines `TerminalReferenceReceipt` and `TerminalValueReceipt` as frr-core value records (D8:1136–1144); the §28.7 types table makes `PairedRunRef` and `FlowPerimeterRef` `frr-core` digests (D8:1286); and the §29.6 types table puts `AltId` in `frr-core::key` (D8:1922).
- **(a) Applied.** The §25.10 comment "§35.2 places the schema …" now says that D8 §28.7 defines both receipts over the basis types and that D9 §35.1 registers their home. The old text is kept as a "was" note. D9 does not show the registration yet; that is CO6-I5-2 for I6.
- **(b) Applied.** In the opaque index's §27–§28 line, the two receipt Refs now say they address D8 §28.7's records, and `FlowPerimeterRef` and `PairedRunRef` are marked as `frr-core` digests. All names stay in the index, so the opaque count is unchanged (151).
- **(c) Applied.** In the opaque index's §24 line, `AltId` is marked as declared in `frr-core::key` (D8 §29.6), with its meaning still in §24.3. D9's registration is CO6-I5-1 (b) for I6.

**CO6-I3-13 (confirmation).**
- **Recorded.** D5 and D6 were spot-checked: `CustomsPredicate`, BD-0317, `BorderInput.issuer: CustomsAuthority`, `Some(Ca)`, BD-0309 and the business-calendar row are in D5, and `ca.subpart_f.category` is in D6. The round-5 cross-draft block's D5 and D6 bullets now say "applied", with §17.4's brake-test cite via BD-0309.
- **§213.237 row: not changed.** It states targets "per designated rail inspection segment" at a per-mile-year rate and never a tested-mile basis, which is consistent with D6's `AnnualRateResult` over the designated track length.

### I6 hand-offs (coordinator message; CO6-I6-3, for information)

**Checked; already matches; no D7 edit.** D9 §35.1 (D9:797–825) now registers:
- `TerminalReferenceBasis`, `TerminalValueBasis` and `RankAgreement` in `frr-core`;
- `TerminalValueReceiptRef`, `TerminalReferenceReceiptRef`, `HandoverPolicyRef`, `DisposalMarketRef` and `ObligationRef` in `frr-core::key`;
- `ThroughDivision` in `frr-interchange::charges`;
- `PaymentTerms` and `TermsRule::StatutoryDue` in `frr-ledger`;
- `VoiStatus::SupportOnly` in `frr-decide`.

Against D7:
- **D7:157** lists the four Roundhouse Refs under their semantic owner (§27–§28 Roundhouse) and names no crate for them. It calls `PairedRunRef` and `FlowPerimeterRef` `frr-core` digests, which `frr-core::key` refines.
- **D7:162** names none of these types.
- **Elsewhere in D7:** `ThroughDivision` is commented `frr-interchange::charges` (D7:671); §23.4.1 types are `frr-ledger`; §24 is `frr-decide` (D7:1753); and the §25.10 comment cites D9 §35.1 (CO6-I5-7 (a)).

**Told I6 (CO6-I4-9, optional).** D9:803 gives the meaning of `HandoverPolicyRef` and `DisposalMarketRef` as "[D7 §25.10]". D7 §25.10 only carries them: the handover policy π_h and the sale-model card are D8 §28.4 concepts (OPEN-ARENA-4, owned by Roundhouse), which is how D7:157 lists them. D9:803 also cites `ObligationRef` as "[D7 §23]", but D7 never names that type. Its definition is D8 §28.7's types table (D8:1287: an open obligation in the §23 stream, by `EconomicLegRef`).

No other R6 carry-over row is addressed to I4. Re-checked before finishing: CO6-I1-7, CO6-I2-4, CO6-I3-13, CO6-I5-7 and CO6-I6-3.

## 6. Additional changes outside the review

- **`ThroughDivision` crate home.** The struct is commented `frr-interchange::charges`, beside `price_divisions` and `InterchangeAgreementId` (D7 §22.3 table). `frr-econ` can hold it on `CommercialTrigger` through D9 §35.2's existing `econ` → `interchange` edge, and `ledger` names neither crate.
- **Drafter notes.** One "Round 6 additions" paragraph lists the re-shaped types and the re-read sources.

## 7. Type lint and deny-lists

The required command was `python3 -I …/i6_rules_r3.py D10b … --plan D1 D2 D3 D4 D5 D6 D7 D8 D9 D10a D10b --own D7`, with all eleven drafts listed.
- **R15 type lint.** D7 has 0 undefined non-opaque names and 151 opaque names, unchanged from round-5 end. Every file has 0 non-opaque names, and no third-party types are flagged.
- **R16 deny-list.** 0 hits in every file.
- **R17.** 53 of 53 M1 exit gates.
- **Overall: RESULT PASS.**
- **Also run.** `i6_rules_r4.py`: R23 deny-list (201 IDs), 0 hits, PASS. `i6_rules_r5.py`: R25–R29 notes only; R29 has 56 of 56 modules and registries with a builder; PASS.
- **`lint/tablecheck.py`.** 48 fences balanced, 101 headings, 0 bad rows.

## 8. What I could not verify

- **No unverifiable reviewer fact.** Every new fact in review D was read from its primary source before adoption: LRSF art. 36, the CNA opinion's §6.1.4.3 and Cuadro 139, CTA ss.129, 135 and 146.1, and SOR/2001-207 ss.2–4. No new fact was adopted as HYPOTHESIS, and none was rejected.
- **CNA opinion status.** The opinion is preliminary. D7 says so, and the operative title, agreement or order still controls an actual right. Whether a final CNA resolution keeps the "aplicación restrictiva" reading is not knowable yet.
- **Carried forward.** The UsCbp and UsCensus names, the MxCustoms name, and the CTA straight-line radius stay HYPOTHESIS, as in R5 §8. None was re-read this round.
- **Fetches.** No site refused automated access this round. All fetches used a plain tool User-Agent.

## 9. Hand-offs to other owners

I did not edit these files. Each item is appended to `R6_carryover.md` as CO6-I4-1…8.

**I6 (D10a, D10b, D9 registries):**
- **CO6-I4-1, BD-0145 (item 3).** Add the division control:
  - two through triggers on one clearing cycle under different agreement versions, where substituting either version changes or refuses its division;
  - a three-carrier through bill divided once across its covered legs (Σ = the divisible through amount, PO-ECON-1);
  - missing terms give a scoped `PricingGap`.
- **CO6-I4-2, BD-0201 (items 2 and 7).** Add PO-CAP-8's catalog controls:
  - the three-cluster replay resolves all member IDs;
  - an operating-only alternative reaches the same oracle;
  - a catalog substitution invalidates the replay.

  Also add the support-only controls:
  - `cvar: Some` under SupportOnly is unresolved and withholds ranking, while `cvar: None` gives bounds and maximum regret, on the same unweighted leaves;
  - `selection_freq` is absent;
  - `VoiStatus::SupportOnly` with `support_net_bounds`.

  GATE-CAP-1's filer reports selection frequency only under an admitted resampling design.
- **CO6-I4-3, BD-0148 (item 8).** Add the recovery control (write off 20, recover 8 → 8, 12, 0; replays change nothing) and the correction checks (same leg, currency, reversible amount). The G-FA-5 lint's implementing bead uses the new wording.
- **CO6-I4-4, BD-0206 (items 4 and 6).** Add PO-REG-4's receipt-based due-date control (Dec 19 / Dec 22 / Jan 21; the Jan 10 transfer; the withheld receipt; the replayed order) and PO-REG-5's long-haul pair.
- **CO6-I4-5, D10a timing (item 9).**
  - §40.3 GATE-REG-2 (D10a:571): "M1–M2" → "M2 (BD-0208 after BD-0206)".
  - Any T-ECON-13 index entry: part 1 at M1 (BD-0144, GATE-ECON-4 by BD-0146), part 2 at M2.
  - Optional: App. D OPEN-REG-2 and OPEN-REG-3 (D10a:1134–1135) are due "M1" with GATE-REG-2, so align them to M2.
- **CO6-I4-6, D9 §35.1 and `_ID_INDEX`.** Index `ThroughDivision` in `frr-interchange::charges`, `TermsRule::StatutoryDue` (replaces `OrderDate`) and `VoiStatus::SupportOnly`. No new crate edge is needed.
- **CO6-I4-7 (optional), BD-0317.** State that the UsCbp and UsCensus authority names are HYPOTHESIS. It already keeps the EEI and US release statuses.

**I2 (D3), for information:**
- **CO6-I4-8.** D7 §26.4 now defines the art. 36 ceiling as concessioned track plus original-title rights, with agreed and imposed rights counted against it as separate operands. It cites Cuadro 139's parity case and the 100 / 20 / 10 → 110 / 111 synthetic case. D3 currently states no length rule (D3:961, :979), so no change is needed. If D3 §12.7's admission ever states the length check, it should use this ceiling.

## 10. Verification sources read this round

- **Justice Laws (laws-lois.justice.gc.ca), current to 2026-11-12, read 2026-11-28.**
  - CTA s.129 (including s.129(3)(a)), s.135 ((1)(b) and (2)) and s.146.1.
  - SOR/2001-207, full text: s.2 tiers, s.3(2) order within 10 days, s.4(1) payment form, s.4(2) written notice at payout, s.4(3) payment within 30 days of receipt.
- **Cámara de Diputados, LRSF texto vigente** (PDF, latest reform DOF 14-11-2025). Art. 36, third paragraph, "Párrafo reformado DOF 16-07-2025".
- **CNA, IEBC-003-2023 Dictamen Preliminar** (PDF, 20.9 MB, under the 50 MB limit and not an archive). §6.1.4.3, p. 326, and Cuadro 139, p. 327 of 599. Every row's arithmetic was checked. FERROMEX is exact: 8,162.3 + 2,284.5 = 10,446.8 and 10,446.8 − 647.9 = 9,798.9. LCD is exact: 1,000.6 + 302.1 = 1,302.7 and 1,302.7 − 165.6 = 1,137.1. KCSM's printed figures are each 0.1 km off: 4,344.0 + 1,785.8 = 6,129.8 against the printed 6,129.9, and 6,129.9 − 450.3 = 5,679.6 against the printed 5,679.5. That fits rounding of unrounded components, which is why only Ferromex is the D7 parity fixture.
- **Read-only plan cross-checks.**
  - D2: `Bounds` in §8.6, §6.3 and §6.4, and the §6.6 `PO-EPI-3` row.
  - D3: §12.5 and §12.7.
  - D9: §35.1 and §35.2.
  - D10a: rows 571, 644 and 1134–1135.
  - D10b: BD-0041, BD-0070, BD-0144–0148, BD-0201, BD-0203, BD-0206, BD-0208, BD-0255, BD-0275, BD-0308, BD-0310–0315 and BD-0317.
- **Scratch files.** Downloads are in their own directories under the session scratchpad (`i4r6/dl_jl`, `i4r6/dl_lrsf`, `i4r6/dl_cna`), beside the helper `i4r6/h2t.py` and the backup `i4r6/D7_r6_start.md`. Nothing was deleted. The 20.9 MB `dl_cna/dictamen.pdf` is the only large file. The user may remove it once the round is accepted; I did not.

## 11. Structural versus polish

**Estimate: about 65% structural and 35% polish by changed text.**
- **Structural.** Seven of the eight review items changed a contract, and each was a narrow repair:
  - a missing field (items 3, 4 and 6);
  - an address on every candidate kind (item 2);
  - optional statistics on a path the plan already permits (item 7);
  - a lint scope and a recovery sequence (item 8);
  - a corrected statutory computation (item 1).
- **Polish.** Item 9 (milestone and pointer), CO5-I6-1 (bead citations), CO6-I1-7, CO6-I2-4 and the stale hand-off notes.
- **What did not change.** No section, ID, gate or mechanism was added.

**Steady-state verdict: at steady state for §22–§26 structure, though not yet free of defects.**
- **Evidence for steady state.**
  - Net growth is +22 lines, against +320 in round 5.
  - No new IDs or sections.
  - All lint passes.
  - Every finding was fixed in place with the smallest change.
- **Why it is not defect-free.** Review D still found eight high- or medium-impact contract gaps. They sit at the type boundaries between Tariff, Paymaster, AFE and Rule Book, where a prose promise had no carrier field. One (item 1) came from new primary evidence and is unlikely to recur.
- **Next round.** I expect another defects-only round to find mostly polish and boundary-precision items. Further structural change is not warranted.

## Round 6b (fresh-eyes sweep)

Source: `R6_validation_fresh_eyes.md` §5, defects 1, 3, 4, 7, 8, 9 and 13 (D7's parts), under the shared contract `R6b_contract.md`. Each edit is marked "r6b (R6 fresh-eyes #n)". Also applied: CO6-I5-10 (I5) and CO6-I3-18 (I3), both relayed by the coordinator during the sweep.

**Size and checks.**
- D7 goes from 3,340 to 3,341 lines (+1, the wrapped `lead` comment) and from 628,200 to 633,035 bytes (+4.8 KB), all in-place sentence replacements.
- Headings are unchanged (101), fences are balanced (48), and tables have 0 bad rows.
- No ID is lost or minted. The ID strings new to D7 this sweep cite existing beads, rows and tasks: BD-0032, BD-0205, BD-0228, BD-0318, SRC-US-033, -051, -053, SRC-CA-015, -023, SRC-MX-012, TASK-BILLING-AUDIT, CO6-I3-18 and CO6-I5-10. BD-0142, BD-0146, BD-0199, BD-0203 and SRC-CA-014 were already cited.
- "reconcil" is still 14 hits, all ID-40 case (b).
- The `--own D7` lint passes (§7 command): R15 D7 0 non-opaque / 151 opaque, R16 0, R17 53/53, R23 0, R29 56/56.

| Defect | D7 location | Decision | What changed | Why |
|---|---|---|---|---|
| #1 GATE-ECON-3 has no FAF producer | §22.7.1 Baseline demand | Wholeheartedly | The bullet names the producers fixed in the contract. BD-0032 parses FAF5 and PUWS. BD-0142 fits `FafShareFit` by distance band × commodity group and runs T-ECON-6 on the held-out region with the shuffled-distance control. BD-0146 files GATE-ECON-3 | The M1 exit gate had no measurement to file |
| #3 WP-40 reference amounts and MRE inputs have no source | §22.10 Tariff-intelligence Inputs; §26.6 MRE; PO-REG-4 and PO-REG-5 rows | Wholeheartedly | §22.10 Inputs ties each input to its App. J row: `f883-g4tq` SRC-US-051, AgTransport tariff rates SRC-US-053, URCS SRC-US-033, CTA interswitching SRC-CA-014 and the MRE determinations SRC-CA-015. BD-0203 admits them, with the short-line examples under D3 §11.4's coverage-table rows, as GATE-ECON-5's engine reference amounts.<br>§26.6 adds a **FACT** from CTA s.151, re-read 2026-11-28 on Justice Laws (current to 2026-11-12). A, B and D are statutory base-year constants for CN (s.151(2): $348,000,000; 12,437,000 t; 1,045 mi) and CP (s.151(3): $362,900,000; 13,894,000 t; 897 mi). C, E and F (the volume-related composite price index, s.151(4)) are Agency determinations, pinned from SRC-CA-015 and admitted by BD-0203.<br>PO-REG-4 and PO-REG-5 cite SRC-CA-015 and SRC-CA-014 | BD-0203 needed named sources for GATE-ECON-5, PO-REG-4 and PO-REG-5. The s.151 split was verified rather than assumed. The short-line tariff rows have no App. J IDs yet (I2), so D7 cites the coverage table instead of inventing IDs (CO6-I4-10) |
| #4 Capital overlay has no producer | §25.5 step 3; §25.11 In row; the §25.3 `WorkScope::New` comment | Wholeheartedly | Step 3: AFE runs §16's path oracle over the pinned projection with and without each candidate set's `InfraSpec` overlay. It cites D3 §12.5 (`InfraSpecRef`), D5 §16.6's "path oracle over a capital overlay" (verified, D5:1874), D5 §15.18's §24/§25 `Construct` row and BD-0199. The old wording is kept as a "was" note.<br>§25.11 In row: routes are bound to the projection digest and the `InfraSpecRef`.<br>`New { … }` comment: its `InfraSpec` overlay mints its spans | A `Construct` could not carry a proposed span, and GATE-CAP-3's newly feasible paths had no producer. CO6-I3-18 (b) asked for the D5 citations |
| #7 TASK-BILLING-AUDIT is a name only | §22.15 GATE-ECON-9; §22.8 billing-audit paragraph | Wholeheartedly | GATE-ECON-9 points to D8 §28.9's task row at `commercial.bill_audit/1`, compiled by BD-0205. It defines its numbers from D8's counts, pooled over the ≥ 20 worlds: recall = matched plants / planted leaks, and precision = matched flags / all flags. A match needs the plant's `ChargeComponentRef` and class, and each plant matches at most one flag, so duplicates and flags on unplanted components are unmatched. The scored subject is the frozen Commercial-desk auditor against the flag-nothing default.<br>§22.8: the eight planted classes are a closed list and the only `flag.reason` vocabulary | The 0.9 thresholds had no definition. CO6-I5-10 (a)–(c) was checked against D8 §27.4 (D8:163) and §28.9 (D8:1351) |
| #8 US customs hold cannot close; Mexican steps absent | §26.9 `CustomsPredicate.lead`; Border customs release row (DESIGN and fixtures) | Wholeheartedly | `lead: Option<(DurationMs, Option<DurationMs>)>`, a (min, max) window.<br>The US release predicate stays HYPOTHESIS and resolves against `BorderScript.release_profile: Option<RuleProfileRef>` (D5 §16.9; `RuleProfileRef` in `frr-core::service`, cited, not redefined). Rule Book owns the profile rows: `UsCbp` `Release` predicates on fixture `LawVersionId`s, with no legal claim. With `None`, only the law-keyed rows apply, the result is `Unresolved`, and no release is defaulted.<br>Three Mexican rows come from the existing §26.8 **FACT** (RGCE 2026 rule 1.9.11, SAT PDF read 2026-11-28, R4 log): the cargo document (`AdvanceInfo`; no lead time in that reading, so `lead: None` and HYPOTHESIS); the exit notice 2–12 h before arrival (`ExportFiling`, window (2 h, 12 h), inclusive bounds a DESIGN reading); and the entry exchange list after the pedimento, ≥ 30 min before crossing (`ArrivalReport`, (30 min, None)).<br>Fixtures: the exit-notice boundaries at 12 h 01 min and 1 h 59 min fail, and 12 h 00 min and 2 h 00 min pass; plus the Mexico→US carload with and without a release profile (BD-0317) | BD-0192's US hold had no end, and an early Mexican exit notice could not fail. No new FACT: the Mexican rows map the existing verified reading, and the one unread lead time is labelled HYPOTHESIS |
| #9 No FX rate has a source | §23.6 Cross-currency pairs | Wholeheartedly | New "Which rate (DESIGN)" sentence. In a synthetic world, each §14 world card carries a dated synthetic `FxRate` path (`FxRateKind::DailyReference`, registered `ConversionLawId`). On real data, for the remeasurement purpose only, the Bank of Canada daily rate (SRC-CA-023) is used for USD–CAD and the Banxico FIX column (SRC-MX-012) for USD–MXN. Each is a `DailyReference` with its publication cut (D9 §32.3), subject to Waybill's use review. A missing value gives `MissingRate`. BD-0228 and BD-0313 cite the rule | The M3 USD–CAD and M4–M5 MXN cases would otherwise refuse or invent a rate. The series descriptions are App. J's [V] rows (2026-11-28), so D7 asserts no new FACT about them |
| #13 BD-0145 uses a kernel-minted hold at M1 | §22.9 PO-ECON-1 fixture sentence | Wholeheartedly | At M1 in BD-0145, the border hold is a frozen, hand-built `CustomsHold` trace consumed only by `frr-econ`. The kernel mints holds from M2 (BD-0318) | The M1 test either waited on BD-0318 or hand-built a hold the kernel forbids |

**Counts.** 7 defects: 7 wholeheartedly agree, 0 somewhat, 0 disagree. Hand-offs are CO6-I4-10…14 in `R6_carryover.md`.

**Not verified.**
- The Mexican cargo document's lead time is HYPOTHESIS.
- The reading of the 2–12 h window as inclusive is DESIGN.
- Later SAT amendments to RGCE 2026 were not re-checked (as in R4).
- No site refused access. The only download was the CTA s.151 page (42 KB, plain tool User-Agent), saved in its own scratch directory, `i4r6b/dl_jl151`.
