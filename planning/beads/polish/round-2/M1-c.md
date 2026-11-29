# Polish round 2 — scope M1-c

Scope: every `ms:M1` issue with `wp:` WP-03, WP-06, WP-15, WP-21, WP-23, WP-30 or WP-31 (77 issues; `_partition.json` "M1-c"). Actor `polish-r2-M1-c`. Every mutation used `--lock-timeout 30000 --no-auto-flush`. After every batch, `br dep cycles` reported no cycles and `check_tracker.py --from-db` reported "checked 1062 issues: 0 errors, 0 warnings".

Operator rules applied mid-round:
- **OR2-02.** Scratch moved to the session scratchpad's `r2-M1-c/` folder. Earlier scratch files in the scratchpad root were all created by this agent and were left in place, not deleted.
- **OR2-01.** `frr-net::schema` becomes its own crate, `frr-net-schema`, which `frr-net` re-exports as `frr_net::schema`. BD-0161.1 now re-exports `ControlState` from `frr-net-schema`. The Section Gang beads and BD-0082.2 name the crate too.

## Totals

| Item | Count |
|---|---|
| Descriptions revised | 51 of 77 issues; each verified byte-equal after `br update` |
| Acceptance corrections (OR1-22) | 1 (BDX-0021) |
| Edges added | 4 |
| Children created | 0 |
| Comments added | 0 |
| Reviewed, no change needed | 26 |

Plan-bead titles and plan acceptance were never changed. All 13 headings were kept in order. No TODO, TBD, FIXME or lorem was introduced. No `elab/`, `_slice_notes.md` or `children.json` pointer remains in a revised issue.

## Changes

### WP-31 Ballast daemon

| Key | ID | What changed | Why |
|---|---|---|---|
| BD-0164 | frr-7hi.1 | Removed the `children.json` pointer. Named the hand-offs exactly (BD-0043.1/.2, BD-0054, BD-0052). Added 7 named tests and 4 mutants. Added an 8-step `e2e/m1_frrd_sessions.sh` whose `uid_principal` plant exits 2 at step 3. Added CV-7 close evidence | Untouched in round 1; round-1 standard |
| BD-0164.1 | frr-7hi.1.1 | 7 tests; mutant `mut-socket-parse-then-check` | Round-1 standard |
| BD-0164.2 | frr-7hi.1.2 | `IdemStore` and `KeyScope` named; 13 tests | Round-1 standard; exact names |
| BD-0164.3 | frr-7hi.1.3 | Mapping of BD-0043.2's `AdmissionDenied` to RC-617; 9 tests | Hand-off audit |
| BD-0164.4 | frr-7hi.1.4 | `WorldCompute`, and BD-0127's `EvalCap { sealed: () }` and `Env::fork_truth` named; 10 tests and 2 mutants | Hand-off audit; BD-0127 is not in the closure (proposal 1) |
| BD-0164.5 | frr-7hi.1.5 | `OpStatus` (HYPOTHESIS); 9 tests; 4-step `e2e/m1_opstatus.sh` whose `scope_by_key_only` plant exits 2 at step 4 | Round-1 standard |
| BD-0165 | frr-7hi.2 | Dotted `frr run.batch` and similar forms rewritten as `e2e_cab_step` `frr run batch` and so on. Argument shapes pinned as HYPOTHESIS (OR1-C07). Added the run-manifest reference and CV-11 | CV-8, CV-11, OR1-C07 |
| BD-0166 | frr-7hi.3 | Release-status decoder names taken from BD-0122. 7 tests. 4-step `e2e/m1_effect_flag.sh` whose `data_copies_flag` plant exits 2 at step 3. `_slice_notes` pointer removed | Hand-off audit; pointer removal |
| BD-0167 | frr-7hi.4 | `gen:shortline/v1`; BD-0054 names; failure meanings per group; 10-step `e2e/m1_cab_battery.sh` whose `stale_head_first` plant exits 2 at step 4 | Round-1 standard |
| BD-0168 | frr-7hi.5 | Pointers removed. CV-1 table of gates, check keys and filers for GATE-CAB-1/3, GATE-EPI-3, GATE-KERN-5, GATE-RT-1/2 and GATE-GYM-7. Kill events and the BET-12 fallback event declared. 6 record tests | CV-1, CV-9, CV-10 |
| BD-0168.1 | frr-7hi.5.1 | GATE-CAB-1 records per check key (`t-gym-6`, `session-scope`). T-GYM-6 runs on `gen:shortline/v1`. Tests and `e2e/m1_t_gym_6.sh` (CV-4, CV-11) | CV-1, CV-9, CV-11 |
| BD-0168.2 | frr-7hi.5.2 | Unnamed cab steps pinned: `frr decide commit` with a stale belief (RC-608, exit 6), and `frr world restore <snapshot> --intervention <patch>` before the frontier (RC-610, exit 3; form HYPOTHESIS, as in BD-0382) | CV-8 (only `frr <verb>` steps are cab steps) |
| BD-0168.4 | frr-7hi.5.4 | GATE-KERN-5 and GATE-RT-1 records per key; record tests; `e2e/m1_t_kern_17.sh` | CV-1, CV-9, CV-4 |
| BD-0168.5 | frr-7hi.5.5 | GATE-RT-2 records (`schedule-suite`, `restart-battery`); record tests; `e2e/m1_rt2_restart.sh` whose `early_ack` plant exits 2 at step 5 | CV-1, CV-9, CV-4 |
| BD-0168.6 | frr-7hi.5.6 | GATE-GYM-7 `cli-projection` record; tests; `e2e/m1_gym7_cli.sh` whose `truth_mask` plant exits 2 at step 2 | CV-1, CV-11 |
| WP-31 | frr-7hi | Risks: `verify_receipt` comes from BD-0234 after M1; at M1 the flag is always false and the decoder is declared in BD-0122 | Sense |

### WP-23 Interlocking

| Key | ID | What changed | Why |
|---|---|---|---|
| BD-0122 | frr-23h.1 | New scope item 8, the release-status decoder (`decode_release_status`, `StatusScope`, `VerifiedReleaseStatus`, `StatusDecodeError`, `fixtures/authz/release-status/`, all HYPOTHESIS). New test `release_status_decoder_fixtures` | BD-0166 consumed a decoder that no bead declared |
| BD-0125 | frr-23h.4 | The R0–R1 exercise is split into a matrix path (an `frr-authz` harness) and a daemon path (cites BD-0166's receipt). 5 tests with failure meanings. The e2e becomes 7 `e2e_artifact_step`s: `frr` is not in this closure, and `robot-docs` was a cab step. `illegal_wording` plant exits 2 at step 5. CV-1, CV-7 and CV-11 close evidence | CV-8 reachability; GATE-AUTH-MATRIX needed real daemon evidence |
| WP-23 | frr-23h | Added BD-0122 item 8, BD-0125's two-half evidence, CV-1 and CV-9 records, and the CV-10 KILL-AUTH-MATRIX event. Consumers updated (BD-0234 must match the decoder fixtures; BD-0257) | Untouched in round 1 |

### WP-03 foundation declarations

| Key | ID | What changed | Why |
|---|---|---|---|
| BDX-0011 | frr-877.13 | Failure meanings for tests 1–9; mutant `run-order-date-first`. `_slice_notes.md` pointer replaced with conversion notes and the consumer beads (BD-0092.1, BD-0095.1, BD-0100.1; CX-x2-05) | Untouched in round 1; pointer removal |
| BDX-0012 | frr-877.14 | Failure meanings for tests 1–13; mutants `derived-ord-claim-kind` and `local-redeclare`. Pointer replaced (CX-x2-24; BD-0122 imports these types) | Untouched in round 1; pointer removal |

### WP-15 Test Track and the generated family

| Key | ID | What changed | Why |
|---|---|---|---|
| BD-0082 | frr-x0j.4 | Producers named. The e2e becomes `e2e_artifact_step`s over the generator reports (`cargo xtask gen-world --card <id> --report <path>`, HYPOTHESIS), because `frr` is not in the closure. OR1-25 investigated: BDX-0003's rainflow and Miner leaf feeds `frr-fatigue`'s §19.5 generator (M2+), not this bead | CV-8 reachability; OR1-25 |
| BD-0082.1 | frr-x0j.4.1 | Pinned the `fx-flat-1` digest from BD-0100.1; a substitute is refused with RC-540, exit 8. Step 1 of the parent e2e | Hand-off audit; CX-x3-89 |
| BD-0082.2 | frr-x0j.4.2 | Integrity refusal RC-540. Tests 1–10. CV-7 receipt. OR2-01 note: `RailProfile` and `ProfileDigest` now live in `frr-net-schema` | Round-1 standard; OR2-01 |
| BD-0082.3 | frr-x0j.4.3 | At least 32 sealed mini addresses. Tests 1–7. CV-7 receipt | Round-1 standard |
| BD-0082.4 | frr-x0j.4.4 | `fx-hump-1` spec ownership from BD-0100.1. Tests 1–4; mutant `mut-hump-skip-digest` | Hand-off audit |
| BD-0083 | frr-x0j.5 | CX-x1-20 folded in (the case-bundle hand-off to BDX-0006; no edge, by rule 34). CX-x1-30 folded in (BDX-0020 `up-ep724-dwell`: 24.0 h on 2 cars, 16.5 h if the run-through car is counted). The e2e becomes artifact steps; `average_of_means` plant | Comment-only rulings (OR1-C12); CV-8 |
| BD-0083.1 | frr-x0j.5.1 | CX-x1-30 known answer added to case 6 and its test. The e2e step becomes an artifact step | OR1-C12; CV-8 |
| BD-0083.2 | frr-x0j.5.2 | The e2e step becomes an artifact step | CV-8 |
| BD-0084 | frr-x0j.6 | CX-x1-21 folded in: `cite_parser_parity(operator, parser)`. A `Fail` or `NotRun` operator stays discovery-only. A stale citation gets RC-268. The e2e becomes artifact steps over the launcher (`xtask sealed-launch`, HYPOTHESIS), with RC-860 refusals | OR1-C12; CV-8 |
| BD-0330 | frr-x0j.12 | Launcher named (HYPOTHESIS), with RC-860 (CX-x3-89). The e2e becomes artifact steps with plant `launcher_skips_seal` | CV-8; launcher had no name |
| BD-0273 | frr-x0j.7 | OR1-C09: both readings are stated as freeze decisions. Tests and e2e `e2e/gen_mini_freeze.sh`. RC-630 for a change without a new version. F-01 vacuity left with BDX-0030.1 (another scope's child; not duplicated) | OR1-C09 |
| BDX-0006 | frr-x0j.13 | RC-254 and RC-268 (CX-x3-81). Consumes the BD-0083.1 case bundle by digest. Tests and failure meanings. The e2e becomes artifact steps | CV-8; hand-off audit |
| BDX-0021 | frr-x0j.14 | Description revised (tests 1–16, scored under BDX-0030's TaskProgram). **Acceptance corrected (OR1-22):** it now says "Unit tests 1-16" and that every leaf is scored under BDX-0030's registered TaskProgram, whose `task_id` each receipt carries | The old acceptance contradicted the description; x6 defect 6 |
| BDX-0024 | frr-x0j.16 | Refusals RC-540 and RC-860 (CX-x3-89). Producer names. Tests. `e2e/gen_four_yard_corridor.sh` | Hand-off audit; CV-8 |

### WP-21 Section Gang

| Key | ID | What changed | Why |
|---|---|---|---|
| BD-0102 | frr-dqw.1 | OR2-01: `frr-assets` and `frr-degrade` depend on `frr-net-schema` directly, so their cargo closure holds no `frr-net` ledger | OR2-01; rule 34 checked at package level |
| BD-0102.1 | frr-dqw.1.1 | Same OR2-01 note | OR2-01 |
| BD-0103 | frr-dqw.2 | Producer side of OR1-23: BD-0111.5 consumes `SlowOrder` revisions (edge already present) | OR1-23 |
| WP-21 | frr-dqw | OR2-01 note on the WP-08 dependency | OR2-01 |

### WP-06 Waybill

| Key | ID | What changed | Why |
|---|---|---|---|
| BD-0072 | frr-neo.8 | The Cab-exits table now binds the future `frr src admit` projection. The e2e becomes 11 `e2e_artifact_step`s over the Waybill dev harness (`xtask waybill admit` and `xtask waybill reviews`, HYPOTHESIS) | CV-8: BD-0052 has no `src` rows and BD-0053 is not upstream. This follows round-1's BD-0104 precedent |
| BD-0072.1 | frr-neo.8.1 | Parent pointer now names the harness | Consistency |
| BD-0072.2 | frr-neo.8.2 | Parent pointer now names the harness | Consistency |
| BD-0072.3 | frr-neo.8.3 | The read verb's M1 form is `xtask waybill reviews`; parent pointer updated | Consistency |
| BD-0073 | frr-neo.9 | "Shipped path" defined as mirror, native driver and registry. The e2e becomes 15 artifact steps over harness reports. Crash and race predicates kept. `promote_head_only_cas` plant still fails at step 13 | CV-8 reachability |
| BDX-0007 | frr-neo.12 | **OR1-18 and CV-10:** same-day repeats go to `docs/delivery/gates/KILL-SRC-<n>/_repeats.log`, not `store/kills/evaluations.jsonl`. The fired event is `docs/delivery/events/<date>-kill-src-<n>-fired.md`. Test 26 rewritten to match. The CLI is marked unreachable and the e2e becomes 14 harness artifact steps | OR1-18; CV-10; CV-8 |

### WP-30 Fieldbook

| Key | ID | What changed | Why |
|---|---|---|---|
| BD-0161 | frr-xgr.1 | `infer` rows marked as WP-30 owner-proposed rows for BD-0052's registry | Hand-off audit: the verbs were unregistered |
| BD-0161.1 | frr-xgr.1.1 | **OR2-01:** `ControlState` is re-exported from `frr-net-schema`. Test `control_state_reexported_not_redefined` checks three paths: `frr_infer`, `frr_net_schema` and `frr_net::schema`. Risk note added. Under OR1-09 it still never redefines the type | OR2-01; OR1-09 verified |
| BD-0161.4.2 | frr-xgr.1.4.2 | The harness maps BD-0153's `IdentifiabilityReport` into `frr-infer`'s `FunctionalReport` and carries the source digest | Exact producer name |
| BD-0162 | frr-xgr.2 | `infer`, `export` and `recipe` rows are owner-proposed. Producer side of OR1-13: BD-0091 reads PO-INF-2 (edge already present) | Hand-off audit; OR1-13 |
| BD-0163 | frr-xgr.3 | `gate.eval` is owner-proposed; `frr doctor` is a registered verb | Hand-off audit |
| BD-0310 | frr-xgr.4 | `regime.resolve` is not among BD-0052's `regime.*` rows; it is now owner-proposed | Hand-off audit |

## Edges added

All four carry `plan: polish round 2`. Each was checked: acyclic, milestone-consistent, rule-34-clean, and no CV-5 runner edge.

| Dependent | Dependency | Purpose | Why |
|---|---|---|---|
| frr-x0j.4.4 (BD-0082.4) | frr-bww.1.1 (BD-0100.1) | contract | `fx-hump-1` yard spec digest |
| frr-x0j.4.1 (BD-0082.1) | frr-bww.1.1 (BD-0100.1) | contract | `fx-flat-1` yard spec digest |
| frr-x0j.14 (BDX-0021) | frr-49y.12 (BDX-0030) | contract | x6 defect 6: receipts carry BDX-0030's `task_id` |
| frr-23h.4 (BD-0125) | frr-7hi.3 (BD-0166) | qualification | The daemon half of GATE-AUTH-MATRIX's R0–R1 end-to-end evidence. BD-0125 is in no rule-34 root's closure |

## Children

None created.

## Reviewed, no change needed (26)

BD-0073.1, .2 and .3; BD-0074 (CX-x1-43 already folded in); BD-0102.2; BD-0104 (CX-x3-13 and its round-1 comment already folded in); BD-0123; BD-0124; BD-0161.2, .3, .3.1, .3.2, .3.3, .4, .4.1 and .4.3 (round-1 split comments already folded in); BD-0162.1–.5; BD-0168.3; BD-0269 (CA-011 already folded in); BD-0358 (round-1 fixture and layering comments already folded in); BD-0359; WP-30. Every comment-only ruling in scope (`[CX-…]`, `[CA-…]`, `[polish r1]`) is now present in its description.

## Proposals (outside scope or for the coordinator)

1. **BD-0127.** Add a [contract] edge BD-0164.4 → BD-0127 for `EvalCap { sealed: () }` and `Env::fork_truth`. BD-0127 is not in BD-0164.4's closure. Check acyclicity first.
2. **BD-0082.2 → BD-0082.1.** Reverse this seed edge. The world card (BD-0082.1) commits the physical-card digests, so .1 should depend on .2.
3. **BD-0328.** Pin its world-build entry point. The generated-family scripts use `cargo xtask gen-world --card <id> --report <path>` (HYPOTHESIS). BD-0328's own e2e uses cab-step builds with no `frr` in its closure.
4. **BD-0052 / BD-0014 (verb registry; beside OR1-C04).**
   - Add the WP-06 `src.*` rows: `register`, `adopt`, `poll`, `admit`, `promote`, `query`, `reviews`, `kills.evaluate`.
   - Add the WP-30 owner-proposed rows: `infer`, `infer.query`, `export`, `recipe.run`, `gate.eval`, `regime.resolve`.
   - Pin the argument shapes of `run.batch`, `decide.propose` and `world.restore` (OR1-C07).
5. **M0 WP-06 (BD-0026, BD-0029, BD-0030).** Their `frr src …` cab steps have no BD-0053 in their closure. Either adopt the same Waybill dev harness (`xtask waybill …`) that M1 now uses, or add a build edge to BD-0053 once the `src` rows exist. The M1 beads can then return to `e2e_cab_step`s.
6. **BD-0271.** Point its text at BD-0273's `menus` (OR1-14).
7. **BD-0234.** Its release-status messages must decode under BD-0122's `fixtures/authz/release-status/`.
8. **BDX-0030.** Its text still calls the BDX-0021 → BDX-0030 edge a proposal. The edge is now added.
9. **BD-0328 / BD-0330 owner.** Confirm the sealed-run launcher's name. BD-0084 and BD-0330 use `xtask sealed-launch --world <id> --report <path>` (HYPOTHESIS).
10. **A-substrate round-1 proposals 2 and 3** are resolved by the WP-31 work (BD-0164 family and BD-0122 item 8).
11. **BD-0327 (OR2-01).** Make the `frr-net-schema` crate split. Its text still describes a module of `frr-net` (the HYPOTHESIS placement risk). In scope, BD-0161.1, BD-0102, BD-0102.1, BD-0082.2 and WP-21 now name the crate.
12. **BD-0153.** Confirm the `IdentifiabilityReport` fields that BD-0161.4.2's harness maps into `FunctionalReport`.
13. **BD-0175.** BD-0125 now cites BD-0166's `e2e/m1_effect_flag.sh` receipt. BD-0166's receipt path must stay at `docs/delivery/receipts/BD-0166/`.

## Round size

**Large.**
- 51 of 77 issues revised, and the other 26 reviewed. This covers all 23 that round 1 left untouched.
- 4 edges added, 1 acceptance correction.
- Several e2e scripts restructured for CV-8 reachability: WP-06, WP-15, BD-0125.
