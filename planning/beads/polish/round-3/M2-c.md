# Polish round 3: scope M2-c

**Scope.** ms:M2, WP-35, WP-37, WP-38, WP-43, WP-44, WP-45 and WP-46: 97 issues (`_partition.json`). Actor `polish-r3-M2-c`. Every mutation ran with `--lock-timeout 30000 --no-auto-flush`. After each of the 12 batches, `br dep cycles` reported no cycles and `check_tracker.py --from-db` reported 0 errors and 0 warnings; the last run checked 1075 issues.

**Round size.**
- 49 beads changed: 36 material and 13 editorial only.
- 71 edges added, each with `--metadata` giving plan, purpose and why.
- No children created.
- No title, label or `acceptance_criteria` field touched.
- Nothing outside the scope changed. Out-of-scope findings are under "Proposals".

**GATE-INF-RULES owner (OR2-15).** The owner is BD-0111.7 (WP-22, M1), the Fieldbook-infrastructure guard at sealed world load, which the M1 scope created this round. BD-0221.1 now names it in "Out of scope". Its test `verdict_table_matches_syn_guard` keeps the two partitions equal.

## Rulings and digest rows applied

| Item | Bead(s) | Result |
|---|---|---|
| OR2-21 | BD-0182, .1, .2, .3, .4 | One `MaxPlusRefusal` enum in `frr-maxplus`. BD-0182.1 creates it with §15.5's four variants, BD-0182.2 adds `WorkBudgetExhausted { work }` and BD-0182.3 adds `NotPeriodic`. BD-0182.4 maps `NotPeriodic` to `BoxViolation::NotPeriodic`. `frr-maxplus` never depends on `frr-macro` (new test `maxplus_never_depends_on_macro`). The names are HYPOTHESIS until erratum F D-3 |
| OR2-20 | BD-0191.1 | `FxPathCard` and `FxPathSeries` are imported from BD-0082.1 by exact name |
| OR2-27 | BD-0194.3 | Calls the registered `DH-dispatch-lookaheadmeet@1` by digest and no longer reimplements it. Test 2 gained a digest check and the mutant `local-reorder` |
| OR2-13 / C-60 | BD-0221 | Step 6 changed from the `cab_step` `frr gate eval` to the `artifact_step` `evaluator_decision`, running BD-0320's `frr-harness exit-eval M2` (name HYPOTHESIS) |
| OR2-01 (consumer side) | BD-0191.1, BD-0281.1, BD-0280.2, BD-0219.3 | Direct edges to BD-0327 (`frr-net-schema`) for `SpanRef`, `TwinVersionRef`, `ProfileDigest` and `RailProfile`. No in-scope bead gained an edge to a parser bead |
| C-55 | BD-0220.3, BD-0220 | Stale proposal sentence replaced: the edge BD-0189.7 → BD-0220.3 exists (OR1-12) |
| C-56 | BD-0274 | `EvidenceCutId` is BD-0012.5's id |
| C-57 | BD-0296 (and the same pattern in BD-0196 and BD-0197) | `--key` added on `frr world new`. BD-0197 step 3 also gained the missing `--seed` |
| OR3-01 (mid-run) | see "CV-14 and OR3-01" below | No quoted type block deleted. My own patches were checked: none removed a declaration |
| OR3-02 (mid-run) | all 11 gate beads, plus BD-0193 and WP-37 | Key files now use the `[keys.<check-key>]` shape with `filer = "<bead>"`. Each bead appends only its own tables and never edits another filer's |
| OR3-03 (mid-run) | BD-0274, BD-0275; every edge I added | No edge I added has its source in a dated filer's closure. Checked: BD-0274, BD-0275, BD-0292, BD-0293 and BD-0011. No edge has its source in any rule-34 root closure. The edgeless reads in BD-0274 and BD-0275 are marked "Read at its cutoff, not waited for (§44.4 rule 23)" |
| OR3-04 (mid-run) | all edges | No edge to BD-0014 or BDX-0010 was added, so the operator's round-close batch covers RC citations |
| OR3-05 (mid-run) | BD-0182.3, BD-0366, BD-0366.3 | The crate-closure tests now count normal and build dependencies only: `cargo metadata` closure, and `cargo tree -e normal,build`. Dev-dependencies are excluded |
| M3-b P2 | BD-0224 | Step 12 is an `artifact_step` over the doctor-predicate records of BD-0320's evaluator. Batch 4 made this change, and batch 8 made the evaluator explicit |

## Changes (key, ID, what, why)

Material:
| Key | ID | What | Why |
|---|---|---|---|
| BD-0182 | frr-hn8.1 | Enum gains `NotPeriodic` and `WorkBudgetExhausted`. Added a declarer statement, a fixed Validity line, the extended CA-004 mapping and the F D-3 note. The family code block is marked as quoted from the children. E2E pointer now names BD-0183.2 | OR2-21; CV-14/OR3-01; CV-11 |
| BD-0182.1 | frr-hn8.1.1 | Declares `MaxPlusRefusal` with §15.5's four variants | CV-14: one declarer |
| BD-0182.2 | frr-hn8.1.2 | `max_cycle_mean` returns `Err(WorkBudgetExhausted { work })`. Test 9 has an exact expectation. Uses `PeriodicUnresolvedReason` | Before, the budget outcome had no return path |
| BD-0182.3 | frr-hn8.1.3 | Declares `NotPeriodic` and lists the refusal mapping. Test `non_periodic_rc241` updated and new test `maxplus_never_depends_on_macro`. **`UnresolvedReason` renamed `PeriodicUnresolvedReason`** (HYPOTHESIS) | OR2-21. The rename is needed because plan §35.1's round-7 homes (CO7-I4-9 (b)) reserve `UnresolvedReason` for BD-0344's `frr-core::quantity` type, the precedent being `CoverageGapReason` |
| BD-0182.4 | frr-hn8.1.4 | Dependencies list BD-0182.3 [contract]. Mapping bullet added and test `periodic_only_refuses_non_periodic` updated. E2E pointer now names BD-0183.2 | OR2-21; CV-11 |
| BD-0184 | frr-hn8.3 | Key file `GATE-KERN-6.toml` (5 keys, OR3-02 shape). CV-15 e2e `e2e/m2_gate_kern_6_records.sh` replaces "Not applicable": 7 artifact steps and the plant `undeclared_key`. The record tool is BD-0059's `xtask gate-record`, not BD-0120's | CV-9, CV-15 and CV-13. Round 2 named the wrong tool owner |
| BD-0191 | frr-h99.1 | OR2-01 note. Child test count corrected from 12 to 13 | Wrong count |
| BD-0191.1 | frr-h99.1.1 | States the home of every type it uses. `RegionId` is imported from BD-0281.1. `SpanRef` and `TwinVersionRef` come from `frr-net-schema`. Close evidence covers tests 1–13. 8 edges | OR2-20, OR2-01, CV-13, CV-14 |
| BD-0192 | frr-h99.2 | 4 direct edges, with matching Dependencies text | CV-13 |
| BD-0193.1 | frr-h99.3.1 | Key file `GATE-KERN-8.toml`; BD-0244 appends later with its own `filer`. Test 9 uses BD-0005.1 and the key file. 4 edges | CV-9, OR3-02, CV-13 |
| BD-0193.2 | frr-h99.3.2 | Step 5 (`frr claim get`) became an artifact step. Key file `GATE-KERN-9.toml` (8 keys). New steps 7–9 and the plant `undeclared_key`. Denominator 6 → 9. Test 10 uses BD-0005.1 | CV-15, CV-9, OR3-02 |
| BD-0194.1 | frr-xqs.1.1 | Edge to BD-0126.1 for the WP-24 vocabulary. Declarer note added, and the §30.10 doc comment on `on_decisions` restored | CV-13, CV-14/OR3-01 |
| BD-0194.3 | frr-xqs.1.3 | Uses the registered default by digest. Edge to BD-0126.2 | OR2-27 |
| BD-0196 | frr-xqs.3 | `--key` on `frr world new`. Step 2 split into 2 and 2b because it held two invocations. Denominator 11 → 12 | C-57 pattern; one verb per step |
| BD-0197 | frr-xqs.4 | `--key` on steps 2–3, and `--seed` on step 3 | C-57; the seed was missing |
| BD-0198 | frr-xqs.5 | Four key files (GATE-AGENT-1/2/3, KILL-AGENT-PLANEX). Unit tests retargeted to rules in BD-0059's `xtask gate-record`. Steps 7–9 and a plant added; denominator 6 → 9. 2 edges | CV-9. The "plan-check gate-decision check" has no producer |
| BD-0216.1 | frr-ugx.1.1 | Edges to BD-0095.2 (`ReplayOracle`) and BD-0096 (checker), with text | CV-13 |
| BD-0218 | frr-ugx.3 | Key files GATE-PLAN-5, GATE-GYM-6 and KILL-PLAN-STATIC, plus its own table in BD-0099's `GATE-PLAN-2.toml`. Tests retargeted. Steps 5–7 and a plant added; denominator 4 → 7. 5 edges | CV-9, OR3-02, CV-13 |
| BD-0219 | frr-l7h.1 | Edges to BD-0161, BD-0065, BD-0066 and BD-0328, with text | CV-13; these were reached only through the closure |
| BD-0219.3 | frr-l7h.1.3 | Edge to BD-0327 (`SpanRef`), with text | OR2-01, CV-13 |
| BD-0220.2 | frr-l7h.2.2 | Edge to BD-0029.3 (test 29's receipt) | CV-13 |
| BD-0220.3 | frr-l7h.2.3 | Edges to BD-0100, BD-0065.3 and BD-0328. The C-55 sentence | CV-13, C-55 |
| BD-0221 | frr-l7h.3 | Step 6 is now an evaluator `artifact_step`. Key file `GATE-INF-SYN.toml` (7 keys). Steps 7–8 and the plant `undeclared_key` added; denominator 12 → 14. 3 edges | OR2-13, C-60, CV-9, CV-15, CV-13 |
| BD-0221.1 | frr-l7h.3.1 | GATE-INF-RULES owner is BD-0111.7. Edge to BD-0161. **`RestrictionCause` renamed `SynRestrictionCause`** (HYPOTHESIS) | OR2-15, CV-13. The old name collided with `frr-mow`'s §18.6 type (BD-0103), which BD-0108.1 imports |
| BD-0224 | frr-ds0.1 | Step 5, a two-verb `cab_step` replay, is now BD-0214.4's receipt checked as an artifact. Step 12 (`frr doctor`) is now an artifact step. New steps 13–14 (key tables, uses files); denominator 12 → 14. Its own tables in BD-0068's GATE-HARN-2/4 files carry `filer = "BD-0224"`. Failure meanings added to tests 1–21. 13 edges | CV-15, CV-9/OR3-02, CV-13, leftover sweep |
| BD-0266 | frr-hn8.4 | CV-15 e2e `e2e/m2_micro_det_gate_records.sh` (8 artifact steps, 2 plants) replaces "Not applicable". Four key files. Edge to BD-0005 | CV-15, CV-9, CV-13 |
| BD-0274 | frr-ds0.2 | Producer list rewritten under rule 23. Fixtures moved to `xtask/fixtures/ledger/gate_yc_partner_m9/`, because the live ledger walk would read them. Key table `[keys.public-m9]`. Step 3 (`frr doctor`) is now an artifact step. New steps 7–9; denominator 6 → 9. Failure meanings on 14 tests. Quote marker now names BD-0153.1 | C-56, CV-9/OR3-02, CV-15, OR3-01, OR3-03 |
| BD-0275 | frr-ds0.3 | Same pattern as BD-0274: `[keys.month-12]`, fixtures under `xtask/fixtures/ledger/kill_fa_2/`, steps 7–9, 14 failure meanings and the OR3-03 marker | as BD-0274 |
| BD-0279 | frr-hn8.5 | Edge to BD-0085.3 (`TableKey`) | CV-13 |
| BD-0280.2 | frr-hn8.6.2 | Edge to BD-0327 (`RailProfile`, `ProfileDigest`). The text explains why there is no edge to BD-0305 | OR2-01, CV-13 |
| BD-0281.1 | frr-h99.4.1 | **Declares `RegionId`** (home `frr-kernel` HYPOTHESIS). Id homes listed. 3 edges | Reversed hand-off: round 2 had the downstream card BD-0191.1 declaring it |
| BD-0282.2 | frr-h99.5.2 | Edge to BD-0118, with text | CV-13 |
| BD-0295.1 | frr-h99.6.1 | Edge to BD-0095.1. Stale proposal sentence replaced: BD-0250.3 now quotes the types, and the quote matches this bead's text | CV-13, OR3-01 |
| BD-0296 | frr-xqs.6 | `--key` added (C-57). Edge to BD-0330 (GATE-GEN-SEAL `generated`) | C-57, CV-13 |
| BD-0297 | frr-xqs.7 | Key file GATE-CREW-3. Tests retargeted. Steps 4–6 and a plant added; denominator 3 → 6. 2 edges | CV-9, OR3-02, CV-13 |
| BD-0318.1 | frr-h99.7.1 | Edge to BD-0095.1, with text | CV-13 |

Editorial only: BD-0192.1 (frr-h99.2.1) and BD-0192.2 (frr-h99.2.2) dependency text follows the parent's edges. BD-0193 (frr-h99.3) names the key files and filers. BD-0196.1 (frr-xqs.3.1) adds step 2b to its step list. BD-0219.4 (frr-l7h.1.4) points at the parent's direct edges. BD-0220 (frr-l7h.2) has the C-55 sentence. BD-0281 (frr-h99.4) lists `RegionId` among BD-0281.1's types. BD-0296.1 (frr-xqs.6.1) has the closure sentence. BD-0364.1 (frr-hn8.7.1) adds Dependencies text for the existing BD-0100.2 edge (OR2-16). BD-0366 (frr-481.7) and BD-0366.3 (frr-481.7.2) now run `cargo tree -e normal,build` (OR3-05). BD-0366.1 (frr-481.7.1) gets the OR3-01 quote marker; its three lines match BD-0358. WP-37 (frr-h99) gets the OR2-01 note, direct-edge paragraph, key filers and closed owner gap.

## CV-14 and OR3-01 sweep

I scripted a scope-wide comparison of every `struct|enum|type|trait` declaration against all 1075 issues.
- **Unmarked duplicates found:** none. BD-0295.1, BD-0194.1 and BD-0366.1's producers are the declarers. BD-0250.3, BD-0335 and BD-0366.1 carry marked quotes.
- **Field-level drift checks:** BD-0250.3 against BD-0295.1, all equal. BD-0366.1 against BD-0358, equal. BD-0274 against BD-0153.1, field names equal.
- **Homonyms fixed:** `UnresolvedReason` in BD-0182.3 and `RestrictionCause` in BD-0221.1.

## Edges added (71; format: target [purpose])

- **BD-0184:** BD-0182.3 [contract], BD-0182.4 [contract], BD-0120 [build] (see proposal P1), BD-0005 [contract], BD-0059 [build]
- **BD-0191.1:** BD-0082.1, BD-0012.3, BD-0012.2, BD-0182.4, BD-0095.1, BD-0087.1, BD-0327 [contract]; BD-0183 [qualification]
- **BD-0192:** BD-0281.2 [qualification]; BD-0162, BD-0012.3, BD-0317 [contract]
- **BD-0193.1:** BD-0120, BD-0059 [qualification]; BD-0057, BD-0005 [contract]
- **BD-0193.2:** BD-0005 [contract]
- **BD-0194.3:** BD-0126.2 [contract]
- **BD-0194.1:** BD-0126.1 [contract]
- **BD-0281.1:** BD-0095.1, BD-0327, BD-0012.1 [contract]
- **BD-0295.1:** BD-0095.1 [contract]
- **BD-0318.1:** BD-0095.1 [contract]
- **BD-0282.2:** BD-0118 [contract]
- **BD-0221:** BD-0219.4 [qualification]; BD-0320, BD-0005 [contract]
- **BD-0221.1:** BD-0161 [contract]
- **BD-0224:** BD-0184, BD-0189, BD-0208, BD-0192, BD-0197, BD-0211, BD-0214.4, BDX-0007, BDX-0019 [qualification]; BD-0320, BD-0063, BD-0068, BD-0005 [contract]
- **BD-0198:** BD-0059 [build]; BD-0005 [contract]
- **BD-0218:** BD-0216.1, BD-0216.2 [qualification]; BD-0099, BD-0005 [contract]; BD-0059 [build]
- **BD-0297:** BD-0059 [build]; BD-0005 [contract]
- **BD-0266:** BD-0005 [contract]
- **BD-0280.2:** BD-0327 [contract]
- **BD-0219.3:** BD-0327 [contract]
- **BD-0219:** BD-0161, BD-0066, BD-0328 [contract]; BD-0065 [build]
- **BD-0220.3:** BD-0100 [build]; BD-0065.3, BD-0328 [contract]
- **BD-0220.2:** BD-0029.3 [qualification]
- **BD-0216.1:** BD-0095.2, BD-0096 [contract]
- **BD-0279:** BD-0085.3 [contract]
- **BD-0296:** BD-0330 [qualification]

Every edge passed four checks before it was added: target exists, no cycle, no milestone inversion, and rule 34. A separate OR3-03 audit confirmed that no edge has its source in a dated filer's closure or in a rule-34 root closure.

Deliberately no edge:
- BD-0274 and BD-0275 read their producers' records at the cutoff (§44.4 rule 23, OR3-03).
- BD-0280.2 has no edge to BD-0305; it reads profiles only through BDX-0022's receipt.
- BD-0366.2 has no edge to BD-0082.1; the use it describes is future DESIGN, not M2.
- BD-0194.1 has no edge to BD-0335; it only mirrors that bead.

## Proposals (outside this scope)

- **P1 (operator).** Edge BD-0184 → BD-0120 was added on the reading that BD-0120 builds `xtask gate-record`. The M0 scope moved the tool to BD-0059. BD-0184 reads nothing of BD-0120's. Please rule on it; I removed no edge.
- **P2 (W0-M0-a/b).** BD-0005 and BD-0005.1 still describe the key file as `declared_by` plus `[[key]]`. My 11 gate beads assume the OR3-02 shape (`[keys.<k>]` with `filer`) and BD-0005.1 checking the filer. BD-0068's "per-key declarer" open item is now closed by OR3-02.
- **P3 (W0-M0-a).** BD-0059's downstream list names only BD-0120 and BD-0184 as rule registrants in `xtask gate-record`. Add BD-0193.1, BD-0198, BD-0218 and BD-0297.
- **P4 (M1, M3).** BD-0099, BD-0294 and BD-0323 still run tests "as rules of `xtask plan-check`'s gate-decision check", which no bead builds. Retarget them to BD-0059's `xtask gate-record`, as BD-0198, BD-0218 and BD-0297 now do.
- **P5 (W0-M0-b).** `MoneyFault` is declared in both BD-0346 and BD-0012.3. Mark one as a quote, or import it (OR3-01).
- **P6 (M3).** `InterchangeId` is registered by BD-0143 but declared as `pub struct` in BD-0228. It needs one declarer.
- **P7 (M1-c, C-39).** BD-0082.1 should declare `FxPathCard` and `FxPathSeries` verbatim; BD-0191.1 imports them.
- **P8 (M1).** BD-0126.2 should state how a `DH-*@1` default is invoked from outside `frr-gym` (OR2-27). BD-0194.3's call path is HYPOTHESIS until then.
- **P9 (C-46).** `DelayVolumeFitRef` has no producer.
- **P10 (plan erratum F D-3).** §15.5 should add `MaxPlusRefusal::NotPeriodic` and `WorkBudgetExhausted`, and the `frr-maxplus` reason `PeriodicUnresolvedReason`.
- **P11 (plan §35.2).** `RegionId`'s home in `frr-kernel` is HYPOTHESIS; the fallback is `frr-core::key`.
- **P12 (BD-0014).** The `--gate-use` flag of BD-0221.1, and its restriction refusal, need registering under CV-6.
- **P13 (scope owning BDX-0021).** `enum UnresolvedReason { CapReached, NonPointValue, ReplayFault }` reuses the name the plan reserves for `frr-core`. Rename it, as D7 did with `CoverageGapReason`.
- **P14 (M1).** BD-0335's §30.10 mirror should name BD-0194.1 as the M2 declarer, in OR3-01 wording.
- **P15 (M4, MP).** BD-0244 (GATE-KERN-8), BD-0252 (GATE-YC-PARTNER) and BD-0255 (KILL-FA-2) append their own `[keys.*]` tables with their own `filer` to files created here.

## Open items (not fixed; fixing them would need invention)

- BD-0196 steps 5b (`rc320-cases`) and 7 (`washout-lost-lease`) are `cab_step`s that name no `frr` verb. The verbs are not in the plan, so BD-0014's verb table must supply them.
- BD-0195.1 names an `eval.compare` path that has no producer in this scope.
- The operator queue lists a label-drop warning for BD-0193.2. Its labels are identical to snapshot s4 (checked), and this scope edited descriptions only.

## Leftover sweep (focus item 4)

The sweep was scripted over all 97 issues. Tests without a failure meaning: none remain (BD-0224's tests 1–21 were the last). E2E steps running several verbs: BD-0224 step 5 and BD-0196 step 2 were fixed; none remain. Summary `bead` fields: every one names the bead that ships the script. BD-0182, BD-0182.3 and BD-0182.4 pointed at BD-0183 instead of BD-0183.2, and are fixed. Gate-bead e2e marked "Not applicable": none remain (BD-0184 and BD-0266 were fixed).

## Steady-state signal

- **(a) Material change, 36 beads:** BD-0182, .1, .2, .3, .4, BD-0184, BD-0191, BD-0191.1, BD-0192, BD-0193.1, BD-0193.2, BD-0194.1, BD-0194.3, BD-0196, BD-0197, BD-0198, BD-0216.1, BD-0218, BD-0219, BD-0219.3, BD-0220.2, BD-0220.3, BD-0221, BD-0221.1, BD-0224, BD-0266, BD-0274, BD-0275, BD-0279, BD-0280.2, BD-0281.1, BD-0282.2, BD-0295.1, BD-0296, BD-0297, BD-0318.1.
- **(b) Editorial only, 13 beads:** BD-0192.1, BD-0192.2, BD-0193, BD-0196.1, BD-0219.4, BD-0220, BD-0281, BD-0296.1, BD-0364.1, BD-0366, BD-0366.1, BD-0366.3, WP-37.
- **(c) Read and unchanged, 48 issues:** BD-0183, .1, .2, BD-0191.2, .3, .4, BD-0192.3, BD-0194, .2, .4, BD-0195, .1, .2, .3, BD-0196.2, .3, BD-0197.1, .2, .3, BD-0216, .2, .3, BD-0217, .1, .2, BD-0219.1, .2, BD-0220.1, BD-0279.1, .2, BD-0280, .1, BD-0281.2, BD-0282, .1, BD-0295, .2, BD-0296.2, BD-0318, .2, BD-0364, .2, BD-0366.2, WP-35, WP-38, WP-43, WP-44, WP-46. These were covered by the scripted sweeps (CV-13, CV-14, CV-15, failure meanings, summary bead, multi-verb, OR2-01) and targeted reads, not all read in full.
- **Judgment.** Most of this round's material changes came from conventions that were new this round: CV-9 with OR3-02, CV-13, CV-15, and OR3-01 to OR3-05. Only about eight were defects round 2 could have caught: the reversed `RegionId` hand-off, the plan-forbidden `UnresolvedReason` homonym, the missing budget outcome in `max_cycle_mean`, the nonexistent gate-decision check, the wrong gate-record tool owner, fixtures inside the live ledger, the two-verb step in BD-0224, and the wrong summary pointers. If conventions stay frozen, a fourth round in this scope would likely find a handful of material defects (about 3 to 6). They would sit mostly in the 50 issues covered by sweeps rather than full reads (the BD-0195 to BD-0197 children, BD-0216 and BD-0217, BD-0364 and BD-0366), plus follow-ups once P2 and P3 land in BD-0005.1 and BD-0059. It would find more than a handful only if another convention changes.
