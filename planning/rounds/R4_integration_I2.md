# Round 4 integration log: integrator I2

- **Date:** 2026-11-28.
- **Assignment:** `INT4_I2.md` (session scratchpad), plus four coordinator messages received during the task: R3 fresh-eyes items; I3 hand-offs (CO4-I3-4); I1 hand-offs (R4_integration_I1.md §6) and I5 hand-offs (CO4-I5-3); I4 hand-offs (CO4-I4-4).
- **Files edited.** I edited only these two, and only with the Edit tool:
  - `planning/drafts/D3_waybill_roadbed_fieldbook.md`: Part III rule 3, §11 Waybill, §12 Roadbed, §13 Fieldbook, Appendix J and the drafter notes;
  - `planning/drafts/D4_testtrack_yardcheck.md`: §14 Test Track, §21 Yard Check and the drafter notes.
  - I also wrote this log and appended rows CO4-I2-1…6 to the end of `R4_carryover.md`.
- **Reviews in scope:**
  - `R4_review_B.md`, items 1–9;
  - `R4_review_D.md`, item 5 and the item 7 sync note;
  - `R4_review_F.md`, items 6, 9 and 11, with item 5 as a consistency check only.
- **Binding context read:** PLAN_SPINE, B8, MOR_FOLD_IN (MF-1…18) and INTEGRATION_DECISIONS (ID-1…57). This log is consistent with `R3_integration_I2.md`.
- **Conventions kept:**
  - the labels, anchors, heading format and ID scheme are unchanged;
  - superseded text stays inline as a one-line "was …" note, and round history is compressed to "rN" markers;
  - no section was deleted, no retired ID was reused, and no file was deleted.
- **New IDs:** SRC-CA-023, SRC-MX-012 and SRC-NA-005.
  - No new PO, GATE, KILL or OPEN IDs.
  - New card and world names: `davis:sl1-synthetic/v1`, `tedb:sl1-synthetic/v1`, `profile:sl1-synthetic/v1` and `gen:corridor-fallback/v1`.

## 1. Review items in scope

| Review | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| B | 1 One probability target for the coupled sampler | **Agree** | D3 §13.8: the trait block is replaced. `TrafficFieldSampler::base_support` returns a finite weighted support, and `CapacityView`, `TrafficFieldSample` and `TrainsPerDay` are defined. §13.9 J: four bullets now cover the joint target p_F × g × L_infra × 1_HC × ℓ_HC4, the loop and its owner, the coupling budget and diagnostics, and the known answer. Also changed: the §13.10 Yard Check row and PO-INF-1's joint known answer (0.45/0.05/0.05/0.45, with the omit-g and shuffled-field mutants). | Two block updates without one target have no stationary law to test. The four-state answer separates a correct sampler from the omit-g mutant (0.50 vs 0.90). |
| B | 2 Exact Shortline-1-mini ceiling under the full scorer | **Agree** | D4 §14.4 Shortline-1-mini: replaced the enumeration budget (pre-pruning bound; BD-0273 cap; BD-0170 counters; `Unresolved` stays in the denominator), memoization (D8 §27.10 exact branch reuse; unmerged reference), optimum semantics, the same-action-space check, and versioned card changes in place of in-place shrinking. Added cache potency. | A kernel-state digest merged paths that differ in cash, latched service or hazard atoms, commitments or future draws, so the "exact" ceiling could be wrong. |
| B | 3 Schedule 720 as a longitudinal filing | **Somewhat agree** | D4 §14.4: R-1 720/755 row; FACT and DESIGN paragraphs after the table; §21.4 R-1 720 observation row; PO-GEN-3's consecutive-year, passenger-density and maintenance-scope cases. | I adopted the substance. The FACT is re-transcribed from the instructions themselves (BNSF 2025 R-1, printed p. 73). Category F is track with any passenger service, counted within A–E unless it is dedicated entirely to passenger service. The review says "passenger-only track has its own category", which is only half of that. I added the A–D density bounds and the track-mile basis note. The paragraphs sit after the table because a paragraph inside a table row breaks the table. |
| B | 4 Reader enrollment and promotion on one fence | **Agree** | D3 §11.3: `AdmissionReceipt.roster`, `ReleaseSetManifest.expected_roster` and `ReaderRosterVersion`. §11.4: step 5 is now "Promotion and enrollment" plus a commit-outcome matrix (PO-SRC-11), and step 6 compares the predecessor and the roster at commit. Also: §11.9 step 5, PO-SRC-11 and GATE-SRC-FREEZE. | Promotion that checks the head but not the roster lets a reader enrolled mid-commit see a release that was never checked against it. |
| B | 5 Lineage over competing intervals | **Agree** | D3 §12.6 A2: steps 1–5 are replaced by candidate components, a one-to-one test on `GeometryVersionId`, `Realign`, reciprocal auto-`Rekey` (≥ 90% within 20 m), partition, retire, and a human queue. Also: the Renumber row, F-LIN-3's permanent controls, PO-NET-3 and GATE-NET-LIN. | Pairwise matching transferred claims to whichever successor came first. Components with a reciprocal test make the outcome order-independent. |
| B | 6 Track-class exception predicates for three countries | **Agree** | D3 §13.5: the HC-1 row is rewritten, and a new "HC-1 jurisdiction cases" table covers the US, Canada and Mexico. Each clause was read on 2026-11-28. Also: the TrackClass and `TemporaryClassContinuation` comments, the PO-INF-2 extension (BD-0162) and SRC-MX-010's Tabla 13 [V]. | Adopted with extra verified detail: the §213.9(a) exception list; Tabla 13 in §5.1 versus the Apéndice 1 table of the same number; and the platiica copy of the DOF text, because the DOF HTML ends in chapter 4. |
| B | 7 What consumes a sealed holdout use | **Agree** | D3 §11.3: `max_uses: Option<u8>` (SealedValidate only), the `alpha` comment, a new "Sealed use" bullet, and PO-SRC-7's BD-0029 contract fixture. D4 §21.4: the holdout paragraph now points to §11.3's rule. | A use charged at the committed request, keyed to group exposure history, cannot be reset by a new parser, mirror or `HoldoutId`. Prospective outcome resolution still does not spend. |
| B | 8 Form 71 filing rules and combined counts | **Somewhat agree** | D3 §11.4 step 4: FACT for 49 CFR §§234.401 and 234.405 (verified, including the private company, port and dock rule); DESIGN for the witness rule; fixtures 7 + 11 = 18, then 7 → 9 without refreshing the combined row. Also: §13.4 `tracksignaled` and the §13.9 B step 1 witness. D4: the §14.4 Form 71 row (staggered correction) and PO-GEN-3. | The regulation text is verified. The FRA Guide 2025-01 readings stay HYPOTHESIS, because the FRA PDF and the OMB copy both returned 403 (§6). |
| B | 9 Bind Test Track to the inherited Roadbed projection | **Agree** | D3: Part III rule 3 (the real-evidence path; Test Track consumes a pinned `ProjectionReceipt`), and the §12 interfaces Test Track row (`merkle_root`). D4 §14.3: `TopologySpec::NarnInference.projection: ProjectionReceipt` (was `snapshots`). D4 §14.4 step 1 is rewritten (inherited and delivered roots committed separately). PO-GEN-2 adds the junction re-attestation substitution and the missed-junction case. | Under the old wording, a re-attested graph passed under the old snapshot list. |
| D | 5 Freeze the flow holdout denominator | **Agree** | D4 §21.4: the lowest-baseline paragraph is replaced by the frozen `ScoreRuleId` comparison, which has: distinct denominators; one common primary subset; the full-service fallback; m > 0 for the 15% claim; parity at m = 0; and new controls. Also: PO-YC-6 and GATE-YC-HOLD-01 (m > 0). | Adopted as written, and I also kept two sentences the diff dropped: the MF-6 KILL meaning ("losing to the proportional baseline … fires KILL-YC-1") and the abstention rationale. |
| D | 7 Sync note (Prairie branch, CTA reading) | **Somewhat agree** | D3 §12.7 Canada row and SRC-CA-014 point only to D7 §26.4's dated branches (now with `Expired` from 2025-03-20 and C-39 hypothetical, per CO4-I4-4). The Prairie FACT comes from the Transport Canada page, read 2026-11-28. | The pointer is adopted. The review also reports a direct read of the CTA guidance page, but my fetches failed TLS verification again. The straight-line reading is therefore not FACT here. It is now HYPOTHESIS (was FACT [V-S] in r3), aligned with D7 §26.4. |
| F | 5 Projected coordinates (consistency only) | **Agree** (no change) | D3 App. J: SRC-MX-001 records `Mexico_ITRF2008_LCC` in metres (false easting 2,500,000 m, origin 12° N, 102° W, matching EPSG:6372 without a code), and SRC-US-014 records EPSG:2264 in US survey feet. Both agree with the D9 §32 revision. | Nothing to change. The PolyLineZ Z ordinates stay in the source object, as F-5 requires. |
| F | 6 Cross-border FX selection | **Agree** | D3 App. J.5: new candidate rows SRC-CA-023 (Bank of Canada daily and monthly rates; indicative; its clocks kept separate) and SRC-MX-012 (Banxico FIX; determination, DOF-publication and payment columns, each with its own clock). | Rows were read from the publisher pages on 2026-11-28. Purpose and applicability stay with Paymaster and Rule Book. |
| F | 9 Catalog coverage is not admission | **Agree** | D3 App. J intro ("transcribed from R5, MOR_CASE or the cited primary publisher checked in review"), the keys (a later dated [V]), the J.7 legend, the replaced geometry and ownership rows, and a new "Admission check (r4)" row. | The legend read "good" as "admissible", which a matrix cell cannot establish. |
| F | 11 Canadian glossary: clearances and work protection | **Agree** (App. J part) | D3 App. J SRC-CA-013 is a full publisher row: the edition page is titled "October 27, 2026 version" and says "In effect: November 17, 2026"; it covers OCS rules 301–315, protection rules 40–45 and 801–803, and the OPTIONAL convention. | Edition page read 2026-11-28. The PDF size was checked but its text was not loaded (§6). The D1 glossary part is I1's. |

**Counts.** Of 15 items: 12 agree wholeheartedly (B-1, B-2, B-4, B-5, B-6, B-7, B-9, D-5, F-5, F-6, F-9, F-11), 3 agree somewhat (B-3, B-8, D-7), and I disagree with none.

## 2. Proposed changes to binding decisions

None. No MF or ID ruling is reversed. Three register-level choices are worth recording:

- **GATE-YC-SYN-01 timing.** M1 → M2, filed by BD-0189 before its holdout scoring (CO3-10 (5)). Its only filer is an M2 bead, and no M1 bead exists. The gate stays out of the §43.6 M1 exit set.
- **`PartyId` newtype.** It moves to `frr-core::key`, and its meaning stays owned by §12.5. This takes the D9 §35.2 OPEN default (CO3-10 (8)).
- **Authority split.** D4 §21.4 is the authority for the identification procedure: the M1 scope, the defaults, step 3's per-form combination rule and step 4's classification. D2 §7.3 stays the authority for the verdict-to-state crosswalk and the δ/κ definitions, as D2 §7.3 itself says.
  - The coordinator asked for §21.4 to own all three. I kept one authority per item rather than duplicate I1's crosswalk. I rate this **somewhat agree** with the request.

MF/ID fixes made without a reviewer request:

- ID-40: "reconciles" became "aligns" in OPEN-SRC-1 and the D3 drafter note, since the word is reserved for partner data and ledger bookkeeping.
- ID-29: the Shortline-1 physical cards are declared synthetic, and a published coefficient set replaces them only after Waybill's rights decision.
- ID-46: `ScenarioObject.key` is `DrawKey.entity` (`EntityKey`), not a second key type.

## 3. Held blocks adopted

All of the following are now **fully adopted** in the owner rows, and I6 can replace each D10a "Held for the owner (CO3-10)" cell with "owner row".

- **Gates and kills (13):**
  - D3 §12.14: GATE-NET-LIN (BD-0079, A2 steps 1–4, lineage resolver report); GATE-NET-BUILD (M1, BD-0079, a scheduled 36-core allocation (MF-4) and core-seconds per build (ID-44)); GATE-NET-OSM (BD-0238, the ShareAlike lane under OD-09; a pass admits the micro projection and feeds OD-04).
  - D4 §14.9: GATE-GEN-SEAL (BD-0084; fail: no sealed run); GATE-GEN-SHORTLINE (the same integrated run as GATE-GYM-SHORTLINE, with GATE-GEN-SEAL as the pre-run check; pass feeds GATE-GYM-SHORTLINE; fail: no M1 exit; BD-0175).
  - D4 §21.9: GATE-YC-SYN-01 (with the timing change in §2), GATE-YC-PARITY-01 (BD-0160), GATE-YC-HOLD-01 and -HOLD-02 (BD-0189), GATE-YC-PROSP-01 (BD-0190, plus D2 §10.5's contrast and coverage disposition, with GATE-EPI-6 applying to sequential plans only), GATE-YC-PARTNER (BD-0274 and BD-0252), KILL-YC-3 and KILL-YC-4 (measured on the GATE-YC-HOLD-01 run).
- **OPEN items (4):**
  - OD-04: the question and decision rule are in D3's §11 owner-decision table.
  - OPEN-SRC-6 (D3 §11.13): it now lists every "Unchecked (OPEN-SRC-6)" row, including SRC-CA-022 and SRC-MX-006, which the register omitted, and SRC-MX-009 and SRC-MX-010 "to be recorded".
  - OPEN-NET-4: the closure is recorded in the M0 licence ADR under GATE-SRC-FREEZE (D3 §12.15 note).
  - OPEN-NET-9: D3 points to D5 §15.23, and D10a already shows "owner row".

## 4. Validation items

### R3 fresh-eyes (coordinator list)

| Item | Done | Where |
|---|---|---|
| #10, BD-0153 (§1.1 #1–#10) | **#2:** M1 scope (the real-source models in BD-0153's closure, including Form 71; R-1 720/755 enter only with an interpreter in that closure). **#3:** `AdmissibleState`, `ObservationSlice`, `FunctionalTolerance`, `LikelihoodTolerance`, `QuantityBounds`, `BoundBasis`, `BoundStatus` (was prose only) and `RankDiagnostics` are defined. **#4:** default tolerances are TARGETs (ε_L = 0.5 nat as in D3 §13.7, functional resolution, near-null cutoff 10⁻⁸), and OPEN-YC-8 freezes the registered values. **#5:** the solver admission is the D9 §35.2 row that I6 is adding. **#6:** certificate format (`InfeasibilityCertificate`, with Farkas, enumeration or branch-and-bound proofs); a separate checker runs in the validated constructor and again on replay, and an uncheckable certificate leaves the form `Unresolved`. **#7–#8:** see #9. **#10:** step 6 is outside BD-0153 (WP-36, with BD-0150). **#1 and #9** are bead text for I6. | D4 §21.3, §21.4 "`ident` algorithm" |
| #9, App. E.6 authority | Authority paragraph in §21.4 (see §2). Step 4 restates the current rule; step 5 names δ = `variance_contraction` and κ = √(1 − δ) and cites D2 §7.3. D3 §13.7 step 2 now combines model forms by §21.4 step 3 (was "Union the certified ranges across forms"). | D4 §21.4; D3 §13.7 |
| #4, §14 part | Shortline-1 Davis, TE/DB and profile cards (declared synthetic, ID-29 and OPEN-MICRO-3), with a hand-checked balancing speed: 2,760 t on 1.2% gives v ≈ 11.08 m/s (39.9 km/h). Arithmetic re-checked: 4,000,000 / v = 324,796 + 25,600 + 470 v + 44 v². It joins D5's TA-7 closed forms. | D4 §14.4 Shortline-1 |
| #7, §14 part | `gen:corridor-fallback/v1` is a sealed corridor with a fallback route, built for D6 §18.8 and BD-0230. It has: a constrained yard; dated classes and inspection designations; one partial relay; a track tester and one gang; fixed-cycle and condition-based candidates; two jobs at the same shadow price; at most 49 plans per address; a variant with the only diversion closed; twin worlds; and its own hazard card. | D4 §14.4 |
| #10, BD-0178 | SRC-NA-005 covers Schotsman et al. 2025. The paper is CC BY 4.0; the trace data are OPEN (OPEN-MAT-7). The row is [V-S], taken from D6 §19.6's citation. | D3 App. J.6 |

### `VALIDATION_round3.md` residuals in my sections

- **'reconcil*' check (ID-40).** L8445 (YF1, "was R1 'Linear reconciliation'") and L8748–8749 (the Touchstone deviation note) are historical or explanatory and stay compliant. I swept my new round-4 text and found one generic use, in OPEN-SRC-1, which I replaced.
- **No other residual is in my sections.** There were no lost IDs, no multi-definition outside registers in my sections, and no unlabelled sections.
- **Type lint (CO3-10 (10)).** Reduced but not zeroed. New definitions:
  - D3: `VisibilityRelation`, `AvailabilityWitness`, `SeriesSegment`, `DriftValue`, `ReaderRosterVersion`, `SpanSet`, `NetObjectVersion`, `TrafficFieldSample`, `TrainsPerDay` and `CapacityView`.
  - D4: `ScenarioSpec`, `ScenarioObject`, the §21.3 ident types, `InfeasibilityCertificate`, `Qualification`, `ValidityDomain`, and `QuantityValue` (as a comment).

## 5. R3 carry-over

| Row | Done | Where |
|---|---|---|
| CO3-op-3 | The §21.4 EP 724 observation row now uses D5 §17.8's carrier-method projection, with the method fields pinned per vintage and reconstructed dwell only for supported vintages (OPEN-YARD-2's default). Speed is a ratio of sums. §14.4's EP 724 operator was already consistent. | D4 §21.4 |
| CO3-op-4 | Swept D3 and D4: no retired names (`CarrierId` and similar). D3 uses `PartyId`, owned by §12.5, for railroad legal parties. §14.3 now states that each generated railroad gets a dated `CarrierBinding` row, and that gym `CompanyId` resolves only through it. | D4 §14.3 |
| CO3-op-6 | The LRSF amendments are dated to their 2026-01-13 effect (transitorio Primero, per D7 §26.4). No "July 2025" effect date remains. | D3 §12.7 Mexico row, SRC-MX-009 |
| CO3-10 (1) | Held text adopted (§3). | D3, D4 |
| CO3-10 (2) | `ExactSpeed` is cited from D9 §32.2, not redefined. | D3 §13.5 |
| CO3-10 (3) | `SmolStr` → `String`, `Uuid` → `[u8; 16]`, and the undefined `Ratio` → `DriftValue`. | D3 §11.3 |
| CO3-10 (4) | OPEN-NET-16 is decided by M2 and does not block GATE-NET-RIGHTS, which runs on its default. | D3 §12.14–§12.15 |
| CO3-10 (5) | GATE-YC-SYN-01 moves to M2 (§2). | D4 §21.9 |
| CO3-10 (6) | The KILL-YC-7 alias text now restates GATE-INF-H2H: one primary loss per estimand; loss(J) ≤ 0.90 × the lowest eligible baseline with strictly positive gain; plus regret for decision use. | D4 §21.9 |
| CO3-10 (7) | GATE-NET-OSM cites OD-09. | D3 §12.14 |
| CO3-10 (8) | `PartyId` moves to `frr-core::key` (§2). | D3 §12.5 |
| CO3-10 (9) | OPEN-SRC-1 and OPEN-YARD-4 are aligned by period. The archive is primary for weeks published before 2026-12-31 and wherever the portal lacks cell-equal history. The portal is canonical after the cutoff, once GATE-SRC-EP724-XWALK passes. The mirror stays a check. This is consistent with I3's OPEN-YARD-4 alias row. | D3 §11.13 |
| CO3-10 (10) | See §4, type lint. | — |

## 6. Coordinator-routed hand-offs applied

### I3 hand-offs (CO4-I3-4)

- PO-NET-17 now feeds D5 §16's PO-PLAN-1 rights fixture, which uses the §12.7 operating-leg witness (D3 §12.14).
- PO-NET-6 is split into its M2 query and e2e part (BD-0192) and its MCP and TUI part (BD-0214, WP-42).
- OPEN-NET-9: the D3 pointer to D5 §15.23 is correct.
- Davis, TE/DB and profile cards, and the corridor world: see §4.
- The Schotsman SRC row: SRC-NA-005.

### I1 hand-offs (R4_integration_I1.md §6)

All applied:

- the D3 §12 interfaces §21 row: speed is a ratio of sums, 200/7 mph, per 49 CFR §1250.2(a)(1);
- D3 §11.3 defines `VisibilityRelation`, `AvailabilityWitness` and `SeriesSegment`;
- the LIC-3 sentence cites `Provenance.producer_access`;
- D3 §12.5 names what `NetSpanVersionRef` (→ `SpanRef`), `SpanSetVersionRef` (→ `SpanSet`) and `LayerObjectVersionRef` (→ `NetObjectVersion`, Roadbed home) address;
- App. J: the F-9 rows and F-11's SRC-CA-013;
- D4 §14.3: `ScenarioSpec` and `ScenarioObject`;
- D4 §21.3–§21.4: the three-way distinction at step 4 (with the sample-tie control), and `Qualification` and `ValidityDomain`;
- D4 §21.9 GATE-YC-PROSP-01 consumes D2 §10.5's contrast and coverage disposition, with GATE-EPI-6 applying only to sequential plans;
- the BET-1 M2 roster is frozen (D4 §21.4: three counting classes; it fires when k > N/2, does not fire when k + U ≤ N/2, and stays open otherwise);
- D4 role citations: §7.3 → §7.2, in three places.

### I5 hand-offs (CO4-I5-3)

- (a) Memoization cites D8 §27.10's exact branch-reuse invariant, and adds a cache-potency fixture.
- (b) `HazardSourceCard` gains `exposure_unit`, `exposure_bound`, `bins` and a fixed-point `q` per bin and variant. A "Compiled card and admission range" bullet states the `0 ≤ I ≤ M` proof for one sealed card, and that a claim across card draws needs its own range.
- (c) Seeds step 3 binds the resolved `selection_family` (D8 §28.7–§28.8), and step 4 spends on that family's index.

### I4 hand-offs (CO4-I4-4)

- D3 §12.7 and SRC-CA-014 cite D7 §26.4's dated Prairie branches: `Expired` from 2025-03-20, with Bill C-39 as a hypothetical branch only, whose sunset §26.4 counts from the access provisions' commencement.
- The CTA straight-line reading is HYPOTHESIS in both places, matching D7.
- §12.7's operating-leg bullet now consumes D7 §26.10's rights-evidence row.
- Bill C-39 sunset check: no row in D3 or D4 dates a C-39 sunset. The only sunset dates are the historical Prairie 2025-03-20 and the EP 724 workbook 2026-12-31, and neither is affected.

## 7. Hand-offs to other owners (not edited by me; also in R4_carryover.md CO4-I2-1…6)

**I6 (D9, D10a, D10b, App. E):**

- **D10a.** Reduce the 17 held cells in §3 to "owner row". GATE-YC-SYN-01: change When to M2 and keep it out of the §43.6 M1 exit set.
- **App. E.6.** Repoint to D4 §21.4 (procedure, M1 scope, step 3, step 4) and to D2 §7.3 (crosswalk, δ/κ). Delete "Union the ranges over admissible forms" and "Y's contraction".
- **D9.** Register `PartyId` in `frr-core::key` (§35.1 and §35.2; close the OPEN on its default). Admit `fsci-opt` to `frr-recon` behind the offline solver boundary in §35.2. The BD-0153 row already says it is admitted, but §35.2 has no such row yet.
- **Beads (D10b):**
  - BD-0025: `ReaderRosterVersion` in the head compare-and-set.
  - BD-0029: the PO-SRC-11 commit-outcome matrix; the PO-SRC-7 sealed-use fixture; and the schema-freeze fixture exercising `producer_access` against the real read adapters (I1).
  - BD-0073: M1 rerun of the outcome matrix through the shipped path.
  - BD-0041: F-LIN-3's component controls.
  - BD-0066, BD-0067 and BD-0084: the `ProjectionReceipt` binding; PO-GEN-2's re-attested junction and missed-junction case; GATE-GEN-SEAL's held text.
  - BD-0083: PO-GEN-3's Schedule 720 two-year, passenger and maintenance-scope cases, and the staggered Form 71 correction.
  - BD-0154: an independently computed Schedule 720 fixture result.
  - BD-0153: the acceptance cites PO-EPI-6, PO-YC-3 and the certificate check. Add Form 71 to the M1 list (BD-0032 parses it).
    - GATE-YC-PARITY-01 needs an R-1 720/755 interpreter in WP-29's closure at M1. BD-0285 is WP-49 (M3). Move an interpreter bead into WP-07 or WP-08, or retime the gate.
  - BD-0157: certificate mutants. A forged Farkas multiplier fails. An unchecked or uncheckable certificate leaves the form `Unresolved`. A solver's infeasible status without a certificate is not `ProvenEmpty`.
  - BD-0162: HC-1 jurisdiction fixtures (PO-INF-2).
  - BD-0170 and BD-0273: the unmerged reference, the cache-potency cases and the frozen cap.
  - BD-0175: GATE-GEN-SHORTLINE's held text.
  - BD-0185 (or the M2 holdout registration): commit the BET-1 roster hash before the first M2 scoring request.
  - BD-0188: review D-5's disjoint baseline outages, missing independent label and zero-loss tie.
  - BD-0189: file GATE-YC-SYN-01 before holdout scoring, plus the BET-1 count.
  - BD-0190: D2 §10.5's contrast.
  - BD-0192 and BD-0214: PO-NET-6's split (already present).
  - BD-0220 and BD-0221: the joint four-state known answer.
  - A new WP-15 task to build and seal `gen:corridor-fallback/v1`, upstream of BD-0230.
  - BD-0178: the Schotsman trace-request bead and calendar row (SRC-NA-005, OPEN-MAT-7).
  - A WP-15 card bead to commit the three Shortline-1 physical-card digests in the world card.

**I1 (D1, D2):**

- **D2 §8.6 index.** The opaque references now have targets: D3 §11.3; D3 §12.5; D4 §14.3; and D4 §21.3 (`QualificationRef` → `Qualification`, `ValidityDomainRef` → `ValidityDomain`).
- D2 should keep the opaque `…Ref` names rather than import `SpanRef` or `LinkVersionRef`; §12.5 says what each one resolves to.
- **Optional glossary rows:** "selection family", "sealed use", "commit-outcome matrix" and "Shortline-1 physical cards".

**I3 (D5, D6):**

- D5 §15.13 can cite D4 §14.4's card names and the hand-checked case.
- D6 §18.8 can cite `gen:corridor-fallback/v1` as its world.
- OPEN-YARD-4's alias text agrees with OPEN-SRC-1's period split (no change needed).

**I5 (D8), optional back-pointers:**

- §27.10 → D4 §14.4 Shortline-1-mini memoization and cache potency.
- §28.3 → D4 §14.3 `HazardSourceCard` fields.
- §28.7 → D4 §14.4 seeds step 3.

**I4 (D7):** none outstanding. The CTA reading is now HYPOTHESIS in both D3 and D7, so the r3 note about a stale §26.4 label no longer applies.

## 8. Verification record and unverified items

### Verified this round, used in the text (read 2026-11-28)

- 49 CFR §§234.401 and 234.405 (Form 71 reporting), and §213.9 (govinfo, 2025 annual edition; PDF text extracted with pdftotext).
- BNSF 2025 R-1, Schedule 720 general instructions and the track-mile footnote, printed p. 73. I re-checked the text against the extract in the scratchpad during this log's preparation.
- Transport Canada *Rules Respecting Track Safety*, Part I §§3–6, and the Transport Canada "Extended interswitching" page.
- NOM-003-ARTF-2023, Tabla 1 and §5.1 Tabla 13. The 15 MB PDF from the Secretaría de Economía NOM catalogue was downloaded into its own scratch directory; it is not an archive and is under 50 MB. The DOF HTML was truncated at chapter 4.
- CTA s.111 (Justice Laws).
- Bank of Canada daily-rates page and the Banxico FIX table with its notes.
- Transport Canada CROR edition page; the PDF size was checked, but its text was not loaded.

### Not verified (labelled accordingly)

- **FRA Guide 2025-01 (Crossing Inventory).** Both the FRA PDF and the omb.report copy returned HTTP 403, so the readings stay HYPOTHESIS.
  - Disclosure: my single HEAD probe to the FRA URL sent the User-Agent `Mozilla/5.0 (compatible; research-fetch)`. It was not retried or varied after the 403. I record it because a Mozilla-prefixed string is close to a browser-style header. Future probes should use a plain tool name.
- **CTA interswitching guidance and the consultation report** (otc-cta.gc.ca). TLS verification failed on every direct fetch, so the straight-line reading is HYPOTHESIS.
- **CROR PDF text.** Not loaded. SRC-CA-013 cites the edition page only.
- **Schotsman et al. (SRC-NA-005).** [V-S], from D6 §19.6's citation; I did not re-read it.
- **LRSF 2026-01-13 effect.** Taken from D7 §26.4 and CO3-op-6 (I4's read), not re-read by me.
- **Numbers I chose.** All Shortline-1 card values, the corridor-world sizes, the ident default tolerances and the 10⁻⁸ cutoff are drafter-chosen and labelled TARGET or DESIGN.

## 9. Structural vs polish estimate

About **60% structural and 40% polish** by edited lines.

- **Structural:**
  - new contracts and types: the joint sampler target, the exact mini-oracle rules, the roster fence and commit-outcome matrix, lineage components, sealed use, projection-receipt binding, the §21.3 ident types and certificates, `Qualification` and `ValidityDomain`, and the scenario objects;
  - new decision rules: the frozen comparison rule, the M1 scope and defaults, step 4's classification and the BET-1 roster count;
  - new fixtures and worlds: the physical cards and the corridor world.
- **Polish:**
  - adopted held text and gate timing;
  - citations (§7.2, D8, D2 §10.5, D7 §26.4 and §26.10);
  - std-type substitutions, App. J rows and labels, the KILL-YC-7 wording, and compressing the "was" history.

Most of the structural share comes from the fresh-eyes BD-0153 items and the coordinator-routed hand-offs, not from the review items.
