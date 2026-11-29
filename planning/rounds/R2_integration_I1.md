# Round 2 integration log: integrator I1

- **Date:** 2026-11-27.
- **Assignment:** `INT2_I1.md`.
- **Files edited:** only these two, in place, with the Edit tool:
  - `planning/drafts/D1_part0_partI.md`: title block, Part 0, Part I and Appendix A.
  - `planning/drafts/D2_partII_gauge.md`: Part II, Gauge §6–§10.
- **Reviews read in full:** `R2_review_A.md` (10 items, all in scope) and, from `R2_review_F.md`, item 11. Only item 11's
  Appendix A hunks (Deadhead, Limbo time, and the HOS row through ID-52) are mine. Its PO-DET-2 and Appendix E.13 hunks
  belong to D9 and D10b.
- **Validation inputs:** `R1_validation_fresh_eyes.md` §3 (R1–R14) and §4 fixes 3 and 8; the `VALIDATION_round1.md`
  residual for §3 Readers; two companion edits that integrator I5 left in D1 (§6 below); three hand-offs from
  integrator I2 for D2 §6.3 and the D1 glossary (§6a below).
- **Binding context:** `PLAN_SPINE.md`; B8; `MOR_FOLD_IN.md` (MF-1…MF-18); `INTEGRATION_DECISIONS.md` (ID-1…ID-57).
  Consistent with `R1_integration_I1.md`.
- **Nothing was deleted:** no section and no file. No ID was created, renumbered or reused. Every round-1 sentence that
  a review hunk would have dropped was either kept or merged, as listed in §2.
- **Section references** are used throughout, because line numbers have moved.
- **Environment note:** for part of this session the temp volume (`/Volumes/SANDISK_SSD`) was full (ENOSPC). Bash
  failed, so I worked with Read and Edit only. I did not delete anything to free space. Bash worked again later, and
  `df` then showed 14 GiB free at 100% use.

## 1. Review items in scope

| Review | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| A | 1 Bind current Claim use to current permissions, freshness and qualification | Wholeheartedly agree | **D2 §8.2:**<br>• The issuance/use paragraph is merged with the reviewer's text.<br>• New two-context paragraph: Historical replay against a stored assessment vs Current use against a current view.<br>• New cache paragraph: the key binds principal, purpose, scope and revisions, and reuse stops at the earliest expiry.<br>• "Why" paragraph.<br>• `ClaimUse` gains an authenticated `principal` and a `context: UseContext` that is never deserialized from a caller.<br>• New `enum UseContext { Historical { assessment }, Current { view, evaluated_at } }`.<br>• `UseAssessment` comments cover freshness, qualification and witnesses.<br>**D2 §8.5:** PO-EPI-10 extended in place with elapsed-time fixtures and a refused caller-supplied `UseContext`.<br>**D2 §8.6:** `GuardWitness.expires`. | A Claim checked once at issuance could be reused after a permission revocation, a staleness boundary or a suspension.<br>I extended PO-EPI-10 instead of adding a separate test paragraph, which keeps the ID scheme intact. |
| A | 2 Prove the whole information cutoff for forecasts and hindcasts | Somewhat agree | **D2 §6.3:**<br>• New transitive-cutoff DESIGN paragraph.<br>• `RecordStamp.first_known_at` and `AsOf.cutoff` use `UtcMillis`.<br>**D2 §10.2:**<br>• Prospective-commitment paragraph rewritten: the ledger assigns the commit position and `RecordStamp`; a registered clock witness declares its uncertainty; both candidate and baseline commitments must be witnessed before the period start; a straddling witness leaves eligibility unresolved; the input cutoff and the commitment deadline are separate checks.<br>• `ForecastRequest` keeps every round-1 field and adds `artifact`, `dependencies: DependencyClosureRef` and `role_plan`.<br>• New `ForecastRegistration { request, committed_at, clock }`.<br>• `admit` takes the request.<br>**D2 §10.5:** PO-EPI-13 extended with the dependency-closure and stamp fixtures. | I agree with the substance: a fitted artifact's dependencies can leak post-cutoff information, and a caller-supplied stamp proves nothing.<br>I changed one thing. The plan has no "registered trusted clock", so the text uses a registered clock witness with a declared precision and uncertainty bound, and §32 registers the witness (hand-off to D9).<br>Round 1's `UtcInstant` is undefined; §32.4 owns `UtcMillis`. |
| A | 3 Make outcome selection part of the forecast gate and monitor | Wholeheartedly agree | **D2 §10.3:** outcome-selection DESIGN paragraph with the scheduled-population bounds [hits/scheduled, (hits + unresolved)/scheduled], plus a "Why" paragraph.<br>**D2 §10.4:** the conditional null is computed over the observed stream.<br>**D2 §10.5:**<br>• GATE-YC-PROSP-01 uncertainty paragraph.<br>• PO-EPI-14 informative-missingness fixture.<br>• GATE-EPI-6 observation-process nulls: no confirmatory promotion or withdrawal for the scheduled population. | Arithmetic checked: at true coverage 0.80, publishing every miss and a quarter of the hits resolves 0.2 + 0.2 = 0.4 of weeks. Resolved-only coverage is 0.50, and the bounds are [0.20, 0.80]. |
| A | 4 Resolve one authoritative check record through a foundation type | Somewhat agree | **D2 §8.3:**<br>• The check-kinds paragraph says a receipt "resolves to" its kind.<br>• New DESIGN paragraph: one authoritative check record; `ClaimType` is an `frr-core` wire type; the `CheckKind` mapping; resolution through the `EvidenceRead` port; a "Why" paragraph.<br>• New sketch: `CheckReceiptRef { receipt }`, which carries no kind, and `ResolvedCheck { receipt, kind: Option<ClaimType>, producer, scope, result }`.<br>**D2 §7.5:** GATE-EPI-7 receipt-resolution fixtures: a parity receipt presented as prospective; a valid receipt for another reporting population; a public receipt labelled partner reconciliation; the ID-40 bookkeeping control still passes.<br>**D2 §8.5:** PO-EPI-10 shared wire-definition check. | I agree that a kind copied onto the Claim can drift from the check record.<br>I kept a Rust sketch instead of deleting it, writing `ClaimType` in comment form so that D2 does not claim to own it.<br>The mapping is verified against §39.3 and §40.2: Holdout and Prospective map to `ValidatedScoped(PublicLeg::…)`; Integrity and DecisionEvidence map to `None`.<br>§35.2 allows `frr-claim → frr-core` only, which is why the wire type moves to `frr-core` (hand-off to D9 §35 and D10a §39.3/§40.2). |
| A | 5 Encode the reporting populations behind US, Canadian and Mexican metrics | Somewhat agree | **D2 §10.2:**<br>• ATTRAPI row: a tonne-km ÷ tonnes ratio needs a like-population denominator.<br>• New reporting-population recipe paragraph: Waybill pins the recipe, and §21.4 and §14.4 consume the same version.<br>• New known-answer fixture table: UP EP 724 dwell (FACT), StatCan carloadings (FACT), ATTRAPI (HYPOTHESIS). | I verified UP's methodology PDF (including the 2019-12-02 definition change), the StatCan survey instrument (Part IV COFC/TOFC inside US-connections traffic) and The Daily's 2025-02-26 chart.<br>The ATTRAPI perimeter stays HYPOTHESIS: datos.gob.mx returned HTTP 403, and only search-indexed text gave the net-tonnes perimeter. The tonne-km perimeter was not seen. |
| A | 6 Require robustness certificates to account for every plausible alternative | Wholeheartedly agree | **D2 §9.3:**<br>• The DecisionCard paragraph becomes two merged paragraphs: a menu, a per-competitor infeasibility or advantage bound, and a completeness witness.<br>• "Why" paragraph.<br>• `InvestigationCase.review_by: UtcMillis` (round 1 used the undefined `ReviewInstant`).<br>**D2 §9.4:** PO-EPI-11 gains a three-option whole-menu fixture and an empty-domain fixture. | A pairwise flip margin against one runner-up does not certify the choice against the rest of the menu. Merged without loss. |
| A | 7 Separate Shortline-1 delivery, observed improvement and qualification | Wholeheartedly agree | **D1 NS-1:**<br>• Verdict record is the registered §28.5 schema, `frr.verdict/2`, which originated as B3's `frr.verdict/1`.<br>• Measurement: the §27.10 sentinel shipment, D2 replay (PO-GYM-7), planted controls, the five §27.10 measures against F-02, F-03 on `gen:shortline-mini/v1` at its own horizon, GATE-ARENA-2 and the F-01 vacuity fixture at M1, and the full foil audit under GATE-GYM-4 before the M3 campaign.<br>• TARGET: GATE-GYM-SHORTLINE owns M1 delivery under `reality: no-claim`; the comparative targets are reported under §28; qualification needs §28.8.<br>• Per-episode dispositions keep their denominators.<br>• "Paired 80% display interval above zero (illustrative TARGET, ID-13)"; promotion uses §28.8's rule. | Consistent with §27.10 and ID-13, so this is not a binding reversal.<br>I kept round 1's "Requirements are satisfied in every episode not classed `infeasible-for-class`" and the hazard bullet, which the reviewer's hunk dropped (§2). |
| A | 8 Give each Dispatcher result its own disposition and fallback | Wholeheartedly agree | **D1 §2:**<br>• BET-3 falsifier cell: the (a) architecture and (c) cost dispositions are named separately, and a cost miss does not fire KILL-AGENT-PLANEX.<br>• BET-3 "If falsified" cell: "the evidenced winning baseline with the registered coordinator (an LLM coordinator only where justified)".<br>• New paragraph below the bets table, "How BET-3 is resolved (DESIGN; §30.17)", with a worked reading of the three dispositions.<br>**D1 NS-9:** TARGET rewritten around the three dispositions; ≤ 15% tokens within the registered non-inferiority margin; ≤ 10% stretch; about 13% illustrative; the naive arm's disposition is recorded even when the arm is unadmitted. | Matches D8 §30.17 and the KILL-AGENT-PLANEX register row. It also fixes round 1's stale fallback ("§30's winning baseline plus an LLM coordinator"), which pre-chose an LLM. |
| A | 9 Make implementation proofs match the declared determinism class | Wholeheartedly agree | **D1 §0.2:**<br>• Condition 5 row: per-class evidence; "Checked by: §36; the §39.4 checker selects the required receipt by class".<br>• New "Captured external actions" bullet, with the D3 decision-flip and D4-with-D2-replay fixtures.<br>**D1 App. A.2:** `Determinism class` row: D3 decision agreement and D4 fixed-input replay. | Matches §36.1–36.2. Without it, a literal checker rejects correct D3 tools or promotes a D4 result on a replay digest. |
| A | 10 Pin binding rulings and carry their operative defaults into the overview | Somewhat agree | **D1 title block:** "reviewed through ID-57 for this assembly"; ID-52 is the limbo ruling and ID-57 the `frr-plan` split; Appendix K records the input revision and cutoff.<br>**D1 §0.1 ERR-5:** the loss ranking and free-data defaults rest on OD-10/MF-14; NONGOAL-01 follows B8 §1.3 and ID-51, and changing it needs a B8 amendment and legal-floor review (MF-13).<br>**D1 §0.6 item 9:** cutoff and Appendix K; ID-52 vs ID-57.<br>**D1 §1.9 Provider lanes:** ID-50 text: session admission and every outbound transfer; RC-306 before exposure; a recorded absence of a Restricted-Party relationship is a decided `permitted` position for internal use; OD-01 open (E047). The MF-12 rider sentences are kept. | I agree with the substance.<br>The cutoff is ID-57, not the reviewer's ID-56, because ID-57 is now the last ruling and splits ID-52.<br>Appendix K is not mine (hand-off to D10b). |
| F | 11 (Appendix A part) Limbo glossary and cross-border duty | Somewhat agree | **D1 App. A.1:**<br>• `Deadhead`: US limbo time to the 276 h counter, and to the 30 h counter under the trigger described under Limbo time; Canada's duty period includes deadheading and waiting for re-crews or transportation (s. 3.1), with the end-of-duty excess under rule 7.7; Mexico takes a declared scenario profile or refuses (ID-10).<br>• `HOS`: the statutory "following 12 consecutive hours on duty" is marked as the statute's wording, the operative reading is FRA's under ID-52, and TC rules 7.4 (both countries' duty counted) and 7.11 (duty-start time zone) are added.<br>• `Limbo time`: ID-52 DESIGN default; FRA's 2 h 30 min of 3 h after 11 h 30 min example; the literal reading as a labelled sensitivity and planted defect (§20.4); the FRA GovInfo source; a §20.4 pointer. | I adopted the substance and verified both sources: FRA 77 FR 12408 §V.D.1 on GovInfo, and TC rules 7.4, 7.7 and 7.11.<br>The reviewer's rewrite dropped the 21103(b)(4), (a)(1) and (c)(1) citations and the statutory exception list. I kept them (§2). |

**Counts (11 items):**
- wholeheartedly agree: 6 (A1, A3, A6, A7, A8, A9);
- somewhat agree: 5 (A2, A4, A5, A10, F11);
- disagree: 0.

## 2. Sub-hunks changed or rejected

| Review and item | Hunk | Disposition | Reason |
|---|---|---|---|
| A2 | "registered trusted clock" | Changed | No such object exists in the plan. It is now a registered clock witness with a declared precision and uncertainty bound, and a straddle leaves eligibility unresolved. §32 registers it (D9). |
| A2 | `ForecastRegistration` replacing `ForecastRequest` fields | Changed in form | Every round-1 field is kept. The request carries artifact, dependencies and role plan, and the registration wraps the request with the ledger-assigned stamp and clock witness. |
| A4 | Deleting the `CheckReceiptRef` sketch | Disagree with the deletion; content adopted | A sketch with no kind field plus `ResolvedCheck` shows the rule more clearly than prose alone. |
| A5 | ATTRAPI fixture as FACT | Changed to HYPOTHESIS | The source returned 403; the perimeter was seen only in search-indexed text. |
| A7 | NS-1 TARGET drops "Requirements are satisfied in every episode not classed `infeasible-for-class`" and the hazard bullet | Disagree with the deletion | Rule: lose no content. Both are kept beside the new disposition and denominator text. |
| A7 / R3 | Foil bullet | Changed | The fresh-eyes text names "F-07–F-12", but F-08 (resources ×3) is a difficulty diagnostic, not a gaming foil (§28.6). The bullet names F-01, F-04, F-05, F-07 and F-09–F-12, and places F-03, F-06 and F-08 explicitly. The *audit* list (F-01, F-04, F-05, F-07–F-12) still includes F-08, as `eval.audit-task` does. |
| A10 | "reviewed through ID-56" | Changed | Cutoff is ID-57 (the operative register now ends there). |
| F11 | Deadhead, HOS and Limbo rewrites drop 21103(b)(4), (a)(1), (c)(1) and the exception list | Disagree with the deletion | Rule: lose no content. The statutory citations are verified FACT and stay. |

## 3. Proposed changes to binding decisions

**None.** No adopted item reverses B8, the spine, an MF item or an ID ruling.
- A7's display-interval wording applies ID-13 (§28 owns the value target) and is not a reversal.
- A10 and F11 apply ID-50, ID-51 and ID-52 as written.
- R1's interpretive NONGOAL-01 question is now settled by ID-51. ERR-5 and NONGOAL-01 agree with it.

## 4. Unprompted MF and ID fixes

| Ruling | Where | Fix |
|---|---|---|
| ID-52 / ID-57 | D1 title block, §0.6 item 9, drafter notes | ID-52 means only the limbo reading; the `frr-plan` package split is ID-57. Neither D1 nor D2 now cites ID-52 for the split. |
| ID-50 | D1 §1.9 | Session admission and outbound transfer checks (see A10). |
| ID-51 | D1 §0.1 ERR-5 | OD-10 cannot lift NONGOAL-01. |
| ID-44, MF-4 | D1 NS-1 throughput | Core-seconds form, HYPOTHESIS until measured on a scheduled allocation (see §6). |
| ID-40 | D1, D2 | Checked every "reconcil…" occurrence. All are partner reconciliation, bookkeeping (ID-40 case b) or the reserved-word rule. No violation. |
| ID-13 | D1 NS-1 | §28 owns the value target; the interval is a display interval. |

## 5. Validation items

### Fresh-eyes reader test (§3.2, R1–R14)

| # | Fix | Where |
|---|---|---|
| R1 | "10 foils" → "12 foils (F-01…F-12; C-B3-03 added F-11 and F-12)", citing §28.6. | D1 §1.7 item 8 |
| R2 | The foil audit is the `eval.audit-task` set F-01, F-04, F-05 and F-07–F-12 under GATE-GYM-4. | D1 NS-1 Measurement |
| R3 | "No foil ranks above F-02" now names the gaming and adversarial foils, and gives F-03 (ceiling), F-06 (NC-RANDOM) and F-08 (diagnostic) their roles. | D1 NS-1 TARGET; App. A.2 Foil row |
| R4 | One pass criterion, 129.6 core-seconds per simulated year; years per hour is provenance only. | D1 NS-1 (with I5 edit 1). The §40 row is D10a's (hand-off). |
| R5 | Not in my files: §43.6 labels M1 exit-gate work as "parallel lanes". My §1.11 lists GATE-GEN-COVERAGE and GATE-AUTH-MATRIX as M1 exit gates, as §43.3 does. | Hand-off to D10b §43.6 |
| R6 | New table "Effect classes and authority rungs at a glance" (EC-0…EC-6, R0–R5; §29.3 and §29.8 own them). | D1 §0.4 |
| R7 | New §0.3 collision row for CP. "Confirmed-provisional" is written in full in BET-1, BET-2, BET-4 and BET-5. The glossary row is renamed "Control point" (never abbreviated), and a new A.2 row "Confirmed-provisional (CP)" is added. | D1 §0.3, §2, App. A.1 and A.2 |
| R8 | Task tier glossed as one work-stealing asupersync task spawned and joined per event; fiber tier as scoped children on the same thread (`cx::fiber::scope`), citing R4 §1.2 and §15.2. | D1 §0.4 sentence 7 |
| R9 | The implementing-agent reading path now goes through §2 and §4 (NONGOAL-01, ANTI-05). | D1 §0.4 reader table |
| R10 | $29.9M derived: (2.70 + 0.72 + 0.30) $M/yr × AF(30 y, 8%) 11.258 − $12M, without the −$2.20M/yr shift into T. The +$5.1M and +$18.4M siblings are shown (B5 GB-3, B5:824–834; verified). | D1 NS-4 |
| R11 | The per-round-trip break-even is flagged as per day, because X is one loaded train a day ($76,625/day, §1.3 a). | D1 NS-10 |
| R12 | Cutoff is ID-57; ID-52 means limbo only; the split is ID-57. Round 1's header comment is historical and kept. | D1 title block, §0.6 item 9. BD-0094/BD-0095 are D10b's (hand-off). |
| R13 | Four clocks named at first use in Part I: valid, record or first-known, publication, simulation tick (§6.3). | D1 §1.5 |
| R14 | Status explains the overlap: Week 0 runs 2026-11-27 → 2026-12-31, month 0 is December 2026, so Week 0 overlaps M0's first month. The App. A.2 Week 0 row says the same. | D1 Status, App. A.2. The §40.3.2 heading is D10a's (hand-off). |

### Fix 3: define every type a data model names

- **D2:** new §8.6 "Type index for the Part II sketches". It sets a DESIGN rule that plan-check (§44.4) resolves every type name.
  - It defines in Rust: `Availability`, `UsePurpose`, `CalibrationStatus`, `GuardWitness`, `GuardReceiptSet`, `Bounds`/`Bound`, `ValidWindow`/`TimeBound`, `Probability`, `CoverageLevel`, `CurrentUseView`, `CanonicalClaim` and `trait EvidenceRead`.
  - It maps every other referenced name to its owner (`frr-core`, `frr-store`, Waybill, Roadbed, §14/§15/§21/§27/§29/§36/§39–§40, or the Gauge registers).
  - I checked it with a script over every ```rust block in D2. After removing comments, every capitalized identifier is defined in a block, is an enum variant, is a std type, or appears in §8.6. The only two names outside §8.6, `World` and `Monitor`, occur as enum variants or in comments.
- **D1** has no Rust blocks.
- **Collisions:**
  - §7.2 records the `EvidenceColour` collision with §17 Hump's `Synthetic | Estimated (digitized) | Partner` (rename hand-off to D5 §17).
  - D2's interval `Level` became `CoverageLevel`, to avoid colliding with Roadbed §12.5's `Level`.
  - Undefined `UtcInstant` and `ReviewInstant` became `UtcMillis` (§32.4).

### Fix 8: repair Part I so a cold reader can trust it

Every bullet is applied:
- 12 foils (R1);
- F-11 and F-12 in the NS-1 audit (R2);
- the foil TARGET rewrite (R3);
- the EC/rung table (R6);
- CP defined and the collision resolved (R7);
- the task and fiber tiers glossed (R8);
- the reading path through §2 and §4 (R9);
- a new **§1.11 "The first six months"** (DESIGN; §43 owns). It has a three-row table (Week 0, M0, M1) with dates, deliverables, exit gates and demos, taken from §43.2–43.5. It states month 0 = December 2026 and the A-day rule, gives the wedge rationale from §43.2, and has an M2 pointer.

### VALIDATION_round1 residual

- D1 §3 Readers now carries a DESIGN label line: the reader set is the plan's design assumption, and the "where" column is normative.

## 6. I5 companion edits

| # | Request | Change | Note |
|---|---|---|---|
| 1 | NS-1 throughput as GATE-GYM-5's only pass criterion (D8 §27.17) | **D1 NS-1:** "GATE-GYM-5 … has one pass criterion: TASK-SHORTLINE-E2E under F-02 costs ≤ 129.6 core-seconds per simulated year (TARGET), measured end to end on a scheduled allocation, including policy calls, reports, scoring and the configured tracing." B3's "≥ 10³ simulated years per hour" at 36 ideal cores is "provenance only and not a second criterion". Years per hour, peak memory and overhead are reported without a threshold. | Wording matches the D8 GATE-GYM-5 row. No other D1 text states throughput in years per hour. |
| 2 | Resolve the CP collision; make §0.4's definition match D8 §27.2 | **D1 §0.3** collision row and **App. A.2** "Confirmed-provisional (CP)": bare CP survives only in verdict tables that transcribe B8 final states (Part IV's, defined in §27.2) and inside quoted B8 verdict text, and always means confirmed-provisional. **App. A.1** "Control point" is never abbreviated. | D1 §0.4 contains no CP definition; the definition lives in §0.3 (which owns collisions) and in App. A.2, and both now match D8 §27.2 ("It never abbreviates a signal control point"). |

## 6a. I2 hand-offs

| # | Request (I2, from D3 and D4) | Change | Note |
|---|---|---|---|
| 1 | Register `EvidenceCutId` in D2 §6.3 | **D2 §6.3:**<br>• New DESIGN paragraph: the identifier is the content address of a `ResolvedCut`, which binds the `AsOf`, the reader's lane ceiling, the evidence-role plan where roles are restricted, and the could-read set digest. The cut is resolved before any input or cache read.<br>• It lists the citing sections: §12.5, §14.3, §21.3, §23.4.3, §24.5 and §26.3.<br>• Equal identifiers mean equal cuts; different `InformationCut` variants, principals, delivery positions, lanes or roles give different identifiers.<br>• An identifier proves which cut was used but grants no current permission (§8.2).<br>• It is an `frr-core` wire value, so crates below Gauge can cite it.<br>• New sketch: `pub struct EvidenceCutId(ContentHash)` and `struct ResolvedCut { as_of, lane_ceiling, roles, could_read }`.<br>**D2 §6.6:** PO-EPI-2 extended in place with cut-identity fixtures.<br>**D2 §8.6:** `frr-core` row. | The field set follows D3's working definition (resolved `AsOf` plus the could-read set) and D4's `condition_on` comment ("including roles and lanes"). D7 uses it for delivered history and for principal-visible regime versions, which the `Actor` variant covers. |
| 2 | Register `CivilInstant`, and `ExactSpeed` or point to §32 | **D2 §6.3:**<br>• New DESIGN paragraph: a stated civil date-time in a named zone; it resolves to `UtcMillis` only through §32.4's `resolve_local` under pinned zone rules; §32.4's ambiguity and gap refusals apply.<br>• A date-only instrument is a civil-date interval bound, not a `CivilInstant`.<br>• No rule compares local fields.<br>• It lives in `frr-core`, with §6.3 fixing its meaning.<br>• Sketch: `CivilInstant { local: LocalDateTime, zone: ZoneRulesId, zone_rules: ContentHash, evidence: LocalTimeEvidence }`.<br>**D2 §8.6:** `ZoneRulesId` and `LocalTimeEvidence` indexed to §32.4. `ExactSpeed` is pointed to §32.2 as owner, with Fieldbook §13.5 as the current sketch. | Part II does not use `ExactSpeed`, so D2 does not define it. D3 §13.5 already sketches `ExactSpeed { value: Ratio<u32>, unit: SpeedUnit }` and says §32 owns the typed quantity. D9 §32.2 does not yet register it (hand-off). §32.4 uses `ZoneRulesId`, `LocalDateTime` and `LocalTimeEvidence` without defining them (hand-off). |
| 3 | D1 limbo glossary follows ID-52 | **D1 App. A.1** `Limbo time` already carried the ID-52 default and the sensitivity (Review F 11, §1). This pass aligned "net of interim release" with ID-52's wording; my earlier draft had added "statutory". | ID-52's "effective 2012-05-29" is still not repeated, because I could not confirm it in the FR text (§8). |

Rules received with this message: never delete any file; no large downloads; no header spoofing (record the refusal and label HYPOTHESIS); keep scratch small. I followed them. I started no subagents, made one small WebFetch to confirm TC s. 3.1 and rule 7.7, and deleted nothing.

## 7. Hand-offs to other owners

- **D5 §17:** rename Hump's `EvidenceColour` (D2 §7.2 records the collision).
- **D3 §12.5:** Roadbed `Level` vs D2's `CoverageLevel`; the `ClaimId` and `ClaimRef` naming. The interim comments on `EvidenceCutId` and `CivilInstant` ("until §6/§32 register it") can now point to D2 §6.3.
- **D9:**
  - §32 registers clock witnesses (D2 §10.2);
  - §35 adds the `frr-core` `ClaimType` wire type and the `WorldId`, `ContentHash` and `UnitRef` schemas;
  - §36 per-class condition-5 evidence;
  - §32.2 registers `ExactSpeed` (D3 §13.5's sketch); §32.4 defines `ZoneRulesId`, `LocalDateTime`, `LocalTimeEvidence` and `CivilDate`, and hosts `CivilInstant` and `EvidenceCutId` in `frr-core` with the meaning fixed in D2 §6.3;
  - PO-DET-2's cross-border hunk (Review F 11).
- **D10a:**
  - §39.3/§40.2 consume `ResolvedCheck`;
  - the §40 GATE-GYM-5 row still says "≥ 10³ sim-years/h" (R4);
  - the §40.3.2 heading (R14);
  - §39.4 checker by class;
  - §40 consumes the three GATE-AGENT-1 dispositions.
- **D10b:**
  - Appendix K records the input revision and the ID-57 cutoff;
  - §43.6 "parallel lanes" label (R5);
  - BD-0094/BD-0095 ID-52 vs ID-57;
  - Appendix E.13 (Review F 11);
  - §44.4 type-resolution lint.
- **D8:**
  - §28.6 foil roles (F-03 ceiling, F-06 NC-RANDOM, F-08 diagnostic) should match NS-1;
  - §29.7 preflight;
  - §30.17 dispositions (already consistent).
- **D4:** §14.4 and §21.4 consume the reporting-population recipes.
- **D7:** §24 robustness certificates consume D2 §9.3's menu and completeness witness.

## 8. What I could not verify

- **ATTRAPI tonne-km perimeter and data dictionaries:** datos.gob.mx returned HTTP 403, so the fixture stays HYPOTHESIS.
- **"PIH" and "TIH" as abbreviations:** 49 CFR 171.8 defines "material poisonous by inhalation or material toxic by inhalation" but does not define the acronyms. They are labelled industry usage [U].
- **ID-52's "effective 2012-05-29":** the GovInfo FR text I read gives no separate effective date for §V.D.1. The date is carried as ID-52 states it, and the glossary row does not repeat it.
- **Clock witness:** no witness mechanism is chosen. That is §32's call.
- **Performance figures:** the 129.6 core-s target and the cache benchmark stay HYPOTHESIS until measured on a scheduled allocation (ID-44).

## 9. Sources checked (all retrieved 2026-11-27)

- FRA final interpretations, 77 FR 12408, §V.D.1: https://www.govinfo.gov/content/pkg/FR-2012-02-29/html/2012-4732.htm
- 49 USC 21103: https://www.law.cornell.edu/uscode/text/49/21103
- Transport Canada Duty and Rest Period Rules (s. 3.1; rules 7.4, 7.7, 7.11): https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees
- 49 CFR 171.8: https://www.law.cornell.edu/cfr/text/49/171.8
- UP EP 724 methodology: https://www.stb.gov/wp-content/uploads/UP_Methodology.pdf
- StatCan Monthly Railway Carloadings Survey instrument: https://www.statcan.gc.ca/en/statistical-programs/instrument/2732_Q1_V5
- StatCan The Daily 2025-02-26, chart 2: https://www150.statcan.gc.ca/n1/daily-quotidien/250226/cg-d002-png-eng.htm
- datos.gob.mx freight register (HTTP 403): https://www.datos.gob.mx/dataset/registro_carga_sistema_ferroviario_mexicano
- In-repo: B5 GB-3 (B5:824–834); D8 §27.2, §27.17 GATE-GYM-5 row, §30.17 KILL-AGENT-PLANEX row; PLAN_round1 §43.2–43.5; INTEGRATION_DECISIONS ID-50–ID-57.
