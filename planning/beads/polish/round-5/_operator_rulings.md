# Polish round 5: operator rulings (on round 4's proposals)

These rulings answer the proposals in round 4's 14 scope logs (`polish/round-4/<scope>.md`, "Proposals" sections).
The edge, title and metadata changes are already applied: see `polish/round-4/_operator_applied_close.md`, `_operator_applied_close2.md` and `_operator_applied_typeindex*.md` (actor `polish-r4-operator`).
After they ran: no cycles, check_tracker reports 0 errors, verify passes, and coverage is 1087/1087.
Everything else here is text work for round 5.

## Applied by the operator

| ID | Ruling |
|---|---|
| OR5-01 | **BD-0374.2 → BD-0150 restored.** The operator removed it in error. Only BD-0374.1's edge was wrong (M4). |
| OR5-02 | **Edges.** <br>Removed: BD-0065, BD-0274 and BD-0275 → BD-0053 (their e2e is artifact-only), and BDX-0016 → BD-0049 (it ships no e2e). <br>Added: BD-0065.2 → BD-0025.2 and BD-0025.5; BD-0250.1 → BD-0164.2; BD-0111.7 → BD-0328; BD-0159 → BD-0345; BD-0110 → BD-0352; BD-0082.1 and BDX-0025 → BD-0358; BD-0243.2, BD-0245.2 and BD-0307.1 → BD-0221.1. <br>**BD-0085.2 → BD-0352 was refused (cycle)**, so `VehicleBasis` moves lower (OR5-08). |
| OR5-03 | **Infrastructure satisfied by reach** (CV-13) now includes BD-0047.2's `registries/obligations.toml` and BD-0014's `Refusal`, `RefusalCode` and `RefusalBasis`. A scan found that every bead naming the obligations registry already reaches BD-0047.2, so no edges were added. |
| OR5-04 | **Gate beads that write a gate record with BD-0005's front-matter fields take a BD-0005 [contract] edge** (CV-13). 24 such edges were added (MP-a P-10). |
| OR5-05 | **`frrd` (P14).** M1+ beads that run mutating verbs through the Cab wait on BD-0164; edges were added for BD-0072, BD-0073 and BDX-0006. The M0 beads BD-0029 and BD-0030 cannot wait on M1 (milestone order). Their mutating `src` steps become library-invocation `artifact_step`s, and the Cab-surface run is BDX-0006's steps 10–15 at M1. **Text: BD-0029, BD-0030.** |
| OR5-06 | **Epic edges.** Ten proposed removals were applied after a reach scan showed no child loses its path: <br>BD-0250 → BD-0012.1; BD-0257 and BD-0258 → BD-0122 and BDX-0012; BD-0260 → BD-0002; BD-0267 → BD-0126.1; BD-0235 → BD-0234.3, BD-0234.4 and BD-0234.5. <br>OR4-10 (c) is otherwise not retroactive. A childless epic may hold CV-13 edges, since it has no children to over-wait. Gate and exit epics keep the edges for the records they file themselves. |
| OR5-07 | **Stale why-texts re-added with corrected metadata:** 20 edges, including the nine BD-0005 edges that credited `GateReceipt` to BD-0005. |
| OR5-08a | **BD-0170.2's title** is now "Oracle receipts on the committed mini roster from BDX-0021's unmerged enumerator" (registered in `title_overrides.json`). **Text:** make the body match the title. |
| OR4-18 | **Type-index batch.** A CV-13 edge goes from each bead to the single declarer of each type it names in a Rust sketch or code span. 454 such edges were already reached and 43 open new paths. 61 were refused (51 cycles, 10 under rule 34); they go on the round-5 worklist. |

## Type homes (text, round 5)

**OR5-08. One rule replaces case-by-case settlement.** Apply it in order:

1. **One declarer.** A type has exactly one declarer: the lowest bead that every user reaches.
2. **The plan's crate home wins** when the plan names one and every user can reach a bead in that crate.
3. **Opaque reference types.** An `*Id`, `*Ref` or `*Digest` newtype used by more than one crate is declared by BD-0012.1 (`frr-core::key`), with its home labelled HYPOTHESIS. One used by a single crate is declared by its lowest user.
4. **No common bead.** If no bead is reached by all users, move the declaration down to one they all reach. Do not add edges that would cycle.
5. **Quotes.** Every other copy is a marked quote that matches after normalization (OR4-12).
6. **Earlier fixtures.** A hand-authored fixture of a type declared at a later milestone is a test-fixture mirror, and the declarer carries a conformance test for it (the `FixtureGateUse` pattern).

Settlements under the rule:

**Declared in a named bead**
- **`ResolvedCheck` → BD-0019.4.** This supersedes OR4-03's "stays in BD-0069": BD-0019.4 returns it from a real API, not a fixture. BD-0069 and BD-0319 quote it.
- **`EvidenceRead` → BD-0019.3.** BD-0019.4 imports it.
- **`ChargeComponentRef` → BD-0147.1** (the plan's `frr-ledger` home, rule 2). It is dropped from BD-0012.1's list.
- **`ShadowPrice` → BD-0147.4**, confirmed.
- **`MowCategory` → `frr-core::service`** (§35.1, rule 2). It goes to the BD-0012-family bead that owns that module, or to BD-0012.1 if none does. BD-0102.1 quotes it.
- **§29.6 ids and refs (M1-c P1).** Those whose users all reach BD-0122 go to BD-0122 (the plan's `frr-authz` home). The rest go to BD-0012.1.
- **`CandidateId` → BD-0199.1.**
- **`WindowId` and `SlowOrderId` → BD-0103**, unless a second crate names them.
- **`CausalDecisionSpec` and `StageInformationSet` → BD-0149.** `MonitorSpec` also goes to BD-0149 if all its users reach it, and to the BD-0012 family otherwise. `CrewCallAction` and `TrackTimeWindow` go to their lowest user.
- **`ReconciliationLine` → BD-0140.1** (§22.4.4), and BD-0149 quotes it. If §24.3's four-field shape is really different, rename it under OR5-09 and record an erratum.
- **`PneumaticSupport` → BD-0085.3**, and BD-0278.2 quotes it.
- **`ErrorModelVersion`'s status enum → BD-0161.3.2**, with M1-c P17's variants and M2-a P3's `awaiting` values.
- **`Delivery`, `BeliefObject` and `BeliefTwin` → BD-0126.1.** The copies in BD-0129 and BD-0127 become marked quotes.

**Moved to BD-0012.1, or declared there** (each with its home labelled HYPOTHESIS, under rule 3):
- `MaterialRowId`, `FitManifestRef`, `KpiId`, `StageGateId`, the capital `ClusterId` (renamed under OR5-09), `AffordabilityReceiptRef`
- `DecisionComparisonId`, `IndependenceReviewId`, `SegmentId`, `LaneRef`, `ConditioningTaskId`
- `PremiseRef`, `CodeListId`, `ValueBasisRef`, `DpRef`, `CardDigest`, `FixtureId`
- `ProgramId`, `SimPossessionRef`, `ScheduleConflictRef`, `ServiceScenarioRef`, `InspectionId`
- the five hazard-card ids
- shapes for `HandoffLineageId` and `HandoffAttemptId`

**Moved lower (rule 4)**
- **`UseScope`, `ReadSetRoot` and `PurposeId` (C-11) → BD-0012.1.** Their M0 and M2 users cannot reach BD-0250.2 at MP. This supersedes OR4-04 for `PurposeId`.
- **`VehicleBasis`** goes to a bead that all three of its users reach. `EventKind` and `UsageEvent` move into BD-0105; a variant that would carry a leaf-crate payload carries an opaque ref instead.

**Stays where it is**
- **`AgreementRef`** stays in BD-0250.2, because no Roadbed bead declares `TrackageBasis`.
- **`ReliabilityProductId`/`Ref` and `CapacityWitnessRef`** stay in BD-0404.1 and BD-0404.2 if all their users reach those beads; otherwise they go to BD-0012.1.
- **`pub type RcCode = RefusalCode;`** stays in BD-0014. An alias declared once by the declarer is not a second definition, so no erratum is needed.

**Multi-declared types.** All other multi-declared types follow rules 1 and 5. They include `MeasurementAction`, `LrsRouteRef`, `ChargeAuthorityReceipt`, `BuildClosure`, `AttributionBasis`, `DutyHistory`, `TaskProgram`, `RailProfile`, `DrawKey`, `AfeId` and `GateReceipt`, plus `ScopedRuleReceipt` in BD-0041.5's stubs, which takes the mirror pattern (rule 6) with a conformance test in BD-0087.3.

**OR5-09. Name collisions** (the OR4-05 pattern). The more-cited type keeps the bare name. The other is renamed, and the rename gets a row in `planning/PLAN_ERRATA_R7C.md`.
- **`Verdict`:** BD-0320's gate enum against BD-0135.3's arena struct. Count citations to decide which is renamed (to `GateVerdict` or `ArenaVerdict`).
- **`ExposureBasis`:** BDX-0023's §15.18 type is renamed.
- **`ClusterId`:** §25's capital id against §31's MCP id.
- **`SourceId`/`SchemaVersionId` against `SrcId`/`SchemaVersion` (P-15):** the declaring bead's spelling wins.
- **The other plan-level double sketches** (`VisibilityBasis`, `AsOf`, `AxisValue`, `DisclosureRule`, `HoldoutManifest`, `Role`, `RoleBinding`, `ScenarioEpoch`, `ScreenResult`, `Step`, `Support`, `Tick`, `Timed`): if the two sketches are identical after normalization, they are one type with one declarer. If they differ, rename one and record an erratum.

## Exit reviews (OR4-06 and OR4-11 follow-through)

**OR5-10.** Exit reviews follow these rules.

- **The filer of `m0-exit-kill-judgment` is BD-0068**, which judges KILL-NET-2. It is not BDX-0019. OR4-06 is amended, and BD-0005.1's case 6 follows.
- **One roster layout** in BD-0068, BD-0176, BD-0224, BD-0242, BD-0249, BD-0256 and BD-0263: `| Kill | Subject from | Disposition | Record | Key |`. Each disposition is exactly one of:
  - `judged here`;
  - `cited (BD-xxxx's record)`;
  - `cited if filed`;
  - `subject not yet built (first milestone Mn)`.
- **Edges.** Each "judged here" input whose producer exists by that milestone takes a [qualification] edge. A "cited if filed" input never takes one (OR4-10 (a)).
- **Key names.** The filer's declared keys win. BDX-0007's are `src-mx-003-exit` and `<source-key>-exit`, with the milestone in the front matter; BD-0176, BD-0224 and BD-0249 follow them.
- **KILL-REG-1.** Every exit judges it, and BD-0233.1 adds the M3 audit evaluation. BD-0089 is aligned to match.
- **KILL-GYM-CENSUS.** BD-0176 judges it only if its subject exists at M1.
- **Stale wording.** Remove the "implicit CV-10 exit key" wording from: BD-0005, BD-0068, BD-0125, BD-0168.3, BD-0202.1, BD-0202.2, BD-0202.3, BD-0208.1, BD-0208.2, BD-0215.3, BD-0232, BD-0241, BD-0292, BDX-0007, BDX-0028 and BDX-0029.

## Verbs (BD-0052): no verb is invented

**OR5-11.**

- **Artifact steps.** These become `artifact_step`s over library invocations or output files, unless an existing BD-0052 row answers them:
  - BD-0196 steps 5b and 7 (D-06);
  - BD-0340 steps 4–5;
  - BD-0207 steps 5–6 (NS-7);
  - BD-0029's and BD-0030's mutating `src` steps (OR5-05).
- **Owner-proposed rows** (HYPOTHESIS, OR2-35): register
  - `src.admit --source <SRC-ID> --snapshot <id>`;
  - `study.select --manifest <StudyPlan>`;
  - `decide.propose --car`;
  - the `label.naip` submit, freeze and post-freeze-edit operations, with BD-0316.1 as requester.

  Also confirm `session.renew` (BD-0164).
- **Requester fixes:**
  - `net.query` drops BD-0193.2;
  - the `crew.call` citation names BD-0308;
  - `study.select` lists BD-0383.3.
- **`eval.compare` (D-07).** BD-0052 names the bead that implements the handler. If no bead does, the owner is labelled HYPOTHESIS.
- **Old verb spellings** move to the consolidated names in these beads: BD-0222, BD-0222.4, BD-0305, BDX-0022, BD-0290.3, BD-0361, BD-0361.1, BD-0362, BD-0362.2, BD-0161, BD-0162, BD-0219, BD-0220, BD-0374.3, BD-0245. The same applies to the WP-52 description, but never to its title or acceptance field.

## New beads

**OR5-12.**

- **BD-0203.6** under BD-0203 (WP-40) builds the s.151(1) MRE engine, the §26.4 interswitching rate engine and §26.5's `ScopedDetermination<T>` (plan line 14909). It uses the full ELAB template. BD-0206.2 and BD-0206.3 wait on it, and BD-0277.1's exclusion cites it.
- **One gate child for each sealed family release** that runs behind BD-0330 without its own record, filing its own GATE-GEN-SEAL record and key table as BD-0308.3 and BD-0402.3 do (OR2-31, OR3-06). This covers BD-0291 (`gen:corridor-fallback/v1`), BD-0321, BDX-0013, BDX-0024 (`gen:four-yard-corridor/v1`) and BDX-0025. Releases that are the same family version share one child. Run `br list` first to make sure the child does not already exist.
- **BDX-0006's rerun** stays as its steps 10–15 (P19). No new BDX bead is created.

## Other rulings

**OR5-13.**

- **A-06** stays out (§43.8, WP-54), and **A-04** stays on BD-0366.2. **BD-0003.3**'s read-if-present with no edge is confirmed.
- **Certification (M3-b P-3).** This is an erratum: BD-0092.5's `roster::eligible` enforces certification, and `check::call` takes the eligible-crew result as input. BD-0092.4 and BD-0233.2 follow. In BDX-0010's certification bullet, the step is 18 and the value is `Unqualified { gap: Jurisdiction(Ca) }`.
- **BD-0023.1's renderer sweep (P-20).** `frr-claim` exports the sweep as a test helper. BD-0023.1 runs it over `frr-claim`'s renderers, and BD-0320 and BD-0052 each run it over their own.
- **BD-0222.2's held-out draw** moves into BD-0222.1, so the draw is committed before the fit.
- **BD-0251.2's fixture-to-code mapping** is declared by BD-0251.2 itself, and BD-0261.2 quotes it.
- **BD-0225.6's "code 870".** If neither BDX-0010 nor the plan has it, it becomes a conversion-proposed BDX-0010 row labelled HYPOTHESIS. No RC number is invented.
- **Artifact-step fields (M3-a 5).** A bead may list the required subset `step, object, digest, predicate, verdict` of BD-0048's shape. Record this in CV-15.
- **C-19 is accepted.** BDX-0002 reruns BD-0011's e2e on the shared runner at M0, with `reruns: BD-0011`.
- **Declined:**
  - BD-0238 citing the bundle digest, because citing each child receipt directly is enough (M3-b P-6);
  - the model-inventory receipt (MP-a P-8).
- **Text follow-ups:**
  - **V1–V12:** BD-0299, BD-0230.5, BD-0231.1, BD-0231.4, BD-0239.1 and BD-0366.2.
  - **Names and spellings:**
    - "BD-0005's `GateReceipt`" becomes BD-0320's in the 15 beads that still say it.
    - `SourceBaselineRule` goes into BD-0025, BD-0025.4, BD-0220, BD-0220.2 and BD-0245.1 (E-42).
    - `Rational` goes into BD-0072, BD-0136, BD-0140.1 and BD-0141.
    - BDX-0020 names RC-151.
  - **BD-0012.1's comments:** they name BD-0191.5 and drop `ChargeComponentRef`. BD-0142 line 86 also names BD-0191.5.
  - **`xtask gate-record`'s registrant list in BD-0059** adds BD-0099, BD-0270, BDX-0007 and BD-0294.
  - **Family release record (OR3-06):**
    - BD-0330's filer list names BD-0402.3;
    - BD-0263 cites BD-0402.3's record;
    - BD-0257.4's type-home line is corrected (only `Connector` is BD-0234.5's).
  - **Downstream lists:**
    - BD-0353, BD-0157 and BD-0178 are refreshed;
    - BD-0038's adds BD-0068;
    - BD-0007.2's adds BD-0026.
  - **Notes, counts and event names:**
    - BD-0054's `IdemStore` note is closed;
    - the WP-66 table and BD-0389's step counts are updated (11 → 12, and 10 → 16);
    - BD-0062 and BD-0347 use the same KILL-SUITE-2 event names.
  - **Small additions:**
    - BD-0111.7 cites `InfraProvenance`;
    - BD-0159 gets PO-DET-7 and the `CellFault` → `SlotFault` mapping;
    - the C-05 `TopologyLineage` follow-ups are applied;
    - C-28 is applied in BD-0126.2.
  - **Imports and quote marks:**
    - BD-0126.2, BD-0126.3, BD-0126.4, BD-0200.3, BD-0225.3, BD-0267.2 and BD-0267.3 (M1-b 1 and 7–9);
    - BD-0110, BD-0199.1's `AfeId`, BD-0366.1 and BD-0390 (M1-c P5, P9, P10 and P20).
  - **BDX-0010's `contexts` column** is filled in from the list the round-5 script produces.
  - **Errata citations, low priority:** E-36 and E-12. Also BDX-0027's H1.
