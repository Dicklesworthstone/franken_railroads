# Polish round 4, scope M3-a (WP-38 M3 part, WP-47, WP-48, WP-51, WP-66 M3 part)

Actor `polish-r4-M3-a`. Scope: the 63 keys under M3-a in `_partition.json`.

Inputs applied:
- digest rows C-89, C-90 (ruled by OR4-03), A-01 (BDX-0028), A-02 (BD-0226.1, BD-0228.4, BD-0267.2, BD-0276.3), C-116 and C-40 follow-through;
- OR3-02 (BD-0236.2's key-set check);
- OR4-02, OR4-03 (`Connector`, `ExposureLedger`, `InterchangeId`, plus `GateReceipt` and `EvalCap` where scope beads name them), OR4-04, OR4-08, OR4-09, OR4-10, OR4-12 and OR4-14;
- the M3-a label drop in `_label_drops.md`.

Every batch ended with `br dep cycles` (no cycles) and `check_tracker.py --from-db` (0 errors, 0 warnings). After my last batch, a closing run over 1,077 issues showed one error, which is not from this scope. It is a milestone-order error on BD-0068 (M0) → BD-0319 (M1), an edge that `polish-r4-W0-M0-b` added at 19:34 UTC for OR4-11. I left it for that scope and the operator.

Mutation discipline:
- Each description was re-read with `br show --json` immediately before its update and patched by exact replacement. The patcher refuses a change unless every old text occurs exactly once, the heading lines are unchanged, the 13 template headings stay in order (WP beads keep their own template), and no epistemic label count falls.
- Text reached br through stdin (`--description-file -`). No file was written except this log and scratch files.
- Each `br dep add` was preceded by `br show` and carries `plan`, `purpose` and `why` metadata.
- No plan-bead title or acceptance field was changed. One child acceptance field was corrected (OR1-22).
- No child was created, and no edge was removed.

## Round size: medium

| Measure | Count |
|---|---|
| Beads changed | 53 of 63 (32 material, 21 editorial only) |
| Beads read in full and left unchanged | 10 |
| Edges added | 29, each with `plan: "polish round 4"`, purpose and why |
| Child acceptance corrections (OR1-22) | 1 (BD-0371.2) |
| Children created | 0 |
| Labels restored | BD-0228 (HYPOTHESIS) |

## Changes by bead

Key: **M** = material, **E** = editorial only. "Respelled" means codes rewritten as `RC-nnn` in prose (OR4-08).

### WP-51 (`frr-release`)

- **BD-0234** (frr-82m.1), M. Core-types paragraph now says the types are `frr-authz`'s except `Connector`. The `Connector` line is marked as a quote of BD-0234.5's declaration in `frr-release` (OR4-03).
- **BD-0234.1** (frr-82m.1.1), E. Code 333 respelled RC-333 in three places.
- **BD-0234.4** (frr-82m.1.4), M. The ledger block is marked as a quote of BD-0122's `frr-authz` types. The nine operations are the `frr-release` extension trait `ExposureLedgerOps` over that type (OR4-03). Adds test `ledger_types_single_home` and its acceptance line. Late in the round, BD-0122 (M1-c) came to declare `ExposureEntry` and `IntendedCap` and to list the pure transitions (`try_reserve`, `try_commit`, `release_pending`, `set_entry_state`, `set_cap`). The residual-dependency risk is therefore marked closed. The names keep their HYPOTHESIS label, because the plan names none of them.
- **BD-0234.5** (frr-82m.1.5), M. Declares `Connector` in `frr-release` (OR4-03). BD-0234 and BD-0257.4 import it. Adds test `connector_single_home`. The BD-0122 dependency line now names the argument types the trait takes.
- **BD-0235** (frr-82m.2), E. The `ExposureLedger::{…}` operations are attributed to BD-0234.4's `ExposureLedgerOps` over BD-0122's type.
- **BD-0235.2** (frr-82m.2.2), M. The `BuildClosure`, `ClosureRule` and `ClosureViolation` block is marked as a quote from BD-0002 (`xtask check-deps`). Edge → BD-0002. A garbled plan-line reference is fixed.
- **BD-0235.4** (frr-82m.2.4), M. Test 2 now asserts BD-0122's `decode_release_status` returning `StatusDecodeError::ScopeMismatch`. Edge → BD-0122.
- **BD-0236** (frr-82m.3), M. `key_files_exact` is filer-scoped (OR3-02), and the acceptance line allows BD-0262.2's appended table.
- **BD-0236.2** (frr-82m.3.2), M.
  - OR3-02: `key_files_exact` and e2e step 1 read only the tables whose `filer` is BD-0236.2, so BD-0262.2's appended `release-profile-isolation` table passes.
  - New plant `wrong_filer`.
  - The ledger predicate adds `wrong_filers` and `key_table_mutations`.
  - C-116 artifact-step shape.
  - The description H1 now matches the OR4-14 title, and the risk about the title is closed.
- **BD-0236.3** (frr-82m.3.3), E. The risk about other beads naming BD-0236.2 as the battery's shipper is marked corrected (C-112 in BD-0261, C-20 in BDX-0010).

### WP-48 (multi-carrier interline)

- **WP-48** (frr-1c6), E. RC-261 and RC-860 respelled.
- **BD-0228** (frr-1c6.1), M.
  - C-90 under OR4-03: the interchange block is now a quote. `InterchangeId`, `HandoffLineageId` and `HandoffAttemptId` are BD-0012.1's `frr-core::key` types; reach is enough (OR4-09). `InterchangeAgreement` and `CustodyTriggerRef` are BD-0143's.
  - Respelled.
  - **Label restored:** "The numbers are HYPOTHESIS until BD-0014's registry review (CV-6)". The HYPOTHESIS count is now 4; it was 3 before round 4 and 2 after the drop.
- **BD-0228.2** (frr-1c6.1.2), E. The statement digest moves to the artifact step's `digest` field (C-116).
- **BD-0228.3** (frr-1c6.1.3), E. Respelled (eight places).
- **BD-0228.4** (frr-1c6.1.4), M.
  - A-02 confirmed: e2e steps 5 and 6 assert RC-261 and RC-860, so the bead takes an edge → BDX-0010 and states it.
  - The step-field sentence is split into the `cab_step` list and BD-0048's artifact-step shape (C-116).
  - Respelled.
- **BD-0229** (frr-1c6.2), E. The verb is now `frr observe query`, and C-116 is applied.
- **BDX-0018** (frr-1c6.3), M.
  - Scope items renumbered; they read 1, 2, 4, 3.
  - Respelled; C-116 applied.
  - The ledger predicate adds `wrong_filers == 0 && key_table_mutations == 0`, with a reason.
  - New plant `edit_first_filer_table`, which must exit 2 at step 8 (OR3-02: an append may not change BD-0212.1's tables).

### WP-47 (Arena qualification)

- **WP-47** (frr-swz), E. BDX-0027 and BDX-0026 are added to the Scope list. The bead map's BD-0225.4 entry needs .2, .3 and .6.
- **BD-0225** (frr-swz.1), E. Respelled RC-841, RC-842, RC-845, RC-868 and RC-870; the note about the unprefixed registry row now cites OR4-08.
- **BD-0225.1** (frr-swz.1.1), E. Respelled RC-868.
- **BD-0225.2** (frr-swz.1.2), E. The restart step is named as step 4, which restarts `frr-qualsvc`, the ledger host.
- **BD-0225.3** (frr-swz.1.3), M.
  - C-40 follow-through. `ClaimText` and `StudyType` are now quoted from BD-0135.3 (`frr-arena::receipt`), with a "not declared here" comment. `QualificationProgramRef` is BD-0012.1's (OR4-04).
  - The open type-home risk is marked settled.
  - Respelled RC-842 and RC-869.
- **BD-0225.4** (frr-swz.1.4), E. Respelled RC-841.
- **BD-0225.5** (frr-swz.1.5), E. Step 2 records the summary's `decision` and passes on either value; step 6 checks `refusal_code` RC-868.
- **BD-0225.6** (frr-swz.1.6), M. Edge → BD-0126.1 for `EvalCap` (test 7, ARH-14; OR4-03). Respelled RC-870.
- **BD-0226.1** (frr-swz.2.1), M.
  - Dependencies now list direct edges to BD-0225.1, .2, .3, .4 and .7 and to BD-0135.3 (`range_breaches`).
  - A-02 declined: the bead only cites RC-868 (BD-0225.1 emits it, BD-0225.5 asserts it), so it takes no BDX-0010 edge, and the bead says so.
- **BD-0226.2** (frr-swz.2.2), M. Edges → BD-0225.7 and BD-0225.4.
- **BD-0226.4** (frr-swz.2.4), M. The dependency text was wrong: ARH-06 is BD-0135.5's M1 reducer, not BD-0225.6's. It now names BD-0147.2 (`project()`, `PolicySet`), BD-0135.5 and BD-0135.2 (the requirement evaluator, `legal.common_carrier`), with edges to all three.
- **BD-0227** (frr-swz.3), E. Dependency sub-bullets indented.
- **BD-0227.1** (frr-swz.3.1), M. C-116 shape. The ledger predicate adds `wrong_filers` and `key_table_mutations`.
- **BD-0227.2** (frr-swz.3.2), M.
  - Step 1's key-file check is filer-scoped (OR3-02).
  - `EvalCap` is attributed to BD-0126.1 and minted by BD-0164.4, with an edge → BD-0126.1.
  - The existing BD-0225.6 edge is stated.
  - Predicate and C-116 shape applied.
- **BD-0227.3** (frr-swz.3.3), M. C-116 shape and predicate. "Downstream" is split out of the BD-0320 bullet.
- **BD-0227.4** (frr-swz.3.4), M. C-116 shape and predicate (OR3-02 reason stated). "Downstream" is split out of the BD-0320 bullet.
- **BD-0267** (frr-swz.4), E. Respelled RC-865.
- **BD-0267.1** (frr-swz.4.1), E. Respelled RC-865. The BDX-0010 line says the child emits it.
- **BD-0267.2** (frr-swz.4.2), M.
  - A-02 declined: the bead only cites RC-256, which BDX-0025 emits, so it takes no BDX-0010 edge, and the bead says so.
  - Edge → BD-0135.6 for `ComparisonRangeReceipt`.
  - Respelled.
- **BD-0267.3** (frr-swz.4.3), M.
  - The quote attribution names BD-0135.3 for `ClaimText` and `StudyType` (C-40), with an edge → BD-0135.3.
  - The M4 hand-off now says BDX-0026 declares the regional keys in its own appended table (OR3-02).
  - "Downstream" is split out.
- **BD-0276** (frr-swz.5), E. Respelled RC-842 and RC-860.
- **BD-0276.1** (frr-swz.5.1), E. Respelled RC-842 and RC-860.
- **BD-0276.2** (frr-swz.5.2), M. Edge → BD-0135.3 (`DispositionCounts`, test 5).
- **BD-0276.3** (frr-swz.5.3), M.
  - A-02 confirmed: step 3r asserts RC-860, so the bead takes an edge → BDX-0010, stated.
  - Step 4 records the decision and passes on any decision.
  - Respelled.
- **BDX-0027** (frr-swz.7), E. "the minting of `EvalCap` (BD-0164.4; the type is BD-0126.1's, OR4-03)".

### WP-38, M3 part

- **BD-0322** (frr-xqs.8), M. C-116: the `cab_step` and `artifact_step` field lists are separated, and the oracle digest goes in `digest`, not `output_digest`.
- **BD-0323** (frr-xqs.9), M. C-116 shape and ledger predicate.
- **BDX-0028** (frr-xqs.10), M.
  - A-01: the operator's direct edge → BDX-0010 is stated in Dependencies.
  - RC-863 respelled in unit test 5 and e2e step 4.
  - The stale risk is rewritten: the BDX-0010 row now lists this bead (D-29), and the edge exists. It keeps the HYPOTHESIS label for the number.
  - C-116 shape and predicate.

### WP-66, M3 part

- **WP-66** (frr-idd), M.
  - C-89: the table gains `e2e/gate_harn8_v1_record.sh` (BD-0373.2, 6 steps), `e2e/gate_dec4_atlas_records.sh` (BD-0375.2, 5 steps) and `e2e/gate_dec6_record.sh` (BD-0377, 5 steps), all read by BD-0249.
  - The `ns11_v1.sh` row names BD-0373.1's rerun (`reruns: BD-0372.3`).
  - Fresh reading found two wrong step counts: `ns11_v1.sh` has 12 steps, not 11 (BD-0372, BD-0372.3), and `kernel_mechanism_interventions.sh` has 16, not 10 (BD-0382, BD-0382.3).
  - The `decision_atlas.sh` reader is BD-0375.2.
  - Respelled RC-331, RC-336, RC-871 and RC-421.
- **BD-0370** (frr-idd.1), E. The `FlipBoundary` summary is attributed to BD-0149 (`frr-decide`; BD-0341 proves the round trip), with a note that the variant payloads are omitted. It said "copied", but it omits them. This is an epic, so it takes no edge (OR4-10(c)).
- **BD-0370.1** (frr-idd.1.1), M.
  - Same quote attribution as BD-0370.
  - "reached through BD-0224" for BD-0338 corrected; a direct edge has existed since round 3.
  - The redundant "In the closure" bullet is merged into the round-3 edge list.
  - New edges → BD-0149 (`FlipBoundary`), BD-0350 (`ManeuverWitness`), BD-0352 (`EquipmentRouteCompatibility`) and BD-0344 (`AmountResult<T>`; not an OR4-09 foundation family).
- **BD-0370.2** (frr-idd.1.2), M. Edge → BD-0149 (`DecisionCard` bytes, `FlipWitness`, `FlipKind`).
- **BD-0370.3** (frr-idd.1.3), M. Edges → BD-0334 (the PO-EPI-8 fixtures under `fixtures/permanent/gauge/epi8/` that tests 6 and 7 rerun), BD-0149 and BD-0350. The risk names BD-0334 as the fixture owner.
- **BD-0371** (frr-idd.2), E. Record layout: BD-0005's front matter carrying the fields of BD-0320's `GateReceipt` (OR4-03).
- **BD-0371.1** (frr-idd.2.1), M. Edge → BD-0149 (items (a) and (b)).
- **BD-0371.2** (frr-idd.2.2), M.
  - `GateReceipt` is attributed to BD-0320 (OR4-03).
  - C-116 shape. The predicate adds `wrong_filers` and `key_table_mutations` (BD-0373.2 appends later).
  - **Acceptance field corrected (OR1-22):** it said "passes xtask plan-check", which contradicts the description (round 3 moved the record checks to BD-0059's `cargo xtask gate-record`). It now names the gate-record checks and BD-0005.1's ledger check.

### Read in full and left unchanged (10)

WP-51, BD-0234.2, BD-0234.3, BD-0235.1, BD-0235.3, BD-0236.1, BD-0228.1, BD-0225.7, BD-0226 and BD-0226.3.

## Edges added (29)

All edges are `blocks` and carry metadata `plan: "polish round 4"`. Every producer is at M0, M1, W0 or the same M3 subtree, so milestone order holds. No dependent is in the closure of BD-0331, BD-0332, BD-0328, BD-0329, BD-0330 or BD-0082, so rule 34 holds. No dependent is a dated filer reading at a cutoff, so rules 13 and 23 hold.

| Dependent | Producer | Purpose | Source |
|---|---|---|---|
| BD-0235.2 (frr-82m.2.2) | BD-0002 (frr-6sf.2) | contract | fresh reading (CV-13) |
| BD-0235.4 (frr-82m.2.4) | BD-0122 (frr-23h.1) | contract | fresh reading |
| BD-0228.4 (frr-1c6.1.4) | BDX-0010 (frr-877.15) | contract | A-02 (OR4-02) |
| BD-0276.3 (frr-swz.5.3) | BDX-0010 (frr-877.15) | contract | A-02 (OR4-02) |
| BD-0225.6 (frr-swz.1.6) | BD-0126.1 (frr-93e.1.1) | contract | fresh reading, OR4-03 |
| BD-0226.1 (frr-swz.2.1) | BD-0225.1, .2, .3, .4, .7 (frr-swz.1.1–.4, .7) | qualification | fresh reading |
| BD-0226.1 (frr-swz.2.1) | BD-0135.3 (frr-wab.1.3) | contract | fresh reading |
| BD-0226.2 (frr-swz.2.2) | BD-0225.7, BD-0225.4 | qualification | fresh reading |
| BD-0226.4 (frr-swz.2.4) | BD-0147.2 (frr-9t0.1.2), BD-0135.2 (frr-wab.1.2) | contract | fresh reading |
| BD-0226.4 (frr-swz.2.4) | BD-0135.5 (frr-wab.1.5) | qualification | fresh reading |
| BD-0227.2 (frr-swz.3.2) | BD-0126.1 (frr-93e.1.1) | contract | fresh reading, OR4-03 |
| BD-0267.2 (frr-swz.4.2) | BD-0135.6 (frr-wab.1.6) | contract | fresh reading |
| BD-0267.3 (frr-swz.4.3) | BD-0135.3 (frr-wab.1.3) | contract | C-40 follow-through |
| BD-0276.2 (frr-swz.5.2) | BD-0135.3 (frr-wab.1.3) | contract | fresh reading |
| BD-0370.1 (frr-idd.1.1) | BD-0149 (frr-2hg.1), BD-0350 (frr-bww.3), BD-0352 (frr-1f0.6), BD-0344 (frr-877.8) | contract | fresh reading |
| BD-0370.2 (frr-idd.1.2) | BD-0149 (frr-2hg.1) | contract | fresh reading |
| BD-0370.3 (frr-idd.1.3) | BD-0334 (frr-lye.9) | qualification | fresh reading |
| BD-0370.3 (frr-idd.1.3) | BD-0149 (frr-2hg.1), BD-0350 (frr-bww.3) | contract | fresh reading |
| BD-0371.1 (frr-idd.2.1) | BD-0149 (frr-2hg.1) | contract | fresh reading |

The operator's batch already held BDX-0028 → BDX-0010 (A-01, `_operator_applied_pre.md`). This round states that edge in the bead and adds nothing to it.

## A-02 decisions (OR4-02)

| Bead | Code | Decision |
|---|---|---|
| BD-0226.1 | RC-868 | cites only (BD-0225.1 emits it, BD-0225.5 asserts it). No edge, stated in the bead |
| BD-0228.4 | RC-261, RC-860 | asserts both (e2e steps 5 and 6). Edge added, stated |
| BD-0267.2 | RC-256 | cites only (BDX-0025 emits it). No edge, stated |
| BD-0276.3 | RC-860 | asserts it (step 3r). Edge added, stated |

BD-0228 and BDX-0018 also cite RC-261 and RC-860 without emitting or asserting them, so they take no edge.

## Hand-off audit (121 round-3 edges, all held by scope beads)

I checked all 121 edges with `plan: "polish round 3"`. Every one is acyclic, keeps milestone order, and its why still matches the bead text, with four exceptions, all harmless:
- **Epic edges (OR4-10(c)):** BD-0267 → BD-0126.1 and BD-0235 → BD-0234.3, BD-0234.4 and BD-0234.5 are CV-13 edges held by epics. They are redundant: BD-0267 waits on BD-0225, and BD-0235 waits on BD-0234 and so on the whole subtree. The operator may keep or remove them (proposal 2).
- **Stale whys:** BD-0235 → BD-0234.4 names "BD-0234.4's ExposureLedger", which is BD-0122's type under OR4-03; BD-0234.4 holds the `ExposureLedgerOps` trait. The round-3 edge BD-0234.5 → BD-0122 still says BD-0234.5 "implements the frr-authz Connector trait"; since OR4-03 the trait is BD-0234.5's own, and BD-0122 supplies its argument types (proposal 1).

## Quote checks (OR4-12)

- BD-0234.4's ledger block matches BD-0122's declaration field for field. Only the order of the `ExposureEntry` and `ExposureState` items differs.
- BD-0228's `InterchangeId(u32)` matches BD-0012.1. BD-0012.1 lists `HandoffLineageId` and `HandoffAttemptId` as opaque §35.1 references without giving shapes, so BD-0228's quote (a `Blake3` newtype and a three-field struct) cannot be checked yet (proposal 4).
- BD-0322's `roster::eligible` signature matches BD-0092.5.
- BD-0370 and BD-0370.1 summarize BD-0149's `FlipBoundary` without variant payloads. They are now marked as a summary, not a copy.

## Proposals for the operator

1. **Re-annotate the why** on BD-0234.5 → BD-0122: "takes BD-0122's `FenceToken`, `SendIntent`, `SendOutcome` and `TargetReceipt`". On BD-0235 → BD-0234.4, the why should read "`ExposureLedgerOps`". I did not re-add either edge.
2. **Epic edges** BD-0267 → BD-0126.1 and BD-0235 → BD-0234.3, .4 and .5 (OR4-10(c)): optional removal. Each is redundant through a parent edge.
3. **BD-0257.4** (cross-scope): its type-home line says BD-0234.5 declares `SendIntent`, `SendOutcome` and `FenceToken` with `Connector`. BD-0122 declares those three (OR4-03); only `Connector` is BD-0234.5's.
4. **BD-0012.1** (W0-M0 scope): give `HandoffLineageId` and `HandoffAttemptId` shapes. BD-0228's sketch would keep its quote matching, as was done for `InterchangeId`.
5. **CONVENTIONS, at the next unfreeze:** say whether a bead must list BD-0048's full artifact-step shape or may list the required subset. BD-0235.3, BD-0236.3, BD-0370.3 and BDX-0027 list `step, object, digest, predicate, verdict`, a correct subset, and I left them as they are.
6. **BDX-0027's description H1** differs slightly from its title. I did not change it.

Withdrawn during the round:
- BD-0122 now declares `ExposureEntry`, `IntendedCap` and `RateScopeRef` and lists the pure transitions (M1-c).
- BD-0164.4 now names BD-0126.1 as `EvalCap`'s declarer.

## Rule slips

- None in mutations.
- Twice I discarded a read-only command's output with `> /dev/null`. No file was created or changed.
- I edited my own scratch patcher so that it skips the 13-heading order check for WP keys, which use the WP template. Heading lines are still compared unchanged.

## Steady-state signal

- (a) Material: 32 beads.
- (b) Editorial only: 21 beads.
- (c) Read in full and unchanged: 10 beads.
- Of the 32 material beads, 23 carry at least one finding from fresh reading rather than a digest row or ruling.
  - Most are CV-13 edge gaps: 26 of the 29 edges came from fresh reading. The two A-02 edges and the C-40 follow-through edge did not.
  - The others are the ledger-check predicates (from BD-0005.1's guidance), BD-0226.4's wrong dependency text, the C-40 follow-through in BD-0225.3 and BD-0267.3, BDX-0018's scope numbering and plant, and two wrong step counts in WP-66.
  - The other 9 came only from digest rows or rulings (OR4-03, OR3-02, A-02, C-116).
- **Judgment:** a fifth round is warranted for this scope, but narrower.
  - Fresh reading still finds material defects at a steady rate. Most are low severity: each new edge was already reached by a path, and the step counts are table errors.
  - A targeted pass would likely find the rest at lower cost than a full reread: a type-name-to-declarer sweep for CV-13, plus a script-table check of step counts against the shipping beads.
