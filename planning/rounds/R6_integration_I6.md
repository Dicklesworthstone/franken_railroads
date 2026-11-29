# R6 integration log: integrator I6

- **Date:** 2026-11-28.
- **Review integrated:** `planning/rounds/R6_review_F.md`, items 1–9, a defects-only steady-state check. Items 1–7 and 9 touch my parts. Item 8 patches D1 App. A and D3 App. J, which belong to I1 and I2. Both applied it (R6_integration_I1.md row F-8, R6_integration_I2.md row F-8), and I checked both rows (D1:1302, D3:2154).
- **Also applied, at the coordinator's request:**
  - the VALIDATION_round5 residuals in my sections (see "Validation items");
  - the R5 carry-over row CO5-I6-6, deferred to round 6 (see "R5 carry-over");
  - the owners' round-6 rows addressed to I6: CO6-I1-1…4, CO6-I2-1 and -2, CO6-I3-1…11, CO6-I4-1…7 and CO6-I5-1…5 (see the I1–I5 hand-off sections).
- **Scope:** Part V (§32–38), Part VI (§39–42), Part VII (§43–45) and Appendices B–I and K.
  - Appendix A is I1's (D1) and Appendix J is I2's (D3).
  - Appendix L is generated and was not touched. No MF or ID ruling changed, so it needs no regeneration.
  - App. K.3's round rows are the operator's and were not touched.
- **Files edited.** Only these, and the three drafts only with the Edit tool:
  - `planning/drafts/D9_partV_substrate.md`;
  - `planning/drafts/D10a_partVI_appB_D_G.md`;
  - `planning/drafts/D10b_partVII_appC_E_F_H_I_K.md`;
  - `planning/rounds/R6_carryover.md`, where rows CO6-I6-1…CO6-I6-5 were appended after the last row (CO6-I1-9);
  - this log, a new file.
- **Not edited:** every other draft, `_ID_INDEX.md` (outside my ownership; see CO6-I6-5), the spine, B8, MOR_FOLD_IN, INTEGRATION_DECISIONS, Appendix L and the round-1 to round-5 checkers. No file was deleted.
- **Binding context:** PLAN_SPINE, B8, MOR_FOLD_IN (MF-1…MF-18) and INTEGRATION_DECISIONS (ID-1…ID-57). I found no MF or ID violation in my files and reversed no ruling.
- **New IDs:**
  - beads BD-0319…BD-0323, each the next free number (next free: BD-0324);
  - WP edges WP-15 → WP-16 and WP-04 → WP-09 (§44.3);
  - §44.4 rules 29–32.

  No gate, kill, PO, OPEN, fixture or RC ID was minted, and no retired ID was reused. RC-722 is D8's code (D8 §31.7); App. B.6 now registers it (CO6-I5-4).
- **Supporting files** (read-only over the plan, small, in `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/`):
  - `i6_rules_r6.py`: the new round-6 checker, rules R31–R34, with `--selftest`;
  - `r6run.sh`, which runs all six checkers (`r5run.sh` is kept unchanged);
  - `r6_r27diff.py`: which §40.3 rows R27 newly counts against PLAN_round5;
  - `i6r6_beadwhatif.py`, `i6r4_levels.py`, `facts2.py`, `clos.py`, `wpwhatif.py` and `r6_co5check.py`: the bead chain, WP levels, graph facts, closures, what-if chains and the R5 carry-over spot check;
  - `r6run_a.txt` … `r6run_d.txt`: checker output from the intermediate and final runs.

## 1. Review items

Decision values: W = wholeheartedly agree, S = somewhat agree, D = disagree.

| ID | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| R6-F-1 | Resolve gate-use decisions at the requested evidence cut | W | **D10a §40.2** gate-use port paragraph rewritten in place (a "was" note keeps the old reading). `verify_gate_use` resolves at the replayed assessment's recorded qualification-ledger position, or at the trusted `CurrentUseView` for current use, and never at the newest head or at a position the caller supplies. It requires committed membership and eligibility at that position. **D9 §33.4** evidence port says the same and names BD-0319 as the store-backed adapter. **BD-0070** adds the head-12/head-11 case (a pass first committed at head 12 cannot qualify an assessment pinned at head 11; the eligible control at head 12 passes) and the undelivered-decision case. | A replay could be qualified by evidence that did not exist at its cut, which breaks the PO-EPI-4 replay guarantee. |
| R6-F-2 | Give the M1 input gate access to its required fixture receipts | W | **D10a §40.3** GATE-DET-INPUTS filer BD-0120 → BD-0176. **BD-0176**'s title adds GATE-DET-INPUTS, and its acceptance adds the inventory criteria: the frozen §32.7 inventory must have eligible results on both reference ISAs. The inventory covers BD-0016's core fixtures, BD-0017's draw identity, BD-0018's refusal encodings, BD-0115's synthetic duty scope and BD-0159's native clock-witness cases. A missing result leaves the use unmet even when BD-0120's kernel receipt is green. **BD-0120** keeps its actual-duty fixture receipt and no longer files the gate. **D10b §43.6** moves GATE-DET-INPUTS into the list of gates the review itself files. **§44.2** WP-22 and WP-34 rows follow. In the same §43.6 line I also corrected the GATE-ASSET-1 citation "§19" to §18.11, its owner section. | Checked with `clos.py`: BD-0120's closure lacks BD-0017, BD-0018 and BD-0159, and BD-0176's has all five producers. No new edge is needed. |
| R6-F-3 | Measure the continental event-rate and annual-budget targets separately | W | **BD-0193**: GATE-KERN-8 files two separate outcomes (≤ 1.1 µs per committed event; ≤ 40 core-minutes per completed year), each pass or fail. The 40-minute budget is admitted only when both pass; the measured-budget and 72-minute fallbacks follow D5 §15.22. **BD-0244** repeats both measurements on BD-0243's refined workload and files both outcomes. | Checked the arithmetic: 6.5 M events/day × 365 × 1.1 µs = 2,609.75 s = 43.50 min, so the old "equivalent" wording could approve a budget the owner gate rejects. "Each pass or fail" was added to the reviewer text so the bead keeps a decision clause (rule 28). |
| R6-F-4 | Compile Shortline-1's T2a tables from its pinned physical cards | W | **BD-0085** depends on BD-0082 (new edge). Its tables are bound by `ProducerManifest` to the three physical card digests BD-0082 commits, and substituting a card must refuse. **§44.2** WP-16 scope reads "compiled on Shortline-1's pinned physical cards", and its dependencies add WP-15 (new WP edge). **§44.3** regenerated: WP-16 moves from L3 to L9, and WP-18 and every later WP move down one level. The longest blocking chain grows from 28 to 29 WPs. **§44.4** producer map adds 0085 ← 0082. | D5 §16.6 and §15.13 name the pinned cards as the input. The chain grows only through BD-0085, so BD-0082 is the bead to staff early if M1 slips (stated in §44.3). |
| R6-F-5 | Put FX conversion amounts in the receipt that certifies them | W | **D9 §32.3** `FxReceipt` now binds `rate: Digest` (canonical `FxRate` with direction, vintage and selection witness), `input: Money`, `output: Money`, `residual: RationalReceipt` and `policy: ReportScale`. It was rate, unrounded and policy. | A receipt that does not bind the amounts it certifies can be replayed against another conversion. |
| R6-F-6 | Wire the kernel replay oracle in the trusted test composition | W | **D10b §44.5**: for BD-0216's T-PLAN-1 run, the composition is the evaluator composition in `frr-harness`. Any other trusted composition follows §35.2. `frr-agent-ref` is never one. Dispatcher receives a belief-scoped projection, and the oracle stays in evaluator custody. **BD-0216**'s acceptance runs the test in that composition. | D9 §35.2 lets `frr-harness` link both pure packages and keeps `frr-agent-ref` to actor-facing contracts. The D5 caller lists are I3's (CO6-I6-1). |
| R6-F-7 | Apply Tariff's C2 admission rule in the mathematics compendium | S | **D10b App. E.3**: the three utilization branches are replaced by D7 §22.4.1's own rule, with a "was" note. | The defect is real. I used the owner text rather than the reviewer's paraphrase, which tied the error allowance to the gray zone only and dropped "on the same resource class". D7 §22.4.1 applies the allowance to every scoped C3 audit. Read at D7:186–204. |
| R6-F-8 | Distinguish Schedule 720 density classes from switching track and speed averages | — (out of scope) | None in my files. | It patches D1 App. A (I1) and D3 App. J (I2). Both applied it; I checked both rows. |
| R6-F-9 | Keep the partner-branch R1 replay on public inputs | W | **§44.2** WP-59 now reads "R1 replay on public inputs, which supplies the public forecast evidence for §29.8's R1 → R2 admission in WP-60", with a "was" note. The private regional holdout and the partner dialect work are kept. | The text now matches §43.11, which puts R1 public replay before R2 partner shadow. |

**Counts:**
- Review items: 7 W (1–6, 9), 1 S (7), 0 D, and 1 out of scope (8).
- Carry-over rows: every row was applied, with three exceptions:
  - one deviation, CO6-I2-2 (a) KILL-YC-6's filing-bead cell (S, see "I2 hand-offs");
  - one sub-item that does not apply, CO6-I4-5 (b): my files have no T-ECON-13 timing entry;
  - one sub-item that is outside my ownership, CO6-I4-6's `_ID_INDEX` part, which is sent to the operator.

## 2. Proposed changes to binding decisions

None.
- The type homes registered in D9 §35.1 follow §35.1's existing rule: a type read by several engines lives at the lowest common owner, and no edge runs upward. They also follow ID-57's package boundary. None needs a ruling.
- The KILL-YC-6 filing-bead deviation keeps §44.4 rule 14 as it stands, so it is not a rule change.

## 3. Checker results (final run, 2026-11-28)

| Checker | Invocation | Result |
|---|---|---|
| `i6_amended_rules.py` (r1, unchanged) | `python3 -I <script> <D10b>` | PASS: 65 WPs, 206 WP edges, sinks WP-53/-60/-61/-65; 323 beads, 701 edges; leaves BD-0241/-0254/-0255/-0263; only the advisory WP-36 → WP-37 lacks a direct bead edge |
| `i6_rules_r2.py` (r2, unchanged) | `python3 -I <script> <D10b>` | PASS: root BD-0001; 26 §45.1 map rows |
| `i6_rules_r3.py` (r3, unchanged) | `--plan <all eleven drafts>` | PASS: 263 PO rows, all proved; 224 owner and 234 register gate rows; 171 register OPEN rows; R15 0 undefined non-opaque types in every part (opaque D5 102, D8 79; r5: 101, 76); R16 0 hits; R17 53 of 53. Notes only: PO-EPI-3 is now proved in two parts (BD-0070 + BD-0206), and GATE-EPI-1 sees only BD-0070's part, as its row states; KILL-FA-3 is event-triggered |
| `i6_rules_r4.py` (r4, unchanged) | `--plan <all eleven drafts>` | PASS: R18 46 (gate, check) pairs; R19 38 rows over 31 POs; R20 35 terse rows (reported); R21 7 dated cells; R22 16 multi-milestone WPs; R23 0 hits over 201 IDs; R24 323 references and 701 edges round-tripped |
| `i6_rules_r5.py` (r5, unchanged) | `--plan <all eleven drafts>` | PASS: R25 7 dated pairs; R26 M0 10/10, M1 53/53, M2 43/43, M3 19/19, M4 6/6, M6 5/5; R27 118 rows (r5: 114; the new ones are KILL-KERN-CONT, KILL-NET-3, KILL-CREW-PAIRING and GATE-MAT-3, found with `r6_r27diff.py`); R28 51 bead pairs over 34 consumers, 31 artifacts in 19 rows; R29 56 of 56; R30 69 gate beads |
| `i6_rules_r6.py` (r6, new) | `python3 -I <script> <D10b>` (accepts and ignores `--plan`) | PASS: R31 the §44.3 listing matches §44.2 (65 WPs, 206 edges, L0–L28, chain 29); R32 §45.7's round-6 column matches the computed counts; R33 next free BD-0324; R34 4 milestone exceptions (WP-15: BD-0291, BD-0321; WP-38: BD-0322, BD-0323) |
| Self-tests | r3 with `--own` D9 D10a D10b; r4; r5; r6 | r3: all eight planted violations fail (R10–R17); r4: all seven; r5: all six; r6: all four (R31–R34) |

**Intermediate failures and fixes** (each fixed before the final run):
- **BD-0070 history note.** My first BD-0070 edit placed the history note "(was the whole of PO-EPI-3)" inside the Proves sentence. The r3 parser then counted PO-EPI-3 as fully proved. The note now stands in its own sentence, and R10 and R11 report the two parts correctly.
- **R33 quoted text.** `i6_rules_r6.py` R33 first matched the quoted planted text in §44.4 rule 31's own row. It now skips quoted statements, and its self-test plants the violation in the §45.7 sentence.
- **Self-test arguments.** A self-test call that passed `--own` to r5 crashed, because r5 does not take that flag. Only r3 takes it.
- **Stale WP chain.** `facts2.py` reads WP edges from the §44.3 listing, so it reported a WP chain of 28 until §44.3 was regenerated. `i6r4_levels.py` reads §44.2 and gives 29.

**Graph facts** (§45.7, regenerated in a new Round 6 column):
- types: 174 task / 75 test / 69 gate / 3 doc / 2 spike;
- priority: 234 / 79 / 10;
- §45 tables: 70 / 131 / 65 / 57;
- by first WP milestone: 93 / 114 / 64 / 52;
- longest bead chain: 54 (unchanged);
- longest WP chain: 29 (L0–L28).

**Regenerated text:**
- the §44.3 listing, plus a round-6 edge paragraph;
- the §44.4 result cells for rules 1, 5, 10–12, 15, 21, 22 and 24–28, plus new rows 29–32;
- the §44.4 introduction and self-test paragraph;
- BD-0003's rule list (25 planted fixtures);
- the §45.7 "next free" sentence, the bead-list paragraph and a round-6 checker table.

## 4. Hand-offs to other owners

Rows appended to `R6_carryover.md`:
- **CO6-I6-1 (I3, D5 §15.5 and §16.4):** align the `ReplayOracle` caller lists at D5:503 and D5:1806 with D10b §44.5 (review F item 6). For T-PLAN-1 the composition is `frr-harness`. `frr-agent-ref` is never one.
- **CO6-I6-2 (I5, D8 §28.7):** confirm my DESIGN placement of the terminal records in the §28.7 types table:
  - `TerminalReferenceReceipt`, `TerminalValueReceipt`, `TerminalValue`, `TerminalMethod` and D7's basis types and `RankAgreement` in `frr-core`;
  - the receipt refs, `PairedRunRef`, `FlowPerimeterRef`, `ObligationRef`, `HandoverPolicyRef` and `DisposalMarketRef` in `frr-core::key`;
  - `TerminalSpec` and `DecisionErrorBound` stay in `frr-gym::task`.
- **CO6-I6-3 (I4, D7 §24.3, §25.10):** for information. D7's basis types and refs are now registered, and D7:2458 already cites §35.1. Check the D7:157 and D7:162 opaque lists against the new homes.
- **CO6-I6-4 (I2, D4 §21.9):** the KILL-YC-6 filing-bead cell stays "—", because rule 14 accepts only gate beads and BD-0243 is a task bead. BD-0243 is named in the When cell, and D4:1839 already matches. If D4 wants a gate-bead filer, name one in the M4 window.
- **CO6-I6-5 (operator):**
  - (a) regenerate `_ID_INDEX.md` for the round-6 type homes, RC-722, BD-0319…0323 and rules 29–32;
  - (b) fill App. K.3's R6 row;
  - (c) App. L needs no regeneration;
  - (d) CO5-I6-6 (b): confirm that week one is staffed to finish BD-0001…0008 before 2026-12-07, because the plan has no staffing plan to check against.

No hand-off to I1: CO6-I1-1…4 are all applied.

## 5. Unverified items

- **D8 phrasing.** I took the D8 placements from I5's rows and checked them against D8:480 (the frr-core list), D8:550 (`TokenBudget` in `frr-core`, and `Refusal`, `RcCode` and `Anchor` in `::refusal`), D8:1922 (`AltId` and `AfeId` in `::key`) and D8:1132–1146 (the terminal receipts and their `value_spec` digest). I did not re-read the rest of D8 §27.8 and §31.
- **ORD-88/13 Table 29's 52.0 MGT** (BD-0178) and **D4 §14.4's tonnage control figures** (BD-0086: 363.6 kN against 360.9 kN, and 181.8 kN) are the owners' figures (D6 §19.8 and D5 §15.13). I copied them and did not re-derive them from source documents.
- **BD-0290's "720 p. 75"** citation of the BNSF R-1 is the same unverified page number that I2 records for SRC-US-094 (R6_integration_I2.md §6). I left it unchanged.
- **`UsCbp` and `UsCensus`** remain HYPOTHESIS in BD-0317, as D7 §26.9 has them (CO6-I4-7).
- **Web requests.** None were made this round, so there were no refusals to record. No file was downloaded.

## 6. Validation items (VALIDATION_round5 residuals in my sections)

| Residual | My sections | Disposition |
|---|---|---|
| IDs lost | 0 | None |
| IDs new | BD-0292…0319 (BD-0319 then appeared only as "next free"); `GATE-PLANTED-EXIT` and `GATE-PLANTED-TIMING` | Kept. The two `GATE-PLANTED-*` names are §44.4 rules 26–27's planted-violation fixtures in the "Planted violation" column, not register IDs. `GATE-FA` and `T-ASSET` are truncations in D7 and D6, not my files. |
| MULTI-DEF outside registers | 0 | None |
| Sections over 20 lines with no evidence label | 0 | None |
| `reconcil*` lines for the ID-40 check | Plan lines 17531, 17550, 17555–17556 (§39 doctrine), 17879 and 17898 (`CheckKind::Reconciliation`), 20200 (RC-314 "reconcile by key"); Appendix L lines are generated | All comply with ID-40. The §39 lines state the doctrine itself, which says a public holdout is never called reconciliation. `CheckKind::Reconciliation` is a partner-record check. RC-314 is receipt recovery. My round-6 text adds no "reconcil*" use. |

No residual needed an edit.

## 7. R5 carry-over

| Row | Owner | Status in round 6 |
|---|---|---|
| CO5-I6-1 (a)–(e) | I4 | Applied by I4 (R6_integration_I4.md, row CO5-I6-1): the §23.7 WP-61 beads, BD-0310, the GATE-REG-1 When cell, the crate homes confirmed and BD-0317 cited |
| CO5-I6-2 (a)–(d) | I2 | Applied by I2: BD-0316 cited in §13.11, BD-0308 in §14.4, the new `gen:two-district/v1` card (which I build as BD-0321, CO6-I2-1 (i)), and BD-0237 ← BD-0189 confirmed (CO6-I2-2 (c)) |
| CO5-I6-3 (a)–(e) | I3 | Applied by I3. Item (b) came back as CO6-I3-10, so I added BD-0322 and BD-0323. Item (c) came back as CO6-I3-11, so I closed row 25. |
| CO5-I6-4 (a)–(c) | I5 | Applied by I5: `Rational` and `TickInterval` are cited to D9 §32.2, the customs channel row is updated, and the producer map is confirmed |
| CO5-I6-5 | Operator | The App. K.3 R5 row is filled (D10b:1674). The `_ID_INDEX` regeneration is carried into CO6-I6-5 (a) |
| CO5-I6-6 (a) | I6 | **Applied.** BD-0319 (WP-09, ← BD-0023, BD-0044, BD-0070; feeds BD-0168) builds the store-backed `EvidenceRead` adapter (`resolve_check`, `verify_gate_use`, `current_view`) on the native store driver. BD-0320 (WP-10, ← BD-0005, BD-0047; BD-0050 tests it) builds the milestone exit evaluator over the gate ledger (§40.1 rules 1, 4 and 9). D9 §33.4, §35.1 (`frr-runtime` row) and D10a §40.1–§40.2 name both. WP-09 and WP-10 scopes follow, and BD-0319 adds the WP-04 → WP-09 edge. |
| CO5-I6-6 (b) | I6 | **Cannot be closed in the plan:** no week-one staffing plan exists to check against. Sent to the operator as CO6-I6-5 (d). Rule 23's cell still reports the three capacity notes. |

I spot-checked the round-5 rows that owners addressed to me (CO5-I1-6, CO5-I2-1 and -2, CO5-I3-1 and -2, CO5-I4-1…6, CO5-I5-6…9) with `r6_co5check.py`. All are still present. The two misses the script reported were false positives from a changed phrase.

## 8. I1 hand-offs (CO6-I1-1…4)

| Row | Decision | What changed |
|---|---|---|
| CO6-I1-1 (a)–(d) | W | **BD-0070:** "Proves PO-EPI-1, PO-EPI-2, PO-EPI-3 (Gauge part: scope and provenance checks on fixed synthetic receipts for all three §6.4 access arms; BD-0206 runs the M2 Canadian continuation), PO-EPI-4". The history note stands in its own sentence. **BD-0206:** proves PO-EPI-3 (the M2 Canadian continuation part), covering the s. 4 service comparison, the s. 6 zero-charge check in `frr-interchange::settle`, the second-invoice and dropped-resource mutations and the §23 truth-cash projection. **BD-0208:** GATE-REG-2's PO-REG-5 disposition needs BD-0206's continuation receipt. **BD-0071** and the D10a GATE-EPI-1 When cell: "all M1 fixtures; for PO-EPI-3, the fixed-receipt checks only". |
| CO6-I1-2 (a)–(c) | W | **BD-0243:** pins a nonempty roster before refinement and counts one final disposition per entry (N, K, U). **BD-0244:** the title adds "the KILL-KERN-CONT census"; it files KILL-KERN-CONT (fires if K > N/2, clears if K + U ≤ N/2, otherwise unresolved) beside its two GATE-KERN-8 outcomes. A crossed T-KERN-9 threshold alone goes through KILL-KERN-PDES. **D10a §40.3** KILL-KERN-CONT: When "M4 (census of BD-0243's pinned roster)", filer BD-0244. **§43.9** Kill and fallback lists it. |
| CO6-I1-3 (a)–(d) | W | **D10a §40.3** GATE-EPI-2 When: "Before identified or validated `About::World` functionals from public data (first at the M2 holdouts); exact `About::Record` results such as the M1 R-1 cells (GATE-YC-PARITY-01) are outside it". GATE-EPI-5 When: "Before BD-0156 opens the M1 live roster (fixture, BD-0270); live ledger check at M1 exit (BD-0176)", and the filer stays BD-0270. **BD-0270:** the new criterion (late or wrong-scope commitments rejected; duplicate resolution caught). **BD-0176:** GATE-EPI-5's live check of every enrolled case against its ledger status at the pinned review cut, including pending cases (ID-40 case b). |
| CO6-I1-4 (a)–(b) | W | **BD-0070:** PO-EPI-2's dated-cut fixture (desk A and desk B; no cursor; neither basis, a cursor with `Dated`, and a foreign principal or generation each establish no eligibility). **BD-0029:** the same control under PO-SRC-10, since I2 landed it at D3 §11.4 step 6. |

## 9. I2 hand-offs (CO6-I2-1, -2)

| Row | Decision | What changed |
|---|---|---|
| CO6-I2-1 (a) | W | **BD-0041:** D3 §12.6 A3's endpoint fixtures (the 10:00 handoff round trip, the instrument start with a dated-observation end, and the per-endpoint `ValidSpan` lint) and §12.7's destination-only substitution, rerun at M1 by BD-0310 |
| CO6-I2-1 (b) | W | **BD-0029:** PO-SRC-4's two-retrieval fixture (one blob hash, two `SnapshotId`s, each manifest resolving only its own custody facts) and PO-SRC-10's dated control |
| CO6-I2-1 (c) | W | **BD-0066 and BD-0082** write and seal WP-15's versioned D4 §14.3 input tables with schema versions and stable scenario keys. **BD-0111** decodes them into kernel types and proves it loads the same committed mini. **BD-0083**'s hand-scored traces supply the operator cards' input facts. No WP edge changes. |
| CO6-I2-1 (d) | W | **BD-0160:** GATE-GEN-COVERAGE and KILL-YC-2 are judged on the eligible-target denominator (200 eligible, 170 issued and 153 hit give 76.5%, not 90%) |
| CO6-I2-1 (e) | W | **BD-0079:** GATE-NET-PARTY filed per state on crossing-to-span mark agreement over frozen eligible pairs, with unresolved pairs counted as nonmatches; diagnostics and held-out-merger potency filed separately |
| CO6-I2-1 (f) | W | **BD-0238:** the title adds "and the KILL-NET-3 disposition". The kill is recorded fired or not fired against its own trigger. In the 92%/90% case, GATE-NET-OSM fails, the synthetic fallback applies and the kill does not fire. **D10a §40.3** KILL-NET-3: filer BD-0238, "M3, judged separately from GATE-NET-OSM". |
| CO6-I2-1 (g) | W | **BD-0245 and BD-0246:** §13.11's paired superiority test per eligible baseline, and the planted case that clears the 10% hurdle with a lower bound that includes zero |
| CO6-I2-1 (h) | W | **BD-0243:** T-YC-11's three closure controls against R = 100 (75 + 25 evidenced is consistent; without the omission evidence, unresolved; [125, 130] is a kill). KILL-YC-6 is recorded fired, not fired or unresolved at M4. I checked that BD-0243 names the Mexican O-D closure kill, as the coordinator asked: its title names KILL-YC-6, and its acceptance names T-YC-11's closure test. |
| CO6-I2-1 (i) | W | **BD-0321** (new, WP-15, task, P1, ← BD-0082, BD-0084) builds and seals `gen:two-district/v1` at M2 (D4 §14.4). **BD-0296** depends on it and files the two-district arm `NotRun` without its seal receipt. The **§44.2** WP-15 milestone cell reads "M0–M1; M2 for BD-0291 and BD-0321". |
| CO6-I2-2 (a) | S | **D10a §40.3** KILL-YC-6 When: "M4: recorded fired, not fired or unresolved by the task bead BD-0243 from T-YC-11's closure test; M2 prepares coverage and provenance only (OPEN-YC-6)". **§42.2** OPEN-YC-6: "M2 (coverage and population alignment; BD-0243 decides the closure at M4)". **The D10a drafter note** keeps KILL-YC-5 at M2 and moves KILL-YC-6 to M4. **§43.9** lists KILL-YC-6 (BD-0243). **Deviation:** the filing-bead cell stays "—", not BD-0243, because rule 14 accepts only gate beads (see CO6-I6-4). |
| CO6-I2-2 (b) | W | KILL-NET-3 filer BD-0238 (see (f)) |
| CO6-I2-2 (c) | W | BD-0237 ← BD-0189 is confirmed and unchanged |

## 10. I3 hand-offs (CO6-I3-1…11)

| Row | Decision | What changed |
|---|---|---|
| CO6-I3-1 | W | **D9 §35.1**, new "Round 6 (graph-root moves)" bullet: `frr-core::rng` adds StreamNamespace and RangeSpec; `::time` adds EventBudget; `::service` adds OwnerClass, WeekTime, LocalService and IndustryStop; `frr-micro::table` adds AdhesionClass, MicroVariant and TonnageRatingRow; `frr-plan::schema` adds IntervalMilli; `frr-crew::hos` adds CrewContact and ContactInitiator. `Determinism` is declared in `frr-core`. **§36.2** comments that `Determinism` is "declared in frr-core". |
| CO6-I3-2 | W | **BD-0095:** compiles the solver-free schema and the test `ReplayOracle` with `frr-kernel` absent from its closure. The world fields carry the `WorldIdentity` digest (`Blake3`), `trace` is a `Blake3` and `.determinism` a `Determinism`. A planted kernel-private import fails. **BD-0117** stays the integrated witness. |
| CO6-I3-3 (a)–(d) | W | **BD-0096:** the cutoff expansion and its rejections. **BD-0097:** `TripLeg.cutoff` and `board_at_stop`. **BD-0100:** `YardEvent::BoardingClosed`. **BD-0111:** schedules BoardingClosed. **BD-0098, BD-0101 and BD-0175:** the 09:40/09:50/10:00 boarding fixture, the 10:00 substitution rejection and the same-tick subcut order. |
| CO6-I3-4 | W | **BD-0115:** `ReportForDuty { employee, action }`, and the restore race in which only the replacement opens duty, exactly once |
| CO6-I3-5 (a)–(c) | W | **BD-0085:** `RunTimeTable.tonnage: Vec<TonnageRatingRow>` inside the digest. **BD-0096:** reads and checks the rows. **BD-0086:** the control (363.6 kN against 360.9 kN passes; 181.8 kN fails). I chose BD-0086, the TA-7 and table-determinism test bead, over BD-0098, so that the control checks the producer's rows directly. |
| CO6-I3-6 (a)–(c) | W | **BD-0111:** the `SlowOrder` → `UnitRestriction` projection and `RestrictionCleared`. **BD-0114:** grant check 4 (minimum cap; a zero cap refuses). **BD-0086:** the overlapping-restriction fixture, including after a cold-cache restore. |
| CO6-I3-7 (a)–(b) | W | **BD-0231:** the 25-mile Class 4 control (0.08, no (d) notice). **BD-0284:** reads `designated_track_mm` before rounding; a zero or unsupported denominator gives insufficient evidence. |
| CO6-I3-8 (a)–(c) | W | **BD-0092:** the CrewContact schema. **BD-0093:** folds Contacted. **BD-0094:** the controls with identical intervals. I named **BD-0109** (WP-22's `::legal` HOS on actual duty intervals, ← BD-0092) as the kernel's Crew-phase journal writer. It commits each realized contact as an `ActivityEvent::Contacted` point fact on the factual journal. |
| CO6-I3-9 (a)–(c) | W | **BD-0178:** the T-ASSET-4 life receipt (frozen roster, ±30%, ORD-88/13 Table 29's 52.0 MGT as first candidate, and the cycles-to-MGT mutant). **BD-0181:** files GATE-MAT-3's growth-life scope only on that receipt. **D10a §40.3:** GATE-ASSET-5 adds the frozen roster of T-ASSET-4 life cases, and GATE-MAT-3's When is rewritten (M2; growth-life scope only on the life receipt). |
| CO6-I3-10 | W | **BD-0322** (new, WP-38, task, P1, ← BD-0296) is the exact-oracle arm (`milp` on ≤ 20 employees, `roster::eligible`; a non-optimal instance files `NotRun`). **BD-0323** (new, WP-38, gate, P1, ← BD-0297, BD-0322) files KILL-CREW-PAIRING. **BD-0242** depends on BD-0323 and records it. **D10a §40.3:** When "M3 (BD-0297's board-rules arm and BD-0322's exact-oracle arm)", filer BD-0323. **§44.2** WP-38: milestone "M2; M3 for BD-0322 and BD-0323", and the gate is added. BD-0242, the M3 review, records the disposition. §43.8 was not changed, because the CO row did not ask for an exit-list entry. |
| CO6-I3-11 | W | **D10a §40.6:** row 25 is closed, and the table now holds one row, "No open finding". **K.4.1** row 25: "Fixed (r6)". |

## 11. I4 hand-offs (CO6-I4-1…7)

| Row | Decision | What changed |
|---|---|---|
| CO6-I4-1 | W | **BD-0145:** ThroughDivision controls (two agreement versions on one clearing cycle; a three-carrier bill divided once, Σ equal to the divisible amount; missing terms give a scoped `PricingGap`) |
| CO6-I4-2 (a)–(c) | W | **BD-0201:** PO-CAP-8's catalog controls and the support-only controls (`VoiStatus::SupportOnly`). **BD-0202 and BD-0248** (GATE-CAP-1's filers, D10a:639) report bootstrap selection frequency only under an admitted §24.5 resampling design. |
| CO6-I4-3 (a)–(b) | W | **BD-0148:** the recovery control (20 written off, 8 recovered; ends 8 / 12 / 0; replay changes no balance; three corrections must fail). **BD-0147:** the G-FA-5 lint. No bead named G-FA-5, so I placed the lint in BD-0147, the `frr-ledger` build bead. |
| CO6-I4-4 (a)–(b) | W | **BD-0206:** the MRE control (issued December 19, received December 22, due January 21, SOR/2001-207 s.4(3)) and the long-haul pair (a first-30-km-only order gives a typed full-rate gap; a complete operative order prices) |
| CO6-I4-5 (a), (c) | W | **D10a §40.3** GATE-REG-2: "M2 (BD-0208 after BD-0206; …)". **App. D** OPEN-REG-2 and OPEN-REG-3: M1 → M2. |
| CO6-I4-5 (b) | n/a | My files have no T-ECON-13 index or timing entry. The only two D10b mentions are App. K process rows. |
| CO6-I4-6 | W (index part handed off) | **D9 §35.1:** a new `frr-interchange::charges` bullet holds `ThroughDivision`, with no new edge. `frr-ledger` adds `PaymentTerms` and `TermsRule` (`StatutoryDue` replaces `OrderDate`). `frr-decide` adds `VoiStatus` with `SupportOnly`. The `_ID_INDEX` part goes to the operator (CO6-I6-5 (a)). |
| CO6-I4-7 (optional) | W | **BD-0317:** the `UsCbp` and `UsCensus` names are HYPOTHESIS until re-read (D7 §26.9) |
| CO6-I4-9 (optional, late; checked by the coordinator) | W | **D9 §35.1** (D9:803): `ObligationRef` is now cited as [D7 §26 `Obligation`], and `HandoverPolicyRef` and `DisposalMarketRef` as [D7 §25.10; meaning D8 §28.4]. A "was" note keeps the old citation. I verified the change myself: D7 has no `ObligationRef`, the `Obligation` struct is in D7 §26.9 (D7:3076), and the users carry its regulatory meaning (D6:359–380, D8:441). D7:2442–2446 declares the two refs, and D8 §28.4 items 1 and 2 define the handover policy and the disposal rule. I5 is fixing the matching D8:1288 row. |

## 12. I5 hand-offs (CO6-I5-1…5)

| Row | Decision | What changed |
|---|---|---|
| CO6-I5-1 | W | **D9 §35.1:** registers the I5 `frr-core` list (DeskId, DpKey, WorldGeneration, BeliefRev, AccessClass, SchemaId, FieldPath, IdemKey, TokenBudget, Signature, SigAlg, CardRef). `::key` adds AltId, SnapshotId, LegalCiteRef and PolicyRevision. `::refusal` holds Refusal, Repair, ProposalPatch, RetryClass, RcFamily, ExitCode, RcCode, RuleRef, RepairRef, Anchor and RefusalBasis. The frr-core row's cursor note now names frr-core's own `WorldGeneration` and `BeliefRev`. **§37.3:** `PolicyRevision` is "declared in frr-core::key". |
| CO6-I5-2 | W | **D9 §35.1** DESIGN, as listed under CO6-I6-2. In the final pass I added the receipt addresses `TerminalValueReceiptRef` and `TerminalReferenceReceiptRef` to the `frr-core::key` list, because D7 §24.3 (D7:1846) and §25.10 (D7:2452) hold them. No §35.2 edge is needed. |
| CO6-I5-3 | W | **D9 §33.3 step 5:** only the original durable writer issues `FinalNoMutation { witness }`, from a recorded zero-mutation rejection or after it fences and drains the old scope and its retained journal proves no mutation. Otherwise `op.status` answers `Unresolved`, and a late original arriving after the fence cannot commit. BD-0167 exercises this. |
| CO6-I5-4 | W | **D10a App. B.6:** new RC-722 row (a crew call not reserved on truth, D5 §20.3's conflict cause, 7xx private family). D10a:1642 adds "and RC-722". |
| CO6-I5-5 (a)–(i) | W | **BD-0122:** compiles `frr-authz` against core and claim alone. **BD-0135 and BD-0235:** check consumer closures, including through `frr-verbs`. **BD-0126:** the `car.itinerary/1` DP. **BD-0175:** the delayed miss report. **BD-0136:** emits both terminal receipts. **BD-0138:** the receipt refusals and the partial `CashApplied` check. **BD-0167:** the lost-reply race. **BD-0197 and BD-0198:** the mini profile and the ratio of paired sums. **BD-0217 and BD-0218:** the loss formula, cash-constant invariance and Inconclusive. **BD-0225, BD-0226 and BD-0227:** a Receipt without a self-hash, which BD-0226 checks, the wall closed after one request, the rotation inheriting the ledger (BD-0225 and BD-0227), and `adv-reselect/1`. **BD-0258:** sandbox rung records. I5's log places the rotation check in BD-0226. I followed the CO text, which spreads (h) over the three beads, and left BD-0226 as it is. |

## 13. Structural versus polish, and the steady-state verdict

- **Structural versus polish:** about 35% structural and 65% polish (r5: 60/40; r4: 70/30).
  - **Structural:**
    - 5 beads, 15 bead edges and 2 WP edges. Two are builders for already-tested pure ports (CO5-I6-6 (a)), one builds a world card, and two are a KILL-CREW-PAIRING runner and filer.
    - The WP-15 → WP-16 edge lengthens the WP chain to 29.
    - Two contract corrections in Part V: the gate-use cut (item 1) and `FxReceipt` (item 5).
    - The §33.3 `FinalNoMutation` writer rule.
    - Four filer moves or additions: GATE-DET-INPUTS, KILL-KERN-CONT, KILL-NET-3 and KILL-CREW-PAIRING.
    - The graph-root type homes in D9 §35.1.
  - **Polish:**
    - about 60 bead acceptance cells that mirror the owners' new fixtures;
    - the regenerated counts in §44.3, §44.4 and §45.7;
    - "was" notes and citation fixes (GATE-ASSET-1 §19 → §18.11);
    - App. E.3 aligned to D7;
    - the WP-59 wording;
    - row 25 closed;
    - four derived-text checker rules (29–32).
- **Steady-state verdict:** at steady state for Parts V and VI and Appendices B–I and K, and close to it for Part VII.
  - **Parts V and VI.** Each round-6 change corrects one clause of an existing contract. No section was added or restructured, and every checker passes with no failure carried.
  - **Part VII.** It still takes small structural additions, each a missing producer, runner or filer that an owner or reviewer named. None was a re-architecture. Rules 23–32 catch the classes found in rounds 5 and 6, including the stale derived text that round 6 found by hand.
  - **Round 7.** If CO6-I6-1…5 are closed, my parts should need polish only. The one predictable exception: an owner who names a new runner will need a bead.
- **Edits:** every draft edit used the Edit tool. The carry-over rows were appended with the Edit tool after the last row.
- **Scratch:** no file was deleted. Scratch output stayed small and in the scratchpad.

## Round 6b (fresh-eyes sweep)

Source: R6_validation_fresh_eyes.md §5 (defects 1–14) and the operator's R6b_contract.md. Every edit is marked "r6b (R6 fresh-eyes #n)", a CO6 row ID, or "§44.4 rule 33". All draft edits used the Edit tool.

### 6b.1 Defects in my parts

| # | Fix (D10b unless named) |
|---|---|
| 1 | BD-0032 adds the FAF5 and PUWS parsers (title, acceptance, WP-07 scope). BD-0142 fits `FafShareFit` by distance band × commodity group and runs T-ECON-6 with the shuffled-distance control. BD-0146 files GATE-ECON-3 from that receipt (CO6-I4-11 (a)). New producer row 0142 ← 0032. |
| 2 | BD-0027 commits the EIS anchor roster with docket identity, and the HOLD-02 corridor groups with k (CO6-I2-7 (c)). New **BD-0324** (WP-36, M2, P0) adds the NEI, Form 54, EIS-with-lineage, WSDOT, StatCan and ATTRAPI monthly-series interpreters (CO6-I2-6 (a)). Edges: BD-0185 and BD-0189 ← BD-0324. BD-0189 adds HOLD-02's `frr-flow` subject and its `NotRun` underpowered rule. |
| 3 | BD-0204 adds the TOFC/COFC and ERDC parsers before BD-0208. BD-0203 names its admitted sources: SRC-US-033, -051, -053 and -095…097, SRC-CA-014 and -015, with the s.151 A/B/D versus C/E/F split (CO6-I4-11 (c), CO6-I2-6 (c)). New **BD-0325** adds the OSM-SA canonical/quarantine split and NRWN. BD-0237 reads the canonical table only. BD-0285 adds the Schedule 750 interpreter, reuses BD-0324's Form 54, follows the OPEN-FA-6 missing-schedule fallback, adds the OPEN-ASSET-1 audit and OPEN-ASSET-2 ledger, and applies the four-corner sensitivity rule, which also goes in BD-0232 (CO6-I3-15 (a), (b)). D10a re-dates OPEN-ASSET-1 and -2 to M3, with the defaults standing until then (CO6-I3-15 (c)). |
| 4 | BD-0199 names `InfraSpec` and `InfraSpecRef`, D5 §16.6's path oracle over a capital overlay, and `InterventionBody::Construct { spec }` (CO6-I3-17 (a)). |
| 5 | BD-0222: the `Lrs` fit reads BD-0324's Form 54 and BD-0325's NRWN. Inlined T-NET-7 (CO6-I2-7 (a)). GATE-NET-LRS thresholds. F-LIN-3 at ≤ 0.5% point and ≤ 1% upper bound. BD-0223 and the D10a IDFREEZE When: `SingleReleaseReplay` if no second NARN release by M3 − 8 weeks. |
| 6 | §43.7 now reads "`frr-flow` trains/day against EIS counts (GATE-YC-HOLD-02); the capacity-screen hindcast is BD-0186, internal". BD-0186 uses a disjoint slice and aggregate answers only. |
| 7 | BD-0205 compiles D8 §28.9's `commercial.bill_audit/1`: the leak overlay with its detectability check, `ChargeComponentRef` matching, per-world counts, and pooled recall and precision (CO6-I5-11 (a), CO6-I4-11 (d)). |
| 8 | BD-0192: `release_profile: Some(RuleProfileRef)`, plus a `None` case that stays `Unresolved` (CO6-I3-17 (b)). BD-0317 adds the three Mexican predicate rows, the Mexico→US known answer and the `lead: (2 h, Some(12 h))` window cases (CO6-I4-12 (b)). |
| 9 | BD-0082 carries a world card `FxPathCard`. BD-0228 uses the USD–CAD series, BD-0308 the USD–MXN series and BD-0313 the FX rule (CO6-I4-12 (a), CO6-I2-8 (b)). BD-0192 adds an FX path sentence. D9 §32.3: the `FxRate.evidence` comment, plus the rule that a sealed world reads only its card (CO6-I2-8 (b)). |
| 10 | BD-0257 names the five §29.8 monitors, `monitor.observe` and `Suspended`, and builds the D4 §14.5 sandbox connector feeds with their `mon.feed/1` heartbeats (CO6-I2-8 (c)). New **BD-0326** (WP-63, P2) is the campaign runner: values registered before the first run, a planted trip per monitor including a withheld feed, and 200 runs (CO6-I5-11 (c)). BD-0259 ← BD-0326. BD-0123 runs 172,800 vectors with `Suspended`/`Expired` (CO6-I5-11 (b)). The D10a App. B.6 RC-310 label is widened (CO6-I5-11 (d)). |
| 11 | BD-0107: `E_MAX` 2²⁰, the `{ from, to, variant }` registry rows, the `Handler::SAME_TICK` derivation and the `EventTxn` preflight (CO6-I3-16 (a)). BD-0113 adds the PO-KERN-6 registry cases (CO6-I3-16 (b)). |
| 12 | §43.3 M5 row now reads "MXN analytical close; GATE-FA-3 conditional". §43.10 adds the Mexico–US interline sentence and the USD-functional deliverable wording. BD-0315 is a USD-functional close with MXN items remeasured. |
| 13 | BD-0145: the M1 hold is a frozen, hand-built `CustomsHold` trace, and kernel-minted holds start at M2 with BD-0318 (CO6-I4-11 (b)). |
| 14 | BD-0207 ← BD-0189, BD-0202. §44.2 WP-40 adds WP-36 and WP-39, giving two new WP edges. WP-40 moves from L17 to L18, and the chain stays at 29. |

D9 §35.1 also gains `RuleProfileRef(pub Blake3)` in `frr-core::service` (CO6-I3-17 (c)) and the `ObligationRef` cite to D7 §26.9 and D8 §28.7 (CO6-I5-11 (e)).

### 6b.2 Graph changes

- **Beads:** 3 new beads, BD-0324…0326; the next free number is BD-0327.
- **Bead edges:** 16 added, 701 → 717. §45.7's round-6b paragraph lists them.
- **WP edges:** 2 added, 206 → 208. WP-36 → WP-40 and WP-39 → WP-40.
- **WP scope cells changed:** WP-07, WP-08, WP-36, WP-40 (deps) and WP-63.
- **WP-08 milestone cell:** "M2 for BD-0325".
- **§44.4 producer map:** 8 rows added, 62 pairs in total.
- **Regenerated:** §44.3, the §44.4 results and §45.7 (a new Round 6b column and checker table).

### 6b.3 Rule 33 (`i6_rules_r6b.py`, R35) and what it found beyond the 14

- **The rule.** It reads I2's D3 §11.4 coverage table and has four parts:
  - (a) each row's building beads lie in the closure of the filer of the row's first consuming gate, at or before the row's milestone;
  - (b) every parser named in §11.4's list has a row;
  - (c) every owner gate or kill row that names a covered source (by SRC ID or a declared alias) has that row's beads in the closure of its filer;
  - (d) a v1-role App. J source that an owner row names but the table omits is listed, or fails if no bead in the filer's closure names it.
- **Exemptions, each with a reason in the script:** "Cal (rule)" law snapshots, the capture-stage GATE-SRC-* rows, and GATE-INF-SYN's synthetic variants.
- **Self-test:** 4 planted violations, one per part; all 4 fail.
- **Found beyond the 14:**
  1. **GATE-INF-SIDING's ShareAlike detection receipt** (D3 §13.11) reads OSM-SA at M2, and its filer BD-0189 had no path to BD-0325. BD-0189 is in WP-36, while BD-0325 was in WP-52, a descendant of WP-36, so the edge was impossible.
     - Fix: BD-0325 moves to WP-08 (it owns `frr-net-sa` and precedes WP-36 and WP-52), at P0 and M2, and BD-0189 ← BD-0325 is added.
     - Status: fixed.
  2. **GATE-ECON-4 (D7:897, M1)** reproduces URCS, but the table gives URCS to BD-0203 at M2.
     - Bead-side fix: BD-0141 now builds the SRC-US-033 interpreter at M1.
     - Status: **rule 33 still fails** until I2 adds the URCS row (CO6-I6-6 (a)).
  3. **BD-0222's LRS fit** also needs Form 54 and NRWN. I found this by hand before the rule existed. Fixed.
  4. **The coverage table** names GATE-NET-OSM at M3 as OSM-SA's first consumer; given finding 1 it should name GATE-INF-SIDING at M2. Handed to I2 (CO6-I6-6 (b)).
  5. **NAIP** has no row but is read through BD-0316. Listed only (CO6-I6-6 (c)).
- **No other gap.** All 15 table rows pass, and so do the parser list and every other owner gate row.

### 6b.4 Checker results (final run, `zsh r6brun.sh`, 2026-11-28)

- **Scripts 1–6** (`i6_amended_rules.py`, `i6_rules_r2.py` … `i6_rules_r6.py`): PASS. Counts: 65 WPs; 208 edges (1 advisory); 326 beads; 717 edges; types 177/75/69/3/2; priorities 236/79/11; tables 70/131/67/58; bead chain 54; WP chain 29; R20 lists 31 terse rows; R28 finds 62 pairs over 39 consumers; R34 checks 5 exceptions.
- **Self-tests:** r3 (8), r4 (7), r5 (6), r6 (4) and r6b (4) all fail as planted.
- **`i6_rules_r6b.py`:** FAIL (1), the URCS row in finding 2, handed off as CO6-I6-6 (a). This is the only failing check I carry.

### 6b.5 Hand-offs and carry-over

- **CO6 rows I applied:**
  - I3: CO6-I3-15, -16, -17;
  - I4: CO6-I4-11, -12;
  - I5: CO6-I5-11;
  - I2: CO6-I2-6, -7, -8.
- **Rows addressed to others that I read but did not act on:** CO6-I4-10, -13, -14 and CO6-I5-12.
- **Rows I appended:**
  - CO6-I6-6 (I2): the URCS row, the OSM-SA first-gate cell and the optional NAIP row;
  - CO6-I6-7 (I4, optional): name BD-0141 as the M1 URCS interpreter.
- **Structural versus polish (6b):** about 50/50.
  - Structural: 3 beads, 16 edges, 2 WP edges and one bead's WP move.
  - Polish: acceptance cells mirroring the owners' new text, and the regenerated counts.
- **Files:** no file was deleted, nothing was downloaded, and the scratch output (`i6_rules_r6b.py`, `r6brun.sh`, `r6b_run1…3.txt`) is small and in the scratchpad. Earlier checkers are unchanged.
