# Polish round 2, scope M2-c (ms:M2 × WP-35, WP-37, WP-38, WP-43, WP-44, WP-45, WP-46)

**Actor:** `polish-r2-M2-c` · **Date:** 2026-11-29

**Scope:** 96 issues from `_partition.json`, now 97 with the new BD-0221.1. Round 1 had left 59 of them untouched. All 59 are now at the round-1 standard.

**Checks:** after every batch, `br dep cycles` reported no cycles. Every `check_tracker.py --from-db` run reported 0 errors and 0 warnings, except for a stretch after M2-a added an edge at 15:52 UTC. During that stretch each run reported one error outside this scope (P8): BD-0365.1's blocking edge frr-hxt.8.1 → frr-hxt.5.3 had no origin metadata. That error had cleared by the last run, which checked 1063 issues with 0 errors and 0 warnings. A final read-only sweep over all 97 issues found no heading-order break, no `elab/`, `_slice_notes` or `children.json` pointer, no placeholder, and no Acceptance quote that differs from its acceptance field.

## Counts

| Item | Count |
|---|---|
| Descriptions revised | 76 |
| Children created | 1 (BD-0221.1, frr-l7h.3.1) |
| Blocking edges added | 2, both [contract]: BD-0182.3 → BD-0182.4 and BD-0295.1 → BD-0317 |
| Comments added | 0 |
| Acceptance fields corrected (OR1-22) | 0 (BD-0221.1's field was set when it was created) |

Not revised: BD-0182, BD-0182.4, BD-0184, BD-0219 and .1–.4, BD-0220 and .1–.3, BD-0274, BD-0275, BD-0366, and the WP-35, WP-38, WP-43, WP-44 and WP-46 epics. Round 1 had already brought each of them to standard, and the audit below found nothing to change.

I made no deletes, status changes, `dep remove` calls or syncs, and I added no CV-5 edges. I changed no plan-seed title or acceptance field.

**Scratch (OR2-02).** Before the ruling arrived, my scratch lived in `<scratchpad>/m2c/`: four read-only helpers and the patches p1–p5. Python's import of `m2c_apply.py` also left a `__pycache__` folder there. I may not delete anything, so that folder stays, and the operator may remove it. Everything I wrote after the ruling is in `<scratchpad>/r2-M2-c/`: patches p6–p11, the BD-0221.1 description, and two read-only checkers.

## 1. Untouched issues brought to the round-1 standard

Every row below includes these changes:
- named unit tests, each with its input, expectation and failure meaning, plus mutants where the design has them;
- the §45.2 e2e contract, with the CV-4 exits, CV-8 step kinds and the CV-11 summary bead;
- CV-7 receipt paths with a date prefix, and CV-1, CV-9 and CV-10 where they apply;
- the live acceptance field quoted under "Acceptance criteria";
- comment-only rulings folded in;
- no pointer to `elab/`, slice notes or `children.json`.

Each row states only the specific changes.

### WP-37 (continental scenario, border, kernel exterior)

| Key | ID | What | Why |
|---|---|---|---|
| BD-0191 | frr-h99.1 | Standard rewrite | Untouched |
| BD-0191.1 | frr-h99.1.1 | Hand-off names: BD-0182.4's `ValidityBox`, `ScreenResult` and `BoxViolation` (`RhoAbove` until F D-8's `OutsideAdmitted`). The regime is resolved against BD-0183's `<date>-ta2_support_refusal.json` (key `ta-2-admitted-box`). An `FxPathCard` is added, with USD–CAD and USD–MXN `DailyReference` series over a registered `ConversionLawId` (§14.3, BD-0012.3). 13 tests; mutants `single-threshold-800` and `omit-missing-layer` | BD-0192's `fx-path` step had no card to check, and the names were redeclared |
| BD-0191.2 | frr-h99.1.2 | `OdDemandRef` mapped to BD-0142's `DemandModel` and `BaselineDemand.gate` (GATE-ECON-3 through BD-0146). The derivation is DESIGN and its name HYPOTHESIS | Hand-off |
| BD-0191.3, BD-0191.4 | frr-h99.1.3, frr-h99.1.4 | Standard rewrite | Untouched |
| BD-0192 | frr-h99.2 | `e2e/m2_continental_v0.sh` now has 23 named steps in three segments (BD-0192.1: 1–8; BD-0192.2: 9–18; BD-0192.3: 19–23). Mutants are feature-gated builds run as artifact steps; round 1 had cab steps expecting exit 8. `frr net query` (HYPOTHESIS) has an artifact fallback. Plants: `stale_card_digest`, `numeric_default` and `no_t_kern_11`. Summary bead BD-0192, the shipper whose children own segments | CV-8, OR1-C02 |
| BD-0192.1–.3 | frr-h99.2.1–.3 | Step ownership as above; named tests | Untouched |
| BD-0193 | frr-h99.3 | Standard rewrite; summary bead BD-0193.2 | CV-11 |
| BD-0193.1 | frr-h99.3.1 | CV-9 keys `rate-us-per-event`, `annual-core-minutes`, `budget-admitted`, `fallback-basis` and `workload-digest-not-spike`. Arithmetic checked: 6.5e6 events × 1.1 µs = 43.50 min, and 5.9e6 × 1.114 µs ≈ 39.98 min | CV-9 |
| BD-0193.2 | frr-h99.3.2 | Eight CV-9 keys. `e2e/m2_kern_gates.sh` has 6 steps; `continental-summary` checks BD-0192's denominator of 23, and `continental-labels` uses `frr claim get` (HYPOTHESIS). Plants `spike_receipt` and `no_t_kern_11`; summary bead BD-0193.2. CV-10 does not apply | CV-9, CV-11 |
| BD-0281 | frr-h99.4 | Standard rewrite; summary bead BD-0281.2 | CV-11 |
| BD-0281.1 | frr-h99.4.1 | Ids resolved to the card and `frr-core` (BD-0191.1; BD-0095.1 for `BorderCrossingId`) | Hand-off |
| BD-0281.2 | frr-h99.4.2 | New `e2e/m2_t_kern_11.sh` (name HYPOTHESIS) with 5 artifact steps; plants `late_tolerance` and `one_way_ports`; receipt `BD-0281.2/<date>-t_kern_11.json` | No e2e before |
| BD-0282 | frr-h99.5 | Standard rewrite | Untouched |
| BD-0282.1 | frr-h99.5.1 | Manifest `BD-0282.1/<date>-workload-manifest.json` | CV-7 |
| BD-0282.2 | frr-h99.5.2 | `KernBenchReceipt` (name DESIGN) reuses BD-0118's §15.17 fields. New `e2e/m2_kern8_benchmark.sh` (HYPOTHESIS) with 5 steps; plant `spike_workload`; receipt `BD-0282.2/<date>-kern8_bench.json` | No e2e before |
| BD-0295 | frr-h99.6 | Standard rewrite | Untouched |
| BD-0295.1 | frr-h99.6.1 | The §38.3 types are declared verbatim in `frr-ingest::dialect` (home HYPOTHESIS), with `decode_border_script` (name HYPOTHESIS) committing `ExoEvent::Border` at phase 0. 11 tests; mutant `merge-into-custody`. Later: the `CustomsAuthority` hand-off and the edge to BD-0317 (§3) | Hand-off |
| BD-0295.2 | frr-h99.6.2 | 8 tests; mutant `filing-reported-as-release` | Untouched |
| BD-0318 | frr-h99.7 | Standard rewrite | Untouched |
| BD-0318.1 | frr-h99.7.1 | Uses BD-0317's `resolve_customs`, `evaluate(predicate, evidence) -> RuleVerdict` and `CustomsPredicate`, and BD-0095.1's `CustomsHold`. 11 tests | Hand-off |
| BD-0318.2 | frr-h99.7.2 | 6 tests | Untouched |
| WP-37 | frr-h99 | Crates line names `frr-ingest` for the decode (HYPOTHESIS). Dependencies list the producers that are reached. The gates' CV-9 keys are listed, as are the four scripts with their CV-11 beads. Risks updated | Epic standard |

### WP-38 (Dispatcher)

| Key | ID | What | Why |
|---|---|---|---|
| BD-0194 | frr-xqs.1 | Standard rewrite | Untouched |
| BD-0194.1 | frr-xqs.1.1 | Names from BD-0126.1, §28.7's `ProviderLaneId`, BD-0137's `LaneAdmission`/`ArtifactManifest.provider_lane` and BD-0335's `CaseRoleInstance`. 9 tests; mutants `mixed-batch` and `shared-self` | Hand-off |
| BD-0194.2 | frr-xqs.1.2 | Standard rewrite | Untouched |
| BD-0194.3 | frr-xqs.1.3 | Solver names from BD-0097. Ordering reuses BD-0126.2's `DH-dispatch-lookaheadmeet@1` (DESIGN; P2). `EffectDraft` comes from BD-0122's `frr-authz`, in the closure | Hand-off |
| BD-0194.4 | frr-xqs.1.4 | Token arithmetic test (3.85e6 against 2.92e7) | Untouched |
| BD-0195, BD-0195.1–.3 | frr-xqs.2, frr-xqs.2.1–.3 | Standard rewrite | Untouched |
| BD-0196.1 | frr-xqs.3.1 | RC-525 at exit 8 | CV-3 |
| BD-0196.2 | frr-xqs.3.2 | RC-320 at exit 7; later, step names follow the BD-0196 split | CV-3, OR1-C02 |
| BD-0196.3 | frr-xqs.3.3 | Standard rewrite; later, step names follow the split | OR1-C02 |
| BD-0197.1 | frr-xqs.4.1 | Owns steps 1–9 and step 18, which no child owned before. Receipt `BD-0197.1/<date>-study.json`. Later, a stale `BD-0197.1/<date>-fixtures.json` was removed, because the fixtures receipt is BD-0197.2's | Ownership, hand-off |
| BD-0197.2 | frr-xqs.4.2 | Owns steps 10–14; receipt `BD-0197.2/<date>-fixtures.json` | Ownership |
| BD-0197.3 | frr-xqs.4.3 | Owns steps 15–17; receipt `BD-0197.3/<date>-mini-profile.json`. The ratio test fixture is (1,9)/(2,10): 10/12 ≈ 0.833 against a mean of ratios of 0.7 | Ownership |
| BD-0296.1 | frr-xqs.6.1 | Seal hand-off to BD-0330's generated-family record `GATE-GEN-SEAL/<date>-generated.md`. New test `tcrew1_wrong_family_seal_rejected`. Later, `seal-check` checks BD-0321's three items (§2) | Hand-off |
| BD-0296.2 | frr-xqs.6.2 | Receipt `BD-0296.2/<date>-t_crew_1.json` | CV-7 |

### WP-43 (planning)

| Key | ID | What | Why |
|---|---|---|---|
| BD-0216, BD-0216.2 | frr-ugx.1, frr-ugx.1.2 | Summary bead and receipts moved to BD-0216.2. Later, BD-0216.2 names its T-PLAN-1 part 2 receipt `BD-0216.2/<date>-t_plan_1_part_2.json` (DESIGN) and quotes its acceptance field | CV-11, hand-off |
| BD-0216.1 | frr-ugx.1.1 | Receipts `<date>-internal_parity.json` and `<date>-unit.json`; 8 tests, including GB-PLAN-3's v ≈ 27.3 | Untouched |
| BD-0216.3 | frr-ugx.1.3 | Standard rewrite | Untouched |
| BD-0217.1 | frr-ugx.2.1 | Standard rewrite; later, step names follow the BD-0217 split | OR1-C02 |
| BD-0217.2 | frr-ugx.2.2 | Receipt `<date>-t_gym_2.json`; loss fixture 3/60 = 5.0% | Untouched |

### WP-35 (micro tiers, T0)

| Key | ID | What | Why |
|---|---|---|---|
| BD-0182.1 | frr-hn8.1.1 | 8 tests. Overflow is defined against the `Tick` range | Untouched |
| BD-0182.2 | frr-hn8.1.2 | 9 tests with GB-KERN-2's 26 h and 52/3 h, plus the `edge-count-divisor` mutant. Budget exhaustion is BD-0182.3's `UnresolvedReason::WorkBudgetExhausted` (CA-004) | Untouched |
| BD-0183 | frr-hn8.2 | `children.json` pointer removed. PO-KERN-17 is filed here (CA-005 folded in). Two typed receipts stay under `BD-0183/`, cited by BD-0184's keys `ta-3-periodic-receipt` and `ta-2-admitted-box` | Comments only |
| BD-0183.1 | frr-hn8.2.1 | 10 tests, keeping the round-1 names. TA-3 receipt `BD-0183/<date>-ta3_periodic_feasibility_replay.json` with `PeriodicVerdict` (CA-004) | Polish-r1 comment |
| BD-0183.2 | frr-hn8.2.2 | 8 tests; the new one is `ta2_freeze_before_scoring`. Seven named steps; step 6 is a cab step only if a `frr` verb answers the query, and otherwise an artifact step with the predicate `refusal_code == RC-241` plus the `BoxViolation`. Plants `unfrozen_battery` and `admit_above_850`. Summary bead BD-0183.2. The receipt is BD-0182.4's `AgreementReceiptRef` | Polish-r1 comment, CV-11 |
| BD-0266 | frr-hn8.4 | CV-9 keys, one per criterion plus `m2-verdict`: 11 records in all. The old per-gate names were cited nowhere. Kills follow CV-10 and OR2-04: this bead records the KILL-MICRO-LIVE and KILL-DET-1 status, and BD-0224 judges them. 9 tests, keeping `fallback_named_when_not_pass` | CV-9, CV-10 |
| BD-0279 | frr-hn8.5 | `children.json` pointer removed; summary bead BD-0279.2 | CV-11 |
| BD-0279.1 | frr-hn8.5.1 | 8 tests; receipts `BD-0279/<date>-ta1_<class>.json` | Polish-r1 comment |
| BD-0279.2 | frr-hn8.5.2 | Step 2 split into `worlds` and `trajectories`, with the library fallback as an artifact step whose predicate is 1,000 trajectories per class. Now 8 steps; plants `unbiased_potency` and `accept_sub_quantum`; receipts `<date>-ta1d_<class>.json`; summary bead BD-0279.2 | Polish-r1 comment, OR1-C02 |
| BD-0280 | frr-hn8.6 | E2E names BD-0280.2 as shipper and summary bead | CV-11 |
| BD-0280.1 | frr-hn8.6.1 | 7 tests. Planted-handler ratio 2 ± 20% (DESIGN); receipt `BD-0280/<date>-t_kern_1b.json` | Polish-r1 comment |
| BD-0280.2 | frr-hn8.6.2 | Summary bead BD-0280.2; e2e summary path `BD-0280.2/<date>-tier_t_kern_1b_t_kern_2.json` | CV-11 |
| BD-0364 | frr-hn8.7 | `children.json` pointer removed; summary bead BD-0364.2 | CV-11 |
| BD-0364.1 | frr-hn8.7.1 | Names from BD-0278.2 (`PneumaticSupport`) and BD-0359 (`BrakeEquipmentCondition`, `HandBrakeState`, `LeakageEvidence`). `T2bRowRef` and `DecisionCase` have no producer, so they are declared here (names HYPOTHESIS). 8 tests | Hand-off |
| BD-0364.2 | frr-hn8.7.2 | Car groups are built from BD-0359's values (the polish-r1 comment, folded in). 9 tests; 5 named steps; plant `length_signal_bound`; receipt `BD-0364/<date>-po_micro_6.json`; summary bead BD-0364.2 | Polish-r1 comment, CV-11 |

## 2. Rulings

| Ruling | Action |
|---|---|
| OR1-C11 | **Created BD-0221.1 (frr-l7h.3.1)**, child of BD-0221: GATE-INF-SYN's fail consequence. When a consumer's GATE-INF-SYN use is not `Pass`, a `Stack::Baseline` export keeps only `IdClass::I` functionals and withholds the rest visibly. Labels: `kind:task, seed:polish, childof:BD-0221, wp:WP-44, ms:M2`; P1. It has 10 tests, the mutants `notrun-as-pass` and `class-ii-kept`, and `e2e/m2_inf_syn_class_i_guard.sh` (8 steps). It uses BD-0161.1's and BD-0320's names, all reached through BD-0221's blockers, so it needed no edge. BD-0221 and BD-0224 now name it. Owners for the other parts: M2-a's BD-0189.9 already owns the real-data p_det and Form 54 fits, and GATE-INF-RULES is M1 work (P4) |
| OR1-C12 | Folded ruling IDs into Plan references: CX-x3-37 in BD-0196, CX-x3-38 in BD-0197, CX-x2-09 in BD-0216, CX-x2-08 in BD-0216.2, CX-x3-40 in BD-0217, and CX-x1-47 and CX-x2-61 in BD-0224. Their substance was already in the text. The polish-r1 comments and CA-004/005 were folded in the WP-35 batch. No in-scope comment is left unfolded |
| OR1-C01 (CV-11 class) | Summary beads corrected: BD-0183.2, BD-0193.2, BD-0216.2, BD-0279.2, BD-0280.2, BD-0281.2, BD-0282.2 and BD-0364.2 |
| OR1-C02 | Multi-verb or mixed steps split, keeping the round-1 numbers as sub-steps so that children's ranges still hold: BD-0196 (5 → 5a/5b, 6 → 6a–6c; denominator 11 named steps), BD-0197 (6 → 6a/6b, 11 → 11a–11c; plants retargeted to `ledger-verdict` and `washout-commit`), BD-0217 (2 → 2a–2c; denominator 10) and BD-0279.2 (2 → 2, 3). BD-0196.2, BD-0196.3 and BD-0217.1 follow |
| OR1-22 | No child or BDX acceptance field needed correcting. Erratum for the pinned BD-0280 seed field: "no bead yet produces the 3DEP grade profiles; I2 hand-off" is superseded by CX-x1-23 (BDX-0022) |
| OR1-25 | Investigated in the M2 layer. The plan requires no span-placing or bridge-details generator at M2: the 25 m span is §18.3's authored fixture, and §19.5's `frr-fatigue` bridge-details row is DESIGN with no M2 gate or test. BDX-0003's leaf is consumed only by tests and oracles (BD-0181's GATE-MAT-3 control and BD-0239.2 at M3). This is recorded in BD-0366.2's and BD-0366.3's "Out of scope"; no child was created. A later Cab-level step would use BD-0082.1's Shortline-1 `StructureRating` with `ScenarioEnvelope` (M2-b's P5) |
| OR2-02 | Scratch moved to `r2-M2-c/` (see the header) |
| OR2-03 | BD-0224's new KILL-REG-1 row quotes the owner row and the "current-use window" reading. BD-0203.5 executes the consequence |
| OR2-04 | BD-0224 now judges KILL-REG-1, a standing kill with no filer: inputs come from BD-0208.2's `m2-inputs`, and the fired event goes to `…-kill-reg-1-fired.md` with a `jurisdictions` list. It now cites six kills that their evidence beads judge, instead of judging them a second time: KILL-YC-1 (BD-0189.4), KILL-YC-3 and -4 (BD-0189.3), KILL-INF-2 (BD-0189.6), KILL-PLAN-STATIC (BD-0218: `static-pruning-shortline1`, `static-pruning-three-yard`) and KILL-AGENT-PLANEX (BD-0198: `planex-disposition`). New fixtures 22–24 cover this |

**Proposals from other scopes, applied here (M2-b log):** P2 (BD-0296's `seal-check` and Dependencies line now name BD-0330's `generated` record, `uses/BD-0321/GATE-GEN-SEAL.md` and BD-0321.3's commitment, and BD-0296.1 matches), P4 (BD-0221.1), P5 (BD-0366.2) and P7 (BD-0224: KILL-REG-1, and KILL-CAB-ADAPTER read from BD-0215.3's `m2-inputs`).

## 3. Hand-off audit

**Consumer text fixed (exact producer names and paths):**
- BD-0218 cites `BD-0216.2/<date>-t_plan_1_part_2.json`, `BD-0217.2/<date>-t_gym_2.json` and `BD-0216.1/<date>-internal_parity.json`.
- BD-0198 cites `BD-0197.1/<date>-study.json`, `BD-0197.2/<date>-fixtures.json` and `BD-0197.3/<date>-mini-profile.json`.
- BD-0297 cites `BD-0296.2/<date>-t_crew_1.json`.
- BD-0224's kill rows name their inputs: BD-0215.3's and BD-0208.2's `m2-inputs`, and BD-0266's `m2-verdict` records for KILL-MICRO-LIVE and KILL-DET-1.
- BD-0183.2's TA-2 receipt is BD-0182.4's `AgreementReceiptRef`.

**Edges added:**
- BD-0182.3 → BD-0182.4 [contract]. BD-0182.3's RC-241 refusal reports BD-0182.4's `BoxViolation::NotPeriodic`, but no edge led to the sibling that declares it.
- BD-0295.1 → BD-0317 [contract]. `BorderInput.issuer` and the §38.3 records name BD-0317's `CustomsAuthority`, which was outside the closure.

Both are M2 → M2 or M2 → M1, and neither formed a cycle.

**Sweeps (read-only):**
- *Type names.* For every in-scope bead, I listed each backticked type that is declared only outside its closure. The edges above, P9–P11, and the following resolved every hit:
  - `EffectDraft` (BD-0122) and `InterchangeId` (`frr-core`, M0) are reached;
  - `PeriodicVerdict` in BD-0182.2 is a consumer-side mention;
  - epic and parent mentions are covered by their children's edges.
- *Receipt paths.* Every receipt path an in-scope bead cites from another bead is named by that producer.

**Milestones.** Every producer in the new text is at M2 or earlier, so no M2 bead waits on M3 or later.

## 4. Other items

- **Granularity.** No merges are proposed. The only split is the new BD-0221.1: enforcing the guard is code, and BD-0221 only files records.
- **Labels.** BD-0221.1 copies its siblings' label pattern.
- **Epistemic labels.** All are kept. The new HYPOTHESIS labels are BD-0221.1's module, flag, script name and three readings; BD-0364.1's `T2bRowRef` and `DecisionCase`; and the receipt name `t_plan_1_part_2.json`, which is DESIGN.

## 5. Proposals (outside this scope)

- **P1, BD-0250.3 (MP).** Import BD-0295.1's §38.3 types from `frr-ingest::dialect` (`DialectAdmission`, `ImportReceipt`, `FieldInterpretation`, `DecodeLimits`, `RowRefusal` and `ImportFault`) instead of redeclaring them.
- **P2, the kernel `LookaheadMeet` baseline** (plan lines 5859 and 17823). It has no producer bead. BD-0194.3 re-implements BD-0126.2's `DH-dispatch-lookaheadmeet@1` rule in `frr-agent-ref` (DESIGN). The M1 kernel or dispatch-heuristics scope should name an owner.
- **P3, `DelayVolumeFitRef`.** It has no producer in BD-0142 (M1).
- **P4, GATE-INF-RULES fail consequence** ("No Fieldbook input to Train Sheet record runs"). A child is needed in WP-22's record-run admission path. BD-0163's gate is M1 (M1-c), and this agrees with M2-b's P4.
- **P5, M4 consumers BD-0245, BD-0307 and BD-0243.** They should read baseline attributes through BD-0221.1's guard with their own GATE-INF-SYN use decisions.
- **P6, BD-0014 registries (beside OR1-21).**
  - The `frr infer query --gate-use` flag.
  - BD-0221.1's class II restriction refusal, which has no number (CV-6).
  - The HYPOTHESIS verbs `frr net query` and `frr claim get`, used with artifact fallbacks by BD-0192 and BD-0193.2.
- **P7, BD-0189.3, BD-0189.4 and BD-0189.6 (M2-a).** Declare kebab CV-9 keys for the KILL-YC-1, -3 and -4 and KILL-INF-2 records. BD-0224 cites them by path and digest until then. BD-0189.6's check keys (`open_count_coverage` and others) are snake case, against CV-9.
- **P8, BD-0365.1 (M2-a).** The edge frr-hxt.8.1 → frr-hxt.5.3 (BD-0278.3), created at 15:52 UTC, briefly had no origin metadata, and check_tracker reported it as an error. That error had cleared by my last run. No action is needed unless it returns.
- **P9, `FxPathCard` and `FxPathSeries`** (§14.3, plan lines 4812–4813). No bead declares them before M3. BD-0228.3 (M3) declares `FxPathSeries`, while BD-0191.1 (M2) builds a three-currency card. The world-card schema owner (WP-15, for example BD-0082) should declare both verbatim at M1, and BD-0228.3 should import them.
- **P10, `BrakeReadiness`.** Two M1 beads declare it: BD-0100.2 and BD-0111.3. Once one home is settled, BD-0364.1's test 8 needs a [contract] edge to it.
- **P11, the home of `CustomsAuthority`.** BD-0095.1's `frr-core` `BorderInput.issuer` uses BD-0317's `frr-regime` type, and BD-0095.1 has no edge to BD-0317 (M1).
- **P12, crate direction.** The new edge BD-0182.3 → BD-0182.4 makes `frr-maxplus` read `frr-macro`'s `BoxViolation`. If the operator wants the crates layered the other way, move the non-periodic refusal into `MaxPlusRefusal` (DESIGN question).
- **P13, CV-5 batch.** These new scripts need the BD-0049/BD-0048 edges: BD-0221.1's `e2e/m2_inf_syn_class_i_guard.sh`, BD-0281.2's `e2e/m2_t_kern_11.sh` and BD-0282.2's `e2e/m2_kern8_benchmark.sh`. All three already reach the runner transitively.
- **P14, plan errata.** The BD-0280 seed parenthetical (OR1-22, above).
- **P15, BD-0230 (M3).** Check it for the BD-0084 seal wording that P2 fixed in BD-0296 (M2-b's note).

## Round size

**L.** This round revised 76 descriptions, created one child with a full description, added two edges and split four e2e scripts. The work included a full rewrite of BD-0224's kill section under OR2-04, and closure and path sweeps over all 97 issues.
