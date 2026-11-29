# Polish round 2, scope M2-a (ms:M2 × WP-08, WP-16, WP-26, WP-28, WP-36, WP-41)

**Actor:** `polish-r2-M2-a` · **Date:** 2026-11-29

**Scope:** 97 issues from `_partition.json`, 98 with the new BD-0189.9. Round 1 had left 68 of them untouched, and all 68 are now at the round-1 standard.

**Checks:** after every batch I ran `br dep cycles` (no cycles each time) and `check_tracker.py --from-db`. Every batch was clean except one: since the BD-0365 batch, the checker reports **1 error**: `frr:BD-0365.1: blocking edge to frr-hxt.5.3 has no origin metadata`. I added that edge without `--metadata`. I could not fix it myself, because `br dep add --metadata` and `br dep import` both skip an edge that already exists, and `dep remove` is forbidden. The operator has said they will re-add the edge with its metadata (see §3). No later batch added an error. The last run checked 1063 issues.

**Scratch:** this session first used `<scratchpad>/M2a/`, which OR2-02 superseded with `<scratchpad>/r2-M2-a/`. Both folders hold only my own files. The old one was left in place, and nothing was deleted, moved or copied. I wrote descriptions with Write and applied them with `br update --description-file` (or through stdin). Every write was verified read-only against the database.

## Counts

| Item | Count |
|---|---|
| Descriptions revised | 78, plus the new child BD-0189.9 |
| Children created | 1 (BD-0189.9, frr-6w3.5.9; OR1-C11). I checked with `br list --title-contains` that it exists only once |
| Blocking edges added | 3 |
| Comments added | 0 |
| Acceptance fields corrected (OR1-22) | 0 |
| Plan-bead titles or acceptance fields changed | 0 |

I made no deletes, closes, status changes, `dep remove` calls or syncs. I added no BD-0048 or BD-0049 edges (CV-5) and upgraded no epistemic label.

## 1. Changes by issue

The same items run through every revision of an untouched issue, so I list them once here and do not repeat them below:
- Numbered tests, each with its input, expectation and failure meaning, plus at least one named mutant per child.
- CV-7 receipt paths in the form `docs/delivery/receipts/<bead>/<YYYY-MM-DD>-<test-or-script>.json`.
- For every shipped script, the full §45.2 e2e contract:
  - the runner, the validator and the artifact root;
  - every record field;
  - the summary fields, with CV-11 `bead` set to the shipping bead;
  - a planted negative run `E2E_PLANT=…` with its first failing step;
  - CV-4 exits, and CV-8 for non-Cab commands.
- Rulings folded into the description, and pointers removed.

### WP-36: BD-0324 family (frr-6w3.10, .1–.4, .6)
- **BD-0324.** Added the parent e2e `e2e/m2_source_interpreters.sh` (10 steps). Its RC-840 step expects exit 7, and its PO-GEN-3 step carries the CV-6 placeholder. The consumer list now includes BDX-0014, BDX-0016, BD-0243 and BD-0189.9.
- **BD-0324.1.** OPEN-YC-3 is quoted in full, replacing the pointer "full text in BD-0189.5". Arithmetic check: 10.15 short tons comes to 907.18 gal.
- **BD-0324.2.** Added `Form54IncidentGroup` and the Straddling exclusion, both DESIGN. Consumers are BD-0189.3, BD-0188.1, BD-0222, BD-0285 and BD-0189.9.
- **BD-0324.3.** Added the `EisAnchorCount` row (lineage enum as BDX-0014 cites it) and the released slice for BD-0186.1 and BDX-0014. RC-840 exits 7.
- **BD-0324.4.** Added the support and licence fields. Public output is refused with RC-302, exit 7.
- **BD-0324.6.** Added the `ObservationModelSpec` shape and the `IntervalCensored` form for BDX-0014, with RC-201 and RC-202.

### WP-36: BD-0185 family (frr-6w3.1, .1, .2)
- **BD-0185.** CV-11 fix: the summary bead was BD-0185 and is now BD-0185.3. Added CV-1 use records for GATE-YC-PARITY-01, GATE-INF-RULES and M1-exit. The BDX-0020 dependency is stated.
- **BD-0185.1.** Added the `MethodVintage` pin, BDX-0020's known answer and the PO-YC-5 closure. MF-6 carries the CV-6 placeholder.
- **BD-0185.2.** Added `ScoreRuleRegistration` (fields DESIGN; `ScoreRuleId` is the plan's name). An edit is refused with 630 (HYPOTHESIS).

### WP-36: BD-0186, BD-0187, BD-0188 families
- **BD-0186 family.** RC-840, RC-841 and RC-302 refusals. New e2e `e2e/m2_hindcast_fence.sh`, shipped by BD-0186.1 (7 steps). A frozen outcome definition is refused with 630 (HYPOTHESIS).
- **BD-0187 family.**
  - New parent e2e `e2e/m2_sequential_monitors.sh` (8 steps).
  - BD-0187.1: `ConfirmationFamily`, `AllocationRecord` and `ConfirmationFamilyReceipt` (DESIGN). RC-841 refuses a start without a family; 630 refuses an edit.
  - BD-0187.2: `UndercoverageMonitor`, with the factors 0.6 and 2.6 (2.6⁴ ≈ 45.7).
  - BD-0187.3: GB-EPI-5 card inlined, replacing the pointer "full card in BD-0187".
- **BD-0188 family.**
  - The parent has an aggregate receipt.
  - Mutants per child: `mut-scorer-ignore-group-key`, `mut-prosp-drop-090-factor`, `mut-family-key-by-name`, `mut-suspend-all`, `mut-fit-closure-ignore-mirrors` and `mut-render-accept-parity`.
  - RC-201 and RC-302 in .4; grid CRPS carries the CV-6 placeholder.

### WP-36: BD-0189 family (frr-6w3.5, .1–.9)
- **BD-0189.**
  - Lists nine children and states the child-level edges.
  - Replaced the pointers "BD-0237.3 carries the full text" and "BD-0220 carries the full text" with the OPEN-NET-5 and OPEN-INF-6 rows.
  - The e2e has 11 steps.
- **BD-0189.1 to .7.**
  - 10, 10, 13, 12, 8, 10 and 9 tests, with mutants.
  - Refusal codes: 860, RC-841, RC-840, RC-202 and RC-201.
  - .3: the GB-YC-1 card is inlined, replacing the pointer "full card in BD-0154".
  - .4: Wilson interval [0.627, 0.905].
  - .6: OPEN-YC-4 is inlined, replacing the pointer "full text in BD-0324.4". Adds the BD-0189.9 dependency and the use record `docs/delivery/uses/BD-0189.6/ERROR-MODEL-FITS.md`.
  - .7: BD-0220.3's `OpenInf6Decision` and KILL-YARD-QUEUE are folded in (OR1-12).
- **BD-0189.8 (hand-off audit).** No step recomputed the BD-0189.5 and BD-0189.6 verdicts. Added e2e step 11, which recomputes the GATE-YC-NEI county records and the GATE-INF-SIDING verdicts with their KILL-INF-2 dispositions. The denominator goes from 10 to 11.
- **BD-0189.9 (new).** See §2.

### WP-36: BD-0190, BD-0288, BD-0298, BD-0316, BD-0363, BDX-0016, WP-36
- **BD-0190.**
  - CV-11 fix: BD-0190 becomes BD-0190.2.
  - KILL-EPI-6 inlined, replacing the pointer "full rule in BD-0156".
  - Producer names: `ConfirmationFamilyReceipt` and `ProspPreconfirmationReceipt`.
- **BD-0190.1.** `ProspPreconfirmationReceipt` (DESIGN). An edit to a frozen rule is refused with 630.
- **BD-0190.2 (hand-off).** Names the producers exactly: BD-0190.1's `ProspPreconfirmationReceipt`, and BD-0187.1's `AllocationRecord` and `ConfirmationFamilyReceipt` (RC-845 when absent).
- **BD-0288.1.** `T12ArmRun` (DESIGN) for BD-0288.2.
- **BD-0288.2 (hand-off).** Names BD-0288.1's `T12ArmRun` pairs.
- **BD-0298 family.** Names `Stage1Scores`, `ClassComparison` and `TKern5Receipt` across the children. The truth read is refused with RC-840. Arithmetic check for GB-YARD-2: B 0.061, C 0.140, 45 min.
- **BD-0316.** CV-11 fix: BD-0316 becomes BD-0316.1. OPEN-YC-4 inlined.
- **BD-0316.2.** `ValSidingAgreement` (DESIGN).
- **BD-0363 family.** `SbcPotencyReceipt` (DESIGN). Posterior arithmetic checked.
- **BDX-0016.** Failure meanings on all 14 tests. The consumers are BD-0243.4 and BD-0244 step 4.
- **WP-36.** The bead map lists BD-0189.9 (children .1–.9). The script list adds `m2_source_interpreters` (BD-0324), `m2_hindcast_fence` (BD-0186.1) and `m2_sequential_monitors` (BD-0187).

### WP-41: BD-0209, BD-0210, BD-0211, BD-0212, BD-0311
- **BD-0209 family.**
  - Removed the children.json pointer, and the `_slice_notes` pointer from .3.
  - Folded in J-commercial2's comments:
    - `it_primary_fallback_equivalence`;
    - the CV-7 paths;
    - the failure meanings;
    - FA subprocess exits are FA's own contract, never checked against CV-3.
- **BD-0210 family.** Removed the children.json pointer. The mapping of FA-RAIL-ACC-01…13 IDs is labelled HYPOTHESIS. GB-FA-2: 1.20 − 0.35 = 0.85.
- **BD-0311.** Reader API `ask_record::as_of` and `latest` (DESIGN).
- **BD-0212 and BD-0212.1.**
  - Removed the `BD-0212.children.json` pointer.
  - Folded conversion ruling CX-x3-94: BDX-0018 (M3) files check key `m3-usd-cad` under GATE-FA-1 and GATE-FA-2, from BD-0228.3's interline month, registered before its results. The M2 records stay as filed (HYPOTHESIS that the registry owner agrees).
  - BDX-0018 is added as a consumer.
  - Round 1's CV-1 path comment was already reflected in the text.
- **WP-41.** CV-9 keys folded in; the "(slice notes)" pointer removed; the risk line about the BD-0268 edge updated.

### WP-16: BD-0264, BD-0265, BD-0278, BD-0365
- **BD-0264 family.** Removed the children.json pointer. 8 and 7 tests. Added the parent check `kernel_event_driven_only`.
- **BD-0265 family.**
  - CV-11 fix: BD-0265 becomes BD-0265.2.
  - Dated PO-MICRO-4 and PO-MICRO-5 receipts.
  - Full contract for `e2e/micro_energy_fixed_point.sh`, with planted run `grade_sign_flipped` failing at step 4.
- **BD-0278 (frr-hxt.5).**
  - Removed the `BD-0278.children.json` pointer.
  - CV-11 fix: BD-0278 becomes BD-0278.4.
  - Parent check `no_frankensim_dependency`.
- **BD-0278.1.** 9 tests; mutant `mut-coupler-no-deadband`.
- **BD-0278.3.** 8 tests. Model-error example: 40 s gets +1 s and 900 m gets +18 m. Mutant `mut-round-before-model-error`.
- **BD-0278.4.** Full §45.2 contract for `e2e/micro_t2b_oracle.sh` (5 artifact steps), with planted run `slack_drop_no_force_change` failing at step 4. Mutant `mut-coupler-rigid`.
- **BD-0365, .1 and .2.**
  - Removed the children.json pointer.
  - CV-11 fix: BD-0365 becomes BD-0365.2.
  - Folded the F-kernel comment: the dated `po_micro_7` receipt and CV-8.
  - Full §45.2 contract for `e2e/micro_rail_profile_grade.sh`, with planted run `terrain_on_structure_in_main` failing at step 2.
  - **Plan alignment (correcting the earlier text):**
    - §12.7, line 3890: a shifted centreline *fails the alignment test* (`Unsupported`). It is not a case where "the rail profile governs".
    - The train straddle follows §12.7: 0% to 1.2% with half the mass on each side gives a train grade of 0.6% against the head's 1.2%. The text had 1.0%/0.5%.
    - Added the tunnel-with-portal-constraint form, the NAVD88–CGVD2013 RC-106 case, the 2 m over 100 m alignment-tolerance check, and §12.7's second mutant, "one grade value applied to the whole train" (`mut-head-grade-whole-train`).

### WP-08: BD-0325 family, BDX-0005
- **BD-0325.**
  - CV-11 fix: BD-0325 becomes BD-0325.3.
  - Folded conversion ruling CX-x1-11: the hand-off list to BDX-0005.
  - Folded CX-x3-80: RC-302, exit 7.
  - Named BD-0327's `SourceKey` and `NativeKey::{OsmWay, OsmNode, NrwnNid([u8;16])}`.
- **BD-0325.1.**
  - Producer side of BDX-0005's hand-off: added the split receipt `Lic9SplitReceipt` (name HYPOTHESIS). It gives per-country `railway=*` way counts and any-`source*` counts, which are the census denominators, and holds no tag values.
  - Qualifier precedence matches BDX-0005.
  - 10 tests; mutant `mut-router-ignores-source-qualifier`.
- **BD-0325.2.** `NrwnMarkerPost` (name HYPOTHESIS) keyed by BD-0327's `NativeKey::NrwnNid([u8; 16])`. 7 tests; mutant `mut-nrwn-catalog-date-as-observed`.
- **BD-0325.3.**
  - Real-bytes receipt `…/BD-0325.3/<date>-po_net_9_real_bytes.json`, which BDX-0005 now cites.
  - The manifest-check step is an artifact step, a cargo suite run as BD-0078 does it (CV-8).
  - The capability-mutation step expects RC-302, exit 7.
  - Planted run `leak_maxspeed_into_canonical` fails at step 3. 8 tests.
- **BDX-0005.**
  - Folded CX-x3-80. The read-set breach and the missing capability map to RC-302, exit 7 (was exit 3). A decision record without the report digest maps to 269, exit 3 (HYPOTHESIS).
  - e2e step 7, `xtask registry-check`, is now an artifact step (CV-8).
  - Planted run `drop_unclassified` fails at step 3.
  - Names `Lic9SplitReceipt` and BD-0325.3's receipt path.
  - Failure meanings on all 11 tests.

### WP-26 and WP-28: BD-0289, BD-0368, BD-0369
- **BD-0289 and BD-0289.3.** CV-11 fix: BD-0289 becomes BD-0289.3. The e2e receipt moves to `receipts/BD-0289.3/`, and nothing else cited the old path. Added planted run `rank_on_duals`, which fails at step 3.
- **BD-0368 and BD-0369 families.** Audited and left unchanged. Their scripts already ship from .3 with CV-11 beads, CV-8 cargo steps and mutant steps.

### Audited, no change needed
BD-0185.3, BD-0211, BD-0212.2, BD-0278.2, BD-0288, BD-0289.1, BD-0289.2, BD-0316.1, BD-0324.5, BD-0368 and its children .1–.3, BD-0369 and its children .1–.3, BDX-0014 and BDX-0015 needed no change. In these issues:
- every conversion comment is already folded in;
- I found no pointers;
- every CV-11 bead is the shipping bead;
- every producer named in the Dependencies section can be reached in the graph, directly or through an ancestor;
- I found no blocking edge to a later milestone anywhere in scope.

## 2. Children and edges

**Child created:** BD-0189.9 (frr-6w3.5.9, task P1, OR1-C11). It covers the real-data fits of the Form 54 preferential-sampling model and the ShareAlike OSM p_det model on M2 Calibrate slices, before GATE-INF-SIDING scores.

| Edge (consumer → producer) | Purpose | Reason |
|---|---|---|
| BD-0189.9 → BD-0161.3.3 (frr-6w3.5.9 → frr-xgr.1.3.3) | build | BD-0189.9 fits BD-0161.3.3's `osm_detect` and `form54_selection` models on M2 Calibrate slices and writes their `ErrorModelVersion` (OR1-C11) |
| BD-0189.6 → BD-0189.9 (frr-6w3.5.6 → frr-6w3.5.9) | build | GATE-INF-SIDING audits siding ensembles that read the `ErrorModelVersion`s BD-0189.9 fits and freezes before the first ensemble read |
| BD-0365.1 → BD-0278.3 (frr-hxt.8.1 → frr-hxt.5.3) | build | BD-0365.1's identity checks and BD-0365.2's full FX-KERN-14 run read grade through BD-0278.3's T2b oracle (`OracleAnswer.grade`). **This edge has no metadata (see §3)** |

All three edges are acyclic and milestone-consistent (M1 or M2 producers feeding M2 consumers). They are also rule-34-clean: no protected bead reaches BD-0365 or BD-0189.

## 3. Proposals for the operator

1. **Edge metadata.** Re-add frr-hxt.8.1 → frr-hxt.5.3 with `{"plan":"polish round 2","purpose":"build","why":"BD-0365.1 identity checks and BD-0365.2 full FX-KERN-14 run read grade through BD-0278.3's T2b oracle (OracleAnswer.grade)"}`. This clears check_tracker's only error.
2. **Plan erratum, BD-0365's §45.5 row (line 22384).** The row lists the dependencies 0264, 0305 and 0337, but PO-MICRO-7's T2 part runs on the T2b oracle. Add 0278. The child-level edge is in place now.
3. **OR1-C11, the rest.** The GATE-INF-RULES fail consequence belongs to BD-0163 (M1-c), and the GATE-INF-SYN fail consequence to BD-0221 (M2-c).
4. **BDX-0010 / OR1-21: codes to register.**
   - Codes needed for:
     - the PO-GEN-3 synthetic-origin refusal;
     - MF-6;
     - incomplete registration;
     - stake bounds;
     - rearm;
     - grid CRPS;
     - the T-YC-4 run refusal;
     - Open-closure OSM-SA;
     - the GATE-KERN-7 output refusal;
     - pairing;
     - crosswalk and lane (BD-0298.1);
     - the stage-2 class list;
     - pilot order.
   - Sources for code 630: BD-0185.2, BD-0186.2, BD-0187.x, BD-0190.1, BD-0298.3 and BD-0363.1.
   - RC-841 readings (BD-0186.1, BD-0187.1, BD-0189.3).
   - Code 269 (CX-x3-80, BDX-0005) awaits BD-0014's review.
5. **Verb registry (OR1-C04).**
   - `frr src interpret --emit rows`, with the parser IDs nei-2023-rail, form54, eis-base-year and wsdot-fgts.
   - `eval.ledger` for the Yard Check study steps.
   - `frr net census t-net-10` (BDX-0005).
   - The Cab verb that admits an ordinary recipe, used by the capability-mutation steps in BD-0325.3 and BDX-0005.
   - `econ.window --admit-rank` (BD-0289.3; already logged by round 1).
6. **Plan erratum.** Name the M2 owner of §13.9 B step 2's real fits. BD-0189.9, created in polish round 2, now does them.
7. **CV-5.** Add BD-0049 edges for the new scripts:
   - `m2_source_interpreters` (BD-0324);
   - `m2_hindcast_fence` (BD-0186.1);
   - `m2_sequential_monitors` (BD-0187);
   - `micro_t2b_oracle` (BD-0278.4);
   - `micro_rail_profile_grade` (BD-0365.2).

   Both BD-0049 and BD-0048 are already in BD-0325's and BDX-0005's closures.
8. **BD-0220.3 (WP-44, another scope).** Its text still says "The edge BD-0189.7 → BD-0220.3 is a polish proposal". The edge exists, so the sentence should be updated.
9. **T-ECON-9's M1 spike has no owner (BD-0209.3).** Name an owner, or record that it is folded into BD-0209.3.
10. **Round 3, OR2-01.** Where M2-a text names BD-0327's types (BD-0325 family), the crate is `frr-net-schema`, re-exported as `frr_net::schema`. The text needs no change unless round 3 adds crate paths.

## 4. Round size
**Large.** 78 descriptions were revised and one child was created, mostly on issues round 1 never reached. The hand-off audit found:
- 8 CV-11 summary-bead errors (BD-0185, BD-0190, BD-0316, BD-0265, BD-0278, BD-0365, BD-0325, BD-0289);
- pointers in 16 issues;
- 3 unfolded conversion rulings (CX-x1-11, CX-x3-80, CX-x3-94);
- 2 plan-text mismatches in FX-KERN-14;
- 1 missing producer artifact (the census denominators);
- 1 missing edge.

Round 3 for this layer should be small. It should still check that the open HYPOTHESIS names (`Lic9SplitReceipt`, `NrwnMarkerPost`, the verbs) are settled by their owners.
