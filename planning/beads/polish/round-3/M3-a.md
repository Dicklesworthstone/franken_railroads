# Polish round 3, scope M3-a (WP-38 M3 part, WP-47, WP-48, WP-51, WP-66 M3 part)

Actor `polish-r3-M3-a`. Scope: the 62 keys under M3-a in `_partition.json`, plus the new child BD-0236.3.

Inputs applied:
- group C rows C-62 to C-69;
- OR2-09, OR2-10, OR2-11, OR2-12, OR2-13, OR2-20 and OR2-28;
- CV-9, CV-11, CV-13, CV-14 and CV-15;
- OR3-01, OR3-02 and OR3-03, which arrived during the round;
- the round-2 leftovers.

Every batch ended with `br dep cycles` (no cycles) and `check_tracker.py --from-db` with 0 errors and 0 warnings. The last run checked 1,075 issues.

Mutation discipline:
- Every description was re-read with `br show --json` and patched by exact replacement. The patcher refuses a change unless each old text occurs exactly once, the heading lines are unchanged, all 13 template headings are present and in order, and no placeholder is introduced.
- Input reached br through stdin (`--description-file -`).
- No plan-bead title or acceptance field was changed.

## Round size: large

| Measure | Count |
|---|---|
| Beads changed | 49 of 62 |
| Children created | 1 |
| Edges added | 121, each with `plan: "polish round 3"`, purpose and why |
| Child or BDX acceptance corrections (OR1-22) | 8 |

## Children created

- **BD-0236.3** (frr-82m.3.3), labels `kind:test,seed:polish,childof:BD-0236,wp:WP-51,ms:M3`, external ref `frr:BD-0236.3`, full template.
  - **What it owns:** the shared GATE-AUTH-6 isolation battery `e2e/m3_release_isolation.sh`, moved out of BD-0236.2. It has 10 steps (1, 2, 3, 4a, 4b, 5a, 5b, 6a, 6b, 7) and runs on the `test-hooks` build.
  - **Plants:** `dispatch_planted_verb` (fails at 4b) and `free_indeterminate_charge` (fails at 6a).
  - **Tests:** `seed_fixture_test_hooks_only` and `battery_plan_matches_owner_row`.
  - **Evidence:** the summary names `bead: BD-0236.3`, and the receipt is `docs/delivery/receipts/BD-0236.3/<date>-m3_release_isolation.json`.
  - **Why:** CV-15 forbids `cab_step`s in a gate e2e, and the battery needs them.

## Changes by bead

Key: **M** = material, **E** = editorial only.

### WP-51 (batch 1)

| Key | ID | Class | What changed, and why |
|---|---|---|---|
| BD-0234 | frr-82m.1 | M | OR2-10: names BD-0234.5 as owner of the single `test-hooks` feature. C-66: status replies decode under BD-0122's `decode_release_status` (`StatusScope`, `VerifiedReleaseStatus`, `StatusDecodeError`, fixtures `fixtures/authz/release-status/`); epic check `status_reply_decodes_under_bd0122` and a checklist item added. CV-14: a "Type home" paragraph replaces "each child copies the subset". BD-0122 declares the `frr-authz` types; `ApprovalSession`, `AuthorityHeads`, `Reservation` and `ExposureEntry` stay in `frr-release`. |
| BD-0234.1 | frr-82m.1.1 | M | `test-hooks` wording (OR2-10); direct edge to BD-0043 (CV-13). |
| BD-0234.2 | frr-82m.1.2 | M | Status reply uses BD-0122's fixture format; new test `status_reply_decodes_under_bd0122`; e2e step reference corrected to "step 2c"; BD-0122 and BD-0166 dependency bullets added. OR3-01: the type block is marked as a quote of BD-0122's types. |
| BD-0234.3 | frr-82m.1.3 | M | CV-14: token, `Nonce` and `DoaRow` come from BD-0122, and `ApprovalSession` and `AuthorityHeads` are declared here. OR3-01: the token block is marked as a quote. Dependencies name BD-0122 and downstream BD-0234.4. |
| BD-0234.4 | frr-82m.1.4 | M | Dependencies name BD-0234.3 and BD-0122. New open risk: `impl ExposureLedger` cannot live in `frr-release`, because Rust lets only the declaring crate add inherent methods; sent to the operator. OR3-01 quote marker on the `frr-authz` lines. |
| BD-0234.5 | frr-82m.1.5 | M | OR2-10: renamed `test-profile` → `test-hooks` and documented the convention. The release-build test now checks `cargo tree -e features`. Step 1 and the acceptance section updated; the risk marks `test-hooks` as DESIGN. CV-14/OR3-01 quote marker for `Connector`, `SendIntent` and `SendOutcome`; BD-0122 and BD-0166 dependencies. |
| BD-0235 | frr-82m.2 | M | Dependencies list the new direct edges (CV-13); downstream names BD-0236.3. The `ApprovalSession` block was briefly replaced by an import; under OR3-01 it was restored verbatim from BD-0234.3, marked "Reproduced from BD-0234.3 … never redeclared". |
| BD-0235.1 | frr-82m.2.1 | M | Direct-edge statements (CV-13). |
| BD-0235.2 | frr-82m.2.2 | M | Direct-edge statements (CV-13). |
| BD-0235.3 | frr-82m.2.3 | M | Direct-edge statements (CV-13); `test-profile` → `test-hooks` (three places). |
| BD-0235.4 | frr-82m.2.4 | M | Direct-edge statements (CV-13). |
| BD-0236 | frr-82m.3 | M | Scope names the key files, `e2e/m3_gate_auth.sh` and new item 3 (BD-0236.3). The e2e section names both scripts. Check keys name the key files: BD-0236.2 creates them as first filer, with one `[keys.*]` table and `filer` each (OR3-02), and BD-0262.2 appends `release-profile-isolation`. Close evidence and risk updated. |
| BD-0236.1 | frr-82m.3.1 | M | Out-of-scope and e2e pointer moved to BD-0236.3; direct edge to BD-0235. |
| BD-0236.2 | frr-82m.3.2 | M | Full rewrite; title and H1 kept. Key files GATE-AUTH-1 and GATE-AUTH-6 in the OR3-02 shape (`[keys.no-movement-effect]`, `[keys.isolation]`, `filer = "BD-0236.2"`, Integrity). New design note on where the battery's evidence comes from; new test `key_files_exact`. CV-15 e2e `e2e/m3_gate_auth.sh`: 7 artifact steps, plants `undeclared_key` and `open_finding_pass`, `bead: BD-0236.2`. Nine direct edges. Acceptance section updated (OR1-22). |
| WP-51 | frr-82m | E | The bead map lists BD-0236.1, .3 and .2; script owners list `e2e/m3_release_isolation.sh` (BD-0236.3) and `e2e/m3_gate_auth.sh` (BD-0236.2). |

### WP-47 (batch 2)

| Key | ID | Class | What changed, and why |
|---|---|---|---|
| BD-0225.1 | frr-swz.1.1 | M | Direct edges to BD-0135.3 (`CampaignRequest.selection_family`) and BD-0139 (CV-13). |
| BD-0225.3 | frr-swz.1.3 | M | `SizingReceipt` added: BD-0227.4 cites it, but no bead gave it a type. The DESIGN sketch (HYPOTHESIS fields) has `program`, `level`, `clusters`, `episodes_per_cluster`, `range`, `endpoints: Vec<EndpointSizing>` and `verdict: SizingVerdict {Feasible, Unaffordable /*842*/, Infeasible /*869*/}`. New test 13 `sizing_receipt_complete`; acceptance section now reads tests 1–11 and 13 (OR1-22). New open risk: BD-0135.3 (M1) uses `ClaimText`, `StudyType` and `QualificationProgramRef` but declares none of them (proposal). Edge to BD-0135.3. |
| BD-0225.4 | frr-swz.1.4 | M | OR3-01: the type block is marked as a quote of BD-0135.3. `QualificationSummary` and `DispositionCounts` had drifted and now match BD-0135.3 exactly; the signing comment moved to prose. C-65: BD-0400.1's `check_roster` is named as the M5 filler of the RC-852 site. Direct edges to BD-0135.3, BD-0137, BD-0164.4 and BDX-0027. |
| BD-0225.5 | frr-swz.1.5 | M | Direct edge to BDX-0027 (the e2e restarts `frr-qualsvc`). |
| BD-0225.6 | frr-swz.1.6 | M | Direct edge to BD-0135.5 (the nine M1 reducers it extends). |
| BD-0226.3 | frr-swz.2.3 | M | Test 6 said "15 signed fields"; the signed body has 14 (`signature` excluded). OR3-01 quote marker (the block matches BD-0135.3). Direct edges to BD-0135.3, BD-0225.4, BD-0225.5 and BD-0215. |
| BD-0227 | frr-swz.3 | M | Key-file plan for all six gate and kill files in the OR3-02 shape, with first filers and appenders named. `BD-0005's` → `BD-0005.1's ledger check`. "Not applicable" e2e replaced by the four children's CV-15 gate scripts. C-63: `campaign-close-regional` (BDX-0026) listed. Consumers by child: GATE-GYM-4 cites BD-0226.4's PO-ARENA-3 and PO-ARENA-4. BD-0212.1 is now a direct edge of BD-0227.4. Checklist item, check keys and close evidence updated. |
| BD-0227.1 | frr-swz.3.1 | M | Creates GATE-ARENA-1.toml (`[keys.machinery]`, KnownAnswer, `filer = "BD-0227.1"`). CV-15 e2e `e2e/m3_gate_arena_1.sh`: 7 artifact steps, plants `undeclared_key` and `pass_over_124`. Consumers corrected: BD-0276 and BD-0242; BD-0227.4 does not cite this record. Six direct edges. BD-0005.1 wording; acceptance section (OR1-22). |
| BD-0227.2 | frr-swz.3.2 | M | Creates GATE-GYM-4.toml and appends its `families-…` tables to BD-0139's GATE-ARENA-2.toml (OR3-02). Its e2e had `frr eval audit-task` `cab_step`s, which CV-15 forbids; it is now artifact-only over the audit receipts, with 10 steps and plants `undeclared_key` and `regional_na_after_seal`. C-62: cites BDX-0030.1's mini-vacuity receipt. Cites BD-0226.4's PO-ARENA-3 and PO-ARENA-4. Eight direct edges. "proposed here" → HYPOTHESIS; acceptance section (OR1-22). |
| BD-0227.3 | frr-swz.3.3 | M | Creates GATE-GYM-5.toml (`scheduled-allocation`, Performance). CV-15 e2e `e2e/m3_gate_gym5.sh`: 7 steps, plants `shared_host_pass` and `undeclared_key`. Direct edges to BD-0169, BD-0170.1, BD-0005.1 and BD-0320. Acceptance section (OR1-22). |
| BD-0227.4 | frr-swz.3.4 | M | Creates GATE-ARENA-3.toml and KILL-GYM-FA.toml with only its own four tables. BD-0276.3 and BDX-0026 append theirs (OR3-02); an earlier round-3 text had BD-0227.4 declaring them. C-63: `campaign-close-regional`. The weekly FA sample is computed from `SizingReceipt.clusters × episodes_per_cluster` (HYPOTHESIS). BD-0343 receipt paths written in full. CV-15 e2e `e2e/m3_gate_arena_3.sh`: 7 steps, plants `sizing_without_kill_record` and `undeclared_key`. Eight direct edges. Acceptance section (OR1-22). |
| BD-0267 | frr-swz.4 | M | OR3-01 quote marker (`TaskProgram` from BD-0126.1); direct edge to BD-0126.1. |
| BD-0267.1 | frr-swz.4.1 | M | Wrong producer corrected: the task types are BD-0126.1's, not "BD-0134's" (a gate bead). The requirement compiler is BD-0135.2. OR3-01 quote marker; direct edges to both. |
| BD-0267.3 | frr-swz.4.3 | M | OR3-01: the quote of BD-0225.3 had drifted (an added `ClaimText` comment); the block now matches and the comment moved to prose. Direct edges to BD-0225.3, BD-0225.1 and BD-0225.6. |
| BD-0276.1 | frr-swz.5.1 | M | OR2-28 text: each desk is registered before any desk result, and the registration fixes the sizing rule (`n ≈ (1.96·s_Δ/h)²`, matched budget, cap), never a realized number. New test 8 `llmops_registration_fixes_rule` with its failure meaning; the risk line was replaced; acceptance section reads tests 1–8 (OR1-22). Direct edges to BD-0227.4, BD-0198 and BD-0194. |
| BD-0276.2 | frr-swz.5.2 | M | Test 5's disposition sum omitted `range_breaches`. "BD-0225's pipeline" → BD-0225.4's. Direct edges to BD-0225.4 and BD-0170.1. |
| BD-0276.3 | frr-swz.5.3 | M | Appends its own `[keys.campaign-close-shortline]` table to KILL-GYM-FA.toml (OR3-02). Test 10 requires BD-0005.1's ledger check. Direct edges to BD-0227.4, BD-0212.1, BD-0225.4 and BD-0005.1. |
| BDX-0027 | frr-swz.7 | M | `Signature` is declared by BD-0012.5 in `frr-core`, not by BD-0135.3. "BD-0227 runs" → BD-0227.1. BD-0225.4 is now a direct consumer. Direct edges to BD-0135.3, BD-0012.5 and BD-0164.4. |
| WP-47 | frr-swz | E | Gates section names the key files and CV-15 gate scripts; the bead map adds BDX-0027 as step 0; the E2E list adds `m3_qual_host.sh` and the four gate scripts. |

### WP-38, WP-48 and WP-66 (batch 3)

| Key | ID | Class | What changed, and why |
|---|---|---|---|
| BD-0322 | frr-xqs.8 | M | Direct edges to BD-0296.2 (the receipt it copies) and BD-0092.5 (`roster::eligible`). |
| BD-0323 | frr-xqs.9 | M | Creates KILL-CREW-PAIRING.toml (`[keys.avoidable-vs-oracle]`, KnownAnswer, `filer = "BD-0323"`). `BD-0005's` → `BD-0005.1's`. The unit tests named `xtask plan-check`'s "gate-decision check", which no bead builds; they now run in BD-0059's `cargo xtask gate-record`, matching BD-0297 and BD-0198. The e2e gains `key-file`, `ledger-check` and `exit-eval` (denominator 6), the `undeclared_key` plant and a truncated-log case. Direct edges to BD-0296.2, BD-0005.1, BD-0059 and BD-0320. |
| BDX-0028 | frr-xqs.10 | M | Creates KILL-AGENT-LLMOPS.toml (`[keys.m3-desk-evidence]`, KnownAnswer, `filer = "BDX-0028"`). OR2-28 registration rule; new test 10 `registration_fixes_rule`. The e2e gains `key-file` and `ledger-check` (denominator 7) and the `undeclared_key` plant. The OR2-28 answer replaces the "separate registration bead" risk; the 863 note points to D-29 under OR2-35. Tracker acceptance field corrected to "1-10" and "7 of 7" (OR1-22). Direct edges to BD-0276.1 and BD-0005.1. |
| BD-0228 | frr-1c6.1 | E | Closure note: the children now hold direct edges to BD-0114, BD-0209.2, BD-0082.1 and BD-0012.3. |
| BD-0228.2 | frr-1c6.1.2 | M | Direct edge to BD-0114 (custody witness). |
| BD-0228.3 | frr-1c6.1.3 | M | C-64 and OR3-01: the pair-type block is marked as a quote of BD-0209.2. It had drifted in layout and comments and now matches; `FxPathSeries` is quoted from BD-0082.1 (OR2-20). Direct edges to BD-0209.2, BD-0082.1 and BD-0012.3. |
| BD-0228.4 | frr-1c6.1.4 | M | Direct edge to BD-0114 (test 3 consumes its witness). |
| BD-0229 | frr-1c6.2 | M | Round-2 leftover: e2e step 1 ran several read verbs in one `cab_step`; it is now one `cab_step` per verb. Direct edges to BD-0228.1 and BD-0228.4. |
| BDX-0018 | frr-1c6.3 | M | Appends `[keys.m3-usd-cad]` tables (`filer = "BDX-0018"`, Integrity HYPOTHESIS) to BD-0212.1's GATE-FA-1 and GATE-FA-2 files. The e2e gains `key-files`, `ledger-check` and `exit-eval` (denominator 10) and the `undeclared_key` plant. Step 6 "write and validate" became a single validation. Tracker acceptance field corrected to "10 of 10" (OR1-22). Direct edges to BD-0212.1, BD-0005.1 and BD-0320. |
| WP-48 | frr-1c6 | M | Its text said "No gate is filed in WP-48", which contradicted BDX-0018's GATE-FA-1 and GATE-FA-2 filings; corrected. Closure note on the new direct edges. |
| BD-0370.1 | frr-idd.1.1 | M | Direct edges to BD-0341 (`FlipBoundary`), BD-0351, BD-0353 and BD-0338 (the three controls). |
| BD-0371 | frr-idd.2 | M | Record checks were attributed to `xtask plan-check`; they belong to BD-0059's `gate-record` and BD-0005.1. "Not applicable" e2e replaced by the children's scripts. The key file is named. Close evidence no longer says "passing `xtask plan-check`". |
| BD-0371.1 | frr-idd.2.1 | M | OR2-11: `reruns: BD-0370.3` added, and the reading is now DESIGN. Direct edges to BD-0370.1, BD-0370.2 and BD-0370.3. |
| BD-0371.2 | frr-idd.2.2 | M | Creates GATE-HARN-8.toml (`[keys.ns11-v0]`, Integrity, `filer = "BD-0371.2"`). CV-15 e2e `e2e/m3_gate_harn8.sh` replaces "Not applicable": 5 steps, plants `undeclared_key` and `exit_gate_marking`. Record checks moved to `gate-record` and BD-0005.1. Acceptance section (OR1-22). Direct edges to BD-0005.1, BD-0059 and BD-0320. |
| WP-66 | frr-idd | M | C-67: step counts corrected to `ns11_v0.sh` 10, `ns11_v1.sh` 11 and `kernel_mechanism_interventions.sh` 10. `m3_gate_harn8.sh` row added; "Read by" names BD-0371.1's rerun. The stale CV-11 risk was replaced. |

### Read and left unchanged (13)

BD-0225, BD-0225.2, BD-0225.7, BD-0226, BD-0226.1, BD-0226.2, BD-0226.4, BD-0228.1, BD-0267.2, BD-0276, BD-0370, BD-0370.2, BD-0370.3.

Their remaining lint flags are acceptable:
- "Not applicable" e2e lines in task and test beads each give a reason and point to the covering script; CV-15 applies only to gates.
- General failure-meaning sentences head the test lists in BD-0225.2, BD-0227.2, BD-0234.3, BD-0234.4, BD-0235.3 and BD-0267.2.

## Edges added (121, all `plan: "polish round 3"`)

Format: dependent → dependency [purpose].

**Batch 1 (36)**
- BD-0234.1 → BD-0043 [build].
- BD-0234.2 → BD-0122 [contract], BD-0166 [contract].
- BD-0234.3 → BD-0122 [contract].
- BD-0234.4 → BD-0234.3 [contract], BD-0122 [contract].
- BD-0234.5 → BD-0122 [contract], BD-0166 [contract].
- BD-0235 → BD-0234.3, BD-0234.4, BD-0234.5 [qualification].
- BD-0235.1 → BD-0234.3, BD-0234.4 [qualification].
- BD-0235.2 → BD-0234.1 [qualification].
- BD-0235.3 → BD-0234.3, BD-0234.4 [qualification]; BD-0234.5 [build].
- BD-0235.4 → BD-0234.2, BD-0234.4, BD-0234.5 [qualification].
- BD-0236.1 → BD-0235 [qualification].
- BD-0236.3 → BD-0234.5 [build]; BD-0234.1 [contract]; BD-0235.2, BD-0235.3, BD-0235.4 [qualification].
- BD-0236.2 → BD-0236.3, BD-0125, BD-0235, BD-0235.1, BD-0235.2, BD-0235.3, BD-0235.4, BD-0234.1 [qualification]; BD-0005.1, BD-0320 [contract].

**Batch 2 (57)**
- BD-0227.1 → BD-0226.1, BD-0226.2, BD-0226.3 [qualification]; BD-0225.7 [build]; BD-0005.1, BD-0320 [contract].
- BD-0227.2 → BD-0139, BD-0267.2, BD-0283, BD-0005.1, BD-0320 [contract]; BD-0138, BD-0226.4, BDX-0030.1 [qualification].
- BD-0227.3 → BD-0169, BD-0005.1, BD-0320 [contract]; BD-0170.1 [build].
- BD-0227.4 → BD-0343, BD-0226.3, BD-0212.1 [qualification]; BD-0225.3, BD-0198, BD-0271, BD-0005.1, BD-0320 [contract].
- BD-0225.1 → BD-0135.3, BD-0139 [contract].
- BD-0225.3 → BD-0135.3 [contract].
- BD-0225.4 → BD-0135.3, BD-0137 [contract]; BD-0164.4, BDX-0027 [build].
- BD-0225.5 → BDX-0027 [build].
- BD-0225.6 → BD-0135.5 [build].
- BD-0226.3 → BD-0135.3, BD-0225.4, BD-0225.5, BD-0215 [qualification].
- BD-0267 → BD-0126.1 [contract].
- BD-0267.1 → BD-0126.1, BD-0135.2 [contract].
- BD-0267.3 → BD-0225.3, BD-0225.1, BD-0225.6 [contract].
- BD-0276.1 → BD-0227.4 [qualification]; BD-0198, BD-0194 [contract].
- BD-0276.2 → BD-0225.4, BD-0170.1 [build].
- BD-0276.3 → BD-0227.4, BD-0212.1 [qualification]; BD-0225.4, BD-0005.1 [contract].
- BDX-0027 → BD-0135.3, BD-0012.5 [contract]; BD-0164.4 [build].

**Batch 3 (28)**
- BD-0323 → BD-0296.2 [qualification]; BD-0005.1, BD-0059, BD-0320 [contract].
- BD-0322 → BD-0296.2 [qualification]; BD-0092.5 [contract].
- BDX-0028 → BD-0276.1 [qualification]; BD-0005.1 [contract].
- BD-0228.3 → BD-0209.2, BD-0082.1, BD-0012.3 [contract].
- BD-0228.2 → BD-0114 [contract].
- BD-0228.4 → BD-0114 [qualification].
- BDX-0018 → BD-0212.1, BD-0005.1, BD-0320 [contract].
- BD-0371.1 → BD-0370.1, BD-0370.2, BD-0370.3 [qualification].
- BD-0371.2 → BD-0005.1, BD-0059, BD-0320 [contract].
- BD-0229 → BD-0228.1, BD-0228.4 [qualification].
- BD-0370.1 → BD-0341 [contract]; BD-0351, BD-0353, BD-0338 [qualification].

The exact one-line `why` of each edge is in its metadata. Every edge is new, acyclic and milestone-consistent.

**OR3-03 check.**
- **§44.4 rule 23** covers only explicitly dated calendar checkpoints (rule 13; for example BD-0275 "by 2027-11-30"). No filer in this scope is one. The §40.3 When cells read M3 (KILL-CREW-PAIRING, KILL-AGENT-LLMOPS, GATE-HARN-8), M2 (GATE-FA-1), "Before the first campaign" (GATE-ARENA-3), "Before the first real connection" (GATE-AUTH-6), and "Standing; event-triggered" (KILL-GYM-FA). No added edge makes a dated filer wait.
- **Rule 34:** a read-only closure computation over the six roots BD-0328…BD-0332 and BD-0082 (177 beads) contains none of the 121 dependents, so every added edge leaves that closure parser-free.
- No read needed the "read at its cutoff, not waited for" marking.
- No bead in this scope files GATE-HARN-2 or GATE-HARN-4.

## Proposals (outside this scope, or operator-only)

1. **BD-0005.1 (W0):** its schema text still reads `declared_by` / `[[key]]`. Under OR3-02 it should become one `[keys.<check-key>]` table per key with `filer`, and the check should reject a record whose writer is not the filer. Every M3-a gate now describes the OR3-02 shape.
2. **BD-0212.1 (M2):** describe GATE-FA-1/2.toml in the OR3-02 shape as their first filer, and name BDX-0018 as the later appender of `m3-usd-cad`.
3. **BD-0139 (M1):** state that it creates `registries/gate_keys/GATE-ARENA-2.toml` (first filer, fixture key), which BD-0227.2 appends to.
4. **BD-0373.2 (M4):** append `[keys.ns11-v1]` (`filer = "BD-0373.2"`) to BD-0371.2's GATE-HARN-8.toml.
5. **BD-0262.2 (M4):**
   - append its own `release-profile-isolation` table to GATE-AUTH-6.toml;
   - its release-profile rerun names `reruns: BD-0236.3`.
6. **BD-0261:** "BD-0236: the GATE-AUTH-6 battery definition" should name BD-0236.3, with `reruns: BD-0236.3`.
7. **BDX-0026 (M4):** append its regional readiness, regional sizing and `campaign-close-regional` tables to BD-0227.4's files (C-63, OR3-02).
8. **BD-0122 (M1):** carry the release-type field lists itself, because BD-0234.x now quote them from the BD-0234 epic. The operator should decide where `impl ExposureLedger`'s methods live: an `frr-release` trait over the `frr-authz` type, or the ledger moved into `frr-release`.
9. **BD-0135.3 (M1):** CV-14.
   - Declare `ClaimText`, `StudyType` and `QualificationProgramRef`. It uses them in `CampaignRequest` and `Receipt`, but only M3's BD-0225.3 declares them.
   - Its `pub struct Signature` block is unmarked while BD-0012.5 declares `Signature` (its text says BDX-0012). BD-0257.2 and BD-0342 also say BDX-0012 declares `Signature`.
10. **BD-0257.4:** import `Connector` (an `frr-authz`/BD-0122 type) rather than redeclare it. BD-0257.2 and BD-0257.5 already cite BD-0234.5 and `test-hooks`; BD-0261.1 still needs checking.
11. **BDX-0010 line 178:** the planted sim-only verb is BD-0235.2's and runs in BD-0236.3, not BD-0236.2.
12. **BD-0236.2 retitle (operator-only, OR2-34):** "…citing BD-0236.3's shared isolation battery". The title still says it runs the battery.
13. **BD-0242 (predecessor proposal, C-70):**
    - add direct edges to the records it cites: BD-0236.2, BD-0227.1–.4, BD-0276.3, BD-0323, BDX-0018, BDX-0028 and BD-0371.2;
    - carry those citations by record path;
    - use the implicit `m3-exit-kill-judgment` key for KILL-AGENT-LLMOPS, adding no table to BDX-0028's file.
14. **BD-0343 (predecessor proposal, C-31):** name its receipts `docs/delivery/receipts/BD-0343/<date>-dr-case-2.json` and `-dr-case-3.json`, and BD-0227.4's GATE-ARENA-3 readiness records as their consumer.
15. **M1 quotes of the `frr-gym::task` types** (BD-0135.2 `Requirement`, BD-0136 `ValueSpec`, BD-0169.1 `TaskProgram`, BDX-0030): add OR3-01 markers ("Reproduced from BD-0126.1 …") and check drift.
16. **BD-0059 (M0):** list BD-0323 and BD-0371.2 as `cargo xtask gate-record` rule registrants.
17. **BDX-0010:** add BDX-0028 to code 863's users (digest D-29, OR2-35).
18. **BD-0232:** its gate e2e still reads "Not applicable" (OR2-12); outside this scope.
19. **OR2-15:** already done outside this scope. BD-0111.7 is the GATE-INF-RULES enforcing child.

## Steady-state signal

- **(a) Material changes:** 46 beads, plus the new child BD-0236.3.
- **(b) Editorial only:** 3 beads (WP-51, WP-47, BD-0228).
- **(c) Read and left unchanged:** 13 beads.

Most of the material changes come from conventions and rulings that were new in this round: CV-13 edges, CV-15 gate e2es, CV-9 key files, and OR3-01 and OR3-02 issued mid-round. Defects found independently of those were few, about ten:
- BD-0267.1 named the wrong producer;
- BD-0226.3 miscounted the signed fields;
- BD-0276.2's disposition sum was missing a field;
- WP-48 contradicted itself;
- three beads cited a nonexistent `plan-check` gate-decision check;
- BDX-0027 named the wrong `Signature` declarer;
- BD-0229 had a multi-verb step;
- `SizingReceipt` had no type.

**Judgment:** if the conventions stay frozen, a fourth round in M3-a would probably find a handful of material defects (about 3–6), mostly where out-of-scope producers change under it (BD-0005.1's schema, BD-0135.3's types, BD-0212.1's key files), not more than that.
