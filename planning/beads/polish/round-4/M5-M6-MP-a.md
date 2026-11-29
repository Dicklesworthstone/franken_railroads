# Polish round 4 — scope M5-M6-MP-a

**Actor:** `polish-r4-M5-M6-MP-a`.

**Scope:** 66 beads, WP-67 (`frr-oma`), plus one new child, BD-0402.3. All of them were read in full, and the checks below were run over the whole scope as well.

**Tracker:** `.beads/beads.db`.
- Reads were done with sqlite in `mode=ro`.
- Every mutation ran with `--lock-timeout 30000 --no-auto-flush --actor polish-r4-M5-M6-MP-a`.
- Each issue was re-read in br (`br show --json`) just before its update.
- `br dep cycles` and `python3 -I planning/beads/check_tracker.py . --from-db` were run after each of the five batches. The result was the same every time: "No dependency cycles detected", and "checked 1076 issues: 0 errors, 0 warnings" (1075 before the child was created).

**Mechanics.** Description edits went through a read-only helper. It applies old/new pairs to the bead's current text and asserts that each old string occurs exactly once. The result was piped through stdin (`--description-file -`). Spec files and helpers are in the scratch folder `r4-M5-M6-MP-a/`.

## 1. Assigned work

### OR3-06: new gate child BD-0402.3 (frr-oma.21.3)
`br list` was run first. BD-0402 had only `.1` and `.2`.

The child was created with:
- `-t gate -p 2 --parent frr-oma.21 --external-ref frr:BD-0402.3`;
- labels `kind:gate,seed:polish,childof:BD-0402,wp:WP-67,ms:M6,ruling:OR3-06`.

Its description follows the full 13-heading ELAB template. It files the one GATE-GEN-SEAL family-release record (OR2-31): `docs/delivery/gates/GATE-GEN-SEAL/<YYYY-MM-DD>-mine-rail-v1.md`.
- **Front matter:** kind `Integrity`, check `mine-rail-v1`, `filer = "BD-0402.3"`.
- **inputs:** the world-card digest and the hazard-card commitment.
- **Citations:** BD-0402.2's `gen_mine_rail_v1_seal.json`, and BD-0330's harness report, run with BD-0329's and BD-0083's fixtures unchanged.
- **denominator:** the seeds and the exercised access paths.
- **Fail path:** a fail writes its event, and then BD-0330's launcher refuses the family's sealed runs with RC-860.

**Key file (OR3-02).** The child has its own `[keys.mine-rail-v1]` table (`filer`, `kind`, `criterion`, `since = "M6"`). It is appended to `registries/gate_keys/GATE-GEN-SEAL.toml`. The `generated`, `roadbed-derived` and `shortline-mx-v1` tables are never edited.

**Unit tests.** Eight planted-record checks:
1. Lists the card and cites its receipt (moved from BD-0402.2's test 11).
2. An undetected escape is rejected.
3. Missing denominators are rejected.
4. A protocol-digest mismatch is rejected.
5. A record filed after the first sealed run is rejected.
6. A fail without its event is rejected.
7. A second record for the same release is rejected.
8. The honest record is accepted.

**E2E (CV-15, artifact-only).** `e2e/gate_gen_seal_mine_rail_v1_record.sh` (name DESIGN) has 9 steps:
1. `card_seal_receipt`
2. `seal_report`
3. `family_record`
4. `record_precedes_sealed_runs`
5. `admission_report`: `refused && refusal_code == 860` with the record withdrawn.
6. `key_file`
7. `ledger_check`: `undeclared_keys == 0 && wrong_filers == 0 && template_violations == 0`.
8. `ledger_check_planted`: `undeclared_keys == 1`, then `wrong_filers == 1` via `ledger/wrong-filer`.
9. `gate_eval`: `frr-harness exit-eval M6`.

Planted runs `escape_undetected` and `card_receipt_missing` must exit 2, and a truncated log exits 3. The summary carries `bead: BD-0402.3`, and the CV-7 receipt is `docs/delivery/receipts/BD-0402.3/<date>-gate_gen_seal_mine_rail_v1_record.json`.

### C-108: BD-0402.2 (frr-oma.21.2) rewritten
Kept:
- the card's CV-7 seal receipt, which now explicitly carries the card digest, the hazard-card commitment and the protocol digests;
- the verb-running `e2e/gen_mine_rail_v1.sh`.

Removed: the family-record filing, the key table, and their acceptance, close-evidence and proof lines.

Test 11 was retargeted to `seal_receipt_lists_card_and_hazard_digests`.

The e2e was restructured to 9 steps:
1. build
2. identity sweep
3. mutants
4. seal receipt
5. ledger check over its own receipts
6. `frr run until` without the receipt: exit 3, RC-860
7. `frr world show`: exit 7, RC-840
8. `frr run until` with a fixture family record: exit 0
9. replay

The sealed-run steps use scratch fixture ledgers under a fixture key. They are not the family's first sealed run, and they name no BD-0402.3 key, so there is no back-edge and no cycle. 860 was respelled RC-860 (OR4-08). The risks paragraph now records that the split is settled. Title and AC are unchanged, since neither mentions the family record.

### Parent and WP follow-through
- **BD-0402 (frr-oma.21).** The parent now lists three children. Its stale counts were fixed:
  - "19 unit tests" became 10 + 11 + 8;
  - "8 of 8" and "8 specified steps" became 9;
  - BD-0402.2's "10 tests" became 11.
  - The proof-obligations paragraph and close evidence move the record to BD-0402.3.
  - BD-0263's consumer line names the new edge, and 860 became RC-860.
  - Title and AC fields were not touched.
- **BD-0402.1 (frr-oma.21.1).** It is now consumed by BD-0402.3 too. The stale "steps 1 and 8" became "steps 1 and 9 (the sweep build and the replay)".
- **WP-67 (frr-oma):**
  - The bead map's M6 line names BD-0402.3.
  - The script-table row for `gen_mine_rail_v1.sh` now says "card seal receipt".
  - The CV-15 gate-script list goes from 11 to 12 scripts.
  - A GATE-GEN-SEAL bullet was added under "Gates closed".
  - The refusal-code list was respelled as RC-nnn (OR4-08).

### OR4-15 A-08
Added the edge BD-0263 → BD-0402.3 [qualification].

### C-110: BD-0354.3 (frr-oma.1.3)
BD-0147.1's test 16, `settled_payment_two_sided`, is now cited as the known answer in three places:
- the ledger-mapping bullet, which keeps its HYPOTHESIS label;
- test 4;
- the BD-0147.1 dependency line.

261 and 264 were respelled RC-261 and RC-264.

### A-02
- **BD-0386 (frr-oma.5): confirmed.** Test 4 asserts RC-273. I added the edge to BDX-0010 and a dependency line, and respelled 273 as RC-273 in its three places.
- **BD-0387 (frr-oma.6): declined.** It only cites BD-0386's receipt and neither emits nor asserts RC-273. The text now says so.

## 2. Label drops (`_label_drops.md`, this scope)

| Bead | Lost label | Disposition |
|---|---|---|
| BD-0388 | "(path HYPOTHESIS)" on the gate-record path | **Ruled.** CV-1 fixes the record path. The other three HYPOTHESIS labels stand. |
| BD-0391 | "(path HYPOTHESIS)" | **Ruled** (CV-1). |
| BD-0393 | "(path HYPOTHESIS)" | **Ruled** (CV-1). |
| BD-0393 | "Panel availability (HYPOTHESIS: an unavailable panel leaves the half unjudged …)" | **Lost. Restored** in Risks and on the "Panel unavailable" record state, citing BD-0375.1's reading. The same unlabelled claim in BD-0393.1 also got the label (fresh reading). |
| BD-0396 | "(path HYPOTHESIS)" | **Ruled** (CV-1). |
| BD-0401 | "(path HYPOTHESIS)" | **Ruled** (CV-1). |
| BD-0403 | "(paths HYPOTHESIS)" | **Ruled** (CV-1). |

## 3. Hand-off audit of round-3 edges
I checked all 85 blocking edges that round 3 added from scope beads, with a read-only script and by reading the beads.

- **Names.** Every producer symbol, file and receipt named in a why-text occurs in the producer's text. The script flagged six, and all six were the consumer's own type names.
- **Milestones.** All 85 respect milestone order.
- **Rules 13 and 23.** No scope bead is a dated filer, so they are not engaged.
- **Rule 34.** Not engaged.

Three why-texts went stale this round. They are listed in P-5.

## 4. Changes from ruling follow-through and the full read

**Wrong-filer predicate.** Eleven gate beads had the placeholder "the check reports one filer violation … HYPOTHESIS until it does". It was replaced with `wrong_filers == 1` and `undeclared_keys == 0`, plus the `ledger/wrong-filer` violation (BD-0005.1's names, HYPOTHESIS there). The beads are:
- BD-0356 (frr-oma.3)
- BD-0387 (.6)
- BD-0389 (.8)
- BD-0395 (.14)
- BD-0398 (.17)
- BD-0388.3 (.7.3)
- BD-0391.2 (.10.2)
- BD-0393.2 (.12.2)
- BD-0396.2 (.15.2)
- BD-0401.3 (.20.3)
- BD-0403.3 (.22.3)

**Material fixes, bead by bead:**
- **BD-0395.** It cited a "mutant refusal receipt" that BD-0394.2 never files. Scope item, test 3 and e2e step 1 now name step 3 of `inverse_design.json` and test 10 of `inverse_search_tests.json`.
- **BD-0398.** "BD-0383.3's green-control receipt" became the real files, `study_designer.json` and `study_select_tests.json`, in two places. Test 6 gained its missing failure meaning.
- **BD-0354.1 (frr-oma.1.1), OR4-04.** `FirmId` and `FxReceiptRef` are now imported from BD-0012.1's `frr-core::key`, with no edge (OR4-09). 157 became RC-157.
- **BD-0385.1 (frr-oma.4.1), OR4-03 and C-10:**
  - `InterchangeId` is imported from BD-0012.1.
  - `ScenarioId` and `ScenarioSetDigest` point to BD-0012.1, which now declares them.
  - `PremiseRef` is flagged as having no declarer (P-6).
  - 273 and 166 became RC-273 and RC-166.
- **BD-0388.1 (frr-oma.7.1):**
  - The acceptance said "a 14-step summary", but the e2e has 15 steps (1–10, 11a, 11b, 12–14). Fixed.
  - Added the BD-0126.1 `BeliefObjectKind` dependency and edge (OR4-03).
- **BD-0388.2 (frr-oma.7.2).** Added the BD-0126.1 `BeliefObjectKind` dependency and edge.
- **BD-0390.1 (frr-oma.9.1), OR4-03.** `EvalCap` is credited to BD-0126.1, with an edge. The BD-0127 edge stays for `Env::fork_truth`.
- **BD-0392.1 (frr-oma.11.1):**
  - `OutcomeRef`, `PairedInterventionRunner` and `Label` had no declarer anywhere. They are now declared here (HYPOTHESIS names, OR4-04).
  - `InformationCut` is credited to BD-0019.3, a foundation declarer.
  - 159 became RC-159.
- **BD-0393 (frr-oma.12) and BD-0393.1 (.12.1).** HYPOTHESIS labels were restored or added; see section 2.
- **BD-0394.1 (frr-oma.13.1).** The type block names `InfoAction`, `RegimeVersion`, `PortfolioEval` and `ReliabilityProductId`, but no producer was named. Added an imports list and 4 edges. `CandidateId`, `PremiseRef` and `ValueBasisRef` have no declarer (P-6, P-7).
- **BD-0394.2 (frr-oma.13.2).** `oracle: &CapitalOracle` matched no producer. It is now `&dyn PortfolioValueOracle`, BD-0199.1's trait, with an edge.
- **BD-0397.1 (frr-oma.16.1).** "The designer's model inventory (BD-0383)" is published by no BD-0383 child. The bead now defines the inventory, extracts it at the audited commit (HYPOTHESIS), reads BD-0383.1's `FrozenStudyIdentities`, and has an edge to it (P-8).
- **BD-0399.1 (frr-oma.18.1):**
  - `FamilyManifest`'s declarer is settled as BD-0065.1, because C-16 was applied and BDX-0024 now quotes it. Added the edge.
  - `DeliveredIndex` had no declarer. It is now declared here (HYPOTHESIS name).
- **BD-0400.1 (frr-oma.19.1).** `discovery_exposure(candidate: &CandidateId, …)` used `frr-capital`'s capital-candidate key for an Arena candidate. It is now `&ArtifactDigest`, BD-0135.3's `CampaignRequest.candidate`.
- **BD-0401.1 (frr-oma.20.1).** It named BD-0399.1's validator, BD-0399.2's harness, BD-0400.1's roster check, and the PO-GEN-7 and PO-ARENA-13 receipts, with no direct edge (CV-13). Added 5 edges and a dependency block.

**Editorial only:**
- **BD-0385.2 (frr-oma.4.2):** added failure meanings to tests 2 and 4, and respelled 166 as RC-166.
- **BD-0404 (frr-oma.23)** and **BD-0404.2 (frr-oma.23.2):** `ScenarioId` and `ScenarioSetDigest` now point to BD-0012.1 (C-10), and 273 became RC-273.

**Checked, no change needed:**
- **C-116 / W0-M0-b P-6.** No `artifact_step` in scope lists BD-0049's Cab field set. The 11 field-list lines give BD-0048's shape.
- **OR4-09 and OR4-10.** No foundation-type or epic edges were added. BD-0402.3's BD-0005 edge follows BD-0308.3, and BD-0005 is not a foundation declarer.
- **D-02 and D-08.** Owned by W0-M0-b. BD-0388.1 keeps its labels.

## 5. Edges added (26, plus the parent-child link from `br create`)
All carry `{"plan":"polish round 4","purpose":…,"why":…}`.

Tracker IDs:

| Bead | Tracker ID |
|---|---|
| BD-0149 | frr-2hg.1 |
| BD-0087.2 | frr-rv4.1.2 |
| BD-0199.1 | frr-rka.1.1 |
| BD-0383.1 | frr-idd.14.1 |
| BD-0065.1 | frr-x0j.1.1 |
| BD-0126.1 | frr-93e.1.1 |
| BD-0329 | frr-x0j.11 |
| BD-0083 | frr-x0j.5 |
| BD-0005 | frr-6sf.5 |

| From | To | Purpose | Reason |
|---|---|---|---|
| BD-0402.3 | BD-0402.2 | qualification | cites the card's seal receipt |
| BD-0402.3 | BD-0402.1 | qualification | world-card digest |
| BD-0402.3 | BD-0330 | build | harness, launcher, key file |
| BD-0402.3 | BD-0329 | qualification | access fixtures |
| BD-0402.3 | BD-0083 | qualification | disclosure and topology fixtures |
| BD-0402.3 | BD-0005 | contract | front matter |
| BD-0402.3 | BD-0005.1 | contract | key schema, ledger check |
| BD-0402.3 | BD-0320 | contract | evaluator, `GateReceipt` |
| BD-0402.3 | BDX-0010 | contract | asserts RC-860 |
| BD-0263 | BD-0402.3 | qualification | A-08 |
| BD-0386 | BDX-0010 | contract | asserts RC-273 (A-02) |
| BD-0388.1 | BD-0126.1 | contract | `BeliefObjectKind` |
| BD-0388.2 | BD-0126.1 | contract | `BeliefObjectKind` |
| BD-0390.1 | BD-0126.1 | contract | `EvalCap` |
| BD-0394.1 | BD-0149 | contract | `InfoAction` |
| BD-0394.1 | BD-0087.2 | contract | `RegimeVersion` |
| BD-0394.1 | BD-0199.1 | contract | `PortfolioEval` |
| BD-0394.1 | BD-0404.1 | contract | `ReliabilityProductId` |
| BD-0394.2 | BD-0199.1 | contract | `PortfolioValueOracle` |
| BD-0397.1 | BD-0383.1 | contract | `FrozenStudyIdentities` |
| BD-0399.1 | BD-0065.1 | contract | `FamilyManifest` |
| BD-0401.1 | BD-0399.1 | contract | `validate` |
| BD-0401.1 | BD-0399.2 | contract | harness and commitment |
| BD-0401.1 | BD-0400.1 | contract | roster check |
| BD-0401.1 | BD-0399.3 | qualification | PO-GEN-7 receipts |
| BD-0401.1 | BD-0400.2 | qualification | PO-ARENA-13 receipts |

Every edge points to an equal or earlier milestone. All are acyclic, and none engages rules 13, 23 or 34.

## 6. Proposals for the operator and other scopes
- **P-1 (W0-M0-b, BDX-0010 contexts):**
  - add BD-0402.3 to row 860, and keep BD-0402.2, which still asserts RC-860 in test 7 and e2e step 6;
  - add BD-0386 to row 273.
- **P-2 (C-60, BD-0330's owner).** BD-0330's filer list says "later BD-0308.3 and BD-0402.2". It should name BD-0402.3.
- **P-3 (MP-b, BD-0263).** BD-0263's text should cite BD-0402.3's family-release record and its use `docs/delivery/uses/M6-exit/GATE-GEN-SEAL.md` (key `mine-rail-v1`). The edge exists now.
- **P-4 (plan erratum E-04).** The §40.3 GATE-GEN-SEAL register row (line 20677) should list BD-0308.3 and BD-0402.3 as filers.
- **P-5 (operator, why-text refresh; no removals).** These edges' why-texts are stale:
  - BD-0402.2 → BD-0330 says it "appends [keys.mine-rail-v1]". That is now BD-0402.3's job.
  - BD-0402.2 → BD-0005.1 cites "the family-release key table" and "step 6". It should be the ledger check over its receipts, now step 5.
  - BD-0390.1 → BD-0127 credits `EvalCap` to BD-0127. OR4-03 settles it as BD-0126.1, and BD-0127 keeps `Env::fork_truth`.
- **P-6 (W0-M0-b, OR4-04 homes):**
  - `PremiseRef` (`frr-econ` and `frr-capital`) and `ValueBasisRef` (BD-0368.1 already calls it `frr-core::key`) have no declarer. Both should go to BD-0012.1.
  - Please rule whether OR4-04's "declared by BD-0012.1" also covers three types now declared at M5:
    - `ReliabilityProductId` and `ReliabilityProductRef`, declared by BD-0404.1 in `frr-core::key`;
    - `CapacityWitnessRef`, declared by BD-0404.2 in `frr-plan::check` and used by `frr-econ` (BD-0385.1, BD-0386).
- **P-7 (M2 scope, BD-0199).** `CandidateId` has no declarer. BD-0199.1 is its lowest user in `frr-capital` and should declare it (OR4-04).
- **P-8 (M4 scope, BD-0383.1).** Publish the designer's model inventory (equation canonical-form digests and the fitted-parameter list) as a CV-7 receipt. BD-0397.1 could then cite it instead of extracting it.
- **P-9 (carried from round 3, P1).** `MeasurementAction` is still declared in BD-0372.2, BD-0379 and BD-0379.1 (M4 scope).
- **P-10 (operator, CV-13 consistency).** BD-0402.3 and BD-0308.3 have a BD-0005 [contract] edge for the front-matter fields. The other 11 gate beads in this scope write BD-0005 front-matter records but carry only BD-0005.1 and BD-0320 edges. Should each get a BD-0005 edge? None were added this round.

## 7. Rule notes
- Several `br update` and `br dep add` calls discarded their stdout with `>/dev/null`. No file was created or changed, but the character is a shell redirect. Later batches used `| tail -0` instead.
- A read filter I wrote hid blank and boilerplate lines. This caused two dry-run mismatches (BD-0401.1 and BD-0402). The helper's exactly-once assertion stopped both before any write. I fixed the specs and applied them.
- No deletes, closes, dep removals, status changes or syncs. No helper agents and no web access.

## 8. Round size
**Medium.** One child, 34 updated beads and 26 edges. Most of the material changes are hand-off defects found by fresh reading in the BD-0394, BD-0397, BD-0399, BD-0400 and BD-0401 families.

## Steady-state signal
- **(a) material: 31 beads.** That is 30 existing beads plus the new BD-0402.3.
- **(b) editorial only: 4 beads.** BD-0402.1, BD-0385.2, BD-0404 and BD-0404.2.
- **(c) read in full and unchanged: 32 beads.**
- **Of (a), 12 came from fresh reading:** BD-0395, BD-0398, BD-0388.1, BD-0388.2, BD-0392.1, BD-0393.1, BD-0394.1, BD-0394.2, BD-0397.1, BD-0399.1, BD-0400.1 and BD-0401.1. The other 19 came from assigned rows and ruling follow-through (OR3-06/C-108, A-02, A-08, C-110, OR4-03/04, the wrong-filer counter, and the label drops).
- **Judgment.** A fifth round would probably still find more than a handful of material defects. The defects are no longer structural. They are type-home and producer-name gaps that only a hand-off read exposes: undeclared `*Ref` and `*Id` types, receipts cited under names their producers never file, and children that name sibling producers without edges. This round found 12 such defects in 30 of the scope's beads, all in families earlier rounds had only swept. A narrower fifth round would be worth it: a hand-off-only pass over the BD-0354/0355, BD-0385, BD-0390/0392 and BD-0403 families, plus operator rulings on P-6 and P-10. A full fifth polish is not needed.
