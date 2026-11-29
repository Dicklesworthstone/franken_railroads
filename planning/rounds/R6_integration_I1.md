# Round 6 integration log, I1 (D1 title block, Part 0, Part I and Appendix A; D2 Part II Gauge)

Integrator I1, 2026-11-28. Round 6 is the defects-only steady-state round: the smallest change that removes each defect, replacement rather than addition, and no new features.

**Inputs:**
- `R6_review_A.md` items 1–5 (all in scope);
- `R6_review_F.md` item 8, D1 Appendix A hunk only (its D3 hunk and items 1–7 and 9 belong to other integrators);
- `R5_carryover.md` rows CO5-I5-5, CO5-I2-3, CO5-I3-6 and CO5-I4-9;
- `VALIDATION_round5.md`;
- consistency with `R5_integration_I1.md`.

**Binding rules:** PLAN_SPINE, B8, MOR_FOLD_IN (MF-1…18) and INTEGRATION_DECISIONS (ID-1…57).

**Files edited** (Edit tool only): `planning/drafts/D1_part0_partI.md` and `planning/drafts/D2_partII_gauge.md`. This log is new. Rows CO6-I1-1…8 were appended to `R6_carryover.md`, and CO6-I1-9 was added after the late hand-offs (§6a). No other file was touched.

**Scratch:** the BNSF 2025 R-1 publisher PDF (SRC-US-094) is at `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/i1r6_bnsf_dl/25R1.pdf`. It is 3,041,234 bytes and was fetched with a plain tool User-Agent after a size check. There is also an empty directory, `…/scratchpad/i1r6_out/`. Nothing was deleted.

## 1. Review items

| Review | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| A | 1 File the Canadian interswitching proof after its consumers exist | Wholeheartedly agree (design). The diff was merged, not taken verbatim. | **D2 §6.4**, Canadian-arm paragraph rewritten: it runs at M2 through §17 service, §22 pricing and settlement, and §23's pure truth-cash projection. Service comparability (s. 4) is now reported. `frr-interchange::settle` (§22.9) checks the zero-charge reason. Paymaster checks that the projection retains the cost-bearing activity and the separate car-hire scope. I kept the "because a rate-only fixture can pass…" rationale and the closing short-line sentence, which the diff dropped. **D2 §6.6**: the `PO-EPI-3` row now splits the work. BD-0070 runs Gauge checks on fixed receipts at M1, BD-0206 runs the native continuation at M2, and BD-0208 consumes it for `GATE-REG-2`. The `GATE-EPI-1` row is narrowed to "all M1 … fixtures", with the `PO-EPI-3` split stated. | The cycle is real. BD-0071 (GATE-EPI-1) ← BD-0070, but BD-0206 ← BD-0203 ← BD-0176 (M1 exit) ← BD-0071. D7 §26.4 (D7:2807) places the zero-charge check in `frr-interchange::settle` (§22.9), so D2's "settlement verifier (§23)" was a wrong pointer. D7 §26.4 says s. 4 comparability "is a reported service-level comparison … not a pricing input", so "report" matches the owner. D7 §23.4 confirms that the truth cash stream and the pure projection stay out of FA. |
| A | 2 Make dated real-world actor cuts representable | Wholeheartedly agree | **D2 §6.3**, the actor-replay sentence is replaced with the reviewer's Cursor and Dated rules, plus a "was" note. In the `InformationCut::Actor` sketch, `delivery` becomes `Option<DeliveryCursor>`. **D2 §6.6 `PO-EPI-2`** gains a Gauge-side dated-cut fixture: the A/B desk correction with no cursor, plus three refusals (neither basis, a cursor offered with `Dated`, and a cursor for another principal or generation). **D1 A.2**, the "Evidence cut" row now names both visibility bases. | D3 §11.3 (D3:260–263, :409) defines `VisibilityBasis::{Cursor(DeliveryCursor), Dated(Vec<(AdmissionId, CivilInstant)>)}`, and D3:698's PO-SRC-10 already says "by its delivery cursor or visibility relation". The required cursor made D7 §24.8's retrospective cards (dated, non-simulation, per principal) unrepresentable. D2:54 already says "a delivery position where delivery is modelled", so it needed no change. MF-2's per-principal availability is kept, because a Dated basis is still per principal. The PO-SRC-10 copy of the control goes to I2 (CO6-I1-6). |
| A | 3 Give the continental usefulness kill a fixed denominator and a filer | Wholeheartedly agree | **D1 §2 BET-9**: the Falsifier, Recorded-by and If-falsified cells are replaced with the reviewer's text. The cells carry the pinned roster, the BD-0243 census, N/K/U (fires if K > N/2, clears if K + U ≤ N/2, otherwise unresolved), the separate `KILL-KERN-PDES` test and the BD-0244 filer. The "was register-owned in §40.3" provenance is kept in compact form. | D5:1545's owner row says "most screened … decisions", with no counting unit. D5:1541's `KILL-KERN-PDES` threshold is identical to the new text. D10a:680 lists no filer ("—"). BD-0243 and BD-0244 (D10b:978–979) are the M4 refinement and re-measure beads. Worked check: N = 4, K = 2, U = 1 gives K ≤ 2 and K + U = 3 > 2, so the kill stays unresolved, as the reviewer says. The two conditions are mutually exclusive, because K > N/2 implies K + U > N/2. The rule mirrors BET-1's roster census. |
| A | 4 Scope `GATE-EPI-2` to public-world identification and validation | Wholeheartedly agree | **D2 §7.5 `GATE-EPI-2`**: the trigger becomes "an identified or validated `About::World` functional from public data". An exact public `About::Record` result can be `Identified` at its native scope, including the M1 R-1 cells under `GATE-YC-PARITY-01`. `PO-YC-1` rejects promotion of a World claim from that Record receipt. A "was" note is added. | D2 §7.3 (D2:284) lets a direct artifact identify its own as-recorded value. D4 `GATE-YC-PARITY-01` (D4:1770) admits each passing extensive quantity at its Record scope at M1 through BD-0290. D4 `PO-YC-1` (D4:1759) already refuses a parity receipt offered for a segment World render, so the negative control exists. `About` is D2 §7.2's enum (D2:266). |
| A | 5 Decide the forecast enrollment gate using evidence available before enrollment | Wholeheartedly agree | **D2 §10.5 `GATE-EPI-5`**: the row is replaced with the reviewer's two conditions plus a "was" note. BD-0270 files BD-0159's synthetic-release fixture before BD-0156 opens the roster. BD-0176 checks the live ledger at M1 exit, at the pinned review cut, including pending cases (ID-40 case b). | The beads match: BD-0156 ← BD-0270 ← BD-0159, and BD-0176 ← BD-0156 and BD-0270 (D10b:846, :867, :875). BD-0270's own text already defers the live check to BD-0176. "A duplicate resolution that would append a second primary score or monitor update" matches `PO-EPI-14`'s "one primary score and one stream update". ID-40 case b is preserved. |
| F | 8 Distinguish Schedule 720 freight-density classes from switching track (D1 A.1 hunk only) | Wholeheartedly agree | **D1 A.1 "Density class"** row replaced with the reviewer's text plus "(r6; was 'by traffic density class A–E')". | I read it at the source in r6 (BNSF 2025 R-1, printed p. 73, PDF p. 84): categories A–D are freight-density bins (≥ 20, 5–20, 1–5 and < 1 million GTM per track-mile per year), E is "way and yard switching tracks" with density N/A, and F is passenger. The columns are (b) mileage, (c) density, (d) "average running speed limit" and (e) "track miles under slow orders". This agrees with D4 §14.4's FACT (D4:351). For I2's D3 hunk: column (d) is as the reviewer states. The A.1 "Slow order" row ("Schedule 720 reports slow-order miles") is right (column (e)) and is unchanged. |

Counts: 6 wholeheartedly agree (A1–A5, F8), 0 somewhat agree, 0 disagree. A1 was merged rather than taken verbatim, to keep rationale the diff dropped. The design itself was adopted in full.

## 2. Proposed changes to binding decisions

None. No adopted item reverses an MF or ID ruling:
- A1 keeps `GATE-EPI-1` at M1 and moves only the native continuation to M2. GATE-REG-2 (M2) already owns the PO-REG-5 disposition.
- A2 strengthens MF-2.
- A3 makes a B8 §4.4 bet's falsifier countable.
- A4 leaves C-B4-01 and MF-1 intact.
- A5 keeps ID-40 case b.

## 3. R5 carry-over

| Row | Status | Where and why |
|---|---|---|
| CO5-I5-5 (a) | Closed, not applied (optional) | `DeliveryCursor.generation` and `revision` stay `Option<u64>` and `u64`. `DeliveryCursor` is a `frr-core` wire value, and `frr-core` is the only root crate (D9 §35.2), so it cannot name `frr-gym`'s `WorldGeneration` or `BeliefRev` (D8:480 "Owned here (frr-gym, frr-belief)"). D8:491 itself records the u64 carriers. The reason is now stated in the D2 §8.6 Roundhouse row. |
| CO5-I5-5 (b) | Applied | **D2 §8.6**: the Roundhouse row now cites D8 §27.8 `ActorObject`. The Interlocking row now cites D8 §29.6 `PrincipalRef`, `AccessScope`, `Attestation`, `PermissionRevision` and `type OwnerRef = RoleRef`, with "was … (hand-off)" notes. Closes CO4-I1-2 and CO5-I1-5 (c). |
| CO5-I2-3 (a) | Applied | **D1 §0.7**, Parity example: each registered R-1 cell is reproduced under its own schedule (`GATE-YC-PARITY-01`). The 720 A–D vs 755 line 104 residual of −0.0016% is a cross-schedule diagnostic on unlike populations, not an identity. It cites D3 §11.4 and D4 §14.4/§21.4 L1, and keeps the B4:84 and B7 §10 provenance in a "was" note. I rechecked the arithmetic: (1,119,874.46 − 1,119,892.875) / 1,119,892.875 = −0.00164%. |
| CO5-I2-3 (b) | Applied | **D2 §10.5 `OPEN-EPI-5`**: a post-cutoff portal first release is canonical for scoring at its admitted support (§11.4) whether or not continuity passes, which motivates the existing default (D3 OPEN-SRC-1, D3:722). |
| CO5-I2-3 (c) | Applied | **D2 §10.2**: "Waybill (§11) pins the definition" now reads that Gauge owns the recipe body and Waybill pins each version by its digest (`ReportingPopulationRecipe`, D3:412). |
| CO5-I2-3 (d) | No change needed | D2 §6.4's CTA straight-line reading is still HYPOTHESIS (D2:175). |
| CO5-I3-6 (a) | Already applied (r5) | BET-9 cites §15.22. The cell's r6 rewrite (A3) keeps "owner §15.22". |
| CO5-I3-6 (b) | Applied | **D2 §8.6** Roadbed/Section Gang row: §18.3's `AssetVersion` (D6:128–141) is the object `AssetVersionRef` addresses, by the content hash of its canonical bytes. Closes CO4-I1-1 (b) and CO5-I1-3 (b). The §6.4 sketch comment is unchanged, because the index carries the target. |
| CO5-I4-9 (a)–(b) | Not applicable to D1 or D2 | These rows are informational (D7 §26.4 stubs and `Jurisdiction` in D7 §26.3). D2 does not use `Jurisdiction`. |
| CO5-I4-9 (c) | No change needed | Same as CO5-I2-3 (d). |

## 4. Validation items

- **`VALIDATION_round5.md` has no residual in my sections.** Part 0, Part I, Part II and Appendix A show no lost IDs, no MULTI-DEF candidates and no unlabelled sections. All 24 'reconcil*' lines lie outside PLAN_round5 L52–2211 and L19773–20028: they are at L9185 and later in Part III–V, L20200 in Appendix B, and L21341 and L21355 in Appendix L.
- **ID-40 recheck on D1 and D2.** There are 15 occurrences, all for partner records or bookkeeping between ledgers or receipts. None is in r6 text.
- **Two stale §8.6 notes fixed during the carry-over pass:**
  - The `frr-core` row said §15.4's `type Tick = i64` "becomes a use" of §32.2's `Tick`. D5:161, :186 and :211 show that it was applied in r5.
  - The Yard Check row asked for a `GateUseDecision` digest "(hand-off, r5)". D4 §21.3's `Qualification.gate: Option<GateBinding>` (D4:1122, :1135–1139) already carries it.
- **Table pipe counts** match their headers on every edited row: D1 §0.7 4, BET 7, A.1 and A.2 4; D2 §6.6, §7.5 and §10.5 rows 3, §8.6 rows 4.
- **IDs.** No new IDs, and no retired ID was reused. Every cited bead and ID exists: BD-0029, BD-0070, BD-0156, BD-0159, BD-0176, BD-0206, BD-0208, BD-0243, BD-0244, BD-0270, SRC-US-094, `GATE-YC-PARITY-01`, `PO-YC-1`, `KILL-KERN-PDES`.

## 5. Hand-offs to other owners

These are appended to `R6_carryover.md` as CO6-I1-1…8.

- **I6 (D10a §40, D10b §45):**
  - CO6-I1-1 (A1): the BD-0070, BD-0206, BD-0208 and BD-0071 wording, and the D10a:554 trigger.
  - CO6-I1-2 (A3): BD-0243's census, BD-0244 as the `KILL-KERN-CONT` filer, and the D10a:680 filer.
  - CO6-I1-3 (A4, A5): the D10a:696 and D10a:556 triggers, and the BD-0270 and BD-0176 criteria.
  - CO6-I1-4 (A2): the BD-0070 dated-cut fixture, and BD-0029 once I2 lands the PO-SRC-10 control.
- **I3 (D5 §15.22):**
  - CO6-I1-5: the `KILL-KERN-CONT` owner row (D5:1545) adopts the N/K/U census and the separate `KILL-KERN-PDES` path.
- **I2 (D3 §11.3–11.4):**
  - CO6-I1-6: the PO-SRC-10 dated control, and a `VisibilityBasis` comment pointing to D2's `Option<DeliveryCursor>`.
- **I4 (D7 §26.4, §26.14, §24.8):**
  - CO6-I1-7: the §26.4 fixtures run at M2 (BD-0206), with Paymaster's pure truth-cash projection named.
  - CO6-I1-7: the `GATE-REG-2` PO-REG-5 disposition consumes the `PO-EPI-3` continuation.
  - CO6-I1-7: optionally, a §24.8 pointer to the Dated actor cut.
- **I5 (D8 §27.8):**
  - CO6-I1-8 (optional): the D8:491 cursor comment notes that the cursor is absent for Dated non-simulation actor cuts.

## 6. Could not verify

Nothing that this round depends on.
- The CTA straight-line reading was not re-attempted and stays HYPOTHESIS, unchanged.
- SOR/88-41 ss. 4–6 were not refetched. They stand as r3 FACT and are re-confirmed by D7 §26.4's quotation.

## 6a. Late hand-offs

| Row | Status | Where and why |
|---|---|---|
| CO6-I5-8 (optional; reply to CO6-I1-8) | Applied: typed | **D2 §8.6** `DeliveryCursor`: `generation: Option<WorldGeneration>` and `revision: BeliefRev`, with "(r6; was `Option<u64>` / `u64`)". The Roundhouse index row's r6 note now gives the reason: D8 §27.8 (D8:480–481, r6) declares both in `frr-core`, with their meaning in §27.8. That removes the root-crate objection behind declining CO5-I5-5 (a), and typed newtypes follow the r5 `SimCursor.tick: Tick` precedent (CF-03). `frr-claim` → `frr-core` is an allowed edge (D9 §35.2). The D2 drafter note is updated. A new row, CO6-I1-9 (I5), asks D8:491–493's comment to name the typed fields; it supersedes CO6-I1-8's `u64` sentence. D9 §35.1 registration is already CO6-I5-1 (I6). This revises §3's CO5-I5-5 (a) entry ("closed, not applied"), which was correct when written. |
| CO6-I2-5 (information) | Checked, no change | (a) D2 made no rename of `ValidWindow` or `TimeBound` in r6. D3 §12.5 (D3:884, :899, :1110) uses `ValidWindow` and `TimeBound::{Exact, Between, NotAfter, Open, Unbounded}`, all of which match D2 §8.6 (D2:638–645). Appendix A has no `ValidWindow` or `TimeBound` row, and its "Four clocks" row (D1:1460) is still accurate. (b) D3's Schedule 720 column (d) reading agrees with the D1 A.1 Density class row (A–D density, E switching track) and with the BNSF 2025 R-1 p. 73 that I read in r6. (c) CO6-I1-6 is noted as applied by I2. |

## 7. Structural versus polish

Estimate by changed text volume:
- **D2: about 65% structural.**
  - The structural changes are A1 (milestone split of `PO-EPI-3` and the `GATE-EPI-1` scope), A2 (the `Option<DeliveryCursor>` type and the Cursor/Dated rule, with its fixture), A4 (the gate trigger) and A5 (one gate condition split between two filers).
  - The other 35% is pointer polish: five §8.6 notes, §10.2's ownership sentence and the `OPEN-EPI-5` sentence.
- **D1: about 40% structural.**
  - BET-9's countable falsifier is structural.
  - The rest is accuracy and sync: the §0.7 Parity example, A.1 Density class and the A.2 Evidence cut row.
- **Combined: roughly 55% structural and 45% polish.**
  - Every structural item is a defect fix inside an existing row or sentence, with no new section, ID or feature.

**Steady-state verdict.**
- **Part 0, Part I and Appendix A are at steady state.**
  - The only non-polish change is a counting rule for an existing falsifier.
- **Part II is at steady state in architecture and content.**
  - The r6 defects were all cross-artifact sequencing or representability gaps between a Gauge row and its consumers (the bead graph, D3's `VisibilityBasis`, D4's parity gate). They were not missing design.
  - Further churn here should be limited to owner-side syncs from the hand-offs above.

