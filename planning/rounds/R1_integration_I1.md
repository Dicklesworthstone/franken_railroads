# Round 1 integration log: integrator I1

- **Date:** 2026-11-27.
- **Assignment:** `INT1_I1.md`.
- **Files edited:** only these two, both with the Edit tool or exact-match replacement scripts:
  - `planning/drafts/D1_part0_partI.md`: title block, Part 0, Part I and Appendix A.
  - `planning/drafts/D2_partII_gauge.md`: Part II, Gauge §6–§10.
- **Reviews read in full:** `R1_review_A.md` (13 items) and `R1_review_F.md` (15 items). For Review F, only the parts that target Appendix A are in scope: item 4's EP 787 part, item 13's Set-function row and item 14's glossary rows.
- **Binding context read:**
  - `PLAN_SPINE.md`;
  - B8;
  - `MOR_FOLD_IN.md` (MF-1…MF-18);
  - `INTEGRATION_DECISIONS.md` (ID-1…ID-49).
- **Nothing was deleted:** no section and no file.
- **Section references:** all references below are to sections, because the line numbers have moved.

## 1. Review items in scope

| Review | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| A | 1 Freeze per-principal availability at M0 | Wholeheartedly agree | **D2 §6.3:**<br>• Query-meaning paragraph rewritten.<br>• New visibility-relation paragraph.<br>• `AsOf.actor_delivery` replaced by `information: InformationCut`, with variants `TwinRecord`, `PublicHindcast { archive, availability }` and `Actor { principal, visibility, delivery }`.<br>• An opaque-reference note.<br>**D2 §6.6:** PO-EPI-1 and PO-EPI-2 extended in place with the evidence-cut and delivery fixtures. | MF-2 requires this before the M0 schema freeze. Round 0's optional delivery cursor let a caller fake an actor replay.<br>I named it the "evidence cut" to match §11, which the D3 integrator had already updated (PO-SRC-10, GATE-SRC-FREEZE, `reconstructed_first_known`).<br>I added an availability witness to `PublicHindcast`, which makes the reviewer's own text enforceable.<br>I extended the two PO rows instead of creating the reviewer's compound row "`PO-EPI-1` / `PO-EPI-2` cut fixtures"; see §2. |
| A | 2 Immutable Claims, use-time assessments, dependency boundary | Wholeheartedly agree | **D2 §8.2:**<br>• Dependency-boundary paragraph: opaque IDs, `EvidenceRead` ports, §35.2.<br>• Claim-field comments marking issuance-time assessments, plus a new `checks: Vec<CheckReceiptRef>` field.<br>• Immutable-body and use-time paragraph.<br>• Cache paragraph; the benchmark is HYPOTHESIS until measured.<br>• `ClaimUse.cut`.<br>• New `UseAssessment` sketch.<br>**D2 §6.5:**<br>• `effect: EffectEnvelope` removed from `GaugeEnvelope`, with a comment that Cab composes it (§31.5).<br>• Prose clarified.<br>**D2 §8.5:** PO-EPI-10 extended with the suspend-and-retry test, cached-vs-uncached agreement and a reverse-edge Cargo check. | §35.2 allows `frr-authz → frr-claim` and not the reverse, so embedding `EffectEnvelope` inverted the DAG.<br>A hash-identified body containing mutable freshness, redaction and qualification would change history under one ID. |
| A | 3 Stable forecast target, exactly-once resolution | Wholeheartedly agree | **D2 §7.2:** rolling-origin paragraph (lineage-group disjointness over concrete slices).<br>**D2 §10.2:**<br>• `target: ForecastTarget`.<br>• New `ForecastTarget { estimand, support, series_segment }`.<br>• Resolution and idempotency paragraph.<br>**D2 §10.5:** PO-EPI-14 extended. | A `ScopeKey` target forces a guess at the future vintage.<br>I verified the STB facts that Reviews A and F cite (CSX outage on 2026-10-27, CPKC and UP restatements) on the STB Rail Service Data page and labelled them FACT. |
| A | 4 Enough independent evidence before promotion | Wholeheartedly agree | **D2 §10.3:** roster, issuance and abstention paragraph.<br>**D2 §10.4:** race-direction paragraph (gain vs withdrawal nulls).<br>**D2 §10.5:**<br>• M2 paragraph rewritten around `GATE-YC-PROSP-01`, with 26 weeks as an enrollment TARGET and a dependence-adjusted count (MF-11).<br>• GATE-EPI-6 note added.<br>• A-EPI-5 cites MF-11.<br>**D1 BET-1:** roster-coverage clause. | Arithmetic checked: √(0.8·0.2/26) ≈ 0.078.<br>MF-11 binds. |
| A | 5 Uncertainty that changes what the agent does | Wholeheartedly agree | **D1 NS-2:**<br>• After text.<br>• Measurement: certificate vs sample, a planted reversal, core-seconds.<br>• TARGET: certified / sampled / evidence-gap card.<br>**D2 §9.2:** EVSI only when admissible; a probability-free path otherwise.<br>**D2 §9.3:**<br>• `DrawKey`.<br>• New DecisionCard robustness-witness paragraph.<br>**D1 BET-9:** robust ordering defined. | A sample can refute but not certify an ordering.<br>§9.3's own UU contract allows a probability-free flip margin, so EVSI cannot always be computed.<br>ID-46 (`DrawKey`) and ID-44 bind. |
| A | 6 Correct BET-4's comparator; C3 earns its cost | Somewhat agree | **D1 §1.3(a):** the separate $14,000 C2 direct cost is labelled, and the $76,625 total and −$51,625 contribution are shown.<br>**D1 BET-4** rewritten:<br>• comparator C2 or a bounded approximation; URCS as a separate comparator;<br>• frozen strata, weights and regret tolerance; the 2% flip rate as a diagnostic;<br>• plan IDs;<br>• fallbacks that keep B5's content.<br>**D1 NS-10:** decision-evidence bullet (fixed budget or sequential interval; PO-ECON-8). | Agree:<br>• "C2 plus URCS" contradicted ANTI-05 and DR-5.<br>• A low flip rate alone is weak evidence.<br>• Arithmetic checked: 14,000 + 9,000 → +2,000; 41.75 × 1,500 = 62,625; the total of 76,625 gives −51,625.<br>Only partly adopted:<br>• The reviewer's falsifier cell was not phrased as a falsifier, so I rewrote it as one.<br>• The reviewer said PO-ECON-8 covers C2 and C3, but D7's PO-ECON-8 tests C3 only. I wrote it as C3 (PO-ECON-8) plus C2 (ANTI-05) and ask §22 to extend the PO.<br>• I kept B5's "capital cards drop to screening only" for the CRN kill.<br>• "Paired C3 stays where it changes a material decision" now differs from the `KILL-ECON-1` register text ("drop C3 from pricing"). The §22 and §40 owners must align it. |
| A | 7 Whole-company efficiency; isolate LLM exception value | Wholeheartedly agree | **D1 BET-3** rewritten: `TASK-DISRUPT`, GATE-AGENT-1/3, KILL-AGENT-PLANEX/LLMOPS, M2/M3 split, the paired ablation, a non-inferiority margin and MF-18.<br>**D1 NS-1:** incremental terminal diagnostic, cash and incremental TV, nonfinancial columns, per-desk decision accounting.<br>**D1 NS-9:** the ablation arm, ledger, ceilings vs actual costs, 15% canonical gate and 10% stretch.<br>**D1 BET-11:** `terminal-dominated-incremental`. | I verified the "about 13%" claim against the D8 §30 token table: 3.8×10⁶ / 2.9×10⁷ ≈ 0.13.<br>D8's GATE-AGENT-1 already has the "(b) model increment over Plan + OR exceptions" disposition, so the ablation matches §30. |
| A | 8 Demonstrated non-identifiability vs unfinished search | Wholeheartedly agree | **D2 §7.3:**<br>• `Unidentified` row narrowed.<br>• New `Unresolved` row.<br>• An inconclusive search returns `Unresolved`.<br>• The κ/δ "Why" paragraph corrected (δ ≈ 0.9704, posterior variance ≈ 0.0296, κ ≈ 0.1721).<br>**D2 §7.5:** PO-EPI-6 extended with both diagnostics, a positive control and a forced-Unresolved search.<br>**D2 §8.2:** `KnowledgeState::Unresolved(IdentificationSearchRef)`. | Arithmetic checked: δ = 0.9801/1.01 = 0.97040; κ = √0.02960 = 0.17206.<br>§21's D4 already uses `Unresolved`. |
| A | 9 Three-country rights; report definitions at their scope | Wholeheartedly agree | **D1 §1.1:**<br>• Canada row: applicability, and the RSA's reach to local railways on federal track.<br>• Mexico row: LRSF arts. 7–8; the ATTRAPI succession.<br>• Design consequences grow from two to three; the new one covers one connection with different legal questions per country.<br>**D2 §6.4:** three-country known-answer fixture (extends PO-EPI-3).<br>**D2 §10.2:** StatCan row rewritten as FACT (table title, span, components and measures) plus DESIGN targets (tonnes vs cars; US-received tonnes). | Verified:<br>• LRSF arts. 2 I, I Bis, I Quáter, II, III, VII; 7, 8, 35, 36, 36 Bis, 36 Ter, 40; transitory Segundo (DOF 2025-07-16; last reform DOF 2025-11-14).<br>• CTA s. 127(3)–(4).<br>• The Transport Canada RSA page.<br>• StatCan WDS cube metadata for 23-10-0216: dimensions include "Total traffic received from United States connections" and the measures Number of rail cars, Tonnes, Units and TEU.<br>The CTA rail-overview page could not be fetched (certificate error), so the CTA/TC role split stays FACT[U] (DR:270). |
| A | 10 Separate synthetic realism, inference recovery, policy qualification | Wholeheartedly agree | **D1 §1.4 item 2:** the partner-data value claim is relabelled DESIGN plus HYPOTHESIS (tested under BET-6), with the loss ranking labelled OD-10.<br>**D1 BET-6** rewritten:<br>• CF-04 split;<br>• KS only for comparable continuous marginals; separate statistics for Form 71 and Form 54;<br>• joint-perturbation falsifier;<br>• frozen rank-reversal rule;<br>• KILL-GEN-1, GATE-GEN-COVERAGE, GATE-YC-SYN-01, GATE-ARENA-1.<br>**D1 NS-7:** Form 54 72–88% under GATE-YC-HOLD-01; EIS 70–90% under GATE-YC-HOLD-02; GATE-YC-SYN-01; OD-05. | This is consistent with the KILL-GEN-1 register row ("KS D > 0.15 for a continuous marginal; a pre-registered statistic otherwise") and the HOLD-01/02 bands.<br>I kept Round 0's "Real-network claims wait for partner holdouts (GATE-YC-PARTNER)", which the reviewer's hunk dropped; see §2. |
| A | 11 Prospecting as a dated facility-service evidence product | Wholeheartedly agree | **D1 NS-3:** After text (linked Claims; why a label is unknown; cheapest confirmation step), Measurement (frozen cohort and comparator; dated appends) and TARGET (illustrative precision; GATE-ECON-6; GATE-ECON-10 before lift; MF-10).<br>**D1 BET-8:** parity plus dated decision record; MF-10; distinct scopes; plan IDs. | MF-10 binds.<br>H.2.3 near-conflict "NS-3 precision has no label audit in front of it" is fixed.<br>Round 0's BET-8 called tariff reproduction "known-answer"; it is parity (MF-1). |
| A | 12 Exercise the half-committed settlement in NS-5 | Wholeheartedly agree | **D1 NS-5:**<br>• One-sided-commit scenario: lost acknowledgement, restart, recovery by idempotency key, `OneCommitted`, reviewer path, `Settled` or `Voided`.<br>• Per-jurisdiction denominators; MF-7.<br>• TARGET rewritten, with GATE-FA-1/2/3. | Matches D7 §23.6's states (`OneCommitted … never reported settled`; `Compensated … ends Settled or Voided`). |
| A | 13 Evidence taxonomy and document authority | Wholeheartedly agree | **D1:**<br>• Title block: binding inputs now include MF and ID, same standing.<br>• §0.1 rule 5 (weakest-input closure plus scoped receipt; NL-1).<br>• §0.1 rule 6 (legal floor vs project invariant vs OD-10).<br>• §0.3 rule 4 (owning registries, lint).<br>• §0.3: `TASK-…` row, HARN, collision row.<br>• §0.5 Yard Check row; §0.6 item 6 (ID-1).<br>• §0.7 check-kind table: "Holdout validation", "Partner reconciliation" row, the ID-40 rule, GATE-EPI-7, C116.<br>• NONGOAL-01 basis.<br>**D2:**<br>• §8.3: check-kind paragraph, `CheckReceiptRef` sketch, family table aligned to ID-42, new RC-7xx row, RC-608/609/610 named.<br>• §10.5: truth-signal paragraph.<br>• §7.5 adopts GATE-EPI-7. | ID-1, ID-8, ID-40, ID-42, ID-43 and MF-1 bind.<br>For NONGOAL-01 I merged the reviewer's "binding project invariant" with H.2.3 row 26's split: the legal floor for movement authority (MF-13) and the OD-10 origin of the broader exclusion (MF-14). See §3 for the one interpretive question this raises. |
| F | 4 (Appendix A part) EP 787 distinction | Wholeheartedly agree | **D1 App. A.1:**<br>• New `EP 787` row: final rule effective 2026-06-07, initial reporting 2026-07-08, 49 CFR part 1251, OETA and ISP definitions and exclusions, aggregates only, OPEN-YARD-3.<br>• `Spot / pull` row rewritten. | Verified in the Federal Register final rule (FR 2026-05-08, doc 2026-09189).<br>Citing the rule directly satisfies ID-32 ("cite the STB docket directly"); OPEN-YARD-3 stays for carrier methodology. |
| F | 13 (Appendix A part) Set function | Wholeheartedly agree | **D1 App. A.2:** `Set function (capital)` row: incremental V with V(∅) = 0; disjoint A and B; same scenario and base. | The interaction formula is only meaningful for disjoint sets on a normalized V. |
| F | 14a Deadhead | Wholeheartedly agree | **D1 App. A.1:** `Deadhead` row rewritten (US 21103(b)(4), (a)(1), (c)(1); Canada; Mexico per ID-10). | Verified in 49 USC 21103 (Cornell LII) and the Transport Canada Duty and Rest Period Rules.<br>Round 0's "off duty, to or from" was wrong for US deadhead *to* an assignment. |
| F | 14b HOS | Somewhat agree | **D1 App. A.1:** `HOS` row rewritten: actual-duty checking; the US (a)(1)–(4) and (c)(1)–(4) counters; Canada's Parts A/B/C dates; OPEN-CREW-MX per ID-10; ID-28. | I adopted the counter structure.<br>I did not adopt "phased in as stated by the instrument": the dates are verified at Transport Canada, so the row states them (Parts A, B except s.5, and C: 2023-05-25 freight and 2024-11-25 passenger; Part B s.5: 2022-11-25; Part D: 2021-11-25). |
| F | 14c Interswitching (CA) | Somewhat agree | **D1 App. A.1:** `Interswitching (CA)` row rewritten: the s.127(3) 30 km radius; s.127(4) deeming; physical connection does not qualify; Long-Haul separate; pilot dates kept as FACT. | I adopted the radius, deeming and Long-Haul distinction.<br>I rejected demoting the 160 km pilot dates to "a dated research lead": the Transport Canada extended-interswitching page verifies AB/MB/SK, 2023-09-20 to the 2025-03-20 sunset. |
| F | 14d Spot / pull | Wholeheartedly agree | **D1 App. A.1:** `Spot / pull` row (with the EP 787 row). DR:156's EP 724 attribution is kept as provenance and corrected. | Verified (see F4). |
| F | 14e Derechos de paso / arrastre | Wholeheartedly agree | **D1 App. A.1:**<br>• `Derechos de paso (MX)` rewritten (art. 2 III; art. 36 sources, contents and length cap; art. 36 Bis).<br>• New `Derechos de arrastre (MX)` row (art. 2 II; art. 35).<br>• Related rows aligned to the LRSF text: ARTF/ATTRAPI, Asignación, Concesión, Interconexión, Ley Reglamentaria, Haulage rights and Trackage rights. | Verified in the LRSF PDF text.<br>The `[U]` on "derechos de arrastre" is removed.<br>The §12 rights-fixture half of this item belongs to D3. |

**Counts at item level (20 rows):**
- wholeheartedly agree: 17 (A1–A5, A7–A13, F4, F13, F14a, F14d, F14e);
- somewhat agree: 3 (A6, F14b, F14c);
- disagree: 0.

Four sub-hunks were changed or rejected (three in form or substance, one corrected); §2 lists them.

## 2. Sub-hunks rejected or changed

| Review and item | Hunk | Disposition | Reason |
|---|---|---|---|
| A1 | New table row "`PO-EPI-1` / `PO-EPI-2` cut fixtures" | Disagree with the form; content adopted | A compound pseudo-ID row breaks the ID scheme (§0.3 rule 1). The fixtures were added inside PO-EPI-1 and PO-EPI-2. |
| A6 | NS-10: "A mutated URCS row must leave C2, C3 and their decision outputs unchanged (PO-ECON-8)" | Corrected | PO-ECON-8 (D7) tests C3 only. The text now cites PO-ECON-8 for C3 and ANTI-05 for C2, and asks §22 to extend the PO. |
| A10 | BET-6 fallback drops "Real-network claims wait for partner holdouts (GATE-YC-PARTNER)" | Disagree with the deletion | Rule: do not lose content. The sentence is kept beside the reviewer's new text. |
| F14c | Pilot dates as "a dated research lead pending a pinned instrument" | Disagree | Verified at a primary government source (Transport Canada), so FACT is the correct label. |

## 3. Proposed changes to binding decisions

**None.** No adopted item reverses B8, the spine, an MF item or an ID ruling.

There is one interpretive point for the operator. It is not a proposal.

- **NONGOAL-01.** MF-14 says "no real-time control" was a case-author default and must be labelled OD-10. B8 §1.3 makes the movement and safety-critical class absent by construction, CP (legal floor): no rung, delegation or OD creates one.
- **What the text now says:** the movement-authority part is a legal floor (MF-13); the whole row is a binding project invariant (B8 §1.3, ID-2); the broader exclusion *originated* as an OD-10 default, and lifting any part of it would need a B8 amendment, not an owner default.
- **Ruling needed only if** the operator reads MF-14 as making the non-movement remainder of "real-time control" liftable by OD-10 alone. If so, NONGOAL-01's basis cell should say so.

## 4. Cross-draft defect tables: rows targeting my files

**§40.6 "Cross-draft consistency findings" (D10a):**

| Row | Fix |
|---|---|
| 1 | D2 §10.5: "Sealed public holdouts perform holdout validation on their sampled support"; the partner leg is named partner reconciliation. |
| 4 | D1 §0.5 Yard Check row and App. A.1 Yard check row: "compares it with the inventory system"; public legs are parity, holdout validation and prospective scoring; reconciliation is partner lane only. |
| 6 | Owner D3. Already applied there: GATE-SRC-FREEZE includes the visibility relation and PO-SRC-10. D2 §6.3 and PO-EPI-2 now cross-reference GATE-SRC-FREEZE and PO-SRC-10. |
| 7 | D1:<br>• NS-1 throughput bullet;<br>• NS-2 Measurement and TARGET;<br>• §5 preamble (host statement per ID-44);<br>• BET-2 (scheduled allocation);<br>• BET-9 (core-seconds). |
| 28 | D1 §2: the "Recorded by" column of every BET cites plan IDs from App. B.5, with "was" provenance. The preamble is updated. |
| 29 | D1:<br>• B3 T-006 → `T-GYM-6`;<br>• B5 T-001 → `T-ECON-1` (home-area rule).<br>D2:<br>• B4 T-008 → `T-YC-8`;<br>• B4 T-013 → `T-YC-13`;<br>• PO-B4-04/05/09 → PO-YC-1/2/5;<br>• PO-GYM-02…05 → PO-GYM-2…5. |
| 30 | D1 §0.3 AREA list: `HARN` added (ID-43). |

**App. H.2.3 "Conflicts to fix" (D10b):**

| Row | Fix |
|---|---|
| 1 | Same as §40.6 row 1. |
| 9 | D1 §0.7: retitled; "Holdout validation"; "Partner reconciliation (M-P only)" row; §39.2 `ClaimType`, GATE-EPI-7 and C116; ID-40 sentence; B-file examples re-keyed. |
| 15 | D1 NS-1 throughput bullet per ID-44. |
| 17 | D1 NS-2 per ID-44. |
| 24 | D2 §10.5 M2 paragraph: dependence-adjusted count (MF-11). |
| 26 | D1 §4.2 NONGOAL-01 basis split (see §3). |
| 28 | D1 ANTI-01: "costliest error in the case author's default ranking (OD-10, MF-14)". The same labelling is applied in §1.4 item 2. |
| 38 | D1 §0.3 collision row, BET-3 and NS-9: `TASK-DISRUPT`. |
| 45 | D2 §7.3: crosswalk table from §21's `IdentifiabilityVerdict` (`Identified`, `Partial`, `Unidentified`, `Unresolved`) to Gauge knowledge states. `PriorDiagnostics` is kept separate. |

Two near-conflicts are also fixed:
- **NS-3 precision without a label audit:** fixed (GATE-ECON-10, MF-10).
- **"Under audit" at D1:13, D1:209 and D1:386–387:** fixed. Title-block comment, §0.3 provenance list and §0.6 item 9 now say the audit is complete (run 20261127T233033Z, C001–C122) and binds through MOR_FOLD_IN.

## 5. Unprompted MOR_FOLD_IN and INTEGRATION_DECISIONS fixes

### MOR_FOLD_IN items

| Item | Where | Fix |
|---|---|---|
| MF-2 | D2 §6.3 | Visibility relation (see A1). |
| MF-3 | D1 §0.4 sentence 7 | The reason for "the parallel unit is a world" is now causal order, D0 and replay. Cost refutes only the task tier (44–107 s per 10⁷ events), not the fiber tier (2.7–6.9 s per 10⁷ children). |
| MF-4 | D1 §5 preamble, NS-1, NS-2, BET-2; D1 §0.7 performance row | Compute is HYPOTHESIS until measured; the performance row reads "recorded host allocation". |
| MF-7 | D1 NS-5 | FA posting cost is measured directly. |
| MF-10, MF-11 | D1 NS-3, BET-8; D2 §10.5, A-EPI-5 | As in A11 and A4. |
| MF-12 | D1 §1.9, provider lanes | Rider specifics, pointing to §28, §37 and §42. |
| MF-13 | D1 NONGOAL-01 (US and Mexican floors); App. A.2 "Standing delegation" row (E-SIGN); App. A.1 ARTF/ATTRAPI row (LRSF art. 40 licence) | Legal floors and the lawful delegation option stated. |
| MF-14 | D1 GOAL-05; NS-1; §1.4 item 2; ANTI-01; NONGOAL-09; NONGOAL-12 | GOAL-05 shows nonfinancial effects next to financial results, with weights under OD-07. NS-1 shows nonfinancial columns. The other four label the defaults as OD-10. |
| MF-16 | D1 NS-2 | The Mexican identity authority is chosen only after the NARN–RFN overlap census (GATE-NET-BORDER). Round 0 pre-chose the ATTRAPI RFN. |
| MF-17 | — | Checked: D1 and D2 do not use the 275,294 figure. |

### INTEGRATION_DECISIONS rulings

| Ruling | Where | Fix |
|---|---|---|
| ID-1 | D1 §0.6 item 6 | Count corrected. Round 0 wrote "the integrator reconciles the count", which also breached ID-40. |
| ID-3 | D1 App. A NRWN row; NS-2 | Applied. |
| ID-4 | D1 App. A FAF row; NS-3 | Applied. |
| ID-5, ID-27 | D1 §0.1 ERR-4 bullet; §1.2 rights row; App. A reciprocal-switching row | Part 1144 is in force; EP 788 is a proposed repeal. |
| ID-8 | D1 | TASK- (see row 38). |
| ID-10 | D1 App. A HOS and Deadhead rows | Applied. |
| ID-13 | D1 §5 preamble; NS-1 | §28 owns the NS-1 value target. |
| ID-14 | D1 §0.3 | `DH-<DESK>-n` row and collision row. I removed an invented example ID: the column now reads "pattern only". |
| ID-23 | D1 §0.3 | `T-<AREA>-n` row and collision row. |
| ID-24 | D1 §0.3 | `G-<AREA>` row. Rule 3 now allows re-keying a B-file guard to `G-<AREA>-n`; this matches B.5's G-ECON-2 ← G-MONEY-2. |
| ID-28 | D1 App. A HOS and Limbo time rows | Applied. |
| ID-32 | D1 App. A EP 787 row | Applied. |
| ID-40 | D2 §10.2 Form 55 row; D2 GATE-EPI-5; D2 §8.3 | Form 55 row: "Reconcile discrepancies against R-1" → a parity comparison. GATE-EPI-5: "reconcile to ledger statuses" → "match … (bookkeeping, case b)". §8.3: receipt reconciliation is marked as case (b). |
| ID-42 | D2 §8.3 family table; D1 App. A.2 Refusal row | Families stated per ID-42. |
| ID-44 | D1 | Host wording (see row 7). |
| ID-46 | D2 §9.3; D1 App. A.2 CRN row | `DrawKey`. |

### Re-keys and binding inputs

- **ANTI-05:** `G-ECON-2` (was B5 G-MONEY-2); PO-ECON-8 added.
- **§0.7 examples:** `PO-GYM-7`, `GATE-YC-HOLD-02`, `GATE-YC-PROSP-01`, `GATE-KERN-1`.
- **NS-4:** `GATE-CAP-1`.
- **NS-6:**
  - `T-GYM-6`, `GATE-CAB-1/2`;
  - RC-402 vs RC-720 per ID-42;
  - an idempotent retry returns `replayed: true`, and a different payload gets RC-609.
- **NS-8:** `KILL-MAT-4`, `KILL-MAT-2`.
- **NONGOAL-10:** names kept per B.5.
- **Binding inputs:**
  - D1 title block and §0.6 item 9 name MOR_FOLD_IN and INTEGRATION_DECISIONS.
  - The §0.3 URL rule now admits URLs from review-round files when the citing author opens them and records the retrieval date. This is how the new primary-source links were admitted.
- **D2 adopts GATE-EPI-7:** a §7.5 row adopts the integrator-added gate, as §40.1 rule 6 asks of the owning section.

## 6. ID-48 (unowned MOR items assigned to sections)

ID-48 assigns:
- R001 → §12;
- R006 → §25;
- R008/MF-15 → §11 and §31;
- R009 → §28;
- MF-5 → §15 and §33.

**None of these sections is in my files**, so nothing was added under ID-48. D1 GOAL-05 and NS-1 now point to the R009 nonfinancial columns as owned by §28.

## 7. Facts I verified (primary sources, retrieved 2026-11-27)

**United States**
- **49 USC 21103** ([Cornell LII](https://www.law.cornell.edu/uscode/text/49/21103)):
  - (a)(1)–(4);
  - (b)(4) deadhead to and from an assignment;
  - (c)(1)–(4) limbo cap, exceptions, reporting and additional rest.
  - The reviewer's uscode.house.gov link returned 404.
- **EP 787 final rule** ([Federal Register 2026-05-08, doc 2026-09189](https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm)):
  - effective 2026-06-07; initial reporting 2026-07-08;
  - weekly OETA (manifest, system-wide);
  - ISP (system-wide and by operating division);
  - exclusions; 49 CFR part 1251.
- **[STB Rail Service Data](https://www.stb.gov/reports-data/rail-service-data/):**
  - the consolidated EP 724 spreadsheet is discontinued after 2026-12-31, with users sent to the portal;
  - the CSX outage of 2026-10-27 (no data for Oct 27–29);
  - CPKC and UP restatements.

**Canada**
- **[Transport Canada Duty and Rest Period Rules](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees):**
  - deadheading counts in the duty period;
  - in-force dates by Part.
- **[Canada Transportation Act s. 127](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-127.html):**
  - (3) 30 km radius;
  - (4) deeming.
- **[Transport Canada extended interswitching](https://tc.canada.ca/en/binder/32-extended-interswitching):** 160 km in AB, MB and SK, from 2023-09-20 to the 2025-03-20 sunset.
- **[Transport Canada, Railway Safety Act](https://tc.canada.ca/en/rail-transportation/rail-safety-canada/railway-safety-act):** applies to federally regulated railways and to local railway companies operating on federally regulated track.
- **Statistics Canada WDS `getCubeMetadata`, product 23100216:**
  - title "Railway carloadings statistics, by total tonnage transported, monthly", 1999-01 to 2026-09;
  - geography: Canada, Eastern and Western divisions;
  - 75 component members, including US-connection receipts;
  - measures: rail cars, tonnes, units, TEU.
  - The table web page returned 403, so I used the API.

**Mexico**
- **[LRSF](https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf), last reform DOF 2025-11-14:**
  - art. 2 I, I Bis, I Quáter, II, III, VII;
  - arts. 7, 8, 35, 36, 36 Bis, 36 Ter and 40;
  - transitory Segundo (ARTF → ATTRAPI).
  - The downloaded PDF is kept in its own scratch directory; it was read as untrusted data.

**Internal arithmetic and cross-checks**
- Review A items 4, 6 and 7 (arithmetic above).
- D7 §23.6 state names.
- D7 PO-ECON-8 scope.
- D8 §30 token table and GATE-AGENT-1 dispositions.
- D8 §31.7 refusal families and 7xx codes.
- D4 `IdentifiabilityVerdict`.
- D3 evidence-cut contract.
- D5 §15.10 `DrawKey`.
- App. B.5 crosswalk entries used for every re-key.
- MOR_CLAIMS.jsonl has 122 claims (C001–C122).

## 8. What I could not verify

- **CTA site (otc-cta.gc.ca).** The rail-overview and interswitching-guidance pages failed with a certificate error.
  - The CTA/TC economic-vs-safety role split stays FACT[U] (DR:270).
  - Interswitching rests on the statute and Transport Canada instead.
- **Whether EP 787 replaces any EP 724 element.** The final rule does not say. The glossary says only that EP 787 has its own docket and CFR part and is distinct from the EP 724 series. I did not assert that EP 724 sits in part 1250.
- **The cold vs warm closure-cache benchmark** (Review A item 2). Labelled HYPOTHESIS until measured.
- **MF-13's US specifics** (two-person crew rule, radio-directive authority, FRA approval of PTC amendments) and **the E-SIGN point.** Taken from MF-13, which binds; not independently re-verified in this round.
- **`T-ECON-1` (B5 T-001) and `T-YC-8` (B4 T-008).** Derived by App. B.5's home-area rule but not yet listed in the B.5 test-ID table. The B.5 owner should add them.

## 9. Hand-offs to other integrators

| For | Item |
|---|---|
| §21.4 (D4) | Replace the whole-series Calibrate rule with lineage-group disjointness and the frozen rolling-origin procedure (Review A item 3; D2 §7.2 now states the Gauge side). §21's prospective gate should reference D2 §10.5's single admission test (A4). |
| §22.4.2, KILL-ECON-1 and §40 (D7, D10a) | The register still says "flip rate between C2+R and C3" and "drop C3 from pricing". Align with BET-4: URCS is a side comparator; the regret tolerance is frozen; paired C3 is kept where it changes a material decision. Fix the stopping rule (fixed budget or sequential interval). Extend PO-ECON-8 to C2 (A6). |
| §30 (D8) | State whether matched budgets are equal ceilings or equal actual costs, and report both (A7). |
| §40 (D10a) | GATE-EPI-6's simulation receipt checks the implementation only (A4; D2 row updated). GATE-GEN-COVERAGE's nominal interval is 80% in §40.3 but 90% in §14.6 (A10). |
| §24.4, §24.6, §32.6 | Align with D2 §9.2–§9.3's witness and probe receipts, and use `DrawKey` (A5). |
| §12 (D3) | Rights fixture for *derechos de paso* vs *de arrastre* (Review F item 14). D2 §6.4's Gauge fixture and the D1 App. A rows give the verified definitions. |
| §31.5 (D8) | Cab composes `GaugeEnvelope` with Interlocking's effect half; Gauge no longer embeds `EffectEnvelope`. |
| App. B.5 (D10a) | Add `T-ECON-1` and `T-YC-8`. |
