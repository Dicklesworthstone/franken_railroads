# Polish round 3, scope M2-b (ms:M2 × WP-07, WP-15, WP-39, WP-40, WP-42, WP-52)

**Actor:** `polish-r3-M2-b` · **Date:** 2026-11-29 · **Status:** complete, then resumed for operator rulings OR3-02, OR3-03 and OR3-04 and M3-b's P1 (§12). After every batch, `br dep cycles` found no cycle and `check_tracker.py --from-db` reported 0 errors and 0 warnings (last run: 1075 issues).

## For M3-b (BD-0233.4): the new cause under OR2-15

BD-0203.5's guard now has **two causes**. Both are read from records only, through one module, `frr-econ::kill_reg_1` (all names HYPOTHESIS; the plan is silent).

| Cause | Variant of `StandingCause` | Source records | Applies to | Refusal |
|---|---|---|---|---|
| 1, KILL-REG-1 (OR2-03, unchanged) | `KillReg1Suspended { fired_event: RecordRef }` | CV-10 fired events, lifted by a later passing audit | new **public**-scope regulatory-intelligence output of the suspended jurisdiction | the suspension refusal (code to be registered by BD-0014's process; HYPOTHESIS, CV-6), exit 3 |
| **2, GATE-REG-1 blocked scope (OR2-15, new)** | **`GateReg1BlockedScope { rows: Vec<LawVersionId>, audit: AuditInForce }`** | the blocked scopes in BD-0089's `AuditReceipt`, cited by digest from the latest admitted audit record for J (`GATE-REG-1/<date>-row-dispositions.md` or `KILL-REG-1/<date>-m<n>-quarterly-audit.md`, whichever milestone filed it) | a **current-use** citation of a blocked row at **every** output scope; historical citations bound to their archived cut, rows outside the blocked scopes and independently admitted evidence packs stay available (MF-10, G-ECON-9) | code **258** through the G-REG-1 path (HYPOTHESIS reading; BDX-0010 conversion-proposed), exit 3 |
| 2, fail-closed case | `GateReg1RevisionNotAudited { cited: RegisterRevision, audit: Option<AuditInForce> }` | as cause 2 | a **public**-scope current-use output citing a register revision that the in-force audit does not cover | code 258, exit 3 |

**Read interface.**
- `jurisdiction_standing(j, as_of, records) -> JurisdictionStanding` keeps its six fields and gains two: `audit_in_force: Option<AuditInForce>` and `blocked_rows: Vec<LawVersionId>`.
- `AuditInForce { record: RecordRef, receipt: Digest, register_revision: RegisterRevision }`.
- **Named sibling, the one guard entry:** `output_causes(q: &OutputQuery, as_of, records) -> Vec<StandingCause>`, where `OutputQuery { jurisdiction, cited_rows: &[LawVersionId], register_revision, public: bool, current_use: bool }`. Every guard calls it: BD-0203.5's M2 renderer guard and BD-0233.4's M3 guard. An empty vector means no cause applies.
- **One refusal, every cause.** When several causes apply, the guard returns one refusal whose body lists every cause in the fixed order cause 1, then cause 2. Its code is the suspension refusal's when cause 1 is present, and 258 otherwise (DESIGN). This is what BD-0233.4's `both_causes_listed` test should assert.
- `load_records(root)` also follows each audit record's `evidence_links` to the cited `AuditReceipt` and checks its digest; a mismatch is a `RecordError` (fail closed).
- **Where the blocked scopes come from.** BD-0206.4 runs BD-0089's `audit::audit` unchanged and lists the blocked scopes, each a jurisdiction plus its `LawVersionId` rows (HYPOTHESIS until BD-0089 pins the field, proposal P1). BD-0208.2 files the GATE-REG-1 records that cite that receipt by digest (its new test 9 rejects a record without the citation). BD-0207 step 15 checks the refusal end to end.
- **What BD-0233.4 should do (proposal P2):** call `output_causes` for `frr regime show`, `frr regime branch` and regulatory `frr econ cost`, never `jurisdiction_standing` alone; assert `both_causes_listed`; keep no state of its own. Its edge to BD-0203.5 already exists (OR2-03).

## Counts and steady-state signal

- Scope: 95 issues. Changed: 41 (39 in the first pass, plus BDX-0008 and BD-0200.4 in the follow-up). Read and left unchanged: 54.
- **(a) Material change: 26.** BD-0203.5, BD-0203.1, BD-0203, BD-0206.4, BD-0207, BD-0208, BD-0208.1, BD-0208.2, BD-0202, BD-0202.1, BD-0202.2, BD-0202.3, BD-0215, BD-0215.3, BD-0223, BD-0214.4, BD-0200.3, BD-0199.1, BD-0199.2, BD-0199.3, BD-0200.2, BD-0201.3, BD-0201.6, BD-0361.1, BD-0361.2, BD-0362.1.
- **(b) Editorial only: 15.** WP-39, WP-40, WP-42, WP-52, BD-0200.5, BD-0214, BD-0214.3, BD-0204.3, BD-0206, BD-0213.4, BD-0199, BD-0222, BD-0222.1, and in the follow-up BDX-0008 and BD-0200.4 (M3-b's P1).
- **(c) Read and left unchanged: 54.** BD-0199.4, BD-0199.5, BD-0200, BD-0200.1, BD-0201, BD-0201.1, BD-0201.2, BD-0201.4, BD-0201.5, BD-0203.2, BD-0203.3, BD-0203.4, BD-0204, BD-0204.1, BD-0204.2, BD-0205, BD-0205.1, BD-0205.2, BD-0206.1, BD-0206.2, BD-0206.3, BD-0213, BD-0213.1, BD-0213.2, BD-0213.3, BD-0214.1, BD-0214.2, BD-0214.5, BD-0214.6, BD-0215.1, BD-0215.2, BD-0222.2, BD-0222.3, BD-0222.4, BD-0283, BD-0283.1, BD-0283.2, BD-0291, BD-0291.1, BD-0291.2, BD-0291.3, BD-0291.4, BD-0321, BD-0321.1, BD-0321.2, BD-0321.3, BD-0361, BD-0361.3, BD-0362, BD-0362.2, BD-0367, BDX-0009, BDX-0013, BDX-0025. These were checked by the scope lints (headings, pointers, failure meanings, multi-verb steps, summary `bead`, CV-13 producer lines, CV-14 declarations, gate rules) and by targeted reads where a lint flagged them. They were not all reread line by line.
- **Steady state.** Most material changes this round came from three new rules (CV-9 key files, CV-15 artifact-only gate e2e, CV-13 direct edges) and one ruling (OR2-15). Only three were defects of the earlier kind: BD-0215.3's title said it judges a kill, BD-0223 had a `cab_step` and a `uses/BD-0224/` path, and BD-0202.1's acceptance path was wrong. A fourth round under the same rules should find a handful at most, mostly CV-13 edges a text scan cannot see (named in prose without a "Dependencies" line).

## 1. OR2-15: GATE-REG-1's blocked-scope cause

| Bead | Change |
|---|---|
| BD-0203.5 | Second cause in the guard, read interface extended, sibling `output_causes`, fail-closed `load_records`; tests 11–16 and three mutants (blocked-scope-public-only, blocked-scope-whole-jurisdiction, blocked-scope-sticky); e2e 13 steps, third negative run `blocked_public_only` → step 11. Title extended. Child acceptance rewritten to match (OR1-22; it named only KILL-REG-1). C-52: the moot "Event naming" risk dropped. Edge to BD-0087.1 (`LawVersionId`, `Jurisdiction`). |
| BD-0203.1 | The render-guard hook covers both causes; the renderer passes `output_causes` the jurisdiction, `RuleCite` rows, register revision, scope and current-use flag. |
| BD-0203 | Child line and a new acceptance-checklist bullet for the blocked-scope consequence (description checklist only; the pinned field is untouched). |
| BD-0206.4 | Runs BD-0089's `frr-regime::audit::audit` and `AuditReceipt` unchanged through `regime.audit`, inside the `GateReceipt` wrapper; no second runner or receipt type (CV-14). Blocked scopes as jurisdiction plus rows (HYPOTHESIS). Test 6 extended. Direct edge to BD-0089 (CV-13). |
| BD-0207 | Step 15 pinned: `frr econ cost` on a current-use question citing a blocked row → exit 3, `refusal_code` 258, cause `GateReg1BlockedScope`. Design line added. Direct edge to BD-0203.5. |
| BD-0208.2 | Test 1 reads the filed blocked scope through `load_records` and `output_causes`; scope item 4 and test 9 require each GATE-REG-1 record to cite BD-0206.4's receipt by digest; e2e step 3 runs the guard over the real ledger. |
| WP-40 | GATE-REG-1 line, risk paragraph and bead map name the second cause. |

Edges that would have closed a cycle were not added: BD-0203.5 → BD-0206.4 and BD-0203.5 → BD-0208.2 (both wait on BD-0203's subtree). BD-0203.5 reads them at run time, and its description says so.

## 2. CV-9 key files and CV-15 artifact-only gate e2e

Every gate bead in scope now names its key files and has an artifact-only e2e. None says "Not applicable", and none has a `cab_step`. Each filing child ships its own script and each parent reruns them under CV-11 (`bead` = parent, `reruns: <child>`). Every child script has steps for the key files, the receipts, the BD-0005.1 ledger check (`undeclared_keys == 0 && wrong_filers == 0 && template_violations == 0 && schema_errors == 0` since OR3-02), BD-0320's evaluator over a fixture use, and the real uses files (`not-yet-registered` is not a failure). Each has the negative runs `E2E_PLANT=undeclared_key` and, since OR3-02, `E2E_PLANT=wrong_filer` (both exit 2 at the ledger-check step), plus one domain negative run.

| Bead | Key files (`registries/gate_keys/…`) | Script, steps | Domain negative run |
|---|---|---|---|
| BD-0208.1 | GATE-ECON-10, -6, -5, -9, KILL-ECON-3 (creates) | `e2e/m2_gate_econ_wp40_records.sh`, 5 | `econ6_before_econ10` → step 2 |
| BD-0208.2 | GATE-REG-1, GATE-REG-2, KILL-REG-1 (creates; BD-0233.1 appends `m3-quarterly-audit`) | `e2e/m2_gate_reg_records.sh`, 6 | `no_receipt_citation` → step 2 |
| BD-0208 | names all eight | reruns both | — |
| BD-0202.1 | GATE-CAP-1, -2, -3, KILL-CAP-1, -2 (creates; BD-0248.1 appends `m4-labelled-`) | `e2e/m2_gate_cap_records.sh`, 6 | `frequency_without_design` → step 2 |
| BD-0202.2 | GATE-DEC-2, GATE-DEC-3, GATE-EPI-4, KILL-DEC-1 (creates; BDX-0029 appends `m3-second-review`) | `e2e/m2_gate_dec_epi_records.sh`, 6 | `pass_without_panel` → step 2 |
| BD-0202.3 | GATE-ECON-1, GATE-ECON-8, KILL-ECON-1 (creates) | `e2e/m2_gate_econ_wp39_records.sh`, 6 | `fallback_as_pass` → step 2 |
| BD-0202 | names all twelve | reruns all three | — |
| BD-0215.3 | creates GATE-CAB-2, GATE-SUITE-2, GATE-SUITE-ONEASUP, KILL-CAB-ADAPTER; appends to GATE-GYM-7 (BD-0134's) and GATE-ARENA-4 (BD-0175's) | `e2e/m2_surface_gate_records.sh`, 7 | `verdict_from_summary` → step 2 |
| BD-0215 | names the six | reruns BD-0215.3's | — |
| BD-0223 | GATE-NET-LRS, GATE-NET-IDFREEZE (creates) | `e2e/net_m2_lrs_idfreeze_gates.sh`, 10 (was 6) | `freeze_before_m2`, `missing_label` → step 5; `published_on_fail` → step 9 |

Each child gained a `key_files_declare_own_keys` test. In each test, a planted record under an undeclared key, or a key file with one table removed, must be rejected as `ledger/undeclared-key`, and (OR3-02) a record whose `filer` names another bead must be rejected as `ledger/wrong-filer`. The key-file shape is now OR3-02's throughout; see §12.

Other gate-bead fixes:
- BD-0223's old step 6 was a `cab_step` (an export through the Cab). It is now an artifact step over the export manifest.
- BD-0223's use path `uses/BD-0224/` is now `uses/M2-exit/` (CV-10).
- BD-0215 and BD-0215.3 said they "judge" KILL-CAB-ADAPTER. They now file its `m2-inputs`, and BD-0224 judges it (CV-10). BD-0215.3's title is corrected (child title).
- BD-0214.4 and WP-42 had the same kill-routing error. Both are corrected.
- BD-0202.1's acceptance field said `docs/delivery/M2/`. It now says `docs/delivery/gates/<GATE-ID>/` (CV-1), matching the description (OR1-22, child field).
- BD-0215's unit tests gained failure meanings.

## 3. Group C rows

- **C-50 (WP-52):**
  - `frr study run --manifest` is now listed for BD-0237's `e2e/net_m3_osm_ident_census_graph.sh` (steps 4 and 6; the denominator is 10);
  - BD-0237.1's BDX-0005 (OD-09) input is listed under WP-08;
  - BD-0223's script line is updated, and the key files are named.
- **C-51 (BD-0200.5):** the CLI form is stated once (`frr card build`, `frr card voi`, `frr card retro`, §31.3), and step 2's `frr card.build` is corrected.
- **C-52 (BD-0203.5):** done (see §1).
- **C-53 (BD-0214.4, OR1-C07 first half):**
  - steps 2 and 2b pin `frr run batch --worlds <world@digest> --until <final anchor tick> --replay <run manifest@digest>`;
  - `--worlds` and `--until` are BD-0052's recorded shape;
  - `--replay` names the §33.5 run manifest, the entry point BD-0172 assumes;
  - the shape is still HYPOTHESIS, and proposal P4 asks BD-0052 to record `--replay`.

## 4. OR2-01 on the consumer side

The generated-family beads (BD-0291, BD-0321, their children, BDX-0009, BDX-0013 and BDX-0025) already took their types from `frr-net-schema` alone in round 2, and were rechecked. This round fixed five more consumers:
- BD-0199, BD-0199.1 and BD-0199.2 name BD-0327's `frr-net-schema` crate, re-exported unchanged as `frr_net::schema`.
- BD-0222 and BD-0222.1 state that the types live in `frr-net-schema`, that `frr-net` depends on it, and that the `frr_net::schema::…` paths stay.
- WP-52's crate line says the same.

OR2-21 (BD-0182.3 and .4) does not apply: neither is in this scope.

## 5. CV-13 direct edges

A script read every scope bead's Dependencies lines and every "via the parent" or "reached through" line that names a specific producer's type, receipt or function. The resulting edges are in §10.
- **Gate beads:** each gained edges to the producers its records cite, to BD-0005 (templates and the BD-0005.1 ledger check) and to BD-0320 (the evaluator).
- **BD-0199.1, .2, .3:** edges to the M0/M1 producers whose types they name. These were reached before only through BD-0176.
- **Other consumers:** BD-0200.2 → BD-0199.1 and BD-0199.5; BD-0200.3 → BD-0150 and BD-0152; BD-0201.3 → BD-0136; BD-0201.6 → BD-0140 and BD-0146.
- **WP-07:** BD-0361.1 → BD-0025; BD-0361.2 → BD-0032.7; BD-0362.1 → BD-0361.3.

Edges were left out where a parent's whole-epic line ("BD-0199 via the parent") names no specific type. They were also left out where an edge would close a cycle (BD-0199.5 and BD-0199.3 read BDX-0009's receipt at run time, as recorded since round 2).

## 6. CV-14 and operator clarification OR3-01

A script compared every `struct`, `enum`, `trait` and `type` declaration in the scope against every other bead.
- **Unmarked copy:** BD-0200.3 had an unmarked copy of BD-0150's `InformationOption` and `VoiStatus`. The fields match BD-0150's (the comments are omitted), so there is no drift. It is now marked "Reproduced from BD-0150, which declares them in `frr_decide::voi` … imported here, never redeclared", and the bead gained direct edges to BD-0150 and BD-0152.
- **Rest of the scope:** no other duplicate declaration exists. BD-0199.1's quoted `frr-core::key` block was already marked.
- **Deletions:** no quoted type block was deleted this round. BD-0203.5's earlier text declared only its own types, and all of them were kept and extended.

## 7. Round-2 leftovers and the polish pass

- **Missing failure meanings, now written out:**
  - BD-0214 tests 1–9;
  - BD-0214.3 tests 1–10 (test 8 also states its expectation);
  - BD-0214.4 mutants 5–7;
  - BD-0213.4 mutant 12;
  - BD-0204.3 test 4 (it said "as test 3");
  - BD-0206 summary lines 1–4;
  - BD-0215 tests 1–5.

  The other lint hits had a shared "Failure meanings" paragraph or an inline "Failure of …" clause. These were BD-0200.5 test 1, BDX-0008 tests 7 and 10, and BD-0214.1, .2, .5, .6, BD-0215.1, .2 and BD-0367.
- **Multi-verb e2e steps:** none in scope.
- **Summary `bead` naming a parent:** none. The single hit, BD-0203, correctly names BD-0203.5 as the shipper.
- **Pointers:**
  - "slice notes, defect 4" is removed from BD-0202.3 and WP-39. Round 2 reported it removed, but it was still present.
  - "the polish round-2 M2-b log lists the erratum" is removed from BD-0202.
  - All three now cite plan erratum E-17 under OR2-36. The compiled file `planning/PLAN_ERRATA_R7C.md` that OR2-36 names does not exist yet.
  - A final scan of the scope finds no pointer to `elab/`, children.json, slice notes or "see the plan", and no placeholder markers or filler text.
- **Labels and codes:**
  - Every epistemic label is kept.
  - No RC number is invented: 258 is BDX-0010's conversion-proposed G-REG-1 code, and the KILL-REG-1 suspension refusal keeps the CV-6 phrase.
  - Plan-bead titles and acceptance fields are untouched. Child changes under OR1-22: BD-0203.5 (title and acceptance), BD-0215.3 (title) and BD-0202.1 (acceptance).

## 8. GATE-INF-RULES (OR2-15, first half)

The bead that admits Train Sheet record runs is not in this scope. I believe it is BD-0111, the kernel's `frr-yard` integration and sealed-world load path. M1-b has already created its enforcing child, **BD-0111.7** (frr-u6r.7.7, actor `polish-r3-M1-b`): "GATE-INF-RULES fail consequence: the Fieldbook-infrastructure guard at sealed world load". The scope's consumer of the GATE-INF-RULES record is WP-52's milepost rules (BD-0163, listed under WP-30). It needs no change.

## 9. OR2-04 and the hand-off audit

- **OR2-04.** Every kill in scope is either judged by a named filer (KILL-DEC-1 by BD-0242 at M3) or judged in its exit's CV-10 record (KILL-CAP-1, KILL-CAP-2, KILL-ECON-1, KILL-ECON-3, KILL-REG-1, KILL-CAB-ADAPTER). No scope bead writes a judgment; each writes inputs only.
- **Hand-off audit.** All 196 non-parent blocking edges from scope issues were checked by script, including round-2 and operator edges. Each producer is named in its consumer's text, so no edge lacks a reason. check_tracker confirms milestone order, rule 34 and edge metadata.

## 10. Edges added (70; all `blocks`, each with `plan`, `purpose` and `why` metadata)

- **contract (41):**
  - BD-0203.5 → BD-0087.1; BD-0207 → BD-0203.5; BD-0208.2 → BD-0203.5; BD-0206.4 → BD-0089;
  - BD-0005 ← BD-0208, BD-0208.1, BD-0208.2, BD-0202, BD-0202.1, BD-0202.2, BD-0202.3, BD-0215, BD-0215.3, BD-0223;
  - BD-0320 ← BD-0208.1, BD-0208.2, BD-0202.1, BD-0202.2, BD-0202.3, BD-0215.3, BD-0223;
  - BD-0215.3 → BD-0134, BD-0175; BD-0223 → BD-0003.7;
  - BD-0199.1 → BD-0149, BD-0150, BD-0152, BD-0344, BD-0012.1, BD-0327;
  - BD-0199.2 → BD-0352, BD-0112; BD-0199.3 → BD-0136, BD-0102;
  - BD-0200.2 → BD-0199.1; BD-0200.3 → BD-0150; BD-0201.3 → BD-0136; BD-0201.6 → BD-0140;
  - BD-0361.1 → BD-0025; BD-0361.2 → BD-0032.7; BD-0362.1 → BD-0361.3.
- **qualification (28):**
  - BD-0208.1 → BD-0204.3, BD-0203.2, BD-0205.2;
  - BD-0208.2 → BD-0206.4, BD-0206.2, BD-0206.3;
  - BD-0202.1 → BD-0201.1, BD-0201.2, BD-0199.3, BD-0199.2;
  - BD-0202.2 → BD-0200.4, BD-0200.5, BD-0201.5;
  - BD-0202.3 → BD-0201.6, BD-0201.5;
  - BD-0215.3 → BD-0214.1, BD-0214.2, BD-0214.4, BD-0214.5, BD-0214.6, BD-0367;
  - BD-0223 → BD-0222.2, BD-0222.3, BD-0222.4, BD-0077;
  - BD-0199.3 → BD-0146; BD-0200.3 → BD-0152; BD-0201.6 → BD-0146.
- **build (1):** BD-0200.2 → BD-0199.5.

No edge was removed, and no status was changed.

## 11. Proposals (outside this scope)

- **P1, BD-0089 (M1-a).** Pin `AuditReceipt`'s blocked scopes as one entry per jurisdiction, holding that jurisdiction's `LawVersionId` rows. BD-0203.5's cause 2 and BD-0206.4 depend on this reading (HYPOTHESIS until it is pinned).
- **P2, BD-0233.4 (M3-b).** Guard `frr regime show`, `frr regime branch` and regulatory `frr econ cost` through `output_causes`, so both causes apply, and assert `both_causes_listed` as stated at the top of this log.
- **P3, BDX-0010 (W0-M0-b), digest rows D-25 and D-34.**
  - Add BD-0203.5's cause 2 and BD-0207's step 15 as emitters of 258.
  - Register one code for the KILL-REG-1 public-suspension refusal, defined by BD-0203.5 and reused by BD-0233.4. It still uses the CV-6 phrase.
- **P4, BD-0052 (verb registry).** Add `--replay <run manifest>` to the recorded `run.batch` shape (C-53, OR1-C07 first half). BD-0214.4's steps 2 and 2b use it, and BD-0172's replays assume the same entry point.
- **P5, BD-0005 / BD-0005.1 (W0-M0). Resolved by OR3-02.** The question was how gates with several filers record each key's filer. BD-0005 and BD-0005.1 now carry the `[keys.<check-key>]`/`filer` shape, `ledger/wrong-filer` and `ledger/key-table-mutated`.
- **P6, BD-0175 (M1). Resolved.** BD-0175 now creates `GATE-ARENA-4.toml` as the first filer. BD-0215.3 only appends to it, and its contract edge to BD-0175 orders the two.
- **P7, BD-0248.1 (M4). Resolved.** BD-0248.1 appends its `m4-labelled-` tables with `filer = "BD-0248.1"`, and the edge BD-0248.1 → BD-0202.1 exists (polish-r3-M4).
- **P8, BDX-0029 and BD-0233.1 (M3), BD-0262.3 (M6). Resolved.** All three now append their own `filer` tables to BD-0202.2's, BD-0208.2's and BD-0215.3's files, and none edits the creator's tables.
- **P9, operator (OR2-36).** `planning/PLAN_ERRATA_R7C.md` is not yet in the tree. BD-0202, BD-0202.3 and WP-39 now cite E-17 by number.
- **P10, BD-0134 and BD-0175 (M1), OR3-02.** BD-0134 names "BD-0215 `[keys.decision-boundary-m2]`" among GATE-GYM-7's later filers. BD-0175 says "BD-0215 later appends its M2 table `[keys.licence-enforcement-m2]`". The bead that writes both tables and files both records is the child BD-0215.3, so the tables carry `filer = "BD-0215.3"`. Change both mentions to BD-0215.3. A reader who wrote `filer = "BD-0215"` would make BD-0005.1 reject BD-0215.3's records as `ledger/wrong-filer`.

## 12. Follow-up: OR3-02, M3-b's P1, OR3-03 and OR3-04

**OR3-02 (CV-9), 14 beads.** Each issue was re-read in br before its update, and both checks ran clean after each of the two batches.
- **Seven filing beads:** BD-0208.1, BD-0208.2, BD-0202.1, BD-0202.2, BD-0202.3, BD-0215.3 and BD-0223. Each now:
  - **Key-file item:** one file per gate, and one `[keys.<check-key>]` table per key with `filer = "<own key>"`, `kind`, `criterion` and `since`. The file also holds `gate` (equal to the file name) and `owner_row`. The bead creates the file as first filer and never edits another filer's table. `declared_by` and `[[key]]` are gone.
  - **Records:** each record's front matter carries `filer`, and BD-0005.1 compares it with the key's table.
  - **BD-0005 dependency line:** names the `filer` template field and the `ledger/wrong-filer` rule.
  - **Key-file test:** checks the key and the filer. It plants a copy of one real record under another bead's `filer`, which must fail as `ledger/wrong-filer`.
  - **E2E:** step 1 checks `filer` on every table, and the ledger-check predicate adds `wrong_filers == 0`. The new `E2E_PLANT=wrong_filer` exits 2 at the ledger-check step. Step counts are unchanged, and the description's acceptance section now lists three negative runs (five for BD-0223).
  - **Check-keys heading:** names the table shape.
- **The wrong filers planted.** The planted filer is the confusion most likely for that gate:
  - another filer of the same file: BD-0233.1 on KILL-REG-1 `m2-inputs` (BD-0208.2), BD-0248.1 on `m2-regret-siding` (BD-0202.1), BDX-0029 on KILL-DEC-1 `m2-first-strike` (BD-0202.2), and BD-0134 on GATE-GYM-7 `decision-boundary-m2` (BD-0215.3);
  - otherwise, the producer whose receipt the record cites: BD-0204.3 on `frozen-cut` (BD-0208.1), BD-0201.6 on `m2-externality-recovery` (BD-0202.3) and BD-0222.2 on `lrs-us-monotone` (BD-0223).
- **BD-0215.3** no longer says its M2 record "waits" for BD-0175's file. BD-0175 now creates `GATE-ARENA-4.toml` as the first filer, and the existing contract edge orders the two.
- **BD-0223:** retiring a key means adding `retired` to its table, the only change BD-0005.1's `ledger/key-table-mutated` allows.
- **Parents BD-0208, BD-0202 and BD-0215:** each states the filer-per-table rule and that the parent writes no table and files no record. Their acceptance sections now name the filing child as `filer`.
- **WP-39, WP-40, WP-42 and WP-52:** the key-file sentences now describe the OR3-02 shape. WP-52 says BD-0238's M3 tables carry `filer = "BD-0238"`.
- **What was not changed:** no acceptance field, since none mentioned key files. No title. No new edges, since every newly named bead already had one or is a later appender.

**M3-b's P1 (OR2-25), 3 beads.**
- WP-39's bead map gains item 9, BDX-0031 (T-ECON-14, M3, a plausibility check that is never a gate input). Its Risks line now names BDX-0031 as the owner.
- BDX-0008's out-of-scope line was "no bead owns it yet". It now names BDX-0031, and its downstream list adds BDX-0031's reads.
- BD-0200.4's out-of-scope line now names BDX-0031, which builds its cards through `card.retro`, and its consumers list adds BDX-0031.
- No edge was needed: BDX-0031 already blocks on BDX-0008 and BD-0200 (M3-b's edges), and these beads only name it as a consumer.

**OR3-03 (CV-13): no offending edges.** Rule 13 and rule 23 name six dated filers: BD-0011, BD-0035, BD-0274, BD-0275, BD-0292 and BD-0293.
- None of them is the dependent of any of my 70 edges.
- For each dated filer I computed its full ancestor closure (10, 57, 31, 31, 25 and 11 beads). None of my 70 edges has its dependent inside any of them, so no edge adds an undated ancestor to a dated filer.
- No dependent's text says "read at its cutoff" or "rule 23".
- Nothing needs removing.

**OR3-04 (CV-13).** None of my 70 edges points to BD-0014 or BDX-0010, and I added none in the follow-up. Beads that cite `RC-` codes are left for the operator's batch at the round close.

## Round size

- Descriptions rewritten or patched: 41 issues (one full rewrite, BD-0203.5; the rest are exact-text patches, checked for all 13 headings before each update). The follow-up made 17 patches to 16 issues: 14 for OR3-02, and 3 for P1 (WP-39, BDX-0008 and BD-0200.4). WP-39 received both.
- Title changes: 2 (BD-0203.5, BD-0215.3, both children).
- Acceptance-field changes: 2 (BD-0203.5, BD-0202.1, both children, OR1-22).
- Edges added: 70; none in the follow-up. Comments added: 59 (42 in the first pass, 17 in the follow-up), one `[polish r3]` note or more on each changed bead.
- New issues: none.
- Out-of-scope issues touched: none. Edges were added only from in-scope dependents.
