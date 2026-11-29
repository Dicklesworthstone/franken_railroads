# Polish round 2: M5-M6-MP-b

Scope: the 64 issues with `ms:M5`, `ms:M6` or `ms:MP` and `wp:` WP-59, WP-61, WP-62, WP-63, WP-64 or WP-65 (`_partition.json`). Actor `polish-r2-M5-M6-MP-b`. Every mutation used `--lock-timeout 30000 --no-auto-flush`.

## Totals

- Descriptions revised: 38.
- Children created: 0.
- Edges added: 2.
- Comments added: 8, all `[polish r2]`.
- Plan-bead titles and `acceptance_criteria` fields: untouched. Criteria added in this round went into the description checklists. No child or BDX `acceptance_criteria` field was changed.
- Checks after every batch: `br dep cycles` reported no cycles, and `check_tracker.py --from-db` reported 0 errors and 0 warnings. The final run checked 1062 issues.

## Order of work

1. **Untouched issues.** BD-0312, BD-0312.1, BD-0312.2, BD-0313.1 and BD-0313.2, done in batch 1.
2. **Round-1 rulings.** OR1-C01, C02, C03, C05, C06, C07 (the BD-0251.2 half), C10 (recorded only) and C12; CV-10 at both exits; the comment-only rulings folded in.
3. **Hand-off audit.** Exact producer names, use files and missing edges.
4. **Sense, granularity and labels.**

## Changes

### Batch 1: WP-61, the MXN certification branch

| Key | Tracker | What changed | Why |
|---|---|---|---|
| BD-0312 | frr-58b.2 | Removed the `children.json` pointer. Named the parent integration test `it_one_book_per_entity` and the mutant `shared-book-across-entities`. The E2E section now points at BD-0313.3's script. Added CV-7 receipts. | Untouched in round 1. The r1 comment held the test name. |
| BD-0312.1 | frr-58b.2.1 | Tests 1–5 with failure meanings (folded from the r1 comment). Mutant `back-post-prior-period`. CV-7 receipt `-topology.json`. Named BD-0311's dated record as the source of the first open period. | Untouched; comment-only failure meanings (OR1-C12). |
| BD-0312.2 | frr-58b.2.2 | Tests 1–4 with failure meanings, mutant `default-rate-convert`, CV-7 receipt `-chart_import.json`. | Same. |
| BD-0313 | frr-58b.3 | Removed the `children.json` pointer. | Pointer to a file no reader has. |
| BD-0313.1 | frr-58b.3.1 | Tests 1–5 with failure meanings, mutant `mx-on-prior-pin`, CV-7 receipt `-candidate_pin.json`. | Untouched; OR1-C12. |
| BD-0313.2 | frr-58b.3.2 | Tests 1–5 with failure meanings. MissingRate cites code 261 (BDX-0010, HYPOTHESIS). Mutants `previous-day-rate` and `fx-as-statement-line`. CV-7 receipt `-fx_receipts.json`. | Untouched; a CV-6 placeholder had become a numbered BDX-0010 row. |
| BD-0313.3 | frr-58b.3.3 | Step 7's CV-6 placeholder became code 261 (BDX-0010; HYPOTHESIS). | Same row. |
| BD-0255 | frr-58b.1 | Fixed the uses paragraph: the M5 exit writes `uses/M5-exit/GATE-FA-3.md`, and BD-0315 registers no use. The old `uses/BD-0315/GATE-FA-3.md` named a file no bead writes. Added the receipt-eligibility rule (the GATE-FA-3 registry row refuses `NonAuthoritative` receipts) and test 9 `non_authoritative_receipt_refused`. Acceptance and close evidence now cite tests 1–9. | B-gauge-gov proposal; folded the r1 path comment. |

### Batch 2: WP-62, the M5 analytical MXN close

| Key | Tracker | What changed | Why |
|---|---|---|---|
| BD-0315 | frr-5p9.2 | The GATE-FA-3 state is cited as status, without an edge or a use file, and the `NonAuthoritative` refusal is cross-referenced. Summary bead BD-0315 → BD-0315.2. CV-7 receipt paths added. | ID-54; CV-11; CV-7. |
| BD-0315.1 | frr-5p9.2.1 | CV-7 receipt `-close_record.json`; the status block registers no use. | CV-7. |
| BD-0315.2 | frr-5p9.2.2 | Steps 2–4 name their verbs: `frr run until`, `frr econ cost` (HYPOTHESIS: which `econ.*` verb prices an episode is for D7 §22.11 to fix) and `frr ledger project`. Step 7 (evaluator probe) is now an `artifact_step` over BD-0320's report, because the evaluator is not an `frr` verb. Summary bead → BD-0315.2. | CV-8 (OR1-C02); CV-11 (OR1-C01). |

### Batch 3: WP-62 and WP-65, the exits

**BD-0256 (frr-5p9.1), M5 exit review.**
- **CV-10.** Added dated `m5-exit-kill-judgment` records for the four kills with no register filer that this exit judges: KILL-HARN-1, KILL-ARENA-VACUOUS, KILL-ARENA-TV and KILL-REG-1 (BD-0208.2 names every exit as KILL-REG-1's judge). Each kill gets its `uses/M5-exit/<KILL-ID>.md` and, if fired, `events/<date>-<kill-id>-fired.md`; this replaces the old `kill-<slug>-fired` naming. Repeats go to `_repeats.log` (OR1-18). KILL-REG-1 is judged per jurisdiction, and the review records its disposition only (OR1-C10).
- **Use files.** Listed every use the review writes, each citing its filer's exact CV-9 key:
  - the ten WP-67 gates;
  - the seven WP-67 kills;
  - GATE-AUTH-4, GATE-FA-3, KILL-FA-2 (`month-12`) and KILL-AUTH-SHADOW (`month18`);
  - GATE-EPI-7, GATE-HARN-2, GATE-HARN-4 and OD-03;
  - the four CV-10 kills.
  This is the L-expansions proposal.
- **Step 1 (CV-8).** `draft.submit` and the approval session are not `frr` verbs. The step is split into 1a–1e: `frr effect prepare`, `frr decide commit`, an `artifact_step` for the human approval, `frr effect status`, and an `artifact_step` for the replay. Step 2 is split into 2a–2d, adding the RC-312 `frr release approve` probe.
- **Tests and checks.** Unit tests 17–19 (CV-10 records, the KILL-REG-1 per-jurisdiction rule, the use folder) and the matching acceptance lines. The CV-9 key list gains `m5-exit-kill-judgment`.
- **Closure.** BD-0208.2 is reached through BD-0224, and BD-0233 through BD-0242.
- **Later in the round.** Once the M5-M6-MP-a scope had fixed BD-0356 and BD-0387, the "producer lines need correction" note was reworded to say the producers agree.

**BD-0263 (frr-t65.1), M6 exit review.**
- **CV-10.** Added `m6-exit-kill-judgment` records for seven kills:
  - KILL-AUTH-STANDING, from BD-0259's latest `gate-filing-judgment`; no second event;
  - KILL-HARN-1;
  - KILL-ARENA-VACUOUS and KILL-ARENA-TV;
  - KILL-REG-1;
  - KILL-SUITE-2 and KILL-SEC-1, from BD-0262.3's records. BD-0262.3 writes their fired events, and a `NotApplicable` gate gives "not judged", never "not fired".
- **CX-x3-99.** Folded in, with the event renamed from `kill-auth-standing.md` to `kill-auth-standing-fired.md`.
- **Expansion block.** Now cites BD-0403's two records under `two-family-review` and `reattempt-review`, with their uses. It also cites BD-0402.2's seal receipt (a CV-7 receipt, not a gate record, so no use file) and checks that receipt's protocol digest against BD-0330's.
- **Pointer.** The "(slice notes)" pointer on the rehearsal reading became text; the HYPOTHESIS label is kept.
- **Step 7 (CV-8).** Now `frr effect status` plus an `artifact_step` over the revocation log.
- **Tests.** Unit tests 15–18 and the matching acceptance lines. The CV-9 key list gains `m6-exit-kill-judgment`.

### Batch 4: WP-59, M-P partner admission

| Key | Tracker | What changed | Why |
|---|---|---|---|
| BD-0250 | frr-tgt.1 | The CV-11 note now says the child's line was corrected. | OR1-C01. |
| BD-0250.1 | frr-tgt.1.1 | The `runner:` launch became an `artifact_step` setup. Partner ingress (step 4) became an `artifact_step` over the ingress refusal record, because ingress is not an `frr` verb. Step 5 was split into an `artifact_step` (mutate) and a `cab_step` `frr doctor` (exit 4). Denominator 6; summary bead → BD-0250.1. Failure meanings, mutant `stage-then-refuse`, CV-7 receipts. | OR1-C01 and C02; CV-7. |
| BD-0250.3 | frr-tgt.1.3 | The dialect-import step it cites is now described as an `artifact_step`. | CV-8 consistency with BD-0251.1. |
| BD-0250.4 | frr-tgt.1.4 | Risks: the read-guard and score-once refusals have no plan code; they stay under CV-6, and RC-306 is not assumed. | CV-6; no invented number. |
| BD-0251 | frr-tgt.2 | The CV-11 note now says the child's line was corrected. | OR1-C01. |
| BD-0251.1 | frr-tgt.2.1 | Setup as an `artifact_step`. Steps 2–4 as `frr observe query`. Step 4b (export) and step 6 (dialect import) as `artifact_step`s. Summary bead → BD-0251.1. Failure meanings for tests 1–5. | OR1-C01, C02 and C12. |
| BD-0251.2 | frr-tgt.2.2 | Test 1 split into 1a–1n, each with exactly one expected outcome, using BD-0261.2's mapping (RC-304 wrong audience and nonce replay HYPOTHESIS; the manifest fixtures close before parse; the retired-key reading HYPOTHESIS). Asserts the row name so BD-0014 can renumber. | OR1-C07, second half. |
| BD-0252 | frr-tgt.3 | Removed the `children.json` pointer. Added failure meanings by child and the children's CV-7 receipt folders. | Pointer; CV-7. |
| BD-0252.1 | frr-tgt.3.1 | Mutant `latch-ignores-manifest-revision`, failure meanings, the full CV-1 path and a CV-7 receipt. The "(slice notes)" pointer became text (the reviewer-independence reading stays HYPOTHESIS). | Pointer; CV-7. |
| BD-0252.2 | frr-tgt.3.2 | Setup, ingress (steps 2 and 4) and the holdout read (step 6) became `artifact_step`s. Step 6's refusal is under CV-6 with no number. Summary bead → BD-0252.2. Mutant `interop-folded-into-sec1`, failure meanings, CV-7 receipts. KILL-SRC-INTEROP's disposition sits in the `partner-dialect` record, with `events/<date>-kill-src-interop-fired.md` when it fires. | OR1-C01 and C02; the kill had no record location. |
| BD-0252.3 | frr-tgt.3.3 | Mutant `score-once-per-session`, failure meanings, the full CV-1 path and a CV-7 receipt. | CV-7. |

### Batch 5: WP-63, standing delegation (and BD-0261.1)

**BD-0257.1 (frr-a5v.1.1).**
- Failure meanings for every test. `ctor_missing_monitor_refused` now cites code 334, folding CX-x3-50 (HYPOTHESIS).
- Mutant `ctor-skips-volume-band` and a CV-7 receipt.
- The e2e steps it relies on are named: steps 3 and 9–11c of BD-0257.5.

**BD-0257.2 (frr-a5v.1.2).** Operator item **OR1-C05**, decided as DESIGN:
- A `CalibratedRiskLimit` claim's level lives on the receipt (`ExposureBoundReceipt.level`, §29.6). It must equal the tail level stated on the exposure-model card that `model_version` pins (§22.4, BD-0342's model); a mismatch is RC-321. `StandingDelegation` gains no field.
- The earlier HYPOTHESIS (a caveat or DoA row names the level) is withdrawn, because neither type has such a field. The card field name `tail_level` is HYPOTHESIS.
- Added tests `calibrated_level_matches_model_card` and `test_hook_off_outside_test_profile`, and the mutant `level-unchecked`. Acceptance now counts fifteen tests and two mutants.

Operator item **OR1-C06** (owner in scope):
- BD-0257.2 owns `MeterClientHook::PresentPriorHead` under `frr-release`'s cargo feature `test-hooks`, which only the sandbox test profile selects.
- The meter stays unmodified: with the hook on, the client presents the previous head and the meter honestly mints a receipt that is stale.

**BD-0257.5 (frr-a5v.1.5).**
- Step 8a names the hook and its owner (the names stay HYPOTHESIS).
- Risks record `Rejected` as a kept HYPOTHESIS, with the plan erratum (OR1-C03), and the test-profile build dependency.

**BD-0258.3 (frr-a5v.2.3).** Risks record the `Rejected` HYPOTHESIS and the erratum (OR1-C03).

**BD-0259 (frr-a5v.3).**
- KILL-AUTH-STANDING's judgement moved from an event-only file to `gates/KILL-AUTH-STANDING/<date>-gate-filing-judgment.md`. The new CV-9 key is a HYPOTHESIS name.
- When the kill fires, the bead also writes `events/<date>-kill-auth-standing-fired.md`.
- Reason: CV-1 events record decisions such as a fired kill, so a "not fired" judgement had no immutable record.
- Failure meanings, test 5 `kill_standing_record_paths`, a CV-7 receipt and acceptance lines.

**BD-0261.1 (frr-fwg.2.1).**
- New prohibited build: a Supported release cell that selects `test-hooks`, with a failure meaning for `mutation_build_test_hooks_in_release` (OR1-C06).
- The Dependencies section names the new edge to BD-0257.2.

### Batch 6: WP-64, production hardening

| Key | Tracker | What changed | Why |
|---|---|---|---|
| BD-0260 | frr-fwg.1 | Summary bead BD-0260 → BD-0260.4. | CV-11. |
| BD-0260.4 | frr-fwg.1.4 | Summary bead BD-0260 → BD-0260.4. | CV-11. |
| BD-0261 | frr-fwg.2 | Step 3 tagged per fixture. `cab_step`s name their verbs (`frr effect prepare`, `frr release approve`, `frr decide commit`, `frr effect status`, `frr doctor`). Token fixtures presented inside `frr-release` are `artifact_step`s over its refusal audit records. Manifest fixtures stay `artifact_step`s. | CV-8 (OR1-C02). |
| BD-0261.2 | frr-fwg.2.2 | Check key `authority_expansion` → `authority-expansion`, the key BD-0262.2 declares (two places). The E2E section is retagged the same way as BD-0261 step 3, with each verb named. | CV-9; CV-8. |
| BD-0262 | frr-fwg.3 | Child test counts corrected (10, 8, 9) with failure meanings. The real-target step is now `frr effect prepare`. The live-search step is an `artifact_step`. Summary bead → BD-0262.3. | Lint; CV-8; CV-11. |
| BD-0262.1 | frr-fwg.3.1 | The GATE-SUITE-9 fail-consequence pointer to slice notes became text (HYPOTHESIS reading: a failing cell is recorded unsupported, with no further fallback). | Pointer. |
| BD-0262.2 | frr-fwg.3.2 | The real-target `draft.submit` `cab_step` became `frr effect prepare` (RC-308, exit 7). The key-distinctness HYPOTHESIS is now marked resolved: BD-0236 declares `isolation`. | CV-8; B-gauge-gov proposal is now settled. |
| BD-0262.3 | frr-fwg.3.3 | Event `kill-suite-2.md` → `kill-suite-2-fired.md`, plus KILL-SEC-1's `kill-sec-1-fired.md`. Step 3 is `frr effect prepare`. Step 6 is an `artifact_step` over the admission check, with its code under CV-6 and 860 named as the nearest row (HYPOTHESIS). Summary bead → BD-0262.3. | CV-10 naming; CV-8; CV-11. |

### Checked and found sound (no change)

BD-0250.2, BD-0251.3, BD-0251.4, BD-0257, BD-0257.3, BD-0257.4, BD-0258, BD-0258.1, BD-0258.2, BD-0258.4, BD-0260.1, BD-0260.2, BD-0260.3, BD-0260.5, BD-0261.3, BD-0326, BD-0326.1, BD-0326.2, BD-0326.3, BDX-0017, WP-59, WP-61, WP-62, WP-63, WP-64 and WP-65.

A producer-name audit compared every key named in a Dependencies section with the bead's closure. The only names not reached are deliberate:
- BD-0256's GATE-AUTH-4 and GATE-FA-3 sources (ID-54);
- BD-0312.1's note that BD-0256 does not reach it;
- consumer lists in BD-0257.2 and BD-0260.5.

## Edges added (2)

| From | To | Purpose | Why |
|---|---|---|---|
| BD-0312.1 (frr-58b.2.1) | BD-0311 (frr-vs2.5) | qualification | The prospective opening reads BD-0311's latest dated landed record to fix the first open period (test `pre_landing_opening_refused`). The bead named the record with no graph path to it. |
| BD-0261.1 (frr-fwg.2.1) | BD-0257.2 (frr-a5v.1.2) | contract | The `mutation_build_test_hooks_in_release` build plants the `test-hooks` feature that BD-0257.2 defines (OR1-C06). The mutant is void until the feature exists. |

Both edges are acyclic and in milestone order, and neither touches BD-0048 or BD-0049.

## Children created

None. No bead in scope gained three or more separable deliverables in this round.

## Comments added (8)

- frr-58b.1 (BD-0255): the r1 path comment is folded.
- frr-a5v.1.1 (BD-0257.1): CX-x3-50 is folded.
- frr-t65.1 (BD-0263): CX-x3-99 is folded under CV-10.
- frr-58b.2, frr-58b.2.1, frr-58b.2.2, frr-58b.3.1 and frr-58b.3.2: the r1 completion-pass comments are folded.

## Proposals for the operator

1. **BDX-0010 (refusal registry).** No new numbers were assigned here.
   - Add BD-0313.2, BD-0313.3 and BD-0315.2 as emitters of 261 (missing admitted rate).
   - Add a row for the regional-holdout read-guard and score-once refusals. The emitter is BD-0250.4; the refusal is observed in BD-0251.1 step 7 and BD-0252.2 step 6. RC-306 is the nearest plan row, but its meaning differs.
   - Decide whether BD-0262.3's live-search admission without a GATE-SUITE-6 record is an 860 ("Prerequisite gate receipt missing") emitter.
2. **BD-0342 (M1, `ExposureMeter`), for OR1-C05.** State the tail level on the exposure-model card (field name HYPOTHESIS, `tail_level`), mint `ExposureBoundReceipt.level` from it, and add a level-mismatch fixture. If the card cannot carry a level, BD-0257.2 falls back to refusing `None` only, and OR1-C05 returns to the operator.
3. **BD-0234.2 (M3), for OR1-C06.** Own BD-0234.5 step 9a's `frrd` test-profile hook (it drops one roster predicate from the `ActorCheckRecord`). Use the same rule as BD-0257.2: the hook compiles only under a sandbox-test-profile `test-hooks` feature. BD-0261.1's prohibited build would then cover it too; its text already says so.
4. **Plan errata.**
   - **§31.3, `effect.status` (OR1-C03).** The state list has no state for a release that `frr-release` refuses at admission. BD-0257.5, BD-0258.3 and BD-0261.2 read it as `Rejected` (HYPOTHESIS).
   - **§29.7, OR1-C05.** Proposed added sentence: "A `CalibratedRiskLimit` receipt's `level` equals the tail level stated on the exposure-model card that its `model_version` pins."
   - **§37.5 GATE-SEC-1.** The independence rule for the "separate independent defensive review" is unstated. BD-0252.1 applies GATE-AUTH-1's rule (HYPOTHESIS).
   - **§35 GATE-SUITE-9.** The register gives no fail consequence or fallback. BD-0262.1 records a failing cell as unsupported (HYPOTHESIS).
5. **CV-10 coverage (convention).** Read literally, "a kill with no register filer" covers about 30 standing kills at every exit. This round applied CV-10 to the kills each exit already judged, plus three more:
   - KILL-REG-1, which BD-0208.2 assigns to every exit;
   - KILL-SUITE-2 and KILL-SEC-1 at M6, where BD-0262.3 records their dispositions.

   Should every standing kill get an `m<n>-exit-kill-judgment` at every exit? If so, BD-0256 and BD-0263 need the full §40.3.10 list, including KILL-SEC-2, KILL-AUTH-MATRIX and KILL-CAB-UNIFIED.
6. **OR1-C10.** KILL-REG-1's consequence (a 30-day window and suspended regulatory-intelligence output) still has no executing bead. Both exits now record its disposition only.
7. **OR1-C07, first half.** No `frr run batch` or `frr decide propose` steps exist in this scope. The argument shapes belong to BD-0214.4 and the BD-0253 children.
8. **Exit-commit lane (B-gauge-gov, still open).** Only M6 has a dedicated exit-commit lane job (BD-0260.5). M3–M5 reuse BD-0051's lane; BD-0004 and BD-0051 may want one per exit.

Two earlier proposals are resolved:
- The BD-0356 and BD-0387 use folders are fixed by M5-M6-MP-a.
- BD-0398's GATE-MAT-5 use is now written by BD-0403.3 (M5-M6-MP-a).

## Verification (final, read-only)

- `br dep cycles`: no cycles.
- `python3 -I planning/beads/check_tracker.py /Users/jemanuel/projects/franken_railroads --from-db`: 1062 issues checked, 0 errors, 0 warnings.
- The scope scan finds no dotted `frr x.y` renderings, no `children.json` pointers, no snake-case check keys and no `cab_step` without a verb. Every runner summary names the bead that ships the script.

## Process disclosures

- Descriptions were updated through `br update --description-file -` (stdin), from exact old/new edit specs kept in the session scratchpad. Each spec was dry-run first. A spec was refused if an old string did not occur exactly once, a heading was missing or out of order, a placeholder appeared, or the new text was under 90% of the old.
- One comment batch failed on a shell quoting error before any write. It was rerun, and each comment was added once.
- One HYPOTHESIS was withdrawn and replaced by a DESIGN decision, as OR1-C05 directs: the delegation-side level in BD-0257.2. One HYPOTHESIS was marked resolved, with its label kept in the text: BD-0262.2's key distinctness. Every other label is kept.
- No helper agents, no web access, no deletions and no status changes.
- **Operator rule OR2-02 (scratch folder).** It arrived after the scope's edits were done. Before that, I had written scratch in the shared scratchpad root:
  - the read-only helpers `show.py`, `lint.py` and `reach.py`;
  - the stdin-only `patch.py`;
  - the edit specs `b1.txt`…`b11.txt`;
  - `audit.py`.

  Each was new when I created it; I overwrote no file I did not create. Another scope's agent later overwrote `audit.py` with its own M1-a audit, and I have not touched it since. The files stay where they are, because the rules forbid deletion and moving them would change their paths without a Write. Any further scratch goes only under `<session scratchpad>/r2-M5-M6-MP-b/`. None was needed after the rule arrived.

## Self-assessed size

**Medium.** No structural defects or missing beads were found. Most of the work brings existing text into line with the round-1 conventions:
- CV-8 Cab-step tagging in 12 beads;
- CV-10 records at both exits;
- CV-11 summary beads in 9 beads;
- CV-7 receipts.

Two design gaps were closed: where a `CalibratedRiskLimit`'s level lives (OR1-C05), and who owns the stale-head test hook (OR1-C06), with its release-build guard and one contract edge. The five untouched issues are now at the round-1 standard.
