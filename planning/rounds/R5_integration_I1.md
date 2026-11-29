# Round 5 integration log, I1 (D1 title block, Part 0, Part I and Appendix A; D2 Part II Gauge)

Integrator I1, 2026-11-28.

**Inputs:**
- `R5_review_A.md` items 1–9;
- `R5_review_F.md` item 9 (Appendix A hunk only), plus a companion edit for item 1;
- `R4_carryover.md` rows CO4-I5-6, CO4-I4-5, CO4-I2-5 and CO4-I6-5 (my part), plus CO4-I1-1, which I raised;
- `R4_validation_fresh_eyes.md` §2, §3 (Flow D, per the coordinator's message) and §5;
- `VALIDATION_round4.md`.

**Binding rules:** PLAN_SPINE, B8, MOR_FOLD_IN (MF-1…18) and INTEGRATION_DECISIONS (ID-1…57).

**Files edited** (Edit tool only): `planning/drafts/D1_part0_partI.md` and `planning/drafts/D2_partII_gauge.md`. This log is new. Rows were appended to `R5_carryover.md`. No other file was touched.

**Scratch checks:** two read-only scripts in the session scratchpad, `i1r5_tablecheck.py` and `i1r5_tylint.py`.

## 1. Review items

| Review | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| A | 1 Gate-use decision for promotion | Wholeheartedly agree | **D2 §8.3**, qualification row: rewritten. It resolves the §21 qualification and, where a gate governs the promotion, the registered §40.1 gate use. Each selected check still needs its specification, producer and evaluation manifest verified, and promotion also needs the passing `GateUseDecision`. The row explains the parity-leg and different-run failures. Kept: the rolling-refit sentence and "never follows from a successful Gauge check". Cab now explains an unmet use. **D2 §8.6**: `EvidenceRead` gains `verify_gate_use` with a comment, and the gate-register index row says what its `decision` digest addresses. **PO-EPI-4**: gate-use fixtures (unrelated runs against a same-run use fail; the matching-run control passes; pure port vs production adapter). | §40.1 already has the consumer predicate, but Gauge accepted a single passing check, so authentic evidence could promote prematurely. The adopted text reuses §40.2's existing record, so no new ID is needed. I added "where a gate governs", because D4 `Qualification.gate` is an `Option`. |
| A | 2 Pair forecasts by roster slot | Wholeheartedly agree (design). The diff's condensation of the seasonal-naive paragraph was not taken. | **D2 §10.2**: two sentences of the seasonal-naive paragraph replaced. A comparative candidate now binds the comparator's slot before enrollment, and an unmatched season leaves that slot without an eligible comparator. `ForecastRequest.baseline` is now `Option<ForecastSlotRef>`, with a "was" comment. **Roster-slot paragraph**: admission checks the roster-linked `baseline` slot; the arms commit in either order; a new "Pairing at close" rule (join by pinned slots, a pair disposition for an unfilled or ineligible comparator, the standalone score and issued count kept, late material diagnostic only, one disposition per roster pair and track). Kept: "Without the slot…". **PO-EPI-13**: pairing fixtures (candidate-first, comparator-first, absent, late comparator, fallback track). | A real worker-order dependency, and an unmatched season could block a timely candidate. The diff's rewrite would have dropped "information-bearing", "when no distribution is issued" and the "was an unspecified seasonal-naive" provenance, so only the comparator sentences were replaced. |
| A | 3 Validity at uncertain and exact boundaries | Wholeheartedly agree | **D2 §6.3**: new "Validity membership" paragraph covering: half-open windows; the definition of a compatible window; affirm, inactive, supported and unsupported traversals; mixed → `Unresolved`; empty set → `Conflicted` (the existing `Availability` names); `Open` vs `Unbounded`; the 10:00 handoff example; consumed by §12.7's operating-leg witness. **D2 §8.6** `TimeBound`: `Open` comment sharpened; new `Unbounded { witness: ClaimId }`. **PO-EPI-1**: membership fixtures. | The query result at censored endpoints was implicit, and treating intersection as coverage can admit an infeasible NS-2 detour. Fixtures went into the PO row, not prose, following the R4 practice. |
| A | 4 Invalidate current use on a binding correction | Wholeheartedly agree | **D2 §8.2**: the current-use context lists the authorized dependency heads, and the cache key binds the applicable head versions (both replacements). New "Dependency heads" paragraph: same-instant correction; trusted anchor under the principal's delivery projection (CF-02); `Stale` or `Conflicted`; another period is unaffected; joins the §29.7 send-boundary recheck; historical replay unaffected; FrankenMining INV-013 cited. **§8.6** `CurrentUseView`: new field `dependency_heads: AnchorRef`. **PO-EPI-10**: dependency-head fixture. | A real gap: a same-instant correction left warm current answers valid. FrankenMining INV-013 was checked (read-only; mining plan line 613). |
| A | 5 Spend confirmation error across alternatives | Wholeheartedly agree | **D2 §10.4**: new "Confirmation family" paragraph (one budget per selectable claim; the §28.8 principle; members and allocations pinned in the score or monitor plan; a fixed allocation by default; an append-only allocation record; no reset on rename; preselected single arm; post-hoc arms descriptive). It includes the 1 − 0.95²⁰ ≈ 0.64 rationale (checked: 0.6415). **PO-EPI-15**: confirmation-family fixtures (BD-0187/0188/0190 roles). | §10.4 never said which streams share a budget when a winner is selected. Aligning with §28.8's selection family (ID-49) keeps one principle plan-wide. |
| A | 6 Canadian interswitching distance and remedy | Somewhat agree | **D1 §1.1**: the interswitching sentence now names ordinary interswitching, the endpoint of the continuous movement, case-specific deeming (s. 127(2)–(4)), the separate track-distance rate zone and long-haul (s. 129). **D2 §6.4**: new paragraph. FACT: s. 127(2)–(4) and s. 129(1), both current to 2026-11-12 and read today; SOR/88-41 s. 7(1), track-distance measurement. HYPOTHESIS: the Agency's straight-line reading. DESIGN: `PO-EPI-3` consumes §26.4's PO-REG-5 28 km / 43 km zone-4B control, and the two distances are separate predicates. **D1 A.1** Interswitching row: track-distance zone (s. 7(1)) and s. 129 added. | I agree with the wording and the fixture. I could not verify the reviewer's new FACT (§7): every CTA page failed, so the straight-line reading stays HYPOTHESIS, matching D7 §26.4 and D3. |
| A | 7 Preserve the issued quantile grid | Wholeheartedly agree | **D2 §8.2** `ClaimValue`: new `Quantiles(Vec<(CoverageLevel, Q)>)`. **§10.3**: the quantiles row is replaced (issued form; strictly increasing levels; nondecreasing values; pre-enrolled levels; WIS with frozen weights and normalization; a grid alone is ineligible for CRPS or PIT; GATE-YC-PROSP-01 unchanged; "was" note). **PO-EPI-14**: quantile-grid fixtures, using the worked value 26 (checked: 6 + 10·2). | Without a grid shape, implementers had to choose between rejecting and inventing tails, which gives different CRPS values. The variant reuses existing types. |
| A | 8 Decidable fallback for the segment traffic query | Wholeheartedly agree | **D1 §5 NS-7** *After*: the segment × period answer has its own estimand and support. If the answer is unsupported, or `KILL-YC-4` withdrew it (BET-1, §21.9), the answer is an evidence-gap card. The four native-scope Claims stay as a list beside it, never filling the segment field. Shared-track shares need independent attribution (`RC-202`, which D2 §8.3 defines). *Measurement* gains the two-case acceptance check. | An acceptance check could otherwise pass an adjacent measure in the segment field. I kept the list format and named the withdrawing kill row. |
| A | 9 Title block | Somewhat agree | **D1 title**: the callout now separates an admitted filing, reproduced exactly at its own scope, from a model claim about real carrier operations, which waits for measured error (§6.5). Version row: "Appendix K records the review rounds incorporated in this assembly". | The version row was simply stale (round 4 landed). For the callout, I kept "Every number it emits says how it is known" rather than the diff's "Every substantive result…". The original is more precise and matches "no naked decision quantities". |
| F | 9 EP 787 (Appendix A hunk) | Somewhat agree | **D1 A.1** EP 787 row: a separate weekly Class I collection under part 1251. OETA is over shipments that moved in manifest service in the week, delivered no later than OETA + 24 h. The deadline is one-sided (early is on time), and a missed shipment stays in the denominator. US-only manifest traffic, with the bad-order-during-shipment exclusion. ISP is scheduled spots and pulls requested before the cut-off and performed in window, measured per car, by system and division. A carrier-cancelled window's planned spots and pulls are failures, a customer-caused miss is "not counted as a failure", and the (b)(2) exclusions apply. §17.8 owns the full rules; "was" note; § column adds §17.8. | Verified against the codified §§1251.2(a)–(b) text (govinfo, read in two segments today). The old "excludes shipper-caused misses" misstated (b)(1)(iv). I did not reduce the row to a bare §17.8 pointer as the diff does: the glossary must stay self-contained, so the explicit exclusions were kept. The App. I and App. J hunks belong to I6 and I2. |
| F | 1 Week-0 archive completeness (companion) | Wholeheartedly agree (companion edit only) | **D1 §1.11** Week 0 row: names §11.5's targets, including the separate EP 787 OETA and ISP files and the per-carrier workbooks. The demo is now "join the frozen inventory to its dispositions, re-hash every capture and restore it by hash from the second authorized copy; a missing target shows as a filed `Lost` disposition". | D1's summary had the same omission F1 found in §43.4, and D3 §11.5 already requires restore from the second copy. The D10b hunks are I6's. |

**Not mine.** I read these items but they target other files:
- F2–F8 and F10 (D9, D10a, D10b);
- the F9 Appendix I hunk (D10b) and Appendix J hunks (D3);
- the F1 D10b hunks.

Counts, over the 11 items acted on (A1–A9, F9 and the F1 companion):
- **Wholeheartedly agree: 8.** A1, A2, A3, A4, A5, A7, A8 and F1 (companion).
- **Somewhat agree: 3.** A6, A9 and F9.
- **Disagree: 0.**

## 2. Proposed changes to binding decisions

None. No adopted item reverses PLAN_SPINE, B8, an MF or an ID.

- **§0.4 item 2** labels "agents prepare, humans authorize" an owner default (OD-10, MF-14). This applies MF-14 and OD-10 ("labelled as defaults") to a case-author default (E011, U03, ERR-5).
  - It keeps B8 §1.3 (C-B3-01) and spine principle 10 as the structure.
  - It keeps OD-02 and OD-03 as the only ways to relax it.
  - It states that the movement exclusion is not an owner default (ID-2, ID-51, MF-13).
- **A5** reuses ID-49's selection principle and does not change α.
- **A6** keeps D7 §26.4's HYPOTHESIS label.

## 3. R4 carry-over

| Row | Status | What changed |
|---|---|---|
| CO4-I5-6 | Done | **D1 A.2**: new `CompanyId` row (gym firm; resolves to `RailroadId`, `PartyId` and `FirmId` only through the dated `CarrierBinding`, §22.3; `CarrierId` retired). The Refusal row now names RC-313 and RC-314 under 3xx, the latter with exit 9 and ID-40 case (b). 6xx now covers session, transport and environment conditions (RC-611…617). All were checked against D8 §31.6–§31.7. New rows: `DraftRoute` (D8 §29.6 enum, RC-308), Selection family (D8 §28.8 step 2, ID-49) and `K_max` fixed slots (D8 §27.12). |
| CO4-I4-5 | Done (optional) | **D1 A.1**: new row "Prairie extended interswitching (CA)", owned by §26.3–§26.4.<br>• FACT from the s. 127 point-in-time version of 2023-09-20, read today ("Version of section 127 from 2023-09-20 to 2025-03-19"): s. 127(2.1) as quoted (in whole or in part in MB, SK or AB; 160 km; outside 30 km) and s. 127(5).<br>• Dates are 2023-09-20 to the 2025-03-20 sunset.<br>• "Zone 5" stays HYPOTHESIS, as in D7 §26.3.<br>• Bill C-39 is hypothetical only.<br>• The Interswitching row now points to the new row. |
| CO4-I2-5 | Done | **D2 §8.6** index notes repointed to the definitions the owners now provide:<br>• D3 §11.3: `VisibilityRelation`, `AvailabilityWitness`, `SeriesSegment`.<br>• D3 §12.5: `NetSpanVersionRef` → `SpanRef`; `SpanSetVersionRef` → `SpanSet`; `LayerObjectVersionRef` → `NetObjectVersion` on the Roadbed home.<br>• D4 §14.3: `ScenarioSpec`, `ScenarioObject`.<br>• D4 §21.3: `Qualification`, `ValidityDomain`.<br>• §27.8 now lists `PrincipalId`, and D9 §35.1's `frr-core::lane` carries `LicenceLane` and `Taint`.<br>Still open, kept as hand-offs: `AssetVersionRef` (§18.3), `ActorObjectRef` (§27), and `AccessScopeRef`, `AttestationRef`, `PermissionRevisionRef` and `OwnerRef` (§29).<br>Optional glossary rows added: Sealed use (D3 §11.3), Commit-outcome matrix (D3 §11.4, PO-SRC-11), Shortline-1 physical cards (D4 §14.4) and Selection family (above). |
| CO4-I6-5 (my part) | Done | **D1 §0.4 item 2** is now the plan's one statement of "owner default (OD-10, MF-14)":<br>• **Why it is a default.** It comes from E011, not from an owner statement. U03 leaves the envelope open, and MF-14 requires labelling.<br>• **How to relax it.** Only through OD-02 and OD-03. E-SIGN makes commercial standing delegation lawful (MF-13).<br>• **Basis.** B8 §1.3 (C-B3-01) and spine principle 10 stay cited as basis and structure, with every original sentence kept.<br>• **Item 1.** The movement exclusion is not a default (ID-2, ID-51).<br>It names D6 §18.1, D7 §22.1 and §23.1, and D8 §29.1 as the citing sections. The hand-offs to I3, I4 and I5 to cite it are in §6. |
| CO4-I1-1 (a) | Closed | BET-9 now cites "owner row §15.22, adopted in round 4". D5:1439 holds KILL-KERN-CONT in §15.22, so the old "register-owned in §40.3 until §15 adopts it" was a stale pointer. |
| CO4-I1-1 (c) | Done in D2 | D9 §32.2 holds the one `Tick`. D2 `TickWindow.start_ms`/`end_ms` and `SimCursor.tick` are now `Tick` (they were bare `i64`, which §32.2 forbids), and the §8.6 foundation row indexes `Tick`. D5 §15.4's alias remains I3's (CO4-I6-6 (a)). |
| CO4-I1-1 (b) | Open (I3) | `AssetVersionRef`: D6 still defines no target (grep of D6 today). |

## 4. Validation items

1. **Fresh-eyes §3, Flow D (US → Canada carload; coordinator item).** I checked every Flow D term that D1 or D2 defines or uses. One break was found and fixed:
   - **The break.** "CAD" was used in two senses and defined in neither:
     - computer-aided dispatch in §1.1, §1.8 and NONGOAL-05;
     - the Canadian dollar in NS-5 and the Minor units row, which Flow D relies on for "CAD certified at M2".
   - **Fix:**
     - §1.1 now expands the first use: "computer-aided dispatch (CAD)";
     - a new A.1 row "CAD" gives both meanings (§1.1, §1.8 and NONGOAL-05; `Currency::Cad`, D9 §32.3).
   - **Checked, no break:**
     - Interchange row. It is consistent with §22.3, and with BD-0192's rule that a through-carrier crossing without a custody transfer is not an interchange. §3 #14's `FacilityId` vs `InterchangeId` split is in D3 §12.5 (hand-off).
     - Commercial keys row: `InterchangeId` and `ChargeId` match §22.3.
     - Minor units. It lists USD, CAD and MXN, which matches `Currency { Usd, Cad, Mxn }`, so #12's `Ccy` is §22's.
     - Car hire row.
     - Interswitching and Prairie rows, which match §26.3–§26.4.
     - `Jurisdiction` and `Country` are not used in D1 or D2 (CO4-I6-3 is queued elsewhere).
     - D2's Flow D surfaces are only the §6.4 Canadian arm, which A6 now sharpens.
2. **Fresh-eyes §2 and §5.** All ten R3 fixes landed. The report judges Parts 0–II steady, with no structural work left, and raises no other D1 or D2 item.
3. **VALIDATION_round4.** No residuals fall in my sections.
4. **Found myself** (fixed, logged above):
   - the stale BET-9 pointer;
   - the stale §8.6 owner notes;
   - D2's bare-`i64` ticks against §32.2;
   - the Prairie glossary claim "Zone 5", which I first wrote as FACT and corrected to cite §26.3's HYPOTHESIS before finishing.
5. **ID-40.** Post-edit grep of "reconcil*" in D1 and D2: every use is partner-record or bookkeeping:
   - D1 §0.5, A.2 Check kind and A.2 Reconciliation;
   - the new Refusal row's RC-314, explicitly ID-40 case (b);
   - D2 GATE-EPI-7, §8.3 claim-type row, §8.5 receipt path and §10.5.
6. **Lints.**
   - Table pipe counts are consistent in both files (`i1r5_tablecheck.py`: no mismatches).
   - The rough D2 sketch lint (`i1r5_tylint.py`) finds every type in the Rust sketches defined in Part II or named in the §8.6 index. The only hits are one-line enum variants and an ID fragment.
   - New sketch names: `Unbounded` and `Quantiles` (variants), the `dependency_heads` field and the `verify_gate_use` method. Each uses existing indexed types (`AnchorRef`, `ContentHash`, `ClaimUse`, `CheckReceiptRef`, `CoverageLevel`).
   - No new gate, PO, kill, OPEN or GB IDs, and no retired ID reused.

## 5. Hand-offs to other owners

Each hand-off is also a CO5-I1-n row in `R5_carryover.md`.

- **I2 (D3, D4)**
  - D4 §21.3: a gated `Qualification` should carry the `GateUseDecision` digest that D2 §8.3 now verifies. Today `gate` names only the admitting `GateReceipt` (A1).
  - D4 §21.9: a fixed or sequential GATE-YC-PROSP-01 promotion cites its allocated confirmation-family decision receipt (A5).
  - D3 §12.7: the dated operating-leg witness consumes D2 §6.3's half-open membership rule, with mixed membership unresolved and the whole-leg coverage test (A3).
  - D3 §12.7 and App. J SRC-CA-014: keep the CTA straight-line reading HYPOTHESIS unless independently read, and tell I1 if it is, so D2 §6.4 moves with it (A6).
  - D3 §12.5: when resolving fresh-eyes Flow D #14, note that D1's glossary follows §22.3 (`InterchangeId`) and BD-0192 (a crossing without custody transfer is not an interchange).
- **I3 (D5, D6)**
  - D6 §18.1: cite D1 §0.4 for the owner-default label (CO4-I6-5).
  - D6 §18.3: `AssetVersionRef` is still open (CO4-I1-1 (b)).
  - D5 §15.4's `Tick` alias is still open (CO4-I6-6 (a)); D2 now uses §32.2's `Tick`.
  - Optional, D5 §17.8: F9's synthetic OETA case would be a useful §17.8 fixture. With three eligible shipments, one 30 h early and one exactly 24 h late are on time, and one missed stays in the denominator, giving 2/3. A cross-border shipment lies outside.
- **I4 (D7)**
  - §22.1 item 7 and §23.1 item 7: cite D1 §0.4's label.
  - §26.3–§26.4: Rule Book supplies the operative instrument behind a `TimeBound::Unbounded` witness where an instrument establishes an unbounded endpoint (A3).
  - Keep the straight-line HYPOTHESIS aligned with D2 §6.4 (A6).
- **I5 (D8)**
  - §29.1: cite D1 §0.4 for the label.
  - §29.7: the send-boundary recheck should include the dependency-head revisions that the current-use preflight consumed (A4).
  - Still open from round 4: the `ActorObjectRef` target (§27); `AccessScopeRef`, `AttestationRef`, `PermissionRevisionRef` and `OwnerRef` (§29); confirm `DeliveryCursor` as the MF-2 delivery position (§27.8).
- **I6 (D9, D10a, D10b)**
  - D10a §40.2: the adapter implements `EvidenceRead::verify_gate_use` against `GateUseDecision` (`use_spec`, `request_subject`, `selected`, `verdict`) (A1).
  - D10b §45:
    - BD-0070: PO-EPI-1 membership fixtures (A3) and PO-EPI-4 gate-use fixtures through the Gauge adapter, reusing BD-0050's same-run and different-run cases (A1);
    - BD-0022 and BD-0159: the pairing fixtures (A2);
    - BD-0023: the PO-EPI-10 dependency-head fixture (A4);
    - BD-0187, BD-0188 and BD-0190: the confirmation family (A5);
    - BD-0159 and BD-0188: quantile-grid admission and score dispatch (A7).
  - D9 store adapter: resolve dependency heads at a trusted committed anchor under the principal's delivery projection (A4).
  - D10b §43.4: D1 §1.11's Week 0 row now mirrors F1's completeness-and-restore wording, so keep the two consistent.

## 6. Could not verify

- **The CTA straight-line statement** (A6's new FACT). Each attempt below failed. None was worked around with spoofed headers, and the reading stays HYPOTHESIS:
  - the CTA consultation report: ECONNRESET, then a curl request with a plain tool User-Agent timed out after 40 s;
  - `otc-cta.gc.ca/eng/interswitching` and `otc-cta.gc.ca/interswitching`: "unable to verify the first certificate";
  - a web.archive.org copy: the fetch tool cannot reach it.

  A web-search excerpt attributes "within 30 kilometres (in a straight line)" to the CTA interswitching page. That is a secondary summary, not a primary read.
- **The current s. 127 page.** The fetch summary showed s. 127(2.1) and (5) only as a repeal note with an implausible citation. I relied on the dated point-in-time version (2023-09-20 to 2025-03-19), which I read in full, and on D7 §26.3's Budget Implementation Act reading. I did not adopt a repeal citation.
- **"Zone 5".** Not re-verified. It stays HYPOTHESIS, per D7 §26.3.

## 7. Structural versus polish

Estimate by changed text volume:
- **D2: about 75% structural.** A1 (the gate-use predicate and port method), A2 (pairing at close and the `baseline` type), A3 (membership semantics and `Unbounded`), A4 (dependency heads), A5 (the confirmation family) and A7 (the `Quantiles` variant) each change a contract or its meaning. About 25% is pointer and label text: the §8.6 notes, `Tick` typing, the §6.4 FACT and HYPOTHESIS paragraph and the drafter note.
- **D1: about 15% structural.** That is NS-7's acceptance semantics, and §0.4's label, which changes how a default is presented. About 85% is polish and consistency: the title, nine glossary rows and the EP 787 and Refusal rows, the §1.1 wording, the §1.11 row and the BET-9 pointer.
- **Combined: roughly 50% structural and 50% polish.**

**Steady-state verdict.**
- **Part 0, Part I and Appendix A are steady.** Every change was a stale pointer, a definition or an accuracy fix, with no new IDs or sections. That matches the fresh-eyes judgment.
- **Part II is steady in architecture but not yet frozen in contract detail.** The five Gauge additions are bounded refinements inside existing sections, with fixtures folded into existing PO rows. None reverses a ruling or adds an ID. What remains is mostly owner-side consumption (D4 §21.3, §40.2, §29.7 and the beads). I expect round 6 to be polish-only here, unless the adapters expose a new gap.
