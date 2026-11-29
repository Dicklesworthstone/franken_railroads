# Conversion notes — author x1

Author x1 wrote ten conversion-added beads: BDX-0001…BDX-0007 and BDX-0020…BDX-0022. Their manifest is `elab/_conversion/x1.json`. Nothing here changes the plan; every item is a proposal or a record for the operator.

## 1. Milestone, WP and type choices

| Bead | WP | ms | type | P | Reason |
|---|---|---|---|---|---|
| BDX-0001 | WP-03 | M0 | task | P0 | As provisioned. The producers BD-0012, BD-0014 and BD-0002 and the dependent BD-0346 are all M0, and BD-0346 is P0 |
| BDX-0002 | WP-10 | M0 | test | P0 | As provisioned. It needs the M0 runner and validator (BD-0049, BD-0048). Its dependents BD-0068 and BD-0031 are M0. The W0 producers feed an M0 bead legally |
| BDX-0004 | WP-08 | M1 | spike | P0 | As provisioned, raised to P0. The producers are M0 or M1 and the dependent BD-0079 is a P0 M1 gate, so a P1 producer would block a P0 gate |
| BDX-0005 | WP-08 | **M2** | task | P1 | Moved from M1. The producer BD-0325 (quarantine table, `census.lic9.t_net_10` capability) is M2 (WP-08 "M2 for BD-0325"). The dependents BD-0238 and BD-0242 are M3, so the feasible window is M2–M3. M2 gives the owner the census before M3 work opens |
| BDX-0006 | WP-15 | M1 | test | P0 | As provisioned. The producers BD-0032 (M0), BD-0290 (M1) and BD-0083 (M1) are all at or before M1. The dependents BD-0084 and BD-0154 are M1 |
| BDX-0022 | WP-08 | M1 | task | P1 | Milestone chosen. The producers BD-0305 (M1) and BD-0027 (M0) allow it and the dependent BD-0280.2 is M2. M1 fits WP-08's M0–M1 range, so no WP milestone exception is needed |
| BDX-0003 | WP-45 | M1 | task | P1 | As provisioned. BD-0181 is labelled `ms:M1` and files GATE-MAT-3 by the end of M2, so M1 satisfies both. The producers BD-0060 (M0) and BD-0178 (M1) allow it, and the dependent BD-0239.2 is M3. P1 matches BD-0181. WP-45 owns `frr-fatigue` |
| BDX-0007 | WP-06 | M1 | task | **P0** | As provisioned, raised to P0 so that the P0 M1 exit (BD-0176) does not wait on a P1 bead. The producers BD-0072 (M1) and BD-0030, BD-0320 and BD-0025 (M0) allow M1. BD-0224, BD-0242, BD-0249, BD-0256 and BD-0263 reach it through BD-0176, so no direct exit-review edges are added |
| BDX-0020 | WP-04 | M1 | test | P0 | Milestone chosen. The producers BD-0019.4 and BD-0025 are M0. The earliest dependents are M1 (BD-0083, BD-0156); the others are BD-0185 and BD-0324.5 (M2) and BD-0308.1 (M4). No M0 consumer exists. It stays a test bead in WP-04, because Gauge owns the recipe body, and the body is shipped as a fixture schema |
| BDX-0021 | WP-15 | M1 | task | P0 | As provisioned. All producers (BD-0273, BD-0120, BD-0138, BD-0097, BD-0140, BD-0277) and both dependents (BD-0170.2, BD-0331) are M1. WP-15 owns the mini freeze (BD-0273); WP-32 would also fit |

**Parser-free closures (§44.4 rule 34)** were checked over the seed, the rulings, the elaborated children files and this manifest, counting WP-07 beads plus BD-0036 and BD-0305 as offenders:

| Closure | Size | Offenders |
|---|---|---|
| BDX-0021 | 109 | 0 |
| BDX-0020 | 18 | 0 |
| BD-0331 | 116 | 0 |
| BD-0330 | 26 | 0 |
| BD-0083 | 24 | 0 |

So BD-0331 ← BDX-0021 and BD-0083 ← BDX-0020 keep rule 34. BDX-0006's dependents BD-0084 and BD-0154 already reach BD-0032 and lie outside every rule-34 closure.

The graph was checked with the seed plus `rulings_r7c.json` ER-001…ER-025 plus this manifest. It stays acyclic, and no bead depends on a later milestone.

**CV-5.** Every BDX bead that ships an e2e script needs edges to BD-0049 and BD-0048. Those edges are left to the operator's batch, except for BDX-0002, whose purpose is to run on the runner; the assignment named both.

## 2. Plan defects found

### BDX-0001 (`fa-money-core` adapter)
1. **No builder for the adapter** (A notes §2.1 item 8). This bead is the builder. Comment CX-x1-01 says that BD-0346 now consumes the adapter and keeps only the battery.
2. **§35.2 and §34.2 conflict on adoption.** §35.2 bans "any daemon or agent graph edge to FA or frankensim". `frr-core` is in every closure, including `frrd`. Once BD-0347 passes and a production closure selects the `fa-money-core` feature, that ban trips. The adapter keeps the feature off in production closures until then, so there is no conflict at M0. On a Pass, the rule set needs an explicit `fa-money-core` exemption (CX-x1-02).
3. **FA has no addition** (FACT, `git show` at `f32c64a6`, 2026-11-28). `Amount` has only `mul_signed_rate`, `convert_signed_rate` and `largest_remainder` (under `alloc`). The "combine" in PO-DET-9 is therefore the adapter's own checked `i128` addition after the binding check; FA is the engine for conversion, rounding and allocation only.
4. **Rate units differ.** `FxRate` quotes target minor per source minor, while FA's `convert_signed_rate` takes whole target units per whole source unit and applies the scales itself. The plan does not give the normalization. BDX-0001 states one (HYPOTHESIS) with three known answers.
5. **A similarly named crate exists.** FA's workspace has both `fa-money` and `fa-money-core` (FACT, same read). The closure rule plants the substitution.
6. **Toolchain.** FA's workspace uses `edition = "2024"`, so `frr`'s toolchain pin (BD-0001, itself HYPOTHESIS) must support it.

### BDX-0002 (W0 and WP-01 reruns)
7. **Seed milestone-order inconsistency.** The W0 beads BD-0007…BD-0011 depend on BD-0001 and BD-0005, which the tracker labels M0, because WP-01 spans "Week 0–M0". Under the rule "a milestone may never depend on a later one", these existing edges are violations. §43.4 says Week-0 capture "waits on nothing", which suggests BD-0001 and BD-0005 should carry W0 labels. Recorded, not changed.
8. **BD-0010's exit 8 conflicts with CV-4.** BD-0010's minimal-runner HYPOTHESIS exit 8 for a failed predicate conflicts with CV-4 (0/2/3). The M0 rerun uses CV-4 (CX-x1-03).

### BDX-0004 and BDX-0005 (Roadbed)
9. **The two KILL-NET-1 texts differ.** §12.14's owner bullet requires cost > 2× and no need for cross-release identity. §12.11 adds "flat arm matches on orphans and false joins". BDX-0004 computes both readings and flags `readings_disagree`.
10. **KILL-NET-1 has no named filer.** The §40.3.4 register gives its filer as "—". BD-0079 and BD-0176 record and judge it, and BDX-0004 now supplies the evidence.
11. **OD-09's options differ.** §11.6 option 2 admits "imagery, a ground survey or a public document"; §12.15 says "imagery- or survey-sourced values". The census tallies `PublicDocument` separately.
12. **Option 3 is unaddressed.** OD-09 option 3 (exclude the tags entirely) would leave PO-NET-9's census clause vacuous and retire the capability; the plan does not say so.
13. **Lanes are not given.** The plan does not say which lane the T-NET-10 report belongs to, nor the lane of a decision record that quotes its counts. BDX-0005 carries aggregate counts only.

### BDX-0006 and BDX-0022
14. **PO-GEN-3 and §44.4 rule 34** (D defect 11). The plan does not say whether "through ordinary ingestion" means the decoder or the real parsers. The split is now BD-0083 (decoder) plus BDX-0006 (real parsers); the plan should state the intended reading. The R-1 720/755 cases need BD-0290, which the provisional list omitted, so it was added.
15. **No payload encoder.** The mirror emits canonical rows, but the real parsers read release bytes. BDX-0006 adds test-only payload writers, guarded by a golden round trip.
16. **Possible parser gaps.** PO-GEN-3 cases 1 (span split / toy filing) and 11 (route substitution, private price) may render to schemas with no M1 parser. They are reported `NotRun{NoInterpreter}`.
17. **The T-KERN-2 corridors are not named.** The plan says only "three corridors with EIS counts"; its one example docket is FD 36500 [U].
18. **"With EIS counts" collides with sealing.** The EIS counts are sealed Val labels of GATE-YC-HOLD-02 under a one-read rule, extracted only at M2 by BD-0324. BDX-0022 reads anchor identity only; a T-KERN-2 traffic case that needs the counts waits for scoring or makes a committed protected read.
19. **Unsupported intervals.** If the corridors cross bridges or tunnels with no admitted constraint, every corridor may end `Unavailable`.

### BDX-0003 and BDX-0007
20. **The bridge-details generator has no owner.** §19.5's `frr-fatigue` bridge-details generator (stress history from axle spectra and influence lines) is named by no bead. BDX-0003 builds only the rainflow/Miner counting leaf.
21. **Upstream has no handbook example.** frankensim `crates/fs-material/src/fatigue.rs` at `698b6906` (local clone, read 2026-11-28) has `SnCurve` (line 66) and `RainflowMiner` (line 315), matching the plan, but its tests contain no handbook example. "Handbook rainflow" therefore has no upstream known answer to reuse; BD-0239.2 (M3) now reuses BDX-0003's (CX-x1-41).
22. **KILL-SRC-1 cannot be live before M2.** SRC-MX-003 has no interpreter until BD-0324.5 (M2), and BD-0030 records per-month deadlines only once SRC-MX-003 is registered. KILL-SRC-1 is therefore `NotApplicable` at the M1 exit.
23. **Acquisition deadlines are untyped.** KILL-SRC-1's "registered acquisition deadlines" have no type or field, and `PollPolicy` has none. BDX-0007 adds an expected-month calendar (HYPOTHESIS), registered by BD-0324.5 (CX-x1-46).
24. **KILL-SRC-2 has no minimum count.** No minimum number of reviewed alarms is set, so one `FalseAlarm` out of one reviewed alarm fires the kill. The rule is kept as written and flagged.
25. **The register filer cell stays "—".** It stays "—" for KILL-SRC-1 and KILL-SRC-2. BDX-0007 is a task, not a gate bead, so §44.4 rule 14 is unaffected. A plan erratum is needed only if the register should name the evaluator.

### BDX-0020 and BDX-0021
26. **The recipe body type has no builder.** §10.2 says Gauge owns the reporting-population recipe body, and §11.3 pins it as `ReportingPopulationRecipe(ContentHash)`, but no bead builds the body type. BDX-0020 defines a fixture schema `RecipeBody` (HYPOTHESIS names). BD-0019.2 is the natural production home.
27. **No PO names the three recipe known answers.** PO-EPI-10 names only the train-speed and cross-border fixtures. BDX-0020 supplies expected outcomes to PO-EPI-10 (an extension, HYPOTHESIS), PO-GEN-3 (BD-0083.1) and PO-YC-4 (BD-0188.4), and proves none in whole.
28. **Other dwell recipes have no known answers.** §10.2's "each recipe has a hand-computed known-answer fixture" covers every registered recipe. The plan supplies answers only for UP dwell, StatCan, ATTRAPI and the train speed, so BD-0156's other carriers' dwell recipes have none (CX-x1-31).
29. **BD-0273 orders its test before its tool.** Its test and e2e step 2 run "the unmerged enumerator" before any enumerator can exist. The machine run moves to BDX-0021 (CX-x1-35).
30. **The enumerator sits behind parsers.** It was planned inside BD-0170.2, whose closure reaches BD-0032, so BD-0331 could not use it. BDX-0021 is the parser-free home, and BD-0170.2 is rescoped to consume it (CX-x1-34). BD-0331's micro-configuration stopgap is superseded (CX-x1-33).
31. **Non-point leaf values have no oracle status.** The plan gives none when a leaf's `EV_H` is a non-point `AmountResult` (BDX-0021 uses `Unresolved{NonPointValue}`, HYPOTHESIS), and it never defines the "canonical tie-breaking" order.
32. **UP's 2019 boundary label is ambiguous.** "Week of 2019-12-11" is a Wednesday label for a Saturday–Friday reporting week, and the source does not say what the 2019 definition change was.

## 3. HYPOTHESIS labels added (the plan is silent)

- **BDX-0001:**
  - names: `frr-core::quantity::fa_money`, the features `fa-money-core`, `fa-money-alloc` and `fa-money-probe`, `BoundAmount`, `FaAdapterError`, `FA_ADMISSION_ENVELOPE`, the rule `ban/fa-outside-money-core` and its four plant names;
  - the order of the `CurrencyMismatch` and `RegistryAlias` checks;
  - cross-registry `convert` read as `RegistryAlias`;
  - the rate-normalization formula `SignedRate(num × 10^from_scale, den × 10^to_scale)`;
  - calling FA with `TowardZero` on exact quotients;
  - scale > 38 mapped to RC-533;
  - the compile-fail mechanism.
  - Refusals awaiting codes (CV-6): zero rate, zero weights and adapter integrity fault. Each is written as "code to be registered in `registries/refusals.toml` by BD-0014's process".
- **BDX-0002:**
  - the script name `e2e/w0_archive_lineage.sh` (`w0_workspace_checks.sh` was given by the assignment);
  - the producer-command mechanism of `artifact_step`;
  - the `required: false` diagnostic step;
  - the `rerun_by` manifest field;
  - the step plan 19 + P;
  - the event slug `week0-archive-rerun-regression`;
  - the summary `bead` of the ported script set to BD-0010.
- **BDX-0004:**
  - names: `experiments/e_net/manifest-v1.toml`, the lab crate `labs/e-net-flat` (banned from production closures by check-deps), `xtask e-net run`, the `ENetReceipt` fields and `e2e/net_e_net_experiment.sh`;
  - cost measured in delivery-log agent-hours with an `arm` tag, shared costs excluded, LOC and core-seconds secondary;
  - "matches" read as "not worse";
  - the second-replay cutoff of 30 days before the M1 exit;
  - the GB-NET-1 per-release arithmetic (11,057 and 17,276);
  - the F-LIN-1 fixture size of 1,000 arcs × 5 claims;
  - one refusal under CV-6.
- **BDX-0005:**
  - names: `frr-net-sa::census::t_net_10`, `registries/osm_source_classes.toml`, `store/quarantine/reports/t-net-10/`, the `TNet10Report` types, the verb `frr net census t-net-10` and `e2e/net_t_net_10_census.sh`;
  - the source-class patterns and the qualifier-precedence rule;
  - denominators taken from BD-0325.1's split receipt;
  - EV-011/EV-012 compared, not equated;
  - aggregate counts only in the decision record;
  - the event-file name;
  - the CV-2 slug `od-09-osm-operating-tags`, written without the literal unnumbered-ADR token;
  - refusals under CV-6.
- **BDX-0006:**
  - names: the crate `frr-qual-genparity` and its isolation rule, the per-schema test payload writers, the `ParserParityReceipt` and `ParityCase` shapes, `cite_parser_parity`, the verb `src.interpret` and `e2e/gen_parser_parity.sh`;
  - `SchemaVersionId` (BD-0065.2) and `SchemaVersion` (BD-0032.1) read as one identity;
  - two refusals under CV-6: a synthetic origin at a real cut, and a stale parser-parity citation.
- **BDX-0022:**
  - names: the corridor selection rule and its file `fixtures/t_kern_2/corridor_rule-v1.toml`, the shapes `TKern2CorridorSet`, `TKern2Corridor`, `CorridorStatus`, `UnavailableCause` and `RulingSummary`, the verb `net.rail_profile` and `e2e/net_t_kern_2_corridors.sh`;
  - US-only scope;
  - "Admitted only with no `Unsupported` interval";
  - a roster-identity read is not a protected read;
  - the 3DEP tier and buffer width.
- **BDX-0003:**
  - the attribution of the example history to ASTM E1049-85 §5.4.4 (not read from the standard; the receipt says "hand-computed known answer" until confirmed);
  - the manufactured Basquin curve (illustrative, not a material row);
  - names: `RainflowControlReceipt`, `examples/rainflow_handbook_control.rs` and `e2e/m1_rail_mill_rainflow_control.sh`;
  - the 12-significant-digit output-hash rendering;
  - Walker and Goodman corrections excluded;
  - the check key `m2-rainflow-handbook`.
  - The 1e-11 relative tolerance is a TARGET matching upstream's own tests.
- **BDX-0007:**
  - names: `KillCheck`, `KillTally`, `ExpectedMonthLedger`, the verbs `frr src kills evaluate` and `frr src query`, the check keys `m<n>-exit-<source-id>` and `event-<source-id>-<seq>`, the `FallbackId`s `src2-heuristic-notice-only` and `src1-freeze-monthly-series`, and `e2e/m1_kill_src_evaluator.sh`;
  - the KILL-SRC-2 window: alarms raised in the trailing three calendar months and reviewed at the cut;
  - zero reviewed alarms means not fired;
  - the deadline default: the last day of the third month after the reference month;
  - a late admission does not undo a miss;
  - the freeze is lifted only by a versioned decision;
  - a not-fired check is recorded as Verdict Pass;
  - `GateId` accepts KILL-* IDs (the B slice's reading of CV-1).
- **BDX-0020:**
  - names: the fixture directory `fixtures/gauge/recipes/` and its files, the `RecipeBody` fields, the test file and the eight mutant names;
  - week assignment by end-event week;
  - the UP 2019 `PeriodRef` left unresolved;
  - all synthetic trace values:
    - UP: 18 h, 30 h and 1.5 h;
    - StatCan: 20,000, 5,000, 3,000 and 800 t, and 300, 120 and 50 cars;
    - ATTRAPI: monthly 1,000, 500, 400 and 100 t, the tonne-km by type, and the 100,000 t-km plant;
  - the refusal family 1xx under CV-6;
  - the PO-EPI-10 extension reading.
- **BDX-0021:**
  - names: the lab crate `lab/oracle-shortline-mini/` and its binary, `MiniOracleReceipt`, `OracleStatus`, `EnumCounters`, `RosterSummary`, the eight mutant names and `e2e/m1_mini_exact_enumerator.sh`;
  - the two execution modes;
  - the canonical tie-break order;
  - the `NonPointValue` rule;
  - a `lab` layer in check-deps;
  - the lab binary launched in the runner's setup phase.

## 4. Edges and comments

- **Edges.** No new edges between existing beads; every new link runs through a BDX bead's `depends_on` or `dependents`.
- **Comments.** CX-x1-01…08 (BDX-0001/0002), CX-x1-10…13 (BDX-0004/0005), CX-x1-20…25 (BDX-0006/0022), CX-x1-30…35 (BDX-0020/0021) and CX-x1-40…49 (BDX-0003/0007). They cover:
  - the seed beads that named a missing producer or carried the work as a stopgap: BD-0346, BD-0010, BD-0079, BD-0083, BD-0280, BD-0280.2, BD-0331, BD-0170.2, BD-0181 and BD-0072/BD-0074;
  - the new hand-offs: BD-0002, BD-0004, BD-0011, BD-0030, BD-0031, BD-0068, BD-0084, BD-0154, BD-0156, BD-0176, BD-0224, BD-0238, BD-0239.2, BD-0242, BD-0273, BD-0305, BD-0324.5, BD-0325 and BD-0347;
  - two WP epics (WP-06, WP-45).

## 5. Unsettled

- **BDX-0004.** Whether BD-0079 or BD-0176 is the canonical KILL-NET-1 filer. Only BD-0079 is wired; BD-0176 reaches it transitively.
- **BDX-0005.** If the owner does not rule on OD-09 within the M2 window, the bead closes on the default-governing record and BD-0242 refiles the status at M3.
- **BDX-0022.**
  - Whether BD-0280.2 may run a labelled scenario envelope on unsupported intervals.
  - Whether a terrain stratum must be predeclared if outcome-blind selection yields flat corridors.
  - An owner ruling on whether reading the EIS roster counts as sealed-holdout exposure (GATE-SRC-HOLDOUT, BD-0031).
- **BDX-0020.**
  - Whether the operator wants a production recipe-body bead (proposal: in BD-0019.2).
  - BDX-0020's E2E section is "Not applicable", because it ships fixtures; the consumers' scripts assert the answers.
- **BDX-0021.** Whether BD-0170.2 is rescoped (CX-x1-34) or merged into BDX-0021.
- **BDX-0003.** Whether the ASTM attribution can be confirmed under the standard's rights.
- **BDX-0007.** Whether the operator wants direct exit-review edges for the KILL-SRC kills instead of the transitive path through BD-0176.

## 6. Checker

`python3 -I planning/beads/check_elab.py --conversion` reports `[_conversion] new beads 19: 0 errors, 0 warnings` over every manifest in the directory, ten of the 19 beads being x1's. Every x1 file was also checked on its own with the same file rules: 0 errors and 0 warnings each, at 168–217 lines.

## 7. Process

- Four forks of x1 wrote BDX-0003/0007, BDX-0004/0005, BDX-0006/0022 and BDX-0020/0021 under the binding rules restated in each prompt. x1 wrote BDX-0001, BDX-0002, the manifest and these notes.
- x1 replaced `<bead-key>` placeholders in two receipt paths (BDX-0003, BDX-0007) with the bead IDs.
- Every file was written with Write or Edit. Nothing was deleted, no `br` mutation was made and there was no web access.
- Local git clones (FA at `f32c64a6`, frankensim at `698b6906`) were read only with `git show` and `git ls-tree`.
