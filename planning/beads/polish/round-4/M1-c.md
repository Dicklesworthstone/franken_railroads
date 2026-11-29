# Polish round 4: scope M1-c

Actor `polish-r4-M1-c`. Every mutation ran with `--lock-timeout 30000 --no-auto-flush` and `RUST_LOG=error`. The scope is the 83 keys under `M1-c` in `planning/beads/polish/round-4/_partition.json`: milestone M1 issues of WP-03, WP-06, WP-15, WP-21, WP-23, WP-30 and WP-31, and those four epics' WP beads.

## Summary

| Count | Value |
|---|---|
| Descriptions revised | 40 of 83 (32 material, 8 editorial) |
| Read in full and left unchanged | 11 (all from the round-3 swept list) |
| Covered only by scripted sweeps and section reads | 32 (see section 8) |
| Children created | 0 |
| Blocking edges added | 11 (10 contract, 1 build), each with `{"plan":"polish round 4","purpose":…,"why":…}` |
| `acceptance_criteria` corrected under OR1-22 | 2 (BD-0102.1, BD-0072.3; both children). No plan-bead title or acceptance changed |
| Comments | 0 |
| Description lines changed against snapshot `s5a_polish_r4_pre` | 345 of 8,335 (4.1%; round 3 was 8.0% for this scope) |

**Checks.** `br dep cycles` and `python3 -I planning/beads/check_tracker.py . --from-db` ran after every batch (patches p1–p13, edge files e1–e5). Every run reported no cycles and 0 errors, 0 warnings. The last run checked 1,077 issues. Against `--baseline s5a_polish_r4_pre.jsonl`, the only drop left in this scope is BDX-0007 (HYPOTHESIS 16 → 15). Operator ruling OR4-07 settled that one (section 5).

**How the edits were applied.** I wrote every patch file with the Write tool in my scratch folder. A read-only helper then re-read each issue, checked that each old string matched exactly once, and checked the 13 headings and the placeholder pattern. It piped the new text to `br update <id> --description-file -` and verified that the stored text was byte-equal. Edge files went through an `edge_ok` check (exists, reached, cycle, milestone order, rule-34 roots) before `br dep add`.

## 1. Digest rows assigned to M1-c

| Row | Bead(s) | Result |
|---|---|---|
| C-52 | BD-0082.1 (frr-x0j.4.1), BD-0082.2 (frr-x0j.4.2), BD-0082.4 (frr-x0j.4.4), BD-0084 (frr-x0j.6), BD-0330 (frr-x0j.12), BD-0168.8 (frr-7hi.5.8) | **Done.** The first-text OR3-04 notes ("BDX-0010 needs no edge … listed for the operator") now state the amended ruling: an emitter or asserter of a conversion-proposed code keeps its direct CV-13 edge to BDX-0010, and B-05 says the edges stand. BD-0168.8's census reads every row, so both of its edges (BD-0014, BDX-0010) stand. |
| A-02 (M1-c part) | BD-0168.9 (frr-7hi.5.9), BD-0273 (frr-x0j.7) | **Done.** Both confirmed by reading. BD-0168.9's test 7 asserts RC-154; BD-0273's registration emits RC-630 (test 8, e2e step 4). Edges added, text updated. BD-0168.9 also restates its BD-0014 edge as standing, and its Out of scope and PO lines put the KILL-EPI-3 M1-exit judgment with BD-0176 (CV-10, OR2-04). |
| C-53 | BD-0103 (frr-dqw.2) | **Done.** `SlowOrderId` and `WindowId` are declared as `pub struct …(pub EntityKey)`: opaque, versioned, minted once (§8.6, plan line 2046; ID-47; DESIGN), with a single-home test `mow_ids_single_home` and three plants. Reading §35.1 for this showed that the five work identities (`MaintainerRef`, `MaintenanceProgramRef`, `MowScheduleRef`, `WorkAttemptId`, `CompletedWorkId`) belong to `frr-core::key`. BD-0012.1 declares them there, but BD-0103 and BD-0102.1 each also declared some of them. Both beads now import them as marked quotes (OR3-01). The fix was carried to BD-0102.1, BD-0102.2 and WP-21. |
| C-54, C-55 | BD-0122 (frr-23h.1) | **Done (OR4-03).** BD-0122 now carries the §29.6 release-side Rust block (plan lines 17210–17461: `EffectDraft` … `TargetReceipt`, including `StandingDelegation`, `Caveat` and `MonitorSpec`) and the full ledger block (`ExposureLedger`, `CapRow`, `RateWindow`, `IntendedCap`, `ExposureState`, `ExposureEntry`, `PreflightProof`). The pure transitions sit in `frr-authz` (HYPOTHESIS names). The nine operations are BD-0234.4's `frr-release` extension trait `ExposureLedgerOps`. `Mode` and `Target` are marked quotes of BD-0012.5 (C-08). A new section lists the names BD-0122 does not declare and their declarers. New tests: `release_types_single_declaration`, `ledger_transitions_checked`, and a planted `enum Mode`. 32,009 → 49,730 characters. |
| C-56 | BD-0164.2 (frr-7hi.1.2) | **Done.** Declares `BootstrapLauncher` and `GrantChannel` verbatim from §37.4 (plan lines 19950–19955). The BD-0250.1 import and edge are proposal P13. |
| C-57 | BD-0164.4 (frr-7hi.1.4) | **Done (OR4-03).** `EvalCap` and the `Env::fork_truth` declaration are BD-0126.1's; BD-0127 implements `fork_truth`. Edge BD-0164.4 → BD-0126.1 added; the OR2-07 edge to BD-0127 stands. |
| C-58 | BD-0164.5 (frr-7hi.1.5) | **Done.** `IdemKey` is BD-0012.5's; `RequestRef` and `RetryDisposition` are BD-0052's; `DurableDisposition` is BD-0054's. The same `IdemKey` misattribution was also fixed in BD-0164.2 (fresh reading). |
| C-59 | BDX-0021 (frr-x0j.14) | **Done.** `UnresolvedReason` → `OracleUnresolvedReason`, with a note: §35.1 reserves the name for BD-0344's `frr-core::quantity`. The variants are unchanged, so BD-0170.2 and BD-0331 still read correctly. |
| C-60 | BD-0330 (frr-x0j.12) | **Done.** A later family release files its own record under its own key table and never under `generated`; a correction of BD-0330's record is a new dated `generated` record filed by BD-0330. The filer list names BD-0402.3 (`mine-rail-v1`, key DESIGN), the gate child that M5-M6-MP-a created this round under OR3-06. The related conflict is proposal P12. |
| C-61 | BD-0273 (frr-x0j.7) | **Done.** BD-0273 is the markup's freeze owner. It records `rfq_markup` once, before intake, and changes it only under a new family version (RC-630 otherwise). Consumers read it and restate no number. Fresh finding: scope item 4's freeze record left out `rfq_markup` and `time_to_place_rule`, which e2e step 5 checks; both were added. |
| C-62 | BD-0072 (frr-neo.8), BD-0073 (frr-neo.9), BDX-0006 (frr-x0j.13), and follow-ons in BD-0072.1, BD-0072.2, BD-0072.3, BD-0073.3 | **Done, with one deviation.** BD-0072's battery now runs `frr src poll --once`, eight `frr src admit` calls, the control, and `frr src query --reviews` as `cab_step`s with CV-3 exits (denominator 11 → 12; planted run now fails first at step 3). BD-0073's poll, admit, crash-injected promote, retry and race are `cab_step`s (exit 3 for a quarantine, 6 for the lost CAS). The crash step records the termination status in place of an exit; the denominator stays 15. **BDX-0006's rerun is in the bead, not a new bead.** E2E steps 10–15 serve the four encoded payloads from BD-0030's fixture server, poll them in, and run `frr src interpret` for EP 724, Form 71, Form 55, R-1 720 and R-1 755 (denominator 9 → 15), with edge BDX-0006 → BD-0030. A child bead cannot wait on its parent's payload writers in br, and a sibling would need a new BDX number, which is the operator's to allocate (proposal P19). |

## 2. OR3 and OR4 follow-through

- **`WindowId` (focus file):** done under C-53.
- **OR4-03:** BD-0164.4 imports `EvalCap` (C-57). BDX-0012 already imported `Signature`, `SigAlg` and `KeyId` from BD-0012.5 (checked, no change). BD-0122 carries the full `ExposureLedger` (C-54).
- **OR4-07:** BDX-0007 (frr-neo.12) files KILL-SRC-1 and KILL-SRC-2 through BD-0059's `cargo xtask gate-record`. It adds its own `(KILL-SRC-n, <key>)` rule rows and new unit test 27 `gate_record_rules`. E2E steps 2–4, 7 and 8 file through `gate-record` with `record_matches == true`. The denominator stays 14. Edge BDX-0007 → BD-0059 added; the acceptance field is unchanged.
- **OR4-06:** BD-0168.3 (frr-7hi.5.3) and BDX-0007 replace the "implicit `m1-exit-kill-judgment` key" text. BD-0176 appends its own `[keys.m1-exit-kill-judgment]` table to the kill's key file.
- **OR4-02:** C-52 applied.

## 3. Every description change

Material (32):

| Key | Tracker ID | What changed and why |
|---|---|---|
| BD-0082.1, BD-0082.2, BD-0082.4, BD-0084, BD-0168.8 | frr-x0j.4.1, frr-x0j.4.2, frr-x0j.4.4, frr-x0j.6, frr-7hi.5.8 | C-52 (section 1). |
| BD-0330 | frr-x0j.12 | C-52 and C-60. Also a new Risks bullet that states the OR2-31 conflict (P12). |
| BD-0168.9 | frr-7hi.5.9 | A-02 edge text; BD-0014 edge stands; KILL-EPI-3 judgment owner. |
| BD-0168.3 | frr-7hi.5.3 | OR4-06 key text. |
| BD-0273 | frr-x0j.7 | C-61; `rfq_markup` and `time_to_place_rule` added to the freeze record; BDX-0010 dependency bullet. |
| BD-0122 | frr-23h.1 | C-54, C-55, C-08 and OR4-03 (section 1). |
| BDX-0007 | frr-neo.12 | OR4-07 and OR4-06 (section 2). |
| BD-0103 | frr-dqw.2 | C-53 and the work-identity CV-14 fix. Fresh: the e2e summary line now lists its denominator and first failing step, and a planted run `E2E_PLANT=no_possession_check` (exit 2 at step 4) was added, because the script had none. |
| BD-0102.1 | frr-dqw.1.1 | `CompletedWorkId` and `WorkAttemptId` imported from BD-0012.1 as marked quotes; `MowCategory` stays declared here (HYPOTHESIS note: §35.1 puts it in `frr-core::service`, P6). The acceptance was corrected to match (section 4). |
| BD-0102.2 | frr-dqw.1.2 | `CompletedWorkId`, `WorkAttemptId`, `AssetId` and `InstallationId` come from `frr-core::key` (BD-0012.1); `MowCategory` from BD-0102.1. |
| BD-0164.2 | frr-7hi.1.2 | C-56. Fresh: `IdemKey` was attributed to BD-0054; it is BD-0012.5's. |
| BD-0164.4 | frr-7hi.1.4 | C-57. Fresh: BD-0052's `Verb`/`JobRule` now has a direct edge (CV-13). |
| BD-0164.5 | frr-7hi.1.5 | C-58. |
| BDX-0021 | frr-x0j.14 | C-59. |
| BD-0072, BD-0073 | frr-neo.8, frr-neo.9 | C-62 (section 1). |
| BD-0072.3 | frr-neo.8.3 | E2E pointer moved to step 12 and the Cab verb; acceptance corrected (section 4). |
| BDX-0006 | frr-x0j.13 | C-62: e2e steps 10–15, logging, exits, planted-run note, checklist, BD-0030 dependency. Label restored (section 5). |
| BD-0083.2 | frr-x0j.5.2 | Fresh. The Dependencies section said only "inherits the parent's producer". It now names the inherited blockers and the CV-13 edge to BD-0065.1. It also records that the "evaluator's campaign ledger" has no M1 declarer: BD-0225 is M3. The tests run on a test-local fixture (HYPOTHESIS; P16). |
| BD-0161.3 | frr-xgr.1.3 | Fresh. The E2E section claimed that BD-0162's script has a planted-batch step; it has none (BD-0162.4's unit test 6 covers the case). A stale "propose an M2 fit bead" note now names BD-0189.9. BD-0189.9 added downstream. |
| BD-0161.3.2 | frr-xgr.1.3.2 | Fresh. Same false e2e coverage claim, corrected. BD-0161.3.3 and BD-0189.9 added downstream. |
| BD-0161.3.3 | frr-xgr.1.3.3 | Fresh. The bead registers both models in BD-0161.3.2's `ErrorModelVersion` but had no edge to it; edge added (CV-13). "The polish log proposes an owner" now names BD-0189.9. The status-enum gap is P17. |
| BD-0164.1 | frr-7hi.1.1 | Fresh. Tests 6–7 read BD-0052's `registries/verbs.toml` and `JobRule::Job`; direct edge added (CV-13). |
| BD-0164.3 | frr-7hi.1.3 | Fresh. Test 6 maps to a terminal code declared in a BD-0052 registry row; direct edge added (CV-13). |
| BD-0358 | frr-dqw.4 | Fresh. `AssetId` was attributed to BD-0102; it is BD-0012.1's `frr-core::key` type (§35.1). |
| BD-0359 | frr-dqw.5 | Fresh. Same fix for `AssetId` and `InstallationId`. The missing consumers BD-0108.2 and BD-0278.2 were added to the downstream list. |
| BD-0104 | frr-dqw.3 | Fresh. The e2e had no whole-run plant. `E2E_PLANT=no_possession_check` was added (exit 2 at step 4), with a checklist line. |
| BD-0082 | frr-x0j.4 | Fresh (BDX-0010 sweep). E2E step 5 asserts conversion-proposed RC-540 (`refusal_code == 540`), but only the children had a direct BDX-0010 edge. Under OR3-04 as amended, the edge and a Dependencies bullet were added. BD-0082 is a rule-34 root; BDX-0010's closure holds no parser, BD-0036 or BD-0305. |

Editorial (8):

| Key | Tracker ID | What changed |
|---|---|---|
| WP-21 | frr-dqw | The work identities are `frr-core::key` types; the split line now says "BD-0102.1 registry and `MowCategory`". |
| BDX-0012 | frr-877.14 | The `ExposureBasis` risk note now cites OR4-05 and BD-0122's rename proposal, in place of "the lint must key on path". |
| BD-0072.1, BD-0072.2 | frr-neo.8.1, frr-neo.8.2 | E2E pointers now name the `frr src admit` `cab_step`s, with the verb name labelled HYPOTHESIS. |
| BD-0073.3 | frr-neo.9.3 | Steps 11–13 are Cab steps; step 15 is the frozen-reader `artifact_step`. |
| BD-0161.4.1 | frr-xgr.1.4.1 | BD-0307.1 added downstream (`CovariateSupplier`). |
| BD-0163 | frr-xgr.3 | E2E step 4 names BD-0005.1's `cargo xtask registry-check docs/delivery`. The HYPOTHESIS label is kept. |
| BD-0074 | frr-neo.10 | The stale note "edge BD-0074 → BDX-0007 is proposed for removal" now says the operator removed it (OR3-08). |

## 4. Acceptance corrections (OR1-22, children only)

- **BD-0102.1 (frr-dqw.1.1):** "…with WorkAttemptId, CompletedWorkId and MowCategory defined there for frr-mow to re-export…" → "…with MowCategory defined there for frr-mow to re-export and WorkAttemptId and CompletedWorkId imported from frr-core::key (BD-0012.1)…". The old text contradicted CV-14 and the corrected description.
- **BD-0072.3 (frr-neo.8.3):** "the frr src reviews verb" → "the frr src query --reviews verb (BD-0052's src.query row; the requested frr src reviews is consolidated into it)". The old spelling is a usage error (exit 2) under BD-0052's consolidation map.

## 5. Label drops

**BDX-0006** (`_label_drops.md`: HYPOTHESIS 12 → 10 since s1):

| s1 fragment | Disposition |
|---|---|
| `HYPOTHESIS)` (synthetic offered as real: "code to be registered … HYPOTHESIS") | **Ruling.** The code is RC-254, a conversion-proposed row of BDX-0010 (CX-x3-81), shared with BD-0021.1's NL-9 row. |
| `HYPOTHESIS)` (stale registry citation) | **Ruling.** The code is RC-268, a conversion-proposed row of BDX-0010 (CX-x3-81). |
| `sh` (name HYPOTHESIS)` | **Kept.** The text now reads `e2e/gen_parser_parity.sh` (name HYPOTHESIS; serves BDX-0006 …). |
| `interpret`, as BD-0032's e2e names it, HYPOTHESIS)` | **Moved, then restored.** Round 2 moved steps 3–6 to artifact steps. The label returns on the new Cab step 11: "verb `src.interpret`, HYPOTHESIS name, as BD-0032's e2e names it". |

BDX-0006 no longer appears in the s1 baseline warnings.

**Drops within this round (against s5a):**
- BDX-0007, 16 → 15. **Ruling:** OR4-07 replaced the "HYPOTHESIS reading by analogy with OR2-13" that kill evaluation is governance.
- BD-0072.1, BD-0072.2 and BD-0072.3. Their harness-name labels (`xtask waybill admit`, `xtask waybill reviews`) went with the harness text. I **restored** the counts on the new text, which marks the verb and flag names (`src.admit`, `src.query --reviews --source --at`) as HYPOTHESIS, as BD-0052's owner-proposed rows. None of these drops is still flagged.

## 6. Edges added (11)

| Dependent → dependency | Purpose | Why |
|---|---|---|
| BD-0168.9 → BDX-0010 | contract | A-02: test 7 asserts conversion-proposed RC-154 |
| BD-0273 → BDX-0010 | contract | A-02: emits RC-630; test 8 and e2e step 4 |
| BDX-0007 → BD-0059 | contract | OR4-07: files through `cargo xtask gate-record` and adds its own rule rows |
| BD-0164.4 → BD-0126.1 | contract | OR4-03 / C-57: `EvalCap` and the `Env::fork_truth` declaration |
| BDX-0006 → BD-0030 | build | C-62: fixture server and `frr src poll` for e2e steps 10–15 |
| BD-0083.2 → BD-0065.1 | contract | CV-13: world addresses, streams and seal commitments |
| BD-0161.3.3 → BD-0161.3.2 | contract | CV-13: registers its models in `ErrorModelVersion` |
| BD-0164.1 → BD-0052 | contract | CV-13: `registries/verbs.toml`, `JobRule::Job` |
| BD-0164.3 → BD-0052 | contract | CV-13: the registry row's terminal code |
| BD-0164.4 → BD-0052 | contract | CV-13: `Verb { projection, job }` |
| BD-0082 → BDX-0010 | contract | OR3-04 amended: e2e step 5 asserts conversion-proposed RC-540 |

Every edge passed these checks before it was added:
- it did not already exist and does not close a cycle;
- it respects milestone order (every target is M0 or M1);
- it puts no WP-07 parser, BD-0036 or BD-0305 into any rule-34 root's closure;
- it is not a rule-13 or rule-23 read.

BD-0083.2 sits in BD-0330's closure, and BD-0065.1 is already in it. BD-0082 is itself a rule-34 root, and it already reached BDX-0010 before the edge was added.

**BDX-0010 codes in scope beads with no direct edge, by disposition:**
- RC-201, RC-302, RC-608 and RC-840 in BD-0161, BD-0161.3, BD-0161.3.1, BD-0161.3.3, BD-0161.4, BD-0161.4.2, BD-0164, BD-0164.2, BD-0164.5, BD-0167, BD-0168, BD-0168.1, BD-0168.2 and BD-0168.7: no edge. These are plan-numbered reuse rows, and every one of these beads reaches BD-0014 (CV-13 infrastructure exception).
- RC-420 in WP-21 and RC-608 in WP-31: no edge, because they are epics (OR4-10).

## 7. Hand-off audit of round-3 edges

There are 83 blocking edges on scope beads with `plan = polish round 3` metadata. I checked them with a read-only script and then by hand where it flagged something.
- **Exact names:** every CamelCase, snake and kebab name in each `why` appears in the consumer's text. Receipt paths were checked against the producers' Close evidence. For example, BD-0163's ten cited receipts match BD-0161 and BD-0162.1–.5 exactly.
- **Milestone feed:** every producer is W0, M0 or M1, feeding M1 consumers.
- **Why matches the text:** all match except one. The why on **BD-0103 → BD-0102.1** says that `frr-mow` re-exports `WorkAttemptId`, `CompletedWorkId` and `MowCategory` from BD-0102.1. After this round only `MowCategory` comes from there. The edge itself stands (`MowCategory` and the synthetic registry), so I propose restating the metadata only (P18).
- **Rules 13, 23 and 34:** no edge reads a dated record at its cutoff, and none adds a parser to a rule-34 closure. BD-0074 → BDX-0007, the one round-3 edge that broke rule 23, was already removed under OR3-08.

**No edge removals proposed.**

## 8. Reading coverage

- **Round-3 swept beads (23), read in full:**
  - Changed (12): BD-0073.3, BD-0083.2, BD-0122, BD-0161.3, BD-0161.3.2, BD-0161.3.3, BD-0161.4.1, BD-0164.1, BD-0164.2, BD-0164.3, BD-0358, BD-0359.
  - Read in full and unchanged (11): BD-0073.1, BD-0073.2, BD-0123, BD-0161.2, BD-0161.4, BD-0161.4.2, BD-0161.4.3, BD-0162.1, BD-0162.2, BD-0162.4, WP-23.
- **Other beads changed this round (28)** were read wherever they were edited: section by section, plus the sections around each edit.
- **Not read in full this round (32).** These beads were checked against the polish prompt only by scripted sweeps, plus section reads where a sweep flagged something:
  - stale forward references and pointers;
  - e2e logging fields, denominators and planted runs;
  - unmarked duplicate type declarations across the tracker;
  - BDX-0010 codes without an edge.

  The beads: BD-0082.3, BD-0083, BD-0083.1, BD-0102, BD-0124, BD-0125, BD-0161, BD-0161.1, BD-0161.3.1, BD-0162, BD-0162.3, BD-0162.5, BD-0164, BD-0165, BD-0166, BD-0167, BD-0168, BD-0168.1, BD-0168.2, BD-0168.4, BD-0168.5, BD-0168.6, BD-0168.7, BD-0168.10, BD-0168.11, BD-0168.12, BD-0269, BD-0310, BDX-0011, BDX-0024, WP-30, WP-31.

  The sweeps found three things:
  - BD-0074's stale note;
  - the missing plants in BD-0103 and BD-0104;
  - BD-0082's missing BDX-0010 edge. BD-0082 was then section-read and moved to the changed list.

  The other flags checked out as false positives: BD-0166's `EffectField` block is a marked quote, and the BDX-0010 reuse rows are plan-numbered codes (section 6).

## 9. Proposals for the operator and other scopes

1. **P1 (W0-M0-b, BD-0012.1; OR4-04).** Declare in `frr-core::key`, with the home labelled HYPOTHESIS, the §29.6 ids and refs that no bead declares: `EffectId`, `DelegationId`, `IssuerId`, `RegisteredOperationId`, `ConnectorKey`, `DelegationRef`, `DoaRowRef`, `OfficerRef`, `DestinationRef`, `KillSwitchRef`, `CalibRef`, `SetRef`, `LaneRef` and `RateScopeRef`. The operator should confirm, because the §29.6 owner table puts the refs in `frr-authz`. Also carry the §18.6 shapes of the Section Gang identities (as BD-0103 now quotes them).
2. **P2 (plan erratum; M1-b, BDX-0023).** Two types are called `ExposureBasis`. The plan cites §29.6's four times and §15.18's twice, so under OR4-05 BDX-0023's §15.18 type takes a new name.
3. **P3 (M1-d, BD-0176).** BD-0176 uses the KILL-SRC keys `m1-exit-src-mx-003` and `m1-exit-<source-id>`. They should be BDX-0007's declared `src-mx-003-exit` and `<source-key>-exit`, with the milestone in the front matter.
4. **P4 (BD-0059's scope).** List BDX-0007 among `gate-record`'s rule-row registrants.
5. **P5 (M3-a, M5-M6-MP-b; OR3-01, OR4-12).** BD-0122 now declares the §29.6 release-side and ledger types. Some copies in other beads may not be marked as quotes; a scripted sweep did not find markers on these (a marker set at block level may have been missed):
   - BD-0234.2: `ActorCheckRecord`, `CheckResult`, `DraftRoute`;
   - BD-0234.3: `DoaRow`, `HumanAuthorityToken`, `Nonce`;
   - BD-0234.5: `FenceToken`, `SendIntent`, `SendOutcome`, `TargetReceipt`;
   - BD-0257 and BD-0257.1: `Caveat`, `MonitorSpec`, `DelegationState`, `Requirements`, and BDX-0012's `StandingBasis`;
   - BD-0257.2: BDX-0012's `ExposureClaimKind`.

   Each should be a marked quote that matches its declarer. BD-0257.1's "until the operator rules" note is stale. BD-0234.4's transition names are now listed in BD-0122.
6. **P6 (`MowCategory`).** §35.1 (plan lines 19519–19522) puts it in `frr-core::service`. BD-0102.1 declares it in `frr-assets::work`, as the lowest user under OR4-03. Confirm that, or move it to a BD-0012-family bead.
7. **P7 (`WindowId`, `SlowOrderId`).** Confirm the home `frr-mow` (BD-0103, the lowest user). The other option is `frr-core::key` under OR4-04 if a second crate (for example `frr-kernel`'s mow adapter) names them.
8. **P8 (BD-0103).** These names need declarers: `ProgramId`, `SimPossessionRef`, `ScheduleConflictRef`, `ServiceScenarioRef`, `InspectionId`.
9. **P9 (BD-0110's scope).** BD-0110 cites BD-0103 for `WorkAttemptId`, `CompletedWorkId` and `MaintainerRef`. It should cite BD-0012.1, and BD-0102.1 for `MowCategory`.
10. **P10 (M2-b, BD-0199.1).** Its unmarked `pub struct AfeId(pub Blake3);` duplicates BD-0012.1's `AfeId`.
11. **P11 (W0-M0-b, BDX-0010 `contexts`; OR4-02).** Add BD-0168.9 (RC-154) and BD-0273 (RC-630) as edge holders. Either list BD-0168.8 as a registry-wide reader or leave it out.
12. **P12 (operator; C-60 remainder).** Five beads say they run behind BD-0330's `generated` record and file no family-release record of their own: BD-0291 (`gen:corridor-fallback/v1`), BD-0321, BDX-0013, BDX-0024 (`gen:four-yard-corridor/v1`) and BDX-0025. Under OR2-31 each sealed family release has its own record. BD-0330's `inputs` list only the three M1 cards, and BDX-0024 waits on BD-0330. Rule whether each release needs its own record, filer and key table, as BD-0308.3 and BD-0402.3 have.
13. **P13 (M5-M6-MP-b, BD-0250.1; C-56).** BD-0250.1 should import `BootstrapLauncher` and `GrantChannel` from BD-0164.2 as marked quotes, with the edge BD-0250.1 → BD-0164.2 [contract]. The edge is checked: acyclic, milestone order holds (MP is unordered), rule 34 is clean. BD-0261.2's dependency text should cite BD-0164.2's channel.
14. **P14 (operator; W0-M0 BD-0053).** BD-0053 refuses a mutating verb without `frrd` (RC-612, exit 4). Yet these beads run mutating `src` verbs as `cab_step`s with no `frrd` (BD-0164) in their closure: BD-0029 and BD-0030 (M0), and now BD-0072, BD-0073 and BDX-0006 (M1). Rule whether `src` verbs run against the local store without `frrd`, or whether these beads need an edge to BD-0164. Every edge to BD-0164 was checked: acyclic, milestone order holds, rule 34 is clean.
15. **P15 (W0-M0, BD-0052).** The `src.admit` row lists only `--promote`. Register the admission-target flags (`--source <SRC-ID> --snapshot <id>`, HYPOTHESIS) that BD-0072 and BD-0073 now use.
16. **P16 (operator; BD-0083.2).** Name an M1 owner for the evaluator's campaign ledger that PO-GEN-6's tests use, or confirm the test-local fixture. BD-0225 (M3) owns the durable spending index.
17. **P17 (M1-c and M2, BD-0161.3.2).** Declare the `ErrorModelVersion` status enum in BD-0161.3.2, for example `Fitted { slice, interval, fit_manifest } | Unfitted { awaiting }` (HYPOTHESIS names). BD-0161.3.2 owns the registry and is now upstream of both BD-0161.3.3 and BD-0189.9. This matches the M2 scope's BD-0189.9 note.
18. **P18 (operator; edge metadata).** Restate the `why` of BD-0103 → BD-0102.1 as "frr-mow re-exports BD-0102.1's MowCategory and runs on its synthetic registry (fixtures/mow/possession_basic.toml)". The edge stays.
19. **P19 (operator; C-62).** If BDX-0006's Cab-surface rerun should be its own bead rather than e2e steps 10–15, it needs a new BDX number. It would sit under WP-15 with an edge to BDX-0006. A child of BDX-0006 cannot work, because it could not wait on its parent's payload writers. As e2e steps, BD-0084 and BD-0154 (and through them the M1 exit) now wait on the shipped-path rerun.
20. **P20 (M2, BD-0366.1; M5, BD-0390).** BD-0366.1 should mark its `LoadEffectInterval` as a quote of BD-0358's M1 declaration. BD-0390 should mark `InterventionGraphRef` and `MechanismId` as quotes of BDX-0012.

## 10. Rule slips

I found none in file handling, br flags or forbidden commands:
- All writes went through Write or Edit, into this log or my scratch folder.
- br ran with no delete, close, status change, `dep remove` or sync.
- There were no web calls, no helper agents and no bare `bv`.

Three points to state honestly:
1. One `br dep add` (BD-0273 → BDX-0010) failed with "database is busy" because of another workload. It was re-run and verified.
2. A dry run caught a malformed block in patch p5 before anything was applied.
3. Two steps were not done as written:
   - BDX-0006's rerun went into the bead rather than a new bead (P19);
   - the re-read of the 32 beads in section 8 was done by sweeps, not in full.

## 11. Round size and steady-state signal

**Size: medium.**
- (a) **Material: 32 beads.** 16 of them had a fresh-reading finding:
  - 12 came from fresh reading alone: BD-0082, BD-0083.2, BD-0102.1, BD-0102.2, BD-0104, BD-0161.3, BD-0161.3.2, BD-0161.3.3, BD-0164.1, BD-0164.3, BD-0358 and BD-0359;
  - 4 mixed an assigned row with a fresh finding: BD-0103, BD-0164.2, BD-0164.4 and BD-0273.

  The other 16 came from digest rows, rulings and focus assignments.
- (b) **Editorial: 8.**
- (c) **Read in full and unchanged: 11.**

Description churn fell from 8.0% to 4.1%. **A fifth round is needed, but it can be narrow.** The full reads of the 23 swept beads found defects in 12 of them: CV-13 gaps, misattributed declarers, stale owner pointers and false e2e coverage claims. Fresh reading still finds material defects at about half the rate per bead read, and 32 beads in this scope have not had a full read in rounds 3 or 4. Round 5 for M1-c should:
- read those 32 in full;
- apply the cross-scope proposals P5, P9, P10, P13 and P20 and the operator rulings on P1, P12 and P14.

No convention work is needed.
