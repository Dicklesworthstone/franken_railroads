# Polish round 1: scope C-waybill (WP-02, WP-06, WP-07, WP-30, WP-44, WP-56)

**Actor:** `polish-r1-C-waybill`. Every mutation was a `br` call with `--lock-timeout 30000 --no-auto-flush`.

**Process.** The scope lead split the work across three helpers:
- fork A took WP-06;
- fork B took WP-02 and WP-07;
- fork C took WP-30, WP-44 and WP-56.

A rate limit stopped all three mid-round. Each was resumed and checked the tracker before redoing anything. The lead then fixed the cross-fork hand-offs and ran the checks.

**Conventions applied.** Every revision follows:
- CV-1, including the later ruling that gate folders use the upper-case gate ID;
- CV-3, CV-4, CV-6 and CV-7;
- CV-8 and CV-9, adopted mid-round; every description revised before then was re-revised for them.

**Totals.** 114 issues are now in scope: the 75 original issues plus 39 polish children.

**Final state, read-only checks by the lead:**
- All 75 original issues were revised.
- The 108 bead descriptions keep the 13 headings in order, with no TODO, TBD or FIXME text.
- No `docs/delivery/GATE-…` path and no lower-cased gate folder remain.
- No "see the plan" substitutes remain.
- There are no duplicate external refs, and every issue is still `open`.
- The 135 blocking edges from in-scope issues include no earlier milestone waiting on a later one.
- `br dep cycles` reports no cycles.
- No seed title or `acceptance_criteria` field changed, and no description shrank.

**Forbidden actions.** None were used: no delete, close, `dep remove`, status change, sync, `--force` or `.beads/` edit.

## Cross-cutting changes (every revised bead)
- **Tests.** Every unit test is a named row with an input, an expectation and a failure meaning. Missing negative, potency and mutation cases were added: about 330 named tests in WP-30/44/56 alone.
- **E2E sections:**
  - each runs on `e2e/lib/runner.sh` (BD-0049) and BD-0048's validator, with BD-0049's step-record fields and one summary line;
  - each has a planted negative run (`E2E_PLANT=…`);
  - script exits follow CV-4 (0/2/3). A Cab verb's exit follows CV-3, so "exit 8" now always means a Cab verb, never the script;
  - under CV-8, `cargo`, `xtask`, shell tools and `frr-archive` run as plain child processes logged by `artifact_step` with a digest and a declared predicate.
- **W0 beads** (BD-0007, BD-0010) run on a new Week-0 minimal runner, BD-0007.3, which writes BD-0049's record shape. They have no edge to BD-0048 or BD-0049, which are M0; BDX-0002 reruns them at M0.
- **Gate records** use CV-1 paths `docs/delivery/gates/<GATE-ID>/<YYYY-MM-DD>-<check-key>.md`. Missed dates and kills go to `docs/delivery/events/`. Each gate bead declares its CV-9 kebab-case check keys under "Proof obligations, gates and kills":

| Gate bead | Gate | Keys |
|---|---|---|
| BD-0011 | GATE-SRC-EP724-ARCHIVE | 1 |
| BD-0035 | GATE-SRC-EP724-XWALK | 1 (its alias declares none) |
| BD-0031 | GATE-SRC-FREEZE / GATE-SRC-HOLDOUT | 9 / 4 |
| BD-0074 | GATE-SRC-DRIFT / GATE-SRC-LIC | 4 / 2 |
| BD-0269 | GATE-SRC-MIRROR | 5 |
| BD-0163 | GATE-INF-RULES | 11 |
| BD-0221 | GATE-INF-SYN | 7 |
| BD-0246 | GATE-INF-H2H | 7 |

  BDX-0007 declares a key grammar instead: `<source-key>-<trigger>`.
- **Close evidence** names CV-7 receipts: `docs/delivery/receipts/<bead-key>/<date>-<test-or-script>.json`.
- **Refusal codes.** Codes the plan does not register use CV-6 wording. Conversion-proposed codes (250, 251, 254, 256, 263, 330, 630, 860, 869, 871) are cited as HYPOTHESIS. No RC number was invented.
- **Conversion rulings** that existed only as comments are now folded into the descriptions. The comments stay in place. The folded rulings are: CA-001, CA-006, CA-007, CA-011, CA-012, CX-x1-03, CX-x1-04, CX-x1-06, CX-x1-42, CX-x1-43, CX-x1-44 and CX-x1-48.
- **Self-containment.** PO, gate, kill, RC and OPEN texts that were only cross-references are now copied in, for example KILL-EPI-6, PO-SRC-13, RC-220, OPEN-INF-10, the GB-INF-3/4 cards and the §14.4 variants table.

## Changes by issue

### WP-02 Week-0 archive
| Key | Tracker ID | What changed and why |
|---|---|---|
| WP-02 | frr-35w | Bead map with children; names the Week-0 runner; CV-1 gate path; states why there is no BD-0049 edge |
| BD-0007 | frr-35w.1 | Split into 4 children. Manifest dispositions now map one to one onto BD-0025's `AcquisitionDisposition`, adding `CapturedUnpinned`, which BD-0009 used but the manifest lacked. Added the `role` field, a tool exit table, +3 tests and `e2e/week0_snapshot_tool.sh`. CV-8: `frr-archive` is not an `frr` verb, so its steps are artifact steps over `report.json` predicates |
| BD-0008 | frr-35w.2 | Licence-evidence rows, +3 tests, e2e step mapping to BD-0010, CV-7 |
| BD-0009 | frr-35w.3 | Split into 3 children, one per acquisition family. OPEN-SRC-1 probe record moved to a CV-7 receipt. `CapturedUnpinned` for unpinned ArcGIS reads |
| BD-0010 | frr-35w.4 | Folded CA-012 and CX-x1-03: CV-4 exits replace the exit-8 HYPOTHESIS, the runner is BD-0007.3, and BDX-0002 reruns at M0. Planted run; tests 10–11; CV-8 artifact steps with predicates; CV-7 |
| BD-0011 | frr-35w.5 | CV-1 path and GateReceipt front matter. Folded CX-x1-04: the record is immutable and lineage belongs to BDX-0002. Missed-deadline NotRun event. CV-9 key `archive`; tests 5–8 |

### WP-06 Waybill registry
| Key | Tracker ID | What changed and why |
|---|---|---|
| WP-06 | frr-neo | Bead map with children. BDX-0007 evaluates KILL-SRC-1/2 (CX-x1-48). GATE-SRC-MIRROR is M1 with an M0 + 1 month date, and a missed date writes an event (CA-011). BD-0041 and BD-0320 dependencies, CV-1/8/9 notes, refusal-code summary |
| BD-0025 | frr-neo.1 | Split into 5 children; the parent keeps the verbatim type block, the LIC table and the acceptance. Codes 254 and 330 cited as conversion-proposed. Lost CAS is exit 6 with CV-6 wording. Tests 1–24 tabled, plus mutants `mut-join-drop-sharealike` and `mut-taint-by-values-used`. CC0 defect recorded |
| BD-0026 | frr-neo.2 | Fork A: CLI verbs `src.register`/`src.adopt` (HYPOTHESIS), idempotent adoption, a flipped byte gives RC-525 exit 8 (Cab), census CV-7 receipt, tests 1–13, 8-step `e2e/waybill_register_m0.sh` (CV-8 steps 7–8), downstream list. **Lead:** the Week-0 disposition mapping now matches BD-0007's contract one to one: `Captured`→`Complete`, `CapturedUnpinned`→`CompleteUnpinned`, `Planned` never adopted. The `role` field maps to licence evidence (`LicenceEvidence`→`IsEvidence`). Cites the BD-0009.1 OPEN-SRC-1 probe receipt. Fixed the manifest's provenance (written by BD-0007.2, not "filed by BD-0011"). Tests 14–15 |
| BD-0027 | frr-neo.3 | Folded CA-001 (RolePlan v1 ownership). BD-0026 edge; `frr src holdout commit`; a re-commit under an old ID exits 6 with code 630 (HYPOTHESIS). Tests 1–14; 5-step `e2e/holdout_commit.sh`; downstream BDX-0022 |
| BD-0028 | frr-neo.4 | ADR path `docs/adr/ADR-TBA-provenance-licence-freeze.md` (CV-2); type-digest table; `xtask adr-freeze-check`; tests 1–5. **Lead:** the downstream list names BD-0361.1, which holds the contract edge |
| BD-0029 | frr-neo.5 | Split into 5 test children by PO group. Tests 1–51 kept; 52–56 added. Codes 250 and 251 cited as proposed. 15-step `e2e/waybill_m0_contract.sh` with planted `rewrite_pinned` |
| BD-0030 | frr-neo.6 | Folded CX-x1-44: `PostPollHook`, a per-source poll log, "an Unchanged poll is never a missing month", and SRC-MX-003 deadlines only after BD-0324.5. CV-6 for the unregistered endpoint. Tests 11–15; 7-step `e2e/waybill_mirror_poll.sh` with planted `evade_403` |
| BD-0031 | frr-neo.7 | CV-1 paths and 13 CV-9 keys. Folded CX-x1-06: BDX-0002's rerun receipt is cited beside BD-0010. Evidence map keyed to BD-0029's children. Tests 5–7 |
| BD-0072 | frr-neo.8 | Split into 3 children. Folded CX-x1-42: the KILL-SRC-2 review surface at an evidence cut. Tests 18–26; 11-step `e2e/waybill_drift_battery.sh` with planted `schema_blind` |
| BD-0073 | frr-neo.9 | Split into 3 test children. Failure meanings for tests 1–32; tests 33–39 added. 15-step e2e with planted `promote_head_only_cas` |
| BD-0074 | frr-neo.10 | CV-1/CV-9 (6 keys). Folded CX-x1-43: BDX-0007's KILL-SRC-2 record is context only. BD-0041 edge; tests 5–8 |
| BD-0269 | frr-neo.11 | Folded CA-011: M1 with a dated deadline and a missed-date event. CV-1/CV-9 (5 keys). Risk corrected: BD-0044 and BD-0046 are M0. Tests 6–8 |
| BDX-0007 | frr-neo.12 | CV-6 wording; failure meanings; tests 22–26 with mutant `mut-src1-late-undoes-miss`; the CV-9 key grammar with a same-day repeat rule (HYPOTHESIS); producer surfaces named; "split considered, not taken" note |

### WP-07 Waybill parsers
| Key | Tracker ID | What changed and why |
|---|---|---|
| WP-07 | frr-880 | Map of children and grandchildren, e2e list, CV-1/3/4/6/7/8/9, WP-02 and WP-08 dependencies, §44.4 rule 34, KILL-EPI-6 text |
| BD-0032 | frr-880.1 | Child and grandchild map; `e2e/ingest_parsers.sh` with 37 `src.interpret` steps and planted `drift_golden`; tests `no_parser_outside_coverage` and `golden_digest_drift_mutant`. **Lead:** the shared-types line now cites BD-0025.2's ownership and quotes §11.4's verbatim `Parser` signature |
| BD-0032.1 | frr-880.1.1 | Fork B: 11-test table (×1000 unit mutant, snapshot-only violation, uncovered source, verb exits), registry and `src.interpret` verb, exact short-ton conversion. **Lead:** this bead had redefined BD-0025.2's `Parser`, `CanonicalTable`, `TableDigest`, `ParseRefusal`, `BlobStore` and `Interpretation`, and gave the trait `const SOURCE`/`const SCHEMA`, which misquotes §11.4. It now consumes and re-exports BD-0025.2's types, and the trait is restored to the plan's `fn source(&self)`. The schema key moves to a `ParserRegistration` record (DESIGN). Tests 12 (`registration_source_mismatch`) and 13 (`contract_types_single_home`, with mutant) added; contract edge to BD-0025.2 |
| BD-0032.2 | frr-880.1.2 | 11 tests (referential integrity, head CAS); named e2e steps; HYPOTHESIS on node-ID columns |
| BD-0032.3 | frr-880.1.3 | Split into 3 grandchildren: legacy EP 724, the portal (OPEN-SRC-1) and AgTransport close at different times. `shared_cell_key` test. Scope fix: SRC-US-050/-051 are Calibrate series, and SRC-US-052 goes to BD-0032.7 |
| BD-0032.4 | frr-880.1.4 | 9 tests (rounding mutant, Form 55 golden); owns the shared R-1 workbook reader that BD-0290 reuses |
| BD-0032.5 | frr-880.1.5 | Split into 3 grandchildren (Form 71, NTAD points, state layers); `crs_pinned_everywhere` |
| BD-0032.6 | frr-880.1.6 | 9 tests (manual-drop parity, CC BY attribution) |
| BD-0032.7 | frr-880.1.7 | 10 tests (weight mutant, price basis, API that BD-0324 reuses); PUWS columns HYPOTHESIS |
| BD-0032.8 | frr-880.1.8 | OPEN-INF-10, RC-106 and RC-221 meanings copied in; tests 6–7 |
| BD-0033 | frr-880.2 | 21 tests; substitution query and `frr src xwalk`; CV-6 backfill and unfrozen-frame refusals; KILL-EPI-6 text; 15-step `e2e/ep724_crosswalk.sh` with planted `missing_yard`; precise BD-0032.3 edge |
| BD-0034 | frr-880.3 | Folded CA-007; BD-0036 listed; `--scope` extension for BD-0290.3; tests 5–6 and 10–12; 7-step e2e with planted `fetch_dep`; the `xtask` audit and DNS probe as artifact steps |
| BD-0035 | frr-880.4 | CV-1 path with the alias in the same record; missed-date NotRun event; KILL-EPI-6 text; tests 6–10; CV-9 key `xwalk`; BD-0011 contract edge |
| BD-0290 | frr-880.5 | Split into 3 children. Folded CA-006 (E-SRC offline leg). 16 tests with owners; CV-6 unregistered-operand refusal |
| BD-0361 | frr-880.6 | `no_global_current_vintage`; 6-step `e2e/faf_versions.sh` with planted `pre_admit_bridge`; PO-SRC-13 inlined; `src.compare` hand-off to BD-0290.3 |
| BD-0361.1 | frr-880.6.1 | 10 tests; Cab verbs; CV-6 append-only refusal; BD-0028 ADR contract |
| BD-0361.2 | frr-880.6.2 | 8 tests (import mode, no deflation, zone-count mutant); CV-6 refusal for a FAF5.7.1 schema mismatch |
| BD-0361.3 | frr-880.6.3 | 10 tests (registered-not-admitted, price-basis mutant); vintage mode of `src.compare` |
| BD-0362 | frr-880.7 | 9 tests with owners; mutant switch `FRR_MUTANT`; 10-step `e2e/publisher_versions.sh` with planted `mutant_noop`; RC-220 inlined |
| BD-0362.1 | frr-880.7.1 | 8 tests (generator determinism, split-and-unchanged partition) |
| BD-0362.2 | frr-880.7.2 | 6 tests (release-status evidence, stand-in NotRun) |

### WP-30 Fieldbook baseline
| Key | Tracker ID | What changed and why |
|---|---|---|
| WP-30 | frr-xgr | BD-0027, BD-0290 and BD-0320 dependencies; M1 input-availability HYPOTHESIS (the OSM-SA and Form 54 interpreters are M2); grandchild map; GATE-INF-RULES keys |
| BD-0161 | frr-xgr.1 | Child map, M1 input note, empty-learner HYPOTHESIS, six-row acceptance table, 5-step `e2e/fieldbook_baseline.sh` with planted `grade_from_terrain` |
| BD-0161.1 | frr-xgr.1.1 | 10 tests; ethics exclusion classes; canonical hash |
| BD-0161.2 | frr-xgr.1.2 | 12 tests; `compile_hc` Unsupported path; OPEN-SRC-6. **Factual fix:** 60 mph freight needs US Class 4, not Class 3. Class 3 caps freight at 40 mph; Class 4 caps it at 60. A passenger train at 60 mph needs Class 3. Plan erratum proposed |
| BD-0161.3 | frr-xgr.1.3 | Now the parent of .3.1–.3.3; RC-840 on sealed reads; integration tests |
| BD-0161.4 | frr-xgr.1.4 | Now the parent of .4.1–.4.3; GB-INF-4 card; integration tests |
| BD-0162 | frr-xgr.2 | Battery table per child; full PO statements; 14-step `e2e/fieldbook_rules.sh` with the T-YC-10 `cargo test` as an artifact step and planted `nondeterministic_crn` and `ethics_bypass` |
| BD-0162.1–.5 | frr-xgr.2.1–.5 | Tables of 10, 25, 18, 14 and 11 tests; GB-INF-4 inlined (.3); BD-0027/BD-0029.3 planted-batch citation (.4); DR case 7 NotRun event (.5) |
| BD-0163 | frr-xgr.3 | CV-1 path; 11 CV-9 keys; evidence map; OPEN-INF-2/-4/-5 and OPEN-KERN-3 inlined. The "Not applicable" e2e is replaced by a 22-step `e2e/gate_inf_rules_record.sh` with planted `joint_scope_receipt` and `undeclared_key` |
| BD-0310 | frr-xgr.4 | Exit 8 is the Cab verb's; potency control; planted `silent_keep`; 15 tests. Downstream corrected: BD-0176 records the rerun, and PO-PLAN-1 consumes BD-0041 |

### WP-44 Fieldbook joint model
| Key | Tracker ID | What changed and why |
|---|---|---|
| WP-44 | frr-l7h | BD-0220.3 and OPEN-INF-6; CV-9 keys; e2e list; WP-19 BD-0100 and the WP-36 feed |
| BD-0219 | frr-l7h.1 | No Val-H2H in CI (RC-840 exit 7 on a sealed read); closure note for BD-0065, BD-0066 and BD-0328; 5-step e2e with planted `sealed_read` |
| BD-0219.1–.4 | frr-l7h.1.1–.4 | Tables of 8, 12, 9 and 11 tests; normalizer arithmetic shown; .4 carries the full §14.4 five-variant table, the stale-batch control and the equivalence rule |
| BD-0220 | frr-l7h.2 | Third child BD-0220.3; GB-INF-3 inlined; full acceptance text (the seed field is truncated at "P(high"); 9-step e2e with planted `n_only_coupling` and `fold_leak` |
| BD-0220.1–.2 | frr-l7h.2.1–.2 | Tables of 20 and 17 tests; BD-0027/BD-0029.3 batch citation (.2) |
| BD-0221 | frr-l7h.3 | CV-1/CV-9 (7 keys); §14.4 variants inlined; downstream BD-0243; 12-step e2e with planted `stale_counted` and `lineage_overlap` |

### WP-56 Fieldbook head-to-head
| Key | Tracker ID | What changed and why |
|---|---|---|
| WP-56 | frr-ryt | Sealing rules; proposed codes; CV-9 keys; kill event paths; BD-0029.3 hand-off |
| BD-0245 | frr-ryt.1 | Mutant exit 8 is the Cab verb's. The e2e runs on a fixture scope only, in pre- and post-unseal phases. Codes 860, 869 and 871 (proposed). BD-0029.3's sealed-use accounting (RC-840/841, `max_uses`); α₂ for a re-attempt; planted `hurdle_promotes`. The BD-0238 reason stays an inferred HYPOTHESIS |
| BD-0245.1–.2 | frr-ryt.1.1–.2 | Tables of 18 and 10 tests; infeasible-design fixture (penalty 1.568 > U); prerequisite check (860); stale-batch producer citation |
| BD-0246 | frr-ryt.2 | Old `docs/delivery/GATE-INF-H2H.md` moved to CV-1; 7 keys; KILL-INF-1/3 as event files; KILL-INF-3 equal-weight test with a size-weighted mutant; 14-step e2e with planted `hurdle_only_admit` and `kill3_threshold_flip` |
| BD-0306 (+ .1, .2) | frr-ryt.3 (+ .3.1, .3.2) | Sealed reads are RC-840 exit 7, with RC-841 per BD-0029.3; code 263 (proposed) for an incomplete label; local ImageServer stand-in; planted `raster_export`; stop-on-403 and plain-UA tests |
| BD-0307 (+ .1, .2) | frr-ryt.4 (+ .4.1, .4.2) | Role refusal is RC-840 exit 7; code 256 (proposed) for a manifest overlap; fixture-RolePlan e2e with planted `held_out_leak`; tables of 4, 7 and 6 tests |

## Edges added (38; metadata `{"plan":"polish round 1","purpose":…,"why":…}`; `br dep cycles` clean after each batch)
| Dependent → dependency | Purpose | Why |
|---|---|---|
| frr-neo.1.2 (BD-0025.2) → frr-neo.1.1 (BD-0025.1) | build | Custody and admission types use the identity and licence types |
| frr-neo.1.3 (BD-0025.3) → frr-neo.1.1 | build | Taint and the LIC map read `SourceEntry` lanes |
| frr-neo.1.4 (BD-0025.4) → frr-neo.1.1 | build | RolePlan and HoldoutManifest name `SrcId`s |
| frr-neo.1.5 (BD-0025.5) → frr-neo.1.2 | build | `advance_head` writes admission records |
| frr-neo.3 (BD-0027) → frr-neo.2 (BD-0026) | contract | Manifests name registered SrcIds and Week-0 SnapshotIds |
| frr-neo.5.1 (BD-0029.1) → frr-neo.1.1 | build | Tests `registry::validate` and RC-210 |
| frr-neo.5.2 → frr-neo.1.3 | build | Tests `Taint`/`taint_of` |
| frr-neo.5.3 → frr-neo.1.4 | build | Tests RolePlan/HoldoutManifest identity |
| frr-neo.5.4 → frr-neo.1.2 | build | Tests `VisibilityRelation`/`AvailabilityWitness` |
| frr-neo.5.5 → frr-neo.1.5 | build | Tests `advance_head`/`enroll_reader` |
| frr-neo.8.3 (BD-0072.3) → frr-neo.8.2 | build | Review store reviews the Semantic alarms |
| frr-neo.9.1 (BD-0073.1) → frr-neo.1.3 | contract | LIC-11 dry run calls `taint_of` |
| frr-neo.9.2 → frr-neo.8.1 | build | Potency tests run the detectors |
| frr-neo.9.2 → frr-neo.8.2 | build | Calibration controls exercise the monitor |
| frr-neo.9.3 → frr-neo.5.5 | contract | Reuses `fixtures/admission_matrix.toml` |
| frr-neo.10 (BD-0074) → frr-ur0.6 (BD-0041, WP-08, M0) | qualification | GATE-SRC-LIC needs the PO-NET-1 deletion-test receipt |
| frr-35w.1.2 (BD-0007.2) → frr-35w.1.1 | contract | The tool captures exactly the frozen inventory |
| frr-35w.1.2 → frr-35w.1.3 | build | The tool's e2e runs on the Week-0 runner |
| frr-35w.1.4 → frr-35w.1.2 | build | Day-one adoption uses the tool's manifest |
| frr-35w.4 (BD-0010) → frr-35w.1.3 | build | Archive verification runs on the Week-0 runner (CA-012) |
| frr-880.2 (BD-0033) → frr-880.1.3 (BD-0032.3) | build | Shared EP 724 cell key |
| frr-880.4 (BD-0035) → frr-35w.5 (BD-0011) | contract | The XWALK record cites the ARCHIVE record |
| frr-880.5.1 (BD-0290.1) → frr-880.1.4 | build | Shared R-1 workbook reader |
| frr-880.5.2 → frr-880.1.4 | build | Shared R-1 workbook reader |
| frr-880.5.3 → frr-880.5.1 | build | `720AD` operand |
| frr-880.5.3 → frr-880.5.2 | build | `755L104` operand |
| frr-880.5.3 → frr-880.3 (BD-0034) | build | CA-006 offline leg on BD-0034's sandbox |
| frr-880.6.3 (BD-0361.3) → frr-880.5.3 | build | Vintage mode extends BD-0290.3's `src.compare` |
| frr-880.6.1 (BD-0361.1) → frr-neo.4 (BD-0028) | contract | The ADR's additive-field rule; it was not in the closure |
| frr-880.1.1 (BD-0032.1) → frr-neo.1.2 (BD-0025.2) | contract | **Lead.** frr-ingest consumes the parser contract types instead of redefining them |
| frr-xgr.1.3.2 → frr-xgr.1.3.1 | build | Response and block-copy models fit on Gather bundles |
| frr-xgr.1.3.3 → frr-xgr.1.3.1 | build | OSM and Form 54 models read Gather bundles |
| frr-xgr.1.3.1 → frr-880.5 (BD-0290) | build | R-1 Schedule 720 totals; not in the closure before |
| frr-xgr.1.3 (BD-0161.3) → frr-neo.3 (BD-0027) | contract | Calibrate-only fits on RolePlan v1 |
| frr-xgr.1.4.2 → frr-xgr.1.4.1 | build | Identification runs over the sampler's ensembles |
| frr-xgr.1.4.2 → frr-uv3.1 (BD-0153) | build | `frr-recon::ident` certificates |
| frr-xgr.3 (BD-0163) → frr-rlt.7 (BD-0320, WP-10, M0) | contract | Gate receipt eligibility; the evaluator runs in the e2e |
| frr-xgr.2.4 (BD-0162.4) → frr-neo.3 (BD-0027) | contract | The M1 PO-INF-8 fixture reuses BD-0027's planted stale batch. The metadata `why` contains a garbled word; a comment gives the corrected text |

No edge to BD-0048 or BD-0049 was added: CV-5 leaves them to the operator, and BD-0049 already blocks on BD-0048.

## Children created (39)
Labels are `kind:<type>,seed:polish,childof:<parent key>,wp:<WP>,ms:<parent ms>`, set with `--parent`, and each child has external ref `frr:<key>`. br rejects `.` in labels, so grandchildren use `childof:BD-nnnn_k`.

| Key | Tracker ID | Deliverable |
|---|---|---|
| BD-0007.1 | frr-35w.1.1 | Week-0 target inventory, frozen by digest |
| BD-0007.2 | frr-35w.1.2 | `frr-archive` capture tool, hash-chained manifest, `e2e/week0_snapshot_tool.sh` |
| BD-0007.3 | frr-35w.1.3 | Week-0 minimal runner `e2e/lib/week0_runner.sh`, validator, self-test |
| BD-0007.4 | frr-35w.1.4 | Day-one capture adoption |
| BD-0009.1 | frr-35w.3.1 | OPEN-SRC-1 portal probe and capture |
| BD-0009.2 | frr-35w.3.2 | AgTransport mirrors SRC-US-043…052 |
| BD-0009.3 | frr-35w.3.3 | Form 55 six-year view, NARN lines and nodes, Form 71 current and history |
| BD-0025.1 | frr-neo.1.1 | Registry layout, identity, licence and refusal-basis types; `SourceEntry` v1; `registry::validate` |
| BD-0025.2 | frr-neo.1.2 | Custody, interpretation and admission types; evidence cuts; `Fetcher`/`Parser` traits |
| BD-0025.3 | frr-neo.1.3 | Taint lattice, `taint_of`, LIC-1…LIC-11 enforcement map |
| BD-0025.4 | frr-neo.1.4 | RolePlan and HoldoutManifest validation |
| BD-0025.5 | frr-neo.1.5 | `release::advance_head` compare-and-set |
| BD-0029.1 | frr-neo.5.1 | test: PO-SRC-1, -3, -4 (registry part), -6, -12 |
| BD-0029.2 | frr-neo.5.2 | test: PO-SRC-2 taint and PO-EPI-10 |
| BD-0029.3 | frr-neo.5.3 | test: PO-SRC-7 sealed use and PO-EPI-7 |
| BD-0029.4 | frr-neo.5.4 | test: PO-SRC-10 evidence cut (M0 part) |
| BD-0029.5 | frr-neo.5.5 | test: PO-SRC-11 commit-outcome matrix (M0 part) |
| BD-0072.1 | frr-neo.8.1 | Seven deterministic drift detectors |
| BD-0072.2 | frr-neo.8.2 | Semantic e-process monitor and δ_max bound |
| BD-0072.3 | frr-neo.8.3 | SemanticReview store and the KILL-SRC-2 query surface |
| BD-0073.1 | frr-neo.9.1 | test: PO-SRC-8 and the LIC-11 dry run |
| BD-0073.2 | frr-neo.9.2 | test: PO-SRC-9 drift potency and calibration controls |
| BD-0073.3 | frr-neo.9.3 | test: PO-SRC-11 shipped-path matrix and frozen-reader check |
| BD-0032.3.1 | frr-880.1.3.1 | Legacy EP 724 parser (SRC-US-041) |
| BD-0032.3.2 | frr-880.1.3.2 | Portal successor-series parser (SRC-US-042) |
| BD-0032.3.3 | frr-880.1.3.3 | AgTransport parsers (SRC-US-043…051) |
| BD-0032.5.1 | frr-880.1.5.1 | Form 71 parsers (SRC-US-021…024) |
| BD-0032.5.2 | frr-880.1.5.2 | NTAD point parsers (SRC-US-001…003) |
| BD-0032.5.3 | frr-880.1.5.3 | T-NET-2 state-layer parsers |
| BD-0290.1 | frr-880.5.1 | R-1 Schedule 720 interpreter |
| BD-0290.2 | frr-880.5.2 | R-1 Schedule 755 interpreter |
| BD-0290.3 | frr-880.5.3 | Operand registry, witness, `frr src compare`, known answers, CA-006 leg, `e2e/r1_720_755.sh` |
| BD-0161.3.1 | frr-xgr.1.3.1 | Gather per meso span |
| BD-0161.3.2 | frr-xgr.1.3.2 | Form 71 response model and vintage block-copy likelihood |
| BD-0161.3.3 | frr-xgr.1.3.3 | OSM p_det and Form 54 preferential-sampling models (Unfitted until the M2 interpreters exist) |
| BD-0161.4.1 | frr-xgr.1.4.1 | Posteriors, joint feasibility sampler, resampling to K members |
| BD-0161.4.2 | frr-xgr.1.4.2 | Identification hand-off to `frr-recon::ident`; class III as `ScenarioAxis` |
| BD-0161.4.3 | frr-xgr.1.4.3 | US Grade family from BD-0305's RailProfile |
| BD-0220.3 | frr-l7h.2.3 | test: OPEN-INF-6 seeded yard-capacity recovery and its GATE-YARD-2 decision record (M2) |

## Comments added (5)
- frr-xgr.1.3: the split and its edges.
- frr-xgr.1.4: the split and the BD-0153 edge.
- frr-xgr.3: the CV-1/CV-9 receipts, the BD-0320 edge and the new e2e.
- frr-l7h.2: BD-0220.3 and the proposed BD-0189.7 edge.
- frr-xgr.2.4 (lead): the corrected rationale for the edge whose metadata is garbled.

## Proposals for the operator (not applied)
1. **Edge removals.**
   - BD-0033 → BD-0032 (frr-880.2 → frr-880.1): it makes the 2027-01-31 crosswalk wait on unrelated parsers (3DEP, FAF5, ATTRAPI, Form 71). The precise edge BD-0033 → BD-0032.3 now exists.
   - Consider BD-0290 → BD-0032 (frr-880.5 → frr-880.1) likewise, now that BD-0290.1/.2 → BD-0032.4 exist.
   - Optionally rewrite the garbled `why` on frr-xgr.2.4 → frr-neo.3.
2. **New edge, out of scope:** BD-0189.7 → BD-0220.3 [qualification]. GATE-YARD-2 cites the OPEN-INF-6 decision record.
3. **BDX-0010 refusal registry (WP-03).**
   - Emitters for the proposed codes:
     - 250 and 251: BD-0025.2, BD-0029.4;
     - 254: BD-0025, BD-0025.2;
     - 330: BD-0025.3;
     - 630: BD-0025.4, BD-0027;
     - 263: BD-0306.1, BD-0306.2.
   - RC-840/841 reuse for sealed Waybill reads (BD-0029.3).
   - Rows for refusals that have no code:
     - lost compare-and-set, exit 6 (BD-0025.5, BD-0029.5, BD-0073.3);
     - drift quarantine, exit 3 (BD-0072, BD-0073.2);
     - unregistered endpoint, exit 3 (BD-0030);
     - parse refusal (BD-0032.1, BD-0361.2);
     - non-substitutable EP 724 backfill and an unfrozen overlap frame (BD-0033);
     - unregistered cross-schedule operand (BD-0290.3);
     - live fetch in the offline rebuild, exit 4, and a second registry, exit 8 (BD-0034);
     - candidate-history conflict, exit 6 (BD-0361.1).
4. **BD-0005, the CV-9 ledger check (WP-01).** It needs three things:
   - accept a declared key list held in a registry file (`registries/gate_keys/KILL-SRC-2.toml`) for per-source standing kills;
   - a rule for repeats with the same gate, key and date (BDX-0007 proposes: the first evaluation files the record, repeats go to an append-only log);
   - resolve an alias gate row (GATE-YC-EP724-XWALK) through its target's record.
5. **BD-0320, the exit evaluator (WP-10).** It should:
   - keep the `Verdict::KillFired`/`NotApplicable` verdicts;
   - apply an all-of rule over each gate's declared CV-9 keys;
   - read the KILL-SRC-2 key list and the KILL-INF-1/3 event files;
   - evaluate GATE-INF-H2H uses per scope (estimand × regime × lane × use);
   - accept the citation-only keys `open-item-dispositions` and `joint-known-answer`.
6. **BDX-0002, the M0 rerun (WP-10).** It should:
   - cite BD-0007.3 as the runner being ported;
   - carry `CapturedUnpinned`;
   - add the `week0_snapshot_tool.sh` dry-run step;
   - map the `child_exit` and `predicate` fields;
   - keep the `receipts/BDX-0002/<date>-week0_archive_verify.json` path stable, because BD-0031 cites it.
7. **BD-0048 and BD-0049 (WP-10):** name the CV-8 `predicate` field explicitly.
8. **CV-5 batch.** Add BD-0048/BD-0049 edges for every M0-or-later bead in scope whose E2E section ships a script. These include:
   - BD-0026, BD-0027, BD-0029, BD-0030, BD-0072, BD-0073;
   - BD-0032, BD-0033, BD-0034, BD-0290.3, BD-0361, BD-0362;
   - BD-0161, BD-0162, BD-0163, BD-0310;
   - BD-0219, BD-0220, BD-0221;
   - BD-0245, BD-0246, BD-0306, BD-0307;
   - BDX-0007.

   The W0 scripts (BD-0007.2, BD-0007.3, BD-0010) must not get them.
9. **Plan errata.**
   - The §11.3 `Licence` enum lacks `Cc0`, but SRC-US-016's current service is CC0 1.0. HYPOTHESIS resolution: add `Licence::Cc0` (Open lane) before the freeze, with BD-0028's ADR recording the decision.
   - The §13.5/BD-0161 fixture text "60 mph freight requires US Class 3" should read Class 4.
   - Plan row 22360 has raw `|` characters inside `P(high | long)`, which truncates BD-0220's seed acceptance. The description carries the full text.
   - The slice note on BD-0269 was wrong: BD-0044 and BD-0046 are M0, not M1.
10. **Rulings needed.**
    - The GATE-INF-RULES owner row omits PO-INF-3, -8 and -12, which BD-0162 proves. Confirm, or amend the row.
    - The KILL-INF-3 "by ≥ 2%" denominator: the beads read it as relative to B-RULES's loss (HYPOTHESIS).
    - The OPEN-INF-6 thresholds in BD-0220.3 (coverage band [0.72, 0.88], width ratio ≤ 0.5) are HYPOTHESIS.
    - Register the HYPOTHESIS verb names through BD-0014: `frr src register/adopt-week0/interpret/xwalk/compare/holdout commit`, `frr infer query/fit`, `frr study run`, `frr gate eval`, `frr eval h2h`, `frr label naip/read`, `frr regime resolve`.
    - Adopt `childof:BD-nnnn_k` as the label convention for grandchildren.
11. **Gaps with no owning bead.**
    - Fitting OSM p_det and Form 54 on real data at M2, after BD-0325.1 and BD-0324.2. Until BD-0307 at M4 these stay `Unfitted`.
    - Enforcing the GATE-INF-RULES fail consequence ("no Fieldbook input to Train Sheet record runs").
    - Enforcing the GATE-INF-SYN fail consequence ("baseline restricted to class I").

    Each needs a consumer use record in its owning WP.
12. **Merges:** none proposed.
13. **`_bv_hints.md`:** every hint concerns BD-0233, BD-0284 or BD-0371 and their neighbours. None is in C-waybill's scope, so none was acted on.

## Self-assessed size
**Large.**
- All 75 original issues were revised. About 177k characters of WP-06 alone grew to about 254k, and other WPs grew 40–190%.
- 39 children were created:
  - 26 from splitting seven beads (BD-0007, BD-0009, BD-0025, BD-0029, BD-0072, BD-0073, BD-0290);
  - 12 grandchildren from splitting four children (BD-0032.3, BD-0032.5, BD-0161.3, BD-0161.4);
  - BD-0220.3.
- 38 edges and 5 comments were added.
- About 30 e2e scripts are now specified, each with a planted negative run.
- The cross-fork parser-contract duplication between BD-0032.1 and BD-0025.2 is resolved.
