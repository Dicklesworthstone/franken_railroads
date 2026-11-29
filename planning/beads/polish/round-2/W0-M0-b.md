# Polish round 2, scope W0-M0-b (actor `polish-r2-W0-M0-b`)

Scope: 93 issues (`ms:W0` or `ms:M0` × WP-03, WP-04, WP-05, WP-06, WP-10, WP-13, WP-15, WP-33), 32 of them untouched by round 1. Every mutation used `--lock-timeout 30000 --no-auto-flush --actor polish-r2-W0-M0-b`, with one exception: the first `dep add` (see Defects). Each description was piped through `--description-file -` and checked before it was written: the 13 headings in order (not checked for WP epics), no placeholder words and no pointers to `_slice_notes`, `children.json`, the slice notes or `elab/`. From batch 3 on, each update re-read the issue's current text with `br show --json` and refused any change already present, so nothing was applied twice. After every batch, `br dep cycles` reported no cycles. `check_tracker.py --from-db` reported 0 errors through batch 4. From batch 5 on it reports one error, and that error is not in this scope (see Observations).

No plan bead's title or acceptance field was changed, and no epistemic label was upgraded. No RC number was assigned: new refusals use CV-6 wording or the codes already proposed by BDX-0010. BDX-0010's OR1-21 list is left for BD-0014's review process, which BDX-0010 now restates in five steps.

**Scratch (OR2-02).** Batches 1–2 used my own folder `w0m0b/`, created before OR2-02 arrived. After OR2-02 every new scratch file went into `<scratchpad>/r2-W0-M0-b/`. No file in the shared scratchpad root was written or overwritten.

**OR2-01.** Every in-scope mention of the schema crate now reads `frr-net-schema` (re-exported as `frr_net::schema`). The exceptions are BD-0328's title and its first line, which mirrors the title (see Proposals).

## Round size: **large**

The hand-off audit found 15 names that consumers used but no reachable bead declared, or that two beads declared:

- shared scalars;
- cursors and `Bounds`;
- `CivilInstant`;
- lane field types;
- `ClaimRef`;
- `CellId` and `CellCommitRef`;
- `EvidenceCutId`;
- `RefusalCode` for BD-0344;
- `CheckReceiptRef` for BD-0320;
- `DurableDisposition` for frr-store;
- `SrcId`, `LicenceLane`, `Taint` and `PrivateScope`;
- `RefusalBasis`;
- `Sha256` and `SnapshotId`;
- `PolicyRevision`;
- `RecordStamp`.

Fixing them took one new child, four build edges (one with defective metadata) and changes to 67 existing descriptions.

## Children created

| Key | Tracker ID | Labels | Why |
|---|---|---|---|
| BD-0012.5 | frr-877.1.5 | `kind:task, seed:polish, childof:BD-0012, wp:WP-03, ms:M0`, P0 | **frr-core shared ids and scalars.** It declares, each exactly once, the values that consumers named without any reachable declarer:<br>• §27.8 typed ids and digests: `WorldId` … `LatencyModelId`, `Digest`, `ArtifactDigest`, `EstimatorDigest`, `BriefRef`, `SnapshotRef`, `FinalObsContractRef`, `RulePackDigest`, `ActorObjectRef`.<br>• `SchemaId { name, version }`, `PrincipalKind` and `PrincipalRef { id, kind, registry_head }`.<br>• `DeskId`, `BeliefRev` and `WorldGeneration` (no `Default`, no arithmetic), `AccessClass`, `FieldPath`, `IdemKey(Digest)`, `KeyId`, `SigAlg(u16)`, `Signature`, `TokenBudget`, `CardRef`.<br>• `Pin` and `ProviderLaneId` (allocation HYPOTHESIS).<br>• `ClaimId(ContentHash)`, `ClaimRef(ClaimId)`, `EvidenceCutId`, `ScenarioEpochId`, `UnitRef`, `AnchorRef`, `CellId`, `CellCommitRef`.<br>It has 11 tests, each with input, expectation and failure meaning, and 4 mutants (`mut-core-ids-alias`, `mut-core-deskid-reorder`, `mut-core-rev-default`, `mut-core-kind-tag-skip`). Its receipt is `docs/delivery/receipts/BD-0012.5/<date>-ids.json`. |

## Edges added

| From → To | IDs | Type | Purpose |
|---|---|---|---|
| BD-0012.5 → BD-0012.1 | frr-877.1.5 → frr-877.1.1 | blocks (build) | BD-0012.5's references are built over BD-0012.1's `Digest`/`ContentHash` and its opaque-reference and canonical-encoding rules. **Defective metadata**, see Defects. |
| BD-0012.3 → BD-0012.5 | frr-877.1.3 → frr-877.1.5 | blocks (build) | `FxRate.evidence: ClaimRef`; `ClaimRef` is now declared once, in BD-0012.5. |
| BD-0344 → BD-0014 | frr-877.8 → frr-877.3 | blocks (build) | `UnresolvedReason::MissingEvidence(RefusalCode)` uses BD-0014's type; BD-0344 had no path to it. |
| BD-0320 → BD-0019.1 | frr-rlt.7 → frr-lye.1.1 | blocks (build) | `GateUseDecision.selected: Vec<CheckReceiptRef>` (§40.2); BD-0320 had no path to the type's declarer. |

All four are acyclic, M0 → M0 (or within the same milestone), and clean under rule 34: none of them puts a WP-07 parser, BD-0036 or BD-0305 into any protected closure. No CV-5 edge was added to BD-0049; those are the operator's.

## Comments

One comment, on frr-877.1.5. It records the intended metadata of the defective edge.

## Changes by batch

### Batch 1: WP-03 substrate, plus BD-0019.1, BDX-0001, BDX-0010

| Key | ID | Change | Why |
|---|---|---|---|
| BD-0012 | frr-877.1 | <ul><li>Five children listed, with a row for BD-0012.5.</li><li>Removed the `children.json` pointer.</li><li>Every test now states its failure meaning.</li><li>New test 8, `ids::single_definitions`.</li><li>CV-7 receipt and the CV-1 record path.</li><li>Lists BD-0012.5's consumers.</li></ul> | Hand-off audit: declarers; round-1 standard |
| BD-0012.1 | frr-877.1.1 | <ul><li>Declares the lane field types `PartnerId`, `AttributionId`, `PrivateScope` and `SrcId` (pattern checked).</li><li>Moves `YardId` and the shared scalars to BD-0012.5.</li><li>New test 8, `lane::src_id_and_private_scope`.</li><li>Later changes are under batches 3, 4 and 5.</li></ul> | `Taint` named types that no `frr-core` bead declared (BD-0025 put `SrcId` in `frr-src`, above `frr-core`) |
| BD-0012.2 | frr-877.1.2 | <ul><li>Removed the slice-notes pointer (`Ratio` = `Rational`, HYPOTHESIS).</li><li>Failure meanings.</li><li>CV-7.</li></ul> | No pointers |
| BD-0012.3 | frr-877.1.3 | <ul><li>Imports `ClaimRef` from BD-0012.5.</li><li>Failure meanings.</li><li>Mutants `stale-rate` and `mixed-currency-add`.</li><li>CV-7.</li></ul> | Hand-off audit |
| BD-0012.4 | frr-877.1.4 | <ul><li>Names `CrsFault { UnregisteredFrame, UnknownProjection, MissingEpoch, DatumMixWithoutTransform }` (HYPOTHESIS): RC-106 for the datum mix, CV-6 wording for the other variants.</li><li>Failure meanings.</li><li>CV-7.</li></ul> | BD-0014's adapter named a type that had no declarer |
| BD-0013 | frr-877.2 | <ul><li>Removed the split pointer.</li><li>Failure meanings and mutants.</li><li>CV-7.</li></ul> | Round-1 standard |
| BD-0013.1 | frr-877.2.1 | <ul><li>Sole declarer of `SimCursor`, `DeliveryCursor` and `ReleaseStamp`.</li><li>`Bounds<Q>`/`Bound<Q>` in the plan's shape (Closed/Open/Unbounded, replacing the former inclusive shape).</li><li>`DpKey` in its §27.8 shape.</li><li>Tests 7–10: three moved from BD-0019.1, plus `dp_key`.</li><li>Four mutants.</li></ul> | Duplicate declarations, and a shape that contradicted the plan |
| BD-0013.2 | frr-877.2.2 | <ul><li>Round-1 comment folded in.</li><li>Sole declarer of `CivilInstant`.</li><li>CV-6 wording for four `CalendarFault` variants.</li><li>Failure meanings.</li><li>CV-7.</li></ul> | De-duplication |
| BD-0013.3 | frr-877.2.3 | <ul><li>Imports `CellId` and `CellCommitRef` from BD-0012.5.</li><li>Test 8 mutants.</li><li>CV-7.</li></ul> | Hand-off audit |
| BD-0014 | frr-877.3 | <ul><li>Dependencies name each imported type's declarer (BD-0012.1, .3, .4, .5; BD-0013.1 through BD-0013.2).</li><li>New risk: the `CrsFault` adapter arms.</li></ul> | Hand-off audit |
| BD-0015 | frr-877.4 | <ul><li>`StreamSpec.colour: ColourTag`.</li><li>Adds `UsageUnit` and `ColourTag` (HYPOTHESIS).</li><li>Declares `OrdinalLawId` and `QuantizerId`.</li><li>Records the plan erratum.</li><li>Removed the pointers.</li><li>Mutants and CV-7.</li></ul> | Layering: `frr-core` must not name Gauge's `EvidenceColour` |
| BD-0017, BD-0018 | frr-877.6, frr-877.7 | Failure meanings, mutants and CV-7 | Round-1 standard |
| BD-0344 | frr-877.8 | <ul><li>BD-0014 dependency.</li><li>Full house-format E2E: `artifact_step`s under CV-8, CV-11 and CV-4, with `E2E_PLANT=mutant_survives`.</li><li>CV-7.</li></ul> | Untouched in round 1 |
| BD-0019.1 | frr-lye.1.1 | <ul><li>Now declares only `CheckReceiptRef`, `ClaimType`/`PublicLeg` and the mapping table, with a table of the declarers of the other values.</li><li>Tests 4–6 and 9 moved to their declarers.</li><li>`CheckKind` is homed by BD-0320.</li></ul> | De-duplication |
| BDX-0001 | frr-877.12 | `MoneyRegistryBinding` is declared once by BD-0012.3 and shown here for reference | De-duplication |
| BDX-0010 | frr-877.15 | <ul><li>Removed the pointers.</li><li>Collision-check content.</li><li>BD-0014's review process restated in five steps, with review list (a)–(e): OR1-21, OR1-C04, the x3 "registered refusal" phrasings and the `MoneyFault` variants. No numbers assigned.</li><li>Mutants `mut-rc-skip-tombstone` and `mut-rc-exit-any`.</li><li>E2E house format with `E2E_PLANT=drop_row_630`.</li></ul> | Untouched in round 1; scope note |
| WP-03 | frr-877 | <ul><li>BD-0012.5 added to the scope and the bead map, plus rows for BDX-0010, -0001, -0011 and -0012.</li><li>Exit evidence covers fifteen beads, with CV-7 receipts and the CV-1 path of GATE-SUITE-1.</li></ul> | Epic consistency |

### Batch 2: WP-10 harness

| Key | ID | Change |
|---|---|---|
| BD-0047 | frr-rlt.1 | <ul><li>Children named in place of the `children.json` pointer.</li><li>Removed the slice-notes pointer.</li><li>Failure meanings on tests 1–8.</li><li>Mutants `mut-harness-skip-as-executed` and `mut-harness-marker-any-failure`.</li><li>Close evidence: the CV-7 receipt `BD-0047/<date>-integrity_lane.json` (`runner: null`) and the GATE-HARN-1 CV-1 path.</li></ul> |
| BD-0047.1–.4 | frr-rlt.1.1–.4 | <ul><li>Failure meanings on every test.</li><li>Two mutants each.</li><li>CV-7 receipts.</li><li>BD-0047.2: removed the slice-notes pointer (HYPOTHESIS resolved when BD-0019.1 lands).</li><li>BD-0047.2: new test `obligations_reject_unevidenced_status`, required by its acceptance.</li><li>BD-0047.2: its checklist now says eight tests.</li></ul> |
| BD-0048 | frr-rlt.2 | <ul><li>Removed the slice-notes pointer (`null` is allowed; HYPOTHESIS).</li><li>New design bullet: `claim_type` is validated as fixed strings spelling BD-0019.1's variants (string forms HYPOTHESIS), because the validator precedes `frr-core`.</li><li>New test 13, `log_rejects_unknown_claim_type`.</li><li>Three mutants.</li><li>CV-7.</li></ul> |
| BD-0049 | frr-rlt.3 | **Hand-off fix:**<ul><li>New producer form `e2e_artifact_step … [-- <producer>]`. A producer that cannot launch is a `runner_fault` in phase `launch`; one that leaves no object is a `runner_fault` in phase `setup`.</li><li>New `E2E_PLANT` recording rule: the `plant` field in `plan.json` and in the summary.</li></ul>BDX-0002, BD-0320, BD-0344 and BD-0051 rely on both. Also:<ul><li>CV-4 is now binding for every script.</li><li>New tests 11–12.</li><li>Three mutants.</li><li>E2E: a stub `frr` on `PATH` (HYPOTHESIS); the planted run exits 2 and the missing-stub run exits 3.</li><li>CV-7.</li></ul> |
| BD-0050 | frr-rlt.4 | <ul><li>Two slice-notes pointers replaced.</li><li>Failure meanings on all 17 tests.</li><li>Three evaluator mutants.</li><li>E2E: CV-8 artifact steps and CV-4 exits, with the planted run exiting 2.</li><li>CV-7.</li></ul> |
| BD-0051 | frr-rlt.5 | <ul><li>Failure meanings.</li><li>E2E: CV-8, CV-11, CV-4 and `E2E_PLANT=no_activation`.</li><li>KILL-HARN-1 CV-10 paths (judgment filed by BD-0068 at M0).</li><li>CV-7.</li></ul> |
| BD-0293 | frr-rlt.6 | <ul><li>CV-1 record path `docs/delivery/gates/GATE-HARN-1/<date>-week1-harness.md` (replacing the former HYPOTHESIS path).</li><li>`registries/gate_keys/GATE-HARN-1.toml`, with the single key `week1-harness` [INT] in BD-0005.1's schema.</li><li>Consumer use `docs/delivery/uses/BD-0012/GATE-HARN-1.md`; `_repeats.log`; missed-date event `docs/delivery/events/2026-12-07-gate-harn-1-missed.md` (ledger rule 9).</li><li>New test 7, `harn1_record_path_and_key`. In batch 4 its planted path became `gates/gate-harn-1/` (re-checked against BD-0005.1's `ledger/path-shape` rule) and its key case became `ledger/undeclared-key`.</li><li>Mutant `mut-harn1-ignore-defects`.</li><li>CV-7.</li></ul> |
| BD-0320 | frr-rlt.7 | <ul><li>Dependencies: BD-0019.1 [build] (the new edge) and BD-0049 [qualification, ER-E2E].</li><li>Scope item 3 names the CV-1 and CV-10 use and judgment paths.</li><li>Failure meanings on 14 tests.</li><li>Three mutants.</li><li>The E2E section is rewritten in house format: 4 artifact steps, CV-11, CV-4, plants `notrun_as_met` and `overwrite_decision`.</li><li>CV-7.</li></ul> |
| BDX-0002 | frr-rlt.8 | <ul><li>Removed the conversion-note pointers from the anchor and the references.</li><li>Replaced the stale seed-order risk: BD-0001 and BD-0007 are W0 and check_tracker is clean.</li><li>The producer HYPOTHESIS now uses BD-0049's form.</li><li>Failure meanings on 14 tests.</li><li>Two mutants.</li><li>House-format paragraph with plants `plant_passes` and `restored_byte_flip`.</li></ul> |
| WP-10 | frr-rlt | <ul><li>Two slice-notes risk lines replaced.</li><li>GATE-HARN-1 CV-1 path and key.</li><li>Bead map adds BDX-0002 and the new needs of BD-0320 and BD-0051.</li></ul> |

### Batch 3: WP-05 store; OR2-01 in WP-03

| Key | ID | Change | Why |
|---|---|---|---|
| BD-0024 | frr-sjs.1 | <ul><li>`IdemKey` comes from BD-0012.5 (§33.4 calls it `IdempotencyKey`).</li><li>`DurableDisposition` is Cab's (§31.12, BD-0054, `frr-verbs`). The store keeps its canonical bytes beside a store-level `IdemState { InProgress, Committed }` (HYPOTHESIS split).</li><li>Typed ids are named with their declarer.</li><li>Removed the `children.json` pointer.</li><li>CV-7 and CV-11 close evidence.</li></ul> | The text said `frr-core` declares `DurableDisposition`. No `frr-core` bead does, and its `Refused(RcCode)` arm needs BD-0014, which `frr-store` does not reach. |
| BD-0024.1 | frr-sjs.1.1 | <ul><li>`IdemRow { payload, state: IdemState, disposition: Vec<u8>, receipt }`.</li><li>Import list; `BlobRef` declared here as a newtype over `ContentHash` (HYPOTHESIS).</li><li>Removed the slice-notes pointer (the `Fenced` HYPOTHESIS is resolved by BD-0044).</li><li>Dependencies rewritten.</li><li>Test table 1–6 with failure meanings.</li><li>Two mutants.</li><li>CV-7.</li></ul> | Hand-off audit; round-1 standard |
| BD-0024.2 | frr-sjs.1.2 | Test table with failure meanings; mutant mapping; CV-7 | Round-1 standard |
| BD-0024.3 | frr-sjs.1.3 | Failure meanings on all 19 cases and on the self-check; CV-7 | Round-1 standard |
| WP-05 | frr-sjs | Bead-map note on the imports and the `DurableDisposition` bytes; CV-7 exit evidence | Epic consistency |
| BD-0012, BD-0012.1, BD-0012.4, BD-0012.5 | — | `frr-net::schema` becomes `frr-net-schema`, re-exported | OR2-01 |

### Batch 4: WP-04 and WP-06, single declarers

| Key | ID | Change | Why |
|---|---|---|---|
| BD-0012.1 | frr-877.1.1 | <ul><li>`Sha256(pub [u8; 32])`, `SnapshotId(pub Sha256)` and `PolicyRevision { policy: Digest, revision: u32 }` get their plan shapes in `::key` (plan §35.1, lines 19540–19546 and 19913). `LegalCiteRef` stays opaque.</li><li>New test 9, `key::refusal_basis_field_shapes`, including a trybuild case that keeps `Sha256` and `Blake3` apart.</li><li>Downstream consumers listed.</li><li>BDX-0011 no longer adds `YardId`, because BD-0012.5 declares it.</li></ul> | Plan homes them in `frr-core::key` for `RefusalBasis`, but BD-0025's block also declared them in `frr-src`. |
| BD-0013, BD-0013.3 | frr-877.2, frr-877.2.3 | <ul><li>BD-0013.3 declares `RecordStamp { first_known_at: UtcMillis, committed_at: AnchorRef }` (§6.3 shape).</li><li>New test 9, `record_stamp_shape`.</li><li>Dependencies and downstream consumers updated.</li><li>Row added to BD-0013's table.</li></ul> | **No bead declared `RecordStamp`.** BD-0022.1 said it consumes it "from frr-core (BD-0013.3)", and BD-0025 and BD-0327 carry it. Reachability verified. |
| BD-0025 | frr-neo.1 | <ul><li>A declarers paragraph after the verbatim block (the block itself is unchanged).</li><li>The risk line names each outside owner.</li></ul> | De-duplication |
| BD-0025.1 | frr-neo.1.1 | <ul><li>Stops declaring `SrcId`, `Sha256`, `LicenceLane` and `RefusalBasis`; imports them and keeps the source-side rules.</li><li>Dependencies note the closure through which it reaches the declarers.</li><li>Two mutants.</li></ul> | `RefusalBasis` had been declared by both BD-0014 and this bead. |
| BD-0025.2 | frr-neo.1.2 | <ul><li>`SnapshotId` is imported.</li><li>`SnapshotId::compute` becomes `fn snapshot_id(&AcquisitionManifest) -> SnapshotId` in `frr-src` (name HYPOTHESIS), because an inherent method cannot be defined outside `frr-core`.</li><li>Checklist updated.</li></ul> | De-duplication |
| BD-0025.3 | frr-neo.1.3 | <ul><li>Scope item 1: this child owns the lane semantics and the tests. BD-0012.1 declares the lane types and their method bodies.</li><li>BD-0012.1 added to Dependencies.</li><li>New risk on the test overlap.</li></ul> | Before this round, two beads wrote the same module. |
| BD-0028 | frr-neo.4 | <ul><li>Test 1 also enumerates the `::key` types and `RecordStamp`.</li><li>Two mutants.</li></ul> | The frozen list must follow the declarers. |
| BD-0019, WP-04 | frr-lye.1, frr-lye | Gauge wire-value lists now name the one declarer of each value. BD-0019 gains a mutant. | They still said BD-0019.1 declares them all. |
| BD-0019.1 | frr-lye.1.1 | Two mutants | Round-1 standard |
| BD-0023, BD-0026 | frr-lye.5, frr-neo.2 | Removed the slice-notes pointers; the HYPOTHESIS labels are kept. | No pointers |
| BD-0021, BD-0022 | frr-lye.3, frr-lye.4 | Failure meanings on the parent-level cases; the mutants are attributed to the children, and BD-0021 adds one. | Round-1 standard |
| BD-0025.4, BD-0027, BD-0029.1, BD-0029.4, BD-0031, BDX-0019 | frr-neo.1.4, frr-neo.3, frr-neo.5.1, frr-neo.5.4, frr-neo.7, frr-lye.11 | Two named mutants each, mapped to their tests | Round-1 standard |
| BD-0293 | frr-rlt.6 | <ul><li>Test 7's planted paths re-checked against BD-0005.1.</li><li>The gate-key file named in BD-0005.1's schema.</li></ul> | Re-read BD-0005's current layout, as the coordinator required |

### Batch 5: WP-13, WP-15 and WP-33; OR2-01

| Key | ID | Change |
|---|---|---|
| WP-15, BD-0068, BD-0328, BD-0065.1 | frr-x0j, frr-gie.1, frr-x0j.10, frr-x0j.1.1 | `frr-net-schema` (OR2-01). BD-0328 has a risk note about its title. |
| BD-0065 | frr-x0j.1 | Ruling CX-x2-33 folded in (BDX-0023's `binning_projection` drops `lambda0`, `theta` and `q`); planted run `E2E_PLANT=truth_accessor` |
| BD-0065.1 | frr-x0j.1.1 | Mutants `mut-seal-truth-accessor` and `mut-seal-skip-hazard` |
| BD-0066, BD-0067, BD-0060 | frr-x0j.2, frr-x0j.3, frr-vw6.1 | Planted runs (`accept_tampered_graph`, `accept_substitution`, `forge_status`), each exiting 2; BD-0066 also gains two mutants |
| BD-0061, BD-0328.1, BD-0347 | frr-vw6.2, frr-x0j.10.1, frr-877.11 | Two mutants each |
| BD-0068 | frr-gie.1 | <ul><li>Failure meanings on tests 1–17.</li><li>Two mutants.</li><li>Planted run `E2E_PLANT=undeclared_key`: exits 2 at step 8, and step 9 must not record `Met`.</li></ul> |
| WP-06, WP-13, WP-15, WP-33 | frr-neo, frr-vw6, frr-x0j, frr-gie | Exit-evidence line covering CV-7, CV-11, CV-1 and CV-9 (WP-04 already had one) |

### Already folded (checked, no change)

The comment rulings CA-001 (BD-0027), CX-x1-01 (BD-0346), CX-x1-02 (BD-0347), CX-x1-06 (BD-0031), CX-x1-07 and CX-x3-97 (BD-0068), CX-x1-44 (BD-0030), CX-x1-48 (WP-06), CX-x3-01…06 (BD-0019.2, BD-0019.3, BD-0019.4, BD-0020, BD-0021.1, BD-0022), CX-x3-78 (BDX-0001), CX-x3-95 and CX-x3-96 (BD-0021.2, BD-0021) are all already present in their descriptions. Only CX-x2-33 (BD-0065) was missing, and it is now folded in.

## Proposals (operator; no action taken)

**Defects**
1. **Edge metadata.** The edge frr-877.1.5 → frr-877.1.1 was created with metadata `{"plan":"x"}`, and without `--actor`, so `created_by` is `jemanuel`. It was a command error. Agents cannot remove edges, so please rewrite the metadata to `{"plan":"polish round 2","purpose":"build","why":"BD-0012.5 declares its references and typed ids over BD-0012.1 Digest/ContentHash and follows its opaque-reference and canonical-encoding rules"}`. The same text is in a comment on frr-877.1.5.

**Cross-scope fixes (other agents' issues)**

2. **BD-0327 (W0-M0-a).**
   - Cite BD-0013.3 for `RecordStamp`. The `frr-core::time` home it already cites is correct; this corrects my own earlier note.
   - Cite BD-0012.5 for `EvidenceCutId`.
3. **BD-0274.** It uses `EvidenceCutId` without reaching `frr-core`'s declarer. It needs an import, or an edge to BD-0012.5 if it is not already reached through another bead.
4. **BD-0052.** Its `TokenBudget` should import BD-0012.5's instead of declaring its own. OR1-C04's verbs belong to BD-0052.
5. **BD-0054.**
   - `DurableDisposition` stays in `frr-verbs`.
   - BD-0054 should state that its canonical encoding is what `frr-store` keeps in `IdemRow.disposition` (BD-0024.1).
   - It should key rows with `frr-core::IdemKey`.
6. **BDX-0011 (M1).** It should import `YardId` from BD-0012.5 rather than add it to `::key`. BD-0012.1 already says so.
7. **BD-0250 and BD-0250.2.** Their `PolicyRevision` block should say it is declared in `frr-core::key` by BD-0012.1 and shown for reference.
8. **BD-0126.1.** The homes of `Pin` and `ProviderLaneId` in BD-0012.5 are an allocation HYPOTHESIS; the plan's I5 paragraph does not list them. Please confirm or move them.
9. **BD-0022 (WP-04).** This one is in scope and was checked: it already says it consumes `RecordStamp` from BD-0013.3, which is now true. No action is needed.

**Titles (operator only)**

10. **BD-0019.1.** The title still lists `EvidenceCutId`, `CivilInstant`, `SimCursor`, `DeliveryCursor`, `ReleaseStamp` and the `::lane` shapes, which it no longer declares. Suggested title: "frr-core Gauge wire values: `CheckReceiptRef`, `ClaimType` wire enum and the CheckKind mapping".
11. **BD-0328.** The title writes `frr-net::schema`; under OR2-01 the crate is `frr-net-schema`. The title stays true as a module path.
12. **BDX-0019.** The acceptance field writes `gate-epi-7` (lower case). Please normalize it to the CV-1 spelling `GATE-EPI-7` (repeated from round 1).

**Plan errata**

13. **`StreamSpec` colour.** It names Gauge's `EvidenceColour` inside `frr-core`. BD-0015 now uses `ColourTag` (HYPOTHESIS).
14. **BD-0344 "rule-35".** The erratum is already recorded in that bead.

**Refusal reviews (through BD-0014's process, no numbers here)**

15. The codes for the `CalendarFault` variants (BD-0013.2) and the `CrsFault` variants (BD-0012.4), alongside BDX-0010's review list (a)–(e).

**Merges and edge removals**

16. **No merges proposed.** BD-0012.1's `lane::taint_join_props` and BD-0025.3's tests 1–3 overlap on purpose: one is the declarer's regression check, the other is PO-SRC-2 evidence.
17. **No edge removals proposed.**

## Observations

- After batch 4, `check_tracker` reports `ERROR frr:BD-0365.1: blocking edge to frr-hxt.5.3 has no origin metadata`. The issue is frr-hxt.8.1, an M2 kernel bead created by `elab-F-kernel`. It is outside this scope and was not touched.
- Scanner flags that are deliberately left as they are:
  - BD-0065.1, .2 and .3 point their E2E to the parent's `e2e/gen_truth_mirror.sh`, which now has a planted run.
  - BD-0060, BD-0328, BD-0328.1, BD-0346 and BDX-0001 file no gate themselves (BD-0062, BD-0330, BD-0348 and BD-0347 do), so they need no CV-1 record path.
