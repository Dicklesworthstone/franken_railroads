# Polish round 1 — H-assets (WP-13, WP-21, WP-45, WP-49, WP-53)

Actor `polish-r1-H-assets`. Every mutation used `--lock-timeout 30000 --no-auto-flush`. Scope: 56 issues (5 WP epics, 23 plan beads, 27 children, BDX-0003). All 56 descriptions were revised. `br dep cycles` ran after each edge batch and found no cycles. No issue was closed, deleted or re-statused, and no seed title or seed acceptance field was changed; criteria added to seed beads went into the description checklist. Only `br` was used against the tracker.

**Totals:** 56 descriptions revised, 12 child acceptance fields updated, 12 edges added, 5 comments, 0 children created.

## Cross-cutting fixes applied across the slice

- **CV-1 gate-record paths.** The slice was elaborated before CV-1 and used `docs/delivery/<GATE-ID>.md`. Every gate filing now names `docs/delivery/gates/<GATE-ID>/<YYYY-MM-DD>-<check-key>.md`, with the gate ID in upper case as written. Every `NotRun`/`NotApplicable` disposition, fired kill or missed date also names its `docs/delivery/events/<YYYY-MM-DD>-<slug>.md` file. The last old path in scope, BD-0240.3's `docs/delivery/GATE-GEN-INDEPENDENT.md`, is gone, along with the FD and OPEN-ASSET paths below.
- **CV-2 ADR paths.** The frankensim verdict ADR is now `docs/adr/ADR-TBA-frankensim-dependency-verdict.md`. The plan assigns it no number.
- **CV-4 e2e exit codes and the BD-0048/BD-0049 contract.** Each E2E section names the runner helpers (`e2e_plan`, `e2e_cab_step`, `e2e_artifact_step`, `e2e_finish`), the record fields, the 0/2/3 exit codes and the validator rules it relies on.
- **CV-7 receipts.** Close evidence names `docs/delivery/receipts/<bead-key>/<YYYY-MM-DD>-<test-or-script>.json`. That covers the FD-FSIM-RAIL filing records of BD-0239.x and the OPEN-ASSET-1/-2 records of BD-0285.2, which had used ad hoc `docs/delivery/*.md` paths.
- **CV-8 step kinds.** Only `frr <verb>` commands are `e2e_cab_step`s. Every `cargo`, harness, `matdb-pack` or `matdb-catalog` run is a plain child process, logged as an `e2e_artifact_step` with its report digest and a declared predicate, and its exit code is never checked against CV-3. Dotted verbs (`world.new`, `run.until`) became `frr world new` and `frr run until` in BD-0230.5, BD-0231.1 and BD-0240.3.
- **CV-9 check keys.** Each gate bead (BD-0062, BD-0181, BD-0232, BD-0241, plus BD-0177's GATE-SUITE-1 key) declares lower-case kebab keys in "Proof obligations, gates and kills", and its CV-1 file names use exactly those keys.
- **CV-10 kill records.** BD-0232 now files the KILL-MOW-1 and KILL-ASSET-1 judgments, and BD-0241 the KILL-PHYS-GYM judgment, under `gates/<KILL-ID>/<date>-m3-kill-judgment.md`, with a declared key and `events/<date>-<kill-id>-fired.md` when a kill fires. BD-0181, BD-0062 and BD-0239 use the `<kill-id>-fired` slug for fired kills.
- **CV-11 script owner.** BD-0103 and BD-0104 had shared `e2e/m1_section_gang_possession.sh`. BD-0103 now ships its own `e2e/m1_possession_grant.sh` (the same six harness steps), and BD-0104 ships the nine-step script. Every other script's summary `bead` field and receipt folder name the shipping bead, which is the child where a child owns it. That was checked by a scan over all 56 issues.
- **Unit tests.** Each test, or each test group in the long statutory batteries, now states its input, the expected result and what a failure means. Missing negative, potency and mutant cases were added.
- **§44.4 rule 34.** The rule says no edge may put a WP-07 parser, BD-0036 or BD-0305 into the closure of BD-0331, BD-0332 or the generated family. I replicated `check_tracker.py`'s closure on `.beads/issues.jsonl` (exported 03:18, before most of these edges) plus all 12 edges. No root's closure changed size and none reaches a forbidden node. BD-0103 is inside BD-0331/BD-0332's closure, but its new target BDX-0010 already was.
- **RC numbers.** Every RC in scope (RC-407, -410, -412, -533, -731, -733) appears in the plan. RC-420 is conversion-proposed by BDX-0010 and labelled so. No number was invented; the BD-0289 duals-only refusal is resolved by name (CV-6).

## Changes by issue

### WP-13 — frankensim dependency spike

| Key | ID | What changed | Why |
|---|---|---|---|
| WP-13 | frr-vw6 | CV-2 ADR path; week-4 date (2026-12-28); the §43.13 "if used" rule for the tool run; new producers (BD-0003, BD-0005, BD-0015, BD-0049) in "Depends on" and the bead map; both e2e scripts named | The epic now matches its beads |
| BD-0060 | frr-vw6.1 | ADR moved to the CV-2 path. Week 4 dated 2026-12-28 (DESIGN), with a missed-date event. Tool-run posture is now `Usable` or `Unproven { cause, phase }`, so an upstream tool that cannot build never holds M0. Lock measurement procedure stated. Unit tests 3 → 11 (licence, posture, extrapolating tool, two-identity, toolchain, planted Cargo path edge, late ADR date). E2E steps rebuilt under CV-8: Cab steps only for `frr` verbs, artifact steps with predicates for the cargo and tool reports. CV-4, CV-7 | KILL-MAT-2 applied to the spike itself |
| BD-0061 | frr-vw6.2 | The ban lifts only with a CV-1 `Pass` record, per package. Crates identified by repository source first. New `e2e/m0_fsim_firewall.sh`: 8 artifact steps with predicates (CV-8). Unit tests 9 → 14 (build-kind, renamed git source, Fail record does not lift, FD-filing green control, spike requires tool success). Exit closures recorded as WP-45/53-free | Self-containment and potency |
| BD-0062 | frr-vw6.3 | CV-1 paths. Check keys renamed and declared per CV-9: `m0-asupersync-runtime`, `m0-fsqlite-store-driver`, `m0-fsci-opt`; other fsci subsets go to their first consumer (DESIGN). Licence decision recorded per admission (HYPOTHESIS on its home). Fallback exercise and lift-header check made explicit. GATE-SUITE-1's Tool admission deferred to BD-0177. CV-8 predicates. KILL-SUITE-2's fired event named per CV-10. Unit tests 8 → 13 | The owner row's deciding evidence was only partly tested |

Edges (WP-13):
- BD-0060 → BD-0003 [contract]: the `lifts/` manifest must satisfy `check-lifts` and `registries/lifts.toml`.
- BD-0061 → BD-0003 [build]: `lift-no-fsim-use` and `no-upstream-critpath` extend BD-0003's checkers.
- BD-0062 → BD-0005 [contract]: gate records use BD-0005's `GateReceipt` template and the CV-1 layout.
- BD-0062 → BD-0015 [qualification]: the "lift headers and source hashes agree" check runs on the M0 Philox lift.

### WP-21 — Section Gang v0

| Key | ID | What changed | Why |
|---|---|---|---|
| WP-21 | frr-dqw | Crate homes (work types and D6 records in `frr-assets`); RC-420; `InterventionView`; BD-0015's WP corrected to WP-03; BDX-0010 and BD-0049/0048 in "Depends on"; BD-0366 in the unblocked list | Consistency with the revised beads |
| BD-0102 | frr-dqw.1 | PO-ASSET-3 (interface part) added to the supported POs, which had been inconsistent with Out of scope. §35.1 crate-map rule for D6 movement-input records. Layering note (no kernel type; BD-0111 constructs passage deltas). Parent checks for the rule-34 closure and for no kernel dependency. CV-7 | Consistency; wrong-home prevention |
| BD-0102.1 | frr-dqw.1.1 | **Layering fix (HYPOTHESIS):** `WorkAttemptId`, `CompletedWorkId` and `MowCategory` are defined in `frr-assets::work` and re-exported by `frr-mow`. Before, `assets` needed `mow` types although `mow` sits above `assets`. Half-open span rule. Unit tests 8 → 13. Child acceptance updated | Avoids the cycle `assets` → `mow` → `assets` |
| BD-0102.2 | frr-dqw.1.2 | A degrade-owned `PassageDelta`/`PeriodSummary` input (HYPOTHESIS). **Layering fix (HYPOTHESIS):** `DegradationLaw::advance` is generic over a degrade-owned `InterventionView` that `frr-mow` implements. Unit tests 9 → 15. Child acceptance updated | Avoids the cycle `degrade` → `mow` → `degrade` |
| BD-0103 | frr-dqw.2 | RC-420 "Work without possession" (BDX-0010, conversion-proposed). `MowRefusal::NoPossession` mapped to exit 7. Window transition table (HYPOTHESIS on the arcs). Unit tests 10 → 17. **E2E made reachable:** the Cab-level run needed BD-0273's world, the WP-11 verbs and the WP-22 kernel, none upstream, and the kernel cannot be made upstream without a cycle through BD-0111. It now drives the dev-only `mow-harness` (HYPOTHESIS name) over `fixtures/mow/possession_basic.toml`, with 6 artifact steps and predicates (CV-8). CV-11: it ships its own `e2e/m1_possession_grant.sh`. Comment added | An unreachable e2e cannot close |
| BD-0104 | frr-dqw.3 | Ruling CX-x3-13 absorbed (RC-420 resolved by name). Tests state their failure meaning. Added `po_mow_3_completion_on_proposed_fails` and `default_policy_evidence_digest`. E2E restructured onto the same harness, 9 artifact steps with RC-420 at step 5. It ships `e2e/m1_section_gang_possession.sh` (CV-11). The old "V8 exit 1" case no longer applies because no Cab step remains. CV-7. Comment added | A comment-only ruling now in the description; reachable e2e |
| BD-0358 | frr-dqw.4 | **Fixture defect fixed** (rows `(12_190, 13_708)` at 116,611 kg and `(13_708, MAX)` at 129,727 kg; shorter cars `Insufficient { OutsideSupport }`). The rows were re-derived by moving-load enumeration: 8,343.59 / 6,429.67 kN·m absolute maximum, midspan 8,197.66 / 6,399.1. CA-008 absorbed. **Layering fix:** the M1 helper named M2 types (`RatingForm`, `EffectLimit`) and `frr-plan` types (`VehicleBasis`, `SpanVerdict`) that `frr-assets` cannot import. `frr-assets::influence` now declares, at M1, `InfluenceCardRef`, `LoadEffectKind`, `LoadEffectInterval`, `AxleLoad`, `RatedUnit`, `RatingOutcome` and `RatingGap` (HYPOTHESIS shapes). The helper becomes `evaluate_rating(rating, units) -> RatingOutcome`, and BD-0352 maps it to `SpanVerdict`. Unit tests 12 → 17 for the fixture fix, then three more for the layering. Two comments | Safety-relevant fixture error; M1 beads named M2 and upper-crate types |
| BD-0359 | frr-dqw.5 | **Crate home fixed:** brake records live in `frr-assets::brake`, per §35.1 and the seed title. The `frr-degrade` card publishes into them. Unit tests 7 → 10. CV-7 | Downstream crates reach the records through downward edges |

Edges (WP-21):
- BD-0103 → BDX-0010 [contract]: `frr-mow` emits RC-420, and the emitting code path is BD-0103's.

### WP-45 — Rail Mill first pack

| Key | ID | What changed | Why |
|---|---|---|---|
| WP-45 | frr-481 | Scope and build order now include BDX-0003, the `frr-assets::physics` home, the GATE-SUITE-1 Tool admission and CA-008. "Depends on" adds WP-28/BD-0333, WP-22/BD-0111, WP-18/BD-0352 and WP-10. The missed calendar date is filed as a CV-1 events file. The `_slice_notes` item is removed; the bridge-details generator gap became a proposal | The epic matched neither its beads nor the edges |
| BD-0177 | frr-481.1 | Inherits BD-0060's `Unproven` posture. New scope item: the pack compiler's GATE-SUITE-1 Tool `ConsumerAdmission`, filed at `docs/delivery/gates/GATE-SUITE-1/<date>-m1-frankensim-matdb-tool.md`. 11 tests. E2E of 8 artifact steps with predicates. CV-7 | §34.2 applies GATE-SUITE-1 to a tool's manifest |
| BD-0178 | frr-481.2 | Creates the schema-only `frr-assets::physics` module (`MaterialRow`, `ResponseSurface`, `SurfaceError`, `InterpolationEvidence`, `EnclosureMethod`, `GeneratorReceipt`, `GeneratorRefusal`, `BuildIdentity` and the rest; HYPOTHESIS home). `InfluenceCard` embeds these, and before they had no home reachable from `assets`. New test `physics_schema_in_assets`. Tests state their failure meaning. CV-8 predicates | §35.2 layering |
| BD-0179 | frr-481.3 | 16 tests. Schema types note. BD-0178 dependency. E2E recorded in BD-0180's script. CV-7 | Edge and test completeness |
| BD-0180 | frr-481.4 | H1 aligned to the title. 16 tests, including `po_mat_8_cached_binary_detected` and `po_mat_2_hertz_unit_scope`. E2E: `frr world new`, `frr run until` and `frr world snapshot` as Cab steps, everything else as artifact steps with predicates. Its upstream-absent world build needs the M1 kernel run | PO-MAT-8 needs BD-0111's day run and BD-0061's detector |
| BD-0181 | frr-481.5 | CV-1 paths and events. CX-x1-40: rainflow comes from BDX-0003's receipt, `NotRun` only if that is missing. CV-9 keys: `m2-passport-rail-v1-r4`, `m2-passport-rail-v1-r1`, `m2-t-asset-4-life`, `m2-growth-life-scope`, `m2-hertz-1pct`, `m2-rainflow-handbook`, `m2-closed-form-paris`, `m2-early-pack-target`. CV-10 fired-kill slug. 9 tests. `_slice_notes` removed | Gate-ledger conformance |
| BD-0286 | frr-481.6 | `docs/delivery/SRC-NA-005-traces.md` replaced by CV-7 receipts (trace request, trace response, rights disposition, preregistration). Missed-date event `events/<date>-src-na-005-traces-missed.md`. 7 tests | CV-1/CV-7 |
| BD-0366 | frr-481.7 | CA-008 and the corrected rows. Layering notes. 3 parent checks. CV-7. `_slice_notes` removed | Consistency with BD-0358 |
| BD-0366.1 | frr-481.7.1 | Adds the remaining types beside BD-0358's M1 declarations. Sign convention (HYPOTHESIS). 14 tests, including `sampled_grid_mutant_fails` and `outward_rounding_brackets_exact`. Child acceptance updated | M1/M2 type split |
| BD-0366.3 | frr-481.7.2 | **Enclosure defect fixed.** A 250 mm envelope under-reads the absolute maximum by 1.35 kN·m (8,342.24 against 8,343.59). Added the location-gap term ε_loc = W_bound·h²/(4L), with W_bound = min(axles.1, ⌊L/spacing_mm.0⌋+1) × axle_kg.1 × g. 9 tests, including `location_gap_mutant_fails`. Child acceptance updated | A non-conservative "certified" envelope |
| BD-0366.2 | frr-481.7.3 | CA-008: the absolute maximum governs and midspan is logged. Corrected rows. `dynamic.max_milli = 0` (HYPOTHESIS). `midspan-governs` mutant. 17 tests. E2E of artifact steps through a dev frr-plan check harness, with RC-410 resolved from the registry. Child acceptance updated | Ruling and fixture alignment |
| BDX-0003 | frr-481.8 | Tests state their failure meaning. CV-8 predicates. Slice-note references replaced by rulings BDX-0003, CX-x1-40, -41 and -49. BD-0061 dependency. CV-7 | Self-containment |

Edges (WP-45):
- BD-0177 → BD-0333 [contract]: the Tool admission row uses `registries/consumer_admissions.toml`'s schema.
- BD-0178 → BD-0102 [build]: `frr-assets::physics` is added to the crate BD-0102 creates.
- BD-0179 → BD-0178 [build]: the Hertz and CWR generators emit `frr-assets::physics` types.
- BD-0180 → BD-0061 [qualification]: PO-MAT-8's cached-binary and Cargo-edge cases run BD-0061's detector.
- BD-0180 → BD-0111 [qualification]: the upstream-absent world build runs the M1 kernel day. WP-45 may wait on the main ladder.
- BD-0366.2 → BD-0352 [contract]: the envelope evaluator feeds BD-0352's `StructureAdmission.effect` and RC-410.
- BDX-0003 → BD-0061 [qualification]: the control runs inside the firewall BD-0061 enforces.

### WP-49 — Section Gang v1

| Key | ID | What changed | Why |
|---|---|---|---|
| WP-49 | frr-8vq | Scope names the three shipping e2e beads. PO-ECON-13 is consumer-path only (CA-003). CV-1/CV-9 and CV-10 kill filing. WP-10 added. Conventions listed | Consistency |
| BD-0230 | frr-8vq.1 | Three parent checks: children receipts, the three predicates bound separately, unresolved coverage and §213.339 scope. BD-0049 via chain. CV-7 | The parent had no checks of its own acceptance |
| BD-0230.1 | frr-8vq.1.1 | 10 tests now state failure meanings, including the KILL-ASSET-1 detector. CV-7 card and boundary-regret receipts | Test brief |
| BD-0230.2 | frr-8vq.1.2 | 15 tests state failure meanings, including the r6 control 2 / 25 = 0.08 against the tested-mile mutant 2 / 15 = 0.133. CV-7 bound-row digests | Test brief |
| BD-0230.3 | frr-8vq.1.3 | 18 tests grouped, with failure meanings. CV-7 | Test brief |
| BD-0230.4 | frr-8vq.1.4 | 18 tests grouped, with failure meanings. CV-7 MTB-sensitivity receipt | Test brief |
| BD-0230.5 | frr-8vq.1.5 | 13 tests state failure meanings. GB-MOW-1 arithmetic re-checked (0.15 and 0.024 failures per mile-year). E2E rebuilt under CV-8 (8 steps; `frr decide propose` duals-only refusal resolved by name from BD-0289's row, CV-6). CV-11 | Dotted verbs; unnamed refusal |
| BD-0231 | frr-8vq.2 | **CA-003 absorbed:** BD-0289 owns PO-ECON-13, and this bead keeps the consumer-path proof. The seed acceptance wording is kept and explained. New check `po_econ_13_cites_owner_receipt`. r6 control arithmetic shown. CV-7 | A comment-only ruling, now in the description |
| BD-0231.1 | frr-8vq.2.1 | Grouped failure meanings. `e2e/m3_mow_obligations.sh` rebuilt under CV-8, with terminal-receipt and control-run predicates. CV-7 | Dotted verbs; predicate-less artifact step |
| BD-0231.2 | frr-8vq.2.2 | Grouped failure meanings. CV-7 | Test brief |
| BD-0231.3 | frr-8vq.2.3 | Grouped failure meanings. CV-7 receipts, including the turnout fixture for OPEN-MOW-3 | Test brief |
| BD-0231.4 | frr-8vq.2.4 | CA-003: consumer-path PO-ECON-13 cites BD-0289's receipt. Two-rate arithmetic re-checked (30,000 minor units). E2E under CV-8 (7 steps). Refusal code by name (CV-6). CV-7 | Ruling and conventions |
| BD-0231.5 | frr-8vq.2.5 | Grouped failure meanings. CV-7 | Test brief |
| BD-0232 | frr-8vq.3 | CV-1 folders. CV-9 keys: `m3-materiality-census`, `m3-cause-rate-census`, `m3-carrier-year-parity`, `m3-steady-state-sensitivity`, `m3-mow-fixtures`, `m3-paired-replay-regret`, `m3-work-event-reconciliation`, `m3-213-237-machine`, `m3-213-240-branch`, `m3-kill-judgment`. CV-10 kill judgments. GATE-ASSET-1's M1 clause attributed to BD-0176. Tests 7 → 11 (`asset_2_prior_outside_fails`, `asset_1_empty_cause_list_notrun`, `mow_2_nonzero_regret_fails`, `cv1_paths_and_declared_keys`) | Gate-ledger conformance |
| BD-0285 | frr-8vq.4 | Parent checks `pre_census_records_before_censuses` and `no_assumed_schedule_number`. CV-7 | The acceptance's ordering rule was untested |
| BD-0285.1 | frr-8vq.4.1 | 7 tests state failure meanings. CV-7 golden-fixture digests | Test brief |
| BD-0285.2 | frr-8vq.4.2 | `docs/delivery/OPEN-ASSET-1-cause-code-audit.md` and `…OPEN-ASSET-2-coverage-ledger.md` became CV-7 receipts. The T-ASSET-2 `NotRun` events file added. Failure meanings | CV-1/CV-7 |
| BD-0285.3 | frr-8vq.4.3 | Failure meanings. Corner arithmetic re-checked (1.117 pass, 1.320 fail). Receipts tied to BD-0232's keys | Test brief |
| BD-0285.4 | frr-8vq.4.4 | Failure meanings. Receipts tied to BD-0232's keys | Test brief |

### WP-53 — Rail Mill tranche 1 and physics test

| Key | ID | What changed | Why |
|---|---|---|---|
| WP-53 | frr-y9z | `_slice_notes` removed. The `frr-track` omission became a plan-erratum proposal. CX-x1-41, the e2e scripts, the CV-1/CV-9 gate folders and the `NotApplicable` no-link filing stated. BDX-0003 and WP-10 added to "Depends on" | Self-containment |
| BD-0239 | frr-y9z.1 | FD filing records became CV-7 receipts. Kill statements per filing, with the CV-10 fired slug. Parent checks `children_filing_receipts_complete`, `rights_receipt_on_every_item` and `no_bead_waits_on_upstream_acceptance` | No convention covered FD filings |
| BD-0239.1 | frr-y9z.1.1 | New `e2e/m3_fd_fsim_rail_01_stage.sh`: compile twice, query in and out of support, rights screen; all artifact steps. The none-qualified events file. New `no_population_life_as_property` (KILL-MAT-3). Failure meanings. Child acceptance updated | The staging pipeline was unaudited |
| BD-0239.2 | frr-y9z.1.2 | **CX-x1-41 absorbed:** the rainflow oracle reuses BDX-0003's answer (full 1, half 6, damage 1.094e-6) and cites `rf_handbook_counts`/`rf_handbook_damage`. Authored Archard known answer (3.333 mm³; DESIGN). P_cr = 25,575,770 N. Hertz arithmetic re-checked. `filing_record_states_claim_limit` added. Child acceptance updated | A comment-only ruling; an oracle with no stated answer |
| BD-0239.3 | frr-y9z.1.3 | CV-7 filing. New `oracle_record_is_mathematical_claim`. Failure meanings. Child acceptance updated | Test brief |
| BD-0240 | frr-y9z.2 | Fewer than two families becomes a not-run events file, so GATE-GEN-INDEPENDENT fails instead of going silent. Parent checks with failure meanings. CV-7 | A silent no-run path |
| BD-0240.1 | frr-y9z.2.1 | Manifest and roster as CV-7 receipts. New `hoeffding_fixed_worked_check` (penalty 0.0612 at n = 400). Failure meanings. Child acceptance updated | The default test had no known answer |
| BD-0240.2 | frr-y9z.2.2 | 16 tests state failure meanings. PO-MAT-6 types point to `frr-assets::physics`. **The acceptance field said "twelve named tests" against sixteen named;** now sixteen. Comment added | Count mismatch |
| BD-0240.3 | frr-y9z.2.3 | `docs/delivery/GATE-GEN-INDEPENDENT.md` replaced by CV-7 receipts that BD-0241 cites. E2E under CV-8 (dotted verbs fixed; predicates; sign-change step; CV-11 summary bead). Failure meanings | CV-1/7/8/11 |
| BD-0241 | frr-y9z.3 | CV-1 folders. CV-9 keys: `m3-sealed-policy-test`, `m3-reference-mechanism-roster`, `m3-sign-and-rank`, `m3-influence-envelope-review`, `m3-cwr-buckling-temperature`, `m3-growth-life-roster`, `m3-kill-judgment`. KILL-PHYS-GYM judgment under `gates/KILL-PHYS-GYM/` (CV-10). `NotApplicable` no-link filing with an events file (DESIGN; the plan is silent). The BD-0366 review now checks CA-008 and the location-gap term. Tests 6 → 9 | Gate-ledger conformance |
| BD-0299 | frr-y9z.4 | `_slice_notes` removed twice. New frozen link-proposal register (CV-7), defining "no link proposed". New parent `e2e/m3_physics_link_qualification.sh` (artifact steps). Three parent checks | The no-link rule had no evidence object |
| BD-0299.1 | frr-y9z.4.1 | Factor-of-two arithmetic (1.9 passes, 2.1 fails). Failure meanings. CV-7. Child acceptance updated | Test brief |
| BD-0299.2 | frr-y9z.4.2 | Schema home stated. Linear controls given numbers (614,597 N; 25,575,770 N). New `generator_cancel_polled` (R-2). ORD-13/16-unavailable events file. **Split considered, not made:** the model's only M3 consumer is this runner. Child acceptance updated | Test brief; split decision |

Edges (WP-49, WP-53): none added. BD-0239.2 → BDX-0003 already existed.

## Comments

1. frr-dqw.4 (BD-0358): the fixture-row correction, so that BD-0353 and BD-0366.2 consume the new rows.
2. frr-dqw.4 (BD-0358): the M1 influence declarations and the `RatingOutcome` → `SpanVerdict` hand-off to BD-0352.
3. frr-dqw.3 (BD-0104): the harness e2e restructure, with the Cab-level steps proposed for BD-0114.
4. frr-y9z.2.2 (BD-0240.2): the acceptance test count corrected to sixteen.
5. frr-dqw.2 (BD-0103): the CV-11 script split.

## Children created

None. BD-0299.2's split was considered and rejected, as above.

## Proposals (outside scope or needing the operator)

**Cross-scope fixes**
1. **BD-0114** (kernel progress/safety) should absorb the Cab-level possession steps: `frr world new` on `gen:shortline-mini/v1`, `desk pending`, `decide propose/commit`, `run until` and `observe reports`. BD-0103 and BD-0104 cannot reach them without a cycle through BD-0111.
2. **BD-0111.5** uses BD-0103's `SlowOrder` but has no edge to BD-0103. Proposed: BD-0111.5 → BD-0103 [contract].
3. **BD-0352** should map `RatedUnit`/`RatingOutcome` to `SpanVerdict` and fill `StructureAdmission.effect` from BD-0366.2's evaluator.
4. **BD-0353 / FX-KERN-18** should consume BD-0358's corrected rows `(12_190, 13_708)` and `(13_708, MAX)`.
5. **BD-0111** constructs `PassageDelta`, the degrade-owned input in BD-0102.2. Its description should say so.
6. **BD-0333.4** may need a licence field on `ConsumerAdmission`. BD-0062 records the licence per admission as a HYPOTHESIS meanwhile.
7. A Cab-level BD-0366.2 run needs a world generator that places the 25 m span. No generator bead does.
8. The bridge-details generator that would consume BDX-0003's leaf has no owning bead.

**Convention request**
9. Name a path for upstream-ask (FD-FSIM-*) filing records. This slice used CV-7 receipts, `docs/delivery/receipts/<child-key>/<date>-fd_fsim_rail_0n_filing.json`, with a new dated receipt for each response.

**Plan errata**
10. §18.3 and PO-ASSET-10 should say "absolute maximum span moment" (CA-008).
11. §35.1 should name homes for:
    - the §19.3–§19.5 schema types (`frr-assets::physics`);
    - `CompletedWorkId`, `MowCategory` and `WorkAttemptId` (`frr-assets::work`);
    - the `InterventionView` layering (`frr-degrade`, implemented by `frr-mow`).
12. The §18.3 helper should not name `VehicleBasis`/`SpanVerdict`, which `frr-assets` cannot import.
13. WP-53's §44.2 crate cell should include `frr-track` for the nonlinear CWR model.
14. §18.11 should say how a gate with no proposed physics link is filed. This slice uses `NotApplicable`, BD-0299's register and an events file.

**No edge removals or merges proposed.**

## Size estimate

**Large.** 56 of 56 descriptions were rewritten or patched, several more than once as CV-8 through CV-11 arrived, together with 12 child acceptance fields, 12 edges and 5 comments. Five defects changed technical content rather than wording:
- BD-0358's fixture rows;
- BD-0366.3's non-conservative envelope;
- three layering cycles or wrong homes (BD-0102.1, BD-0102.2, BD-0359), plus the M1-names-M2-types problem in BD-0358;
- the unreachable BD-0103/BD-0104 e2e.

A second round should verify the cross-scope proposals once their owners act, and re-run `check_tracker.py` after the next flush.
