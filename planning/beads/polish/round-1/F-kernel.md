# Polish round 1 — F-kernel (WP-12, WP-22, WP-35, WP-16)

Scope: the 75 tracker issues labelled `wp:WP-12`, `wp:WP-22`, `wp:WP-35` or `wp:WP-16`. Every mutation ran with `--lock-timeout 30000 --no-auto-flush --actor polish-r1-F-kernel`. No issue was deleted, closed or merged, and no status was changed. No `br sync`, no `br dep remove` and no web access. `_bv_hints.md` concerned BD-0233 and BD-0284 only, both outside this scope, so none of it was acted on.

The run was interrupted by a rate limit. Before continuing, each issue was re-checked with a read-only `br show <id> --json`, and nothing was redone. Operator notes CV-8, CV-9 and the upper-case gate-folder ruling arrived during the run. They were applied to every revision made after they arrived. Gate beads BD-0059 and BD-0120, and BD-0118's script, were revised earlier in this round and were brought into line again. Revisions made before CV-8 were also checked: none of them wraps `cargo` or `xtask` in a Cab step.

## Totals
- Descriptions revised: **28 issues** (BD-0059, BD-0112, BD-0118 and BD-0120 were each re-applied once).
- Children created: **0**.
- Edges added: **16**. `br dep cycles` reported no cycles after every batch.
- Comments: **18** `[polish r1]` notes.

## Description revisions

All revisions keep the 13-element bead layout (WP epics keep their own headings). They leave seed `title` and `acceptance_criteria` fields unchanged, keep every epistemic label, and invent no RC number. Codes 540 and 541 are cited as conversion-proposed (BDX-0010; final on BD-0014's registry review). The text that each acceptance criterion quotes was made verbatim with its field wherever the two had drifted apart.

### WP-22 — Train Sheet v1
| Key | Tracker | What changed | Why |
|---|---|---|---|
| WP-22 epic | frr-u6r | BDX-0023 added to Purpose, Scope, Crates (`::exposure`) and the build order (step 5, after BD-0110 and BD-0112). The Dependencies list now names every producer edge per WP: BDX-0010, BDX-0011, BD-0065.1, BD-0327, BD-0305, BD-0095.1, BD-0100.1, BD-0092.3, BD-0102.1, BD-0103, BD-0359, BD-0161.1 and BD-0085.3. The `_slice_notes.md` pointer was replaced by inline plan-gap homes (BD-0105, BD-0108.2, BD-0113, BDX-0023). Risks added: `H_q`, 540/541/RC-404 status, Cab-verb fallback. Gate list now cites CV-1 and CV-7. | The epic did not list the exposure stream or most consumed producers, and it pointed at a file outside the bead. |
| BD-0111.1 | frr-u6r.7.1 | Exposure binning attach (CX-x2-32). Refusal table: RC-525 for mutated bytes or a substituted card; 541 for an unknown schema; 540 for an unbound table set or a binning card mismatch; 541 for an unregistered covariate; all exit 8 (CX-x3-14). Check order labelled DESIGN. 14 tests, each with input, expectation and failure meaning. CV-7 receipt. | The refusals had no codes; the ruling sets them. |
| BD-0111.6 | frr-u6r.7.6 | e2e grows from 7 to 9 steps. Step 2: planted bundles refused with exit 8, RC-525 and 540. Steps 5–6: exposure digest X₁ = X₂ across restore. Step 9: exposure conservation and coverage, with a `no-hazard-card` flag. Denominator 9; new unit tests. | Exposure and the load refusals were not exercised end to end. |
| BD-0111.3 | frr-u6r.7.3 | A car past its test distance is refused with RC-404 reuse (CX-x3-15, HYPOTHESIS, exit 7). Tests carry distances and failure meanings; `unknown_rule_branch_is_support_gap` added. | The refusal had no code; the tests had no failure meanings. |
| BDX-0023 | frr-u6r.19 | Codes 540 and 541 (CX-x3-88). Scope item 6 registers the `exposure` snapshot section. Test 11 renamed with a `_540` suffix; new tests 16 `unregistered_covariate_refused_541`, 17 `snapshot_section_roundtrip` and 18 `belief_fork_has_no_stream`. Closure-order fix: the bead publishes F1–F8 plus MANIFEST.b3 for BD-0135.6, and consumption is shown on BD-0135.6's side (acceptance field unchanged). BDX-0010 added to Dependencies. | The bead could not close before its consumer, and its codes were unassigned. |
| BD-0112 | frr-u6r.8 | Snapshot section registry, DESIGN polish r1: `SnapHeader.sections`, `SectionId`, the `SnapshotSection` trait, `SnapshotRefusal::{MissingSection, UnknownSection}`. Sections: `exposure` (BDX-0023), `yard` (BD-0111.2), `degrade` (BD-0111.5). Core records now include crew-call reservations, the activity journal and DutyHistory. Truth and belief fork rules for sections. The continental measurement moved to BD-0118. New tests; CV-7. A second apply corrected the `degrade` owner from BD-0111.4 to BD-0111.5. | State owned outside the kernel core had no snapshot path, so restore could silently drop it. |
| BD-0110 | frr-u6r.6 | The BDX-0023 hand-off stated in Out of scope (CX-x2-30). Read API added: `train_mm`, `crew_on_duty_ms`. Producer dependencies listed. New tests: `kg_mm_beyond_u64` (10²² kg·mm), `accumulator_overflow_faults`, `car_single_location`, `crew_duty_from_journal`, `exposure_read_api_matches_events`. CV-7. | The exposure stream had no read surface, and the producers were not edged. |
| BD-0108.1 | frr-u6r.4.1 | Producer dependencies. New tests: `capacity_k_yard_limit`, `opposing_direction_rc702`, `route_conflict_rc705`, `work_window_unit_not_grantable`, `ptc_limit_refused`, `joint_use_accumulating_check`. CV-7. | Grant checks lacked named refusal tests and producer edges. |
| BD-0108.2 | frr-u6r.4.2 | Separate `SeparationMonitor` and `SecurementMonitor` types, plus `securement_work`. Two-code-path rule: RC-411/412 on the actor view, RC-732/733 on truth. A securement proof is complete only when verified and PipeVented. Dependencies fixed: BD-0359, BD-0085.3, BD-0305. Seven new tests, among them `range_of_vision_half_rule` (150 m vs 280 m refused; vs 320 m admitted). | The r7 witnesses had no monitor types or producer edges. |
| BD-0108.3 | frr-u6r.4.3 | Quiescence and RC-730 design text. New tests: `quiescence_detection_without_observe`, `runtime_deadlock_rc730_marks_invalid`, `avoidance_monitor_catches_circular_grant`. CV-7. | The deadlock and quiescence behaviour was untested. |
| BD-0106 | frr-u6r.2 | "Cancel and budget" paragraph. Eight new tests: cancel polled every 4,096 events; RC-603; RC-604 for duplicate and ill-typed interventions; stop inheritance on forks; the kernel never raises RC-608. CV-7. | The fork and intervention refusals were untested. |
| BD-0117 | frr-u6r.13 | CX-x2-07 shared-type owners table. New tests: `planted_second_trackend_fails`, `shared_owner_table_resolves`. 13 tests with failure meanings; BDX-0011 named. CV-7. | The ruling's single-owner rule had no witness. |
| BD-0120 | frr-u6r.16 | Verdict rule (a contended receipt is invalid evidence, MF-4) and recording of KILL-KERN-D0 as an event. `xtask gate-record` writer. Five verdict tests. Second apply: CV-9 check keys `m1-floor`, `m1-d0`, `m1-safety-progress`, `m1-replay` and `m1-kill-kern-d0`. | The gate's decision rule could not be tested, and CV-9 now requires the keys. |
| BD-0118 | frr-u6r.14 | Continental snapshot, fork and memory measured against A-KERN-4. The receipt path is now date-prefixed (CV-7). Tests carry input, expectation and failure meaning; added `us_per_committed_event_definition` and `continental_snapshot_measured`. e2e is 7 steps; second apply: CV-8 (`cargo bench` reports go through `e2e_artifact_step` with digest and predicate, and only `frr` verbs use `e2e_cab_step`). | A-KERN-4 had no M1 measurement; the CV-7 and CV-8 conventions. |

### WP-12 — Train Sheet throughput spike
| Key | Tracker | What changed | Why |
|---|---|---|---|
| WP-12 epic | frr-0ln | Variant (c) corrected to "a 1 s structure-of-arrays time-stepped loop" (plan line 7243); it had read "the frontier-keyed queue". Variant (a) is the frontier-keyed pure kernel. Added: A-KERN-3 tested by (c), the potency handler, `frr-bench` home for (b)/(b′)/(c), the runner and validator, the 1.1 µs target as margin only, and CV-7. | A factual error about what T-KERN-1 measures. |
| BD-0059 | frr-0ln.3 | Inclusive bounds; validity rules (missing potency, a purity failure and a contended sole basis all give `fail` with a reason); shared `xtask gate-record` checker. Eight unit tests with input, expectation and failure meaning, among them `inclusive_boundaries_pass` (1.0/2.0 µs), `missing_potency_invalid`, `purity_failure_invalid`, `host_contended_sole_basis_not_pass` and `margin_to_target_reported`. Second apply: CV-9 key `m0-spike`. | The validity rules were stated but untested; CV-9. |

### WP-16 — Timetable
| Key | Tracker | What changed | Why |
|---|---|---|---|
| WP-16 epic | frr-hxt | `::table` scope carries the RC-525 and 540 load refusals. Dependencies add BDX-0010, BD-0327 and BD-0359. Unblocks line names BD-0108.2. CV-7. `::ltd` M1 content marked HYPOTHESIS. | Consumed producers were missing. |
| BD-0085 | frr-hxt.1 | "Binding to cards": a substituted card is RC-525 (CX-x3-10) and a manifest-versus-world mismatch is 540 (CX-x3-11); "code to be registered" removed. Parent integration test `shortline1_artifact_filed`. Checklist item for both refusals; CV-7 manifest receipt. | The rulings assign the codes. |
| BD-0085.2 | frr-hxt.1.2 | Plan gap stated inline (HYPOTHESIS `::ltd` M1 scope); `_slice_notes` pointer removed. BD-0327 types named. Integer `i128` mass-weighted grade. Seven tests with input, expectation and failure meaning. CV-7. | The pointer was outside the bead; tests lacked failure meanings. |
| BD-0085.3 | frr-hxt.1.3 | `TableLoadRefusal { CardDigestMismatch (RC-525), ManifestNotWorldCards (540) }` and `load_table`. Check order DESIGN: RC-525 before 540. Tests `substituted_card_refused_rc525`, `manifest_world_mismatch_540`, `tampered_card_reported_as_525_not_540` and `tonnage_inside_digest`, plus input, expectation and failure meaning on all. e2e grows to 7 steps, with refusal steps for RC-525 and 540. CV-7 receipt `docs/delivery/receipts/BD-0085/<YYYY-MM-DD>-sl1_t2a_manifest.json`. | The rulings; the receipt convention. |
| BD-0278.2 | frr-hxt.5.2 | BD-0359 named as the source of `LeakageEvidence` and `BrakeEquipmentCondition` (new edge). ECP link-loss fallback labelled DESIGN. Eight tests with figures: 2,700 m at 270 m/s gives 10.0 s; at 250 and 280 m/s, 10.8 s and 9.643 s. Quoted acceptance made verbatim. CV-7. | A missing producer edge; tests without expectations. |

### WP-35 — T0 screens and tier agreement
| Key | Tracker | What changed | Why |
|---|---|---|---|
| WP-35 epic | frr-hn8 | `PeriodicVerdict` (CA-004) in Scope. BDX-0022 (WP-08) dependency (CX-x1-23/24). GATE-KERN-6 check keys (CV-9). Risks rewritten: F D-3 and F D-8 errata, `Unavailable` corridors, sealed EIS counts. CA-005 noted on BD-0183. | The epic still said no producer existed for the corridor profiles. |
| BD-0182 | frr-hn8.1 | CA-004 split stated; `PeriodicVerdict` adopted as DESIGN (names HYPOTHESIS) with the `MaxPlusRefusal` mapping; `_slice_notes` and `children.json` pointers removed. Parent test `gb_kern_2_certificate_samples`: adjusted weight 4 h and slack exactly 24,000,000 ms. CV-7. | The CA-004 ruling; a pointer outside the bead. |
| BD-0182.3 | frr-hn8.1.3 | `PeriodicVerdict` as DESIGN per CA-004; offsets checked on source arcs; budget and arithmetic order labelled DESIGN. 14 tests with ms figures, among them `overflow_is_unresolved_not_infeasible`, `acyclic_is_no_recurring_constraint` and `robustness_receipt_has_trace`. Quoted acceptance made verbatim. CV-7. | The ruling; tests without expectations. |
| BD-0182.4 | frr-hn8.1.4 | F D-8 stated inline (`RhoAbove` used until an `OutsideAdmitted` erratum); `_slice_notes` removed. 14 tests with worked values: Erlang C 1/3; P–K 0.5; practical capacity 30 trains/day at 60 min; OD optimum 6/4 at cost 54. Quoted acceptance made verbatim. CV-7. | Tests without expectations; the pointer. |
| BD-0184 | frr-hn8.3 | CV-9 keys `ta-2-admitted-box`, `ta-3-periodic-receipt`, `non-periodic-rc241`, `infeasible-vs-budget` and `m2-verdict`, filed one record per key under `docs/delivery/gates/GATE-KERN-6/`. Re-scope event file. Seven tests with input, expectation and failure meaning. CA-004 replaces the `_slice_notes` pointer. | CV-9; untested decision rule. |
| BD-0280 | frr-hn8.6 | BDX-0022 named as the producer (CX-x1-23); the acceptance-field parenthetical is noted as superseded, with the field unchanged. Sealed EIS counts (CX-x1-24). CV-7 date-prefixed receipts. `children.json` pointer removed. | The ruling. |
| BD-0280.2 | frr-hn8.6.2 | Step 4 resolves `tk2-1`…`tk2-3` from `docs/delivery/receipts/BDX-0022/<date>-t-kern-2-corridors.json` (`TKern2CorridorSet`, `Admitted`/`Unavailable` with causes). The receipt carries EIS anchor identity only, never counts; the meet-flip half of GB-MICRO-1 stays `open` until scoring or a committed protected read. The "large delta" threshold labelled DESIGN. Nine tests, among them `no_substitute_profile`, `profile_digest_must_resolve` and `eis_counts_never_read`. e2e is seven `e2e_artifact_step`s (CV-8). `_slice_notes` removed. | CX-x1-24; CV-8. |

## Edges added (all `br dep add`, metadata `{"plan":"polish round 1",…}`)
| Dependent | Dependency | Purpose | Why |
|---|---|---|---|
| BD-0110 frr-u6r.6 | BD-0109 frr-u6r.5 | build | Duty quantities read from BD-0109's activity journal |
| BD-0110 frr-u6r.6 | BD-0095.1 frr-1f0.1.1 | contract | `frr-core::service` car-phase and placement values |
| BD-0110 frr-u6r.6 | BDX-0011 frr-877.13 | contract | Run-identity values (CX-x2-07) |
| BD-0110 frr-u6r.6 | BD-0100.1 frr-bww.1.1 | contract | `frr_yard::Stage` |
| BD-0110 frr-u6r.6 | BD-0103 frr-dqw.2 | contract | `frr-mow` work records |
| BD-0110 frr-u6r.6 | BD-0102.1 frr-dqw.1.1 | contract | `AssetId`/`InstallationId` |
| BD-0108.2 frr-u6r.4.2 | BD-0359 frr-dqw.5 | contract | `HandBrakeState`, brake equipment |
| BD-0108.2 frr-u6r.4.2 | BD-0085.3 frr-hxt.1.3 | contract | `TableKey`/`BoundUse::Stopping` rows |
| BD-0108.2 frr-u6r.4.2 | BD-0305 frr-ur0.13 | contract | `ProfileDigest` for `GradeEnvelope` |
| BD-0108.1 frr-u6r.4.1 | BD-0161.1 frr-xgr.1.1 | contract | Factored `ControlState` |
| BD-0108.1 frr-u6r.4.1 | BD-0092.3 frr-ily.1.3 | contract | `DutyDeadlines` |
| BD-0108.1 frr-u6r.4.1 | BD-0327 frr-ur0.15 | contract | `SpanRef`, version ranges, rights |
| BD-0108.1 frr-u6r.4.1 | BD-0103 frr-dqw.2 | contract | Work windows |
| BD-0278.2 frr-hxt.5.2 | BD-0359 frr-dqw.5 | contract | `LeakageEvidence`, `BrakeEquipmentCondition` in `CarGroupPneumatic` (M2 → M1) |
| BD-0115 frr-u6r.11 | BD-0111 frr-u6r.7 | build | Its e2e runs `frr world new` and the T-KERN-14 day on the integrated mini |
| BD-0116 frr-u6r.12 | BD-0111 frr-u6r.7 | build | The T-KERN-4/15 replay matrix runs on the integrated mini |

Every edge points to the same or an earlier milestone. No edge was added to BD-0048 or BD-0049: CV-5 is an operator batch, and the runner BD-0049 already blocks on BD-0048.

## Comments (`[polish r1]`)
- BD-0107 frr-u6r.3: the E_MAX boundary. Event 1,048,576 commits and event 1,048,577 raises RC-523; R_MAX round 65 raises.
- CV-7 date-prefixed receipt paths (plus CV-8 notes where a script exists):
  - BD-0183.1 frr-hn8.2.1; BD-0183.2 frr-hn8.2.2 (step 6 library fallback as `e2e_artifact_step`);
  - BD-0265.1 frr-hxt.4.1; BD-0265.2 frr-hxt.4.2;
  - BD-0279.1 frr-hn8.5.1; BD-0279.2 frr-hn8.5.2 (step 2 library fallback);
  - BD-0364.2 frr-hn8.7.2 (also: build car groups from BD-0359 values);
  - BD-0365.2 frr-hxt.8.2;
  - BD-0057 frr-0ln.1; BD-0058 frr-0ln.2 (xtask report predicate `violations == 0`);
  - BD-0113 frr-u6r.9; BD-0114 frr-u6r.10 (also: the seven-monitor split);
  - BD-0280.1 frr-hn8.6.1.
- CV-9 check keys declared by comment, pending a description move: BD-0119 frr-u6r.15 (`m1-causality`); BD-0121 frr-u6r.17 (`m1-hos`, `m1-hos-predicate`).
- Snapshot sections to implement under BD-0112's registry: BD-0111.2 frr-u6r.7.2 (`yard`); BD-0111.5 frr-u6r.7.5 (`degrade`).

## Children created
None. No bead in scope needed a split this round: the existing splits (BD-0085, BD-0108, BD-0111, BD-0182, BD-0183, BD-0264, BD-0265, BD-0278, BD-0279, BD-0280, BD-0364, BD-0365) cover the deliverables.

## Proposals for the operator
1. **Cross-scope (BD-0135.6):** move BDX-0023's acceptance sentence "BD-0135.6's reducer consumes a kernel-produced stream" to BD-0135.6. BDX-0023 publishes F1–F8 and MANIFEST.b3; consumption should be proved on the consumer's side. BDX-0023's seed field was left unchanged.
2. **Plan erratum §15.5 (F D-3):** add `PeriodicVerdict` (Feasible, Infeasible, NoRecurringConstraint, Unresolved{WorkBudgetExhausted | ArithmeticBound}) beside `MaxPlusRefusal`. CA-004 adopted the type as DESIGN; its names stay HYPOTHESIS until the erratum.
3. **Plan erratum §15.5 (F D-8):** add a `BoxViolation` variant for a query outside every admitted interval at ρ ≤ 0.85 (HYPOTHESIS `OutsideAdmitted`). `RhoAbove` is used meanwhile.
4. **Plan erratum §15.18:** define `HazardSourceRef`, which BDX-0023 uses with a HYPOTHESIS shape.
5. **Plan note §15.11:** record BD-0112's snapshot section registry (DESIGN, polish r1).
6. **Seed field, BD-0280:** the acceptance-field parenthetical "no bead yet produces the 3DEP grade profiles; I2 hand-off" is superseded by CX-x1-23 (BDX-0022). Amend it if the operator edits seed fields.
7. **CV-9 follow-up (round 2):** move the check-key declarations for BD-0119 and BD-0121 from comments into "## Proof obligations, gates and kills", and decide whether BD-0119's single `m1-causality` record should be split per criterion.
8. **Pointer cleanup (round 2):** nine parents still cite a `<key>.children.json` conversion file. They are BD-0108 frr-u6r.4, BD-0111 frr-u6r.7, BD-0183 frr-hn8.2, BD-0279 frr-hn8.5, BD-0364 frr-hn8.7, BD-0264 frr-hxt.3, BD-0265 frr-hxt.4, BD-0278 frr-hxt.5 and BD-0365 frr-hxt.8. The children are listed inline, so the pointer can go.
9. **Open plan defaults:** `H_q` (BD-0108.3, F D-10, one simulated hour HYPOTHESIS) and PO-MICRO-6 thresholds (BD-0364, F D-11) need plan values.
10. **Provenance check, BD-0278.2:** the ORD-24/18 FACT block records that it was read from a third-party copy after railroads.dot.gov returned HTTP 403. The label was kept unchanged. A reviewer should confirm the quoted figures against a copy obtained without working around the 403.
11. **CV-5 batch:** the in-scope beads that ship scripts need the BD-0049 edge in the operator batch. They are BD-0057, BD-0085.3, BD-0111.6, BD-0112, BD-0113, BD-0114, BD-0118, BD-0183.2, BD-0279.2, BD-0280.2, BD-0349, BD-0364.2 and BD-0365.2, plus BD-0265.2's `micro_energy_fixed_point.sh`.
12. **No merges or edge removals proposed.**

## Round size
**Large.** 28 of 75 descriptions were revised, and several fixes were factual: the T-KERN-1 variant (c) error, missing producer edges on BD-0108.x, BD-0110 and BD-0278.2, unassigned refusal codes now set by the rulings, the snapshot path for state outside the kernel core, and the GATE-KERN-6 decision rule. The next round should be small: the round-2 items above, plus the I/E/F test pass on the children not revised here (BD-0182.1, BD-0182.2, BD-0183.x, BD-0279.x, BD-0364.x and BD-0265.x).
