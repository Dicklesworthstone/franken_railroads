# Polish round 3: scope M1-d

Actor `polish-r3-M1-d`. Every mutation ran with `--lock-timeout 30000 --no-auto-flush`. Scope: the 77 keys under `M1-d` in `_partition.json` (WP-09, WP-18, WP-19, WP-20, WP-26, WP-29 and WP-34 issues, BD-0319, and the six epics).

## Summary

- 47 of 77 beads changed, and 30 were checked and left unchanged. 394 of 8,529 description lines changed against snapshot `s4` (4.6%; round 2 was 11%).
- 56 blocking edges added, each with `{"plan":"polish round 3","purpose":…,"why":…}` metadata. Under br's subtree semantics (depending on an issue means depending on its subtree), all 56 were already in the dependent's closure, so they are CV-13 direct edges and add no new ordering. Under a strict walk over `blocks` and parent links only, four were new: BD-0081.1 → BD-0005.1, BD-0096.3 → BD-0092.4, BD-0099 → BD-0095.3 and BD-0352 → BD-0095.1. None changed any milestone order, cycle or rule-34 closure. `edgecheck.py` checked every edge before it was added (the closures of BD-0331, BD-0332, BD-0328, BD-0329, BD-0330 and BD-0082 gained no WP-07 bead, BD-0036 or BD-0305).
- No child was created. No title or plan `acceptance_criteria` field was changed; new criteria went into each description's checklist.
- After every batch (14 batches): `br dep cycles` reported no cycles, and `check_tracker.py --from-db` reported 0 errors and 0 warnings (1,074 issues at the last check; the count grew during the round as other scopes created beads).

## 1. Group C rows (digest, M1-d)

| Row | Bead | Change |
|---|---|---|
| C-45 | BD-0153, BD-0153.1 | BD-0153 has a new "Fieldbook hand-off" block that confirms, under BD-0153.1's exact names, the `IdentifiabilityReport` fields that BD-0161.4.2 maps into `FunctionalReport`: `requested` and `cut` give id and cut; `verdict` gives `outcome` (Identified → `Classified(I or II)` by Fieldbook's rule, Unidentified → `Classified(III)` with the reason from `alternatives`, Partial and Unresolved carried with their proof, never `Classified`); `prior`'s δ goes to `diagnostic` only; `decision` is unchanged; `ProfileProofRef` is the report's content hash. BD-0153.1 gains test 9 `fieldbook_mapping_fields_present`, with consumers BD-0161.4.2 and BD-0324. |
| C-46 | BD-0142 | Out of scope now says `DelayVolumeFitRef` (§15.14 `ContinentalScenarioV0.delay_volume`) is the set of meso-fitted delay-volume congestion functions for T0's OD assignment. It is not demand, and `frr-demand` never produces it. No bead produces it (proposal P-1 below). The `OdDemandRef` OD table is BD-0191.2's, derived from `DemandModel.baseline`. The downstream consumer was corrected from BD-0191 to BD-0191.2, with exact names. |
| C-47 | BD-0342 (OR2-33) | Declares `PinnedExposureModel`, `ExposureModelCard { basis, support, weighting, tail_level: Option<Rational> }` and `ExposureModelBasis` in `frr-econ::exposure` (field names HYPOTHESIS). The meter mints `ExposureBoundReceipt.level` from the pinned card's `tail_level`, never from the caller. A card with `tail_level: None` cannot back `CalibratedRiskLimit`. New tests: 14 `level_minted_from_card` (mutant `level-from-caller`) and 15 `level_mismatch_fixture`, which commits the 0.99-card / 0.90-receipt pair that BD-0257.2's `calibrated_level_matches_model_card` reads. Test 6 now gives explicit levels. E2E step 1 covers tests 1–15 and three mutants. BD-0257.2 is named as consumer (its edge to BD-0342 was added by M5-M6 in round 3). |

## 2. Rulings and conventions

- **OR2-16 (BD-0100.2).** BD-0100.2 is stated as the single declarer of `TestedScope`, `TestResult`, `BrakeTestRecord`, `BrakeTestKind`, `BrakeReadiness` and `Discharge`. New test 20 is `brake_types_single_declaration`. The consumers line says BD-0111.3 imports the types and never redeclares them; BD-0111.3 now imports from `frr_yard`, and its direct edge was added by M1-b. BD-0364.1 is added as a consumer.
- **OR2-17 and CV-14 (BD-0095.1, BD-0095).** The CX-x2-04 open defect is settled as option (i). `CustomsAuthority` (OR2-17) and `CustomsStep` (DESIGN, by the same rule: `frr-core::service` fields cannot name a `frr-regime` type) are declared in `frr-core::service`. `LawVersionId` is imported from `frr-core::key`. No bead declares it today, so BD-0095.1 cannot close until one does (proposal P-2). Tests 2 and 7 and the acceptance checklist were updated. BD-0092.1 and BD-0092.3 now import `LawVersionId` from `frr-core::key`.
- **OR2-15 (GATE-INF-RULES enforcing child).** The premise does not hold for M1-d. WP-18 is Trip Plan core; Train Sheet v1 is WP-22 (M1-b). No M1-d bead admits Train Sheet record runs or consumes Fieldbook ensembles, so no child was created. I believe the record-run admission bead is in WP-22 (M1-b), on the path where Train Sheet record runs take Fieldbook inputs. No WP-22 bead names `InfraEnsemble` or `ScopedAdmissionRef` today; only BD-0161.1 does. By BD-0221.1's analogy, the child would go under the GATE-INF-RULES filer's consumer in WP-22, or under BD-0163 (WP-30, M1-c). It would refuse Fieldbook inputs to a record run unless that consumer's `GATE-INF-RULES` use is `Pass` (proposal P-3).
- **OR2-01 consumer side.** No M1-d bead names `frr_net::schema`, `frr-net-schema` or `frr-net`. Nothing to change.
- **CV-9 / OR2-09 key files.** All eight gate beads now commit and name their `registries/gate_keys/<GATE-ID>.toml` in scope, proof obligations, acceptance checklist and close evidence, and each has a key-file test:
  - BD-0081 and BD-0081.1: GATE-SUITE-3.
  - BD-0099: GATE-PLAN-1 and GATE-PLAN-2 are created here; it appends its table to GATE-SUITE-4.
  - BD-0146: GATE-ECON-2/3/4/7.
  - BD-0160: GATE-YC-PARITY-01, GATE-GEN-COVERAGE, KILL-YC-1 and KILL-YC-2.
  - BD-0270: GATE-EPI-5.
  - BD-0348: GATE-HARN-7 (19 keys).
  - BD-0176: creates GATE-DET-INPUTS and GATE-ASSET-1, and appends its tables to GATE-EPI-5, GATE-EPI-7, GATE-NET-RIGHTS, GATE-HARN-2 and GATE-HARN-4. The `m1-exit-kill-judgment` key is implicit (CV-10).
- **OR3-02 (key-file shape; coordinator message received after this log's first draft, applied in batches 13–14).** All eight gate beads now describe their key files in the OR3-02 shape. Each key is its own `[keys.<check-key>]` table carrying `filer = "<bead key>"`, and the file-level `declared_by` (in BD-0081.1, BD-0270 and BD-0348) is gone. The first filer creates the file; later filers append their own tables and never edit another filer's. Each bead states that BD-0005.1 rejects a record under an undeclared key or from a bead that is not the key's filer. Each bead's key-file unit test gains a wrong-filer plant, and its e2e key-file predicate and checklist line name the filer:
  - filers: GATE-SUITE-3 `BD-0081.1`, the child that files the records; GATE-PLAN-1, GATE-PLAN-2 and GATE-SUITE-4 `BD-0099`; GATE-ECON-2/3/4/7 `BD-0146`; the YC and coverage files `BD-0160`; GATE-EPI-5 `BD-0270`, then `BD-0176` for its live key; GATE-HARN-7 `BD-0348`; all of BD-0176's keys `BD-0176`.
  - BD-0176 / GATE-EPI-7: BD-0176 writes the `m1-exit-ledger` extract, but BDX-0019's text pre-declares `m1-exit-ledger` … `m6-exit-ledger` among its own keys. Under OR3-02 that makes BDX-0019 the filer, and BD-0005.1 would reject BD-0176's extract. I read the ruling ("every bead that files for the gate appends its own tables") as making BD-0176 the filer. BD-0176 now appends `[keys.m1-exit-ledger]` with `filer = "BD-0176"`: Scope items 10–11, test 20 (new plant), e2e step 12 and the check-key lists were updated, and `m1-exit-ledger` moved from "declared by their filers" to the bead's own keys. BDX-0019 needs the matching change (P-10).
  - I did not name a rule or counter for the wrong-filer rejection, because BD-0005.1 does not define one yet (P-4).
- **CV-11 / OR2-11.** BD-0099 step 1 reruns BD-0098's `e2e/m1_plan_checker_potency.sh`. Its summary now names `BD-0099` with `reruns: BD-0098`. No other scope bead reruns another bead's script as its own evidence; BD-0097, BD-0140 and BD-0277 are parents that legitimately ship or delegate scripts.
- **CV-13.** 56 edges (section 4). Exclusions: CV-5 infrastructure (BD-0048, BD-0049, BD-0053); BD-0153.3 → BD-0153.2 (deliberate, explained in the beads); BD-0099 → BD-0352/BD-0353 and BD-0098 → BD-0352 (the text says they are not used); BD-0348 → BD-0068 (no output read); BD-0159 → BD-0033 (the rows are used through BD-0035's dispositions). An ancestor's edge counts as the child's (br subtree semantics).
- **CV-14 with OR3-01.** Every scope type name declared in more than one bead was checked with `drift.py`. The checked pairs are:
  - BD-0320/BD-0319, BD-0092.1/BD-0357, BD-0277.2/BD-0169, BD-0095.2/BD-0095, BD-0100.1/BD-0111.2, BD-0339/BD-0385(.1) and BD-0277.1/BD-0302: no drift (the only differences are trailing commas).
  - BD-0095.2/BD-0096.3 and BD-0153.1/BD-0274: these declarers write their types in prose, so the drift script cannot compare them; checked by eye.

  Quote markers were added in BD-0319, BD-0357, BD-0277.1 and BD-0277.2. No quoted block was deleted. One collision was my own: this round's first BD-0342 draft declared `ExposureBasis`, which BDX-0023 already declares with a different meaning. I renamed it `ExposureModelBasis` in the same round. Unmarked second declarations outside scope are proposals P-5 and P-6.
- **CV-15 / OR2-12 / OR2-13.** Every gate e2e is now artifact-only, with key-file and records/uses steps:
  - BD-0160 step 7 `report-render` `cab_step` became `report-artifact`.
  - BD-0270 steps 3–4 (Cab enrollment) moved, with the enrollment guard and its tests, to BD-0156, following the BD-0221/BD-0221.1 pattern. BD-0156 gains the guard scope item, tests 14–15, a stronger test 1 (860, exit 3, basis GATE-EPI-5), e2e step 2 (withheld use → 860), and an edge to BD-0320. BD-0270's own tests were rewritten as record checks with failure meanings.
  - BD-0176 step 3 (D2 replay `cab_step`) now reuses BD-0172's full-commitment replay receipt. Step 11 (`frr doctor` `cab_step`) became an artifact step over BD-0320's doctor-predicate records.
  - BD-0081 had a duplicated "### E2E script" heading; it was merged.
  - Reading of OR2-12's "with BD-0048's validator": BD-0048 validates the e2e log; the receipt, key-file and uses content is checked by BD-0005.1's `registry-check` (BD-0048 has no record mode).

## 3. Round-2 leftovers

- **Failure meanings.** Round 2 named 14 beads. BD-0092, BD-0095, BD-0097 and BD-0100 were already fine: children own the tests, and the parent tests have failure meanings. The other ten were completed: BD-0093, BD-0098 (per group), BD-0101 (per test, replacing a blanket sentence), BD-0095.3 (unnamed bullets became tests 1–5, plus a new single-owner witness test 4 and a checklist line), BD-0154, BD-0155, BD-0156, BD-0176 (1–19, plus new test 20), BD-0348 (1–13) and BD-0353. BD-0270 was rewritten in the same pass.
- **Multi-verb steps.** BD-0144 step 4 ran `frr econ reconcile` twice, and step 1 logged two reports. Both were split, giving 7 steps; the checklist now reads 7 of 7. No other cab step runs more than one verb.
- **Summary `bead` naming a parent.** None found. Every summary names its shipping bead.
- Round-2 proposals P-2 to P-5 target other scopes (BD-0175, BD-0111.4, BD-0324, BD-0126.3). They were routed as C-19, C-28, A-04 and C-17.

## 4. Edges added (dependent → dependency [purpose])

- BD-0081.1 → BD-0005.1 [contract]
- BD-0092.3, BD-0092.4 and BD-0092.5 → BD-0092.1 [build]
- BD-0094 → BD-0088 [contract]
- BD-0095.1 → BD-0013 [build]
- BD-0096.3 → BD-0092.4 [contract]
- BD-0097 → BDX-0011 [build]
- BD-0099 → BD-0095.3, BD-0097 [qualification]; BD-0005.1 [contract]
- BD-0100 → BDX-0011 [build]
- BD-0140 → BD-0015, BD-0012 [build]
- BD-0140.3 → BDX-0010 [contract]
- BD-0146 → BD-0142 [qualification]; BD-0005.1 [contract]
- BD-0153.4 → BD-0153.1 [build]
- BD-0156 → BD-0320 [contract]
- BD-0158 → BD-0153 [qualification]
- BD-0159 → BD-0022 [qualification]
- BD-0160 → BD-0290 [build]; BD-0040 [qualification]; BD-0005.1 [contract]
- BD-0176 → BD-0016, BD-0017, BD-0018, BD-0115, BD-0159, BD-0081, BD-0121, BD-0134, BD-0138, BD-0139, BD-0146, BD-0168, BD-0269, BD-0330, BD-0349, BD-0172, BD-0334, BD-0042 [qualification]; BD-0063, BD-0320, BDX-0019, BD-0005.1 [contract]
- BD-0270, BD-0348 → BD-0005.1 [contract]
- BD-0319 → BD-0019.1, BD-0320 [contract]
- BD-0339, BD-0342 → BD-0140 [build]
- BD-0352 → BD-0095.1, BDX-0011 [build]
- BD-0357.1 → BD-0013, BDX-0011 [build]

Each bead's Dependencies text now names its direct edge. Stale "reached through" or "through the parent" phrasing was replaced.

## 5. Hand-off audit (edges added in round 2 or by the operator into this scope)

- **BD-0317 → BD-0095.1:** variants identical. BD-0317's text is still an unmarked declaration (P-5).
- **BD-0324 → BD-0153:** BD-0324.6 names `ObservationModel` and `ObservationModelSpec` exactly.
- **BD-0351 → BD-0111.4:** `DutyProposal` and `UsageEvent` match.
- **BD-0082.1 and BD-0082.4 → BD-0100.1:** BD-0100.1 now lists them as consumers.
- **BD-0385.1 → BD-0339:** quote equal and marked. BD-0339 lists both consumers.
- **BD-0385.2 → BD-0140:** BD-0140 lacked the consumer and now lists it, with `DecisionCost { amount, level: C3NetworkMarginal, method }`.
- **BD-0364.1 → BD-0100.2:** named.
- **BD-0111.3 → BD-0100.2 (added by M1-b this round):** BD-0100.2's text updated.
- **BD-0257.2 → BD-0342:** named.

The consumer-reach audit found four stale claims, now corrected:
- BD-0157 said BD-0363 reaches it "through BD-0160", but no such path exists (P-7).
- BD-0353 listed BD-0366, which has no edge (P-8).
- BD-0352 listed BD-0100 as a consumer, but it is not one.
- BD-0101 listed BD-0114 as a consumer, but it is a companion test.

Also: BD-0140's child test count was 1–10 and is now 1–11. BD-0095's summary of BD-0095.3 and BD-0100's summary of BD-0100.2 were updated.

## 6. Proposals for other scopes (not applied)

- **P-1 (M2-c, WP-37):** an owner for `DelayVolumeFitRef`, the meso-fitted delay-volume functions from T1 kernel runs for `ContinentalScenarioV0.delay_volume`. Suggested: a BD-0191 child beside BD-0191.2.
- **P-2 (W0-M0-a/b, WP-03):** BD-0012.5 declares `LawVersionId` in `frr-core::key` (CV-14; it has M0 users in BD-0041 and BD-0041.5, and `frr-core::service` names it). `frr-regime` (BD-0087.x, BD-0317, BD-0304.1) and `frr-crew` then import it from there.
- **P-3 (M1-b, or M1-c by the BD-0221.1 analogy):** the OR2-15 GATE-INF-RULES enforcing child on the bead that admits Train Sheet record runs (section 2).
- **P-4 (W0, BD-0005.1; reworded after OR3-02):** OR3-02 settles the multi-filer question. BD-0005.1's text still describes the old shape: item 2 has `declared_by` and `[[key]] { key, kind, criterion, since, retired? }`. It also has no rule, counter or test case for a receipt whose writer is not the key's declared filer. Suggested: move item 2 to `[keys.<check-key>] { filer, kind, criterion, since, retired? }`; add the wrong-filer rule, its `report.json` counter and a fixture row; and say who may write the implicit `m<n>-exit-kill-judgment` key (the m<n> exit review). M1-d's gate beads name no rule or counter for the filer check until BD-0005.1 does. BD-0068 (M0) should also name `GATE-HARN-2.toml` and `GATE-HARN-4.toml` as their first filer.
- **P-5 (M1-a, BD-0317):** mark the `CustomsStep` and `CustomsAuthority` blocks "Reproduced from BD-0095.1, which declares it; imported here, never redeclared" (OR3-01), or turn them into imports.
- **P-6 (M1-a, BD-0302):** mark its `ChargeAuthorityReceipt` block as a quote from BD-0277.1 (OR3-01). The fields match.
- **P-7 (M2, BD-0363):** add [qualification] BD-0363 → BD-0157 under CV-13 (it reuses BD-0157's exact `Normal` oracle conventions), or drop the reuse claim.
- **P-8 (M2, BD-0366):** add [qualification] BD-0366 → BD-0353 (it must reproduce FX-KERN-18).
- **P-9 (M1, WP-28, BD-0149):** add [contract] BD-0149 → BD-0140 (or BD-0140.1). `DecisionCard.cost_levels_used` names `DecisionCostLevel`, and BD-0149 does not reach BD-0140.
- **P-10 (W0-M0, BDX-0019; OR3-02):** `registries/gate_keys/GATE-EPI-7.toml` should hold only BDX-0019's own tables (`[keys.ci-standing]` and `[keys.m0-exit-ledger]`, `filer = "BDX-0019"`). Each later exit review then appends its own `[keys.m<n>-exit-ledger]` table (BD-0176 at M1, then BD-0224 and later reviews). BDX-0019's Scope item 5 ("one `[[key]]` each for … `m1-exit-ledger` … `m6-exit-ledger`"; "the later exit reviews … never add keys of their own"), its checklist ("declares all eight keys") and its check-key list would change to match. Otherwise BD-0005.1's filer check rejects every exit's extract. The other route, BDX-0019 writing tables that name the exit beads as filers, conflicts with "every bead that files for the gate appends its own tables".

## 7. Incidents

- In the previous context of this session, one Bash call began with an empty `python3 -I - <<'EOF'` heredoc. It created no file, but it is the forbidden pattern; it was not repeated.
- One br batch (batch 6) exceeded the 120 s tool timeout and finished in the background. All 23 updates and 21 edges landed, and the checks were clean. No second copy was started.
- I introduced the `ExposureBasis` name collision myself (section 2) and fixed it in this round.
- The first draft of this round dropped five HYPOTHESIS labels: BD-0092.3, BD-0095, BD-0095.1 (two) and BD-0160 (the `eval.ledger` verb). A sixth, BD-0176's replay verb, left with a removed cab step. A count against snapshot `s4` found them, and all six were restored where the uncertainty remains. No epistemic label is now missing against `s4`.
- Scratch files were written only with Write/Edit in `r3-M1-d/`: q.py, scan.py, cv13.py, apply.py, edgecheck.py, drift.py, notes.md and the patch files b1–b14. No file was deleted, and no file I did not create was overwritten.

## 8. Steady-state signal

- (a) Material change, 34 beads:
  - Group C, rulings and type homes: BD-0342, BD-0142, BD-0153, BD-0153.1, BD-0095.1, BD-0100.2, BD-0092.1, BD-0092.3.
  - Gate and e2e contracts: BD-0081, BD-0081.1, BD-0099, BD-0146, BD-0160, BD-0270, BD-0156, BD-0348, BD-0176, BD-0095.3, BD-0144.
  - CV-13 edges: BD-0339, BD-0092.4, BD-0092.5, BD-0094, BD-0096.3, BD-0097, BD-0100, BD-0140, BD-0140.3, BD-0153.4, BD-0158, BD-0159, BD-0319, BD-0352, BD-0357.1.
- (b) Editorial only, 13 beads:
  - Failure meanings: BD-0093, BD-0098, BD-0101, BD-0353, BD-0154, BD-0155.
  - Consumer or summary text: BD-0095, BD-0100.1, BD-0097.3, BD-0157.
  - Quote markers: BD-0357, BD-0277.1, BD-0277.2.
- (c) Read and left unchanged, 30 beads:
  - BD-0080, BD-0081.2, BD-0081.3, BD-0092, BD-0092.2, BD-0095.2, BD-0096, BD-0096.1, BD-0096.2, BD-0097.1, BD-0097.2, BD-0100.3, BD-0140.1, BD-0140.2, BD-0141, BD-0143, BD-0145, BD-0153.2, BD-0153.3, BD-0277, BD-0300, BD-0303, BD-0350, BD-0351.
  - The six epics.
  - These were checked by every sweep (failure meanings, cab-step verbs, CV-9/11/13/14/15, consumer reach, headings and labels) and spot-read. They were not all re-read line by line this round.
- **Judgment.** About half the material count is mechanical CV-13 edge work (all 56 edges were already in the closure under subtree semantics), driven by conventions that are new in round 3. The defects that change content were C-45, C-46, C-47, the CX-x2-04 home, the GATE-EPI-5 guard move, eight gate key files and four CV-15 cab steps. A fourth round under unchanged conventions would likely find a handful of material defects in M1-d, not more. The likely ones are the out-of-scope proposals coming back as text alignments (P-2, P-5 and P-9) and any drift in the 30 beads that were swept rather than fully re-read.
