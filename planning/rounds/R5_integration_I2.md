# Round 5 integration log: integrator I2

- **Date:** 2026-11-28.
- **Assignment:** round-5 integration of the GPT-family reviews into §11–§14, §21 and Appendix J, plus three coordinator
  messages received during the task: R4 fresh-eyes items #2, #6, #8, #9 and #10; I1 hand-offs (CO5-I1-1, CO5-I1-2); I5
  hand-off (CO5-I5-4).
- **Files edited.** I edited only these two, and only with the Edit tool:
  - `planning/drafts/D3_waybill_roadbed_fieldbook.md`: Part III index, §11 Waybill, §12 Roadbed, §13 Fieldbook, Appendix J
    and the drafter notes (item 7);
  - `planning/drafts/D4_testtrack_yardcheck.md`: §14 Test Track, §21 Yard Check and the drafter notes.
  - I also wrote this log and appended rows CO5-I2-1…6 to the end of `R5_carryover.md`.
- **Reviews in scope:**
  - `R5_review_B.md`, items 1–10;
  - `R5_review_D.md`, items 3 and 12;
  - `R5_review_F.md`, item 9 (the D3 part: SRC-US-054 and the J.7 density row).
- **Binding context read:** PLAN_SPINE, B8, MOR_FOLD_IN (MF-1…18) and INTEGRATION_DECISIONS (ID-1…57). This log is
  consistent with `R4_integration_I2.md`.
- **Conventions kept:**
  - the labels, anchors, heading format and ID scheme are unchanged;
  - superseded text stays inline as a one-line "was …" note, and the body uses "r5" markers;
  - where a reviewer's patch replaced a paragraph, I replaced it in place rather than appending;
  - no section was deleted, no retired ID was reused, and no file was deleted.
- **New IDs:** SRC-US-094 (BNSF 2025 R-1 publisher PDF) and OPEN-INF-9 (CA/MX head-to-head references; D10a:1044
  already carries its index row). No new PO, GATE or KILL IDs. New world name: `gen:shortline-mx/v1`. New types are
  listed under the type lint below.

## 1. Review items in scope

| Review | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| B | 1 Filing parity only after matching reporting populations | **Wholeheartedly agree** | D3 §11.4: `Unit` drift row (a same-population invariant; 720 vs 755 is a cross-schedule diagnostic, and a mismatch is a scope discrepancy); unit-tolerance bullet; E-SRC step 1 (BNSF 720 A–D and 755 line 104 known answers). D4 §14.4: R-1 720/755 row (maintained-track vs operating populations; PO-GEN-3's trackage-rights and unit-swap cases; FACT known answer). D4 §21.4 L1 Record parity; §21.9 GATE-YC-PARITY-01 (per-cell dispositions, witnessed common scope, admission per Record scope, through BD-0290). | I re-checked the arithmetic against the publisher PDF (printed pp. 73 and 80): Σ A–D = 1,119,874.46 M GTM against 1,119,892.875 M on line 104 (−0.00164%), and the displayed total row gives 1,465,062.78 M (+30.82%). The old text treated one unlike-population residual as an identity that decided every extensive quantity. |
| B | 2 Explicit M0 NARN bootstrap contract | **Wholeheartedly agree** | D3 §11.4 step 6: release-set bullet (BD-0032 manifest; `Coherent` vs structural), FACT on the pjson metadata and ROSA P 53568, the new "M0 exact pin" bullet (`StructuralOnly` ceiling) and the PO-SRC-11 bootstrap control. §12.6 A1 step 1 (exact admissions from the manifest, the coherence verdict copied into the receipt). §12.5 `ProjectionReceipt.coherence`. §12.14 GATE-NET-CARRIER (per-country manifest and coherence; a US failure blocks; a CA or MX failure gives the US-only fallback with a §43.5 disposition; ID-35). App. J SRC-NA-003. | M0 previously had no rule for which NARN bytes count, so GATE-NET-CARRIER could pass on an incoherent lines/nodes pair. I read the pjson metadata and the ROSA P catalogue page; the ZIP contents were not downloaded (size and archive rule). |
| B | 3 EP 724 source admission independent of continuity | **Wholeheartedly agree** | D3 §11.5 crosswalk bullet (per mirror against the legacy primary; frozen overlap, four-week default; `Pass`/`Divergent`/`InsufficientOverlap`/`NoLegacySeries`) and the new "Independent admission" bullet; §11.12 GATE-SRC-EP724-XWALK; §11.13 OPEN-SRC-1 default. D4 §21.4 EP 724 step 3 (per-mirror sync) and §21.10 OPEN-YC-5 (one decision with OPEN-SRC-1). | Tying portal canonicity to the crosswalk would block prospective scoring of a genuinely new series after 2026-12-31. The cutoff wording ("through … inclusive") also removes the old "before 2026-12-31" off-by-one. |
| B | 4 Mexico overlap census: identity separately from proximity | **Wholeheartedly agree** | D3 §12.6 A7 (identity split: A2 reciprocal assignment; BD-0077 parallel-line potency; sample of border candidates, up to 100 ambiguous or unmatched, and up to 30 accepted nonborder components). §12.14 GATE-NET-BORDER (accepted and disputed denominators, potency result, unique correspondence listed, DR-1). | A proximity-only match passes on parallel lines; the potency case makes that fail. |
| B | 5 Preserve the Form 71 movement population | **Wholeheartedly agree** | D3 §11.4 step 4: Form 71 HYPOTHESIS → FACT, the movement-population bullet and the 8 + 4 + 3 + 1 = 16 fixture (10 freight through with the witness; 12 mixed without). §13.4 `tracksignaled` row → FACT. §13.9 B step 1 (projected movement-population mean). D4 §14.4 Form 71 renderer row. | The FRA Guide (DOT/FRA/RRS-23, July 2016, rev. 2016-07-19) was read from the UNT web archive because FRA returned 403; Part II items 5–6 confirm the split. The `2025-01` in FRA's URL is a path component, not an edition. |
| B | 6 Normalized siding grammar; coupled members at delivery | **Wholeheartedly agree** | D3 §13.8: `InfraMember { Baseline, Coupled }`, `InfraEnsemble.members`, `SamplingReceipt.pair_digests`, `DeltaPair`, the members rule (PO-INF-10 pair binding). §13.9: "Normalized finite grammar (M2 reference)" with F(0) = 1, F(i) = F(i−1) + w_i·F(p(i)); J renamed "Siding activity and marks" (was "hard-core inhomogeneous Poisson"); known answers (partition sum 6; 0.60 vs 0.75; Coupled shuffle). | An unnormalized hard-core weight is not a probability, and delivering infrastructure without its paired traffic draw breaks the joint target round 4 established. |
| B | 7 Feasible meeting locations in the capacity likelihood | **Wholeheartedly agree** | D3 §13.8 `CapacityInputs.meet_points: Vec<MeetPoint>`; §13.9 HC-4 "Feasible meet locations" with the 20 mi / 10 mi known answer; §13.10 Train Sheet row (candidate meet paths, `InfraMember`, meet feasibility check). | Counting sidings without their usable length and path admits meets no train can make. The NuRail spacing figure is cited from the review, not re-read (§9). |
| B | 8 Bind hazard exposure bounds to the scored comparison | **Wholeheartedly agree** | D4 §14.3: `exposure_bound` removed from `HazardSourceCard` (comment and "was" note); new `ComparisonRangeReceipt`. §14.4: "Compiled card and comparison range" replaces "Compiled card and admission range"; the `gen:shortline-mini/v1` bullet derives zero hazmat exposure from the mini world card. | The mini and its parent share a card digest, so a bound stored on the card could be reused across horizons. The receipt makes a horizon mismatch testable (T-GYM-9, I5). |
| B | 9 Canadian radial-distance evidence; siding extent | **Somewhat agree** | D3 §12.7: new "Canadian measurement evidence" paragraph (HYPOTHESIS kept; both failed fetches recorded) and the "PO-NET-17 zone-extent control" (39–43 track-km siding → zone 4A; wholly-43 case stays 4B). §12.14 PO-NET-17. | I adopted the fixture. I could not promote the reading: `otc-cta.gc.ca` timed out and failed TLS again, and I1 also failed, so CO5-I1-2 (b) keeps it HYPOTHESIS. A promotion must move D2 §6.4 and D7 §26.4 with it. |
| B | 10 Both Trip Plan crates in the Part III index | **Wholeheartedly agree** | D3 Part III index (line 30): "`frr-plan` (schema and checker), `frr-plan-solve` (engines, ID-57)". | Follows ID-57. |
| D | 3 Bind identification proofs to the full model and a checked likelihood threshold | **Wholeheartedly agree** | D4 §21.3: `InfeasibilityCertificate.problem` (was `slices`); Farkas multipliers on an indexed canonical inequality (was `RecordCellRef`); `BranchAndBound` comment; `LikelihoodTolerance` comment. §21.4: Certificates paragraph replaced (canonical problem; side and branch rows; domain completeness; child coverage; the two new BD-0157 potency cases); new "Profile threshold direction" paragraph (outer set ℓ ≥ L − ε_L, membership ℓ ≥ U − ε_L, the −1 vs 0 incumbent); step 3 cross-form resolution test (largest upper − smallest lower; two exact point forms refuse). | A record cell cannot distinguish the two sides of a rounding interval, and leaf-valid trees can omit a branch. I kept the r4 fsci-opt/BD-0153 boundary sentence and the r2 "was" note. |
| D | 12 Gauge's single fixed or sequential prospective decision | **Wholeheartedly agree** | D4 §21.4 "Dependence-adjusted precision": consumes §10.5's scoped admission receipt; GATE-EPI-6 for a sequential design only; a fixed design uses its preregistered evaluation point; separate reporting for paired CRPS differences and coverage hits; same-release yards grouped. | The old wording could make BD-0190 reject a valid fixed design. The paragraph now matches the r4 gate row. |
| F | 9 EP 787 and traffic-density support (D3 part) | **Wholeheartedly agree** | D3 App. J SRC-US-054 (§17.8 OETA semantics); J.7 "Segment traffic density" row (support stated per source); §11.5 EP 787 FACT aligned with §17.8 (one-sided 24 h; eligible domestic manifest shipments that moved). | A symmetric window or a completed-only cohort was previously admissible. Crossing counts, county proxies and operator marginals are different supports. |

**Counts.** Of 13 items, I agree wholeheartedly with 12 (B-1…B-8, B-10, D-3, D-12, F-9) and somewhat with 1 (B-9). I
disagree with none.

## 2. Proposed changes to binding decisions

None. No MF or ID ruling is reversed. Checks made without a reviewer request:

- **ID-40.** Every "reconcil*" occurrence in D3 and D4 is either a "was" note, partner reconciliation (Private lane, M-P)
  or ledger bookkeeping (D4:501, case b). The VALIDATION_round4 manual-check lines in §21 (YF1, the Touchstone
  paragraph) comply.
- **ID-10.** The new Mexican family supplies its crew-duty rule as labelled synthetic scenario data and is refused with
  RC-406 without one (the first draft said "admitted as FACT", which ID-10's default contradicts; corrected before
  closing).
- **ID-57.** Part III index (B-10).
- **ID-35.** GATE-NET-CARRIER's US-only fallback is a recorded disposition, not a silent pass.

## 3. Validation items (R4_validation_fresh_eyes.md and VALIDATION_round4.md)

| Item | What changed |
|---|---|
| FE #6 BD-0040 rights parity (1.1 #1–#12) | D3 §12.7 new "NARN → R-1 mapping (DESIGN; BD-0040)": class cells; road and track cells (parallel arcs counted once only with one-road evidence; links never merged); respondent unit (SOO/KCSR as App. J records it; CPKC/CN split only by evidence, otherwise the respondent-attribution residual, never a `MarkAlias`); state assignment (STATEAB/STFIPS, NARN state BNDRY nodes); denominator (Schedule 700 line 11 column (c); 702 class 1 + 1J per state; class 5 and columns (d)–(h) with no M0 threshold); filing-year pairing (the earliest release after 31 December, with a vintage-gap residual). #4: §12.6 A4 names the FRA owner-code list as SRC-US-028's code fields (equality with NARN marks HYPOTHESIS). #8: new SRC-US-094 and "Pin the publisher copy". #9: PO-NET-17 is proved at M0 by rule-receipt fixtures on §26 M0 stubs and rerun at M1. #10: `Restriction` defined in §12.5. #12: SRC-NA-003 ROSA P note. #6, #7, #11: bead and index changes handed to I6 (§7). |
| FE #8 WP-56 truth and fit (1.5 #1–#12) | D3 §13.11: reference record per estimand; NAIP labelling protocol (USGS TNM NAIP ImageServer, FACT from its service metadata; the APFO server reset the connection); holdout partition (Val-SIDING 50 at M2, Val-H2H at M4, group-disjoint; Val-SIDING may retire to Calibrate); size and power (n_g ≥ max(10, ⌈(1.2816·σ̂_d/ln(1/0.9))²⌉), σ 0.25 → 10, false pass Φ(−1.33) ≈ 0.09, power Φ(1.49) ≈ 0.93, 3 segments per group, 120 segments); all six §21 regimes; real-regime fit; B-PRIOR defined; IS_α with α = 0.2 and the [0.72, 0.88] eligibility band; issuance ≥ 90% with B-PRIOR loss for missing outputs; the three canned decisions defined; no aggregation across estimands, intersection-union (Berger 1982), shuffled-label permutation. §13.14 GATE-INF-SIDING uses Val-SIDING; KILL-INF-3 per estimand. §13.15 new OPEN-INF-9 (#5). App. J SRC-US-020 rewritten ([V]). Beads for #1, #7 and #12 handed to I6. |
| FE #9 WP-61 (the §14 part, 1.6 #3) | D4 §14.4 new "Mexican world family (`gen:shortline-mx/v1`)": admitted NOM-003 and LRSF *paso*/*arrastre* regime rows; the crew-duty rule as synthetic scenario data under ID-10 (RC-406 otherwise); a *paso* and an *arrastre* movement; Mexican books under GATE-FA-3's scope with OPEN-FA-7's functional-currency default; ATTRAPI analogues and no US-only renderer; its own hazard card and seal. Bead to I6. A Canadian family is not requested by any fix item (GATE-FA-2 already certifies CAD at M2) and stays "a later family version". |
| FE #2 / Flow D #14 interchange and border (with I3) | D3 §12.5: `Interchange.id: InterchangeId` (D7 §22.3), `crossing: Option<BorderCrossingId>`; `InterchangeKind::BorderCrossing` removed with a note (a through-carrier crossing with no custody transfer is not an interchange; BD-0192); new `BorderCrossing` struct and `FacilityKind::BorderCrossing`; `HandoffStatus` points to §16.9's handoff machine. |
| FE #10 / fix 10 `Restriction` collision | D3 §12.5 defines `Restriction` and notes that §15's kernel type is `UnitRestriction` (I3's r5 rename). |
| FE §1.7 #4 / §11 steady note | SRC-US-020 now has a verified endpoint; SRC-US-094 registers the 720/755 known-answer PDF. |
| VALIDATION_round4 | No lost IDs; no multi-definition candidates; the ID-40 manual lines in §21 comply (§2). |

## 4. R4 carry-over

| Row | What changed |
|---|---|
| CO4-I6-1 (GATE-NET-IDENT runner) | D3 §12.14: GATE-NET-IDENT is "run by BD-0237 through the §21.4 `ident` study runner, filed by BD-0238". T-NET-4 (B1 T-004, siding identifiability) and T-NET-5 (B1 T-005, signal-layout census) are inlined from B1 lines 430–452. The B-file source is B1, which corrects the App. B.5 note (I6). |
| CO4-I6-2 (old IDs) | D3: AN-002 → "OPEN-NET-13 (was B1 AN-002)" in §12.6 A5 and §12.14 PO-NET-8; A-006 → "A-INF-7, was B1 A-006" (§12.8/§12.12). D4:479: "D5 §15.13; B2 AN-005" (B2:612 is the Davis-B AN-005; B4's AN-005 is a different item). R23: 0 hits in D3 and D4. |
| CO4-I6-3 (type lint) | **R15, undefined non-opaque / opaque: D3 104/67 → 0/67; D4 52/61 → 0/64.** r3 and r4 rule scripts: RESULT PASS; R23 0 hits in D3 and D4. D3 adds a "supporting types" block to §11.3 and definitions in §12.5, §13.6 and §13.8; `HDatum` (undefined in D9) is replaced by the `HorizontalFrame` that each D9 `GeoPoint` carries. D4 renames six to their owner types (`DeterminismClass` → `Determinism`, `ClaimAbout` → `About`, `ValidTimeRange` → `ValidWindow`, `ForecastCommitment` → `ForecastRegistration`, `ReportAccess` → `AccessClass`, `ValueBounds` → `QuantityBounds`), replaces `lambda0: Rate` (a D8 spending-limit variant only) with `FixedPointRate`, and defines the TruthWorld bundles, hazard, renderer, support and report types in place. The three new opaque names in D4 are D3's `PartyId`, D2's `PopulationRef` and D7's `FirmId`, each owned by the cited section. |
| CO4-I6-6 (c) `LicenceLane`/`Taint` | D3 §11.3 pointer: D9 §35.1 places both in `frr-core::lane` as wire types; §11.3 owns their semantics. |
| CO4-I6-6 (d) 3DEP producer | D3 §12.7 coverage-by-country Grade row: the producer is §13's Grade attribute through the `frr-ingest` 3DEP interpreter (SRC-US-019, BD-0032); its content digest is the `ProfileDigest` that Timetable consumes (D5 §15.13). A bead is handed to I6. |
| PARITY-01 (BD-0290 consistency) | D4 §21.4 M1 scope names BD-0290's WP-07 interpreters (← BD-0032; BD-0153 ← BD-0290), with a "was" note; §21.4 L1 and §21.9 GATE-YC-PARITY-01 run through BD-0290 ("M1 (BD-0160, consuming BD-0290)"). |

## 5. I1 hand-offs (CO5-I1-1, CO5-I1-2)

| Row | Applied |
|---|---|
| CO5-I1-1 (a) | D4 §21.3: `Qualification.gate: Option<GateBinding>`; the new `GateBinding { receipt, use_decision }` carries the committed §40.2 `GateUseDecision` digest that D2 §8.3's `verify_gate_use` checks, with a "was" note. |
| CO5-I1-1 (b) | D4 §21.9 GATE-YC-PROSP-01: a fixed or sequential promotion cites its allocated confirmation-family decision receipt (D2 §10.4, PO-EPI-15), so a renamed retry draws from the same allocation. The §21.4 precision paragraph says the same. |
| CO5-I1-2 (a) | D3 §12.7 operating-legs bullet: D2 §6.3's half-open validity membership (whole-leg coverage; mixed membership `Unresolved`; empty compatible set `Conflicted`; an `Open` end gives no perpetual authority), with the 10:00 boundary examples in the fixture. |
| CO5-I1-2 (b) | The CTA reading stays HYPOTHESIS (D3 §12.7, SRC-CA-014). It was not promoted, so D2 §6.4 does not need to move. |
| CO5-I1-2 (c) | D3 §12.5 `Interchange` is keyed by `InterchangeId` (D7 §22.3), and the `InterchangeKind` note says that a through-carrier crossing without custody transfer is not an interchange (BD-0192), matching the D1 glossary. |

## 6. I5 hand-offs (CO5-I5-4)

| Row | Applied |
|---|---|
| CO5-I5-4 | D4 §14.4 Shortline-1-mini `crew.call/1`: the first two complete eligible rosters in board turn order, frozen per crew DP before BD-0273 files the instance, including F-02's and the candidate's; BD-0170 still checks leaf membership and branch count; a hold if none exists; D8 §27.10's known answer (two rested engineers ahead of one rested conductor). **Bound check:** each crew DP still has exactly two choices, so the 4²·4⁶·2⁷ = 16 · 4,096 · 128 = 8,388,608 ≤ 10⁷ bound is unchanged; the enumeration-budget bullet says so. |

## 7. Hand-offs to other owners

Each is also a CO5-I2 row in `R5_carryover.md`.

**I6 (D10a, D10b): bead and index text** (CO5-I2-1, CO5-I2-2)
- BD-0032: the M0 exact NARN pin and the `Coherent`/`StructuralOnly` manifest verdict; the 3DEP interpreter (SRC-US-019).
- BD-0033 and BD-0035: the crosswalk runs per mirror against the pinned legacy primary (was "across workbook, AgTransport and portal"), files `Pass`/`Divergent`/`InsufficientOverlap`/`NoLegacySeries`, and never blocks independent admission of a post-cutoff portal series.
- BD-0036: §12.6 A1's exact admissions from the BD-0032 manifest, with the coherence verdict copied into `ProjectionReceipt.coherence` (the `StructuralOnly` ceiling).
- BD-0040: acceptance cites the ≤ 5% threshold on the Schedule 700 line 11 column (c) denominator, so it can fail; add the edge ← BD-0039 (the unavailable-coverage class); the mapping controls of §12.7.
- BD-0041: the zone 4A / 4B pair and the four mapping controls; PO-NET-17's M0 rule-receipt fixtures.
- BD-0077: identity potency on parallel lines; up to 30 accepted nonborder components in the review sample.
- BD-0083: PO-GEN-3's host-maintained trackage-rights case and same-population unit swap; the Form 71 movement-population fixture (16 total; 10 vs 12).
- BD-0157: the domain-substitution and omitted-branch certificate mutants, the −1 profile incumbent (ε_L = 0.5) and two separated exact point forms.
- BD-0160 and BD-0290: GATE-YC-PARITY-01's per-cell dispositions; BD-0290's acceptance adds the population witness and the displayed-total-row failure (1,465,062.78 M, +30.82%), not only the A–D residual.
- BD-0190: the fixed-design path and the confirmation-family receipt citation.
- BD-0220: the grammar normalizer and the meet known answers.
- BD-0237: add T-NET-4 and T-NET-5 (B1 T-004, T-005) and the edge ← BD-0189; BD-0238 files GATE-NET-IDENT.
- BD-0245 and BD-0246: BD-0246 gets a pass/fail clause per estimand (KILL-INF-3 below 2%); the Val-H2H partition.
- New beads: NAIP labelling (WP-56); real-regime fit of the learner and J (WP-56); the 3DEP grade profile producer (WP-07 with BD-0032); the `gen:shortline-mx/v1` family (WP-15, after BD-0233 and upstream of WP-61).
- D10a:1035 OPEN-NET-16 index row: "M2; residual-class refinement only; non-blocking for GATE-NET-RIGHTS (M0)". D10a:1585 App. B.5 note: the B-file source of T-NET-4/5/11 is B1.
- §43.5: the GATE-NET-CARRIER US-only fallback disposition. SRC-US-094 in any source index.

**I1 (D1, D2)** (CO5-I2-3)
- D1:499 Parity example: restate it as "Schedule 720 A–D products against 755 line 104 differ by −0.0016% on unlike populations: a cross-schedule diagnostic, not an identity" (R5 B-1).
- D2:997 OPEN-EPI-5: a post-cutoff portal first release is canonical for scoring at its admitted support; continuity is decided separately (sync with OPEN-SRC-1).
- D2 §10.2: the body of `ReportingPopulationRecipe`, which D3 §11.3 now references as an opaque digest.
- CTA status: not promoted; D2 §6.4 stays as is.

**I3 (D5, D6)** (CO5-I2-4)
- OPEN-YARD-4: sync with OPEN-SRC-1's independent-admission default.
- §16.9 and §15: the `Interchange` and `BorderCrossing` change requested by I3 is done in D3 §12.5; `Restriction` stays in §12 and `UnitRestriction` in §15.
- §15 Train Sheet consumers of `InfraMember`, `MeetPoint` and the meet-feasibility check (D3 §13.10); §15.13 consumes the 3DEP `ProfileDigest`.
- §20: the ID-10 synthetic Mexican crew-duty rule card for `gen:shortline-mx/v1`.

**I4 (D7)** (CO5-I2-5)
- §26.4: keep the CTA reading HYPOTHESIS and add the zone 4A / 4B pair.
- §26.3: define the `Jurisdiction` enum (US | CA | MX), which D3 now uses; D10a's ScopeAxis variant is not a definition.
- §26 M0 stubs for PO-NET-17's rule-receipt fixtures.
- §23.16 GATE-FA-3: cite `gen:shortline-mx/v1` as the Mexican world family.

**I5 (D8)** (CO5-I2-6)
- §28.3: Arena consumes D4 §14.3's `ComparisonRangeReceipt` for the endpoint range, and the family card keeps only the intensity law.
- T-GYM-9: one card across two horizon proofs; reject reuse of the shorter proof on the longer window; detect an overrun.

## 8. Not verified

- **CTA straight-line radius reading:** `otc-cta.gc.ca` timed out and failed TLS again; I1 also failed. Kept HYPOTHESIS.
- **NuRail meet-spacing figure (B-7):** cited from the review, not re-read.
- **NAIP:** per-image acquisition dates. The APFO ImageServer reset the connection; the USGS TNM service was read instead.
- **ROSA P 53568:** the dataset ZIP contents were not downloaded (archive rule), so whether it holds the 2021 copy is [U].
- **FRA owner codes:** their equality with NARN marks is HYPOTHESIS.
- **SOO/KCSR:** whether they file separately is unverified; the text says "as App. J records it".
- **FRA Guide:** the current FRA URL's edition. FRA returned 403, and the July 2016 Guide was read from the UNT archive.
- **Refusals:** no site was worked around with browser-style headers. Requests used a plain tool User-Agent.

## 9. Structural vs polish, and the steady-state verdict

- **Line churn**, from difflib against PLAN_round4 §11–§14, §21 and App. J, counting nonblank lines and excluding drafter
  notes. 3,209 lines became 3,546. 709 lines were added (430 prose, 279 Rust) and 374 were replaced or removed (311 prose,
  63 Rust). Words grew about 11.5% (81.2k → 90.6k).
- **Estimate:** about 55% structural, 30% type-completeness and 15% polish or sync.
  - **Structural:** semantic contract fixes. These are B-1…B-8, D-3, D-12, FE #6, #8 and #9, CO5-I1-1 and CO5-I5-4.
  - **Type-completeness:** most of the Rust added for the R15 lint. A few of these entries were real mismatches:
    `Rate`, `ReportAccess`, `HDatum` and `ClaimAbout`.
  - **Polish or sync:** "was" notes, index lines, OPEN-YC-5, OPEN-EPI-5 and the App. J notes.
- **Verdict: near steady state, not yet steady.**
  - The architecture, binding decisions, IDs and gate set held. No proposal touches a binding decision.
  - Every structural fix is a local contract-precision defect of the same kind: unlike populations, a bound stored at the
    wrong scope, a proof bound to the wrong rows, an unnormalized weight, admission coupled to continuity. Each has a
    concrete known answer.
  - §11 and §21 are steady. §12 and §14 are nearly steady once I6 lands the BD-0040 and Mexican-family beads.
  - §13 stays structural for M4 until the WP-56 labelling and fit beads exist.
