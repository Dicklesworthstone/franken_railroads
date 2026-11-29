# Round 2 integration log: I3 (§15–§20)

Integrator I3, 2026-11-27. Review integrated: `planning/rounds/R2_review_C.md` (GPT-family, slice C, items 1–14).
Files edited in place, and only these: `planning/drafts/D5_trainsheet_tripplan_hump_crew.md` (§§15–17, §20) and
`planning/drafts/D6_sectiongang_railmill.md` (§§18–19). No section and no file was deleted. Wherever a change replaces
round-1 wording, that wording is quoted or summarized next to the new text ("Round 1 …"), so nothing is lost.

Binding context read: PLAN_SPINE (§8 crate map), B8, MOR_FOLD_IN (MF-1…MF-18), INTEGRATION_DECISIONS (ID-1…ID-57),
my R1 log (`R1_integration_I3.md`), `R1_validation_fresh_eyes.md` and `VALIDATION_round1.md`. I also read these as
read-only references: D2 §7.2, D3 §12.6 and App. J, D7 §23, D8 §27.6 and §27.8, and D8 §28.3.

**Counts: 9 wholeheartedly agree, 5 somewhat agree, 0 disagree.**

## 1. Review items in scope

| Review | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| C | 1. Make the pure crate graph buildable | Somewhat agree | **D5:** §15.3 crate-map row (ID-57 wording); new "Shared value types and their owners" table, leaf step contract and naming convention; §15.4.2 code (`EntityKey`, `EntityKind`, `Phase`, `EventKey` under `frr-core::key`; `ArenaHandle` private in `frr-kernel`); §15.5 `EventView`/`EventTxn` private, purity bullets (ID-57, schema compilation witness); §16.4 "Why split" rewritten as history plus ID-57; §16.5 `frr-plan-solve::decomp`/`dispatch`; §16.8 `CarPhase` in `frr-kernel::entity`, with `CarPhaseKind`/`WaitCause`/`PlacementKind` in `frr-core::service`; §17.4 `frr_yard::step` leaf contract (`CarView`, `YardOutputs`, `YardFault`); PO-KERN-2; drafter notes 4 and 12 plus the crate-map items. **D6:** §18.4 `evaluated_through` comment. | The defect is real: `DrawKey` in `frr-core::rng` contains a key declared in `frr-kernel`, and Section Gang and Hump would import kernel types the kernel itself depends on. I adopted the root placement. Three things differ from the review. (a) It cites "ID-52" for the package split; since the split of ID-52, that ruling is ID-57. (b) The new modules are named `frr-core::key` and `frr-core::service`: additions under spine §8's `frr-core` row, like ID-31's `frr-core::rng`, not reversals. (c) `ArenaHandle` stays defined, as private kernel storage. `ConsistRevision`, `PlacementNotice` and `ConstructiveCause` also go to the root modules (fresh-eyes fix 3), so `frr-yard` can name them. |
| C | 2. Check the actual crew record independently of the guard | Wholeheartedly agree | **D5:** §15.9 step 4 rewritten (factual journal goes to an independent verifier); §20.5 `verify(journal: ActivityJournalView<'_>, …)` with `ActivityJournalView`/`OpenActivity` (round-1 signature kept in a comment), step-3 bullets (independent classification, narrowed RC-524, three outcomes, sealed comparison); new `ActivityKind` enum (factual activities only); PO-CREW-1 and PO-CREW-8 rewritten with round-1 text kept; T-KERN-14 (disruption before and after the grant, shared-misclassification mutation); PO-KERN-18 (admission defect when the disqualifying facts were in the prefix). | Round 1 required every kernel log to pass and also declared that a late disruption produces a recorded violation; those two requirements contradict each other. Both paths consumed one projected `DutyLog`, so a shared misclassification was invisible to both. |
| C | 3. Check operating plans as executable resource schedules | Wholeheartedly agree | **D5:** §16.4 `OperatingPlan { body, certificate }`, `OperatingPlanBody`, `PlanVersionRef`, `ActivationPolicy`, dated `ServiceRun`/`RunOccurrence`/`AmbiguityRule`/`ServiceDate`/`Contingency`, `ServicePromise.carrier/scope`, `PromiseScope`/`HandoffPoint`, `TripLeg.run`; §16.6 "Dated resource occupancy" row, why-not-per-service, dated execution witness, resource-claim sweep (`ResourceClaim`, `ClaimSource`, `ClaimConflict`); §16.7 cutover check; PO-PLAN-1 and PO-PLAN-8 cutover-union fixture. | Per-service checks pass a plan in which two overlapping runs share one engine, and the cutover union (survivors plus new occurrences) is where this shows. A half-open endpoint sweep over touched resources is cheap. |
| C | 4. Commit yard batches when cars become usable | Wholeheartedly agree | **D5:** §17.4 `SubcutDone`, event-granularity rule rewritten (subcuts, fast path, HYPOTHESIS with round-1 text kept), `SubcutBatch`; §16.8 `CarTransition.committed_by`; PO-YARD-2 subcut extension; A-YARD-3 amended (round-1 text kept); §17.3 `YardJobState.batch`. | Single-completion stamping fabricates a missed cutoff, and backdating the trace fakes availability. TA-4 passes either error. The fix keeps the fast path wherever intermediate completion is immaterial. |
| C | 5. Bind brake-test evidence to the departing consist | Wholeheartedly agree | **D5:** §17.4 `AirTestDone { tested, result }`, `TrainReady { checked, release }`; brake-readiness DESIGN, verified FACT sources, fixture and §28.3 receipts paragraph; `ConsistRevision` (`frr-core::key`), `BrakeTestRecord`, `TestedScope`, `TestResult`, `BrakeTestKind`, `BrakeReadiness`, `Discharge`. | Verified: 49 CFR §§232.205, 232.209 and 232.211 (LII); Transport Canada brake rules Part II §§11–15, including §12.9 at an interchange or Canada entry; NOM-005-ARTF-2023 §§2.5–2.8. A bare completion boolean cannot survive a consist change. |
| C | 6. EP 787 from reportable events; one physical car state | Wholeheartedly agree | **D5:** §16.8 `ConstructivelyPlaced` phase removed from the enum (kept as a history comment), `PlacementNotice` and `ConstructiveCause` added, "one physical state" DESIGN, diagram note moved below the diagram, `BadOrder.at`; §16.9 handoff lineage; §17.2 EP 787 row; §17.4 `Spot` without kind, `PlacementNoticeIssued`, `InterchangeOffered.attempt`; §17.6 constructive-placement bullet; §17.8 KPI rows, codified FACT, scoping DESIGN, cohort rows and R2 fixture; OPEN-YARD-3 and OPEN-PLAN-3 narrowed. | Verified: the codified 49 CFR §§1251.1–1251.2 text via govinfo, which the review relies on. A car under a constructive notice still occupies a yard track, so a mutually exclusive phase misleads the capacity and dwell reducers. |
| C | 7. Correct the US rail-inspection reducer; continuous-test follow-up | Somewhat agree | **D6:** §18.5 §213.237 FACT (a), (b), (d), (e) corrected, with round-1 text kept; reducer steps 4 and 5 amended; new §213.240 FACT; continuous-test branch DESIGN; PO-MOW-1 fixture extension; PO-MOW-1 row extended; drafter notes. | Verified on LII: the two-year response is (d)(1) and (e) is marking; the relay exclusion applies to failures on later-relayed rail; and FRA's 30-day written determination plus the owner's written notice to FRA and affected employees. §213.240 (e)(1)–(e)(6) verified. **Departures:** the "existing designation stays in effect" sentence is kept, and the unverified annual §213.240 report is written as "any records or reports the pinned rule requires". |
| C | 8. Distinct Canadian and Mexican track-inspection paths | Somewhat agree | **D6:** §18.5 shared-ledger DESIGN (round-1 sentence kept); FACT/DESIGN Canada (SRC-CA-019 §5.2 matrix, maximum days, calendar-year and winter counts, §5.2.1, §§5.3–5.5, §5.8, §9) with a winter fixture; FACT/HYPOTHESIS/DESIGN Mexico (SRC-MX-010 §1.2 scope and §§3.1.1–3.1.2 pointers, verified; chapter 5 = class 6, verified; Table 9 and §4.2 HYPOTHESIS) with a special-inspection fixture; OPEN-MOW-3 narrowed; PO-MOW-1 row. | The Canadian text was verified on the TC Subpart F page. The SIDOF text of NOM-003 stopped before §4, so Table 9 and §4.2 stay HYPOTHESIS, attributed to the review. Effective dates come from the App. J registry entries and were not re-verified. |
| C | 9. Canadian crew clocks and accommodation | Somewhat agree | **D5:** §20.4 `RollingCap { window: WindowBasis }`, `RestByLocation` (adds `remote_home_accommodation`, `starts_at: RestStart`), `ResetBreak` (night window, `within_days`), `WindowBasis`/`DayAnchor`/`RestStart`; new FACT (s.3.1, 8.1–8.4, 9.1–9.3, 10.1) and FACT (application document); DESIGN for named bases and inputs, DESIGN for history; T-KERN-14 Canadian fixture; sources; OPEN-CREW-2 narrowed. Round-1 bullets kept. | Verified against the TC Rules and the application document: prior 6 or 27 days plus the current duty period; the limit is not reset by the reset break; Q8.4 starts rest when a room becomes available. **Corrections:** the review's "remote home terminal" is s.8.2's "home terminal located at a remote worksite"; Q8.4 is cited to the application document, not the rules; the s.9.3 emergency limits include 112 h in 14 days. |
| C | 10. Encode timetable dependencies by period lag | Wholeheartedly agree | **D5:** §15.14 bullets (why lags, source graph, normalization, two receipts, TA-3 lag fixture); `PrecedenceArc`, `PeriodicGraph`, `normalize()`, `ArcWitness` (existing CSR, `CycleMean`, `max_cycle_mean`, `propagate` kept); GB-KERN-2 rewritten as a circuit ratio (52 h over lag 2 = 26 h, infeasible against 24 h by about 2 h per period; lag 3 = 52/3 h); TA-3, T-KERN-6, PO-KERN-17. | Arithmetic checked: λ = Σ elapsed / Σ lag. With a bare one-lag recurrence, the round-1 fleet-sizing example could not be expressed. |
| C | 11. Prove D0 on committed state and outcomes | Wholeheartedly agree | **D5:** §15.5 `World.witness: D0WitnessCuts`, the "state and outcome witnesses" bullet, `D0WitnessCuts`/`ProofCut`/`RecordFamily` (registry `registries/d0_record_families.toml`); trace comment keeps the 4,096-commit checkpoint detail; §15.12 D0 gate (trace, state and output digests) plus mutation (iv); T-KERN-4. | Without a state or outcome witness, a missed custody, fuel or duty write leaves the keys and payloads unchanged. Proof cuts bound the cost under MF-5. |
| C | 12. Typed, reference-event timing bounds | Somewhat agree | **D5:** §15.13 `ExpectedDurationMs`, `RunTimeRow`, `MovementMilestone`, `UnitRole`, `EnforcedTimingBound { MinSeparation, MaxDuration }`, `BoundUse`; `RunTimeTable` with sparse `bounds: Vec<(TableKey, BoundUse, EnforcedTimingBound)>`; the round-1 tuple kept in a comment; three quantization bullets (reference events, following move, PO-MICRO-3 delayed-entry fixture); PO-MICRO-3. | Adopted the typed milestones and directions. **Departure:** the review put `bounds: Vec<…>` inside every row. I keep the bounds in one sparse table keyed by `TableKey`, because most rows carry no enforced bound, and the per-row vector would multiply table size and digest work. |
| C | 13. Whole-cell evidence for hard decisions | Wholeheartedly agree | **D6:** §19.5 `SurfaceError.interpolation: InterpolationEvidence` (`SampledError` / `CertifiedEnclosure`, `EnclosureMethod`), with the round-1 type in a comment; whole-cell DESIGN; PO-MAT-6 potency extension. | Probes alone cannot certify a hard comparison, and an uncertainty set can cross a validity hole while its nominal point is supported. The existing error decomposition is kept. |
| C | 14. R335V specimen-level acquisition path | Wholeheartedly agree | **D6:** §19.6 step 2 FACT (data on request; Table 3 specimens 1 and 3 at R = 0.1, 2 and 4 at R = 0.5; R350HT curves from ref. [23]; CC BY repository copy); same-ratio parallel-path DESIGN; held-out scope DESIGN; round-1 HYPOTHESIS bullet kept as history; OPEN-MAT-7 narrowed. | Verified from the TU Delft author copy (pdftotext, local scratchpad). It converts R1's HYPOTHESIS to FACT. Each holdout is still one coupon, and that limit is stated. |

## 2. Proposed changes to binding decisions (for the operator)

None of the adopted items reverses a binding decision. Notes for the operator:
- **ID-57, not ID-52.** R2 review C item 1 cites "ID-52" for the package split. This round's text cites ID-57 for the split and ID-52 for the limbo reading. §15.3, §15.5, §16.4, §16.5 and the drafter notes no longer call the split "proposed". The round-1 feature layout is kept only as history.
- **New `frr-core` modules (addition, not a reversal).** `frr-core::key` (`EntityKey`, `EntityKind`, `Phase`, `EventKey`, `ConsistRevision`) and `frr-core::service` (`CarPhaseKind`, `WaitCause`, `PlacementKind`, `PlacementNotice`, `ConstructiveCause`) sit under spine §8's `frr-core` row, as ID-31 added `frr-core::rng`. ID-47 still holds: the kernel alone mints keys and consist revisions and assigns event order. D9 §35.2 should register both modules.
- **Kernel truth-stop state (addition).** §15.4.4 now defines the state that D8 §27.6 rule 4 relies on (see §5 below). It adds kernel API (`close_held`, `RunState`, `ActuationOutcome::HeldAtStop`). No ruling is affected.

## 3. Could not verify

- NOM-003-ARTF-2023 §4 Table 9, §4.2 and §5.16: the SIDOF text read (about 60 k characters) stopped before §4, and `www.dof.gob.mx` failed its certificate check. They are labelled HYPOTHESIS and attributed to the review.
- Effective dates of TC Subpart F (2023-05-31), NOM-003 (2024-11-20) and NOM-005: these come from the App. J registry. The TC page read states no effective date.
- 49 CFR Part 1251: read via govinfo; I did not compare the eCFR rendering.
- 49 CFR §232.207 (Class IA): not read. The US Class IA branch is not claimed; the Mexican Clase IA is cited to NOM-005 §2.6.
- An annual report under §213.240, as the review implies: not found in the text read, so not adopted.
- Schotsman et al.: actual trace availability, the rights grant and common measurement support remain open (OPEN-MAT-7). Only the on-request statement and Table 3 are verified.
- TC application document Q8.4: read on the TC page. It is an interpretation source, registered separately from the rules.
- No site refused access in a way that needed a workaround. I used no spoofed headers and downloaded no archives.

## 4. Validation items

From `R1_validation_fresh_eyes.md`, §1.5 (WP-19 Hump), §1.7 and the ranked fixes that target D5 or D6:

| Item | Fix (D5 unless stated) |
|---|---|
| §1.5 #1 crate boundary contradiction | §15.3 shared-types table; `frr-core::key`/`service`; private `EventView`/`EventTxn`; `frr_yard::step` leaf contract; `CarPhase` in `frr-kernel::entity`; schema compilation witness (PO-KERN-2, BD-0095) |
| §1.5 #2 undefined types | §17.3 `YardState`, `TrackRole`, `ServerRole`, `CutTimeTable`, `TerminalComplexId`, `CutId`, `TrackState`, `QueueItem`, `ServerState`, `YardJobState`; §16.4 `ServiceRun` and the dated-run types; §17.6 `ShiftSpec`; §17.4 `YardFault`, `TestedScope`, `TestResult`; §16.8 `ConstructiveCause`; §20.5 `ActivityKind`; §15.4.4 `StopRule`. The naming convention for opaque `*Id`/`*Ref`/`*Digest` handles is stated in §15.3 |
| §1.5 #3 PO-YARD-2 needs the later kernel WP | §17.4 "Where it runs": the yard half runs against a stub reservation interface; the full race runs with FX-KERN-8 |
| §1.5 #4 and fix 10, hump scope | §15.4.2 phase-5 row and §17.4 "Phase-5 scope" list (arrive, inspect, classify, pull and assemble, brake test and depart, local service, interchange). **For I6:** BD-0100 beads should cover this list |
| §1.5 #5 and fix 5, margin and steady window | §15.15 TA-4 (|ΔWq| ≤ max(5 %, 2 min), |ΔP(wait)| ≤ 0.02; TOST with 95 % intervals; ≥ 200 replications; valid only if the one-fewer-server effect is ≥ 2× the margin; TARGET) and the "Steady window" block (warm-up max(48 h, 20 mean sojourns), length max(7 d, 50 sojourns), inventory drift ≤ max(2 cars, 2 %)); PO-YARD-3 and TA-6 refer to it |
| §1.5 #6 PO-YARD-5 ambiguity | PO-YARD-5 names the compared quantities (Wq and P(wait)), c = parallel servers of the stage under test, the margin, and the reference owner `frr-harness::tier` (§39) |
| §1.5 #7 and fix 3, `EvidenceColour` collision | §17.3 `YardSpec.basis: YardDataBasis` plus `colour: EvidenceColour` (Gauge §7.2); §20.3 `CrewDistrict.basis: CrewDataBasis` plus `colour`; the AuthorityUnit, StreamSpec and PlanCertificate comments now cite Gauge §7.2 |
| §1.5 #8 and fix 7, §17.7 dangling pointer | §15.6 yard-limits row (the throat is modeled as RouteLock conflict sets, and lead conflicts are `LeadSpec.conflicts`); new §17.7 "Throat and lead contention" paragraph |
| §1.5 #9 unnamed fixtures | §17.3 `fx-flat-1` (Shortline-1's yard) and `fx-hump-1` specified; GATE-YARD-1 names both |
| Fix 6(a), `Fuel` key | §15.18 `UsageEvent::Fuel { loco: EntityKey, train: Option<EntityKey>, ml, pad }`. The kernel key is the **locomotive**, which owns the fuel state; `train` is the attribution. Paymaster's train-keyed `TypedEvent::Fuel` is a grouping over `train`. **For I4:** match this key |
| Fix 7, stale text | ID-57 wording in §15.3, §15.5, §16.4, §16.5 and drafter notes 4 and 12; PO-MONEY-1 → PO-ECON-1 (§16.9, "was" note kept); round-0 drafter note on "solvers behind a feature" marked as history. The glossary limbo reading (D10b) is outside my files |
| §1.7 #2 and fix 3, types named but not defined | As in #2; the open `YardFault` sketch was closed |
| Fix 2 (ID-52 split) | The drafter notes now record ID-52 (limbo) and ID-57 (package split); the US-C1 heading cites ID-52 |

From `VALIDATION_round1.md`:
- **KILL-PHYS-GYM multiple definitions (§14, §18, §19):** D6 §19.11's row is now a cross-reference. Its per-link consequence was moved into the single §18.11 registration, so nothing is lost. The §14 definition is outside my files.
- **ID-40 "reconcil*" check:** D6 PO-MOW-4, GATE-MOW-3 and the §18 CF-06 paragraph, and D5 PO-CREW-9, all use the word for bookkeeping agreement (totals against Paymaster, pay against duty intervals). ID-40 permits that use, so they stay. No D5 or D6 text calls agreement with public data "reconciliation".

## 5. I5 companion edits (D8 round 2)

1. **`DispatcherView` home.** The D5 §15.7 `AuthorityView` comment now says `DispatcherView` is implemented in `frr-gym`, over the recipient's `BeliefCut` (D8 §27.8, §35.2); round 1 said "frr-belief". A new "Crate edges" paragraph states three things. `AuthorityView`, `legal_set` and `TruthView` live in `frr-kernel::legal`. `frr-gym` depends on both `frr-kernel` and `frr-belief`. `frr-belief` has no kernel edge. No other §15 text depended on the old placement (checked: no other `frr-belief` reference in D5).
2. **Truth-stopped state.** §15 did not define it, so §15.4.4 now does.
   - New code: `StopRule` (with `termination` predicates), `RunState`, `TruthStop`, `HeldEffect`, `HeldDisposition`, `HeldSummary`, `World::close_held`, and §15.8 `ActuationOutcome::HeldAtStop`.
   - Semantics:
     - The predicate is checked after every commit, and the stop is recorded inside that atomic commit.
     - No later event executes. The frozen queue, including scheduled deliveries, is retained for D8's closure projection.
     - `run_until` returns `Ended { terminated: true }`.
     - `submit` holds actions with the same ticket shape on both twins, and the stop is never a refusal reason.
     - `close_held` cancels each held effect once.
     - The stop is distinct from `KernelFault`, `Budget` and `Cancelled`, and belief forks never inherit it.
   - New fixture **FX-KERN-9**, checked unused plan-wide. It is added to T-KERN-12, PO-KERN-15 and the CF-02 row of the §15 traceability table.

## 6. Coordinator item: v1 `LinkId` formula

D5 and D6 do not quote the v1 `frr.link.v1` formula; I checked for "min SourceKey", "mint ReleaseId" and `blake3("frr`. The one D5 `LinkId` mention (§15.10 span-keyed streams) now cites D3 §12.6 A1 (`frr.link.v2` birth keys).

## 7. New IDs and names (checked unused across drafts)

- FX-KERN-9 (§15.4.4).
- Fixture names `fx-flat-1` and `fx-hump-1` (§17.3).
- Registries `registries/entity_kinds.toml` and `registries/d0_record_families.toml`.
- New plan-checker constraint family "dated resource occupancy" for `registries/plan_constraints.toml`.
- No new PO, GATE, KILL, OPEN, A or GB IDs. Extended rows are listed in D5's drafter notes.

## 8. Cross-section sync notes (for other integrators and the assembler)

- **D9 §35.2:** register `frr-core::key` and `frr-core::service`, and the `frr-gym` → `frr-kernel`/`frr-belief` edges with no `frr-belief` → kernel edge.
- **BD-0095:** add the schema compilation witness. A planted leaf → `frr-kernel` import, or a second `EventKey` definition, must fail.
- **I4 (§23 Paymaster):** `TypedEvent::Fuel` should group the kernel's loco-keyed `UsageEvent::Fuel` by `train` attribution.
- **I6 (delivery):** BD-0100 beads should cover the §17.4 phase-5 list. BD-0101 runs the PO-YARD-2 yard half against the stub reservation, and the full race runs with WP-22 (FX-KERN-8).
- **D8 §28.3:** the `rule.*` brake-test requirement can now cite 49 CFR §§232.205, 232.209 and 232.211, TC Part II and NOM-005 (§17.4).
- **D8 §27.6 rule 4 and PO-GYM-12:** these now have the kernel's held-effect and `close_held` semantics to point at (§15.4.4).
- **§36 PO-DET-3 and GATE-DET-REPLAY:** should reference the D0 state and output witnesses (§15.5, §15.12).
- **D10b App. E.8:** regenerate from §15.14's lag graph. BD-0094 needs same-prefix agreement for the HOS verifier.
- **§26.9, the glossary and FX-MOW (§39.5):** align with the corrected §213.237 (d)(1) and (e) attributions, and with the §213.240 branch.
- **§14 Shortline-1:** bind its yard to `fx-flat-1`.
- **§30.4 cutover:** use the §16.6 resource-claim sweep over the union of surviving commitments and new occurrences.
- **Line numbers:** I5's log cites D5 by line (D5:445, :454, :1169, :1209, :1541). These lines have moved; the anchors and IDs still exist.
