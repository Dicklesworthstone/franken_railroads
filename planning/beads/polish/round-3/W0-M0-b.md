# Polish round 3, scope W0-M0-b (actor `polish-r3-W0-M0-b`)

**Date:** 2026-11-29 · **Scope:** the 94 issues under "W0-M0-b" in `_partition.json` (ms W0/M0 × WP-03, WP-04, WP-05, WP-06, WP-10, WP-13, WP-15, WP-33).

Every mutation ran with `--lock-timeout 30000 --no-auto-flush --actor polish-r3-W0-M0-b`. Each description change was computed by a scratch script from the live description read at update time. The script applied exact replacements, each matching once, and refused the change if a heading was lost or reordered or if placeholder text appeared. The result was piped to `br update <id> --description-file -`. After every batch, `br dep cycles` reported no cycles and `check_tracker.py --from-db` reported 0 errors and 0 warnings; the last run checked 1074 issues.

What this round did not do:
- It changed no plan bead's title or acceptance field.
- It upgraded no epistemic label.
- It assigned no RC number.
- It created no child and removed no edge.

Scratch files are only under `<scratchpad>/r3-W0-M0-b/`.

## Round size: **medium**

There were 37 changed beads: 22 material and 15 editorial. Most of the material fixes apply round-2 rulings that had not yet reached this scope:
- OR2-35 for BDX-0010;
- OR2-08 for BD-0049;
- CV-9 key files for the six gate beads;
- CV-15 artifact-only e2e for the gate beads;
- CV-8 for the WP-15 beads, which had `cab_step`s with no `frr` verb;
- CV-11 for BDX-0002.

The hand-off audit found four further defects:
- the runner-fault phase disagreed across three beads;
- BD-0068 cited kill keys that BD-0061 never declares;
- BD-0029 logged `frr` calls as sub-records of an `artifact_step`;
- BD-0328's lineage notation disagreed with BD-0327's declared type.

Two operator rulings arrived during the round and were applied before it closed (see "Operator rulings OR3-01 and OR3-02" below):
- OR3-01 (CV-14 quotes): quote markers in eight beads, and one real double declaration (`BlobStore`) resolved;
- OR3-02 (CV-9 key-file shape): the six gate beads now write per-key `[keys.<check-key>]` tables with `filer`.

## Edges added (18; each `--metadata` carries `plan`, `purpose`, `why`; each checked first for existence, reach, cycle, milestone order and rule-34 hits)

| From | To | Purpose | Why |
|---|---|---|---|
| BD-0014 frr-877.3 | BD-0013.1 frr-877.2.1 | build | CV-13: `DpKey`, `TickInterval`, `UtcMillis` named directly |
| BD-0068 frr-gie.1 | BD-0293 frr-rlt.6 | qualification | GATE-HARN-1 record cited at exit (e2e step 3) |
| BD-0068 | BD-0320 frr-rlt.7 | contract | exit evaluator run in e2e step 10 |
| BD-0068 | BD-0063 frr-kao.1 | contract | deadline sweep updates its calendar |
| BD-0068 | BD-0005 frr-6sf.5 | contract | template, key-file schema, BD-0005.1 ledger check (step 8) |
| BD-0068 | BD-0027 frr-neo.3 | qualification | holdout manifests hashed in step 4 |
| BD-0068 | BD-0039 frr-ur0.4 | qualification | CA/MX coverage dispositions for the US-only fallback |
| BD-0068 | BD-0327 frr-ur0.15 | qualification | named main-ladder evidence |
| BD-0068 | BD-0333 frr-6sf.7 | qualification | named main-ladder evidence |
| BD-0293 frr-rlt.6 | BD-0007.3 frr-35w.1.3 | build | its CV-15 e2e runs on the Week-0 runner (cutoff 2026-12-07) |
| BD-0031 frr-neo.7 | BD-0026 frr-neo.2 | qualification | `m0-licence-evidence` receipt |
| BD-0031 | BD-0027 frr-neo.3 | qualification | RolePlan and manifest receipts |
| BD-0031 | BD-0020 frr-lye.2 | qualification | delivery-cursor receipt for MF-2 |
| BD-0031 | BD-0005 frr-6sf.5 | contract | template, key files, ledger check |
| BD-0347 frr-877.11 | BDX-0001 frr-877.12 | contract | `FA_ADMISSION_ENVELOPE` digest compared in e2e step 5 |
| BD-0347 | BD-0005 frr-6sf.5 | contract | template, key-file row, ledger check (step 7) |
| BD-0329 frr-x0j.11 | BD-0327 frr-ur0.15 | contract | names `TopologyLineage::Generated` and `ProjectionReceipt` (C-15); parser-free |
| BD-0025.2 frr-neo.1.2 | BD-0024.1 frr-sjs.1.1 | contract | `Parser::parse` takes `BlobStore`/`BlobRef`, declared once by BD-0024.1 (CV-13, CV-14; OR3-01 audit). It was reached only through the parent's edge |

Tracked lanes (BD-0030, BD-0067, BD-0269) still have no edge from BD-0068, by design (§44.1).

## Acceptance fields corrected (child/BDX beads only, OR1-22)

- **BDX-0002 (frr-rlt.8):** "19 + P steps" → "23 + P steps", adding the three BD-0005.1 ledger plants, to match the description (C-07).
- **BDX-0019 (frr-lye.11):** "unit tests 1-8" → "unit tests 1-12" (the description lists twelve), and the GATE-EPI-7 key file is now named. After OR3-02, a second correction: "declares the eight keys" → "carries this bead's ci-standing and m0-exit-ledger key tables with filer BDX-0019". Under OR3-02 a later exit review that files `m<n>-exit-ledger` must declare that key itself.

## Comments

- frr-rlt.8 and frr-lye.11: the acceptance corrections above (frr-lye.11 has a second comment for OR3-02).
- frr-rlt.3: the OR2-08 rewrite.
- frr-neo.1.2: the `BlobStore` declarer change (OR3-01 audit).

## Changes

### Material (22)

BD-0031, BD-0062, BD-0068, BD-0293, BD-0347 and BDX-0019, listed below, also took the OR3-02 key-file rewrite. BD-0062 and BD-0347 also took OR3-01 markers. Both are described under "Operator rulings OR3-01 and OR3-02".

- **BDX-0010 frr-877.15 (OR2-35).**
  - Emitters folded into Tables 1–4, each checked against its row's condition: 152, 153, 250, 251, 254, 256, 258, 261, 263, 330, 630, 860, 863, 872, RC-525, RC-840, RC-841 and RC-845.
  - The exits-by-family line is corrected to BD-0014's table: RC-314 exits 9; RC-840 and RC-843 exit 7; the marked 6xx rows exit 4, 5 or 6.
  - The review list is renamed the **OR1-21 pending list**. Item (a) gains the round-2 D.3 conditions and BD-0328's adapter-receipt claim refusal, with no numbers.
  - Item (b) records what was folded and what stays open: BD-0025.2 for 250/251, and BDX-0009 for 860.
  - Item (c) gains six emitters to confirm: BD-0036's lane ceiling, BD-0262.3, BD-0324 against 254, BD-0288.1 against 162, the finite-grid CRPS pair, and BD-0298.
  - Item (e) is moved to BD-0052.
- **BD-0014 frr-877.3.**
  - Scope item 5 writes the conversion-proposed numbers without the `RC-` prefix.
  - The e2e records use BD-0048's `artifact_step` shape, run `cargo xtask registry-check` as a CV-8 plain child, and use `violations` predicates.
  - `ProposalRefusal.dp` → `Repair.dp`.
  - The registry review names BDX-0010's OR1-21 pending list as its queue.
  - Direct edge to BD-0013.1.
- **BD-0049 frr-rlt.3 (OR2-08).**
  - `e2e/runner_contract.sh` is artifact-only. The Cab-step path is tested against the `bin/frr` stub inside nested sub-runs, each logged by one outer `artifact_step` over the sub-run's `log.jsonl`, with predicates on validator verdict, records and `child_exit`. This follows BD-0007.3's self-test pattern.
  - Planted outer runs: `green_is_wrong` (exit 2) and `missing_producer` (exit 3).
  - A producer that leaves no object is now phase `output`, not `setup`, matching BD-0048 and BD-0007.3. Test 11 now covers a producer exit treated as data.
  - Checklist "ten" → "twelve" unit tests.
  - A "No Cab edge" note records that the BD-0049 → BD-0053 edge was refused as a cycle.
- **BD-0048 frr-rlt.2.**
  - `runner_fault` phases are defined as `setup | launch | output`.
  - The optional `artifact_step` fields `predicate` and `child_exit` are added, which BD-0007.3's Week-0 records already carry.
  - New rule V12: a fixture `frr` stub is accepted only in a BD-0049/BD-0050 self-test plan (GATE-HARN-4). Test 1 rejects bad phases; test 14 is new.
  - Counts corrected (V7–V12; fourteen tests).
- **BDX-0002 frr-rlt.8.**
  - C-06: `hashes.{expected, actual_primary, actual_restored}`, with `digest` a single sha256 under V6.
  - C-07: step 12 has four `ledger_check/<case>` steps (clean, path-shape, undeclared-key, mutated-record), so the denominator is 23 + P.
  - C-08: P is read from `corpus.toml` and the clean answers from `known_answers_r7.toml`.
  - CV-11/OR2-11: the ported week0_archive_verify summary has `bead: BDX-0002, reruns: BD-0010`, and the `rerun_by` HYPOTHESIS is dropped.
  - Missing object: phase `output`.
  - Acceptance corrected (above).
- **BD-0068 frr-gie.1.**
  - CV-15 e2e, 10 artifact steps:
    - steps 1–3 validate BD-0056's and BD-0064's receipts and BD-0293's record and log, replacing three `cab_step`s;
    - step 8 is BD-0005.1's ledger check;
    - step 10 is `frr-harness exit-eval M0`.
  - The planted run renumbers to step 8.
  - CV-9 key files GATE-HARN-2 and GATE-HARN-4 are added (scope item 6), with the shared-file declarer note.
  - The kill judgments for KILL-KERN-FSDEP and KILL-MAT-2 move under CV-10's implicit key. BD-0061 files CV-7 receipts, not CV-1 records; the old text said "BD-0061's own keys", which BD-0061 never declares.
  - The stale BDX-0019 spelling risk is removed.
  - 8 direct edges.
- **BD-0293 frr-rlt.6.**
  - "Not applicable" e2e → `e2e/m0_harn1_record.sh` (HYPOTHESIS name), run on BD-0007.3's Week-0 runner: run report, record fields, ledger check, BD-0012 use, and a planted undeclared key.
  - Edge to BD-0007.3.
  - Risk noting that the CV-5 batch must skip it.
- **BD-0031 frr-neo.7.**
  - Key files `GATE-SRC-FREEZE.toml` (9 keys) and `GATE-SRC-HOLDOUT.toml` (4 keys), with §11.12 and INT as the plan gives them.
  - "Not applicable" e2e → `e2e/m0_src_gates.sh` (3 steps plus a planted run).
  - OPEN-YC-4's owner, evidence and default are written inline in place of the pointer to BD-0324.4.
  - 4 edges.
- **BD-0062 frr-vw6.3.**
  - Key files: `GATE-SUITE-1.toml` (five keys, shared with BD-0347) and `GATE-FSIM-RECONV.toml`.
  - "Not applicable" e2e → `e2e/m0_suite_admissions.sh` (6 steps): plan-check, two plants, check-lifts, ledger check, and record/admission digests with the licence decision.
- **BD-0347 frr-877.11.**
  - Check key `fa-money-core`, declared in `GATE-SUITE-1.toml`.
  - E2E fields use BD-0048's `artifact_step` shape.
  - Step 7 runs the ledger check; denominator 7.
  - 2 edges.
- **BDX-0019 frr-lye.11.**
  - Key file `GATE-EPI-7.toml` with the 8 keys.
  - A failure meaning for each of tests 1–12.
  - E2E fields corrected: `duration_ms` and `alloc` are not Cab-only.
  - Step 6 validates the filed records and the key file and writes nothing.
  - The stale `gate-epi-7` spelling notes are removed (OR2-34 is done).
  - Acceptance corrected.
- **BD-0328 frr-x0j.10.**
  - C-11: test 2 and e2e step 5 also plant a `frr-gen` → `frr-net` import.
  - C-12: scope item 6 is the entry point `cargo xtask gen-world --card <id> --report <path>`, with a `--claim` flag; both names are HYPOTHESIS.
  - C-13: BD-0330 owns the launcher `xtask sealed-launch`, and this bead never opens a sealed run.
  - C-14: the lineage now uses BD-0327's declared `TopologyLineage::Generated { grammar }`, which corrects the old `Generated(grammar, parameters)` under CV-14. The parameter card travels in the manifest, and the projected-meso variant is proposed to BD-0327.
  - CV-8: e2e steps 2, 3 and 6 were `cab_step`s with no `frr` verb and are now `artifact_step`s. The public claim uses the CV-6 wording; denominator 7.
- **BD-0329 frr-x0j.11.**
  - C-15: names `frr-net-schema` and adds its edge.
  - CV-8: four `cab_step`s with no `frr` verb are now `artifact_step`s over the harness driver.
- **BD-0065, BD-0066, BD-0067 (frr-x0j.1, .2, .3).** CV-8: each had `cab_step`s with no `frr` verb at M0, which became `artifact_step`s over a driver or `gen-world` report. Their refusal predicates name the refusal kind rather than a CV-3 exit.
- **BD-0029 frr-neo.5.**
  - Multi-verb leftover: old step 15 logged `frr src query` calls as sub-records of an `artifact_step`. It is now split into `cab_step`s 15–17 plus a comparison step 18; denominator 18.
  - `frr src promote` → `frr src admit --promote`, per BD-0052's consolidation map (OR2-35).
  - `artifact_step` fields follow BD-0048.
- **BD-0026, BD-0027 (frr-neo.2, .3).** Verb forms follow BD-0052's registered `src` row (OR2-35): `frr src register --adopt-week0` and `frr src register --holdouts`, in scope, e2e and CV-8 lines. This closes C-16, option (b): all of BD-0026, BD-0027, BD-0029 and BD-0030 reach BD-0053, and the `src` rows now exist.
- **BD-0016, BD-0345 (frr-877.5, .9).** Their `artifact_step` records carried BD-0049's full Cab field list, with `exit_code` and `refusal_code` filled. They now use BD-0048's `artifact_step` shape, and the asserted code (RC-106, RC-531) moves into the report predicate.
- **BD-0025.2 frr-neo.1.2 (OR3-01 audit, CV-14).** It listed `trait BlobStore` as its own `frr-src` deliverable, and BD-0024.1 listed the same trait as `frr-store`'s. It now imports `BlobStore` and `BlobRef` from BD-0024.1, with a direct edge; details below.

### Editorial only (15)

- **BD-0025.5, BD-0029.5 and BD-0030:** use BD-0052's registered verb forms and labels.
- **BD-0328.1:** its pointer to BD-0066's step 5 now names an `artifact_step`.
- **BD-0065.1, BD-0065.2 and BD-0065.3:** their pointers to the parent's steps use the new step names and kinds.
- **BD-0060:** "V1–V11" → "V1–V12".
- **BD-0019, BD-0020, BD-0022, BD-0024, BD-0025 and BD-0346 (OR3-01):** quote markers naming the declarer, added before blocks that reproduce another bead's types. No block was deleted or edited.
- **BD-0024.1 (OR3-01):** its consumer list now says that BD-0025.2 imports `BlobStore` and `BlobRef`.

### Read, left unchanged (57)

All other scope issues. The "Not applicable" e2e lines on library beads are correct: none has a binary or verb. Blanket failure-meaning statements at the head of the test lists in BD-0021.1, BD-0021.2, BD-0022.x and BD-0023.x are acceptable as written. BD-0029's per-child index carries its meanings in the children. BD-0019.1's flagged items were moved to other beads.

**Spelling of conversion-proposed codes.** BDX-0001 and BD-0346 keep the `RC-` prefix on 160, 161, 261 and 543. Both already label these codes "BDX-0010, conversion-proposed", and ten beads outside the scope do the same. A partial fix would make the tracker less consistent, so the spelling is left for an operator ruling (P-4).

## Operator rulings OR3-01 and OR3-02 (applied before close)

### OR3-01: CV-14 quotes

**Method.** A read-only scratch audit listed every type declared in a code block (`struct`, `enum`, `trait` or `type`, with or without `pub`) by more than one bead, where at least one of those beads is in scope. There were 66 such names. One of them, `Row`, is `Parser`'s associated type and travels with the `Parser` quote. An early `UnresolvedReason` hit disappeared when BD-0182.3 renamed its type `PeriodicUnresolvedReason` during this round. For each name:
- the declarer was found from the beads' own ownership statements and the §35.1 homes;
- each other copy was checked for a quote marker;
- each copy's body was compared with the declarer's.

A quote counts as matching when, after comments, whitespace, trailing commas and `pub` are removed, it has the declarer's fields, field order and types. Reflowed or comment-free copies therefore match. No quoted block was deleted.

**In scope, unmarked, now marked.** Each marker names the declarer and says the block is quoted, never redeclared:
- BD-0062 and BD-0347: `ConsumerAdmission`, `FoundationPin`, `PinnedArtifact`, `Consumption`, `ArithmeticClass`, `ProblemClassId` and `DeterminismClassId`, from BD-0333.4.
- BD-0346: `MoneyRegistryBinding`, `Money`, `Currency` and `MoneyFault` from BD-0012.3; `Rounding` from BD-0012.2.
- BD-0020: `VisibilityRelation`, from BD-0025's block, which BD-0025.2 declares in `frr-src`. Because `frr-claim` sits below `frr-src`, the marker says Gauge neither declares nor imports the type.
- Parent beads quoting their children:
  - BD-0019: `Claim` and `ScopeKey`, from BD-0019.2;
  - BD-0022: the forecast types, from BD-0022.1 and BD-0022.2;
  - BD-0024: the store contract, from BD-0024.1;
  - BD-0025: a pointer at the start of its 230-line block to the existing **Declarers** note.

**In scope, already marked.** These were left alone:
- BD-0022 and BD-0022.1 quote BD-0013.3's clock types ("owned there, copied for reference");
- BD-0345 quotes BD-0013.1;
- BDX-0001 quotes BD-0012.3;
- BD-0025's own block has its Declarers note.

**Drift.** No in-scope quote has drifted. BD-0320's `GateReceipt`, `CheckKind`, `Denominator`, `HostAllocation`, `SampleRule`, `ScopeAxis`, `GateUseDecision` and `PartnerOperatingScope` match their copies in BD-0005, BD-0069, BD-0071, BD-0175, BD-0292 and BD-0319.

**One real double declaration.** `trait BlobStore` was a deliverable of both BD-0024.1 (`frr-store`) and BD-0025.2 (`frr-src::parse`). CV-14 picks BD-0024.1:
- the plan's own comment calls the trait the "read side of `frr-store` (§33)";
- BD-0024.2's `MemoryStore` implements it and cannot reach `frr-src`;
- `frr-store` sits below `frr-src` in §35.1.

BD-0025.2 now imports `BlobStore` and `BlobRef`, through the new direct edge. P-15 carries the matching change to BD-0032 and BD-0032.1.

### OR3-02: one key file per gate, with a filer for each key

Each gate bead in scope now writes its keys as its own `[keys.<check-key>]` tables with `filer = "<bead>"`, `kind`, `criterion` and `since`. It creates the file only if it files first, and never edits another filer's table. The beads and their keys:
- BD-0031: GATE-SRC-FREEZE (nine keys) and GATE-SRC-HOLDOUT (four keys).
- BD-0062: five GATE-SUITE-1 keys and `m0-week4-first-evaluation` for GATE-FSIM-RECONV.
- BD-0347: `fa-money-core` for GATE-SUITE-1, in the same file as BD-0062's tables.
- BD-0068: `m0-exit-commit-*` for GATE-HARN-2 and GATE-HARN-4. Its risk bullet about a missing per-key declarer was removed, because OR3-02 settles it.
- BD-0293: `week1-harness` for GATE-HARN-1.
- BDX-0019: only `ci-standing` and `m0-exit-ledger`. It no longer pre-declares `m1-exit-ledger` … `m6-exit-ledger`, because BD-0005.1 rejects a receipt whose writer is not the key's filer. Each later exit review declares its own key (P-11). The acceptance field was corrected to match (OR1-22).

Two related fixes were made in the same pass:
- **`kind` values.** `kind = "INT"` became `kind = "Integrity"` in BD-0031, BD-0062, BD-0068, BD-0347 and BDX-0019. BD-0005 types the field as `CheckKind`, whose variant is `Integrity`. `[INT]` is the register's tag, and BD-0293 and BD-0005's kill-judgment template already wrote `Integrity`.
- **Old shape removed.** No in-scope bead still names a file-level `declared_by` or `[[key]]` arrays.

## Proposals (operator or other scopes; no action taken)

- **P-1 (operator, CV-5 batch).** Skip BD-0293 when adding BD-0049 runner edges. Its record is due 2026-12-07, so its e2e runs on BD-0007.3's Week-0 runner, which now has a direct edge.
- **P-2 (W0-M0-a, BD-0005 and BD-0005.1). Superseded by OR3-02.** The ruling answers the question this proposal raised; the in-scope side is applied. What remains for BD-0005's owner:
  - BD-0005's `_template/gate-keys.toml` and design text, and BD-0005.1's `_schema.toml` and `ledger/undeclared-key` rule, still describe a file-level `declared_by` with `[[key]]` arrays. Move them to `[keys.<check-key>]` tables with `filer`, and add a rule that rejects a receipt whose writer is not the key's filer.
  - State that `kind` is serialized as the `CheckKind` variant (`"Integrity"`), not the register tag `INT`.
  - Other scopes' gate beads that write `kind = "INT"` or `declared_by` need the same pass.
- **P-3 (owner of BD-0327, frr-ur0.15).** Change `TopologyLineage::Generated { grammar }` to `{ grammar, parameters }`, so the parameter card is part of the lineage. Add `ProjectedMeso { meso_receipt: ContentHash }` (HYPOTHESIS name) for BD-0237.2's labelled synthetic micro (C-14). BD-0237.2's test 8 then names the variant, and its `Generated(grammar, parameters)` notation should follow BD-0327.
- **P-4 (operator).** Rule one spelling for conversion-proposed codes outside BDX-0010. BD-0014 now says that BDX-0010 writes them without `RC-` until review. Beads writing `RC-1xx/2xx/5xx/8xx` for proposed numbers:
  - in scope: BDX-0001 and BD-0346;
  - outside scope: BD-0103, BDX-0006, BDX-0024, BD-0104, BD-0082.x, WP-21, BD-0273, BD-0084, BD-0330 (RC-860) and BD-0168.3.
- **P-5 (other scopes, editorial).** "V1–V11" → "V1–V12" (BD-0048's new V12) in BD-0104, BD-0180, BD-0299, BD-0230.5, BD-0231.1, BD-0231.4, BD-0239.1, BD-0240.3 and BD-0366.2. The old range is incomplete but not wrong: V12 only rejects stub plans.
- **P-6 (all scopes).** Look for `artifact_step` records that list BD-0049's full Cab field set. BD-0014, BD-0016 and BD-0345 had this defect in this scope. The fix is BD-0048's shape (`object`, `digest`, `predicate`, `child_exit`, `verdict`, `duration_ms`, `alloc`, with null Cab-only fields), with any asserted code in the predicate.
- **P-7 (BDX-0021's owner).** It writes a producer's nonzero exit as `runner_fault (phase setup)`. Under BD-0048's phase definitions:
  - a producer that cannot start is `launch`;
  - one that leaves no object is `output`;
  - a nonzero exit with an object is `child_exit` data.
- **P-8 (M1 owner of BD-0082).** BD-0328 now pins `cargo xtask gen-world --card <id> --report <path>` as its entry point. The name is still HYPOTHESIS, but BD-0082's "HYPOTHESIS until BD-0328 pins its entry point" can now cite BD-0328's scope item 6.
- **P-9 (W0-M0-a, BD-0052).** BD-0026, BD-0027, BD-0029, BD-0025.5 and BD-0029.5 now use the registered forms. Remove them from the consolidation map's "still using the old spelling" column.
- **P-10 (BDX-0009 and BD-0025.2 owners).** BDX-0010's (b) list keeps two emitter requests open. Either name the 860 refusal BDX-0009 raises (if any), or name the 250/251 condition in BD-0025.2's evidence-cut objects.
- **P-11 (later exit reviews BD-0176, BD-0224, BD-0242, BD-0249, BD-0256, BD-0263).**
  - Append your `[keys.m<n>-exit-commit-mutation]` and `[keys.m<n>-exit-commit-e2e]` tables, with your own `filer`, to `GATE-HARN-2.toml` and `GATE-HARN-4.toml` (OR3-02).
  - Declare your own `[keys.m<n>-exit-ledger]` table in `GATE-EPI-7.toml` before filing the extract. BDX-0019 no longer declares it for you. BD-0176's "this review names no key of its own for GATE-EPI-7" is now wrong under OR3-02.
  - File each standing kill's `m<n>-exit-kill-judgment` under CV-10, as BD-0068 now does for KILL-KERN-FSDEP and KILL-MAT-2.
  - Use BD-0068's CV-15 e2e shape: receipts validated, then the ledger check, then `exit-eval`.
- **P-12 (operator, carried from round 2).** BD-0328's title and first line still read `frr-net::schema`. That is a true module path under OR2-01, but not the crate name. The title is a plan field.
- **P-13 (BD-0014 review, recorded in BDX-0010).** A public-network claim attempted in a clean checkout without its adapter receipt (BD-0328) has no code. It is on the OR1-21 pending list, and 860 is not assumed.
- **P-14 (harness commands, D-23).** `frr-harness validate-log` and `frr-harness exit-eval` are harness CLIs, not Cab verbs. They need no BD-0052 row and no BD-0014 code. Every e2e step that uses them is an `artifact_step` (CV-8, CV-15).
- **P-15 (BD-0032 and BD-0032.1 owners, CV-14).** Both name BD-0025.2 as the owner of `BlobStore`. BD-0032.1's marker reads "reproduced from BD-0025's block (BD-0025.2 declares the types in `frr-src::parse`)". `BlobStore` and `BlobRef` are BD-0024.1's (`frr-store`), so name that bead for those two. `frr-ingest`'s snapshot-scoped implementation is unaffected.
- **P-16 (other scopes, OR3-01: unmarked quotes).** Each of these blocks matches its declarer but carries no marker:
  - BD-0054: `IdemKey` (BD-0012.5) and `RetryClass` (BD-0014).
  - BD-0105: `EntityKey` and `EntityKind` (BD-0012.1); `Phase` and `EventKey` (BD-0013.1). Its note "all types in this block are private to `frr-kernel`" is wrong for these four, which §35.1 homes in `frr-core::key`.
  - BD-0126: `DpKey` (BD-0013.1).
  - BD-0126.1: `DpKey`, `AccessClass` and `DeskId` (BD-0013.1 and BD-0012.5).
  - BD-0129: `AccessClass` (BD-0012.5).
  - BD-0171: `AmountResult` (BD-0344).
  - BD-0319: `CurrentUseView` and `EvidenceRead` (BD-0019.4).
- **P-17 (other scopes, OR3-01: drifted quotes).**
  - BD-0129's `DeliveryCursor.principal` is `PrincipalId`; BD-0013.1 declares `PrincipalRef`.
  - BDX-0020's `RecipeBody`, which it names as BD-0019.4's type, has `start_event`/`end_event: Option<EventRuleRef>` and no `containments`. BD-0019.4 declares `start_events`/`end_events: BTreeSet<EventRuleRef>` and `containments: Vec<Containment>`.
- **P-18 (BD-0135.3 and BDX-0012 owners, CV-14).** `Signature` and `SigAlg` (and `KeyId`, by BD-0012's child table) are declared by BD-0012.5 in `frr-core`. BD-0135.3 credits BDX-0012. BDX-0012's scope item 5 declares them again in prose, and its own HYPOTHESIS says it imports them if another bead owns them. Name BD-0012.5 in both, and drop BDX-0012's second declaration.

## Steady-state signal

- (a) **22** beads with a material change;
- (b) **15** beads with editorial changes only;
- (c) **57** beads read and left unchanged.

**Judgment.** A fourth round in this scope would probably find a handful of material defects, not more. OR3-02 settled P-2, the shared key-file declarer, on the in-scope side. The full type-declaration audit for OR3-01 found one real double declaration (`BlobStore`) and no drift in scope. The remaining in-scope risk is concentrated in two open proposals. P-3 is the `TopologyLineage` variants in BD-0327. P-4 is the spelling of proposed codes. The quote defects P-15 to P-18 sit in other scopes. Until the operator or the owning scopes rule on them, those items will resurface as defects. The new HYPOTHESIS names also need confirmation by their owners: `gen-world`, the e2e drivers, `m0_harn1_record.sh`, `m0_src_gates.sh`, `m0_suite_admissions.sh` and `child_exit`. Neither of these is a structural defect.
