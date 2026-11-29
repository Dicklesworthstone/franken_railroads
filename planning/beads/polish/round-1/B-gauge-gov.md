# Polish round 1: B-gauge-gov

**Scope.** Every issue labelled `wp:WP-04`, `-14`, `-32`, `-33`, `-34`, `-46`, `-48`, `-54`, `-58`, `-62`, `-64` or `-65`: 88 issues at the start, 101 now.

**How the work was done.**
- Actor `polish-r1-B-gauge-gov`. Every mutation went through `br … --lock-timeout 30000 --no-auto-flush`.
- The coordinator did WP-64 itself. Six helper agents each took one sub-slice:
  - F1: WP-04 part A
  - F2: WP-04 part B
  - F3: WP-32 part A
  - F4: WP-32 part B
  - F5: WP-14, WP-33, WP-34 and WP-46
  - F6: WP-48, WP-54, WP-58, WP-62 and WP-65
- Every helper received the binding rules verbatim.
- Before each description update, the writer checked `updated_at` and diffed the text against its own last read. Where another actor had bumped an issue (BD-0348, BD-0274 and BD-0275 at 07:36–07:41, from edge adds in other slices), the text was unchanged, so nothing was overwritten.
- No title, seed `acceptance_criteria` or status was changed. No `br delete`, `close`, `dep remove` or `sync` was run, and nothing was deleted.

## Totals

| Measure | Count |
|---|---|
| Existing descriptions revised | 88 of 88 (several twice, for cross-fork items and the mid-round conventions) |
| Children created | 13, each with a full 13-heading description |
| Edges added | 36 (all `plan: polish round 1`; none to BD-0048 or BD-0049, per CV-5) |
| Comments added | 10 |
| Dependency cycles | 0 |
| Milestone-order violations across all in-scope blocking edges | 0 |

## Mid-round operator conventions (applied across the whole slice)
- **CV-8.** Only `frr <verb>` commands are `e2e_cab_step`s. `cargo`, `xtask`, `tools/plan-check`, `frr-release` startup and harness programs run as plain children; each is logged with `e2e_artifact_step`, its report digest and a declared predicate, and never judged by its exit code against CV-3. Steps rewritten:
  - BD-0260.1/.4: the `frr-release` startup step;
  - BD-0331 and BD-0169.5: the rerun is split into `frr world new` and `frr run until`, giving 12 and 15 steps;
  - BD-0332 and BD-0331.1: steps restated;
  - BD-0170.5: lab programs run as plain children;
  - BD-0173 step 12 and BD-0175 step 11: Cab steps with no verb became artifact steps;
  - BD-0271 step 5: now logs the report digest;
  - BD-0064 steps 4–5: read the `registry-check` reports;
  - BD-0261, BD-0261.1 and BD-0261.3: only `frr` verbs are Cab steps.
- **CV-9.** Every gate bead (20 in all, including the gate-kind epics) now has a "Check keys (CV-9)" list under "## Proof obligations, gates and kills", in lowercase kebab-case. Each gate child gained an undeclared-key fixture and a checklist item. Renames: `release_lane`→`release-lane`, the six `dr3_isolation`-style GATE-SEC-2 keys, `month12`→`month-12`, `loop-x86_64`→`loop-x86-64`, `m1-exit-SRC-MX-003`→`m1-exit-src-mx-003`, and the BD-0175 renames listed below.
  - **Collision fix.** BD-0262.1 now files one record per key and date, with one row per cell. Before, it filed one record per key per cell, which collided under `<date>-<key>.md`.
  - **Shared-folder rule.** The exit reviews register `uses/M<n>-exit/<GATE-ID>.md` and never write into another filer's key space. GATE-EPI-7 uses cite BDX-0019's own `m0-exit-ledger` … `m6-exit-ledger`.
- **CV-1 upper case.** Gate folders and `uses/` file names now use the ID exactly as written:
  - BDX-0019: `GATE-EPI-7`;
  - BDX-0018: `GATE-FA-1/2`;
  - BD-0175 and BD-0262: `<gate-id>`→`<GATE-ID>`;
  - BD-0242, BD-0249, BD-0256 and BD-0263: `kill-<slug>`→`<KILL-ID>`.

  A final scan finds no lower-case folder in any description. Two seed acceptance fields still have one (see proposals).

## Changes

### WP-04 Gauge: epistemic core (F1 and F2)
- **WP-04 (frr-lye), epic.**
  - Build order now includes BDX-0019 (M0) and BDX-0020 (M1).
  - GATE-EPI-7 is listed as standing, filed by BDX-0019. The BD-0013 direct edge (ER-021) is stated. BDX-0010's Gauge refusal rows are listed, along with BD-0025, BD-0319 and BDX-0012.
  - Adds a WP-level test and evidence convention. The slice-notes pointer is replaced by the actual allocation list.
- **BD-0019 (frr-lye.1).**
  - BD-0013 is now a direct parent edge (ER-021), and the consumers are listed.
  - A self-contained refusal table: 150, 151, RC-201, RC-202, 250, 251, RC-525, RC-608/616, 845 and 862.
  - Three parent-level checks: closure only `frr-core`, a purity lint, and single type definitions.
  - Adds KILL-EPI-4 and CV-7 close evidence.
- **BD-0019.1 (frr-lye.1.1). Crate-home fix.** `CheckKind` lives above the pure crates, so the mapping is published as data in `fixtures/permanent/gauge/claim_type_mapping.toml` for BD-0005 and BD-0319. 12 named tests, including compile-fail tests, an ISA golden file and two mutants.
- **BD-0019.2 (frr-lye.1.2).**
  - Folds in CX-x3-01 (150, 151, RC-525, RC-608/616).
  - Adds the §7.3 colour cap and the §9.3 exactly-one-UU-term rule.
  - 19 named tests.
- **BD-0019.3 (frr-lye.1.3).**
  - Folds in CX-x3-02.
  - The six query meanings are spelled out. `SourceRelease` gets a testable function (name HYPOTHESIS).
  - 15 named tests and 5 mutants.
- **BD-0019.4 (frr-lye.1.4). Missing deliverable.** Adds `frr_claim::reduce`, the §8.3 extensive and ratio reducers, and Gauge's `RecipeBody` (§10.2 "Gauge owns the recipe body"; no bead built it).
  - Known answers: 200/7 mph (rejecting 35 and 700/29), and 25,000 t-km.
  - A `FixtureGateUse` mirror replaces `GateUseDecision`, which lives above the pure crates.
  - Second revision, for F2's item: event sets (`start_events`/`end_events`) and declared containments, so that UP EP 724's 3 start events and 4 end events fit.
  - Overlap codes now follow BDX-0010/BDX-0020: 151 unproved, 152 declared or proven double count, 153 unlike populations.
  - 21 named tests.
- **BD-0019.5 (frr-lye.1.5).**
  - Each worked fixture records a narrower eligible request and a refused stronger one, which GATE-EPI-3 needs.
  - Adds a fixture `MANIFEST.toml` and §39.10 capture records.
  - 12 tests and 4 mutants.
- **BD-0020 (frr-lye.2).**
  - CX-x3-04 (code 250) folded in, plus the unwitnessed-cursor case.
  - All `actor_*` tests named; the `mut-mf2-*` mutants named.
  - The `check_elab.py` note is removed.
- **BD-0069 (frr-lye.6).**
  - CX-x3-09 (862) and CX-x2-28 (matching on `ExposureClaimKind`, with no derived `Ord`) folded in.
  - Adds `guarantee_of_exposure` (HYPOTHESIS name).
  - 16 named tests and 3 mutants.
- **BD-0070 (frr-lye.7).**
  - Adds refusal rows 250, 251, 862 and 845, and 6 mutants (13 in all).
  - Mutation-lane registration and CV-7 receipts.
  - KILL-EPI-1 is now recorded by BD-0071.
- **BD-0334 (frr-lye.9).**
  - Adds the registered-summary, `Category`/`Projected`, ordinal-golden and exposure-kind cases, and 3 mutants (9 in all).
  - Expected vectors are hand-written.
  - Downstream is corrected to BD-0214.6.
- **BD-0021 (frr-lye.3).**
  - Rule→outcome summary with the BDX-0010 codes (CX-x3-05; NL-14→RC-210 is HYPOTHESIS).
  - The stale "no filer" text is replaced by BDX-0019 (CX-x3-96).
  - Full §45.2 e2e for `e2e/m0_claim_lint.sh`. CV-8 wording.
- **BD-0021.1 (frr-lye.3.1).** Codified rule→outcome table. 21 named tests, including `nl_codes_registered`.
- **BD-0021.2 (frr-lye.3.2).**
  - GATE-EPI-7 hand-off to BDX-0019.
  - Exact allowlist selector.
  - Cites `permitted_wording` (BD-0069, M1) as the source of truth, with no edge, because M0 cannot wait on M1.
  - 19 tests. CV-8 wording.
- **BD-0022 (frr-lye.4).**
  - Split into three children.
  - CX-x3-06 codes; the slot conflict now uses 630, replacing the old 5xx suggestion.
  - A pre-enrolled-fallback test.
- **BD-0023 (frr-lye.5).**
  - Split into one child per PO suite.
  - New case 24: duplicate resolution, for GATE-EPI-5.
  - One mutant per NL rule.
  - The misfiled train-speed mutant moves under PO-EPI-10 as BD-0019.4's `mut-reduce-*`.
- **BD-0071 (frr-lye.8).**
  - KILL-EPI-1 check path and fired-event path. Filing-time checks go from 3 to 7. All 13 BD-0070 mutants are cited through the registry.
  - CV-9 keys: `temporal`, `wall`, `identity`, `envelope`, `nl`, `provenance-use`, `forecast-ledger`, `mutants` and `m1-check`.
- **BDX-0019 (frr-lye.11).**
  - Upper-case `GATE-EPI-7` paths. Allow-failure is forbidden.
  - 11 tests.
  - CV-9 keys `ci-standing` and `m0-exit-ledger` … `m6-exit-ledger`. The later exit reviews are the extract appenders.
- **BDX-0020 (frr-lye.10).**
  - The schema is now BD-0019.4's `RecipeBody`, which resolves the "unowned" risk.
  - CX-x3-87 codes 150 and 152–155, and the 151-vs-152 rule (HYPOTHESIS).
  - Tests 13–14 and a gateway mutant.

### WP-32 Shortline-1 gym, arena and harness (F3 and F4)
- **WP-32 (frr-49y), epic.**
  - BDX-0021 is named as the mini-oracle producer.
  - Lab-crate home for the oracle code.
  - BD-0164 is in WP-31's supply.
  - Adds BD-0331.1 and the BD-0172 hand-off. The stale producer risk is replaced.
- **BD-0169 (frr-49y.1).**
  - GB-ARENA-3 metering made concrete.
  - Adds RC-850/851 admission and the full A-GEN-5 text.
  - Child test list. The e2e now has 15 steps.
- **BD-0169.1–.5 (frr-49y.1.1–.5).**
  - Both family variants come from one source, and the mini variant must equal BD-0273's freeze.
  - Every test states what a failure means.
  - New tests: `no_zero_pricing`, `one_active_itinerary_per_car`, `truth_codes_private` and `terminal_obligations_and_desk_budget` (A-GEN-5).
  - BD-0169.5: the OPEN-GEN-4 reopen disposition is recorded before the verdict, which resolves a conflict with the acceptance. Its e2e has 15 steps under CV-8.
- **BD-0170 (frr-49y.2) and .1–.5.**
  - Aligned with CX-x1-33/34: the enumerator is consumed from BDX-0021, not built.
  - BD-0170.1: the comparator is a parameter, with a `BranchLedger` and the 40% known answer.
  - BD-0170.2: rewritten to the rescope, with an F-02 cross-runner leaf check and `single_reference_provenance`.
  - BD-0170.3: promotion rule for `Optimized` addresses (HYPOTHESIS).
  - BD-0170.4: scope labels and the sign-convention mutant.
  - BD-0170.5: arm-parametric battery whose e2e reads BDX-0021 receipts.
- **BD-0331 (frr-49y.10).**
  - Uses BDX-0021's `MiniOracleReceipt`, with the address precommitted, a `leaf_of` check and pricing through BD-0277.
  - Rule-34 recheck over the tracker.
  - Split out BD-0331.1.
  - E2E has 12 steps, with the closure check first so the planted `ingest_edge` is caught by the rule itself.
- **BD-0332 (frr-49y.11).**
  - CV-1 records and an explicit verdict rule (a)–(e).
  - New `e2e/m1_gate_harn6.sh`.
  - CV-9 keys `loop-x86-64`, `loop-aarch64` and `closure-parser-free`. Report predicates under CV-8.
- **BD-0171 (frr-49y.3).**
  - Registry owner is BD-0052/BD-0053.
  - New validator `frr-arena::verdict::check`.
  - `BaselineRule` corrected to the plan's enum. RC-850 composite refusal and PO-ARENA-10.
  - 20 tests. The mini row cites BDX-0021 through BD-0170.2.
- **BD-0172 (frr-49y.4).**
  - Arms run on BD-0170.1's runner. It also runs BD-0170.5's battery with `SL1-M1-CAND@1` on the committed mini roster; no other bead does this.
  - GATE-GYM-3 residual over 2×10³ episodes.
  - Sentinel lineage includes a scripted disruption. Branch metering.
  - Unexecuted steps exit 2.
  - E2E has 18 steps.
- **BD-0173 (frr-49y.5).**
  - A third scripted delivery.
  - Exact-retry-before-preconditions step (§31.9).
  - E2E has 18 steps, with step 12 now an artifact step under CV-8.
- **BD-0174 (frr-49y.6).**
  - KPI-pair table and held-short companion.
  - Seed-roster rule (§40.1 rule 3).
  - Reusable PO-CREW-9 reconciler.
- **BD-0175 (frr-49y.7).**
  - Split into five test children.
  - BD-0330 is the generated-family seal; a BD-0084 receipt is refused for that family.
  - A-GEN-5 audit and the BD-0320 admission check.
  - Forged-run receipt refusal.
  - 37 CV-9 keys. Renames: `trajectory`→`eight-stage-trajectory`, `crew6-differential`→`po-crew-6-differential`, `m1-cli-daemon`→`cli-daemon-admission`/`cli-daemon-egress`, and others.
- **BD-0268 (frr-49y.8).**
  - TASK-SHORTLINE-E2E route.
  - Value-creating control (T-ECON-7, HYPOTHESIS at M1): if it fails, the foils are `NotRun{blind-suite}`.
  - CV-6 wording.
- **BD-0271 (frr-49y.9).**
  - Producer edges to BD-0097 and BD-0303.
  - E2E restructured to artifact steps with no `frrd`, which keeps BD-0331 free of WP-31.
  - 16 tests and a freeze-order risk.

### WP-14, WP-33, WP-34 and WP-46: governance and exits M0–M2 (F5)
- **WP-14 (frr-kao), epic.** OD filer column, the BD-0049 runner, and BDX-0005 as a reader.
- **BD-0063 (frr-kao.1).**
  - "Filed by" is now filled for all 11 ODs; 6 had none.
  - Adds the external-dependency table with filers.
  - Calendar tests; the check runs in BD-0064's e2e.
- **BD-0064 (frr-kao.2).**
  - Registry rules for `envelope_real` and OD-03.
  - Published fixture digest and planted matrix defects.
  - E2E has 7 steps under CV-8.
- **WP-33 (frr-gie), epic, and BD-0068 (frr-gie.1).**
  - Exit set marked Mandatory, Disposition-only or Tracked.
  - Adds GATE-EPI-7 (CX-x3-97) and GATE-HARN-4 (CX-x1-07).
  - Edges to BD-0344 and BD-0345.
  - M0 deadline sweep with 11 rows.
  - 16 fixtures and a 9-step e2e.
  - CV-9 keys `m0-exit-commit-mutation`, `m0-exit-commit-e2e` and `m0-exit-kill-judgment`.
- **WP-34 (frr-28l), epic, and BD-0176 (frr-28l.1).**
  - Kill table with owner-row triggers and consequences, including KILL-SRC-1/2 through BDX-0007 (CX-x1-45).
  - M1 sweep: OD-01, §43.14 and about 39 OPEN items.
  - Separate GATE-GEN-SEAL families. Mandatory GATE-EPI-7 use.
  - 18 fixtures and an 11-step e2e. Eight CV-9 keys.
- **BD-0348 (frr-28l.2).**
  - DR cases registered as permanent fixtures.
  - Receipt-eligibility rule.
  - Denominator 38.
  - CV-9 keys `dr-case-01` … `dr-case-18` and `dr-suite-closure`.
- **WP-46 (frr-ds0), epic, and BD-0224 (frr-ds0.1).**
  - DR P-13 kill table covering 21 kills, including KILL-YC-5 (CX-x2-61: NotRun when underpowered) and KILL-SRC (CX-x1-47).
  - M2 sweep. Explicit exit predicate. GATE-EPI-7 use.
  - 20 fixtures and a 12-step e2e.
- **BD-0274 and BD-0275 (frr-ds0.2, .3).**
  - BD-0049 named in Dependencies (CV-5, rule 23).
  - Eligibility rule and missed-date event paths.
  - New tests: `rule23_closure`, `lift_carry_forward` and `amended_after_cutoff`.
  - CV-9 keys `public-m9` and `month-12`.

### WP-48, WP-54, WP-58, WP-62 and WP-65: interline, exits M3–M6 and month-18 (F6)
- **WP-48 (frr-1c6), BD-0228 and BD-0228.1–.4 (frr-1c6.1.x).**
  - CX-x3-45 (codes 261 and 860) and CX-x3-93 (the hand-off bundle to BDX-0018) folded in.
  - Named tests and mutants.
  - BD-0228.4 gets a 7-step e2e with 4 negative runs.
- **BD-0229 (frr-1c6.2).** Kept atomic (one PO, one script). Named tests. CV-8 mutant runs are artifacts with `outcome == Killed`.
- **BDX-0018 (frr-1c6.3).** `GATE-FA-1/2` paths, an upper-case path test, and CV-9 key `m3-usd-cad`.
- **WP-54 (frr-s6k) and BD-0242 (frr-s6k.1).** Seven rulings folded in:
  - CX-x1-12: OD-09 is copied from BDX-0005.
  - CX-x3-98: USD–CAD records.
  - CX-x3-100…104: five kill rules, verbatim.

  It also:
  - adds the missing M3 kill KILL-NET-4 (HYPOTHESIS filer);
  - adds GATE-HARN-2/4 and KILL-HARN-1 at the exit, as the register requires at every exit;
  - turns OD-04, OD-07, OD-09 and OD-11 into exit-set rows;
  - has 17 tests.
- **BD-0292 (frr-s6k.2).** The stale "BD-0005 is the only blocking edge" text is fixed (BD-0320 is also an edge). CV-9 key `month18`.
- **WP-58 (frr-3h2) and BD-0249 (frr-3h2.1).**
  - Documents the undocumented BDX-0026 edge.
  - CX-x3-105/106 folded in.
  - OD-02 becomes an exit-set row. Cumulative ARENA kills.
  - 19 tests.
- **WP-62 (frr-5p9) and BD-0256 (frr-5p9.1).**
  - OD-03 row (CX-x3-107).
  - Closure check confirms that BD-0254, BD-0255 and BD-0311 are not upstream (ID-54).
  - 16 tests.
- **BD-0315, BD-0315.1 and BD-0315.2 (frr-5p9.2.x). Sense fix.** The GATE-FA-3 exclusion probe now runs BD-0320's evaluator over the registry row instead of BD-0255's check. The old wording would have put GATE-FA-3 on the M5 exit path.
- **WP-65 (frr-t65) and BD-0263 (frr-t65.1).**
  - GATE-HARN-2 potency and the KILL-HARN-1 trigger are judged from BD-0260.5's release-commit receipts.
  - BD-0261.3's battery run is the release isolation rehearsal; its digest must equal BD-0262.2's.
  - CX-x3-99 folded in.
  - 14 tests.
- **All five exit reviews (BD-0242, BD-0249, BD-0256, BD-0263, BD-0292).** GATE-EPI-7 `m<n>-exit-ledger` uses, the OD filer rows that match BD-0063, CV-8 and CV-9.

### WP-64 Production hardening (coordinator)
- **WP-64 (frr-fwg), epic.**
  - Adds BD-0260.5, BDX-0017 and an E2E-scripts section.
  - Corrects the closure WP attributions: WP-09 bench, WP-10 Geometry Car, WP-24 walls.
  - 15-step build order.
- **BD-0260 (frr-fwg.1).** Gains the fifth child. The milestone-and-release lane now has an owner (§35.4). Per-child test inventory.
- **BD-0260.1 (frr-fwg.1.1).**
  - `BuildClosure` copied in.
  - 12 tests.
  - Startup refusal is read as RC-525 (HYPOTHESIS). Under CV-8 it is an artifact step.
- **BD-0260.2 (frr-fwg.1.2).** 9 tests, including completeness against the closure.
- **BD-0260.3 (frr-fwg.1.3).** A cell is Supported only with a green `ReleaseLaneReceipt`. New reason `LaneFailed { lane }` with a precedence order. 12 tests.
- **BD-0260.4 (frr-fwg.1.4).** Full e2e plan with 3 negative runs, and a CV-8 note.
- **BD-0261 (frr-fwg.2), BD-0261.1–.3 (frr-fwg.2.1–.3).**
  - 3xx refusal rows from §31.7.
  - §29.7 admission order with a fixture-to-RC map (HYPOTHESIS where not stated).
  - §39.6 discriminating-failure rule.
  - Rehearsal hand-off to BD-0263.
  - CV-8 Cab-step scoping.
- **BD-0262 (frr-fwg.3), BD-0262.1–.3 (frr-fwg.3.1–.3).**
  - BDX-0017 is the GATE-SUITE-6 producer, replacing the stale "no producer" risk. CX-x3-92 folded in.
  - New `release-lane` check.
  - CV-9 keys:
    - GATE-SUITE-9: six keys.
    - GATE-SEC-2: six keys.
    - Release-profile GATE-AUTH-6: `release-profile-isolation`.
    - GATE-SUITE-ONEASUP: 4 keys.
    - GATE-SUITE-6: 6 keys.
  - Undeclared-key tests.
- **BDX-0017 (frr-fwg.4).**
  - `GATE-SUITE-6` path.
  - A test per `ResourceLimits` field.
  - Code 274 from BDX-0010, as a contract.
  - Negative runs.

## Children created (13)

| Key | Tracker | Type | Content |
|---|---|---|---|
| BD-0022.1 | frr-lye.4.1 | task | Forecast admission, `SlotAppend` port, `ClockWitnessPort`; 15 tests |
| BD-0022.3 | frr-lye.4.2 | task | `frr-claim::score`, the §10.3 scores. Known answers: IS 26, WIS 3.4, CRPS 0.5 and 0.233695, Brier 0.09, RPS 0.13 |
| BD-0022.2 | frr-lye.4.3 | task | Forecast close, resolution, pairing, once-only persistence; 16 tests |
| BD-0023.1 | frr-lye.5.1 | test | PO-EPI-5 suite, cases 1–4, 16 mutants |
| BD-0023.2 | frr-lye.5.2 | test | PO-EPI-10 suite, cases 5–15 |
| BD-0023.3 | frr-lye.5.3 | test | PO-EPI-13 suite, cases 16–24 |
| BD-0331.1 | frr-49y.10.1 | task | Clean-checkout harness mode and the `loop-parser-free` closure rule; 10 tests, 4 mutants |
| BD-0175.1 | frr-49y.7.1 | test | GATE-GYM-SHORTLINE run checks (lineage, interchange control, mini roster) |
| BD-0175.2 | frr-49y.7.2 | test | GATE-PLAN-4 witnesses |
| BD-0175.3 | frr-49y.7.3 | test | GATE-FA-7 on integrated books (140/30→0/10→0) |
| BD-0175.4 | frr-49y.7.4 | test | GATE-CREW-1 PO-CREW-6 differential |
| BD-0175.5 | frr-49y.7.5 | test | GATE-ARENA-4 M1 on the actual `frrd` |
| BD-0260.5 | frr-fwg.1.5 | task | The §35.4 milestone-and-release lane job: PO rerun with mutation potency on the shipped build, security review, perf traces, `ReleaseLaneReceipt` |

All carry `seed:polish,childof:<key>` with their parent's `wp:` and `ms:` labels.

## Edges added (36)
Every dependency is at the same milestone as its dependent or earlier. `br dep cycles` was clean after every batch.

**WP-04**
- BD-0022.2 → BD-0022.1 [build]: close reads the registrations and the witness.
- BD-0022.2 → BD-0022.3 [build]: close dispatches to the scores.
- BD-0023.1 → BD-0020 [build]: case 4 needs the actor-cut predicate.
- BD-0023.2 → BD-0020 [build]: cases 7 and 13.
- BD-0023.2 → BD-0019.4 [build]: the subject of the reducer and cache cases.

**WP-32, F3**
- BD-0331 → BD-0164 [build]: frrd serving. Rule 34 rechecked: no WP-07 bead, BD-0036 or BD-0305 upstream.
- BD-0170.1 → BD-0138 [qualification]
- BD-0170.1 → BD-0120 [qualification]
- BD-0170.2 → BD-0170.1 [build]
- BD-0170.5 → BD-0164 [build]
- BD-0169.1 → BD-0135 [build]
- BD-0169.1 → BD-0136 [build]
- BD-0169.1 → BD-0273 [contract]: the mini variant equals the freeze.
- BD-0169.5 → BD-0164 [build]
- BD-0169.5 → BD-0120 [qualification]
- BD-0169.5 → BD-0138 [qualification]

**WP-32, F4**
- BD-0271 → BD-0097 [build]
- BD-0271 → BD-0303 [contract]
- BD-0171 → BD-0053 [build]
- BD-0171 → BD-0170.2 [contract]
- BD-0172 → BD-0170.5 [build]
- BD-0175.1–.4 → BD-0172 [build], four edges.
- BD-0175.1 → BD-0114 [contract]
- BD-0175.2 → BD-0353 [contract]
- BD-0175.4 → BD-0174 [build]
- BD-0175.5 → BD-0168 [build]

**Governance**
- BD-0068 → BD-0344 [qualification]
- BD-0068 → BD-0345 [qualification]
- BD-0263 → BD-0260.5 [qualification]: release-commit potency.
- BD-0263 → BD-0261.3 [qualification]: the rehearsal battery.

**WP-64**
- BD-0260.5 → BD-0260.1 [build]
- BD-0260.3 → BD-0260.5 [contract]
- BD-0260.4 → BD-0260.5 [contract]

## Comments added (10, all `[polish r1]`)
- frr-lye.4, frr-lye.5 and frr-lye.11: splits, codes and the path spelling.
- frr-49y.2.2 and frr-49y.10: rescope and rulings.
- frr-49y.7: the split, the seal and the reason for no parent→child edge.
- frr-gie.1, frr-28l.1 and frr-ds0.1: rulings folded in, plus the sweeps.
- frr-fwg.3.3: CX-x3-92 and the upper-case path.

## Verification (final, read-only)
- All 89 non-epic descriptions have the title line, the plan anchor and the 13 template headings in order. The 12 epics keep the epic template.
- Every gate bead carries a CV-9 list.
- No description has a lower-case gate or kill folder.
- `br dep cycles`: none.
- No in-scope blocking edge points to a later milestone.

## Proposals for the operator

**Fields that polish may not edit**
- BDX-0019's `acceptance_criteria`: change `gate-epi-7` to `GATE-EPI-7` and "unit tests 1-8" to 1–11.
- BDX-0018's `acceptance_criteria`: change `gate-fa-1/2` to `GATE-FA-1/2`. Linux CI paths are case-sensitive.
- BD-0175.4's `acceptance_criteria` still says "BD-0170's exact mini oracle". It should read BDX-0021's `MiniOracleReceipt` through BD-0170.2.

**Edge decisions**
- BD-0175 → BD-0084: keep it as a citation (CA-010) or remove it, now that BD-0330 seals the generated family.
- BD-0271 → BD-0273: add the edge and point `mini_leaf_membership` at the filed menus, or state the §14.4 freeze order in the plan.
- BD-0262.1 and BD-0262.2 carry redundant edges to BD-0261. They are harmless.
- bv hints rejected: BD-0284 → BD-0260 (an M3 bead cannot wait on M6), and BD-0233/BD-0284 → BD-0228/BD-0229 (keyword false positives).

**Structural**
- **P-1, needed before GATE-HARN-6 can pass.** No parser-free bead registers the TASK-SHORTLINE-E2E task programs. BD-0169.1 inherits a closure that reaches a parser. Create a parser-free task-program bead upstream of BD-0271, with producers BD-0126.1/BD-0134, BD-0135, BD-0136 and BD-0273. Then add BD-0169.1 → it [build].
- **Kill-record pattern differs between exits.**
  - M0–M2 file `gates/<KILL-ID>/<date>-m<n>-exit-kill-judgment.md` for kills whose register filer is "—".
  - M3–M6 register `uses/M<n>-exit/<KILL-ID>.md`, plus an event when the kill fires.

  Choose one pattern and apply it to all exits.
- **Exit-commit lane.** Only M6 has a dedicated exit-commit lane job (BD-0260.5); M3–M5 reuse BD-0051's lane. BD-0004 and BD-0051 may want a lane job per exit.
- **Gate beads typed as epics.** frr-ds0.1–.3, frr-s6k.1–.2, frr-3h2.1, frr-5p9.1, frr-t65.1 and frr-fwg.3 have `issue_type` epic but `kind:gate`. Confirm this is intended.
- **Rule 34 on the tracker.** Run §44.4 rule 34 over the tracker export as well as the plan graph (BD-0333.3).
- **CV-5 batch.** Add BD-0332's new `e2e/m1_gate_harn6.sh` to the operator's runner batch.

**Registry review (BD-0014 / BDX-0010)**
- Confirm the 151 (unproved overlap) versus 152 (declared or proven double count) split. Add BD-0019.4 as an emitter for rows 152 and 153.
- Decide NL-14 → RC-210.
- Assign codes to the unruled conditions: comparator baseline not roster-linked, crossing quantile grids, finite-grid CRPS, scoring log floor, non-registered close caller, close mismatch, table-only request, and BD-0173's stale `RepairRef`.
- Confirm the HYPOTHESIS RC readings in BD-0260.1 (RC-525 at startup) and BD-0261.2/.3 (the fixture-to-RC map).

**Cross-scope beads**
- BD-0005 and BD-0319 should load `claim_type_mapping.toml`.
- BD-0319 should implement `verify_gate_use` against §40.2.
- BD-0168 can reuse BD-0019.5's request pairs.
- BD-0082 should add or confirm a staging-track group in `fx-flat-1` and `fx-hump-1`.
- BDX-0021's text should say that BD-0172, not BD-0170.5, applies `leaf_of` to the candidate.
- BDX-0007 should confirm the `m1/m2-exit-src-mx-003` keys and state that source IDs are lower-cased.
- BD-0061 should declare keys for its KILL-KERN-FSDEP and KILL-MAT-2 records.
- BD-0236 should declare its M3 GATE-AUTH-6 keys, distinct from `release-profile-isolation`.
- BD-0048 should fix one `artifact_step` null-field list; BDX-0019 and F6's beads differ.
- WP-61 (BD-0255) should confirm that the GATE-FA-3 registry row rejects `NonAuthoritative` receipts.
- BD-0238 should confirm that its class table records KILL-NET-4 firing per attribute family.

**Plan errata**
- §6.3 says "three query meanings" but defines six.
- §40.3: the GATE-EPI-7 filer is BDX-0019 and the KILL-EPI-1 filer is BD-0071.
- §43.6: the Shortline-1 GATE-GEN-SEAL pre-run check is BD-0330, not BD-0084 (r7 DR EX-02).
- NS-6: the "re-termination" repair is not a `CrewRepair` variant.
- §43.5: BD-0344 and BD-0345 are exit-checked at M0.
- §42.2 and §43.14: name filers for OD-02, OD-03 and the external-dependency rows.
- §31.3 has no replay verb and no outbound-provider-transfer verb. BD-0172, BD-0176 and BD-0224 assume a replay verb; BD-0175.5 logs egress as an artifact step.

**Ratify HYPOTHESIS and DESIGN readings**
- The CV-9 key names across the slice, especially `m<n>-exit-commit-mutation`, `m<n>-exit-commit-e2e`, `m<n>-exit-kill-judgment`, `m3-program-arm-*` and the BD-0175 keys.
- The exit reviews as filers of the OPEN-item sweep.
- GATE-GYM-3 "per family" read as per world family.
- BD-0268's value control belongs at M1, and BD-0175 cites PO-FA-7.
- BD-0175.1's interchange variant counts as the "same run".
- KILL-ARENA-VACUOUS and -TV are re-recorded cumulatively at M4–M6 (CX-x3-103).
- The content of BD-0260.5's security review.

## Process disclosures
Two helpers used shell writes on their own scratch files, which the Write/Edit-only rule forbids. Neither touched a tracker or project file.
- F4 ran `sed -i ''` once; it changed nothing, and F4 redid the edit with Edit.
- F6 rewrote three of its spec files with a Python one-liner.

Every description update was piped to `br update --description-file -`, so no shell redirection wrote any file.

## Self-assessed size
**Large.**
- Every one of the 88 existing issues was revised. Three beads were split into 13 children, and 36 edges were added.
- About 30 conversion rulings that lived only in comments are now in the descriptions.
- Several sense fixes: the `CheckKind` crate home, the missing reducers and recipe body, BD-0170.2's stale second enumerator, BD-0315.2's ID-54 path, the BD-0262.1 record collision, and the missing M3–M6 HARN and EPI-7 exit rows.
- CV-8 and CV-9 were applied slice-wide.
- Expect a smaller round 2 focused on the proposals above.
