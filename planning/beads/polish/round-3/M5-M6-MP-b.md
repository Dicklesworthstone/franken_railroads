# Polish round 3: scope M5-M6-MP-b

Actor: `polish-r3-M5-M6-MP-b`. Date: 2026-11-29. Scope: the 64 issues listed under M5-M6-MP-b in `_partition.json`.

Every mutation used `--lock-timeout 30000 --no-auto-flush --actor polish-r3-M5-M6-MP-b`. Each description was patched from the live text in br, re-read just before its update. The patcher checks that each old string occurs once, that the 13 headings are present and in order, and that no placeholder text is present.

After every batch, `br dep cycles` reported no cycles, and `check_tracker.py --from-db` reported 0 errors and 0 warnings. The last run covered 1075 issues.

## Rulings applied

**Operator rulings:**
- **OR2-10:** one `test-hooks` feature.
- **OR2-33:** C-47 applies, and BD-0342 already carries the tail level, so no proposal is needed.
- **OR2-04:** a kill is cited from the bead that files its judgment, and only unfiled kills get an exit judgment.
- **OR2-03 and OR2-05:** BD-0203.5 executes KILL-REG-1.
- **OR2-06:** each exit names its lane.
- **OR2-09:** key files.
- **OR2-12 and OR2-13 (CV-15):** a gate bead's e2e is artifact-only.
- **OR2-36:** errata are compiled into `PLAN_ERRATA_R7C.md`.
- **OR3-01:** quotes are allowed if they are marked and match the producer.
- **OR3-02:** `[keys.<check-key>]` tables, each with `filer`.
- **OR3-03:** plan rules that forbid waiting take precedence over CV-13.
- **OR3-04:** a bead citing `RC-` codes reaches BD-0014 only.
- **OR3-05:** rule 34 counts normal and build dependencies only.
- **OR3-06:** noted in BD-0263.

**Digest group C rows:**
- C-79, C-80, C-81 and C-82 are applied.
- C-83 was already applied.
- OR2-01's consumer side needs no change, because no bead in scope names `frr_net::schema`.

**OR3-03 check.** No edge added this round starts at a §44.4 rule-23 dated filer. BD-0274, BD-0275 and BD-0292 are outside the scope, and BD-0252.3 deliberately takes no edge to BD-0274.

**Rule 34 check.** Every source of a new edge is an M5, M6 or M-P bead. None can be an ancestor of BD-0328, BD-0329, BD-0330, BD-0331, BD-0332 or BD-0082, which are all M0 or M1 beads (rule 13).

**OR3-04 check.** No edge to BD-0014 or BDX-0010 was hand-added.

**OR3-05 check.** No bead in this scope states a rule-34 crate-closure check. BD-0260's `DependencyKind { Normal, Build, Dev }` is a quote of BD-0002's release build-closure type, not a rule-34 check, so it needs no change.

## Changes by bead

Material changes are marked [M] and editorial-only changes [E]. No plan bead's title or `acceptance_criteria` field was changed.

### WP-59 (M-P)

**BD-0250 `frr-tgt.1` [M] (C-79, CV-14, OR3-01)**
- Added a Declarers label: BD-0250.2 declares the custody types, and BD-0012.1 declares `PolicyRevision` (`frr-core::key`) and `Taint` (`frr-core::lane`).
- Removed the `TaintLabel` alias, so the field is now `taint: Taint`.
- After OR3-01, restored `PolicyRevision` as a marked quote that matches BD-0012.1.
- Edge to BD-0012.1.

**BD-0250.2 `frr-tgt.1.2` [M]**
- Same Declarers and quote fixes as BD-0250.
- Took `ExportFault` from BD-0250.3 as its declarer.
- Added a risk note on type homes for `UseScope`, `ReadSetRoot`, `CompartmentId`, `PurposeId` and `AgreementRef`.
- Edge to BD-0012.1.

**BD-0250.3 `frr-tgt.1.3` [M] (C-80, A-06, OR3-01)**
- Split the type block. The §38.3 contract types are now marked as reproduced from BD-0295.1, and `ExportFault` as reproduced from BD-0250.2. Both quotes were checked identical to the producers.
- "Declared here" now covers `IndustryDialect`, `EvidenceSubmission` and `ExportBundle`.
- Edges to BD-0250.2 and BD-0295.1.

**BD-0251 `frr-tgt.2` [E]**
- KILL-SEC-1 and KILL-SEC-2 now take their trigger evidence from these receipts. Their register filer is "—", so the M5 and M6 exits judge them (OR2-04).

**BD-0251.1 `frr-tgt.2.1` [M]**
- Same KILL-SEC-2 wording as BD-0251.
- Direct edge to BD-0250.2 for `ExportFault::ScopeRefused` (CV-13).

**BD-0251.3 `frr-tgt.2.3` [E]**
- A PO-SEC-5 failure is KILL-SEC-1 trigger evidence, which BD-0263 judges.

**BD-0251.4 `frr-tgt.2.4` [M]**
- Fixed "Contract types as in BD-0250.3": the types belong to BD-0295.1, BD-0250.3 and BD-0250.2.
- Corrected "Cab-visible step 6": that step is an `artifact_step` (CV-8).
- Edges to BD-0250.3 and BD-0295.1.

**BD-0252 `frr-tgt.3` [E]**
- The e2e section now lists the three child scripts (CV-15).
- Added a key-file list in the OR3-02 shape.
- "evaluates KILL-SRC-INTEROP" now reads "judges".

**BD-0252.1 `frr-tgt.3.1` [M] (CV-9, CV-15, OR3-02)**
- Added the key file `GATE-SEC-1.toml` with `[keys.pre-ingress-custody]` and `filer = "BD-0252.1"`.
- New test `sec1_key_file_exact`.
- Replaced "Covered by …" with `e2e/mp_gate_sec1.sh`: six artifact steps, and a planted `undeclared_key` run that must exit 2 at step 6.
- Updated the checklist, proof obligations and close evidence, and added the E-34 erratum reference.
- Edges to BD-0250.1, BD-0005.1 and BD-0320.

**BD-0252.2 `frr-tgt.3.2` [M]**
- Added `GATE-SRC-INTEROP.toml` (`[keys.partner-dialect]`) and the use `uses/BD-0252.2/GATE-SEC-1.md`.
- E2E steps 7–11 (record, key file, use, evaluator, ledger check); denominator 11; added the artifact-only paragraph.
- New test `interop_key_file_exact`.
- "evaluated" now reads "judged".
- Edges to BD-0250.3, BD-0250.4, BD-0005.1 and BD-0320.

**BD-0252.3 `frr-tgt.3.3` [M]**
- Appends its own `[keys.regional-rec-scoring]` table to `GATE-YC-PARTNER.toml`. Whichever filer files first creates the file (OR3-02).
- Takes no edge to BD-0274: M-P is unordered against the main ladder, and the bead relies on no table BD-0274 writes.
- Added the use `uses/BD-0252.3/GATE-SRC-INTEROP.md`.
- New `e2e/mp_gate_yc_partner.sh`: seven artifact steps, and a planted `second_scoring` run.
- New test `yc_partner_key_row`.
- Edges to BD-0250.4, BD-0005.1 and BD-0320.

### WP-61 and WP-62 (M5)

**BD-0255 `frr-58b.1` [M]**
- Added `GATE-FA-3.toml` with five `[keys.*]` tables, `filer = "BD-0255"`, as scope item 7.
- New test 10, `key_file_exact`.
- Replaced "Not applicable" with `e2e/m5_gate_fa3.sh`: six steps, and a planted `trunk_pin` run that must exit 2 at step 2.
- Close evidence now cites tests 1–10.
- Edges to BD-0313.3, BD-0275, BD-0005.1, BD-0320 and BD-0147.2. BD-0255 is not a dated filer, so the edge to BD-0275 is allowed.

**BD-0256 `frr-5p9.1` [M] (M5 exit)**
- Moved exit condition (a)'s Cab run into the new child BD-0256.1. E2E steps 1 and 2 are now `artifact_step`s over BD-0256.1's log, and there are new steps 5b, 12 (`key_files`) and 13 (`ledger_check`).
- KILL-REG-1 follows OR2-03 and OR2-05: BD-0203.5's state, the 30-day bound and BD-0233.4's guard extension. This replaces "No bead yet executes the consequence (OR1-C10)".
- Added a KILL-SEC-2 CV-10 judgment (fired, not fired, or "not judged" with its cause), read from BD-0251.1 without an edge.
- KILL-AUTH-MATRIX (BD-0125, `matrix-expressiveness`) and KILL-CAB-UNIFIED (BD-0236.2's GATE-AUTH-6 `isolation` record) are cited with uses only (OR2-04).
- Key-file tables, each with `filer = "BD-0256"`, in GATE-HARN-2, GATE-HARN-4 and GATE-EPI-7 (scope item 10).
- New tests 20–22 and negative runs (vi) and (vii). Negative run (ii) now reads BD-0256.1's receipt.
- Close evidence gains the OR2-06 lane wording, and the split note was rewritten.
- Edges to BD-0203.5, BD-0125, BD-0236.2, BD-0068, BDX-0019, BD-0005.1, BD-0320 and BD-0051.

**BD-0256.1 `frr-5p9.1.1` [M, new child]** (see "Children created").

**BD-0313.2 `frr-58b.3.2` and BD-0313.3 `frr-58b.3.3` [M]**
- Each has a direct edge to BD-0012.3 for the `FxRate`, `FxRateKind`, `FxReceipt` and `MoneyFault` types it names (CV-13).

**BD-0315.1 `frr-5p9.2.1` [M]**
- Edges to BD-0147.2, BD-0147.3, BD-0012.3 and BD-0012.2.
- The edge to BD-0147.3 orders the bead graph only; the run's binary closure still excludes the FA adapter.
- The existing reads of BD-0311 and BD-0275 stay without edges (rule 23).

**BD-0315.2 `frr-5p9.2.2` [M]**
- Edges to BD-0147.2, BD-0147.3 and BD-0012.3.

### WP-63 (M6)

**BD-0257 `frr-a5v.1` [M]**
- Declarers list: BD-0122 and BDX-0012.
- `MonitorSpec` and `Caveat` are proposed for BD-0122.
- Edges to BD-0122 and BDX-0012.

**BD-0257.1 `frr-a5v.1.1` [M]**
- Declarers block, and "quoted for reference" labels.
- Corrected the companion-type declarers: `PromotionScope` is BD-0135.3's, not BDX-0012's. BDX-0012 states this itself.
- Edges to BD-0122, BDX-0012, BD-0135.3 and BD-0234.3 (`DoaRow`).

**BD-0257.2 `frr-a5v.1.2` [M] (OR2-10, OR2-33)**
- Added the hook convention sentence.
- Declarers block.
- The tail level now cites BD-0342, C-47 and OR2-33; the fallback is withdrawn; the erratum is E-33.
- Edges to BDX-0012, BD-0122, BD-0234.4, BD-0234.5 and BD-0342.

**BD-0257.4 `frr-a5v.1.4` [M]**
- `Connector`, `SendIntent`, `SendOutcome` and `FenceToken` are BD-0234.5's, quoted. `DelegationEpoch` is BD-0122's.
- Edges to BD-0234.5 and BD-0122.

**BD-0257.5 `frr-a5v.1.5` [M] (C-81, OR2-10)**
- Step 8a wording, the E-32 erratum reference, and a rewritten step-8a risk.
- Edge to BD-0234.5.

**BD-0258 `frr-a5v.2` [M]**
- "Shared definitions" now names the declarers.
- Edges to BD-0122 and BDX-0012.

**BD-0258.1 `frr-a5v.2.1` [M]**
- Edges to BD-0257.1 and BDX-0012 for the `StandingBasis` constructor rules it tests.

**BD-0258.3 `frr-a5v.2.3` [E]**
- The erratum is now digest row E-32, which the operator compiles (OR2-36).

**BD-0258.4 `frr-a5v.2.4` [M]**
- Edges to BD-0342, BD-0122 and BD-0257.2.

**BD-0259 `frr-a5v.3` [M] (OR2-04, CV-9, CV-15, OR3-02)**
- This bead is KILL-AUTH-STANDING's filer. BD-0263 cites its `gate-filing-judgment` record and writes only the use.
- Four key files, each with `filer = "BD-0259"`.
- New test `key_files_exact`.
- Replaced "Not applicable" with `e2e/m6_gate_auth.sh`: six steps, and a planted `judgment_as_event_only` run.
- Edges to BD-0326.1, BD-0326.2, BD-0326.3, BD-0257.5, BD-0258.3, BD-0005.1, BD-0320 and BDX-0012.

**BD-0326.1 `frr-a5v.4.1` [M]**
- Edges to BD-0257.1 (`MonitorSpec`), BD-0122 (`DelegationState`) and BDX-0012 (`StandingBasis`, `ExposureBoundReceipt`).

**BD-0326.3 `frr-a5v.4.3` [M]**
- Edge to BD-0257.1 (`Caveat::PriceBand`).

### WP-64 and WP-65 (M6)

**BD-0260 `frr-fwg.1` [M]**
- The build-closure block is labelled as declared by BD-0002 and quoted.
- Edge to BD-0002.

**BD-0260.1 `frr-fwg.1.1` [M]**
- The `BuildClosure` label names BD-0002 as declarer.
- Edges to BD-0002 and BD-0064.

**BD-0260.5 `frr-fwg.1.5` [M]**
- Direct edges to BD-0051 (`MutationReceipt`, `MutationOutcome`), BD-0004 (the lane skeleton) and BD-0045 (`frr-bench` capture).

**BD-0261.1 `frr-fwg.2.1` [M] (C-82, OR2-10)**
- The prohibited release build refuses `test-hooks` on any crate in the release feature graph. It cites BD-0234.5, not BD-0234.2, and covers both hooks.
- Test 2's failure meaning was updated.
- Edge to BD-0234.5.

**BD-0261.2 `frr-fwg.2.2` [M]**
- Replaced `GrantChannel::InheritedFd`, which BD-0250.1 (M-P) declares and so an M6 bead cannot reach, with BD-0164.2's `FRR_BOOTSTRAP_FD` launch channel.
- Edges to BD-0235, BD-0234.3, BD-0234.4, BD-0064 and BD-0164.2.

**BD-0261.3 `frr-fwg.2.3` [M]**
- Edge to BD-0234.4 (`ExposureLedger::reserve`).

**BD-0262 `frr-fwg.3` [E]**
- The e2e section names the three child scripts, the key-file list is in the OR3-02 shape, and the negative runs now point to the child that owns each.

**BD-0262.1 `frr-fwg.3.1` [M]**
- Added `GATE-SUITE-9.toml`: six tables, `filer = "BD-0262.1"`. Test 10 was extended.
- New `e2e/m6_gate_suite9.sh`, six steps; the `missing_receipt_as_pass` run moved here from BD-0262.3.
- Added the E-35 erratum reference.
- Edges to BD-0260.1, BD-0260.3, BD-0260.4, BD-0260.5, BD-0261.1, BD-0005.1 and BD-0320.

**BD-0262.2 `frr-fwg.3.2` [M]**
- Added `GATE-SEC-2.toml` and the table `[keys.release-profile-isolation]`, appended to BD-0236.2's `GATE-AUTH-6.toml`.
- New `e2e/m6_gate_sec2.sh`: the `cab_step` is replaced by an `artifact_step` over BD-0261's real-target RC-308 line, and the `auth6_overwrite` run moved here.
- New (OR2-04): the release-profile GATE-AUTH-6 receipt carries the KILL-CAB-UNIFIED evaluation over the release build. Before this, nothing judged that kill on the release build. New test 9 covers it.
- Edges to BD-0261.2, BD-0261.3, BD-0260.1, BD-0236.2, BD-0005.1, BD-0320 and BD-0064.

**BD-0262.3 `frr-fwg.3.3` [M]**
- Rewrote `e2e/m6_release_gates.sh` as artifact-only, seven steps. Negative runs: `undeclared_key` and `forged_summary`.
- Added `GATE-SUITE-6.toml`, and four count-key tables appended to `GATE-SUITE-ONEASUP.toml` beside BD-0215.3's table.
- Edges to BD-0215, BD-0260.3, BD-0005.1, BD-0320 and BD-0333.4 (`ConsumerAdmission`).

**BD-0263 `frr-t65.1` [M] (M6 exit)**
- KILL-AUTH-STANDING moves to cited from its filer (BD-0259) under OR2-04, and the exit's `m6-exit-kill-judgment` record for it is withdrawn.
- Added the KILL-SEC-2 judgment. KILL-SEC-1 also reads BD-0251.3 when an M-P deployment has run it, without an edge.
- KILL-AUTH-MATRIX and KILL-CAB-UNIFIED are cited. KILL-CAB-UNIFIED comes from BD-0262.2's release-profile receipt, with BD-0236.2's original also cited.
- KILL-REG-1 follows OR2-03.
- Step 6 (`frr doctor`) is now an `artifact_step` over BD-0320's doctor-predicate records, as BD-0176 does it.
- Step 7 (`frr effect status`) is now an `artifact_step` over BD-0258.3's `e2e/m6_standing_battery.sh` log. No child was needed.
- New steps 2b, 10 and 11, and new tests 19–21; test 16 was rewritten. New negative runs (vi) and (vii).
- Key tables, each with `filer = "BD-0263"` (scope item 9).
- OR2-06 lane wording (BD-0260.5), and an OR3-06 risk note.
- Edges to BD-0262.1, BD-0262.2, BD-0262.3, BDX-0017, BD-0258.3, BD-0402.2, BD-0330, BD-0203.5, BD-0125, BD-0236.2, BD-0068, BDX-0019, BD-0005.1 and BD-0320.

**BDX-0017 `frr-fwg.4` [M]**
- The `ToolPin` comment "from BD-0260" was ambiguous about the declarer. It now reads "declared here; values from BD-0260.3's matrix and BD-0260.2's SBOM".
- Edges to BD-0260.3 and BD-0260.2.

### OR3-01 audit

`quotecheck.py` compared every reproduced block in scope with its producer, and all are identical:
- BD-0250 and BD-0250.2 against BD-0012.1 and against each other;
- BD-0250.3 against BD-0295.1 and BD-0250.2;
- BD-0257 and BD-0257.1 against BD-0122 and BDX-0012;
- BD-0257.2 against BDX-0012;
- BD-0257.4 against BD-0234.5;
- BD-0260 and BD-0260.1 against BD-0002.

Every block is marked as a quote. `StandingDelegation`, `MonitorSpec` and `Caveat` have no text in BD-0122, which is proposal P2.

## Children created

**BD-0256.1 `frr-5p9.1.1`:** "test: the M5 R3 draft-to-review replay and refusal probes, e2e/m5_r3_replay.sh (exit condition (a))".
- Settings: `-t test -p 1`, parent `frr-5p9.1`, external ref `frr:BD-0256.1`, labels `kind:test,seed:polish,childof:BD-0256,wp:WP-62,ms:M5`.
- Contents: steps 1a–1e and 2a–2d moved verbatim from BD-0256 (checked line by line), plus a setup step 0. Denominator 10, summary `bead: BD-0256.1`. Negative runs `frrd_approval` (moved from BD-0256's run (ii)) and `replay_mismatch`. Three predicate unit tests.
- Edge to BD-0234.5 [qualification].

BD-0263 needed no child: both of its Cab steps already had a producer whose log the exit can read.

## Edges added (119)

All edges are blocking edges with metadata `{"plan":"polish round 3","purpose":…,"why":…}`. The list files are in the scratch directory: `edges1.txt`, `edges2.txt`, `edges3.txt`, `edges5.txt`, `edges5b.txt` (a retry after a DB-busy failure), `edges6.txt` and `edges7.txt`.

A read-only check (`verify_edges.py`) found all 119 distinct listed edges present in the database. None targets BD-0014 or BDX-0010 (OR3-04).

| Batch | Count | Purpose | What it covers |
|---|---|---|---|
| 1 | 23 | contract | CV-13 and CV-14 declarer edges for BD-0250/.2, BD-0257/.1/.2/.4/.5, BD-0258/.4, BD-0260/.1 and BD-0261.1 (listed under each bead) |
| 2 | 38 | contract or qualification | Gate beads → producers of cited receipts, BD-0005.1 (key files and ledger check) and BD-0320 (evaluator) |
| 3 | 3 | contract | BD-0251.1 → BD-0250.2; BD-0251.4 → BD-0250.3 and BD-0295.1 |
| 5 | 21 | contract or qualification | BD-0256.1 → BD-0234.5; BD-0256 (7) and BD-0263 (13 of 14) exit edges. BD-0263 → BD-0262.2 failed on a busy database and was retried as 5b |
| 6 | 26 | contract | Named-type edges: BD-0258.1, BD-0326.1/.3, BD-0313.2/.3, BD-0315.1/.2, BD-0261.2/.3, BD-0260.5 and BDX-0017 |
| 7 | 7 | contract | BD-0257.1 → BD-0135.3 and BD-0234.3; BD-0255 → BD-0147.2; BD-0256 → BD-0051; BD-0259 → BDX-0012; BD-0262.2 → BD-0064; BD-0262.3 → BD-0333.4 |
| 5b | 1 | qualification | Retry of BD-0263 → BD-0262.2 |

The batch counts sum to 119: 23 + 38 + 3 + 21 + 26 + 7 + 1.

Three round-2 edges were confirmed present: A-06 (BD-0250.3 → BD-0295.1), BD-0312.1 → BD-0311 and BD-0261.1 → BD-0257.2.

## Proposals for the operator and other scopes

- **P1. BD-0295.1 and frr-core (CV-14):**
  - BD-0295.1's `DialectAdmission` and `ImportReceipt` name `UseScope` and `ReadSetRoot` at M2. BD-0250.2 (M-P) declares those types, and an M2 bead cannot reach it. Move them to `frr-core`.
  - `CompartmentId`, `PurposeId`, `AgreementRef`, `DialectId` and `AuthorizedExportRow` have no declarer.
- **P2. BD-0122:** carry the `StandingDelegation` field list, with `MonitorSpec` and `Caveat`. Until then, BD-0257.1 holds the field contract.
- **P3. BD-0164.2 (CV-14):** declare `GrantChannel` and `BootstrapLauncher`, which BD-0250.1 (M-P) declares today, so that BD-0250.1 imports them. The channel is BD-0164.2's (M1).
- **P4. `Signature`:** BD-0012.5 declares it ("DESIGN, BD-0135.3's sketch"), while BD-0135.3 and BD-0257.2 name BDX-0012 as its declarer. Pick one.
- **P5. BD-0236.2 (OR3-02):** its `key_files_exact` test and e2e step 1 require GATE-AUTH-6's key set to equal {`isolation`}. That breaks once BD-0262.2 appends `[keys.release-profile-isolation]`. The check should read "the tables whose `filer` is BD-0236.2". Also move the file to the OR3-02 shape.
- **P6. BD-0274 and BD-0215.3 (OR3-02):** move `GATE-YC-PARTNER.toml` and `GATE-SUITE-ONEASUP.toml` to `[keys.*]` tables, each with `filer`. BD-0274's e2e step 7 ("every other key belonging to BD-0252") becomes "every other table has `filer = BD-0252.3`".
- **P7. GATE-EPI-7 exit keys:** BD-0249 calls `m4-exit-ledger` BDX-0019's row, whereas BD-0242, BD-0256 and BD-0263 append their own tables. Under OR3-02 the writer is the filer, so align BD-0249 and BDX-0019.
- **P8. Do exits judge every unfiled kill (OR2-04 consistency)?**
  - KILL-SEC-2 is judged only at M5 and M6, and KILL-SEC-1 only at M6.
  - KILL-AUTH-MATRIX and KILL-CAB-UNIFIED citations at BD-0242 and BD-0249 should match BD-0256 and BD-0263.
  - The operator should say whether every exit cites or judges every "—" kill.
- **P9. CV-13 exception for unordered or conditional reads:**
  - The exits read BD-0254, BD-0255, BD-0311 and (new) BD-0251.1 and BD-0251.3 without edges under ID-54 and spine §9.
  - These are not rule-23 reads, so OR3-03's wording does not cover them literally.
  - Extend OR3-03 to them, or confirm the exception.
- **P10. Quoted owner rows:** BD-0256 and BD-0263 quote WP-67 owner rows that name producer types: `AttributionBasis`, `StudyPlan`, `ManeuverWitness`, `RiskTreatment`, `IndustrialScenarioContract` and `EquipmentSuitability`. The WP-67 filers are direct edges. No edges were added to the type producers. Confirm that CV-13 does not apply to quoted owner rows.
- **P11. Epics and WP beads:** BD-0262, BD-0313, BD-0315, BD-0326 and WP-59 to WP-65 name types that their children produce. Edges were added on the children only.
- **P12. OR3-06, for round 4:** when BD-0402's new gate child exists, BD-0263 takes an edge to it and writes `uses/M6-exit/GATE-GEN-SEAL.md`. BD-0263's risks already say so.
- **P13. BD-0005.1:** consider checking table immutability per filer under OR3-02. BD-0256 and BD-0263 check it in their own e2e steps 12 and 10.
- **P14. Edges this round did not add:** BD-0250.1, BD-0250.4, BD-0251.2 and BD-0258.2 still name some parent-level producers, such as BD-0064, BD-0068, BD-0025 and BD-0044, without direct edges. This is a CV-13 tail for round 4.

Resolved since round 2, so no proposal is needed:
- C-47 is in BD-0342.
- BD-0274 and BD-0215 already name their key files.
- BD-0176, BD-0242 and BD-0249 are already artifact-only.
- BD-0234.5 already uses `test-hooks`. BD-0235.3 and BD-0236.2 should follow OR2-10.
- The BDX-0010 and D-40 rows from round 2 are unchanged by this round and stay open.

## Read and left unchanged (23)

- BD-0250.1, BD-0250.4 and BD-0251.2;
- BD-0257.3 and BD-0258.2;
- BD-0260.2, BD-0260.3, BD-0260.4 and BD-0261;
- BD-0312, BD-0312.1, BD-0312.2, BD-0313, BD-0313.1, BD-0315, BD-0326 and BD-0326.2;
- WP-59, WP-61, WP-62, WP-63, WP-64 and WP-65.

## Size and steady-state signal

Size: **large**. 41 of the 64 beads changed, one child was created and 119 edges were added. Most of the round's work came from rulings issued during it: CV-15 rewrote eight gate e2e sections, OR3-02 reshaped every key file, OR2-04 reworked the exit kill blocks, and CV-13 added the producer edges.

- (a) Material change: **37** (36 existing beads plus the new BD-0256.1).
- (b) Editorial only: **5** (BD-0251, BD-0251.3, BD-0252, BD-0262 and BD-0258.3).
- (c) Read and unchanged: **23**.

Would a fourth round find more than a handful of material defects here? Probably yes, about 5 to 10. Nearly all would be mechanical: the remaining CV-13 parent-level edges (P14), follow-ups to OR3-06 and P5 to P7, and whatever the operator rules on P8 to P10. No open design defects are known in this scope.
