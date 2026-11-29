# Polish round 4, scope M3-b (ms:M3 × WP-39, WP-43, WP-49, WP-50, WP-52, WP-53, WP-54; 64 issues)

**Actor:** `polish-r4-M3-b` · **Date:** 2026-11-29 · **Status:** complete.

After every batch and every single-bead update, `br dep cycles` found no cycle and `python3 -I planning/beads/check_tracker.py . --from-db` reported 0 errors and 0 warnings. The last run checked 1077 issues.

Every mutation used `--lock-timeout 30000 --no-auto-flush --actor polish-r4-M3-b`, and every edge carries `{"plan":"polish round 4","purpose":…,"why":…}`. I made no deletes, closes, dep removals, status changes or syncs, created no children, and changed no plan bead's title or acceptance field. Every description was written in full to my scratch folder with Write, diffed against the DB (13 headings checked in order), re-read with `br show --json` just before the update, and applied with `br update --description-file`.

Work order followed the brief: digest rows, OR3 follow-through, label drops, hand-off audit, full read.

## 1. Assigned digest rows

| Row | Bead(s) | Result |
|---|---|---|
| **C-93** (V1–V11 → V1–V12) | BD-0230.5, BD-0231.1, BD-0231.4, BD-0239.1, BD-0240.3, BD-0299 | **Done** in all six. No V1–V11 remains in scope (one remains tracker-wide, BD-0366.2, outside M3-b). |
| **C-94** (BD-0294 to BD-0059's `xtask gate-record`) | BD-0294 | **Done.** See §3. Edge BD-0294 → BD-0059 [contract]. |
| **C-95** (BD-0242: citations by record path; KILL-AGENT-LLMOPS) | BD-0242 | **Done, with C-95 superseded in part by OR4-06.** Every cited kill now names its record by CV-1 path and key. C-95 said to judge KILL-AGENT-LLMOPS "under the implicit `m3-exit-kill-judgment` key, adding no table". OR4-06 removed the implicit key, so BD-0242 now appends its own `[keys.m3-exit-kill-judgment]` table (`filer = "BD-0242"`) to `KILL-AGENT-LLMOPS.toml` and leaves BDX-0028's `m3-desk-evidence` table untouched. |
| **A-06** (BD-0242 → ten M3 records) | BD-0242 | **Done, one edge declined.** BD-0323, BDX-0018 and BDX-0028 already had edges. The six children (BD-0227.1–.4, BD-0236.2, BD-0276.3) are covered by BD-0242's direct edges to their parents BD-0227, BD-0236 and BD-0276 (a dependency on a parent covers its subtree); the Dependencies section now says so. **BD-0242 → BD-0371.2 declined** after the usual checks (OR4-15): §43.8 places GATE-HARN-8 v0 "beside the program gate (never an exit gate)", WP-54 lists it under "Reported, not predecessors", and BD-0371.2's own test `exit_gate_marking_rejected` exists so the research lane cannot block M3. The read is marked "read if present, not waited for (ID-54; OR4-10 (a))". Proposal P-1. |

## 2. OR3 follow-through, label drops, hand-off audit

- **OR3-01 (CV-14 quotes).** BD-0287.1 reproduced the §20.4 `HosRule` variant shapes and `pub struct RestAdjust` unmarked, though BD-0092.1 declares them. Now marked as quotes, imported and never redeclared (§3).
- **OR3-02 (key tables with `filer`).** Applied to BD-0242's new kill-key tables (OR4-06). Round 3 applied it to the other gate beads in scope, and my reading found no regression.
- **OR3-03 (rule 23 and 34 precedence).** Checked on every new edge; none conflicts.
- **Label drops.** `_label_drops.md` has no M3-b section. Nothing to do.
- **Hand-off audit.** All 75 round-3 edges from this scope still exist and match their stated purposes. Two why-texts are stale (log only; changing edge metadata needs a dep remove, which is the operator's):
  - BD-0231.4 → BD-0014: the why-text predates RC-162/RC-163; the codes now come from BDX-0010 (new edge added).
  - BD-0233.3 → BD-0092: the why-text names "BD-0092.4's `check::call` refusal rows" for step 18; step 18 now reads its refusal value from BD-0092.5's `roster::eligible`.

## 3. Changes (key, tracker ID, what, why)

**Material (14).**

1. **BD-0242** (frr-s6k.1), M3 exit review. Description only, 47,711 → 74,386 chars.
   - Binding rules: a "Kill rulings" bullet (OR2-04, OR4-06, OR4-11).
   - Scope item 7 restructured into four dispositions: CV-10 judgment here, Cited, Cited if filed, Subject not yet built.
   - Scope item 10: the implicit-key sentence replaced by kill-key tables (OR4-06), with the kind mapping (INT → `Integrity`, PERF → `Performance`, KA → `KnownAnswer`, PAR → `Parity`, DEC → `DecisionEvidence`, PERF + INT → `Integrity`, "—" → `Integrity` as a DESIGN reading). The earlier filers' tables are named and left untouched: BDX-0028 `m3-desk-evidence`, BD-0202.2 `m2-first-strike`, BDX-0029 `m3-second-review`, BD-0233.1 `m3-quarterly-audit`, BD-0241 `m3-kill-judgment`. A cited kill gets no table.
   - Filer keys for the A-06 children, with the CV-1 path rule.
   - A new **standing-kill table of all 41 kills** (OR4-11): 23 judged here under CV-10, 12 cited, 4 cited if filed, 2 not yet built (KILL-AUTH-STANDING, first milestone M6; KILL-SEC-1, MP, read if present). Verdict rule: "not judged", never "not fired", without current evidence. 30 CV-10 kills in all.
   - Dependencies: the subtree note, the round-4 edge list, and a "Not predecessors; read if present, not waited for" list (BD-0241, BD-0371.2, BD-0181, BD-0251.1, BD-0251.3, BD-0252.2).
   - Tests 18 and 26 updated; new test 27 `m3_exit_kill_block_complete` with plants (a)–(f); e2e steps 2, 8 and 9 and new negatives (viii) and (ix); checklist and proof obligations updated; "RC 261" respelled RC-261; plan references added (§23, §31.17, §34, §36.4, §40.3.10, OR4-06, OR4-10, OR4-11).
   - Why: C-95, A-06, OR4-06, OR4-11.
2. **BD-0294** (frr-ugx.4). New Scope bullet "Record rule" for `cargo xtask gate-record GATE-PLAN-2 --key part-iii-external-sets`. Unit tests are now rules registered in `xtask gate-record`. E2E step 2 runs the tool, with predicate `record_matches == true && unresolved_evidence == 0 && invalid_evidence == 0`. Report digest in close evidence; the report name is marked HYPOTHESIS. Why: C-94.
3. **BD-0230.5** (frr-8vq.1.5). RC-163 named (BDX-0010 row, conversion-proposed, emitted at BD-0289.3); e2e step 7 expects it by name; V1–V12. **Acceptance field corrected under OR1-22**: "nine unit tests" → "thirteen unit tests" (the description names 13; br comment added). Why: C-93, plus CV-13 and an OR1-22 count fix found while applying it.
4. **BD-0231.4** (frr-8vq.2.4). The refusal paragraph names RC-163 (duals only) and RC-162 (other scenario digest); the po_econ_13 tests and e2e step 6 expect them; V1–V12. Why: C-93 plus CV-13.
5. **BD-0239** (frr-y9z.1). Replaced the false sentence "The conventions name no path for upstream-ask filings…" with CV-12 (OR1-24): `docs/delivery/receipts/<child-key>/<YYYY-MM-DD>-<fd-id>-filing.json` and `…-<fd-id>-response-<n>.json`, with BD-0005's fields `fd_id` and `status`; the parent check and checklist now name CV-12. Why: wrong against CV-12.
6. **BD-0239.1** (frr-y9z.1.1). CV-12 filing and response names (`fd-fsim-rail-01`), `fd_id` and `status`; the KILL-MAT-2 statement the parent requires; summary denominator 6; V1–V12. Why: CV-12, the parent's `children_filing_receipts_complete`, C-93.
7. **BD-0239.2** (frr-y9z.1.2). CV-12 names (`fd-fsim-rail-04`); KILL-MAT-2 and KILL-MAT-4 statements; the rights basis for any source value an oracle reproduces (the parent's `rights_receipt_on_every_item`). Why: CV-12 and the parent's two checks.
8. **BD-0239.3** (frr-y9z.1.3). CV-12 names (`fd-fsim-rail-05`); KILL-MAT-2 and KILL-MAT-4 statements. Why: as above.
9. **BD-0240.3** (frr-y9z.2.3). **Acceptance field corrected under OR1-22**: "six unit tests" → "eight unit tests" (eight are named; br comment added). E2E denominator declared as 6 × eligible families + 1, bound in `e2e_plan` from the frozen roster digest, so a dropped family shows as unexecuted. V1–V12. Why: C-93 plus count and denominator fixes.
10. **BD-0233.3** (frr-0bv.1.3). Step 18 expected "`check::call`'s refusal … with the code taken from BD-0092.4's registry rows". BD-0092.4 holds no certification code (RC-402, RC-406, RC-414, RC-415 only). It now expects BD-0092.5's `RosterRefusal::Unqualified { gap: Jurisdiction(Ca) }`, with the CV-6 wording until BD-0014's process registers a code. It notes that the plan (§20.5, line 10321) names `check::call` as the call site and that BD-0092.4 records the erratum; under either fix the step expects the same value. Exit 7 (HYPOTHESIS until the code is registered). Dependencies line for BD-0092 corrected; BD-0014 line covers step 18 too; "258" respelled RC-258. Why: wrong producer and an invented code source.
11. **BD-0284.3** (frr-0bv.2.3). Test 2 said "every interval ≤ 250 days" for the four-per-year row, whose FACT maximum interval is 200 days, so its "interval obligations pass" expectation could fail. Now "≤ 200 days (the four-per-year row's maximum)". Why: contradicts the bead's own FACT row.
12. **BD-0304.2** (frr-0bv.4.2). Test 8 expected "KSS 7 and one mitigation → allowed", contradicting s.7.3 (two mitigations where KSS ≥ 7) and the bead's own test 12. Now four cases: KSS 6 with one, allowed; KSS 7 with one, refused (s.7.3); KSS 7 with two, allowed; KSS 8 with two, refused (s.7.2's KSS ≤ 7). Why: wrong known answer.
13. **BD-0287.1** (frr-0bv.3.1). The §20.4 shapes and `pub struct RestAdjust` are now marked as quotes; BD-0092.1 declares them, and they are imported, never redeclared. BD-0092.1 is noted as reached through BD-0304 → BD-0092. Why: CV-14 (OR3-01).
14. **BD-0237** (frr-40q.3). `bundle_complete` said "the eleven CV-7 receipts the children list"; the children list 20 (six unit receipts plus 14 cited receipts and reports: .1 two, .2 four, .3 three, .4 two, .5 two, .6 one). The bundle now has a CV-7 path, `docs/delivery/receipts/BD-0237/<YYYY-MM-DD>-receipt_bundle.json` (name HYPOTHESIS). "BD-0238 cites the bundle digest in every M3 Roadbed gate receipt" was not true of BD-0238; it now says BD-0238 files its records over the receipts the bundle lists, citing each by its own digest (proposal P-6). Why: wrong count, missing path, hand-off mismatch.

**Editorial (4).**

15. **BD-0231.1** (frr-8vq.2.1). V1–V11 → V1–V12 only (C-93).
16. **BD-0299** (frr-y9z.4). V1–V12 (C-93); the summary denominator, 4, stated.
17. **BD-0230.1** (frr-8vq.1.1). Plan reference "KILL-ASSET-1 (9318)" → 9314 (9318 is the §18.12 OPEN table header).
18. **BD-0284.4** (frr-0bv.2.4). "All reached through the parent edge BD-0230 → BD-0284" was wrong for BD-0233.1. Now each consumer's path: BD-0230 → BD-0284; BD-0231 → BD-0230 → BD-0284; BD-0233 → BD-0284.

**Comments added (3):** frr-8vq.1.5 and frr-y9z.2.3 (the OR1-22 acceptance changes) and frr-s6k.1 (A-06 decline).

## 4. Edges added (28; all acyclic, milestone order respected, §44.4 rule 34 satisfied)

- **From BD-0242 (frr-s6k.1), 25, purpose `qualification`,** each with a why-text citing OR4-11 and CV-13 (the cited kill's record or the record a CV-10 judgment reads). Targets are M0–M2, all already reached, no cycle risk: BDX-0007 (frr-neo.12), BD-0071 (frr-lye.8), BD-0189 (frr-6w3.5), BD-0153 (frr-uv3.1), BD-0157 (frr-uv3.5), BD-0168 (frr-7hi.5), BD-0149 (frr-2hg.1), BD-0035 (frr-880.4), BD-0156 (frr-uv3.4), BD-0038 (frr-ur0.3), BD-0222 (frr-40q.1), BD-0065 (frr-x0j.1), BD-0266 (frr-hn8.4), BD-0119 (frr-u6r.15), BD-0120 (frr-u6r.16), BD-0061 (frr-vw6.2), BD-0062 (frr-vw6.3), BD-0147 (frr-9t0.1), BD-0134 (frr-93e.9), BD-0125 (frr-23h.4), BD-0347 (frr-877.11), BD-0215 (frr-pss.3), BD-0081 (frr-wiw.6), BD-0099 (frr-1f0.5), BD-0042 (frr-ur0.7).
- **BD-0294 (frr-ugx.4) → BD-0059 (frr-0ln.3)** [contract]: the `xtask gate-record` tool (C-94).
- **BD-0230.5 (frr-8vq.1.5) → BDX-0010 (frr-877.15)** [contract]: RC-163 (CV-13, conversion-proposed code).
- **BD-0231.4 (frr-8vq.2.4) → BDX-0010 (frr-877.15)** [contract]: RC-162 and RC-163.

Not added: BD-0242 → BD-0371.2 (A-06; P-1). Reach-only cases were left to reach under OR4-09 and OR4-10.

**Transient error.** One `br dep add` batch for BD-0242 failed with exit 6 ("database is busy (recovery in progress) … Run `br doctor migrate-schema recover`"). I did not run doctor, because other agents were active. I checked read-only which edges had landed (frr-ur0.3 had), retried the rest, and they succeeded. No duplicates.

## 5. Children created

None.

## 6. Proposals for the operator and other scopes

- **P-1 (A-06).** Keep BD-0242 → BD-0371.2 out (reasons in §1). If the operator wants the edge anyway, it should come with an erratum to §43.8 and WP-54.
- **P-2 (W0-M0-b, BDX-0010 `contexts`).** Add BD-0230.5 to row 163, BD-0231.4 to rows 162 and 163, BD-0233.3 and BD-0233.4 to row 258, and BD-0242 to row 261. Also: BDX-0010's certification-refusal bullet cites "BD-0233.3 step 8" (it is step 18), and the refusal value is BD-0092.5's `roster::eligible` `Unqualified { gap: Jurisdiction(Ca) }`, not a `check::call` row.
- **P-3 (BD-0092.4 erratum; affects BD-0233.2).** The plan (§20.5, line 10321) has `check::call` require the certification; BD-0092.4 records that its signature cannot. BD-0233.2's denominator group 5 still says "refused before the call by `check::call`", which follows the plan text. Once the operator chooses the fix, BD-0233.2's line should follow it. BD-0233.3 step 18 is already written to hold under either fix.
- **P-4 (W0-M0-a, BD-0059).** Add BD-0294 (and BD-0099) to the registrant list of `xtask gate-record`.
- **P-5 (sweep, OR4-06 rationale).** Six beads still justify a key file with "… is not the implicit CV-10 exit key, so …": BD-0232, BD-0241, BD-0292 and BDX-0029 (M3-b) and BD-0005 and BD-0068 (other scopes). The conclusions stand (each key still needs its file), but the rationale names a rule OR4-06 removed. I did not edit the four M3-b beads (editorial, 12k–20k chars each); a one-pass sweep is cheaper. Also from M1-c's area: BDX-0007 keeps the stale implicit-key sentence.
- **P-6 (BD-0237/BD-0238 bundle).** If the operator wants BD-0238's gate records to cite the receipt-bundle digest, as BD-0237 used to claim, add it to BD-0238's Scope and its e2e predicates. As written, BD-0238 cites each child receipt directly, which is enough.
- **P-7 (M1-d, M2-c).** BD-0176 and BD-0224 cite BDX-0007 keys `m1-exit-src-mx-003` and `m2-exit-src-mx-003`; BDX-0007 declares `src-mx-003-exit` and `<source-key>-exit`.
- **P-8 (format).** Compare the standing-kill block across the six exit reviews; BD-0242 now follows BD-0176's format.
- **P-9 (edge why-texts).** The two stale why-texts in §2 (BD-0231.4 → BD-0014, BD-0233.3 → BD-0092).
- **P-10 (other scope).** BD-0366.2 still says V1–V11.
- Minor and left alone: BD-0233.3's acceptance field and BD-0233.4 spell the code "258" rather than RC-258; the meaning is unambiguous.

## 7. Self-assessed size

Large. One very large rewrite (BD-0242: the 41-row kill table, the kill-key tables and 25 edges), one medium (BD-0294), twelve small or medium targeted fixes, four editorial fixes, 28 edges and 3 comments, over a 64-bead scope.

## 8. Steady-state signal

| Class | Count | Beads |
|---|---|---|
| (a) Material | 14 | BD-0242, BD-0294, BD-0230.5, BD-0231.4, BD-0239, BD-0239.1, BD-0239.2, BD-0239.3, BD-0240.3, BD-0233.3, BD-0284.3, BD-0304.2, BD-0287.1, BD-0237 |
| (b) Editorial, fixed | 4 | BD-0231.1, BD-0299, BD-0230.1, BD-0284.4 |
| (b′) Editorial, found and deferred (P-5) | 4 | BD-0232, BD-0241, BD-0292, BDX-0029 |
| (c) Read in full, unchanged | 41 | WP-49, WP-50, WP-53, WP-54; BD-0230, .2, .3, .4; BD-0231, .2, .3, .5; BD-0233, BD-0233.1, BD-0233.4; BD-0284, .1, .2; BD-0285, .1–.4; BD-0287, BD-0287.2; BD-0304, .1, .3; BD-0237.1–.6; BD-0238; BD-0240, .1, .2; BD-0299.1, .2; BDX-0031 |
| Read in part | 1 | BD-0233.2 (scanned for the round's known defect patterns; one plan-faithful line raised as P-3) |

**Fresh reading.** 12 of the 14 material changes came from my own reading rather than an assigned row; only BD-0242 and BD-0294 were wholly assigned. Four of the twelve (BD-0230.5, BD-0231.4, BD-0239.1, BD-0240.3) were found while applying C-93.

**Judgment: a fifth round is needed, but it can be narrow.** Twelve fresh material defects in 64 beads is not steady state. They cluster in a few checkable patterns:
- a convention not applied where it binds (CV-12 filing names in all four WP-53 tranche beads; a CV-14 quote left unmarked);
- known answers that contradict the bead's own FACT row or sibling test (BD-0284.3, BD-0304.2);
- counts and denominators that drift from the text (BD-0230.5, BD-0240.3, BD-0237);
- a hand-off naming the wrong producer (BD-0233.3).

A fifth round targeted at those four patterns tracker-wide, plus the P-5 sweep, should be enough. A full re-read of this scope should not be needed.
