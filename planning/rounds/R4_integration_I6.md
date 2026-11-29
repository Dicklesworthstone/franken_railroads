# R4 integration log: integrator I6

- **Date:** 2026-11-28.
- **Review integrated:** `planning/rounds/R4_review_F.md`, items 1–11. Items 1–8 and 10 are in my scope. Items 9 and 11 go to D1 App. A and D3 App. J, so I1 and I2 applied them; so did item 6's App. J part.
- **Also applied, at the coordinator's request:**
  - the R3 fresh-eyes report (`R3_validation_fresh_eyes.md`): §6 fixes 2, 5, 7, 9 and 10 for my parts, plus the bead parts of fixes 1 and 4;
  - the `VALIDATION_round3.md` residuals;
  - the carry-over rows CO3-op-3 and CO3-14 (a)–(f);
  - the remaining R2 fresh-eyes bloat items B3 and B9, and the three gaps named in my round-3 log;
  - the I1, I2, I3, I4 and I5 hand-offs (CO4-I1-1 (c), CO4-I2-1…4, CO4-I3-3, CO4-I4-3, CO4-I5-1, CO4-I5-2, and the I6 lists in each `R4_integration_In.md`).
- **Scope:** Part V (§32–38), Part VI (§39–42), Part VII (§43–45) and Appendices B–I and K.
  - Appendix A belongs to I1 (D1) and Appendix J to I2 (D3).
  - Appendix L is generated and was not touched. No binding ruling changed, so it needs no regeneration.
- **Files edited.** I edited only these, all with the Edit tool:
  - `planning/drafts/D9_partV_substrate.md`;
  - `planning/drafts/D10a_partVI_appB_D_G.md`;
  - `planning/drafts/D10b_partVII_appC_E_F_H_I_K.md`;
  - `planning/rounds/R4_carryover.md`, where rows CO4-I6-1…CO4-I6-6 were appended at the end;
  - this log, which is a new file.
- **Not edited:**
  - every other draft, the spine, B8, MOR_FOLD_IN, INTEGRATION_DECISIONS and Appendix L;
  - the App. K.3 R1–R3 rows, and its R4 placeholder row, which is the operator's to fill;
  - the round-1 to round-3 checkers `i6_amended_rules.py`, `i6_rules_r2.py` and `i6_rules_r3.py`.

  No file was deleted.
- **Binding context:** PLAN_SPINE, B8, MOR_FOLD_IN (MF-1…MF-18) and INTEGRATION_DECISIONS (ID-1…ID-57).
- **New IDs:**
  - beads BD-0274…BD-0291, which take the next free numbers;
  - WP edges WP-17 → WP-29 and WP-50 → WP-49.

  No gate, kill, PO, OPEN, fixture or RC ID was minted. The RC codes registered in App. B.6 are D8's, and PO-FA-11 and G-CAP-10 are D7's. No retired ID was reused.
- **Supporting files.** All are read-only over the plan and sit in `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/`:
  - `i6_rules_r4.py`: the new round-4 checker, rules R18–R24, with `--selftest` and `--detail`;
  - `r4run.sh`: runs it;
  - `r3run.sh`, unchanged: runs the round-1 to round-3 checkers;
  - `graph_stats.py`, `i6r4_levels.py` and `i6r4_ptrchk.py`;
  - `r3_edge_diff.py`, unchanged: run here as round 3 → round 4 against `rounds/PLAN_round3.md`;
  - `web_r4/`: the publisher pages and API JSON behind items 5 and 6, all under 150 KB each.

## 1. Review items

Decision values: W = wholeheartedly agree, S = somewhat agree, D = disagree. "Out" means another integrator owns the destination.

| ID | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| R4-F-1 | Schedule the first real qualification campaign | W | **D10b BD-0276** (new, WP-47, ← BD-0227) executes and closes the first Shortline-1 company campaign under §28.8. It uses the frozen Dispatcher artifact if readiness passes, otherwise `SL1-M1-CAND@1`, otherwise a scoped pre-draw refusal. **BD-0227** is now readiness only; its program-gate record moved to **BD-0242**, which depends on BD-0276 (the edge BD-0242 ← BD-0227 is gone) and evaluates §43.8 from the actual arms. A planted green readiness record leaves arm (c) unmet. **§43.8** campaign bullet and condition; **§44.2 WP-47**; **D10a §40.3.4** GATE-ARENA-2 filers BD-0139 (fixtures) and BD-0227 (family part). | Before this, no bead ran a company campaign. Arm (c) of the program gate could only be met on paper. |
| R4-F-2 | Give the month-9 and month-12 decisions executable paths | S | **D10b BD-0274** (GATE-YC-PARTNER public disposition, by 2027-08-31) and **BD-0275** (KILL-FA-2, by 2027-11-30), both ← BD-0005 only. **BD-0224** ← 0274, 0275, 0288 and cites the dated records. **BD-0252** and **BD-0255** are rewritten as the review proposes, and BD-0255 no longer files KILL-FA-2. **WP-46** is renamed "M2 exit review and dated dispositions". **§43.2**, **§43.7** and **§43.14** are updated. **§44.4 rule 13** gains the dated-filer check, prototyped as R21 over five dated cells. **D10a §40.3.5**: KILL-FA-2 → BD-0275, and GATE-YC-PARTNER → BD-0274 (INT) and BD-0252 (REC). | Adopted, with two changes. (1) The review's "§21.7" is §21.4 in the round-4 drafts. (2) BD-0274 names T-YC-12 evidence, but no bead ran T-YC-12, so I added **BD-0288** (WP-36). BD-0274 does not depend on BD-0288; it cites BD-0288's receipt only "if filed", so the date cannot slip. |
| R4-F-3 | Verify the relationship between receipts before combining them | W | **D10a §40.1 rule 4**: each consumer declares how its receipts relate, and a gate never merges a known-answer result with a parity or holdout result into one verdict. **§40.2**: a new `GateUseDecision` record, immutable and kept with its evidence, and a DESIGN step that evaluates the join on verified manifest fields first; a missing field leaves the use unmet. **D10b BD-0050** adds the receipt-join fixture: two passing receipts with different run roots fail, while the same-run control and a registered separate-run conjunction pass. | Without this, a gate could pass on two receipts that came from different runs. |
| R4-F-4 | Carry admission limits across world slices, retries and recovery | W | **D9 §33.3**: a new `WorldSliceGrant` and item 7, under which a yield, reconnect or supervised retry spends the same per-request budget. **§33.5 PO-RT-1** fixtures: the 2 + 2 + 1 event-cap case, the crash-and-replay stale-generation result, expiry recovery, and planted cap-reset, early-release and inline-fallback mutants. **D10b BD-0080** proves the slice-continuation part. | Without it, a request could escape its cap by being re-admitted. |
| R4-F-5 | Give projected coordinates a source representation and admission path | S | **D9 §32.5**: a new `ProjectedSourcePoint` staging form. A point is decoded with its source CRS, axis order and units, inverse-projected under a registered operation, and only then quantized to E7. Independent forward control points are required, and unknown frames stay staged. A FACT gives the EPSG:6372 parameters. **§32.7 PO-NET-20**; **D10b BD-0016** runs the origin, non-origin, axis, unit and Z-reference controls. | The design is adopted. The match between App. J's `Mexico_ITRF2008_LCC` and EPSG:6372 is an inference from the parameters, and the draft labels it so. epsg.org returned HTTP 403, so I read the parameters through the EPSG registry API and INEGI instead (§6). |
| R4-F-6 | Make cross-border FX selection reproducible at the evidence cut | W | **D9 §32.3**: each rate selection binds its purpose, observation date or window, applicability, source release and eligible information cut. It names its series and field, and distinguishes spot, closing, average, indicative and payment conventions. A missing value refuses unless a bounded carry-forward is admitted. A FACT covers the Bank of Canada and Banxico FIX publication rules. **§32.7 PO-DET-1**; **D10b BD-0016** runs the FX cross-rate, late-leg and FIX-column fixtures. I2 applied the App. J part. | The publisher pages confirmed the reviewer's facts (§6). |
| R4-F-7 | Resolve local clocks by dated place and use | W | **D9 §32.4**: an effective-dated assignment of location and purpose to a calendar, with each record's time basis (publisher, governing instrument or carrier) and occurrence evidence for ambiguous times. A FACT covers the LHHEUM (DOF 2022-10-28) and tzdata 2026f: Nuevo Laredo is `America/Matamoros`, Monterrey is `America/Monterrey`. **D10a §39.8**: the calendar shift is split from carrier renaming and needs proved equivalence plus a control across a fold. **D10b BD-0016** covers the calendar and fold cases, and **BD-0115** the cross-border duty-scope cases. | Verified against the law's text and zoneinfo (§6). |
| R4-F-8 | Make seeding the Beads graph resumable and verifiable | S | **D10b §45.1**: the seed-import DESIGN. Each row becomes one `br` issue with external reference `frr:BD-nnnn`; the plan kind becomes a label, priorities map P0–P3 → 0–3, and outline rows import as `epic`. The graph is validated before creation, issues are created before edges, exports round-trip, retries resume, outline splits keep the original acceptance issue, and operator edits are preserved. **§44.4 rule 21**, prototyped as R24 (291 references, 611 edges). **BD-0003** verifies a fresh seed, a partial import with retry, and an outline split. | The DESIGN is adopted. `br 0.7.6 create --help` confirms the flags. The reviewer's claims about the `br` source (that `docs` and `epic` are standard types and that a unique external-reference index exists) were not re-read, so they stay HYPOTHESIS until BD-0003's fixture runs them. |
| R4-F-9 | Prevent catalog coverage from being read as admission | Out | None in my files. The destinations are D3 App. J and D1 App. A (I2 and I1). | Applied by the owners (`R4_integration_I1.md`, `R4_integration_I2.md`). |
| R4-F-10 | Close decision aliases only when all their obligations are resolved | W | **D10a §42.1**: closing a primary closes an alias only when each of the alias's obligations has its record. Items marked "resolved" without those records are listed: OPEN-NET-4 still lacks them; OPEN-KERN-9 now has them in D5 §15.23, and OPEN-GYM-1 as ADR-01. **§42.3**: aliases keep their IDs and close on their own obligations. | Without this, an alias could lose an obligation. |
| R4-F-11 | Make the Canadian glossary distinguish clearances and work protection | Out | None in my files. The destinations are D1 App. A and D3 App. J. | Applied by I1 and I2. I2 recorded W. |

**Counts (in-scope items 1–8 and 10):** 6 wholeheartedly agree (1, 3, 4, 6, 7, 10), 3 somewhat agree (2, 5, 8), 0 disagree. Items 9 and 11 are out of scope.

## 2. Proposed changes to binding decisions

None. Nothing adopted reverses the spine, B8, MF-1…18 or ID-1…57:
- **ID-55 is unchanged.** WP-36 → WP-37 is still the only advisory edge, and every new edge is a direct producer-to-consumer edge.
- **ID-54 is unchanged** by the dated dispositions. The partner branch still scores the untouched region, and M5 still evaluates certification against its then-current pin.
- **ID-57 stays the package split**, and `fsci-opt` reaches `recon` only behind the offline solver boundary.
- **ID-40 holds.** Every "reconcil*" use in D9, D10a and D10b is either the private-partner sense or an unrelated "reconcile by key" sense. H.2.1 R003 carries the ID-40 note.
- **MF-14 is not reopened.** The agents-prepare label conflict goes to its owners as a labelling question (CO4-I6-5).

## 3. DAG and checker results (final run, 2026-11-28)

All scripts were run with `python3 -I` from the scratchpad after the last edit.

| Script | Result |
|---|---|
| `i6_amended_rules.py` (r1, unchanged) | PASS: 291 beads, 611 edges, leaves BD-0241, -0254, -0255, -0263 |
| `i6_rules_r2.py` (r2, unchanged) | PASS: 26 §45.1 map rows. R9 failed once during this pass, on the K.4.1/K.4.2 copies of RC-706 and RC-521; I fixed it by adding a "since tombstoned, App. B.6" note, not by changing the script |
| `i6_rules_r3.py` (r3, unchanged) | PASS: 224 owner gate rows, 263 PO definition rows, all 263 proved. R15 type lint on my files: D9 0/46, D10a 0/16, D10b 0/0. R16 tombstones: 0 in every part. R17: 53 listed = 53 filed. `--selftest`: FAIL (8), meaning all eight planted violations fail as intended |
| `i6_rules_r4.py` (r4, new) | **FAIL (1), on R18**: 5 named checks have no runner bead, all in other owners' gates: T-ASSET-3 and T-ASSET-5 (GATE-MAT-3, D6:989), T-NET-4 and T-NET-5 (GATE-NET-IDENT, D3:1307), T-KERN-5 (GATE-YARD-2, D5:2314). This went to CO4-I6-1. The other rules pass: R19 (38 map rows, 31 POs), R20 (39 terse rows reported, not failing), R21 (5 dated cells), R22 (15 multi-milestone WPs), R23 (201 IDs; 0 hits in my files, 22 elsewhere, CO4-I6-2) and R24 (291 references, 611 edges). `--selftest`: all seven planted violations fail with their rule names |

**Graph.**

| Measure | Round 3 | Round 4 |
|---|---|---|
| WPs | 65 | 65 |
| WP edges | 199 | 201 (+ WP-17 → WP-29, + WP-50 → WP-49) |
| Longest WP chain | 26 | 27 |
| Beads | 273 | 291 |
| Bead edges | 547 | 611 (65 added, 1 removed) |
| Longest bead chain | 49 | 51 |

Root and sinks are unchanged.
- **Bead types:** 148 task, 74 test, 64 gate, 3 doc, 2 spike.
- **Priorities:** 217 P0, 65 P1, 9 P2.
- **By §45 table:** 68 / 122 / 57 / 44.
- **By the first milestone of the bead's WP:** 88 / 107 / 54 / 42.

D10b §44.3 and §45.7 carry these figures, and §44.4's result column matches the run.

**New edges by source** (`r3_edge_diff.py` against `PLAN_round3.md`):
- **R4 review F item 1:** BD-0276 ← 0227; BD-0242 ← 0276. Removed: BD-0242 ← 0227.
- **R4 review F item 2:** BD-0274 ← 0005; BD-0275 ← 0005; BD-0224 ← 0274, 0275, 0288; BD-0288 ← 0150, 0185.
- **R4 review F items 5–7:** BD-0016 ← 0013, the core time contract for §32.4's locality and fold cases.
- **CO3-14 (a)–(b):** BD-0277 ← 0140, 0147; BD-0145 ← 0277; BD-0169 ← 0277.
- **R3 fresh-eyes §6 fix 1:** BD-0283 ← 0200; BD-0227 ← 0283.
- **R3 fresh-eyes §6 fix 4 and CO4-I3-3:**
  - BD-0278 ← 0085, 0264; BD-0265 ← 0278;
  - BD-0279 ← 0111, 0176, 0265, 0278;
  - BD-0280 ← 0118, 0265, 0278, 0279;
  - BD-0266 ← 0279, 0280.
- **R3 fresh-eyes §6 fix 5 and CO4-I3-3:**
  - BD-0191 ← 0142, 0281; BD-0281 ← 0111, 0184;
  - BD-0282 ← 0057, 0191; BD-0193 ← 0282.
- **R3 fresh-eyes §6 fix 7 and I4:** BD-0284 ← 0091, 0224; BD-0230 ← 0284, which realizes WP-50 → WP-49; BD-0233 ← 0284.
- **R3 fresh-eyes §6 fix 10 and CO4-I2-3:** BD-0286 ← 0177; BD-0181 ← 0286.
- **R3 fresh-eyes §1.1 #9:** BD-0157 ← 0090, which realizes WP-17 → WP-29.
- **CO4-I3-3:** BD-0287 ← 0092, 0093, 0224; BD-0233 ← 0287.
- **I4 (CO4-I4-3 (c)):** BD-0289 ← 0103, 0112, 0140; BD-0230 ← 0289; BD-0231 ← 0289.
- **CO4-I2-4:**
  - BD-0290 ← 0032; BD-0153 ← 0290;
  - BD-0285 ← 0032, 0104, 0224, 0290; BD-0230 ← 0285;
  - BD-0154 ← 0083;
  - BD-0291 ← 0066, 0082, 0084; BD-0230 ← 0291.
- **I1 (A2):** BD-0159 ← 0046.

**New beads:**

| Bead | Content | Source |
|---|---|---|
| 0274, 0275 | Dated dispositions | Item 2 |
| 0276 | Company campaign | Item 1 |
| 0277 | M1 pricing engines and `price_episode` | CO3-14 (a) |
| 0278 | T2b oracle | Fix 4 |
| 0279 | TA-1/TA-1D | Fix 4, CO4-I3-3 |
| 0280 | T-KERN-1b/T-KERN-2 | Fix 4 |
| 0281 | T-KERN-11 | Fix 5 |
| 0282 | GATE-KERN-8 workload | Fix 5, CO4-I3-3 |
| 0283 | TASK-CAPITAL | Fix 1 |
| 0284 | §213.237/§213.240 predicates | Fix 7, I4 |
| 0285 | T-ASSET-1/-2/-8 censuses | Fix 7, CO4-I2-4 |
| 0286 | Schotsman trace request | Fix 10, CO4-I2-3 |
| 0287 | Canadian duty extensions | CO4-I3-3 |
| 0288 | T-YC-12 | Item 2, rule 10 |
| 0289 | `WindowValuation` | I4 |
| 0290 | R-1 720/755 interpreters | CO4-I2-4 |
| 0291 | `gen:corridor-fallback/v1` | CO4-I2-4 |

**Checker changes.**
- `i6_rules_r4.py` splits table cells only on unescaped pipes, because BD-0178's acceptance writes `\|log₁₀ ratio\|`.
- The earlier scripts still split naively. Their checks read the columns before the acceptance, so the only effect is that r3's rule (c) and (d) scans see BD-0178's acceptance truncated at its first escaped pipe. They are left unchanged, as required; `i6_rules_r4.py` R18 and R20 cover that cell.
- The r4 selftest checks each rule's failure text. The R18 plant removes BD-0118's T-KERN-1 run, because the first plant, which removed BD-0281's runner, was not unique.

## 4. Hand-offs to other owners

All are in `R4_carryover.md`.
- **I1 (D1):** CO4-I6-5. Give the agents-prepare, humans-decide rule one plan-wide label (D1 §0.4), together with I4.
- **I2 (D3, D4):**
  - CO4-I6-1: runners for T-NET-4 and T-NET-5 under GATE-NET-IDENT.
  - CO4-I6-2: four B-file IDs cited without "was" (D3:1079, 1248, 1278; D4:479).
  - CO4-I6-3: type lint, D3 104/67 and D4 52/61.
  - CO4-I6-6 (c): a D3 §11.3 pointer saying that `LicenceLane` and `Taint` live in `frr-core::lane`.
  - CO4-I6-6 (d): name the producer of the 3DEP grade profiles.
- **I3 (D5, D6):**
  - CO4-I6-1: runners for T-ASSET-3 and T-ASSET-5 under GATE-MAT-3, and T-KERN-5 under GATE-YARD-2.
  - CO4-I6-2: twelve D5 hits.
  - CO4-I6-3: type lint, D5 95/95 and D6 45/71.
  - CO4-I6-4: D10a §40.6 rows 25 and 34.
  - CO4-I6-6 (a): D5's `Tick` becomes a use of D9's.
  - CO4-I6-6 (b): a criterion for T-KERN-11.
- **I4 (D7):**
  - CO4-I6-2: D7:689, 2911, 2913.
  - CO4-I6-3: type lint, D7 126/148.
  - CO4-I6-5: the D7 §22.1 label, with I1.
  - CO4-I6-6 (e): the PO-FA-11 timing, which is M1 in §23.16 and BD-0148 but M3 in §25.4.
- **I5 (D8):**
  - CO4-I6-2: D8:1016, 1492, 2804.
  - CO4-I6-3: type lint, D8 110/76.
  - `AffordabilityReceiptRef` stays under I4's CO4-I4-2 (e). D9 §35.1 records it as open.

## 5. Validation items (`VALIDATION_round3.md`)

- **IDs lost: 0.** The 10 new IDs of round 3 are all registered or used: BD-0270…0273, F-6180-3, and RC-302, -406, -602, -604, -721 in App. B.6.
- **MULTI-DEF T-ECON-13 (§22, §26):** I4 fixed it in D7. None of my parts defines it.
- **Sections over 20 lines without an evidence label: 0.**
- **"reconcil*" lines for the manual ID-40 check:** I re-read every use in my parts, about 50 lines.
  - **Outcome-by-key sense.** D9 §33.4, §33.5 (KILL-RT-2) and §37.4, and D10a B.6 (RC-314), use "reconcile" for release or commit outcomes resolved by key.
  - **ID-40 case (b) bookkeeping.** D9 §32.3 uses it for two-book pending pairs, and D10b BD-0232 for detailed work events against Paymaster's summary replay.
  - **Partner-only REC claims.** D9 §38.2 and D10a §39.2, §40.2 (`CheckKind::Reconciliation`, the [REC] label) use it this way. D10a §39.2 states that public holdouts are "never called reconciliation", which the GATE-EPI-7 lint enforces.
  - **The lint and the history.** The rest is the lint itself (BD-0021, §43.5, §44.2, H.2.1 R003 with its ID-40 note) or historical records (§40.5, App. K.4).

  None needs a change. The ID-16 and ID-30 lines are in App. L, which is generated.

## 6. R3 carry-over

- **CO3-op-3 (with I2).** D10a §42.2's OPEN-YARD-2 row points to D5 §17's reframed owner row. D4 §21.4 applies its default: reconstructed EP 724 dwell is published only for supported carrier-method vintages, and elsewhere raw physical dwell or a scoped forecast is used. D5 §17.8 carries the carrier-method projection. The three agree, so the §42.2 row needs no change. The D10a drafter note records this.
- **CO3-14 (a)–(f), I4's round-3 notes.**
  - (a) **BD-0277** is the new WP-26 M1 pricing bead: quote, contract and tariff linehaul, the fuel surcharge, switching, storage and demurrage. BD-0143's demurrage moved into it, and BD-0145 and BD-0169 consume it.
  - (b) The one-partner fixture in **BD-0143** and **BD-0145** now covers both billing paths: a joint through bill with divisions, and separate segment bills. BD-0142 and BD-0144 carry no fixture of their own and needed no change. **BD-0211** follows review D item 2.
  - (c) **BD-0147, BD-0148, BD-0175 and BD-0210** follow item 3. That includes the fuel partition control and the GATE-PLAN-4 miss-and-replan.
  - (d) **WP-39, BD-0199 and BD-0201** are updated, and App. **E.5**'s MIP column semantics now point to D7 §25.7. BD-0202 already depended only on BD-0201's enumeration and mutations, so it is unchanged.
  - (e) App. **E.4** GB-DEC-1 uses 3.50. Its break-even is exactly 1 − 2.70/24.77 ≈ 0.8910. **BD-0150–0152** follow item 6.
  - (f) The **WP-40** gate column is updated.
- **CO3-9…CO3-13, held blocks.** Every owner adopted its held cells. D10a §40.3 and §42.2 now read "owner row (§X; held text adopted r4, CO3-n)", and the two Register-owned rows (GATE-KERN-9, KILL-KERN-CONT) point to D5 §15.22. **No held block remains.**
- **Gaps from my round-3 log.**
  - **B3 is finished.** The round-history notes are compressed to "was …" or rN markers in:
    - D9 §35.1;
    - D10a §40.3, which defines the cell shorthand "r3 moved" and "r3 withdrawn";
    - D10b E.1, E.4, E.5, E.12 and E.13, §43.14 OD-01, the §45.7 crate bullet, and §44.4's result column.
  - **The rest of B9 is done.** D10a §40.6 and App. H.2.3 closed each row with the line that fixed it, and both lists moved to the new **D10b App. K.4**:
    - K.4.1 holds the 33 findings with a "Closed by (r4)" column;
    - K.4.2 holds the 52 conflicts with a closure column, plus the five near-conflicts.

    The 52 conflicts break down as 50 fixed and 2 moot. Of the near-conflicts, 4 are fixed and 1 became §40.6 row 35. §40.6 keeps only its open rows: 25, which is partly fixed, plus the new rows 34 and 35. Citations such as "H.2.3 row 45" resolve through the K.4 pointer, and rule 15's list of historical records now includes K.4.
  - **Rule 5 has a prototype:** R22, the WP-span availability check, which passes over 291 beads.
  - **The deny-list reads every retired ID:** R23 reads all 201 (198 App. B.5 old IDs plus 3 tombstones), up from three.
- **R3 fresh-eyes §6 fixes for my parts.**
  - **Fix 2:** §44.4 rules 10, 15, 16 and 22 and the R18–R24 prototype. 24 gate beads now cite their owner rows' Pass and Fail.
  - **Fix 5:** BD-0191 ← BD-0142, plus BD-0281 and BD-0282.
  - **Fix 7:** BD-0284, BD-0285, BD-0289 and BD-0291 give BD-0230 its inputs.
  - **Fix 9:** App. E.6 and the §40 opener are now indexes.
  - **Fix 10:** BD-0153's M1 numbers and the D9 §35.2 solver admission, BD-0178 retitled as a reproduction, and BD-0286.
  - **Bead parts of fixes 1 and 4:** BD-0283, and BD-0278…0280.

  The citations now read "R3 fresh-eyes §6 fix n" throughout, instead of "§2", "§5", "§9" or "#n".

## 7. I3 hand-offs (CO4-I3-3 and `R4_integration_I3.md`)

All were applied in D10b.
- **BD-0097:** the M1 itinerary producer.
- **BD-0096 and BD-0098:** the itinerary and rights predicates.
- **BD-0113:** the stale-issue and stopped-world fixtures.
- **BD-0114:** the rights, custody and access restore cases.
- **BD-0175:** the GATE-PLAN-4 miss-and-replan.
- **BD-0092, BD-0093, BD-0094 and BD-0115:** D5 §20.5 items 7–8. BD-0094 points to item 7.
- **BD-0101:** the access and TA-4 potency fixtures.
- **BD-0132:** the actor comparison.
- **BD-0183:** the release-only control.
- **BD-0228:** consumes the custody witness.
- **BD-0231:** the (f) joint, turnout, FX-MOW-6 and two-rate cases.
- **BD-0233 and new BD-0287:** the Canadian extension.
- **GATE-MICRO-1…3:** re-homed to WP-35 (BD-0266) after BD-0278…0280.
- **BD-0281 (T-KERN-11):** added to BD-0191's closure, with the edge BD-0191 ← BD-0142.
- **BD-0282:** rebuilds the GATE-KERN-8 workload.
- **BD-0178:** retitled as a reproduction.
- **BD-0286:** the Schotsman request.
- **App. E.8:** now uses D5 §15.14's release-injected `propagate`, in a new bullet on propagation with releases.
- **Held blocks:** I3's are reduced to owner rows.

## 8. I1 hand-offs (`R4_integration_I1.md` §6, CO4-I1-1 (c))

- **D10a §40.3:** GATE-EPI-2 and GATE-EPI-4 are owner rows. GATE-YC-PROSP-01 cites "GATE-EPI-6 for sequential plans only".
- **BD-0159:** ← BD-0046, with the roster-slot transition on the native adapter.
- **BD-0022:** names the roster slot and test port.
- **BD-0023:** PO-EPI-10's producer-access, counting-basis and guard-interval fixtures.
- **BD-0157:** the sample-tie control.
- **BD-0188:** the skill-threshold and comparator controls.
- **App. E.6:** cites D2 §7.3 for δ and κ, and step 4's three-way distinction.
- **D9 §35.1:**
  - `SimCursor`, `DeliveryCursor` and `ReleaseStamp` are `frr-core` wire values.
  - `LicenceLane` and `Taint` move to `frr-core::lane` as wire types whose semantics §11.3 owns. This avoids a `claim` → `src` edge, which would close a cycle.
- **`Tick` (CO4-I1-1 (c)):** D9 §32.2's `pub struct Tick(i64)` is declared the one definition. D5's alias goes to I3 (CO4-I6-6 (a)).

## 9. I5 hand-offs (CO4-I5-1, CO4-I5-2)

- **CO4-I5-1:**
  - (a) D9 §35.1 and §35.2: `gym::task` owns `ArtifactManifest`, `ComputeLedger` and the requirement-language declarations, which is the contract that `agent-ref` and `arena` read. `authz` reads `Pin`, `PrincipalKind` and `ProviderLaneId` from `core`.
  - (b) D9 §37.4: the deployment identity and custody manifest, and the caveat encoding of D8 §29.10.
  - (c) D9 §33.3: durable session records, RC-617, and `op.status` resolving across sessions.
- **CO4-I5-2:**
  - (a) App. B.6 registers RC-313, RC-314, RC-407, RC-525 and RC-611…617, and widens RC-131, RC-522, RC-603 and RC-604 (CO3-op-2).
  - (b) The 16 CO3-13 held blocks are now owner rows. OPEN-GYM-1 becomes ADR-01 in §42.
  - (c) Beads:
    - BD-0164, 0167 and 0168, with WP-42: the session-scope battery;
    - BD-0133 and 0167: the brief refresh;
    - BD-0170: the unmerged-reference and branch-reuse potency;
    - BD-0126 and 0135: compile against §35.2;
    - BD-0214: the fixed-slot annex;
    - BD-0225 and 0226: selection-family keying;
    - BD-0234 and 0235: route substitution, and R3 revocation without epochs;
    - BD-0236: the red-team pass;
    - WP-25 and BD-0135: the hazard reducer and T-GYM-9;
    - WP-32 and BD-0136: handover and frozen policy;
    - WP-38 and BD-0196: washout lost lease (PO-AGENT-5);
    - WP-31 and BD-0167: `op.status`, renewal and RC-313.

## 10. I4 hand-offs (CO4-I4-3, `R4_integration_I4.md` §3c)

- **(a)** PO-FA-11 is in the §44.4 rule-8 map and is proved by BD-0148. G-CAP-10 is carried by BD-0283 and BD-0201.
- **(b)** D9 §35.1 `frr-core::key` adds `QuoteId`, `QuoteRef`, `RfqId`, `ContractRef`, `TariffItemRef`, `AfeId`, `ScheduleRef`, `LeaseRef` and `FacilityRef`. `CustodyIntervalRef` goes in `frr-core::service`, and `PricingInput` in `frr-econ::pricing`. §35.2 adds `capital` → `ledger` and the ledger reverse-closure check.
- **(c)** Beads:
  - BD-0289 for `WindowValuation`;
  - BD-0201 for items 3 and 6 and the siding comparator swap;
  - BD-0203 for PO-REG-5's Prairie and C-39 cases;
  - BD-0192 for the RMF/RGCE fiscal fixture;
  - BD-0148 and BD-0210 for the fuel partition;
  - BD-0284 for the three §26.9 predicates.
- **(d)** The 16 CO3-12 held blocks are owner rows.
- **(e)** D9 §35.1 makes `ReferenceClassRef` and `CompositionWitnessRef` opaque under `frr-capital`. `AffordabilityReceiptRef` waits for I5.

## 11. I2 hand-offs (CO4-I2-1…4)

- **CO4-I2-1:** the 17 CO3-10 cells are owner rows. GATE-YC-SYN-01's When is M2. It stays out of §43.6, and §44.4 row 20 says why.
- **CO4-I2-2:**
  - (a) App. E.6 is an index pointing to D4 §21.4 and D2 §7.3. "Union the ranges over admissible forms" and "Y's contraction" are gone.
  - (b) D9 §35.1 places `PartyId` in `frr-core::key`, which closes the §35.2 OPEN. §35.2 has the `fsci-opt` → `recon` admission row.
- **CO4-I2-3:** BD-0025, 0029, 0041, 0073, 0162, 0178, 0220 and 0221 as listed, plus BD-0286 and its calendar row.
- **CO4-I2-4:**
  - BD-0066, 0067, 0082, 0083, 0084, 0153, 0154, 0157, 0170, 0185, 0188, 0189, 0190 and 0273 as listed.
  - The GATE-YC-PARITY-01 M1 interpreter gap is closed by **BD-0290** (WP-07) in BD-0153's closure. BD-0285 now consumes it, and was "720–722".
  - The WP-15 card digests and **BD-0291** (`gen:corridor-fallback/v1`) sit upstream of BD-0230.

## 12. Unverified or open

- **`br` source claims (item 8).** These are the standard `docs` and `epic` types and a unique external-reference index. They are HYPOTHESIS: I did not re-read the source. Only `br 0.7.6 --help` was read.
- **EPSG:6372 (item 5).**
  - epsg.org refused automated access with HTTP 403. I did not retry with other headers.
  - The parameters come from the EPSG registry API and INEGI.
  - The match to App. J's `Mexico_ITRF2008_LCC` is an inference, labelled as such in D9 §32.5.
- **Verified 2026-11-28:**
  - Bank of Canada daily, monthly and terms pages, and the Valet documentation;
  - Banxico's FIX table;
  - the LHHEUM (DOF 2022-10-28) article 5;
  - tzdata 2026f zone assignments;
  - RFC 3161 §1 and §2.4.2.
- **BNSF residual.** The roughly −0.0017% residual that my parts cite is D4's FACT. I did not re-derive it.
- **Drafter-chosen criteria (DESIGN, with an owner hand-off):**
  - BD-0281's T-KERN-11 criterion (CO4-I6-6 (b));
  - BD-0280's T-KERN-2, which files `Unavailable` until a 3DEP grade-profile producer exists (CO4-I6-6 (d)).

## 13. Round-5 carry-over

- **Held blocks:** none remain.
- **Open for round 5:**
  - **CO4-I6-1:** the five R18 named checks. This is the only checker failure.
  - **CO4-I6-2:** the 22 R23 hits outside my parts.
  - **CO4-I6-3:** the type-lint counts.
  - **CO4-I6-4 and CO4-I6-5:** D10a §40.6 rows 25, 34 and 35.
  - **CO4-I6-6 (a)–(e).**

  When owners close rows, I6 names the runners in bead acceptance, adds any producer bead, and moves the closed §40.6 rows to App. K.4.1.
- **For the round-5 reviewer:** R20 lists 39 terse task, spike or doc rows, mostly M2+ outlines. Rule 22 allows them until the outline is split, so they are not failures.

## 14. Process notes and estimate

- **Structural versus polish:** about 70% structural, 30% polish.
  - **Structural:**
    - 18 beads, 65 edges and 2 WP edges;
    - the dated-disposition and campaign paths;
    - §33.3 slice grants and §40.1–40.2 receipt joins;
    - §32.3–32.5 FX, clocks and projected coordinates;
    - the B.6 registrations and the D9 crate and edge rows;
    - §44.4 rules 21–22 and the extensions to rules 5, 8, 10, 13 and 15, with seven prototyped checks;
    - 19 named-check runners.
  - **Polish:**
    - the B3 compressions and the B9 move to K.4;
    - citation normalization (R3 fresh-eyes "§6 fix n");
    - the stale E.1 key bullet, now "D8 §27.3 quotes `EventKey (t, round, phase, target, origin, oseq)`";
    - the drafter notes in all three parts.
- **Edits:** all plan edits used the Edit tool. One mistyped Edit with a placeholder replacement was refused by the tool because it did not match, so it changed nothing. I redid it correctly.
- **Scratch:** no file was deleted. Scratch output stayed small and under the scratchpad.
