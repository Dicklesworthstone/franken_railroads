# Round 4 integration log, I1 (D1 Part 0, Part I and Appendix A; D2 Part II Gauge)

Integrator I1, 2026-11-28. Inputs: `R4_review_A.md` items 1–8, `R4_review_F.md` items 9 and 11 (Appendix A hunks only), `R3_carryover.md` rows for D1 and D2, `R3_validation_fresh_eyes.md` (coordinator items 1–3), `VALIDATION_round3.md`. Binding: PLAN_SPINE, B8, MOR_FOLD_IN (MF-1…18), INTEGRATION_DECISIONS (ID-1…57). Files edited (Edit tool only): `planning/drafts/D1_part0_partI.md` and `planning/drafts/D2_partII_gauge.md`. No other file was modified. No file was deleted.

## 1. Review items

| Review | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| A | 1 Producer licence scope vs query cut | Wholeheartedly agree | D2 §6.3: the `EvidenceCutId` paragraph now speaks of the "eligible input set", and a closing sentence separates the query limit from LIC-3 taint. `ResolvedCut.could_read` → `eligible`, and the `lane_ceiling` comment reads "restriction for this query, never permission to open a store". D2 §8.2: `Provenance` gains `producer_access`, the `cut` comment is rewritten, and the DESIGN paragraph now describes three sets (the old two-set text was replaced, not appended to). D2 §6.6 PO-EPI-2 and §8.5 PO-EPI-10: "could-read scope" wording replaced. PO-EPI-10 gains the Open-only vs ShareAlike-capability producer-access fixture (BD-0023 proves PO-EPI-10). | LIC-3 attaches to the producing session's capabilities. The query cut is narrower (D3:75, 470, 955: "an authorized query slice is never a basis for reducing taint"). The old D2 text let the cut's digest stand for both. The fixture went into the PO row, not the DESIGN prose, so the obligation is tested where it is registered. |
| A | 2 One durable, retryable roster slot | Wholeheartedly agree (design). The diff's deletions were not taken. | D2 §10.2: new `ForecastSlotRef(ContentHash)` and `ForecastRequest.slot`. Two new DESIGN paragraphs cover roster slots and the test-port / live-adapter split (BD-0022 test port, §33 store adapter, BD-0159 native adapter before BD-0270). The `admit` comment now states the slot retry and conflict rule. PO-EPI-13 gains the roster-slot fixtures (identical vs different payload race, lost acknowledgement, post-start retry, late-resolving prediction bytes). | Two timely registrations for one roster item were otherwise both valid. The diff deleted the `admit`/`close` comments and the "Why" paragraph. I kept them: they carry "mirror substitution and ex post cleanup" and the close-retry rule. The reviewer's sentence on what the anchor proves was merged into "Why". The existing "identical bytes at different anchors" fixture stays compatible: different anchors now occur only at different slots. |
| A | 3 Structural non-identification vs limited data | Wholeheartedly agree | D2 §7.3: the `Unidentified` row is now "same joint observation law at the registered support" (was "equal or indistinguishable likelihood"). The `frr-recon::ident` paragraph was rewritten to cover the full-law equivalence test, near-null search as a nominator only, sample range → `Partial`, unfinished search → `Unresolved`, and the three repairs. Crosswalk `Partial` and `Unresolved` rows were widened to match. PO-EPI-6 gains the Normal(θ, 1), θ ∈ {−1, +1} sample-tie control (BD-0157). D1 App. A.2 "Identifiability check" row aligned. | The math checks out: equal likelihood at y = 0, distinct laws N(−1, 1) and N(1, 1), range width 2 > tolerance, so `Partial`. This sharpens B8/C-B4-01's "indistinguishable" and reverses nothing: §21.3/§21.4 step 4 already reserve `Unidentified` for structural ambiguity. The reviewer's Rothenberg URL returned HTTP 404, so the citation uses the Econometric Society record (Econometrica 39(3):577–591). |
| A | 4 Counting basis before aggregation | Wholeheartedly agree | D2 §8.3: the support-and-arithmetic guard row was rewritten (counting basis; extensive reducers prove disjointness; ratio reducers divide sums once; native-scope fallback). D2 §10.2: the recipe paragraph gains counted object, deduplication key and the three continental estimands, merged into the existing paragraph rather than added as a new one. New known-answer row "US — EP 724 train speed" (FACT 49 CFR §1250.2(a)(1)). New cross-border fixture paragraph (100 t; 8,000 / 12,000 / 5,000 / 25,000 t-km; PO-EPI-10 and PO-EPI-8). D1 App. A.1 "Velocity" row now gives the formula. | Verified on GovInfo CFR 2025 §1250.2 XML: speed is "dividing total train-miles by total hours operated", for line-haul movements between terminals. Arithmetic: 200/7 = 28.57; arithmetic mean 35; time-weighted harmonic 7/(2/50 + 5/20) = 700/29 = 24.14. D3:1156 still says "time-weighted harmonic", a real contradiction (handed to I2). eCFR refused automated access (302 to unblock.federalregister.gov), so GovInfo was used. The StatCan and ATTRAPI facts the reviewer cites were already FACT rows in D2 §10.2 (round 3). |
| A | 5 Seasonal comparator and the actual skill threshold | Wholeheartedly agree | D2 §10.2: the "Store the as-issued…" paragraph was rewritten. It defines the canonical seasonal-naive comparator (frozen correspondence table; empirical signed-seasonal-error distribution, labelled a DESIGN choice) and the missing-comparator disposition. Both arms share population, origin, horizon and resolution contract and keep their own cuts where roles differ. D2 §10.5: the `GATE-YC-PROSP-01` paragraph now states the contrast mean(0.90·baseline − candidate CRPS) ≥ 0 at the lower bound, the coverage interval wholly inside [0.72, 0.88], fixed vs sequential design (GATE-EPI-6 for sequential only), and MF-11. PO-EPI-14 gains the 0.95-vs-1 and comparator controls (BD-0188). | Skill ≥ 0.10 ⇔ 0.9·L_b − L_c ≥ 0 for L_b > 0. 0.95 vs 1 is skill 0.05, which fails. The old "same target and evidence cut" was impossible when method-specific roles differ, because `EvidenceCutId` includes the role plan. The new wording keeps the same origin and population. |
| A | 6 Two-sided guard-cache reuse | Wholeheartedly agree | D2 §8.6: `GuardWitness.expires` → `stable_during: Option<Bounds<UtcMillis>>`. D2 §8.2: the cache paragraph was rewritten (stability-interval intersection, refusals and unknown-horizon guards fresh, `UseAssessment` rebuilt with the actual instant on a hit). The "Why" paragraph was rewritten to keep the old rationale and add the activation and reverse-order cases. The `UseAssessment.witnesses` comment was updated. PO-EPI-10 elapsed-time fixtures gain activation, reverse order and a point-only guard. | An upper expiry bound alone lets a success assessed after a grant starts be reused for an earlier instant. The diff's fixtures were placed in PO-EPI-10 (their owner row) and not in "Why". `Bounds`/`Bound` already exist in §8.6. No other draft references `GuardWitness::expires` (grep). |
| A | 7 Siding counterfactuals | Somewhat agree | D1 §1.3(a): new paragraph with the siding-only arithmetic (15.125 and 24.000 train-hours/day; 8.875 h = $13,312.50; break-even $27,312.50; −$2,312.50 at $25,000; 6.25 h saving vs today screens the bundle only; four arms; comparator-swap fixture). The HYPOTHESIS paragraph was rewritten. D1 §5 NS-10: the siding bullet now gives the four-arm comparison. | Verified with §22.5's curve W = 0.25·ρ/(1 − ρ) at μ = 30. The arithmetic is right. I did not take "a convex aggregate delay-cost curve implies that the incremental rate *can* exceed the starting average": with convex delay that is zero at zero traffic, secant slopes increase, so the incremental rate is *at least* the starting average. That ordering is robust, and the old text rightly called it robust. The text now says exactly that, and labels the size of URCS's error and any quote's profitability HYPOTHESIS. |
| A | 8 Public-data bet and its fallback | Somewhat agree | D1 abstract: no movement *or safety-critical* effect type; R3 drafts through a named human approval path (verified D8:1435, 1572); per-receipt-scope qualification; `no-claim` until binding inputs and outcomes qualify; "eligible" sampled episodes. D1 §0.4 item 5: adds "ask for the decision-relevant functional and report the support the evidence warrants" and states that the null-space or feasible-perturbation check sets resolution independently of the requested grid. D1 §2 BET-1: falsifier counts a > ½ rule on a functional × support roster that §21 freezes before M2 scoring, with unresolved cases reported separately. Fallback applies each owner disposition per scope (KILL-YC-3, KILL-YC-4 including density class; OD-05 density classes on eligible scopes; evidence-gap cards). | Verified D4 §21.9 (KILL-YC-3/4 rows and follow-on paragraph): the old BET-1 fallback "density class only (the KILL-YC-4 fallback)" published what §21 withdraws. I did not rename §0.4 item 5 to "Resolution follows evidence": PLAN_SPINE §7 rule 19 is "Free data identifies functionals, not the field", and BET-1, App. D and B4 use that name. I also kept "Realism is earned functional by functional" in the abstract and added the precision after it. |
| F | 9 Catalog coverage vs admission (App. A.2 hunk) | Wholeheartedly agree | D1 App. A.2 "Evidence role": RolePlan per method version on source × slice × regime, resolved lineage and group closure, mirrors/copies/corrections in their canonical group's partition, coverage cell = discovery aid; § column "§7, §11, §21". D1 §4 GOAL-07 aligned ("a role per source" → roles on source × slice × regime; coverage matrix as discovery aid). | Verified against D3 §11.3 (line 348) and D2 §7.2. The reviewer cited §11.5, which is the Week-0 EP 724 archive; the rule is in §11.3. App. J hunks belong to I2. |
| F | 11 CROR clearances vs work protection (App. A.1 hunks) | Wholeheartedly agree | D1 App. A.1 CROR row: publisher edition page read (title "October 27, 2026 version", "In effect: November 17, 2026", page modified 2026-11-17), FACT replaces FACT[U]; Rule Book pins edition and optional-rule adoption. Track possession: reservation vs protection witness kept separate; TOP (rules 849–864) is one mechanism; rule 803 lists protection by territory (clearance, rules 841, 842, 94, special instructions); § column "§18, §26". Track warrant / OCS: rule 301 (special instructions designate OCS territory), rule 302 (clearance before fouling or entering, except within cautionary limits); simulation inputs; § column "§15, §26". | Read tc.canada.ca edition page and the OCS (301–315) and track-unit protection (801–803) section pages on 2026-11-28. No refusal. The 2 MB PDF was not needed. The SRC-CA-013 row (App. J) belongs to I2. |

## 2. Proposed changes to binding decisions

None. No adopted item reverses PLAN_SPINE, B8, an MF or an ID ruling:
- A3 sharpens C-B4-01's "indistinguishable" and does not reverse it.
- A8 keeps BET-1 as B8 adjudicated it (B4 H-003, CP amended) and only fixes the counting unit and the fallback, which now matches D4 §21.
- A5 keeps MF-11.

## 3. Held blocks adopted (CO3-9)

- **GATE-EPI-2** (D10a §40.3 held "Condition"): **fully adopted** into D2 §7.5. The adopted text names the F-ID-1, F-ID-2 and F-ID-3 structural counterexamples (defined in D3 §13), the role and lane mutations, the receipt's usable holdout denominators and the regime sampled, and the When "first at the M2 holdouts". I6 can reduce the index cell to "owner row".
- **GATE-EPI-4** (D10a §40.3 held "Fail"): **fully adopted** into D2 §9.4 ("Fail: the card uses marginal inputs with a flip margin"). I6 can reduce the index cell to "owner row".

## 4. R3 carry-over

| Row | Status | What changed |
|---|---|---|
| CO3-6 | Done | D5 §20.4 now carries the passenger date 2024-11-25 (checked). D1 App. A.1 HOS, Deadhead and Limbo time now define and point to §20.4 and E.13. Before cutting, every dropped fact was checked present in D5 §20.3–§20.4, PO-CREW-4, T-KERN-14 and D9 PO-DET-2: US-A1…US-E clauses; FRA §V.D.1 reading; 14.5 / 2.5 / 2.5 h; the literal-trigger sensitivity (BD-0094); s. 3.1; s. 7.7 (which §20.4 states more precisely, with the 08:00 branch the glossary lacked); ss. 7.4, 7.11, 8.1–8.3; all effective dates; ID-10. The LII 21103 and FRA URLs exist in D5 only inside a drafter comment, which assembly strips, so they stay in the glossary rows. Dropped as round-history only: "B2's model had both errors". |
| CO3-7 / CO3-op-4 | Done | The glossary had no rows using shipper, carrier or interchange key names (grep). Added one A.2 pointer row, "Commercial keys", with the canonical names from D7 §22.3's identity table (`PartyId`, `ShipperSiteId`, `RailroadId` + `CarrierBinding` with `CarrierId` retired, `RfqId`, `QuoteRef`, `ShipmentId`, `ChargeId`, `InterchangeId`, `HandoffLineageId`, `HandoffAttemptId`, `InterchangeAgreementId`, `SettlementId`, `SettlementDigest`) and the older names it maps. D2 uses only `PartnerId` (partner scope, not in the CO3-op-4 list). |
| CO3-9 (1) | Done | See §3. |
| CO3-9 (2) | Done | BET-8 "If falsified" now follows D7 §22.15 KILL-ECON-3 (D7:729): suspend the qualification; admitted public evidence packs and reproducible workpapers stay at declared scope (MF-10); development moves to the synthetic billing-audit task and M3 interchange. The withdrawn text is kept as a "was" note. |
| CO3-9 (3) | Done | BET-9 Recorded-by cites `KILL-KERN-CONT` as register-owned in §40.3 until §15 adopts it. D5 does not contain it yet (grep 2026-11-28). When I3 adopts it, the pointer becomes "(§15)". |
| CO3-9 (4) | Done | BET-3 (KILL-AGENT-LLMOPS judged at GATE-PROGRAM-M3), BET-6 and BET-8 (KILL-ECON-3 judged and NS-3 scored there) cite `GATE-PROGRAM-M3` (§43.8). D1 §2 does not claim ownership. |
| CO3-9 (5) | Done | D2 type lint: 4 non-opaque / 80 opaque → **0 non-opaque / 80 opaque**. D1: 0 / 0. See Validation item 1. |
| CO3-op-6 | Done | D2 dates no LRSF amendment to July 2025 (grep). D1 §1.1 Mexico row, App. A.1 ARTF/ATTRAPI row and LRSF row now state that the decree's LRSF provisions took effect on 2026-01-13 with the ATTRAPI creation decree (transitorio Primero; D7 §26.3 rows at D7:2341–2342, SIDOF 5778237). |

## 5. Validation items

1. **Undefined types (fresh-eyes §45.7 / §1.7 item 6; coordinator item 1).** Rerun of I6's rule-16 lint with a copied script (`scratchpad/i1r4_tylint.py`) gives D2 0 non-opaque and 80 opaque. The fixes:
   - **Renamed to owner names.** `Lane` → `LicenceLane` and `TaintSet` → `Taint`. D3 §11.3 defines both; it never defined the old names. Its comment says `Taint` is B4's `TaintSet`.
   - **Repointed.** `AttributionSet` now points to D9 §37.3, which defines it. It was indexed under §11, which does not.
   - **Defined in §8.6.** `SimCursor`, `DeliveryCursor` and `ReleaseStamp` are now `frr-core` wire values whose fields name their owners' definitions: §15.4 `Tick` and `Frontier`; §27.8 `BeliefRev` and `WorldGeneration`. No draft defined them. D2:107 had claimed §35.2 did, which was wrong.
   - **Pointers checked.** Every §8.6 owner row was checked, and the Note column now records what each owner actually defines. Owners without definitions are handed off in §6. The 80 opaque references remain by §8.6's convention: an opaque, versioned wire value that Gauge resolves through `EvidenceRead`.
2. **δ/κ authority (coordinator item 2).** The D2 §7.3 crosswalk now:
   - defines δ as `PriorDiagnostics.variance_contraction`, the variance reduction 1 − σ²_post/σ²_prior (consistent with D4 §21.4 step 5);
   - defines κ as the SD ratio σ_post/σ_prior = √(1 − δ);
   - requires a threshold to name which one it reads;
   - states that this crosswalk is the authority that §21.4 and App. E.6 cite.

   For completeness, the crosswalk also gains two cases: `Partial` now covers sample-compatible ranges (A3), and a "—" row for a rule-implied `Bounded` (§7.4), which is not a verdict. §21's `IdentifiabilityVerdict` and D4:826–828's comment already match the crosswalk. Worked values were checked: δ = 0.9801/1.01 = 0.97040 and κ = √0.0296 = 0.1721.
3. **Lean edits (coordinator item 3).** Only review, carry-over and validation items were applied. Each changed paragraph replaces its predecessor, and old wording survives only as one-line "was …" notes. The diffs' fixtures went into existing PO rows, not new prose. No new gate, PO, kill, OPEN or GB IDs. The one new type name is `ForecastSlotRef`.
4. **Fresh-eyes §5.** The report judges Parts 0–II close to steady state. It raises no other D1/D2 item: its lines 75–76, 252, 435, 463 and 550 are covered by items 1–2 here or belong to E.6 (I6).
5. **VALIDATION_round3.** No residuals fall in D1/D2:
   - The 22 "reconcil*" lines are in other parts.
   - My ID-40 grep after the edits shows every D1/D2 use is partner-record or bookkeeping (D1:492, 496, 1157, 1400, 1414, 1454; D2 GATE-EPI-7, §8.3, §10.5).
   - No D1/D2 section over 20 lines lacks a label.
   - The MULTI-DEF entry (T-ECON-13) is not mine.

## 6. Hand-offs to other owners

- **I2 (D3, D4)**
  - D3:1156 (§12 interfaces, §21 row): "speed intensive (time-weighted harmonic)" → a ratio of sums, train-miles ÷ hours, consuming D2 §8.3 and the §10.2 EP 724 train-speed fixture (A4).
  - D3 §11: types for the visibility relation, the availability witness and the series segment, which `VisibilityRelationRef`, `AvailabilityWitnessRef` and `SeriesSegmentRef` address. Optionally cite `Provenance.producer_access` beside D3:955's LIC-3 sentence.
  - BD-0029's schema-freeze fixture should exercise producer access against the real read adapters (A1).
  - D3 §12.5: name or define what `NetSpanVersionRef`, `SpanSetVersionRef` and `LayerObjectVersionRef` address. §12.5 has `SpanRef`, `ValidSpan` and `LinkVersionRef`; tell I1 if D2 should use those instead.
  - D3 App. J: F9's coverage legend, the geometry, ownership and admission-check rows, and F11's SRC-CA-013 row (edition page title "October 27, 2026 version", in effect 2026-11-17, read 2026-11-28).
  - D4 §14.3: the scenario-spec and scenario-object types (`WorldSpec`/`SealedWorld` exist).
  - D4 §21.4 step 4 and §21.3: adopt the structural vs sample-range vs unfinished-search distinction (A3). Also define the qualification and validity-domain objects.
  - D4 §21.9 GATE-YC-PROSP-01 row: GATE-EPI-6 applies only to sequential plans, and the row should consume D2 §10.5's contrast and coverage disposition (A5).
  - §21: freeze BET-1's M2 functional × support roster (A8).
  - D4:670 cites "§7.3" for roles; Gauge's role rule is §7.2.
- **I3 (D5, D6)**
  - D5 §15: on adopting KILL-KERN-CONT (CO3-11), tell I1 so that BET-9's pointer becomes §15.
  - D6 §18.3: the object `AssetVersionRef` addresses.
  - Noted, not mine: D5:205 `pub type Tick = i64` vs D9:33 `pub struct Tick(i64)`.
- **I4 (D7)**
  - §22.5 "What C3 recommends instead" and §25 should add the siding-only counterfactual (15.125 vs 24.000 train-h/day; break-even $27,312.50) and the four-arm comparator-swap fixture (A7).
- **I5 (D8)**
  - Confirm `DeliveryCursor { principal, generation: WorldGeneration, revision: BeliefRev }` as the MF-2 delivery position (§27.8), and define the `ActorObjectRef` target.
  - §29: define `PrincipalId` (used but undefined) and the objects of `AccessScopeRef`, `AttestationRef`, `PermissionRevisionRef` and `OwnerRef`.
- **I6 (D9, D10a, D10b)**
  - D10a §40.3: reduce the GATE-EPI-2 and GATE-EPI-4 cells to "owner row" (§3). The GATE-YC-PROSP-01 held text should reflect "GATE-EPI-6 for sequential plans only" (A5).
  - D10b §45 beads:
    - BD-0159 to depend on BD-0046 and exercise the roster-slot transition on the native adapter before BD-0270 (A2);
    - BD-0022 row to name the roster slot and test port;
    - BD-0023 to cover the producer-access, counting-basis and guard-interval fixtures (PO-EPI-10);
    - BD-0157 the sample-tie control (PO-EPI-6);
    - BD-0188 the skill-threshold and comparator controls (PO-EPI-14).
  - D10b App. E.6: cite D2 §7.3's crosswalk for δ/κ and the A3 three-way distinction when repointing to §21.4.
  - D9 §35.1/§35.2: register `SimCursor`, `DeliveryCursor` and `ReleaseStamp` as `frr-core` wire values. Decide how `frr-claim` obtains `LicenceLane` and `Taint`: either they move to `frr-core` as wire types, or the topology registry admits the edge (§8.2 says `frr-claim` imports no owner-subsystem type).

## 7. Could not verify

- **Rothenberg URL.** The reviewer's link (pages.stern.nyu.edu, Rothenberg_id_Econometrica_71.pdf) returned HTTP 404. I cite the Econometric Society record found by search (Econometrica 39(3):577–591). The full text was not read. The definition of observational equivalence (same distribution of observables) rests on standard references and secondary summaries.
- **eCFR §1250.2.** The fetch redirected to `unblock.federalregister.gov` (302). This was not worked around; GovInfo's 2025 edition was used instead.
- **CROR PDF.** The edition PDF (2 MB) was not fetched. Rule texts were read from the publisher's HTML section pages.
- **Mexican sources.** The reviewer's datos.gob.mx and StatCan citations were not re-read. D2 §10.2 already holds the relevant FACTs from round 3, and the monthly ATTRAPI CSV and dictionary remain unseen, as D2 already says.

## 8. Structural versus polish

Estimate, by changed text volume:
- **D2:** about 70% structural. A1, A2, A5 and A6 change data contracts or semantics (three-set provenance, roster slots, comparator and gate statistic, two-sided cache interval). A3 changes a verdict's meaning, A4 changes the reducer contract, and three wire types were defined. About 30% is pointer, index and consistency text: the type-index notes, the δ/κ crosswalk and the held gate text.
- **D1:** about 35% structural (BET-1 falsifier and fallback, BET-8 fallback, the §1.3(a) counterfactual) and about 65% polish and consistency (abstract, §0.4, GOAL-07, glossary rows, LRSF dates, gate citations).
- **Combined:** roughly 55% structural, 45% polish.

The structural share sits almost entirely in Gauge contracts that the reviews showed were ambiguous. Part 0 and Part I changes are marginal, consistent with the fresh-eyes steady-state judgment.
