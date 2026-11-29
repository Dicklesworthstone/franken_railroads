# R7 integration log: I3 (D5 §§15–17, §20; D6 §§18–19)

Integrator I3, 2026-11-28. Input: the external deep review `/Users/jemanuel/Downloads/FRANKEN_RAILROADS_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md`, under `R7_common.md` and `R7_contract.md`. Files edited, all with the Edit tool:
- `planning/drafts/D5_trainsheet_tripplan_hump_crew.md` (now 3,575 lines);
- `planning/drafts/D6_sectiongang_railmill.md` (now 1,288 lines; edited by one forked subagent that was given the full rules verbatim).

Rows were appended to the end of `planning/rounds/R7_carryover.md` (CO7-I3-1…10).

Binding context checked: PLAN_SPINE, B8, MF-1…18 and ID-1…57. The rulings that mattered most:
- ID-10 (Mexican crew duty);
- ID-31 (new crate modules go to §35);
- ID-42 (refusal families);
- ID-57 (solver-free `frr-plan`);
- KILL-YARD-MICRO (no wheel-level switching simulator).

Only ID-10 needs a ruling (§3). One deterministic mesoscopic kernel is kept throughout. Every change adds state, witnesses or checks to that kernel, its checker and its producers; none adds a second simulator.

**Verdict counts (22 routed items):**
- 20 wholeheartedly agree;
- 2 somewhat agree (OP-14, P-01);
- 0 disagree.

Two carry-over rows were also applied: CO6-I4-13 and CO7-I1-4.

## 1. Review items

"D5" and "D6" below mean the two drafts. All D5 edits are marked "r7 (DR <id>)".

| Item | Decision | What changed | Reason (calculation or source) |
|---|---|---|---|
| OP-01 (secondary; I2 primary) | Wholeheartedly agree | D5 §15.13: "Grade comes from rail elevation, not terrain" bullet; `LineGrade`, `TrainGrade`, `GradeSupport { Reconstructed, UnsupportedInterval }`; `ProducerManifest.profile` cites the consumed `RailProfile` (`ProfileDigest`); PO-MICRO-7; FX-KERN-14; GATE-MICRO-1 amended | A point-mass grade lookup on a 10,000 t train at a spurious 10% gives m·g·θ = 10⁷ × 9.81 × 0.1 = 9.81 MN; a 2 m datum error over 100 m is a spurious 2% grade. These match D3's PO-INF-13 arithmetic. Train straddle: half the mass on 0% and half on 1.2% gives 0.6% mass-weighted against a head line grade of 1.2%. |
| OP-02 (secondary; I2 primary) | Wholeheartedly agree | D5 §15.6: `AuthorityUnit.control: ControlState` (D3 §13.8); `MethodOfOperation` and `PtcTerritory` become projections of it, with a was-note; constraint-layer "Factored reading" with a consumer fixture (BD-0114, with I2); yard-limits row FACT (CROR rule 105, REDUCED and RESTRICTED) | One exclusive label cannot hold warrant or OCS authority with ABS protection and a PTC overlay (D3's CROR 303(b) FACT, I2). The CROR rule 105 text was read from the TC-hosted rule book with a plain client. |
| OP-03 | Wholeheartedly agree | D5 §16.6: Cars row; "equipment–route compatibility" design with `EquipmentRouteCompatibility`, `VehicleBasis`, `StructureAdmission`, `ClearanceAdmission`, `SpanVerdict`, `CompatOutcome` and `EvidenceGap`; PO-PLAN-10; FX-KERN-18; RC-410 and RC-731; path-oracle wording; GATE-PLAN-4 amended. D6 §18.3: `StructureRating`, `RatingForm`, `RatingConditions`, `StructureClearance`, the §237.71 and UP FACTs, PO-ASSET-10 and the 25 m span fixture. D6 §19.5: `InfluenceCard` and `load_effect` | **Source:** 49 CFR 237.71(f) (eCFR current), read 2026-11-28: capacity "shall in any case be stated in terms of weight and length of individual or combined cars and locomotives". FR Doc. 2026-08254 (91 FR 22745, effective 2026-05-28) redesignated former (g) as (f). The UP allowable-gross-weight page was also read. **Calculation** (scratch `r7/i3d6/op03b.py`, rerun by me): 286,000 lb four-axle cars (318.05 kN per axle) on a 25 m simple span give a maximum midspan moment of 8,344 kN·m for 40 ft cars and 6,430 kN·m for 60 ft cars (ratio 1.298). On a 10 m span the two give 1,708 and 1,705 kN·m (ratio 1.002). No length-free scalar ranks both spans. |
| OP-04 | Wholeheartedly agree | D5 §15.5: `TrainAtUnit.intervals`, `OccupiedInterval`. D5 §15.7: check 1's "Separation inside shared units"; `SeparationWitness`, `StoppingEnvelope`, `VisibilityBasis`, `FoulingLimit`, `SeparationBasis` and `CouplingAuthorization`; PO-KERN-21; FX-KERN-11; RC-411 and RC-732; GATE-KERN-4 amended. D5 §17.3: comment on how the kernel derives cut intervals. D5 §17.7: throat paragraph | 15 mph = 6.71 m/s. Stopping envelope = 6.7 × 10 s + 6.7² / (2 × 0.3) = 67 + 74.8 ≈ 142 m (illustrative values). A count-and-length check plus a direction lock admits a follower inside that distance. CROR rule 105 (read) requires non-main-track movement at REDUCED speed, defined as stopping within one-half the range of vision. |
| OP-05 | Wholeheartedly agree | D5 §17.6: the spot-and-pull rule; "Local work plans and the maneuver witness"; the UP FACT; counterexample; FX-KERN-15; `LocalWorkPlan`, `ManeuverWitness`, `Formation`, `ManeuverStep`, `PathElem`, `MoveMode`, `ClearPoint`, `ManeuverWork` and `ManeuverRefusal` (module `frr-yard::maneuver`). D5 §17.4: `LocalDepart.plan` and `Spot`/`Pull.step`. PO-YARD-7; GATE-YARD-1 to PO-YARD-1…7; RC-413 and RC-734 | **Counterexample (geometric):** a single-ended spur with the locomotive leading. Using only pull, shove and couple moves, no runaround and no second locomotive, the locomotive ends at the dead end. **Source:** UP *Industrial Track Specifications* (last revised April 2026, read 2026-11-28) gives a "minimum tangent track length of 175'" (locomotive ±85', first car ±65', 25' buffer). This is entered as carrier rule data. The check is cut-level and proportional to the cuts moved, so KILL-YARD-MICRO holds. |
| OP-06 | Wholeheartedly agree | D5 §15.13: brake pipe stays "T2b-simple (kept as a named model family)". New "Pneumatic state" bullet; `PneumaticSupport`, `PneumaticState`, `CarGroupPneumatic`, `BrakeMode`, `EcpLink` and `ThermalBrakeState`; `ProducerManifest.pneumatic`; PO-MICRO-6; OPEN-MICRO-5. D5 §17.4: "Inspection readiness is not pressure readiness". D6 §18.4: `BrakeEquipmentCondition`, `LeakageEvidence` and `EcpCapability` | The review's own replacement keeps T2b-simple, which I adopted as written. FRA DOT/FRA/ORD-24/18 (Very Long Trains Phase II rack tests) found slower response, lower pressures with length and leakage, and unintended releases when a new application began before rear brake-pipe recovery. railroads.dot.gov returned HTTP 403 to a plain client. That was not worked around: I read the railwayage.com copy and labelled it so in §15.13. Scope recorded in OPEN-MICRO-5: head-end power only, up to 200 control valves. |
| OP-07 | Wholeheartedly agree | D5 §15.7: check 3 wording; `SecurementProof`, `GradeEnvelope`, `SecuringMeans`, `SecurementVerification`, `AirState`, `HoldingAdequacy`, `SecurementInvalidation`, `SecurementRelease` and `PneumaticChargeEvidence`; the rules bullet; the 232.103(n) FACT; PO-KERN-22; FX-KERN-12; OPEN-KERN-12; RC-412 and RC-733. D5 §15.9: admission was-note. D5 §15.13: `SecurementComplete` comment. D5 §17.4: standing cuts. D5 §20.5: "Securement belongs to the duty". D6 §18.4: `HandBrakeState` | 49 CFR 232.103(n) (eCFR current, read 2026-11-28). (n)(1) requires sufficient hand brakes, at least one, plus a verification procedure. (n)(2) says the air brake "shall not be depended upon to hold equipment standing unattended". (n)(5) says hand brakes are not released until the air brake system "is properly charged". (n)(11)(i) covers yard mechanical devices. Canadian and Mexican rows are OPEN-KERN-12. |
| OP-08 | Wholeheartedly agree | D5 §15.14: "T1 refinement through boundary ports" (four ledgers, circulation identity, `FeedbackBasis { Exchanged, Bound, OpenByDeclaration }`, the iterative form staged M4+); `BoundaryPort`, `PortSite`, `PortLedgers`, `ExteriorResource`, `FlowClass` and `CirculationRecord`. D5 §15.19: T-KERN-11 rewritten. PO-KERN-23; GATE-KERN-9 cites it | The identities are offered = admitted + Δexternal queued + diverted, and admitted − completed = Δregion stock. One-way injection violates the first when a gateway is blocked. The review's own caveat (open systems stay valid) is kept as `OpenByDeclaration`, scoped and labelled. Cost: T-KERN-11 grows from about 3 to about 5 days on BD-0281 (I6). |
| OP-09 | Wholeheartedly agree | D5 §16.6: Blocking row. D5 §17.3: `BlockToTrackPlan.assign: Vec<BlockTrackAssignment>`, `AssignmentPurpose`, `TrackFormulation { Dated, OneBlockPerTrackConcurrent }` (frr-core::service, so `frr-plan::check` reads them without importing `frr-yard`); the "Dated block-to-track assignment" bullet; FX-KERN-16. D5 §17.7: bowl-exhaustion row. PO-PLAN-11; GATE-PLAN-4 | Two tracks with blocks 1–2 from 04:00 to 10:00 and blocks 3–4 from 12:00 to 18:00 form a feasible schedule. "Blocks ≤ tracks" (4 > 2) refuses it. The static count survives only as the named restricted formulation. |
| OP-10 | Wholeheartedly agree | D5 §20.5: `DutyHistory { Evidenced, DeclaredSynthetic, Missing }` replaces `start_history: Option<CrewPlanRef>`; `PlanCrewFindingKind::HistoryMissing`; "Starting history is evidence, not a default"; counterexample; FX-KERN-17; the cross-border bullet. D5 §16.6: Crew row. PO-CREW-10; RC-414; GATE-CREW-1 | Under the old type, an employee with 58 h of evidenced duty in 7 days and an employee with no record both became "fresh", and a 10 h start passed CA s.9.1 for both. Under `DutyHistory`, the first fails (68 h > 60 h) and the second returns `HistoryMissing`. |
| OP-11 | Wholeheartedly agree | D5 §20.5: module-layout comment. `hos` is schema-only; the projection moves to `frr-crew::project`; `verify` owns `verify::classify`; enforcement is symbol-level. Also the `project` signature and §15.3 row. PO-CREW-8 is amended with a symbol-level gate and potency mutants | A module rule forbidding verify → plan/check still allowed verify → hos::project, which is the guard's classifier. The new mutants are a planted re-export, an alias and a helper in `hos`. A shared enum stays legal as the control. |
| OP-12 | Wholeheartedly agree | D5 §20.8: "Required headcount counts employee-hours", with H*_r(m) ≥ Σ_j n_(j,r)·h_(j,r)(m)/A_r(m); PO-CREW-11; FX-KERN-17 staffing half, including the engineer-bottleneck case | 30 starts × 8 h × 2 employees = 480 employee-h, and 480 / 160 = 3 employees (the old formula gave 1.5). The one-person rule gives 240 / 160 = 1.5. Engineer bottleneck: 3 engineers and 3 conductors needed, 2 engineers and 6 conductors available. That is infeasible although headcount is 8 against a need of 6. |
| OP-13 | Wholeheartedly agree | D5 §15.13: PO-MICRO-4 bullet with W_external = ΔKE + ΔPE + ΔU_recoverable + W_resistance + W_braking + W_internal_dissipation and r ≤ ε_abs + ε_rel·G (TARGET 1 J, 10⁻⁶); counterexample; FX-KERN-13; mutants. The §15.22 PO-MICRO-4 row and GATE-MICRO-1 are amended | An ideal 1 MN/m spring compressed 1 cm and left at rest stores k·x²/2 = 50 J. The old balance flags it by the full 50 J. A near-zero-gross-work run needs the absolute floor to stay decidable. |
| OP-14 | Somewhat agree | D5 §15.10: the "Checkable addresses" bullet and the `draw_u32` doc comment. Addresses are unique per logical draw; values need not be, are never identities and are never deduplicated. Fixture in PO-KERN-11; value-keyed-cache mutant | The review concedes the r6 sentence is correct if "draw" means a logical request, and that was the intended reading. I adopted it as a clarification, not a bug fix. Birthday check: 32-bit values collide with probability ½ near 1.18·2¹⁶ ≈ 77,000 draws. |
| OP-15 | Wholeheartedly agree | D5 §16.13: GB-PLAN-3 is now v·[c·(d_B − s) + h] > λ_A ($/day), with the equivalent car-h/day form, a typed-dual note and a fixture | 17 h × $1.37 = $23.3, plus $50, is $73.3/car, so v ≈ $2,000 / $73.3 ≈ 27.3 cars/day. The dimensionally wrong form v·(d_B − s + h/c) = v·(17 + 36.5) gives a threshold near 37.4 and is the mutant. The decision is invariant under a currency change. |
| OP-17 (expansion) | Wholeheartedly agree | D5 §16.4: `CarOrder.suitability`, `PoolRule.conditioning`. D5 §16.6: Cars row; "equipment suitability and conditioning" design; `EquipmentSuitability`, `SuitabilityRequirement`, `SuitabilityOutcome`, `ConditioningTask` and `CleanLevel`. D5 §16.8: `CarPhase::Conditioning` and the transition row. PO-PLAN-12 (M4), GATE-PLAN-6 (M5), KILL-PLAN-SUIT (M6). D6 §18.3: `CarConfigurationFact` | A new capability, staged after the mandatory path. M1 keeps the car-type rule as the degenerate case, which is the green control. Every rule is scenario or admitted data, with no universal cleaning policy. GATE-PLAN-6's 5% margin is a drafter-chosen TARGET. |
| OP-18 (expansion; D6) | Wholeheartedly agree | D6 §19.8: `StudyPlan` designer and T-ASSET-9. D6 §18.8: field-inspection arm. GB-MAT-1/-2 become designer cases. D6 §19.9: A-MAT-7. PO-MAT-9, GATE-MAT-5 (M5), KILL-MAT-6 (M6) | First demonstration: expected regret 20 (rig test), 30 (act now) and 40 (same-budget default), in synthetic units, scratch-checked by the fork. The designer is scored on decision regret net of study cost, not on physics survival. |
| E04 (secondary; I4 primary) | Wholeheartedly agree | D6 §18.6: `RenewalNeed` comment. `risk` carries rates with units and an exposure basis, never a value, and valuation is §25.1's paired replay (I4) | For constant hazards of 0.2 and 0.1 over one unit, the reduction in failure probability is e^−0.1 − e^−0.2 = 0.0861 (scratch rerun), not 0.1. No D6 text stated the product formula, so only the interface comment changed. |
| P-01 (secondary; I4 primary) | Somewhat agree | D5 §20.4: new FACT (LFT art. 181, arts. 58–69 as reformed, the DOF 01-05-2026 transitorios Segundo and Cuarto). Composed-profile DESIGN and fixture; RC-415 with `LegalPremiseMissing`; table row; RC-406 trigger bullet. D5 §20.13: OPEN-CREW-3 narrowed | **Source:** official LFT PDF (diputados.gob.mx, "Última Reforma DOF 14-05-2026"), read with a plain client. Art. 181 imports the general rules. Art. 59 body = 40 h, but transitorio Segundo phases it 48/46/44/42/40 for 2026–2030. Art. 66 caps overtime at 12 h a week (up to 4 h a day on 4 days), and transitorio Cuarto phases it 9/9/10/11/12. **Correction:** a scenario-only 60 h profile is refused only for legal-scope claims. It still runs as a labelled synthetic profile, per ID-10. SCJN thesis 242875 was not read, so it stays HYPOTHESIS. No universal 8 h cap is imposed. |
| A-03 (secondary; expansion) | Wholeheartedly agree | D5 §15.11: `InterventionBody::Mechanism`, `WaitRef`, `MechanismPatch` and `WaitDependency`; "Mechanism intervention points" (staged M4–M5); GATE-KERN-10 (M5) | The journal supplies the intervention points. Attribution conventions stay in D7 §24.3 (`AttributionBasis`, I4). Demonstration: crew plus departure track as a joint blocker. A single-cause credit is the mutant. |
| A-04 (secondary; expansion) | Wholeheartedly agree | D5 §16.6: "capacity-backed service products" consumer design; `ClaimSource::Reservation { product: ReliabilityProductRef, term }` | §16 is the physical witness. Pricing, correlation and shipper response stay in D7 (I4). |
| A-05 (secondary; expansion) | Wholeheartedly agree | D5 §16.6: "constructive witnesses for joint design search" | A candidate without a witness for each changed resource is refused, not scored. The small case is solved exhaustively (I4 owns the search). |

## 2. Corrections: counterexample, green control and named mutant

These become counterexample-suite fixtures. The review's §6 "First" items 6–10 map to FX-KERN-13…17.

| Item | Fixture / PO | Counterexample | Green control | Named mutant |
|---|---|---|---|---|
| OP-01 | FX-KERN-14 / PO-MICRO-7 (suite case 7) | Level bridge over a valley; tunnel through a ridge; datum mismatch; shifted centreline; train straddle | At-grade tangent where terrain and rail agree | `terrain-on-structure` (samples terrain on structure intervals) |
| OP-02 | Consumer fixture with BD-0114 (I2) | Warrant/OCS authority + ABS + PTC overlay | Plain CTC unit | Single-label projection used as the state |
| OP-03 | FX-KERN-18 / PO-PLAN-10 | Equal-gross 40 ft and 60 ft strings on the 25 m span; a 286k label over a restrictive lead; reorder and lading-height invalidation; one missing rating | Ordinary evidenced consist | `gross-class-lookup` (D6: `gross-only-rating`) |
| OP-04 | FX-KERN-11 / PO-KERN-21 | Follower at 15 mph behind a stopped cut in a shared unit (envelope about 142 m); opposing shoves; fouled turnout; visibility drop; restore | Two non-intersecting protected moves | `count-and-length-only` |
| OP-05 | FX-KERN-15 / PO-YARD-7 (suite case 8) | Single-ended spur, locomotive leading, no runaround; facing- versus trailing-point spurs; short or unavailable runaround; reverse-direction service; customer switcher | Trailing-point spot by shove | `capacity-and-length-only` |
| OP-06 | PO-MICRO-6 fixture (§15.13; §17.4 departure case) | Full versus partial recharge; repeated applications; located leakage; mixed valves; ECP link loss; long downgrade | Single application on a fully charged train | `length-and-signal-speed-only`; `BrakeReadiness-as-charge` |
| OP-07 | FX-KERN-12 / PO-KERN-22 | HOS expiry near a supported and an unsupported stop site; detached cut; inoperative hand brake; changed grade; long unattended interval; reattachment | Supported site with verification complete | `fixed-securement-allowance`; D6 `airtest-sets-handbrake` |
| OP-08 | T-KERN-11 (rewritten) / PO-KERN-23 | Blocked gateway; full receiving yard; delayed returning locomotive set; neighbour corridor at its knee | Declared open system (`OpenByDeclaration`) | `boundary-leak`; `one-way-injection`; `minted-at-return` |
| OP-09 | FX-KERN-16 / PO-PLAN-11 (suite case 9) | Four blocks, two tracks, disjoint windows; overlapping windows, co-storage or length failures; multistage pass that misses a cutoff | Four blocks, four tracks, one window | `static-count-as-necessary` |
| OP-10 | FX-KERN-17 history half / PO-CREW-10 (suite case 10) | Evidenced near-cap, missing and synthetic-fresh employees; restore and replan mid-chain; two starts that fail only together | Evidenced employee with ample margin | `none-as-fresh`; `per-assignment-without-chain` |
| OP-11 | PO-CREW-8 symbol gate | `verify` reaching `hos::project` through a re-export, alias or helper | Shared `hos` enum or unit type | `planted-reexport`; `helper-in-hos` |
| OP-12 | FX-KERN-17 staffing half / PO-CREW-11 | Two-person crews (3 employees, not 1.5); engineer bottleneck with spare conductors | One-person rule gives 1.5 | `crew-hours-over-employee-hours`; `all-crafts-pooled` |
| OP-13 | FX-KERN-13 / PO-MICRO-4 (suite case 6) | Stopped compressed gear storing 50 J; load and unload cycle; hysteresis; near-zero gross work | Closed loop without hysteresis | `no-stored-energy-term` (fails by 50 J); `stored-folded-into-dissipation` |
| OP-14 | PO-KERN-11 fixture | Equal values forced at two addresses; two requests packed to one address | Distinct addresses with distinct values | `value-keyed-cache` |
| OP-15 | GB-PLAN-3 unit test with PO-PLAN-3's certificate checks | Old form: car-h/day compared with $/day | Currency or time-unit change leaves the decision unchanged | `dollar-vs-car-hour` (threshold about 37.4 instead of 27.3) |
| P-01 | §20.4 fixture (GATE-CREW-4, with I4) | 2026-12-31 versus 2027-01-01 (48 h → 46 h); scenario-only 60 h profile with no premise; onboard-rest category inside and outside its scope | Evidenced composed profile on an ordinary tour | `art59-body-only` (40 h); `any-loaded-profile-passes` |

The expansions carry their own demonstrations, gates and kills:
- **OP-17:** demonstration in §16.6; PO-PLAN-12 M4, GATE-PLAN-6 M5, KILL-PLAN-SUIT M6.
- **OP-18:** §19.8 first demonstration; GATE-MAT-5 M5, KILL-MAT-6 M6.
- **A-03:** joint blocker; GATE-KERN-10 M5.
- **A-04 and A-05:** demonstrations with I4; their gates are D7's.

## 3. Proposed changes to binding decisions

**ID-10 (Mexican hours of service).**

Current text: "OPEN-CREW-MX: no source covers it. Default: the scenario must supply the rule as data, and the kernel refuses a Mexican crew assignment if no rule is loaded."

Proposed text: "OPEN-CREW-MX: the LFT rail chapter (arts. 246–255) sets no numeric duty or rest limit, but art. 181 imports the general rules where they do not conflict. These are arts. 58–69, phased by the transitorios of the DOF 01-05-2026 decree. A legal-scope profile is therefore composed by Rule Book (§26.3, §26.9) from general, rail-specific, transitory, agreement and admitted interpretive rows, each with an applicability receipt. Default: the scenario supplies the rule as data, labelled synthetic. The kernel refuses a Mexican crew assignment if no rule is loaded (RC-406), and refuses a legal-scope profile that lacks a needed applicability premise (RC-415). No universal numeric cap is imposed."

Applied without the ruling:
- the D5 consumer side (§20.4, §20.13);
- RC-415.

ID-10's default behaviour is unchanged, so no existing synthetic run changes. Only the ID-10 wording needs the operator.

No other item touches PLAN_SPINE, B8, MF-1…18 or ID-1…57:
- ID-31 already covers the new modules `frr-crew::project` and `frr-yard::maneuver`.
- KILL-YARD-MICRO is preserved because the maneuver check is cut-level.

## 4. R6 carry-over applied

- **CO6-I4-13 (optional; D5 §16.9).** `BorderInputBody::FilingReceived` gains `step: CustomsStep` (D7 §26.9: `AdvanceInfo`, `ExportFiling` or `ArrivalReport`) and `presented: Option<EvidenceRef>`, which carries the pedimento presentation in the entry case. A was-note is added. §26.9 can now time the exit notice against arrival and the exchange list against crossing.

## 5. I1 hand-offs (CO7-I1-4)

- **Names confirmed:**
  - `EquipmentRouteCompatibility` (D5 §16.6, DR OP-03);
  - `ManeuverWitness` (D5 §17.6, with `LocalWorkPlan`, DR OP-05);
  - line grade versus mass-weighted train grade, as `LineGrade` and `TrainGrade` (D5 §15.13, consuming D3's `RailProfile` through `ProfileDigest`).
- **Case IDs NS-11 can cite:**
  - FX-KERN-15: the review's suite case 8, NS-11's physical control;
  - FX-KERN-18: the OP-03 equal-gross span case;
  - FX-KERN-14: grade;
  - FX-KERN-13, FX-KERN-16 and FX-KERN-17: suite cases 6, 9 and 10.
- I answered with CO7-I3-1.

## 6. Hand-offs by owner (rows in R7_carryover.md)

**I1 (CO7-I3-1):**
- the CO7-I1-4 answer;
- App. A glossary rows for the new witnesses.

**I2 (CO7-I3-2):**
- `StructureInterval` identity for D6's `StructureRating.interval` and D5's `GradeSupport`;
- a `ClearanceProfileRef` form in D3 §13.8;
- the restriction inputs;
- the BD-0114 `ControlState` consumer fixture;
- Shortline-1 data: authored structure ratings, the fx-flat-1 dated windows, each employee's declared `DutyHistory`, and the FX-KERN-15 spur case in §14;
- `gen:shortline-mx/v1` stays Synthetic.

**I4 (CO7-I3-3 and CO7-I3-4):**
- the P-01 composed profile and applicability receipt, plus the SCJN 242875 read;
- §26.9 securement rows (232.103(n); CA and MX under OPEN-KERN-12);
- the shove-protection rule registry;
- A-03 attribution on `WaitDependency` (GATE-KERN-10's attribution half);
- A-04 `ReliabilityProductRef` and reservations;
- A-05 witness consumption;
- E04 §25.1;
- the OP-18 EVSI consistency;
- CO6-I4-13 applied.

**I5 (CO7-I3-5):**
- D8 §31.7 rows for RC-410…415 and RC-731…734;
- the RC-406 versus RC-415 text;
- action-schema refusals for `crew.call/1` (RC-414) and for local-work proposals (RC-413).

**I6 (CO7-I3-6…10):**
- the bead list (§7 below);
- §40.3 index rows: GATE-KERN-10, GATE-PLAN-6, KILL-PLAN-SUIT, GATE-MAT-5, KILL-MAT-6;
- §42.2 rows: OPEN-KERN-12, OPEN-MICRO-5;
- App. B.6 rows for the new codes;
- §35.1 and §35.2 homes;
- the §6 counterexample suite mapping;
- the BD-0281 rewrite;
- BD-0093/0094 and BD-0265 text.

## 7. Beads requested from I6

Owners do not mint beads; the full rows are in CO7-I3-6…9. In summary:
- **M1:**
  - FX-KERN-11 and FX-KERN-12 (→ BD-0120);
  - FX-KERN-15 and the `frr-yard::maneuver` task (→ BD-0175);
  - FX-KERN-16 and FX-KERN-18 with the §16.6 task (→ BD-0175);
  - FX-KERN-17 (→ BD-0175);
  - D6 `StructureRating` and `BrakeEquipmentCondition`/`HandBrakeState` (PO-ASSET-10).
- **M2:**
  - PO-MICRO-6 and PO-MICRO-7, plus FX-KERN-13 text on BD-0265 (→ BD-0266);
  - the BD-0281 rewrite for PO-KERN-23 (→ BD-0193).
- **M4:**
  - PO-PLAN-12 with D6 `CarConfigurationFact`;
  - `WaitDependency`/`Mechanism`;
  - the `StudyPlan` demonstration and T-ASSET-9.
- **M5:** gates GATE-KERN-10, GATE-PLAN-6 and GATE-MAT-5.
- **M6:** kills KILL-PLAN-SUIT and KILL-MAT-6.

## 8. Could not verify

- **DOT/FRA/ORD-24/18 on railroads.dot.gov.** HTTP 403 to a plain tool client. It was not worked around, and the content was read from the railwayage.com copy. The §15.13 FACT is labelled with that provenance. If the operator wants the FRA copy itself, relabel it HYPOTHESIS until read.
- **SCJN isolated thesis 242875.** Not read. It is labelled HYPOTHESIS in §20.4 and §20.13, and I4 owns it.
- **USGS 3DEP DEM specification.** I2's item; D5 consumes `RailProfile` only.
- **The D6 25 m span limit, the bridge numbers and the `StudyPlan` regrets.** These are authored synthetic values. The arithmetic is checked, but they are not real ratings, and no real rating is inferred.
- **The 0.3 m/s², 10 s and 15 mph envelope values in FX-KERN-11.** Illustrative, not a rule.
- **GATE-PLAN-6's 5% margin.** A drafter-chosen TARGET.

## 9. Structural versus polish

About 80% structural:
- new witnesses in the one kernel (separation, securement, maneuver, route compatibility, dated track assignment, duty history, pneumatic support, boundary ports);
- new types and checks;
- nine new POs at M1–M2 that move M1 scope;
- the module split in `frr-crew`.

About 20% polish:
- OP-14's wording;
- OP-15's equation form;
- the CO6-I4-13 field;
- was-notes;
- index and header notes.

The M1 exit set is unchanged at 53 gates (lint R17). The new M1 work enters as POs under existing M1 gates: GATE-KERN-4, GATE-PLAN-4, GATE-YARD-1 and GATE-CREW-1.

## 9b. Late hand-offs

I applied these rows with the Edit tool, under the same rules.

**Operator rulings:**
- **ID-10** is amended with §3's proposed wording.
- **ID-58 (b):** RC-415 is the single code for the Mexican legal-premise refusal, and it is active now.

D5 §20.4, the §15.8 RC-415 row and OPEN-CREW-3 now cite both rulings. They also record that I4 withdraws D7's interim `Unresolved` record and any RC-140 minted for the same case.

**CO7-I2-3 (I2 → I3).** Applied.
- (a) The `StructureInterval` cites now point to D3 §12.7 and its key `StructureIntervalRef { span, s0, s1 }`. Changed in D5 §15.13 (the `GradeSupport` comment, the grade bullet and `ProducerManifest`) and in D6 §18.3 (`StructureRating.interval`).
- (b) The `GradeSupport` mapping from D3's `ProfileSupport` is written out:
  - `AtGrade`, and `Structure` with a constraint, map to `Reconstructed`;
  - the rest map to `UnsupportedInterval`.
  
  `Reconstructed` now carries D3's own `method: MethodCardId` and `smoothing_m: u32` (metres), with a was-note for `method: u16, smoothing_mm: u32`. D3's RC-221 is noted for record consumers.
- (c) `ClearanceProfileRef` comments in D5 §16.6 now name the D3 §13.8 `ClearanceProfile` sides (`VehicleLoaded`, `RouteFreeSpace`). The Evaluation bullet runs D3's comparison rule:
  - centre throw b²/(8R);
  - end throw (L² − b²)/(8R);
  - cant atan(e / rail centres);
  - an `Unknown` route side gives `EvidenceGap::ClearanceUnknown`.
  
  Worked check: a 60 ft car (L = 18.29 m, b = 13.41 m) on a 174.6 m radius throws 129 mm at the centre and 111 mm at the ends, and 150 mm of cant on 1,500 mm gives 5.7°.
- (d) Confirmed. The §15.6 factored reading now keeps following separation (`protection` plus D3 `FollowingAuthority`, OP-16) apart from meet spacing.
- (e) Confirmed. FX-KERN-15's Shortline-1 instance is D4's customer C4, and PO-YARD-7 runs on `gen:shortline/v1`'s declared spur geometry.
- (f) GATE-PLAN-4 and GATE-CREW-1 now cite D4 §14.4 as the source of Shortline-1's ratings, clearance profiles, dated block windows and per-employee `DutyHistory` (`DeclaredSynthetic` by default).

**CO7-I4-10 (I4 → I3, for confirmation).** Confirmed and applied.
- (a) D5 §20.4 now names D7 §26.3's `MxApplicabilityReceipt` and the nine `MxLegalPremise` entries that RC-415 checks, and the `CollectiveAgreement` and `Interpretation` row kinds. RC-415 also fires on an `UnreadPremise`. SCJN 242875 stays HYPOTHESIS: I4's read met a bot challenge and was not worked around.
- (b) The OPEN-KERN-12 default cites the US securement rows as FACT in D7 §26.9. `MoveMode::Shove { protection }` cites the 49 CFR 218.99 rows.
- (c) The `ClaimSource::Reservation` comment now gives `ReliabilityProductRef { id, revision, digest }`, with `term` indexing `CapacityReservation.claims`.
- (d) GATE-KERN-10 and the §15.11 A-03 bullet name D7's GATE-DEC-5 (M5) as the attribution gate that follows.
- (e) The A-05 paragraph cites D7 §25.4.1's `ConstructiveWitness`.
- (f) No change was needed.

**CO7-I5-8 (I5 → I3).**
- (a) Noted: the codes are registered.
- (b) GATE-KERN-10 and §15.11 now say that D8 §28.4's regret attribution reads the wait-dependency view, and that GATE-ARENA-5 requires GATE-KERN-10.
- (c) Resolved by ID-58 (b), via CO7-I5-9. I5's reading, that a synthetic profile still runs labelled, is the one D5 states.

**CO7-I5-11 (I5 → I3, for information).**
- "Plan publication" is the same point as the plan's crew assignment: publication of the operating plan whose `CheckReceipt` (§16.6, PO-PLAN-9) covers that assignment. There is no other publication point. D5 §20.5 and PO-CREW-10 now say so.
- §17.6 names RC-413's action points: a `local.service_request/1` answer or a default's local-work order, returning the blocked step.

**Lint after the late rows.**
- R15: D5 0/113 and D6 0/83 (non-opaque undefined / opaque).
- R16: 0. R17: 53 gates, unchanged.
- R10 (c), R11 and R14 still fail only on the new IDs awaiting I6 beads and index rows.

## 9c. Closing pass (CO7-I6-2)

I checked I6's minted beads against D5 and D6, and edited only where my text claimed more than a bead proves, or named a hand-off or "new bead" in place of the minted ID.

**(a) Partial proofs at M1.** Named in D5.
- **PO-MICRO-4:** the owner row and FX-KERN-13 now say that M1 proves only the stored-energy case (BD-0336, on the analytic two-mass model). BD-0265 proves the whole obligation on BD-0278's T2b oracle.
- **PO-MICRO-7:** the owner row and FX-KERN-14 now say that M1 proves only the T2a part (BD-0337, bridge and tunnel on the T2a producer). BD-0365 (M2) completes it in T2, and the profile reconstruction is the Fieldbook half (D3's PO-INF-13, BD-0162).
- **GATE-MICRO-1:** its r7 clause replaces "(I6 hand-off)" with those bead IDs and BD-0364 for PO-MICRO-6.

**(b) Bead citations.**
- §15.14's v0 bullet and §15.19's T-KERN-11 row now cite BD-0281 as rewritten, upstream of BD-0191 and cited by BD-0193, in place of "I6 hand-off".
- FX-KERN-18 names its two forms: BD-0353 at M1 on BD-0358's equipment-table strings, and BD-0366's influence-envelope reproduction at M2.
- The §17.3 home note now reads as registered.

The remaining placements match D5 and D6:
- BD-0349 is in WP-22 and BD-0350/0351 in WP-19.
- BD-0352/0353 are in WP-18, on BD-0358 (WP-21).
- BD-0357 is in WP-20, BD-0359 in WP-21, BD-0364 in WP-35 (M2) and BD-0365 in WP-16 (M2).
- The M4–M6 beads are in WP-66 and WP-67.
- BD-0092…0094 carry `frr-crew::project`.

**(c) Edge `plan` → `assets`: confirmed.** It is downward, because `assets` is a pure leaf and nothing in `assets` reaches `plan`. It keeps `frr-plan` solver-free (ID-57), and both the compatibility receipt (`StructureRating`) and the suitability check (`CarConfigurationFact`) need it.

**One placement concern, not edited.** D9 §35.1 homes `InfluenceCard` and `load_effect` "in Rail Mill's generator", which is `frr-fatigue`. `frr-plan::check` must call `load_effect` for the influence-envelope form (BD-0366, M2), and `plan` → `assets` does not reach `frr-fatigue`.

Suggested fix: home the `InfluenceCard` type and the pure `load_effect` reader in `frr-assets` beside `StructureRating`, which already holds an `InfluenceCardRef`, and keep only the card generator in `frr-fatigue`. The alternative is to register a `plan` → `fatigue` edge. D6 §19.5 already says "no offline generator runs in the movement path", which fits the first option. This is raised as CO7-I3-11.

**Operator ruling on CO7-I3-11: the fix is accepted.**
- I6 applies it in D9 §35.1 and in the WP-45 and BD-0366 rows.
- I3 made the matching D6 §19.5 change, with the Edit tool and nothing else. The code-block home comment now says that `InfluenceCard`, its parts and the pure integer `load_effect` reader live in `frr-assets::influence`, beside `StructureRating` and `InfluenceCardRef`. `frr-fatigue` keeps only the offline card generator.
- The comment carries a was-note: the card and reader were homed in Rail Mill's generator (`frr-fatigue`), which `plan` → `assets` did not reach.
- Lint after the change: PASS. R15 D5 0/113 and D6 0/83; R16 0; R17 55/55.

**(d) PO-PLAN-1's Reservation part: confirmed.** The owner row now names it: BD-0098 proves the other families, and BD-0386 (M5) proves the `ClaimSource::Reservation` family.

**Lint (`--own` D5 D6) after the pass.**
- RESULT: PASS.
- R15: D5 0/113, D6 0/83. R16: 0. R17: 55 gates, all in BD-0176's closure.
- One note: PO-ASSET-10 is proved in parts by BD-0358, BD-0359 and BD-0366, as intended.

## 10. Lint

`i6_rules_r3.py` was run from the drafts directory with the brief's arguments.
- **R15 type lint (own files):** D5 0 undefined non-opaque (115 opaque), D6 0 (85 opaque).
- **Remaining failures:** R10 (c), R11 and R14. They fall only on the new IDs that need I6 beads and index rows: PO-KERN-21…23, PO-MICRO-6/7, PO-PLAN-10…12, PO-YARD-7, PO-CREW-10/11, PO-ASSET-10, PO-MAT-9, GATE-KERN-10, GATE-PLAN-6, KILL-PLAN-SUIT, GATE-MAT-5, KILL-MAT-6, OPEN-KERN-12 and OPEN-MICRO-5. These are expected and handed off.
- **R16 deny-list:** 0 hits.
