# Polish round 3: M1-b

Scope: 78 issues, `ms:M1`, in WP-04, WP-08, WP-22, WP-25, WP-27 and WP-28 (`_partition.json`), plus one child created this round (BD-0111.7). Round size: 79.
Actor: `polish-r3-M1-b`. Every mutation ran with `--lock-timeout 30000 --no-auto-flush`. Description updates used `--if-unchanged <updated_at>` on a fresh read of the issue.
After each batch: `br dep cycles` found no cycles, and `check_tracker.py --from-db` reported 0 errors and 0 warnings (final run: 1,074 issues). A rule-34 check confirmed that the closures of BD-0331, BD-0332, BD-0328, BD-0329, BD-0330 and BD-0082 still exclude BD-0036, BD-0305, BD-0161 and BD-0163.

## Counts

| Item | Count |
|---|---|
| Descriptions revised | 35 |
| Children created | 1 (BD-0111.7, frr-u6r.7.7) |
| Blocking edges added | 26, all with `{"plan":"polish round 3","purpose":…,"why":…}` metadata (plus the parent-child edge from `--parent`) |
| Comments added | 3 (BD-0111, BD-0071, BD-0111.3) |
| Plan-bead titles or `acceptance_criteria` changed | 0 |
| Child or BDX acceptance fields changed | 0 |

## Changes by bead

Classes: **M** is material (a defect fixed, a missing contract, test or edge added, or a wrong name, path or code corrected). **E** is editorial only.

### Batch 1: OR2-01, OR2-16, OR2-18 and the digest rows C-23 to C-25 and C-28

| Bead | Class | Change |
|---|---|---|
| BD-0108.1 | M | Changed `UnitWorkWindow.source` from `MowRef` to `WindowId` (OR2-18; the alias is withdrawn). States that `UnitRestriction` and `UnitWorkWindow` are declared only here (OR2-16). Adds an OR2-01 crate-edge bullet naming `frr-net-schema` for BD-0327 (C-23) and a direct BD-0019.2 bullet for `EvidenceColour` (CV-13). Names BD-0111.5 downstream. Adds test `restriction_and_window_types_single_home`, a checkbox and a risk. |
| BD-0108.2 | M | Adds the OR2-01 sentence on BD-0327 and a BD-0086 dependency bullet for `delayed_entry.json` (A-05; the edge was already present). Adds test `delayed_entry_vectors_match_micro_reference` (C-25) with mutant `kernel-bound-from-grant`, a checkbox and a risk. |
| BD-0108 | E | Adds the OR2-01 sentence. |
| BD-0111.5 | M | Replaces the redeclared `UnitRestriction` block with an import from BD-0108.1 and a field-by-field fill list (OR2-16, CV-14). Adds a direct BD-0108.1 bullet and states `WindowId`. Adds test `rows_use_authority_type`. |
| BD-0111.4 | M | The per-step recheck now calls BD-0350's `frr_yard::maneuver::check_step(witness, i, truth)`, quoting its signature (C-28). Adds direct BD-0350 and BD-0352 bullets and test `recheck_calls_check_step_per_step`. |
| BD-0117 | M | Adds an OR2-01 paragraph, so the kernel depends only on `frr-net-schema`. Adds a planted `frr-kernel → frr-net` edge. Rewrites tests 14–15 over `cargo metadata`, with `TypeId` equality against `frr_net_schema` (C-24). Marks the old `frr-net` risk as resolved by OR2-01. Adds direct bullets for BDX-0011, BD-0327, BD-0058 [qualification] and BD-0095. |
| WP-22 | E | Adds the OR2-01 sentence on the WP-08 line. |
| BD-0114 | M | Fixture 14 builds `ControlState` from `frr-net-schema`, with a direct BD-0327 edge. |
| BD-0305 | M | Adds the OR2-01 sentence on its BD-0327 bullet. Test 13 now checks `TypeId` equality with `frr_net_schema::ProfileDigest`. |
| BDX-0022 | M | BD-0327 gets its own bullet and a direct edge (CV-13). Before, it was reached only through BD-0305. |

### BD-0111.7 (new) and the BD-0111 family

- **BD-0111.7** (frr-u6r.7.7), new, M. It enforces GATE-INF-RULES' fail consequence under OR2-15 (F-07). It is a guard at sealed world load in `frr-kernel`, modelled on BD-0221.1, built from these parts:
  - **Basis:** `InfraBasis`, either `Synthetic`, `Fieldbook` or `Unlabelled`.
  - **Standing:** `InfraStanding`, mapped by the caller from BD-0320's `GateUseDecision.verdict`. Only `Pass` gives `Admitted`.
  - **Guard:** `admit_infra` refuses before the first event and leaves no state. Synthetic infrastructure always loads.
  - **Refusal:** it gets no RC number (CV-6 wording, HYPOTHESIS).
  - **Tests:** ten unit tests, four mutants, and the 6-step artifact-only e2e `e2e/kernel_infra_admission.sh`.
  - **Labels:** `kind:task,seed:polish,childof:BD-0111,wp:WP-22,ms:M1,ruling:OR2-15`, with external ref `frr:BD-0111.7`.
  - **Edges:** → BD-0111.1 [build] and → BD-0320 [contract]. It deliberately has no edge to BD-0163, because rule 34 forbids one: BD-0111 lies in BD-0331's closure, and BD-0163's closure holds BD-0036 and BD-0305.
  - **Owner:** the focus file asks which bead admits Train Sheet record runs. It is BD-0111.1's sealed world load, which is in this scope, so the child was created here.
- **BD-0111** (M):
  - lists BD-0111.7 among the children;
  - registers its own GATE-EPI-1 use at `docs/delivery/uses/BD-0111/GATE-EPI-1.md`, covering all eight keys with required outcome `Pass` (CV-1);
  - updates the list of child-level producers, the acceptance checklist and the close evidence.
- **BD-0111.6** (M): step 2 ran `frr world new` twice in one `cab_step`. It is split into steps 2 (RC-525) and 3 (code 540), following OR1-C02, and the denominator goes from 10 to 11. Adds test `one_invocation_per_cab_step` and a list of the step numbers other beads cite.
- **BD-0111.1** (M): its e2e note claimed the script checks code 541, but the script never does. The note now says 541 is covered by its unit tests, and points to steps 1–3.
- **BD-0110, BD-0111.3, BDX-0023** (E): step numbers updated after the split (4 and 11; 10; 6, 8 and 11).
- **BD-0111.3** (M, batch 7): under OR2-16 and CV-14, the seven brake types are no longer redeclared in `frr-kernel`. Six now come from `frr_yard` (BD-0100.2, the single declarer) and `ConsistRevision` from `frr_core::time` (BD-0013.1). Adds a direct BD-0100.2 edge and test `brake_types_imported_not_redeclared`.

### Gate beads: CV-9 key files (OR2-09), CV-15 artifact-only e2e and CV-13 BD-0005 edges

Every gate bead in scope now commits and names its `registries/gate_keys/<GATE-ID>.toml`, from BD-0005's `gate-keys.toml` template, with exactly its declared keys. Each one adds a key-file unit test with a stripped-file negative, then key-file steps and a BD-0005.1 ledger-check step (`cargo xtask registry-check docs/delivery`, report `target/ledger-check/report.json`) to an e2e that is artifact-only. None of these e2e scripts is "Not applicable" any more. Each bead gains a direct BD-0005 [contract] edge. BD-0091's text was the model.

| Bead | Class | Key files | E2E |
|---|---|---|---|
| BD-0119 | M | creates `GATE-KERN-3.toml` (`m1-causality`) | new `e2e/kernel_gate_kern3_record.sh`, 6 steps (was "Not applicable") |
| BD-0120 | M | appends `m1-floor` to BD-0059's `GATE-KERN-1.toml`; creates `GATE-KERN-2` (`m1-d0`), `GATE-KERN-4` (`m1-safety-progress`), `GATE-DET-REPLAY` (`m1-replay`) and `KILL-KERN-D0` (`m1-kill-kern-d0`); fixes C-32 | new `e2e/kernel_m1_gates_record.sh`, 12 steps; CV-7 receipts in Close evidence; edge → BD-0059 |
| BD-0121 | M | creates `GATE-CREW-2.toml` (`m1-hos`); appends `m1-hos-predicate` to BD-0091's `GATE-REG-3.toml` | new `e2e/kernel_gate_crew2_reg3_record.sh`, 8 steps |
| BD-0139 | M | creates `GATE-ARENA-2.toml` (`fixtures`); BD-0227 appends its family-part keys | new `e2e/arena_gate_arena2_record.sh`, 7 steps |
| BD-0152 | M | creates `GATE-DEC-1.toml` (`voi-buy-rule`) | steps 3–5 replace a non-existent "`tools/plan-check` gate-ledger lint" with BD-0005.1's ledger check plus a planted `voi-buyrule` (`undeclared_keys == 1`); denominator 4 → 5 |
| BD-0071 | M | creates `GATE-EPI-1.toml` (8 keys) and `KILL-EPI-1.toml` (`m1-check`) | step 10 was a `cab_step` running `frr doctor`, which CV-15 forbids; it is now an `artifact_step` running BD-0320's evaluator over a fixture-ledger copy with two uses shaped like the consumers'; steps 11–14 are new; denominator 10 → 14; test 5 no longer names `frr doctor`; test 9 is new; edge → BD-0320 |
| BD-0079 | M | creates key files for GATE-NET-BUILD, -PARTY, -PT, -BORDER and -LIN and for KILL-NET-1; the per-release hook appends `narn-<release-id>`, and BD-0238 adds `m3-mf16-refresh` at M3 | the old step 5 covered two objects and is split; old step 8 read the plan-check report for an audit-draw refusal, which that report cannot detect, so it now runs the record writer on a planted PT receipt; key-file, ledger-check and planted-negative steps added; denominator 8 → 17; edge → BD-0003.7 for the rule-10 report in step 7 |

Further fixes in the same batch:
- BD-0071 no longer writes `uses/BD-0111/GATE-EPI-1.md` or `uses/M1-exit/GATE-EPI-1.md`. Consumers write their own uses, and BD-0176's text already claims every `uses/M1-exit/<GATE-ID>.md`.
- BD-0079 named BD-0176's use path as `uses/BD-0176/…`. It is now `uses/M1-exit/<GATE-ID>.md`.
- BD-0079's GATE-NET-BUILD file names are written out in full.
- BD-0120 no longer claims to build `xtask gate-record`, which BD-0059 already uses at M0. It adds its verdict rules to the shared tool (see proposal P1).

### Batch 6: digest rows C-26, C-27, C-29, C-30 and C-31, and CV-14 on `GateUseDecision`

| Bead | Class | Change |
|---|---|---|
| BD-0135.4 | M | **C-26.** F-02's `ArtifactManifest` holds 12 `PolicyEntry`s in the `default_heuristics` desk order, each `build` being a `DH-*@1` digest from BD-0126.2. BDX-0030.1's F-01 mapping for the masked mini is adopted as a DESIGN reading (HYPOTHESIS until the §28.6 owner confirms), keeping one F-01 artifact for every task. Tests 11 and 12 are new, with mutant `f02-desk-order-swapped`. Adds edges → BD-0126.1 and → BD-0126.2. |
| BD-0136 | M | **C-27.** The value-spec consumer is now BDX-0030, not BD-0169.1. |
| BD-0147.1 | M | **C-29.** Confirms BD-0354.3's `Settled` → per-firm `CashMoved` and `CashApplied` mapping as consistent with the contract (DESIGN reading, HYPOTHESIS). Adds known-answer test 16, `settled_payment_two_sided`, and names BD-0354.3 as a consumer. |
| BD-0334 | M | **C-30.** Each of tests 1–15 and the determinism test now has a failure meaning. |
| BD-0343 | M | **C-31.** Campaign sizing is BD-0227.4, not BD-0227.1. **C-30:** failure meanings for tests 1–16. |
| BD-0138.1 | M | **C-30.** Failure meanings for tests 1–18. |
| BD-0138.3 | M | **C-30.** Failure meanings for tests 1–14. |
| BD-0069 | M | **CV-14.** `GateUseDecision` is labelled as BD-0320's declaration, shown for reference; the `FixtureGateUse` mirror copies it field for field. Adds edge → BD-0320 and a risk (see proposal P2). |

### Batch 7: CV-14 reference-copy labels (editorial)

| Bead | Change |
|---|---|
| BD-0105 | Adds `pub use frr_core::{time::{EventKey, Phase}, key::{EntityKey, EntityKind}}`. The four `frr-core` blocks are now marked as reference copies of BD-0012.1 and BD-0013.1, whose fields they match. `Frontier` is marked as this bead's. |
| BD-0107 | `Handler` and `Frontier` are marked as BD-0105's. This bead declares `EventKind`. |
| BD-0111.2 | `YardInputs` and `CarFacts` are marked as BD-0100.1's. |
| BD-0116 | `DrawKey` and `draw_u32` are marked as BD-0015's. |

BD-0071 also labels `GateReceipt` as BD-0320's declaration (it is already counted under M above).

## Edges added (26)

| Dependent → producer | Purpose | Why |
|---|---|---|
| BD-0111.5 → BD-0108.1 | contract | OR2-16: imports `UnitRestriction` and `UnitWorkWindow` |
| BD-0111.4 → BD-0350 | contract | calls `check_step` (C-28) |
| BD-0111.4 → BD-0352 | contract | `EquipmentRouteCompatibility` recheck |
| BD-0117 → BD-0327 | contract | OR2-01: `frr-net-schema` |
| BD-0117 → BDX-0011 | contract | CX-x2-07 owners |
| BD-0117 → BD-0058 | qualification | `xtask check-kernel-closure` |
| BD-0117 → BD-0095 | contract | D9 §35.2 closure rule |
| BD-0108.1 → BD-0019.2 | contract | `EvidenceColour` |
| BD-0114 → BD-0327 | contract | fixture 14 `ControlState` |
| BDX-0022 → BD-0327 | contract | `RailProfile` and `ProfileDigest` |
| BD-0111.7 → BD-0111.1 | build | load path |
| BD-0111.7 → BD-0320 | contract | `GateUseDecision` |
| BD-0119, BD-0120, BD-0121, BD-0139, BD-0152, BD-0071, BD-0079 → BD-0005 | contract (7 edges) | CV-9 key files and the ledger check |
| BD-0120 → BD-0059 | contract | `GATE-KERN-1.toml` and `xtask gate-record` |
| BD-0071 → BD-0320 | contract | evaluator in e2e step 10 and test 5 |
| BD-0079 → BD-0003.7 | contract | plan-check rule-10 report |
| BD-0135.4 → BD-0126.1 | contract | `ArtifactManifest` and `PolicyEntry` |
| BD-0135.4 → BD-0126.2 | contract | `DH-*@1` digests |
| BD-0069 → BD-0320 | contract | `GateUseDecision` single declarer |
| BD-0111.3 → BD-0100.2 | contract | OR2-16 brake types |

Each edge was checked before it was added: the producer does not reach the consumer, the producer's milestone is the same as or earlier than the consumer's, and rule 34 still holds.

## Proposals (outside this scope, or for the operator)

- **P1. `xtask gate-record` has no M0 owner.** BD-0059 (M0), BD-0120 (M1) and BD-0184 all use it, and BD-0120 used to claim it built the tool. Proposal: home it at M0, either in BD-0059 (its first user) or in BD-0005.1 (beside the ledger check). BD-0120 then adds only its own verdict rules.
- **P2. `GateUseDecision` and `ResolvedCheck` are declared in three places.** BD-0320 declares `GateUseDecision` (`frr-harness::exit`, M0), BD-0069 restates it with the `FixtureGateUse` mirror, and BD-0319 (WP-09) restates both it and `ResolvedCheck`. Proposal: move the type to one home below `frr-claim` and `frr-harness`, for example `frr-core` beside BD-0019.1, so the mirror can go. Until then, BD-0319 should label its copy as BD-0320's.
- **P3. Edge metadata on BD-0108.1 → BD-0103 still says "UnitWorkWindow.source a MowRef".** OR2-18 makes it `WindowId`. Agents may not run `dep remove`, so the operator should fix this metadata.
- **P4. CV-13 and foundation types.** Should consumers add direct edges to `frr-core` foundation declarers, such as BD-0012.1 (`EntityKey`), BD-0013.1 (`EventKey`, `ConsistRevision`) and BD-0015 (`DrawKey`)? This round names them as reached through the closure and adds no edges.
- **P5. The BD-0005.1 key-file schema has no per-key filer.** Several gates have more than one filer: GATE-KERN-1 (BD-0059, BD-0120), GATE-REG-3 (BD-0091, BD-0121, BD-0232), GATE-ARENA-2 (BD-0139, BD-0227) and GATE-NET-BORDER (BD-0079, BD-0238). Proposal: an optional `[[key]].added_by` field, so that an append can be checked against its own bead and `declared_by` stays the file's creator.
- **P6. Two declarations named `RestrictionCause`.** BD-0103 (`frr-mow`) and BD-0221.1 declare different types under this name. One should be renamed, or each consumer should name its crate path.
- **P7. Cab wiring for BD-0111.7 (WP-31).** `frr world new` must build `InfraStanding` from BD-0320's decision for the run's registered GATE-INF-RULES use. Until then the harness is the only caller.
- **P8. Infrastructure provenance field.** BD-0328's `NetworkRealization` table schema should name a per-table provenance field (synthetic card or Fieldbook ensemble) that BD-0111.7's `InfraBasis` reads. BD-0066 and BD-0082.1 fill it for Roadbed-derived worlds.
- **P9. BD-0163 (WP-30) still says "No bead in this subset owns the Train Sheet admission check".** It should name BD-0111.7 as the enforcement point, with a text reference only and no edge, because of rule 34.
- **P10. BD-0382 and BD-0382.2 (M4) redeclare BD-0112's `Intervention`, `InjectAt` and `InterventionBody`, adding a `Mechanism` variant.** Under CV-14 they should extend BD-0112's enum through a reviewed change, not redeclare it.
- **P11. Many CV-14 copies still touch this scope, most marked "reproduced verbatim; do not alter here".** The operator should rule whether such a copy counts as a declaration. Proposal: every copy names its declaring bead and crate, as `ComputeLedger` already does in BD-0135.3 ("owned by frr-gym::task"). Pairs found by scanning every rust block:
  - BD-0135.3 against BD-0171, BD-0225.4, BD-0226.3 and BD-0400: `Receipt`, `QualificationSummary`, `QualDecision`, `DispositionCounts`, `AuditFlag`, `DClassRecord`, `ValueEstimate`, `Verdict` and `ExecutionManifest`;
  - BD-0135.2 against BD-0171 and BD-0267.1: `Requirement`, `RequirementOutcome` and `RequirementVerdict`;
  - `OwnerRule` in BD-0135.2, BD-0169.1 and BDX-0030;
  - `TerminalSpec` and `ValueSpec` in BD-0136, BDX-0030 and BD-0267.1;
  - `ComputeLedger` in BD-0170.1 and BD-0171;
  - `ExposureRecord` and `ExposureCoverage` in BD-0135.6 and BDX-0023;
  - `ExposureBasis` in BD-0342 and BDX-0023;
  - `FamilyBasis` in BD-0147.3, BD-0378 and BD-0378.1;
  - `InformationOption` and `VoiStatus` in BD-0150 and BD-0200.3;
  - `GateReceipt` in BD-0175 and BD-0292.

  This round did not settle the in-scope halves (BD-0135.2, BD-0135.3, BD-0135.6, BD-0136, BD-0147.3, BD-0150 and BDX-0023).
- **P12. BD-0176 is now the only writer of `uses/M1-exit/GATE-EPI-1.md`.** Its exit-set table should keep a GATE-EPI-1 row, because BD-0071 no longer writes that file.
- **P13. BD-0354.3 (M5)** can cite BD-0147.1's test 16 as the known answer for its `Settled` mapping.

## Follow-up after OR3-01 to OR3-03 (resumed by the coordinator)

- **OR3-02 (CV-9) applied to all seven gate beads:** BD-0071, BD-0079, BD-0119, BD-0120, BD-0121, BD-0139 and BD-0152. The shape now matches BD-0005.1's current schema:
  - every key file holds `gate` and `owner_row`, then one `[keys.<check-key>]` table per key with `filer = "<bead key>"`, `kind`, `criterion` and `since`; `declared_by` and `[[key]]` are gone;
  - the first filer creates the file, and later filers append their own tables and never edit another filer's. This covers GATE-KERN-1 (BD-0059, then BD-0120), GATE-REG-3 (BD-0091, then BD-0121, then BD-0232), GATE-ARENA-2 (BD-0139, then BD-0227) and GATE-NET-BORDER (BD-0079, then BD-0238). GATE-NET-LIN's hook appends one table per release;
  - every record's front matter carries `filer`;
  - every key-file unit test adds a re-attributed record that must fail `ledger/wrong-filer`;
  - every ledger-check predicate now requires `undeclared_keys`, `wrong_filers` and `key_table_mutations` to be 0;
  - every e2e gains a planted wrong-filer step, which uses the other filer wherever a gate has two. New denominators: BD-0119 7, BD-0120 13, BD-0121 9, BD-0139 8, BD-0152 6, BD-0071 15 and BD-0079 18.
- **OR3-03 (CV-13) check on the 26 new edges:** none needs removal. The dated decision filers under §44.4 rule 23 are BD-0011, BD-0035, BD-0274, BD-0275, BD-0292 and BD-0293 (BD-0003.8's known answers), and none of them is a dependent of any of the 26 edges. The one rule-34 omission, BD-0111.7 to BD-0163, was never added. BD-0111.7's text now cites OR3-03 instead of calling it a proposal.
- **OR3-01 (CV-14 quotes):** the reference-copy labels added in batch 7 (BD-0105, BD-0107, BD-0111.2, BD-0116, BD-0069 and BD-0071) already follow it. This narrows proposal P11 to unmarked copies and drifted quotes.
- **Checks:** after each batch, `br dep cycles` found no cycles and `check_tracker.py --from-db` reported 0 errors and 0 warnings on 1,075 issues.
- **Counts after the follow-up:** 36 descriptions revised in total (the same 35 beads plus BD-0111.7). Edges are unchanged at 26, and comments at 3.

## Steady-state signal

- (a) **28** beads with a material change: BD-0069, BD-0071, BD-0079, BD-0108.1, BD-0108.2, BD-0111, BD-0111.1, BD-0111.3, BD-0111.4, BD-0111.5, BD-0111.6, BD-0111.7 (new), BD-0114, BD-0117, BD-0119, BD-0120, BD-0121, BD-0135.4, BD-0136, BD-0138.1, BD-0138.3, BD-0139, BD-0147.1, BD-0152, BD-0305, BD-0334, BD-0343, BDX-0022.
- (b) **8** beads with editorial changes only: BD-0105, BD-0107, BD-0108, BD-0110, BD-0111.2, BD-0116, BDX-0023, WP-22.
- (c) **43** beads read and left unchanged. They were checked by targeted scans (gate e2e, multi-verb `cab_step`, summary `bead` fields, `reruns`, duplicate type blocks, OR2-01 names), not all re-read in full. Most of the remaining risk sits in WP-27 and WP-28 (BD-0147.2 to BD-0151, BD-0338, BD-0340 and BD-0341) and in BD-0075 to BD-0078.

**Judgment:** yes, a fourth round here would probably find more than a handful of material defects, about 5 to 10. Most would be CV-14 duplicates in the arena, ledger and decision beads (P11), which this round listed but did not settle. The rest would be in the 43 beads that were scanned but not fully re-read. The gate, kernel and OR2 items are now consistent.
