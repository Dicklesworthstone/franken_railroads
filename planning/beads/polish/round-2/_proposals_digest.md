# Polish round 2: proposals digest (for operator rulings)

Compiled read-only from the 14 finished round-2 scope logs (W0-M0-a, W0-M0-b, M1-a…M1-d, M2-a…M2-c, M3-a, M3-b, M4, M5-M6-MP-a, M5-M6-MP-b; M3-a added on the coordinator's request) and `_operator_rulings.md` (OR2-01…OR2-06). No tracker mutation was made.

**Tracker state used:** `.beads/beads.db` opened `mode=ro`, read after the operator's 16:03–16:04 UTC re-adds. `check_tracker.py --from-db`: 1063 issues, 0 errors, 0 warnings. There are 49 round-2 blocking edges: 46 by scope actors and 3 re-added by `polish-r2-operator`.

**Method.**
- Edge checks use a scratch copy of `check_tracker.py`'s br semantics: a child inherits its ancestors' blockers, and depending on an issue means depending on its whole subtree.
  - *exists* means a direct edge; *reached* means the target is already in the dependent's closure.
  - *cycle-safe* means no member of {target and its subtree} reaches {dependent and its subtree}.
  - *milestone-ok* means no subtree member of the target has a later `ms:` (MP is unordered).
  - *rule-34-ok* means that, with the edge added, no closure of BD-0331, BD-0332, BD-0328, BD-0329, BD-0330 or BD-0082 gains a `wp:WP-07` issue, BD-0036 or BD-0305.
- "Still needed?" comes from regex searches of each target's current description: **yes** means the fix's key text is absent. It is a strong hint, not a full re-read.
- Epistemic labels are kept as the logs state them. No RC number is proposed. Codes are cited only where BDX-0010 already has the row.

**Status legend:** **open**; **done** (applied by a later scope or the operator); **ruled** (OR2-nn); **partly**; **conditional**; **not needed**.

## Count summary

| Group | Rows | Breakdown |
|---|---|---|
| A. New edges | 18 | 15 open (two batch rows stand for 3 and 49 edges), 2 done, 1 satisfied by reach (CV-5) |
| B. Edge removals, reversals, metadata | 8 | 5 open, 3 done by the operator (16:03–16:04 UTC) |
| C. Producer-side text fixes | 83 | 54 still needed, 5 partly (C-40 mostly done), 3 open (2 owner confirmations, C-78 waiting on D-10), 2 conditional, 17 done, 1 not needed, 1 constraint only |
| D. Registry additions | 44 | 23 verb or flag requests (2 already in BD-0052), 10 emitter additions to existing BDX-0010 rows (1 already listed), 11 conditions with no code (2 already on BDX-0010's review list) |
| E. Plan errata | 35 | 1 already ruled (OR2-03 wording) |
| F. Rulings needed | 27 | all open; 6 further items already ruled are listed at the end |
| G. Rule slips and incidents | 15 | 1 tracker defect, now repaired; the rest are scratch or process slips |

**Five items most in need of the operator** (also in the report): F-01 (CV-9 key files), F-05 with A-15 and D-05/D-06 (Cab verbs, BD-0053 reach and cluster caps), F-02 (test-hook ownership), F-12 (FxPath types used one milestone early), F-07 and F-17 (gate consequences with no enforcing owner).

## A. New edges

| # | From (key, id, ms) | To (key, id, ms) | Purpose | Why | Sources | Exists? | Cycle-safe? | Milestone-ok? | Rule-34-ok? |
|---|---|---|---|---|---|---|---|---|---|
| A-01 | BDX-0002 (frr-rlt.8, M0) | BD-0333 (frr-6sf.7, M0) | qualification | M0 receipt shows the rule-34–37 expected-red markers retired | W0-M0-a P-2(d) | no; not reached | yes | yes | yes |
| A-02 | BD-0274 (frr-ds0.2, M2) | BD-0012.5 (frr-877.1.5, M0) | build | `EvidenceCutId` is declared once in BD-0012.5 | W0-M0-b 3 | no; not reached | yes | yes | yes |
| A-03 | BD-0164.4 (frr-7hi.1.4, M1) | BD-0127 (frr-93e.2, M1) | contract | `EvalCap { sealed: () }`, `Env::fork_truth` | M1-c 1 | no; not reached | yes | yes | yes |
| A-04 | BD-0324 (frr-6w3.10, M2) | BD-0153 (frr-uv3.1, M1) | build | implements BD-0153.1's `ObservationModel` trait in `frr-recon::obs` | M1-d P-4 | no; not reached | yes | yes | yes |
| A-05 | BD-0108.2 (frr-u6r.4.2, M1) | BD-0086 (frr-hxt.2, M1) | contract | implied by C-25: read BD-0086's `delayed_entry.json` vectors | M1-a 7 (implied) | no; not reached | yes | yes | yes |
| A-06 | BD-0250.3 (frr-tgt.1.3, MP) | BD-0295.1 (frr-h99.6.1, M2) | contract | implied by C-80: import the §38.3 dialect types | M2-c P1 (implied) | no; not reached | yes | MP unordered | yes |
| A-07 | BD-0364.1 (frr-hn8.7.1, M2) | BD-0100.2 (frr-bww.1.2) or BD-0111.3 (frr-u6r.7.3), both M1 | contract | test 8 reads `BrakeReadiness`; needs F-08 first | M2-c P10 | no; neither reached | yes (both) | yes | yes |
| A-08 | BD-0095.1 (frr-1f0.1.1, M1) | BD-0317 (frr-rv4.8, M1) | contract | `BorderInput.issuer: CustomsAuthority`; one option of F-09 | M2-c P11 | no; not reached | yes | yes | yes |
| A-09 | BD-0402 (frr-oma.21, M6) | BD-0356 (frr-oma.3, M5) | qualification | wait for KILL-SUITE-3's disposition (F-19) | M5-M6-MP-a P-5 | no; not reached | yes | yes | yes |
| A-10 | BD-0355.2 (frr-oma.2.2, M5) | BD-0341 (frr-2hg.6, M1) | contract | direct path; today only through BD-0242's subtree (F-20) | M5-M6-MP-a P-10 | no; reached | yes | yes | yes |
| A-11 | BD-0385.2 (frr-oma.4.2, M5) | BD-0140 (frr-om2.1, M1) | contract | same | M5-M6-MP-a P-10 | no; reached | yes | yes | yes |
| A-12 | BD-0354.3 (frr-oma.1.3, M5) | BD-0147.3 (frr-9t0.1.3, M1); BD-0209.1 (frr-vs2.1.1, M2) | contract | same (2 edges) | M5-M6-MP-a P-10 | no; reached | yes | yes | yes |
| A-13 | BD-0026, BD-0029, BD-0030 (frr-neo.2, .5, .6; M0) | BD-0053 (frr-98u.2, M0) | build | `frr src …` cab steps; option (b) of C-16, once `src` rows exist (D-06) | M1-c 5 | no; not reached | yes | yes | yes |
| A-14 | 14 script beads (below) | BD-0049 (frr-rlt.3, M0) | qualification | CV-5 runner edge for new or changed scripts | M1-b P8, M2-a 7, M2-c P13 | no direct edge; **all reached** | yes | yes | yes |
| A-15 | 50 beads with `frr` cab steps (below) | BD-0053 (frr-98u.2, M0) | build | cab steps run `frr`, which no path reaches; batch like CV-5 (F-27) | W0-M0-a P-5 | no; not reached | 49 yes; **BD-0052 cycles** | yes (all) | yes (all) |
| A-16 | BD-0233.4 (frr-0bv.1.4, M3) | BD-0203.5 (frr-bf5.1.5, M2) | contract | OR2-03 | M3-b (ruling) | **done** (M3-b) | yes | yes | yes |
| A-17 | BDX-0021 (frr-x0j.14, M1) | BDX-0030 (frr-49y.12, M1) | contract | `MiniOracleReceipt.scorer_digest` | M1-a 2 | **done** (M1-c) | yes | yes | yes |
| A-18 | (note) BD-0191.1 (M2) | BD-0228.3 (M3) | — | would carry `FxPathSeries` | implied by M2-c P9 | no | **no, cycle** | **no** (M2 → M3) | yes |

- **A-14 beads.**
  - M1-b: BD-0075, BD-0076, BD-0077, BD-0078, BD-0305, BDX-0022.
  - M2-a: BD-0324, BD-0186.1, BD-0187, BD-0278.4, BD-0365.2.
  - M2-c: BD-0221.1, BD-0281.2, BD-0282.2.

  The operator's `apply_rulings.py` e2e rule skips any bead that already reaches BD-0049 (`if reaches(t, runner): continue`), so it would add none of them. CV-5 is met by reach.
  - Repo-wide, 588 beads name a script in "### E2E script", and only 24 have a direct BD-0049 edge.
- **A-15 candidates** (text scan for `cab_step` followed by `frr <verb>`, with no closure path to BD-0053; verify each before adding):
  - BD-0026, BD-0027, BD-0030, BD-0052 (cycle), BD-0064, BD-0071;
  - BD-0087.2, BD-0088, BD-0089, BD-0090;
  - BD-0111.6, BD-0112, BD-0113, BD-0114, BD-0115, BD-0116, BD-0118;
  - BD-0126.2, BD-0140.2, BD-0141, BD-0142, BD-0144, BD-0145, BD-0147.2, BD-0147.4, BD-0148, BD-0149, BD-0150, BD-0151;
  - BD-0274, BD-0275, BD-0277.2, BD-0289.3, BD-0292, BD-0302, BD-0303, BD-0309, BD-0314.2, BD-0317;
  - BD-0338, BD-0339, BD-0340, BD-0341, BD-0342, BD-0349, BD-0360, BD-0368.3, BD-0369.3;
  - BDX-0013, BDX-0025.

  Notes:
  - W0-M0-a's own examples, BD-0305 and BDX-0022, now reach BD-0053.
  - BD-0052's e2e step 7 runs `frr verbs`, but BD-0053 depends on BD-0052. This is a hand-off defect the digest found; no log raises it.
- **Implied by C fixes and already reached** (no edge needed):
  - BD-0052, BD-0054 and BDX-0011 → BD-0012.5; BD-0250 and BD-0250.2 → BD-0012.1; BD-0327 → BD-0013.3 and BD-0012.5;
  - BD-0242 → BD-0227.4 and BD-0276.3; BD-0227.2 → BDX-0030.1; BD-0111.4 → BD-0350; BD-0126.3 → BD-0092;
  - BD-0257.5 and BD-0261.1 → BD-0234.5; BD-0257.2 → BD-0342; BD-0389 → BD-0382.3; BD-0245, BD-0307 and BD-0243 → BD-0221.1;
  - BD-0191.1 and BD-0228.3 → BD-0082; BD-0120 → BD-0005.1. BD-0234 → BD-0122 exists as a direct edge.

## B. Edge removals, reversals and metadata fixes (operator only)

| # | Edge (key → key, ids) | Proposal | Current metadata | Sources | Status |
|---|---|---|---|---|---|
| B-01 | BD-0008 → BD-0007 and BD-0009 → BD-0007 (frr-35w.2, frr-35w.3 → frr-35w.1) | retarget both to BD-0007.2 (frr-35w.1.2), so they stop waiting on BD-0007.4 | `{"plan": "§45 Depends on"}`, by seed-import-r7 | W0-M0-a P-1 | **open**. These are seed edges pinned by `verify_seed.py`; OR1-11's precedent is to keep them and record an erratum (E-02). BD-0007.2 is already reached |
| B-02 | BD-0082.2 → BD-0082.1 (frr-x0j.4.2 → frr-x0j.4.1) | reverse it: the world card (.1) commits the physical-card digests (.2) | `{"plan": "elab child", "slice": "D-roadbed-tt"}` | M1-c 2 | **open**. Without the edge, .1 → .2 is cycle-free, M1 → M1 and rule-34-clean (BD-0082 is a rule-34 root) |
| B-03 | BD-0169.1 → BD-0135, BD-0136, BD-0273 (frr-49y.1.1 → frr-wab.1, frr-wab.2, frr-x0j.7) | remove as redundant: each target is still reached without its edge (through BDX-0030) | `{"plan":"polish round 1","purpose":"build"/"build"/"contract",…}`, by polish-r1-B-gauge-gov | M1-a 5 | **open** |
| B-04 | BD-0215.3 → BD-0215.1 and BD-0215.2 (frr-pss.3.3 → frr-pss.3.1, .3.2) | rewrite the metadata with `purpose: qualification` (the description already says so) | `{"plan": "elab child", "slice": "K-gym-agent"}`, no purpose | M2-b P10 | **open** |
| B-05 | BD-0182.3 → BD-0182.4 (frr-hn8.1.3 → frr-hn8.1.4) | possible re-layering: move the non-periodic refusal into `MaxPlusRefusal`, removing `frr-maxplus` → `frr-macro` (F-13) | `{"plan":"polish round 2","purpose":"contract",…}`, by polish-r2-M2-c | M2-c P12 | **open** (DESIGN question) |
| B-06 | BD-0012.5 → BD-0012.1 (frr-877.1.5 → frr-877.1.1) | replace placeholder metadata `{"plan":"x"}` | now `{"plan":"polish round 2","purpose":"build",…}`, by polish-r2-operator at 16:04:03 | W0-M0-b defect 1 | **done** |
| B-07 | BD-0365.1 → BD-0278.3 (frr-hxt.8.1 → frr-hxt.5.3) | re-add with metadata (check_tracker error) | now `{"plan":"polish round 2","purpose":"build",…}`, by polish-r2-operator at 16:03:54 | M2-a §3.1; M2-c P8; M4 20; M3-a | **done** |
| B-08 | BD-0233.1 → BD-0233.4 (frr-0bv.1.1 → frr-0bv.1.4) | update the why-text, which predated OR2-03 | now `{"plan":"polish round 2 (operator ruling)","ruling":"OR2-03","purpose":"build",…}`, at 16:04:26 | M3-b 13 | **done** |

## C. Producer-side text fixes in another scope's bead

Grouped by the target's round-2 scope (`_partition.json`; new children are mapped through their parent).

### W0-M0-a

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-01 | BD-0327 | cite BD-0013.3 as `RecordStamp`'s declarer and BD-0012.5 as `EvidenceCutId`'s | W0-M0-b 2 | **yes**: neither key is in the text (both reached) |
| C-02 | BD-0327 | ship the schema as its own crate | M1-b P2, M1-c 11 | **done** (W0-M0-a batch 4, OR2-01: `crates/frr-net-schema/`) |
| C-03 | BD-0052 | import `TokenBudget` from BD-0012.5 instead of declaring it | W0-M0-b 4 | **yes**: still `pub struct TokenBudget { … }` |
| C-04 | BD-0054 | state that its `DurableDisposition` encoding is what BD-0024.1 keeps in `IdemRow.disposition`; key rows with `frr-core::IdemKey` | W0-M0-b 5 | **partly**: `IdemKey` from frr-core is stated; `IdemRow` is absent |
| C-05 | BD-0038, BD-0040 | name the replay and parity verbs | M1-b P3 | **done** on the producer side (`net.replay`, `net.rights`, HYPOTHESIS); registry half in D-01 |

### W0-M0-b

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-06 | BDX-0002 | `w0_record_parity` reads BD-0010's `hashes.{expected, actual_primary, actual_restored}`, because BD-0048 V6 rejects an object in `digest` | W0-M0-a P-2(a) | **yes**: still `digest` = `{expected, actual_primary, actual_restored}` |
| C-07 | BDX-0002 | add a `ledger_check_plants` step for BD-0005.1 | W0-M0-a P-2(b) | **yes**: BD-0005.1 is not named |
| C-08 | BDX-0002 | read P from BD-0003.11's `corpus.toml` and the answers from `known_answers_r7.toml` | W0-M0-a P-2(c) | **yes** |
| C-09 | BD-0293 | CV-1 record path and CV-9 key file | W0-M0-a P-3 | **done** (W0-M0-b batch 2) |
| C-10 | BD-0328 | `frr-gen` depends on `frr-net-schema` (OR2-01) | M2-b P12; W0-M0-a P-7 | **done** (W0-M0-b batch 5) |
| C-11 | BD-0328 | `planted_adapter_import_fails`/`check-deps` also reject a `frr-gen` → `frr-net` edge | M2-b P12 | **yes**: test 2 plants only `frr-ingest` |
| C-12 | BD-0328 | pin the world-build entry point `cargo xtask gen-world --card <id> --report <path>` (HYPOTHESIS) | M1-c 3 | **yes**: absent |
| C-13 | BD-0328 (owner) | confirm the launcher `xtask sealed-launch --world <id> --report <path>` (HYPOTHESIS, used by BD-0084 and BD-0330) | M1-c 9 | **yes**: BD-0328 does not mention it |
| C-14 | BD-0328 | name the `topology_lineage` variant for a projected-meso synthetic micro (BD-0237.2 HYPOTHESIS) | M3-b 8 | **yes** |
| C-15 | BD-0329 | name `frr-net-schema` (OR2-01 consumer text, round 3) | W0-M0-a P-7 | **yes** |
| C-16 | BD-0026, BD-0029, BD-0030 | their `frr src …` cab steps reach no BD-0053: (a) adopt the Waybill dev harness `xtask waybill …`, or (b) add A-13 once the `src` rows exist | M1-c 5 | **yes** |

### M1-a

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-17 | BD-0126.3 | the `crew.call/1` RC-402 call should be `roster::eligible`, or `check::call` per regime (interim reading) | M1-d P-5 | **yes**: still `frr_crew::check::call` |
| C-18 | BD-0169 | add the actor-level possession race to the e2e: desk pending, `frr decide` propose and commit, observe, RC-420 | M1-b P5 | **yes**: no RC-420 |
| C-19 | BD-0175 | register uses at `uses/BD-0175/{GATE-PLAN-1,GATE-PLAN-2,GATE-SUITE-4}.md` | M1-d P-2 | **partly**: cites BD-0099's records (M1-a); no `uses/BD-0175/` path |
| C-20 | BDX-0030 | drop "Proposed, not filed: BDX-0021 → BDX-0030"; the edge exists (A-17) | M1-c 8 | **yes**: the stale sentence is still there |
| C-21 | BD-0337 | if it produces real-corridor profiles, call `frr net rail-profile` | M1-b P6 | **conditional**: no profile production in the text |
| C-22 | BD-0271 | point at BD-0273's filed menus (OR1-14) | M1-c 6 | **done** (test 16) |

### M1-b

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-23 | BD-0108.1, BD-0108.2, BD-0305 | name `frr-net-schema` (OR2-01; edges to BD-0327 exist) | W0-M0-a P-7 | **yes** (round 3) |
| C-24 | BD-0117 | its risk that `frr-net` also hosts the ledger and producer is superseded by OR2-01; name `frr-net-schema` in tests 14–15 | M1-b P2 with OR2-01 | **yes**: no `frr-net-schema` in the text |
| C-25 | BD-0108.2 | run the grant and release bound consumer against BD-0086's `tests/fixtures/delayed_entry.json` (needs A-05) | M1-a 7 | **yes** |
| C-26 | BD-0135.4 | F-02's manifest has 12 `PolicyEntry`s equal to the `DH-*@1` digests in `default_heuristics`; confirm F-01's mask mapping | M1-a 3 | **yes**: no `PolicyEntry` in the text |
| C-27 | BD-0136 | name BDX-0030, not BD-0169.1, as the value-spec consumer | M1-a 4 | **yes** |
| C-28 | BD-0111.4 | the per-step recheck calls BD-0350's `check_step`, not `maneuver::check` | M1-d P-3 | **yes** |
| C-29 | BD-0147.1 (owner) | confirm the `Settled` → `CashMoved`/`CashApplied` mapping that BD-0354.3 uses (HYPOTHESIS) | M5-M6-MP-a P-6 | **open** (confirmation; both variants are declared) |
| C-30 | BD-0334, BD-0343, BD-0138.1, BD-0138.3 | a failure meaning for every test | M1-b P9 | **yes** |
| C-31 | BD-0343 | "Campaign sizing … (BD-0227.1)" → BD-0227.4 | M3-a 6 | **yes** |
| C-32 | BD-0120 | commit `registries/gate_keys/GATE-KERN-1.toml` with `m1-floor` (the keys are declared in the text) | W0-M0-a P-7 | **yes**: no key-file line (see F-01) |
| C-33 | BD-0077 | `cab_step`s that named no `frr` verb | M3-b 9 | **done** (M1-b: artifact steps) |

### M1-c

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-34 | BD-0330 | log `reality` as `no-claim`, not `synthetic`; name 860 in test 5 and e2e step 3 | M2-b P1 | **partly**: 860 is present; `reality` `synthetic` remains |
| C-35 | BD-0330, BD-0082 | name `frr-net-schema` (BDX-0030, BD-0161.1, BD-0102 and BD-0082.2 already do) | W0-M0-a P-7 | **yes** (round 3) |
| C-36 | BD-0161 and other `Ledger::claims` callers | call `claims` through BD-0036's `frr-net` trait `LedgerStore` (HYPOTHESIS) | W0-M0-a P-7 | **yes** |
| C-37 | BD-0103 | declare `pub type MowRef = WindowId`, or the kernel renames its field (F-10) | M1-b P1 | **yes** (BD-0108.1 carries the HYPOTHESIS alias) |
| C-38 | BD-0162.5 | cite BD-0337's `fx_kern_14/worlds.json` as the shared fixture worlds | M1-a 8 | **yes**: the edge exists; no `worlds.json` |
| C-39 | BD-0082 | declare `FxPathCard` and `FxPathSeries` verbatim at M1 (F-12) | M2-c P9 | **yes**: the card is mentioned but not declared |
| C-40 | BD-0273 | state OR1-C09's two readings, the markup value and the time-to-place definition | M1-a 1 | **mostly done** (M1-c states both readings as freeze decisions); the markup is "the registered markup", with no value |
| C-41 | BDX-0011 | import `YardId` from BD-0012.5 | W0-M0-b 6 | **yes**: BD-0012.5 is not named |
| C-42 | BD-0163 | the `frr gate eval` `cab_step` (step 5) should be an artifact step over BD-0320's CLI (F-05) | M4 12 | **yes** |
| C-43 | BD-0165 | `frr x.y` renderings | M5-M6-MP-a P-8 | **done** (M1-c) |
| C-44 | BD-0166 | keep the receipt path `docs/delivery/receipts/BD-0166/`, which BD-0125 cites | M1-c 13 | constraint only |

### M1-d

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-45 | BD-0153 (owner) | confirm the `IdentifiabilityReport` fields that BD-0161.4.2 maps into `FunctionalReport` | M1-c 12 | **open** (confirmation) |
| C-46 | BD-0142 | `DelayVolumeFitRef` has no producer | M2-c P3 | **yes**: not in the text |
| C-47 | BD-0342 | state the tail level on the exposure-model card (`tail_level`, HYPOTHESIS), mint `ExposureBoundReceipt.level` from it, and add a level-mismatch fixture | M5-M6-MP-b 2 | **yes**: no field or fixture (F-25) |

### M2-a

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-48 | BD-0189.3, BD-0189.4, BD-0189.6 | kebab CV-9 keys, including the KILL-YC-1/-3/-4 and KILL-INF-2 records | M2-c P7 | **yes**: snake keys (`coverage_80`, `class_accuracy`, `open_count_coverage`, …) |
| C-49 | BD-0365 | use `frr net rail-profile` if it produces real-corridor profiles | M1-b P6 | **conditional** |

### M2-b

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-50 | WP-52 | `frr study run --manifest` is also used by `e2e/net_m3_osm_ident_census_graph.sh` (BD-0237); BD-0237.1's new BDX-0005 edge; denominator 10 | M3-b 7 | **partly**: the script is listed |
| C-51 | BD-0200.5 | `frr card.build` → `frr card build` (§31.3 rendering) | M5-M6-MP-a P-8 | **yes** |
| C-52 | BD-0203.5 | drop the moot "Event naming" risk (BD-0233.1 now uses the CV-10 name) | M3-b 13 | **yes** |
| C-53 | BD-0214.4 | pin the `frr run batch` action-log replay shape (OR1-C07, first half) | M5-M6-MP-b 7 | **yes** (still HYPOTHESIS) |
| C-54 | BDX-0008 | move codes 168 and 256 into the description | M3-b 2 | **done** (M2-b) |

### M2-c

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-55 | BD-0220.3 | drop the stale "The edge BD-0189.7 → BD-0220.3 is a polish proposal" (OR1-12 added the edge) | M2-a 8 | **yes** |
| C-56 | BD-0274 | import `EvidenceCutId` from BD-0012.5 (with A-02) | W0-M0-b 3 | **yes** |
| C-57 | BD-0296 | its `frr world new` step omits `--key` (§31.11 sample) | M3-a 9 | **yes** |
| C-58 | BD-0296, BD-0296.1 | the seal is BD-0330's `generated` record | M2-b P2 | **done** (M2-c) |
| C-59 | BD-0224 | KILL-REG-1 judgment, and KILL-CAB-ADAPTER read from BD-0215.3 | M2-b P7 | **done** (M2-c) |
| C-60 | BD-0221 | the `frr gate eval` `cab_step` (step 6), as C-42 (F-05) | M4 12 | **yes** |
| C-61 | BD-0193.1 | kebab check keys | M4 14 | **done** (M2-c) |

### M3-a

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-62 | BD-0227.2 | may cite BDX-0030.1's receipt | M1-a 10 | **yes** (optional; reached) |
| C-63 | BD-0227.4 | declare a `campaign-close-regional` KILL-GYM-FA key for BDX-0026 | M4 11 | **yes** |
| C-64 | BD-0228.3 | import `FxPathSeries` from its M1 declarer (F-12) | M2-c P9 | **yes**: it declares the type itself |
| C-65 | BD-0225.4 | name BD-0400.1's `check_roster` as the M5 filler of the RC-852 site | M5-M6-MP-a P-6 | **yes** (optional) |
| C-66 | BD-0234 | release-status messages decode under BD-0122's `fixtures/authz/release-status/` | M1-c 7 | **yes** (the edge exists) |
| C-67 | WP-66 | script table: `ns11_v0.sh` is now 10 steps, `ns11_v1.sh` 11 and `kernel_mechanism_interventions.sh` 10; all read 9 | M4 6 (plus M3-a's BD-0370.3 change) | **yes** |
| C-68 | BDX-0028 | upper-case `KILL-AGENT-LLMOPS` folder | M3-b 6 | **done** (M3-a) |
| C-69 | BD-0370.3 | RC-410 and RC-413 at exit 7 | M4 13 | **done** (M3-a) |

### M3-b

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-70 | BD-0242 | three fixes: (a) drop the stale BDX-0028 lower-case sentence; (b) cite both KILL-GYM-FA judgments (BD-0227.4's sizing keys, BD-0276.3's `campaign-close-shortline`) with `uses/M3-exit/KILL-GYM-FA.md`; (c) read arm (c) from BD-0276.3's `arm-c-handoff.json` | M3-a 1 | **yes** (all three) |
| C-71 | BD-0233.1 | CV-10 event `…-kill-reg-1-fired.md` with a `jurisdictions` list | M2-b P8 | **done** (M3-b) |
| C-72 | BD-0230 | check for the BD-0084 seal wording fixed in BD-0296 | M2-b P2, M2-c P15 | **not needed**: no BD-0084 or GATE-GEN-SEAL text |

### M4

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-73 | BD-0245, BD-0307, BD-0243 | read baseline attributes through BD-0221.1's guard, with their own GATE-INF-SYN use decisions | M2-c P5 | **yes**: they cite BD-0221 only (BD-0221.1 is reached through the subtree) |
| C-74 | BD-0373 | drop the D-NS-2 slice-note pointer | M3-a 8 | **yes** |
| C-75 | BD-0249 | CV-10 `m4-exit-kill-judgment` records | M3-b 1 | **done** (M4) |
| C-76 | WP-66 children (BD-0372.3, BD-0374.3, BD-0376.2, BD-0378.2, BD-0379.3, BD-0381.3, BD-0382.3, BD-0383.3, BD-0384.2) | CV-11 `bead:` fields | M5-M6-MP-a P-1 | **done** (M4; BD-0370.3 by M3-a) |

### M5-M6-MP-a

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-77 | BD-0389 | the rerun of `kernel_mechanism_interventions.sh` is now 10 steps (BD-0382.3) | M4 7 | **yes**: reads 9 |
| C-78 | BD-0388.1 | carry the OR1-C07 argument shapes into its steps | M5-M6-MP-a P-9 | **open** (waits on D-10) |

### M5-M6-MP-b

| # | Target | Fix | Sources | Still needed? |
|---|---|---|---|---|
| C-79 | BD-0250, BD-0250.2 | `PolicyRevision` is "declared in `frr-core::key` by BD-0012.1, shown for reference" | W0-M0-b 7 | **yes**: both still declare the struct |
| C-80 | BD-0250.3 | import the §38.3 types from BD-0295.1's `frr-ingest::dialect` (with A-06) | M2-c P1 | **yes**: still declares `DialectAdmission` |
| C-81 | BD-0257.5 | reuse BD-0234.5's test-profile hook instead of a second one (F-02) | M3-a 3 | **yes**: BD-0234.5 is not named |
| C-82 | BD-0261.1 | its prohibited build names BD-0234.2 and the `test-hooks` feature for the `frrd` hook, but the owner is now BD-0234.5, with feature `test-profile` | digest finding (M3-a's OR1-C06 change vs M5-M6-MP-b 3) | **yes** |
| C-83 | BD-0256 | drop the "producer lines need correction" note | M5-M6-MP-a P-6 | **done** (M5-M6-MP-b) |

## D. Registry additions (no RC numbers proposed)

`registries/verbs.toml` is BD-0052's (BDX-0010's review item (e) says so). BD-0052 currently registers:
- `eval` with seven verbs, at the §31.3 cap of seven (`scorecard`, `detect`, `audit-task`, `compare`, `qualify`, `ledger`, `preanalyze`);
- `decide` with five;
- `world.restore`, `world.new` and `world.show`;
- `run.batch`;
- `claim.get`;
- the owner-proposed rows `card.build`, `econ.cost`, `regime.show` and `regime.branch`.

It has **no** `net`, `src`, `infer`, `study`, `ns11` or `gate` rows.

### D.1 Verbs and flags (BD-0052 rows; BD-0014 for the harness registry)

| # | Request | Sources | State |
|---|---|---|---|
| D-01 | `net` cluster: `net.project`, `net.replay`, `net.coverage`, `net.rights` (`query`, `parity`); HYPOTHESIS | W0-M0-a P-6; M1-b P3 | open (not in BD-0052) |
| D-02 | `net.rail_profile` (`frr net rail-profile`) with `--grade-at` | M1-b P4, P6 | open |
| D-03 | `frr net milepost` (BD-0222.4) | M2-b P6 | open |
| D-04 | `frr net census t-net-10` (BDX-0005) | M2-a 5 | open |
| D-05 | `frr net query` (BD-0192, BD-0193.2, with an artifact fallback) | M2-c P6 | open. W0-M0-a counts `net` at seven verbs with D-01 to D-04, so this would be an eighth (digest observation) |
| D-06 | `src` cluster: `register`, `adopt`, `poll`, `admit`, `promote`, `query`, `reviews`, `kills.evaluate` | M1-c 4 | open. That is eight names against the seven-verb cap (digest observation) |
| D-07 | `frr src interpret --emit rows` (parser IDs nei-2023-rail, form54, eis-base-year, wsdot-fgts) | M2-a 5 | open; it would be a ninth `src` name |
| D-08 | WP-30 owner-proposed rows: `infer`, `infer.query`, `export`, `recipe.run`, `gate.eval`, `regime.resolve` | M1-c 4 | open (`gate.eval`: see F-05) |
| D-09 | flag `frr infer query --gate-use` | M2-c P6 | open |
| D-10 | argument shapes for `run.batch`, `decide.propose` and `world.restore` (OR1-C07); `decide propose --session <sid>` (BD-0253.2); `decide propose … --action crew.call` (BD-0233.3) | M1-c 4; M4 9; M3-b 10; M5-M6-MP-a P-9; M5-M6-MP-b 7 | open; the verbs exist, the shapes are HYPOTHESIS |
| D-11 | `regime.show` and `regime.branch` arguments: jurisdiction status; public or internal scope; fixture registers | M2-b P6; M3-b 10; M4 9 | open; the rows exist (owner-proposed) |
| D-12 | `econ.cost`: rendering of MRE and interswitching; scope arguments; which `econ.*` verb prices an episode (BD-0315.2 HYPOTHESIS) | M2-b P6; M3-b 10; M5-M6-MP-b batch 2 | open; the row exists |
| D-13 | `econ.window --admit-rank` (OR1-C04; BD-0289.3) | M2-a 5 | open (`econ.window` is not in BD-0052) |
| D-14 | campaign close as the flag `eval.qualify --close` (OR1-C04), used by BD-0225.5, BDX-0026 and BD-0401.1 | M4 10; M3-a 4; M5-M6-MP-a P-3 | open. `eval` is full, so a flag fits the cap where a verb would not (digest observation) |
| D-15 | `eval.ledger` for the Yard Check study steps | M2-a 5 | **already registered** in BD-0052 |
| D-16 | `study` cluster: `frr study run --manifest`; the study-selection verb (BD-0383, BD-0397.2) | M2-b P6; M4 9; M3-b 7; M5-M6-MP-a P-3 | open |
| D-17 | `ns11` cluster: `build`, `replay`, `substitute`, `render`, `inspect --set/--evidence-option` | M3-a 4; M4 9 | open |
| D-18 | `decide atlas inspect`; `decide preview --cut/--summary` | M4 9 | open (`decide.preview` exists; `atlas` would be a sixth `decide` verb) |
| D-19 | `card.build` flags `--atlas/--intervention/--design/--certificate`; ContractOffer routed through `card.build` (BD-0385.3); the verb that admits an ordinary recipe (BD-0325.3, BDX-0005) | M4 9; M5-M6-MP-a P-3; M2-a 5 | open |
| D-20 | `world restore --intervention`; `world new --mechanism/--address/--variant` | M4 9 | open (the flags; the verbs exist) |
| D-21 | TF-E proposal verb (BD-0384, BD-0399.3) | M5-M6-MP-a P-3 | open |
| D-22 | `frr claim get` | M2-c P6 | **already registered** (`claim.get`) |
| D-23 | harness commands (not Cab verbs): `xtask bench t-net-9`, `xtask net party-resolve`, `xtask net pt-snap`, `xtask net border-census`, `xtask e-net run` | M1-b P4 | open |

### D.2 Emitters to add to existing BDX-0010 rows (each checked against the current row)

| # | Code (existing row) | Emitters to add | Sources | State |
|---|---|---|---|---|
| D-24 | 860 | BD-0291, BD-0321, BDX-0009, BD-0330's launcher; BD-0308.3. Also decide whether BD-0262.3's live-search admission without a GATE-SUITE-6 record is an 860 emitter | M2-b P3; M4 8; M5-M6-MP-b 1 | none listed yet |
| D-25 | 258 | BD-0203.1, BD-0203.4, BD-0206.4, BD-0203.5 | M2-b P3 | none listed (the row has BD-0087.2 and BD-0314.1) |
| D-26 | 261 | BD-0308.2, BD-0314.2; BD-0313.2, BD-0313.3, BD-0315.2 | M4 8; M5-M6-MP-b 1 | none listed |
| D-27 | 630 | BD-0243.1; BD-0185.2, BD-0186.2, BD-0187.x, BD-0190.1, BD-0298.3, BD-0363.1 | M4 8; M2-a 4 | none listed |
| D-28 | 263; 256 | BD-0306.1 (263); BD-0307 (256) | M4 8 | none listed |
| D-29 | 863 | BDX-0028 | M3-a 5 | not listed |
| D-30 | RC-525; RC-845 | BD-0319 (both rows) | M1-d P-1 | not listed |
| D-31 | RC-841 | the readings in BD-0186.1, BD-0187.1, BD-0189.3 | M2-a 4 | not listed |
| D-32 | 330, or a 3xx lane-ceiling row | BD-0036's lane-ceiling breach (exit 7) | W0-M0-a P-6 | on BDX-0010's review list; not in row 330 |
| D-33 | 269 | BDX-0005 (decision without report digest; HYPOTHESIS exit) | M2-a 4 | **listed**; awaits BD-0014's review |

### D.3 Conditions with no code (rows for BD-0014's process, beside OR1-21)

| # | Condition (emitter) | Sources | State |
|---|---|---|---|
| D-34 | KILL-REG-1 public suspension refusal: one code, defined by BD-0203.5 and reused by BD-0233.4 | M2-b P3; M3-b 5 | open |
| D-35 | BD-0291.4 mismatched twin pair (exit 8) | M2-b P3 | open |
| D-36 | duty limits stated on a card (BD-0321.1, BDX-0013) | M2-b P3 | open |
| D-37 | CA/MX non-FACT admission (BD-0233.1, BD-0284.3, BD-0304.3) | M3-b 5 | open |
| D-38 | BD-0221.1 class II restriction | M2-c P6 | open |
| D-39 | 4xx reservation overload (emitter BD-0404.2; tested by BD-0386; seen in BD-0385.3 step 3); BD-0404's compile refusals; BD-0400.1 `held_out` mismatch; BD-0402.1 unadmitted adapter; BD-0390.1 prefix and registry mismatch | M5-M6-MP-a P-4 | open |
| D-40 | regional-holdout read guard and score-once (BD-0250.4; seen in BD-0251.1 step 7 and BD-0252.2 step 6). RC-306 is the nearest row, but its meaning differs | M5-M6-MP-b 1 | open |
| D-41 | TF-E admission refusal (carried from round 1) | M4 16 | open |
| D-42 | sim-only verb in real mode; NS-11 out-of-bundle read; NS-11 missing member | M3-a 4 | open |
| D-43 | `CalendarFault` variants (BD-0013.2) and `CrsFault` variants (BD-0012.4) | W0-M0-b 15 | on BDX-0010's review list |
| D-44 | M2-a list: PO-GEN-3 synthetic origin; MF-6; incomplete registration; stake bounds; rearm; grid CRPS; T-YC-4 run refusal; Open-closure OSM-SA; GATE-KERN-7 output; pairing; crosswalk and lane (BD-0298.1); stage-2 class list; pilot order | M2-a 4 | open |

## E. Plan errata

| # | Plan section | Erratum | Sources |
|---|---|---|---|
| E-01 | §35.1 crate map | add a `frr-net-schema` row (OR2-01) | W0-M0-a P-7 |
| E-02 | §45 seed edges of BD-0008 and BD-0009 | they should depend on BD-0007.2, not on all of BD-0007 (B-01) | W0-M0-a P-1 |
| E-03 | §45 rows BD-0003 and BD-0333 | the rule-34–37 plants are counted in BD-0003 but implemented by BD-0333 | W0-M0-a P-8 |
| E-04 | BD-0044's plan citation | "Appendix H.2" should be App. K.4 row 41 | W0-M0-a P-8 |
| E-05 | BD-0344's row | calls the equation lint "rule-35" | W0-M0-a P-8; W0-M0-b 14 |
| E-06 | plan's `StreamSpec` | names Gauge's `EvidenceColour` inside `frr-core`; BD-0015 uses `ColourTag` (HYPOTHESIS) | W0-M0-b 13 |
| E-07 | BD-0328's pinned title | "on `frr-net::schema` alone"; still true as a module path under OR2-01 | W0-M0-b 11; M2-b P12 |
| E-08 | §12.11 vs §12.14, KILL-NET-1 | §12.11 adds "matches on orphans and false joins"; BD-0079 records both readings | M1-b P7 |
| E-09 | §16.4 `BoundKind` | no variant for pseudoflow closure or Hungarian assignment (BD-0097.2) | M1-d P-6(a) |
| E-10 | §22.4 | `DecisionCostRef` is used but never declared (BD-0140.1, HYPOTHESIS shape) | M1-d P-6(b) |
| E-11 | §17.4 | `LocalWorkPlanRef` is used in the enum but never declared (BD-0100.1) | M1-d P-6(c) |
| E-12 | carried G-ops errata | BD-0092 `check::call`; the 25 `YardEvent`s and `CarView` in BD-0100's acceptance; BD-0095.1's acceptance field; CX-x2-04's home question | M1-d |
| E-13 | §45.5 BD-0365 row (plan line 22384) | its dependencies (0264, 0305, 0337) should add 0278 (T2b oracle) | M2-a 2 |
| E-14 | §13.9 B step 2 | name the M2 owner of the real-data fits (now BD-0189.9) | M2-a 6 |
| E-15 | KILL-REG-1 consequence | should read "current-use window" | **ruled** OR2-03; M2-b P9; M3-b 13 |
| E-16 | §25.15 PO-CAP-3 | verification text garbled ("cannot qualify or deferred") | M2-b P9 |
| E-17 | §22.15 / GATE-ECON-1 owner row | the economics fallback is missing from the owner row | M2-b P9 |
| E-18 | `WorldUse` | has no sealed design-study variant (BDX-0013) | M2-b P9 |
| E-19 | BD-0280 pinned acceptance | "no bead yet produces the 3DEP grade profiles; I2 hand-off" is superseded by CX-x1-23 (BDX-0022) | M2-c (OR1-22, P14) |
| E-20 | §45 BD-0304 row | its input "D7 §26.9's `LawVersion` rows" has no seed producer; BD-0304.3 fills the gap | M3-b 12 |
| E-21 | §40.3 GATE-GEN-SEAL register | add BD-0308 as a filer and extend When to M4 | M4 1 |
| E-22 | §26.6 | "BD-0203" should read "BD-0314" for the MX concession-duty row | M4 2 |
| E-23 | §43.9 vs GATE-PLAN-3 owner row | "labelled real network" vs registered synthetic Class I-scale instances | M4 3 |
| E-24 | §40.3 KILL-PLAN-COLGEN ("M4 \| — \| —") | name the M4 exit review (BD-0249) as judge | M4 4 |
| E-25 | §40.3 KILL-CAP-1, KILL-CAP-2 ("M2 \| — \| —") | add M4 to When | M4 5 |
| E-26 | §23.6 | no filer or key for the M3 USD–CAD record (BDX-0018 is a conversion filer) | M3-a 10 |
| E-27 | §30.14, KILL-AGENT-LLMOPS | no list of operational desks | M3-a 10 |
| E-28 | §5, §39.12 | "fresh agent" is undefined for GATE-HARN-8 (BD-0373's D-NS-2) | M3-a 10 |
| E-29 | BD-0323 pinned acceptance | "BD-0297's T-CREW-1 receipt" should be "the T-CREW-1 receipt BD-0297's record names" (it is BD-0296.2's) | M3-a 10 |
| E-30 | KILL-CREW-PAIRING | interval rule (carried from round 1) | M3-a 10 |
| E-31 | §34.5 | "pending intents to `frr-ledger` … through `frr-fa-bridge`" conflicts with "no new package edge" and §35.2. Proposed: "the trusted composition routes a firm's ledger postings to `frr-fa-bridge` when `FirmScope.book` is `Some`" | M5-M6-MP-a P-7 |
| E-32 | §31.3 `effect.status` | no state for a release that `frr-release` refuses at admission (read as `Rejected`, HYPOTHESIS; OR1-C03) | M5-M6-MP-b 4 |
| E-33 | §29.7 | add: "A `CalibratedRiskLimit` receipt's `level` equals the tail level stated on the exposure-model card that its `model_version` pins" (OR1-C05) | M5-M6-MP-b 4 |
| E-34 | §37.5 GATE-SEC-1 | the independence rule for the defensive review is unstated (BD-0252.1 applies GATE-AUTH-1's, HYPOTHESIS) | M5-M6-MP-b 4 |
| E-35 | §35 GATE-SUITE-9 | no fail consequence or fallback (BD-0262.1, HYPOTHESIS) | M5-M6-MP-b 4 |

## F. Owner or operator rulings needed

| # | Question | Options in the logs | Evidence | Sources |
|---|---|---|---|---|
| F-01 | Must every gate bead commit `registries/gate_keys/<GATE-ID>.toml`? | Add a CV-9 addendum, then a round-3 sweep of the gate beads (the logs give no alternative) | BD-0005.1's `ledger/undeclared-key` rejects a record "whose gate has no declaration". Only **5 of 141** `kind:gate` beads name a key file; BD-0120 (C-32) is one that does not | W0-M0-a P-4, P-7 |
| F-02 | One test-profile hook rule or two (OR1-C06)? | (a) BD-0257.5 reuses BD-0234.5's hook (M3-a P3); (b) keep BD-0257.2's `MeterClientHook::PresentPriorHead` under `frr-release`'s `test-hooks`, with BD-0261.1's prohibited build covering both (M5-M6-MP-b 3) | BD-0234.5 uses the `frrd` feature `test-profile`; BD-0261.1 names `test-hooks` and BD-0234.2 (C-82). The release guard may miss the `frrd` hook | M3-a 3; M5-M6-MP-b 3 |
| F-03 | CV-11 for a rerun used as evidence | The summary `bead` and receipt folder name the rerunning child (both logs' reading), or the original shipper; amend CV-11 | BD-0403.1 and BD-0403.2 (HYPOTHESIS), BD-0371.1 (DESIGN reading); BD-0373 has the same pattern | M5-M6-MP-a P-2; M3-a 7 |
| F-04 | E2E rule for gate beads | Artifact-only e2e (BD-0238) or "Not applicable" (BD-0232) | Both are live; BD-0232's says "gate filing has no `frr` verb or runtime effect" | M3-b 11 |
| F-05 | Is `frr gate eval` a Cab verb? | (a) Register `gate.eval` as owner-proposed (M1-c, D-08); (b) make it an artifact step over BD-0320's CLI (M4 12) | BD-0163 step 5 and BD-0221 step 6 are `cab_step`s; `gate.eval` is not in BD-0052; M5-M6-MP-b treats the evaluator as not an `frr` verb (BD-0315.2) | M1-c 4; M4 12; M5-M6-MP-b |
| F-06 | BD-0172 battery task identity (x6 defect 9) | One-year episodes under a registered one-year row, or the full row with a declared episode cutoff | BD-0172 runs 10³ one-year episodes and opens BDX-0030's registered full row | M1-a 6 |
| F-07 | Who enforces GATE-INF-RULES' fail consequence ("no Fieldbook input to Train Sheet record runs")? | A child in WP-22's record-run admission path | BD-0163 states the consequence but nothing enforces it. OR1-C11's GATE-INF-SYN half is done (BD-0221.1) | M2-b P4; M2-c P4; M2-a 3 |
| F-08 | Single home for duplicated types | `UnitRestriction`: BD-0108.1 or BD-0111.5. `BrakeReadiness`: BD-0100.2 or BD-0111.3, then A-07 | Each pair declares the same `pub struct` | M1-a 9; M2-c P10 |
| F-09 | Home of `CustomsAuthority` | None stated. A-08 is graph-safe, but it would make `frr-core` (BD-0095.1) name a `frr-regime` type | BD-0095.1's `BorderInput.issuer: CustomsAuthority`; BD-0317 declares the type | M2-c P11 |
| F-10 | `MowRef` vs `WindowId` | BD-0103 declares `pub type MowRef = WindowId` (C-37), or round 3 renames the kernel field | BD-0108.1 carries a HYPOTHESIS alias | M1-b P1 |
| F-11 | Homes of `Pin` and `ProviderLaneId` in BD-0012.5 | Confirm, or move them | Allocation HYPOTHESIS; the plan's I5 paragraph does not list them | W0-M0-b 8 |
| F-12 | Home of `FxPathCard` and `FxPathSeries` | The world-card schema owner (for example BD-0082) declares both at M1, and BD-0228.3 imports them | BD-0191.1 (M2) builds a three-currency card; only BD-0228.3 (M3) declares `FxPathSeries`; A-18 shows BD-0191.1 → BD-0228.3 would form a cycle and break milestone order | M2-c P9 |
| F-13 | Crate direction for `BoxViolation::NotPeriodic` | Keep `frr-maxplus` → `frr-macro` (BD-0182.3 → BD-0182.4), or move the refusal into `MaxPlusRefusal` (DESIGN) | M2-c's own contract edge (B-05) | M2-c P12 |
| F-14 | Owner for T-ECON-14 (branch hindcast, M3, deferred) | A new BDX bead in WP-39 at M3 | No bead owns it | M2-b P11 |
| F-15 | Owner for T-ECON-9's M1 spike | Name an owner, or record it as folded into BD-0209.3 | — | M2-a 9 |
| F-16 | Producer of the kernel `LookaheadMeet` baseline (plan lines 5859, 17823) | The M1 kernel or dispatch-heuristics scope names an owner | BD-0194.3 re-implements BD-0126.2's `DH-dispatch-lookaheadmeet@1` (DESIGN) | M2-c P2 |
| F-17 | Owner for GATE-REG-1's blocked-scope release guard | The M2 scope names it; BD-0233.4's two-cause refusal then cites it | BD-0207 tests `held_scope_refusal`, BD-0089 records blocked scopes, BD-0208.2 files the gate | M3-b 4 |
| F-18 | A separate KILL-AGENT-LLMOPS registration bead? | A new BDX that BD-0227.4 waits on, or keep the registration in BD-0276.1 | BD-0276.1 registers after GATE-ARENA-3's company-level precision is known (not per desk) | M3-a 2 |
| F-19 | Gate BD-0402 on KILL-SUITE-3? | Add A-09, or not | KILL-SUITE-3's consequence ("no joint-decision product") conflicts with BD-0402's demonstration if the kill fires | M5-M6-MP-a P-5 |
| F-20 | Direct edges for paths through BD-0242's subtree | Add A-10 to A-12, or rely on BD-0242 | Feasible today; such a path breaks if BD-0242 is re-scoped | M5-M6-MP-a P-10 |
| F-21 | Default for sampled-ordering census entries | Keep `SampledRule::CountInU` (DESIGN default, fail closed), or an owner ADR before BD-0243.1 commits a roster | BD-0243.1 | M4 15 |
| F-22 | GATE-GEN-SEAL per card or per family | — | BD-0308.3 files a GATE-GEN-SEAL record (key `shortline-mx-v1`); BD-0402.2 treats its seal as a CV-7 receipt; L-expansions-b item 6 | M4 17 |
| F-23 | KILL-KERN-PDES verdict vocabulary | Keep BD-0249's "exception met or not met" (DESIGN), or rule otherwise | The plan's rule reads "no PDES unless …" | M4 18 |
| F-24 | WP-60 and BD-0253 children: MP or M4? | Apply OR1-05's reading (`ms:` is where the WP starts), or relabel | The text says "Milestone: MP (M4–M5 on the partner branch)"; the labels are `ms:M4` | M4 19 |
| F-25 | OR1-C05 fallback | If BD-0342 cannot carry a tail level (C-47), BD-0257.2 refuses `None` only and OR1-C05 returns to the operator | BD-0257.2's DESIGN depends on C-47 | M5-M6-MP-b 2 |
| F-26 | Operator-only field changes | BD-0019.1 title, suggested: "frr-core Gauge wire values: `CheckReceiptRef`, `ClaimType` wire enum and the CheckKind mapping". BDX-0019 acceptance: `gate-epi-7` → `GATE-EPI-7` (OR1-22 permits it) | Both are unchanged in the tracker. BD-0328's title is plan-pinned (E-07) | W0-M0-b 10–12 |
| F-27 | Run a BD-0053 batch like CV-5? | An `apply_rulings.py` rule that adds X → BD-0053 wherever acyclic, milestone-ok and not yet reached | A-15: 50 candidates, of which 49 are safe; BD-0052 would cycle | W0-M0-a P-5 |

**Already ruled (no action):**
- M1-b P2 (schema crate): OR2-01.
- Scratch collisions: OR2-02.
- The KILL-REG-1 window reading and executor (M2-b P9, M3-b 3, M5-M6-MP-b 6, OR1-C10): OR2-03 and OR2-05.
- CV-10 coverage at every exit (M5-M6-MP-b 5): OR2-04, kills with no filer only. Residual fact check: whether KILL-SEC-2, KILL-AUTH-MATRIX and KILL-CAB-UNIFIED have filers.
- Exit-commit lanes (M5-M6-MP-b 8): OR2-06, cited in BD-0249.
- KILL-AGENT-LLMOPS cited under its filer's key: OR2-04, applied by M3-a.

## G. Rule slips and incidents reported in the logs

| # | Scope | Slip or incident | Consequence and state |
|---|---|---|---|
| G-01 | W0-M0-a | Early `q.py` in the shared scratchpad root, replaced by another agent's file of the same name; one heredoc into python (no file created) | Moved to `W0-M0-a/`, then to `r2-W0-M0-a/` |
| G-02 | W0-M0-a | Its scratch applier dropped a second `APPEND_TO` block (loop-variable clash) | 4 Plan-references lines re-added once (BD-0036, BD-0038, BD-0039, BD-0040); the other specs were rechecked |
| G-03 | W0-M0-b | One `br dep add` without `--actor`, with metadata `{"plan":"x"}` (events show actor `jemanuel` at 09:15:52) | The only non-`polish-r2-*` actor in round 2; repaired by the operator (B-06) |
| G-04 | M1-a | Overwrote existing shared-root files `clos.py`, `chk.py` and `audit.py`, which other agents used; their contents are unrecoverable. Its own `sub.py`, `d_*.md` and `e_*.json` remain in the root | `audit.py` was M5-M6-MP-b's (G-14 confirms). Owners must regenerate |
| G-05 | M1-b | Overwrote an existing shared-root `q.py` | Probably the W0-M0-a collision (G-01); it triggered OR2-02 |
| G-06 | M1-c | Pre-OR2-02 scratch in the root (own files, nothing overwritten) | Left in place |
| G-07 | M1-d | Overwrote another agent's root `reach.py`; one `sed -i ''` on its own patch file; one empty heredoc | M1-d reports that the owner restored `reach.py`. M5-M6-MP-b had created a root `reach.py`, and its log does not mention a restore |
| G-08 | M2-a | Edge BD-0365.1 → BD-0278.3 added without `--metadata` | `check_tracker` error from 15:52 until the operator re-added the edge at 16:03 (B-07); M2-c, M3-a and M4 all saw it |
| G-09 | M2-b | `m2b_*` scratch in the root (own files) | Left for the operator |
| G-10 | M2-c | Importing `m2c_apply.py` made Python write `m2c/__pycache__/`, a file write outside Write and Edit | Left in place, for the operator to remove |
| G-11 | M3-a | Pre-OR2-02 scratch in `m3a/`; no other slip | — |
| G-12 | M3-b | `M3-b/` folder and a root `scan.py` before OR2-02 | Left in place |
| G-13 | M4 | Pre-OR2-02 scratch in `m4/`; no other slip | — |
| G-14 | M5-M6-MP-a / M5-M6-MP-b | MP-a: scratch folder `r2a/` instead of OR2-02's `r2-M5-M6-MP-a/`; one empty heredoc; a zsh flags expansion failed (no change). MP-b: root `show.py`, `lint.py`, `reach.py`, `patch.py`, `b1…b11.txt` and `audit.py` before OR2-02; one comment batch failed on quoting and was rerun once | No tracker effect |
| G-15 | all | Logs for M1-a and M1-c name only `--lock-timeout 30000 --no-auto-flush` | Not a slip: the events table attributes every round-2 mutation to its `polish-r2-<scope>` actor, except G-03 |
