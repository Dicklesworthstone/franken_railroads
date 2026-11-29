# Polish round 4: M1-b

Scope: 79 issues under `"scope": "M1-b"` in `_partition.json` (WP-04, WP-08, WP-22, WP-25, WP-27 and WP-28, plus BD-0111.7).
Actor: `polish-r4-M1-b`. Every mutation ran with `--lock-timeout 30000 --no-auto-flush`. Each description update re-read the issue from the database, then ran `br update --description-file - --if-unchanged <updated_at>`. The update was composed by a read-only checker that refuses a lost epistemic label, a moved or missing heading, or an old text that does not occur exactly once.
After each batch, `br dep cycles` found no cycles and `check_tracker.py . --from-db` reported 0 errors and 0 warnings. The final run covered 1,077 issues.
The final rule-34 check passed. The closures of BD-0331 (255 beads), BD-0332 (257), BD-0328 (53), BD-0329 (55), BD-0330 (105) and BD-0082 (55) hold no WP-07 bead, and none of BD-0036, BD-0305, BD-0161 or BD-0163.

## Counts

| Item | Count |
|---|---|
| Descriptions revised | 36 beads: 26 material, 10 editorial |
| Blocking edges added | 19, all with `{"plan":"polish round 4","purpose":…,"why":…}` metadata |
| Children created | 0 |
| Plan-bead titles or `acceptance_criteria` changed | 0 |
| Child or BDX acceptance fields changed | 0 |
| Label drops dispositioned | 1 (ruled; nothing to restore) |
| Proposals for the operator | 18 |

## Changes by bead

Classes: **M** is material (a defect fixed; a missing contract, test or edge added; or a wrong name, path or code corrected). **E** is editorial only. "Fresh" marks a change found by this round's reading or sweeps, not by a digest row.

### Digest rows, OR4 rulings and OR3 follow-through

| Bead | Tracker | Class | Change and reason |
|---|---|---|---|
| BD-0108.1 | frr-u6r.4.1 | E | OR3 follow-through. The `MowRef` prose is cut to one sentence saying the alias is withdrawn, plus the planted test. HYPOTHESIS 3→2 is ruled by OR2-18. |
| BD-0135.6 | frr-wab.1.6 | M | OR4-03 and C-42: `BaselineRule`, `EndpointVector` and the hazard types are marked quotes of BD-0126.1, and the BDX-0023 record types carry a quote marker. Fresh: declares `ComparisonRangeReceipt` and names BD-0065.1's card types. Adds test 16 (single home) and respells RC-862. Edges to BD-0126.1 and BD-0065.1. |
| BD-0135.3 | frr-wab.1.3 | M | `Signature` is a quote of BD-0012.5. C-41 adds the `InterventionMode` and `ComputeLedger` markers. C-40 declares `ClaimText` and `StudyType` here. `QualificationProgramRef` is assigned to BD-0012.1 (OR4-04). Respells RC-863 and RC-842. Edge to BD-0126.1. Fresh: edge to BD-0135.2 and a dependency line for `RequirementVerdict`. |
| BD-0135.2 | frr-wab.1.2 | M | C-38: `Requirement`, `BoundedWindow`, `Scale`, `ExactComparator`, `LabelledTrace` and `OwnerRule` are marked quotes of BD-0126.1 (no drift found). `RequirementOutcome` and `RequirementVerdict` are declared here. Adds test 11 and respells RC-864 and RC-865. Edge to BD-0126.1. |
| BD-0136 | frr-wab.2 | M | C-39: `ValueSpec`, `TerminalSpec`, `TailRule`, `DecisionErrorBound`, `TerminationKind` and `SuccessorRule` are marked quotes of BD-0126.1, and the block is split into quoted and declared parts. Test 14 widened; respells RC-862. BD-0149 added to the downstream line. Edge to BD-0126.1. |
| BD-0106 | frr-u6r.2 | M | C-37: declares `ActionBody`, `YardPlanAction`, `CarDeskAction` and `TripPlanIssue` from §15.8, and quotes `CrewCallAction` as `frr-crew`'s. Adds a homes paragraph (users BD-0111.1, BD-0113, BD-0126.2 and BD-0126.3; BD-0109 reads only `CrewCallAction` and sits below this bead), test `action_body_single_home`, and a risk for BD-0126.3's drift. Edge to BD-0108.1 (`AuthorityRequest`). Fresh, second edit: `Boundary` and `StopReason` become marked quotes of BD-0112 (see BD-0112), and a dependency bullet records it. |
| BD-0139 | frr-wab.5 | M | C-43: the appender is BD-0227.2, with `filer = "BD-0227.2"` and three `families-task-…` keys. The old text named BD-0227, which did not match BD-0227.2's own text. Updated the test, e2e steps 6 and 8, the PO section and the downstream line. |
| BD-0147 | frr-9t0.1 | E | C-44: cites BD-0209.3's first-run receipt path (OR2-26) and states that this bead neither reads it nor waits for it. |
| BD-0305 | frr-ur0.13 | E | C-45: `net.rail-profile` (MCP `net_rail_profile`) is BD-0052's owner-proposed HYPOTHESIS row. HYPOTHESIS kept. |
| BDX-0022 | frr-ur0.18 | E | C-45: the same change as BD-0305. |
| BDX-0020 | frr-lye.10 | M | C-46: `RecipeBody` is a marked quote of BD-0019.4: `start_events` and `end_events` are `BTreeSet<EventRuleRef>`, plus `containments: Vec<Containment>`. The disjunction HYPOTHESIS is withdrawn (the word is kept) and the risk line updated. |
| BD-0149 | frr-2hg.1 | M | A-05: edge to BD-0140.1. Fresh: edge to BD-0136 and a `DecisionCardRef` quote. Declares the `InformationOption` family (field types in the card). Adds test 18 and respells RC-167. Records risks for `CausalDecisionSpec`, `MonitorSpec` and `ReconciliationLine`. Second edit: `ShadowPrice` is a marked quote of BD-0147.4, with a `kpi_prices` note and a dependency bullet; test 18 and the acceptance item are widened; edge to BD-0147.4. |
| BD-0150 | frr-2hg.2 | M | Fresh: the `InformationOption` block is a marked quote of BD-0149, which needs it first, plus an acceptance item. |
| BD-0069 | frr-lye.6 | M | OR4-03: `FixtureGateUse` is BD-0019.4's test-fixture mirror, and `GateUseDecision` and `GuaranteeKind` are quotes. Adds test 17 (conformance) and respells RC-845 and RC-862. Fresh, second edit: dependency line 125 no longer says "copies field for field". The mirror shares `use_spec`, `request_subject`, `selected` and the six `Verdict` variants, omits `linkage`, and adds `decision`, `committed_at` and `visible_to`. |
| BD-0147.3 | frr-9t0.1.3 | M | OR4-05: `FamilyBasis` becomes `AccountFamilyBasis`, and `AccountFamily.basis` takes it. Adds test 13. |
| BD-0070 | frr-lye.7 | M | A-02: asserts RC-250, RC-251 and RC-862, so it gets an edge to BDX-0010 and a dependency bullet. Five respellings, and the RC-845 line cites the plan's 8xx row. |
| BD-0111.6 | frr-u6r.7.6 | M | A-02: step 3 asserts RC-540. Dependency bullet and edge to BDX-0010. |
| BD-0147.4 | frr-9t0.1.4 | M | A-02: asserts RC-257 (two respellings), with a BDX-0010 bullet and edge. Fresh: declares `ShadowPrice` (§24.3's shape). `price_list` produces it here, and frr-ledger cannot import frr-decide. Adds a DESIGN paragraph, test 12 `shadow_price_single_home` and an acceptance item (tests 1–12). Notes that `KpiId` has no home. |
| BD-0075 | frr-ur0.8 | M | C-116: e2e `artifact_step`s use BD-0048's shape. The Cab-only fields are null, and asserted codes move into `predicate`. |
| BD-0076 | frr-ur0.9 | M | C-116: same; the `claim_type` consistency check moves into step 3's predicate. |
| BD-0077 | frr-ur0.10 | M | C-116: same. |
| BDX-0004 | frr-ur0.16 | M | C-116: same; RC-162 moves from `object` into the predicate. |
| BD-0078 | frr-ur0.11 | M | C-116: same. |
| BD-0078.2 | frr-ur0.11.2 | E | C-116: same, in the inherited-step notes. |
| BD-0138.3 | frr-wab.4.3 | E | C-116: the code moves into the predicate, and `duration_ms` and `alloc` are allowed. |
| BD-0112 | frr-u6r.8 | M | C-116: cab fields and artifact fields are split, and `artifact_digest` is added. Fresh: step 3 logged the section list in `flags`; it is now a state assertion (PO-CAB-1). Fresh, second edit: declares `Boundary` and `StopReason` (§15.4.4). `snapshot(w, at: &Boundary)` needs them, and BD-0106, which returns them from `run_until`, depends on this bead (BD-0106 → BD-0112). Adds an acceptance item, a dependency bullet and an edge to BD-0105 (`Frontier`). |

### Fresh reading

| Bead | Tracker | Class | Change and reason |
|---|---|---|---|
| BD-0111.1 | frr-u6r.7.1 | M | Owns trip-plan actuation (§16.7): adds test `trip_plan_issue_actuation`, an acceptance item, a BD-0106 dependency bullet and an edge, and 26 respellings of RC-540 and RC-541. Second edit: a "Refusal type" bullet declares `LoadRefusal` in `frr-kernel::load` (HYPOTHESIS name). BD-0111.7 imports it, and the round-3 edge BD-0111.7 → BD-0111.1 cited it while the producer did not declare it. |
| BD-0111.7 | frr-u6r.7.7 | E | Respells RC-541 and RC-540 in the check order. The `LoadRefusal` note now says BD-0111.1 declares it. |
| BD-0147.2 | frr-9t0.1.2 | M | Test 2's roll-forward identity now matches the design (`opening + recognized − cash_applied − Σ non_cash = closing`); respells RC-257. Second edit: `PolicySet`, `PolicyKind`, `StatementLine`, `PolicyVersion` and `LineCode` are marked quotes of BD-0147.1 and are re-exported. The dependency line records this. |
| BD-0147.1 | frr-9t0.1.1 | M | `PricingContext.policy` and `PricingGap.blocks` carried `PolicySet` and `StatementLine`, which BD-0147.2 declared, and BD-0147.2 depends on this bead. The five types are now declared here (§23.4.2 shapes, DESIGN; placement in `frr_ledger::truth`, HYPOTHESIS), with test 17 `policy_types_single_home` and an acceptance item (tests 1–17). |
| BD-0340 | frr-9t0.4 | M | Adds a direct dependency on BD-0147.1 and an edge. New OPEN risk: e2e steps 4–5 use `frr ledger project`, whose `ProjectedStatements` has no value block, so they cannot pass as written (proposal 13). |
| BD-0341 | frr-2hg.6 | M | Projection kind `full` becomes `full-trace` (the vocabulary). Adds a BD-0136 dependency bullet and an edge. |
| BD-0079 | frr-ur0.12 | M | GATE-NET-BUILD's receipts cite BD-0075's run manifests, and GATE-NET-LIN's receipts cite BD-0038's resolver report. Both were reached only through BD-0078 and BDX-0004. Adds direct [qualification] edges and dependency bullets (CV-13). |
| BD-0109 | frr-u6r.5 | E | BD-0109 sits below BD-0106 (BD-0106 → BD-0112 → BD-0110 → BD-0109), yet its text named `ActionBody::CrewCall`, `NotApplied` and `TruthStop`. It now says it reads only the `CrewCallAction` payload and imports nothing from BD-0106. The truth stop is raised by BD-0106's evaluation of the termination predicates. |
| WP-28 | frr-2hg | E | Corrects "a direct [contract] edge only on BD-0341" for BD-0344: BD-0149 has one too. Lists the cross-WP type imports that the child edges carry, with no epic edge (OR4-10). Names `InformationOption`'s home. Respells RC-167, RC-271 and RC-272. |
| WP-27 | frr-9t0 | E | Names `ShadowPrice`'s home (BD-0147.4) and BD-0149's child edge, with no epic edge (OR4-10). Respells RC-257. |

## Edges added (19)

| Dependent | Producer | Purpose | Why (short) |
|---|---|---|---|
| BD-0135.6 frr-wab.1.6 | BD-0126.1 frr-93e.1.1 | contract | quotes the hazard card types (C-42) |
| BD-0135.6 frr-wab.1.6 | BD-0065.1 frr-x0j.1.1 | contract | names BD-0065.1's card types |
| BD-0135.3 frr-wab.1.3 | BD-0126.1 frr-93e.1.1 | contract | `ComputeLedger` and task types |
| BD-0135.3 frr-wab.1.3 | BD-0135.2 frr-wab.1.2 | contract | `Verdict.requirements: RequirementVerdict` |
| BD-0135.2 frr-wab.1.2 | BD-0126.1 frr-93e.1.1 | contract | requirement types (C-38) |
| BD-0136 frr-wab.2 | BD-0126.1 frr-93e.1.1 | contract | value and terminal specs (C-39) |
| BD-0149 frr-2hg.1 | BD-0140.1 frr-om2.1.1 | contract | `DecisionCostLevel` (A-05) |
| BD-0149 frr-2hg.1 | BD-0136 frr-wab.2 | contract | `PairedAmounts`, `DiagnosticStatus` |
| BD-0149 frr-2hg.1 | BD-0147.4 frr-9t0.1.4 | contract | `ShadowPrice` in `kpi_prices` |
| BD-0106 frr-u6r.2 | BD-0108.1 frr-u6r.4.1 | contract | `AuthorityRequest` in `ActionBody::Movement` (C-37) |
| BD-0111.1 frr-u6r.7.1 | BD-0106 frr-u6r.2 | contract | `TripPlanIssue` adoption |
| BD-0070 frr-lye.7 | BDX-0010 frr-877.15 | contract | asserts RC-250, RC-251 and RC-862 (A-02) |
| BD-0111.6 frr-u6r.7.6 | BDX-0010 frr-877.15 | contract | asserts RC-540 (A-02) |
| BD-0147.4 frr-9t0.1.4 | BDX-0010 frr-877.15 | contract | asserts RC-257 (A-02) |
| BD-0340 frr-9t0.4 | BD-0147.1 frr-9t0.1.1 | contract | PO-FA-12/13 fixtures call `ValueBasis`, `eligible_cash_value`, `ReceivableStatus`, `unresolved_rights` directly |
| BD-0341 frr-2hg.6 | BD-0136 frr-wab.2 | contract | `PairedAmounts`, `TerminalValueReceipt` |
| BD-0079 frr-ur0.12 | BD-0075 frr-ur0.8 | qualification | GATE-NET-BUILD receipts cite the T-NET-9 run manifests |
| BD-0079 frr-ur0.12 | BD-0038 frr-ur0.3 | qualification | GATE-NET-LIN receipts cite the resolver report |
| BD-0112 frr-u6r.8 | BD-0105 frr-u6r.1 | contract | `Boundary.frontier: Frontier` and the frontier section |

Every edge passed `q.py check` before it was added: no cycle, milestone order held (M0/M1 producers only), and no rule-34 hit. No dated filer is involved, so rules 13 and 23 are not triggered. No edge goes to a foundation declarer that is already reached, or to an epic (OR4-09, OR4-10).

## Label drops

- **BDX-0023 (frr-u6r.19), HYPOTHESIS 13→12: ruled.** Round 1 (s1→s2) replaced the sentence "That refusal is a code to be registered … by BD-0014's process (HYPOTHESIS; CV-6)" with BDX-0010's conversion-proposed codes 540 and 541 (CX-x3-88). Nothing was lost, so nothing is restored.
- In every description this round revised, the checker confirmed that no epistemic-label count fell.

## Hand-off audit of round-3 edges (27 unique)

All 27 pass milestone order and rule 34, and none involves a dated filer. Each cited name was verified in its producer. Two findings:
- BD-0111.7 → BD-0111.1 cited `LoadRefusal`, which the producer did not declare. Fixed: BD-0111.1 now declares it.
- BD-0069 → BD-0320's `why` still says "copies … field for field". The bead text is fixed; the metadata needs operator action (proposal 12).

## Proposals for the operator

1. **M1-a.** BD-0126.3 and BD-0126.2 should import `ActionBody` and `TripPlanIssue` from BD-0106; their copies drifted (`relief_of: Option<TrainId>`, `car: CarId`). BD-0126.4's §15.4.4 quote should name BD-0112 as the declarer of `Boundary` and `StopReason`.
2. **M1-d and M1-c.** `CrewCallAction` has no code declarer (BD-0092.4 or BD-0092.1?), and neither has `TrackTimeWindow` (BD-0103?).
3. `ResolvedCheck`: BD-0019.4 (M0) returns it from `EvidenceRead::resolve_check`, but BD-0069 above it declares it. Proposal: BD-0019.4 declares it (same crate, `frr-claim`), and BD-0069 and BD-0319 quote it. This runs against OR4-03's "stays in BD-0069", so BD-0069's text is unchanged on this point.
4. `CausalDecisionSpec`: BD-0149's card holds `Option<CausalDecisionSpec>`, but BD-0368 (M2) and BD-0376 (M4) declare it. Proposal: BD-0149 declares it, and the others import it.
5. `MonitorSpec`: the card holds `Vec<MonitorSpec>`, and only M6 `frr-authz` beads declare it. It needs a `frr-core` or `frr-decide` home.
6. `ReconciliationLine`: BD-0149's §24.3 four-field shape conflicts with BD-0140.1's §22.4.4 five-figure line. Proposal: BD-0140.1 declares it and BD-0149 quotes it, after a shape ruling (possibly a plan erratum).
7. **M2-b.** BD-0200.3 should quote `InformationOption` and `VoiStatus` from BD-0149, not BD-0150.
8. **M3-a.** BD-0225.3 and BD-0267.3 should import `ClaimText` and `StudyType` from BD-0135.3.
9. BD-0267.2 should import `ComparisonRangeReceipt` from BD-0135.6, and BD-0065.1's storage list should exclude it.
10. `KpiId` (used by frr-ledger and frr-decide) has no home. Under OR4-04 it belongs in BD-0012.1's `frr-core::key`.
11. Confirm `ShadowPrice`'s home in BD-0147.4. The plan sketches it in §24.3, but frr-ledger cannot import frr-decide.
12. The BD-0069 → BD-0320 edge's `why` is stale ("copies field for field"). Re-adding it with corrected metadata needs a dep remove, which this round may not run.
13. BD-0340's e2e steps 4–5 need a verb that renders a labelled value block. `frr ledger project` returns `ProjectedStatements`, which has none.
14. **frr-kernel in-crate inversions (BD-0105).** `Event.kind: EventKind` uses BD-0107's enum, and `Effects.usage: UsageEvent` uses BD-0110's type. Both of those beads sit above BD-0105. Choose between moving the declarations down (the `EventKind` payload variants name leaf crates) and ruling how a kernel bead may name a type that a later kernel bead declares.
15. **`Verdict` name collision.** BD-0135.3's arena `Verdict` struct (§28.7) and BD-0320's gate `Verdict` enum (§40.2) share a name. §2046's type-definition lint rejects a second definition. By OR4-05's pattern, one of them is renamed (for example `GateVerdict`).
16. **Plan-level duplicate sketches.** The plan has 16 type names with two `struct`/`enum` sketches. OR4-05 rules `BaselineRule` and `FamilyBasis`. In this scope's reach: `ExposureBasis` (BDX-0023 §15.18 against BD-0122; `PLAN_ERRATA_R7C.md` lists it as open via `_notes_x2`) and `VisibilityBasis` (BD-0108.2 against BD-0020 and BD-0025; plan lines 2888 and 6387). The others are `AsOf`, `AxisValue`, `DisclosureRule`, `HoldoutManifest`, `Role`, `RoleBinding`, `ScenarioEpoch`, `ScreenResult`, `Step`, `Support`, `Tick` and `Timed`. Some of these, such as `Tick`, may restate one type rather than collide.
17. BD-0109 → BD-0106 would close a cycle. BD-0109 now imports nothing from BD-0106. This is a note only; no edge is wanted.
18. `DpRef` (in `Boundary.open_dps`) has no declarer in any bead.

## Rule slips

- Early in the session, an empty heredoc was piped to `python3 -I`. No file was written, but the rule bans heredocs.
- Once, `up.sh` was given a relative edit-file path. `set -e` stopped it before `br update` ran, so the tracker was untouched.
- No other slips. All file writes used Write or Edit, inside scratch or to this log. Nothing was deleted, nothing was downloaded, no header was spoofed, and no br close, delete, dep remove, status change or sync was run.

## Round size and steady-state signal

- Self-assessed round size: 36 descriptions and 19 edges. This is a medium-large round.
- **(a) material: 26.** BD-0135.6, BD-0135.3, BD-0135.2, BD-0136, BD-0106, BD-0139, BDX-0020, BD-0149, BD-0150, BD-0069, BD-0147.3, BD-0070, BD-0111.6, BD-0147.4, BD-0075, BD-0076, BD-0077, BDX-0004, BD-0078, BD-0112, BD-0111.1, BD-0147.2, BD-0147.1, BD-0340, BD-0341, BD-0079.
- **(b) editorial: 10.** BD-0108.1, BD-0147, BD-0305, BDX-0022, BD-0078.2, BD-0138.3, BD-0111.7, BD-0109, WP-28, WP-27.
- **(c) read in full and unchanged: 4.** BD-0148, BD-0151, BD-0338 and BD-0152. The GB-DEC-1 EVSI rows, the staged pair 2.3/0/−1.2 and the GATE-FA-7 known answer were re-derived.
- **Not read in full: 39 beads.** BD-0071, BD-0078.1, BD-0078.3, BD-0078.4, BD-0105, BD-0107, BD-0108, BD-0108.2, BD-0108.3, BD-0110, BD-0111, BD-0111.2 to BD-0111.5, BD-0113 to BD-0121, BD-0135, BD-0135.1, BD-0135.4, BD-0135.5, BD-0137, BD-0138, BD-0138.1, BD-0138.2, BD-0301, BD-0334, BD-0343, BD-0349, BDX-0023, WP-22 and WP-25. They were covered only by whole-scope mechanical sweeps:
  - producer lines against edges;
  - RC numbers against the plan and BDX-0010's ranges, all of which resolved;
  - `artifact_step` shape;
  - duplicate type declarations;
  - users of a declared type that do not reach its declarer.
- **Of (a), 13 came from fresh reading or sweeps:** BD-0149, BD-0150, BD-0135.6, BD-0069, BD-0111.1, BD-0135.3, BD-0147.4, BD-0340, BD-0341, BD-0112, BD-0147.2, BD-0147.1 and BD-0079.
- **Judgment: a fifth round is warranted, and smaller.** Fresh reading still finds material defects at about one per two beads read, mostly declarer-direction (CV-14) and direct-use (CV-13) gaps. Its focus should be:
  - the 39 beads not read in full here;
  - the M1-a and M3 importer sides of proposals 1, 7, 8 and 9;
  - the frr-kernel ordering question (proposal 14).
