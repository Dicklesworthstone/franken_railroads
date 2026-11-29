# Round 3 integration log: integrator I1

**Integrator:** I1, review round 3, 2026-11-28.

**Files edited** (only these two, in place, with the Edit tool):
- `planning/drafts/D1_part0_partI.md`: title block, Part 0, Part I, Appendix A
- `planning/drafts/D2_partII_gauge.md`: Part II, Gauge

**Scope.**
- Review A: items 1–11.
- Review F: item 9, Appendix A.2 hunk only. Its §39.1–§39.4 hunks belong to D10a.
- R2_carryover: CO-5 and CO-10.
- VALIDATION_round2: residuals that fall in my sections.
- R2_validation_fresh_eyes: the items that fall in my files, which are §5 bloat B3, B4, B5 and B8, the smaller §5 items, and §4.1 items 5–6.

**Binding context read.**
- PLAN_SPINE.
- B8.
- MOR_FOLD_IN, MF-1…18.
- INTEGRATION_DECISIONS, ID-1…ID-57.
- Appendix L (D11).
- My round-2 log, R2_integration_I1.md.

**Decision categories.**
- **Wholeheartedly agree** means I accept both the problem and the substance of the fix. Where the reviewer's diff would have dropped existing content or a citation, I adapted the wording to keep it.
- **Somewhat agree** means I accept the problem but changed or declined part of the substance.

**ID scheme.**
- No new PO, GATE, KILL, OPEN, GB or BD IDs.
- No retired ID is reused.
- The new glossary row is a term, not an ID.

## 1. Review items in scope

| Review | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| A | 1 Carry the resolved evidence cut through every Gauge consumer | Wholeheartedly agree | **D2 §6.3:** new DESIGN sentences after the `EvidenceCutId` paragraph: `ClaimUse`, `Provenance` and forecast admission take the identifier; only the resolver consumes an unresolved `AsOf`. New comment after `ResolvedCut`.<br>**D2 §6.5:** `GaugeEnvelope` comment is now "internal epistemic half"; the effect-half comment is rewritten as recipient projection, keeping the §35.2 frr-authz → frr-claim reasoning as a "was" note. The Cab paragraph now serializes from the recipient's projection (§27.6 items 6–7), including nested references, certificates, provenance links, pagination and continuation handles.<br>**D2 §6.6:** `PO-EPI-2` gains a recipient-projection fixture (hidden-only commit; actual result bodies checked).<br>**D2 §8.2:** `Provenance.read_set` is split into `cut: EvidenceCutId` (could-read scope for LIC-3) and `used_inputs: ReadSetRef`. New DESIGN paragraph covering construction failure on an out-of-cut used input, and unused eligible inputs that still taint. `ClaimUse` drops `anchor` and gains `cut: EvidenceCutId`. The `UseAssessment` sentence is updated to match.<br>**D2 §8.5:** `PO-EPI-10` gains resolved-cut fixtures (same anchor with a different role or lane, on cold and warm paths; an out-of-cut used input; an unused eligible input still taints).<br>**D2 §8.6:** `EvidenceRead` gains `resolved_cut`.<br>**D2 §10.2:** `ForecastRequest.input_cutoff` becomes an `EvidenceCutId`, and the role plan must match it. | Without this, a warm cache or a retry could rebuild lane, role and could-read from defaults and change what a stored result means. The fix uses the round-2 identifier, adds no new concept, and matches LIC-3 (D3 §11): taint is reachability by the producer's could-read set. Splitting the cut from the used inputs keeps taint conservative and shortens explanations. |
| A | 2 Prove that forecasts were durable before the target period began | Wholeheartedly agree | **D2 §10.2:** the storage paragraph is split into "what is stored" and a new "Commitment order" paragraph. The ledger commits the immutable request first, then appends a §32.4 witness bound to that durable anchor. A real-mode upper bound is obtained after durable acknowledgement; a pre-write sample alone is insufficient; sealed fixtures use their simulated clock. Each of candidate and comparator needs its own witness. Consistent with review F item 3: a lower bound at or after the start establishes lateness, and an absent or straddling witness leaves eligibility unresolved. The BD-0022 crash fixture is named.<br>**Sketch:** `baseline: Option<ForecastRef>`; `ForecastRegistration { request, committed_at }`; new `ForecastCommitWitness { forecast, clock }`; the `admit` comment describes the append and idempotent recovery.<br>**D2 §10.5:** `PO-EPI-13` gains durability-order fixtures (acknowledged after the start; crash before witnessing; identical bytes at two anchors). | A clock read before a buffered write proves only when the service read the clock. A `ClaimId` baseline names a body, not its witnessed registration. Every element of the old paragraph is kept: the as-issued distribution or ensemble, raw and corrected candidates, the seasonal-naive comparator at the same cutoff, the missingness/revision rule, the metric version, the point-forecast fallback, eligibility of cuts at the declared origin, nowcast ineligibility, and the anchor versus clock-witness distinction. The reviewer's rewrite would have dropped several of them. |
| A | 3 Resolve outcomes by publisher lineage | Wholeheartedly agree | **D2 §10.2:** the resolution paragraph is rewritten as a single close at the registered deadline against a pinned Waybill acquisition anchor. It covers publisher-order selection or the contract's mature vintage, mirrors admitted only through equivalence and lineage, an unproved first vintage recorded as non-resolution, and arrival-order ranking as a separate diagnostic track. It persists `Scored`, `Missing` or `Ineligible` with acquisition cut, candidate-release dispositions and reason, and a partial or absent outcome keeps its own denominator. Kept: "check target support, basis and vintage again", the original as-issued track, and zero extra units for revisions.<br>**Sketch:** `resolve(forecast, outcome)` becomes `close(forecast, acquisition: AnchorRef) -> Result<Resolution, Refusal>`, with a "was" comment.<br>**Explanatory paragraph:** "returns the committed receipt" becomes "returns the full committed disposition, including missing and ineligible cases". A missing full stop before **FACT** is fixed.<br>**D2 §10.5:** `PO-EPI-14` gains publisher-order fixtures (opposite arrival orders; a late authoritative original). `GATE-EPI-5` now runs on synthetic releases before the live roster opens. | A first-caller-wins resolver can make a wrong value immutable. `Missing` and `Ineligible` previously had no operation that produced them. The §45 rewiring (BD-0156, BD-0159, BD-0160) is the D10b owner's and is handed off. |
| A | 4 Bind qualification to the evaluated artifact and gate specification | Wholeheartedly agree | **D2 §8.3:**<br>• The qualification guard row now requires an authorized passing check of the registered gate specification for the exact evaluated subject (an artifact digest, or a frozen refit procedure with its origin-level artifacts). Producer and evaluation manifest are both verified. The check stays visible at its actual standing. Kept: "never follows from a successful Gauge check".<br>• Check-record paragraph: the receipt supplies six fields, and only an authorized passing check of the expected specification and subject is eligible for promotion.<br>• "Why" paragraph: adds the model-A/model-B and descriptive-versus-confirmatory substitution cases.<br>• `ResolvedCheck` gains `specification` and `evaluated_subject`, with an adapter comment.<br>**D2 §6.6:** `PO-EPI-4` gains subject and specification fixtures, with a matched control. | Kind and scope alone allow substitution. §40.2's `GateReceipt` already carries gate, spec, check and execution (D10a:330–337), so populating these fields needs only the D10a §39–§40 adapter (hand-off). |
| A | 5 Require a confirmatory forecast receipt for partner shadow | Wholeheartedly agree | **D2 §10.5:** new DESIGN paragraph. The §29.8 R1 → R2 consumer requests its own scoped confirmatory receipt and applies §10.2–§10.4 against the ladder's own thresholds: the 30-forecast floor, the 70–90% band and the e-process. Resolved count and monitoring units are shown separately. An unresolved, descriptive or suspended receipt leaves the promotion unopened. The predicate stays distinct from `GATE-YC-PROSP-01`. The dependence-block fixture and the positive control are included. | The current §29.8 wording admits forecasts filed after the period start and counts 30 rows from one release as 30 replications. Thresholds are unchanged. The §29.8 row itself is D8's (hand-off). |
| A | 6 Make the publisher's reporting interval part of the forecast key | Wholeheartedly agree | **D2 §10.2:**<br>• EP 724 row: key by reporting perimeter and canonical `PeriodRef` (was "week"); crosswalk only witnessed equal periods and segments; keep revised records with their original keys.<br>• Recipe paragraph: adds the reporting calendar and the `PeriodRef` contents; submission deadline, publication time and ingestion anchor kept as separate clocks. Kept: "so a simulator's observation operator reports what the publisher counts", "Shape and unit parity alone cannot admit a crosswalk" and the shared-mistake rationale.<br>• New **FACT** on 49 CFR §1250.1: (a)(1) Sat–Fri for §1250.2(a)(1)–(9), (a)(3) Sun–Sat for (a)(11), (a)(2) the prior calendar month, and (b) Wednesday 5 p.m. ET. CPKC change-log entries cited via Hump §17.9.<br>• New DESIGN: CPKC two-row fixture, with BD-0033 and BD-0159 named.<br>**D2 §10.5:** `PO-EPI-13` gains the period-key fixture. | Verified on govinfo, CFR 2025 title 49 vol. 9, Part 1250 XML. eCFR refused automated access (§4). The reviewer's link points to the Part 1248 PDF; I cite the Part 1250 XML that I read. I did not adopt the reviewer's claim that the STB portal "exposes explicit period start and end fields", because I did not check the portal (§4). |
| A | 7 Carry Canadian interswitching into service and settlement | Wholeheartedly agree | **D2 §6.4:**<br>• New **FACT** on SOR/88-41: s. 2 siding exclusions, s. 3 application, s. 4 equal service, s. 5 empty delivery for loading, s. 6 no charge for the empty legs.<br>• New DESIGN extending the Canadian `PO-EPI-3` arm through §17 service and §§22–23 settlement. It covers the siding versus excluded reload facility, the regulated loaded and empty legs, the zero charge with s. 6 as its reason while resource use is kept, s. 4 comparability, planted double-invoice and dropped-resource mutations, separately scoped car hire, the Rule Book, Tariff and settlement-verifier roles, and the US and Mexican arms as controls.<br>**D2 §6.6:** the `PO-EPI-3` row points to the §6.4 fixture.<br>**D1 App. A.1:** the Interswitching row gains one sentence on SOR/88-41 ss. 2, 4 and 5–6. | Verified on laws-lois.justice.gc.ca (SOR/88-41 full text, read 2026-11-28). A rate-only fixture can pass while an empty leg is billed or its activity disappears. |
| A | 8 Reproduce Mexico's published distance statistic | Somewhat agree | **D2 §10.2**, ATTRAPI fixture row:<br>• **FACT** on SICT Anuario 2025: Cuadro 2.2.10 shows 128,936.2 thousand t, 94,111.6 million t-km and 729.9 km, with the ratio computed (729.91). Cuadro 2.2.11's rounded 2025 row is 128,936 / 94,112 / 730. Both tables cite ATTRAPI as source.<br>• The ATTRAPI methodology page becomes **FACT** (was HYPOTHESIS), because I read it directly.<br>• DESIGN: confirm on the pinned CSV and dictionary; `About::Record` reproduction; shared expected output for Test Track and Yard Check; planted extra traffic type; mean-haul or O-D inference refused. The datos.gob.mx 403 history is kept as a "was" note. | I verified both sources myself. I extracted the SICT PDF, printed p. 83 (PDF p. 84), locally. The ATTRAPI page loaded with no 403. I changed two things. First, the reviewer kept the monthly methodology as HYPOTHESIS; it is FACT for the page's statement, and the CSV and dictionary stay unseen. Second, the reviewer's "the tonne-km footnote names multiple traffic classes" leaves out that Cuadro 2.2.11 prints **two** notes marked "a": the second lists local, received, transit and *remitido* traffic. So the annual table does not fix the net-tonnes perimeter, and the row now says so. |
| A | 9 Make a flip margin reproducible and actionable | Wholeheartedly agree | **D2 §9.3:** the flip-margin row is rewritten. It pins the reference case, option pair or requirement, domain and named axis or path. It reports a checked no-flip bound and the nearest witnessed reversal in native units. An unproved reversal is an upper bound. A multidimensional minimum needs a registered distance and an optimality witness. Feasibility loss, value reversal and unresolved search are kept apart. Kept: "unbounded finding", probability unstated, and the siding-investment example. The `FlipMargin` comment is updated.<br>**D2 §9.4:** `PO-EPI-11` gains the flip-path fixture, including the hours-to-minutes invariance. | "Smallest perturbation" had no order on mixed units, so a solver or agent could treat the first counterexample as the nearest. |
| A | 10 Make the micro and capital bets use their owning gates | Somewhat agree | **D1 §2 BET-2:**<br>• Falsifier: TA-1D (T-KERN-16) per class; the M1 floor after one queue-and-layout redesign; D0 (T-KERN-4). The M2 target (GATE-KERN-8, ≤ 1.1 µs/event) is a separate outcome under ID-33.<br>• Gates: GATE-KERN-1/8, GATE-MICRO-1/2/3, KILL-KERN-D0, KILL-MICRO-LIVE.<br>• Fallback: key refinement, then T2a-live, then KILL-MICRO-LIVE; a missed M2 target budgets 72 min; a D0 failure goes to KILL-KERN-D0.<br>**D1 §2 BET-5:**<br>• Falsifier: the §25.7 three-part "and" (median/p95 interaction, ≤ 2% exact-case regret, no forced bundle), with fewer than 10 exact cases giving `Unresolved`.<br>• Gates: GATE-CAP-1/2/3, KILL-CAP-1/2.<br>• Fallback: additive only on classes that earn `Additive`; G-CAP-3 "heuristic, unbounded"; KILL-CAP-2 screening. | I checked every gate and threshold against D5 §15 (lines 1198–1215) and D7 §25.7 (lines 1653–1854). I departed from the reviewer's text in two places. First, the reviewer's BET-2 statement dropped "running-time and headway", "from a short line to the continent", "at a fraction of the cost" and the B2 provenance, and I kept them. Second, the reviewer removed BET-5's bet-level falsifier. I kept a corrected one ("falsified if most registered decision classes earn `Additive`"), because a bet needs a falsifier above the per-class level and this keeps the original "most decision classes" intent without the "or" error. |
| A | 11 Bring the overview and checker into agreement | Somewhat agree | **D1 title block:**<br>• Version row: "this assembly incorporates review rounds 1–3"; Appendix K records the history.<br>• Date row: "(revised 2026-11-28)".<br>• Binding inputs row: names Appendix L.<br>• "How to read": Appendices A–L.<br>**D1 §0.2 condition 6:** keeps the spine §11 wording and appends "every substantive output carries Gauge labels and an explicit evidence-role disposition". The proof is a `Claim` or a typed artifact with resolvable references (§8.1, PO-EPI-8), with `RoleBinding` including `NotEvidenceForFitOrScore`. Checked by: §7, PO-EPI-5, GATE-EPI-7 and the §39.4 checker.<br>**D1 §0.4:** the implementing-agent row gains Appendix L.<br>**D1 §0.5:** the Trip Plan row lists `frr-plan` (solver-free schema and checks) and `frr-plan-solve` (engines), citing ID-57. | I departed from the reviewer's text in two places. First, I kept spine §11's condition-6 sentence verbatim, because the spine is binding, and appended the clarification instead of replacing it, so no binding change is needed. Second, the reviewer's "round-2 assembly" would already be stale in the round-3 assembly. The §39.4 rows 5 and 6 are D10a's (hand-off; this matches review F item 9's §39.4 hunk). |
| F | 9 Appendix A.2 hunk: one claim wire type | Wholeheartedly agree | **D1 App. A.2:** the row is renamed "Check kind / claim type" (was "Check kind (claim type)"). It now says the two are not synonyms. `CheckKind` is on the §40.2 receipt; through the §8.3 mapping it determines `ClaimType`. `Integrity` and `DecisionEvidence` have their own check kinds and no MF-1 claim type. There is one `frr-core` wire definition, and `CheckReceiptRef` carries no kind. §39.2 owns the semantics and `GATE-EPI-7` lints. Kept: "independently of evidence class, role and colour". | The old row implied synonymy and could steer a renderer into promoting an integrity receipt as a holdout claim. The other hunks of F9 (§39.1, §39.3, §39.4) are D10a's. |

**Counts:**
- Wholeheartedly agree: 9 (A1, A2, A3, A4, A5, A6, A7, A9, F9).
- Somewhat agree: 3 (A8, A10, A11).
- Disagree: 0.

## 2. Proposed changes to binding decisions

**None.** No item adopted here reverses PLAN_SPINE, B8, MF-1…18 or ID-1…57:
- **A11:** condition 6 keeps spine §11's sentence. The appended clause is an interpretation that the spine's own "evidence roles" already implies, through D2 §7.2's `RoleBinding`.
- **A10:** applies DR-2, ID-33 and C-B5-01 as adjudicated. It is a correction to the summary text, not to the gates.
- **A1:** keeps LIC-3 unchanged. The cut's could-read set still drives taint.
- **A5:** keeps §29.8's thresholds.

## 3. Unprompted MOR_FOLD_IN and INTEGRATION_DECISIONS checks

- **ID-40 sweep.** I checked every "reconcil…" in D1 and D2. All are partner reconciliation (the M-P lane), bookkeeping (ID-40 case b), or the GATE-EPI-7 lint text. No violation.
- **MF-1.** Check kinds are kept distinct from claim types (F9) and from evidence class, role and colour.
- **MF-11.** The dependence-adjusted count is unchanged.
- **ID-57.** Applied in the Trip Plan row. ID-52 is unchanged.
- **Typo.** Restored the missing full stop before **FACT** in the D2 §10.2 explanatory paragraph.

## 4. Could not verify, or deliberately not adopted

- **eCFR.** ecfr.gov redirected with HTTP 302 to `https://unblock.federalregister.gov/` for both §1250.1 and §213.240, which is an automated-access block. I did not work around it and used no spoofed or browser headers. I used the official annual CFR on govinfo instead:
  - [Part 1250 XML](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol9/xml/CFR-2025-title49-vol9-part1250.xml);
  - [Part 213 XHTML](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol4/xhtml/CFR-2025-title49-vol4-part213.html);
  - [§213.240 XML](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol4/xml/CFR-2025-title49-vol4-sec213-240.xml).
- **ATTRAPI monthly CSV and data dictionary.** Not seen. The page's methodology statement is FACT, and admission on each pinned release stays DESIGN.
- **STB EP 724 open-data portal fields.** I did not check the reviewer's claim that the portal "exposes explicit period start and end fields", so it was not adopted.
- **STB rail-service-data change log.** Not re-read this round. The CPKC dates are cited through Hump §17.9 (D5, read 2026-11-27).
- **SICT Cuadro 2.2.11.** It prints two notes marked "a". The attachment of the second (local, received, transit, *remitido*) is not unambiguous, which is recorded in the row as a limitation.
- **ID-52's 2012-05-29 effective date for 77 FR 12408.** Taken from D5 §20.4 and E.13. Not re-read.
- **Definition of "continuous rail test".** The Part 213 text I read (govinfo, 2025) has no "means" definition of the term. The new glossary row therefore describes it by §213.240(e)'s report-then-field-verify process and by the stop-and-verify alternative named in (c).

## 5. R2 carry-over

| Row | Applied | Where | Notes |
|---|---|---|---|
| CO-5 (§213.237 rows to match D6 §18.5; the two-year response is (d)(1); add the §213.240 branch) | Yes | **D1 App. A.1** | **Service failure** row is rewritten:<br>• the (j)(3) definition (compound fissure, transverse fissure, detail fracture, vertical split head);<br>• unknown cause stays unresolved;<br>• the owner-defined 12-month period;<br>• the (d) 45-day notice;<br>• the **(d)(1)** two-year response (10 mgt, or Class 2 until the target is met, in the area with the most failures);<br>• the (d)(2) single-failure rule;<br>• (e) marking as a separate obligation;<br>• a pointer to §213.240.<br>The § column is now §18.5. **New row "Continuous rail testing (US)":**<br>• the election and the §213.113(b) exemption;<br>• (c) designation before the test;<br>• (e)(1) 84 h; (e)(2) 36 h for A, A2 or B; (e)(3) immediate protection; (e)(4) not a defect until verified; (e)(5) most restrictive action pending; (e)(6) the exception;<br>• the (g) annual report within 45 days after the **calendar** year, with its fields;<br>• the difference from §213.237's owner-defined period.<br>All re-read on govinfo 2026-11-28; this matches D6 §18.5 lines 360–370. For I3/I4 (CO-9): §213.240(g) is verified FACT on govinfo and can be cited from there. |
| CO-10 (Deadhead and limbo rows to match E.13 and PO-DET-2) | Yes | **D1 App. A.1** | **Deadhead** row gains:<br>• rule 7.7's detail: an overrun over 4 h (duty beyond 16 h) extends the following minimum rest by the time beyond 12 h (TC page re-read 2026-11-28);<br>• rest of 12 h at home and 10 h away (rules 8.1–8.3);<br>• the CA–US crossing: rule 7.4 counts duty in both countries, rule 7.11 uses the duty-start zone, and `PO-DET-2` plants it;<br>• pointers to §20.4 and E.13.<br>**Limbo time** row gains:<br>• the arithmetic (11.5 h + 3 h = 14.5 h, of which 2.5 h is beyond 12 h);<br>• the three distinct outputs: 14.5 h to the 276 h limit, 2.5 h to the cap, 2.5 h of additional rest;<br>• T-KERN-14, `PO-CREW-4`, E.13 and BD-0094. |

## 6. Validation items

- **VALIDATION_round2.** None of its residuals falls in my sections:
  - IDs lost: 0.
  - None of the 24 "reconcil*" lines for manual ID-40 checks lies in Part 0–II or Appendix A. The nearest is L14161, which is §39.4 (D10a).
  - Multi-definition candidates: none in my sections (F-02, F-03, KILL-PHYS-GYM and T-ECON-13 are elsewhere).
  - Unlabelled sections: none.
- **Fresh-eyes top-10 fixes.** None targets D1 or D2, as the coordinator noted.

## 7. Validation items (R2 fresh-eyes)

| Item | Disposition | Where |
|---|---|---|
| §5 B3: round-history annotations in normative text | **Applied.** Every body-text round annotation in D2 is now either a one-line "was …" provenance note or removed where it only labelled a fixture:<br>• the `UtcInstant`, `actor_delivery`, `EffectEnvelope`, `Level`, `ReviewInstant`, `ScopeKey` and "fields on ForecastRegistration" comments;<br>• "Round 0 folded this case";<br>• "Round 0 called 0.9704…";<br>• "Round 1's Hump sketch…";<br>• "the round-1 key revisions";<br>• "Round 1 put a free kind";<br>• "(fresh-eyes validation, fix 3)";<br>• the seven "(round 2)" fixture labels in PO-EPI-2, PO-EPI-10, PO-EPI-11, PO-EPI-13, PO-EPI-14 and GATE-EPI-6/7.<br>The D1 body had no remaining round annotations. Header and drafter-note comments, which the assembly strips, keep the history and now point to this log. | D2 §6.3, §6.5, §7.2, §7.3, §7.5, §8.2, §8.3, §8.6, §9.3, §9.4, §10.2, §10.5; D2 §6.6 |
| §5 B4: the ID-52/ID-57 split retold many times | **Applied.**<br>• Title-block Binding inputs row: the retelling is removed; the row now names Appendix L, which reproduces every ruling verbatim.<br>• §0.6 item 9: the only remaining mention, one clause pointing to Appendix L.2.<br>• §0.5 Trip Plan row: cites "ID-57" only.<br>• The drafter-note line in the stripped comment is left as history. | D1 title block, §0.5, §0.6 |
| §5 B5: HOS and limbo restated in about seven places | **Partly applied.** The HOS row now says §20.4 owns the clause-by-clause mapping (US-A1…US-E and the Canadian instance) and that the row summarizes it. The Deadhead row points to §20.4 and E.13.<br>I did **not** reduce the rows to one-liners, for three reasons:<br>• they carry verified primary-source citations;<br>• the HOS row holds a detail §20.4 lacks (the passenger effective date 2024-11-25);<br>• CO-10, an operator carry-over, explicitly asked for alignment and more content.<br>Shortening them would lose content, and the rules forbid that. **Round-4 item:** once §20.4 (D5) carries the passenger date, the glossary HOS, Deadhead and Limbo rows can shrink to definitions plus links. | D1 App. A.1 |
| §5 B8: four ID-history logs (§0.3 named) | **No change.** §0.3's collision table is a set of live writing rules (for example "DH-…, never DR-*", "write rung R3"), not an old → new log. The old → new crosswalk already lives in App. B.5 and B.6. Removing the rules would lose them. | D1 §0.3 |
| §5 smaller item: the four hard-wired flags spelled out six times | **Applied in D2.** §6.5's Cab paragraph now refers to "the four flags named in §0.4 (item 1 of its key sentences)" instead of listing them again. §0.4 keeps the canonical list. The `real_carrier_forecast` mention stays where §6.5 says a forecast of a published measure never sets it. The other copies (§28, §31, §29) are in other owners' files. | D2 §6.5 |
| §5 smaller item: the §0.4 at-a-glance table pairs EC-n with R-n | **Applied.** It is now two tables with the same rows: effect classes (EC-0…EC-6, §29.3) and rungs (R0–R5, §29.8). A new sentence states that the scales are independent and that EC-n does not correspond to R-n. | D1 §0.4 |
| §4.1 items 5–6: shipper and carrier IDs have three or four names | **No glossary change needed; round-4 item.** Neither the glossary nor Part II names `CustomerId`, `ShipperSiteId`, `PartyId`, `PartyRef`, `RailroadId` or `CarrierId` (grep, 2026-11-28). D7 §22 (I4) still uses `ShipperSiteId`, `CarrierId` and `PartyId`, and I see no single choice yet. **Round 4:** once I4 settles the names in §22, add one glossary A.2 row per settled identifier (shipper or party, carrier) under that name, with the deprecated aliases as "was" notes. | — |

## 8. Hand-offs to other owners (not edited here)

- **D8 §29.8.** Rewrite the R1 → R2 row to consume a live §10 confirmatory receipt (review A item 5's companion diff). Thresholds stay unchanged.
- **D9 §32.4.**
  - `ClockReading`: change "stored with the commit" to "appended for the named durable commit", and keep `commit` as the equality check.
  - Line 193 still names `ForecastRegistration.clock: ClockWitnessRef`. It is now `ForecastCommitWitness.clock`.
  - Review F item 3's `earliest: Option<UtcMillis>` change is consistent with the new D2 §10.2 wording.
- **D10a §39–§40.**
  - The adapter populates `ResolvedCheck.specification` (gate, spec and check tuple) and `evaluated_subject` (from the evaluation manifest linked by `execution`).
  - §39.4 rows 5 (determinism receipts by class) and 6 (Claim references and role dispositions), per review A item 11 and review F item 9.
- **D10b §45.**
  - BD-0156, BD-0159 and BD-0160: rewire per review A item 3 and review F item 3, so BD-0159 is fixture-only and precedes BD-0156. GATE-EPI-5 now says the fixture receipt precedes live enrollment.
  - BD-0033: the CPKC period-key fixture.
  - BD-0159: the admission mutation.
- **D7 §§22–23 and §26, and D5 §17.** Rule Book supplies the interswitching applicability receipt. Tariff selects the charge per movement. The settlement verifier checks the s. 6 zero-charge reason and keeps the empty leg's activity. Hump keeps the inventory and work.
- **I3 and I4 (CO-9).** §213.240(g) is verified on govinfo (2025 edition, read 2026-11-28).

## 9. Sources checked (2026-11-28 unless noted)

- **49 CFR §1250.1 and §1250.2.** [govinfo CFR 2025 vol. 9, Part 1250 XML](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol9/xml/CFR-2025-title49-vol9-part1250.xml).
- **49 CFR §213.237 and §213.240.** govinfo CFR 2025 vol. 4: [Part 213 XHTML](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol4/xhtml/CFR-2025-title49-vol4-part213.html) and [§213.240 XML](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol4/xml/CFR-2025-title49-vol4-sec213-240.xml).
- **Railway Interswitching Regulations, SOR/88-41, ss. 2–6.** [Full text](https://laws-lois.justice.gc.ca/eng/regulations/sor-88-41/FullText.html).
- **Transport Canada, Duty and Rest Period Rules for Railway Operating Employees.** Rules 7.4, 7.7 and 7.11 re-read.
- **SICT, *Anuario Estadístico 2025*.** Cuadros 2.2.10–2.2.11, printed p. 83. PDF: 20 MB, not an archive, downloaded with curl into its own folder because WebFetch's 10 MB limit refused it.
- **ATTRAPI, *Datos abiertos* methodology page.** https://www.gob.mx/attrapi/acciones-y-programas/datos-abiertos-441357 (readable, no 403).
- **Plan cross-checks (read-only).**
  - D5: §15 gate register (lines 1198–1215), §17.9 (line 1978), §20.4.
  - D6: §18.5 (lines 333–370).
  - D7: §25.7 (lines 1653–1854).
  - D9: §32.4 and PO-DET-2.
  - D10a: §40.2.
  - D10b: E.13.
  - D11: Appendix L.

## 10. Scratch files created (none deleted)

All under `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/`:
- `src_1250/p1248.txt` and `src_1250/p1248_raw.txt` (about 100 KB): text from the govinfo Part 1248 PDF.
- `dl_sict_anuario/Anuario_SICT_2025.pdf` (20 MB).
- `sict_txt/p82_86.txt` (31 KB).

WebFetch also saved one PDF at `/Users/jemanuel/.claude/projects/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/tool-results/webfetch-1795881984331-xhhmog.pdf`.

The 20 MB SICT PDF is the only sizeable file. It is left in place, and removal is the operator's call. No subagents were started.
