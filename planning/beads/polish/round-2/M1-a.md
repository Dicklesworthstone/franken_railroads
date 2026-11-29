# Polish round 2 — scope M1-a

Scope: the 78 `ms:M1` issues in WP-07, WP-16, WP-17, WP-24, WP-32 and WP-45 (`_partition.json`, "M1-a"), plus the child created here (BDX-0030.1). Actor `polish-r2-M1-a`; every mutation used `--lock-timeout 30000 --no-auto-flush`. After each batch, `br dep cycles` reported no cycles and `check_tracker.py --from-db` reported 0 errors and 0 warnings (last run: 1062 issues).

**Round size: large.** 27 descriptions revised, 1 child created, 0 edges added, 12 comments, 3 child acceptance fields corrected (OR1-22). No plan-bead title or acceptance field was changed. Every epistemic label was kept, and no RC number was invented.

## Untouched issues (round 1 did not reach them)

| Key | Tracker | Change | Why |
|---|---|---|---|
| BD-0085.1 | frr-hxt.1.1 | Full rewrite. It now declares the shared key vocabulary in `frr_micro::table::key`: `AdhesionClass`, `EntryState`, `ExitState`, `TableKey`, `MovementMilestone`, `UnitRole`, `BoundUse` and `TonnageRatingRow`, verbatim from §15.3 and §15.13. Also: `RawRun`/`RawBound` output (HYPOTHESIS); `TonnageRatingRow` fields corrected to the plan's `Vec<u64>` and `Option<u64>`; 16 named tests, each with input, expectation and failure meaning; three mutants; CV-7 receipt; the rule-34 note (in BD-0331/0332's closure, so never an edge to BD-0305); the E2E line explained (BD-0085.3 ships it, CV-11) | Type-home defect: the producer used types declared in BD-0085.3, which depends on this bead. The tests were names only |
| BD-0086 | frr-hxt.2 | Full rewrite: 20 named tests; 6 mutant steps; a test-local reference bound evaluator; delayed-entry vectors exported as data; e2e reduced to 9 `artifact_step`s with denominator 9 | E2E step 3 packed four `frr` verbs into one `cab_step`, ran on BD-0111's kernel (no edge) and fell back to a flagged substitution. That breaks CV-8 and is a missing-producer hand-off. The world-level restriction case belongs to BD-0111.5 and BD-0114 |
| BD-0336 | frr-hxt.6 | Full rewrite. A test-local `balance_report` replaces the proposed `frr-micro::energy::balance_check` stub. Added registered discriminating failures for both mutants, the DR case 6 receipt on both ISAs, and BD-0348 (GATE-HARN-7) as the M1 consumer. Arithmetic shown: G = 100 J, tolerance 1.0001 J | The stub would have given `frr-micro::energy` two owners (BD-0264.1 owns it at M2). GATE-HARN-7's eligibility rules (both ISAs, `Killed` with the registered failure) were not reflected |
| BD-0337 | frr-hxt.7 | Full rewrite. This bead now files the fixture-world manifest `worlds.json`, which BD-0162.5's [build] edge reads. Added the at-grade tangent green control (plan FX-KERN-14), the grade-force bound from the profile's `error_ppm`, the mutant's registered failures, the DR case 7 receipt on both ISAs, and the rule-34 note (outside all six loop closures, rechecked) | BD-0162.5 depends on this bead for "shared fixture worlds", which the text did not produce. GATE-HARN-7 eligibility was missing |

## Round-1 rulings and conversion comments folded

| Key | Tracker | Change | Ruling |
|---|---|---|---|
| BDX-0030 | frr-49y.12 | 16 edits. Desk ownership: all `Agent(0)`, with F-02 as BD-0135.4's Foil artifact whose `PolicyEntry`s equal `default_heuristics`. The OR1-C09 readings must be stated by BD-0273's record. The loader is the library `xtask rule34-tracker`, reused by BD-0331's test 5. The vacuity known answer is split by variant. Added mutants `f02-entry-swapped` (test 4), `four-atom-scorer` (test 11) and `stale-vacuity-receipt` (test 14), a hand-off names paragraph, and a closure recount (201/254/255; counts drift with concurrent edges). OR2-01 sentence | OR1-C08, OR1-C09, CX-x6-01…03 |
| BDX-0030.1 | frr-49y.12.1 (new) | Child `-t test -p 0`, labels `kind:test,seed:polish,childof:BDX-0030,wp:WP-32,ms:M1`. It runs the mini's run-based vacuity check on BD-0273's micro configuration (F-01 fails, F-02 meets). 8 unit tests; e2e `e2e/m1_task_mini_vacuity.sh` with 7 artifact steps, `bead: BDX-0030.1` and 3 planted runs. The mini row is registered only after its receipt passes. No edges of its own | OR1-C09 |
| BD-0169.1 | frr-49y.1.1 | Full rewrite: consumes BDX-0030. It keeps the stage bindings (with the NonStage rows), the registered-row binding, F-02 in slot 0 and the full-variant vacuity run. Tests 1–6; E2E is N/A (BD-0169.5 exercises it). **Acceptance corrected** (OR1-22) to match | CX-x6-01 |
| BD-0271 | frr-49y.9 | 15 edits. Slot 0 of BDX-0030's programs. The mini membership test reads the filed menus. The markup and time-to-place must equal BD-0273's frozen values. Dependencies BDX-0030 and BD-0273 [contract] are named. New tests 17 `desks_match_task_program` and 18 `frozen_constants_match_freeze`. The freeze-order risk is closed | CX-x6-03, OR1-14 |
| BD-0331 | frr-49y.10 | 9 edits. BDX-0030 is the task-program producer. Test 5 roots include BDX-0030. Test 14 rewritten, with mutants `scorer-digest-swapped` and `unregistered-task`. Step 3 runs `t:shortline-e2e-mini@<digest>` with slot 0 bound to the candidate. The hand-off risk is closed. OR2-01 sentence | CX-x6-02, OR2-01 |
| BD-0332 | frr-49y.11 | 11 edits. Rule-34 paragraph (BDX-0030, BDX-0030.1, 255). Verdict condition (e) requires the registered mini row's scorer to equal the receipt's. New test 11 `task_row_cited` (placed after test 10). The e2e step cites the task-row digest. Tests 1–11. OR2-01 sentence | CX-x6-02, OR2-01 |
| BD-0169 | frr-49y.1 | 7 edits: BD-0169.1's scope line, the S-6 invariant (Agent(0), slot 0), the child-edge note, the child test list, the e2e `bead: BD-0169.5`, the registered TaskIds, and the task-program-placement risk closed (BD-0032 is reached by two paths) | OR1-10, OR1-C08, CV-11 |
| BD-0169.5 | frr-49y.1.5 | 7 edits: ownership is Agent(0) with F-02 in slot 0; step 1 opens BDX-0030's registered full row; `bead: BD-0169.5`; the planted `unowned_treasury` run is defined. **Acceptance corrected** (OR1-22): 15/15 steps (was 13/13), the registered row and slot binding, and the summary bead | OR1-C08, CV-11 |
| WP-32 | frr-49y | Bead map adds BDX-0030 and BDX-0030.1. The task-program risk is closed, and the remaining OR1-C09 item is stated | OR1-10, OR1-C09 |
| BD-0091 | frr-rv4.5 | 7 edits. The record waits for BD-0162 and BD-0157 and cites them by digest. Dependencies list both [qualification]. New test 7 `ptc_cites_fieldbook_and_yardcheck`. New e2e step 5; denominator 4 → 5; CV-8 sentence. Checklist and check-key text updated | OR1-13 (edges applied by the operator) |
| BD-0175 | frr-49y.7 | 7 edits. GATE-PLAN-4's "checker receipts" are BD-0099's three records, cited by digest. Dependency BD-0099 [qualification]. New test 12 `plan4_cites_checker_records`. E2E step 7 predicate extended. Tests 1–12 in the checklist and close evidence | OR1-08 (edge applied by the operator) |

## CV-11 (summary `bead` and receipt folder name the child that ships the script)

| Key | Tracker | Change |
|---|---|---|
| BD-0087, BD-0087.2 | frr-rv4.1, frr-rv4.1.2 | `bead: BD-0087` → `BD-0087.2` |
| BD-0290, BD-0290.3 | frr-880.5, frr-880.5.3 | `BD-0290` → `BD-0290.3` |
| BD-0170, BD-0170.5 | frr-49y.2, frr-49y.2.5 | `BD-0170` → `BD-0170.5` |
| BD-0085.3 | frr-hxt.1.3 | Summary `BD-0085` → `bead: BD-0085.3`; manifest and e2e receipts moved to `docs/delivery/receipts/BD-0085.3/`. Also re-exports BD-0085.1's key vocabulary, adds `MicroVariant` (plan 6200), lists named tests in the checklist, and the acceptance quote now equals the field. **Acceptance corrected** (OR1-22): it names the vocabulary's home, the RC-525/540 refusals, 7 of 7 steps and the summary bead |
| BD-0085 | frr-hxt.1 | Child summary updated for the type home; manifest receipt path is BD-0085.3's; the E2E line names the shipping child |

BD-0126, BD-0175 and BD-0331 were checked: the parent ships its own script, so `bead:` naming the parent is correct.

## Hand-off and sense fixes

| Key | Tracker | Change | Why |
|---|---|---|---|
| BD-0172 | frr-49y.4 | Rows 3, 4, 5 and 9 split into 3a/3b, 4a/4b, 5a/5b and 9a/9b, so that each `cab_step` runs one `frr` verb (denominator 18 → 22; references updated). Step 3 opens BDX-0030's registered full row with slot 0 bound per arm. New risk item: the battery's task identity (x6 defect 9) | CV-8; BDX-0030 is in its closure (via BD-0271) |
| BD-0171 | frr-49y.3 | "BD-0172's step 9" → steps 9a and 9b | Follows the split |
| BD-0331.1 | frr-49y.10.1 | `loop-parser-free` forbids the `frr-net` crate for the loop roots. New test 11 `loop_rule_planted_frr_net_edge_fails`. Tests 1–11 | OR2-01 (coordinator instruction) |
| BD-0085.2, WP-16 | frr-hxt.1.2, frr-hxt | `frr-net::schema` → the `frr-net-schema` crate, re-exported as `frr_net::schema`; `frr-micro` never depends on `frr-net` (it is in the loop closure) | OR2-01 |

Audit run (read-only): for every in-scope issue, the producers named in Dependencies are in its br closure, apart from the rule-34 negatives and epic lists. All `[CX-…]` ruling comments on in-scope issues are reflected in the descriptions.

## Proposals (out of scope or needing the operator)

1. **BD-0273** (frr-x0j.7, WP-15). Its resolution record should state OR1-C09's two readings (the full inherited requirement set compiles on the mini; non-enumerated DP kinds are fixed through the mask), the markup value and the time-to-place definition. BD-0331's test 14, BD-0271's test 18 and BDX-0030.1 wait on them.
2. **Edge BDX-0021 → BDX-0030 [contract]** (frr-x0j.14, WP-15, M1): the oracle's `MiniOracleReceipt.scorer_digest` must equal the registered mini row's scorer. Checked with `addok`: no cycle, no milestone violation, no rule-34 hit.
3. **BD-0135.4** (frr-wab.1.4, WP-25): state that F-02's manifest has 12 `PolicyEntry`s equal to the `DH-*@1` digests in `default_heuristics`, and confirm F-01's mask mapping.
4. **BD-0136** (frr-wab.2): its text names BD-0169.1 as the value-spec consumer; it should name BDX-0030.
5. **BD-0169.1**'s edges to BD-0135, BD-0136 and BD-0273 are now redundant (all reached through BDX-0030). Removal is for the operator; this scope may not remove edges.
6. **BD-0172's battery task identity** (x6 defect 9): decide whether the one-year episodes open under a registered one-year row or under the full row with a declared episode cutoff.
7. **BD-0108.2** (frr-u6r.4.2, WP-22): run its grant and release bound consumer against BD-0086's `tests/fixtures/delayed_entry.json`, so the kernel measures bounds as the reference evaluator does.
8. **BD-0162.5** (frr-xgr.2.5, WP-30): cite BD-0337's `fx_kern_14/worlds.json` manifest as the shared fixture worlds its [build] edge stands for.
9. **`UnitRestriction`** is declared in both BD-0108.1 and BD-0111.5 (`frr-kernel`); one declaring bead should own it.
10. **BD-0227.2** (M3) may cite BDX-0030.1's receipt.

## Incident (scratch files)

Before OR2-02 reached this agent, it wrote three helper files in the **shared scratchpad root** that already existed there and that other agents had used: `clos.py`, `chk.py` and `audit.py`. They were overwritten, not created. The transcripts of agents a5b6970dc1cb6007f, a6f8e5a3ce3b5cd75, a8cf6aeb22d46f92c, aa676e6809a1fa147 (chk.py), a03e4974a7cff198b (audit.py) and several others (clos.py) reference those paths. Their earlier contents are not recoverable from this agent's context, and to avoid a second overwrite they were not touched again. The owners should regenerate them. Since OR2-02, this agent's scratch is only in `<scratchpad>/r2-M1-a/`. Earlier scratch files of this agent (`sub.py`, `d_*.md`, `e_*.json`) remain in the root, because nothing may be deleted.
