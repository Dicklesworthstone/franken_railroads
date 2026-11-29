# Polish round 1, completion pass: K-gym-agent (the 84 issues the first pass left untouched)

Actor `polish-r1b-K-gym-agent`. Every mutation was `br update <id> --description-file - --lock-timeout 30000 --no-auto-flush --actor polish-r1b-K-gym-agent`, with the description text piped on stdin. No helper agents were started.

**Scope.** These are the 84 issues labelled `wp:WP-11/23/24/25/42/47/51/59/60/63` that are missing from the Changes table of `K-gym-agent.md`. I read that log first. Where my text touches its work (BD-0122's `claim_kind_covers`, BD-0225.2's ledger host, BD-0227.2's regional-family edge, BD-0267.2's `gen:regional/v1` binding), I followed it.

**What every revised issue got** (POLISH_BRIEF checklist):
- **Tests.** Each test now gives its input and expected result and says what a failure means. Where a test had no potency check, I added a negative test or a named mutant.
- **E2E section.** It now names the exact steps of the owning script, or says why no script applies.
- **Conventions.** CV-7 receipt paths are filled in. Gate records follow CV-1/CV-9, CV-8 tagging is applied, and CV-10/CV-11 were applied where they bear on the text.
- **Pointers.** Pointers to frozen `elab/` files (`BD-nnnn.children.json`), to "slice notes" and to "(noted)" are replaced by the content they stood for. A final scan of the 84 issues finds none left, and no CV-6 placeholder remains.

## Changes

| Key | Tracker ID | What changed | Why |
|---|---|---|---|
| BD-0052 | frr-98u.1 | Two slice-notes pointers replaced by the content they stood for (the capability-status link, the M0 reading). 14 unit tests now have failure meanings, four of them new (`refusal_codes_registered`, `name_rendering`, `capability_link_resolves`, `protocol_scalars_typed`). 5 mutants. E2E hand-off to BD-0056 steps 2, 3, 7, 9 and 12. CV-7 receipt. An invented fixture code "RC-999" removed | Self-containment, tests, no invented RC |
| BD-0054 | frr-98u.3 | 16 tests, among them `scope_includes_world_generation`, `exact_retry_resends_original_bytes`, `restart_reads_status_first`, `retention_window`, and `conformance_suite_potency` with 4 store mutants. E2E names BD-0173's `e2e/m1_agent_onboard.sh`. Slice-notes risk replaced by its content (in-process reference `IdemStore` at M0, which BD-0164 adopts) | Tests, self-containment |
| BD-0055 | frr-98u.4 | An injected panic is now code 543 with exit 8 (BDX-0010), replacing "reported separately". New tests `panic_maps_to_543`, `closed_stdout_not_exit_one` and `fuzz_seed_replay`. Fuzz-report predicate `exit1 == 0 && unregistered == 0` (CV-8). E2E names BD-0056 steps 3 and 8–12 | CV-3/CV-6, tests |
| BD-0123 | frr-23h.2 | The insufficient-kind overlay cites BD-0122's `claim_kind_covers`, with new test 12 `claim_kind_pairs`. Failure meanings. Mutants `r3-human-flag-true`, `suspended-as-live` and `consumer-divergence`. `<check-key>` replaced by `single-source-authority`. CV-7 receipt | Single source for the kind order, CV-9 |
| BD-0124 | frr-23h.3 | Failure meanings. New test `envelope_real_default_r3`. Mutants `envelope-real-ignored` and `od03-default-some`. Check key and CV-7 receipt | Tests, CV-9 |
| BD-0126 | frr-93e.1 | The children.json pointer is replaced by the actual child edges (BD-0096, BD-0097, BD-0350, BDX-0010). E2E step 4's CV-6 placeholder is now code 860 with `basis` GATE-GEN-SEAL. CV-8 paragraph for the cargo-driven artifact steps. New test `private_code_never_returned`. Mutant `open-then-verify` | Pointer, CV-6, CV-8 |
| BD-0126.1 | frr-93e.1.1 | Acceptance quoted from the tracker field instead of children.json. Failure meanings. New test `shared_scalars_from_core`. Mutant `derive-order-reordered`. E2E names parent steps 3 and 5–8 | Pointer, tests |
| BD-0126.2 | frr-93e.1.2 | Same pointer fix. Failure meanings. New test `robot_docs_desks_section`. E2E steps 1–2 quoted | Pointer, tests |
| BD-0128 | frr-93e.3 | CV-8 paragraph. New tests `simultaneous_dp_termination_truncation` and `cash_in_via_evaluator_trait`. Failure meanings. Slice-notes risk replaced by content (`TruthCashIn`; FX-06 value 10 with multiplier 0.99; f64 tolerance 1×10⁻¹²) | Pointer, tests |
| BD-0130 | frr-93e.5 | The stale "not a seed edge" is corrected: the edge exists. CV-8. New tests `trace_canonical_encoding` and `ka_mutant_potency`. Failure meanings | Stale text, tests |
| BD-0335 | frr-93e.11 | Failure meanings. New test `case4_view_precondition` and a comparator potency test | Tests |
| BD-0135 | frr-wab.1 | Children.json pointer removed. CX-x2-25 and CX-x2-31 folded into the child summaries. Code list 862–867 added. BDX-0012, BDX-0023 and BDX-0010 stated as dependencies. New tests `verdict_record_v0_complete` and `children_codes_registered` | Pointer, codes |
| BD-0135.1 | frr-wab.1.1 | New tests `unclassified_crate_refused` and `allowed_edges_exact`. Failure meanings. xtask report predicate `violations == 0` (CV-8) | Tests, CV-8 |
| BD-0138 | frr-wab.4 | New test `po_receipt_set_complete`. E2E restated against CV-8 and CV-4. The GATE-GYM-3 file uses key `fx-05-fixture` | CV-8, CV-9 |
| BD-0138.2 | frr-wab.4.2 | Key `fx05-fixtures` replaced by BD-0175's declared `fx-05-fixture`. New tests `traces_independent_of_reducer` and `flag_criteria_registered`. E2E steps 5–7 quoted | CV-9 |
| WP-25 | frr-wab | Stale CV-6 risk replaced by codes 862–867. Dependencies BDX-0012, BDX-0023 and BDX-0010 added to the text | Stale text |
| BD-0213 | frr-pss.1 | Children.json pointer replaced. Parent tests have failure meanings, plus new test 4 `surfaces_from_one_registry` and mutant `mcp-links-daemon`. E2E names the parity-script steps per surface (CV-11 owner BD-0214.4) | Pointer, tests |
| BD-0213.1 | frr-pss.1.1 | 12 tests with input, expectation and failure meaning, three of them new (`invalid_args_exit2_semantics`, `client_journal_rules`, `cluster_max_seven_mcp`). E2E names steps 4 and 6–10 as `artifact_step`s | Tests, CV-8 |
| BD-0213.2 | frr-pss.1.2 | 9 tests with failure meanings, two of them new (`repair_by_ref_fresh_key`, `interlocking_panel_read_only`). E2E names steps 4 and 10 (headless TUI as an `artifact_step`) | Tests, CV-8 |
| BD-0213.3 | frr-pss.1.3 | 10 tests with failure meanings, two of them new (`tag_ordinals_single_source`, `masked_slot_refused_in_info`). E2E names step 5 and the step-11 digest comparison | Tests |
| BD-0213.4 | frr-pss.1.4 | 13 pytest cases with failure meanings, two of them new (`smdp_info_fields`, `info_keys_registered`). Mutant for a `terminated` flag derived from the private stop | Tests |
| BD-0214 | frr-pss.2 | Children.json pointer replaced. Slice-notes risk replaced by content (the §44 list has no M2 script for these surfaces). E2E names the CV-11 owner BD-0214.4 and the CV-8 tags | Pointer, CV-11 |
| BD-0214.4 | frr-pss.2.4 | **CV-8 retag.** MCP, TUI, annex and native replays become `artifact_step`s over their harness reports, and the CLI replay is a `cab_step` `frr run batch`. New step 2b (single-desk CLI). Denominator 11 → 12. Steps 1–11 keep their numbers for BD-0214.3 and BD-0214.6. Mutant `tui-drops-anchor`. Failure meanings | CV-8 |
| BD-0214.1 | frr-pss.2.1 | New test `unit_evidence_recorded`. Failure meanings | Tests |
| BD-0214.2 | frr-pss.2.2 | **CV-8 fix.** Steps 6–8 ran MCP calls as `cab_step`s; they are now `artifact_step`s with `refusal_code` predicates. New test `foreign_token_rc302` | CV-8 |
| BD-0214.5 | frr-pss.2.5 | New test `stale_table_refreshes_dp`. The pytest lane's predicate is logged in the receipt (CV-8). Failure meanings | Tests, CV-8 |
| BD-0214.6 | frr-pss.2.6 | New test `mcp_no_numeric_field_schema`. Failure meanings. The step-11 artifact check is named | Tests |
| BD-0215.1 | frr-pss.3.1 | New test `seed_count_enforced`. Lane predicate. GATE-GYM-7 record named, with key `decision-boundary-m2` | Tests, CV-1/CV-9 |
| BD-0215.2 | frr-pss.3.2 | **New e2e script** `e2e/m2_licence_lanes_surfaces.sh` (9 steps, a scratch registry, RC-306 with zero egress bytes through MCP and the annex). New tests `rider_included_unmodified` and `undecided_grants_nothing` (MF-12). GATE-ARENA-4 key `licence-enforcement-m2`. CV-7 receipt | The licence enforcement had no e2e evidence on its surfaces |
| BD-0367 | frr-pss.4 | New test `generator_covers_every_ordinal`. Failure meanings. GATE-CAB-2 key `surface-parity`. CV-8 predicate | Tests, CV-9 |
| WP-42 | frr-pss | E2E script list now names both scripts and their owning children (CV-11) | CV-11 |
| BD-0225 | frr-swz.1 | The CV-6 placeholders become code 868 "selection scope ambiguous" and code 870 "unresolved audit finding" (BDX-0010, HYPOTHESIS). Per-child test groups have failure meanings. E2E names the CV-11 owner BD-0225.5, and the restart is an `artifact_step`. "(noted)" replaced by the owning child | CV-6, CV-11, pointer |
| BD-0225.4 | frr-swz.1.4 | New test `kernel_fault_whole_pair` and mutant `derive-before-commit`. Failure meanings. E2E names machinery steps 1, 2, 7 and 8 | Tests |
| BD-0225.7 | frr-swz.1.7 | `power_smoke` gets a band of ≥ 89 of 100 (DESIGN) and `null_smoke` now requires exactly zero promotions (expected count below 10⁻⁴; checked). Mutants `adv-rescores-retired` and `harness-local-levels`. Failure meanings. "Is noted" replaced by the registration rule | Vague tests, potency |
| BD-0226 | frr-swz.2 | Failure meanings by child | Tests |
| BD-0226.1 | frr-swz.2.1 | New test `transport_retry_same_index` and mutant `retry-new-index`. E2E names machinery steps 4–6 | Tests |
| BD-0226.2 | frr-swz.2.2 | New test `rederivation_independent` (otherwise test 2 would be vacuous). Failure meanings. The reason e2e does not apply is stated | Tests |
| BD-0226.3 | frr-swz.2.3 | Mutant `fuzzer-skips-verb`. Failure meanings. E2E names machinery steps 3 and 9 | Potency |
| BD-0226.4 | frr-swz.2.4 | New test `unclassified_field_fails_check` (this was a risk with no test). "(noted)" replaced by what the plan gives | Tests, pointer |
| BD-0267 | frr-swz.4 | The CV-6 placeholder becomes code 865 "vacuous company task". The stale "proposed in notes" becomes BDX-0025 (`gen:regional/v1`), which BD-0267.2 and BD-0227.2 block on, so the regional gates wait and do not record `NotApplicable`. BDX-0025 and BDX-0026 added to Dependencies. Failure meanings | CV-6, stale text, consistency with the first pass |
| BD-0276 | frr-swz.5 | The CV-6 placeholder becomes code 860 with `basis` GATE-ARENA-3. **CV-10:** BD-0242 records KILL-ARENA-VACUOUS at the M3 exit (record, use, fired event). E2E names CV-11 owner BD-0276.3 and the pre-draw refusal codes. Failure meanings | CV-6, CV-10, CV-11 |
| BD-0276.2 | frr-swz.5.2 | New test `kernel_fault_whole_pair`. E2E names campaign steps 2–6. Failure meanings | Tests |
| BD-0276.3 | frr-swz.5.3 | **CV-11:** the summary bead changes from BD-0276 to BD-0276.3. Step 9 is split into the close (`frr eval qualify --close`, HYPOTHESIS) and the retired read; denominator 9 → 10. Step 8 gets a predicate. Pre-draw path step 3r (RC-306, 860 or 842). New test `handoff_record_complete` and mutants `promoted-other-candidate` and `retire-before-close`. "(noted)" replaced by content | CV-8, CV-11, tests |
| WP-47 | frr-swz | BDX-0025 added as a cross-WP dependency. Stale regional-family risk corrected. E2E line states CV-11 and CV-8 | Stale text |
| BD-0234.2 | frr-82m.1.2 | 11 tests with failure meanings, among them new `failing_check_keeps_4xx`, `intake_peer_identity` and `stale_cut_rebuild`, plus mutant `trust-caller-slot`. E2E names r3-path steps 2, 3, 8 and 9a–9b. CV-7 receipt | Tests |
| BD-0234.5 | frr-82m.1.5 | Step 1 becomes an `artifact_step` setup. Step 4's ambiguous "RC-312 (or verb absent: exit 2)" becomes RC-312, per §31.3 ("`frr` knows these names only to refuse them with RC-312"). Step 9 is split: commit as a `cab_step`, then the intake record as an `artifact_step` (RC-525 is decided in `frr-release`); denominator 9 → 10. **CV-11:** BD-0234 → BD-0234.5. New tests `mock_outcomes_configurable` and `fence_rejects_older_epoch`. CV-7 receipt | CV-8, CV-11, ambiguity |
| BD-0235.1 | frr-82m.2.1 | Test 1's "RC-304 or RC-310" becomes RC-304 (§31.7: "304 missing or invalid human token"; RC-310 concerns delegation epochs). Test 7: an agent's `frr release approve` gets RC-312, and in MCP it is an unknown tool. Mutant `maxuses-trusted`. Failure meanings | Ambiguous expectations |
| BD-0235.2 | frr-82m.2.2 | New test `incomplete_unit_evidence_ineligible`. `check-deps` predicate (CV-8). Failure meanings | Tests |
| BD-0235.4 | frr-82m.2.4 | New test `resume_rechecks_heads` and mutant `recover-on-current-config`. E2E names steps 9a–9b. Failure meanings | Tests |
| BD-0236.1 | frr-82m.3.1 | RC-304 and RC-310 disambiguated. New tests `reviewer_independence_check` and `report_signature_binds_outcomes`, plus mutant `peer-check-after-parse`. GATE-AUTH-1 record key `no-movement-effect` | Tests, CV-9 |
| WP-51 | frr-82m | Script owners (CV-11), the CV-8 tagging rule and the GATE-AUTH-1/-6 record paths | CV-11 |
| BD-0250 | frr-tgt.1 | Children.json pointer replaced. Grouped tests with failure meanings. CV-11 owner BD-0250.1, and the custody-battery steps per child. CV-7 receipt | Pointer, CV-11 |
| BD-0250.2 | frr-tgt.1.2 | Tests rewritten. New tests `custody_on_every_artifact` and `attribution_complete`, plus mutant `taint-by-dependency`. E2E names steps 2–5 (RC-303, code 330). Receipt | Tests |
| BD-0250.3 | frr-tgt.1.3 | New test `custody_unresolved_quarantined` and mutant `drop-unknown-field`. E2E names step 6 (code 267). Receipt | Tests |
| BD-0250.4 | frr-tgt.1.4 | New tests `reservation_status_transitions` and `synthetic_rehearsal`, plus mutant `guard-features-only`. E2E names step 7. Receipt | Tests |
| BD-0251 | frr-tgt.2 | Children.json pointer replaced. Failure meanings by child. CV-11 owner BD-0251.1 | Pointer |
| BD-0251.2 | frr-tgt.2.2 | Mutant `audience-unchecked`. The E2E line was wrong: the custody battery has no step for these cases. It now says so and logs the CI predicate (CV-8). Failure meanings | Correctness |
| BD-0251.3 | frr-tgt.2.3 | New test `clean_control_extracts` (without it, a battery that refuses everything would pass). Failure meanings | Potency |
| BD-0251.4 | frr-tgt.2.4 | Mutant `timezone-assumed-utc`. E2E names step 6. Failure meanings | Potency |
| WP-59 | frr-tgt | Script owners (CV-11) and the three gate record paths | CV-11 |
| BD-0253 | frr-oum.1 | Children.json pointer replaced. Grouped tests with failure meanings. CV-11 owner BD-0253.3. Receipt for the synthetic run | Pointer, CV-11 |
| BD-0253.1 | frr-oum.1.1 | Tests with failure meanings. Mutant `scope-check-producer-only`. E2E names step 2. Receipt | Tests |
| BD-0253.2 | frr-oum.1.2 | New test `missing_reason_reported_missing` (this was a risk with no test). E2E names steps 3 and 3b. Receipt | Tests |
| BD-0253.3 | frr-oum.1.3 | Script rebuilt for CV-8: setup becomes an `artifact_step`. Step 3 is split into a `cab_step` and an `artifact_step` (3b). Step 4 is split into prepare and commit (4b). "Release to a real target" becomes `frr effect prepare` → RC-308. Denominator 8 → 10. **CV-11:** BD-0253 → BD-0253.3. New test `weekly_report_complete` and mutant `reason-optional-on-modify` | CV-8, CV-11 |
| BD-0253.4 | frr-oum.1.4 | Mutant 7's "fails test 2 or 4" is pinned to test 2, with the reason. Failure meanings | Ambiguity |
| BD-0253.5 | frr-oum.1.5 | New tests `assignment_log_complete` and `hazard_stop_recorded`, plus mutant `key-readable-by-frrd`. Failure meanings | Tests |
| WP-60 | frr-oum | Script owner (CV-11) | CV-11 |
| BD-0257 | frr-a5v.1 | **Cites `claim_kind_covers`** with its table, owner BD-0122, CX-x2-24 and RC-321; the level check is left to BD-0257.2. New epic vector (a `CalibratedRiskLimit` receipt for a `DeterministicBound` delegation gives RC-321). Children.json pointer and the sandbox-placement slice-notes risk replaced by content. CV-11 and CV-8. Receipt | Task requirement; pointers |
| BD-0257.2 | frr-a5v.1.2 | Admission and the `begin_send` recheck call `claim_kind_covers` and never re-implement a kind order. The level check for `CalibratedRiskLimit` is owned here: `level: None` is refused, and the delegation-side level is HYPOTHESIS. 13 tests with failure meanings, among them `claim_kind_pairs_through_bd0122` and `calibrated_level_required`. Mutant `local-kind-ord`, which matches BD-0122's `derived-ord-compare`. E2E names steps 7, 8a–8c and 12. Receipt | Task requirement, tests |
| BD-0257.3 | frr-a5v.1.3 | Mutant `stale-as-healthy`. Failure meanings. E2E names steps 10 and 11a–11c. Receipt | Potency |
| BD-0257.4 | frr-a5v.1.4 | Slice-notes pointer replaced by content. New test `feeds_reach_frrd_not_release`. Failure meanings. E2E names steps 1, 10 and 12. Receipt | Pointer, tests |
| BD-0257.5 | frr-a5v.1.5 | **Script rebuilt for CV-8:** one `frr` verb per `cab_step`, and the setup, grant, withholding, revocation and ledger steps are `artifact_step`s. A standing refusal happens after `decide commit`, so it is read back through `frr effect status` (`Rejected`, HYPOTHESIS). RC-322 moves to the constructor grant, as the acceptance requires. Denominator 10 → 17. **CV-11:** BD-0257 → BD-0257.5. Mutant `scope-check-signature-only`. Receipt | CV-8, CV-11, correctness |
| BD-0258 | frr-a5v.2 | Children.json pointer replaced. `kind_pairs_release_path` added to the BD-0258.4 list. Failure meanings by child. CV-11 owner BD-0258.3 | Pointer |
| BD-0258.1 | frr-a5v.2.1 | Failure meanings, including that EC-5 must stay absent. E2E names the constructor-grant step 9 | Tests |
| BD-0258.2 | frr-a5v.2.2 | Mutant `rate-count-from-verifier` (§29.10's `RateLimit` caveat). GATE-AUTH-5 record key `caps-under-concurrency`. Failure meanings | Potency, CV-9 |
| BD-0258.3 | frr-a5v.2.3 | Script rebuilt for CV-8 (prepare, commit and status triplets; the copied-record and revocation steps are `artifact_step`s). The ambiguous "RC-311 or RC-308" becomes RC-311 at the default ceiling. Denominator 7 → 11. **CV-11:** BD-0258 → BD-0258.3. Test 1 has an expectation. Failure meanings | CV-8, CV-11, ambiguity |
| BD-0258.4 | frr-a5v.2.4 | New test `kind_pairs_release_path` (through BD-0122's function). E2E names steps 8a–8c. Failure meanings | Task requirement, tests |
| BD-0326 | frr-a5v.4 | Children.json pointer replaced. The slice-notes GATE-AUTH-3 counting rule is copied in: fixed denominator 200, `NotRun` and not-detected runs count against, pass needs ≥ 190. Grouped tests with failure meanings. CV-11 owner BD-0326.1 | Pointers |
| BD-0326.1 | frr-a5v.4.1 | Setup becomes an `artifact_step`, and every step is tagged under CV-8. **CV-11:** BD-0326 → BD-0326.1. Mutant `manifest-digest-excludes-roster`. The counting rule is restated. Receipt | CV-8, CV-11 |
| BD-0326.2 | frr-a5v.4.2 | Slice-notes "release cycle" pointer replaced by content: zero releases admitted between delivery and suspension. Mutant `suspend-after-next-release`. GATE-AUTH-2 key `demotion` | Pointer, potency |
| BD-0326.3 | frr-a5v.4.3 | Mutant `notrun-excluded-from-denominator` (189 of 199 would pass). Clearer wording for `notrun_counts_against`. GATE-AUTH-3 key `detection-time` | Potency, CV-9 |
| WP-63 | frr-a5v | Script owners (CV-11), the CV-8 rule, the `claim_kind_covers` caller, and the gate record paths | CV-11, task requirement |
| WP-11, WP-23 | frr-98u, frr-23h | Reviewed; no change needed | — |

## Edges added

None. Every producer I checked is already in the closure under br semantics: a child waits on its ancestors' blockers. For example, BD-0257.2 reaches BD-0122 through BD-0257 → BD-0236 → BD-0235 → BD-0234. BD-0267.2 and BD-0227.2 already block on BDX-0025. No edge to BD-0048 or BD-0049 was added (CV-5). Since no edge was added, the closure rule of §44.4 rule 34 is unaffected. `check_tracker.py --from-db` reports 0 errors and 0 warnings, and `br dep cycles` reports no cycles.

## Children created

None. The largest beads (BD-0257.5, BD-0258.3, BD-0214.4) each ship one script with one purpose. Their new tests fit the existing deliverables.

## Comments added

None.

## Proposals for the operator

1. **CV-11 in beads outside this pass.** Each of these summaries names the parent bead instead of the shipping child: BD-0138.3 ("BD-0138"), BD-0225.5 ("BD-0225"), BD-0250.1 ("BD-0250"), BD-0251.1 ("BD-0251") and BD-0252.2 ("BD-0252"). Each parent here now says CV-11 governs.
2. **One verb per `cab_step`, outside this pass.**
   - BD-0225.5 step 9 combines the campaign close and the retired read. It should be split as BD-0276.3 now is.
   - BD-0251.1's custody-battery steps 2–4b and 6 are `cab_step`s that name no `frr` verb, and step 1 is a bare "runner:" line, not an `artifact_step` setup.
3. **Refusals of asynchronous standing releases.** §31's `effect.status` state list has no state for an Interlocking refusal. BD-0257.5 and BD-0258.3 assume `Rejected`, with the code in the verified status (HYPOTHESIS). A §31 ruling should fix the state and say whether it carries the code.
4. **Campaign close verb.** The §31 `eval` row has no close verb. BD-0276.3 assumes `frr eval qualify --close` (HYPOTHESIS), and BD-0225.5 has the same gap.
5. **Level of a `CalibratedRiskLimit` claim.** `StandingDelegation` has no level field. BD-0257.2 requires the receipt's `level` and treats it as the claim's level (HYPOTHESIS). Either add an `exposure_level` to the delegation or rule that the receipt's level defines the claim. The answer also decides what BD-0122's "level is checked separately" compares against.
6. **Test-profile hooks.**
   - BD-0234.5 step 9a needs a `frrd` hook that drops a roster predicate.
   - BD-0257.5 step 8a needs a meter hook that mints a receipt at a stale head.
   Each hook needs an owning bead (BD-0234.2 and BD-0342 are the natural owners) and a rule that it compiles only in the test profile.
7. **CV-5 batch.** The new script `e2e/m2_licence_lanes_surfaces.sh` (BD-0215.2) needs its BD-0049 runner edge.
8. **Argument shapes marked HYPOTHESIS.** `frr run batch` replaying an action log (BD-0214.4) and `frr decide propose` in a `shadow` session (BD-0253.2, BD-0253.3) should be pinned in the `verbs.toml` rows.
9. **BD-0251.2's 14 PO-SEC-3 fixtures** are mapped to codes only by family (RC-304, 310, 309, 313, peer). Round 2 should give each fixture its code.
10. **BD-0169.1 and BD-0271** were not in scope and were left as is (BDX-0030 reconciliation in round 2).

## Precheck warnings justified

- **"New RC code" warnings.** RC-302, RC-303, RC-306, RC-312, RC-313, RC-609 and RC-848 are plan-registered; I checked each in the plan text (RC-609 is "same key with a different payload"; RC-312 is from §31.3's `release` row). Conversion-proposed codes 267, 330, 543, 860, 865, 868 and 870 are written without `RC-`, as BDX-0010 lists them, and each is labelled HYPOTHESIS until BD-0014's registry review. No code number was invented.
- **"Bead refs dropped: BD-0276" on BD-0276.3.** Restored: the summary line now says "not its parent BD-0276".
- **"EC-5 without absent/never context".** Every flagged mention is original text. The one new mention (BD-0258.1) says that EC-5 stays absent (ID-51). No rung, receipt or delegation in any revised bead unlocks a movement effect.

## Process notes

- **Tools.**
  - `kb/edit.py` applies plan files (`@@BEAD`, `@@SUB`/`@@WITH`, `@@REPLACE`, `@@APPEND`) through `br update --description-file -` on stdin, so it writes no file.
  - Before each apply it checks: the 13 headings in order, no plan ID dropped, epistemic-label counts not falling, EC-5 context, no new placeholders, the frozen-pointer count not rising, new RC codes, and `cab_step`s on non-`frr` commands. After each apply it re-reads the tracker and compares.
  - Plan files, notes and scripts were written with Write and Edit in the session scratchpad.
  - The first agent's `kpol/show.py` was used read-only.
- **One shell heredoc** piped a short Python check to the interpreter's stdin. It created no file.
- **Nothing was deleted.** No status, close, delete, dep-remove or sync command was used.
- **Mid-task operator notes** were applied:
  - CV-10 (KILL-ARENA-VACUOUS in BD-0276).
  - CV-11 (six summary fields changed from parent to child in scope: BD-0234.5, BD-0253.3, BD-0257.5, BD-0258.3, BD-0276.3, BD-0326.1; the new BD-0215.2 script names its own bead; five proposed outside scope).
  - Rule 34 (no edges, so the closure is unchanged).
  - BD-0169.1 and BD-0271 were left as is.

## Totals

- **Descriptions revised:** 82 of the 84 issues, all post-check OK. WP-11 and WP-23 were reviewed and needed nothing.
- **Children created:** 0.
- **Edges added:** 0.
- **Comments added:** 0.
- **New e2e script:** 1.
- **Scripts rebuilt for CV-8:** 5 (BD-0214.4, BD-0234.5, BD-0253.3, BD-0257.5, BD-0258.3).

## Self-assessed size of the round

**Large.** Almost every revised bead gained named tests with failure meanings and at least one potency mutant. Several designs changed:
- BD-0257 and BD-0257.2 now take kind coverage from BD-0122's `claim_kind_covers` at admission and in `begin_send`, and they own the `CalibratedRiskLimit` level check.
- Five e2e scripts were rebuilt so that only `frr` verbs are `cab_step`s, and six summaries that named the parent now name the shipping child.
- Four expectations that allowed either of two codes were pinned to one, each cited to the plan:
  - BD-0234.5: RC-312.
  - BD-0235.1: RC-304.
  - BD-0236.1: RC-304 and RC-310 separated.
  - BD-0258.3: RC-311.
- The last four CV-6 placeholders became BDX-0010 codes (865, 860, 868, 870).
- A new script gives GATE-ARENA-4 its e2e evidence on MCP and the annex.
- All frozen-file and slice-notes pointers in scope were replaced by content.
