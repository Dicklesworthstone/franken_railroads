# Round 6 integration log: integrator I2

- **Date:** 2026-11-28.
- **Assignment:** round 6, the defects-only steady-state check. I integrated the GPT-family reviews into §11–§14, §21 and
  Appendix J, applied the R5 carry-over rows addressed to I2, and fixed the VALIDATION_round5 residuals in my sections.
  During the task the coordinator added I1's row CO6-I1-6 (§4a). It is the only R6_carryover row addressed to I2.
- **Files edited.** I edited only these two, and only with the Edit tool:
  - `planning/drafts/D3_waybill_roadbed_fieldbook.md`: §11 Waybill, §12 Roadbed, §13 Fieldbook, Appendix J and the
    drafter notes (item 8);
  - `planning/drafts/D4_testtrack_yardcheck.md`: §14 Test Track, §21 Yard Check and the drafter notes.
  - I also wrote this log and appended rows CO6-I2-1…5 to the end of `R6_carryover.md`.
- **Reviews in scope:**
  - `R6_review_B.md`, items 1–8 (all eight target my files);
  - `R6_review_D.md`, item 5 (the other D items target D7);
  - `R6_review_F.md`, item 8, D3 part only (its D1 Appendix A row belongs to I1).
- **Binding context checked:** PLAN_SPINE, B8, MOR_FOLD_IN (MF-1…18), INTEGRATION_DECISIONS (ID-1…57), R5_integration_I2.
  No edit reverses a binding decision. ID-38's sentence "expected to fail until the alias work lands" is kept (review B
  item 7's diff had dropped it).
- **Sources used for verification (read-only, no downloads):**
  - B1 EV-009, T-008 and the S3 row; B4 T-011, KILL-B4-04 and OPEN-B4-11;
  - D2 §6.3 and §8.6 (`ValidWindow`, `TimeBound`, the date-only instrument rule and the generic `Bound<Q>`);
  - D8 §28.8 (the `hoeffding-fixed/1` reference test, the α_i schedule and the endpoint allocation in step 1);
  - D9 §35.2; D10b WP-15, WP-22, WP-29, WP-30 and WP-36 and beads BD-0029, -0041, -0066, -0078, -0079, -0082, -0083,
    -0111, -0160, -0189, -0237, -0238, -0243, -0245, -0246, -0291, -0296, -0306, -0308 and -0316; D10a register rows;
  - D5 §20.9; D7 §26.4;
  - the text already extracted in r2 from the BNSF 2025 R-1 publisher PDF (SRC-US-094), for Schedule 720's column heads.
- **Lint:** `i6_rules_r3.py` on D10b, with all eleven drafts D1…D10b listed under `--plan` and `--own` set to D3 and D4.
  - **RESULT: PASS** (last rerun after the late hand-offs in §4b). Counts: 321 beads, 697 bead edges (I6 was editing
    D10b concurrently; earlier runs showed 318/687 and 320/694), 263 PO definition rows, all 263 POs proved.
  - R15 type lint: D3 0/67 and D4 0/64 (undefined non-opaque / opaque).
  - The notes for my files are unchanged: the long-standing R10/R11 partial-proof notes for PO-NET-4, PO-NET-7 and
    PO-NET-13, each proved in two named parts by BD-0041 and BD-0078.

## 1. Review items in scope

| Review | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| B | 1 Break Test Track's dependency on the runtime it initializes | Wholeheartedly agree | **D4 §14.3** `TruthWorld` bundles: `KernelInitialState` is replaced by `OperatingSetup { resources, consists_and_schedule, epoch }`. `NetworkRealization` becomes `{ graph, inherited: Option<ProjectionReceipt>, infra }`. Traffic, shipper, asset and crew bundles become digests of WP-15-owned sealed tables. A DESIGN comment says that BD-0066 and BD-0082 seal the tables and BD-0111 decodes them, with a "was" note. `AuthorizedTruthProjection` gains `arm`, `committed_prefix` and `facts`. **D4 §14.4**: the render paragraph names who supplies the facts (the movement generator and BD-0083's hand-scored traces for inference; the trusted composition's projection of committed §15 and §17 events for integrated episodes). **D4 §14.5**: the Train Sheet row now says sealed input tables in, and authorized report facts out | Verified. WP-15 depends only on WP-03, WP-04 and WP-08. The old fields used `NetState` and `CrewState` (WP-22) and `InfraMember` (WP-30). BD-0111 (WP-22) consumes BD-0082 (WP-15), and WP-30 depends on WP-29, which depends on WP-15. The sketch therefore closed a type cycle through Test Track. Separately, `render` got only `{ world, scope }` and could not tell apart paired arms that share an initial state, which §14.4 requires. No other draft names the removed types (grep), so the change stays local |
| B | 2 Carry Gauge validity windows through Roadbed | Wholeheartedly agree | **D3 §12.5**: the local `Bound` over `CivilDate` is retired, with a "was" comment. `ValidSpan { window: ValidWindow, start_basis, end_basis }`; the ledger-lint bullet is rewritten per endpoint. **§12.6 A3**: the pseudo-code assigns `start`/`start_basis`. The C-B1-01 bullet says an instrument "supplies its own precision under D2 §6.3". The historical cut ends on the "later instrument-supported bound". "The same logic applies to `valid.to`" becomes an End-endpoint bullet: resolve independently, round-trip the 10:00 handoff in BD-0041, and pair an instrument start with an observation-bounded end. The lag study and A-NET-9 now say `start`. **§12.14**: PO-NET-7 (a) is per endpoint, and its verification adds the r6 fixtures | Verified against D2 §6.3 and §8.6. A date-only instrument resolves to `TimeBound::Between`, which the old lint rejected. `CivilDate` cannot hold the §12.7 10:00 handoff. One basis could not record an instrument start with an observed end. D3's `Bound` also collided by name with D2's generic `Bound<Q>`. No other draft reads `ValidSpan`'s fields |
| B | 3 Make Fieldbook's predictive promotion test spend the level it claims | Wholeheartedly agree | **D3 §13.11**: "Size and power" becomes n_g ≥ 10 groups, sized for both the hurdle and the paired test at the allocated level, with a joint power calculation. The r5 illustration and formula are kept as a "was" note, and the name n_g is kept because BD-0246 cites it. "Aggregation" adds the paired H₀: E[loss(b) − loss(J)] ≤ 0 per eligible baseline at the scope's α_i, with D8 §28.8's one-sided bounded test (`hoeffding-fixed/1`, margin zero) as the fixed-sample reference. The rule bullet requires passing every paired test as well as the 10% hurdle, plus the BD-0245/BD-0246 planted case. Synced: **§13.14** PO-INF-11 (fixture), the GATE-INF-H2H pass criterion, and the **D4 §21.9** KILL-YC-7 alias | Verified. The r5 formula used z = 1.2816, a 10% false-pass design, and its own example gives Φ(−1.33) ≈ 0.09 for a no-gain J, while α_1 = 0.025 under ID-49's α = 0.05. The receipt's stated spending therefore did not bound false promotion. The log ratio is also undefined for a zero-loss group. D8 §28.8 already supplies the test, the level argument and the endpoint allocation. ID-34 timing is unchanged |
| B | 4 Bind rights to the specific service endpoints in the instrument | Wholeheartedly agree | **D3 §12.5**: `Restriction::LocalServiceOnly { industries: BTreeSet<FacilityId> }`, the new variant `EndpointRelation { basis, origin, destination }` and `pub enum EndpointBasis { OperatingLeg, Shipment }`; the `Right.restrictions` comment is synced. **§12.7**: a new "Endpoint binding" bullet under the rights query, covering resolution from the instrument, the art. 36 witness contents, `Unresolved` vs out of scope, and the destination-only substitution in BD-0041 rerun by BD-0310. **§12.14**: PO-NET-17's verification names the new fixture | Verified. The old `LocalServiceOnly` had no payload despite its comment. D3 §12.7 already holds LRSF art. 36 as FACT (track, products, length, origin and destination; read 2026-11-27). D7 §26.4 already has the one-commodity, one-relation fixture that needs an endpoint relation. `PointRef` and `FacilityId` are defined in D3, and the type lint passes |
| B | 5 Hash the complete Waybill custody record | Wholeheartedly agree | **D3 §11.4 step 3**: `SnapshotId` is the sha256 of the canonical versioned manifest of every `Snapshot` field except `id`, including `retrieved_at`, `retrieval`, `published` and `lane`. Blobs keep their own hash. An exact retry reuses the committed manifest. PO-SRC-4's two-retrieval fixture is added, with a "was" note. **§11.11**: the PO-SRC-4 row gets the clause and the fixture | Verified. The old manifest list omitted `retrieved_at`, `published` and `lane`, and `Retrieval` carries no timestamp, so two retrievals of identical bytes could share one ID |
| B | 6 Fix the coverage denominator used for M1 exit and the segment-flow kill | Wholeheartedly agree | **D4 §14.6** TARGET: coverage is eligible primary targets with an issued covering interval, divided by all eligible primary targets in that regime's identifiable stratum. A refusal or missing interval contributes zero hits, and conditional coverage stays a reported diagnostic. **§14.9** GATE-GEN-COVERAGE and **§21.9** KILL-YC-2 cite this denominator | Verified. The text reported both denominators and bound the band to neither (153/170 = 90% vs 153/200 = 76.5%). I added "that regime's" because the existing text requires each regime to clear the band "on their own declared support" |
| B | 7 Specify which agreement statistic decides the party gate | Somewhat agree | **D3 §12.14** GATE-NET-PARTY: decided per state by ≥ 95% crossing-to-span mark agreement on frozen eligible Form 71/NARN pairs, with unresolved pairs counted as nonmatches. Diagnostics and the legal-party, role and held-out-merger checks are filed separately, and a pass grants no right. **§12.6 A4 step 5** names the held-out mergers as potency, not the estimand. **PO-NET-15**: "held-out-merger potency check" | Verified against B1 EV-009 (crossing `RailroadCode` vs snapped RROWNER1–3/TRKRGHTS1–3, 59.6% raw, 89.5% with a 9-row alias table) and T-008 (re-run in IA, NC, WA, IL; 20 held-out mergers as potency). **Why only somewhat:** the diff dropped ID-38's binding sentence, which I restored: "the gate is expected to fail until the alias work lands (ID-38)". I also wrote "with B1's 9-row alias table" instead of "after normalization" |
| B | 8 Distinguish OSM admission failure from the OSM kill | Wholeheartedly agree | **D3 §12.14** GATE-NET-OSM on-fail: withhold OSM micro admission and use the synthetic Open micro projection (§12.6 A8, §40.1). KILL-NET-3 is judged separately, and the 92%/90% example fails the gate without firing the kill. **KILL-NET-3** is scoped to the per-country audit ("within 20 m"), and its action now also retires the failed OSM candidate at that scope. A miss between the two thresholds leaves the ShareAlike candidate available for further audit, from the review's rationale | Verified: the gate thresholds (95%/95%) and the kill thresholds (90%/80%) differ, so BD-0238 had no disposition for a case between them |
| D | 5 Make the Mexican O-D closure kill decidable | Wholeheartedly agree | **D4 §21.6** Mexico paragraph: pin an aligned operator, period, movement population and units, with a > 70% coverage TARGET screen (B4 T-011). The routed pairs plus a checked omitted-tonne-km interval are compared with [0.8R, 1.2R]: disjoint is a kill, wholly inside is consistent, anything else is unresolved. M2 prepares coverage and provenance, and BD-0243 files the result at M4 with the three controls (75 + 25 evidenced, consistent; without evidence, unresolved; [125, 130], kill). There is a "was" note. **§21.9** KILL-YC-6 trigger is BD-0243 at M4; an unresolved test keeps Estimated-only scope without a kill. **§21.10** OPEN-YC-6 is synced to the M2 and M4 split | Verified. B4 T-011's ~70% is a potency screen, and B4's KILL-B4-04 compared partial routed tonne-km with the operator total. I checked the control arithmetic: 75 + 25 = 100 lies inside [80, 120]; [75, ∞) overlaps the band and extends beyond it; [125, 130] is disjoint. D10a's KILL-YC-6 row says M2 with no filer; the M4 BD-0243 placement follows §43.9 and BD-0243 (hand-off) |
| F | 8 Schedule 720 density classes vs switching track and speed averages (D3 part) | Wholeheartedly agree | **D3 App. J** speed row: Schedule 720 column (d) reports average running speed limit by track-category row at respondent-year support, on the §14.4 population. **§13.3** speed-profile row: "by density class" becomes column (d) per track-category row, with E and F reporting N/A | Verified on the BNSF 2025 R-1 text: column (d) is "Average running speed limit (use two decimal places)", with rows A–D at 59.19/47.76/35.09/30.70, E and F at N/A, and a total of 52.88. The D1 Appendix A row is I1's (see §6) |
| Own check | Stale bead pointers in §12.14 | — (defect found in pass) | PO-NET-4, -7, -12, -13, -14 and -15 said "no bead yet" for their M0 part. They now cite BD-0041, and BD-0078 for the M1 parts named in §45, each with a "was" note | D10b's BD-0041 and BD-0078 rows prove exactly these parts. A reader following D3 would look for beads that already exist |

**Counts:** 9 wholeheartedly agree, 1 somewhat agree (B7), 0 disagree. One own-check polish item.

## 2. Proposed changes to binding decisions

None. ID-38 (GATE-NET-PARTY 95% TARGET, expected to fail), ID-34 (H2H at M4), ID-49 (α = 0.05), ID-26 (mirror cost owned
by §14), ID-10 (Mexican duty rule as synthetic scenario data, in the unchanged `gen:shortline-mx/v1` card) and ID-40 all
hold.

## 3. Validation items (VALIDATION_round5.md)

| Item | Status |
|---|---|
| L9630 (D4 §21.4 YF1 "was R1 'Linear reconciliation'") | Complies with ID-40: a "was" note on a renamed fit level. No change |
| L10003–L10004 (D4 §21.12 Touchstone deviation) | Complies: it states that rail does *not* call public agreement "reconciliation". No change |
| Full ID-40 sweep of D3 and D4 | 22 lines. All are "was" notes, partner reconciliation (L5, GATE-YC-PARTNER, `PartnerReconciliation`, `Reconciliation { partner }`) or ledger bookkeeping (the Shortline-1 Treasury row, case b). None needs a change |
| IDs lost, MULTI-DEF, sections without labels | None in my sections |

## 4. R5 carry-over

| Row | Status | Evidence or reason |
|---|---|---|
| CO5-I1-1 | Already applied (r5) | D4 §21.3 `Qualification.gate: Option<GateBinding>` with `use_decision` (the §40.2 `GateUseDecision`); GATE-YC-PROSP-01 cites the confirmation-family receipt; D4 drafter note r5 |
| CO5-I1-2 | Already applied (r5) | (a) D3 §12.7 operating-leg witness applies D2 §6.3's half-open whole-leg rule, with mixed membership `Unresolved` and an empty set `Conflicted`. (b) The CTA straight-line reading stays HYPOTHESIS in D3, so there is nothing to report to I1. (c) The D3 §12.5 comment at `InterchangeKind` cites BD-0192 and says the D1 glossary follows D7 §22.3 |
| CO5-I5-4 | Already applied (r5) | D4 §14.4 mini: `crew.call/1` uses the first two complete eligible rosters in board turn order, frozen before BD-0273 |
| CO5-I4-9 | (a) already applied; (b), (c) not applicable | (a) PO-NET-17's Canadian extension runs "as rule-receipt fixtures on §26's M0 stubs" and quotes RIR s.7 zones 4A/4B. (b) `Jurisdiction` is read from D7 §26.3, and D3's "US \| CA \| MX" prose needs no change. (c) D2 §6.4 is unchanged, and the CTA reading stays HYPOTHESIS |
| CO5-I6-2 | Applied (a)–(c); (d) confirmed | (a) D3 §13.11 "Holdout partition" cites BD-0316 (WP-36) for Val-SIDING and BD-0306 (WP-56) for Val-H2H. (b) The D4 §14.4 Mexican family bead is now BD-0308 (WP-55). The corridor family's "A WP-15 task" also now names BD-0291. (c) New D4 §14.4 card `gen:two-district/v1`, a later version of `gen:shortline/v1` with two crew districts, a crew-change terminal, the §20.9 disruption locations and the planted monthly-cap roster; values are DESIGN/TARGET. A WP-15 task builds it upstream of BD-0296 (hand-off). (d) BD-0237 ← BD-0189 is needed: T-NET-4 scores its passing-siding receipt against "the GATE-INF-SIDING NAIP labels" as a public holdout never used in fitting (D3 §12.14 GATE-NET-IDENT), and those labels are read only after BD-0189 files GATE-INF-SIDING on BD-0316's frozen set. No text change |

## 4a. I1 hand-offs (R6_carryover.md, received from the coordinator during the task)

I checked R6_carryover.md for every row addressed to I2. CO6-I1-6 is the only one.

| Row | Status | What changed |
|---|---|---|
| CO6-I1-6 (a) | Applied | **D3 §11.4 step 6** PO-SRC-10 fixture gets a "Dated control": one correction admitted by the twin before the query cutoff is dated visible to desk A before it and to desk B after it. With no cursor, A's non-simulation cut sees the correction and B's sees the earlier version. A third query with neither a cursor nor a dated relation fails. The **§11.9 step 5** fixture list and the **§11.11 PO-SRC-10** M0 (BD-0029) verification name it. This was checked against D2 §6.3 (r6: `Dated` requires a non-simulation cut with no cursor, and a missing or mismatched basis establishes no actor eligibility) and D2 PO-EPI-2's dated-cut fixture. D2's extra negative cases (a cursor offered with `Dated`, a cursor for another principal or generation) stay in Gauge's PO-EPI-2 and BD-0070 (CO6-I1-4 (a)) and are not duplicated here |
| CO6-I1-6 (b) | Applied (optional) | **D3 §11.3** `VisibilityRelation.basis` comment: D2 §6.3's `InformationCut::Actor.delivery` is `Option<DeliveryCursor>`, present exactly for `Cursor` and absent for `Dated` in a non-simulation cut (D2 line 104 verified) |

## 4b. Late hand-offs (R6_carryover.md, after I5, I3 and I4 finished)

| Row | Status | What changed |
|---|---|---|
| CO6-I5-9 (a) | Applied | **D3 §11.3**: the refusal-basis comment now says `RefusalBasis` is declared in `frr-core::refusal` with §11's variants, and that §11 keeps their meaning and the source decisions (D8 §31.12 r6, which I verified). Its field types `LegalCiteRef`, `SnapshotId` and `PolicyRevision` (D9 §37.3) use the `frr-core` homes or digest references that D9 §35.1 registers under CO6-I5-1. **D3 §11.7** exclusions paragraph: the `RefusalBasis` pointer names the same declaration site. I cited I6's pending D9 §35.1 registration by row, not by line, because it has not landed in D9 yet |
| CO6-I5-9 (b) | Applied (optional) | **D4 §14.4** mini rule lists `car.itinerary/1` among the defaulted DP kinds (D8 §27.4 r6, which I verified). "Every other DP kind … is owned by its registered default" already covered it |
| CO6-I3-14 (a) | Noted (information) | D5 consumes CO6-I2-3 and reads `EndpointRelation`, `LocalServiceOnly` and `ValidWindow`. No change needed |
| CO6-I3-14 (b) | Applied (optional) | **D4 §14.4** Shortline-1 hand-checked balancing case: one sentence saying it is also D5 §15.13's M1 tonnage control (BD-0085: 11 m/s declared synthetic; two locomotives pass, one isolated fails), checked against D5's tonnage-producer bullet |
| CO6-I4-8 | No change (information) | D3 §12.7 states art. 36's required contents (track, products, length, origin, destination), and r6's endpoint binding carries them in the witness. It states no trackage-rights length-limit rule, so D7 §26.4's reversed ¶3 reading needs no D3 edit |

Lint rerun after these edits (all eleven drafts, `--own` D3 D4): see the header.

## 5. Hand-offs to other owners (rows CO6-I2-1…5 in R6_carryover.md)

### I6 (D10a §40, D10b §44–§45)

- **CO6-I2-1, beads:**
  - BD-0041 gets B2's endpoint fixtures and B4's destination substitution (rerun by BD-0310).
  - BD-0029 gets the PO-SRC-4 two-retrieval fixture.
  - BD-0066 and BD-0082 seal the WP-15 input tables, and BD-0111 decodes the mini's tables.
  - BD-0160 uses the eligible-target denominator (153/170/200 case).
  - BD-0079 files GATE-NET-PARTY on per-state mark agreement.
  - BD-0238 records KILL-NET-3 as fired or not fired (92%/90% case).
  - BD-0245 and BD-0246 run the paired tests and the planted case.
  - BD-0243's acceptance adds the three closure cases and the KILL-YC-6 disposition.
  - A new WP-15 task builds `gen:two-district/v1` upstream of BD-0296.
- **CO6-I2-2, register:**
  - D10a KILL-YC-6 moves to M4, filed by BD-0243, with the §40.3 index and the M2 mention updated.
  - D10a KILL-NET-3 is filed by BD-0238.
  - BD-0237 ← BD-0189 is confirmed (CO5-I6-2 (d)).

### I3 (D5)

- **CO6-I2-3:**
  - §15.5, §16.4 and §20.3 decode the WP-15 sealed input tables.
  - The trusted composition projects committed §15 and §17 events into each operator card's fact schema.
  - §20.9 and §20.12 can name `gen:two-district/v1`.

### I4 (D7)

- **CO6-I2-4:** §26.4's art. 36 and one-relation fixtures consume `Restriction::EndpointRelation` and
  `LocalServiceOnly { industries }`. Rights evidence validity is a Gauge `ValidWindow` with a basis per endpoint.

### I1 (D1, D2)

- **CO6-I2-5:**
  - D3 now consumes D2 §8.6's `ValidWindow` and `TimeBound` directly (for information).
  - Review F item 8's D1 Appendix A row stays I1's. D3 App. J now matches it (A–D are density categories, E is switching
    track, and column (d) is a per-category average).

## 6. Not verified

- **Schedule 720 page numbers.** The r2 text extraction of the BNSF R-1 places page footers 73 and 74 around the
  Schedule 720 instructions and table. SRC-US-094 and BD-0290 cite "720 p. 75". A text extraction cannot settle the
  printed page, so I left both unchanged.
- **LRSF art. 36.** Not re-read this round. B4 relies on D3 §12.7's existing FACT (read 2026-11-27).
- **The > 70% O-D coverage screen** is B4's "about 70%" potency guess (OPEN-B4-11). It is adopted as a TARGET screen, not
  a FACT.
- **The `gen:two-district/v1` sizes** (about 160 km per district, about 6 trains a day each way) are drafter-chosen
  DESIGN/TARGET values with no external source.
- **No web requests were made this round**, so there were no refusals to record.

## 7. Structural vs polish, and the steady-state verdict

- **Line churn**, from difflib against PLAN_round5 §11–§14, §21 and App. J, counting nonblank lines and excluding drafter
  notes. 3,508 lines became 3,565: 120 added and 63 replaced or removed. Words grew 2.3% (89.8k → 91.9k); round 5 grew
  11.5%.
- **Estimate:** about 65% structural and 35% polish or sync.
  - **Structural:** fixes that change what an implementer builds or what a gate decides. These are B1–B8, D5 and
    CO5-I6-2 (c). Only B1 is architectural: it removed a WP-15 → WP-22/WP-30 type cycle by moving the boundary to sealed
    tables, which §14 already intended ("§14 owns only these wrappers"). The rest are local contract-precision defects:
    an unbound denominator, a hurdle with no level argument, a gate with no deciding statistic, a type too weak for its
    fixture, a hash missing fields, and kill thresholds out of step with the gate.
  - **Polish or sync:** F8, the stale bead pointers, "was" notes, bead names (CO5-I6-2 (a), (b)), and the PO-INF-11,
    GATE-INF-H2H, KILL-YC-7, OPEN-YC-6 and §14.5 syncs.
- **Verdict: converging; at steady state for architecture and binding decisions, not yet defect-free.**
  - **Held:** the architecture, IDs, gate set and binding decisions. No new PO, GATE, KILL or OPEN IDs. The new names are
    `EndpointBasis`, `OperatingSetup` and one world card.
  - **Defects still found:** round 6 found ten real defects in these sections, seven of them high impact. Each is local
    and now has a concrete known answer (10:00 round trip, 153/170/200, 92%/90%, 75 + 25, a planted hurdle pass).
  - **§11:** steady (one hash-scope defect).
  - **§12:** steady after this round's representational fixes (B2, B4, B7, B8).
  - **§13:** steady in design. M4 still depends on I6 landing the BD-0245/BD-0246 fixtures.
  - **§14:** steady once I6 lands the sealed-table beads and the two-district bead.
  - **§21:** steady once the D10a timing for KILL-YC-6 is moved to M4.
  - **App. J:** steady.
  - **Next pass:** another defects-only pass would most likely find more gate-row precision issues of the same kind, not
    structural ones.

## Round 6b (fresh-eyes sweep)

Source: R6_validation_fresh_eyes.md §5, under the R6b contract. Every edit is marked "r6b (R6 fresh-eyes #n)", and each
replaces the defective text in place, keeping a "was …" note. Coordinator hand-offs are folded in: CO6-I3-19, CO6-I4-10,
CO6-I4-14 and CO6-I5-12 (a). No new PO, GATE, KILL or OPEN IDs. The new IDs are SRC-US-095, -096 and -097, which were
never used before. Lint (`--own D3 D4`): PASS, with 326 beads and 717 edges; R15 is D3 0/66 and D4 0/65.

| Defect | Where | Change, or reason declined |
|---|---|---|
| 1 (GATE-ECON-3 has no FAF producer) | D3 §11.4 step 4 | The "Parsers cover …" list is replaced by the coverage table. In it, FAF5 (SRC-US-066) and PUWS (SRC-US-061/-052) → BD-0032 → BD-0142's `FafShareFit` and T-ECON-6 → GATE-ECON-3 (BD-0146) at M1. The reprojection, ATTRAPI-schema and OSM-SA-lane sentences are kept. The T-NET-2 state-layer formats are kept as one sentence. |
| 2 (WP-36 interpreters have no bead; EIS anchors unextracted) | D4 §21.4 M1 scope; D4 §21.9 GATE-YC-HOLD-02; D3 App. J SRC-US-071; D3 §11.4 table | "NEI, Form 54, EIS and WSDOT, PUWS, StatCan and ATTRAPI … are WP-36's" now names BD-0324 for NEI, Form 54, EIS (counts and lineage classes), WSDOT, StatCan and the ATTRAPI monthly series (SRC-MX-003). PUWS's parser is BD-0032's at M1, and BD-0324 adds every M2 holdout observation model. SRC-US-071 replaces "Search mechanics [U]": BD-0027 commits the roster with docket and document identity, and BD-0324 retrieves each committed document by that identity. Search is off the scoring path, and an unretrievable anchor stays unresolved. The search page `stb.gov/proceedings-actions/search-stb-records/` was read 2026-11-28 ([V-S]). The under-30 mapping is in the defect 6 row. |
| 3 (interpreters and reference sets with no bead; WP-40 rows and endpoints) | D3 §11.4 table; App. J SRC-US-053, SRC-CA-015, new SRC-US-095…097 | The table gives one building bead per source: BD-0032, BD-0290, BD-0324, BD-0325 (OSM-SA LIC-9 split, NRWN marker posts), BD-0204 (TOFC/COFC SRC-US-005, ERDC SRC-US-006), BD-0285 (721–722 and 750; MOW and capex schedules only under OPEN-FA-6's numbers) and BD-0203 (WP-40 sets → GATE-ECON-5, PO-REG-4, PO-REG-5 at M2). **Verified 2026-11-28 with a plain client:** the AgTransport catalog API (`3az4-jkr6`, `tysf-5rxd`, `rzdk-2e87`, `xcrm-nbbx`, `awgh-czsk`, data updated 2026-11-05); the GTR page (200); and CTA Act s.151 (current to 2026-11-12), which gives A, B and D as statutory per carrier and C, E and F as Agency determinations (CO6-I4-10 (b)). The R. J. Corman RJC 100.2 check sheet (effective 2026-01-01) and the 2026 LS price table were read as PDF text, with sha256 recorded. So were the Patriot index (32 links) and the BAP catalog (issued 2026-05-05, effective 2026-06-01). On the OmniTRAX customer-support page, tariffs are per property; `/tariffs/` returns 404, so that row is [V-S]. **Not verified:** both CTA hosts timed out, so the CTA determination URLs are [U]. The Prairie extended-zone instrument is labelled HYPOTHESIS (R-2023-178, named by a web search). |
| 4 (`InfraSpecRef` has no producer) | D3 §12.5, §12.5 rules, §12.10 | Adds `InfraSpec`, `InfraSpecRef`, `ProposalKey`, `ProposedEnd`, `ProposedSpan`, `UnitKind`, `ProposedUnit`, `ProposedRight`, `OverlaidProjection` and `trait Overlay`. The overlay is dated and pinned to its base receipt. It is never written to the ledger, and its bytes are deterministic. Adds a §12.10 Out row to D5 §16.6, §15.11 `Construct`, §15.18 and D7 §25.5 step 3 (CO6-I3-19 applied). `UnitKind` is local, not D6's `AssetKind`, which avoids a `frr-net` → Section Gang edge. |
| 5 (GATE-NET-LRS undecidable; IDFREEZE undated; OSM label frame) | D3 §12.5, §12.6 A6, §12.9, §12.14 | Adds `LrsId`, `MpUnit`, `Lrs`, `LrsRouteRef`, `LrsCalibration`, `MpEquation` and `LrsFitReport`, which reuse D9's `LinearReferenceValue`. A6 gains a fitting rule and an inlined T-NET-7: a seeded 20% held-out milepost set frozen in the manifest; the monotone share over arcs with ≥ 3 fitted points, B1's Iowa unit; residual p90 over held-out posts, with an unplaced post counted as a fail; and equation recall on planted 0.3–2 mi jumps, not track charts. Each country is scored separately, and a scope with < 30 arcs records `NotRun`. Under IDFREEZE, if no NARN release arrives by M3 − 8 weeks, the gate is judged on the single-release replay, labelled `SingleReleaseReplay` (§12.9 and the gate row). GATE-NET-OSM's switch precision is US-only at M3, on a NAIP-adjudicated frame of 200 switches; CA and MX record `NotRun`. The `usage=main` reference is now "an Open meso link", following B1 S7. BD-0222's threshold and BD-0223's fallback were already in D10b (I6). |
| 6 (GATE-YC-HOLD-02 has two subjects) | D4 §21.9 GATE-YC-HOLD-02 | Subject: `frr-flow` trains/day against EIS counts. BD-0186 is internal and takes aggregate answers only, so it cannot retire the slice, matching I6's BD-0186. Single point reading: MALE over eligible targets with a primary prediction, and coverage over *all* eligible targets, with refusals and missing intervals counted as misses. Targets span ≥ k corridor groups (k registered in BD-0027's manifest; DESIGN default 3). **FACT (arithmetic, recomputed):** at n = 30 no Wilson 95% interval lies inside 70–90%; 24/30 gives [0.627, 0.905]. Under 30 eligible targets or under k groups, the gate records `NotRun` with cause underpowered: no receipt, and KILL-YC-1 is not judged. |
| 9 (no FX source; D4 part) | D4 §14.3 card-set comment and new `FxPathCard`/`FxPathSeries`; §14.4 `gen:shortline-mx/v1` Books | Every world card carries a dated synthetic path per currency pair its books need (USD–CAD, USD–MXN). Each rate is a D9 `FxRate` with `FxRateKind::DailyReference`, one per world day, under a registered `ConversionLawId`. Real series (SRC-CA-023, SRC-MX-012) are used only on real data, for remeasurement. A missing day is refused (D7 §23.6; CO6-I4-14 applied). The D9 names were checked against D9 §32.3. |
| 10 (EC-2 demotion has no inputs; D4 part) | D4 §14.5 Interfaces | New row, "Interlocking sandbox connector (§29.8–§29.9)", for a Test Track world behind D8's partner-identical `Connector`. Per released effect it delivers quote acceptance or decline with realized margin, reviewer-script overrides and reversals, and linked complaints. Each carries its evidence digest and delivery cursor, for `monitor.observe`, plus a heartbeat for `mon.feed/1`. BD-0326's manifest can plant a trip or withhold a feed, and a withheld feed stops; it is never faked. CO6-I5-12 (a) applied. (b), the optional leak-overlay card, is declined: D8 §28.9 already specifies the overlay and BD-0205 compiles it, so a §14 card would be polish, not a defect fix. |
| 3, rule-33 follow-up (CO6-I6-6) | D3 §11.4 coverage table | (a) New M1 row: URCS 2024 Phase III (SRC-US-033) → .xlsm worktable and XML unit-cost interpreter → BD-0141 → GATE-ECON-4 (BD-0146) → M1. The WP-40 row now shows BD-0203 reusing BD-0141's interpreter at M2. (b) The OSM-SA row's first consuming gate is now GATE-INF-SIDING's ShareAlike detection receipt (BD-0189) at M2, followed by GATE-NET-OSM and GATE-NET-IDENT (was M3; BD-0325 is now WP-08, P0). (c), the optional NAIP row, was not taken because it was not requested. `r6brun.sh`: all seven checkers PASS, including `i6_rules_r6b.py` R35 (rule 33: 16 rows, 51 App. J sources covered). The self-tests' planted violations fail as designed. |

Hand-offs: CO6-I2-6…8 in R6_carryover.md.
