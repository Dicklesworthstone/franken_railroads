# Polish round 2: scope M1-b

Actor: `polish-r2-M1-b`. Scope: the 78 `ms:M1` issues in WP-04, WP-08, WP-22, WP-25, WP-27 and WP-28. 26 of them were untouched in round 1.

**Round size: large.**
- All 26 untouched issues are now at round-1 standard.
- 44 issue descriptions were revised in total.
- 4 contract edges were added.
- No children were created and no comments were added.
- No acceptance field was changed.

Checks:
- After every batch: `br dep cycles` found no cycles, and `check_tracker.py --from-db` reported 0 errors and 0 warnings.
- The last run checked 1,062 issues. The count grew during the session because other scopes were creating issues.

Every mutation went through `br update --description-file - --if-unchanged <updated_at>`. Each one was validated first by a read-only checker, which confirmed:
- all 13 headings are present and in order;
- there is no placeholder text;
- no FACT, DESIGN, HYPOTHESIS or TARGET label was dropped;
- each pinned plan acceptance quote is still verbatim;
- no new pointer was introduced;
- no description shrank.

## 1. OR1-09 special focus (kernel never depends on `frr-infer` or BD-0305)

I checked every WP-22 issue and BDX-0023 for text that contradicts OR1-09. Two contradictions remained, both in the epic. After the edits below, every mention of BD-0161, `frr-infer`, BD-0305 or BD-0036 in kernel text says that the kernel does not depend on them.

| Key (ID) | Change | Why |
|---|---|---|
| WP-22 (frr-u6r) | The WP-08 line no longer says BD-0305 supplies `ProfileDigest` for BD-0108.2. It now says BD-0327 `frr-net::schema` supplies `SpanRef`, the rights records, `ControlState` and `ProfileDigest`, and that BD-0305 is never a kernel dependency. | OR1-09; §44.4 rule 34 |
| WP-22 (frr-u6r) | Replaced the line "WP-30: `frr-infer`'s factored `ControlState` (BD-0161.1 → BD-0108.1)" with "WP-30: none". The new line explains that `frr-infer` only re-exports `ControlState`. | Directly contradicted OR1-09 |
| WP-22 (frr-u6r) | Added BD-0103 → BD-0111.5 (`SlowOrder`, `WorkWindow`) and BD-0102.2 (`PassageDelta`, `PeriodSummary`) to the WP-21 line. | Hand-off completeness |
| WP-22 (frr-u6r) | Changed the CV-1 path to `<GATE-ID>` in upper case. Added CV-9 key declarations at the gate beads, and noted that KILL-KERN-D0 has a register filer, so CV-10 does not apply to it. | OR1-03, CV-9, CV-10 |
| BD-0108 (frr-u6r.4) | The "Factored control state" binding now says `ControlState` is imported from BD-0327 and that `frr-infer` re-exports it. | OR1-09 |
| BD-0117 (frr-u6r.13) | New test 14, `kernel_closure_excludes_infer_ingest_and_ledger`, which also plants a kernel → `frr-infer` edge that must fail. | OR1-09 witness |
| BD-0117 (frr-u6r.13) | New test 15, `control_state_and_profile_digest_resolve_to_schema`, which plants a second `ControlState` that must fail. | OR1-09 witness |
| BD-0117 (frr-u6r.13) | Added a "Schema-homed types" paragraph, the planted cases, an acceptance checkbox and a risk: the `frr-net` crate is also the ledger and producer crate (proposal P2). Changed "thirteen" tests to "fifteen". | OR1-09 witness |
| BD-0305 (frr-ur0.13) | Dependencies now list BD-0327 [contract] and BDX-0022. They also state that the kernel takes `ProfileDigest` from BD-0327 and never from this bead. | OR1-09; CX-x1-25 folded |

## 2. Untouched issues brought to round-1 standard (26)

Each untouched issue now has the following, where it applies:
- named tests, each with an input, an expectation and a failure meaning, plus named mutants;
- the §45.2 e2e contract, with CV-4 exits and CV-8 step types;
- one verb per `cab_step` (OR1-C02);
- a CV-11 bead field;
- CV-7 receipt paths and CV-9 keys;
- the rulings and comment-only items folded into the description;
- no pointers.

### Kernel (WP-22)

| Key (ID) | What changed | Why |
|---|---|---|
| BD-0105 (frr-u6r.1) | Failure meanings for all 13 tests. Mutants `score_children_against_last`, `oseq_u32` and `external_same_round`. CV-7 receipt. | Tests were names and expectations only |
| BD-0107 (frr-u6r.3) | Folded the `[polish r1]` E_MAX/R_MAX boundary comment into the tests: event 1,048,576 commits, 1,048,577 raises RC-523; round 64 runs, round 65 raises. Added failure meanings, mutants `cap_lt_not_le` and `registry_from_comments`, a CV-7 receipt and a registry-derivation receipt. | Comment-only ruling (OR1-C12) |
| BD-0108 (frr-u6r.4) | Removed the `BD-0108.children.json` pointer. Listed the children's producers: BD-0327, BD-0092.3, BD-0103, BD-0085.3 and BD-0359. Gave the parent test an input, expectation and failure meaning, and added mutant `truth_only_check`. CV-7 receipt. | Pointer; hand-off; tests |
| BD-0109 (frr-u6r.5) | Dependencies now say `securement_work` comes from BD-0108.2 and `movement_duty` from BD-0108.1. All 11 tests have input, expectation and failure meaning. CV-7 receipt. | Hand-off names; tests |
| BD-0111 (frr-u6r.7) | Removed the pointer. Folded CX-x2-32 into the BD-0111.1 bullet: `attach_exposure_binning`, code 540, no stream when `hazard_card` is `None`. The BD-0111.5 bullet now names BD-0102.2's `PassageDelta` and `PeriodSummary`. Added BDX-0023 [build] and the child-level producers to Dependencies. Gave the parent test an input, expectation and failure meaning. CV-7 receipt under BD-0111.6 (CV-11). | Pointer; comment fold; hand-off |
| BD-0111.2 (frr-u6r.7.2) | Folded the `[polish r1]` `yard` snapshot-section comment. Named its producers BD-0112, BD-0100 and BD-0096. Made the acceptance quote verbatim with the child acceptance field. Ten tests now have the full format, including new test `yard_section_roundtrip`. Two mutants. CV-7 receipt. | Comment fold; the quote had been paraphrased |
| BD-0111.4 (frr-u6r.7.4) | Named the BD-0350 and BD-0352 types. Nine tests have the full format, using the FX-KERN-18 moment figures. Mutant `recheck_on_view`. Verbatim quote. CV-7 receipt. | Tests; quote |
| BD-0111.5 (frr-u6r.7.5) | Folded OR1-23: the BD-0103 `SlowOrder`/`WorkWindow` fields are given verbatim. Builds `PassageDelta { … }` and `PeriodSummary` from BD-0102.2. Folded the `degrade` snapshot-section comment. Ten tests plus mutant `clear_by_source_only`. Verbatim quote. CV-7 receipt. | Ruling and comment folds; hand-off |
| BD-0113 (frr-u6r.9) | Folded the `[polish r1]` CV-7/CV-8 comment. The old step 5 (four verbs) is now steps 5–8, and the denominator is 9. Each test group now maps to its fixture, expectation and failure meaning. CV-7 receipts `t_kern_12` and `kernel_frontier_causality`. | OR1-C02; comment fold |
| BD-0114 (frr-u6r.10) | Folded the `[polish r1]` comment: receipts, the CV-8 step types, and the seven monitors addressed by type (`SeparationMonitor`, `SecurementMonitor`, …). Fixture 14's `ControlState` is the BD-0327 type. The old steps 2 and 3 are now steps 2–6, and the denominator is 10. Test groups have the full format. | OR1-C02; comment fold; OR1-09 |
| BD-0115 (frr-u6r.11) | Added BD-0111 [build], an edge from round 1 that was missing from the text. The old step 6 is now steps 6–8, and the denominator is 9. Test groups have the full format. CV-7 receipts `t_kern_14` and `kernel_hos_actual_duty`. | Edge not in text; OR1-C02 |
| BD-0116 (frr-u6r.12) | Added BD-0111 [build] to the text. The old five-verb step 4 is now steps 4–8, and the denominator is 9. Test groups have the full format. CV-7 receipts. | Edge not in text; OR1-C02 |
| BD-0119 (frr-u6r.15) | Moved CV-9 key `m1-causality` under the Proof heading. Decision (DESIGN): GATE-KERN-3 is one owner-row record with a per-criterion table, so a single key is enough. This answers F-kernel proposal 7. New tests `check_key_declared` and `record_immutable_after_filing`. CV-7 receipt. | `[polish r1]` comment fold |
| BD-0121 (frr-u6r.17) | Moved CV-9 keys `m1-hos` and `m1-hos-predicate` under the Proof heading. Tests have the full format, plus new test `check_keys_declared`. Close evidence names both CV-1 paths. | `[polish r1]` comment fold |
| BD-0349 (frr-u6r.18) | All 19 tests have input, expectation and failure meaning. FX-KERN-11 numbers: envelope ≈ 142 m; 120 m refused; 160 m with visibility 320 m admitted; visibility 250 m refused because 125 < 142. The old steps 2–4 are now steps 2–8, and the denominator is 10. CV-7 receipts. | Tests were names only; OR1-C02 |

### Roadbed (WP-08)

| Key (ID) | What changed | Why |
|---|---|---|
| BD-0075 (frr-ur0.8) | The verb-less `cab_step` builds are now CV-8 `artifact_step`s over the `frr-bench` run manifest (runner `xtask bench t-net-9`, HYPOTHESIS name). Added CV-4, the §45.2 field list, failure meanings and CV-7 receipts. | CV-8 violation: no Cab verb exists |
| BD-0076 (frr-ur0.9) | The text already consumed BD-0077's issued `PointLink`s as its frame source; this is now an explicit producer with an edge (E3). The verb-less steps are now CV-8 artifact steps (`xtask net party-resolve`, HYPOTHESIS). Added CV-4, failure meanings and CV-7 receipts. | Missing hand-off edge; CV-8 |
| BD-0077 (frr-ur0.10) | Added the BD-0027 point holdout manifest as a producer (edge E4), and the BD-0076 and BDX-0004 consumers. The verb-less steps are now artifact steps (`xtask net pt-snap` and `xtask net border-census`, HYPOTHESIS). All 14 tests have the full format. CV-4. CV-7 receipts. | Missing edge; CV-8 |
| BD-0078 (frr-ur0.11) | Removed the `children.json` pointer. Named the producers' outputs. Added BDX-0004 as a consumer. New bundle test `po_receipt_bundle_complete`. The e2e's four `cab_step`s over cargo suites are now `artifact_step`s (CV-8). CV-4. CV-7. | Pointer; CV-8 |
| BD-0078.1–.4 (frr-ur0.11.1–.4) | Every test has a failure meaning; in .3 and .4 the tests had been names only. The e2e steps are now `artifact_step`s. CV-7 receipts per child, and BD-0078.4 adds a separate held-out-merger section receipt. | Round-1 standard |
| BD-0305 (frr-ur0.13) | Covered in §1. In addition: all 12 fixtures have the full format, plus new test 13 `types_import_from_schema`. The e2e names the verb `frr net rail-profile` (`net.rail_profile`, HYPOTHESIS), matching BDX-0022's steps, and uses a `--grade-at` flag (HYPOTHESIS) for the refusal steps. CV-4, CV-11, CV-7. | Unnamed verb; tests |
| BDX-0004 (frr-ur0.16) | Folded CX-x3-79. A run without a committed manifest gets RC-841, an untagged cost entry 863 and an unproduced-deliverable ratio 162; all three numbers come from BDX-0010, and their exit class is HYPOTHESIS. All 8 e2e steps are now artifact steps: step 3 had been an `xtask` `cab_step`, and step 2 cited BD-0038's unnamed verb. The step count of 8 and the acceptance field are unchanged. Tests 5, 7 and 12 name their codes. | CV-8; CV-6 wording replaced by registered codes |
| BDX-0022 (frr-ur0.18) | Every test has a failure meaning. Step 7 uses BD-0305's `--grade-at` form. Dependencies name the BD-0327 types reached through BD-0305. Replaced the `_slice_notes.md` pointer with the content of F-kernel D-4 and P-1, checked against the notes. CV-7 receipts. | Pointer; tests |

## 3. Round-1 rulings and cross-checks applied to issues touched in round 1

| Key (ID) | What changed | Why |
|---|---|---|
| BD-0108.1 (frr-u6r.4.1) | `UnitWorkWindow.source: MowRef` cited BD-0103 for `MowRef`, but BD-0103 declares only `WindowId`. The consumer side is fixed: `MowRef` is an alias of `frr_mow::WindowId` (HYPOTHESIS). | Hand-off name mismatch (proposal P1) |
| BD-0111.6 (frr-u6r.7.6) | The summary bead field now reads `BD-0111.6` instead of `BD-0111` (CV-11). The restore + run-until step is split into steps 6 and 7, so the denominator is 10, and the test is renamed `summary_denominator_10`. | CV-11; OR1-C02 |
| BD-0118 (frr-u6r.14) | Split the two-verb steps 2 and 5. The denominator is 9. | OR1-C02 |
| BD-0120 (frr-u6r.16) | Changed the uses path to `<GATE-ID>`. | OR1-03 |
| BD-0138.3 (frr-wab.4.3) | The summary bead field now reads `BD-0138.3`. Step 10 names code 863. | OR1-C01; BDX-0010 row 863 |
| BD-0147.2, BD-0147.4, BD-0147 (frr-9t0.1.2, .1.4, .1) | Summary bead fields and receipt folders now name the shipping children `BD-0147.2` and `BD-0147.4`. The parent's close evidence uses the same paths. | CV-11 (OR1-17) |
| BD-0150 (frr-2hg.2) | Folded CX-x2-29. The BDX-0012 edge existed but the text never named its producer; Dependencies now give `MeasurementCost { money, staff_min, track_window, latency }`. | Comment-only ruling; hand-off |
| BD-0079 (frr-ur0.12) | Added CV-9 check keys under the Proof heading for GATE-NET-BUILD, -PARTY, -PT, -BORDER, -LIN and KILL-NET-1 (`m1-evaluation`); all are DESIGN defaults, HYPOTHESIS until first filing. The record now reads both of BDX-0004's kill readings: it decides on the §12.14 owner text and escalates when `readings_disagree`. | CV-9; hand-off with BDX-0004's `kill_inputs` |
| BD-0071 (frr-lye.8), BD-0137 (frr-wab.3), BD-0139 (frr-wab.5), BD-0135.2, .4, .5 (frr-wab.1.2, .1.4, .1.5) | Added failure meanings for every test. | Round-1 test standard |
| BD-0139 (frr-wab.5) | Removed escaped `\"` quotes from the plan acceptance quote, so it is verbatim again. | The pinned quote was not verbatim |

Verified with no change needed:
- every CX and OR1 comment tag in scope is now cited in its description;
- every blocking edge's producer is named in its consumer's Dependencies section;
- every plan bead's acceptance quote is verbatim;
- BD-0135.6 consumes BDX-0023's `ExposureStream` through `check_coverage()`, which closes F-kernel proposal 1;
- every edge is milestone-consistent (M1 consumers of M0 or M1 producers only).

## 4. Edges added (all `{"plan":"polish round 2","purpose":"contract",…}`)

| # | Consumer → producer | Purpose |
|---|---|---|
| E1 | BD-0111.2 (frr-u6r.7.2) → BD-0112 (frr-u6r.8) | Implements BD-0112's `SnapshotSection` for the registered `yard` section. A restore without it gives `MissingSection`. |
| E2 | BD-0111.5 (frr-u6r.7.5) → BD-0112 (frr-u6r.8) | The same, for the `degrade` section. |
| E3 | BD-0076 (frr-ur0.9) → BD-0077 (frr-ur0.10) | BD-0076 freezes its GATE-NET-PARTY pair frame from BD-0077's issued `PointLink`s and `LinkageDenominators` (A4 step 5 reads the A5 output). |
| E4 | BD-0077 (frr-ur0.10) → BD-0027 (frr-neo.3) | The snapper runs only under the point holdout manifest that BD-0027 commits (A5 values, T-NET-2 frame, seed and draw rule; GATE-SRC-HOLDOUT). |

All four edges are acyclic and go M1 → M1 or M1 → M0, and `check_tracker` reports them rule-34 clean. E1 and E2 were already reached through the parent's BDX-0023 edge; they are added to make the contract explicit.

No CV-5 edges to BD-0048 or BD-0049 were added.

## 5. Children created

None.

## 6. Proposals for the operator and other scopes

- **P1 (BD-0103, WP-21, another scope).** BD-0108.1 and BD-0111.5 need one name for the work-window identity. BD-0103 publishes `WindowId`; BD-0108.1 used `MowRef`. Proposal: BD-0103 declares `pub type MowRef = WindowId`, or round 3 renames the kernel field to `WindowId`. Until then the alias is labelled HYPOTHESIS in BD-0108.1.
- **P2 (BD-0327 and the operator).** `frr-net::schema` is a module of the crate `frr-net`, which also hosts BD-0036's ledger and BD-0305's producer. A kernel Cargo dependency on `frr-net` would therefore link both, and BD-0117's new test 14 would fail or pass vacuously. Proposal: ship the schema as its own crate (for example `frr-net-schema`), or extend check-deps to module granularity. OR1-09's homing holds either way. This is recorded as a risk in BD-0117.
- **P3 (BD-0038, BD-0040, BD-0014's verb registry).** BD-0038's "replay verb" and BD-0040's "parity verb" have no names. BDX-0004 now drives them through `xtask e-net run`. Proposal: register HYPOTHESIS verb names beside the OR1-C04 list.
- **P4 (BD-0014's verb and harness registry).** Register the names introduced as HYPOTHESIS in this round:
  - verb `frr net rail-profile` (`net.rail_profile`) with flag `--grade-at`;
  - harness commands `xtask bench t-net-9`, `xtask net party-resolve`, `xtask net pt-snap`, `xtask net border-census` and `xtask e-net run`.
- **P5 (BD-0169, WP-32, scope M1-a).** H-assets proposal 1 asked for a possession race at Cab level. The kernel part stays in BD-0114's fixtures `po_mow_3_possession_race` and `po_mow_3_overrun_keeps_protection`. The actor-level sequence belongs in BD-0169's e2e, which already depends on BD-0103: desk pending, `frr decide` propose and commit, observe reports, and RC-420 on work without possession.
- **P6 (BD-0337, BD-0365, other scopes).** If they produce real-corridor profiles, they should call the same `frr net rail-profile` verb that BD-0305 and BDX-0022 now use.
- **P7 (plan erratum, already flagged in BDX-0004).** KILL-NET-1's §12.11 and §12.14 texts differ: §12.11 adds "matches on orphans and false joins". BD-0079 now records both readings. The plan should pick one.
- **P8 (CV-5 batch, operator).** These e2e scripts need BD-0048 and BD-0049 edges if they lack them: BD-0075, BD-0076, BD-0077, BD-0078, BD-0305 and BDX-0022.
- **P9 (residual, round 3).** BD-0334, BD-0343, BD-0138.1 and BD-0138.3 give every test an input and an expectation but no explicit failure meaning. I left them for round 3 because they were within round-1 standard for inputs and expectations, and I spent this round's budget on the untouched issues.

No merges and no edge removals are proposed.

## 7. Incidents

- **Overwrite of a shared scratch file.** I wrote my query helper to the session scratchpad root as `q.py`. That overwrote a file of the same name that already existed there, probably another agent's scratch helper, since the scratchpad is shared. The original content is lost; nothing was deleted. From then on I used only the private subfolder `scratchpad/r2-M1-b/`.
- **Rule compliance.** I wrote no file with a shell redirect, tee, cp, `sed -i` or a heredoc. I ran no `bv`, made no web access, and used no delete, close, `dep remove`, status change or sync.
