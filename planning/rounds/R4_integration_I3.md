# R4 integration log: I3 (D5 §§15–17, §20; D6 §§18–19)

Integrator I3, 2026-11-28. Review integrated: `planning/rounds/R4_review_C.md` (items 1–12). Files edited, all with the Edit tool:
- `planning/drafts/D5_trainsheet_tripplan_hump_crew.md`
- `planning/drafts/D6_sectiongang_railmill.md`

Rows were also appended to the end of `planning/rounds/R4_carryover.md` (CO4-I3-1…4).

Binding context checked: PLAN_SPINE, B8, MF-1…18, ID-1…57. The rulings that mattered most were ID-57 (solver-free `frr-plan`), ID-40 (reconcile wording), ID-42 (RC families), ID-10, CF-01, CF-02, CF-06 and CF-08.

No new PO, GATE, KILL or OPEN ID was minted. GATE-KERN-9, KILL-KERN-CONT and OPEN-NET-9 already existed in the D10a register, and their owner rows now sit in D5. No retired ID was reused.

**Counts.** 11 wholeheartedly agree, 1 somewhat agree, 0 disagree.

## 1. Review items

| Review | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| R4-C | 1 Movement rights bound to the operating carrier | Wholeheartedly | **D5 §15.7** grant check 4 gains a "Movement rights" bullet: an ordered continuation under the issued leg, the §12.7 witness, the same predicate at grant and entry, and hold or replan on expiry. **D5 §15.18** §12 Roadbed row now takes a frozen operating-leg witness projection. **D5 §16.6** Rights row is replaced; the data owner is now §12 and §26. **D5 §16.14** PO-PLAN-1 gains a four-case rights fixture (BD-0098, BD-0114) and an LRSF art. 2 FACT. | An operator-level `may_operate` allowed two incompatible implementations. D3 §12.7 already defines the operating-leg witness and PO-NET-17, so nothing new was invented. LRSF art. 2 fr. II and III were verified. |
| R4-C | 2 HOS admission tested on the candidate activity | Wholeheartedly | **D5 §20.5** `plan::deadline(prefixes, proposed: &DutyProposal, r, ex, v)`, a new `DutyProposal`, and a comment that `plan` projects through `hos::project`. Item 7 is rewritten as the candidate-continuation contract with 3 sub-bullets. Item 8 names BD-0092/0093/0094/0115. Item 2 names the guard on the candidate. **PO-CREW-8** is rewritten. **D5 §15.9** step 2 and the **§15.3** crew-types row are updated. | The r2–r3 "agree" definition is refuted by a compliant crew still in required rest, and by a historical violation after eligibility returns. The inclusive-limit boundary is now explicit. 77 FR 12408 §IV.A ("fresh start") was verified. Verifier independence (PO-CREW-8 dependency gate) is unchanged. |
| R4-C | 3 Custody on the agreement's qualifying event | Wholeheartedly | **D5 §16.9**: the machine bullet now reads "sole physical workflow" and `Received` means confirmed receipt, with the D7 mapping list kept. The enum comments change. The custody bullet becomes four bullets: the trigger pinned at admission; an atomic switch with one `CustodyTransfer` per (car, lineage) and a restore-proof receipt index; separate event identities; and the 09:00/10:00/11:00 fixture. **PO-PLAN-7** is extended. The §17.8 EP 787 triggers are untouched. | One trace must yield 09:00, 10:00 or 11:00 custody depending on the agreement. Moving `Received` would lose the confirmation witness that EP 787 needs. |
| R4-C | 4 Who builds, checks and issues itineraries | Wholeheartedly | **D5 §16.4**: `TripPlan.plan: PlanVersionRef` (was `PlanId`) and a new `NoItinerary` enum. **D5 §16.7** "Car trip plans" is replaced by four bullets: the BD-0097 earliest-arrival producer in `frr-plan-solve`, `frr-plan::check`'s linear walk, Train Sheet actuation, and the M1 witness. The `TripPlanIssue` comment (§15.8) and the §15.18 §16 row are updated. | GATE-PLAN-4 had no named producer, and `PlanId` could not support the exact-version check. The producer sits in `frr-plan-solve`, so ID-57 holds. |
| R4-C | 5 Terminal private disposition for every accepted action | Wholeheartedly | **D5 §15.4.4**: the `submit` and `close_held` doc comments are rewritten. A new `ActionStatusEntry`, `ActionStatus` and `TerminalDisposition` form the status index; `HeldEffect` is kept as the HeldAtStop slice; `HeldSummary` gains closed-queued and closed-deferred counts. The "Held effects" bullet becomes "Private action lifecycle" with 3 bullets. FX-KERN-9 gets an r4 extension (BD-0113, BD-0132). **PO-KERN-15** gains "one original ticket, a legal private status history and exactly one terminal disposition", plus `accepted = terminal + outstanding`. | An action queued one event before a stop, or deferred, could end with no disposition. That would make evaluation counts depend on event order. |
| R4-C | 6 Ordered cut access | **Somewhat** | **D5 §17.3** `TrackSpec.access`, `TrackEnd`, `CutAccess`, and `PullStart { from: SmallVec<[CutAccess; 8]>, to, enter }`. **D5 §17.4** gains an "Ordered cut access" bullet, a queue-only-yard bullet and an access fixture (BD-0101, BD-0114). | I agree that this is a real gap. I adopted it with two qualifications. (a) It is stated as a cut-level order check, not a switching-move simulator, so KILL-YARD-MICRO still holds. (b) The FRA manual is cited from its verified landing page only (FRA/ORD-81/20.I, 1981); the reviewer's "consistent with trim-end operations" was not checked in the body, so it is background, not FACT. The fixture's cuts are renamed X and Y so they cannot be confused with track ends A and B. |
| R4-C | 7 Inspection coverage at the named component (D6) | Wholeheartedly | **D6 §18.5**: §213.237(f) is FACT (quoted from LII) with a joint-capability DESIGN. NOM-003 §4.3.6 turnout tasks are FACT, quoted from the SIDOF text. The Mexico DESIGN is replaced so that it adds turnout tasks and keeps the chapter-5 guard. A turnout fixture is added. **OPEN-MOW-3** and the **PO-MOW-1** tail are updated. | Both facts were verified. A Table 9 count or a coverage interval cannot discharge a component obligation. |
| R4-C | 8 Canadian activity-specific extensions | Wholeheartedly | **D5 §20.4**: the s.7.1 bullet becomes FACT (ss.7.1, 7.6, 7.7, with the shorter-of rule and cumulative counting), FACT (ss.7.8–7.10, with reporting within 3 business days after the emergency ends), DESIGN (no operating margin from a waiting extension) and a fixture. **GATE-CREW-4** now names its filing evidence. | Everything was verified on the TC rules page and application document, including the 17 h example. The example states 17 h including wait and deadhead time; "12 h operating" is implied, not stated, so I kept it in the fixture as a design. Exactly 4 h does not trigger the rule ("more than 4 hours"). |
| R4-C | 9 Qualify the runtime card (D6 §19.5) | Wholeheartedly | **D6 §19.5**: the card admission is bound to the surface digest, card digest, conversion and interpolation revisions, fallback pin and post-conversion domain, keeping the original immutability sentences. A new executable-representation DESIGN folds conversion, interpolation and rounding into the enclosure. A PO-MAT-6 fixture is added. **PO-MAT-6** row gains the runtime-card extension. | Quantization can open a hole or erase a threshold crossing that both the pack-swap and offline tests miss. |
| R4-C | 10 Release times in the max-plus recurrence | Wholeheartedly | **D5 §15.14**: a release-only control fixture; `release` now means "offsets from period origin"; new `NormalizedPeriodic`; `normalize -> NormalizedPeriodic`; `propagate(g, epoch, period, periods) -> Result<…>` with the step comment and "was" notes. | The 8/32/56 h case refutes the homogeneous recurrence. The Goverde DOI was verified as Transp. Res. B 41(2):179–201, **2007**; D5 already cites 2007, and the DOI's "2006" is not the year. |
| R4-C | 11 Quantity-only maintenance usage (D6) | Wholeheartedly | **D6 §18.7**: the Paymaster row is quantity-only, with pricing once in §22–23 and retirement keyed by vintage. A two-rate DESIGN paragraph is added after CF-06. | CF-06 (B8) binds "Section Gang states quantities, never money", so the r3 row contradicted a binding decision. This also settles fresh-eyes Flow C #10 on D6's side; D7 §23.4.1 is a hand-off. |
| R4-C | 12 Freeze the queue window before observing | Wholeheartedly | **D5 §15.15**: the steady-window paragraph now freezes the window and roster, retains every replication, limits the endpoint screen to the Little's-law diagnostic, and adds a TA-4 potency extension. The TA-4, PO-YARD-3 and PO-YARD-5 wording is aligned. **D5 §17.12 GB-YARD-2**: the equation and the λ = 54 bullet now describe a standalone screening diagnostic. | Endpoint screening conditioned the comparison on the queue outcome. |

## 2. Proposed changes to binding decisions

None. No item reverses MF-1…18, ID-1…57 or a CF. Item 11 restores agreement with CF-06. Item 4 places the producer in `frr-plan-solve`, consistent with ID-57. The `plan::deadline` signature change keeps PO-CREW-8's dependency separation.

## 3. Held blocks adopted (CO3-11, CO3-10)

I fully adopted each of these blocks into its owner row. I6 can replace each one with a pointer.

- **GATE-KERN-8**: adopted into D5 §15.22 (condition with receipt fields, pass, fail, and the 72-minute restriction).
- **GATE-KERN-9**: adopted into D5 §15.22 as a new owner row (condition, measurement, pass, fail).
- **KILL-KERN-CONT**: adopted into D5 §15.22 as a new owner row (condition, measurement, pass, fail, M4).
- **OPEN-KERN-9**: adopted into D5 §15.23 (decision rule, default, and the RC-608/RC-610 note). The stale §15.8 sentence is fixed.
- **OPEN-YARD-4**: adopted into D5 §17.14. The default is aligned to OPEN-SRC-1, archive primary.
- **OPEN-NET-9** (held under CO3-10): adopted into D5 §15.23 as a new owner row. Its default lives in §15.14 under "Resolution per use case".
- **GATE-MOW-1**: adopted into D6 §18.11 (FX-MOW-1…5, the GATE-REG-3 timing, the Rule Book clause), plus FX-MOW-6.
- **GATE-ASSET-4**: adopted into D6 §18.11 ("Fail: empirical slow-order rule").
- **GATE-MOW-3**: adopted into D6 §18.11 (pass and fail).
- **GATE-MAT-3**: adopted into D6 §19.11 ("Fail: ASSET gates cannot pass").
- **GATE-FSIM-RECONV**, standing row: adopted into D6 §19.11 (condition, measurement, pass, fail).
- **GATE-FSIM-RECONV — first evaluation**: adopted into the same D6 §19.11 row (M0 week-4 spike, expected FAIL, consequences).

Partly adopted: none.

## 4. Validation items

**VALIDATION_round3.**
- The only §15–§20 hit is the ID-40 manual check of GATE-CREW-1's "company-run pay reconciliation". It is allowed under ID-40(b) and unchanged.
- I re-checked every "reconcil*" in D5 and D6: PO-CREW-9, GATE-CREW-1, the D6 CF-06 paragraph, PO-MOW-4 and GATE-MOW-3 are all ledger bookkeeping under ID-40(b).
- No lost IDs. No unlabeled sections were added.

**R3 fresh-eyes items routed to I3:**
- **#1 (capital lifecycle).**
  - D6 §18.6 now defines `MaintenanceProgram`/`MaintenanceProgramRef`, `MowScheduleRef`, `MowCategory`, `MaintainerRef`, `CompletedWorkId`, `WorkAttemptId`, `WorkDisposition`, `RealizedIntervention`, `RenewalNeed` and `renewal_needs`, the §18 → §25 producer scoped by `AssetId`/`InstallationId`.
  - D6 §18.7's AFE row covers the producer and the return path.
  - D5 §15.4.5 `InterventionBody` gains `Construct` (a new-entity world change) and `PossessionProgram`; the §15.18 §24/§25 row is updated.
  - `PropertyAccount` and the capex/opex classification belong in D7, so they are handed to I4.
  - §18.7 now states quantities only, consistent with CF-06. I4 needs to bring §23.4.1 into line.
  - PO-ASSET-8/9 and GATE-MOW-2/3 ordering: D6 §18.4 states that M2 renewal values in §25 rest on default priors. This is the scoping option; I6 is told.
- **#4 (WP-16).**
  - D5 §15.13 gains the T2b oracle content: draft gear, brake pipe (the propagation speed is HYPOTHESIS with sensitivity), distributed power, the PO-MICRO-4 tolerance, and the outward-rounding model error.
  - GATE-MICRO-1…3 are timed "filed after WP-22". I6 moves BD-0266 and adds the beads. I2 owns the Shortline-1 cards.
- **#5 (WP-37).** D5 §15.14 gains the continental v0 specification:
  - region partition, regime mapping, 32 admissible worlds, battery parameters and alternatives, demand source, T1 refinement under T-KERN-11, border witness tier and crate, and the GATE-KERN-8 workload;
  - the `scn:continental-aggregate/v0` Rust schema.

  Bead edges go to I6. Marking PO-NET-6's M2 part goes to I2.
- **#7 (BD-0230).**
  - The v1 card scope (three families) is in D6 §18.4.
  - The program objects and the `PossessionProgram` variant are covered under #1.
  - `WindowValuation` has one owner, §22, stated in D6 §18.6 with the single duals-only refusal site.
  - TARGET tolerances are set in GATE-MOW-2 and PO-ASSET-9.
  - The Mexican MTB default is metric tonnes with a short-ton sensitivity case (§18.5, OPEN-MOW-3). The unit stays HYPOTHESIS because the text does not state it.
  - The predicate-authoring bead and the BD-0233 edge go to I6/I4. The sealed corridor world goes to I2.
- **#9.** The superseded §19.6 paragraph is replaced by a one-line "was" note. Its unique content (the freeze list, and different steel meaning a different material) is merged into the bullets above it, so nothing is lost.
- **#10 (BD-0178).**
  - D6 §19.6 step 3 gains evaluation points (five log-spaced ΔK, with an unresolved rule), a TARGET comparison tolerance (a factor of 2 plus the declared u, median within ±0.15 decades), and a closed-form Paris check (centre-crack plate, relative error 10⁻⁶).
  - The CT geometry function is labelled HYPOTHESIS, because ASTM E647's text was not read.
  - GATE-MAT-3 points to it.
  - The retitle, trace-request bead and calendar row go to I6; the SRC row goes to I2.

## 5. R3 carry-over

| Row | Status |
|---|---|
| CO3-5 | Already applied in R3 (the D5 §17 Canadian interswitching bullet). No change needed. |
| CO3-6 | Already applied in R3 (the D5 §20.2 Canadian row and the passenger bullet). No change needed. |
| CO3-8 | Already applied in R3 (the D6 §18.5 annual report). No change needed. |
| CO3-op-5 | **Applied.** In D6 §18.5, FX-MOW-6 now carries the omitted-segment variant, the complete on-time report variant and the discharge-by-field-verification mutant, plus the other D10a §39.5 cases. |
| CO3-11 (1) | **Applied.** All held blocks are adopted (§3 above). |
| CO3-11 (2) | **Applied.** GATE-KERN-9 and KILL-KERN-CONT rows are in D5 §15.22. D1 BET-9 is cited, and D1 needs no change. |
| CO3-11 (3) | **Applied.** FX-MOW-6 is in GATE-MOW-1 and D6 §18.5. |
| CO3-11 (4) | **Applied.** OPEN-NET-9 row and per-use-case default are in D5 §15.14 and §15.23. I did not coordinate the default with I2, because it changes nothing in D3; it is listed as a hand-off. |
| CO3-11 (5) | **Applied.** The deny-list hits are rewritten as "was" notes: the D5 §15.8 rows for RC-720 and RC-730, and drafter note 6. A re-grep of D5 and D6 finds no bare RC-706 or RC-521. |
| CO3-11 (6) | **Partly.** The new definitions cover the D6 types that §22, §23 and §25 cite, and D5's `DutyProposal`, `NoItinerary`, `ActionStatus*`, `TrackEnd`, `CutAccess`, `NormalizedPeriodic` and the continental schema. The full counts (D5 90/87, D6 41/67) were not re-run. |
| CO3-10 (1) | **Applied** as CO3-11 (4). |
| CO3-10 (9) | **Applied.** OPEN-YARD-4 is an alias of OPEN-SRC-1 and its default is archive primary. |

## 6. Hand-offs to other owners

Also appended to `R4_carryover.md` as CO4-I3-1…4.

**I6 (§§40, 44–45, App. E):**
- Bead acceptance wording, per row CO4-I3-3:
  - BD-0092/0093/0094 (BD-0094 points to §20.5 item 7), 0096/0097/0098, 0101, 0113, 0114, 0115, 0132, 0175, 0183, 0228, 0231, 0233, and WP-50.
- Move GATE-MICRO-1…3 and BD-0266 after WP-22. Add beads for the T2b oracle, TA-1, TA-1D, TA-5, T-KERN-1b and T-KERN-2.
- Continental v0 beads:
  - a T-KERN-11 bead in BD-0191's closure;
  - the edge BD-0191 ← BD-0142;
  - a WP-37 bead for the GATE-KERN-8 production workload.
- Retitle BD-0178 as a reproduction. Add a Schotsman coupon-trace request bead and a §43.14 calendar row.
- App. E.8: replace the homogeneous recurrence with the release-injected `propagate`.
- Reduce the §40 and §42 held blocks listed in §3 to pointers.
- Index the new type names.

**I4 (D7):**
- §23.4.1: make §18 events quantity-only and remove "already priced" (CF-06). `PropertyAccount` and the `UnitsOfProperty` classification belong in D7.
- §22: `WindowValuation` is the single owner, taking `MowScheduleRef`, and is the single duals-only refusal site.
- §25:
  - consume `renewal_needs`;
  - choose the EC-1/EC-6 renewal encoding;
  - define `CapitalProjectRef` for `InterventionBody::Construct`;
  - note that M2 renewal values rest on default priors.
- §22.9: `Delivered` and `Received` are workflow evidence, and car-hire boundaries point to `CustodyTransfer`.
- §26:
  - register the NOM-003 §4.3.6 turnout clauses;
  - add Canadian ss.7.6–7.10 rows;
  - supply the operating-leg rights evidence (§26 is a co-supplier in the D5 §16.6 Rights row).

**I5 (D8):**
- §27.6 and PO-GYM-12: count closure over the whole accepted set (queued, deferred and held), with `accepted = terminal + outstanding`.
- §30.4: monthly plans supply operating inputs to the per-car producer.

**I2 (D3, D4):**
- PO-NET-17's evidence feeds PO-PLAN-1's rights fixture. Mark PO-NET-6's M2 part.
- OPEN-NET-9 is now owned in D5 §15.23; the D3 sentence pointing to §15 stays correct.
- §14: Shortline-1's Davis, TE/DB and grade cards, and a sealed synthetic corridor world with a fallback route.
- Add an SRC row for Schotsman et al.
- OPEN-SRC-1 and OPEN-YARD-4 are now aligned.

**I1 (D1):** none required. BET-9 already states the falsifier that KILL-KERN-CONT now registers in D5.

## 7. Could not verify

- **FRA Classification Yard Technology Manual, Vol. I.**
  - Only the landing page was read (title, 1981, FRA/ORD-81/20.I).
  - The body was not downloaded (a 12.2 MB PDF), so the reviewer's "trim-end operations" phrasing is cited as background, not FACT.
- **ASTM E647 compact-tension ΔK polynomial** (D6 §19.6). It is labelled HYPOTHESIS; the standard is not public.
- **Brake-pipe propagation speed of about 250–280 m/s** (D5 §15.13). It is labelled HYPOTHESIS and given a sensitivity range; no source was read this round.
- **NOM-003 MTB unit.** It is still unstated in the text; it stays HYPOTHESIS, with a DESIGN default.
- The drafter-chosen TARGET numbers are design choices, not facts:
  - the continental battery and the 32 worlds;
  - the T2b defaults and the outward-rounding error;
  - the tolerances in GATE-MOW-2, PO-ASSET-9, PO-MICRO-4 and §19.6.

No site refused automated access this round. No header spoofing was used. The research subagent received the no-delete, no-download, no-spoofing and small-scratch rules. The web tool kept a 560 KB copy of the LRSF PDF in the session's tool-results folder. Nothing was deleted.

## 8. Structural versus polish

About 80% of the change is structural. That covers:
- new contracts and types: `DutyProposal`, the action status index, `CutAccess`, `NormalizedPeriodic`, `NoItinerary`, the §18 program and work identities, the `InterventionBody` variants and the continental v0 schema;
- new fixtures and potency cases;
- the adopted gate, kill and OPEN rows;
- the fresh-eyes specifications.

About 20% is polish:
- history compressed to "rN" or "was …" notes in the rows I touched;
- the deny-list rewrites;
- wording aligned across TA-4, PO-YARD-3 and PO-YARD-5;
- the §19.6 paragraph merge.

Most edits replaced text rather than adding to it, except for the specifications the fresh-eyes report asked for, which filled real gaps. I did not compress round history across untouched D5 rows, such as §15.4.5, the hump-dating note or the §17.5 event-granularity history. That is left for a later pass.
