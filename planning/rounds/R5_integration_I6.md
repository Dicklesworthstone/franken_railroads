# R5 integration log: integrator I6

- **Date:** 2026-11-28.
- **Review integrated:** `planning/rounds/R5_review_F.md`, items 1–10. All ten touch my parts. Item 9's App. A and App. J parts were applied by I1 (D1 App. A, EP 787 row) and I2 (D3 App. J, SRC-US-054 and the segment traffic-density row); I checked both rows.
- **Also applied, at the coordinator's request:**
  - the R4 fresh-eyes report (`R4_validation_fresh_eyes.md`), §6 fixes 1–10 for my parts (see "Validation items");
  - the R4 carry-over rows CO4-I6-1…6 (see "R4 carry-over");
  - the owners' round-5 rows CO5-I1-6, CO5-I5-6…9, CO5-I3-1 and -2, CO5-I2-1 and -2, and CO5-I4-1…6.
- **Scope:** Part V (§32–38), Part VI (§39–42), Part VII (§43–45) and Appendices B–I and K.
  - Appendix A is I1's (D1) and Appendix J is I2's (D3).
  - Appendix L is generated and was not touched. No MF or ID ruling changed, so it needs no regeneration.
  - App. K.3's round rows R1…R5 are the operator's and were not touched.
- **Files edited.** Only these, and the three drafts only with the Edit tool:
  - `planning/drafts/D9_partV_substrate.md`;
  - `planning/drafts/D10a_partVI_appB_D_G.md`;
  - `planning/drafts/D10b_partVII_appC_E_F_H_I_K.md`;
  - `planning/rounds/R5_carryover.md`, where rows CO5-I6-1…CO5-I6-6 were appended after the last row;
  - this log, a new file.
- **Not edited:** every other draft, `_ID_INDEX.md` (outside my ownership; see CO5-I6-5), the spine, B8, MOR_FOLD_IN, INTEGRATION_DECISIONS, Appendix L, and the round-1 to round-4 checkers. No file was deleted.
- **Binding context:** PLAN_SPINE, B8, MOR_FOLD_IN (MF-1…MF-18) and INTEGRATION_DECISIONS (ID-1…ID-57). No MF or ID violation was found in my files; none was reversed.
- **New IDs:**
  - beads BD-0292…BD-0318, each the next free number (next free: BD-0319);
  - WP edges WP-10 → WP-03, WP-16 → WP-18 and WP-36 → WP-52 (§44.3);
  - §44.4 rules 23–28.

  No gate, kill, PO, OPEN, fixture or RC ID was minted, and no retired ID was reused.
- **Supporting files** (read-only over the plan, small, in `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/`):
  - `i6_rules_r5.py`: the new round-5 checker, rules R25–R30, with `--selftest` and `--detail`;
  - `r5run.sh` (all five checkers), `r5only.sh` and `r5selftests.sh` (the r3, r4 and r5 self-tests);
  - `facts2.py`, `i6r4_levels.py`, `clos.py`, `wpanc.py`, `wpdesc.py` and `wpwhatif.py` (graph facts, levels, closures, WP ancestry and what-if chains);
  - `r5_co4check.py`: the R4 carry-over spot check.

## 1. Review items

Decision values: W = wholeheartedly agree, S = somewhat agree, D = disagree.

| ID | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| R5-F-1 | Prove Week-0 archive completeness and restore | W | **D10b §43.4**: the archive-target list adds SRC-US-054 (the EP 787 OETA and ISP files), and the demo restores each capture by hash from the second authorized copy and shows a filed `Lost{expected_title, reason}` for every missed target. **BD-0008** archives the SRC-US-041 and SRC-US-054 targets or files `Lost` before 2026-12-31. **BD-0010** independently restores and hashes the second copy and fails on a missing target or an unreadable copy. Kept consistent with D1 §1.11's Week 0 row (CO5-I1-6 (d)). | A re-hash of whatever was archived cannot detect a missing target or a dead second copy. |
| R5-F-2 | File the shadow cutoff independently of M3 exit | W | **BD-0292** (new, WP-54, ← BD-0005) files KILL-AUTH-SHADOW by 2028-05-31 on §29.16's predicate at that cutoff, with the no-partner and late-agreement cases; **BD-0242** cites it. **§43.8/§43.10**, **D10a §40.3** KILL-AUTH-SHADOW row. **§44.4 rule 23** (prototype R25) catches a dated decision filer that waits on undated work. | The kill sat behind the company campaign, so its date could slip with M3. |
| R5-F-3 | File M2 public-product evidence before testing admission | W | **BD-0204** files the label cohort and verified-transition counts; **BD-0208** now files GATE-ECON-10 (it had no filer) and GATE-ECON-5, -6, -9, GATE-REG-1, -2 before **BD-0207**; the edge BD-0224 ← BD-0208 is gone (BD-0224 reads the dispositions through BD-0207). **D10a §40.3**: GATE-ECON-10 and GATE-REG-1 When cells ("before the first affected M2 regulatory output"). **WP-40** dependency text. | Actor-path acceptance consumed dispositions that were filed after it. |
| R5-F-4 | Bind reconciliation receipts to the admitted partner scope | W | **D10a §40.2**: `partner_operating: Option<PartnerOperatingScope>` on the scope, and `Reconciliation { partner }` resolves only when the verified manifest binds that admission and its authorized inputs. | The receipt's `CheckKind::Reconciliation` had no source for its partner (MF-1 and ID-40: reconciliation means partner records). |
| R5-F-5 | Make the week-one harness gate executable | S | **D10a §39.9** rewritten: one runnable case per M0/M1 criterion with a registered subject; a present subject earns a genuine pass; an integrity lane rejects skipped, vacuous and mislabelled results. **§39.12** GATE-HARN-1 row. **BD-0047** builds the inventory and minimal checker; **BD-0293** (new, WP-10, gate, by 2026-12-07) files GATE-HARN-1; **BD-0012 ← BD-0293** (the WP-10 → WP-03 edge). | Adopted the design. Variant: the review made BD-0047 itself the filer; I kept the build (BD-0047) and the filing (BD-0293) apart, so the gate bead has a decision clause (rule 28) and Week-0 acquisition, WP-01 setup and the WP-13 spike continue on a fail. |
| R5-F-6 | Give each two-book fault its correct recovery oracle | W | **D10a §39.5** two-book half-commit fixture: a certificate requires `Settled`; a timeout is not absence; disabling the pending pair or dropping a sibling fails. **BD-0210** runs the full §39.5 battery (FA-RAIL-ACC-14, -18) at named cuts, with `Indeterminate` while a slot may still commit. | The old oracle ("ends `CompensationRequired`") contradicted D7 §23.6. |
| R5-F-7 | Freeze the runtime budget before asking a bead to meet it | W | **D9 OPEN-RT-2** (§33.5): the manifest (profile, allocation, strata, probes, thresholds; default 50 ms p99) is frozen before the qualification run, and an open threshold files `NotRun`. **BD-0165** files the manifest; **BD-0168** measures against it. | BD-0165 could close on a threshold no one had frozen. |
| R5-F-8 | Bind socket admission to credentials the OS can verify | W | **D9 §37.4**: peer identities authenticate a process boundary only, checked against OS-observable credentials before parsing; **PO-SEC-3** fixtures add an unregistered peer, an argv bootstrap grant, a wrong-endpoint grant, a retired key id and overlapping credential predicates without an isolation control. | Socket admission named identities the kernel could not attest. |
| R5-F-9 | Correct EP 787 and traffic-density support | W | **D10b App. I** EP 787 row: §17.8's codified operators (eligible domestic manifest shipments that moved in the week; a one-sided 24 h deadline; spots and pulls by division and system). D1 App. A and D3 App. J were applied by I1 and I2. | Verified against D5 §17.8's FACT (49 CFR §§1251.1–1251.2, read 2026-11-27). |
| R5-F-10 | Make Appendix E use the registered selection-family ledger | W | **D10b App. E.7**: the rule resolves the registered selection family and any parent allocation before commitment (§28.8 step 2), separates a precommit refusal from a post-commit one, and the campaign-α example uses the family level (ID-49 keeps α = 0.05). | The appendix read as an implementation spec that skipped §28.8's accounting. |

**Counts:** 9 wholeheartedly agree (1, 2, 3, 4, 6, 7, 8, 9, 10), 1 somewhat agree (5), 0 disagree.

## 2. Proposed changes to binding decisions

None. Two placements this round look like rule changes but are not:
- BD-0308 sits in WP-55 and BD-0310 in WP-30 (both forced by §44.4 rule 19 and the round-1 optional-ancestor rule, which stand).
- D9 §35.2 grants `kernel` → `regime` for `CustomsPredicate` rows. No MF or ID ruling governs that edge; it runs downward like `crew` → `regime`.

## 3. Checker results (final run, 2026-11-28)

| Checker | Invocation | Result |
|---|---|---|
| `i6_amended_rules.py` (r1, unchanged) | `python3 -I <script> <D10b>` | PASS: 65 WPs, 204 WP edges, sinks WP-53/-60/-61/-65; 318 beads, 686 edges; leaves BD-0241/-0254/-0255/-0263; only the advisory WP-36 → WP-37 lacks a direct bead edge |
| `i6_rules_r2.py` (r2, unchanged) | `python3 -I <script> <D10b>` | PASS: root BD-0001; 26 §45.1 map rows |
| `i6_rules_r3.py` (r3, unchanged) | `--plan <all drafts>` | PASS: 263 PO rows, all proved; 224 owner and 234 register gate rows; 171 register OPEN rows; R15 type lint 0 non-opaque in every part; R16 0 hits; R17 53 of 53. Notes only: KILL-FA-3 is event-triggered (no filer by design); nine POs proved in parts |
| `i6_rules_r4.py` (r4, unchanged) | `--plan <all drafts>` | PASS: R18 44 (gate, check) pairs (r4: FAIL); R19 38 rows over 31 POs; R20 36 terse rows (reported, rule 22 allows them); R21 7 dated cells; R22 15 multi-milestone WPs; R23 0 hits over 201 IDs in every part; R24 318 references and 686 edges round-tripped |
| `i6_rules_r5.py` (r5, new) | `--plan <all drafts>` | PASS: R25 7 dated pairs (three week-one capacity notes); R26 every exit list filed (M0 10/10, M1 53/53, M2 43/43, M3 19/19, M4 6/6, M6 5/5); R27 114 rows; R28 45 bead pairs and 31 artifacts in 19 rows; R29 55 of 55 named modules and registries with a builder (an earlier r5 run listed 31 without one); R30 68 gate beads |
| Self-tests | r3 with `--own` D9 D10a D10b; r4; r5 | r3: all eight planted violations fail (R10–R17); r4: all seven; r5: all six |

Intermediate failures, each fixed before the final run:
- r1 and r2 failed when a WP-61 bead fed the M5 exit (an optional WP under a main-ladder exit); BD-0308 and BD-0314 moved to WP-55 and BD-0315 to WP-62.
- r5 R25 failed when BD-0275 took BD-0311 as a blocking predecessor; the edge was removed, and BD-0275 reads BD-0311's record at its cutoff.
- The r3–r5 runs must use zsh (`r5run.sh`), since a bash run passes only the first plan file.

Graph facts (§45.7, regenerated): types 170 task / 75 test / 68 gate / 3 doc / 2 spike; priority 232 / 76 / 10; tables 69 / 130 / 64 / 55; by first WP milestone 90 / 114 / 62 / 52; longest bead chain 54; longest WP chain 28 (L0–L27); 75 test beads naming 263 POs.

## 4. Hand-offs to other owners

These are appended to `R5_carryover.md` as CO5-I6-1…6.
- **I4 (CO5-I6-1):**
  - D7 §23.16's WP-61 paragraph still says `gen:shortline-mx/v1` is "built in WP-15". It is BD-0308 in WP-55. The other placements: BD-0314 (pack part 15 and art. 232-B) is in WP-55, BD-0315 (the analytical close) in WP-62, BD-0312 and BD-0313 in WP-61, and BD-0311 (ask tracking) in WP-41.
  - D7 §26.4 (D7:2865) says "At M1, WP-17's `resolve` recomputes every stub". The rerun bead is BD-0310 in WP-30, because WP-08 is not an ancestor of WP-17, and BD-0041 consumes the M0 stub set by its manifest digest. Confirm.
  - The §26.14 GATE-REG-1 When cell should match D10a ("before the first affected M2 regulatory output").
  - Confirm the D9 §35.1 crate homes for the new D7 types and the `kernel` → `regime` edge, and cite D9 §35.1 in D7 §22.3's `Blake3` comment.
  - Cite BD-0317 (new, WP-17, ← BD-0087) in §26.9's "Out" row as the author of the border customs `CustomsPredicate` rows, and check that its text keeps your statuses (the US release predicate and the EEI exemptions stay HYPOTHESIS).
- **I2 (CO5-I6-2):**
  - register the D4 §14 two-district world card for BD-0296's second arm;
  - cite BD-0316 (new, WP-36, ← BD-0031, → BD-0189) in D3 §13.11 as the producer of Val-SIDING's NAIP labels for GATE-INF-SIDING at M2. No bead produced them (BD-0306 labels only the Calibrate sample and Val-H2H, in WP-56), so I added it from D3's protocol; correct it if Val-SIDING should be labelled differently;
  - D4 §14.4's "Bead" line should read WP-55 (BD-0308);
  - confirm the reason for BD-0237 ← BD-0189.
- **I3 (CO5-I6-3):**
  - KILL-CREW-PAIRING (M3) has no filer or exact-oracle runner;
  - §40.6 row 25 (D6 §19.8) is still open;
  - D5 §16.9's kernel border handler had no builder bead. BD-0318 (new, WP-37, ← BD-0191, BD-0317; → BD-0192) now builds it from §16.9's "Hold lifecycle" and "Consumer of a release" bullets. Cite it in §16.9's "Owners" bullet, or name a kernel WP if WP-37 is the wrong home;
  - confirm BD-0304's clause list, PO-CREW-6 in BD-0175, and BD-0111 as the runner of the en-route brake fixture;
  - D5's `Some(CA)` should read `Some(Ca)`.
- **I5 (CO5-I6-4):**
  - D8 §27.8 should cite D9 §32.2 for `Rational` and `TickInterval`;
  - name the builder of the §27.7 customs channel's report delivery beyond BD-0295;
  - confirm the D8 producer-map rows;
  - `CustomsAuthority` is now `frr-core`.
- **Operator (CO5-I6-5):**
  - regenerate `_ID_INDEX.md` with D7's new type names (CO5-I4-5 (c));
  - fill App. K.3's R5 row.
- **I6, round 6 (CO5-I6-6):**
  - give the production `verify_gate_use` adapter (D10a §40.2) and the exit evaluator their own task beads (BD-0050 tests both today);
  - review R25's three week-one capacity notes (BD-0011, BD-0293, BD-0035 wait on undated M0 setup beads) against the actual week-one plan.

## 5. Unverified items

- I made no web fetch this round. Every new FACT in my parts is cited to an owner's dated read:
  - EP 787: D5 §17.8, read 2026-11-27.
  - The brake-test rules: D5 §17.4 (2026-11-27) and D7 §26.9 (2026-11-28).
  - Art. 232-B and KCSM's 10-Q: D7 §26.6, 2026-11-28.
  - TC Subpart F and the Duty and Rest Rules: D7 §26.9.
- **BD-0309 rests on reads that D7 did not repeat:**
  - NOM-005's effectivity and TC §§11–15 headings were not re-read by D7;
  - §232.213's further extended-haul conditions were not read (I4 §8), so BD-0309 needs a designation evidence row and never infers the designation.
- **Still HYPOTHESIS, in the owners' parts:**
  - the CTA straight-line radius reading;
  - the names `UsCbp`, `UsCensus` and `MxCustoms`.
- **DESIGN choices of mine, open to owner correction:**
  - the crate homes in D9 §35.1, with `Jurisdiction` and `CustomsAuthority` in `frr-core` and `PricingContext` in `frr-ledger`;
  - the `kernel` → `regime` edge;
  - BD-0310 in WP-30;
  - BD-0311 as a non-blocking record for BD-0275;
  - BD-0316…0318: bead text taken from D3 §13.11, D7 §26.9 and D5 §16.9, with no new fact; their placements (WP-36, WP-17, and WP-37 extending `frr-kernel`).

## 6. Validation items (R4 fresh-eyes §6, fixes 1–10)

| Fix | Status | Where |
|---|---|---|
| 1 Commercial front end | Closed | BD-0300 (front end), BD-0301 (ledger pricers), BD-0302 (§26.3 rows), BD-0303 (instrument book); BD-0277's known answers and edges; producer map rows |
| 2 Border crossing as typed state | Closed | BD-0295 (synthetic adapter, D9 §38.3); BD-0317 (new, WP-17: Rule Book's `CustomsPredicate` rows from D7 §26.9, with D7's known answers); BD-0318 (new, WP-37: the kernel border handler, D5 §16.9's hold lifecycle and release consumer; WP-37 now extends `frr-kernel`); BD-0192 ← BD-0295, BD-0318; D9 §35.1/§35.2 customs types and the `kernel` → `regime` edge. Before this pass only the adapter had a bead, so BD-0192's M2 witness tested a handler and rows that no bead built. The owners' citations are CO5-I6-1 and CO5-I6-3 |
| 3 WP-18 contract | Closed | BD-0092 (`roster::eligible`), BD-0095, BD-0096 ← BD-0085 (WP-16 → WP-18), BD-0098/0099 (`gen:plan-parity-small/v1`) |
| 4 Canadian HOS | Closed | BD-0304 (base clauses incl. ss.5, 7.1–7.4; reading rows), BD-0287 ← BD-0304; D10a OPEN-REG-8 rows → M3 |
| 5 Checker blind spots | Closed | §44.4 rules 23–28 (R25–R30, self-tested), the in-plan producer map, BD-0003 |
| 6 BD-0040 rights parity | Closed | BD-0040 (← 0039; ≤ 5% vs Schedule 700 line 11 col. (c)), BD-0041 (mapping controls, 4A/4B pair, M0 stub manifest), BD-0310 (M1 rerun) |
| 7 Cross-currency settlement | Closed | BD-0145 (PO-ECON-12 truth fold, M1), BD-0212 (same-currency at M2), BD-0228 (USD–CAD at M3) |
| 8 WP-56 truth and fit | Closed | BD-0306, BD-0307, BD-0245 ← both, BD-0246 (per-estimand KILL-INF-3); BD-0316 (new, WP-36) labels the sealed Val-SIDING set that GATE-INF-SIDING scores at M2, and BD-0189 ← BD-0316. D3's citation of it is CO5-I6-2 |
| 9 WP-61 work and a measurable gate | Closed | BD-0308, BD-0311…BD-0315; BD-0255 fails on a missed threshold |
| 10 Derived text sweep | Closed | §45.7 regenerated and its bullet lists labelled as the r3 record; §44.3 level note; §44.4 result column |

## 7. R4 carry-over

- **CO4-I6-1 (R18 named checks):** closed. R18 passes over 44 pairs. The runners are BD-0298 (T-KERN-5) and BD-0299 (T-ASSET-3/-5), and the T-NET-4/-5 source is B1 lines 430–452 (App. B.5 note).
- **CO4-I6-2 (R23, 22 hits):** closed; 0 hits in every part.
- **CO4-I6-3 (type lint):** closed; 0 non-opaque in every part.
- **CO4-I6-4:** row 34 is closed and moved to K.4.1. Row 25 (D6 §19.8) is still open (CO5-I6-3).
- **CO4-I6-5:** row 35 is closed and moved to K.4.1.
- **CO4-I6-6 (a)–(e):** closed.
  - (a) D5 uses D9's `Tick`.
  - (b) BD-0281's criterion stands.
  - (c) the `frr-core::lane` pointer is in place.
  - (d) BD-0305 is the 3DEP producer.
  - (e) BD-0148 proves PO-FA-11 at M1.
- **Spot check (`r5_co4check.py`):** 86 checks. Three regex misses were each read and found present in other words:
  - BD-0132's actor comparison is "actor transcripts agree";
  - BD-0192's RMF/RGCE case is its "Mexican fiscal known answer (D7 §26.8)";
  - D9's "`::pricing` holds `PricingInput`".
  - Real misses: 0.

## 8. I1 hand-offs (CO5-I1-6)

- **Gate-use checks.** (a) The §40.2 adapter implements `verify_gate_use` against `GateUseDecision`.
- **Fixtures.** (b) Each was added:
  - BD-0070: PO-EPI-1 membership and PO-EPI-4 gate-use fixtures, reusing BD-0050's cases;
  - BD-0022 and BD-0159: slot pairing;
  - BD-0023: PO-EPI-10 dependency heads;
  - BD-0187, BD-0188 and BD-0190: the confirmation family;
  - BD-0159 and BD-0188: quantile-grid admission.
- **Store adapter.** (c) It resolves dependency heads at a trusted committed anchor.
- **Week 0.** (d) §43.4 mirrors D1 §1.11's Week 0 row.
- **Open.** Neither the production `verify_gate_use` adapter nor the exit evaluator has its own task bead (BD-0050 tests them). This is CO5-I6-6.

## 9. I5 hand-offs (CO5-I5-6…9)

- **CO5-I5-6:** the E-scope fixtures are in BD-0196, 0235, 0258, 0226, 0227, 0197, 0198, 0175, 0172, 0167 and 0214, and in the sandbox RC-407/RC-525 roster case.
- **CO5-I5-7:** `RankedRepair.reference: RepairRef` (D9 §32.2), and `AffordabilityReceiptRef` as an opaque `frr-core::key` digest (§35.1).
- **CO5-I5-8:**
  - `Rational` and `TickInterval` moved to D9 §32.2 (D8 should cite them; CO5-I6-4);
  - `EvalCap` is mapped in §33.4;
  - the `RcCode` alias needed no D9 change.
- **CO5-I5-9:** BD-0295 delivers to D8 §27.7's customs channel at the scenario lag, and BD-0192 ← BD-0295.

## 10. I3 hand-offs (CO5-I3-1, -2)

**CO5-I3-1:**
- (a) BD-0092 builds `roster::eligible`.
- (b) BD-0115 gets the equal-endpoint counterexample (D5 §15.7 grant step 3) and the PO-CREW-2 race. It runs on `Some(Ca)` synthetic at M1, and the legal Canadian case runs in BD-0233 at M3.
- (c) BD-0304 is the base-clause bead ahead of BD-0287.
- (d) BD-0098 and BD-0099 name `gen:plan-parity-small/v1`.
- (e) The WP-16 → WP-18 edge comes from BD-0096 ← BD-0085.
- (f) PO-CREW-6's differential test is in BD-0175.

**CO5-I3-2:**
- (a) BD-0178 is now the reproduction receipt, with the tolerance max(log₁₀ 1.01, u).
- (b) BD-0231 gets the PO-MOW-1 fixtures.
- (c) D9 now writes `ReportUnit(MeasureUnitId)`.
- (d) PO-DET-2 and GATE-DET-INPUTS certify no Canadian legal case at M1.
- (e) The §35.1/§35.2 type index takes `UnitWorkWindow`, `UnitRestriction`, `PlanViolation` and `HosViolation`.

**Checks.**
- R18 passes for I3's gates.
- GATE-MAT-3, GATE-ASSET-3 and -4 name BD-0299.
- GATE-YARD-2's T-KERN-5 runner is BD-0298, and BD-0189 ← BD-0298.

## 11. I2 hand-offs (CO5-I2-1, -2)

**CO5-I2-1:**
- BD-0032 (the M0 NARN pin with `StructuralOnly`, and the 3DEP interpreter);
- BD-0033 and BD-0035 (per-mirror classes);
- BD-0036 (`ProjectionReceipt.coherence`);
- BD-0040 (← 0039; ≤ 5%);
- BD-0041;
- BD-0077;
- BD-0083 (16; 10 vs 12);
- BD-0157;
- BD-0160 and BD-0290 (BD-0290 now says −0.0016% and +30.8%; the shortcut must fail);
- BD-0190;
- BD-0220;
- BD-0237 (← 0189, 0223).

**CO5-I2-2:**
- the new beads BD-0305 (WP-07), BD-0306 and BD-0307 (WP-56), and BD-0308 (`gen:shortline-mx/v1`). BD-0308 sits in WP-55, not WP-15 (somewhat agree: WP-15 would close a WP cycle, and WP-61 would put an optional WP under the M5 exit);
- the D10a OPEN-NET-16 and App. B.5 rows;
- the §43.5 US-only fallback for GATE-NET-CARRIER;
- an addition of mine from D3 §13.11: BD-0316 (WP-36) labels the sealed Val-SIDING set that GATE-INF-SIDING scores at M2, and BD-0189 ← BD-0316 (D3's citation is CO5-I6-2).

**Checks.** GATE-YC-PARITY-01 runs through BD-0290, and BD-0290 is in BD-0160's closure.

## 12. I4 hand-offs (CO5-I4-1…6)

**CO5-I4-1:**
- (a) BD-0145 adds three cases: the `CustomsHold` border hold with no charge, a challenged `ChargeComponentRef` with its corrected payment, and the USD–CAD truth-fold case (PO-ECON-12).
- (b) BD-0212 certifies same-currency pairs only at M2. The USD–CAD pair certifies at M3 in BD-0228. GATE-FA-5 is filed per pinned binary, transport, member shape and unit support (FA-RAIL-ACC-17). WP-41's scope says so.

**CO5-I4-2:** WP-61's work beads are BD-0311…BD-0315. BD-0255 now fails on a missed GATE-FA-3 threshold. Somewhat agree, on two placements:
- the world family (BD-0308) and pack part 15 (BD-0314) sit in WP-55, and the analytical close (BD-0315) in WP-62, because the M5 exit shows the close and may not descend from optional WP-61;
- BD-0311 sits in WP-41, and BD-0275 reads it at its cutoff without a blocking edge (rule 23).

**CO5-I4-3:**
- (a) BD-0148 runs GATE-FA-7's two reductions without FA, with the 100/60/40/30 then 10/20 known answer (140 both months; 30 then 0; 10 then 0). BD-0175 requires both on the integrated run. The D10a GATE-FA-7 row is updated.
- (b) BD-0208 files GATE-ECON-5's engine and user-class dispositions separately, and KILL-ECON-3 reads both. The D10a row is updated.
- (c) BD-0203 carries the s.149 straight-line control (CAD 103 passes, CAD 103.01 fails).
- (d) BD-0201 runs the `CashCheckpoint` same-date control (90 before 40 fails at 10).

**CO5-I4-4:**
- (a) BD-0304 adds TC s.5 and ss.7.2–7.3, and BD-0304 and BD-0287 cite the two reading rows with their known answers.
- (b) BD-0284 authors the Subpart F rows and `ca.subpart_f.category`, with the known answers.
- (c) BD-0309 (new, WP-17) seeds the brake-test rows. BD-0111 runs D5 §17.4's en-route fixture on them.
- (d) BD-0041 consumes the M0 stub manifest. BD-0310 (new, WP-30) reruns it on `resolve` at M1, and BD-0176 records any superseded verdict. Somewhat agree: the review asked for WP-17, but WP-08 is not WP-17's ancestor, and adding that edge lengthens the WP chain to 29.
- (e) The D10a OPEN-REG-8 and OPEN-CREW-2 rows move to M3 with WP-50.

**CO5-I4-5:**
- (a) and (b) D9 §35.1 places `DecisionCardRef { id: DecisionId, digest: Blake3 }`, `DecisionId`, `Blake3` and `MmrRoot(Blake3)` in `frr-core::key`.
- (c) The other new D7 types get crate homes in D9 §35.1, and §35.2 gains `kernel` → `regime` for `CustomsPredicate` rows. `_ID_INDEX.md` is outside my ownership (CO5-I6-5).
- (d) `Some(Ca)` now appears in D9 PO-DET-2 and D10b BD-0115.

**CO5-I4-6:** the producer map gains `frr-econ::quote`, `::shipment`, `::billing` and `frr-demand::message` → BD-0300. The other modules and registries had rows already. FA's registries are exempt as `external`: `units`, `account_types`, `evidence_policy` and `exit_codes`. The `registries/verbs.toml` row says that D7's citations of that file are to FA's own copy.

## 13. Structural versus polish, and the steady-state verdict

- **Structural versus polish:** about 60% structural and 40% polish (r4: 70/30).
  - **Structural:**
    - 27 beads, 75 bead edges net and 3 WP edges, almost all producers that owner prose named and no bead built (the last three, BD-0316…0318, found in this log's final pass);
    - six new checker rules, with self-tests, and an in-plan producer map;
    - four new gate beads for gates that had a date or an exit-list entry but no filer of their own (BD-0292 KILL-AUTH-SHADOW, BD-0293 GATE-HARN-1, BD-0294 GATE-PLAN-2 part (iii), BD-0297 GATE-CREW-3), and a filer for GATE-ECON-10 in BD-0208;
    - the MXN path kept off the M5 exit;
    - the D9 crate homes and one new crate edge.
  - **Polish:**
    - decision-clause wording in gate beads for R30;
    - count and label regeneration in §44.3, §44.4 and §45.7;
    - `Some(Ca)`;
    - citation fixes.
- **Steady-state verdict:** approaching steady state, but not there yet.
  - Parts V and VI are at steady state. Their round-5 changes refine existing contracts, and every checker passes with no failure carried.
  - Part VII still changes structurally each round. Each change is local (a missing producer or filer, not a re-architecture), and rules 23–28 now catch the classes found this round mechanically.
  - If the owners close CO5-I6-1…4, round 6 in my parts should be mostly polish.
- **Edits:** every draft edit used the Edit tool. Two Edits did not match (a wrong type cell, and a row that had moved), and they changed nothing; I redid both correctly.
- **Scratch:** no file was deleted. Scratch output stayed small and under the scratchpad.
