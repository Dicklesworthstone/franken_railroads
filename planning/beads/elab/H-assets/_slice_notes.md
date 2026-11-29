# H-assets slice notes

Slice H-assets covers WP-13 (frankensim dependency spike), WP-21 (Section Gang v0), WP-45 (Rail Mill first pack), WP-49 (Section Gang v1) and WP-53 (Rail Mill tranche 1 and physics test): 23 beads. Nothing here creates a bead; the proposals are for the operator.

## Plan defects

1. **No producer for the nonlinear CWR buckling model.** §19.5 specifies `frr-track`'s reduced energy-method CWR model ("curvature, initial alignment, lateral resistance, thermal load and applicable vehicle uplift … critical-temperature or margin surfaces"), and T-ASSET-5 / GATE-ASSET-4 need it. BD-0179 builds only the `frr-track` "consumer hook", and BD-0299's row is a "runner". WP-53's crate cell lists only `packs/rail-v1` and `frr-fatigue`, not `frr-track`. This elaboration puts the model in BD-0299.2 and notes the extension in WP-53.md.
2. **The 25 m span fixture's numbers are absolute maxima, not midspan moments.** §18.3 and BD-0366 call the 7,500 kN·m limit a "normal midspan-moment limit". But the stated 8,344 kN·m (40 ft string) and 6,430 kN·m (60 ft string) are the absolute maximum span moments, reproduced here at 8,343.6 and 6,429.7 kN·m with g = 9.80665 and trucks centred. At midspan the influence line gives about 8,198 and 6,399 kN·m. The 10 m figures (1,708 against 1,705 kN·m) are also absolute maxima. Outcomes do not change (refuse and pass), but the equipment-table breakpoint does: about 13.71 m over strikers at 129,727 kg on the absolute-maximum basis. BD-0358 and BD-0366.2 check both; the plan should name the effect location.
3. **No producer for GATE-MAT-3's "handbook rainflow" control.** The GATE-MAT-3 owner row lists "B6's 1% Hertz and handbook rainflow controls". BD-0179 produces Hertz and BD-0178 the closed-form Paris check, but no bead in BD-0181's closure produces the rainflow/Miner control (B1, `RainflowMiner` and `SnCurve`). BD-0181 files it `NotRun` unless a producer lands. BD-0239.2 authors a rainflow/Miner known answer for upstream, but only at M3, after GATE-MAT-3's M2 filing.
4. **No Section Gang refusal codes.** `registries/refusals.toml` has no code for work without a possession, movement over a slow order, or a lapsed inspection. BD-0103 relies on the kernel's grant check 4 (`UnitRestriction` cap) and the existing grant refusal. Its e2e asserts exit 7 and records whichever code the registry assigns. The plan should say which code a work command without a possession returns.
5. **GATE-ASSET-3…5 have no "no link proposed" disposition.** §43.8 says they are "recorded only where a physics link is proposed", and §44.4 rule 22 requires pass or fail. Neither says how a gate with no proposed link is filed. BD-0241 files "not applicable" with BD-0299's no-link record as evidence.
6. **Gate-record and ADR file names are not fixed by the plan.** This slice uses `docs/delivery/<GATE-ID>.md` (one dated entry per filing) and `docs/adr/frankensim-dependency-verdict.md`. Other slices may choose differently; the operator should fix one convention.
7. **The relation between `lifts/` and `registries/lifts.toml` is unclear.** WP-13 owns "the `lifts/` manifest (extends `xtask check-lifts`)". Elsewhere the plan refers to a lift registry. BD-0060 treats `lifts/` as the source-file tree and the registry as its index; this is a HYPOTHESIS.

## Beads proposed (proposal only)

- **Handbook rainflow/Miner control producer** in WP-45, before BD-0181, so GATE-MAT-3 can file its third numerical control at M2.
- **Edges from slice beads that ship e2e scripts to BD-0049 (runner) and BD-0048 (validator).** BD-0103/0104, BD-0177, BD-0178, BD-0180, BD-0230.5, BD-0231, BD-0240 and BD-0366.2 all ship scripts under §45.2. None has an edge to BD-0049 or BD-0048; the dependence is only transitive through milestone exits. The fix is a dependency change, not a new bead.
- **Optional split of BD-0299.2.** It could become a separate `frr-track` CWR-model bead with a thin runner on top, if the operator prefers the model as its own unit.

## HYPOTHESIS labels added because the plan is silent

| Where | What |
|---|---|
| BD-0060 | The `lifts/` tree is the source of record and `registries/lifts.toml` is its index |
| BD-0061 | frankensim crates are identified by repository source and the `fs-` prefix |
| BD-0062 | fsci's admitted version (0.5.1 or 0.5.2) is chosen at filing |
| BD-0102.2 | The passage-delta projection lives in `frr-degrade` beside `ExposureSlice` |
| BD-0103 | The M1 skeleton covers §213.237 steps 1–3 and 6; steps 4–5 go to BD-0230.2 |
| BD-0104 | The Cab refusal code for planted work without a possession |
| BD-0177 | Schotsman Table 6's fitted parameters are extractable as attributed facts |
| BD-0178 | The ASTM E647 C(T) geometry factor, carried from the plan's own HYPOTHESIS |
| BD-0179 | The signature of the `TrackSupportConsumer` trait |
| BD-0359 | The brake card's crate is `frr-degrade`'s mechanical family |
| BD-0366.1 | The composition of `lo` in `LoadEffectInterval`; the plan gives only `hi` |
| BD-0239.3 | The shape of the kitchen-registry schema |
| BD-0299.2 | The monotonic sensitivity tests (misalignment, lateral resistance) |
| BD-0230.4 | MTB is in metric tonnes (the plan's own HYPOTHESIS and default) |

Fixture values written here, not taken from the plan, are labelled at their point of use:
- BD-0179's CWR control inputs;
- BD-0231.4's two-rate numbers;
- BD-0285.3's corner example;
- BD-0358's equipment-table breakpoints;
- BD-0178's worked closed-form case.

## Splits

- **Outline beads split:** seven. BD-0230 (5), BD-0231 (5), BD-0239 (3), BD-0240 (3), BD-0285 (4), BD-0299 (2) and BD-0366 (3).
- **Outline beads atomic:** two, BD-0232 and BD-0241. Each carries a "**Split:** not needed" marker: one gate bead filing linked records from a closed evidence set.
- **Full-detail beads split:** one, BD-0102 (2). It spans two crates, `frr-assets` and `frr-degrade`, with different reviewers and tests.
- **Full-detail beads kept whole:**
  - BD-0103: one crate, with a shared window state machine and obligation ledger.
  - BD-0178: one integrator serves all three checks.
  - BD-0179: two small generator stubs sharing the pack-reading path.

## Checker warnings and how they were handled

- `ID not in plan: FX-MOW-2/-3/-4` and the bare `FX-MOW`: fixed. §39.5 names the five cases as one row, "FX-MOW-1…5", so the beads now cite "FX-MOW-1…5, case n".
- `ID not in plan: RC-403/RC-404`: fixed. They were invented codes; the text now records the missing-code gap (defect 4).
- `ID not in plan: PO-MAT` (bare, in BD-0178, BD-0240 and BD-0240.3): fixed.
- `test bead with fewer than 2 enumerated unit cases` (BD-0231 and BD-0240): fixed. Each parent now lists its acceptance-level checks; the cases themselves are in its children.
- Final checker run: 0 errors, 0 warnings.

## Not fully self-contained

- §28.8's full decision-program rules (α-spending, interim looks, power). BD-0240.1 copies only the default `hoeffding-fixed/1` test.
- The ORD-13/16 buckling cases. The plan gives no case values; they must be read from the report under its rights.

## Process note

Two edits in this slice were made with a shell `sed -i` rather than the Edit tool, against the slice's write rule:
- a line-reference correction in BD-0104.md;
- the milestone and script-name correction in BD-0178.md.

Both were one-token substitutions in files of this slice. All later edits used Write and Edit only.
