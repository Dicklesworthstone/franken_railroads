# Polish round 4 — scope M1-d

Agent actor: `polish-r4-M1-d`. Scope: the 77 issues under `"scope": "M1-d"` in `_partition.json` (WP-18, WP-19, WP-20, WP-26, WP-29 and WP-34 and their beads, plus BD-0176, BD-0270, BD-0277, BD-0300, BD-0303, BD-0319, BD-0339, BD-0342, BD-0348, BD-0350–BD-0353 and BD-0357/BD-0357.1).

Every mutation used `RUST_LOG=error` and `--lock-timeout 30000 --no-auto-flush --actor polish-r4-M1-d`. Each description update was preceded by a fresh `br show <id> --json` read and applied through `--description-file -` from a read-only substitution helper. Each replacement string had to occur exactly once. After each of the five batches, `br dep cycles` and `python3 -I planning/beads/check_tracker.py . --from-db` were both clean. One run in batch 4 reported a transient milestone error, "BD-0068 (M0) waits on BD-0319 (M1)". No such edge existed when I queried right after, and the immediate rerun was clean (0 errors, 0 warnings). It came from another agent's in-flight write, not from this scope's edits.

No bead's title or acceptance field was changed. No issue was closed, deleted or re-statused, and no edge was removed. No epistemic label was dropped. Each new statement carries its label: home HYPOTHESIS for the BD-0012.1 key homes, HYPOTHESIS for the `xtask gate-record` names.

## 1. Order of work

1. Digest rows C-66, C-67, C-68 (in part), C-69 and C-70 (§3).
2. Operator rulings:
   - OR4-03: BD-0319, BD-0342 and the `InterchangeId` beads.
   - OR4-04: BD-0142's `DelayVolumeFitRef` and the `LawVersionId` declarer (C-09).
   - OR4-06 and OR4-11: BD-0176.
   - A-02: no M1-d beads are listed in it.
   - OR4-08: codes respelled in touched beads.
   - OR4-09 and OR4-10: no foundation-type or epic edges (§4).
3. Label drops: `_label_drops.md` lists **none** for M1-d, so none was made.
4. Hand-off audit of every round-3 edge on scope beads (§5).
5. Full read of the 30 beads round 3 left unchanged, then a targeted re-read of the other 47 (§6).

## 2. Changes, by bead

| Key | Tracker ID | What changed | Why |
|---|---|---|---|
| BD-0176 | frr-28l.1 | Full rewrite of the kill block. Scope item 6 now has three dispositions (CV-10 judgment here; cited; subject not yet built). Scope item 11 has the OR4-06 key tables `[keys.m1-exit-kill-judgment]` with `filer = "BD-0176"`, with `kind` mapped INT→Integrity, PERF→Performance, KA→KnownAnswer, PAR→Parity and PERF+INT→Integrity. The M1-timed kill table gained a disposition column. A 41-row standing-kill table was added: 21 CV-10 judgments, 6 cited, 4 cited-if-filed, 10 subject-not-yet-built. Tests 18 and 20 were extended and test 21 `m1_exit_kill_block_complete` added. E2E step 9's predicate was extended, step 12 now includes the kill key files, and a new step 14 `kill-records` raises the denominator to 14. The checklist, proof obligations, cited-key lists and risks were updated. The dependencies now carry a "read if present, not waited for (ID-54)" list: BD-0181, BD-0177, BD-0251.1, BD-0251.3 and BD-0252.2. | C-69; OR4-06 (no implicit kill key); OR4-11 (every exit lists every standing kill). **Fresh reading:** five kills judged elsewhere were being re-judged, against OR2-04. They are now cited: KILL-KERN-D0 (BD-0120 `m1-kill-kern-d0`), KILL-YC-1 and KILL-YC-2 (BD-0160), KILL-ECON-2 (BD-0146's GATE-ECON-2 `crn-rho`) and KILL-GYM-CENSUS (BD-0134). Scope item 10's stale BDX-0019 `m1-exit-ledger` sentence was removed (C-23). |
| BD-0081 | frr-wiw.6 | The consumer line names BD-0168's round-3 children. BD-0168.10 runs T-KERN-17 and BD-0168.4 files GATE-KERN-5 and GATE-RT-1. BD-0168.11 runs the suite and battery and BD-0168.5 files GATE-RT-2. | C-66 |
| BD-0081.2 | frr-wiw.6.2 | Consumers now name BD-0168.10 and BD-0168.4. The KILL-RT-1 line now reads: if the kill fires in BD-0168.10's run, BD-0168.4 writes its event, and BD-0176 judges the kill. | C-66. **Fresh reading:** "KILL-RT-1 is evaluated by BD-0168" contradicted OR2-04 and BD-0176. |
| BD-0081.3 | frr-wiw.6.3 | Consumers now name BD-0168.11 (runs the suite and battery) and BD-0168.5 (files the GATE-RT-2 records). | C-66 |
| BD-0099 | frr-1f0.5 | Unit tests 1–6 are retargeted from "`xtask plan-check`'s gate-decision check", which no bead builds, to this bead's three `(gate, key)` rule rows in BD-0059's `cargo xtask gate-record`, run with `--check`. E2E steps 2–4 run `gate-record` with the predicate `record_matches == true` and no unresolved or invalid evidence. Added a BD-0059 [contract] dependency bullet and a HYPOTHESIS risk note. A slug reference to "BD-0081" was corrected to "BD-0081.1". | C-67; CV-13 |
| BD-0160 | frr-uv3.8 | Line 13: OR4-06 replaces the "implicit key" text, and BD-0189.4's appended `[keys.m2-eis-proportional-baseline]` table in `KILL-YC-1.toml` is noted. Line 27: BD-0189 corrected to BD-0189.4. Line 46: the register's filing cell is "—", BD-0160 judges both kills, and BD-0176 cites them. Test 9 gains a plant accepting BD-0189.4's appended table. | C-68 (the M1-d part). **Fresh reading:** line 46 had named this bead the "register filer". |
| BD-0277.2 | frr-om2.8.2 | Line 11: BD-0169's copy of `EpisodePricingInput`, `EpisodePricing` and `price_episode` is now recorded as a marked quote that matches. | C-70; OR4-12 |
| BD-0319 | frr-wiw.7 | The scope sentence and code-block markers now read as marked quotes: `EvidenceRead` and `CurrentUseView` from BD-0019.4, `ResolvedCheck` from BD-0069, `GateUseDecision` from BD-0320. Added dependency bullets for BD-0069 (edge) and BD-0019.4 (reach only, OR4-09). Batch 4: the Downstream line names BD-0168.9 (parity run through this adapter; edge present) and BD-0168.3 (files GATE-EPI-3). | OR4-03; CV-14; consistency with C-66 |
| BD-0342 | frr-om2.13 | Line 61: BDX-0012 declares only the `ExposureBoundReceipt` family, while `Signature`, `SigAlg`, `KeyId` and `ArtifactDigest` come from BD-0012.5 (reach, OR4-09). The dependency bullets were split. Batch 4: `335` respelled `RC-335` on four lines. | OR4-03; OR4-08 |
| BD-0143 | frr-om2.4 | Keys paragraph: BD-0012.1 homes `InterchangeId`, `HandoffLineageId` and `HandoffAttemptId` and declares `InterchangeId(u32)`, and the stale "registering them is a §35.1 hand-off" was removed. Batch 4: `ClearingRef { house, cycle }` and `SettlementId(Blake3)` were moved out of the `::settle` type list. They are `frr-core::key` types: plan lines 12242–12243 mark both `frr-core::key`, and §35.1 at line 19460 lists them. BD-0012.1 declares them, and `::settle` only derives `SettlementId` values. | OR4-03. **Fresh reading:** a CV-14 second declaration of two `frr-core::key` types. |
| BD-0097.3 | frr-1f0.3.3 | The `NoItinerary` block is now a marked quote of BD-0095.2 (§16.4). `InterchangeId` is credited to BD-0012.1 and `ServiceRun` to BDX-0011. Added a BD-0012.1 reach-only dependency bullet. | OR4-03. **Fresh reading:** the unmarked `NoItinerary` copy was a CV-14 second declaration. |
| BD-0142 | frr-om2.3 | Out-of-scope `DelayVolumeFitRef` bullet: BD-0012.1 declares the type (home HYPOTHESIS). The fits come from BD-0191's new child, and until it files a v0 scenario has an empty `delay_volume` (HYPOTHESIS, OR4-04). BD-0142 builds no `ContinentalScenarioV0`. Batch 5: the child is named, BD-0191.5, created by polish-r4-M2-c. | OR4-04 |
| BD-0095.1 | frr-1f0.1.1 | Line 60: BD-0317's two enum copies are now marked quotes. On lines 61, 77, 120 and 123, `LawVersionId` is declared by BD-0012.1. The round-3 close blocker is gone. Close evidence cites `key::shared_reference_single_home`. No edge was added (OR4-09). | C-09 / OR4-04 |
| BD-0095 | frr-1f0.1 | Line 120: `LawVersionId` declarer is BD-0012.1. | C-09 / OR4-04 |
| BD-0092.1 | frr-ily.1.1 | Line 127: `LawVersionId` declarer is BD-0012.1. | C-09 / OR4-04 |
| BD-0092.3 | frr-ily.1.3 | Line 97: `LawVersionId` declarer is BD-0012.1. | C-09 / OR4-04 |
| BD-0095.2 | frr-1f0.1.2 | Dependencies: `EventBudget` is credited to BD-0013.1 (`frr-core::time`) and `StreamNamespace` to BD-0015 (`frr-core::rng`), both reached. They had been credited to BD-0012. | **Fresh reading:** wrong producer named (CV-13/CV-14). |
| BD-0300 | frr-om2.10 | The "Registration" paragraph became "Keys (`frr-core::key`)". BD-0012.1 declares all eight IDs (`QuoteId`, `QuoteRef`, `RfqId`, `ContractRef`, `TariffItemRef`, `ShipperSiteId`, `ShipmentId`, `ChargeId`), and this bead imports them. It only mints `ShipmentId` values and derives `ChargeId` values. | **Fresh reading:** the paragraph read as if this bead registered the keys itself, a CV-14 second-declaration risk. Plan lines 12000 and 12219 put both types in `frr-core::key`. |
| BD-0270 | frr-uv3.9 | Unit tests 1–6 and 8 now run this bead's three `(GATE-EPI-5, <key>)` rule rows in BD-0059's `cargo xtask gate-record`, using `--check`. Test 7 is BD-0176's evaluator check and test 9 is BD-0005.1's ledger check. Before, the tests named only "the gate-record check". Added a BD-0059 [contract] dependency bullet and a HYPOTHESIS risk note. `860` respelled `RC-860` on seven lines, and the "written without the RC- prefix" note was replaced by OR4-08. | **Fresh reading:** the same defect as C-67 (an unnamed record checker, no edge); CV-13. OR4-08. |
| BD-0350 | frr-bww.3 | Line 39: the stale note "BD-0111.4's text says it calls `check` for each step … a wording fix is proposed" now records that BD-0111.4 names `check` (admission) and `check_step` (per step on truth). | Editorial: the proposal is already applied. |
| WP-34 | frr-28l | Scope: BD-0176's kill block gives every M1-timed and standing kill one disposition (OR4-11). The kill section separates kills BD-0176 judges (KILL-NET-1, KILL-RT-1, KILL-RT-2, KILL-HARN-1) from kills it cites (KILL-KERN-D0, KILL-YC-1/2, KILL-GYM-CENSUS, KILL-ECON-2, KILL-SRC-1/2). | Editorial: consistency with BD-0176 (OR2-04, OR4-11). |
| BD-0157 | frr-uv3.5 | Consumer line: BD-0363 → BD-0157 now exists (added in round 4 under OR4-15 A-03). The text had said there was no path. | Editorial: stale. |
| BD-0277.1 | frr-om2.8.1 | Line 15: BD-0302's `ChargeAuthorityReceipt` copy is now a marked quote. Its fields, types and order match (checked, OR4-12). BD-0302 neither imports nor redeclares the type. The old text said "without a quote marker" and "Rule Book imports the type from here". | Editorial: stale, and in conflict with BD-0302's text. |

**Bare codes (OR4-08).** Respelled only in beads touched for another reason: BD-0342 (`RC-335`) and BD-0270 (`RC-860`). Bare codes are left, under "no sweep for its own sake", in untouched beads:
- BD-0140 (260);
- BD-0140.2 (260);
- BD-0140.3 (165);
- BD-0339 (166);
- BD-0156 (860);
- WP-26 (165, 260, 162, 163, 166, 335).

## 3. Digest rows

- **C-66:** BD-0081, BD-0081.2 and BD-0081.3 name BD-0168.10, BD-0168.4, BD-0168.11 and BD-0168.5. Done.
- **C-67:** BD-0099 retargeted to BD-0059's `xtask gate-record`, with an edge. Done.
- **C-68 (M1-d part):** BD-0160 now has OR4-06 wording, BD-0189.4's appended table and test 9. Done.
- **C-69:** BD-0176 kill block. Done.
- **C-70:** BD-0277.2 quote status. Done.

## 4. Operator rulings

- **OR4-03.** BD-0319's block is marked quotes of BD-0019.4 and BD-0069. BD-0342 imports `Signature` and its siblings from BD-0012.5. `InterchangeId` is credited to BD-0012.1 in BD-0143 and BD-0097.3.
- **OR4-04.** BD-0142: `DelayVolumeFitRef` is declared by BD-0012.1 and produced by BD-0191.5. The `LawVersionId` declarer is BD-0012.1 in BD-0095.1, BD-0095, BD-0092.1 and BD-0092.3.
- **OR4-06 and OR4-11.** BD-0176 (see §2).
- **A-02.** No M1-d bead is listed.
- **OR4-08.** See §2.
- **OR4-09.** No edge was added for a BD-0012, BD-0013, BD-0015 or BD-0019 declarer. This covers BD-0012.1 (BD-0095.1, BD-0097.3, BD-0143, BD-0300), BD-0012.5 (BD-0342), BD-0019.4 (BD-0319), and BD-0013.1 and BD-0015 (BD-0095.2). Each case is recorded as reach.
- **OR4-10.** BD-0176's unordered reads are marked "read if present, not waited for (ID-54)" and take no edge. No WP epic took an edge.

## 5. Hand-off audit

I audited all **56** round-3 edges whose from-bead is in this scope. BD-0176 holds 22 of them. The rest are on BD-0081.1, BD-0092.3–BD-0092.5, BD-0094, BD-0095.1, BD-0096.3, BD-0097, BD-0099 (3), BD-0100, BD-0140 (2), BD-0140.3, BD-0146 (2), BD-0153.4, BD-0156, BD-0158, BD-0159, BD-0160 (3), BD-0270, BD-0319 (2), BD-0339, BD-0342, BD-0348, BD-0352 (2) and BD-0357.1 (2).

Every edge passes four checks:
- its `why` matches the bead text;
- its target is the named producer;
- milestone order holds, and rule 34 holds;
- none sits on an epic.

**No removal proposals.**

## 6. Reading

**Full read: the 30 beads round 3 left unchanged.** Changed this round:
- BD-0081.2 and BD-0081.3 (C-66);
- BD-0095.2, BD-0143, BD-0300 and BD-0350;
- WP-34.

The other 23 are unchanged: BD-0080, BD-0092, BD-0092.2, BD-0096, BD-0096.1, BD-0096.2, BD-0097.1, BD-0097.2, BD-0100.3, BD-0140.1, BD-0140.2, BD-0141, BD-0145, BD-0153.2, BD-0153.3, BD-0277, BD-0303, BD-0351, WP-18, WP-19, WP-20, WP-26 and WP-29. Their worked numbers were re-checked:
- the demurrage day counts;
- the DST cases for 2026 (spring change 8 March, fall change 1 November);
- the FSC steps, escalator, minimums and exposure floor;
- the GB-ECON-3 ranking.

**The other 47** were read in two ways. Some were read in full while being edited (BD-0176, BD-0099, BD-0160, BD-0270, BD-0277.1 and the OR4-03/OR4-04 beads). The rest were checked by sweeps over the whole scope, with targeted reads of every hit. The sweeps covered:
- stale proposal and declarer wording;
- CV-14 quote status, comparing BD-0357 against BD-0092.1's `DutyHistory`, BD-0096.3 against BD-0095.2's occupancy types, and BD-0302 against BD-0277.1's `ChargeAuthorityReceipt`;
- BD-0168 child references;
- record-tool naming;
- kill-judgment attributions;
- bare codes.

**Not read in full this round (31):** BD-0081.1, BD-0092.4, BD-0092.5, BD-0093, BD-0094, BD-0095.3, BD-0096.3, BD-0097, BD-0098, BD-0100, BD-0100.1, BD-0100.2, BD-0101, BD-0140, BD-0140.3, BD-0144, BD-0146, BD-0153, BD-0153.1, BD-0153.4, BD-0154, BD-0155, BD-0156, BD-0158, BD-0159, BD-0339, BD-0348, BD-0352, BD-0353, BD-0357 and BD-0357.1.

## 7. Edges added (12)

All carry `{"plan":"polish round 4","purpose":…,"why":…}`. All are acyclic, follow milestone order and pass rule 34.

| From | To | Purpose | Why |
|---|---|---|---|
| BD-0176 (frr-28l.1) | BD-0153.1 (frr-uv3.1.1) | qualification | judges KILL-EPI-2 from `IdentifiabilityReport`s |
| BD-0176 | BD-0157 (frr-uv3.5) | qualification | judges KILL-EPI-2 from the counterexample-suite receipt |
| BD-0176 | BD-0149 (frr-2hg.1) | qualification | judges KILL-EPI-4 from DecisionCard terms |
| BD-0176 | BD-0035 (frr-880.4) | qualification | judges KILL-EPI-6 from the GATE-SRC-EP724-XWALK record |
| BD-0176 | BD-0038 (frr-ur0.3) | qualification | judges KILL-NET-1 and KILL-NET-2 from the `LineageReport` replay receipt |
| BD-0176 | BD-0065.2 (frr-x0j.1.2) | qualification | judges KILL-GEN-1 and KILL-GEN-2 from the realism and episode-profile receipts |
| BD-0176 | BD-0061 (frr-vw6.2) | qualification | judges KILL-KERN-FSDEP and KILL-MAT-2 from the CI-rule receipts |
| BD-0176 | BD-0062 (frr-vw6.3) | qualification | judges KILL-KERN-FSDEP and KILL-MAT-5 from the GATE-FSIM-RECONV record |
| BD-0176 | BD-0089 (frr-rv4.3) | qualification | judges KILL-REG-1 from `AuditReceipt` stale-rate denominators |
| BD-0099 (frr-1f0.5) | BD-0059 (frr-0ln.3) | contract | C-67: adds three rule rows to `xtask gate-record` and runs it |
| BD-0319 (frr-wiw.7) | BD-0069 (frr-lye.6) | contract | OR4-03: `resolve_check` constructs BD-0069's `ResolvedCheck` |
| BD-0270 (frr-uv3.9) | BD-0059 (frr-0ln.3) | contract | unit tests 1–6 and 8 run its three GATE-EPI-5 rule rows in `xtask gate-record` (was not reached) |

## 8. Children created

None.

## 9. Proposals for the operator

1. **M1-c, BD-0168.3 line 77.** It says BD-0176's KILL-EPI-3 judgment uses CV-10's implicit key. That is stale after OR4-06: BD-0176 declares `[keys.m1-exit-kill-judgment]` in `KILL-EPI-3.toml`.
2. **W0-M0-a, BD-0059 line 12.** Its list of beads that add `(gate, key)` rules to `xtask gate-record` should add BD-0099 (C-67), BD-0270 (this round) and BDX-0007 (OR4-07). All three hold direct edges to BD-0059.
3. **W0-M0-b, BD-0012.1.**
   - (i) The line-35 comment "DelayVolumeFitRef … BD-0142 at M1, BD-0191's fitting child at M2" should read "BD-0191.5 at M2", because BD-0142 holds no value of the type.
   - (ii) Line 26 lists `ChargeComponentRef` [§22.9] among the `frr-core::key` homes. The plan makes it an `frr-ledger` contract type: the §22.3 table at line 11648, the §23.4.1 block at lines 12648–12650, and its absence from §35.1's `frr-core` row at line 19460. BD-0147.1 (M1-b) declares it in `frr-ledger`, so it has two declarers under CV-14. Proposed: drop it from BD-0012.1's list.
4. **M3-b, BD-0232 line 30.** The phrase "`m3-kill-judgment` is not the implicit CV-10 exit key" is stale after OR4-06, because there is no implicit key.
5. **M1-a, BD-0089 lines 52, 58 and 111.** These say KILL-REG-1 is "evaluated by BD-0233". BD-0208.2 and BD-0176 say every milestone exit judges it under CV-10, with BD-0233.1 adding its M3 audit evaluation. Align the wording.
6. **OR4-04 wording.** "BD-0142's v0 scenarios" has no object, because BD-0142 builds no `ContinentalScenarioV0`. M2-c already carries the empty-`delay_volume` rule in BD-0191.1, BD-0191.2 and BD-0191.5, so no bead change is needed.
7. **M2-c, A-04.** The edge BD-0366 → BD-0353 has not been added: neither BD-0366 nor its children reach BD-0353. Once it is, BD-0353 line 40 ("BD-0366 has no edge to this bead yet") needs a refresh by the next M1-d pass.
8. **Errata citations (low priority, not done).**
   - BD-0092 line 97, BD-0092.4 line 132 and WP-20 line 20 could cite E-36 in `planning/PLAN_ERRATA_R7C.md`.
   - BD-0100 line 109 and BD-0100.1 line 147 could cite E-12.

## 10. Rule slips

One. While locating `check_tracker.py`'s milestone-order logic, a Bash call contained an empty heredoc: `python3 -I - <<'EOF'` with no body, feeding nothing to stdin. It wrote no file and changed nothing, but heredocs are forbidden.

There were no other slips:
- no redirect, `tee`, `cp`, `mv` or `sed -i`;
- files were written only with Write and Edit: this log, plus `spec4.json`, `spec5.json` and `notes.md` in the scratch folder;
- no deletes, closes, status changes, syncs or dep removals.

## 11. Round size

**Medium.** 23 beads updated, 12 edges added, no children.

## 12. Steady-state signal

- **(a) Material: 15 beads.**
  - From assigned rows and rulings: BD-0176, BD-0081, BD-0081.2, BD-0081.3, BD-0099, BD-0160, BD-0319, BD-0342, BD-0143, BD-0097.3, BD-0142 and BD-0095.1.
  - From fresh reading alone: BD-0095.2, BD-0300 and BD-0270.
  - Fresh-reading fixes beyond the assigned row in five more beads:
    - BD-0176: five kills cited, not re-judged;
    - BD-0081.2: the KILL-RT-1 judge;
    - BD-0160: the register cell;
    - BD-0143: `SettlementId` and `ClearingRef`;
    - BD-0097.3: the `NoItinerary` quote marker.
  - **Of (a), 8 came from fresh reading.**
- **(b) Editorial only: 8 beads:** BD-0277.2, BD-0095, BD-0092.1, BD-0092.3, BD-0350, WP-34, BD-0157 and BD-0277.1.
- **(c) Read in full and unchanged: 23 beads** (listed in §6). A further 31 beads were not read in full and were checked only by sweeps (§6).
- **Fifth round: yes, but targeted.** The fresh material defects fall into two classes:
  - CV-14 declarer drift after round 4 moved shared keys into BD-0012.1 (BD-0095.2, BD-0143, BD-0300);
  - gate beads that name an unbuilt or unnamed record checker (BD-0270, after C-67's BD-0099).

  The 31 beads not read in full probably hold a handful more of the same classes, for example the test-harness wording in BD-0146 and BD-0348. A fifth round would likely find about 3–6 material defects here. Its useful scope is a full read of those 31 plus a cross-scope check of BD-0012.1's key list against its consumers. A full re-read of all 77 beads is not needed.
