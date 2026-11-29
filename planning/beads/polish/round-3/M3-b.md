# Polish round 3, scope M3-b (ms:M3 × WP-49, WP-50, WP-53, WP-54, plus BDX-0029 and BDX-0031)

**Actor:** `polish-r3-M3-b` · **Date:** 2026-11-29 · **Status:** complete.

After every batch, `br dep cycles` found no cycle and `check_tracker.py --from-db` reported 0 errors and 0 warnings. The last run checked 1074 issues.

Every mutation used `--lock-timeout 30000 --no-auto-flush --actor polish-r3-M3-b`, and every edge carries `{"plan":"polish round 3","purpose":…,"why":…}`. I made no deletes, closes, dep removals, status changes, syncs or web access, and invented no RC numbers. Every epistemic label was kept, and plan-bead titles and `acceptance_criteria` fields are unchanged. The OR1-22 child and BDX corrections are listed in §3.

## 1. The two scope jobs

| Job | Result |
|---|---|
| **BDX-0031 under OR2-25** | **Created as `frr-rka.9`**, a child of WP-39 (kind test, M3, label `seed:polish`). Title: "test: T-ECON-14 (was B5 T-014), the deferred branch hindcast: option-aware branch rankings scored against STB docket outcomes, survivor-selected by construction (E095)". See the details below. |
| **BD-0233.4 for OR2-15** | **Done.** I re-read BD-0203.5 (updated 16:46) and M2-b's cause table. See the details below. |

**BDX-0031 details.**
- **Strata:** VoluntarySale is scored. OfaSale and Abandoned are report-only.
- **Verdicts:** `Consistent`, `Inconsistent{cases}`, `NotDiscriminating` and `NotRun{cause}`.
- **Run condition:** five parts, one of which is at least three admitted voluntary sales.
- **Runs:** `cargo xtask t-econ-14 freeze|score`, with manifests `studies/t-econ-14/cases.toml` and `outcomes.toml`.
- **Caveat:** weakness `SurvivorSelected` (E095), with `reality = "no-claim"`.
- **Tests and e2e:** 12 unit tests. `e2e/m3_econ14_branch_hindcast.sh` has denominator N + 6, or a 2-step plan when the run condition fails.
- **Receipts:** under `docs/delivery/receipts/BDX-0031/`. A `NotRun` outcome writes the event `docs/delivery/events/<date>-t-econ-14-notrun.md`.
- **Plan references:** G-CAP-8 is cited at §25.15 and GB-CAP-3 at §25.14.
- **Edges:** BDX-0008 [build], BD-0200 [build], BD-0026 [contract], BD-0027 [contract] and BD-0005 [qualification].

**BD-0233.4 details.**
- The guards on `frr regime show`, `frr regime branch` and regulatory `frr econ cost` build an `OutputQuery` and call `output_causes`. They never call `jurisdiction_standing` alone, and they keep no state.
- All three causes are cited by their exact names: `KillReg1Suspended`, `GateReg1BlockedScope` and `GateReg1RevisionNotAudited`.
- One refusal lists every cause in the fixed order. Its code is the suspension refusal's code when cause 1 is present, and otherwise 258.
- Tests 11–13 are new, including `both_causes_listed`, and e2e steps 7–15, 23 and 24 cover the guards.
- The title was extended to name the guarded verbs and `output_causes`, and the child acceptance was rewritten (OR1-22).

## 2. Operator messages handled during the round

- **OR3-01 (CV-14 quotes).** I scanned every scope bead for type declarations that some other bead also declares, with or without `pub`. One case was found and fixed. BD-0292 carried an **unmarked** copy of `GateReceipt` and `PartnerOperatingScope` that had **drifted** from BD-0320: it had different field comments and an older `Verdict` line. It is now a marked quote of BD-0320's current text ("Reproduced from BD-0320, which declares it; imported here, never redeclared"). The bead-specific notes moved into prose. No quoted block was deleted. There are no other duplicate declarations in scope.
- **OR3-02 (one key file per gate, `[keys.<check-key>]` with `filer`).** Applied to every gate bead in scope: BD-0232, BD-0233 (parent text), BD-0233.1, BD-0233.2, BD-0238, BD-0241, BD-0242, BD-0292, BD-0294 and BDX-0029. The changes in each bead:
  - `declared_by` and `[[key]]` rows are gone.
  - Each key is a table with this bead's own key as `filer`.
  - The bead appends its own tables, creates the file only if it files first, and never edits another filer's table.
  - Key-file tests and e2e steps now assert the `filer`.
  - BD-0232's test also plants a key table with the wrong filer, which must fail BD-0005.1's filer check.

  No scope bead still has the old shape.
- **OR2-15 reminder.** Already satisfied; see §1. M2-b's cause table matches BD-0233.4's names.

## 3. Changes, by bead

### Material

**Acceptance corrections (OR1-22):**
- BD-0233.1, BD-0233.2, BD-0233.3 and BD-0233.4: the acceptance was rewritten to match the new scope, steps and tests.
- BDX-0029: the path `kill-dec-1` is corrected to `KILL-DEC-1` (CV-1), and the declared key file is named.

**Gate beads: key files and artifact-only e2e (CV-9, CV-15)**

| Bead (id) | What changed and why |
|---|---|
| BD-0242 (frr-s6k.1) | **C-70 applied in full:** (a) the stale BDX-0028 sentence was rewritten; (b) KILL-GYM-FA is cited with both judgments and `uses/M3-exit/KILL-GYM-FA.md`; (c) arm (c) is read from `docs/delivery/receipts/BD-0276.3/<date>-arm-c-handoff.json`. Scope item 10 covers the key files: it creates GATE-PROGRAM-M3.toml and appends `m3-exit-ledger`, `m3-exit-commit-mutation` and `m3-exit-commit-e2e` to GATE-EPI-7.toml, GATE-HARN-2.toml and GATE-HARN-4.toml respectively. Tests 2–17 gained failure meanings, and tests 23–26 are new. The e2e has 10 artifact-only steps; step 10 is BD-0320's evaluator, and negative run (vii) is new. The close evidence names the OR2-06 lane, the PO kill lists were corrected, and the plan references were extended. The acceptance field is untouched. 11 edges. |
| BD-0233.3 (frr-0bv.1.3) | Steps 23 (`ca_blocked_row_internal_refused`) and 24 (`ca_public_both_causes`) are new, and the denominator is 24. Self-check test 7 (`blocked_scope_mutant`) is new, giving seven mutants. Fixture ledgers A, B and C. Acceptance updated. 7 edges. |
| BD-0233.1 (frr-0bv.1.1) | The key file is KILL-REG-1.toml with `[keys.m3-quarterly-audit]`; BD-0208.2 is the first filer. Its blocked scopes feed `GateReg1BlockedScope`. New artifact-only `e2e/m3_rulebook_audit_record.sh` (5 steps). Acceptance updated. 6 edges. |
| BD-0233.2 (frr-0bv.1.2) | The key file is GATE-CREW-4.toml with `[keys.ca-verifier-run]`. New artifact-only `e2e/m3_crew4_record.sh` (6 steps). Tests 3 and 6 gained failure meanings. Acceptance updated. 2 edges. |
| BD-0232 (frr-8vq.3) | A key-files paragraph covers eight files: GATE-ASSET-1 (BD-0176 may create it), GATE-ASSET-2, GATE-MOW-1…3, GATE-REG-3 (created by BD-0091, with rows from BD-0121), KILL-MOW-1 and KILL-ASSET-1. New `e2e/m3_section_gang_gates.sh` (15 steps) and test `key_files_declare_own_keys`. "BD-0005 … reached transitively" is replaced by direct edges. 6 edges. |
| BD-0238 (frr-40q.4) | Scope item 9 covers the key files: it creates GATE-NET-OSM, KILL-NET-3, GATE-NET-IDENT, GATE-SUITE-8 and KILL-SUITE-1, and appends `[keys.m3-mf16-refresh]` to BD-0079's GATE-NET-BORDER.toml. E2E steps 8 (key files) and 9 (ledger check) replace the `xtask plan-check` step; the summary is now 9/9. 2 edges. |
| BD-0241 (frr-y9z.3) | The e2e said "Not applicable … `xtask plan-check`". It is replaced by the artifact-only `e2e/m3_rail_mill_gates.sh` (10 steps). The key files are GATE-MAT-4, GATE-GEN-INDEPENDENT, GATE-ASSET-3, -4 and -5, and KILL-PHYS-GYM (`m3-kill-judgment` is not the implicit exit key). New test `key_files_declare_own_keys`. The text "BD-0178 reached through BD-0181 → BD-0299" is replaced by a direct edge. No edge makes BD-0241 a predecessor of BD-0242. 2 edges. |
| BD-0292 (frr-s6k.2) | Step (3) was a `cab_step` running `frr doctor`; it is now BD-0320's evaluator as an `artifact_step`. Steps (6) (key file) and (7) (ledger check) are new, and the denominator is now 7. New key file KILL-AUTH-SHADOW.toml (`month18`, `month18-later-evidence`) and new test 11. Tests 1 and 3–8 gained failure meanings. The OR3-01 quote fix is described in §2. No edge was added: rule 23 still holds, and the BD-0005 edge covers BD-0005.1. |
| BD-0294 (frr-ugx.4) | Appends `[keys.part-iii-external-sets]` to GATE-PLAN-2.toml (BD-0099 creates it; BD-0218 holds part ii). New e2e steps `key_file` and `ledger_check`; the denominator is now sets + 3. 3 edges. |
| BDX-0029 (frr-rka.8) | Acceptance path case corrected (OR1-22) and the design bullet "Path spelling" updated. Appends `[keys.m3-second-review]` to BD-0202.2's KILL-DEC-1.toml. The step 7 predicate now covers the key file and the ledger check; the 2- and 7-step plans are kept. 2 edges. |

**Direct-edge additions (CV-13), each with a matching Dependencies line.** Most of these replace "reached through" wording.

| Bead (id) | Producer named |
|---|---|
| BD-0230.1 (frr-8vq.1.1) | BD-0102 card schema |
| BD-0230.2 (frr-8vq.1.2) | BD-0103 `Reg213_237State` skeleton and types |
| BD-0231 (frr-8vq.2) | BD-0291 `gen:corridor-fallback/v1` |
| BD-0231.4 (frr-8vq.2.4) | BD-0014 `registries/refusals.toml` |
| BD-0231.5 (frr-8vq.2.5) | BD-0102.1 `frr-assets` lineage; BD-0179 Hertz check |
| BD-0237.3 (frr-40q.3.3) | BD-0153 `frr-recon::ident`; BD-0219.4 `frr study run` |
| BD-0237.4 (frr-40q.3.4) | BD-0153; BD-0219.4; BD-0305 `RailProfile`. The child is outside every rule-34 closure. |
| BD-0237.5 (frr-40q.3.5) | BD-0077 M1 census manifest and receipt |
| BD-0239 (frr-y9z.1) | BD-0061 `no-upstream-critpath` rule |
| BD-0239.1 (frr-y9z.1.1) | BD-0177 manifest format; BD-0286 `rights_disposition` receipt |
| BD-0239.2 (frr-y9z.1.2) | BD-0178 Paris check; BD-0179 Hertz and CWR control |
| BD-0239.3 (frr-y9z.1.3) | BD-0178 R4 Paris reproduction |
| BD-0240.2 (frr-y9z.2.2) | BD-0178 published-fit reproduction and enclosure types |
| BD-0299.2 (frr-y9z.4.2) | BD-0178 `ResponseSurface` and `GeneratorReceipt`; BD-0179 `PhysicsGenerator` hook |
| BD-0304 (frr-0bv.4) | BD-0087 versioned rows and SRC-CA-022 binding [build] |
| BD-0304.3 (frr-0bv.4.3) | BD-0014 refusal registry. The stale "step 12" is now step 22, `regime_branch_08_00`. |

### Editorial only

| Bead (id) | Change |
|---|---|
| BD-0233 (frr-0bv.1) | Describes the children's scripts. The parent files no record and ships no script. Adds the key-file (OR3-02) and OR2-15 bullets. |
| BD-0237 (frr-40q.3) | The "Reached through BD-0189's closure" line now names the children that hold the direct edges. |
| BD-0287 (frr-0bv.3) | The stale reference to `e2e/m3_rulebook_v1.sh` step 12 is now step 22, `regime_branch_08_00`. |
| BD-0304.1 (frr-0bv.4.1) | Tests 2 and 11 gained failure meanings. |
| BD-0304.2 (frr-0bv.4.2) | Test 9 gained a failure meaning. |
| WP-50 (frr-0bv) | BD-0233.4 is now described as calling `output_causes`, with both OR2-15 causes; BD-0233.3 has 24 steps, not 22. |

## 4. Edges added (75 blocking, plus the parent link BDX-0031 → WP-39)

Every edge was cycle-checked before it was added, and none breaks milestone order or rule 34.
- BDX-0031 → BDX-0008 [build], BD-0200 [build], BD-0026 [contract], BD-0027 [contract], BD-0005 [qualification]
- BD-0233.4 → BD-0087 [contract], BD-0203 [build], BD-0207 [build], BDX-0010 [contract], BD-0014 [contract], BD-0208 [contract]
- BD-0233.3 → BD-0203.5 [contract], BD-0304 [contract], BD-0207 [build], BD-0092 [contract], BDX-0010 [contract], BD-0233.4 [qualification], BD-0014 [contract]
- BD-0242 → BD-0227, BD-0224, BD-0208, BD-0202, BD-0203.5, BD-0051 and BDX-0019 [qualification]; BD-0320 [build]; BD-0063, BD-0005 and BDX-0010 [contract]
- BD-0233.1 → BD-0203.5 [contract], BD-0089 [contract], BD-0208 [qualification], BD-0304 [contract], BD-0360 [contract], BD-0005 [qualification]
- BD-0233.2 → BD-0304 [qualification], BD-0005 [qualification]
- BD-0232 → BD-0285 [qualification], BD-0102 [contract], BD-0091 [contract], BD-0005 [qualification], BD-0176 [contract], BD-0121 [contract]
- BD-0238 → BD-0005 [qualification], BD-0079 [contract]
- BD-0241 → BD-0178 [qualification], BD-0005 [qualification]
- BD-0294 → BD-0099 [contract], BD-0005 [qualification], BD-0218 [contract]
- BDX-0029 → BDX-0008 [contract], BD-0005 [qualification]
- The 23 CV-13 edges in the "Direct-edge additions" table in §3.

**Checked and deliberately not added**
- Cycle-prevented:
  - BD-0233.4 → BD-0233.1. The guard reads the M3 audit record at run time, but BD-0233.1 waits on BD-0233.4.
  - BD-0284.2 → BD-0230.2 (the witness).

  Both texts say the read happens at run time.
- BD-0233.3 → BD-0173. Only BD-0173's argument shape is reused (HYPOTHESIS, OR1-C07); no type, file or receipt is named.
- BD-0233.1 → BD-0206.4. The audit record it pairs with is BD-0208's, and that edge exists.
- BD-0292 → BD-0063, BD-0274 and BD-0252. These are held back by rule 23; see P5.

The round-2 and operator edges on scope beads (5) all appear in their beads' text, and every round-3 edge has a matching Dependencies line.

## 5. Other checks with no change needed

- **OR2-01 consumer side.** No scope bead names `frr_net::schema` types or puts schema types in `frr-net`. BD-0237's children work in `frr-net-sa`, `frr-gen`, `frr-infer` and `frr-bench`.
- **CV-11 `reruns:`.** No scope bead reruns another bead's script as its own evidence. BD-0237.1–.6 are steps of their parent's script, whose summary names `bead BD-0237`; BD-0233.4's steps are in BD-0233.3's script. Every summary `bead` field names the script's shipper.
- **Failure meanings.** An automatic sweep of every unit test in scope now finds none without a failure meaning.
- **Multi-verb e2e steps.** None in scope.
- **Gate e2e.** No gate bead in scope says "Not applicable", runs `xtask plan-check` in its e2e, or has a `cab_step`.

## 6. Proposals for other scopes and the operator

- **P1 (M2-b: WP-39, BDX-0008, BD-0200.4).** WP-39's child map, and the out-of-scope lists of BDX-0008 and BD-0200.4, should name BDX-0031 as T-ECON-14's owner (OR2-25).
- **P2 (owner of BD-0224).** E2E step 12 of the M2 exit review is still a `frr doctor` `cab_step`. Under CV-15 it should be BD-0320's evaluator as an `artifact_step`.
- **P3 (W0-M0-a: BD-0005, BD-0005.1).** The key-file schema text still lists `gate`, `declared_by`, `owner_row` and `[[key]]`. It should be restated in OR3-02's shape, `[keys.<check-key>]` with `filer`, and the filer-check rule should get a name. The M3-b beads cite it as "BD-0005.1's filer check (OR3-02)" so they can pick up the name later.
- **P4 (M1 and M2 scopes).** These first filers still describe their key files in the old `[[key]]`/`declared_by` shape:
  - BD-0079 (GATE-NET-BORDER)
  - BD-0121 (GATE-REG-3)
  - BD-0208.2 (KILL-REG-1)
  - BD-0202.2 (KILL-DEC-1)

  BD-0176, BD-0091, BD-0099, BD-0218, BDX-0019 and BD-0227 already use the OR3-02 shape.
- **P5 (operator: rule 23 versus CV-13).** BD-0292 names BD-0063's OD-11 calendar row, BD-0274's month-9 section and BD-0252's M-P admission record as "read, not waited for", so it has no edges to them. CV-13 asks for direct edges, while §44.4 rule 23 keeps the dated filer's closure free of late producers. A ruling is needed on whether rule 23 overrides CV-13 here.
- **P6 (first filers of GATE-HARN-2 and GATE-HARN-4).** BD-0242 appends its exit-commit keys to these files. Whichever earlier bead files first should say that it creates them (OR3-02).

## 7. Steady-state signal

The round covered 63 scope issues, plus BDX-0031, which was created.

- **(a) Changed materially: 28.** BDX-0031 (new), BD-0233.4, BD-0233.3, BD-0242, BD-0233.1, BD-0233.2, BD-0232, BD-0238, BD-0241, BD-0292, BD-0294, BDX-0029, BD-0230.1, BD-0230.2, BD-0231, BD-0231.4, BD-0231.5, BD-0237.3, BD-0237.4, BD-0237.5, BD-0239, BD-0239.1, BD-0239.2, BD-0239.3, BD-0240.2, BD-0299.2, BD-0304, BD-0304.3.
- **(b) Changed editorially: 6.** BD-0233, BD-0237, BD-0287, BD-0304.1, BD-0304.2, WP-50.
- **(c) Read and left unchanged: 30.** BD-0230, BD-0230.3, BD-0230.4, BD-0230.5, BD-0231.1, BD-0231.2, BD-0231.3, BD-0237.1, BD-0237.2, BD-0237.6, BD-0240, BD-0240.1, BD-0240.3, BD-0284, BD-0284.1, BD-0284.2, BD-0284.3, BD-0284.4, BD-0285, BD-0285.1, BD-0285.2, BD-0285.3, BD-0285.4, BD-0287.1, BD-0287.2, BD-0299, BD-0299.1, WP-49, WP-53, WP-54.

**Judgment on a round 4.** Most of this round's material changes came from rules introduced this round: CV-9 key files with OR2-09 and OR3-02, CV-15 artifact-only gate e2e, CV-13 direct edges, and the OR2-15 and OR2-25 rulings. The defects of the older kind were few:
- two stale step numbers (BD-0287, BD-0304.3);
- BD-0292's `frr doctor` `cab_step` and its drifted, unmarked type quote;
- BD-0241's "Not applicable" e2e;
- BDX-0029's acceptance path case;
- tests without failure meanings (BD-0242 tests 2–17, BD-0292 tests 1 and 3–8, BD-0233.2 tests 3 and 6, BD-0304.1 tests 2 and 11, BD-0304.2 test 9);
- WP-50's stale guard description.

A round 4 under the same rules should find no more than a handful of material defects in M3-b. The main remaining risk is a further ruling: P3's rule name, or P5, could touch the key-file tests and BD-0292 again.
