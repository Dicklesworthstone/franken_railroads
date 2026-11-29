# Slice E-yardcheck — notes

Scope: WP-29 Yard Check v1 (M1), WP-36 Corridor calibration (M2), WP-37 Continental aggregate scenario v0 (M2), WP-55 Continental refinement (M4). 31 beads (22 outline, 9 full detail), 4 WP epics.

## Files and splits
- Bead files: 31; WP files: 4 (`WP-29.md`, `WP-36.md`, `WP-37.md`, `WP-55.md`); children files: 22; child descriptions: 67.
- Outline beads split (21): BD-0185 (3), BD-0186 (2), BD-0187 (3), BD-0188 (4), BD-0189 (8), BD-0190 (2), BD-0288 (2), BD-0298 (3), BD-0316 (2), BD-0324 (6), BD-0363 (2), BD-0191 (4), BD-0192 (3), BD-0193 (2), BD-0281 (2), BD-0282 (2), BD-0295 (2), BD-0318 (2), BD-0243 (4), BD-0308 (3), BD-0314 (2).
- Outline bead left atomic (1): BD-0244. Both of its filings are verdict functions over receipts that BD-0243 and BD-0282 already produce, and they share one gate script.
- Full-detail bead split (1): BD-0153 (4 children). It has four separable deliverables: the types and tolerance semantics, the null-space and perturbation search, the overflow and limits work, and the verdict assembly.
- Full-detail gate beads marked "Split: not needed": BD-0160, BD-0270.

## Plan defects (most important first)
1. **KILL-YC-5 has no runner or filer.** §21.9 and §40.3 (plan line 20726: "M2 | —") name no filer for T-YC-14's neighbour-skill test, and no bead runs T-YC-14. Proposed bead (WP-36, M2, test): "T-YC-14 neighbour-skill run across the pre-registered Class I subdivisions and short lines, against dated independent references and the subdivision-median baseline; KILL-YC-5 recorded fired or not fired, with failing traffic inputs relegated to ordinal bands". Proposed edges: BD-0185 → it → BD-0189.
2. **`ident` step 6 is unowned.** Plan line 10957 says: "Step 6 is outside BD-0153. It runs in WP-36 once BD-0150's VOI is in the closure". Step 6 separates measurements through §27 `MeasurementAction`/`BeliefObject`, and no WP-36 bead builds it. It is not absorbed into BD-0288 (T-YC-12), whose scope is the VOI experiment. Proposed bead (WP-36, M2, task): "`ident` step 6, separating measurements ranked by BD-0150's VOI". Proposed edges: BD-0150, BD-0153 → it → BD-0288.
3. **Stale GATE-GEN-SEAL filer in §14.5.** Plan line 5619 still says BD-0158 consumes the "GATE-GEN-SEAL receipt (BD-0084)". After r7 DR EX-02, the generated family's receipt is BD-0330's; the seed edge (BD-0158 ← BD-0330) and the §45 row (22247) agree with that. BD-0158 follows the seed. Fix: change §14.5 to BD-0330.
4. **OPEN-YC-6's M2 preparation is unowned.** §21.6, the OPEN-YC-6 row (11482) and §40.3 (20727) say "M2 prepares coverage and provenance" for T-YC-11. BD-0324.5 only interprets SRC-MX-003. No bead measures the Mexican O-D share or the population alignment at M2. BD-0243.4 measures coverage itself at M4. Proposal: add that measurement to BD-0324.5's acceptance, or create a small WP-36 test bead.
5. **GATE-GEN-SEAL's filer list omits BD-0308.** The §40.3 row (20677) lists only BD-0084 and BD-0330, with When "Before M1 sealed runs". `gen:shortline-mx/v1` (M4) needs its own family seal before any scored run (§14.4). The same applies to `gen:two-district/v1`, which §14.4 gives to "a WP-15 task". BD-0308.3 produces the receipt under the owner row. Fix: add BD-0308 to the row and extend its When cell.
6. **The art. 232-B known answer is assigned to the wrong bead.** §26.6 (plan line 14986) names "A BD-0203 synthetic workpaper on MXN 100,000 …". BD-0203 (WP-40, M2) does not carry it in its acceptance. BD-0203 also cannot run it, because the row is authored at M4 by BD-0314, which is not upstream of BD-0203. BD-0314.2 carries the known answer and its three mutants. Fix: change §26.6 to BD-0314.
7. **KILL-KERN-CONT's census does not classify sampled orderings.** BET-9 says that "a sampled ordering is reported as model-conditional", but the census rule does not say whether that is a verified disposition. DESIGN default (fail closed): it counts in U (BD-0243.3). Owner decision needed before the roster is committed.
8. **T-KERN-11 has no tolerance for criterion (ii).** The plan names no tolerance for backlog location, throughput and resource agreement. HYPOTHESIS default: register the tolerance per case, before the run, from the whole-network run's replication spread (BD-0281, BD-0281.2).

## Observations (not defects)
- **GATE-KERN-9 without T-KERN-11.** The owner row makes "T1 refinement exercised on a trigger" a pass condition, so a late or failing BD-0281 fails GATE-KERN-9: the slip is recorded and the regional screens are preserved (BD-0193.2). BD-0191 still runs, and it reports the triggered regions as needing evidence.
- **BD-0189's downstream line** now names the seed edges only (BD-0190, BD-0207, BD-0224, BD-0237). WP-37 reads WP-36 only through the advisory link (§44.4).

## HYPOTHESIS labels used in this slice
- **Cab verbs.** The plan names no verbs for Yard Check reports, prospective promotion, NAIP labelling or continental claims. The slice uses `eval.ledger`, `claim.get` and `label.naip` (BD-0155, BD-0185.3, BD-0189.8, BD-0190.2, BD-0316.1, BD-0193.2, BD-0244).
- **BD-0153.3:** that i128 overflow checks are sufficient for the null-space arithmetic.
- **BD-0156:** the live clock-witness source is not chosen.
- **BD-0186:** the hindcast outcome definition. The plan is silent, and R006 says §25/BD-0201 register it.
- **BD-0281 / BD-0281.2:** the tolerance for criterion (ii).
- **BD-0295, BD-0295.2:** the `UsCbp` and `UsCensus` authority names (the plan's own HYPOTHESIS, §27.7).
- **BD-0308.3:** the hazard anchors a_k, until Waybill admits them (the plan's own).
- **Unregistered refusal codes (CV-6).** Each of these refusals reads "refusal (code to be registered in `registries/refusals.toml` by BD-0014's process; HYPOTHESIS)":
  - BD-0155 e2e steps 3–4 (World render backed by a parity receipt; partner row in a public payload);
  - BD-0156 steps 4–5 (slot conflict; late commitment);
  - BD-0270 step 3 (enrollment without GATE-EPI-5);
  - BD-0185.3 steps 1 and 4 (scoring before commitment; edit under the same version);
  - BD-0316.1 steps 2, 3 and 5 (label lacking visibility; Val-H2H request; edit after freeze);
  - BD-0189.8 step 4 (holdout score with SYN-01 withheld);
  - BD-0190.2 step 3 (promotion without a confirmation-family receipt);
  - BD-0314.1 (PTU and other OPEN-REG-6 premises requested as current-use rows).

  Every RC number used in the slice is plan-assigned: RC-201, RC-202, RC-241, RC-406 and RC-415.

## DESIGN choices made in this slice
- **Type names.** `Bet1Roster`, `Bet1Entry`, `TKern5Receipt`, `YardVerdict`, `SidingLabel` (WP-36); `KernBenchReceipt` (BD-0282.2); `DecisionRoster`, `RosterEntry`, `ContCensus`, `FinalDisposition` (BD-0243.1/.3); `OdClosureTest`, `OdClosureVerdict` (BD-0243.4); `ConcessionDutyPremises` and the row id `mx.lfd.art232b` (BD-0314.1).
- **Script names.** `e2e/m2_kern_gates.sh` (BD-0193.2) and `e2e/m4_continental_refined_gates.sh` (BD-0244). The other script names follow the plan.
- **Release cutoff convention.** A release at exactly the attempt's cutoff tick counts as expired (half-open cutoff). §16.9 does not state this (BD-0318.2, case 5).
- **Art. 232-B payment mapping.** Each bimonthly payment covers the preceding two-month period. This is a reading of the statute's calendar (BD-0314.1).
- **KILL-KERN-CONT integer form.** Fires iff 2K > N; clears iff 2(K + U) ≤ N.
- **BD-0324.1 unit conversion.** The 907,184.74 g per short ton conversion is pinned as a registered constant.
- **CUSUM detector.** App E.13 gives no formula, so the detector stays out of scope in BD-0187.

## Conversion conventions applied (CONVENTIONS.md)
- **CV-1.** Every gate and kill record is written as `docs/delivery/gates/<ID>/<YYYY-MM-DD>-<check-key>.md`. Fired kills, fallbacks, slips and `NotRun` outcomes also write `docs/delivery/events/<YYYY-MM-DD>-<slug>.md`.
  - Interpretation: kill dispositions use the gate layout under their own kill ID.
  - The BET-1 count (BD-0189.8) uses the same layout under `BET-1/`, because BET-1 is a bet and not a §40.3 gate.
  - The finished files that used `<GATE-ID>.md` or `docs/delivery/kills/` were aligned with Edit: BD-0158, BD-0160, BD-0189 and children .1–.8, BD-0190, BD-0190.2, BD-0270.
- **CV-2.** No ADR paths are written in this slice.
- **CV-3.** Expected Cab exit codes are stated on refusal and mutant steps: 3 for domain, evidence or qualification refusals; 6 for conflicts; 7 for authorization; 8 for detected mutants. They appear in BD-0155, BD-0156, BD-0185.3, BD-0189.8, BD-0190.2, BD-0192, BD-0270 and BD-0316.1.
- **CV-4.** Every owned script states that it exits 0, 2 or 3 under `e2e/lib/runner.sh`.
- **CV-5.** No BD-0048 or BD-0049 edges were added. BD-0192's BD-0049 edge is a seed edge.
- **CV-6.** See the HYPOTHESIS list above.

## Not self-contained
- BD-0243 reads BD-0324.5, BD-0281 and BD-0282 through transitive upstream edges only. They are named in its Dependencies section with that note.
- BD-0308 and BD-0314 cite §14.4 hazard-card and seal mechanics, and §23.4.1 obligation types, by reference rather than in full.
- Everything else is restated in the bead itself: §15.14's card types are reproduced in BD-0191, and every owned script lists §45.2's record fields.

## Checker
`python3 -I check_elab.py E-yardcheck` reports 0 errors. Before this file was written, the only warning was "`_slice_notes.md` missing".
