# Conversion notes — author x3

Scope: CONV_BRIEF assignments 1–4. Files written: `BDX-0010.md`, `BDX-0017.md`, `BDX-0018.md`, `BDX-0019.md`, `BDX-0028.md`, `BDX-0029.md`, `x3.json` and this file. No `br` mutation, no web access, nothing deleted.

## 0. Incident: x5's BDX-0024.md was overwritten and restored

- **What happened.** I assumed BDX-0024 and BDX-0025 were free and wrote my KILL-AGENT-LLMOPS bead to `BDX-0024.md`. The Write tool reported "updated" rather than "created", which showed that the file already existed. It is x5's bead (`gen:four-yard-corridor/v1`).
- **Restore.** I took x5's exact content from x5's session transcript (one Write and two Edits, applied in order) and wrote it back with the Write tool.
  - Restored file: 20,209 bytes, SHA-256 `a3b9ad6453457acb9a090045fd77c858c1e7bbfe126afe89ceb5e00e67a2f10e`.
  - I re-verified the hash after all my later writes; it was unchanged.
  - x5 or the operator should still confirm the file against x5's own record.
- **Renumbering.** My two new beads took BDX-0028 (KILL-AGENT-LLMOPS) and BDX-0029 (KILL-DEC-1), after `ls` and `grep` showed both numbers unused in every manifest and file.
- **Lesson.** Before every new-file Write, confirm that the file does not exist. I did this for 0028, 0029, `x3.json` and this file.

## 1. BDX-0010: collision check (CV-6)

**Scope.**
- Included: `COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md`, `planning/drafts`, every `*.md`, `*.json`, `*.jsonl` and `*.toml` under `planning/beads` (elab slices, the other conversion files, `id_map_r7.json`, `rulings_r7c.json`, `.beads` exports), `planning/brenner` and `planning/research`.
- Excluded: my own files.
- Size: the first pass read 1,289 files with 4,390 RC tokens. A re-check for the late addition 274 read 1,767 files, because the tree had grown and the re-check also included `.jsonl` and `.toml`.

**Patterns.**
- `RC-ddd`;
- RC ranges (`RC-ddd…ddd`, `RC-ddd–ddd`);
- bare "code, row, refusal or RC ddd";
- the legacy `FRR-REF-ddd` strings.

**Result.**
- No hit for any of the 74 proposed numbers.
- None of them overlaps the BD-0014 tombstones (RC-706, RC-521, RC-140) or the unassigned blocks (222–229, 416–419, 735–739).
- The first block scan had context false positives on 150, 152, 157, 159, 250, 258 and 647. Each was a count, a line number or a dollar amount, never a code.

**Numbering rule.**
- Each family takes a fresh decade above its highest seeded code: 150, 250, 330, 420, 540, 630, 860.
- Exits follow CV-3. Default retry is `never`, except 258, 631 and 632 (`after_refresh`).

**Bare-number convention.** In the `.md` files the proposed numbers are written without the `RC-` prefix. This keeps them from looking like plan-registered codes, and it keeps the checker's unknown-ID warnings meaningful. Existing seeded codes keep the prefix.

**Checker warnings.** The remaining warnings for BDX-0010 are RC-404, RC-841 and RC-845. All three are seeded BD-0014 codes. The plan writes them only inside ranges (`RC-401…407`, `RC-840…848`), so the token is never literal in the plan. They are not errors.

**Snapshot caveat.**
- The rows and the comments on BDX-0001…0026 reflect x1, x2 and x5's files as they stood on 2026-11-28, about 23:45.
- If those authors rename or drop a refusal afterwards, the matching CX-x3 comment and BDX-0010 row need a refresh.
- BDX-0003's `FatigueRefusal` was deliberately left out: it is a typed internal result, not a Cab refusal.

**Not covered.** These "registered refusal" phrasings were seen during the scan but not converted, because each one either names a code already or is ambiguous. They need review:
- C-waybill: BD-0027, BD-0029, BD-0030 (`EndpointNotRegistered`), BD-0032, BD-0072, BD-0290.
- J-commercial2: BD-0200.5, BD-0201.5, BD-0207, BD-0247.3, BD-0283.2.
- D-roadbed-tt: BD-0036 (lane-ceiling breach).

**Also open: MoneyFault.** Every MoneyFault variant other than `RegistryAlias` and `MissingRate` (→ 261) has no mapped code.

**Late addition.** I added 274 (external-tool output adopted outside its typed path; 2xx, exit 3) for BDX-0017 E2E step 7. It went through its own collision re-check, recorded above.

## 2. Milestones and work packages chosen

- **BDX-0010** (WP-03, M0): fixed by the brief. Every emitter is at M0 or later, or MP, so no milestone inversion.
- **BDX-0017** (WP-64, M6; HYPOTHESIS): the only registered filer (BD-0262) and its consumer (BD-0262.3) are both M6.
  - Open item: FD-SUITE-2 says "Require GATE-SUITE-6 before live use". If a tool is proposed for live use before M6, this bead has to move to that milestone.
- **BDX-0018** (WP-48, M3): the §23.6 case is produced at M3 by BD-0228.3 and consumed by the M3 exit (BD-0242). WP-48 owns BD-0228.
- **BDX-0019** (WP-04, M0): the owner row says "from M0", and the consumer is the M0 exit (BD-0068). WP-04 owns BD-0021.
- **BDX-0028** (WP-38, M3): the kill is "At M3". The producers are BD-0198 (M2) and BD-0276 (M3). The WP-38 slice says it "feeds" KILL-AGENT-LLMOPS.
- **BDX-0029** (WP-39, M3): the register says "M3 (second strike after GATE-DEC-2)". BD-0202 is M2, and BD-0242 is the M3 exit. WP-39 owns the cards.

## 3. Assignment 3: closure audit

I computed the blocking closure of each exit-review bead from `.beads/issues.jsonl`, with children inheriting their parents' blockers, plus the pending r7c rulings.

- Every seed evidence bead named in comments CX-x3-99…107 is already in the closure of its exit review, so **no edges were added**.
- I added two beads, each because no seed bead produces its evidence:
  - **BDX-0028**: no bead files a per-operational-desk, within-budget, LLM-versus-F-02 result at M3. BD-0198 is the M2 battery; BD-0276 is one candidate's campaign. §43.8 adds "The record is computed from filed gate records only".
  - **BDX-0029**: no bead revises the cards and runs the second panel review that KILL-DEC-1's second strike needs.
- The other kills and owner decisions (KILL-AUTH-STANDING, KILL-ECON-3, KILL-ARENA-VACUOUS, KILL-ARENA-TV, KILL-PLAN-COLGEN, OD-02, OD-03) needed comments only.
- Conflicts resolved by comment:
  - BD-0202.2 records strike 1 only; the kill is judged at M3 by BD-0242.
  - BD-0227.2's KILL-ARENA-TV judgement is a readiness screen; the "over campaigns" disposition belongs to the exit reviews.

## 4. Assignment 4: GATE-GYM-1 analogues (BD-0134)

- **Source.** The E rules exist only in the robotics plan, `/Users/jemanuel/projects/franken_robotics/COMPREHENSIVE_PLAN_FOR_FRANKEN_ROBOTICS.md` §23.3, lines 12437–12464. I read it locally; there was no web access.
- **In-project corroboration.**
  - `planning/research/R4_asupersync_suite_and_gym_survey.md`, lines 317–322;
  - plan lines 15636–15660 (`final_obs`, ADR-CORTEX-01);
  - plan line 15451 (closure ahead of the time cap).
- **Codes.** RC-601 comes from BD-0014's crosswalk ("B2 `-110` (step on an ended world) → RC-601"), and RC-604 from BD-0126.3's schema row.
- **Masked autoreset.** The E-2 clause for masked autoreset is stated NotApplicable, because the railroad gym has only explicit reset. That is a statement of scope, not a weaker criterion.
- **Fixture names** are HYPOTHESIS.
- **Plan erratum** for the plan owner: GATE-GYM-1 cites rules that are defined only outside the plan. The robotics fixture-suite name appears in the comment text only by its role, not as an ID.

## 5. HYPOTHESIS register (values the plan does not state)

- **BDX-0010:** the RC-404 reuse for `beyond_limit`; the hand-off path `registries/refusals_conversion.md`; the family placement of each row (ID-42 reading); the retry classes.
- **BDX-0017:** the harness name `xtask suite-custody`; the type names; the per-task accuracy thresholds; the retrieval margin; the resource limits; the milestone.
- **BDX-0018:**
  - filing under GATE-FA-1 and GATE-FA-2 with check key `m3-usd-cad`, rather than a new gate;
  - the Fail consequence (the pair is listed outside the certified scope per PO-FA-1);
  - the ADR slug.
- **BDX-0019:** the ledger-extract format and cadence; the check key `ci-standing`.
- **BDX-0028:** the operational-desk set; "beats" mapped to §30.14's paired test; "within budget"; the evidence precedence; the all-NotRun case.
- **BDX-0029:** "revised cards" read as a change to the card design; the blindness and panel-continuity rules; the ADR slug.
- **Comments:** the event and use slugs for each kill; cumulative re-recording of the ARENA kills at later exits; the `owner_decisions.md` path; the fixture names.

## 6. Plan defects found

1. These rows in the §40.3 register have a "—" filer:
   - GATE-EPI-7;
   - KILL-AUTH-STANDING, KILL-AGENT-LLMOPS, KILL-ECON-3, KILL-DEC-1, KILL-ARENA-VACUOUS and KILL-ARENA-TV;
   - outside this assignment, GATE-HARN-2…5 and GATE-RT-3.
2. No gate and no filer exist for the M3 USD–CAD certification (§23.6).
3. GATE-GYM-1 cites E rules that are defined outside the plan.
4. "Operational desk" is never defined.
5. KILL-DEC-1 has no producer for its second review. The plan also does not say whether an M2 review of unrevised cards counts as strike 1. BDX-0029 follows BD-0202.2's reading that it does.
6. §42.2 lists OD-03 under "M6", but its filer is the M5 review, because §43.14 keeps "before the milestone starts" dates.
7. OD-02 is missing from BD-0249's text; comment CX-x3-106 adds it.
8. About seventy named refusals have no RC number (BDX-0010).

## 7. Checker

`python3 -I planning/beads/check_elab.py --conversion` reports 0 errors. The warnings for my files are the seeded RC-404, RC-841 and RC-845 tokens explained in §1, and `ADR-TBA` (the CV-2 placeholder) in BDX-0018 and BDX-0029.
