# Polish round 4 — scope W0-M0-a

Actor `polish-r4-W0-M0-a`. Scope: 95 issues (WP-01, 02, 07, 08, 09, 11, 12, 14; milestones W0 and M0). Every mutation used `--lock-timeout 30000 --no-auto-flush`. After each batch, `br dep cycles` found no cycle and `check_tracker.py . --from-db` reported 0 errors and 0 warnings; the last run checked 1077 issues, because another scope created one issue during the round. No plan bead's title or `acceptance_criteria` was changed. BD-0005.1's acceptance was corrected under OR1-22, because it is a child. No epistemic label was lost; the label drops in this round are listed under "Label drops". No RC number was invented.

## Round size

- 33 beads updated: 25 material and 8 editorial.
- 17 edges added. No edge removed, no bead created, no status changed.
- 18 more beads read in full and left unchanged.
- The other 44 beads in scope were covered only by the scans listed under "Coverage". They were not read in full this round (see "Steady-state signal").

## Changes

Key (tracker id): what changed, and why.

### Assigned digest rows and operator rulings

- **BD-0005 (frr-6sf.5)**
  - C-01 and OR4-03: the `GateReceipt` block is now a marked quote of BD-0320's declaration in `frr-harness::exit`. The bead owns the front-matter form, not the Rust types. C-01 also drops the stray "(r5)" from the `scope` comment.
  - OR4-06: the exit review declares and files `[keys.m<n>-exit-kill-judgment]` with `filer`. There is no implicit key. The exit reviews are named downstream.
- **BD-0005.1 (frr-6sf.5.1)**
  - OR4-06: the implicit-key and presence-only exceptions are dropped, and case 6 is restated.
  - The child's `acceptance_criteria` was corrected to match (OR1-22).
- **BD-0045 (frr-wiw.3)**
  - OR4-03: `HostAllocation` is imported from BD-0320 as a marked quote, with a direct edge; the crate direction was checked.
  - C-116: `artifact_step` records are in BD-0048's shape.
  - Late in the round, BD-0278.4 and BD-0260.5 were added downstream.
- **BD-0059 (frr-0ln.3)**
  - C-04: every rule registrant of `xtask gate-record` is named, and the stale BD-0184 risk is corrected.
  - Late in the round, M1-d and M1-c added edges from BD-0099 and BDX-0007, so both were added to the registrant list.
- **BD-0327 (frr-ur0.15)**
  - C-05: `TopologyLineage::Generated { grammar, parameters }` and `ProjectedMeso { meso_receipt }`, with case 15.
  - OR3-05 (C-06): dependency kinds in the crate-closure checks (case 13, e2e step 2).
  - OR4-03: `InterchangeId`'s declarer. This bead names no `Signature`, `SigAlg` or `KeyId`, so the `Signature` part of OR4-03 does not apply to it.
- **BD-0333.3 (frr-6sf.7.3)**, OR3-05: the check reads normal and build dependencies only; dev-dependencies are excluded, and tests read parser output from committed fixtures. Case 18's build-dependency input now fails. New case 20 and two mutants.
- **BD-0052 (frr-98u.1)**
  - OR4-07 (D-05): `src.kills.evaluate` is not registered; test 18.
  - C-15: the consolidation-map column is refreshed.
  - D-01: `run.batch --replay <run manifest@digest>`.
  - D-02: the users of `world.new --mechanism`.
  - D-06: no Dispatcher verbs are invented for BD-0196.
  - C-116: the artifact-step record shape.
  - The scan of every bead's `frr` invocations found `session.renew` (BD-0164) and `eval.compare --attribution` (BD-0390.2); both were added as owner-proposed rows.
  - C-08 follow-through: `Mode` and `Target` are imported from BD-0012.5, where W0-M0-b applied C-08. The deps line and the risk say "Settled", and two HYPOTHESIS labels were dropped because the question is resolved.
  - Note: the digest assigned the BD-0052 D rows to W0-M0-b, but the partition puts BD-0052 in this scope, so this scope applied them.
- **BD-0032.1 (frr-880.1.1)**, C-03
  - `BlobStore` and `BlobRef` are declared by BD-0024.1 in `frr-store`, and BD-0025.2 imports them. The quote comment names both declarers.
  - `BlobStore` was removed from the BD-0025.2 deps line, and a BD-0024.1 deps line was added.
  - Test 13 asserts that `frr_ingest::BlobStore` is `frr_store`'s trait.
  - Edge to BD-0024.1.
- **BD-0032 (frr-880.1)**, C-03: the shared-contract-types paragraph is corrected and marked as a quote (OR3-01). The parent takes no edge; its child holds the CV-13 edge.
- **BD-0053 (frr-98u.2)**
  - C-116: step 15's `artifact_step` is in BD-0048's shape.
  - OR4-08: RC-543, RC-632, RC-840 and RC-843.
  - The BD-0064 → BD-0053 edge is recorded as added by the operator's batch.
- **BD-0057 (frr-0ln.1)**
  - C-116: records are in BD-0048's shape. Step 3 no longer puts the workload digest in `output_digest`; the workload digests, the `host-contended` flag and the TARGET labels live in the step reports.
  - Fresh reading: the bead said GATE-KERN-8 *reuses* the spike's workload digest. That is the opposite of the plan: BD-0282 rebuilds the production workload, and BD-0193.1's `workload-digest-not-spike` check refuses a receipt that cites the spike digest (r4 CO4-I3-3). The sentence now says "refused".
  - Downstream now adds BD-0282, BD-0193.1, BD-0243.2 and BD-0244.
- **BD-0003.3, BD-0003.5, BD-0003.9, BD-0003.11 (frr-6sf.3.3, .3.5, .3.9, .3.11)**, C-07
  - Each now has a "Precedes the refusal registry" statement (OR3-04): BD-0014's closure contains the bead (through BD-0012 and BD-0003), so an edge would close a cycle.
  - The RC codes in these beads are App. B.6 citations or fixture and plant data, and no row of `registries/refusals.toml` is read.
  - BD-0003.3 also names BD-0064 downstream.
  - BD-0003.11 adds the `ExpectedRed` direction note: BD-0047 is downstream, so there is no edge.

### Full read of the WP-08 test children (covered only by script in round 3)

- **BD-0041.2 (frr-ur0.6.2)**, CV-13: deps now name BD-0036 (the carrier build the fixtures run on) and BD-0327 (`CarrierCoverage`, `SpanRef`, `LinkVersionRef`). Edges to both.
- **BD-0041.3 (frr-ur0.6.3)**, CV-13: deps name BD-0038 (`LineageReport`) and BD-0327 (`MarkAlias`, `PartyRelation`, `TwinVersion`). Edges to both.
- **BD-0041.4 (frr-ur0.6.4)**, CV-13: deps name BD-0036 (the ledger under test) and BD-0327 (`NetTime`, `ValidSpan`, `ValidBasis`, `FirstKnown`, `LagBound`). Edges to both.
- **BD-0041.6 (frr-ur0.6.6)**: the type block is now a marked quote of BD-0327 (CV-14, OR3-01, OR4-12). Deps name BD-0036 and BD-0327, with edges to both.
- **BD-0043.1 (frr-wiw.1.1)**, CV-13: BD-0003.2 (the caps rules and `registries/regions.toml`) is a direct [contract] dep. Edge added.
- **BD-0043.2 (frr-wiw.1.2)**: the bead said "the refusal registry, BD-0014, is not in this bead's closure". That was false: it is reached through the parent's conversion-ruling edge BD-0043 → BD-0014. Corrected.
- **BD-0043.3 (frr-wiw.1.3)** (editorial): BD-0165 is named as a consumer.
- **BD-0046.1 (frr-wiw.4.1)**
  - V6 defect: the crash-cut steps logged two head digests in `digest`. They now log one `digest`, and the before and after heads move to BD-0048's stateful-step anchor fields.
  - BD-0024.3 is a direct dep, with an edge.
- **BD-0046.2 (frr-wiw.4.2)**, CV-13: BD-0043.2 (the admitter, `AdmissionDenied`, the reservation) and BD-0024.1 (`CellWriter`). Edges to both.
- **BD-0046.3 (frr-wiw.4.3)**, CV-13: BD-0043.3 (`SweepLimits`, `WorldRunner`, `JobReceipt::Draining`) and BD-0043.2. Edges to both.

### Re-read of other beads

- **BD-0003.3 (frr-6sf.3.3)**
  - Cases 11 and 12 register BD-0005.1's `registries/gate_keys/_schema.toml` and run its `docs/delivery` ledger mode on BD-0005.1's fixture ledgers. BD-0003.3 did not reach BD-0005.1, so a direct [contract] edge was added (CV-13).
  - Case 11 also reads BD-0007.1's `registries/archive/week0_inventory.toml`. That read is now stated as read-if-present with no edge, and the case falls back to a fixture copy (DESIGN). The reason: an edge would put the archive, which is re-enumerated through 2026-12-31, into the closure of BD-0012 and of BD-0293's 2026-12-07 record (rule 13). See the proposals.
  - BDX-0003, whose round-4 edge M1-a added, is named downstream.
- **BD-0056 (frr-98u.5)**
  - C-116: steps 11 and 12 are `artifact_step`s, but only the `cab_step` field list was given. Their BD-0048 shape is now stated (object, digest, predicate, `child_exit`, Cab-only fields null).
  - OR4-08: RC-632.
  - BD-0168.7 and BD-0173 are named downstream.
- **BD-0010 (frr-35w.4)** (editorial), C-116: the record already nulls every Cab-only field. It now names BD-0048 as the owner of the record schema, instead of "BD-0049's shape".
- **BD-0011 (frr-35w.5)** (editorial), OR4-03: "BD-0005's `GateReceipt` fields" now reads "the `GateReceipt` fields of BD-0005's template (the type is BD-0320's)".
- **BD-0007.3 (frr-35w.1.3)** (editorial): the downstream list is completed with BD-0005.1, BD-0293 (whose edge to BD-0049 was removed under OR4-01) and BD-0011 (through BD-0005.1, CV-5).
- **BD-0035 (frr-880.4)** (editorial): downstream adds BD-0159, and the exit reviews BD-0176, BD-0224 and BD-0242, which judge KILL-EPI-6 under OR4-11 and whose edges other scopes added this round.
- **BD-0038 (frr-ur0.3)** (editorial): downstream adds BD-0222.3, BD-0222.4, and BD-0176, BD-0224 and BD-0242 (OR4-11).
- **BD-0042 (frr-ur0.7)** (editorial): downstream adds BD-0176 (the GATE-NET-RIGHTS record) and BD-0242 (KILL-SUITE-2, OR4-11).
- **BD-0002 (frr-6sf.2)** (editorial): downstream adds BD-0127, BD-0133, BD-0235.2, BD-0260 and BD-0260.1. BD-0260 and BD-0260.1 already quote `BuildClosure` as declared here.

Every new or changed sentence is recorded on the bead's "Polish round 4" plan-references line.

## Edges added (17)

Every edge carries `{"plan":"polish round 4","purpose":"contract","why":…}`. Every edge was checked to be acyclic, milestone-ordered, and clear of rule 34 and of rules 13 and 23. None targets a foundation declarer (BD-0012, BD-0013, BD-0015, BD-0019; OR4-09) or an epic (OR4-10).

| Consumer | Producer | Reason |
|---|---|---|
| BD-0045 (frr-wiw.3) | BD-0320 (frr-rlt.7) | `HostAllocation` declarer (OR4-03) |
| BD-0032.1 (frr-880.1.1) | BD-0024.1 (frr-sjs.1.1) | `BlobStore` and `BlobRef` declarer (C-03) |
| BD-0041.2 (frr-ur0.6.2) | BD-0036 (frr-ur0.1) | the F-LIN-6/F-LIN-7 and coverage fixtures run on its carrier build |
| BD-0041.2 (frr-ur0.6.2) | BD-0327 (frr-ur0.15) | `CarrierCoverage`, `SpanRef`, `LinkVersionRef` |
| BD-0041.3 (frr-ur0.6.3) | BD-0038 (frr-ur0.3) | `LineageReport` |
| BD-0041.3 (frr-ur0.6.3) | BD-0327 (frr-ur0.15) | `MarkAlias`, `PartyRelation`, `TwinVersion` |
| BD-0041.4 (frr-ur0.6.4) | BD-0036 (frr-ur0.1) | the PO-NET-7 lint and replay cases test its ledger |
| BD-0041.4 (frr-ur0.6.4) | BD-0327 (frr-ur0.15) | `NetTime`, `ValidSpan`, `ValidBasis`, `FirstKnown`, `LagBound` |
| BD-0041.6 (frr-ur0.6.6) | BD-0036 (frr-ur0.1) | the PO-NET-18 cases test its projection receipts and point-linkage pass |
| BD-0041.6 (frr-ur0.6.6) | BD-0327 (frr-ur0.15) | quotes `LinkageDenominators`, `LinkedObject`, `ExclusionReason`, `PrecisionAudit` |
| BD-0043.1 (frr-wiw.1.1) | BD-0003.2 (frr-6sf.3.2) | caps rules, `registries/regions.toml` |
| BD-0046.1 (frr-wiw.4.1) | BD-0024.3 (frr-sjs.1.3) | the driver-generic `frr-store` semantic suite, bound to both drivers at every crash cut |
| BD-0046.2 (frr-wiw.4.2) | BD-0043.2 (frr-wiw.1.2) | admitter, `AdmissionDenied`, reservation |
| BD-0046.2 (frr-wiw.4.2) | BD-0024.1 (frr-sjs.1.1) | `CellWriter` |
| BD-0046.3 (frr-wiw.4.3) | BD-0043.3 (frr-wiw.1.3) | `SweepLimits`, `WorldRunner`, `JobReceipt::Draining` |
| BD-0046.3 (frr-wiw.4.3) | BD-0043.2 (frr-wiw.1.2) | the admission path |
| BD-0003.3 (frr-6sf.3.3) | BD-0005.1 (frr-6sf.5.1) | key-file schema and ledger mode (cases 11 and 12) |

## Digest rows and rulings: dispositions

- **Applied:**
  - C-01 (BD-0005), C-03 (BD-0032, BD-0032.1), C-04 (BD-0059), C-05 (BD-0327).
  - C-06, ruled under OR3-05 (BD-0327, BD-0333.3).
  - C-07 (BD-0003.3, .5, .9, .11), C-15, D-01, D-02, D-06 (BD-0052).
  - D-05, closed by OR4-07 (BD-0052).
- **D-07 (partly):** BD-0052 registers `eval.compare`, but no bead was found that states it implements the handler. See the proposals.
- **D-08:** no change to BD-0052; it waits on D-10.
- **C-116:**
  - Applied in BD-0045, BD-0052, BD-0053, BD-0056 and BD-0057, plus BD-0046.1's V6 anchors.
  - BD-0010 already conformed (its schema owner is now named).
  - The `artifact_step` clauses of BD-0007.3, BD-0011, BD-0032, BD-0033, BD-0034 and BD-0327 were scanned and conform.
- **C-08 follow-through:** BD-0052 imports `Mode` and `Target` from BD-0012.5.
- **OR4-03:** applied in BD-0005, BD-0045, BD-0011 and BD-0327 (`InterchangeId`; `Signature` does not apply). No bead in scope declares `Signature`, `SigAlg`, `KeyId` or `InterchangeId`, according to a duplicate-declaration scan of the whole scope. Every other duplicate found is a marked quote, an import, or this scope's own declaration.
- **OR4-06:** applied in BD-0005 and BD-0005.1. BD-0011 is unaffected: OR4-06 appends kill-judgment tables to *kill* key files, so the predicate in BD-0011's e2e step 1 ("exactly one non-retired table, `[keys.archive]`") on `GATE-SRC-EP724-ARCHIVE.toml` still holds.
- **OR4-07:** applied in BD-0052.
- **OR4-08:** applied where beads were touched (BD-0053, BD-0056). BD-0055 and WP-11 still write bare 543 and 632. They were not otherwise touched, so they were left as they are; OR4-08 asks for no sweep.
- **OR4-02 A-02:** no bead in this scope is on the list.
- **BD-0362.2 verb row:** `planning/beads/polish/round-4/M2-b.md` did not exist when this log was written, so no row was added. BD-0052's existing consolidation row (`src.candidate` with `op = admit`) already covers BD-0362.2's admission.

## Label drops

- **BD-0010, three s1 lines (Ruling):** conversion ruling CA-012 replaced the exit-8 HYPOTHESIS with the CV-4 script exits. CX-x1-03 resolved the "plan does not order BD-0048 before BD-0010" HYPOTHESIS: the script runs on BD-0007.3's Week-0 runner, and BDX-0002 reruns it at M0. Nothing to restore.
- **Drops made in this round (each ruled):**
  - BD-0005.1: the exceptions that OR4-06 removed.
  - BD-0052: the `src.kills.evaluate` HYPOTHESIS (OR4-07), and the two `Mode`/`Target` home HYPOTHESIS labels (C-08, settled by BD-0012.5).
  - BD-0003.3 gains one DESIGN label (the read-if-present inventory rule).

## Hand-off audit (29 round-3 edges on beads in scope)

The exact names (types, files, receipts, keys, verbs, codes) were verified by script on both sides of every edge, and all are present. Milestone order and rule 34 are fine, and so are rules 13 and 23. BD-0035 → BD-0320 was already reached, and BD-0035 keeps a dated `NotRun` fallback. No removal is proposed.

## Proposals (operator or other scopes)

1. **BD-0041.5:** its M0 stubs are hand-authored `ScopedRuleReceipt` values, but that type's declarer is BD-0087.3 (M1). The stubs need an M0 home: either a fixture mirror with an M1 conformance test (the OR4-03 `FixtureGateUse` pattern), or an M0 declarer.
2. **The PO registry `registries/obligations.toml` (BD-0047.2):** about 14 beads name it with no direct edge (for example BD-0046 case 1). Rule whether it is infrastructure, like the refusal registry under OR3-04, or takes CV-13 edges.
3. **BD-0003.3's read of BD-0007.1's Week-0 inventory:** please confirm that read-if-present with no edge is right under OR4-10 (a).
4. **BDX-0010 row 543:** its contexts column lacks BD-0055, which holds an edge to BDX-0010. This is W0-M0-b's work under OR4-02.
5. **D-07:** name the bead that implements the `eval.compare` handler, for BD-0195.1 (M2-c).
6. **D-06:** BD-0196's steps 5b and 7 should become `artifact_step`s over library invocations, because §27.9 and §30.10 name no verb for them (BD-0196's owner, M2-c).
7. **BD-0164:** confirm `session.renew` as its owner-proposed row (BD-0052 now registers it as HYPOTHESIS).
8. **F-07 evidence error:** F-07 cited BD-0327 and BD-0087.1 as `Signature` users, but neither names `Signature`. It probably meant BDX-0027.
9. **C-05 follow-ups:** a TopologyLineage plan erratum, and BD-0328 and BD-0237.2 adopting the variants. BD-0370's ns11 text is stale.
10. **Old verb spellings in other scopes:** BD-0222, BD-0222.4, WP-52, BD-0305, BDX-0022, BD-0290.3, BD-0361, BD-0361.1, BD-0362, BD-0362.2, BD-0161, BD-0162, BD-0219, BD-0220, BD-0374.3, BD-0245.
11. **Attribution of `GateReceipt`:** 15 beads outside this scope still say "BD-0005's `GateReceipt`". Under OR4-03 the type is BD-0320's; respell as those beads are touched.
12. **C-19 (optional, BDX-0002):** rerun BD-0011's e2e on the shared runner at M0, with `reruns: BD-0011`.

## Coverage

- **Read in full:**
  - All 33 changed beads.
  - 18 beads left unchanged: BD-0032.2, .3, .3.1, .3.2, .3.3, .4, .5, .5.1, .5.2, .5.3, .6, .7, .8; BD-0041, BD-0041.1, BD-0041.5; BD-0043; BD-0046.
- **Most of the way through, unchanged:** BD-0055. It is not counted under (c).
- **Scans only, all over the whole scope:**
  - CV-13 named-producer reach, with the subtree-aware reach used by br.
  - Unnamed dependents, including the edges other scopes added in round 4.
  - Duplicate `pub` declarations against marked quotes.
  - RC codes, checked against the plan and BDX-0010; none invented.
  - Stale closure and proposal claims.
  - C-116 field lists.
  - Stale type-home and verb text.
- **Not read in full:** BD-0001, BD-0003, BD-0003.1, .2, .4, .6, .7, .8, .10, BD-0004, BD-0006, BD-0007, BD-0007.1, .2, .4, BD-0008, BD-0009, BD-0009.1–.3, BD-0033, BD-0034, BD-0036, BD-0037, BD-0039, BD-0040, BD-0044, BD-0054, BD-0058, BD-0063, BD-0064, BD-0333, BD-0333.1, .2, .4 and the eight WP beads. The scans flagged nothing in them that needed a change.

## Process slips (honest record)

1. One read-only command used `>/dev/null` (`python3 … check … >/dev/null`). It wrote no file.
2. One stray no-op Bash call, `sed -i '' 's/x/x/' /dev/null 2>/dev/null; true`. It contains both `sed -i` and a redirect. It wrote no file and changed nothing, but it breaks the rule as written.
3. A few read-only commands used stream redirects (`2>/dev/null`, `2>&1`). They wrote no file.

No file was deleted. Every file write used Write or Edit: this log and the scratch files under the scope's scratch folder. Every br mutation carried the required flags, and no `dep remove`, close, delete, status change or sync was run.

## Steady-state signal

- (a) Material: **25** beads.
- (b) Editorial only: **8** beads.
- (c) Read in full and unchanged: **18** beads.

Of (a), **10** came from fresh reading alone: BD-0057, BD-0041.2, .3, .4, .6, BD-0043.1, BD-0043.2, BD-0046.1, .2, .3. Three more beads that were changed for assigned rows also had fresh findings: BD-0003.3's BD-0005.1 edge, BD-0059's two new registrants, and BD-0052's verb-scan rows.

Judgment: yes, a fifth round in this scope would probably find more than a handful of material defects, but only in a narrow band. In round 4, fresh reading of the beads that round 3 had covered only by script turned up material defects in 10 of 31: mostly missing CV-13 producer edges on test children, plus one false closure claim, one V6 digest defect and one claim that contradicted the plan. The 44 beads not read in full this round are the likely source of more. A fifth round should be limited to them and to downstream lists that went stale through other scopes' round-4 edges. The beads read in full this round are near steady state.
