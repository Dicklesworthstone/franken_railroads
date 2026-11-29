# Polish round 3 — scope M5-M6-MP-a

Actor `polish-r3-M5-M6-MP-a`. Scope: the 66 keys of `M5-M6-MP-a` in `_partition.json` (WP-67 and its beads BD-0354…BD-0356, BD-0385…BD-0404 with children). Every mutation used `--lock-timeout 30000 --no-auto-flush --actor polish-r3-M5-M6-MP-a`. Each description was re-read live from br immediately before its update. After each batch, `br dep cycles` reported "No dependency cycles detected" and `check_tracker.py --from-db` reported "0 errors, 0 warnings" (1074 issues, then 1075 once another scope created one). No plan-bead title or acceptance_criteria field was changed. No issue was deleted, closed or re-statused, and no edge was removed.

Conventions and rulings applied: group C rows C-77 and C-78; CV-9 (key files) with OR3-02 (one key file per gate, a `[keys.<check-key>]` table per key with `filer`); CV-11 with OR2-11 (`reruns:`); CV-13 direct edges, checked against OR3-03; CV-14 with OR3-01 (marked quotes); CV-15 (artifact-only gate e2e); operator rulings OR2-07, OR2-11, OR2-29 and OR2-31; the round-2 leftovers (failure meanings, single-verb steps, and `bead:` fields that name a parent).

## Round size

| Measure | Count |
|---|---|
| Issues in scope, read in full | 66 |
| Descriptions revised | 65 |
| Children created | 0 |
| Edges added (`blocks`, metadata `plan`/`purpose`/`why`) | 85 |
| Comments added | 0 |
| Gate beads given a CV-15 artifact-only e2e (each was "Not applicable" before) | 11 |
| Tests added | 3 (BD-0393.2 test 7, BD-0396.2 test 5, BD-0402.2 test 11) |
| Failure meanings added to existing tests | about 290 (268 as sub-bullets, about 21 inline), across 48 beads |
| Labels changed | 2 (BD-0403.1 and BD-0403.2: HYPOTHESIS to DESIGN, as operator ruling OR2-11 directs) |

## Changes by bead

Each revised bead's description was re-read and rewritten through `br update --description-file -`. "fm N" means failure-meaning sentences were added to unit tests N. Edges are listed in the next section.

### BD-0354 family (industrial contract)
- **BD-0354** (frr-oma.1): scope item 3 now says FA routing is a tag through `FirmScope.book`, applied by the trusted composition. The Dependencies section now says BD-0147.3 and BD-0209.1 are direct edges of BD-0354.3 (operator ruling OR2-07). The test summary names test 7. The quoted type block is now marked as reproduced from BD-0354.1, which declares it; it is imported here and never redeclared (OR3-01). I compared it with BD-0354.1 and found no drift; the only difference is a trailing comma.
- **BD-0354.1** (frr-oma.1.1): added a CV-14 type-origins bullet:
  - imported: `Kg`, `DurationMs` and `Rational` (BD-0012.2), `Money` (BD-0012.3), and `Tick`, `TickInterval` and `ScenarioEpoch` (BD-0013.1);
  - `FirmId` and `FxReceiptRef` have no declarer, so their home is marked HYPOTHESIS (proposal P2);
  - the rest are declared here.

  Also added a Dependencies line, and fm 2, 3, 4, 5, 6, 8, 9, 10.
- **BD-0354.2** (frr-oma.1.2): fm 2, 4, 5, 7, 8.
- **BD-0354.3** (frr-oma.1.3): Dependencies rewritten with BD-0147.1, BD-0277.2 (`price_episode`) and the OR2-07 edges to BD-0147.3 and BD-0209.1. fm 2, 5, 6, 8.
- **BD-0354.4** (frr-oma.1.4): fm 2, 3, 4, 5, 7, 8, 9.

### BD-0355 and BD-0356
- **BD-0355** (frr-oma.2): removed a stale "log proposes" clause. The inline `FlipBoundary` is now marked as reproduced from BD-0149 (the wire type) and BD-0341 (the codec), and never redeclared (OR3-01). It matches BD-0149.
- **BD-0355.1** (frr-oma.2.1): fm 1–6 and 8–11.
- **BD-0355.2** (frr-oma.2.2): added the dependency line for BD-0341, whose edge the operator added under OR2-07. Removed the stale "it read the parent before polish round 2". fm 1, 3, 4, 5, 6.
- **BD-0356** (frr-oma.3; gate GATE-SUITE-10 and kill KILL-SUITE-3):
  - Scope item 3: key files, now in the OR3-02 shape (`[keys.industrial-contract]` and `[keys.conservation-and-joint-ranking]`, each with `filer = "BD-0356"`). Scope item 4: the e2e.
  - Dependencies: BD-0355.1, BD-0355.2, BD-0005.1 and BD-0320, plus BD-0402 named as the OR2-29 consumer.
  - Inline failure meanings for tests 2–5.
  - A CV-15 e2e, `e2e/gate_suite_10_record.sh` (7 steps).
  - Additions to the acceptance checklist, proof obligations and close evidence (the key files and the CV-7 receipt).

### BD-0385 family, BD-0386, BD-0387, BD-0404 (reliability products)
- **BD-0385** (frr-oma.4): "added this round" corrected to polish round 1. The text now says BD-0140 is a direct edge of BD-0385.2 (OR2-07). The e2e summary is now 13 steps (2a–2d). The quote block is marked as reproduced from BD-0385.1 and from BD-0339; both were compared and match (OR3-01).
- **BD-0385.1** (frr-oma.4.1):
  - The homes of `ScenarioId` and `ScenarioSetDigest` are marked HYPOTHESIS: plan §14 and §24 name them, but no bead declares them (proposal P2).
  - Added an "Other imports" bullet: `LaneScope`, `PenaltyRule` and `ServiceLevel` (BD-0277.1), the `ExposureBoundReceipt` reference (BDX-0012) and `ClaimConflict` (BD-0095.2).
  - Added Dependencies lines and corrected the polish-round-1 wording.
  - fm 1, 2, 4, 5, 6, 7.
- **BD-0385.2** (frr-oma.4.2): corrected the polish-round-1 wording. The Dependencies section now names BD-0140 as an OR2-07 direct edge and BD-0339 as a direct edge. fm 1, 5, 6, 7, 9, 10, 11, 12.
- **BD-0385.3** (frr-oma.4.3): the e2e's step 2 ran several verbs, so it was split into steps 2a–2d. The denominator changed from 10 to 13 in the summary, the exit codes and the description's acceptance list. Added a direct BD-0385.1 line and a BD-0404.2 dependency. fm 1, 3, 4, 5, 6, 7.
- **BD-0386** (frr-oma.5): added notes on `offer` and `capacity_witness`. fm 3, 4, 7.
- **BD-0387** (frr-oma.6; gate GATE-ECON-11 and kill KILL-ECON-4):
  - **Material fix:** the known answers were credited to BD-0385.1. They are now credited to BD-0385.2's `reliability_price_tests.json`, which is where they are produced.
  - Scope items 3 (key files, in the OR3-02 shape) and 4 (the e2e).
  - Dependencies, and inline failure meanings for tests 2–5.
  - A CV-15 e2e, `e2e/gate_econ_11_record.sh`.
  - Acceptance, proof obligations and close evidence.
- **BD-0404** (frr-oma.23): added a CV-14 note after the code block. BD-0095.2 declares the types, BD-0404.1 adds only the `Reservation` variant, and BD-0404.2 declares `CapacityWitnessRef`. Added a Dependencies line for the direct child edges.
- **BD-0404.1** (frr-oma.23.1): added the import marker and the BD-0095.2 dependency. fm 1, 2, 5, 6, 7.
- **BD-0404.2** (frr-oma.23.2):
  - **Material fix:** BD-0385.1 calls `capacity_witness` and stores the reference it returns, but no bead declared that type. This bead now declares `CapacityWitnessRef { plan, set, products, digest }`, with field names HYPOTHESIS.
  - `ScenarioSetDigest` is marked HYPOTHESIS, and `ClaimConflict` gets the import marker.
  - Dependencies, and fm 2, 3, 5, 6, 7, 8, 9.

### BD-0388 family, BD-0389 (choose how to learn; kernel interventions)
- **BD-0388** (frr-oma.7): **material fix:** removed BD-0372 as a consumer. It is an M4 bead, and an earlier milestone cannot wait on M5. The epic's e2e line now names `gate_gym_8_record.sh`.
- **BD-0388.1** (frr-oma.7.1): the e2e's step 11 ran several verbs, so it was split into 11a and 11b. The denominator changed from 14 to 15. fm 1–4, 6–13, 15. Row C-78 stays open because it waits on D-10, and every label was kept.
- **BD-0388.2** (frr-oma.7.2): fm 2–6.
- **BD-0388.3** (frr-oma.7.3; gate GATE-GYM-8 and kill KILL-GYM-ACTIVE):
  - Key files in the OR3-02 shape.
  - Dependencies on BD-0005.1 and BD-0320.
  - A CV-15 e2e, `e2e/gate_gym_8_record.sh` (7 steps). It also catches an M4 rehearsal that claims `Pass`.
  - Acceptance, proof obligations and close evidence. fm 2–6.
- **BD-0389** (frr-oma.8; gate GATE-KERN-10):
  - Row C-77: the rerun is 10 steps (1a, 1b, 2–9).
  - CV-11 and OR2-11: `bead: BD-0389`, `reruns: BD-0382.3`, with the receipt at `docs/delivery/receipts/BD-0389/<date>-kernel_mechanism_interventions.json`.
  - The key file, in the OR3-02 shape.
  - Dependencies on BD-0382.1, BD-0382.3, BD-0116, BD-0005.1 and BD-0320, and the BD-0256 use.
  - Inline failure meanings for tests 2–4.
  - A CV-15 e2e, `e2e/gate_kern_10_record.sh`, including a rerun-summary step (7 steps).
  - Acceptance, proof obligations and close evidence.

### BD-0390 to BD-0393 (attribution, explanations)
- **BD-0390** (frr-oma.9): the test summary now says each test's failure meaning lives in the child. Both quote blocks are now marked: one is reproduced from BD-0390.1, the other from BDX-0012. Both were compared and match (OR3-01).
- **BD-0390.1** (frr-oma.9.1): "consumes BD-0382.2 through BD-0389" now reads as a direct edge to BD-0382.2. Added BD-0012.1 (`PairedRunRef`, `AltId`) and BD-0127 (`EvalCap`). fm 2, 4, 5, 6, 8, 9.
- **BD-0390.2** (frr-oma.9.2): fm 2, 3, 5, 7, 8, 9, 11.
- **BD-0391** (frr-oma.10): "GATE-KERN-10 is reached through BD-0390" now says BD-0391.2 has a direct edge to it.
- **BD-0391.1** (frr-oma.10.1): BD-0390.1 dependency (`attribute`). fm 1, 2, 3, 5, 6, 7.
- **BD-0391.2** (frr-oma.10.2; gate GATE-ARENA-5 and kill KILL-ARENA-ATTRIB):
  - Key files in the OR3-02 shape.
  - Dependencies on BD-0389, BD-0390.2, BD-0005.1 and BD-0320.
  - A CV-15 e2e, `e2e/gate_arena_5_record.sh`. An extra step runs BD-0320's evaluator over the bead's own uses (`uses/BD-0391/GATE-KERN-10.md` and `GATE-DEC-5.md`) and checks the basis digest.
  - fm 2–6; acceptance, proof obligations and close evidence.
- **BD-0392** (frr-oma.11): "added this round" corrected to polish round 1.
- **BD-0392.1** (frr-oma.11.1): the import origins now name their declarers: `WaitDependency` (BD-0382.1), `InterventionBody::Mechanism` (BD-0382.2) and `RegretAttribution` (BD-0390.1). Corrected the polish-round-1 wording. fm 2, 3, 5, 6, 7, 8, 9, 11, 12.
- **BD-0392.2** (frr-oma.11.2): fm 1, 5, 6, 7, 8, 9, 11, 12.
- **BD-0393** (frr-oma.12): **material fix:** the epic listed planted checks that did not match the children. The check "single-cause mutant passing" was missing from BD-0393.2, and the placebo-review check lives in BD-0393.1. The list is now aligned with the children, and it says each check's input, expectation and failure meaning are in BD-0393.2.
- **BD-0393.1** (frr-oma.12.1): fm 3.
- **BD-0393.2** (frr-oma.12.2; gate GATE-DEC-5 and the explanation half of KILL-DEC-2):
  - **Material fix:** added test 7, `single_cause_mutant_passing_filed_as_pass_rejected`. The honest-records test becomes test 8, and the description's acceptance list now reads "1–7 rejected, 8 accepted". The acceptance_criteria field names no numbers and was not touched; this description correction falls under OR1-22.
  - Key files in the OR3-02 shape. This bead creates `GATE-DEC-5.toml` with `[keys.causal-explanations]`. It appends its own `[keys.explanation-half]` table, with `filer = "BD-0393.2"`, to `KILL-DEC-2.toml`, where BD-0375.2 keeps `[keys.atlas-half]`. The e2e checks that BD-0375.2's table is byte-identical to its M4 commit. This replaces the round-3 HYPOTHESIS text that OR3-02 settled.
  - Dependencies on BD-0392.2, BD-0389, BD-0005.1 and BD-0320.
  - A CV-15 e2e, `e2e/gate_dec_5_record.sh`, which also runs the evaluator over its own use `uses/BD-0393/GATE-KERN-10.md`.
  - fm 2–6; acceptance, proof obligations and close evidence.

### BD-0394 to BD-0398 (inverse design, plan suitability, study design)
- **BD-0394** (frr-oma.13): the quote is marked as reproduced from BD-0394.1, and it matches (OR3-01).
- **BD-0394.1** (frr-oma.13.1): fm 2, 4, 5, 6, 7, 9.
- **BD-0394.2** (frr-oma.13.2): fm 2, 3, 5, 6, 7, 8, 9, 10.
- **BD-0394.3** (frr-oma.13.3): fm 1, 2, 4, 6, 7.
- **BD-0395** (frr-oma.14; gate GATE-CAP-5 and kill KILL-CAP-3):
  - Key files in the OR3-02 shape.
  - Dependencies on BD-0394.2, BD-0394.3, BD-0005.1 and BD-0320.
  - Inline failure meanings for tests 2–5.
  - A CV-15 e2e, `e2e/gate_cap_5_record.sh`.
  - Acceptance, proof obligations and close evidence.
- **BD-0396** (frr-oma.15): "The filing child's e2e is not applicable" was stale. It now names BD-0396.2's CV-15 script and BD-0403.1's rerun.
- **BD-0396.1** (frr-oma.15.1): direct dependencies on BD-0381.1 (the `EquipmentSuitability` witness) and BD-0381.2 (the conditioning transition). The BD-0403.1 consumer line now carries `reruns: BD-0396.1`. fm 2–7.
- **BD-0396.2** (frr-oma.15.2; gate GATE-PLAN-6):
  - **Material fix:** added test 5, `pass_with_po_plan_12_failure_rejected`. The honest-record test becomes test 6, and the acceptance list now reads "1–5 rejected, 6 accepted" (OR1-22).
  - **Material fix:** the text said "a second family's record uses the same key". BD-0403.1's second-family result is a CV-7 receipt, not a GATE-PLAN-6 record, so the text now says this bead is the gate's only filer.
  - Key file in the OR3-02 shape.
  - Dependencies on BD-0381.3 (the PO-PLAN-12 receipts), BD-0005.1 and BD-0320.
  - A CV-15 e2e, `e2e/gate_plan_6_record.sh`.
  - fm 2, 3, 4.
- **BD-0397.1** (frr-oma.16.1): fm 2, 3, 5, 6, 7.
- **BD-0397.2** (frr-oma.16.2): **material fix:** e2e steps 3 and 5 named no verb. They now use `frr study run --manifest <…>`, the HYPOTHESIS verb form from BD-0383.3; step 5 expects exit 3 with refusal 871. fm 1, 3, 4, 5, 7, 8, 10.
- **BD-0398** (frr-oma.17; gate GATE-MAT-5):
  - Key file in the OR3-02 shape.
  - Dependencies on BD-0397.1, BD-0397.2, BD-0383.3 (the green-control receipt), BD-0005.1 and BD-0320.
  - Inline failure meanings for tests 2–5.
  - A CV-15 e2e, `e2e/gate_mat_5_record.sh`.
  - The use writer is corrected from "BD-0403" to BD-0403.3, and the BD-0256 use was added.

### BD-0399 to BD-0401 (TF-E adversary)
- **BD-0399** (frr-oma.18): "BD-0384's types" now reads BD-0384.1, with the OR3-01 marker; the quote matches. The risk "the TF-E proposal verb's name" is now about the flags of `frr world new --mechanism`.
- **BD-0399.1** (frr-oma.18.1): added the quote marker and the BD-0384.1 dependency. No edge was added for `FamilyManifest`, which has two declarers (proposal P1). fm 1, 5, 6, 7, 8, 10, 11, 12.
- **BD-0399.2** (frr-oma.18.2): added the quote marker and dependencies on BD-0384.1 and on BD-0065.1 (`WorldCommitment`). fm 2–11.
- **BD-0399.3** (frr-oma.18.3): **material fix:** e2e steps 2–6 said "submit …" and named no verb, and the text claimed that no bead registers the verb. BD-0052's registry lists `world.new … --mechanism` for BD-0384.2. The steps now use `frr world new --family gen:shortline/v1 --mechanism <…> --seed <discovery seed> --key <k> --robot`, with flags HYPOTHESIS. The exit-3 refusals use the CV-6 wording. The text now names BD-0399.1 as a direct edge. fm 2, 3, 4, 5, 7. Test 8 already states its meaning.
- **BD-0400** (frr-oma.19): the `ExecutionManifest` quote is marked as reproduced from BD-0135.3, and it matches (OR3-01).
- **BD-0400.1** (frr-oma.19.1): BD-0225.4 and BD-0135.3, which the text said were "reached through BD-0226", now have direct edges, and BD-0399.2 was added. fm 1, 3–9.
- **BD-0400.2** (frr-oma.19.2): BD-0399.3 dependency. fm 2–8.
- **BD-0401** (frr-oma.20): "The e2e is not applicable to the audit and filing children" now names BD-0401.3's CV-15 script.
- **BD-0401.1** (frr-oma.20.1): **material fix:** "the TF-E proposal verb" now names a verb. The search runs `frr study run --manifest <campaign c's adversary method manifest under its registered AdversaryBudget>`, and a single proposal is submitted with `frr world new --mechanism`, both HYPOTHESIS. The risk line was updated to match. fm 1, 3, 4, 5, 6, 7, 9.
- **BD-0401.2** (frr-oma.20.2): BD-0399.1 dependency. fm 2, 5, 7, 8, 9, 10.
- **BD-0401.3** (frr-oma.20.3; gate GATE-GEN-ADVERSARY and kill KILL-GEN-3):
  - Scope items 3 (key files, in the OR3-02 shape) and 4 (the e2e).
  - Dependencies on BD-0399.3, BD-0400.2, BD-0005.1 and BD-0320, plus the BD-0256 consumer line.
  - A CV-15 e2e, `e2e/gate_gen_adversary_record.sh`.
  - fm 2–6; acceptance, proof obligations and close evidence.

### BD-0402 and BD-0403 (M6)
- **BD-0402** (frr-oma.21):
  - Added a Dependencies line for **BD-0356**, the operator's edge under OR2-29. The card waits for KILL-SUITE-3's disposition. If the kill fires, joint-versus-isolated is reported as not run (HYPOTHESIS reading).
  - Proof obligations now follow OR2-31: BD-0402.2 files the one family-release GATE-GEN-SEAL record for `gen:mine-rail/v1`, and that record cites the card's CV-7 seal receipt. This replaces "the register's filers stay BD-0084 and BD-0330".
  - The record was added to close evidence.
- **BD-0402.1** (frr-oma.21.1): fm 1, 2, 4–9.
- **BD-0402.2** (frr-oma.21.2): **material fix (OR2-31 with OR3-02):**
  - The bead now files `docs/delivery/gates/GATE-GEN-SEAL/<date>-mine-rail-v1.md` before the first sealed run. Its `inputs` list the world-card and hazard-card digests, and it cites the seal receipt.
  - It appends its own `[keys.mine-rail-v1]` table, with `filer = "BD-0402.2"`, to the shared key file. The key name is DESIGN, following BD-0308.3's `shortline-mx-v1`.
  - This follows BD-0308.3's form, and BD-0330 already lists BD-0402.2 as a later filer.
  - New test 11, `family_record_lists_card_and_cites_receipt`.
  - The e2e gains step 5 (the record and the key table) and step 6 (the ledger check). The old steps 5–8 become 7–10, and the denominator changes from 8 to 10 in the summary, the exit codes and the acceptance.
  - Dependencies on BD-0330 and BD-0005.1. fm 2, 4–10.
  - A risk records the open CV-15 question (proposal P8).
- **BD-0403** (frr-oma.22): the e2e list now names BD-0403.3's CV-15 script and the OR2-11 rerun form.
- **BD-0403.1** (frr-oma.22.1): `reruns: BD-0396.1` added. The rerun reading's label changed from HYPOTHESIS to DESIGN, as operator ruling OR2-11 directs. Added the BD-0396.1 dependency. fm 1–5.
- **BD-0403.2** (frr-oma.22.2): `reruns: BD-0397.2` added, with the same label change under OR2-11. Added dependencies on BD-0397.2 and BD-0397.1. fm 2–5.
- **BD-0403.3** (frr-oma.22.3; kills KILL-PLAN-SUIT and KILL-MAT-6):
  - Key files in the OR3-02 shape.
  - Dependencies on BD-0396.2, BD-0005.1 and BD-0320, plus the BD-0263 consumer line.
  - A CV-15 e2e, `e2e/m6_kill_reviews_record.sh`, whose evaluator steps cover the bead's own uses `uses/BD-0403/GATE-PLAN-6.md` and `GATE-MAT-5.md` and the M6-exit use.
  - fm 2–6; acceptance, proof obligations and close evidence.
- **WP-67** (frr-oma): updates to the e2e table:
  - `kernel_mechanism_interventions.sh` is "rerun by BD-0389 (`reruns: BD-0382.3`)";
  - `t_asset_9.sh` is "rerun by BD-0403.2";
  - `gen_mine_rail_v1.sh` now feeds the GATE-GEN-SEAL family-release record.

  Added a paragraph listing all 11 CV-15 gate-record scripts.

### Read and left unchanged
- **BD-0397** (frr-oma.16): its BDX-0010 line ("BD-0397.2's edge exists") is correct, and nothing else needed changing.

### OR3-02 retrofit (key-file shape)
Nine gate beads already had key-file text when ruling OR3-02 arrived: BD-0356, BD-0387, BD-0388.3, BD-0389, BD-0391.2, BD-0393.2, BD-0395, BD-0396.2 and BD-0398. Their text was moved from a file-level `declared_by` to OR3-02's per-key tables (`[keys.<check-key>]` with `filer = "<bead>"`). In each one:
- the scope line says the first filer creates the file and never edits another filer's table;
- the e2e key-file predicate checks each table's `filer`;
- the ledger-check predicate covers both rejections, an undeclared key and a writer who is not the key's filer;
- the planted-negative step adds a copy whose writer is the wrong bead (the rule name stays HYPOTHESIS until BD-0005.1 names it);
- the must-catch list adds the wrong-filer case;
- the proof-obligation line names the tables.

BD-0401.3, BD-0402.2 and BD-0403.3 were written in this shape from the start.

### OR3-01 quote audit
I compared every quoted type block in scope with its declarer after normalizing the text (helper `cmp.py`):
- BD-0354 against BD-0354.1;
- BD-0355 against BD-0149;
- BD-0385 against BD-0385.1 and BD-0339;
- BD-0385.1 against BD-0339;
- BD-0390 against BD-0390.1 and BDX-0012;
- BD-0392 against BDX-0012;
- BD-0394 against BD-0394.1;
- BD-0399, BD-0399.1 and BD-0399.2 against BD-0384.1;
- BD-0400 against BD-0135.3;
- BD-0404 against BD-0404.1 and BD-0096.3.

None has drifted. The only differences are trailing commas and inline backtick forms. Markers were added where they were missing. No quoted block was deleted.

### OR3-03 check
No bead in scope is a dated filer, and none mentions a cutoff or rule 34. Every edge added runs from an M5 or M6 bead (or from WP-67's children) to an earlier or same-milestone producer. None of them puts a parser into an earlier loop's closure or makes a dated filer wait, and `check_tracker.py`, which checks rule 23, reports 0 errors. So no edge needed to be withheld.

### OR3-04 and OR3-05 check
- **OR3-04:** none of the 85 edges in this round goes to BD-0014 or BDX-0010. Some beads in scope cite `RC-` or conversion-proposed codes (840, 852, 860, 871, 273). For those, the BDX-0010 lines already in the text were left alone, and no edge was added because of a cited code. Any missing reach edges to BD-0014 are left for the operator's round-close batch.
- **OR3-05:** no bead in scope states a rule-34 crate-closure check or says anything about dev-dependencies. BD-0402.1's `cargo xtask check-deps` test is a kernel-to-mining dependency check, not a rule-34 closure count. Nothing needed changing.

## Edges added (85; all `blocks`, metadata `{"plan":"polish round 3","purpose":…,"why":…}`)

Purposes are given in brackets. "Gate pair" means the edges to BD-0005.1 [contract] (the key-file schema and ledger check, CV-9 and CV-13) and to BD-0320 [contract] (the exit evaluator, CV-15 and CV-13).

| Dependent | Dependencies [purpose] |
|---|---|
| BD-0354.1 | BD-0012.2, BD-0012.3, BD-0013.1 [contract]: frr-core types used directly |
| BD-0354.3 | BD-0147.1 (economic event types), BD-0277.2 (`price_episode`) [contract] |
| BD-0356 | BD-0355.1, BD-0355.2 [qualification]: cited receipts; gate pair |
| BD-0385.1 | BD-0404.1, BD-0404.2, BD-0095.2, BD-0096.1, BD-0277.1, BDX-0012 [contract]: declarers of types it imports, and `capacity_witness` |
| BD-0385.2 | BD-0339 [contract]: `cvar` and the PO-ECON-14 fixtures |
| BD-0385.3 | BD-0385.1 [build]; BD-0404.2 [contract] |
| BD-0386 | BD-0385.1, BD-0404.2 [contract] |
| BD-0387 | BD-0385.2, BD-0385.3 [qualification]: the corrected known-answer producer and the sweep; gate pair |
| BD-0404.1 | BD-0095.2 [contract] |
| BD-0404.2 | BD-0095.2, BD-0096.1, BD-0096.3 [contract] |
| BD-0388.3 | gate pair |
| BD-0389 | BD-0382.1, BD-0382.3 [qualification]: the `NotCovered` causes and the rerun (CV-11); BD-0116 [contract]; gate pair |
| BD-0390.1 | BD-0382.2, BD-0012.1, BD-0127 [contract] |
| BD-0391.1 | BD-0390.1 [contract] |
| BD-0391.2 | BD-0389, BD-0390.2 [qualification]; gate pair |
| BD-0392.1 | BD-0382.1, BD-0382.2, BD-0390.1 [contract]: declarers of the imported types (CV-14) |
| BD-0393.2 | BD-0392.2, BD-0389 [qualification]; gate pair |
| BD-0395 | BD-0394.2, BD-0394.3 [qualification]; gate pair |
| BD-0396.1 | BD-0381.1, BD-0381.2 [contract]: the named child producers |
| BD-0396.2 | BD-0381.3 [qualification]: the PO-PLAN-12 receipts; gate pair |
| BD-0398 | BD-0397.1, BD-0397.2, BD-0383.3 [qualification]; gate pair |
| BD-0399.1 | BD-0384.1 [contract] |
| BD-0399.2 | BD-0384.1, BD-0065.1 [contract] |
| BD-0399.3 | BD-0399.1 [build] |
| BD-0400.1 | BD-0225.4, BD-0135.3, BD-0399.2 [contract] |
| BD-0400.2 | BD-0399.3 [qualification] |
| BD-0401.2 | BD-0399.1 [build] |
| BD-0401.3 | BD-0399.3, BD-0400.2 [qualification]; gate pair |
| BD-0402.2 | BD-0330 [build]: the seal protocol and the shared key file; BD-0005.1 [contract] |
| BD-0403.1 | BD-0396.1 [qualification]: the script it reruns (`reruns:`) |
| BD-0403.2 | BD-0397.2, BD-0397.1 [qualification]: the script it reruns, and the audits |
| BD-0403.3 | BD-0396.2 [qualification]; gate pair |

The per-edge `why` text is stored in each edge's metadata. The scratch edge files `edgesA.json` to `edgesF.json` hold the same text.

## Hand-off audit
- **Operator edges.** OR2-07 added BD-0355.2 → BD-0341, BD-0385.2 → BD-0140, and BD-0354.3 → BD-0147.3 and BD-0209.1. OR2-29 added BD-0402 → BD-0356. Each dependent's text now names its edge and the reason.
- **Text against edges.** All 181 blocking edges that start in scope beads name their target in the dependent's text. I also checked every claim of a "direct edge" in scope text against the tracker, and each one has its edge.
- **Round-2 leftovers.**
  - Failure meanings: all done, except two places where the meaning lives elsewhere. BD-0393's epic list points to BD-0393.2, and BD-0399.3's test 8 already states its meaning.
  - Multi-verb steps: BD-0385.3 step 2 and BD-0388.1 step 11 were split. No cab step in scope now names two `frr` verbs.
  - `bead:` fields: every one names the shipping bead, and none names a parent.

## Children created
None.

## Proposals (out of scope; for the owners named)
- **P1 (CV-14 and OR3-01, more than one declarer):**
  - `BeliefObject` is declared in BD-0126.1, BD-0127, BD-0378 and BD-0378.1;
  - `MeasurementAction` in BD-0372.2, BD-0379 and BD-0379.1;
  - `AmountResult` in BD-0171 and BD-0344;
  - `price_episode` in BD-0169 and BD-0277.2;
  - `ExposureBoundReceipt` in BD-0257.2 and BDX-0012;
  - `FamilyManifest` in BD-0065.1 and BDX-0024;
  - `EvalCap` in BD-0126.1 and BD-0127.

  Each type should keep one declarer, and the other copies should be marked as quotes or turned into imports.
- **P2 (types with no declarer):** `ScenarioId` and `ScenarioSetDigest` (a `frr-core::key` home is suggested), `FirmId` and `FxReceiptRef`. They are cited in scope with their homes marked HYPOTHESIS.
- **P3 (WP-66, BD-0382.3):** e2e steps 4–7 each combine a restore and a run in one step. They should be split, as was done for BD-0385.3 and BD-0388.1.
- **P4 (BD-0095.2):** test 12, `claim_source_m1_variants`, should be limited to M1, because BD-0404.1 adds the `Reservation` variant at M5.
- **P5 (D-10):** row C-78 stays open, and BD-0388.1 keeps its labels until D-10 is decided.
- **P6 (OR3-02 outside this scope):**
  - BD-0005.1's schema text still describes a file-level `declared_by` and `[[key]]` rows, and it does not yet name the wrong-filer rule or its counter. The gate e2e steps in scope mark both as HYPOTHESIS.
  - BD-0375 and BD-0375.2 should describe `[keys.atlas-half]` with `filer = "BD-0375.2"`, and should name BD-0393.2, not BD-0393, as the bead that appends `explanation-half`.
  - BD-0308.3 still describes a `[[key]]` row.
  - BD-0330's line 18, "a later generated family version … files a new dated `generated` record", conflicts with its own line 23 and with OR3-02, because only BD-0330 may write under `generated`.
- **P7 (BD-0256):** its M5-exit use list names epics as filers where a child files: BD-0388 for BD-0388.3, BD-0391 for BD-0391.2, BD-0393 for BD-0393.2, BD-0396 for BD-0396.2 and BD-0401 for BD-0401.3. Under OR3-02, the filer is the child key.
- **P8 (operator, CV-15):** BD-0402.2 is a test bead that now files GATE-GEN-SEAL's family-release record, and it ships a verb-running e2e. The operator should decide between two options: accept this, or split the filing into a gate child with its own artifact-only script, as BD-0308 did.
- **P9 (BD-0330's owner):** confirm the key name `mine-rail-v1` (DESIGN) for BD-0402.2's table in `registries/gate_keys/GATE-GEN-SEAL.toml`.
- **P10 (BD-0052):** confirm the `world.new --mechanism` flag and the `frr study run --manifest` form. BD-0397.2, BD-0399.3 and BD-0401.1 now use both, marked HYPOTHESIS.
- **P11 (OR2-31 at M6):** no other M6 family-release filer is named; for `gen:mine-rail/v1`, this round makes the filer BD-0402.2 (see P8).

## Steady-state signal
- **(a) Beads with a material change: 25.**
  - BD-0354.1, BD-0356, BD-0385.1, BD-0385.3, BD-0387;
  - BD-0388, BD-0388.1, BD-0388.3, BD-0389, BD-0391.2;
  - BD-0393, BD-0393.2, BD-0395, BD-0396.2, BD-0397.2;
  - BD-0398, BD-0399.3, BD-0401.1, BD-0401.3, BD-0402;
  - BD-0402.2, BD-0403.1, BD-0403.2, BD-0403.3, BD-0404.2.

  Material means a change to what is built, tested, filed or ordered: a new or changed test, step, script, record, type, filer, denominator or label, or a wrong producer or consumer corrected.
- **(b) Beads with editorial changes only: 40.** These changes are failure meanings, quote markers, dependency lines with direct edges, and corrected round names.
- **(c) Beads read and left unchanged: 1** (BD-0397).

**Judgment.** Most of the 25 material changes come from conventions and rulings that are new this round (CV-9, CV-15, OR3-02, OR2-11 and OR2-31), not from defects that reading alone would find. Reading found about ten real defects in 66 beads:
- a wrong producer (BD-0387);
- a milestone-order violation (BD-0388);
- two missing planted tests (BD-0393.2, BD-0396.2);
- a phantom second filer (BD-0396.2);
- two multi-verb steps (BD-0385.3, BD-0388.1);
- three unnamed verbs (BD-0397.2, BD-0399.3, BD-0401.1);
- an undeclared returned type (BD-0404.2);
- the unnamed family-release filer (BD-0402.2).

If no new convention arrives, I expect a fourth round to find a handful of material defects in this scope, probably three to six. Most would come from cross-scope hand-offs (P6, P7, P8) rather than from the beads themselves. If those proposals are applied by their owners, this scope is close to steady state; if they are not, the same hand-off mismatches will reappear.
