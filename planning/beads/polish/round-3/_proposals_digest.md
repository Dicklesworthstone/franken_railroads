# Polish round 3: proposals digest (for operator rulings)

Compiled read-only from the 14 finished round-3 scope logs (W0-M0-a, W0-M0-b, M1-a…M1-d, M2-a…M2-c, M3-a, M3-b, M4, M5-M6-MP-a, M5-M6-MP-b), `_operator_rulings.md` (OR3-01…OR3-08, OR3-04 as amended, and the operator queue) and `_operator_applied.md` (OR3-Q1, ER-E2E, OR2-08, OR3-04, OR3-07, OR3-08, OR3-Q2). No tracker mutation was made.

**Tracker state used:** `.beads/beads.db` opened `mode=ro`, read after the operator's round-close applies (last change 18:07 UTC). It holds 1142 issues, all open: the 1130 in `_partition.json` plus 12 round-3 children (BD-0111.7, BD-0168.7–.12, BD-0189.10, BD-0190.3, BD-0236.3, BD-0256.1, BDX-0031). It has 2847 blocking edges and 1075 parent-child edges. There are 1023 round-3 blocking edges: 1013 by the 14 scope actors and 10 by `polish-r3-operator`. Every one of the 1023 carries `plan`, `purpose` and `why` metadata (scan for this digest). `check_tracker.py` was not run for this digest.

**Method.**
- Edge checks use a scratch copy of `check_tracker.py`'s br semantics: a child inherits its ancestors' blockers, and depending on an issue means depending on its whole subtree.
  - *exists* means a direct edge (for BDX-0010 rows, a parent's direct edge counts, because the child inherits it); *reached* means the target is already in the dependent's closure.
  - *cycle-safe* means no member of {target and its subtree} reaches {dependent and its subtree}.
  - *milestone-ok* means no subtree member of the target has a later `ms:` (W0 < M0 < M1 … < M6; MP is unordered).
  - *rule-34-ok* means that, with the edge added, no closure of BD-0331, BD-0332, BD-0328, BD-0329, BD-0330 or BD-0082 gains a `wp:WP-07` issue, BD-0036 or BD-0305. Today's closures are clean, and their sizes (255, 257, 53, 55, 105, 55) match M1-a's log.
- "Still needed?" and every status come from regex searches of each target's current description for the fix's key text: **yes** means the key text is absent. It is a strong hint, not a full re-read.
- BDX-0010's code rows were parsed from its current description (4-column rows; 63 codes). "Listed" means the bead appears in that code's row.
- Group A-02 is a heuristic. It covers beads whose text puts a BDX-0010 code after "code", "refusal", "refused with", "row", "RC-" or "exit 3", that have no direct or inherited edge to BDX-0010, and that are not parents whose own children hold the edge. A sample read showed a few false positives ("with 160 h", "153 covered"), and those were removed by narrowing the pattern.
- Scope assignment uses `_partition.json`. A child not listed belongs to its parent's scope. BDX-0031 is assigned to M3-b and BD-0111.7 to M1-b.
- Epistemic labels are kept as the logs state them. No RC number is proposed. Codes are cited only where BDX-0010 or BD-0014 already has the row.

**Status legend:** **open**; **done** (applied by a later scope or the operator); **ruled** (OR3-nn); **partly**; **conditional**; **not needed**.

## Count summary

| Group | Rows | Breakdown |
|---|---|---|
| A. New edges | 13 | 5 open, 1 partly, 3 conditional, 1 done, 2 not needed, 1 ruled (OR3-04). The four batch rows stand for 26, 36, 9 and 10 edges |
| B. Edge removals, reversals, metadata | 5 | 1 open (BD-0293 → BD-0049, added against the proposal), 3 done by the operator, 1 ruled (OR3-04 amended: keep) |
| C. Producer-side text fixes | 116 | 55 still needed (2 of them optional), 16 partly, 7 conditional on an F ruling, 34 done, 4 ruled (OR3-05, OR3-06) with text not yet changed |
| D. Registry additions | 19 | D.1: 9 verb or flag rows (2 already in BD-0052). D.2: 7 emitter rows (1 done, 2 partly, 1 conditional on A-02). D.3: 3 conditions with no code, all already on BDX-0010's review list |
| E. Plan errata | 5 | all open |
| F. Rulings needed | 22 | all open; the items already settled by OR3-01…OR3-08 are listed at the end |
| G. Rule slips and incidents | 13 | 3 tracker inconsistencies (1 from the ER-E2E batch, 2 left by the ruling order), 1 cross-scope process gap, 8 scratch or process slips (none lost data), 1 clean metadata check |

**Five items most in need of the operator** (also in the report):
1. **B-01.** BD-0293 → BD-0049 was added by the ER-E2E batch. W0-M0-b P-1 asked to skip it, and BD-0293's own text says its record is due 2026-12-07, "before BD-0049's M0 runner can be waited on".
2. **A-01, A-02, D-14, D-15 and C-52: OR3-04 (amended) follow-through.**
   - Five scopes worked under the first text: M1-c, M2-b, M2-c, MP-a and MP-b.
   - 26 named emitters have no direct or inherited BDX-0010 edge. All 26 edges are safe.
   - 36 more beads look like emitters.
   - 29 holders of a direct edge are missing from every `contexts` row.
   - Six M1-c beads still say "BDX-0010 needs no edge".
   - A batch rule, like `rc_rule`, would close this faster than per-scope edits.
3. **F-04, F-05, F-07, F-08: declarer conflicts.**
   - `EvalCap`: BD-0126.1 or BD-0127.
   - The `BeliefObject` family: BD-0126.1 or BD-0378.1. Each says it is the declarer.
   - `Signature`: BD-0012.5 or BDX-0012.
   - `GateReceipt`: BD-0005 or BD-0320. W0-M0-a's log and the tracker text disagree.
   - C-01, C-26, C-27, C-42 and C-57 wait on these rulings.
4. **F-01 with F-19: kill judgments at exits.**
   - F-01: who is the filer of the implicit CV-10 `m<n>-exit-kill-judgment` key? BD-0005.1 marks it "DESIGN, HYPOTHESIS until the operator rules otherwise", and three scopes asked.
   - F-19: must every exit judge every "—" kill?
5. **Rulings that the tracker text still contradicts:**
   - C-74: BD-0365 and BD-0365.1 still prescribe the dev-dependency on `frr-net` that OR3-05 forbids.
   - C-108: BD-0402.2 still files the GATE-GEN-SEAL family record, against OR3-06.
   - C-109 and A-08: the BD-0402 gate child does not exist yet.
   - C-83: BD-0224 cites `m2-exit-ledger` as "BDX-0019's declared key", but BDX-0019 now declares only `ci-standing` and `m0-exit-ledger`.

## A. New edges

| # | From (key, id, ms) | To (key, id, ms) | Purpose | Why | Sources | Exists? | Cycle-safe? | Milestone-ok? | Rule-34-ok? |
|---|---|---|---|---|---|---|---|---|---|
| A-01 | **Batch, 26 beads** named as emitters in BDX-0010's rows. W0-M0-b: BD-0025, BD-0025.2, BD-0025.3, BD-0025.4, BD-0027, BD-0029.4 (M0). M2-a: BD-0185.2, BD-0186.2, BD-0187, BD-0187.1, BD-0187.2, BD-0187.3, BD-0189, BD-0190.1, BD-0298.3, BD-0363.1 (M2). M2-b: BD-0203.1, BD-0203.4, BD-0203.5, BD-0206.4, BD-0291, BD-0321 (M2). M3-a: BDX-0028 (M3). MP-b: BD-0313.2, BD-0313.3, BD-0315.2 (M5) | BDX-0010 (frr-877.15, M0) | contract | emits or asserts a conversion-proposed code. OR3-04 (amended): every such bead "keeps or gets a direct CV-13 edge to BDX-0010" | OR3-04 amended; M2-a P6; check for this digest | no (none of the 26); all reached. **open** | yes (all 26) | yes | yes |
| A-02 | **Batch, 36 beads**, heuristic; confirm that each emits or asserts the code before adding. M1-a: BD-0089 (258), BD-0169.1 (865). M1-b: BD-0070 (250, 251, 862), BD-0111.6 (540), BD-0147.4 (257). M1-c: BD-0168.9 (154), BD-0273 (630). M2-a: BD-0189.1, BD-0189.3, BD-0189.4 (860), BD-0289.2 (260), BD-0368.3 (271, 272). M2-b: BD-0199 (162, 164, 165), BD-0199.3 (162, 163, 165), BD-0199.5 (164), BD-0200.2 (164), BD-0200.5 (163, 164, 165, 167, 256, 271), BD-0201.1 (168), BD-0202.3 (165), BD-0203 (258), BD-0207 (258), BD-0291.4, BD-0321.3 (860). M3-a: BD-0226.1 (868), BD-0228.4 (261, 860), BD-0267.2 (256), BD-0276.3 (860). M4: BD-0372.1 (265). MP-a: BD-0386, BD-0387 (273). MP-b: BD-0250.2 (330), BD-0250.3, BD-0251.4 (267). W0-M0-b: BD-0023.2 (151), BD-0029 (250), BD-0346 (160, 161, 543) | BDX-0010 (frr-877.15, M0) | contract | same rule; the codes in brackets are the ones found in each text | scan for this digest; M2-a P6 named BD-0289.2 and BD-0368 | no (none of the 36); all reached. **conditional** (emitter status) | yes (all 36) | yes (MP unordered for BD-0250.x, BD-0251.4) | yes |
| A-03 | BD-0363 (frr-6w3.11, M2) | BD-0157 (frr-uv3.5, M1) | qualification | it reuses BD-0157's exact `Normal` oracle conventions; the alternative is to drop the reuse claim | M1-d P-7 | no; not reached. **open** | yes | yes | yes |
| A-04 | BD-0366 (frr-481.7, M2) | BD-0353 (frr-1f0.7, M1) | qualification | it must reproduce FX-KERN-18 | M1-d P-8 | no; not reached. **open** | yes | yes | yes |
| A-05 | BD-0149 (frr-2hg.1, M1) | BD-0140 (frr-om2.1) or BD-0140.1 (frr-om2.1.1), M1 | contract | `DecisionCard.cost_levels_used` names `DecisionCostLevel` | M1-d P-9 | no; neither reached. **open** | yes (both) | yes | yes |
| A-06 | BD-0242 (frr-s6k.1, M3) | BD-0236.2, BD-0227.1, BD-0227.2, BD-0227.3, BD-0227.4, BD-0276.3, BD-0323, BDX-0018, BDX-0028, BD-0371.2 (all M3) | qualification | records the M3 exit review cites (C-70) | M3-a 13 | BD-0323, BDX-0018 and BDX-0028 exist. Six are reached only: BD-0236.2, BD-0227.1–.4, BD-0276.3. BD-0371.2 is not reached. **partly** | yes (all 10) | yes | yes |
| A-07 | BD-0372 (frr-idd.3, M4) | BD-0375 (frr-idd.6, M4) | qualification | NS-11 v1 may show atlas regions only if GATE-DEC-4 passes; otherwise state that the two are independent (F-21) | M4 P13 | no; not reached. **conditional** on F-21 | yes | yes | yes |
| A-08 | BD-0263 (frr-t65.1, M6) | the new gate child of BD-0402 (frr-oma.21, M6) that OR3-06 creates | qualification | cites the `gen:mine-rail/v1` family record and writes `uses/M6-exit/GATE-GEN-SEAL.md`; BD-0263's risks already say so | MP-b P12; OR3-06 | the child does not exist yet. BD-0263 → BD-0402 exists, so the child will be reached through the parent's subtree. **conditional** | yes (BD-0402) | yes | yes |
| A-09 | BD-0250.1, BD-0250.4, BD-0251.2 (MP), BD-0258.2 (M6) | parent-level producers they name, "such as" BD-0064, BD-0068, BD-0025 and BD-0044 | contract | CV-13 tail; the pairs are not itemised | MP-b P14 | not run (the pairs are not listed). **open**, own scope | — | — | — |
| A-10 | **Batch, 9 beads**: BD-0243.2, BD-0248.1, BD-0248.2, BD-0254, BD-0373.2, BD-0375.2, BD-0377, BD-0308, BD-0308.3 (M4) | BD-0049 (frr-rlt.3, M0) | qualification (CV-5 runner) | they ship §45.2 scripts that round 3 added or moved | M4 P2 | no; all reached. **not needed** (satisfied by reach; the ER-E2E batch added only BD-0293) | yes | yes | yes |
| A-11 | BD-0064 (frr-kao.2, M0) | BD-0053 (frr-98u.2, M0) | build (CV-5 Cab) | its steps 1–3 run `frr doctor`; the `cab_rule` pattern misses the "- Step 1 `cab_step`" format | W0-M0-a 1 | yes. **done** (OR3-Q1). Scan for this digest: every bead that logs a `cab_step` reaches BD-0053. The 11 that do not (BD-0011, BD-0048, BD-0049, BD-0052, BD-0059, BD-0062, BD-0071, BD-0081, BD-0292, BD-0327, BDX-0002) mention `cab_step` only to say there is none | yes | yes | yes |
| A-12 | BD-0203.5 (frr-bf5.1.5, M2) | BD-0206.4 (frr-bf5.4.4) and BD-0208.2 (frr-bf5.6.2), M2 | contract | reads them at run time | M2-b §2 (not added) | no; not reached. **not needed**: each would close a cycle, and BD-0203.5's text records the run-time read | **no** (both) | yes | yes |
| A-13 | beads that cite refusal codes | BDX-0010 | contract | should an RC row count as a CV-13 check key (M2-a)? M1-a also withdrew its review of BD-0169.5 → BDX-0010 | M2-a P6; M1-a P-12; M1-c P2 | **ruled (OR3-04, amended)**; the remaining work is A-01 and A-02 | — | — | — |

## B. Edge removals, reversals and metadata fixes (operator only)

| # | Edge (key → key, ids) | Proposal | Current metadata | Sources | Status |
|---|---|---|---|---|---|
| B-01 | BD-0293 → BD-0049 (frr-rlt.6 → frr-rlt.3) | **Remove.** BD-0293 is GATE-HARN-1's week-one gate, due 2026-12-07. Its CV-15 e2e runs on BD-0007.3's Week-0 runner, and BD-0293 → BD-0007.3 [build] exists. Its text says: "The record is due 2026-12-07, before BD-0049's M0 runner can be waited on, so this gate's e2e runs on the Week-0 runner" | `{"plan": "polish round 3 (operator ruling)", "ruling": "ER-E2E", "purpose": "qualification", "why": "ships a §45.2 script (CV-5)"}`, `polish-r3-operator`, 18:06 UTC | W0-M0-b P-1; `_operator_applied.md` ER-E2E | **open**. The edge is cycle-safe and M0 → M0, and only BD-0293 newly reaches BD-0049 through it (BD-0012 already did). But it makes the dated week-1 gate wait on the M0 runner |
| B-02 | BD-0184 → BD-0120 (frr-hn8.3 → frr-u6r.16) | remove | — | M2-c P1 | **done** (OR3-07) |
| B-03 | BD-0074 → BDX-0007 (frr-neo.10 → frr-neo.12) | remove | — | M1-c P1 | **done** (OR3-08) |
| B-04 | BD-0108.1 → BD-0103 (frr-u6r.4.1 → frr-dqw.2) | the why-text still named `MowRef` | re-added as contract, with `WindowId` why-text | M1-b P3; M1-c P8 | **done** (OR3-Q2) |
| B-05 | BD-0082.1, BD-0082.2, BD-0082.4, BD-0084, BD-0330, BD-0168.8 → BDX-0010; BD-0168.8, BD-0168.9 → BD-0014 | listed "for the operator" under the first OR3-04 text | `polish round 3`, contract, CV-13 why-texts | M1-c P2 | **ruled (OR3-04, amended)**: the edges stand. The bead texts still need C-52 |

## C. Producer-side text fixes in another scope's bead

Grouped by the scope that owns the target bead. Rows marked "own" are a scope's own round-4 items, listed so the assignment is complete.

### W0-M0-a

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-01 | BD-0005 | Mark its `GateReceipt` block as reproduced from BD-0320. Its own Out-of-scope already says "the `GateReceipt` Rust types (BD-0320)". Also realign the drifted `scope` comment, which carries "(r5)" where BD-0320's has none | M1-a P-3; W0-M0-a 7 (contrary reading, F-08) | **yes**: the block is unmarked and drifted; conditional on F-08 |
| C-02 | BD-0005.1 | Key-file schema in the OR3-02 shape (`[keys.<check-key>]` with `filer`), a wrong-filer rule, counter and fixture rows, and table immutability per filer | M1-a P-2; M1-d P-4; M2-a P4; M2-c P2; M3-a 1; M5-M6-MP-a P6; M4 P4 (first half); M5-M6-MP-b P13 | no: **done** (`_schema.toml`, `ledger/wrong-filer`, `ledger/key-table-mutated`, cases 17–18). The implicit-key filer is F-01 |
| C-03 | BD-0032, BD-0032.1 | Name BD-0024.1 (`frr-store`) as the declarer of `BlobStore` and `BlobRef`. BD-0032.1's quoted block still says "BD-0025.2 declares the types", and BD-0025.2 now imports both from BD-0024.1 | W0-M0-b P-15; W0-M0-a 4 | **yes** |
| C-04 | BD-0059 | Downstream list: add the `xtask gate-record` rule registrants BD-0193.1, BD-0198, BD-0218 and BD-0297 (M2-c), and BD-0323 and BD-0371.2 (M3-a). Today it names only BD-0120 and BD-0184. Homing the tool at M0 (M1-b P1) is done | M2-c P3; M3-a 16 | **yes** |
| C-05 | BD-0327 | `TopologyLineage::Generated { grammar, parameters }` and `ProjectedMeso { meso_receipt }` (HYPOTHESIS). Today it has `Generated { grammar: ContentHash }` only. BD-0237.2's side is done (C-96) | W0-M0-b P-3 | **yes** |
| C-06 | BD-0327, BD-0333.3 | OR3-05 text: the crate-closure checks read `cargo metadata` for normal and build dependencies only, and a test that needs parser output uses a committed fixture | OR3-05 (M2-a P10) | **ruled (OR3-05)**; text not yet changed |
| C-07 | BD-0003.3, BD-0003.5, BD-0003.9, BD-0003.11 | These precede the registry (the OR3-04 batch was refused for cycles). Check that each only cites its `RC-` code, as a fixture or example, and never reads a row of `registries/refusals.toml`. Where one does, move the code into the bead's own fixture | operator queue (OR3-04 dry run) | **yes** (round 4) |

### W0-M0-b

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-08 | BD-0012.5 | Give `Mode` and `Target` an M0 home in `frr-core`. BD-0052 (M0) imports them, and only BD-0122 (M1) declares them ("operator or W0-M0-b") | W0-M0-a 3 | **yes** |
| C-09 | BD-0012.5 | Declare `LawVersionId` in `frr-core::key`. It has M0 users in BD-0041 and BD-0041.5; `frr-regime` and `frr-crew` then import it. BD-0095.1's item cannot close until then | M1-d P-2 | **yes**: no bead declares it |
| C-10 | BD-0012.5 | Give `ScenarioId` and `ScenarioSetDigest` a home in `frr-core::key` (suggested) | M5-M6-MP-a P2 | **yes**: no declarer |
| C-11 | BD-0012.5 (`frr-core`) | Move `UseScope` and `ReadSetRoot` to `frr-core`. Today BD-0250.2 (M-P) declares them, and M2's BD-0295.1 cannot reach it | M5-M6-MP-b P1 | **yes** |
| C-12 | BD-0012, BD-0012.3, BD-0012.4, BD-0013, BD-0013.1, BD-0013.2, BD-0047, BD-0049 | The same precedes-the-registry check as C-07 | operator queue (OR3-04 dry run) | **yes** (round 4) |
| C-13 | BD-0014 | Cite BD-0168.9 (the run), not BD-0168.3 (CV-15 split) | M1-c P7 | **yes**: it still names BD-0168.3 |
| C-14 | BD-0024.1 | Rename the `frr-store` `IdemStore` row trait, which clashes with BD-0054's `IdemStore`. State that `IdemRow.disposition` holds BD-0054's canonical `frr.idem.disposition/1` bytes, opaque to the store (C-04, the store's half; no edge) | W0-M0-a 5 | **partly**: the field now holds "the canonical bytes of Cab's `DurableDisposition`", but the trait is not renamed and the schema id is absent |
| C-15 | BD-0052 | The "Beads still using the old spelling" column is stale. BD-0026, BD-0027, BD-0025.5, BD-0029, BD-0029.5, BD-0072, BD-0072.3, BD-0161 and BD-0162 no longer use the old spellings. BD-0362.2 still writes `src.candidate.admit` but is not in the map | W0-M0-b P-9; scan for this digest | **yes** |
| C-16 | BD-0065.1 | `FamilyManifest` is declared both here and in BDX-0024 (M1-c), and this copy is unmarked. Keep one declarer | M5-M6-MP-a P1 | **yes** |
| C-17 | BD-0320 | Confirm the CLI `frr-harness exit-eval M0`, and a decision report that lets a gate bead check that no `GateUseDecision` is unmet because of a defect in its own receipt. BD-0035, BD-0042 and BD-0059 step on that report (HYPOTHESIS) | W0-M0-a 9 | **yes**: the text still reads "HYPOTHESIS: `frr-harness exit-eval <milestone>`" and has no decision report |
| C-18 | BD-0328 | `NetworkRealization` should name a per-table provenance field (synthetic card or Fieldbook ensemble) that BD-0111.7's `InfraBasis` reads. BD-0066 and BD-0082.1 fill it for Roadbed-derived worlds | M1-b P8; M1-c P14 | **yes**: it lists `{ graph, inherited, infra }` only |
| C-19 | BDX-0002 | Optional: rerun BD-0011's `e2e/w0_gate_ep724_archive.sh` on the shared runner at M0, with `reruns: BD-0011` (CV-11) | W0-M0-a 10 | **yes** (optional) |
| C-20 | BDX-0010 | Line 178: the planted sim-only verb is BD-0235.2's and runs in BD-0236.3, not BD-0236.2 | M3-a 11 | **yes**: the text still says "BD-0236.2's planted verb" |
| C-21 | BD-0025.2 | Import `BlobStore` and `BlobRef` from BD-0024.1 | W0-M0-a 4 | no: **done** |
| C-22 | BD-0068 | State that BD-0068 creates GATE-HARN-2.toml and GATE-HARN-4.toml if it files first | M1-d P-4; M3-b P6 | no: **done** |
| C-23 | BDX-0019 | `GATE-EPI-7.toml` holds only `[keys.ci-standing]` and `[keys.m0-exit-ledger]`, and each exit appends its own table | M4 P3; M1-d P-10 | no: **done** |
| C-24 | BD-0346, BD-0012.3, BD-0062, BD-0347 | `MoneyFault` gets one declarer, and the admission-type copies get OR3-01 markers | M2-c P5; W0-M0-a 7 | no: **done** |

### M1-a

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-25 | BD-0089 | Pin the `AuditReceipt`'s blocked scopes per jurisdiction, with `LawVersionId` rows | M2-b P1 | **partly**: it has the blocked scopes and a per-jurisdiction denominator, but no `LawVersionId` |
| C-26 | BD-0126.1 | Mark its `EvalCap` copy as a quote of BD-0127 | M1-c P10; M5-M6-MP-a P1 | **conditional** on F-04 (M1-a P-6 says BD-0126.1 is the declarer) |
| C-27 | BD-0126.1 | `BeliefObject::LawFamily` and `SupportSet` name `FamilyMember`, `FamilyBasis` and `SupportPoint`. Either declare them or state that the variants are staged until M4 | M4 P5 | **conditional** on F-05: BD-0126.1 now says it declares them, and BD-0378.1 says no other bead does |
| C-28 | BD-0126.2 | State how a `DH-*@1` default is invoked from outside `frr-gym` (OR2-27). BD-0194.3's call path is HYPOTHESIS until then | M2-c P8 | **yes** |
| C-29 | BD-0169.1 | Give the `TaskProgram` quote an OR3-01 marker ("Reproduced from BD-0126.1 …") | M3-a 15 | **partly**: it says "owned by BD-0126.1 and filled by BDX-0030; do not alter here", not the OR3-01 wording |
| C-30 | BD-0180 | V1–V11 → V1–V12 | W0-M0-b P-5 | **yes** |
| C-31 | BD-0290.3 | `frr src rebuild` → BD-0052's consolidated spelling | W0-M0-a 11 | **yes** |
| C-32 | BD-0337 | The same OR2-01 consumer text as BD-0365: `RailProfile` is BD-0327's type, and BD-0305 builds the values. C-49's condition does not hold here either | M2-a P11 | **yes** |
| C-33 | BD-0134 | Write `[keys.native-projection]` with `filer = "BD-0134"`, and say that the register's BD-0215 files through BD-0215.3 | M1-c P4; M2-b P10 | no: **done** |
| C-34 | BD-0175 | Cite `native-projection` (not `native-receipt`) and BD-0168.6's `cli-projection`, and name BD-0215.3 | M1-c P5; M2-b P10 | no: **done** |
| C-35 | BD-0335 | Name BD-0194.1 as the M2 declarer, in OR3-01 wording | M2-c P14 | no: **done** |
| C-36 | BDX-0030, BD-0126, BD-0126.1, BD-0129, BD-0171 | OR3-01 markers on quoted types | M3-a 15; W0-M0-b P-16 | no: **done** per M1-a's log (BDX-0030 "Reproduced from BD-0126.1"). BD-0126.1's `EvalCap` is separate (C-26) |

### M1-b

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-37 | BD-0106 | Declare §15.8's `ActionBody`, `CrewCallAction` and `TripPlanIssue` in code. Today only BD-0126.3 declares them, and its lines differ from §15.8 (`Movement(AuthorityRequest)`, `Hold { train, until }`, `Possession(TrackTimeWindow)`). BD-0126.2 uses `car: CarId` | M1-a P-7 | **yes** |
| C-38 | BD-0135.2 | Name BD-0126.1 as the declarer of the quoted `Requirement` (and the other `frr-gym::task` types), and check for drift | M3-a 15; M1-a P-6 | **partly**: it says "contract owned by §28.7; reproduced verbatim" but names no declarer |
| C-39 | BD-0136 | The same for its `ValueSpec` copy | M3-a 15; M1-a P-6 | **yes** |
| C-40 | BD-0135.3 | Declare or import `ClaimText`, `StudyType` and `QualificationProgramRef`. Only BD-0225.3 and BD-0267.3 (M3) declare the first two, and no bead declares the third | M3-a 9 | **yes** |
| C-41 | BD-0135.3 | Markers: `InterventionMode` (BDX-0012) and `ComputeLedger` | M1-c P10; M1-a P-6 | **partly**: `ComputeLedger` names `frr-gym::task`; `InterventionMode` is listed as a `frr-core` import (CX-x2-25) without its declarer |
| C-42 | BD-0135.6 | Quote `BaselineRule` and `EndpointVector` from BD-0126.1 | M1-a P-6 | **conditional** on F-11: BD-0126.1 declares neither in code |
| C-43 | BD-0139 | State that it creates `registries/gate_keys/GATE-ARENA-2.toml` (first filer, fixture key) and that BD-0227.2 appends to it | M3-a 3 | **partly**: the creation is stated, but BD-0227.2 is not named as the appender |
| C-44 | BD-0147 | Optional: line 98 could cite BD-0209.3's dated first-run receipts, which now measure T-ECON-9 (OR2-26) | M2-a P5 | **yes** (optional): it names BD-0209.3 as owner only |
| C-45 | BD-0305, BDX-0022 | `net.rail_profile` → BD-0052's consolidated spelling | W0-M0-a 11 | **yes** |
| C-46 | BDX-0020 | The `RecipeBody` copy has drifted from BD-0019.4: it has `start_event: Option<EventRuleRef>, end_event: …` where the producer has `start_events: BTreeSet<EventRuleRef>` | W0-M0-b P-17 | **yes** |
| C-47 | BD-0343 | Receipts `…/BD-0343/<date>-dr-case-2.json` and `-dr-case-3.json`, with BD-0227.4 as their consumer | M3-a 14 | no: **done** |
| C-48 | BD-0075, BD-0076, BD-0077, BDX-0004 | Harness commands are logged as `artifact_step`s (CV-8), never as `cab_step`s | W0-M0-a 12 | no: **done** |
| C-49 | BD-0112 | Make the forward reference to `WaitRef` and `MechanismPatch` and its staging explicit | M4 P7 | no: **done** ("staged M4–M5 (BD-0382); refused as ill-typed until then") |
| C-50 | BD-0111.1 | The GATE-INF-RULES enforcing child (OR2-15) | M1-a P-10; M3-a 19 | no: **done** (BD-0111.7) |
| C-51 | BD-0071 | Realign its `GateReceipt` copy to BD-0320's text (OR3-01) | M1-a P-3 | no: **done** |

### M1-c

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-52 | BD-0082.1, BD-0082.2, BD-0082.4, BD-0084, BD-0330, BD-0168.8 | Replace the first-text OR3-04 notes ("BDX-0010 needs no edge … listed for the operator") with the amended ruling: the direct edges stand | OR3-04 amended; B-05; scan for this digest | **yes** (own) |
| C-53 | BD-0103 | Declare `WindowId`. The bead uses it as `WorkWindow.id` and calls it "this bead's `WindowId`", but no bead declares it | operator queue | **yes** |
| C-54 | BD-0122 | Carry the release-type field lists itself, because BD-0234.x now quote them from the BD-0234 epic | M3-a 8 | **partly**: it enumerates the release types, but per-type field lists were not found |
| C-55 | BD-0122 | Carry the `StandingDelegation` field list, with `MonitorSpec` and `Caveat`. Until then, BD-0257.1 holds the contract | M5-M6-MP-b P2 | **yes**: only BD-0257 and BD-0257.1 declare them |
| C-56 | BD-0164.2 | Declare `GrantChannel` and `BootstrapLauncher`, which only BD-0250.1 (M-P) declares today | M5-M6-MP-b P3 | **yes** |
| C-57 | BD-0164.4 | "`EvalCap` is BD-0126.1's, not BD-0127's" | M1-a P-6 | **conditional** on F-04: the text says BD-0127's, matching the OR2-07 edge BD-0164.4 → BD-0127 |
| C-58 | BD-0164.5 | Correct the declarers: `IdemKey` is BD-0012.5's, and `RetryDisposition` and `RequestRef` are BD-0052's. Mark the `DurableDisposition` and `RetryDisposition` copies | W0-M0-a 6 | **partly**: the markers are present, but one sentence still calls all four "BD-0054's types" |
| C-59 | BDX-0021 | Rename `enum UnresolvedReason { CapReached, NonPointValue, ReplayFault }`; the plan reserves that name for `frr-core` (BD-0344) | M2-c P13 | **yes** |
| C-60 | BD-0330 | Two fixes. Line 18, "a later generated family version … files a new dated `generated` record", conflicts with its line 23 and with OR3-02. And the filer list names BD-0402.2, which OR3-06 replaces with the new BD-0402 gate child, so `mine-rail-v1` (DESIGN) becomes that child's key | M5-M6-MP-a P6, P9; OR3-06 | **yes** |
| C-61 | BD-0273 | State the frozen markup value of the commercial menu | M1-a P-9 (C-40) | **partly**: it is now "a freeze decision", with no number |
| C-62 | BD-0072, BD-0073, BDX-0006 | Move the WP-06 e2e scripts to `frr src admit`, `frr src poll` and `frr src query --reviews` `cab_step`s, and schedule BDX-0006's rerun bead | M1-c P13 | **yes** (own) |
| C-63 | BD-0103 | The `RestrictionCause` crate path | M1-b P6; M1-c P11 | no: **done** (BD-0221.1's type is now `SynRestrictionCause`) |
| C-64 | BD-0104 | V1–V11 → V1–V12 | W0-M0-b P-5 | no: **done** |
| C-65 | BD-0082, BDX-0021, BD-0082.1, BD-0165, BD-0166 | Cite BD-0328 item 6; BDX-0021's phases; declare `FxPathCard` and `FxPathSeries` verbatim; add OR3-01 markers | W0-M0-b P-7, P-8; M2-c P7; W0-M0-a 7 | no: **done** |

### M1-d

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-66 | BD-0081, BD-0081.3, BD-0081.2 | BD-0081 and BD-0081.3 should cite BD-0168.11, not BD-0168.5. BD-0081.2 should cite BD-0168.10, not BD-0168.4 | M1-c P7 | **yes** |
| C-67 | BD-0099 | Retarget its tests from "`xtask plan-check`'s gate-decision check", which no bead builds, to BD-0059's `xtask gate-record` | M2-c P4 | **yes** |
| C-68 | BD-0160 | Give the KILL-YC-1 table `filer = "BD-0160"`, and note that BD-0189.4 appends `[keys.m2-eis-proportional-baseline]` | M2-a P3 | **partly**: the filer is present, but BD-0189.4 is not named |
| C-69 | BD-0176 | KILL-AUTH-MATRIX is judged by BD-0125, its filer, under `matrix-expressiveness`, so cite that record. Keep judging KILL-EPI-3, KILL-RT-1 and KILL-RT-2 (OR2-04), and cite the gate children's records | M1-c P6 | **yes**: KILL-AUTH-MATRIX is not cited |
| C-70 | BD-0277.2 | `price_episode` is declared here and in BD-0169 (M1-a), and this copy is unmarked | M5-M6-MP-a P1 | **yes** |
| C-71 | BD-0176 | Keep a GATE-EPI-1 row; BD-0176 is now the only writer of `uses/M1-exit/GATE-EPI-1.md` | M1-b P12 | no: **done** |
| C-72 | BD-0095.2 | Limit test 12, `claim_source_m1_variants`, to M1 | M5-M6-MP-a P4 | no: **done** ("… at M1") |
| C-73 | BD-0319 | Label its `GateUseDecision` copy as BD-0320's | M1-b P2 | no: **done** |

### M2-a

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-74 | BD-0365, BD-0365.1 | OR3-05 says a test uses "a committed fixture file, never a dev-dependency on a parser crate. BD-0365 keeps its fixtures and needs no fallback." The text should say this | OR3-05; M2-a P10 | **ruled (OR3-05)**. The text still says "`frr-net` is a dev-dependency of `frr-micro`'s test target only" (BD-0365.1: "HYPOTHESIS that the closure checks exclude de[v-dependencies]") |
| C-75 | BD-0212.1 | Describe GATE-FA-1/2.toml in the OR3-02 shape as their first filer, and name BDX-0018 as the later appender of `m3-usd-cad` | M3-a 2 | no: **done** |

### M2-b

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-76 | BD-0222, BD-0222.4, WP-52 | `frr net milepost` → BD-0052's consolidated spelling | W0-M0-a 11 | **yes** |
| C-77 | BD-0361, BD-0361.1 | `frr src candidates` → the consolidated spelling | W0-M0-a 11 | **yes** |
| C-78 | BD-0362, BD-0362.2 | `src.candidate.admit` → the consolidated spelling. BD-0362.2 is not in BD-0052's map (C-15) | W0-M0-a 11; scan for this digest | **yes** |
| C-79 | BD-0215.3 | Append `[keys.licence-enforcement-m2]` and `[keys.decision-boundary-m2]` with `filer = "BD-0215.3"`; GATE-SUITE-ONEASUP in the `[keys.*]` shape | M1-a P-4; M5-M6-MP-b P6 | no: **done** |

### M2-c

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-80 | BD-0219, BD-0220 | `frr infer --stack` → the consolidated spelling. BD-0220's step also uses a `cab_step ×3` multi-invocation | W0-M0-a 11; scan for this digest | **yes** |
| C-81 | BD-0221.1 | The callers line should name BD-0243.2, BD-0245.2 and BD-0307.1, which now call `syn_guard` (C-73) | M4 P10 | **yes** |
| C-82 | BD-0224 | Cite the kill records by their new keys: KILL-YC-1 `m2-eis-proportional-baseline`; KILL-YC-3 and KILL-YC-4 `m2-hold-01-form54`; KILL-INF-2 `<method>-<regime>-<lane>`; KILL-YC-5 `t-yc-14-neighbour-skill`; KILL-EPI-5 `stream-<test>` | M2-a P1 | **partly**: only KILL-YC-5's key was found |
| C-83 | BD-0224 | Append its own `[keys.m2-exit-ledger]` table with `filer = "BD-0224"`, as BD-0176, BD-0242, BD-0249, BD-0256 and BD-0263 do | W0-M0-b P-11; M5-M6-MP-b P7; M4 P3 | **yes**. The text says "appended under BDX-0019's … declared key `m2-exit-ledger` (… this review names no key of its own)", but BDX-0019 declares only `ci-standing` and `m0-exit-ledger` (G-11) |
| C-84 | BD-0274 | E2E step 7 says "every other table has `filer = "BD-0252"`"; it should be BD-0252.3, the child that files GATE-YC-PARTNER | M5-M6-MP-b P6 | **yes** |
| C-85 | BD-0366.2 | V1–V11 → V1–V12 | W0-M0-b P-5 | **yes** |
| C-86 | BD-0295.1 | Import `UseScope` and `ReadSetRoot` from `frr-core` once C-11 moves them | M5-M6-MP-b P1 | **conditional** on C-11 |
| C-87 | BD-0274, BD-0275 | Mark the reads of BD-0288's receipt and BD-0311's record "read at its cutoff, not waited for (§44.4 rule 23)" | M2-a P12 | no: **done** |
| C-88 | BD-0221, BD-0184 | BD-0221's `frr gate eval` `cab_step` becomes an `artifact_step` (OR2-13); BD-0184 names BD-0059 as the builder of `xtask gate-record` | M2-a P8; W0-M0-a 8 | no: **done** |

### M3-a

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-89 | WP-66 | The script table lacks the M4 gate scripts `e2e/gate_harn8_v1_record.sh` (BD-0373.2, 6 steps), `e2e/gate_dec4_atlas_records.sh` (BD-0375.2, 5) and `e2e/gate_dec6_record.sh` (BD-0377, 5). Its `ns11_v1.sh` row should name BD-0373.1's rerun (`reruns: BD-0372.3`) | M4 P9 | **yes** |
| C-90 | BD-0228 | `InterchangeId` is declared here as `pub struct`, while BD-0143 (M1-d) calls it a `frr-core::key` newtype. It needs one declarer | M2-c P6 | **conditional** on F-15 |
| C-91 | BD-0228.3 | Mark the `FxPathSeries` copy as an OR3-01 quote of BD-0082.1 | M1-c P9; M4 P8 | no: **done**. Whether the `PendingPair` quote "matches" is F-20 |
| C-92 | BD-0236.2, BDX-0018, BD-0373.2, BDX-0026 | `key_files_exact` reads "the tables whose `filer` is BD-0236.2"; BDX-0018 appends `[keys.m3-usd-cad]`; BD-0373.2 appends `[keys.ns11-v1]`; BDX-0026 appends its regional tables | M5-M6-MP-b P5; M2-a P2; M3-a 4, 7 | no: **done** |

### M3-b

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-93 | BD-0230.5, BD-0231.1, BD-0231.4, BD-0239.1, BD-0240.3, BD-0299 | V1–V11 → V1–V12 | W0-M0-b P-5 | **yes** |
| C-94 | BD-0294 | Retarget its tests from "`xtask plan-check`'s gate-decision check" to BD-0059's `xtask gate-record` | M2-c P4 | **yes** (BD-0323 is done) |
| C-95 | BD-0242 | Carry its citations by record path, and judge KILL-AGENT-LLMOPS under the implicit `m3-exit-kill-judgment` key, adding no table to BDX-0028's file. Its edges are A-06 | M3-a 13 | **partly**: the CV-10 judgment of KILL-AGENT-LLMOPS is present; the record paths were not checked |
| C-96 | BD-0237.2, BD-0232 | BD-0237.2 never claims BD-0328's `Generated(grammar, parameters)` lineage; BD-0232's gate e2e no longer reads "Not applicable" | W0-M0-b P-3; M3-a 18 | no: **done** |
| C-97 | BD-0292 | Realign its `GateReceipt` copy to BD-0320's text | M1-a P-3 | no: **done** |

### M4

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-98 | BD-0374.3 | `decide atlas inspect` → the consolidated spelling | W0-M0-a 11 | **yes** |
| C-99 | BD-0245 | `frr eval h2h` → the consolidated spelling | W0-M0-a 11 | **yes** |
| C-100 | BD-0382.3 | Split e2e steps 4–7, each of which combines a restore and a run, as was done for BD-0385.3 and BD-0388.1 | M5-M6-MP-a P3 | **yes** |
| C-101 | BD-0375, BD-0375.2 | Describe `[keys.atlas-half]` with `filer = "BD-0375.2"`, and name BD-0393.2, not BD-0393, as the bead that appends `explanation-half` | M5-M6-MP-a P6 | **partly**: the filer is present, but BD-0393 is still named |
| C-102 | BD-0378, BD-0378.1 | Use `StreamId`, and quote `FamilyMember`, `SupportPoint`, `BeliefObject` and `BeliefProvenance` from BD-0126.1 and BD-0127 with markers | M1-a P-5 | **partly**: `BeliefTwin` and `BeliefProvenance` are marked as BD-0127's, but `StreamId` is absent. The `FamilyMember` family is F-05 |
| C-103 | BD-0376, BD-0376.1 | Their marked quotes of BD-0368's `CausalDecisionSpec`, `IdentificationBasis` and `ModelDisagreement` are reflowed or carry different comments | M2-a P9 | **conditional** on F-20 |
| C-104 | BD-0379 | Mark its `Deadline` copy | M1-a P-5 | no: **done** ("BD-0126.1 declares `Deadline`") |
| C-105 | BD-0249, BD-0244 | BD-0249 has its own `m4-exit-commit-mutation`, `m4-exit-commit-e2e` and `m4-exit-ledger` tables; BD-0244 appends its own GATE-KERN-8 tables | W0-M0-b P-11; M5-M6-MP-b P7; M2-c P15 | no: **done** |
| C-106 | BD-0308.3 | It still described a `[[key]]` row | M5-M6-MP-a P6 | no: **done** (no `[[key]]` remains anywhere) |
| C-107 | BD-0382, BD-0382.2 | Do not redeclare BD-0112's `Intervention`, `InjectAt` and `InterventionBody` | M1-b P10 | no: **done** (marked as reproduced from BD-0112) |

### M5-M6-MP-a

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-108 | BD-0402.2 | Stop filing the GATE-GEN-SEAL family record and its `[keys.mine-rail-v1]` table. BD-0402.2 keeps its card's CV-7 receipt and its verb-running e2e, and the new child cites that receipt | OR3-06; M5-M6-MP-a P8, P11 | **ruled (OR3-06)**. The text still files "the family-release GATE-GEN-SEAL record", and e2e step 5 checks it |
| C-109 | BD-0402 (new gate child) | Create a gate child that files the `gen:mine-rail/v1` family record (OR2-31), with an artifact-only e2e (CV-15) and its own key-file table (OR3-02) | OR3-06; operator queue | **ruled (OR3-06)**; not created |
| C-110 | BD-0354.3 | Cite BD-0147.1's test 16 as the known answer for its `Settled` mapping | M1-b P13 | **partly**: it cites BD-0147.1's contract, not test 16 |

### M5-M6-MP-b

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-111 | BD-0256 | Its M5-exit use list names epics as filers where a child files. Correct them: BD-0388 → BD-0388.3, BD-0391 → BD-0391.2, BD-0393 → BD-0393.2, BD-0396 → BD-0396.2, BD-0401 → BD-0401.3 | M5-M6-MP-a P7 | **yes** |
| C-112 | BD-0261 | "BD-0236: the GATE-AUTH-6 battery definition" should name BD-0236.3, with `reruns: BD-0236.3` | M3-a 6 | **yes** |
| C-113 | BD-0262.2 | Append its own `release-profile-isolation` table to GATE-AUTH-6.toml, and name its release-profile rerun `reruns: BD-0236.3` | M3-a 5 | **partly**: the record and table are present, but `reruns: BD-0236.3` is absent |
| C-114 | BD-0257.4, BD-0252, BD-0255 | Import `Connector` rather than redeclare it; BD-0252 and BD-0255 append their own `[keys.*]` tables | M3-a 10; M2-c P15 | no: **done**. The `Connector` declarer is F-10 |
| C-115 | BD-0260.1 | Mark `BuildClosure` and the related types as quotes of BD-0002 | W0-M0-a 7 | no: **done** |

### All scopes

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-116 | every e2e `artifact_step` | Each `artifact_step` carries the full Cab field set | W0-M0-b P-6 | **open**; a sweep, not regex-checked |

## D. Registry additions (no RC numbers proposed)

BD-0052 now registers `study.run --manifest <manifest>`, `--gate-use <use>` on the `infer` query, `eval.compare` and `run.batch` (with no `--replay`), and `world.new` (with no `--mechanism`). It does not register `gate.eval` (OR2-13) or `src.kills.evaluate` (F-02); the xtask harness commands are BD-0001 rows. BDX-0010's rows run 150–168, 250–274, 330–336, 420–422, 540–543, 630–632 and 860–872. Its 119 named emitters all reach it (OR3-04 amendment).

### D.1 Verbs and flags (BD-0052 rows; BD-0014 for the harness registry)

| # | Request | Sources | State |
|---|---|---|---|
| D-01 | `run.batch --replay <run manifest>` | M2-b P4 | **open** |
| D-02 | The `world.new --mechanism` flag. BD-0397.2, BD-0399.3 and BD-0401.1 use it, marked HYPOTHESIS | M5-M6-MP-a P10 | **open** |
| D-03 | The `frr study run --manifest` form | M5-M6-MP-a P10 | **done** (in BD-0052) |
| D-04 | BD-0221.1's `--gate-use` flag (CV-6) | M2-c P12 | **done** (in BD-0052) |
| D-05 | `src.kills.evaluate`: not registered, by analogy with OR2-13. If it is a product verb, the fallback is `src.admit` with `op = kills` (HYPOTHESIS). BDX-0007's kill evaluation waits on it | W0-M0-a 2; M1-c P13 | **open** (F-02) |
| D-06 | BD-0196 steps 5b (`rc320-cases`) and 7 (`washout-lost-lease`) are `cab_step`s that name no `frr` verb. The verbs are not in the plan, so BD-0014's verb table must supply them | M2-c open item | **open** |
| D-07 | BD-0195.1 names an `eval.compare` path that has no producer in M2-c's scope | M2-c open item | **partly**: BD-0052 registers `eval.compare`; its implementing bead was not checked |
| D-08 | D-10 is still undecided, so row C-78 stays open and BD-0388.1 keeps its labels | M5-M6-MP-a P5 | **open** |
| D-09 | Harness CLIs are not Cab verbs | W0-M0-b P-14 | **not needed** |

### D.2 Emitters to add to existing BDX-0010 rows (each checked against the current row)

| # | Code (existing row) | Emitters to add | Sources | State |
|---|---|---|---|---|
| D-10 | 258; 332; 420; 540; 860; 864; 865 | 258: BD-0087.3, BD-0090. 332: BD-0126.3. 420: BD-0169.5. 540: BD-0085. 860: BD-0126. 864: BDX-0030.1. 865: BDX-0030, BDX-0030.1 | M1-a P-1 | **open** (none listed) |
| D-11 | 265; 271, 272; 331; 860; 869, 871 | 265: BD-0374.1. 271 and 272: BD-0376.1, BD-0376.2. 331: BD-0379.3. 860: BD-0308, BD-0245.2. 869 and 871: BD-0245.1 | M4 P1; operator queue (W0-M0-b, round 4) | **open** (none listed) |
| D-12 | 258 | BD-0203.5, BD-0207 | M2-b P3 | **partly**: BD-0203.5 is listed; BD-0207 is not |
| D-13 | 863 | BDX-0028 | M3-a 17 (D-29, OR2-35) | **done** |
| D-14 | 860; 250, 251 | 860: BDX-0009, BD-0330. 250 and 251: BD-0025.2 | W0-M0-b P-10 | **partly**: BD-0330 is listed; BDX-0009 and BD-0025.2 are not |
| D-15 | per the text (to confirm) | Beads that hold a direct edge but appear in no row. Codes found in their text: BD-0055 (543), BD-0082.1 (540), BD-0082.2 (250, 540), BD-0082.4 (540), BD-0084 (268, 860), BD-0103 (420, 542), BD-0140.3 (165, 262), BD-0168.8 (none found), BD-0189.10 (860, 872), BD-0233.3 (258), BD-0233.4 (258, 861), BD-0242 (261, 866), BD-0383.1 (336, 871), BD-0385.1 (166, 273), BD-0385.2 (166), BD-0392.1 (159). With D-10 and D-11 this covers all 29 such beads | scan for this digest; OR3-04 amended ("`contexts` column lists every emitter") | **open** |
| D-16 | per A-02 | A-02's 36 beads, once each is confirmed as an emitter | A-02 | **conditional** |

### D.3 Conditions with no code (rows for BD-0014's process, beside OR1-21)

| # | Condition (emitter) | Sources | State |
|---|---|---|---|
| D-17 | A public-network claim attempted in a clean checkout without its adapter receipt (BD-0328's test 3 and e2e step 6) | W0-M0-b P-13 | **done**: on BDX-0010's review list ("a new 2xx row or an 8xx …") |
| D-18 | KILL-REG-1 public suspension: a public-scope regulatory-intelligence output for a suspended jurisdiction | M2-b P3 (round-2 D-34) | **done**: on BDX-0010's review list |
| D-19 | The GATE-INF-SYN class II restriction: a withheld functional on `frr infer query --gate-use` (BD-0221.1) | M2-c P12 | **done**: on BDX-0010's review list |

## E. Plan errata

| # | Plan section | Erratum | Sources |
|---|---|---|---|
| E-01 | §20.4–§20.6 (BD-0092) | Settle `roster::eligible` versus `check::call` for RC-402. BD-0126 and BD-0126.3 carry the interim reading as HYPOTHESIS | M1-a P-11 |
| E-02 | §15.5 (F D-3) | Add `MaxPlusRefusal::NotPeriodic` and `WorkBudgetExhausted`, and the `frr-maxplus` reason `PeriodicUnresolvedReason` | M2-c P10 |
| E-03 | §35.2 | `RegionId`'s home in `frr-kernel` is HYPOTHESIS; the fallback is `frr-core::key` | M2-c P11 |
| E-04 | §40.3, GATE-GEN-SEAL row | The row lists only BD-0084 and BD-0330, with "Before M1 sealed runs". Add BD-0308's gate child and, after OR3-06, BD-0402's new gate child, and widen the When cell | M4 P11 |
| E-05 | OR2-36's compiled errata file | `planning/PLAN_ERRATA_R7C.md` is not in the tree (checked: no errata file in the project). BD-0202, BD-0202.3 and WP-39 cite E-17 by number | M2-b P9 |

## F. Owner or operator rulings needed

| # | Question | Options in the logs | Evidence | Sources |
|---|---|---|---|---|
| F-01 | Who is the filer of the implicit CV-10 `m<n>-exit-kill-judgment` key, which has no table? | (a) the milestone exit review; (b) keep "only the presence of `filer` is checked" | BD-0005.1: "only the presence of `filer` is checked for it (DESIGN, HYPOTHESIS until the operator rules otherwise)" | W0-M0-a open point; M1-d P-4; M4 P4 |
| F-02 | Is `src.kills.evaluate` a product verb? | (a) not registered, a governance reading like OR2-13; (b) a product verb, with fallback `src.admit` `op = kills` (HYPOTHESIS) | not in BD-0052; BDX-0007 waits | W0-M0-a 2; M1-c P13 |
| F-03 | One spelling for conversion-proposed codes | (a) `RC-nnn`; (b) bare `nnn` | Written as `RC-`: BDX-0001 and BD-0346 (W0-M0-b); BD-0103, BDX-0006, BDX-0024, BD-0104, BD-0082.x, WP-21, BD-0273, BD-0084, BD-0330 (RC-860) and BD-0168.3 (M1-c). None was respelled | W0-M0-b P-4; M1-c P12 |
| F-04 | Who declares `EvalCap`? | (a) BD-0126.1; (b) BD-0127 | Both carry the same `pub struct EvalCap { sealed: () }`, both unmarked. BD-0164.4 and BD-0390.1 credit BD-0127, and the OR2-07 edge BD-0164.4 → BD-0127 exists | M1-a P-6; M1-c P10; M5-M6-MP-a P1 |
| F-05 | Who declares `BeliefObject`, `FamilyMember`, `FamilyBasis` and `SupportPoint`? | (a) BD-0126.1 (M1); (b) BD-0378.1 (M4), with BD-0126.1's variants staged | BD-0126.1: "These types are declared here from §27.8's text". BD-0378.1: "This bead declares `FamilyMember`, `FamilyBasis` and `SupportPoint`, which no other bead declares". `BeliefObject` appears in BD-0126.1, BD-0127, BD-0378 and BD-0378.1 | M1-a P-5; M4 P5; M5-M6-MP-a P1 |
| F-06 | The name `FamilyBasis` is declared in `frr-belief` (BD-0378.1) and in `frr_ledger::posting` (BD-0147.3) | rename one, or state the module paths | both declare it in code | M4 P6 |
| F-07 | Who declares `Signature`? | (a) BD-0012.5 ("DESIGN, BD-0135.3's sketch"); (b) BDX-0012 | BD-0135.3, BD-0257.2 and BD-0342 name BDX-0012. BD-0135.3, BD-0087.1 and BD-0327 also hold `struct Signature` blocks, and BD-0135.3's is unmarked | W0-M0-b P-18; M3-a 9; M5-M6-MP-b P4 |
| F-08 | Who declares `GateReceipt`, and `CheckKind`, `Denominator`, `HostAllocation`, `SampleRule` and `ScopeAxis`? | (a) BD-0005 (W0-M0-a's reading; BD-0320 then marks its copies); (b) BD-0320 (BD-0005 then marks its block, C-01) | BD-0005, BD-0071, BD-0175 and BD-0292 already say BD-0320 declares `GateReceipt` in `frr-harness::exit` | W0-M0-a 7; M1-a P-3 |
| F-09 | Where do `GateUseDecision` and `ResolvedCheck` live? | (a) BD-0320 in `frr-harness::exit`, as today; (b) one home below `frr-claim` and `frr-harness`, for example `frr-core` beside BD-0019.1, so that BD-0069's `FixtureGateUse` mirror can go | declared in BD-0320; BD-0069 and BD-0319 restate them (BD-0319's copy is now labelled) | M1-b P2 |
| F-10 | Who declares `Connector`? | (a) BD-0122 (`frr-authz`); (b) BD-0234.5 | It is declared in code in BD-0234, BD-0234.5 and BD-0257.4. BD-0257.2 and BD-0257.5 cite BD-0234.5 | M3-a 10; M5-M6-MP-b (BD-0257.x) |
| F-11 | Who declares `BaselineRule` and `EndpointVector`? | (a) BD-0126.1, as BD-0171 states; (b) BD-0135.6 | `BaselineRule` is declared in code in BD-0135.6 and BD-0171, and `EndpointVector` only in BD-0135.6. BD-0126.1 declares neither | M1-a P-6 |
| F-12 | Where do `impl ExposureLedger`'s methods live? | (a) an `frr-release` trait over the `frr-authz` type; (b) the ledger moves into `frr-release` | — | M3-a 8 |
| F-13 | Who owns `DelayVolumeFitRef` (the meso-fitted delay-volume functions for `ContinentalScenarioV0.delay_volume`)? | a BD-0191 child beside BD-0191.2 (suggested) | no declarer or producer | M1-d P-1; M2-c P9 (C-46) |
| F-14 | Is the `ForkPlan` shape chosen in BD-0126.1 (DESIGN) right? | §27.8's `branches: Vec<Proposal>, horizon: Tick` plus `k`, against BD-0127's earlier `Vec<AnswerBatch>` and `DurationMs` | — | M1-a P-8 |
| F-15 | Who declares `InterchangeId`? | (a) `frr-core::key`, as BD-0143 implies; (b) BD-0228 | BD-0228 holds the only `pub struct` | M2-c P6 |
| F-16 | Types with no declarer and no proposed home: `FirmId`, `FxReceiptRef`, `CompartmentId`, `PurposeId`, `AgreementRef`, `DialectId`, `AuthorizedExportRow`, `QualificationProgramRef` | name a home for each | none is declared in code anywhere; their uses mark the homes HYPOTHESIS | M5-M6-MP-a P2; M5-M6-MP-b P1; M3-a 9 |
| F-17 | CV-13 and foundation types: should consumers add direct edges to `frr-core` foundation declarers, such as BD-0012.1 (`EntityKey`), BD-0013.1 (`EventKey`, `ConsistRevision`) and BD-0015 (`DrawKey`)? Also confirm M2-a's CV-13 reading | (a) reach is enough (M1-b's practice); (b) direct edges (several scopes added them) | scopes differ | M1-b P4; M2-a P7 |
| F-18 | CV-13 exceptions beyond OR3-03 | Extend OR3-03 or confirm the exception for three cases: (a) unordered or conditional reads (the exits reading BD-0254, BD-0255, BD-0311, BD-0251.1 and BD-0251.3 under ID-54 and spine §9); (b) quoted owner rows that name producer types (BD-0256 and BD-0263 quoting WP-67 rows); (c) epics and WP beads naming their children's types (BD-0262, BD-0313, BD-0315, BD-0326, WP-59…WP-65) | edges were added on the children only | M5-M6-MP-b P9, P10, P11 |
| F-19 | Does every exit cite or judge every "—" kill (OR2-04 consistency)? | (a) every exit; (b) only the exits named | KILL-SEC-2 is judged only at M5 and M6, and KILL-SEC-1 only at M6. KILL-AUTH-MATRIX and KILL-CAB-UNIFIED are cited differently at BD-0242 and BD-0249 than at BD-0256 and BD-0263. KILL-SEC-2 has no named record or key | M5-M6-MP-b P8; M4 P14 |
| F-20 | What counts as a quote that "matches the producer's current text" (OR3-01)? | (a) byte for byte; (b) the field list, ignoring layout and comments | M2-a found reflowed or re-commented quotes in BD-0376, BD-0376.1 and BD-0228.3. W0-M0-b and M4 compared normalized text | M2-a P9 |
| F-21 | If GATE-DEC-4 fails and atlases stay internal, may NS-11 v1 (BD-0372) still show atlas regions? | (a) add BD-0372 → BD-0375 (A-07); (b) state that the two are independent | BD-0375's consumer claim was corrected in round 3 | M4 P13 |
| F-22 | Operator-only titles | Three titles: BD-0328's (proposed by W0-M0-b); BD-0236.2 → "…citing BD-0236.3's shared isolation battery" (OR2-34); BD-0248.2 still says "evaluate KILL-PLAN-COLGEN", although its acceptance now records the inputs for the M4 exit's CV-10 judgment | titles are operator-only | W0-M0-b P-12; M3-a 12; M4 P12 |

**Already ruled (no action):**
- OR3-01 (quotes are allowed if marked and matching): M1-b P11, and the per-bead markers in C-24, C-36, C-65, C-115.
- OR3-02 (one key file per gate, with a filer per key): M1-b P5, M2-b P5 and P7.
- OR3-03 (§44.4 rule 23 and rule 34 beat CV-13): M3-b P5.
- OR3-04 (amended): M2-a P6, M1-c P2, M1-a P-12. The follow-through is A-01, A-02, B-05, C-52, D-15.
- OR3-05: M2-a P10. The follow-through is C-06 and C-74.
- OR3-06: M5-M6-MP-a P8, P9 and P11. The follow-through is C-108, C-109, C-60 and A-08.
- OR3-07: M2-c P1 (B-02).
- OR3-08: M1-c P1 (B-03).

## G. Rule slips and incidents reported in the logs

| # | Scope | Slip or incident | Consequence and state |
|---|---|---|---|
| G-01 | W0-M0-a | An empty heredoc was piped into `python3`; a `python -c` import re-ran `scan.py`; an unused shell function containing `>` was blocked by the dcg hook; the first br batch was refused because its flags were in one variable | none on the tracker; scratch only |
| G-02 | M1-a | A `br` sync conflict: 5 updates and 1 dep add failed | reapplied; no loss reported |
| G-03 | M1-a | Python `open(…, 'w')` wrote `all_pairs.txt` (a rule break: file writing by code); `__pycache__` was created; a heredoc went to /dev/null; a trailing newline was stripped and then repaired; an unsplit zsh variable; a blocked `sleep` | scratch only; the newline was repaired |
| G-04 | M1-c | An import accidentally re-applied a batch (duplicate bullets in BD-0082.4); the edge BD-0082.3 → BD-0328 was silently dropped; a KILL-EPI-3 judgment was written and reverted | duplicates removed, edge re-added, judgment reverted |
| G-05 | M1-d | An empty heredoc; batch 6 timed out and finished in the background; an `ExposureBasis` self-collision; 6 HYPOTHESIS labels were dropped | labels restored; the batch completed |
| G-06 | M2-a | A shell redirect `> dry_a1.txt` in scratch (a rule break) | scratch only |
| G-07 | M4 | Label loss on BD-0249 and BD-0308.3 | restored; the operator reviewed it as no loss (CV-15 artifact-only e2e) |
| G-08 | M5-M6-MP-b | BD-0263 → BD-0262.2 hit a busy database | retried; the edge is present |
| G-09 | M1-c, M2-b, M2-c, M5-M6-MP-a, M5-M6-MP-b | Worked under the first OR3-04 text, adding no BDX-0010 edges. M1-c wrote "BDX-0010 needs no edge" into six beads | the edges are missing (A-01, A-02), as are the `contexts` entries (D-15); C-52 |
| G-10 | operator (ER-E2E) | BD-0293 → BD-0049 was added against W0-M0-b P-1 and against BD-0293's own text | B-01, **open** |
| G-11 | M2-c / W0-M0-b | BD-0224 relies on "BDX-0019's declared key `m2-exit-ledger`", but BDX-0019 (after the OR3-02 rewrite) declares only `ci-standing` and `m0-exit-ledger` | C-83, **open** |
| G-12 | M2-a, M5-M6-MP-a | The ruling order left texts that contradict later rulings: BD-0365 and BD-0365.1 prescribe a dev-dependency (OR3-05), and BD-0402.2 files the family record (OR3-06) | C-74, C-108, **open** |
| G-13 | all | Edge-metadata scan of the 1023 round-3 blocking edges | clean: every one has `plan`, `purpose` and `why` |

## Steady state

The (a), (b) and (c) counts are each log's own. They need not sum to the partition's 1130, because some scopes count re-touched beads or new children separately. "Digest rows" counts the open and partly rows assigned below, excluding C-116 and conditional rows.

| Scope | (a) material | (b) editorial | (c) unchanged | Round-4 estimate (log) | Digest rows |
|---|---|---|---|---|---|
| W0-M0-a | 16 | 8 | 71 | 3–5 | 5 (+1 ruled) |
| W0-M0-b | 22 | 15 | 57 | a handful | 25 (incl. 11 D rows on BDX-0010 and BD-0052) |
| M1-a | 42 | 7 | 30 | a handful to about a dozen | 6 |
| M1-b | 28 | 8 | 43 | 5–10 | 10 |
| M1-c | 39 (+6 new children) | 15 | 23 | more than a handful of follow-through; 3–6 new | 10 |
| M1-d | 34 | 13 | 30 | a handful | 5 |
| M2-a | 44 | 36 | 20 | at most 5 | 2 (+1 ruled) |
| M2-b | 26 | 15 | 54 | a handful at most | 4 |
| M2-c | 36 | 13 | 48 | 3–6 | 7 |
| M3-a | 46 (+1 new child) | 3 | 13 | 3–6 | 2 |
| M3-b | 28 | 6 | 30 | at most a handful | 4 |
| M4 | 44 | 37 | 4 | at most 5 | 5 |
| M5-M6-MP-a | 25 | 40 | 1 | 3–6 | 1 (+2 ruled) |
| M5-M6-MP-b | 37 | 5 | 23 | 5–10 | 5 |

## Round-4 assignments by scope

These are the open and partly rows whose target is in the scope. For an A row, the target is the dependent bead that takes the edge. Conditional and ruled rows are in brackets. C-116 applies to every scope.

- **W0-M0-a:** C-01, C-03, C-04, C-05, C-07. [Ruled: C-06 (OR3-05). Conditional: C-01 on F-08.]
- **W0-M0-b:**
  - C rows: C-08, C-09, C-10, C-11, C-12, C-13, C-14 (partly), C-15, C-16, C-17, C-18, C-19 (optional), C-20.
  - A-01's BD-0025, BD-0025.2, BD-0025.3, BD-0025.4, BD-0027 and BD-0029.4.
  - D rows as BDX-0010 and BD-0052 owner: D-01, D-02, D-05, D-06, D-07 (partly), D-08, D-10, D-11, D-12 (partly), D-14 (partly), D-15.
  - [Conditional: A-02's BD-0023.2, BD-0029, BD-0346; D-16.]
- **M1-a:** C-25 (partly), C-28, C-29 (partly), C-30, C-31, C-32. [Conditional: C-26, C-27; A-02's BD-0089, BD-0169.1.]
- **M1-b:** C-37, C-38 (partly), C-39, C-40, C-41 (partly), C-43 (partly), C-44 (optional), C-45, C-46; A-05 (BD-0149). [Conditional: C-42; A-02's BD-0070, BD-0111.6, BD-0147.4.]
- **M1-c:** C-52, C-53, C-54 (partly), C-55, C-56, C-58 (partly), C-59, C-60, C-61 (partly), C-62. [Conditional: C-57; A-02's BD-0168.9, BD-0273.]
- **M1-d:** C-66, C-67, C-68 (partly), C-69, C-70.
- **M2-a:** A-01's BD-0185.2, BD-0186.2, BD-0187, BD-0187.1, BD-0187.2, BD-0187.3, BD-0189, BD-0190.1, BD-0298.3 and BD-0363.1; A-03 (BD-0363 → BD-0157). [Ruled: C-74 (OR3-05). Conditional: A-02's BD-0189.1, BD-0189.3, BD-0189.4, BD-0289.2, BD-0368.3.]
- **M2-b:** C-76, C-77, C-78; A-01's BD-0203.1, BD-0203.4, BD-0203.5, BD-0206.4, BD-0291 and BD-0321. [Conditional: A-02's 11 M2-b beads.]
- **M2-c:** C-80, C-81, C-82 (partly), C-83, C-84, C-85; A-04 (BD-0366 → BD-0353). [Conditional: C-86.]
- **M3-a:** C-89; A-01's BDX-0028. [Conditional: C-90; A-02's BD-0226.1, BD-0228.4, BD-0267.2, BD-0276.3.]
- **M3-b:** C-93, C-94, C-95 (partly); A-06 (BD-0242, partly).
- **M4:** C-98, C-99, C-100, C-101 (partly), C-102 (partly). [Conditional: C-103, A-07; A-02's BD-0372.1.]
- **M5-M6-MP-a:** C-110 (partly). [Ruled: C-108, C-109 (OR3-06). Conditional: A-02's BD-0386, BD-0387.]
- **M5-M6-MP-b:** C-111, C-112, C-113 (partly); A-01's BD-0313.2, BD-0313.3 and BD-0315.2; A-09 (own). [Conditional: A-08; A-02's BD-0250.2, BD-0250.3, BD-0251.4.]
- **Operator:** B-01; E-01…E-05; F-01…F-22; any batch rule for A-01, A-02 and D-15; C-109's creation if the operator does it.
