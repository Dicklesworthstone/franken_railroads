# Polish round 4, scope M2-c (ms:M2 × WP-35, WP-37, WP-38, WP-43, WP-44, WP-45, WP-46)

**Actor:** `polish-r4-M2-c` · **Date:** 2026-11-29

**Scope:** the 97 issues listed under M2-c in `_partition.json`, plus the child BD-0191.5 created this round.

**Checks:** every mutation ran with `--lock-timeout 30000 --no-auto-flush --actor polish-r4-M2-c` and `RUST_LOG=error`. Each issue was re-read in br immediately before its update. After every batch, `br dep cycles` reported no cycles and `python3 -I planning/beads/check_tracker.py . --from-db` reported 0 errors and 0 warnings. The last run checked 1077 issues. Titles and `acceptance_criteria` fields are unchanged on every existing bead; I checked them against `.beads/issues.jsonl`, which was exported before this round's edits.

**Scratch:** everything went in `<scratchpad>/r4-M2-c/`, and every file there was written with the Write or Edit tool:
- read-only helpers: `tk.py` (show, edges, edge check, grep, reach) and `dchk.py`, which diffs a scratch description against the tracker before each update;
- one description file per updated bead;
- `notes.md`.

Nothing was deleted.

## Rule slips (disclosed)

1. **Mistyped edge.** I added BD-0191.5 → `frr-u6r.6` (BD-0110) [build] instead of BD-0111 (`frr-u6r.7`). BD-0110 was already in BD-0191.5's closure through BD-0191, so the closure did not change. I then added the intended edge to BD-0111 and put a comment on BD-0191.5. Removing the wrong edge is proposal P1.
2. **Shell redirects.** Before a context compaction, a few read-only commands contained `>/dev/null` or `2>/dev/null` redirects, and one held an empty no-op heredoc. None wrote a file. The brief forbids them outright, so I record them. Every later command used only pipes and `2>&1`.
3. **Dropped quote lines, now restored.** My first updates of 10 beads dropped the `> …` line under "## Acceptance criteria", which quotes the acceptance field. The beads were:
   - BD-0182, BD-0182.4;
   - BD-0191.1, BD-0191.2;
   - BD-0192, BD-0192.1;
   - BD-0193.2, BD-0195.1;
   - BD-0281.1, BD-0295.1.

   In BD-0192 the dropped line held a **FACT** label. My closing check against the JSONL export found the drops. I restored each line verbatim with a second update, and `dchk.py` showed that each diff was exactly that one line. A re-check of all 44 updated beads now shows no lost quote line, no lower epistemic-label count, and no title or acceptance change.

## Counts

| Item | Count |
|---|---|
| Existing descriptions revised | 44 of 97: 41 material, 3 editorial only (BD-0182, BD-0295, BD-0366) |
| Read in full and unchanged | 53 |
| Children created | 1: BD-0191.5 (`frr-h99.1.5`) |
| Blocking edges added | 32, each with `--metadata {"plan":"polish round 4","purpose","why"}`; 31 intended plus the slip edge. The child also has its parent-child link from `br create --parent` |
| Comments added | 2: BD-0191.5 (the slip edge) and BD-0366 (where A-04 went) |
| Titles, labels or acceptance fields changed | 0 |
| Description-line churn in scope | 221 of 7,376 old lines removed or replaced (3.0%); 362 lines added |

## 1. Assigned digest rows

| Row | Bead | Result |
|---|---|---|
| C-80 | BD-0219, BD-0220 | `frr infer --stack` became `frr infer run --stack joint --worlds generated --k 32`, BD-0052's owner-proposed `infer.run` row (HYPOTHESIS, OR2-35). BD-0220's `cab_step ×3` was split into steps 4a `pattern-balanced`, 4b `pattern-fleets-5mi` and 4c `pattern-fleets-20mi`. The denominator stays 9, and the `n_only_coupling` plant now fails at 4c |
| C-81 | BD-0221.1 | The callers line names BD-0243.2, BD-0245.2 and BD-0307.1 (M4), which call `syn_guard` (C-73). `--gate-use` is cited as part of BD-0052's `infer.query` row (HYPOTHESIS, OR2-35). The risk "C-73 open" was replaced by "settled" |
| C-82 | BD-0224 | **Applied in full.** Round 3 found only KILL-YC-5's key. Each of the six keys is now confirmed in its producer and cited by name: KILL-YC-1 `m2-eis-proportional-baseline` (BD-0189.4); KILL-YC-3 and KILL-YC-4 `m2-hold-01-form54` (BD-0189.3); KILL-INF-2 `<method>-<regime>-<lane>` (BD-0189.6); KILL-YC-5 `t-yc-14-neighbour-skill` (BDX-0014); KILL-EPI-5 `stream-<test>` (BD-0189.2) |
| C-83 | BD-0224 | BD-0224 appends its own `[keys.m2-exit-ledger]` table, with `filer = "BD-0224"`, to `GATE-EPI-7.toml` (Scope 6 and 8, step 9, step 13, test 20, checklist). It no longer calls the key "BDX-0019's declared key" |
| C-84 | BD-0274 | `filer = "BD-0252.3"` (the child that files GATE-YC-PARTNER) appears in Scope 6, step 7's predicate, the check keys and the downstream line |
| C-85 | BD-0366.2 | V1–V11 became V1–V12 |
| C-86 | BD-0295.1 | **Not applied: conditional on C-11**, which has not been applied. `UseScope` and `ReadSetRoot` keep their current text |
| A-04 (OR4-15) | BD-0366 → BD-0353 | **Carried by the child BD-0366.2**, as BD-0366.2 → BD-0353 [qualification]. Under OR4-10(c) an epic with children takes no use edge; its children carry it. BD-0366.2 is the bead whose 25 m fixture test must reproduce FX-KERN-18's authored values (8,344 and 6,430 kN·m). The BD-0366 and BD-0366.2 texts say so, and a comment on BD-0366 records it. If the operator wants A-04 literally on BD-0366, see P3 |
| C-116 | every e2e in scope with an `artifact_step` | 27 beads now state BD-0048's artifact-step shape (lists below). Children whose E2E section only points to the parent's script are covered by the parent (CV-11): BD-0196.1–.3, BD-0280 and BD-0280.1 |
| D-06 (M2-c open item) | BD-0196, BD-0196.1–.3, BD-0197 | BD-0196's steps 5b `rc320-cases` and 7 `washout-lost-lease` became `artifact_step`s over the children's reports. These steps named no `frr` verb, and inventing one would break the rules. BD-0197 step 4 `launch-arms` is an `artifact_step` over the study harness's launch report, and step 16 names `frr run until`. The launch-report evidence is marked HYPOTHESIS until a launch verb is registered |
| D-07 (M2-c open item) | BD-0195.1 | `eval.compare`'s ledger refusal is BD-0135.3's `compare(..)` constructor with RC-863, and the foil refusal is BD-0135.4's candidate-slot guard with RC-847. Direct [contract] edges go to BD-0135.3, BD-0135.4 and BDX-0010 (RC-863 is conversion-proposed). This bead fills the ledger and does not reimplement the check |

**C-116 lists.**
- **Canonical artifact-only sentence (16):** BD-0183.2, BD-0184, BD-0193.2, BD-0198, BD-0218, BD-0221, BD-0224, BD-0266, BD-0274, BD-0275, BD-0280.2, BD-0281.2, BD-0282.2, BD-0297, BD-0364.2 and BD-0366.2. BD-0366 repeats the sentence in its E2E pointer.
- **Mixed form (11):** BD-0192, BD-0196, BD-0197, BD-0216, BD-0216.2, BD-0217, BD-0219, BD-0220, BD-0221.1, BD-0279.2 and BD-0296. Each `cab_step` carries the §45.2 field list. Each `artifact_step` carries `ts_utc, run_id, script, step, object, digest, predicate, child_exit, verdict, duration_ms, alloc`, with the Cab-only fields set to `null`, never omitted.
- **BD-0266:** my closing coverage check found that the sweep had missed it. It was fixed in the last batch.

## 2. Rulings and follow-through

- **OR4-04: the BD-0191 child that produces the delay-volume fits.**
  - `br list` showed that no such child existed, so I created BD-0191.5 (`frr-h99.1.5`).
  - Title: "Meso-fitted delay-volume functions for continental v0: … DelayVolumeFitRef receipts (OR4-04)".
  - Labels: `childof:BD-0191, kind:task, ms:M2, seed:polish, wp:WP-37`.
  - Description: the full ELAB template, with a child acceptance field (OR1-22).
  - What it does: it fits convex delay-volume functions from T1 meso runs, only inside BD-0183.2's TA-2-admitted intervals and on its fitted and held-out world sets. The fits are written in BD-0182.4's `DelayVolumeFn` and `VolumePiece`, and each carries its fit uncertainty, addressed by BD-0012.1's `DelayVolumeFitRef`.
  - Hand-offs updated: BD-0182.4 (declares `DelayVolumeFn` and `VolumePiece`, HYPOTHESIS names, 4 tests), BD-0182, BD-0191, BD-0191.1, BD-0191.2 (samples the fit uncertainty), BD-0192 and BD-0192.1 (the `card-digests` step checks the card's `delay_volume` against the fits receipt), BD-0183.2 (lists BD-0191.5 as a reader), and WP-37 (bead map .1–.5).
- **BD-0224: C-83, OR4-06 and OR4-11.**
  - It appends `[keys.m2-exit-kill-judgment]` to each judged kill's key file (`kind = "Integrity"`, BD-0005's template).
  - Its standing-kill block lists all 41 §40.3.10 rows in register order, in BD-0176's M1 format. Each row is "CV-10 judgment here", "Cited" or "subject not yet built (first milestone Mn)".
  - KILL-SEC-2 is judged at M2 (`m2-exit-kill-judgment`).
  - New tests: 25 `m2_exit_standing_kills_complete` and 26 `m2_exit_kill_sec_2`. Test 20 was extended.
  - The e2e has 15 steps.
  - 18 direct [qualification] edges go to the producers the block cites (§3). BD-0224 has no children, so OR4-10(c) does not apply.
- **OR4-02 / A-02:** none of this scope's beads is on the A-02 list.
- **OR4-03 and OR4-04, type homes:**
  - `InterchangeId` in BD-0281.1 and BD-0191.1;
  - `DialectId` in BD-0295.1 and BD-0295;
  - `DelayVolumeFitRef` in BD-0191.1 and BD-0191.5.

  Each now cites BD-0012.1's `frr-core::key` (home HYPOTHESIS), reached without a new edge (OR4-09).
- **OR4-08:** RC-422 was respelled in BD-0217 (seven places). RC-863, RC-847, RC-525 and RC-241 appear as `RC-nnn` in every bead I touched. No RC number was invented.
- **OR4-09 and OR4-10:** no edge added this round targets a BD-0012, BD-0013, BD-0015 or BD-0019 foundation declarer, and none is an epic use edge.
- **OR3-07 (BD-0184 → BD-0120 removed by the operator):** BD-0184's text now says the edge is gone and why.
- **Rules 13/23 and 34:** every new edge was checked with `tk.py check` for an existing edge, reach, cycles, milestone order and new rule-34 root closures. No new edge has its source in a dated filer's closure: BD-0274, BD-0275 and the rule-34 roots were checked. BD-0274 and BD-0275 gained no edges; their cutoff reads stay "read at its cutoff, not waited for".

## 3. Edges added (32; format: dependent → target (milestone) [purpose])

**BD-0224 (`frr-ds0.1`) → (18, all [qualification], CV-13 and OR4-11; each target was already reached through BD-0176):**

| Target (milestone) | What BD-0224 reads from it |
|---|---|
| BD-0071 (M1) | KILL-EPI-1 record; GATE-EPI-1 walls for KILL-SEC-2 |
| BD-0125 (M1) | KILL-AUTH-MATRIX record |
| BD-0134 (M1) | GATE-GYM-CENSUS `t-gym-1`; `native-projection` for KILL-SEC-2 |
| BD-0168 (M1) | KILL-EPI-3, KILL-RT-1 and KILL-RT-2 records |
| BD-0153.1 (M1) | `IdentifiabilityReport` for KILL-EPI-2 |
| BD-0157 (M1) | counterexample-suite receipt for KILL-EPI-2 |
| BD-0149 (M1) | DecisionCards for KILL-EPI-4 and KILL-CREW-FATIGUE |
| BD-0035 (M0) | xwalk record for KILL-EPI-6 |
| BD-0038 (M0) | LineageReport for KILL-NET-2 |
| BD-0065.2 (M0) | KILL-GEN-1 and KILL-GEN-2 receipts |
| BD-0119 (M1) | GATE-KERN-3 records for KILL-KERN-TASKS |
| BD-0120 (M1) | GATE-KERN-1 and GATE-KERN-2 records for KILL-KERN-TASKS |
| BD-0061 (M0) | CI-rule receipts for KILL-KERN-FSDEP and KILL-MAT-2 |
| BD-0062 (M0) | GATE-FSIM-RECONV for KILL-KERN-FSDEP and KILL-MAT-5 |
| BD-0210 (M2) | BD-0210.1's PO-FA-1 receipt for KILL-FA-3 |
| BD-0089 (M1) | AuditReceipt denominators for KILL-REG-1 |
| BD-0081.1 (M1) | KILL-SUITE-2 evaluations in its GATE-SUITE-3 records |
| BD-0099 (M1) | the KILL-SUITE-2 evaluation in its GATE-SUITE-4 record |

**OR4-04 family:**
- BD-0191.5 → BD-0191.1 (M2) [build]: fits are made per region of the card partition and regime mapping.
- BD-0191.5 → BD-0183 (M2) [qualification]: fits only inside BD-0183.2's TA-2-admitted intervals.
- BD-0191.5 → BD-0182.4 (M2) [contract]: `DelayVolumeFn` and `VolumePiece`.
- BD-0191.5 → BD-0111 (M1) [build]: the fitting runs drive T1 meso through BD-0111's kernel.
- BD-0191.5 → BD-0110 (M1) [build]: **slip**; see P1.
- BD-0191.2 → BD-0191.5 (M2) [build]: each world samples the fit uncertainty.
- BD-0192.1 → BD-0191.5 (M2) [qualification]: the `card-digests` step checks against the fits receipt.

**Other CV-13 edges:**
- BD-0193.2 → BD-0057 (M0) [contract]: the M0 spike digest that step 1 refuses (found by fresh reading).
- BD-0195.1 → BD-0135.3 (M1) [contract]: `compare(..)` and RC-863 (D-07).
- BD-0195.1 → BD-0135.4 (M1) [contract]: the candidate-slot guard and RC-847 (D-07).
- BD-0195.1 → BDX-0010 (M0) [contract]: test 2 asserts the conversion-proposed RC-863.
- BD-0366.2 → BD-0353 (M1) [qualification]: A-04; see §1.
- BD-0366.1 → BD-0178 (M1) [contract]: `SurfaceError` and `GeneratorReceipt` from `frr-assets::physics`. Round 3's text said BD-0178 was "reached through the WP-45 chain", but no path reached it (found by fresh reading).
- BD-0366.3 → BD-0178 (M1) [build]: the generator lives in the `frr-fatigue` crate and emits `frr-assets::physics` receipt types (same finding).

## 4. Label drops

`_label_drops.md` has no M2-c section, so there was nothing to rule, move or restore from it. The one label that this round's own edits dropped (BD-0192's FACT) was restored; see rule slip 3.

## 5. Hand-off audit of round-3 edges

There are 70 blocking edges from beads in scope whose metadata says `polish round 3`: 46 contract, 18 qualification and 6 build, held by 26 dependents. Round 3's log listed 71; OR3-07 removed BD-0184 → BD-0120. The four checks:
- **Exact names.** Each dependent's text names its producer and uses the producer's type, file, key, verb or code names. A scripted re-check confirmed that the key is named in every case.
- **Milestones.** Every producer's milestone is at or before its consumer's.
- **The edge's `why`.** Each `why` matches the description.
- **Rules 13/23 and 34.** None breaks rule 13/23 (BD-0274 and BD-0275 hold no round-3 edge into their cutoff reads) or rule 34.

None needs removal. The audit did find two older (round-2) edges with a stale `why` (P2).

## 6. Changes by bead (key, ID, what, why)

Material:
| Key | ID | What | Why |
|---|---|---|---|
| WP-37 | frr-h99 | Bead map lists BD-0191.1–.5. Round-4 dependencies. The verb risk was rewritten: `net.query` and `run.batch` are registered | OR4-04; the stale verb text was found by fresh reading |
| BD-0182.4 | frr-hn8.1.4 | Declares `DelayVolumeFn` and `VolumePiece` as the OD-assignment input type (names HYPOTHESIS); 4 tests | OR4-04 |
| BD-0183.2 | frr-hn8.2.2 | The receipt names the fitted and held-out world-set digests. Step 6 is the library query's artifact report, no longer conditional. Readers list includes BD-0191.5. C-116 | Fresh reading (conditional step); OR4-04; C-116 |
| BD-0184 | frr-hn8.3 | Stale BD-0120 bullet replaced (OR3-07 removed the edge). C-116 | Fresh reading; C-116 |
| BD-0191 | frr-h99.1 | Child BD-0191.5 added to the children, counts, checklist (.1–.5), close evidence and risks | OR4-04 |
| BD-0191.1 | frr-h99.1.1 | `InterchangeId` and `DelayVolumeFitRef` are BD-0012.1's (OR4-09, no edge) | OR4-03, OR4-04 |
| BD-0191.2 | frr-h99.1.2 | Samples BD-0191.5's fit uncertainty (new edge) | OR4-04 |
| BD-0191.5 | frr-h99.1.5 | **New child** (§2) | OR4-04 |
| BD-0192 | frr-h99.2 | Step 1's predicate checks the fits receipt. `net.query` registered (OR2-35). Mixed C-116 sentence. Risk updated | OR4-04; fresh reading (stale verb risk); C-116 |
| BD-0192.1 | frr-h99.2.1 | Test 11 checks the card's `delay_volume` against the fits receipt (new edge); scope line | OR4-04 |
| BD-0193.2 | frr-h99.3.2 | Edge and text for BD-0057. Step 5 reads BD-0192's logged screen output by its `digest` field. Checklist "three planted runs". `claim.get` risk resolved (artifact-only). C-116 | Fresh reading; C-116 |
| BD-0195.1 | frr-xqs.2.1 | Producers named, 3 edges | D-07, CV-13 |
| BD-0196 | frr-xqs.3 | Steps 5b and 7 are `artifact_step`s. Mixed C-116 | D-06; C-116 |
| BD-0196.1, .2, .3 | frr-xqs.3.1, .3.2, .3.3 | E2E pointers say which parent steps are artifact steps over this child's report | D-06 |
| BD-0197 | frr-xqs.4 | Step 4 is an `artifact_step` over the launch report; step 16 is `frr run until`; RC-863 and RC-525 citations; dependency lines; HYPOTHESIS risk. Mixed C-116 | D-06; fresh reading (steps 4 and 16); OR4-08; C-116 |
| BD-0198 | frr-xqs.5 | C-116. Checklist "three planted negative runs" (was two) | C-116; fresh reading (count) |
| BD-0216 | frr-ugx.1 | Mixed C-116. The steps other than the two world builds are `artifact_step`s | C-116 |
| BD-0216.2 | frr-ugx.1.2 | Mixed C-116. Artifact-step objects, and the re-verified world, CheckReceipt and ReplayReceipt digests | C-116 |
| BD-0217 | frr-ugx.2 | Mixed C-116. RC-422 respelled in 7 places | C-116; OR4-08 |
| BD-0218 | frr-ugx.3 | C-116, with steps 1–4's object and predicate. "Three planted negative runs" | C-116; fresh reading (count) |
| BD-0219 | frr-l7h.1 | `frr infer run --stack joint …` with verb provenance. Mixed C-116. HYPOTHESIS risk | C-80; C-116 |
| BD-0220 | frr-l7h.2 | `frr infer run`; steps 4a–4c; plant at 4c. Mixed C-116. Risk | C-80; C-116 |
| BD-0221 | frr-l7h.3 | C-116 with objects for steps 1, 5 and 6. "Three planted negative runs" | C-116; fresh reading (count) |
| BD-0221.1 | frr-l7h.3.1 | Callers BD-0243.2, BD-0245.2 and BD-0307.1. `--gate-use` provenance. C-73 settled. Mixed C-116 | C-81; fresh reading (settled risk); C-116 |
| BD-0224 | frr-ds0.1 | §2: keys, 41-row standing block, KILL-SEC-2, tests 20/25/26, 15-step e2e, 18 edges. C-116 | C-82, C-83, OR4-06, OR4-11, C-116 |
| BD-0266 | frr-hn8.4 | C-116 sentence and the step objects | C-116 (sweep gap) |
| BD-0274 | frr-ds0.2 | `filer = "BD-0252.3"` in 3 places, plus the downstream line. C-116 | C-84; C-116 |
| BD-0275 | frr-ds0.3 | BD-0255 records a lift only as the event `kill-fa-2-lifted`; it files no KILL-FA-2 key table, so this bead is the key file's only filer. The fix runs through Scope 6, step 7, the check keys and events, test 12 and the downstream line. C-116 | Fresh reading: the old "BD-0255 appends its own lift table" was false |
| BD-0279.2 | frr-hn8.5.2 | Round 2's library fallback for step 3 retired. `run.batch` is registered (owner BD-0165, M1), reached through BD-0176. Step 3 is `frr run batch` per class. Mixed C-116 | Fresh reading; C-116 |
| BD-0280.2 | frr-hn8.6.2 | C-116 replaces the old "§45.2 fields" sentence; `alloc` filled | C-116 |
| BD-0281.1 | frr-h99.4.1 | `InterchangeId` is BD-0012.1's; the round-3 declarer proposal resolved | OR4-03, OR4-04 |
| BD-0281.2 | frr-h99.4.2 | C-116; region digest and labels carried in reports | C-116 |
| BD-0282.2 | frr-h99.5.2 | C-116. New line "Inherited from BD-0282: BD-0057 … and BD-0191" | C-116; fresh reading |
| BD-0295.1 | frr-h99.6.1 | `DialectId` is BD-0012.1's. Stale BD-0250.3 proposal replaced by "resolved" | OR4-04; fresh reading |
| BD-0296 | frr-xqs.6 | Mixed C-116; `world_digest` on Cab steps; objects for steps 1 and 6–8 | C-116 |
| BD-0297 | frr-xqs.7 | C-116. "Three planted negative runs" | C-116; fresh reading (count) |
| BD-0364.2 | frr-hn8.7.2 | C-116 sentence | C-116 |
| BD-0366.1 | frr-481.7.1 | BD-0178 [contract] edge and text | Fresh reading (CV-13) |
| BD-0366.2 | frr-481.7.3 | FX-KERN-18's authored values; BD-0353 dependency; V1–V12. C-116 (`refusal_code` in steps 2 and 5 is a receipt field) | A-04; C-85; C-116 |
| BD-0366.3 | frr-481.7.2 | BD-0178 [build] edge and text | Fresh reading (CV-13) |

Editorial only:
| Key | ID | What | Why |
|---|---|---|---|
| BD-0182 | frr-hn8.1 | Mirrors BD-0182.4's new types (scope bullet, out-of-scope, downstream, HYPOTHESIS risk) | OR4-04 |
| BD-0295 | frr-h99.6 | Owner-gap risk marked closed; `DialectId` note | Stale proposal text; OR4-04 |
| BD-0366 | frr-481.7 | Children list, oracle, dependencies "through the children, each with its own direct edge", C-116 pointer, BD-0353 stale-text risk | Mirrors the children's edges |

**Read in full and left unchanged (53).** Two notes on beads checked closely:
- BD-0219.4's "frr study run (HYPOTHESIS verb name)" is still correct.
- BD-0220.1's "steps 2–4" still covers 4a–4c.
- BD-0197.1's test 2 does not name RC-863. That is consistent, because naming it would make the child an asserter that needs a BDX-0010 edge.

## 7. Proposals (for the operator or the named scope)

- **P1 (operator):** remove BD-0191.5 → BD-0110 (`frr-h99.1.5 → frr-u6r.6`), my slip edge. The intended BD-0191.5 → BD-0111 edge exists.
- **P2 (operator):** BD-0274 → BD-0053 and BD-0275 → BD-0053 (round 2, OR2-08) say "its e2e logs `cab_step`s". Both scripts are artifact-only (CV-15). Re-add them with a correct `why`, or drop them if they are no longer use edges.
- **P3 (operator):** A-04 is on BD-0366.2, not on the epic BD-0366, under OR4-10(c). Move it if the ruling was meant literally.
- **P4 (M1-d):** BD-0353 still says "BD-0366 has no edge to this bead yet". The edge now runs from BD-0366.2.
- **P5 (M1):** BD-0178's downstream list lacks BD-0366.1 and BD-0366.3.
- **P6 (W0-M0-a):** BD-0052's `net.query` row lists BD-0193.2 as a requester, but BD-0193.2's script is artifact-only and never runs it.
- **P7 (W0-M0-b):** BDX-0010's row 863 `contexts` should list BD-0195.1, which now has a direct edge.
- **P8 (W0-M0-b, M1):** BD-0012.1's `DelayVolumeFitRef` comment ("BD-0191's fitting child at M2") and BD-0142's line 86 could name BD-0191.5.
- **P9 (M4):** BD-0243.2, BD-0245.2 and BD-0307.1 name `syn_guard` but reach BD-0221.1 only through BD-0221. Whether they need CV-13 direct edges is M4's call.
- **P10 (M1-d):** check that BD-0176 does not also judge KILL-GYM-CENSUS, which BD-0224 cites.
- **P11 (M1-a):** C-28 is not applied in BD-0126.2, so BD-0194.3's HYPOTHESIS stays.
- **P12 (operator):** compare the OR4-11 standing-kill block format across exit reviews (BD-0176, BD-0224, BD-0242, BD-0249, BD-0256, BD-0263).
- C-86 remains conditional on C-11.

## 8. Steady-state signal

- **(a) material: 41** existing beads, plus the new child. Of these, **12 findings came from fresh reading** (the BD-0178 edges for BD-0366.1/.3; BD-0275's false lift table; BD-0193.2's missing BD-0057 edge; stale verb text in BD-0192, WP-37 and BD-0193.2; BD-0184's stale BD-0120 bullet; BD-0183.2's conditional step 6; BD-0197's steps 4 and 16; plant counts in BD-0198, BD-0297, BD-0218 and BD-0221; stale proposal text in BD-0295.1; BD-0279.2's retired fallback; BD-0282.2's inherited BD-0057; BD-0221.1's settled C-73). The rest applied digest rows, OR4 rulings or the C-116 sweep.
- **(b) editorial only: 3.**
- **(c) read in full and unchanged: 53.**
- Churn was 3.0% of description lines, against round 3's 7.8% across all scopes.
- **Fifth round:** not needed in full for M2-c. The fresh findings were mostly stale hand-off and cross-reference claims, such as a "reached through" claim with no path behind it, a filer claim that was false, or an outdated count, rather than new design gaps. A narrow pass is enough: the operator's edge actions (P1–P3) and the cross-scope text fixes (P4–P12).
