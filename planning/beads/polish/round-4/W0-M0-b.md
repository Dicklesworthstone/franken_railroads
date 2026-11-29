# Polish round 4 — scope W0-M0-b (log)

Agent: `polish-r4-W0-M0-b`. Scope: 94 beads (`_partition.json`). Baseline: `check_tracker` 1075 issues, 0 errors, 0 warnings; no dependency cycles.

**Status: complete.** All five steps are done: digest rows, OR3 follow-through, label drops, the hand-off audit of round-3 edges, and a full read of all 94 beads. Every batch ended with `br dep cycles` reporting no cycles and `check_tracker --from-db` reporting 0 errors and 0 warnings (final: 1077 issues). The one rule slip (a wrong edge in batch 6) was removed by the operator. Details are under "Rule slips".

## Summary

| | Count |
|---|---|
| Beads read in full | 94 of 94 |
| (a) Material changes | 58 |
| (b) Editorial changes | 23 |
| (c) Read in full, unchanged | 13 |
| Of (a), wholly or partly from fresh reading (not an assigned row) | 43 |
| Edges added (all `blocks`, round-4 metadata, acyclic, milestone order kept, rule-34 closures checked) | 29 |
| Edges removed | 0 (one wrong edge removed by the operator) |
| `[polish r4]` comments | 23 |
| Bare BDX-0010 codes respelled `RC-nnn` (OR4-08) in touched beads | about 145, in 14 beads |

## Changes (a): material, 58 beads

"Fresh" marks a change that came wholly or partly from reading the bead, not from an assigned digest row or ruling.

| Bead | ID | What and why |
|---|---|---|
| BD-0012.5 | frr-877.1.5 | C-08: declares `Mode { Sim, Replay, Shadow, Recommend, Delegated }` and `Target { Sandbox, Real }` (home HYPOTHESIS). OR4-03: declarer of record for `Signature`, `SigAlg` and `KeyId`, with an importer list. Test 12. Acceptance field corrected under OR1-22 (a child) |
| BD-0012.1 | frr-877.1.1 | OR4-03, OR4-04, C-09, C-10: `frr-core::key` declares 16 shared references (homes HYPOTHESIS); tests 10–11. Fresh (from BD-0065.1): `TruthFamilyId`, `ExposureKindId`, `CovariateId`, `BinId` and `VariantId`, which the §14.3 hazard cards name and no bead declared |
| BD-0012 | frr-877.1 | C-12: the precedes-the-registry paragraph; test 7 asserts `CrsFault::DatumMixWithoutTransform`; child table and checklist .1–.5 |
| BD-0012.4 | frr-877.1.4 | C-12: test 3 asserts the typed fault, not RC-106; checklist and close evidence follow |
| BD-0012.2 | frr-877.1.2 | Fresh: `pub type Ratio = Rational` removed (CV-14: no aliases) |
| BD-0320 | frr-rlt.7 | OR4-03: declarer of record for the `GateReceipt` family and its field types. C-17: CLI pinned, `ExitEvalReport` decision report, tests 15–17 and e2e step 5. Fresh: test 18 `check_kind_claim_type_table` loads BD-0019.1's `claim_type_mapping.toml` (which BD-0320 did not cite); counts "seventeen" → "eighteen" |
| BD-0022.3 | frr-lye.4.2 | Fresh: `Ratio` → `Rational`; `Prob` → `Probability` and `Level` → `CoverageLevel` (BD-0019.2's types, CV-14). Known answers re-verified (IS 26, WIS 3.4, CRPS 0.5 and 0.233695, Brier 0.09/0.49, RPS 0.13/0.065, skill 0.5) |
| BDX-0010 | frr-877.15 | OR4-02: the `contexts` column names every edge holder (29 holders, plus 14 that reach it otherwise), with a round-4 paragraph. Two (b) items closed. C-20 fix. OR4-08 policy line and 66 prose respellings. Later: rows 152, 250, 252–257, 330, 542, 630 and 861 add this round's new holders BD-0022.1, BD-0022.2, BD-0023.1, BD-0023.2 and BD-0023.3, with a paragraph |
| BD-0023.2 | frr-lye.5.2 | A-02 confirmed: edge to BDX-0010 and a dependency line. Fresh: case 9 now gives RC-152 for a receipt counted twice under one `counted_key` (BD-0019.4's mapping and test 14) and RC-151 with no key; before, it contradicted BD-0019.4 |
| BD-0029 | frr-neo.5 | A-02 confirmed: edge and dependency line; stale risk text fixed |
| BD-0346 | frr-877.10 | A-02 confirmed for RC-160 only: edge and dependency line. Label drop restored (HYPOTHESIS 3 → 6) |
| BDX-0001 | frr-877.12 | Fresh: acceptance field corrected under OR1-22 to tests 1–17 with six `mut-adp-*` mutants (the description's own count) |
| BD-0025.2 | frr-neo.1.2 | A-01 edge text (RC-254); (b) closure note; test 6 notation; C-11 open item. Later: downstream names this round's direct consumers |
| BD-0025 | frr-neo.1 | OR4-05: `SourceBaselineRule` (block field, item 3, erratum E-42 paragraph); A-01 dependency line; stale risk fixed; C-11 `UseScope` open item |
| BD-0025.4 | frr-neo.1.4 | OR4-05: the rename with a declarer statement; PO-INF-11 note; A-01 line; RC-630. Later: downstream adds BD-0029.1 and BD-0028 |
| BD-0014 | frr-877.3 | Fresh, C-12: the native-error adapter maps `CrsFault::DatumMixWithoutTransform` to RC-106 (no bead mapped it). C-13: BD-0168.9's test 6, not BD-0168.3's. OR4-08 wording; `RcCode` alias risk line |
| BD-0016 | frr-877.5 | Audit, fresh: the dependency line said the codes arrive "through BD-0012's and BD-0013's closures", which precede the registry; it now cites the direct BD-0014 edge |
| BD-0024.1 | frr-sjs.1.1 | C-14: `IdemStore` → `IdemRowStore` (HYPOTHESIS); `IdemRow.disposition` holds BD-0054's `frr.idem.disposition/1` bytes undecoded; BD-0014 edge line (audit); test 5. Later: consumers note (BD-0025.5, BD-0029.5; BD-0022.1's mirror is not a consumer) |
| BD-0328 | frr-x0j.10 | C-18: `InfraTableHeader { schema_version, provenance: InfraProvenance }` (names HYPOTHESIS), test 13. Fresh: split line names BD-0328.1; lineage text follows BD-0327's `Generated { grammar, parameters }`; e2e checklist denominator 7, not 6; OR4-14 title line |
| BD-0065.1 | frr-x0j.1.1 | C-16: declarer-of-record paragraph. Fresh: the §14.3 hazard-card block verbatim (BD-0135.6 imports it from here, but only the names were here), test 12; declares `RegimeVersionId` and `DisclosureMirrorId`; edge to BD-0327 for `ProjectionReceipt`; "no `frr` verb at M0" corrected |
| BD-0068 | frr-gie.1 | OR4-11: a 41-row M0 standing-kill table with 11 CV-10 judgments; KILL-SUITE-2 cited from BD-0062 and BD-0347. OR4-06: `[keys.m0-exit-kill-judgment]` with `filer = "BD-0068"` (P-1). Exit predicate, dependencies, test 18, e2e steps 8 and 10 (C-17 CLI), checklist, close evidence. Edge to BD-0038 |
| BD-0031 | frr-neo.7 | Fresh: verbatim acceptance quote restored (a stray "(r4…)" had been added); audit: BD-0020's receipt name `actor_cut` and ADR; downstream KILL-SEC-2; test 7 |
| BD-0020 | frr-lye.2 | Fresh: `DeliveryCursor`'s declarer is BD-0013.1, not BD-0019.1; RC-250 respelled ×10; downstream BD-0031's receipt and BD-0023.1/.2 |
| BD-0051 | frr-rlt.5 | Fresh: sole declarer of `MutationReceipt`, with `frr-core::key` imports; dependency lines for BD-0049 and BD-0014 (audit); consumers; KILL-HARN-1 OR4-06 key |
| BD-0047 | frr-rlt.1 | C-12: precedes-the-registry note (RC-402 as text only); consumers BDX-0019 and BD-0053 |
| BD-0047.2 | frr-rlt.1.2 | Fresh: OPEN — `FixtureId` is declared in two crates (`frr-harness` and `frr-src`'s `ReaderRunRef`) against the week-one order (P-12) |
| BD-0048 | frr-rlt.2 | Fresh: V6 registers sha256 (the Week-0 archive digests) beside BLAKE3; test 5; a `cab_step` has 18 fields, not 17; consumers BDX-0002 |
| BD-0049 | frr-rlt.3 | C-12: precedes-the-registry note (RC-617, RC-313 and RC-302 as fixture strings); consumers BDX-0002; CV-5 note |
| BD-0065 | frr-x0j.1 | Fresh: the edge to BD-0053 is stale, since the e2e is artifact-only (P-14); "no `frr` verb at M0" is false; downstream BD-0129, BD-0219, BD-0242 |
| BD-0065.2 | frr-x0j.1.2 | Fresh: OPEN — no edge to BD-0025.2 or BD-0025.5 for `SyntheticOrigin`, `AdmissionReceipt` and the real-default head (P-13; rule 34 checked clean); OPEN `SourceId`/`SchemaVersionId` against `SrcId`/`SchemaVersion` (P-15); declarers of four ids |
| BD-0066 | frr-x0j.2 | Fresh: edge to BD-0327 (`ProjectionReceipt`, CV-14 declarer); verb line; downstream BD-0219 |
| BD-0067 | frr-x0j.3 | Fresh: edge to BD-0327 (tests 8–9 and e2e step 3 present graphs under its `ProjectionReceipt`); CV-8 sentence corrected |
| BD-0344 | frr-877.8 | Fresh: "beside `Money` and `Ratio`" → `Rational` (BD-0012.2 declares no `Ratio`); `MeasureUnitId` imported from BD-0012.2; downstream adds BD-0068 |
| BD-0345 | frr-877.9 | Fresh: OPEN — BD-0159 runs this bead's plan-assigned cutoff case but has no edge here and names neither the case nor PO-DET-7 (P-16); downstream adds BD-0068 |
| BDX-0002 | frr-rlt.8 | C-19: `e2e/w0_gate_ep724_archive.sh` ported onto the shared runner with `reruns: BD-0011`. Acceptance field corrected under OR1-22 (a BDX bead) |
| BD-0015 | frr-877.4 | Fresh: direct [contract] edge to BD-0003.3, whose `registries/lifts.toml` schema and `check-lifts` this bead uses; row fields listed |
| BD-0018 | frr-877.7 | C-12 follow-through: mapping row `CrsFault::DatumMixWithoutTransform → RC-106`; the `frr-core` fault rows run against the real enums through BD-0014's adapter; downstream BD-0168.2, BD-0176 |
| BD-0019 | frr-lye.1 | Fresh: refusal table respelled; BDX-0010 note (children carry the edges); BD-0025 is not a consumer (OR4-09); the clocks list drops `RecordStamp` (BD-0013.3's) |
| BD-0019.1 | frr-lye.1.1 | Fresh: HYPOTHESIS now says `CheckKind` is BD-0320's (OR4-03); BD-0319 [contract] line; BD-0320 did not cite `claim_type_mapping.toml` (fixed there); downstream fixed |
| BD-0019.2 | frr-lye.1.2 | Fresh: `RecordStamp` marked as quoted from BD-0013.3 (it was a second declaration, CV-14); imports line naming every declarer; downstream BD-0327, BD-0108.1, BD-0288 |
| BD-0019.3 | frr-lye.1.3 | Fresh: OPEN — `resolve` and `source_release` take `&dyn EvidenceRead`, which the later sibling BD-0019.4 declares (P-17); the false "BD-0019.2 supplies `EvidenceRead`" removed; imports line. C-B1-01 date re-verified |
| BD-0019.4 | frr-lye.1.4 | Fresh: `reduce_ratio -> Result<Rational, Refusal>`; OPEN — `ResolvedCheck` (§8.3) is declared only by BD-0069 (M1) but used at M0 (P-18); dependency on BD-0012.2; downstream BDX-0020, BD-0023.2; HYPOTHESIS names add `Quantity`, `CountedKey`. EP 724 (200/7, 35, 700/29) and 25,000 t-km re-verified |
| BD-0019.5 | frr-lye.1.5 | Fresh: "four named mutants" → three (the tests name three) in Acceptance and Close evidence |
| BD-0021 | frr-lye.3 | Fresh: OPEN note on `ResolvedCheck`; the BD-0021.2 → BD-0047.4 edge noted |
| BD-0021.1 | frr-lye.3.1 | Fresh: the claim that `ResolvedCheck` comes from BD-0019.2 corrected (now OPEN); false claim that BD-0021.2 shares the renderer projection types removed; downstream BDX-0006 |
| BD-0021.2 | frr-lye.3.2 | Fresh: direct [build] edge to BD-0047.4 (the integrity lane the lint joins); `ResolvedCheck` OPEN; CV-5 note |
| BD-0022 | frr-lye.4 | Fresh: deliverable 2 follows BD-0022.1's `SlotRecord`/`SlotFault` mirror |
| BD-0022.1 | frr-lye.4.1 | Fresh: `SlotAppend` used `frr-store`'s `CanonicalBatch` and `CellFault`, which §35.2 keeps out of `frr-claim`; now `frr-claim`-local mirrors `SlotRecord` and `SlotFault` (OR4-03 mirror pattern; P-19); BDX-0010 [contract] edge |
| BD-0022.2 | frr-lye.4.3 | Fresh: BDX-0010 [contract] edge (it emits and asserts RC-861) |
| BD-0023 | frr-lye.5 | Fresh: RC-152 applies to a proven overlap (a declared containment or the same `counted_key`); case 9 rewritten, consistent with BD-0019.4 |
| BD-0023.1 | frr-lye.5.1 | Fresh: BDX-0010 [contract] edge; OPEN — the renderer sweep names the receipt renderer (BD-0320, `frr-harness`) and the Cab envelope (BD-0052, `frr-verbs`), which this suite cannot reach or import (P-20); until ruled, case 2 covers the generated docs and BD-0019.2's `proj::encode` |
| BD-0023.3 | frr-lye.5.3 | Fresh: [build] edges to BD-0022.1 and BD-0022.2 (the cases run their admission and close paths) and a BDX-0010 [contract] edge |
| BD-0025.5 | frr-neo.1.5 | Fresh: direct [build] edges to BD-0024.1 (`CellWriter::commit`, `CellFault`) and BD-0024.2 (memory driver and crash harness), reached before only through the parent |
| BD-0026 | frr-neo.2 | Fresh: [build] edges to BD-0025.1 (`registry::register`) and BD-0025.2 (`Snapshot`, `AcquisitionDisposition`, `LicenceEvidenceRef`), and a [contract] edge to BD-0007.2 (the `week0_manifest.jsonl` row format it adopts); downstream adds BD-0286 and BDX-0031 |
| BD-0028 | frr-neo.4 | Fresh: [contract] edges to BD-0025.1–.4, whose types tests 1–2 list and digest; Scope item 1 corrected: `Taint` is BD-0012.1's (polish round 2), not BD-0025.3's; reached declarers listed (OR4-09) |
| BD-0029.1 | frr-neo.5.1 | Fresh: [build] edges to BD-0025.2 (tests 18–20: the two log chains and `SnapshotId` binding) and BD-0025.4 (tests 21–22: `RolePlan` validation and freeze); dependency line |
| BD-0029.5 | frr-neo.5.5 | Fresh: [build] edge to BD-0024.2 (tests 34–47 run on its driver and harness); dependency line |
| BD-0030 | frr-neo.6 | Fresh: [build] edge to BD-0025.2 (`trait Fetcher`, `FetchOutcome`, `FetchBudget`, `FetchRefusal`, `Retrieval`) and [contract] edge to BD-0025.1 (`PollPolicy`, `ChangeProbe`, `AccessMode`); the "inherited through BD-0026" line replaced |

## Changes (b): editorial, 23 beads

- BD-0025.3 (frr-neo.1.3): A-01 dependency line; RC-330; downstream adds BD-0028.
- BD-0029.4 (frr-neo.5.4): the Dependencies section lists its own edges; RC- respelling.
- BD-0027 (frr-neo.3): A-01 dependency line; RC-630.
- BD-0013.1 (frr-877.2.1): downstream adds the BD-0014 build edge, BD-0052, BD-0129, BD-0354.1.
- BD-0013.3 (frr-877.2.3): RC-542 respelled; the checklist adds test 9 and its two mutants.
- BDX-0019 (frr-lye.11): Out-of-scope note: the M0 kill judgments are BD-0068's (OR4-06 reading).
- BD-0293 (frr-rlt.6): risk line follows OR4-01's removal.
- BD-0347 (frr-877.11): downstream BD-0068 (KILL-SUITE-2) and BD-0242.
- BD-0329 (frr-x0j.11): downstream BD-0308.3 and BD-0402.3.
- BD-0060 (frr-vw6.1): BD-0014 dependency line (audit).
- BD-0050 (frr-rlt.4): consumers add BD-0249.
- BD-0065.3 (frr-x0j.1.3): verb line; downstream BD-0220.3.
- BD-0047.4 (frr-rlt.1.4): consumers add BD-0021.2.
- BD-0029.2 (frr-neo.5.2): dependency line names its BD-0025.3 edge; `Provenance` is BD-0019.2's (reached, OR4-09).
- BD-0029.3 (frr-neo.5.3): the dependency line said "BD-0027 is the one this child needs directly", but BD-0027 comes through the parent, and the direct edge is BD-0025.4. RC-840/841 are plan-numbered reuse rows, so BD-0014's reach covers them.
- BD-0024.2 (frr-sjs.1.2): consumers note for BD-0025.5 and BD-0029.5.
- BD-0025.1 (frr-neo.1.1): downstream adds BD-0028 and BD-0030.
- WP-04 (frr-lye): BDX-0010 list respelled; it adds RC-152 and RC-153 (BD-0019.4) and RC-330, which were missing; "code 845" → RC-845; OR4-10 note.
- WP-06 (frr-neo): codes respelled with an OR4-08 note.
- WP-10 (frr-rlt): bead map adds BD-0051 → BD-0014 (OR3-04) and BDX-0002 → BD-0333 (OR2-07).
- WP-13 (frr-vw6): bead map and dependencies add BD-0060 → BD-0014 (OR3-04).
- WP-15 (frr-x0j): `ProjectionReceipt` is BD-0327's type; BD-0036 issues it.
- WP-33 (frr-gie): dependencies add BD-0027, BD-0039, BD-0327 and BD-0038 (KILL-NET-2 at M0, OR4-11).

## Read in full, unchanged (c): 13 beads

BD-0012.3, BD-0013, BD-0013.2, BD-0017, BD-0024, BD-0024.3, BD-0328.1, BD-0047.1, BD-0047.3, BD-0061, BD-0062, WP-03, WP-05.

Checked while reading:
- C-12 (precedes the registry): BD-0012.3 cites only RC-532; BD-0013 and BD-0013.2 only point to BD-0345 for RC-530/531.
- BD-0025's `DenyClass` has 11 variants.
- BD-0024.3 has 19 cases and five mutants, as WP-05 says.
- WP-03's 15 children and WP-04's 11 and WP-06's 12 match their bead maps.
- BD-0031 has thirteen keys (nine plus four), as WP-06 says.

## Edges added: 29, all `blocks`

Every edge has `{"plan":"polish round 4","purpose":…,"why":…}`. Before each `br dep add` I looked the IDs up in the DB and checked reach, cycles and milestones with `reach.py`. Where a generated-family bead reaches the source, I also checked the target's rule-34 closure (no WP-07 bead, BD-0036 or BD-0305). No edge makes a dated filer wait on a record it reads at its cutoff.

| From | To | Purpose | Why (short) |
|---|---|---|---|
| BD-0023.2 (frr-lye.5.2) | BDX-0010 (frr-877.15) | contract | A-02: asserts RC-250, RC-151 |
| BD-0029 (frr-neo.5) | BDX-0010 | contract | A-02: asserts RC-250 |
| BD-0346 (frr-877.10) | BDX-0010 | contract | A-02: asserts RC-160 |
| BD-0068 (frr-gie.1) | BD-0038 (frr-ur0.3) | qualification | KILL-NET-2 judged at M0 from `LineageReport` (OR4-11) |
| BD-0065.1 (frr-x0j.1.1) | BD-0327 (frr-ur0.15) | contract | `ProjectionReceipt` |
| BD-0066 (frr-x0j.2) | BD-0327 | contract | binds and verifies `ProjectionReceipt` |
| BD-0067 (frr-x0j.3) | BD-0327 | contract | tests 8–9, e2e step 3 |
| BD-0015 (frr-877.4) | BD-0003.3 (frr-6sf.3.3) | contract | `lifts.toml` row, `check-lifts` |
| BD-0021.2 (frr-lye.3.2) | BD-0047.4 (frr-rlt.1.4) | build | the integrity lane it joins |
| BD-0022.1 (frr-lye.4.1) | BDX-0010 | contract | emits RC-250, RC-542, RC-630, RC-861 |
| BD-0022.2 (frr-lye.4.3) | BDX-0010 | contract | emits and asserts RC-861 |
| BD-0023.1 (frr-lye.5.1) | BDX-0010 | contract | asserts RC-252…RC-257, RC-330 |
| BD-0023.3 (frr-lye.5.3) | BDX-0010 | contract | asserts RC-542, RC-630, RC-250, RC-861 |
| BD-0023.3 | BD-0022.1 (frr-lye.4.1) | build | cases run its admission path |
| BD-0023.3 | BD-0022.2 (frr-lye.4.3) | build | cases 22, 24 run its close path |
| BD-0025.5 (frr-neo.1.5) | BD-0024.1 (frr-sjs.1.1) | build | `CellWriter::commit`, `CellFault` |
| BD-0025.5 | BD-0024.2 (frr-sjs.1.2) | build | memory driver, crash harness |
| BD-0026 (frr-neo.2) | BD-0025.1 (frr-neo.1.1) | build | `registry::register` |
| BD-0026 | BD-0025.2 (frr-neo.1.2) | build | `Snapshot` and adoption records |
| BD-0026 | BD-0007.2 (frr-35w.1.2) | contract | `week0_manifest.jsonl` row format |
| BD-0028 (frr-neo.4) | BD-0025.1, BD-0025.2, BD-0025.3, BD-0025.4 | contract (×4) | the ADR lists and digests their types |
| BD-0029.1 (frr-neo.5.1) | BD-0025.2 | build | tests 18–20 |
| BD-0029.1 | BD-0025.4 (frr-neo.1.4) | build | tests 21–22 |
| BD-0029.5 (frr-neo.5.5) | BD-0024.2 | build | tests 34–47 on its driver |
| BD-0030 (frr-neo.6) | BD-0025.2 | build | implements `Fetcher` |
| BD-0030 | BD-0025.1 | contract | `PollPolicy`, `ChangeProbe`, `AccessMode` |

Not added, by rule:
- **The BD-0029 children.** They inherit BD-0026 and BD-0027 through their parent's direct edges (ELAB brief: children do not repeat a parent's producer edges).
- **BD-0023 and BD-0021.** These parents take no BDX-0010 edge, because their children emit and assert the codes.
- **WP epics.** These get no edges (OR4-10(c)).
- **BD-0029.3.** RC-840/841 are plan-numbered, so BD-0014's reach covers them (CV-13).
- **BD-0030's runner, validator and Cab.** BD-0049, BD-0048 and BD-0053 are reached through BD-0026 (CV-5).

## Hand-off audit of round-3 edges

All of this scope's round-3 edges now have accurate dependency text:
- BD-0014 → BD-0013.1;
- BD-0025.2 → BD-0024.1;
- BD-0016 → BD-0014, where the text was wrong and is fixed;
- BD-0024.1 → BD-0014;
- BD-0068's eight edges;
- BD-0293 → BD-0007.3;
- BD-0031 → BD-0026, BD-0027, BD-0020 and BD-0005;
- BD-0347 → BDX-0001 and BD-0005;
- BD-0329 → BD-0327;
- the operator's rc_rule edges BD-0051 → BD-0014 and BD-0060 → BD-0014.

## Label drops

BD-0346 was the one assigned bead (HYPOTHESIS 3 → 6, restored). Every description edit was validated so that no FACT, DESIGN, HYPOTHESIS or OPEN count dropped.

## Rule slips

1. **A wrong edge: BD-0068 → BD-0319 (frr-gie.1 → frr-wiw.7, M0 waiting on M1), in batch 6.** I typed a tracker ID I had assumed instead of one I had looked up. `check_tracker` reported a milestone-order error. I stopped mutating and reported it, and the operator removed the edge. The intended edge, frr-gie.1 → frr-ur0.3, was then added. BD-0068's text names no BD-0319, so it needed no change. BD-0068's round-4 comment records the error. From then on I looked up every ID in the DB before each `br dep add`.
2. **OR4-08 lapse, caught and fixed by me.** In BD-0022.1, BD-0022.2, BD-0023.1 and BD-0023.3 I wrote new dependency lines with bare codes ("250, 542, …"). In several beads I had touched (BD-0019.2/.3/.4, BD-0021, BD-0021.1, BD-0022, BD-0023), earlier batches had left bare codes in place. A final scan (`barecodes.py`) found them, and about 145 were respelled `RC-nnn` in 14 touched beads. The scan's remaining 23 hits are plain numbers, not codes (for example "256 cases", "1,964,531,250" and plan line ranges).
3. **One inaccurate edge metadata line.** BD-0028 → BD-0025.3's `why` lists `Taint` among BD-0025.3's types. `Taint` is BD-0012.1's. The bead text is correct. Agents may not remove edges, so the metadata stays until the operator re-adds the edge, if wanted.
4. Nothing else:
   - no deletion;
   - no file written except this log and my scratch folder, and only with Write and Edit;
   - no shell redirect or script writes;
   - no plan bead's title or acceptance field changed (the acceptance-field corrections were on a child and on BDX beads, under OR1-22);
   - no label lost;
   - no RC number invented;
   - no br delete, close, dep remove, status change or sync.

## Proposals (for the operator or other scopes)

- **P-1 (operator; OR4-06).** The filer of `m0-exit-kill-judgment` is BD-0068, not BDX-0019: BDX-0019 judges no kill. If confirmed, W0-M0-a changes BD-0005.1's case 6 and its list of exit reviews.
- **P-2 (operator).** The plan's `pub type RcCode = RefusalCode;` (plan line 18501) breaks CV-14. It needs an erratum or a ruling.
- **P-3 (operator).** C-11: `UseScope` and `ReadSetRoot` have no declarer, and `PurposeId`'s home conflicts with OR4-04 (BD-0250.2).
- **P-4 (operator, erratum).** There are two types named `Verdict`: §40.2's (BD-0320) and §28's (BD-0135.3, BD-0171). Separately, check the crate direction of BDX-0007 (`frr-src`) naming BD-0320's `Verdict`.
- **P-5 (M1-a, M1-b).** `CardDigest` is used by BD-0085.3, BD-0108.2, BD-0111.1, BD-0111.7 and BD-0278.2, and no bead declares it.
- **P-6 (M1-b).** BD-0111.7 should cite BD-0328's `InfraProvenance` names, and either take a [contract] edge to BD-0328 or say why not.
- **P-7 (W0-M0-a).** BD-0054 can close its `IdemStore` note, now that the row trait is `IdemRowStore`. BD-0038's downstream should add BD-0068.
- **P-8 (M1-b, M1-c, M5).** BD-0135.6, BDX-0023, BD-0111.1, BD-0384.1, BDX-0025 and BD-0399.x should cite `frr-core::key` for the five hazard-card ids.
- **P-9 (other scopes).**
  - BD-0122 should quote `Mode`/`Target` from BD-0012.5.
  - BD-0072, BD-0136, BD-0140.1 and BD-0141 should write `Rational`.
  - BD-0220, BD-0220.2 and BD-0245.1 should write `SourceBaselineRule` (OR4-05).
  - BDX-0020's dependency line should name RC-151.
  - BD-0189.3, BD-0189.4, BD-0291.4, BD-0321.3 and BD-0207 should each decide on their own BDX-0010 edge.
  - BD-0242 asserts RC-261 only partly.
- **P-10 (W0-M0-a, M2-c).** D-06: BD-0014 has no verb table, because the verbs are BD-0052's. C-15, D-01, D-02, D-05, D-07 and D-08 are BD-0052's rows.
- **P-11 (operator).** Re-run the BDX-0010 contexts comparison at round close. `bdx10.py` now lists 25 edge holders outside this scope that no row names, added by parallel scopes, among them BD-0070, BD-0082, BD-0111.6, BD-0147.4, BD-0168.9, BD-0250.2 and BD-0306.
- **P-12 (operator).** `FixtureId` has two homes (`frr-harness` and `frr-src`), which conflicts with the week-one order (BD-0047.2's OPEN).
- **P-13 (M0 / W0-M0-a or operator).** Add edges BD-0065.2 → BD-0025.2 and BD-0065.2 → BD-0025.5. Rule 34 was checked clean.
- **P-14 (operator).** Remove the stale edge BD-0065 → BD-0053 (its e2e is artifact-only).
- **P-15 (operator).** §14.3's `SourceId`/`SchemaVersionId` against Waybill's `SrcId`/`SchemaVersion`.
- **P-16 (M1 owner of BD-0159).** Add the smeared-stamp cutoff case, PO-DET-7, and a [contract] edge to BD-0345.
- **P-17 (operator).** `EvidenceRead` is used by BD-0019.3 but declared by the later sibling BD-0019.4. Either move the declaration to BD-0019.3, or narrow its inputs.
- **P-18 (operator).** `ResolvedCheck` is used at M0 (BD-0019.4, BD-0021, BD-0021.1, BD-0021.2) but declared only by BD-0069 (M1). Declare it in BD-0019.4, with BD-0069 and BD-0319 quoting it.
- **P-19 (M1 owner of BD-0159).** State the `CellFault` → `SlotFault` mapping when the store-backed forecast port lands.
- **P-20 (operator).** BD-0023.1's renderer sweep names renderers in `frr-harness` (BD-0320) and `frr-verbs` (BD-0052), which `frr-claim`'s tests cannot reach. Choose where that sweep runs.
- **P-21 (operator).** Extend OR4-09 to BD-0014's `Refusal`, `RefusalCode` and `RefusalBasis` types, so that a bead naming them is satisfied by reach.
- **P-22 (W0-M0-a).** BD-0007.2's downstream list should name BD-0026, which has a direct [contract] edge since this round.
- **Possible (W0-M0-a).** Reconcile BD-0062's and BD-0347's KILL-SUITE-2 event names.

## Steady-state signal

- (a) material **58**, (b) editorial **23**, (c) read in full and unchanged **13**, out of 94.
- 43 of the 58 material changes came wholly or partly from fresh reading. The 15 that did not came from digest rows, operator rulings or the audit: BD-0012.5, BD-0012, BD-0012.4, BDX-0010, BD-0029, BD-0346, BD-0025.2, BD-0025, BD-0025.4, BD-0024.1, BD-0068, BD-0047, BD-0049, BDX-0002 and BD-0018.
- **Not converged; a round 5 is needed.** Fresh reads in this round still found real defects:
  - a second declaration (`RecordStamp`);
  - types used at M0 but declared only later (`ResolvedCheck`, M1) or by a later sibling (`EvidenceRead`);
  - a §35.2 layer violation (`frr-store` types in `frr-claim`);
  - type aliases (`Ratio`, `Prob`, `Level`);
  - RC-151 and RC-152 contradicting each other between beads;
  - wrong counts (mutants, `cab_step` fields, e2e denominators);
  - many CV-13 direct edges missing behind parent edges: 25 of the 29 edges came from fresh reading (the other four are A-02 and OR4-11).

  A round 5 should re-read at least the WP-04 and WP-06 beads (BD-0019…BD-0030 and their children) once P-17, P-18 and P-20 are ruled, because those rulings move declarations between these beads.
