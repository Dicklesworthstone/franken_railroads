# Round 3 integration log: integrator I2

- **Date:** 2026-11-28.
- **Assignment:** `INT3_I2.md` (session scratchpad).
- **Files edited.** I edited only these two:
  - `planning/drafts/D3_waybill_roadbed_fieldbook.md`: Part III intro, §11 Waybill, §12 Roadbed, §13 Fieldbook, Appendix J and the drafter notes;
  - `planning/drafts/D4_testtrack_yardcheck.md`: §14 Test Track, §21 Yard Check and the drafter notes.
  - This log is the only other file I wrote.
- **Reviews in scope:**
  - `R3_review_B.md`: all 10 items.
  - `R3_review_D.md`: item 4 (§21). Its §22–§26 items belong to I4.
  - `R3_review_F.md`: item 7, its Appendix J.3 and J.9 hunks only. Its BD-0192 hunk belongs to D10b/I6.
- **Also applied:**
  - the coordinator's mid-task list (Fix 1, Fix 8, Fix 9 and the bloat item, from `R2_validation_fresh_eyes.md` §1.2, §1.3, §1.7);
  - the I5 companion edit (OPEN-GEN-4 and the hazard cards; §6 below);
  - R2 carry-over rows CO-4 and CO-7;
  - the `VALIDATION_round2.md` residuals in my sections.
- **Binding context read:** PLAN_SPINE, B8, MOR_FOLD_IN (MF-1…18) and INTEGRATION_DECISIONS (ID-1…57). I kept my round-2 log consistent with this one.
- **Conventions kept:**
  - the FACT / DESIGN / HYPOTHESIS / TARGET / OPEN labels, the anchors, the heading format and the ID scheme;
  - the Yard Check fit levels YF0–YF3 (ID-53);
  - superseded text stays inline as a one-line "was …" note;
  - round-history narrative in the body is now compressed to "r1 / r2 / r3" markers, and the history itself lives in the drafter notes and the logs.
  - No section was deleted, no retired ID was reused, and no file was deleted.

**Fix 9 answer for the coordinator (I6 wires beads to match):** **PO-SRC-11 is proved at M0, at contract scope, and stays in GATE-SRC-FREEZE.**
- **M0 proof (BD-0029).** It runs on the WP-05 reference store: the `frr-store` memory driver BD-0024 plus a crash-injection harness at the PO-RT-2 points. It uses Waybill's own reference reader, which ships with WP-06. It covers crash and retry, duplicate pages, equal-cardinality mixed releases, racing successors and interrupted publication.
- **M1 re-proof (BD-0073).** The same suite runs on the shipped native path, the WP-09 driver (BD-0044 and BD-0046).
- **Downstream readers enroll later:** Roadbed's carrier reader and the R-1 parity reader with WP-08 at M0 exit (BD-0068 joins their enrollment receipts), and the Yard Check reader with WP-29 at M1. Because they enroll rather than act as prerequisites, no Waybill proof depends on a downstream crate.

## 1. Review items in scope

| Review | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| B | 1 Form 71 reporting scope below the crossing ID | **Somewhat agree** | **D3 §11.4 step 4:** a new "Form 71 report scope below the crossing ID" bullet. **D3 §13.9 B step 1:** the combined/component count rule. **D4 §14.4:** the Form 71 renderer row renders separate-track, combined, shared-track and Item II.1.E weekly reports. **D4 PO-GEN-3:** the 7 + 11 = 18 fixture | The design is right, and P13 keeps its original denominator. 49 CFR §234.401 / §234.405(b) is verified FACT. The Guide's Part I items 1 and 7–8, Part II item 1.E and Appendix C are HYPOTHESIS, because the FRA PDF returned 403 |
| B | 2 First admitted source cut buildable at M0 | **Somewhat agree** | **D3 §11.4 step 5,** rewritten into these sub-bullets: Reader enrollment, First cut, Promotion, On failure, Writer at each milestone, and head-not-receipt fixtures. **D3 GATE-SRC-FREEZE / GATE-SRC-MIRROR:** B-2's text, adapted. **D3 PO-SRC-10/11:** milestone-scoped rows | The diagnosis is right. I adapted the remedy: the M0 PO-SRC-11 proof runs on Waybill's own reference reader and the WP-05 reference store. B-2 had it run on the first Roadbed and R-1 parity readers, which belong to WP-08, downstream of WP-06; Roadbed and R-1 enroll at M0 exit instead. This also settles Fix 9 |
| B | 3 Sampling law and weight test | **Wholeheartedly agree** | **D3 §13.9 B step 4:** rewritten as Target, Proposal, Dead ends, Check and weight, and Adequacy and output. **D3 `SamplingReceipt`:** comment updated. **D3 PO-INF-1:** the 1/3-each known answer and two mutants | Without a defined proposal law, the weights are undefined. I checked the toy example by hand: the proposal gives 1/4, 1/4, 1/2, and target/q restores 1/3 each |
| B | 4 EP 724 reporting population and covered period | **Wholeheartedly agree** | **D4 §14.4 EP 724 renderer:** §1250.2(a)(1)–(2) FACT, the UP methodology FACT, and a DESIGN rendering rule. **D4 PO-GEN-3:** the 16⅔ h vs 15 h system-dwell fixture and the partial-week restatement. **D3 §11.5:** a "Covered periods" bullet | Every fact was verified. §1250.2 was read on govinfo (2025 edition). The UP methodology PDF on STB reads: effective December 2, 2019; reflected from the reporting week of December 11, 2019; run-through, stored, bad-ordered and MOW cars excluded. The fixture arithmetic checks: (10 + 20 + 20)/3 = 16⅔, against (10 + 20)/2 = 15 |
| B | 5 Canadian interchange before distance and rate rules | **Wholeheartedly agree** | **D3 §12.7 Canada row:** the s.111 FACT and the dated interchange witness. **D3 §12.5:** `Interchange.ca_interchange`. **D3 §12.14:** the PO-NET-17 Canadian extension gains the s.111 cases. **D3 Appendix J SRC-CA-014:** aligned with §12.7 | CTA s.111 was read 2026-11-28. The straight-line radius reading moves from HYPOTHESIS to FACT [V-S]: it was confirmed through a search index only, because the CTA page failed TLS on every direct fetch |
| B | 6 Independent crossing-link precision as a publication criterion | **Somewhat agree** | **D3 §12.6 A5:** the ratification record. **D3 §12.6 ambiguity rule:** overlapping-holder parallel lines stay `Conflicted` unless geometry supports a corridor. **D3 §12.6 audit bullet:** frame, seed and rule are committed first and the sample is drawn from issued links. **D3 §12.5 `PrecisionAudit` comment.** **D3 GATE-NET-PT:** the ≥ 95% verified publication criterion and a new On-fail. Every change carries a "was" note | I adopted the criterion and the audit design. One addition of mine: the 0.4% Iowa ambiguity baseline was measured under the old rule, so it must be re-measured before the manifest freeze. It is labelled HYPOTHESIS and is expected to be ≥ 0.4% |
| B | 7 Scope siding admission and withdrawal | **Wholeheartedly agree** | **D3 §13.3 siding row** (HC-5 and outputs). **D3 GATE-INF-SIDING:** split into Open count admission and a ShareAlike detection receipt, with its own On-fail. **D3 KILL-INF-2:** scoped by method × regime × lane, and observed geometry is kept. **D3 §13.4 OSM row:** the p_det half-width definition | The old On-fail tied the [0.72, 0.88] admission band to the [0.60, 0.95] kill band, and the old kill dropped independently supported observations. Fixture cases for BD-0189 are noted (§7) |
| B | 8 Sealed coverage and Shortline-1 yard receipts | **Wholeheartedly agree** | **D4 §14.4 Shortline-1:** binds `fx-flat-1` (also CO-4). **D4 §14.5:** a paragraph saying sealed coverage consumes its seal receipt (BD-0158 ← BD-0084). **D4 GATE-GEN-SHORTLINE:** cites the yard digest, plus a mutation | A green receipt could otherwise come from a different valid flat yard, or from a coverage run that never consumed its seal |
| B | 9 Scoped Fieldbook outcome when identification stops | **Wholeheartedly agree** | **D3 §13.8:** `IdentReport { per_functional: Vec<FunctionalReport> }`, `FunctionalReport` and `FunctionalOutcome` (Classified / Partial / Unresolved), mapped onto §21.4's `IdentifiabilityVerdict`, with rules and a "was" note. **D3 §13.9 B step 5.** **D3 PO-INF-4:** the BD-0162 scoped-outcome fixture. **D3 PO-INF-5:** the `diagnostic` rule | The old tuple could not hold a partial bound or a search stop. The mapping is checked against D4 §21.4 and §7.3 |
| B | 10 Monthly support under Mexico's annual fallback | **Wholeheartedly agree** | **D3 KILL-SRC-1:** B-10's text, the three-month-gap fixture and a "was" note | This separates a missing reference period from a poll that returns no new bytes, and it avoids inventing a monthly allocation. The §40 mirror (line 14670) is noted for I6 |
| D | 4 Form 54 co-filing and EIS lineage (§21) | **Somewhat agree** | **D4 §21.3 `HoldoutManifest` comment:** physical-incident equivalence and label lineage. **D4 §21.4 Form 54 row:** the §225.23(c) FACT; the Guide's ch. 7 item 23 is HYPOTHESIS. **D4 §21.4 enrollment paragraph:** split into Form 54, EIS, WSDOT/NAIP and Reporting bullets. **D4 PO-YC-6:** the co-filing and copied-EIS fixtures. **D4 GATE-YC-HOLD-01/02.** **D4 §14.4 Form 54 renderer:** emits co-filings | 49 CFR §225.23(c) was read on govinfo (2025 edition). FRA Guide ch. 7 item 23, the annual gross tonnage over the main track concerned, could not be read: the PDF returned 403. It is labelled HYPOTHESIS, and its vintage is pinned before scoring |
| F | 7 BTS border-crossing scope (J.3, J.9) | **Somewhat agree** | **D3 Appendix J.3 SRC-US-065** and **J.9 row:** inbound-only port support, the per-measure census, entries rather than unique equipment, and distinct missing/zero/observed dispositions | Verified on the Socrata endpoint (2026-11-28): the dataset description says it covers inbound crossings only, and "CBP does not collect comparable data on outbound crossings". It is `PUBLIC_DOMAIN`, with eight measures, all ending 2026-10, and no container measure. HYPOTHESIS, because bts.gov returned 403: crew included in train passengers, multiple facilities per port, and the historical container table |

**Counts.** 7 wholeheartedly agree (B-3, B-4, B-5, B-7, B-8, B-9, B-10); 5 somewhat agree (B-1, B-2, B-6, D-4, F-7); 0 disagree.

## 2. Proposed changes to binding decisions

None. Checks made:
- **ID-34.** The M2 Test Track rehearsal stays ahead of the M4 GATE-INF-H2H. The rehearsal is now explicitly non-spending, and §13.11 says so.
- **ID-36.** `frr-flow` remains the traffic-field owner.
- **ID-40 / MF-1.** No public leg is called reconciliation.
- **ID-48.** R001 stays with §12, and R008 / MF-15 with §11. The frozen-reader rule is kept and now distinguishes enrollment from prerequisite.
- **ID-53.** YF0–YF3 are kept.
- **ID-57.** The ReplayOracle injection pattern (§44.5) is reused for `TrafficFieldSampler`, so §35.2 gains no infer → flow edge.
- **OPEN-GEN-4.** Resolving it (§6) changes an OPEN item's decision rule, not a binding decision. The original e2e-run condition is kept as a reopen trigger.

## 3. Validation items

### `VALIDATION_round2.md` residuals in my sections
- **IDs lost:** none. **New IDs in my files:** F-LIN-7, SRC-CA-020…022, SRC-MX-011, SRC-US-090…093. All are registered in the D3 drafter notes (r2).
- **MULTI-DEF candidates:** none are in my sections. F-02 and F-03 belong to §28 and §30, KILL-PHYS-GYM to §18 and §19, and T-ECON-13 to §22 and §26.
- **'reconcil*' lines in my sections:**
  - L7854 (YF1, "was R1 'Linear reconciliation'") and L8143–8144 (Touchstone's term, with the deviation stated) are compliant.
  - I re-grepped both files this round. Every remaining hit is one of four kinds: a "was" note, partner reconciliation (Private lane, L5 / GATE-YC-PARTNER), ledger bookkeeping (ID-40 case b), or an explanatory sentence on why public agreement is not reconciliation.
- **Stale `FRR-REF-` tokens:** they appear only inside "was" notes (RC-210, RC-106).

### MF/ID fixes made without a reviewer request
- `Principal::AgentSession.provider` is now `ProviderLaneId`, owned by §28.7 (was `ProviderLane`, which was undefined).
- `ClaimId` is imported from frr-core (§6.3 / D2 type index). It was a local `ClaimId(Sha256)`, a second definition.
- `Snapshot.licence_evidence` is now `LicenceEvidenceRef { Captured(SnapshotId), IsEvidence }`. This fixes PO-SRC-8's undefined base case, from fresh-eyes §1.2 #9.

## 4. Validation items (R2 fresh-eyes)

**§1.2, BD-0073 (Fix 9):**

| # | Fix |
|---|---|
| 1 | PO-SRC-11 is proved at M0, at contract scope (BD-0029), and GATE-SRC-FREEZE lists its M0 scope. BD-0073 is the M1 shipped-path proof |
| 2 | Reader enrollment (D3 §11.4 step 5). Waybill's reference reader ships with WP-06, and downstream readers enroll later. Fixtures are registered triples (`ReaderRunRef`) |
| 3 | Writer by milestone: at M0, the WP-05 reference store (BD-0024) plus a crash-injection harness; at M1, the WP-09 native driver |
| 4 | Defined in D3 §11.3: `SchemaContract`, `UnitInvariant`, `DriftKind` (8 kinds), `DriftVerdict`, `DriftCheck`, `DriftStat`, `CompletenessVerdict`, `Completeness` and `ReaderRunRef` |
| 5 | Unit tolerance (D3 §11.4 thresholds paragraph): relative error ≤ 0.1%, or the publisher's rounding bound, plus a conversion-factor test. Semantic drift uses a betting e-process (aGRAPA, Waudby-Smith and Ramdas) with δ₀ and δ_max defaults. The thresholds are frozen before GATE-SRC-DRIFT (M1) |
| 6 | PO-SRC-8: the base case, plus an M1 dry-run via `taint_of` (was "export dry-run") |
| 7 | PO-SRC-11 lists racing successors and interrupted publication at both milestones. The head compare-and-set is assigned to BD-0025 for D10b (§7) |
| 8 | Settled on **head**: receipts stay byte-identical (was "current receipt") |
| 9 | `LicenceEvidenceRef` (§3 above) |

**§1.3, BD-0219 (Fix 8):**

| # | Fix |
|---|---|
| 1 | `GrammarVersion(ContentHash)` → `GrammarCard`; `CouplingSpec` (D3 §13.8) |
| 2 | Siding hard-core log-linear intensity with its priors, plus length marks. Also crossovers, control (with the hazmat guard), speed, class and main tracks (D3 §13.9 J) |
| 3 | HC-4: C_s = u·1,440/(max_j g_j/(ρ_v v_s) + h_c) and ℓ = Φ((log C_s − log N_s)/σ_cap), with priors. Single-track spans only at M2. The A-INF-1 check works out to 15.5 mi |
| 4 | `TrafficFieldSampler`, `CapacityView`, `CapacityInputs` and `TrafficFieldSample` (D3 §13.8). The loop owner is `frr-infer::joint`. The trusted composition is `frr-harness` (Test Track, sealed comparisons) or the `frr-daemon` approved composition (record runs). No new Cargo edge |
| 5 | PO-INF-9 recovers the identified rate r. ε_sig is recovered only on worlds with identifying evidence; elsewhere it is reported unidentified, with a witness or a certified interval. Milestone and bead: M2, BD-0220 |
| 6 | The five B4 variants are inlined in D4 §14.4. The stale batch is a separate sixth control. GATE-INF-SYN names them |
| 7 | §13.11: the M2 rehearsal spends no real-holdout α. It evaluates the §13.11 criteria and is filed under GATE-INF-SYN. BD-0219's acceptance change is noted for D10b |
| 8 | "OSM-complete" is defined in D3 §13.6. A state-DOT / labelled-region renderer row is added in D4 §14.4 |
| 9 | KILL-INF-3 is evaluated at M4 from GATE-INF-H2H's B-LEARN vs B-RULES contrast and filed by the WP-56 bead. The M2 rehearsal cannot fire it |
| 10 | Families named (D3 §13.10): fit on `TopologySpec::NarnInference` and evaluate GATE-INF-SYN on `TopologySpec::Generated`. Lineage must not overlap, and NarnInference worlds with independent mechanisms form a separate stratum |

**§1.5, WP-32:** #2 and #3 are resolved by the I5 companion edit (§6).

**§1.7 #2 and Fix 1 (gates filed before their evidence):**
- Every PO-NET Verification cell in D3 §12.14 now leads with its milestone and proving bead.
- **PO-NET-4** is split into two parts:
  - an M0 exact-repartition part (property test on the 2021→2026 replay), which GATE-NET-REPLAY names;
  - an M1 part (BD-0078).
- **PO-NET-7, -12, -13, -14 and -15** have M0 parts with no bead yet; D10b must add proving beads in BD-0042's closure. PO-NET-7 and PO-NET-13 also have M1 extensions.
- **GATE-NET-CARRIER** now names PO-NET-12 and PO-NET-13.
- **GATE-NET-REPLAY** now reads "PO-NET-3, PO-NET-4 (its M0 exact-repartition part) and PO-NET-14".
- **PO-NET-6** is M2 (BD-0192). No PO moved milestone except the PO-NET-4 split.
- **Bead-level rows** (GATE-SRC-FREEZE, GATE-SRC-MIRROR, GATE-SRC-LIC) are handled in §7.

**§1.7 #3 (types named once):** `DriftVerdict`, `SchemaContract`, `GrammarVersion` and `CouplingSpec` are now defined. `HandoffStatus` and `NetClass` are defined in §12.5.

**Bloat item.** In the D3 and D4 bodies, "review round N", "fresh-eyes 1.x #n" and "note for D10b" markers are compressed to "rN" or a one-line "was …" note. Nothing was removed except the marker words; the history stays in the drafter notes and the logs. Appendix J's "[V] (round 2)" verification dates are kept, because they are evidence provenance rather than narrative.

## 5. R2 carry-over

| Row | Change |
|---|---|
| CO-4 | D4 §14.4 Shortline-1 binds `gen:shortline/v1` to D5 §17.3's `fx-flat-1`: 2 receiving, 6 classification, 2 departure, 1 interchange and 1 rip track on one lead, as checked against D5. The world card pins the yard spec digest. GATE-GEN-SHORTLINE and GATE-YARD-1 cite one digest and one integrated-run receipt, and a mutation substitutes a different valid flat yard |
| CO-7 | D3 §12.5 `ProjectionReceipt` comment: `EvidenceCutId` and `CivilInstant` are §6.3's foundation wire types, shared through frr-core. The old "until §6/§32 register it" text is kept as a "was" note citing CO-7. No other "register it" comment remains in D3 or D4 |

## 6. I5 companion edits

The coordinator relayed these from I5 (D8 round 3). All of them are in D4 §14.

- **OPEN-GEN-4 resolved:** new subsection D4 §14.4 "Shortline-1-mini: the frozen oracle instance (resolves OPEN-GEN-4; r3)", with every field D8 §27.10 lists.
  - **World card.** A `gen:shortline/v1` sub-world on `fx-flat-1`. It has 3 customers (TARGET ≤ 20 route-miles), 1 interchange, one local job a day, 2 locomotives, 4 crew and about 30 cars. There is no hazmat. Per address there are 2 RFQs and at most 6 single-car orders.
  - **Regimes.** The same pinned US §26 cards as `gen:shortline/v1`.
  - **Enumerated desks.** Commercial (`commercial.rfq/1`), Car (`car.order/1`) and Crew (`crew.call/1`): exactly the desks where `SL1-M1-CAND@1` departs from F-02. Every other DP kind is owned by its default, and `defer` is masked for all arms.
  - **Action sets after the legal mask:**
    - RFQ, at most 4: list rate, C3 + markup, band ceiling, or decline (decline only on unserved lanes).
    - Car, at most 4: a car from the union of the two nearest by location and the two nearest by time-to-place, or decline when none can arrive in the window.
    - Crew, at most 2: the first two qualified employees, or hold plus raise `crew.hos_risk/1`.
  - **Horizon and terminal rule.** 7 days, ending in one close. `TV_H` uses §28.4 continuation with `F-02-handover@v` for `H_ext` = 28 days.
  - **Scorer.** §28's: requirement atoms decide acceptance, including `safety.hazard_noninferior` against the paired F-02, and `EV_H` ranks.
  - **Budget.** The a-priori bound is 4² · 4⁶ · 2⁷ = 8,388,608 ≤ 10⁷ before symmetry reduction. Memoization on the canonical state digest, a wall-clock cap, and `Unresolved` addresses kept in the denominator.
  - **Optimum semantics.** The optimum is the perfect-information ceiling per address, consistent with F-03 being omniscient. It is not the optimal policy under uncertainty.
  - **Same-action-space assertion.** Each arm's realized actions must lie in the frozen sets. A second check asserts that F-02's realized trajectory digest equals its enumerated leaf.
  - **Controls and fixtures.** The null control is F-02 against itself. A micro known-answer fixture of 64 trajectories is hand-computed.
  - **Addresses and reopen trigger.** M1 uses ≥ 32 sealed mini addresses. The original e2e condition is now a reopen trigger before GATE-AGENT-2.
  - **Status.** The OPEN-GEN-4 row is marked resolved, with a "was" note. GATE-GEN-SHORTLINE points to the frozen mini.
  - **For I6.** The §14 bead that files the resolution should cite this subsection and precede BD-0170.
- **Hazard cards: λ0 and θ sealed per family.**
  - **Types.** D4 §14.3 gains `HazardCardCommitment`, `HazardCard` and `HazardSourceCard`, plus `FamilyManifest.hazard_card`.
  - **Draw.** In the new D4 §14.4 "Hazard cards" subsection, the evaluator draws λ0 and θ once per family version, at seal time, from a public registered hyperprior. The draw is committed by digest and is `evaluation-only`.
  - **Hyperprior (DESIGN).** log λ0_k ~ Normal(log a_k, 0.5), where a_k is anchored to admitted FRA aggregates; the anchor magnitudes are HYPOTHESIS until Waybill admits them. θ is sign-constrained, ~ HalfNormal(1) on standardized covariates.
  - **Per family:**
    - `gen:shortline/v1` has its own card.
    - `gen:shortline-mini/v1` inherits that card by digest.
    - The Twin-A and Twin-B generators share one card.
    - Disruption generators inherit the base family's card.
    - Qualification rotations get a fresh card, retired with the family.
    - Discovery recipes get an inspectable card.
    - Inference-only families have `None`, and Arena refuses a hazard requirement on them.
  - **Variants.** The ARH-09 variants (×0.5 and ×2 on λ0 and θ, plus one latent-condition variant) are derived deterministically before intake, each with its own digest.
  - **Why the values are not in the plan.** Publishing them would let a policy fit the scorer (ARH-20).

## 7. Notes for other integrators and owners (not edited by me)

- **D10b / I6 (§45 beads):**
  - **BD-0031** (files GATE-SRC-FREEZE): its closure needs BD-0010 (PO-SRC-4), BD-0026 and BD-0029.
  - **BD-0029:**
    - it is the M0 PO-SRC-11 proof, at contract scope: WP-05 reference store, Waybill reference reader, and racing successors plus interrupted publication;
    - it needs BD-0024 upstream, if that is not already wired.
  - **BD-0025** gains the release-set head compare-and-set transition.
  - **BD-0073** depends on BD-0029 and is the M1 shipped-path proof on BD-0044/0046. Its acceptance should list racing successors and interrupted publication.
  - **BD-0068** joins the WP-08 reader enrollment receipts.
  - **BD-0074** needs BD-0029 (PO-SRC-2), and **BD-0269** needs BD-0073.
  - **PO-NET proving beads.** Add them for the M0 parts of PO-NET-4, -7, -12, -13, -14 and -15, inside BD-0042's closure. Add them for the M1 parts of PO-NET-7 and -13.
  - **New edge and fixtures:**
    - add the edge BD-0158 ← BD-0084;
    - BD-0175 gains the yard-digest mutation;
    - BD-0162 gains the scoped-outcome fixture and the 1/3 weight known answer;
    - BD-0189 gains coverage cases at 0.70 and 0.58, and an underpowered ShareAlike case paired with a passing Open case;
    - BD-0188 (or the §21 holdout bead) gains the D-4 co-filing and copied-EIS fixtures;
    - BD-0033 gains covered-period persistence (B-4);
    - BD-0077/0079 gain the B-6 audit cases.
  - **BD-0219 and BD-0221.** BD-0219's acceptance should evaluate the GATE-INF-SYN criteria rather than "rehearsal recorded"; BD-0221 is unchanged.
  - **KILL-INF-3** is filed by the WP-56 bead that files GATE-INF-H2H.
  - **OPEN-GEN-4.** Add a §14 bead that files the D4 §14.4 mini resolution, upstream of BD-0170.
- **I6 (§40 register):** mirror the owner rows for GATE-SRC-FREEZE, GATE-SRC-MIRROR, GATE-NET-CARRIER, GATE-NET-REPLAY, GATE-NET-PT, GATE-INF-SIDING and GATE-INF-SYN. Mirror KILL-SRC-1 (line 14670), KILL-INF-2 and KILL-INF-3 the same way.
- **I5 (D8):**
  - D4 §14.4 now holds the mini fields and the hazard-card sealing that §27.10 and §28.3 point to.
  - The mini scorer uses `safety.hazard_noninferior` against the paired F-02 on the same address. If §28 intends a different margin m for the mini, §28 should state it.
- **D9 / I-D9:** none this round.

## 8. Verification record and unverified items

### Verified this round, used in the text
- **49 CFR §234.401 and §234.405(b):** govinfo, 2025 annual edition, read 2026-11-28. This source covers primary-railroad assignment and separate-track submissions.
- **49 CFR §1250.2(a)(1)–(2):** govinfo, 2025 annual edition. This source defines train speed as line-haul train-miles over train-hours, and terminal dwell for the system and the 10 largest terminals, excluding run-through cars.
- **UP EP 724 methodology:** the STB-hosted PDF. It says: "Effective December 2, 2019 …", "starting reporting week of December 11, 2019", and excludes run-through, stored, bad-ordered and MOW cars.
- **49 CFR §225.23(c):** govinfo, 2025 annual edition. In joint operations, the track-maintaining railroad and any other railroad directly involved each file Form 54.
- **CTA s.111:** laws-lois.justice.gc.ca, current to 2026-11-12. It gives the definition of "interchange".
- **BTS Border Crossing Entry Data (`keg4-3bc2`):** a Socrata grouped query and the dataset metadata, read 2026-11-28. Findings:
  - eight measures, all last observed in 2026-10;
  - Trains 30,437 rows and Train Passengers 29,778;
  - no container measure;
  - `PUBLIC_DOMAIN`, attribution DHS CBP;
  - the description covers inbound only: "CBP does not collect comparable data on outbound crossings".
- **Arithmetic:**
  - B-3 weights: 1/4, 1/4, 1/2 restored to 1/3 each.
  - B-4 dwell: 16⅔ h against 15 h.
  - HC-4 check: 1,440 × 0.65 / 30 − 8 = 23.2 min, which at 40 mph is 15.5 mi.
  - Mini bound: 4² · 4⁶ · 2⁷ = 8,388,608.
  - Micro fixture: 4 · 4 · 2² = 64.

### Not verified (labelled accordingly)
- FRA Highway-Rail Crossing Inventory Guide (Part I items 1 and 7–8, Part II item 1.E, Appendix C) returned HTTP 403, so the claims are labelled HYPOTHESIS (B-1).
- FRA Guide for Preparing Accident/Incident Reports, chapter 7, item 23, returned HTTP 403, so the claim is labelled HYPOTHESIS (D-4).
- The BTS definitions page returned 403 for three claims: crew counted in train passengers, multiple facilities per port, and the historical loaded/empty rail-container table. All three are HYPOTHESIS (F-7).
- The CTA "what we heard" consultation report failed TLS verification on every direct fetch. Its straight-line radius reading is FACT [V-S], confirmed through a search index only (B-5).
- eCFR redirected to an unblock page. I used govinfo instead and made no workaround. web.archive.org is blocked for the fetch tool.
- Joint-stack priors (D3 §13.9 J) and hazard hyperpriors (D4 §14.4) are registered DESIGN defaults, not measured values. The hazard anchors a_k are HYPOTHESIS until they are admitted.
- That the mini world fits within the enumeration budget is guaranteed by the a-priori product bound. Its wall-clock cost is untested.

## 9. Process notes
- Small helper scripts are in the session scratchpad: `ponet.py`, `s13a.py`…`s13f.py`, `d4a.py`…`d4d.py`, `dn.py` and `tblchk.py`. None was deleted. Each is a few KB.
- Nothing was downloaded, beyond the HTML/JSON pages and one small methodology PDF the fetch tool read. No archive and no large file was fetched. No request used spoofed headers. Every refusal is recorded above.
- A table-integrity check (cell counts per row) passes on both files after the edits.
