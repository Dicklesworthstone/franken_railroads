# Polish round 3: scope M1-c

Actor `polish-r3-M1-c`. Every mutation ran with `--lock-timeout 30000 --no-auto-flush`. The scope is the 77 keys under `M1-c` in `_partition.json`:

- milestone M1;
- WP-03, WP-06, WP-15, WP-21, WP-23, WP-30 and WP-31 issues;
- the epics WP-21, WP-23, WP-30 and WP-31.

Six children were created this round (BD-0168.7 to BD-0168.12), so the round size is 83 issues.

## Summary

| Count | Value |
|---|---|
| Descriptions revised | 54 of 77 (39 material, 15 editorial) |
| Read and left unchanged | 23 |
| Children created | 6 (BD-0168.7 … BD-0168.12, all P0 `test`) |
| Blocking edges added | 84 (57 contract, 16 qualification, 11 build). Each carries `{"plan":"polish round 3","purpose":…,"why":…}` |
| Comments | 4 (`[polish r3] …` on BD-0168, BD-0082.1, BD-0163 and BD-0074) |
| `acceptance_criteria` fields changed | 0, and no title changed |
| Description lines changed against snapshot `s4` | 606 of 7,594 (8.0%), plus 536 lines in the six new children |

**Checks.** `br dep cycles` and `check_tracker.py --from-db` ran after every batch (patches p1–p16 and edge files e1–e7). Every run reported no cycles, 0 errors and 0 warnings. The last check covered 1,075 issues; the count grew during the round as other scopes created beads.

**Rulings.** Five operator clarifications arrived during the round: OR3-01 (quotes), OR3-02 (key-file shape), OR3-03 (rule 23 and rule 34 over CV-13), and OR3-04 and OR3-05 (refusal-registry edges, and dev-dependencies). Each is applied below. Where an edge I had already added conflicts with a later ruling, it is listed for the operator in section 8. Agents may not run `dep remove`.

## 1. Group C rows (digest C-34 … C-44)

| Row | Bead | Status after round 3 |
|---|---|---|
| C-34 | BD-0330 | Done. `reality` is `no-claim` ("a sealed synthetic world makes no claim about the real network"), and 860 is named in test 5 and e2e step 4. The same correction was made in BD-0082, BD-0083, BD-0083.1, BD-0273, BDX-0006 and BDX-0024. |
| C-35 | BD-0330, BD-0082 | Done. Both name the `frr-net-schema` crate, re-exported as `frr_net::schema` (OR2-01). |
| C-36 | BD-0161, BD-0161.3.1 | Done. Gather reads claims only through `frr-net`'s `LedgerStore` trait, `claims(...)`. The trait name is HYPOTHESIS. There is a direct edge BD-0161 → BD-0327 for the span identity types. No other `Ledger::claims` caller is in scope. |
| C-37 | BD-0103 | Done under OR2-18. There is no `MowRef` alias; windows are `WindowId` everywhere. The kernel rename is proposal P8. |
| C-38 | BD-0162.5 | Done. It names BD-0337's `crates/frr-micro/tests/fixtures/fx_kern_14/worlds.json`. The path is HYPOTHESIS until BD-0337 pins it. The bead reads the same five worlds and keeps no copy. |
| C-39 | BD-0082 / BD-0082.1 | Done under OR2-20. BD-0082.1 declares `FxPathCard { series: Vec<FxPathSeries> }` and `FxPathSeries { from, to, law: ConversionLawId, rates: Vec<FxRate> }` in `frr_gen::card` (module HYPOTHESIS). BD-0082 and BD-0082.3 import them. |
| C-40 | BD-0273, BDX-0021 | Done. The markup is the freeze-record value `rfq_markup`, an exact ratio over C3 marginal cost bound into the instance digest. Its value is HYPOTHESIS until the freeze owner records it, so no number was invented. "Reported time-to-place" is defined from actor-visible reports only (`time_to_place_rule`, DESIGN reading of §14.4). The e2e predicate checks both fields. BDX-0021 cites both. |
| C-41 | BDX-0011 | Done. `YardId` is imported from BD-0012.5, not declared here. `TrackEnd`, `TrackId`, `BlockId` and `LeadId` stay. Edge BDX-0011 → BD-0012.5 added. |
| C-42 | BD-0163 | Done under OR2-13. Step 5 is an `artifact_step` over BD-0320's evaluator (`frr-harness exit-eval M1`, HYPOTHESIS), run as a plain child process. |
| C-43 | BD-0165 | Already done in round 2. Unchanged. |
| C-44 | BD-0166 | Constraint kept. The receipts stay under `docs/delivery/receipts/BD-0166/`, which BD-0125 cites. |

## 2. Rulings and conventions applied

- **CV-15 (OR2-12 and OR2-13): gate e2e is artifact-only.**
  - *Gate beads:* BD-0074, BD-0269, BD-0330, BD-0084, BD-0125 and BD-0163 now run artifact-only record checks. Each runs under `e2e/lib/runner.sh` (BD-0049) and BD-0048's validator (`frr-harness validate-log`), and has a `gate_eval` artifact step over BD-0320's evaluator.
  - *BD-0168 split:* all six gate children of BD-0168 ran `cab_step`s on `frrd`. Each measured run moved into a new test sibling (BD-0168.7 … .12; section 5). Each gate child keeps its records, verdict rules and key file, and gains an artifact-only records e2e.
- **CV-9, OR2-09 and OR3-02: key-file shape.**
  - *Shape:* each gate has one file, `registries/gate_keys/<GATE-ID>.toml`, with the file-level fields `gate` and `owner_row`. Each key is a `[keys.<check-key>]` table carrying `filer = "<bead>"`, `kind` (the `CheckKind` variant, e.g. `"Integrity"`), `criterion`, `since` and an optional `retired`. Each filer creates the file if it files first, and otherwise appends. No filer edits another filer's table.
  - *Rule:* BD-0005.1 rejects a record whose key is undeclared (`ledger/undeclared-key`), or whose filing bead is not the key's `filer`.
  - *Tests and steps:* every key-file test gained a filer case (a fixture record written by another bead is rejected). Every `key_file` e2e predicate checks `filer`, not `declared_by`.
  - *Beads:* BD-0074, BD-0269, BD-0330, BD-0084, BD-0125, BD-0163, BD-0168, BD-0168.1 … .6, BDX-0007 and WP-31.
  - *BDX-0007:* it now names `registries/gate_keys/KILL-SRC-1.toml`, which it lacked. The KILL-SRC-2 file path is relabelled DESIGN, because OR2-09 fixes it.
  - *Shared files:* GATE-GEN-SEAL (BD-0330 and BD-0084, plus later family releases) and GATE-GYM-7 (BD-0134 and BD-0168.6).
  - *Acceptance wording:* the plan acceptance of BD-0330, BD-0084 and BD-0168.6 says "row"; each body notes that the row is the table.
- **CV-11 and OR2-11: script ownership.** Every summary `bead` field and every receipt folder names the bead that ships the script. BDX-0006 now says that it serves its own script and is not a rerun. BD-0310 serves itself. No rerun is in scope.
- **CV-13: direct edges.** There are 84 direct edges (section 6). Only two dependents gained a new ancestor beyond the split and the new children:
  - BDX-0006 → BD-0021.1 (an M0 core bead);
  - BD-0164.4 → BD-0111.7 (OR2-15 wiring).

  Every edge was checked for existence, cycles, milestone order and rule 34 (no WP-07 bead, BD-0036 or BD-0305 entering the closure of BD-0331, BD-0332, BD-0328, BD-0329, BD-0330 or BD-0082).
- **OR3-03: plan rules over CV-13.** All 84 edges were audited against §44.4 rule 23 and rule 34 (`or303.py`). One conflicts. BD-0074 → BDX-0007 was added for the GATE-SRC-DRIFT record's citation of "the latest KILL-SRC-2 record, if any". That read is a cutoff read, so BD-0074 now says it is "read at its cutoff, not waited for (§44.4 rule 23)", and test 7 covers the no-record case. The edge itself is proposal P1. No other edge gives a dated kill or disposition filer a new ancestor.
- **OR3-04: the refusal registry is infrastructure.** BD-0014 is reached, not edged, and BDX-0010 needs no edges. Eight edges I had added earlier for cited codes are listed in P2. All eight were already reached, so they add no ordering. Their dependency bullets now say so. No further edge to BD-0014 or BDX-0010 was added.
- **OR3-05: crate checks ignore dev-dependencies.** BD-0082 and BD-0330 say the crate-level rule-34 check reads normal and build dependencies only, and that a test needing parser output reads a committed fixture file. BDX-0006's rejected alternative ("run the parser cases in `frr-gen`'s tests") is restated on OR3-05's grounds.
- **CV-14 and OR3-01: quotes are allowed.**
  - *Drift:* none found in scope.
  - *Markers added:* BD-0103 (from BD-0102.1, with inline markers on the three lines), BD-0124 (`EffectClass`, from BD-0122), BD-0164.5 (from BD-0054 and BD-0052, with an inline marker on `RetryDisposition`), BD-0166 (`Envelope`, `EffectField` and `HardFalseFlags`, from BD-0052), BD-0165 (`SweepLimits`, from BD-0043.3), BDX-0024 (`FamilyManifest`, from BD-0065.1) and BDX-0012 (`Signature` and `SigAlg`, from BD-0012.5).
  - *Edges:* each marked quote has a direct contract edge to its declarer.
  - *Declarers:* BDX-0012, BD-0122, BD-0082.1 and BD-0358 are the declarers of their own blocks and need no marker.
- **OR2-01: the `frr-net-schema` crate.** Consumer text in BD-0102, BD-0102.1, BD-0102.2, WP-21, WP-30, BD-0161 and BD-0161.3.1 now names the `frr-net-schema` crate (re-exported as `frr_net::schema`). The ledger is reached through `LedgerStore`. BD-0161.1 was already correct; its re-export test moved into the unit table (section 3).
- **OR2-15: the GATE-INF-RULES guard.** The bead that admits Train Sheet record runs is outside M1-c. Scope M1-b created **BD-0111.7** (frr-u6r.7.7), the guard at sealed world load. Two changes follow in this scope:
  - BD-0163 names BD-0111.7 as text only. Rule 34 forbids that edge because BD-0111 is in the earliest loop's closure (M1-b P9).
  - BD-0164.4 is now the trusted caller that M1-b's P7 asks for. `world.new` builds BD-0111.7's `InfraStanding` from BD-0320's `GateUseDecision`, never from the request. This adds tests 11–13 and the mutant `mut-serve-standing-default-admitted`, with edges to BD-0111.7 and BD-0320.
- **OR2-18:** `WindowId`, with no alias (BD-0103 design detail).
- **OR2-20 and OR2-22:** BD-0082.1 declares the FX path types. The edge runs BD-0082.1 → BD-0082.2, and both texts now say so. BD-0082.1 gained test 15, `fx_path_types_round_trip`, and runs tests 1–17. BD-0082.3 gained test 8, `mini_fx_card_empty_series`.
- **BD-0052's verb consolidation (W0-M0-a item 11).**
  - BD-0161 and BD-0162 use `frr infer run …`, and BD-0162 step 6d uses `frr infer export …`.
  - BD-0072 and BD-0072.3 use `frr src query --reviews`.
  - BD-0161, BD-0162 and BD-0310 no longer claim "BD-0052 has no `infer`/`recipe`/`regime.resolve` rows". BD-0052 now carries them as owner-proposed rows (HYPOTHESIS names).
  - The same stale status, "no `src` rows, and the `frr` CLI not upstream", is corrected in BD-0072, BD-0072.1–.3, BD-0073, BDX-0006 and BDX-0007. Each now reaches BD-0053, and BD-0052 carries the `src` cluster.
  - BDX-0007 now states BD-0052's reading: kill evaluation gets no row, and would become `src.admit` with `op = kills` if ruled a Cab verb (HYPOTHESIS, for the operator).

## 3. Round-2 leftovers

- **Tests without failure meanings.**
  - BD-0072 gained group failure meanings for tests 1–14, 15–17 and 18–26.
  - BD-0073 gained a failure meaning for 5–12.
  - BD-0161.1 had a test, `control_state_reexported_not_redefined`, placed under the E2E heading. It is now the eleventh row of the unit table, with a failure meaning, and the checklist says "eleven".
  - The other hits from the scan already carry group-level failure meanings: BD-0122, BD-0167, BDX-0006, and BDX-0007's mutant list.
- **Multi-verb or ×N e2e steps.**
  - BD-0162 step 6 (six red-team requests over three verbs) is now 6a–6f, one verb each, with the exclusion class per request. The summary denominator, 14, is now itemized. The planted-run step reference was updated, and BD-0162.3's citation follows.
  - BD-0310 step 4 (`cab_step ×N`) is now 4a–4h, `frr regime show` once per query, with an explicit denominator of 12.
  - BD-0164 steps 6–8 and BD-0167 steps 5 and 8 now name their `frr` verb. The burst in BD-0164 step 8 is setup traffic, not a step. BD-0167 gained its validator line.
- **Summary `bead` fields naming a parent.** None remain. Every script in scope names its own shipper.

## 4. Changes by bead

M = material (contract, test, step or edge); E = editorial (wording, citation or marker only).

| Key | Tracker | M/E | What | Why |
|---|---|---|---|---|
| BD-0074 | frr-neo.10 | M | <ul><li>Key files in the OR3-02 shape, with a filer case in test 9 and filer predicates.</li><li>Artifact-only records e2e with a `gate_eval` step.</li><li>Edges to BD-0005.1 and BD-0320.</li><li>KILL-SRC-2 is read at its cutoff, and test 7 covers "none filed".</li></ul> | CV-9, CV-13, CV-15, OR2-09, OR2-13, OR3-02, OR3-03 |
| BD-0269 | frr-neo.11 | M | <ul><li>Key file in the OR3-02 shape; filer case in test 9.</li><li>Artifact-only e2e over BD-0320.</li><li>Edges to BD-0005.1 and BD-0320.</li></ul> | CV-9, CV-13, CV-15, OR3-02 |
| BD-0330 | frr-x0j.12 | M | <ul><li>`[keys.generated]` table; creates the shared GATE-GEN-SEAL file.</li><li>Family-card digests listed per OR2-31 (test 10).</li><li>Artifact-only e2e; `reality` `no-claim`.</li><li>OR2-01 crate check, with the OR3-05 note.</li><li>The BDX-0010 bullet follows OR3-04.</li></ul> | C-34, C-35, CV-9, CV-15, OR2-31, OR3-02, OR3-04, OR3-05 |
| BD-0084 | frr-x0j.6 | M | <ul><li>Appends `[keys.roadbed-derived]`.</li><li>Edge to BD-0330, which creates the file and the launcher this record extends.</li><li>Artifact-only e2e; filer case in test 8.</li><li>OR3-04 note.</li></ul> | CV-9, CV-13, CV-15, OR3-02, OR3-04 |
| BD-0125 | frr-23h.4 | M | <ul><li>Three key files in the OR3-02 shape.</li><li>KILL-AUTH-MATRIX is judged here, since BD-0125 is the filer (OR2-04).</li><li>Artifact-only e2e with validator and evaluator.</li><li>Edges to BD-0122, BD-0005.1 and BD-0320.</li></ul> | CV-9, CV-10, CV-13, CV-15, OR2-04, OR3-02 |
| BD-0163 | frr-xgr.3 | M | <ul><li>Step 5 is an artifact step over BD-0320's evaluator.</li><li>Key file in the OR3-02 shape.</li><li>Qualification edges to the evidence beads BD-0161 and BD-0162.1–.5.</li><li>BD-0111.7 named as the OR2-15 guard, as text only.</li></ul> | C-42, CV-13, OR2-13, OR2-15, OR3-02, OR3-03 |
| BD-0168 | frr-7hi.5 | M | <ul><li>Twelve children in six gate/test pairs.</li><li>Parent index e2e `e2e/m1_daemon_gates_index.sh`.</li><li>Key-file table in the OR3-02 shape; record checks 6 and 7.</li><li>Edges to BD-0005.1 and BD-0320.</li></ul> | CV-15, CV-9, CV-13, OR3-02 |
| BD-0168.1 … .6 | frr-7hi.5.1 … .6 | M | <ul><li>Descriptions fully rewritten. Each keeps its records, verdict rules and key file.</li><li>The measured runs were moved out to .7–.12; each child now has an artifact-only records e2e and its own planted runs.</li><li>Edges: gate child → test sibling [qualification], plus BD-0005.1 and BD-0320.</li><li>Kill events stay with the observing child; kill judgments go to BD-0176 under OR2-04.</li><li>BD-0168.6 appends `[keys.cli-projection]` to the file it shares with BD-0134.</li></ul> | CV-15, CV-9, CV-10, OR2-04, OR3-02 |
| BDX-0007 | frr-neo.12 | M | <ul><li>KILL-SRC-1 key file named.</li><li>KILL-SRC-2 path relabelled DESIGN (OR2-09).</li><li>`[keys.*]` tables with `filer = "BDX-0007"`; retired, never deleted.</li><li>Filer case in test 25; key files in close evidence.</li><li>The CLI status is current: BD-0053 is reached, and BD-0052's no-row reading for kill evaluation is stated.</li></ul> | CV-9, OR2-09, OR3-02, BD-0052 |
| BD-0082.1 | frr-x0j.4.1 | M | <ul><li>Declares `FxPathCard` and `FxPathSeries` (OR2-20).</li><li>Edge direction text (OR2-22).</li><li>Test 15; tests 1–17.</li><li>Edges to BD-0012.3, BD-0012.2 and BD-0328 (and BDX-0010; see P2).</li></ul> | C-39, CV-13, CV-14, OR2-20, OR2-22 |
| BD-0082.2 | frr-x0j.4.2 | M | <ul><li>`frr_net_schema::RailProfile` (OR2-01).</li><li>Consumer edge direction.</li><li>Edge to BD-0327.</li></ul> | OR2-01, OR2-22, CV-13 |
| BD-0082.3 | frr-x0j.4.3 | M | <ul><li>Imports `FxPathCard`; test 8 `mini_fx_card_empty_series`; tests 1–8.</li><li>Edge to BD-0328.</li></ul> | OR2-20, CV-13, CV-14 |
| BD-0082.4 | frr-x0j.4.4 | M | <ul><li>Edge to BD-0328 (plus BDX-0010; see P2).</li><li>OR3-04 note.</li></ul> | CV-13, OR3-04 |
| BD-0082 | frr-x0j.4 | M | <ul><li>FX types declared once (BD-0082.1); `reality` `no-claim`.</li><li>Entry point cites BD-0328's scope item 6 (W0-M0-b P-8).</li><li>Rule-34 crate check per OR3-05.</li></ul> | C-34, C-39, OR3-05 |
| BD-0083 | frr-x0j.5 | M | `reality` `no-claim` | C-34 |
| BD-0083.1 | frr-x0j.5.1 | M | `reality` `no-claim` | C-34 |
| BDX-0006 | frr-x0j.13 | M | <ul><li>Serves its own script, so it is not a rerun.</li><li>Validator named; `reality` `no-claim`.</li><li>Edge to BD-0021.1 (NL-9 guard behind RC-254).</li><li>Dev-dependency alternative restated per OR3-05.</li><li>The stale "no `src` cluster" status is corrected; the steps stay artifact steps.</li></ul> | CV-11, CV-13, C-34, OR3-05, BD-0052 |
| BD-0273 | frr-x0j.7 | M | <ul><li>`rfq_markup` freeze value (HYPOTHESIS) and `time_to_place_rule` defined.</li><li>Freeze predicate extended; `reality` `no-claim`.</li></ul> | C-40, C-34 |
| BDX-0021 | frr-x0j.14 | M | <ul><li>Cites BD-0273's two freeze fields.</li><li>Runner phases per BD-0048: `launch`, `output`, and `child_exit` as data (W0-M0-b P-7).</li></ul> | C-40, BD-0048 |
| BDX-0011 | frr-877.13 | M | Imports `YardId` from BD-0012.5; edge added | C-41, CV-14 |
| BDX-0012 | frr-877.14 | M | <ul><li>`KeyId`, `SigAlg` and `Signature` imported from BD-0012.5, as a marked quote; edge added.</li><li>The HYPOTHESIS risk is narrowed to the types still unsettled.</li></ul> | CV-14, W0-M0-b P-18 |
| BD-0162.5 | frr-xgr.2.5 | M | Names BD-0337's `worlds.json` manifest as the shared fixture worlds | C-38 |
| BD-0161 | frr-xgr.1 | M | <ul><li>Reads through `LedgerStore`; edge to BD-0327.</li><li>`frr infer run`; the registry status is current.</li></ul> | C-36, OR2-01, CV-13, BD-0052 map |
| BD-0162 | frr-xgr.2 | M | <ul><li>Steps 6a–6f, one verb each; itemized denominator.</li><li>`reality` value.</li><li>`frr infer run` and `frr infer export`; the registry status is current.</li></ul> | Leftover, CV-8, BD-0052 map |
| BD-0164 | frr-7hi.1 | M | Steps 6–8 name their verbs; the burst is setup traffic | Leftover, CV-8 |
| BD-0164.4 | frr-7hi.1.4 | M | <ul><li>OR2-15 standing built at `world.new`; tests 11–13 and a third mutant; edges to BD-0111.7 and BD-0320.</li><li>Stale BD-0127 text fixed (the edge exists by OR2-07).</li><li>Citations follow the BD-0168 split.</li></ul> | OR2-15, M1-b P7, CV-13 |
| BD-0167 | frr-7hi.4 | M | Validator named; steps 5 and 8 name their verbs | Leftover, CV-8 |
| BD-0310 | frr-xgr.4 | M | <ul><li>Steps 4a–4h; denominator 12.</li><li>`regime.resolve` is now registered.</li></ul> | Leftover, BD-0052 |
| BD-0161.1 | frr-xgr.1.1 | M | Misplaced test moved into the unit table; checklist count updated | Leftover |
| BD-0103 | frr-dqw.2 | M | <ul><li>OR3-01 marker and inline markers; edge to BD-0102.1.</li><li>`WindowId` rule.</li><li>`RestrictionCause` crate-path note.</li></ul> | CV-14, OR2-18, M1-b P6 |
| BD-0164.5 | frr-7hi.1.5 | M | OR3-01 markers; edge to BD-0052 | CV-13, CV-14 |
| BD-0166 | frr-7hi.3 | M | OR3-01 marker covering `Envelope`, `EffectField` and `HardFalseFlags`; edge to BD-0052 | CV-13, CV-14 |
| BD-0165 | frr-7hi.2 | M | <ul><li>OR3-01 marker; edge to BD-0043.3.</li><li>Consumers follow the split: BD-0168.10 runs the measurement and BD-0168.4 binds it.</li></ul> | CV-13, CV-14, CV-15 |
| BDX-0024 | frr-x0j.16 | M | OR3-01 marker for `FamilyManifest`; edge to BD-0065.1; `reality` `no-claim` | CV-13, CV-14, C-34 |
| BD-0072 | frr-neo.8 | E | <ul><li>Group failure meanings.</li><li>`frr src query --reviews`.</li><li>Cab status is current; the move to `cab_step`s is proposal P13.</li></ul> | Leftover, BD-0052 map |
| BD-0072.1, BD-0072.2 | frr-neo.8.1, .8.2 | E | Status of the `frr src admit` projection | BD-0052 |
| BD-0072.3 | frr-neo.8.3 | E | `frr src query --reviews` | BD-0052 map |
| BD-0073 | frr-neo.9 | E | <ul><li>Failure meaning for 5–12.</li><li>The stale "no `src` rows, Cab not upstream" claim is corrected, in the e2e preamble and the PO-SRC-9 line; the move is P13.</li></ul> | Leftover, BD-0052 |
| BD-0102, BD-0102.1, BD-0102.2 | frr-dqw.1, .1.1, .1.2 | E | `frr-net-schema` crate wording, in the description only. BD-0102.1's title and acceptance field are untouched. | OR2-01 |
| WP-21 | frr-dqw | E | `frr-net-schema` wording | OR2-01 |
| WP-30 | frr-xgr | E | WP-08 line: `LedgerStore` and BD-0327 | OR2-01 |
| WP-31 | frr-7hi | E | Twelve children; order (test children, then gate children); OR3-02 key note | CV-15, OR3-02 |
| BD-0124 | frr-23h.3 | E | OR3-01 marker for `EffectClass` (BD-0122, already reached) | CV-14 |
| BD-0161.3.1 | frr-xgr.1.3.1 | E | `LedgerStore` wording | C-36 |
| BD-0162.3 | frr-xgr.2.3 | E | Cites steps 6a–6f | Leftover |
| BD-0104 | frr-dqw.3 | E | V1–V12 | W0-M0-b P-5 |

## 5. Children created

All six are P0 `test` children of BD-0168 (WP-31, M1). Each has the labels `kind:test,seed:polish,childof:BD-0168,wp:WP-31,ms:M1` and the external ref `frr:BD-0168.<k>`. Each has the 13 headings, and its unit tests give input, expectation and failure meaning. Each e2e:

- runs under the shared runner with BD-0048's validator;
- names itself in its summary `bead` field;
- has planted negative runs;
- logs `reality` `no-claim`;
- uses `cab_step`s only for `frr <verb>` commands.

| Key | Tracker | Measures | Paired gate child |
|---|---|---|---|
| BD-0168.7 | frr-7hi.5.7 | T-GYM-6 on the M1 CLI against the actual daemon (`e2e/m1_t_gym_6.sh`) | BD-0168.1 (GATE-CAB-1) |
| BD-0168.8 | frr-7hi.5.8 | GATE-CAB-3 evidence: emitter census, regenerated tables, paired RC-608/RC-610 | BD-0168.2 |
| BD-0168.9 | frr-7hi.5.9 | GATE-EPI-3 parity: worked examples and BD-0334's fixtures through `frr` | BD-0168.3 |
| BD-0168.10 | frr-7hi.5.10 | The shared T-KERN-17 saturation run, bound to BD-0165's frozen manifest | BD-0168.4 (GATE-KERN-5, GATE-RT-1) |
| BD-0168.11 | frr-7hi.5.11 | GATE-RT-2: BD-0081.3's LabRuntime schedule suite and native restart battery | BD-0168.5 |
| BD-0168.12 | frr-7hi.5.12 | GATE-GYM-7 CLI projection battery (Twin-A/Twin-B through `frr`) | BD-0168.6 |

## 6. Edges added (dependent → dependency [purpose])

Each edge has metadata `{"plan":"polish round 3","purpose":…,"why":…}`. The `why` text names the type, file, receipt or key.

- BD-0074 (frr-neo.10) → BD-0005.1 [contract]; BD-0320 [contract]; BDX-0007 [contract] (see P1)
- BD-0082.1 (frr-x0j.4.1) → BD-0012.3 [contract]; BD-0012.2 [contract]; BD-0328 [build]; BDX-0010 [contract] (P2)
- BD-0082.2 (frr-x0j.4.2) → BD-0327 [contract]; BDX-0010 [contract] (P2)
- BD-0082.3 (frr-x0j.4.3) → BD-0328 [build]
- BD-0082.4 (frr-x0j.4.4) → BD-0328 [build]; BDX-0010 [contract] (P2)
- BD-0084 (frr-x0j.6) → BD-0330 [contract]; BD-0005.1 [contract]; BD-0320 [contract]; BDX-0010 [contract] (P2)
- BD-0103 (frr-dqw.2) → BD-0102.1 [contract]
- BD-0125 (frr-23h.4) → BD-0122 [contract]; BD-0005.1 [contract]; BD-0320 [contract]
- BD-0161 (frr-xgr.1) → BD-0327 [contract]
- BD-0163 (frr-xgr.3) → BD-0005.1 [contract]; BD-0161, BD-0162.1, BD-0162.2, BD-0162.3, BD-0162.4, BD-0162.5 [qualification]
- BD-0164.4 (frr-7hi.1.4) → BD-0111.7 [contract]; BD-0320 [contract]
- BD-0164.5 (frr-7hi.1.5) → BD-0052 [contract]
- BD-0165 (frr-7hi.2) → BD-0043.3 [contract]
- BD-0166 (frr-7hi.3) → BD-0052 [contract]
- BD-0168 (frr-7hi.5) → BD-0005.1 [contract]; BD-0320 [contract]
- BD-0168.1 (frr-7hi.5.1) → BD-0168.7 [qualification]; BD-0167 [qualification]; BD-0005.1 [contract]; BD-0320 [contract]
- BD-0168.2 (frr-7hi.5.2) → BD-0168.8 [qualification]; BD-0018 [qualification]; BD-0167 [qualification]; BD-0005.1 [contract]; BD-0320 [contract]
- BD-0168.3 (frr-7hi.5.3) → BD-0168.9 [qualification]; BD-0005.1 [contract]; BD-0320 [contract]
- BD-0168.4 (frr-7hi.5.4) → BD-0168.10 [qualification]; BD-0165 [contract]; BD-0005.1 [contract]; BD-0320 [contract]
- BD-0168.5 (frr-7hi.5.5) → BD-0168.11 [qualification]; BD-0005.1 [contract]; BD-0320 [contract]
- BD-0168.6 (frr-7hi.5.6) → BD-0168.12 [qualification]; BD-0134 [contract]; BD-0005.1 [contract]; BD-0320 [contract]
- BD-0168.7 (frr-7hi.5.7) → BD-0056 [qualification]; BD-0164 [build]; BD-0082 [contract]
- BD-0168.8 (frr-7hi.5.8) → BD-0014 [contract] (P2); BDX-0010 [contract] (P2); BD-0164 [build]
- BD-0168.9 (frr-7hi.5.9) → BD-0319 [contract]; BD-0334 [contract]; BD-0014 [contract] (P2); BD-0164 [build]
- BD-0168.10 (frr-7hi.5.10) → BD-0165 [contract]; BD-0081.2 [build]; BD-0164 [build]
- BD-0168.11 (frr-7hi.5.11) → BD-0081.3 [build]; BD-0164 [build]
- BD-0168.12 (frr-7hi.5.12) → BD-0134 [contract]; BD-0164 [build]
- BD-0269 (frr-neo.11) → BD-0005.1 [contract]; BD-0320 [contract]
- BD-0330 (frr-x0j.12) → BD-0005.1 [contract]; BD-0320 [contract]; BDX-0010 [contract] (P2)
- BDX-0006 (frr-x0j.13) → BD-0021.1 [contract]
- BDX-0011 (frr-877.13) → BD-0012.5 [contract]
- BDX-0012 (frr-877.14) → BD-0012.5 [contract]
- BDX-0024 (frr-x0j.16) → BD-0065.1 [contract]

Every edge was re-verified as present after adding. One add (BD-0082.3 → BD-0328) failed silently the first time. The existence check caught it and it was re-added (file `e3b.tsv`).

## 7. Acceptance corrections (OR1-22)

No `acceptance_criteria` field was changed, plan or child. None contradicted its description after the edits. The plan acceptance of BD-0330, BD-0084 and BD-0168.6 says "row"; each body explains that the row is the OR3-02 table.

The checklists inside four descriptions were updated to match their tests. These are description edits, not field changes:

- BD-0161.1: ten → eleven;
- BD-0164.4: ten → thirteen tests, three mutants;
- BD-0082.1: tests 1–14 → 1–17;
- BD-0082.3: tests 1–7 → 1–8.

## 8. Proposals (not applied; other scopes or the operator)

- **P1 (operator, OR3-03).** Remove BD-0074 → BDX-0007. BD-0074 reads the latest KILL-SRC-2 record at its cutoff and must not wait for it (§44.4 rule 23). Its text already says so.
- **P2 (operator, OR3-04).** Eight hand-added registry edges predate OR3-04. Keep or drop them as the round-close `rc_rule` batch decides. All eight were already reached, so they add no ordering.
  - BD-0082.1 → BDX-0010
  - BD-0082.2 → BDX-0010
  - BD-0082.4 → BDX-0010
  - BD-0084 → BDX-0010
  - BD-0330 → BDX-0010
  - BD-0168.8 → BDX-0010
  - BD-0168.8 → BD-0014
  - BD-0168.9 → BD-0014
- **P3 (BD-0005 and BD-0005.1 owner).** Move `_schema.toml`, `_template/gate-keys.toml` and `ledger/undeclared-key` to the OR3-02 shape (`[keys.<check-key>]` with `filer`), and add the filer rule that this scope's tests rely on. This endorses W0-M0-b P-2.
- **P4 (BD-0134 owner).** Write `[keys.native-projection]` with `filer = "BD-0134"` in `registries/gate_keys/GATE-GYM-7.toml`, creating the file if it files first. Never edit BD-0168.6's table.
- **P5 (BD-0175 owner).** Cite BD-0134's key as `native-projection`, not `native-receipt`, and BD-0168.6's `cli-projection` record.
- **P6 (BD-0176 owner).** KILL-AUTH-MATRIX is judged by BD-0125, its filer, under `matrix-expressiveness`. BD-0176 should cite that record. It keeps judging KILL-EPI-3, KILL-RT-1 and KILL-RT-2, whose filing cell is "—" (OR2-04), and cites the gate children's records, not the test children's runs.
- **P7 (owners of BD-0014, BD-0081, BD-0081.2 and BD-0081.3).** Citations into BD-0168 after the CV-15 split:
  - BD-0081 and BD-0081.3 cite BD-0168.11 (the run), not BD-0168.5;
  - BD-0081.2 cites BD-0168.10, not BD-0168.4;
  - BD-0014 cites BD-0168.9, not BD-0168.3.
- **P8 (BD-0108.1 owner).** Rename the kernel's window field to `WindowId` (OR2-18). Also fix the metadata on the BD-0108.1 → BD-0103 edge, which still says `MowRef` (M1-b P3).
- **P9 (owners of BD-0228.3 and BD-0191.1, M2).** Import `FxPathCard`, `FxPathSeries` and the FX types from BD-0082.1. Mark BD-0228.3's `FxPathSeries` copy as an OR3-01 quote, or remove it.
- **P10 (OR3-01 markers outside scope).** All copies match their producer; each needs only the marker.

  | Bead(s) | Type(s) | Declared by |
  |---|---|---|
  | BD-0064 | `PolicyMatrix`, `Decision`, `Rung` | BD-0122 |
  | BD-0257, BD-0257.1, BD-0257.2 | `DelegationState`, `Requirements`, `StandingBasis`, `ExposureBoundReceipt`, `ExposureClaimKind` | BD-0122, BDX-0012 |
  | BD-0390, BD-0392 | the `Attribution*` types, `MechanismId`, `InterventionGraphRef`, `InteractionTreatment` | BDX-0012 |
  | BD-0135.3 | `InterventionMode` | BDX-0012 |
  | BD-0379, BD-0379.1, BD-0372.2 | `MeasurementCost` | BDX-0012 |
  | BD-0366.1 | the `LoadEffect*` types | BD-0358 |
  | BD-0126.1, BD-0127 | `EvalCap` | BD-0127 is the declarer; BD-0126.1 needs the marker |
- **P11 (operator).** `RestrictionCause` is declared twice: BD-0103's `frr_mow::RestrictionCause` and BD-0221.1's type. BD-0103 now asks consumers to use the crate path. A rename is the operator's choice (M1-b P6).
- **P12 (operator, W0-M0-b P-4).** One spelling for conversion-proposed codes is still to be ruled. This scope writes `RC-` for proposed numbers in BD-0103, BDX-0006, BDX-0024, BD-0104, BD-0082.x, WP-21, BD-0273, BD-0084, BD-0330 (RC-860) and BD-0168.3. None was respelled before the ruling.
- **P13 (this scope, round 4).** BD-0052 now carries the `src` cluster (owner-proposed), and BD-0072 and BD-0073 reach BD-0053. The WP-06 e2e scripts can now drive the shipped surface:
  - `e2e/waybill_drift_battery.sh` (BD-0072, with steps from .1–.3);
  - `e2e/waybill_shipped_admission.sh` (BD-0073, with steps from .1–.3).

  They can move from dev-harness artifact steps to `frr src admit`, `frr src poll` and `frr src query --reviews` `cab_step`s. The descriptions say this; the steps were not rewritten this round.

  Two related items:
  - BDX-0006's `frr src interpret` rerun, proposed in round 2, can now be scheduled as its own bead.
  - BDX-0007's kill evaluation waits on the operator to confirm BD-0052's governance reading of `src.kills.evaluate`.
- **P14 (BD-0328 owner).** Endorses M1-b P8: name the per-table provenance field that BD-0111.7's `InfraBasis` and BD-0164.4's `world.new` handler read.

## 9. Incidents

- **Accidental re-apply.** A summary helper of mine (`digest.py`) imported `apply.py`, whose `main()` had no `__main__` guard, so it re-ran the WP-15 patch against the live tracker. Every edit already applied failed its match, except one append-type edit. That edit duplicated two dependency bullets in BD-0082.4.
  - The duplicate was removed at once, and BD-0082.4 is byte-identical to its post-batch-3 text (5,989 characters).
  - The guard was then added to `apply.py`.
  - No other bead was touched.
- **Dropped edge.** One `br dep add` (BD-0082.3 → BD-0328) failed silently; the cause was not identified. It was found by re-checking existence and re-added. Since then every batch is verified by an existence check, not by counting "added" lines.
- **Reverted judgment.** I first wrote a KILL-EPI-3 judgment into BD-0168.3, then reverted it before applying: the kill's filing cell is "—", so BD-0176 judges it (OR2-04).
- **Heading check on epics.** The 13-heading check does not apply to epics. `apply.py` checks epics for placeholders only; WP-21, WP-30 and WP-31 kept their own structure.
- **Scratch files.** All were written only with Write and Edit, in `r3-M1-c/`:
  - the helpers `lib.py`, `show.py`, `scan.py`, `cv13.py`, `cv14.py`, `apply.py`, `edges.py`, `create.py`, `replace.py`, `leftovers.py`, `lint.py`, `or303.py`, `or304.py`, `labels.py`, `count_edges.py`, `digest.py`, `check*.py` and `verify*.py`;
  - patches `p1`–`p16`, edge files `e1`–`e7` and description files `n_0168_*` and `g_0168_*`.

  No file was deleted, and no file I did not create was overwritten. This log is the only file written outside scratch.

## 10. Epistemic labels

`labels.py` compared every scope bead with snapshot `s4`. Two label counts fell:

- BD-0168.1 (DESIGN ×2) and BD-0168.2 (HYPOTHESIS ×2): the labelled sentences moved, verbatim and with their labels, into BD-0168.7 and BD-0168.8 under the split.

In BDX-0007, the KILL-SRC-2 key-file path changed from HYPOTHESIS to DESIGN, because OR2-09 fixes it. Its HYPOTHESIS count is unchanged, because the new kill-evaluation sentence carries a HYPOTHESIS reading.

No label was lost. Every new name I introduced is labelled HYPOTHESIS, for example:

- `rfq_markup` and `time_to_place_rule`;
- `frr session renew`;
- the `frr regime show` argument form;
- `LedgerStore`;
- `frr_gen::card`;
- the e2e script names of the new children.

## 11. Round size

**Large, and driven mostly by rulings.**

- 54 of 77 issues revised (round 2: 51 of 77) and 6 children created, so 83 issues were in play.
- 84 edges added (round 2: 4).
- 8.0% of the scope's s4 description lines changed.

About two-thirds of the material work applied rulings that were new to this round: the OR2-xx consumer side, OR3-01 to OR3-05, and the CV-15 split of BD-0168. The rest fixed defects found by reading or scanning.

## 12. Steady-state signal

- **(a) Material changes: 39 beads, plus the 6 new children.**
  - *Gates and key files:* BD-0074, BD-0269, BD-0330, BD-0084, BD-0125, BD-0163, BD-0168, BD-0168.1–.6 and BDX-0007.
  - *Types and edges in WP-15, WP-03 and WP-21:* BD-0082, BD-0082.1–.4, BD-0083, BD-0083.1, BDX-0006, BDX-0011, BDX-0012, BDX-0024, BD-0103 and BD-0165.
  - *Group C and rulings:* BD-0273, BDX-0021, BD-0162.5, BD-0161 and BD-0164.4.
  - *E2E and test shape:* BD-0162, BD-0164, BD-0167, BD-0310, BD-0161.1, BD-0164.5 and BD-0166.
- **(b) Editorial only: 15 beads.** BD-0072, BD-0072.1, BD-0072.2, BD-0072.3, BD-0073, BD-0102, BD-0102.1, BD-0102.2, BD-0104, BD-0124, BD-0161.3.1, BD-0162.3, WP-21, WP-30 and WP-31.
- **(c) Read and left unchanged: 23 beads.** BD-0073.1, BD-0073.2, BD-0073.3, BD-0083.2, BD-0122, BD-0123, BD-0161.2, BD-0161.3, BD-0161.3.2, BD-0161.3.3, BD-0161.4, BD-0161.4.1, BD-0161.4.2, BD-0161.4.3, BD-0162.1, BD-0162.2, BD-0162.4, BD-0164.1, BD-0164.2, BD-0164.3, BD-0358, BD-0359 and WP-23.

  These went through every sweep: failure meanings, verb-per-step, the CV-9/11/13/14/15 checks, the OR3-0x audits, stale-status claims, headings and labels. They were spot-read for their E2E and dependency sections, not re-read line by line.

**Judgement.** Beyond applying the rulings, reading and scanning found about seventeen defects:

- a test filed under the wrong heading (BD-0161.1);
- unnamed or ×N `cab_step`s, in four beads (BD-0162, BD-0164, BD-0167, BD-0310);
- stale "no registry rows yet", "CLI not upstream" or "edge proposed" claims, in eleven beads. Most went stale because BD-0052 and the edge set moved, not because the text was wrong when written. The eleven are BD-0072, BD-0072.1–.3, BD-0073, BD-0161, BD-0162, BD-0310, BDX-0006, BDX-0007 and BD-0164.4;
- one wrong runner phase (BDX-0021).

The last sweep, run just before closing, still found three of the stale claims (BD-0073's PO-SRC-9 line, BDX-0006 and BDX-0007). So that class may not be exhausted: my scans match text patterns, and a stale claim worded differently would pass them.

A fourth round would find more than a handful of changes, but mostly follow-through rather than new defects:

- P13's move of the WP-06 scripts onto `frr src …`;
- P12's code spelling, once ruled;
- the BD-0005.1 schema update for OR3-02;
- cleaning up the P1 and P2 edges.

New defects found by reading would number about a handful, roughly 3 to 6. In this scope the steady state is close but not reached.
