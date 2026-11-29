<!--
Drafter: D5 (Part III §15 Train Sheet with Timetable and T0, §16 Trip Plan, §17 Hump, §20 Extra Board).
Date: 2026-11-27.
Sources read:
- planning/drafts/_DRAFTER_BRIEF.md; planning/PLAN_SPINE.md (binding); planning/brenner/B8_adjudication_and_verdict_register.md (binding).
- planning/brenner/B2_simulation_kernel.md (read in full, lines 1-1200).
- planning/brenner/B7_cross_family_attack.md (C-B2-01..04, CF-01..09, disagreement register, §10).
- planning/research/R4_asupersync_suite_and_gym_survey.md (§0, §1.4, §2.1 solver checks); R5_free_rail_data_sources.md (EP 724, AgTransport, Form C, gaps).
- deep-research-results-chatgpt.md (Sections 6-10, 26-28; lines 90-224 and 420-559).
- planning/idea_wizard/IW_codex_30_5_15.md (I-01, I-05, I-09, I-10, I-14).
- MOR_CASE.md (E001-E102, U01-U07, Errata ERR-1..5).
- B3 (§9.3-9.6 decision points, desks, refusal families), B4 (P5, P7, P8, P9, EV-011), B5 (Leg, DivisionRule, DemurrageRule, posting slots), B6 (H-006, typed effects at B6:703-706, FrictionState B6:533), B1 (SpanRef B1:719, lineage_root B1:661).
- Mining plan §15 Pushback (PlanCertificate, mining:2260), §16 Headframe, §19 Muster (structure and density).
- Model-project checks (read-only): frankenscipy fsci-opt Cargo.toml, linprog.rs:208, lib.rs:874 and :1686; franken_networkx network_simplex_int.rs:799; franken_mining crates/fmine-lp/Cargo.toml.
- Web checks of the statute cited in the inputs (B2 W1; B7 C-B2-02): https://www.law.cornell.edu/uscode/text/49/21103 for 49 U.S.C. §21103(a)-(e), and https://www.law.cornell.edu/uscode/text/49/21101 for the §21101 definitions.
Round 1 (integrator I3, 2026-11-27): integrated planning/rounds/R1_review_C.md items 1-15, the D10a §40.6 and D10b App. H.2.3 rows that target this file, and the ID-48 MF-5 assignment. Primary sources re-read for that round:
- FRA final interpretations, 77 FR 12408 (2012-02-29), https://www.govinfo.gov/content/pkg/FR-2012-02-29/html/2012-4732.htm (§§IV.A, IV.B, IV.E.6, V.D.1);
- FRA securement final rule, 80 FR 47350 (2015-08-06), §IV hours-of-service discussion and footnote 16;
- Transport Canada, Duty and Rest Period Rules for Railway Operating Employees (page modified 2026-04-29), https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees;
- Ley Federal del Trabajo arts. 248 and 252 (última reforma DOF 14-05-2026), https://www.diputados.gob.mx/LeyesBiblio/pdf/LFT.pdf;
- STB EP 787 final rule, 91 FR 25141 (2026-05-08), https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm (preamble read; §§1251.1-1251.2 text not read);
- STB rail service data page and change log, https://www.stb.gov/reports-data/rail-service-data/;
- INFORMS RAS problem repository, https://connect.informs.org/railway-applications/new-item3/problem-repository16;
- model projects (read-only): franken_networkx network_simplex_int.rs:69 and :799; frankenscipy fsci-opt lib.rs:1686 and Cargo.toml:19; frankensim fs-rand philox.rs:31.
Round 2 (integrator I3, 2026-11-27): integrated planning/rounds/R2_review_C.md items 1-6 and 9-12 (items 7, 8, 13 and 14 target D6), the fresh-eyes items for this file (planning/rounds/R1_validation_fresh_eyes.md §1.5 WP-19 #1-#9 and fixes 3, 5, 6(a), 7 and 10) and the ID-57 package-split ruling. Primary sources read for that round:
- STB EP 787 final rule, codified §§1251.1-1251.2 (govinfo HTML of 91 FR 25141, https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm; the federalregister.gov page redirected);
- 49 CFR §§232.205, 232.209, 232.211 (LII, https://www.law.cornell.edu/cfr/text/49/232.205 and siblings);
- Transport Canada, Railway Freight and Passenger Train Brake Inspection and Safety Rules, Part II (https://tc.canada.ca/en/rail-transportation/rules/2022-2023/railway-freight-passenger-train-brake-inspection-safety-rules/part-ii-brake-test-requirements-0);
- NOM-005-ARTF-2023 §§2.5-2.8 (https://sidof.segob.gob.mx/notas/docFuente/5711432);
- Transport Canada Duty and Rest Period Rules ss.3.1, 8.1-8.4, 9.1-9.3, 10.1 (re-read) and the TC application document (Q8.4; the 6- and 27-day accumulation).
Round 3 (integrator I3, 2026-11-28): integrated planning/rounds/R3_review_C.md items 1-6, 11, 12 and 14 (items 7-10 and 13 target D6), R2 carry-over CO-8, R3 carry-over CO3-5 and CO3-6, the round-2 fresh-eyes items for this file (planning/rounds/R2_validation_fresh_eyes.md §1.1, §1.4, §3 J10/J11, §4.1 Flow A, §4.2 Flow B; fixes 4, 6 and 7) and I5's D8 companion edits (RC-406, RC-721, `CrewCallAction`). Primary sources read for that round:
- FRA final interpretations, 77 FR 12408 (govinfo HTML), §§I, IV.B.8, IV.D, V.C.1-V.C.4;
- 49 U.S.C. §21103(d) (LII); 49 CFR §228.19 (official annual CFR on govinfo, 2025 edition; the eCFR page redirected to an automated-access block and was not worked around);
- Transport Canada Duty and Rest Period Rules (page modified 2026-04-29): passenger effective dates and Part E s.14;
- Railway Interswitching Regulations, SOR/88-41 ss. 2-6 (Justice Laws, current to 2026-11-12);
- Union Pacific EP 724 methodology (2022-03-01) and CPKC EP 724 methodology (2025-05-28), STB-hosted PDFs, text extracted locally.
Round 4 (integrator I3, 2026-11-28): integrated planning/rounds/R4_review_C.md items 1-6, 8, 10 and 12 (items 7, 9 and 11 target D6): §15.7 rights check, §16.6 rights row and PO-PLAN-1 fixture; `DutyProposal` and §20.5 item 7; §16.9 custody on the qualifying event and PO-PLAN-7; the §16.7 itinerary producer, checker and `NoItinerary`; the §15.4.4 private action lifecycle and PO-KERN-15; ordered cut access (`TrackEnd`, `CutAccess`); §20.4 Canadian extensions and GATE-CREW-4; `NormalizedPeriodic` and the release-only control; the frozen TA-4 window and GB-YARD-2. Also CO3-11 (GATE-KERN-8, GATE-KERN-9, KILL-KERN-CONT, OPEN-KERN-9, OPEN-YARD-4 held text adopted; deny-list), CO3-10 (1) and (9) (OPEN-NET-9 row, OPEN-YARD-4 alias), and R3 fresh-eyes #1 (§15.4.5 `Construct` and `PossessionProgram`), #4 (T2b content, PO-MICRO-4 tolerance, GATE-MICRO timing) and #5 (continental v0 specification). Log: planning/rounds/R4_integration_I3.md. Sources read in round 4 (via a research subagent, no header spoofing, no refusals): LRSF art. 2 (diputados.gob.mx PDF); Transport Canada duty and rest rules page and application document, ss.7.6-7.10; FRA rosap 32572 landing page; Crossref record for doi:10.1016/j.trb.2006.02.003; 77 FR 12408 §IV.A (govinfo HTML).
Round 5 (integrator I3, 2026-11-28): integrated planning/rounds/R5_review_C.md items 1-7, 9, 10 and 11 (items 8 and 12 target D6): `AuthorityView::movement_duty` and `check::movement` on a `DutyProposal`; crew-call reservations and PO-CREW-2; en-route brake coverage; one boarding cutoff; executable disruption cases with `CrewPowerPackage`; PO-PLAN-2's permitted crew imports; `InterchangeDocumentation` and the pinned attempt roster; Canadian night-duty fitness and mitigation; US-E contact versus report eligibility; GATE-KERN-8's two outcomes. Also the R4 fresh-eyes items assigned to I3 (planning/rounds/R4_validation_fresh_eyes.md §1.3, §1.4, §3 Flow D, §4, §6 #2-#5 and #10): one evidence-driven border-crossing and customs-hold model (§16.9); the `ReplayOracle` signature, constraint-registry and service-module writers, T2a tonnage at M1, GATE-PLAN-2 split, `gen:plan-parity-small/v1` and the synthetic hazmat rule; the Canadian ss.7.2-7.11 terms, clause types, crossing-crew model and milestone moves (§20.3-§20.5); GATE-CREW-3's runner; `PlanViolation` and `UnitRestriction`. R4 carry-over rows CO4-I1-1, CO4-I4-1, CO4-I5-4, CO4-I2-6, CO4-I6-1/2/3/4/6 and R5 rows CO5-I1-3 (§17.8 OETA known answer), CO5-I5-1 (`TruthView`, `PendingEffect`, `AppliedPart` and `ActuationOutcome::Partial` in §15) and CO5-I5-2 (one `roster::eligible` predicate, the Canadian certificate kinds and the `LastPerformed` witness, §20.3 and §20.6; PO-CREW-6 amended). The R15 type lint for this file went from 95 non-opaque undefined names to 0 through supporting-declaration blocks in §15, §16, §17 and §20 (CO4-I6-3). `Tick` is now D9 §32.2's newtype. Primary sources read for that round: Transport Canada Duty and Rest Period Rules ss.3.1, 7.6-7.11 (re-read); SOR/87-150 ss.2, 5 (Justice Laws, current to 2026-11-12); 49 CFR §232.207 and NOM-005-ARTF-2023 §§2.6, 2.9, 2.10 and TC Part II §§13.1-13.2 (as cited by the review, checked); 49 U.S.C. §21103(e) and 77 FR 12408 §§IV.C, V.A; SOR/2026-141 ss.2, 3(4), 5, 6 and 24 and SOR/2026-142 s.1 (Canada Gazette Part II, 2026-07-01, read 2026-11-28). No refusals were met and no headers were spoofed.
Round 6 (integrator I3, 2026-11-28): integrated planning/rounds/R6_review_C.md items 1-5 and 7 (items 6 and 8 target D6), a defects-only pass: shared types moved to the graph root (§15.3 rows for `StreamNamespace`/`RangeSpec`, `EventBudget`, `OwnerClass`/`WeekTime`/`LocalService`/`IndustryStop`, and, same defect class, `AdhesionClass`/`MicroVariant` in `frr-micro::table`; `Blake3` world and trace digests and `Determinism` in the replay schema); dated boarding cutoffs (`StopPlan`, `RunOccurrence`, `TripLeg.board_at_stop`, `YardEvent::BoardingClosed`, §17.5 cutoff producer); `ReportForDuty { employee, action }`; `TonnageRatingRow` and the M1 tonnage producer; `UnitRestriction` identity and selector with `RestrictionApplied`/`RestrictionCleared`; `CrewContact` in the journal, its view and delivered timekeeping. Also the R5 carry-over rows for I3: CO5-I2-4 (OPEN-YARD-4 synced to OPEN-SRC-1; §16.9 border crossing applied by I2; §15.18 Fieldbook row; the `gen:shortline-mx/v1` crew card), CO5-I4-7 (`CustomsPredicate`, `CustomsAuthority`, the §26.9 TC, reading and brake rows, `Some(Ca)`) and CO5-I6-3 (BD-0318, the KILL-CREW-PAIRING runner, BD-0175 and BD-0304 placements). Round-6 hand-offs: I1's CO6-I1-5 (KILL-KERN-CONT adopts D1 BET-9's census, filed by BD-0244), and I2's CO6-I2-3 (the §15, §16, §17 and §20 consumers decode D4 §14.3's sealed WP-15 input tables; §15.18's §14 row projects committed events for operator cards; `gen:two-district/v1` in §20.9 and GATE-CREW-3; §16.6's rights row reads D3's endpoint relation and `ValidWindow`), and I5's CO6-I5-6 (`PrivateReason::CrewCallConflict` → RC-722 with its §15.8 row, closing §20.3's conflict cause; §16.7's delayed-miss-report witness; the `TripPlan` variant names `car.itinerary/1`), and I6's CO6-I6-1 (§15.5 and §16.4 name the trusted composition that injects the `ReplayOracle`, per D10b §44.5: `frr-harness`'s evaluator composition for BD-0216, never `frr-agent-ref`). Round 6b (R6 fresh-eyes #4, #8, #11): §15.11's `Construct` and §16.6's path oracle accept a D3 §12.5 `InfraSpec` overlay; `BorderScript.release_profile` (§16.9); `E_MAX`'s default, the zero-delay registry row schema and the `SAME_TICK` handler derivation (§15.4.6, PO-KERN-6, OPEN-KERN-11). Primary sources read for that round: 49 CFR §213.237(a) (govinfo 2025 annual edition) and DOT/FRA/ORD-88/13 (UNT web-archive copy; rosap and the FRA copy returned HTTP 403 to a plain tool client and were not worked around), both for D6. No headers were spoofed.
Round 7 (integrator I3, 2026-11-28): integrated the deep review (FRANKEN_RAILROADS_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md), items OP-01…OP-15, OP-17, P-01, A-03, A-04 and A-05 for D5 (D6 carries OP-03, OP-06, OP-07, OP-17, OP-18 and E04 inputs). §15: `ControlState` behind the method projections (OP-02); `OccupiedInterval`, `SeparationWitness` and `CouplingAuthorization` in shared units (OP-04, PO-KERN-21, FX-KERN-11); `SecurementProof` and its invalidation and release (OP-07, PO-KERN-22, FX-KERN-12, OPEN-KERN-12); address-unique, value-free draws (OP-14); `InterventionBody::Mechanism` and `WaitDependency` (A-03, GATE-KERN-10); stored draft-gear energy and the ε_abs + ε_rel·G residual (OP-13, PO-MICRO-4, FX-KERN-13); `PneumaticState`/`PneumaticSupport` (OP-06, PO-MICRO-6, OPEN-MICRO-5); line versus mass-weighted train grade from D3's `RailProfile` (OP-01, PO-MICRO-7, FX-KERN-14); T1 boundary ports with four ledgers and circulation (OP-08, PO-KERN-23, T-KERN-11 rewritten). §16: `EquipmentRouteCompatibility` (OP-03, PO-PLAN-10, FX-KERN-18); the dated Blocking family (OP-09, PO-PLAN-11); `EquipmentSuitability` and conditioning (OP-17, PO-PLAN-12, GATE-PLAN-6, KILL-PLAN-SUIT); `ClaimSource::Reservation` (A-04); constructive witnesses for design search (A-05); GB-PLAN-3's units (OP-15); `FilingReceived.step` (CO6-I4-13). §17: `BlockTrackAssignment` (OP-09, FX-KERN-16); `ManeuverWitness` and `LocalWorkPlan` (OP-05, PO-YARD-7, FX-KERN-15); inspection versus pressure readiness; standing-cut securement. §20: the composed Mexican profile and RC-415 (P-01); `DutyHistory` (OP-10, PO-CREW-10); schema-only `hos` and the symbol-level gate (OP-11); employee-hour staffing (OP-12, PO-CREW-11; FX-KERN-17 covers both). New refusal codes RC-410…415 and RC-731…734 (§15.8). Primary sources read with a plain client: eCFR 49 CFR §§232.103(n) and 237.71 and FR Doc. 2026-08254; the Union Pacific allowable-gross-weight page and *Industrial Track Specifications* (April 2026); CROR rule 105 and its definitions; the official LFT (DOF 14-05-2026) arts. 58–69 and 181 and the DOF 01-05-2026 decree's transitorios. railroads.dot.gov returned HTTP 403 for DOT/FRA/ORD-24/18; it was not worked around, and the report was read from a railwayage.com copy (labelled in §15.13). SCJN thesis 242875 was not read and stays HYPOTHESIS. No headers were spoofed. Log: planning/rounds/R7_integration_I3.md.
-->

## 15. Train Sheet: the simulation kernel

Source: Brenner pass B2 (`planning/brenner/B2_simulation_kernel.md`). B7 attacked it (C-B2-01…04, CF-02, CF-03, CF-07, DR-2) and B8 §1.2 adjudicated it. **Final state (B8): confirmed-provisional, amended. The critical fix C-B2-01 is required before M1 exit.**

Crates:
- `frr-kernel` is the authoritative T1 meso kernel.
- `frr-maxplus` and `frr-macro` are the T0 screens (§15.14).
- `frr-micro` is the T2 tier, codename **Timetable** (§15.13).

Train Sheet answers one question. Given a scenario, a set of compiled tables and a log of accepted actions, what happens, tick by tick, to every train, car, locomotive, crew and yard? The answer must be exact, reproducible and causal. (A train sheet is the dispatcher's record of train movements over a district; Appendix A.)

### 15.1 Doctrine

- **One authoritative clock and one authoritative state (DESIGN).** The meso kernel owns truth for movement, occupancy, cars, crews, locomotives and yards. Every other tier is either a compiler that feeds it or a surrogate that is checked against it.
- **Safety is a kernel invariant, not a reward (DESIGN; spine §7.9).**
  - The kernel computes the legal grant set, and policies choose inside it.
  - Occupancy safety, deadlock detection and feasible progress are three separate obligations (C-B2-02).
  - Dispatch output is advice. No grant made inside a simulated world is a movement authority in the real world (§29 Interlocking).
- **Pure core, runtime shell (DESIGN; spine §7.5).**
  - `frr-kernel` has no asupersync, `rand` or `std::time` dependency, uses no float in meso state, and never spawns work.
  - asupersync orchestrates replications, the daemon and the gym (§33 Ballast). The parallel unit is a world, never an entity.
- **Physics enters as data (DESIGN).** Continuous physics reaches meso only as tick-quantized, content-addressed tables, or as recorded event streams whose digests are part of the world identity ("quantize at the boundary").
- **Causality is checked, not assumed (DESIGN; C-B2-01).** A total order on pending events is not enough. The kernel keeps a committed frontier, inserts strictly forward of it, and a monitor proves that committed keys increase strictly, independently of digest parity.
- **Truth is private (DESIGN; CF-02).** The actor's proposal interface runs on delivered information. Actuation against truth is a private kernel step whose outcomes reach the actor only as reports on their report clock.
- **Agreement between tiers is verification, never validation (DESIGN; R4 §3.1, B2:835).** Realism is claimed per functional, under the CF-05 scoping (§15.18, GATE-KERN-7).

### 15.2 Brenner verdicts and why the alternatives lost

**Verdict register (FACT: B2 §0 and §8, B8 §1.2).**

| H | Claim | Final state | What survives | Deciding evidence |
|---|---|---|---|---|
| H-001 | Microscopic everywhere (train dynamics, blocks, interlockings), spatially decomposed | **refuted** | The T2 tier as an offline compiler and on-demand oracle; interlocking route locking inside meso | No free signal or block data (E092, R5:367-368, EV-004). T2b on every train-hour costs about 3.9 core-days per continental sim-day (A-MICRO-1). Validation needs instrumented telemetry we cannot obtain (EV-005). Micro is not needed for line punctuality (EV-007). |
| H-002 | Macro only: flow, queueing and max-plus, with no train-level DES | **refuted as kernel; survives as T0** | `frr-macro` and `frr-maxplus` screens with a declared validity box (§15.14) | No state for meets, HOS expiry or car connections (EV-009, EV-010, EV-015). North American capacity practice is train-level with dispatch logic (EV-008). |
| **H-003** | One authoritative mesoscopic integer-tick DES. Trains hold authority units; cars, crews, locomotives and yards are entities. Micro compiles tables and is a pure memoized oracle. Macro is a validated screen. Parallelism comes from replications. | **CP, amended** | The kernel (this section) | EV-001, EV-002, EV-006, EV-011, EV-013, EV-014, EV-017, EV-020, EV-021; A-001-A-003. Open threats RA-1-RA-5. |
| H-004 | Entities as asupersync tasks, with LabRuntime virtual time as the simulation clock | **refuted** | asupersync orchestrates sweeps, the daemon and the gym, and LabRuntime tests the daemon | **Binding reasons (MF-3, ID-11):** causal order, D0 trajectory determinism and replay. INV-NUM-03 (schedule determinism is not a world-addressed class). R4:189. **Cost refutes only the task tier:** E042 spawn+join costs 4.4-10.7 µs, and corrected E102 (ERR-1) gives 44-107 s/sim-day at 10⁷ events. Cost does not refute the fiber tier, about 2.7-6.9 s per 10⁷ children (MF-3, C051). |
| H-005 | fs-ports/fs-system hybrid continuous kernel | **refuted as kernel; deferred as a T2b substrate** | Draft gear as an fs-ports `LoadLine` Component, upstream after GATE-FSIM-RECONV | fs-system is v0, has no event queue, uses a float clock and is L1 maturity (EV-011). |
| H-006 | Fixed time-step vectorised (SoA) kernel | **refuted at meso; confirmed inside T2 integrators** | Fixed dt inside `frr-micro` only | A-KERN-3: about 227× more work than event-driven at subdivision scale, against a SIMD and batching gain of at most 16×. |
| H-007 | Live multi-resolution co-simulation | **superseded by H-003** | The memoized oracle plus tier agreement, now judged on decisions and regret (DR-2) | Built only for classes where KILL-MICRO-LIVE fires |

**Why each alternative lost (DESIGN rationale with evidence).**
- **H-001 (micro everywhere).**
  - It fails on data before it fails on cost. Free sources do not populate signal and block layout, control method, siding lengths or timetable speeds for most of the network (E092; R5:367-369).
  - Its cost (A-MICRO-1) is a 110-body, 5 ms longitudinal model on all of about 7.1×10⁴ train-hours per continental sim-day: about 3.4×10⁵ s, or 3.9 core-days per sim-day.
  - C-B2-04 narrows this rejection. A *point-mass* model on every train-hour costs only about 26 core-seconds per sim-day. So the plan defers full longitudinal micro and keeps cheaper point-mass variants alive, each with its own admission and performance targets (§15.13).
- **H-002 (macro only).**
  - The decisions that matter are discrete resource conflicts: meets, connections and crew windows (E063, E064).
  - The congestion feedback runs through HOS expiry and recrews (EV-009, DR:148). A static delay-volume function has no state for it, so the knee cannot be represented (GB-KERN-1).
  - Macro keeps the planning-horizon role (§15.14).
- **H-004 (tasks on LabRuntime; MF-3 and ID-11).**
  - **The binding reasons are causal ordering, D0 trajectory determinism and replay.** A task or fiber scheduler orders same-tick work by runtime schedule, not by the committed frontier and minted identity (§15.4). That order is not a world-addressed determinism class (INV-NUM-03), so a run could not be replayed bit for bit from its scenario, tables, recorded streams and action log (§15.12).
  - The spawn-cost estimates below refute the task tier only. The fiber tier costs about 2.7-6.9 s per 10⁷ children (MF-3, C051), which cost alone would not rule out. The causal and replay objections still bind it.
  - Rail at continental scale is about 10⁶-10⁷ events per day (A-KERN-1). At 5.9×10⁶ events per day, spawn+join alone costs 26-63 s per sim-day, against 2.9-5.9 s for the whole kernel at 0.5-1 µs per event (EV-001).
  - **FACT (ERR-1).** MOR E102 misquoted E042. The correct figure at 10⁷ events is 44-107 s per sim-day, not 100-230 s. The conclusion is unchanged, and B7 §10 confirms it survives the correction.
  - The mining precedent of DES on LabRuntime (mining plan:2800) sits at a different scale: about 10⁴-10⁵ events per shift (B2 AN-002).
- **H-005 (fs-system kernel).** No discrete event queue, a float clock, v0 status and asupersync/nightly coupling (EV-011, E021). Its snapshot-identity pattern is lifted (§15.11), not its code.
- **H-006 (time-stepped).** Rail is event-sparse: a train sits on a block for minutes. A-KERN-3 gives 8.6×10⁵ train-updates against 3.8×10³ events per subdivision day, a ratio of about 227×.
- **H-007 (live co-simulation).** No decision class has yet been shown to need micro *state* fed back into network dynamics beyond running time. DR-2 changes how that is tested: the trigger is a decision or regret difference, not an arrival-time difference (§15.15).

**Amendments carried into the design (DESIGN; each has a home and a test).**

| Amendment | Where it lives | Proof obligation / gate |
|---|---|---|
| C-B2-01: committed frontier, strictly forward insertion, next-round decision effects, zero-time cycle guard, monotone keys tested apart from digests, fork injection rules | §15.4 | PO-KERN-4, -5, -6; GATE-KERN-3 (before M1 exit) |
| C-B2-02: safety, deadlock detection and feasible progress as separate obligations; no-progress states checked; actual duty intervals; emergency rules as inputs | §15.7, §15.9, §20.5 | PO-KERN-7…10, PO-KERN-18; PO-CREW-1…6; GATE-KERN-4 |
| C-B2-03: unrelated-extra-draw potency; draw keys stable under arena-slot reuse; micro replay judged on decisions | §15.10, §15.15 | PO-KERN-11, -12; GATE-MICRO-2 |
| C-B2-04: narrowed micro rejection; separate variant targets; the 2 µs vs 40 min inconsistency; runtime boundary | §15.13, §15.16, §15.17 | GATE-KERN-1, -5, -8; GATE-MICRO-3 |
| CF-01: scenario-local resource IDs with versioned span coverage | §15.6 | PO-KERN-3 (coverage), §12 |
| CF-02: private actuation separate from actor proposals; Twin-A/Twin-B; truth stop with held effects (round 2, D8 §27.6 rule 4) | §15.8, §15.4.4 | PO-KERN-15; FX-KERN-9 |
| CF-03: one epoch and `i64` ms tick; kg·mm in `i128`; weakest-class certification | §15.5, §15.12 | PO-KERN-3, GATE-KERN-2 |
| CF-05: scoped reality claims | §15.18 | GATE-KERN-7 |
| CF-06: typed events to Paymaster | §15.18 | PO-KERN-3 |
| CF-07: kernel-native outcomes mapped into one refusal registry | §15.8 | PO-KERN-16 |
| CF-09: Form 55 is a system × month marginal for Class I railroads | §15.18 | — |
| MF-3, ID-11: the entity-as-task rejection rests on causal order, D0 and replay; cost refutes the task tier only | §15.2, §15.22 | KILL-KERN-TASKS; T-KERN-1 variants (b) and (b′) |
| MF-5, ID-48: bounded tracing by default | §15.5 | GATE-RT-3 (§33, co-owner §39) |
| R1 review C item 2: event-local transactions; handler children keyed against the executing key | §15.4.3, §15.4.7, §15.5 | PO-KERN-5, PO-KERN-19; FX-KERN-6, -7; GATE-KERN-3 |
| R1 review C item 3: one reservation transaction per move, cut or possession; disjunctive waits in the progress oracle | §15.7, §17.4, §18.6 | PO-KERN-20, PO-YARD-2, PO-MOW-3; FX-KERN-8 |
| R1 review C item 4: per-employee, activity-specific deadlines and a feasible stopping envelope | §15.9, §20.5 | PO-KERN-18 (amended); T-KERN-14 |
| R1 review C item 7: a persisted comparison identity map for paired branches | §15.10, §15.11 | PO-KERN-11, -13, -14 |
| R1 review C item 8: typed point estimates versus conservative enforced bounds; table revisions recorded for replay | §15.13 | PO-MICRO-2, -3; TA-1D |
| R1 review C item 15, MF-4, ID-44: campaign budgets in core-hours; host throughput HYPOTHESIS until measured | §15.16, §15.17, §15.20 | GATE-KERN-5 with GATE-RT-1; T-KERN-1b |

### 15.3 Architecture in one picture

```
                ┌──────────── frr-runtime (§33 Ballast; asupersync 0.7.0) ─────────────────────────────┐
                │ sweep region ─ bounded admission ─► scoped_cpu team ─► [world 1] … [world N]           │
                │ frrd gym sessions: one session per VecEnv batch; LabRuntime tests the daemon only      │
                └───────────────────────────────▲──────────────────────────────────────────────────────┘
                                                 │ cancel: FnMut() -> bool, polled every 4,096 events; EventBudget
 T0 frr-macro / frr-maxplus ◄─ fitted, checked ─ T1 frr-kernel (AUTHORITATIVE) ◄─ quantized tables ── T2 frr-micro "Timetable"
 screens; validity box;          (TA-2, TA-3)   i64 ms ticks; superdense rounds;  ◄─ pure memoized ──  T2a point-mass (table | live)
 refuses outside it                              committed frontier; authority        oracle calls     T2b longitudinal (oracle)
                                                 units; legal grant set; cars, crews,                  energy and fuel
                                                 locomotives, yards (frr-yard), HOS (frr-crew); D0
              actor proposals (belief) ─► frr-gym validation ─► ActuationPort (private) ─► truth ─► reports on report clock ─► actor
                                                 │ typed usage events (CF-06)
                                                 ▼
                         frr-ledger / frr-fa-bridge (§23 Paymaster); frr-econ (§22 Tariff); frr-degrade (§18 Section Gang)
```

**Crate mapping (DESIGN).** B2's provisional crate sketch (B2 §9.20) is folded into the binding spine crate map (spine §8):

| B2 sketch | Spine home | Note |
|---|---|---|
| `frr-time` | `frr-core::time` | One epoch and tick interface for all crates (CF-03) |
| `frr-rng` | `frr-core::rng` | Lifted Philox core, `DrawKey` and `IntQuantileTable`. Other pure crates (`frr-gen`, `frr-degrade`, `frr-demand`) need the same keyed draws. ID-31 adds this module to the §35 crate map, and ID-46 makes `DrawKey` the plan-wide name of the draw key. |
| `frr-kernel`, `frr-dispatch`, `frr-cars`, `frr-power` | `frr-kernel` (modules `queue`, `frontier`, `authority`, `legal`, `entity`, `baseline`) | Integer baselines `FifoPriority` and `LookaheadMeet` stay in the kernel. `RollingMip` uses floats and fsci-opt, so it lives with the solvers in `frr-plan-solve::dispatch` (package split ruled by ID-57; §16.4). Round 1 offered `frr-plan::dispatch` behind a `solve` feature as an interim layout; ID-57 retires it. |
| `frr-yard`, `frr-crew` | `frr-yard`, `frr-crew` | Pure model crates the kernel calls (§17.4, §20.5). They do not depend on the kernel, so the HOS verifier stays independent. |
| `frr-tpc`, `frr-ltd` | `frr-micro::{tpc, ltd, table, energy}` | Spine name is binding |
| `frr-maxplus`, `frr-macro` | same | — |
| `frr-tier` | `frr-harness::tier` | TA tests and potency mutations (§39) |
| `frr-run` | `frr-runtime` | §33 |
| `frr-net` (B2's AuthorityUnits) | `frr-kernel::authority` | Roadbed's `frr-net` owns network IDs and spans. The kernel owns scenario-local resource IDs (CF-01). |

**Shared value types and their owners (DESIGN; R2 review C item 1; fresh-eyes WP-19 #1–#2 and fix 3).** Round 1 declared `EntityKey` and `EventKey` under `frr-kernel::queue`. `DrawKey` in `frr-core::rng` contains an `EntityKey`, Section Gang stores a committed `EventKey`, and Trip Plan's `TripPlan` names a car by `EntityKey`, while the kernel depends on all three leaves. Following those cues would create a reverse Cargo edge or a duplicate nominal type. The rule is: **value types shared across crates live at the graph root, and behavior stays with the owning subsystem.**

| Type | Crate (where it is declared) | Semantic owner | Notes |
|---|---|---|---|
| `Tick`, `ScenarioEpoch` | `frr-core::time` (declared once in D9 §32.2 and §32.4) | Train Sheet (§15.4.1) for ordering semantics | CF-03. r5: D5 uses D9's newtype; was a second `pub type Tick = i64` |
| `EntityKey`, `EntityKind`, `Phase`, `EventKey`, `ConsistRevision`, `UnitId`, `SegId`, `GrantId`, `RailroadId` | `frr-core::key` (a typed-ID module under spine §8's `frr-core` row) | Train Sheet owns minting and committed ordering (ID-47). | Ordered values with checked construction or decode (R3 review C item 5). The kernel mints them through its own counters and checks world membership at admission. A lint confines checked construction to the minting, decoding and fixture sites, because Rust visibility cannot restrict a constructor to one sibling crate (`pub(in path)` must name an ancestor module). `EntityKind` values are registered in `registries/entity_kinds.toml`. Was (round 2): five key types, "no constructor outside `frr-kernel` except in fixtures"; `UnitId`, `SegId` and `RailroadId` were declared in §15.6. |
| `InterchangeId`, `HandoffLineageId`, `HandoffAttemptId`, `ShipmentId`, `ShipperSiteId` | `frr-core::key` (newtypes whose meaning §22 owns, D7 §22.3 and §22.9) | §16.9 owns the physical handoff keys; Tariff mints `ShipmentId`; §22.7.2 owns the shipper site | One key per thing, agreed with I4 in round 3 (round-2 fresh-eyes Flow A #5, #8). In this draft, `InterchangeId` replaces round 2's `InterchangeRef` (`HandoffPoint`, `TripLeg.handoff`, `CustodyTransfer`), and `ShipperSiteId` replaces round 2's undefined `CustomerId` in §15–§17 (field names unchanged). |
| `DrawKey`, `StreamId`, `StreamNamespace`, `RangeSpec` | `frr-core::rng` | Train Sheet (§15.10); ID-46 for `DrawKey` | `DrawKey` contains `EntityKey` from `frr-core::key`. Replay (§16.4), `AdmissibleWorldSpec` (§15.14) and `BorderScript` (§16.9) use the shared namespace and range values. r6 (R6 review C item 1): was `DrawKey` and `StreamId` only, while the other two sat unplaced in §15.5's supporting declarations |
| `EventBudget` | `frr-core::time` | Train Sheet (§15.16) | Integer execution limits shared by `run_until` (§15.5) and the replay request (§16.4). BD-0095 compiles the schema with this type (r6, R6 review C item 1; was in §15.5's kernel-private block, which `frr-plan` cannot import) |
| `OwnerClass`, `WeekTime`, `LocalService`, `IndustryStop` | `frr-core::service` | Trip Plan (§16.4) and Hump (§17.6) | Shared data for car pools, car-hire custody and local service. Trip Plan and Hump import the same declarations (r6, R6 review C item 1; was `WeekTime` in `frr-plan::schema` used by `frr-yard`, and `LocalService` in `frr-yard` used by `frr-plan`, a reverse edge each way) |
| `AdhesionClass`, `MicroVariant` | `frr-micro::table` | Timetable (§15.13) | `TableKey` and `ProducerManifest` name them; the kernel reads them through the tables (r6, I3: same defect class as R6 review C item 1; was unplaced in §15.5's supporting declarations) |
| `CarPhaseKind`, `WaitCause`, `PlacementKind`, `PlacementNotice`, `ConstructiveCause` | `frr-core::service` (shared service-reporting vocabulary, no behavior) | Trip Plan (§16.8) defines the vocabulary; Hump and the kernel use it | Breaks the round-1 cycle in which `CarPhase` embedded `frr_yard::Stage` and `Stage` used the `WaitCause` declared in §16 |
| `ServiceRun` and its component values (`PlanId`, `ServiceSymbol`, `ServiceDate`), `AssignmentRef`, `HandoffState`, `HandoffRefusal` | `frr-core::service` | Trip Plan owns run expansion (§16.6) and the planned handoff (§16.9); Extra Board owns assignment records (§20.3) | Moved to the root by R3 review C item 5 and the round-2 fresh-eyes Flow A check (§16.9). Each is re-exported from the owning subsystem where its schema already uses the name (`frr_plan::schema::ServiceRun`, `frr_crew::AssignmentRef`). Hump imports these shared values, and the existing `YardId`, `TrackId` and `BlockId`, without importing plan, crew or kernel behavior. Was (round 2): `ServiceRun` in `frr-plan::schema`, which `frr-yard` could not import. **r5:** BD-0095 writes this module (R4 fresh-eyes §1.4 #3) |
| `MechanicalDisposition`, `MechanicalDispositionRecord`; `BorderCrossingId`, `BorderInput`, `BorderInputBody`, `CustomsDisposition`, `CustomsHold`, `CustomsHoldId`, `BorderScript` (r5) | `frr-core::service` | Trip Plan (§16.8, §16.9) defines them; the kernel stores dispositions and holds; Hump reads them through `CarFacts` | §38.3's typed border inputs, D8 §27.7's customs channel and the WP-37 synthetic adapter use these names (CO4-I5-4 (a); R4 fresh-eyes §3 #1–3) |
| `CarPhase`, `CarTransition` | `frr-kernel::entity` | Train Sheet (runtime car lifecycle) | Kernel runtime state and trace rows; leaves never store them |
| `Stage`, `YardState`, `YardEvent`, `YardSpec`, `YardInputs` and the §17.3 types | `frr-yard` | Hump | `frr-yard` imports `frr-core` only |
| `OperatingPlan`, `OperatingPlanBody`, `TripPlan`, `ServicePromise`, `ReplayOracle` (and the re-export of `ServiceRun`) | `frr-plan::schema` | Trip Plan | Solver-free (ID-57) |
| `ActivityRecord`, `DutyLog`, `HosRegime`, `ActivityJournalView`, `DutyHistory` (r7); `DutyProposal` (r4) | `frr-crew::hos` (the shared factual schema and pinned rule data, schema-only since r7; §20.5); the projection in `frr-crew::project` (r7, DR OP-11; was `hos::project`); `DutyProposal` in `frr-crew` beside `plan` | Extra Board | The kernel writes the journal and builds the candidate `DutyProposal` for a grant. `plan`, `check` and `verify` each import `hos`; `plan` and `check` also use `project`, `check` uses `plan`, and `verify` reaches none of `project`, `plan` or `check` at symbol level (§20.5) |
| `Reg213_237State` and the §18 reducer types | `frr-mow` / `frr-degrade` | Section Gang | Store `frr_core::key::EventKey` |
| `ArenaHandle`, `KeyIndex`, `Handler`, `EventView`, `EventTxn`, `Effects` | `frr-kernel` (private) | Train Sheet | Never in a leaf's public API, a key or a draw (C-B2-03) |

- **DESIGN (leaf step contract).** A leaf crate never implements the kernel's `Handler`. It exports a pure step over its own state and an import-only view, for example `frr_yard::step` (§17.4). The kernel's handler for that event kind calls the step and stages the leaf's typed outputs into its `EventTxn`. This keeps the leaves kernel-free, as the row above for `frr-yard` and `frr-crew` states, while every write still commits atomically (PO-KERN-19).
- **DESIGN (naming convention for opaque identifiers).** A type named `*Id` that this Part does not define is an opaque scenario-local newtype over `u32` or `u64`, minted by the section that owns the thing it names. A `*Ref` is an `(id, version)` reference to an immutable or versioned record of that owner. A `*Digest` is a BLAKE3 content hash. §35.2 registers each with its owner. Any other undefined type name in a sketch is a defect for the fix-3 type lint.
- **Cross-section sync.** §35.2's foundation row registers `frr-core::key` and `frr-core::service` (D9). BD-0095's composition witness (§15.5) exercises them.

### 15.4 Time, event order and the committed frontier (C-B2-01)

#### 15.4.1 Tick and epoch

- **DESIGN (CF-03).** `Tick` is a checked newtype over `i64` milliseconds since a declared UTC scenario epoch, defined once in `frr-core::time` as D9 §32.2's `pub struct Tick(i64)`, with `ScenarioEpoch` from §32.4. A bare `i64` never stands for a tick. Was (r0–r4): `pub type Tick = i64` here, a second definition (r5; CO4-I1-1 (c), CO4-I6-6 (a)).
  - Calendar mapping (HOS calendar months, local day and night) is a pure function of time-zone rule data, which are part of the scenario identity. The tz rule for the HOS calendar month is OPEN-CREW-1 (was B2 OPEN-5).
  - **FACT (arithmetic; A-KERN-8).** 2⁶³ ms is about 2.9×10⁸ years, so there is no overflow concern. The micro dt of 5 ms is an integer number of ticks. The table quantum is 1,000 ms.
- **DESIGN (B8 §5 level split).** The gym's unit of interaction is the decision point, which is raised at a tick. Semi-MDP discounting uses elapsed ticks.

#### 15.4.2 The event key

B2 specified the total, lexicographic key `(t, phase, target, origin, oseq)` (B2:684-691). B7 C-B2-01 showed that a total key alone is not causal: a decision at tick *t* that inserts `Grant(t)` produces a pending key that sorts *before* an already committed `Decision(t)`. Two correct queues agree on the same invalid trace, so queue-equality tests cannot see the defect.

**DESIGN (amended key).** Time becomes *superdense*: an instant is `(t, round)`. The key is `(t, round, phase, target, origin, oseq)`. With `round = 0` it is B2's key; rounds exist only to give same-tick reactions and external insertions a place strictly after the frontier.

| Phase (order within a round) | Content | Notes |
|---|---|---|
| 0 `Exogenous` | Weather-cell changes, demand arrivals, latent failures realized, interventions | Interventions always arrive in a later round (§15.4.5) |
| 1 `InfraChange` | Slow orders, outages, work windows, method-of-operation changes, plan adoption | From §18 Section Gang and §16 Trip Plan |
| 2 `Release` | Units cleared by tail; resources returned | Release before grant |
| 3 `Movement` | Head enters unit; arrival at timing point; stop and start | — |
| 4 `Grant` | Grants committed after private validation against truth | §15.7 |
| 5 `Yard` | Receiving assignment, inbound inspection, hump or flat sort (subcut commits), trim and overflow, pull, assemble, brake test and train readiness, local departure, spot, pull and constructive-placement notice, interchange delivery and receipt | §17.4 gives the in-scope event list (fresh-eyes WP-19 #4) |
| 6 `Crew` | On duty, must-stop, duty deadline, relief, rest complete | §20.5 |
| 7 `Decision` | Decision-point boundary (the gym step returns here) | §15.8 |
| 8 `Observe` | Truth observation records, report delivery, usage emission, digest checkpoints | §15.8 |

```rust
// frr-core::time: `Tick` and `ScenarioEpoch` are D9 §32.2 and §32.4's single definitions (r5; CO4-I1-1 (c)), used here.
// Was (r0–r4): `pub type Tick = i64;` and `pub struct ScenarioEpoch { pub utc_ms: i64, pub tz_rules: TzRuleDigest }`,
// two duplicate nominal types. Tick arithmetic is checked (§32.4); durations stored as `Tick` are tick differences.
pub use frr_core::time::{ScenarioEpoch, Tick};

// frr-core::key: shared identity and ordering value types (R2 review C item 1; §15.3). Train Sheet owns their
// semantics and is the only minter of keys (ID-47). Round 1 declared them under frr-kernel::queue.
#[repr(transparent)] #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityKey(u64);    // kind:8 | reserved:8 | serial:48. Minted once per entity, never reused.
                              // This is the identity used for ordering and RNG; it is NOT the arena slot.
#[repr(transparent)] #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityKind(u8);    // the kind:8 field; values registered in registries/entity_kinds.toml

// frr-kernel (private storage; never exported, never in keys or draws; C-B2-03)
pub(crate) struct ArenaHandle { index: u32, generation: u16 }

// frr-core::key (continued)
#[repr(u8)] #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase { Exogenous = 0, InfraChange, Release, Movement, Grant, Yard, Crew, Decision, Observe }
// `Phase::Release` returns track units and resources. It is unrelated to HOS "final release" (§20.4–20.5), to
// frr-authz's `Release` and to the frr-release process (§29); round-2 fresh-eyes Flow B #21. Cite it as `Phase::Release`.

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct EventKey {
    pub t: Tick,
    pub round: u16,          // superdense step within tick t; resets to 0 at each new tick
    pub phase: Phase,
    pub target: EntityKey,   // entity whose handler runs
    pub origin: EntityKey,   // scheduling entity, or a Scenario / Intervention (one per fork call, §15.4.5) / Desk pseudo-entity
    pub oseq: u64,           // origin's monotone schedule counter, stored in origin state (snapshotted)
}   // (origin, oseq) is unique, so keys are unique and the order is total and queue-independent (PO-KERN-1)
```

**Why the key orders by `EntityKey` and not the arena handle (DESIGN).** If same-tick order depended on arena slots, two fork branches with different allocation histories could order simultaneous events differently for reasons unrelated to their intervention. That would pollute paired comparisons. Ordering by minted identity keeps forks comparable.

**Why `oseq` is widened to `u64` (B2 had `u32`).** A scenario pseudo-entity schedules demand arrivals. At about 1.2×10⁵ loads/day (A-KERN-1), a 30-year continental run schedules about 1.3×10⁹ of them, which is a third of the `u32` range. The added width costs about 8 bytes per pending event (A-KERN-4).

#### 15.4.3 The committed frontier and the strictly forward insertion rule

**DESIGN.** The world stores `Frontier { last: EventKey }`, the key of the last committed event. An explicit empty frontier (`Frontier::EMPTY`) stands before the first event at initialization. Before dispatch the kernel verifies `executing_key > last`. While a handler runs, the kernel assigns its children against the **executing key**, not against `last`. External insertions (decision answers, interventions, plan activations) are assigned against the **committed boundary** that `run_until` returned. Every assigned key is therefore strictly greater than the key it is scored against, and every committed key is strictly greater than `last`. Handlers do not choose keys. They request `(t′, phase′)`, and the kernel assigns the key by this rule:

| Request relative to the reference key `(t, r, φ, …)`: the executing key for handler children, the committed boundary for external insertions | Assigned key | Why |
|---|---|---|
| `t′ > t` | `(t′, 0, φ′, target, origin, oseq)` | Ordinary future event |
| `t′ = t` and `φ′ > φ` | `(t, r, φ′, …)` | A later phase of the same round is already in the future |
| `t′ = t` and `φ′ ≤ φ` (any target, including the same phase) | `(t, r+1, φ′, …)` | Same-tick reactions in an earlier or equal phase go to the next round. This covers B7's "same-phase event whose target sorts earlier" case without looking at targets. |
| `t′ < t` | refused: `KernelFault::BackwardInsertion` (RC-522, 5xx integrity) | Integrity bug, never a gym outcome |
| External insertion (decision answer, intervention, plan adoption) | at least `(t, r+1, φ′, …)`, or a later tick from the desk's declared organizational latency (B3 S-7) | Never into the round that is already committing |

**Why the executing key, not the last commit (DESIGN; R1 review C item 2).** The last committed key can sit at tick t−1 while a handler executes the first event at t. A same-tick, earlier-phase request scored against `last` would be assigned `(t, 0, φ′)`, which sorts *behind* its own parent `(t, 0, φ)`. The frontier monitor would catch that only after the parent's writes. Scored against the executing key, the request goes to `(t, 1, φ′)` (fixture FX-KERN-6, §15.4.7).

**Why rounds rather than "bump to t+1 ms" (DESIGN).**
- Pushing same-tick reactions to the next millisecond would move times by 1 ms per reaction. That breaks the exact equality between max-plus and meso on deterministic periodic plans (TA-3, PO-KERN-17).
- Rounds keep *t* unchanged and still give a strict order.

#### 15.4.4 The decision boundary

**DESIGN (actor acceptance is separate from private scheduling; R3 review C item 2).**
- A committed report delivery can schedule a forward `Decision` event (§15.8). `run_until` returns its private kernel `Boundary` after committing that event. Roundhouse independently pins each outward DP to its actor-session clock, desk owner and the recipient's delivered belief revision (§27.6), including cadences that fire after a private truth stop. That pin, not the kernel frontier, is the information cut the agent answers against.
- On a retry the actor session resolves §31 idempotency before current-DP freshness. A new answer is validated, and given a stable action ID, against the actor boundary; staleness on that side is Roundhouse's refusal (RC-602 expired DP or RC-608 stale belief revision, §31.7), never the kernel's. Roundhouse commits the accepted disposition and deduplicates its private submission by action ID. A budget or fault boundary exposes committed deliveries only (§15.4.7).
- `submit` consumes accepted actions at the actual private kernel boundary. For a live world the earliest permitted key is in the next round, or at the later valid requested tick. The earliest application point of a decision-originated grant is therefore `(t, r+1, Grant)`, or `(t + latency, 0, φ)` when the desk declares an organizational latency. A fixed requested tick that has already elapsed at private actuation yields a private `TimedOut` disposition (§15.8) and no queue insertion; it is never executed retroactively. The actor receipt carries the action ID and the actor disposition, and no private key or truth-frontier field.
- In lockstep mode, simulated time is frozen while the agent thinks (B3 S-3). The real-time modes of B3 use wall-clock deadlines and are outside the kernel.
- **Why (CF-02).** D8 §27.6 advances the actor's clock after a private truth stop. If `submit` validated an actor's answer against the kernel `Boundary`, the same answer could be stale in a running twin and fresh in a frozen one, or get a different result after a lost reply, and equal ticket *shapes* could not make the two actor transcripts equal when the ticket or refusal depended on a private key. Was (round 2): `submit` validated against the kernel `Boundary`, refused a stale boundary ("RC-6xx", never numbered), and `AtTick` was checked against the truth frontier.

```rust
pub struct Frontier { pub last: EventKey, pub rounds_this_tick: u16, pub events_this_tick: u32 }

pub struct Boundary { pub frontier: Frontier, pub reason: StopReason, pub open_dps: SmallVec<[DpRef; 4]> }
pub enum StopReason { DecisionPoint, StopRule, Budget, Cancelled,
                      Ended { terminated: bool } }   // true: truth stop (below); false: the scenario horizon
pub struct StopRule { pub until: Option<Tick>,                          // run-until target (privileged; frr-gym)
                      pub on_decision: bool,                            // return at a committed Decision event
                      pub termination: Vec<TerminationPredicateRef> }   // the task's truth-termination predicates (D8 §27.6 rule 4)

impl World {
    pub fn run_until(&mut self, stop: StopRule, sink: &mut dyn ReportSink,
                     cancel: &mut dyn FnMut() -> bool,        // R-2 (E012), polled every 4,096 events
                     budget: EventBudget) -> Result<Boundary, KernelFault>;
    /// Trusted adapter only (frr-gym's private side; R3 review C item 2). `at` is the current private boundary, never
    /// an actor token. Any other boundary is an adapter defect: KernelFault::StaleBoundary, RC-522 (5xx integrity),
    /// because keys referenced to a superseded frontier are a backward insertion. Preflights the whole batch before any
    /// mutation, then atomically records one private status and original ticket per stable action ID. Each status
    /// names queued work, a hold or a terminal disposition. A resubmitted action ID returns its recorded ticket and
    /// changes nothing. Keys go strictly after `self.frontier.last`. On a truth-stopped world actions are held (below);
    /// the stop is never a refusal reason. (Was, r3: "exactly one new private outcome, queue insertion or hold".)
    pub fn submit(&mut self, at: &Boundary, actions: &[AcceptedAction]) -> Result<Vec<ActuationTicket>, KernelFault>;
    /// Privileged (frr-gym's evaluator side). At terminal world closure, closes all outstanding accepted actions once
    /// (queued, deferred or held; r4). Was: "marks every still-held effect cancelled, once".
    pub fn close_held(&mut self, closure: ClosureRef) -> Result<HeldSummary, KernelFault>;
}
// Truth stop (R2; I5 companion edit for D8 §27.6 rule 4). Evaluator data; never serialized into an actor channel.
pub enum RunState { Running, TruthStopped(TruthStop) }
pub struct TruthStop { pub at: EventKey,                       // the committed event whose state satisfied the predicate
                       pub predicate: TerminationPredicateRef,  // registered by the task; outcome type is D8's `Termination`
                       pub frozen_queue: Blake3 }               // digest of the pending queue retained at the stop
// Private action status index (r4): one original ticket and one current status per accepted action ID, persisted in
// the snapshot and the required-output witness (§15.5). Evaluation channel only. Scorer identity at every checkpoint:
// accepted = terminal + outstanding; at terminal closure, outstanding = 0.
pub struct ActionStatusEntry { pub action: ActionId, pub ticket: ActuationTicket, pub status: ActionStatus,
                               pub history: Blake3 /* digest of the legal status history */ }
pub enum ActionStatus {
    Queued { key: EventKey },        // one next scheduled attempt; also an action frozen in the queue at a stop
    Deferred { retry: EventKey },    // deferred at actuation, with its recorded retry key
    HeldAtStop,                      // first submitted after a truth stop; ticket key: None
    Terminal(TerminalDisposition),   // never changes again
}
pub enum TerminalDisposition { Outcome(ActuationOutcome) /* Applied | NotApplied | TimedOut | Partial (r5) */,
                               CancelledAtClosure { last: Box<ActionStatus>, closure: ClosureRef } }
// The held ledger is the HeldAtStop slice of the index (was a separate HeldEffect ledger, r2-r3).
pub struct HeldEffect { pub action: ActionId, pub ticket: ActuationTicket, pub disposition: HeldDisposition }
pub enum HeldDisposition { Held, CancelledAtClosure }
pub struct HeldSummary { pub stop: EventKey, pub held: u32, pub cancelled: u32,
                         pub closed_queued: u32, pub closed_deferred: u32 /* r4 */, pub digest: Blake3 }
```

**The truth-stopped state (DESIGN; I5 companion edit; D8 §27.6 rule 4).** D8 requires "truth stopped, effects held, non-actuation recorded privately", with the actor session continuing until disclosure. The kernel provides that state; D8 owns the closure contract, the actor clock and the report projection for the interval.
- **Entering it.** The task registers its truth-termination predicates (bankruptcy, licence loss, a violated §213.237 or other applicable inspection obligation, mission end; D8's `Termination`) with the privileged `StopRule`. The kernel evaluates them on the committed truth state after every event commit. A predicate that holds is recorded as `TruthStop` inside the same atomic commit (PO-KERN-19), so the stop is part of the committed prefix, the trace and a D0 proof cut (§15.5). Truth actuation stops at once: no later event is popped.
- **While stopped.** Truth time does not advance and no handler runs. The pending queue, including `Observe` deliveries already scheduled before the stop, is frozen and retained intact (`frozen_queue`), for the evaluation record and for `frr-gym`'s closure-contract projection; the kernel neither delivers nor drops those deliveries. `run_until` returns at once with `StopReason::Ended { terminated: true }` at the stop's frontier, without work or fault, and only to `frr-gym`'s privileged side.
- **Private action lifecycle (DESIGN; held effects r3; whole lifecycle r4).** Persist the original ticket and current status under each action ID (`ActionStatusEntry`). A queued or deferred action names its one next scheduled attempt. An action first submitted after a truth stop enters `HeldAtStop` (`ActuationOutcome::HeldAtStop`) with `key: None`, without allocating an event key or modifying the frozen queue. A truth stop retains the tickets and event keys for actions queued earlier, and their events stay in the frozen queue; the evaluator can see that those outstanding IDs were frozen at the stop. Was (r3): only post-stop submissions entered the held ledger, so an action queued one event before the stop, or deferred at actuation, could end the run with neither an actuation result nor a cancellation; (r2): held actions received keys reserved after the stop frontier.
- At authorized terminal world closure, `close_held` gives every outstanding queued, deferred or held ID `CancelledAtClosure` exactly once, with its last status and closure witness (D8 PO-GYM-12 counts the matching actor DPs). Earlier applied, rejected and timed-out outcomes retain their original terminal dispositions. Closure leaves the frozen queue intact. A resumable budget or cancellation boundary leaves outstanding IDs open.
- Actor acceptance, retries, staleness and disclosure follow §27.6, decided on the actor side (§15.4.4 bullets above), so the two twins' actor transcripts cannot diverge through the kernel. Private status, scheduled keys, pending counts and cancellation reasons remain in the evaluation channel. How any of this reaches the actor is D8's closure contract, not the kernel's.
- **What it is not.** A `KernelFault` (RC-52x) makes a run invalid (D8 `StudyError`) and is never a gym outcome; a truth stop is a valid terminal outcome. `Budget` and `Cancelled` boundaries are resumable; a truth stop is not. Belief forks are built from the recipient's `BeliefCut` (D8 §27.8), never from truth, so a particle world never inherits the stop. A truth fork of a stopped snapshot needs `EvalCap` and carries the `TruthStop`.
- **Fixture FX-KERN-9 (truth stop; T-KERN-12, PO-KERN-15).** Twin A crosses a planted §213.237 obligation violation at tick t; Twin B, with identical delivered information, does not. At M1 the planted violation is a declared synthetic inspection breach, so the kernel half runs before WP-49's full §213.237 reducer exists (R3 review C item 1). Drive both with the same actor submissions after t. Expected: A records `TruthStop` at the violating commit, holds every later submission (private ticket `key: None`; the actor receipts of A and B are equal; was "with the same ticket shape as B"), retains its frozen queue digest, and at authorized closure cancels each held effect once; B applies its effects. Mutations that refuse `submit` after the stop, keep executing pending events, drop the frozen deliveries or cancel a held effect twice must each fail. **Extension (R3 review C item 2).** Add a desk cadence that fires after the stop, an answer that is stale on the actor clock, a fixed-tick answer whose tick elapses before private actuation (`TimedOut`, no insertion) and a lost-reply retry across restore. Both actor transcripts must match through disclosure, and each new action ID must have exactly one terminal private disposition. Mutations that allocate a key for a held action, validate staleness against the kernel frontier or give a retried ID a second disposition must each fail. **Extension (r4; BD-0113 owns the stopped-world fixture, BD-0132 the actor comparison).** Before the stop, queue an action for a later tick and defer a second action with a recorded retry key. Submit a third after the stop. Restore, retry the first action ID and repeat terminal closure. All three outstanding IDs close once, no frozen event executes, the original tickets replay and actor transcripts agree through authorized disclosure. The running twin applies the same valid actions on its schedule.

#### 15.4.5 Snapshot-fork injection rules

**DESIGN.**
- A `SealedSnapshot` may be taken at any `Boundary`, including mid-tick. It records the frontier (§15.11).
- `fork(snapshot, branches)` places every intervention at `(t, r+1, Exogenous, target, origin, oseq)` or at a later tick, where `(t, r, …)` is the snapshot frontier and `origin` is the fork call's `Intervention` pseudo-entity (below; round 2 wrote `Intervention(branch)`).
- **One placement rule (round-2 fresh-eyes fix 7).** An `Intervention` requests `InjectAt::NextRound` or `InjectAt::AtTick(t′)` (§15.11). It carries no explicit key; only the kernel assigns one.
  - `NextRound` → `(t, r+1, Exogenous, target, origin, oseq)`.
  - `AtTick(t′)` with `t′ > t` → `(t′, 0, Exogenous, target, origin, oseq)`.
  - `AtTick(t′)` with `t′ ≤ t` is refused with `ForkRefusal::InjectionBeforeFrontier` (RC-610, 6xx gym protocol). To inject at the frontier's own tick, request `NextRound`.
  - The earliest legal key is therefore `(t, r+1, Exogenous, …)`, and anything that would land earlier is refused, which is the boundary App. E.1 states. Nothing is silently moved or reordered. RC-610 was D5's round-0 RC-608, which D8 assigns to "stale belief revision" (App. B.6, ID-42).
- **The key fields (fresh-eyes fix 7).**
  - `origin` is the fork call's intervention pseudo-entity, one per call and shared by its branches: an `EntityKey` of the registered kind `Intervention` (`registries/entity_kinds.toml`), minted at fork time from the snapshot's `SerialCounters`. Sibling branches of one `fork` call start from the same counters, so they share the origin key and their events stay comparable. A later fork of a branch mints a fresh origin, so no origin is reused within a lineage. The branch's identity (branch index and intervention-manifest digest) lives in the world identity and lineage record (§15.5, §15.11), never in a key.
  - `target` is the entity the intervention acts on (`InterventionBody::target`), or the origin pseudo-entity itself for a world-level change.
  - `oseq` starts at 0 on the fresh origin and follows ascending `InterventionId`, so several interventions at the same `(t, round, Exogenous, target)` have one defined order whatever the order of the input slice.
- Children of an intervention event follow the ordinary §15.4.3 rule; an intervention that closes track schedules its `InfraChange` in the same round.
- Pending `Observe(t, r)` events of the snapshot round therefore commit before any injected event, in every branch.
- **FX-KERN-2 extension (fix 7).** From one mid-tick snapshot, request `AtTick(frontier.t)` (refused, RC-610), `NextRound` (lands at `(t, r+1, Exogenous)`) and two interventions with the same target in one branch (ordered by `InterventionId`, both after every pending round-*r* event). Two sibling branches must carry the same origin key. A mutation that silently moves `AtTick(frontier.t)` to the next round, or orders same-target interventions by slice position, must fail.
- Was (round 2): "an intervention whose explicit key is at or before the recorded frontier is refused". `Intervention` had no explicit-key field, so that rule and App. E.1's "anything earlier is refused" disagreed for a key after the frontier but before `(t, r+1, Exogenous)`, and the branch's mapping into the key was unstated.

#### 15.4.6 Zero-time cycle guard

**DESIGN.** Rounds make zero-delay cascades possible, so they are bounded twice:
- **Dynamic guard.** `rounds_this_tick ≤ R_MAX` (default 64; OPEN-KERN-11) and `events_this_tick ≤ E_MAX` (default 2²⁰ = 1,048,576 events in one tick; OPEN-KERN-11; r6b (R6 fresh-eyes #11)). The default is a DESIGN value, chosen so that reaching it takes between a tenth of a continental day's events and all of them (10⁶–10⁷ per day, A-KERN-1) in one millisecond; a legitimate run does not reach it. Any other value is a declared world parameter inside the world identity, so two builds of one world apply the same cap. Was (r0–r6): `E_MAX` with no value or default. Exceeding either raises `KernelFault::ZeroTimeCycle` (RC-523, 5xx integrity). The world stops and a bug report is written. It is never a gym outcome.
- **Static guard.** `registries/zero_delay_edges.toml` lists which event kinds may schedule which others with zero delay. Each row is `{ from = EventKind, to = EventKind, variant }` over the ten top-level `EventKind` variants (§15.5), never payload variants (r6b (R6 fresh-eyes #11); was a list with no row schema). CI computes the strongly connected components of that graph. Every nontrivial component, a self-loop included, must declare one variant, which each of its edge rows names: an integer measure that strictly decreases along the cycle, such as "occupied units in a release cascade". An edge outside every cycle has an empty `variant`. An undeclared cycle fails the build.
- **Registry against the handlers (r6b (R6 fresh-eyes #11)).** Each `Handler` declares in its signature, as `SAME_TICK`, the top-level kinds it may schedule at its own tick (§15.5). CI derives the same-tick edge set from those declarations and fails on any difference from the registry, in either direction, so an empty registry fails as soon as one handler declares a same-tick child. At run time the `EventTxn` preflight rejects a same-tick child whose kind its handler did not declare, raising `KernelFault::ZeroTimeCycle` (RC-523). Was (r0–r6): the registry was checked only for its own cycles, so an empty registry passed the static check.

#### 15.4.7 Hand-traced fixtures and the independent monitor

**DESIGN (B7 `evidence_to_confirm`, adopted verbatim as fixtures FX-KERN-1…3).**
1. **FX-KERN-1.** A committed `Decision(t, 0)` and a pending `Observe(t, 0)`. The agent submits an action that needs a grant. Expected trace: `Observe(t,0)` commits, then `Grant(t,1)`. A build that inserts `Grant(t,0)` fails.
2. **FX-KERN-2.** A snapshot at a mid-tick boundary, forked with an `Exogenous(t)` storm injection. Expected: the injection commits at `(t, r+1, Exogenous)`, after all pending round-*r* events.
3. **FX-KERN-3.** While handling `(t, r, Movement, target = T9)`, a handler schedules `Movement` for train T2 at the same *t*, and T2 sorts before T9. Expected: `(t, r+1, Movement, T2)`.

**DESIGN (PO-KERN-4).** A `FrontierMonitor` in `frr-harness` subscribes to the commit stream and asserts `key_n > key_{n-1}` for every commit. It shares no code with the queue or the key-assignment function.

Its potency test is the B7 case itself. A mutation build restores B2's original behavior (decision grants inserted at the current round). **Two-queue digest parity must still pass on it, and the monitor must fail it.** That shows the monitor sees what digest parity cannot.

**DESIGN (atomic event commit; PO-KERN-19; R1 review C item 2).** The kernel commits the consumed event, the touched state, the child keys, the origin counters, the usage, the staged observations and the new frontier as one unit. A handler stages its writes in an `EventTxn` (§15.5), which may use a staged delta or an undo journal and touches only the affected records. The kernel preflights keys, counters, caps and touched invariants before commit. A refused or faulted transaction leaves no partial write. The report sink reads committed deliveries only. The sealed snapshot (§15.11), the world as the unit of parallelism (§15.16) and B8's monotone frontier are unchanged. GATE-KERN-3 and §36's resumability witness add cancellation and fault injection immediately before commit.

Two fixtures extend T-KERN-12:
- **FX-KERN-6 (executing-key children).** The first event at a new tick requests a same-tick, earlier-phase child. Expected: the child lands in the next round of its parent, `(t, r+1, φ′)`. A mutation that scores children against `last` must fail the fixture.
- **FX-KERN-7 (partial write).** A handler stages a custody write and then emits an invalid child (a backward insertion). Expected: the transaction leaves the prior canonical checkpoint, the queue and the published outputs intact, and the run yields an invalid private run receipt (RC-522). Cancellation and restore at that prior checkpoint reproduce the pre-event digest.

### 15.5 World state, handlers, purity and integer units (CF-03)

```rust
pub struct World {
    frontier: Frontier,
    queue: EventQueue,                   // any correct priority queue (4-ary heap first); key order is total
    net: NetState,                       // unit occupancy, direction locks, route locks, restrictions, work windows
    trains: Arena<Train>, cars: Arena<Car>, locos: Arena<Loco>, crews: Arena<CrewState>, yards: Arena<frr_yard::YardState>,
    serials: SerialCounters,             // per-kind monotone EntityKey mints (snapshotted)
    keys: KeyIndex,                      // EntityKey -> ArenaHandle
    tables: TableSet,                    // content-addressed running-time, headway, dwell and service tables (§15.13)
    rng: RngCtx,                         // world seed + stream-registry digest; holds NO mutable counters
    usage: UsageAccumulators,            // integer per-period accumulators (CF-03, CF-06)
    trace: TraceDigest,                  // rolling BLAKE3 over consumed event keys and payload digests; checkpoint every 4,096 commits; full event bytes only on demand (MF-5)
    witness: D0WitnessCuts,              // state and required-output digests at registered proof cuts (R2 review C item 11; below)
    id: WorldIdentity,                   // scenario, code rev, fidelity manifest, table digests, regime versions, D-class
}

pub struct Event { pub key: EventKey, pub kind: EventKind }   // payload ≤ 32 B, or an index into a side arena
pub enum EventKind { Net(NetEvent), Train(TrainEvent), Car(CarEvent), Loco(LocoEvent),
                     Yard(frr_yard::YardEvent), Crew(frr_crew::DutyEvent), Decision(DpRaise), Observe(ObsEvent),
                     Exogenous(ExoEvent), Intervention(InterventionId) }

pub trait Handler {
    /// Pure in (world slice, event): no clock, IO, ambient RNG, threads, hash-order iteration or allocation-order effects.
    /// Round 1 (R1 review C item 2) replaces round-0 `apply(w: &mut World, ev, fx: &mut Effects)`, which let a
    /// handler write the world before a fallible request, overflow check or invariant check.
    fn prepare(view: &EventView, ev: &Event, txn: &mut EventTxn) -> Result<(), KernelFault>;
    /// r6b (R6 fresh-eyes #11): the top-level EventKind variants, by declaration index, that this handler may schedule
    /// at its own tick. CI derives the zero-delay edge set from these and compares it with the registry (§15.4.6).
    const SAME_TICK: &'static [u8];
}
// EventTxn owns the staged writes to touched state and the Effects below. Only the kernel can commit it
// (§15.4.7, PO-KERN-19). The kernel preflights keys, origin counters, caps and touched invariants first.
// All of the types in this block are private to frr-kernel (§15.3). Leaf crates never see them.
pub struct EventView<'w> { world: &'w World, executing: EventKey }   // read-only typed accessors over committed state
pub struct EventTxn { executing: EventKey, touched: TouchSet, staged: StagedDelta /* delta or undo journal */, fx: Effects }
// TouchSet and StagedDelta are private implementation types of the transaction, not interfaces.
pub struct Effects { pub schedule: SmallVec<[(Tick, Phase, EntityKey, EventKind); 4]>,   // keys assigned by §15.4.3 against the executing key
                     pub obs: SmallVec<[ObsRecord; 2]>, pub usage: SmallVec<[UsageEvent; 2]> }
// Leaf adapter (§15.3 leaf step contract): the kernel's handler for EventKind::Yard calls
// frr_yard::step(&YardState, &dyn frr_yard::YardInputs, executing: EventKey, &YardEvent, &mut frr_yard::YardOutputs)
// (§17.4; R3 review C item 5) and stages the outputs into its EventTxn. YardInputs is read-only: the kernel still owns
// every resource mutation and the clock. The handlers for Crew and Section Gang events follow the same pattern.
// Was (round 2): step(&YardState, &dyn CarView, &YardEvent, &mut YardOutputs), with no reservation or executing key.
```

**Supporting declarations for §15 (DESIGN sketches; r5, CO4-I6-3 type lint).** Each of these names was used in a §15 sketch without a definition. Fields are the minimum the prose relies on.

```rust
// frr-kernel private storage (§15.3 last row)
pub struct Arena<T> { slots: Vec<Option<T>>, free: Vec<u32> }        // slot reuse never leaks into keys or draws (PO-KERN-11)
pub struct BitSet<T> { words: Vec<u64>, of: PhantomData<T> }
pub struct KeyIndex { map: BTreeMap<EntityKey, ArenaHandle> }
pub struct EventQueue { heap: Vec<(EventKey, u32 /* side-arena payload index */)> }   // 4-ary heap in key order
pub struct SerialCounters { pub next: Vec<(EntityKind, u64)> }          // per-kind monotone mints, snapshotted
pub struct TouchSet { entities: SmallVec<[EntityKey; 8]> }
pub struct StagedDelta { writes: Vec<(EntityKey, Vec<u8> /* canonical encoding of the staged value */)> }
pub struct NetState { pub units: Vec<UnitState>, pub segments: Vec<TrafficSegment>, pub routes: Vec<RouteLock>,
                      pub windows: Vec<UnitWorkWindow>, pub restrictions: Vec<UnitRestriction> }
pub struct UnitState { pub occupants: SmallVec<[TrainKey; 2]>, pub reservation: Option<ClearanceReservation>,
                       pub route_lock: Option<GrantId>,
                       pub max_mm_s: Option<u32> /* r6: a cache valid only for all-movement, whole-unit restrictions (§15.6) */,
                       pub in_window: bool }
pub struct CrewState { pub crew: EntityKey, pub members: SmallVec<[EmployeeRef; 3]>, pub train: Option<TrainKey>,
                       pub open_activity: Option<EventKey> /* the §20.5 OpenActivity's opening key */ }
pub struct TableSet { pub running: Blake3, pub headway: Blake3, pub dwell: Blake3, pub service: Blake3 }   // §15.13 digests
pub struct RngCtx { pub world_seed: [u8; 32], pub registry: Blake3 /* registries/frr-streams.toml */ }
pub struct UsageAccumulators { pub periods: Vec<(Tick /* period start */, Vec<(UsageUnit, i128)>)> }
pub struct WorldIdentity { pub scenario: CardDigest, pub code_rev: Blake3, pub fidelity: Blake3, pub tables: Blake3,
                           pub regimes: Vec<(RegimeId, u32)>, pub d_class: DClass }
pub type DClass = Determinism;                                         // D9 §36.2's D0…D4 (r6: was "D9 §34's")
pub struct EventBudget { pub max_events: u64, pub max_tick: Option<Tick> } // declared in frr-core::time (§15.3; r6)
pub enum KernelFault { BackwardInsertion { at: EventKey }, StaleBoundary, ZeroTimeCycle { tick: Tick },
                       Overflow { at: EventKey }, InvariantBreach { po: u16, at: EventKey } }   // RC-522 / RC-523, 5xx integrity

// Event payloads (each ≤ 32 B, or a side-arena index; §15.5)
pub enum NetEvent { GrantCommit { grant: GrantId }, UnitRelease { unit: UnitId, train: TrainKey },
                    WindowOpen { window: u32 }, WindowClose { window: u32 },
                    RestrictionApplied { row: u32 /* immutable UnitRestriction payload index */ },
                    RestrictionCleared { source: SlowOrderId, revision: Blake3 } }   // r6 (R6 review C item 5); was RestrictionChange { unit }
pub enum TrainEvent { Depart { train: TrainKey }, EnterUnit { train: TrainKey, unit: UnitId },
                      ClearUnit { train: TrainKey, unit: UnitId }, BeginStop { train: TrainKey }, Arrive { train: TrainKey, at: NodeRef },
                      BorderPassage { train: TrainKey, crossing: BorderCrossingId } /* r5: splits crew activity, §20.5 */ }
pub enum CarEvent { Attach { car: EntityKey, train: TrainKey }, Detach { car: EntityKey, at: LocRef },
                    Placement { car: EntityKey, notice: PlacementNoticeId }, Release { car: EntityKey },
                    Mechanical { car: EntityKey, disposition: MechanicalDisposition } }
pub enum LocoEvent { Assign { loco: EntityKey, train: TrainKey }, FuelStart { loco: EntityKey, pad: FuelPadId },
                     FuelEnd { loco: EntityKey }, Failure { loco: EntityKey } }
pub enum ExoEvent { Infra { change: InfraChangeId }, Weather { cell: u32 }, MarkOff { employee: EmployeeRef },
                    Emergency { class: ExceptionKind }, Border { input: u32 /* side-arena BorderInput, §16.9 */ } }
pub struct DpRaise { pub principal: PrincipalId, pub kind: u16 /* §15.8 decision-point registry */ }
pub enum ObsEvent { Deliver { record: u32 /* side-arena ObsRecord */ } }
pub struct ObsRecord { pub recipient: PrincipalId, pub channel: u16 /* D8 §27.7 */, pub fact: EventKey, pub body: u32 }
pub enum SinkVerdict { Continue, RaiseDp(DpRaise) }

// Authority (§15.6–15.7)
pub enum AspectClass { Dark, ThreeAspect, FourAspect }
pub struct VersionRange { pub from: u32, pub to: Option<u32> }         // half-open
pub enum Purpose { Run, EnterSiding, HoldMain }
pub struct TrainAtUnit { pub head: UnitId, pub tail: UnitId, pub length_mm: u64, pub stopped: bool,
                         pub intervals: SmallVec<[OccupiedInterval; 2]> /* r7 (DR OP-04): ordered; required inside shared units */ }
// r7 (DR OP-04): a conservative occupied interval along one unit's measure, for a train or a standing cut. Both ends are
// widened outward by the holder's position uncertainty; they are bounds, never point estimates.
pub struct OccupiedInterval { pub unit: UnitId, pub holder: EntityKey /* train or standing cut */, pub from_mm: u64, pub to_mm: u64,
                              pub moving: bool, pub as_of: EventKey }
pub struct AuthorityRules { pub table: Blake3 /* pinned method-of-operation rule data */, pub variants: Vec<ScenarioVariantRef> }
pub struct EnumWitness { pub feasible: Vec<RequestId> /* a progress sequence the rules refused */, pub cut: EventKey }
pub struct TrackTimeWindow { pub units: Vec<UnitId>, pub from: Tick, pub to: Tick, pub source: MowRef }   // §18.6 request

// Timetable, T0 and snapshots (§15.10–15.17)
pub enum UsageUnit { OperatingHours, CarMiles, Mgt, Days }
pub struct AdhesionClass(pub u8);         // frr-micro::table (§15.3; r6): bin of §18's FrictionState under the pinned table compiler
pub enum MicroVariant { T2aPointMass, T2bLumpedMass }   // frr-micro::table (§15.3; r6)
pub enum MaxPlusRefusal { ZeroLagCycle { nodes: Vec<u32> }, Overflow, LagTooDeep { lag: u32 }, NoCycle }
pub struct QoiSet(pub u64);               // bitset over registered T0 QoI codes
pub enum BoxViolation { RhoAbove { segment: SegId, rho_milli: u16 }, NotPeriodic, ExcludedQoi(u16),
                        WorldOutside { fitted_on: WorldSetDigest }, PolicyMismatch(PolicyId) }
pub struct RecordFamily(pub u16);         // registry-backed state or output family code (§15.4.6)
pub struct CoverageByLayer { pub rows: Vec<(Jurisdiction, CoverageLayer, EvidenceColour)> }
pub enum CoverageLayer { Geometry, Rights, Service, Traffic, Boundary }
pub struct StreamNamespace(pub u32);      // frr-core::rng, registered (§15.10; §15.3, r6)
pub enum RangeSpec { Uniform { lo: i64, hi: i64 }, LogUniform { lo: i64, hi: i64 }, Discrete(Vec<i64>) }   // frr-core::rng, integer milli units
pub enum SnapshotRefusal { ForeignWorld, Schema { found: u32 }, Decode }
pub enum OwnerClass { Railroad(RailroadId), Private, Pool }  // frr-core::service (§15.3; r6)
pub enum HandlingKind { Humped, FlatSwitched, Trimmed, Interchanged, Placed, Pulled }
// r6 (R6 review C item 1): `IntervalMilli` moved to §16.4's frr-plan schema, its only users.
```

**Purity rules (DESIGN, enforced by dependency gate and lints; PO-KERN-2).**
- `frr-kernel` has no dependency path to asupersync, `rand`, `std::time`, frankenscipy or any solver crate.
- **FACT (checked).** `fsci-opt` depends on `rand` (`frankenscipy/crates/fsci-opt/Cargo.toml:19`, `rand.workspace = true`). Within frankenscipy only `fsci-conformance` declares asupersync.
- **FACT (Cargo reference, feature unification).** Cargo unifies the features of a package across every dependent in one build. A solver feature on the crate that holds `frr-plan::schema` can therefore be switched on by any other crate in a binary that links both the solver and the kernel, so a module-and-feature boundary does not by itself keep solver code out of the kernel's closure (R1 review C item 6).
- **DESIGN (dependency closure; PO-KERN-2, ID-57).** The gate is checked on the **transitive package closure** rooted at `frr-kernel`, under every shipped application feature selection, including a combined gym-and-solver build. The kernel imports only the solver-free `frr-plan` package (schema, integer checker and `ReplayOracle`). ID-57 makes this structural: the engines, `dispatch` and `decomp` live in the separate `frr-plan-solve` package (§16.4).
- **DESIGN (replay without a cycle; D10b §44.5, BD-0095).** `frr-plan::schema` defines a `ReplayOracle` trait. `frr-kernel` implements it, and a trusted composition injects it into the decomposition code in `frr-plan-solve`. For BD-0216's T-PLAN-1 run that composition is the evaluator composition in `frr-harness`, which D9 §35.2 lets link both pure packages. Any other trusted composition follows §35.2's dependency and custody rules. `frr-agent-ref` links only actor-facing contracts and scoped plan interfaces, so it is never a trusted composition. Dispatcher receives a belief-scoped projection, and the oracle and its private trace stay in evaluator custody (r6, CO6-I6-1; was "the caller (`frr-macro`, `frr-gym` or `frr-agent-ref`)", which put a kernel path in the agent crate). No Cargo edge runs from the planning crates to `frr-kernel`.
- **DESIGN (schema compilation witness, in two stages; R3 review C item 1).** BD-0095 compiles the shared keys (`frr-core::key`), the shared service vocabulary (`frr-core::service`) and the operating-plan schema with a test `ReplayOracle`, with `frr-kernel` absent from its dependency closure, and installs the ID-57 dependency rule (r6, R6 review C item 1). BD-0117 compiles the actual yard step (`frr_yard::step` with `YardInputs`), the crew journal, the maintenance reducer state and the kernel's replay adapter together, after their producer beads exist. Each shared nominal type resolves to its owner in the §15.3 table and in §35.2. One core world-identity digest is used at the schema boundary, and world construction stays in Train Sheet: the kernel decodes D4 §14.3's WP-15 sealed input tables (`OperatingSetup.resources` and `.consists_and_schedule`, with the §12 rights and §13 infrastructure tables) into `NetState`, the entity arenas and the initial queue, and BD-0111 first proves it loads the same committed mini. Test Track names no kernel type (r6, CO6-I2-3 (a); D4 §14.3's `OperatingSetup` replaced `KernelInitialState`, which closed a WP-15 → WP-22 cycle). The integrated witness must reject both a planted leaf-to-kernel import and a second nominal `EventKey`. Was (round 2): BD-0095 alone compiled an import-only composition of interfaces that BD-0100, BD-0103 and BD-0111 had not yet produced. The delivery integrator carries the bead text (§45).
- No `HashMap`/`HashSet` iteration in handlers. No `f32` or `f64` in meso state or meso transition arithmetic.
- Floats are allowed in policies, in T0 and T2, and in reporting. They cross into meso only as quantized data.

**Bounded tracing by default (DESIGN; MF-5, ID-48, GATE-RT-3).**
- **HYPOTHESIS (MF-5 estimate, C049).** Full event tracing costs about 0.7-5.4 TB per 100-pair campaign. The trace-byte meter replaces the estimate once campaigns run.
- **DESIGN (R1 review C item 15).** By default every run retains its canonical replay inputs (seeds, scenario manifest, table set and table revisions), its action log, the required recorded external streams, its checkpoints (the rolling `TraceDigest`, checkpointed every 4,096 commits), its summaries, and explicitly bounded trace samples. Any run's full trace is regenerated on demand by deterministic replay (§15.12).
- **DESIGN.** Retained bytes per run are metered against a budget declared in the campaign card. A sampled interval is reproduced from its pinned checkpoint, and its digest must match the sampled-trace digest at the run's determinism class. Full event rows and per-car diagnostic rows need an explicit campaign storage admission; otherwise they are refused. Required accounting and compliance evidence (duty logs, usage, private outcomes) is kept through its registered reducers and replay receipts, never dropped by sampling. §33 owns the gate (GATE-RT-3) and §39 co-owns it.
- **DESIGN (state and outcome witnesses; R2 review C item 11).** The rolling trace hashes consumed keys and payloads. A defect that omits a final custody update, a fuel debit or a duty-journal write can leave those keys and payloads intact, and a restore-and-continue comparison misses it when no later event reads the changed field. So a D0 receipt carries three separate digests at registered comparison cuts, including a terminal cut:
  - the **event trace** digest (above);
  - a **canonical semantic state** digest covering pending work, outstanding actions, obligations and every other future-relevant record, with cache representation outside the semantic encoding;
  - a **required output** digest covering the usage, activity-journal, private-outcome and report records.

  Hash at bounded cuts, not per event. The proof harness checks any incremental or optimized digest against an independent full canonical scan. The added hashing work and bytes are metered separately in T-KERN-1b (MF-5). §36's PO-DET-3 and GATE-DET-REPLAY consume these witnesses together with the bounded checkpoints.

```rust
pub struct D0WitnessCuts { pub cuts: Vec<ProofCut> }   // registered in the campaign card; always includes the terminal cut
pub struct ProofCut { pub at: EventKey, pub trace: TraceDigest, pub state: Blake3 /* canonical semantic state */,
                      pub outputs: Blake3 /* required output records */, pub families: Vec<(RecordFamily, Blake3)> }
// RecordFamily (a registry-backed u16 code) names a state or output family (custody, fuel, duty journal, obligations, …) so a mismatch reports
// the first differing cut and family; families are registered in registries/d0_record_families.toml.
```

**Integer state and units (DESIGN; spine §7.6, CF-03).**

| Quantity | Kernel representation | Reporting boundary |
|---|---|---|
| Time | `Tick` (newtype over i64 ms; D9 §32.2) | Calendar via tz rule data |
| Position, length, clear length | `u64` mm | feet, miles |
| Speed | `u32` mm/s | mph |
| Mass | `u64` kg | short tons |
| Mass × distance (gross ton-miles) | `i128` kg·mm accumulator | short-ton-miles, rounded once, half-even, remainder carried |
| Fuel | `i64` mL | US gallons, litres |
| Energy at wheel | `i64` J | kWh |
| Money | **not in the kernel** | Paymaster and Tariff price kernel quantities (`i128` minor units with currency) |

**Why `i128` for mass-distance (FACT, arithmetic).**
- One short-ton-mile is exactly 907.18474 kg × 1,609,344 mm = 4,562,413,494,408/3,125 kg·mm, about 1.46×10⁹ kg·mm. That is not an integer, so short-ton-miles cannot be the exact accumulator unit (CF-03).
- BNSF's 2025 gross ton-miles were 1,119,892,875 thousand (B4:278, P8). That is about 1.64×10²¹ kg·mm, which exceeds the `i64` maximum of about 9.2×10¹⁸. An `i128` accumulator holds centuries of continental traffic.

**Weakest-class rule (DESIGN; CF-03).**
- Inputs from other modules enter meso as recorded, quantized event streams with digests: degradation-driven restrictions from §18, or a T2a-live run. Trajectory replay then stays D0 given those streams.
- An integrated run that regenerates them live is certified at the weakest participating class (§15.12).

### 15.6 The authority model inside meso

**DESIGN.** All track is partitioned into **AuthorityUnits**, the meso resource: what trains hold, what PTC enforces and what dispatchers grant. The kernel owns these as **scenario-local resource IDs with versioned span coverage** over Roadbed spans (CF-01). NARN IDs and mileposts remain source or query references only.

```rust
// UnitId(u32), SegId(u32), GrantId and RailroadId(u32) are shared values declared in frr-core::key (§15.3; R3 review
// C item 5); the kernel mints them. Was (round 2): declared here. IlId stays local to the kernel.
pub struct IlId(u32);

// r7 (DR OP-02): the unit consumes D3's factored `ControlState { authority, protection, signals, interlocking, enforcement }`
// (§13.8, I2), each dimension dated, evidenced and independently Unknown. The two enums below survive only as projections
// of it, for dashboards, legacy table keys and B2/B3 continuity; no rule check, regulatory floor or authority compilation
// reads them. Was (r1–r6): `method` and `ptc` were the unit's own state, one exclusive label, which could not represent
// a warrant or OCS authority with ABS protection and a PTC overlay.
pub enum MethodOfOperation { Ctc, Abs, TrackWarrant /* dark */, YardLimits, Interlocking, OtherDeclared(u16) }   // projection
pub enum PtcTerritory { Equipped, Excepted /* e.g. 49 CFR §236.0(d)(2) cases, C-B4-03 */, Unknown }            // projection of enforcement

pub struct AuthorityUnit {
    pub id: UnitId, pub length_mm: u64, pub tracks: u8,
    pub control: ControlState,      // r7 (DR OP-02): D3 §13.8 (I2); the rule-bearing state
    pub method: MethodOfOperation, pub method_colour: EvidenceColour,   // projection of `control`; colour is the weakest
                                    // dimension's (Gauge's colour type, §7.2; E092: rarely Verified, §13 Fieldbook)
    pub capacity: u8,               // 1 for signal blocks and warrant limits; k for restricted-speed yard-limit zones
                                    // (k > 1 needs a SeparationWitness per entry, §15.7 check 1; r7, DR OP-04)
    pub aspect_class: AspectClass,  // None (dark) | ThreeAspect | FourAspect: clear blocks needed ahead (from control.signals)
    pub dispatcher: RailroadId,     // Rights layer (E070): who grants; tenants request from the host
    pub ptc: PtcTerritory,          // projection of control.enforcement (installed, approved, operative)
    pub timing_segment: SegId,      // key into running-time tables (§15.13)
    pub coverage: ResourceCoverage, // CF-01
}
pub struct ResourceCoverage { pub spans: SmallVec<[SpanRef; 2]> /* owned by §12 Roadbed (B1:719) */, pub valid: VersionRange }
pub struct TrafficSegment { pub units: Vec<UnitId>, pub direction_lock: Option<SegmentDirectionClaims> } // single track between control points
pub struct SegmentDirectionClaims { pub direction: Direction, pub holders: BTreeSet<GrantId> }  // nonempty: each live reservation or occupied claim
// R3 review C item 3. Was (round 2): `direction_lock: Option<(Direction, TrainKey)>`, one holder, so clearing the first of
// two same-direction trains could make the segment look direction-free while the second was still in it.
pub struct RouteLock { pub interlocking: IlId, pub conflict_set: BitSet<UnitId> }  // conflicting routes through switches and diamonds
pub struct UnitWorkWindow { pub units: BitSet<UnitId>, pub from: Tick, pub to: Tick, pub source: MowRef /* §18 */ }
pub struct UnitRestriction { pub source: SlowOrderId, pub revision: Blake3 /* the SlowOrder revision's canonical digest */,
                             pub network_version: TwinVersionRef,
                             pub coverage: Vec<(UnitId, SpanRef)> /* intersected slices */, pub applies_to: MovementClassSet,
                             pub max_mm_s: u32 /* zero prohibits passage */, pub from: Tick, pub to: Option<Tick>, pub cause: RestrictionCause }
// r6 (R6 review C item 5): was `{ units: BitSet<UnitId>, max_mm_s, from, to, cause }`, which dropped the source order,
// partial-span coverage and movement selector, so two overlapping orders on one unit could not be applied or cleared
// separately. Grant check 4 (§15.7) and the §15.13 profile both read the rows filtered by movement, coverage and interval.
// r5 (R4 fresh-eyes §1.1 #10, §1.7 #5): was `Restriction`, a name §12.5 also uses for a rights restriction
// (`Right.restrictions`), and `WorkWindow`, the name of §18.6's span-level window (D6), which D7's PossessionPlan uses.
// The kernel's unit-level projections take the qualified names; §12 and §18 keep theirs (I2 hand-off).
// RestrictionCause, SlowOrderId and MovementClassSet are defined with §18's slow order (D6 §18.6), which produces most restrictions.
```

**Constraint layers (DESIGN). Rules are modeled, not redistributed: GCOR and NORAC are copyrighted (E096).** Each behavior cites the public CFR or CROR section it encodes. **Factored reading (r7, DR OP-02).** Each layer reads the `ControlState` dimension it constrains, so the rows below compose on one unit: authority (CTC control-point grants, warrant or OCS limits, yard limits), protection (ABS or none), signals (aspects and cab signals), interlocking (route and approach locking) and enforcement (PTC or another qualifying system, with installed, approved and operative states kept apart). A regulatory floor tests the qualifying capability, installation, approval and operating state, never equality with one composite label. A dimension that is Unknown makes only the rules that read it unknown. Same-direction following separation comes from `protection` and D3 §13.8's `FollowingAuthority` (DR OP-16, I2), and meet spacing from sidings and the authority regime, so the two inputs stay separate (CO7-I2-3 (d)). **Consumer fixture (BD-0114 with I2's D3 §13.8 fixture; confirmed by I2).** Warrant plus ABS plus PTC; CTC plus cab signals plus PTC; OCS within ABS (CROR rule 303(b), I2's FACT); dark authority with a qualifying protection system; and an installed but failed enforcement system each serialize, restore and compile to distinct grant rules (the failed-enforcement case takes the OPEN-KERN-4 degraded path, not "unequipped"). Green control: plain CTC with PTC operative compiles as before. Mutant: deriving grant rules from the `MethodOfOperation` projection must fail the warrant-plus-ABS-plus-PTC case.

| Layer | What it constrains | Kernel mechanism | Public rule anchor |
|---|---|---|---|
| Occupancy | At most `capacity` trains per unit; conflict sets disjoint | Checked on every grant and every committed state (PO-KERN-7) | — |
| CTC | Entry at control points only when the dispatcher lines a route and clears a signal; intermediate signals are automatic | Control-point grants are `Grant`-phase decisions. Automatic blocks are kernel-computed. | 49 CFR 236 (E096) |
| ABS | Signals protect following and opposing moves. The authority to occupy main track comes from a declared overlay (warrant, or timetable and train order). | Units carry aspects; the authority overlay is method data. The carrier-specific overlay is **HYPOTHESIS** rule data. | 49 CFR 236 |
| Track warrant / dark territory | Exclusive authority between named limits; no aspects; restricted-speed sub-zones | One warrant-limit unit, capacity 1, granted whole. Restricted-speed sub-zones are units with capacity k. Running time at the declared maximum authorized speed. | Carrier rules (modeled) |
| Yard limits | Restricted speed, shared occupancy | Unit capacity k > 1, which bounds the count only; every entry into an occupied shared unit also needs a checked `SeparationWitness` (§15.7 check 1; r7, DR OP-04), or the move is serialized. A yard throat (the switches and crossings where leads, ladders and the main converge) is modeled as `RouteLock` conflict sets, as in the Interlocking row: a move through the throat claims its whole conflict set atomically. Lead-to-lead conflicts inside the yard are `LeadSpec.conflicts` (§17.3), and §17.7 treats throat and lead contention as a knee. Round 1 pointed to §17.7 for this rule, which §17.7 did not state (fresh-eyes WP-19 #8). | **FACT** (TC CROR, consolidation of 2026-11-17, read 2026-11-28 from the TC PDF): REDUCED speed is "a speed that will permit stopping within one-half the range of vision of equipment"; RESTRICTED speed adds being prepared to stop short of a switch not properly lined, and in no case exceeding SLOW speed; rule 105 requires non-main-track movement at REDUCED speed, prepared to stop short of the end of track or a red signal. US restricted speed is modeled carrier and 49 CFR 236 rule data. |
| Interlocking | Route locking; approach and time locking | A route grant claims its whole conflict set atomically. Approach and time locking are release delays. | 49 CFR 236 |
| PTC | "Prevent train-to-train collisions, over-speed derailments, incursions into established work zone limits, and the movement of a train through a switch left in the wrong position" (49 U.S.C. §20157(i)(5); FACT, B2 W2, EV-016) | Enforced by construction: (i) entry needs a grant; (ii) tables are compiled with PTC target-braking profiles in equipped territory; (iii) work windows remove units from the grantable set; (iv) route locks. PTC-specific delays (initialization and en-route failures) are `Estimated` exogenous streams (OPEN-KERN-4). | 49 U.S.C. §20157; 49 CFR 236 subpart I |
| Work zones | Roadway worker protection windows | §18's `WorkWindow` enters at `InfraChange` as a `UnitWorkWindow` (r5) | 49 CFR 214 (E096) |
| Speed restrictions (slow orders) | Running time and headway | Restriction index in the table key (§15.13) | 49 CFR 213 speeds by track class (E096); §18 |

**Why AuthorityUnits are aggregated (DESIGN).**
- A switch-level continental graph has O(10⁵-10⁶) objects with mostly absent signal data (E100, E101).
- Units at control points or about 1-2 mile spacing are the resource that dispatch decisions are about.
- Where the method of operation is unknown, the default unit length is a scenario parameter (OPEN-KERN-8), and outputs report the share of `Estimated` units (GATE-KERN-7).

### 15.7 The legal grant set; safety, deadlock detection and feasible progress (C-B2-02)

**DESIGN: one function, two views.** Legality is a pure function of a view of the authority state. The kernel evaluates it on **truth** at actuation time. The gym evaluates the same function on the **actor's dispatcher view**, the occupancy and positions the dispatcher has actually been delivered (§15.8). One code path means the actor is held to the same rules the kernel enforces. Where the views differ (dark territory, report latency, a hidden broken rail), the private truth check decides, and the actor learns the outcome only through reports.

**Crate edges (DESIGN; I5 companion edit for D8 round 2).** `AuthorityView`, `legal_set` and `TruthView` live in `frr-kernel::legal`. The dispatcher view is implemented in `frr-gym`, over a per-recipient `BeliefCut` (D8 §27.8, rule 2 of §27.6), and `frr-gym` already depends on both `frr-kernel` and `frr-belief` (D8 §27.8: it consumes `frr-belief` cuts and owns `ParticleWorld` over `frr_kernel::World`). `frr-belief` therefore has no kernel edge: it imports neither `frr-kernel` nor `frr-gym` (§35.2), and nothing in this section requires one. Round 1 placed `DispatcherView` in `frr-belief`, which would have needed a belief-to-kernel edge for the trait.

```rust
pub trait AuthorityView {                        // implemented by TruthView (frr-kernel) and DispatcherView (frr-gym, over the
                                                 // recipient's BeliefCut; D8 §27.8, §35.2). Round 1 said "frr-belief".
    fn unit(&self, u: UnitId) -> UnitState;      // occupancy, locks, restrictions, windows as this view knows them
    fn train(&self, t: TrainKey) -> Option<TrainAtUnit>;
    fn movement_duty(&self, request: &AuthorityRequest) -> Option<frr_crew::DutyDeadlines>;
    // Some: this request and the DutyProposal compiled for it were evaluated at this view cut (a refusal is a Some whose
    // StartDecision or deadlines refuse). None: required evidence is missing. Truth compiles the proposal from the activity
    // journal (§15.9); DispatcherView compiles it on delivered timekeeping through `frr_crew::check::movement` (§20.5).
    // The actor never supplies a checked suffix. Was (r1–r4): `crew_deadline(t: TrainKey) -> Option<Tick>`, one deadline
    // per train, which cannot tell two proposals with one endpoint apart or missing evidence from "no binding limit"
    // (r5, R5 review C item 1).
}
pub struct AuthorityRequest { pub train: TrainKey, pub units: SmallVec<[UnitId; 8]>, pub purpose: Purpose /* Run | EnterSiding | HoldMain */ }
pub struct GrantChoice { pub request: RequestId, pub reservation: Option<ClearanceReservation> }
pub struct ClearanceReservation { pub unit: UnitId, pub for_train: TrainKey, pub grant: GrantId }   // two-phase reserve then commit, as kernel data; released only by its own grant (R1 review C item 3)
pub struct LegalSet { pub grants: Vec<GrantChoice>, pub view_digest: Blake3 }

pub fn legal_set(v: &impl AuthorityView, reqs: &[AuthorityRequest], rules: &AuthorityRules) -> LegalSet;
```

**A grant is legal when all of these hold (DESIGN).**
1. **Occupancy safety.**
   - No unit exceeds its capacity, and route conflict sets are disjoint.
   - Train length in mm does not exceed the clear length of any unit where the train is to stand clear (siding length against train length).
   - **Separation inside shared units (r7, DR OP-04).** A count and a summed length are not a separation proof. An entry into a unit of capacity k > 1 that holds, or has reserved, another train or standing cut requires a checked `SeparationWitness` (below): the ordered `OccupiedInterval`s of every holder in the unit, the mover's conservative stopping envelope (a `Stopping` bound from §15.13, including reaction and the model error), the applicable visibility basis, and the fouling limits of every turnout in the path. The witness holds when the mover's envelope ends short of the nearest occupied interval or fouling limit in its path, and, where the rule is a range-of-vision rule, when that stopping distance is within the rule's fraction of the visibility basis (for REDUCED and RESTRICTED speed under CROR, one half of the range of vision). Opposing moves in a zone without a `TrafficSegment` direction lock each need the witness against the other's envelope, not only its standing interval. An admitted conservative abstraction (a cut-level interval card with a stated support) may discharge the witness on that support; existing predecessor and headway bounds (§15.13) discharge it only if their admitted envelope covers an unexpectedly stopped predecessor and the visibility case. **Coupling** is a separately authorized controlled-contact operation (`CouplingAuthorization`: target cut, joining speed limit, approach envelope), never a separation failure that happens to be allowed. Without an admitted witness the tier **serializes** the affected movement (treats the unit as capacity 1 for it) or returns a scoped insufficiency, and T-KERN-13 reports the capacity cost of that conservatism. A visibility reduction, an unreported standing cut or any change to a holder's interval invalidates the witness; the kernel rechecks at the event and the mover takes its declared stop (RC-732 on truth; RC-411 on the actor's view). Was (r1–r6): count, length and route locks only. **PO-KERN-21.**
2. **Deadlock avoidance on single track (B2 §9.9, T-KERN-7).** Entry into a `TrafficSegment` is legal only if:
   - the direction is free or matches every live claim (R3 review C item 3). The grant adds its own `GrantId` to the segment's direction claims inside the reservation transaction. Only that membership is removed, on an unused cancellation or on actual tail clearance of the segment, and the direction becomes free when the last member leaves. (Was: "the direction lock is free or already held in the same direction".) A same-direction follower is admitted when its other claims fit; the model neither serializes followers, which would bias corridor capacity, nor frees the direction on the first clearance; and
   - the train holds a clearance reservation at the far end. This is a siding or multi-track unit whose clear length is at least the train length and which is not promised to another train.

   The rule is *sufficient, not necessary*. A saw-by for a train longer than the siding is an explicit multi-step maneuver with its own reservation.
3. **Crew (r5, R5 review C item 1; securement r7, DR OP-07).** For this request and cut, require a complete stopping and duty witness (`AuthorityView::movement_duty`). Compare each required employee's start and projected activity milestones with that employee's applicable limits, including a permitted stop, securement or relief, and final release where counted. Where the envelope ends with equipment left unattended, the permitted stop must be a site where a `SecurementProof` (below) is attainable for the consist as it will stand (grade envelope, hand brakes available, required verification), and the securement work in the `DutyProposal` is the work that proof needs, not a fixed allowance. A stop site without attainable securement support is not a permitted stop for this purpose. Honor each clause's inclusive or exclusive boundary (§20.5 item 7). Truth must establish the witness before grant and recheck it at entry. The actor's view distinguishes an established refusal from missing support. BD-0115 gives two movements the same final-release tick and different operating-stop ticks on opposite sides of an inclusive operating limit; only the earlier stop is admissible, and a one-deadline or one-endpoint adapter fails. It runs the same request through the actor adapter with equal delivered inputs in both twins. Was (r1–r4): "a conservative time to a permitted stop, plus a viable securement or relief plan, ends before the earliest binding activity-specific deadline of every required employee".
4. **PTC, rights, windows and the reservation transaction (r1; rights r4).**
   - At entry, check the simulated enforcement envelope and the current restriction revisions applicable to this movement on the traversed coverage (r6, R6 review C item 5): take the minimum cap of the active `UnitRestriction` rows whose selector, slices and interval match, and refuse passage where one caps at zero. No unit in the request lies in an active work window or beyond a PTC-enforced limit.
   - **Movement rights (r4).** The requested units must form an ordered continuation from the train's current position under its issued operating leg. Check each unit's mapped span and direction, the actual operating carrier, the permitted action and traffic, and the applicable time interval against the leg's pinned rights witness (§12.7). Use the same predicate at grant and entry on the corresponding view. If permission expires before an unused entry, hold or replan and retain existing occupancy until actual release. The kernel checks only the spans and scope of the requested grant; Trip Plan's checker verifies the whole itinerary (§16.6), so a repair can name the affected leg, the missing predicate and the carrier that could perform it.
   - In **one** kernel transaction, acquire the move's route conflicts, its physical track slot and its usable clearance or receiving capacity. For a cut, also acquire the downstream space, crew, engine and lead where its declared operation requires them. The planning crates still propose their own work; only the kernel acquires.
   - Revalidate the reservation at use. Tail clearance or a typed cancellation releases only the claims still owned by that grant (`GrantId`). Expiration of an unused reservation releases no occupied track.

**Separation and securement witnesses (DESIGN; r7, DR OP-04 and OP-07).** Both are kernel data in `frr-kernel::legal`, evaluated by the same pure function on truth and on the actor's view (one code path, above). Neither creates a synchronous omniscient signal: the actor's view holds only delivered positions, delivered brake and securement reports and its own actions, and truth's recheck stays private (RC-732, RC-733).

```rust
pub struct SeparationWitness { pub unit: UnitId, pub mover: TrainKey, pub holders: Vec<OccupiedInterval> /* ordered along the unit */,
                               pub envelope: StoppingEnvelope, pub visibility: VisibilityBasis, pub fouling: Vec<FoulingLimit>,
                               pub basis: SeparationBasis, pub cut: EventKey }
pub struct StoppingEnvelope { pub max_mm_s: u32, pub stop_mm: u64 /* conservative, incl. reaction and model error */,
                              pub bound: (TableKey, BoundUse) /* the §15.13 Stopping row it reads */ }
pub enum VisibilityBasis { RangeOfVision { range_mm: u64, fraction_milli: u16 /* 500 for CROR REDUCED/RESTRICTED */, source: EventKey },
                           Declared { range_mm: u64, card: CardDigest }, Unknown /* no witness: serialize */ }
pub struct FoulingLimit { pub turnout: SwitchRef, pub unit: UnitId, pub at_mm: u64 }
pub enum SeparationBasis { Intervals, AdmittedAbstraction { card: CardDigest, support: Blake3 }, Serialized }
pub struct CouplingAuthorization { pub mover: TrainKey, pub target: EntityKey /* standing cut */, pub joining_mm_s: u32,
                                   pub approach: StoppingEnvelope, pub grant: GrantId }   // controlled contact, separately granted

// Unattended equipment holds only under a committed proof. Compliance evidence and modelled holding adequacy are
// separately labelled: a proof can be compliant and still fail the physics check, or the reverse.
pub struct SecurementProof { pub id: SecurementId, pub consist: ConsistRevision /* the cut or train revision as it stands */,
                             pub site: OccupiedInterval, pub grade: GradeEnvelope, pub means: Vec<SecuringMeans>,
                             pub verification: Option<SecurementVerification> /* None → not yet complete */,
                             pub air: AirState, pub rules: Vec<LawVersionId> /* e.g. 49 CFR 232.103(n) rows; Rule Book §26 */,
                             pub adequacy: HoldingAdequacy, pub committed: EventKey }
pub struct GradeEnvelope { pub profile: ProfileDigest, pub max_grade_ppm: i32 /* worst case over the site */, pub support: GradeSupport }
pub enum SecuringMeans { HandBrake { car: EntityKey, state: HandBrakeState /* D6 §18.4; only Operative counts, from a hand-brake finding or test */ },
                         LocomotiveHandBrake { loco: EntityKey }, Alternative { kind: u16 /* registered device or method */, rule: LawVersionId } }
pub struct SecurementVerification { pub procedure: LawVersionId, pub by: Vec<EmployeeRef>, pub at: EventKey,
                                    pub air_released_hold: bool /* hand brakes shown to hold with the air brakes released */ }
pub enum AirState { ConnectedToAir { source: EntityKey }, PipeVented, EmergencyIsolated /* (n)(11)(ii)-style branch, rule data */ }
pub enum HoldingAdequacy { Modelled { required_n: u64, provided_n: u64, card: CardDigest }, NotModelled /* compliance only */ }
pub enum SecurementInvalidation { ConsistChanged, Moved, MeansChanged { car: EntityKey }, GradeChanged, AirChanged, ConditionChanged }
pub struct SecurementRelease { pub proof: SecurementId, pub at: EventKey, pub charged: PneumaticChargeEvidence /* §15.13 state or test */ }
pub enum PneumaticChargeEvidence { State { digest: Blake3 /* PneumaticState at the cut, §15.13 */ }, Test(BrakeTestReceiptRef /* §17.4 */),
                                   ConnectedSource { source: EntityKey } }
```

- **SecurementProof rules (PO-KERN-22).** Leaving equipment unattended requires a committed, complete proof for its current consist revision. The proof is invalidated, as listed in `SecurementInvalidation`, by a consist change (cars added or removed, a cut detached), any movement, a change to the means (a hand brake found inoperative), a changed grade hypothesis for the site, a change of air state, or a declared condition change. Release is its own checked transition (`SecurementRelease`): it requires known adequate brake charge before hand brakes come off, and a reattachment to a charged trainline is a release followed by a new consist revision. Securement work in a `DutyProposal` is the work the proof needs (number of hand brakes, verification, any second qualified person the rule requires), so a crew's securement time comes from the proof, never from a fixed allowance. Standing cuts in yards (§17) use the same proof, with any yard-specific alternative (a mechanical device on a classification or repair track) as a rule-data branch.
- **FACT (49 CFR 232.103(n), eCFR current, read 2026-11-28).** "(1) A sufficient number of hand brakes, to be not fewer than one, shall be applied to hold the equipment unless an acceptable alternative method of securement is provided pursuant to paragraph (n)(11)(i) of this section. Railroads shall develop and implement a process or procedure to verify that the applied hand brakes will sufficiently hold the equipment with the air brakes released." (2): except for equipment connected to a source of compressed air or under (n)(11)(ii), the brake pipe is reduced to zero and vented before the equipment is left unattended, and "A train's air brake shall not be depended upon to hold equipment standing unattended (including a locomotive, a car, or a train whether or not locomotive is attached)." (5): "Any hand brakes applied to hold unattended equipment shall not be released until it is known that the air brake system is properly charged." (6)–(8) add requirements for trains or standing cars with a loaded PIH tank car or 20 or more loaded tank cars of listed hazardous materials; (11)(i) admits mechanical securement devices within a classification yard or repair track. The US rows are Rule Book's (§26); Canadian and Mexican securement rules enter as their own rows, synthetic until read (OPEN-KERN-12).
- **Counterexample (OP-07).** A crew runs out of hours near two stop sites, one on a grade inside the proof's support with enough operative hand brakes, one on an unsupported grade interval. A fixed "securement takes x minutes" rule admits both. Fixture **FX-KERN-12** (PO-KERN-22): add a detached cut (the proof on the original consist is invalid for both pieces), an inoperative hand brake found at verification, a changed grade hypothesis for the site, a long unattended interval, and reattachment to a charged trainline (release then a new revision). Green control: the supported site, with verification complete, admits the stop and the crew's securement milestone. Mutant: the fixed-allowance rule must fail on the unsupported site and on the detached cut.
- **Counterexample (OP-04).** A same-direction follower at 15 mph (6.7 m/s) approaches a stopped cut inside a long shared yard-limit unit. Both fit the unit's count and total length and satisfy the direction lock. With a declared 0.3 m/s² conservative deceleration and 10 s reaction, the follower's stopping envelope is about 142 m (illustrative values, not a rule): admitted only where the stopped cut is beyond that distance and within the visibility basis. Fixture **FX-KERN-11** (PO-KERN-21): opposing shoves in a zone without a direction lock; the follower and stopped cut; equipment fouling a turnout; a permitted coupling (`CouplingAuthorization`); a visibility reduction after grant; and a snapshot and restore while two independent movements share the zone. Green control: two non-intersecting protected moves in the same unit pass. Mutant: the count-and-length-only check must fail the follower case.

**Three separate obligations (DESIGN; C-B2-02).** B2 had one combined obligation, "Legal = safe ∧ deadlock-free", with a wait-for-graph check after every Grant phase. B7 showed that a world where no grant is ever admissible never runs that check, so a stopped world passes. The plan therefore states three obligations under named assumptions:

| Obligation | Statement | Checked when | Assumptions | PO |
|---|---|---|---|---|
| Occupancy safety | No committed state has a unit over capacity or overlapping conflict sets | Every commit (assert) and in property tests | none | PO-KERN-7 (was B2 PO-SAFE-01) |
| Deadlock avoidance | No grant creates a circular wait | Every grant; fuzzed by T-KERN-7 | single-track segments with declared reservations | PO-KERN-8 (was B2 PO-SAFE-02) |
| Deadlock detection | Any circular wait among trains with open requests is detected, *whether or not any grant occurs* | At every `Observe` phase, and when no `Movement` or `Release` event is pending within the quiescence horizon `H_q` | none | PO-KERN-9 (new) |
| Feasible progress | Where an independent enumerator finds a progress sequence, the legal set is non-empty or the kernel offers a declared maneuver. Where it finds none, the kernel classifies the state explicitly. | On enumerable networks (≤ 8 units, ≤ 4 trains; T-KERN-13), and on bounded wait-for components in large worlds | bounded storage; enumerator independent of `legal_set` | PO-KERN-10 (new) |
| Reservation atomicity | Two grants never both hold the last unit of a resource, a release frees only claims owned by the releasing grant, and an opposing direction stays excluded until the last live same-direction claim on a segment clears | Every grant and release; race fixtures FX-KERN-8, FX-KERN-10, PO-YARD-2, PO-MOW-3 | one kernel reservation transaction per move, cut or possession | PO-KERN-20 (new, R1 review C item 3; extended by R3 review C item 3) |
| Shared-occupancy separation (r7, DR OP-04) | No committed entry into an occupied shared unit lacks a valid `SeparationWitness` or a `CouplingAuthorization`; an invalidating event forces a recheck and the declared stop | Every grant, entry and invalidating event; the §15.7 OP-04 fixture | visibility and fouling limits as declared rule and scenario data | PO-KERN-21 (new r7) |
| Securement (r7, DR OP-07) | No equipment stands unattended without a complete, valid `SecurementProof` for its current consist revision; every invalidation is detected at its event; no release without its checked transition | Every unattend, consist change, movement, release and condition event; the §15.7 OP-07 fixture | rule rows per jurisdiction (§26); holding adequacy labelled separately from compliance | PO-KERN-22 (new r7) |

**Joint use and disjunctive waits (DESIGN; R1 review C item 3).**
- The legal set lists individual candidates against **one** view. Using several at once requires a conflict check against the accumulating transaction, or serialized private rechecks. Two requests can each look legal against a view with one remaining receiving track; only one may commit.
- Progress diagnosis uses resource quantities, alternative requests and independent scheduled releases. A wait-for strongly connected component is a *candidate* for the bounded oracle, not a verdict. A cycle with another viable receiving track, or with a scheduled independent unlock, is distinguishable from the closed ring in FX-KERN-4.
- Blockage is certified only when every admissible escape is blocked in the declared scope. Above the scope cap the class is `Unknown`. The kernel maintains changed-resource wait indexes for speed. The harness keeps the full scan, and periodic independent checks run even when no grant occurs.
- **FX-KERN-8.** Two inbound trains request the last receiving track at the same tick, while a second track is free but too short and a third will clear at a scheduled tick. Expected: exactly one grant commits, the other train holds with an auditable cause ("receiving track short by *n* mm" or "awaiting scheduled clearance"), and the progress class is not `NoFeasibleProgress`. A mutation that assigns the track after the grant must fail.
- **FX-KERN-10 (two holders of one direction; R3 review C item 3).** Two same-direction trains hold claims in distinct units of one single-track segment, and an opposing train requests entry. Expected: the opposing request stays excluded while either claim is live. Cancel the first train's unused reservation, then clear the second train's tail, with a snapshot and restore between the two. The direction frees only when the last claim leaves, and only then may the opposing request commit. Mutations that release the direction on the first clearance, serialize every same-direction follower, or free occupancy when a reservation expires must each fail.

**The three-location ring (B7 counterexample; permanent fixture FX-KERN-4).**
- Three single-capacity holding locations L1, L2 and L3 form a ring. Train A at L1 needs L2, B at L2 needs L3, and C at L3 needs L1.
- No grant is admissible in any order, so B2's post-grant backstop never runs. The world idles to truncation and PO-KERN-7/8 (was B2 PO-SAFE-01/02) pass vacuously.
- Under PO-KERN-9 the first `Observe` builds the wait-for graph A→B→C→A, finds the cycle and classifies it.
- The enumerator confirms that no successor state exists, so the class is `NoFeasibleProgress { origin: Initial }`.
- Positive control FX-KERN-5 is the same ring with four locations and three trains. It is feasible, and a legal dispatcher must make progress.

```rust
pub enum ProgressClass {
    Progressing,
    PolicyIdle { legal: u32 },                                   // legal set non-empty; the policy chose to hold (NeverMove foil)
    RuleBlocked { witness: EnumWitness },                        // progress exists but the legal set is empty: a kernel defect
    NoFeasibleProgress { origin: InfeasibleOrigin, trains: Vec<TrainKey>, until: Option<Tick> },
    Unknown { component_size: u32 },                             // component above the enumeration cap
}
pub enum InfeasibleOrigin { Initial, Disruption { infra: InfraChangeId } }
```

**Classification of infeasible initial or disrupted states (DESIGN).**
- **Initial.** The scenario loader runs the progress check on every wait-for component. An infeasible initial state is refused at load (RC-131, 1xx domain law), unless the scenario is a declared fixture with `allow_infeasible_initial = true`.
- **Disruption.** A washout, outage or work window can trap trains between two closures. That is a real outcome, not a bug.
  - The kernel emits `NoFeasibleProgress { origin: Disruption(id), until }` as a typed world outcome.
  - The actor learns of it through ordinary reports, such as the outage notice and train position reports.
  - Progress resumes when the `InfraChange` clears.
- **`RuleBlocked`.** This is a harness defect, not a world outcome. Either the avoidance rule needs a maneuver, or the kernel is wrong.
- **Conservatism measured (B2 §10 item 5).** On enumerable networks, T-KERN-13 reports the share of feasible schedules that the sufficient avoidance rule forbids. That share biases capacity downward and is printed with every capacity study.

### 15.8 The decision boundary (CF-02) and refusals (CF-07)

**DESIGN: the pipeline.** CF-02 separates private actuation validation from the actor's belief-based proposal interface.

1. **Proposal (actor).** An agent, a foil or a default heuristic sees only its actor channel (B3 §9.5) and proposes actions.
2. **Validation (gym, actor-visible).** `frr-gym` validates:
   - schema;
   - authority;
   - the actor-visible rules on the actor's information set: train length against the *known* siding length (RC-401) and crew hours from *delivered* timekeeping (RC-402) (B3 §9.6). The RC-402 producer is `frr_crew::check` (`check::call` for a crew call, `check::movement` for the `DutyProposal` compiled for a movement request, §20.5; r5). It runs the pinned rule rows over a duty log projected from the recipient's delivered timekeeping, never the truth journal, and returns the refusal with its ranked repairs (round-2 fresh-eyes fix 4; D8 §31.7 row 402).

   A refusal is a function of the actor's information set and the rules only (B3 S-4).
3. **Acceptance.** An accepted action becomes an `AcceptedAction` with an effect time not earlier than the next round (§15.4.4).
4. **Actuation (kernel, private).** At its `Grant` or other phase the kernel re-evaluates `legal_set` on `TruthView`. It applies the action or records a private outcome.
5. **Outcome reports.** The actor sees consequences only through reports on their declared report clock: a signal that did not clear, a train still at the control point, a crew tie-up notice.

```rust
pub struct AcceptedAction { pub id: ActionId /* stable across retries and restore (§15.4.4) */, pub desk: DeskId,
                            pub principal: PrincipalId, pub body: ActionBody, pub effect_at: EffectTime, pub idempotency: IdemKey }
pub enum EffectTime { NextRound, AtTick(Tick) }      // proposal validates against the actor clock; insertion validates against the private frontier
// R3 review C item 2. At proposal, frr-gym refuses an AtTick at or before the actor clock with RC-604 (ill-typed action,
// §31.7). At private actuation an already elapsed AtTick yields TimedOut, never a refusal and never a retroactive event.
// Was (round 2): "AtTick must be > frontier.t; otherwise refused", with no code (round-2 fresh-eyes fix 7).
pub struct ActuationTicket { pub action: ActionId, pub key: Option<EventKey> }  // evaluation-only; None for holds and private timeouts

/// The action vocabulary the kernel actuates: closed, one variant per kernel-actuated action family (round-2
/// fresh-eyes §4.2 #12). Each payload is validated on truth at its phase.
pub enum ActionBody {
    Movement(AuthorityRequest),                   // §15.7; Grant phase
    Hold { train: EntityKey, until: Option<Tick> },    // a dispatcher hold or its release; Grant phase
    CrewCall(CrewCallAction),                     // §20.5; Crew phase
    YardPlan(YardPlanAction),                     // a logged yard action (§17.3); Yard phase
    CarDesk(CarDeskAction),                       // §16.8 car cycle; Yard phase
    TripPlan(TripPlanIssue),                      // a car-level itinerary (§16.7); InfraChange phase; DP D8 §27.4 `car.itinerary/1` (r6, CO6-I5-6 (c))
    PlanActivation(PlanArtifactRef),              // §16.7 activation attempt; InfraChange phase
    Possession(TrackTimeWindow),                  // §18.6 track-time request, converted to a UnitWorkWindow claim; Grant phase
}
// CrewCallAction is the `crew.call/1` action schema, owned by D8 §27.4 (I5 companion edit, round 3). Its Rust type is
// declared in frr-crew, so `frr_crew::check::call` can read it and the kernel can carry it without a gym edge.
pub struct CrewCallAction { pub job: AssignmentRef, pub employees: SmallVec<[EmployeeRef; 3]>,
                            pub on_duty_at: Tick,              // requested report time; at least call delivery + CallRule.lead (§20.3)
                            pub relief_of: Option<EntityKey> } // the train being relieved, if any; the crew.call/1 schema (§27.4)
pub enum YardPlanAction { BlockToTrack { yard: YardId, plan: BlockToTrackPlanRef },
                          Staffing { yard: YardId, pool: u8, count_by_shift: [u8; 3] } }
pub enum CarDeskAction { AssignEmpty { car: EntityKey, order: OrderId } }   // further car-desk actions arrive with their DP kinds (§27.4)
pub struct TripPlanIssue { pub car: EntityKey, pub trip: TripPlanRef /* a checked TripPlan whose issuing PlanVersionRef is in force (§16.4, §16.7) */,
                           pub replaces: Option<TripPlanRef> }   // round-2 fresh-eyes Flow A #3; how a trip plan enters the kernel (§15.18)

/// Private. Never serialized into an actor channel. Evaluation-only access class (B3 §9.5).
pub enum ActuationOutcome { Applied, NotApplied(PrivateReason), Deferred { until: Tick },
                            HeldAtStop { stop: EventKey },    // R2: the world is truth-stopped (§15.4.4); never applied
                            TimedOut { requested: Tick, at: EventKey },   // R3 review C item 2: the fixed tick had elapsed; no insertion
                            Partial { applied: AppliedPart, rest: PrivateReason } }   // r5 (CO5-I5-1): terminal, like Applied
// r5 (CO5-I5-1; D8 §27.8's crate-private ActuationValidator cites these as §15's). TruthView is the truth-side
// AuthorityView over committed state at the executing key (frr-kernel::legal). PendingEffect is an accepted proposal
// queued after the frontier. AppliedPart is what a multi-part action applied when the rest was refused privately.
// Only YardPlan::Staffing is multi-part. Movement, CrewCall (whole crew reserved atomically, §20.3), CarDesk, TripPlan,
// PlanActivation and Possession apply whole or not at all.
pub struct TruthView<'w> { world: &'w World, at: EventKey }      // implements AuthorityView (§15.7)
pub struct PendingEffect { pub action: AcceptedAction, pub ticket: ActuationTicket, pub key: EventKey /* > frontier */, pub phase: Phase }
pub enum AppliedPart { Staffing { yard: YardId, filled_by_shift: [u8; 3] /* ≤ the requested count_by_shift */ } }
pub enum PrivateReason { UnitOccupied, DirectionLocked, NoClearance, TooLongForStandingUnit, RouteConflict,
                         CrewDeadline,      // RC-720: the movement's stopping envelope ends after a binding deadline
                         CrewCallUndeliverable, // RC-721: on truth a called employee is still within required rest or its quiet period (§20.5)
                         CrewCallConflict,  // RC-722: the call's crew is not reserved on truth: a duplicate member, an overlapping
                                            // employee commitment or an unavailable required craft (§20.3; r6, CO6-I5-6 (a))
                         WorkWindow, PtcLimit }
// Round-2 fresh-eyes fix 4: RC-720 had two meanings (the movement guard here, an undeliverable call in the §27.3
// trace). Each private reason now has one code; D8 §31.7 registers RC-721 and RC-722 (r6).

pub trait ReportSink {                 // supplied by frr-gym; deterministic; called at Observe
    fn deliver(&mut self, rec: &ObsRecord, at: EventKey) -> SinkVerdict;   // Continue | RaiseDp(DpRef)
}
```

**Report timing is part of the trajectory (DESIGN).**
- Truth observation records are produced at `Observe`. Delivery to an actor is a scheduled `Observe` event at `t + latency`. The latency draw is keyed by the latent-life CRN (§15.10) on the report source.
- DPs are raised only by delivered reports, desk cadences, the agent's own watches or plan-exception predicates (B3 S-1). They are never raised by a hidden truth event.
- B2's "run until a pending request needs policy" becomes "run until a *delivered report* raises a DP".

**Twin-A/Twin-B (DESIGN; CF-02; PO-KERN-15).**
- Two worlds receive identical delivered information but differ in truth. Examples: hidden occupancy in dark territory, a broken rail not yet reported, a different latent locomotive life.
- Replay both under the same actor policy. The actor-facing outputs must be identical until the first authorized disclosure (a report that reveals the difference): DP timing, masks, refusals, rewards exposed to the actor and termination metadata.
- The planted-leak battery (T-GYM-3, was B3 T-003) supplies the potency cases.

**Refusal and outcome families (DESIGN; CF-07).** All outward codes come from one registry (`frr-core::refusal`, `registries/refusals.toml`). Kernel-native outcomes map into it, and the families stay distinct. B2's `FRR-REF-1xx` kernel codes collided with B3's family meanings, so they are re-keyed:

| Kernel-native outcome (B2 code) | Family (D8 §31.7 names) | Code (B3 code, or registry code per App B.6 / ID-42) | Who sees it, and when |
|---|---|---|---|
| Train longer than the standing unit, when the actor knows the siding length (B2 -104) | Actor-visible safety (4xx) | RC-401 (B3) | Actor, synchronously at proposal |
| Crew would exceed hours during the movement or call, predicted on *delivered* timekeeping (B2 -120, split by information set; the prediction half) | Actor-visible safety (4xx) | RC-402 (B3), produced by `frr_crew::check` (§20.5) | Actor, at proposal |
| Crew assignment under the Mexican regime with no loaded crew-duty profile (ID-10) | Actor-visible safety (4xx) | RC-406 (D8 §31.7; rule in §20.4) | Actor at proposal; the kernel's actuation copy is a defence that should never fire |
| Consist and route have no admitting `EquipmentRouteCompatibility` receipt on the actor's view: refused, restricted beyond the request, or insufficient evidence (§16.6; r7, DR OP-03) | Actor-visible safety (4xx) | **RC-410** (new r7; D8 §31.7 and App. B.6 rows handed off) | Actor, at proposal, with the binding span, vehicle and missing evidence |
| Shared-occupancy entry with no `SeparationWitness` on the actor's view (§15.7 check 1; r7, DR OP-04) | Actor-visible safety (4xx) | **RC-411** (new r7) | Actor, at proposal; repair: serialize, wait or request a controlled coupling |
| Equipment left unattended, or securement released, without a valid `SecurementProof` on the actor's view (§15.7; r7, DR OP-07) | Actor-visible safety (4xx) | **RC-412** (new r7) | Actor, at proposal |
| Local work order with no executable `ManeuverWitness` (§17.6; r7, DR OP-05) | Actor-visible safety (4xx) | **RC-413** (new r7) | Actor, at proposal, with the blocked maneuver step |
| Crew assignment whose duty history is `DutyHistory::Missing` for a clause it needs (§20.5; r7, DR OP-10) | Actor-visible safety (4xx) | **RC-414** (new r7); the plan-time form is the finding `HistoryMissing` | Actor, at proposal, with the clause and the missing support interval |
| Mexican crew-rule profile loaded but lacking a legal-premise witness for the legal scope it claims (§20.4; r7, DR P-01) | Actor-visible safety (4xx) | **RC-415** (new r7; the single code for this case, active under ruling ID-58 (b); it checks D7 §26.3's `MxLegalPremise` entries; RC-406 keeps the missing-profile case) | Actor, at proposal; scenario author at load |
| Equipment–route compatibility fails on truth at entry (for example, an actual lading height or car order the actor's view did not show) | Private actuation (7xx) | **RC-731** (new r7) | Evaluator only; the actor gets later reports |
| Separation witness fails on truth at entry (an unreported standing cut, visibility reduced below the envelope) | Private actuation (7xx) | **RC-732** (new r7) | same |
| Securement proof fails on truth (an inoperative hand brake, a grade hypothesis outside the proof's envelope) | Private actuation (7xx) | **RC-733** (new r7) | same |
| A maneuver step fails on truth (runaround occupied, switch out of service, cut order differs) | Private actuation (7xx) | **RC-734** (new r7) | same |
| Unit over capacity (B2 -101) | Private actuation | **RC-701** | Evaluator only; the actor gets later reports |
| Direction lock held (B2 -102) | Private actuation | **RC-702** | same |
| No clearance reservation (B2 -103) | Private actuation | **RC-703** | same |
| Too long for standing unit, on truth (B2 -104) | Private actuation | **RC-704** | same |
| Route conflict (B2 -105) | Private actuation | **RC-705** | same |
| Crew deadline on *actual* duty (must-stop guard on a granted movement; the truth half of B2 -120) | Private actuation (7xx) | **RC-720** (was D5 RC-706, tombstoned) | same |
| Crew call undeliverable on truth: a called employee is still within required rest or its quiet period (§20.5) | Private actuation (7xx) | **RC-721** (D8 §31.7, round 3; was folded into RC-720) | same |
| Crew call not reserved on truth: a duplicate member, an overlapping employee commitment or an unavailable required craft (§20.3) | Private actuation (7xx) | **RC-722** (D8 §31.7, r6, CO6-I5-6 (a); was an unnumbered "distinct conflict cause") | same |
| Fixed requested tick already elapsed at private actuation (`EffectTime::AtTick`) | — (not a refusal) | `ActuationOutcome::TimedOut` | Evaluator only; the actor learns through reports |
| `AtTick` at or before the actor clock, at proposal | Gym protocol (6xx) | RC-604 (D8, ill-typed action) | Actor, at proposal |
| `submit` called with a boundary other than the current private one (adapter defect) | Integrity (5xx) | **RC-522** (`KernelFault::StaleBoundary`; was "RC-6xx", never numbered) | Bug report |
| Step on an ended world (B2 -110) | Gym protocol (6xx) | RC-601 (B3) | Caller |
| Fork injection before the earliest legal key: `InjectAt::AtTick(t′)` with `t′ ≤` the frontier tick (§15.4.5) | Gym protocol (6xx) | **RC-610** (round-0 D5 RC-608; RC-608 is D8's "stale belief revision") | Caller |
| Deadlock detected (B2 -130) | Private actuation (7xx) | **RC-730** (was D5 RC-521, tombstoned) | Evaluator only; a kernel bug report, the world is marked `invalid` and the run stops |
| Backward insertion | Integrity (5xx) | **RC-522** | Bug report |
| Zero-time cycle | Integrity (5xx) | **RC-523** | Bug report |
| T0 query outside its validity box (B2 -140) | Evidence (2xx) | **RC-241** | Caller |
| Infeasible initial state at scenario load, including a Mexican-regime crew already on duty when no crew-duty profile is loaded (§20.4; label matches D8 §31.7 row 131, r5, CO4-I5-4 (c)) | Domain law (1xx) | **RC-131** | Scenario author |
| No feasible progress after a disruption | — (not a refusal) | Typed world outcome | Actor through reports |

**Why a separate private-actuation family (DESIGN).**
- If private outcomes shared codes with actor-visible refusals, an agent could probe hidden truth by reading refusal codes, the attack ARH-13 audits.
- The 7xx family is evaluation-only by construction, and the registry generator refuses to render it into any actor schema (PO-KERN-16).
- The numbers follow App B.6 and ID-42; the registry owner is §31 (D8). ID-42 settled the families (§40.6 finding 18), so OPEN-KERN-9 stays open only for the adoption receipt (§15.23). RC-608 stays D8's stale-belief code; RC-610 is the kernel's backward fork (was D5 RC-608). Was (r3): "stays open only for the operator's confirmation of the ID-16 families".

### 15.9 Entities: trains, cars, locomotives, crews and yards

**Trains (DESIGN).** A train has:
- an ordered consist of blocks (§16), locomotives and a crew;
- a route, the sequence of timing segments;
- an optional schedule, which makes it T0-eligible for periodic plans;
- a priority class;
- length and mass computed in integers from its cars and locomotives.

**Cars (DESIGN).** Each car has:
- type, load state, length (mm), gross mass (kg) and owner class (railroad, private or pool), which drives car hire in §22;
- **its vehicle basis and lading revision (r7, DR OP-03):** `VehicleBasis` (§16.6: length over strikers, truck centres, axle count, spacings and loads, loaded envelope) and a lading revision that changes whenever weight, height or placement of the load changes, so an `EquipmentRouteCompatibility` receipt binds both;
- **its configuration and conditioning state (r7, DR OP-17):** the suitability-relevant configuration facts from §18's registry (interior lining, outlets and gates, loading configuration; D6 §18.3) and its last-load and cleaning status (§16.8 `Conditioning`), read by `EquipmentSuitability` (§16.6);
- its active trip plan (§16.4);
- a latent bad-order life in car-miles (exogenous stream);
- `yard_visit_ordinal` and a `CarPhase` (the car cycle, §16.8).

About 2×10⁶ cars are affordable in memory (A-KERN-4).

**Locomotives (DESIGN).** Each unit has:
- a power class (the key to TE/DB curves in T2) and a fuel state in mL;
- a latent failure life in operating hours (exogenous stream);
- inspection-due and fueling events;
- consist membership. DP is a consist attribute that selects T2b tables and constrains allowable length and tonnage.

Inspection intervals under 49 CFR 229 are OPEN-KERN-10 (was B2 OPEN-9).

**Crews: HOS on actual duty intervals (DESIGN; C-B2-02).** B2 raised `HosExpiry` at exactly `on_duty_since + 12 h` and let the train stop at the next unit where it could stand clear. B7 showed that this checks the *alarm*, not the law: a crew can receive the alarm at 12 h and keep moving. **FACT (49 U.S.C. §21103(a)(2); B2 W1; B7 C-B2-02).** A railroad may not require or allow a train employee to "remain or go on duty for a period in excess of 12 consecutive hours". The kernel therefore:
1. **Writes a duty log.** It appends a `DutyInterval` (`frr-crew`, §20.5) at every crew state change: report for duty, secure and tie up, deadhead start and end, final release, interim rest. Round 1 (R1 review C item 9): the persisted record is the per-employee activity journal (`ActivityRecord`), and each regime's `DutyLog` is a versioned projection of it, so US limbo is a US classification, not a stored fact. The journal is the actual duty record.
2. **Schedules a must-stop deadline, not an alarm, and admits a movement only with a feasible stopping envelope (R1 review C item 4).** Round 0 kept one crew deadline, `on_duty_since + max_on_duty (+ any active emergency allowance)`. That ignored the more restrictive employee, accumulated duty, a projected mandatory-service limit, qualification expiry and the scope of an emergency provision, and "stop in place" hid braking and securement time.
   - **Per-employee limits.** Extra Board (`frr-crew::plan::deadline`, returning `DutyDeadlines`, §20.5; was cited as `frr-crew::hos::plan`) returns activity-specific limits for each required employee, evaluated on the candidate activity the grant would authorize (a `DutyProposal` the kernel builds from the movement's required work through final release; r4). They come from the actual tour, the duty balances, the applicable rule version and any exception evidence. The kernel uses the earliest binding limit for the operation concerned. The operating deadline (stop moving) is kept separate from the final-release deadline (be released), and the second includes the outgoing crew's remaining required work.
   - **Admission.** Before committing a grant, the kernel checks a conservative time to a permitted stop, including braking, and either relief or an attainable `SecurementProof` at that stop (§15.7; r7, DR OP-07: was "a viable securement or relief plan", which a time allowance alone satisfied), as per-employee milestones of the request's `DutyProposal` (`AuthorityView::movement_duty`, §15.7 condition 3; r5), never as one endpoint per train. It rechecks at movement entry and at any event that invalidates those assumptions. A same-tick movement cannot outrun its deadline by sorting before the `Crew` phase, because admission tests the envelope, not the phase. A refused movement is a private outcome (RC-720).
   - **Stopping.** At the envelope's last safe start the train begins its stop, if it has not already stopped clear. A stop on the main is a real consequence: the train occupies its unit until relieved. When the plan changes, physical occupancy is retained until actual clearance.
   - **Disruption.** If an exogenous disruption defeats the admitted envelope, the kernel executes the declared simulated response and records the realized motion, work and any applicable violations. Their private evidence is kept for scoring, and reports are delivered on their own clocks. The guard is a planning obligation, not a guarantee that the world cannot produce a violation (A-KERN-10).
3. **Classifies subsequent activities under the applicable regime.** Time awaiting or in deadhead transportation to final release is neither on duty nor off duty (§21103(b), (c)). In US train service, qualifying waiting and deadhead to final release are limbo, but **actual securement by the outgoing crew is duty**. **FACT (FRA securement final rule, 80 FR 47350, 2015-08-06, hours-of-service discussion).** FRA distinguishes an employee legitimately waiting for deadhead transportation, which is limbo, from one required or allowed to remain on a train after the duty limit solely to perform securement, which is covered service. The relief crew's deadhead *to* the assignment is its own duty.
4. **Hands the factual journal to an independent verifier (amended by R2 review C item 2).** `frr-crew::verify` (a sibling of the shared `frr-crew::hos` schema module, §20.5; was cited as `frr-crew::hos::verify`) classifies and checks the actual activities online at every `Crew` phase and offline in the harness (§20.5). PO-KERN-18 covers admissible envelopes and the declared response when a late disruption defeats one. PO-CREW-1 covers the verifier's ability to tell compliant operation from a realized violation. A realized violation goes through the truth stop and actor closure in §§26–27, not through an integrity fault: a run in which a declared late disruption produces a scored violation is a correct run. Was (round 1): PO-CREW-1 required that the verifier "never finds a violation in any kernel-produced log", which contradicted step 2.

**Emergency provisions are explicit scenario inputs (DESIGN; C-B2-02).** The §21103(d) wreck or relief train allowance and the casualty and unforeseeable-cause exceptions in §21103(b) and (c) can be activated only by an exogenous world event classified as qualifying, such as a scenario-declared wreck. No agent action can create one. Details are in §20.4.

**Yards (DESIGN).** Yards are kernel entities with their own event types, implemented in `frr-yard` (§17.4). The kernel owns the clock, the queue and the cars. `frr-yard` owns station logic and yard plans.

### 15.10 RNG: latent-life CRN, stable draw keys and potency (C-B2-03)

**DESIGN (lift).**
- Lift the `fs-rand` Philox4x32-10 integer core with its KAT (known-answer test) as a Wave-0 lift with a provenance header and a `registries/lifts.toml` guard (B2 §9.4, R1 §5.1).
- Distributions are replaced by `IntQuantileTable { q: [Tick; 4097] }` or count tables. These are built offline, carry their own digest and are sampled by integer interpolation (D0).

**DESIGN (why keyed counter-based draws and 4,097-point tables; round-2 fresh-eyes justification J11).**
- **Why counter-based and keyed, rather than per-entity seeded streams.** A counter-based generator computes a draw as a pure function of its address: key = world seed, counter = (stream, entity serial, ordinal) (below). A per-entity seeded stream is a sequential generator with a position that has to be advanced.
  - *Nothing to carry.* Per-entity streams would put a generator position for every (entity, stream) pair into each snapshot and fork, about 2×10⁶ cars times several streams (A-KERN-4). A keyed draw needs only the ordinal, which entity state already holds (no global counters, below).
  - *Random access.* A draw for ordinal k is computed without generating draws 0…k−1. A fork, a restore or a tier change can therefore read a locomotive's latent life, or day 300's demand on one OD pair, directly.
  - *Order independence.* The value does not depend on event processing order, on which other entities drew first or on how replications are partitioned across workers. This is the property latent-life CRN needs: an unrelated extra draw in one arm must leave every other entity's draws unchanged. A single sequential stream fails that (the potency control in the table below), and seeded per-entity streams pass it only while seeds and positions are themselves keyed and persisted, which turns them into a slower, stateful form of the same address.
  - *Checkable addresses (r7, DR OP-14).* Every logical draw occupies a unique, checked counter address within its declared key domain. With an injective packing (below, PO-DET-4), two distinct logical requests never alias one counter address, and a request that would alias a prohibited address is refused. Different addresses may return equal values: a `u32` output repeats across enough distinct addresses, and by the birthday effect a repeat is expected after about 2¹⁶ draws, so a full-width permutation property does not make a truncated output injective. Output values are never lifecycle identities and are never deduplicated. Derived seeds give no address guarantee without a separate collision argument. Was: "two distinct addresses never share a draw", which could be read as a promise of distinct sampled values. Fixture (PO-KERN-11): force identical `draw_u32` values at two distinct addresses (a test core returning a constant) and check separate outcomes, lineage and future draws; independently reject two requests packed to one address. Mutant: a cache keyed by drawn value merges the two entities and must fail.
  - *D0.* The Philox block function is integer-only, so its output is bitwise identical across ISAs, and the lifted core's known answers check it (BD-0015).
- **Why integer quantile tables.** Inverse-CDF sampling from a monotone integer table needs no `exp`, `log` or other float library call, whose results can differ across platforms and would break D0 (§15.12). Because the map from `u` to sample is monotone, paired arms that share `u` get comonotone samples, which is the coupling that lets CRN reduce variance for monotone responses (T-KERN-8 measures how much).
- **Why 4,097 points.** 4,097 = 2¹² + 1 knots bound 4,096 equal-probability intervals. The default quantizer splits a uniform `u32` into a 12-bit interval index and a 20-bit interpolation fraction, so sampling is one shift, one mask, one multiply and one shift, with no division. The table is a versioned law (`QuantizerId`, endpoint and tie rules; §36.3). One table is 4,097 × 8 bytes, about 32 KiB.
- **Resolution and tail error (DESIGN; the adequacy claim is HYPOTHESIS).** Each interval holds probability 1/4,096, about 0.024 %. Within an interval the sampled value is linearly interpolated between two exact quantiles, so the quantile error at any level is bounded by that interval's knot spacing, and §36.3 records the measured approximation error in the table's admission receipt. The table's support ends at `q[4096]`, so mass above the 1 − 1/4,096 quantile is represented only by interpolation up to that declared maximum: a heavy tail is truncated there. A card whose use depends on that region (rare extreme delays, the upper tail of a latent life) declares the truncation and the consequence on its card, and its calibration must show that the decision under study does not turn on it. That 4,096 intervals are enough for the meso service-time and latent-life cards is HYPOTHESIS until each card's admission receipt shows it.

**DESIGN (key).** The draw key is `(world, stream, stable_entity_key, ordinal)` (spine §7.7). `DrawKey` is the plan-wide name and lives in `frr-core::rng` (ID-46).

**DESIGN (comparison namespace and logical identities; R1 review C item 7).** The Philox packing below is injective, but injectivity alone does not pair the right exogenous inputs. If branch A creates a spare train before a freight service that both branches run, and branch B creates the shared service first, per-kind mint order shifts the service's serial, or hands the spare train the other arm's freight-service draw. Neither the unrelated-draw fixture nor the arena-slot fixture catches that. So:
- For paired runs, `world` in the draw key is the **stochastic comparison namespace** and seed. The world identity (§15.5) still includes the scenario and intervention manifests.
- Shared opportunities and physical items receive canonical **logical identities** before branch-local execution. Examples: a demand arrival's scenario opportunity, an existing locomotive's physical lifetime, a fixed Roadbed measure bucket. The **comparison manifest** maps these identities to exact, checked draw addresses.
- Genuine branch-only creations use a disjoint namespace derived from the declared intervention and the creation's logical identity. Collisions and range exhaustion are detected before use.
- The mapping is persisted with the snapshot and the action log (§15.11). Event handles or sequential mint order alone never establish a shared stochastic identity. Endogenous mechanisms keep visit ordinals, and the coupling claim for them is limited to comparable visits.
- This specifies, at the point where Train Sheet mints entities, the immutable cross-branch mapping that §36 calls for (PO-DET-4).

**Why the B2 mapping is not used.** B2 mapped the draw onto fs-rand's `StreamKey { seed: u64, kernel: u32, tile: u32 }` with `tile = entity` (EV-013). Its `EntityId` packed kind, generation and arena index, but only 32 bits reached `tile` (B2:668-670, B7 C-B2-03). So draws could follow arena-slot reuse.

The plan's mapping onto the same Philox core is injective by construction:

```rust
pub struct StreamId(u32);                          // from registries/frr-streams.toml
pub struct DrawKey { pub world: u64, pub stream: StreamId, pub entity: EntityKey, pub ordinal: u64 }

/// Philox4x32-10. key = world seed (2 × u32).
/// counter = [ stream,
///             serial bits 0..32,
///             (serial bits 32..48) | (ordinal bits 32..48) << 16,
///             ordinal bits 0..32 ].
/// serial < 2^48 and ordinal < 2^48 are enforced at mint and draw (refusal otherwise). The entity kind is implied by
/// the stream (each stream declares its keying kind; a mismatched kind is refused). No arena index or generation ever
/// enters a draw. The address is unique per logical draw; the returned value need not be (r7, DR OP-14).
pub fn draw_u32(k: &DrawKey) -> u32;

pub struct StreamSpec { pub id: StreamId, pub meaning: &'static str, pub keyed_by: EntityKind, pub exogenous: bool,
                        pub unit: UsageUnit /* operating hours, car-miles, MGT, days */, pub card: CardRef,
                        pub colour: EvidenceColour /* Gauge §7.2 */, pub beyond_card: bool }
```

- **Consequence (stated honestly).** fs-rand's draw-level goldens do not transfer, because the counter layout differs. Only the core KAT transfers. The plan adds its own draw goldens.
- **Span-keyed streams** such as broken-rail initiation by MGT key on Roadbed's `lineage_root` plus a measure bucket, never on a `LinkId` (minted from `frr.link.v2` birth keys, D3 §12.6 A1; this section quotes no link formula), so that a split leaves draws outside the split span unchanged (B1:661, PO-NET-11). The scenario mints one stable serial per `(lineage_root, bucket)`.
- **Exogenous versus endogenous (B2 §9.4).**
  - Exogenous streams depend only on the key, never on policy: latent equipment lives in usage units, weather Markov states per (cell, day) and demand arrivals per (OD, day).
  - Endogenous streams such as service time at a visit use the entity's visit ordinal.
  - Ordinals live in entity state and are snapshotted. There are no global counters.
- **The result is latent-life CRN.** Two policies, or two fork branches, face the same broken locomotives at the same *usage*, the same storms and the same shipments.

**Potency, with the three claims kept separate (DESIGN; C-B2-03).** B2's T-008 (T-KERN-8) potency check, "self-pair variance must be 0 under entity keys and nonzero under naive RNG", is blind. With identical seeds and deterministic actions both designs consume the same sequence, so both give exactly zero (B7). The plan qualifies three claims separately:

| Claim | Test | Potency |
|---|---|---|
| **Stochastic identity** (PO-KERN-11, amended by PO-DET-4 in §36; PO-KERN-12) | Arm B equals arm A plus one *unrelated* extra draw, for example a draw for weather cell W99 that nothing else uses, or an extra service-time draw for a car in another yard. Every other entity's draw sequence must be identical under entity keys. | The sequential-RNG control must differ at the next common entity's draw; otherwise the fixture is blind |
| **Arena-slot stability** (PO-KERN-11) | Branch A scraps car X at t₁ and builds car Y, reusing X's slot. Branch B scraps nothing until t₂. Every car common to both branches draws identically. | A mutation that keys draws on `ArenaHandle` must fail |
| **Creation-order stability** (PO-KERN-11, PO-KERN-14; R1 review C item 7) | Insert an unrelated creation before an opportunity common to both arms, and permute creation order at the same tick. Compare the common opportunity's draws and the unaffected local commit sequence. Verify distinct addresses for independent replacements. | Per-kind sequential mint keying for stochastic opportunities, and branch-address reuse, must each fail |
| **Variance reduction** (TARGET; HYPOTHESIS ≥ 5×) | Var(Δ) of a paired policy comparison over 200 seeds, CRN against independent streams (T-KERN-8) | Measured, not asserted |
| **Decision preservation** | Policy ranking under CRN equals ranking under independent sampling at large n (no CRN-induced bias), with fs-eproc `PairwiseRace` (lifted) | A planted policy pair with a known gap must be ranked correctly under both |

**OPTION (HYPOTHESIS).** Multilevel Monte Carlo across tiers (macro as level 0, meso as level 1) coupled through shared exogenous streams, using the `fs-uq` `mlmc_estimate` contract (B2 §9.4). This is a candidate for capital-study cost after T-KERN-3. Its value is unproven.

### 15.11 Snapshot, restore and fork

```rust
pub struct SealedSnapshot { pub header: SnapHeader, pub body: Vec<u8> /* canonical LE; queue in key order */, pub digest: Blake3 }
pub struct SnapHeader { pub schema: u32, pub world_identity: Blake3, pub frontier: Frontier, pub serials: SerialCounters,
                        pub events_committed: u64, pub trace_digest: Blake3, pub stream_registry: Blake3,
                        pub comparison_map: Blake3 /* stochastic identity map, §15.10 */, pub table_revisions: Blake3 /* §15.13 */ }
pub struct Intervention { pub id: InterventionId, pub at: InjectAt, pub body: InterventionBody }
// Round-2 fresh-eyes fix 7: InjectAt, InterventionBody and ForkRefusal were named but not defined.
pub enum InjectAt { NextRound, AtTick(Tick) }        // no explicit key; the kernel assigns it by the §15.4.5 placement rule
pub enum InterventionBody {                           // each variant is a declared, digested input of the fork's manifest
    Exogenous { target: Option<EntityKey>, event: ExoEvent },          // a scenario-style event (a wreck, a storm cell, a demand shock)
    InfraChange { target: EntityKey /* unit, segment or yard track */, change: InfraChange },  // schedules the InfraChange-phase event
    PlanActivation { plan: PlanArtifactRef },        // an activation attempt checked as in §16.7
    Parameter { target: Option<EntityKey>, param: ParamId, value: ParamValue },   // a declared, registered parameter only
    // r4 (R3 fresh-eyes Flow C #7, §1.3 #6): a §18 possession program forked as a whole (CF-08 paired replay, §22 WindowValuation)
    PossessionProgram { schedule: MowScheduleRef },  // expands to its checked WorkWindows at InfraChange; target: None
    // r4: a capital project that creates entities (a new siding, a second main). New entities are minted from the
    // intervention's stable logical key, so the common opportunities' draws stay identical across the pair (PO-KERN-14).
    Construct { project: CapitalProjectRef /* §25 AFE record */,
                spec: InfraSpecRef /* D3 §12.5 InfraSpec: a dated overlay of proposed spans, units, rights and an in-service
                                      date on a pinned Roadbed projection; r6b (R6 fresh-eyes #4); was "§12 dated span and unit additions" */,
                in_service: Tick /* the InfraSpec's in-service date on this world's clock */ },
    // r7 (DR A-03): remove or change one necessary blocker of a committed wait in the base trace (§15.11 below).
    Mechanism { wait: WaitRef /* the base run's committed wait */, patch: MechanismPatch },
}
pub struct WaitRef { pub entity: EntityKey, pub opened: EventKey, pub cause: WaitCause }
pub enum MechanismPatch { CrewAvailable { at: Tick }, TrackClear { track: TrackId, at: Tick }, PowerAvailable { at: Tick },
                          ArrivalOnTime { train: TrainKey }, CutAccessible { track: TrackId }, PriorityOverride { rule: u16 } }
pub struct WaitDependency { pub wait: WaitRef, pub blockers: Vec<(MechanismPatch, EventKey /* the event that ended it */)> }
impl InterventionBody { pub fn target(&self) -> Option<EntityKey>; }  // None: world-level, keyed on the origin pseudo-entity (§15.4.5)
pub enum ForkRefusal {
    Snapshot(SnapshotRefusal),                                  // ForeignWorld | Schema | Decode, as for restore
    InjectionBeforeFrontier { intervention: InterventionId, requested: Tick, frontier: Frontier },  // RC-610
    TruthForkWithoutCapability,                                 // RC-603: the caller lacks the truth-fork capability (D8 §31.7)
    DuplicateIntervention { intervention: InterventionId },     // RC-604: one id twice in a branch (ill-typed manifest)
    IllTypedIntervention { intervention: InterventionId },      // RC-604: unknown target, unregistered parameter or wrong-kind target
}

pub fn snapshot(w: &World, at: &Boundary) -> SealedSnapshot;
pub fn restore(s: &SealedSnapshot, expect: &WorldIdentity) -> Result<World, SnapshotRefusal>;   // ForeignWorld | Schema | Decode
pub fn fork(s: &SealedSnapshot, branches: &[Vec<Intervention>]) -> Result<Vec<World>, ForkRefusal>; // §15.4.5; lineage recorded
// A ForkRefusal refuses the whole call before any branch is built; no partial set of worlds is returned.
```

- **DESIGN (pattern lift, not code).** The fs-system pattern hashes the description plus parameters into a problem identity and refuses a foreign snapshot. fs-system describes forking as "One opened snapshot resumes into several systems… (a fork)" (`fs-system/CONTRACT.md:233`, EV-011).
- Lifting the pattern only avoids `fs-exec` and asupersync coupling (rule R-1, E012).
- **Counterfactual discipline.** Exogenous randomness is latent-life keyed and ordering is by minted identity, so a fork's only differences are its intervention and that intervention's consequences.
  - PO-KERN-13 (amended, R1 review C item 7): resnapshotting the restored world yields the same canonical bytes, including the stochastic identity map, the outstanding actions and the frontier. Both runs are then continued, and they must reach the same subsequent commit digest. Round 0 asked only that `restore(snapshot(w))` be byte-identical to `w`.
  - PO-KERN-14: forks with identical (empty) interventions give identical digests.
- **Mechanism intervention points (DESIGN; r7, DR A-03; staged M4–M5, after GATE-KERN-4).** §24.3's counterfactual explanations (I4, with E09) and §28's regret decomposition (I5) need interventions that remove or change one named mechanism, not only parameters. The kernel already journals every wait with its `WaitCause` and resource (§16.8 `CarTransition`); r7 adds, from the committed trace, a **wait-dependency view**: for each committed wait, the blockers that were each necessary at its release (incoming lateness, crew expiry, inaccessible cars behind a cut, an occupied departure track, a power shortage, a contractual dispatch priority), each keyed to the committed event that ended it. An `InterventionBody::Mechanism` (below) forks from a snapshot before the wait and removes or changes exactly one blocker at its committed key; a joint intervention is a branch carrying several. The kernel only supplies the intervention points and replays them under latent-life CRN; §24.3 owns attribution (gated by D7's GATE-DEC-5, and D8 §28.4's regret attribution reads the same view; CO7-I4-10 (d), CO7-I5-8 (b)), including interactions (two simultaneous blockers whose separate removal is worth zero and whose joint removal is worth the whole loss), intervention-order disclosure and the actor's information limits.
  - **First demonstration (I4's §24.3 fixture; kernel half here).** A missed connection that needs both an available crew and a clear departure track. Single-blocker branches each recover nothing; the joint branch recovers the connection. Green control: a connection blocked by the crew alone is recovered by the crew branch. Mutant: a decomposition that credits either single cause with the whole loss must fail. Gate: GATE-KERN-10 (below, M5). Kill: none of its own; if the dependency view cannot be built from committed facts without a second classifier, the feature stays out (the trace is the single source).
- **TARGET (A-KERN-4).** A subdivision world is under 1 MB, with a fork under 0.1 ms. A continental world is about 300 MB, with a fork under 50 ms.

### 15.12 Determinism class D0

**DESIGN / TARGET.** The meso kernel is **D0**: bitwise identical across ISAs, given the scenario, the tables, the recorded external streams and the action log (spine §6, D0 "exact"). D0 comes from integer state and integer draws: "exact-integer kernels… integer and uniform random draws" (FrankenRobotics plan:24089, EV-014).

| Component | Class | Why |
|---|---|---|
| T1 meso trajectory replay from (scenario, tables, recorded streams, action log) | **D0** | Integer state and integer draws |
| Content-addressed tables | D0 *as data*; the producer's class is recorded on the table | Quantize at the boundary |
| T2a-table producer, T2b oracle | D2 per ISA (f64, fixed order); D1 if `fs-math::det` is lifted (OPEN-MICRO-2) | Floats |
| T2a-live in fixed point (§15.13) | D0 if PO-MICRO-5 passes | Integer arithmetic |
| T0 macro (LP and queueing in f64) | D2 / D3 | Solver tolerance |
| Policies | Recorded per policy | Weakest input wins for evaluation claims (INV-NUM-06) |
| Gym `fast-training` | D4, learner only; never evidence (E046) | FrankenRobotics §35.2 |

**DESIGN.** Every result prints both classes:
- the **trajectory replay class**, which is D0;
- the **policy-evaluation class**, min(D0, policy, table producer, every participating module) (CF-03).

**The D0 gate (T-KERN-4, GATE-KERN-2; amended by R2 review C item 11).** Matching event-trace, canonical-state and required-output digests (§15.5 state and outcome witnesses) are required at the registered proof cuts across the axes below. Round 1 required identical trace digests only.
- x86_64 and aarch64 (OPEN-KERN-6);
- debug and release;
- 1 and N replication workers;
- VecEnv batch 1 and 256;
- a straight run against snapshot, restore and continue;
- 1,000 seeds.

The potency mutations must each fail at least one axis:
- (i) a `HashMap` iteration in a handler;
- (ii) one `f64::exp` in a service-time draw;
- (iii) backward insertion. This one must be caught by the frontier monitor even though digest parity still passes (§15.4.7).
- (iv) omit a terminal custody write, or change a duty quantity, while every consumed event stays identical. Event-trace equality must still pass. The state or output witness must fail and name the first differing comparison cut and record family.

**KILL-KERN-D0 (was B2 KILL-INT-D0).** If a needed meso law has no integer form, meso drops to D2 per ISA. The plan then states this everywhere, and cross-ISA paired comparisons are refused (RC-607, B3).

### 15.13 Timetable: the micro tier (`frr-micro`)

Timetable compiles running-time, headway and energy tables for meso, and answers on-demand oracle queries. It has two model families, point-mass (T2a) and longitudinal lumped-mass (T2b). Following C-B2-04, **each variant has its own admission rule and performance target**. Full longitudinal micro on every train is deferred, not rejected wholesale.

**Variants (DESIGN; targets are TARGETs with arithmetic).**

| Variant | What it is | Admitted when | Performance TARGET (one core) | Arithmetic | Class |
|---|---|---|---|---|---|
| **T2a-table** (default) | Point-mass train performance calculator (TPC): TE/DB curves, Davis resistance, grade, curvature where geometry permits, speed limits, PTC target-braking. Compiled offline into tables. | Always | Table compile ≥ 1,000 train-hours/s | dt = 1 s at about 100 ns/step is 0.36 ms per train-hour, or about **2,778 train-hours/s**. B2's "about 10⁴" was wrong (C-B2-04). | Table D0 as data; producer D2 |
| **T2a-live** | The same point-mass model integrated per train inside meso along its realized authority timeline, in fixed-point integer arithmetic | A train class fails GATE-MICRO-2 (decision or regret) with tables, or the decision class is energy or fuel | ≤ 0.36 ms per train-hour. If every train were live, continental cost would be about 7.1×10⁴ train-h × 0.36 ms ≈ **25.6 s per sim-day**, about 4.3× the kernel at 1 µs/event. | B7 C-B2-04 | D0 if PO-MICRO-5 passes, else D2 |
| **T2b-oracle** | Longitudinal train dynamics: about 110 bodies, draft-gear and coupler laws, brake-pipe propagation, distributed power. A pure memoized oracle keyed by (consist, route profile, control policy). | Train makeup, DP placement, tonnage rating, in-train force questions | ≥ 500× real time | 60 flop/body/step at about 1 GFLOP/s is about 4.75 s per train-hour, or **about 758× real time** (A-MICRO-1) | D2 (D1 if OPEN-MICRO-2) |
| **T2b-full** | T2b on every train, continental | **Deferred.** Only per class via KILL-MICRO-LIVE. | — | About 3.9 core-days per sim-day (A-MICRO-1) | — |

**T2b oracle content for WP-16's M2 half (DESIGN; values TARGET, drafter-chosen; r4, R3 fresh-eyes §1.4 #3–#4).**
- **Bodies and couplers.** One rigid body per vehicle on the route profile's grade and curvature. Each coupler is a draft-gear element: a slack deadband (declared per car type; synthetic default 75 mm total free slack per coupler pair), then a piecewise-linear stiffness with separate loading and unloading branches (hysteresis), and a declared travel limit beyond which the solid-coupling stiffness applies. Parameters come from the declared synthetic card until a rights-cleared source is admitted (OPEN-MICRO-3).
- **Brake pipe: T2b-simple (r7, DR OP-06; kept as a named model family).** A pneumatic brake application or release propagates from each controlling unit at a constant signal speed. **HYPOTHESIS.** About 250–280 m/s is the commonly cited range for conventional freight brake pipes. The synthetic default is 270 m/s, with 250 and 280 m/s as sensitivity cases. The cylinder build-up follows a declared first-order curve per car type. T2b-simple carries no charge or history state, so it cannot tell a fully recharged train from a partly recharged one.
- **Pneumatic state (r7, DR OP-06; DESIGN).** An admission for a repeated-braking, stopping, long-train or severe-grade decision additionally binds `PneumaticState` (below), or a validated conservative envelope over it, on its stated support; otherwise that scope is refused (`PneumaticSupport::Unsupported`; the table compiler emits no enforced bound and the consumer sees a support gap, as for any unsupported controlled move, PO-MICRO-2). The state covers, per car or per declared car group: brake-pipe pressure and its recovery toward the regulating valve setting; auxiliary and emergency reservoir charge; application or release state and the history of the last applications (time and depth); leakage, located along the train; and equipment makeup (control-valve class, `BrakeEquipmentCondition` from D6 §18.4). Thermal brake state (shoe and wheel temperature, fade) is added where the use case depends on sustained braking, for example a long descending grade. ECP braking applies the command simultaneously; actuator response, communication loss and the fallback mode are modelled separately, so ECP is not one "simultaneous" constant. No full pneumatic CFD is required; a reduced state model is admitted only with its domain and measured prediction error (OPEN-MICRO-5).
  - **FACT (DOT/FRA/ORD-24/18, "Very Long Trains – Phase II, Rack Tests", final report, May 2024; read 2026-11-28 from a copy hosted by railwayage.com, because railroads.dot.gov returned HTTP 403 to a plain tool client; the claim is limited to the reported rack configurations).** Wabtec ran the rack tests at Wilmerding, Pennsylvania, from January to March 2021, with up to 200 control valves, head-end power only, train lengths of 100, 150 and 200 cars and three leakage levels. Brake-pipe, brake-cylinder, auxiliary-reservoir and emergency-reservoir pressures were measured at five positions. At 60 CFM leakage, the full-service last-car cylinder pressure was 3.6 psi lower at 200 cars than at 100 cars, and the train average 2.7 psi lower. Recharge after a release took about 3× longer at 200 cars than at 100. "When subsequent brake applications were made without waiting for the BP pressure at the rear of the train to fully recover, the likelihood of unintended brake releases were higher with longer trains."
  - **Fixture (PO-MICRO-6).** Two otherwise identical trains, one fully recharged and one partly recharged; repeated service applications at short spacing; leakage concentrated at the head and then at the rear; mixed control-valve makeup; ECP with and without a communication loss; braking after a long descending grade. Each case must be distinguished within the model's evidence, or its scope refused. Green control: a single first application from full charge on level track, where T2b-simple and the pneumatic model agree within the declared error. Mutant: a model that keys the stopping bound on train length and signal speed alone must fail the partial-recharge pair.
  - Inspection readiness (`BrakeReadiness`, §17.4) is a compliance record. It does not establish pressure readiness, which is this state.
- **Distributed power.** Synchronous mode mirrors the lead's throttle and dynamic-brake commands at each remote after a declared radio latency (synthetic default 1 s). Independent mode takes a per-group command schedule from the control policy. A lost link holds the remote's last command and then idles it after the declared timeout, as a declared synthetic rule rather than a claim about any operator's equipment.
- **PO-MICRO-4 balance and tolerance (r7, DR OP-13).** The balance is W_external = ΔKE + ΔPE + ΔU_recoverable + W_resistance + W_braking + W_internal_dissipation. W_external is the work of tractive and dynamic-brake effort at the wheel and of any other declared external force, with the sign convention declared once (work done on the train positive). ΔU_recoverable is the change in elastic energy stored in draft gear, couplers in their solid-coupling range and any other modelled spring. W_internal_dissipation is the hysteresis loss of the draft gear (the loop area of its loading and unloading branches) plus any other modelled internal loss. Any further modelled storage is named and included. The residual r = |W_external − (right-hand side)| must satisfy r ≤ ε_abs + ε_rel · G, where G is the declared gross-work scale (the sum of the absolute values of every term's work over the run) and, as TARGETs, ε_rel = 10⁻⁶ and ε_abs = 1 J in the f64 oracle. The analytic two-mass cases match their closed forms within 10⁻⁹ relative error. Was: |W_TE − (ΔKE + ΔPE + W_resistance + W_braking + W_draft-gear dissipation)| ≤ 10⁻⁶ of gross work, which had no stored-energy term and no absolute floor for near-zero gross work.
  - **Counterexample (FACT, arithmetic).** Compress an ideal two-body spring of stiffness 1 MN/m quasi-statically by 1 cm and finish at rest. The input work is k·x²/2 = 10⁶ × 10⁻⁴ / 2 = 50 J; ΔKE, ΔPE and dissipation are zero, so the old residual flagged a physically correct run by the full 50 J.
  - **Fixture FX-KERN-13 (the review's counterexample-suite case 6; r7; BD-0336 runs its stored-energy case at M1 on the two-mass analytic model, and BD-0265 reruns the whole fixture on the T2b oracle).** A load and unload cycle (stored energy returns to zero and the loop area is the dissipation), a run that ends stopped with compressed gear (50 J stored), hysteresis with a nonzero loop area, and a zero-net, near-zero-gross-work case that the absolute floor keeps decidable. Irreversible loss and recovered energy are reported separately. Green control: a closed loop with no hysteresis has zero dissipation and zero net storage. Mutants: the old balance without ΔU_recoverable must fail the stopped-compressed case by 50 J; folding ΔU_recoverable into dissipation closes the sum but must fail the separate report, where the ideal spring's dissipation is 0 J.
- **Model error for outward rounding.** Enforced bounds add a declared model error before rounding outward: max(1 s, 2% of the bound) on headway and occupancy times, and max(5 m, 2% of the distance) on stopping distances, until TA-5 and TA-1 measure a class-specific error. The PTC target-braking curve is a declared synthetic curve per consist class, and a real enforcement curve needs its own source.
- Shortline-1's Davis, TE/DB and grade cards belong to §14 Test Track: `davis:sl1-synthetic/v1`, `tedb:sl1-synthetic/v1` and `profile:sl1-synthetic/v1` (the `ProfileDigest`), with D4 §14.4's hand-checked balancing case (two locomotives in notch 8, 20 loaded cars of 2,760 t on a constant 1.2% grade, v ≈ 11.08 m/s), which joins TA-7's closed forms (r5, CO4-I2-6 (a)). The tables cite the cards by digest. GATE-MICRO-1…3 are filed only after the kernel exists (WP-22), with beads for the T2b oracle and for TA-1, TA-1D, TA-5, T-KERN-1b and T-KERN-2 (I6 hand-off).

**Why fixed point for T2a-live (DESIGN; HYPOTHESIS to verify).**
- Davis resistance is polynomial in speed, and TE/DB curves are tables, so point-mass integration needs no transcendental function.
- A Q32.32 integration in `i64` should keep a live point-mass train inside meso without dropping the run to D2.
- HYPOTHESIS: the fixed-point integrator matches the f64 reference within 1 s per train-hour on the TA-7 closed forms and on T-KERN-2 profiles (PO-MICRO-5). If it fails, T2a-live runs in f64 and the run's class is D2.

**Tables (DESIGN).**

```rust
pub enum EntryState { Stopped, AtSpeed, Approach }
pub enum ExitState  { Stop, Pass, Approach }
pub struct TableKey { pub seg: SegId, pub class: TrainClassId /* includes hp-per-ton band and DP flag */,
                      pub entry: EntryState, pub exit: ExitState, pub restriction: RestrictionProfileId /* canonical profile; 0 = none */,
                      pub adhesion: AdhesionClass }
// Each row value is typed by its semantics (R1 review C item 8): a point estimate (predicted run time, energy, fuel)
// or an enforced conservative bound (minimum headway, occupancy, stopping and securement time) with its rounding
// direction and units. R2 review C item 12 puts the use, bound direction and reference events into the type.
// Round 1's row was (TableKey, Tick /* run */, Tick /* headway */, i64 /* J at wheel */, i64 /* fuel mL */).
pub struct ExpectedDurationMs(pub Tick);              // point estimate: arrival prediction only, never a guarantee
pub struct RunTimeRow { pub expected_run: ExpectedDurationMs, pub wheel_j: i64, pub fuel_ml: i64 }
pub enum MovementMilestone {                          // the reference events a bound is measured between
    Grant, HeadEntry { unit: UnitRole }, HeadAtTimingPoint, StopComplete, TailClear { unit: UnitRole }, SecurementComplete,
}   // r7 (DR OP-07): SecurementComplete is the commit of a valid SecurementProof (§15.7); a Securement bound times the work,
    // it never establishes holding by itself.
pub enum UnitRole { This, Next, Protected /* the unit a following move must not enter early */ }
pub enum EnforcedTimingBound {
    MinSeparation { from: MovementMilestone, to: MovementMilestone, min_ms: Tick },   // rounded up; e.g. minimum headway
    MaxDuration   { from: MovementMilestone, to: MovementMilestone, max_ms: Tick },   // rounded up; e.g. occupancy, stop, securement
}
pub enum BoundUse { Headway, Occupancy, Stopping, Securement, Clearance }
pub struct RunTimeTable { pub quantum_ms: u32 /* 1,000 */, pub rows: Vec<(TableKey, RunTimeRow)>,
                          pub bounds: Vec<(TableKey, BoundUse, EnforcedTimingBound)>,   // sparse, sorted by (key, use)
                          pub tonnage: Vec<TonnageRatingRow>,  // r6 (R6 review C item 4); included in the canonical table digest
                          pub producer: ProducerManifest, pub digest: Blake3 }
pub struct TonnageRatingRow { pub traversal: TableKey, pub basis: Blake3,
                              pub supported_gross_kg: Vec<u64>, pub max_admitted_gross_kg: Option<u64> }
// basis pins the profile, physical makeup and powered units, loading family, control policy and service minimum.
// The upper mass is rounded down if necessary. It applies only on the listed support.
pub struct ProducerManifest { pub variant: MicroVariant, pub code_rev: Blake3, pub cards: Vec<CardDigest>,
                              pub profile: ProfileDigest /* digest of the consumed RailProfile (D3 §12.7, I2): a
                                  rail-elevation hypothesis and line-grade functional reconstructed from terrain evidence
                                  (3DEP/HRDEM/CEM, E091), dated track geometry, StructureIntervals and admitted rail, deck or
                                  portal constraints; US: BD-0305's grade-profile claims (r7, DR OP-01; was "grades from
                                  3DEP/HRDEM/CEM", the terrain surface itself; r6, CO5-I2-4 (c)) */,
                              pub pneumatic: PneumaticSupport /* r7 (DR OP-06) */,
                              pub d_class: Determinism /* D9 §36.2; r6: was the kernel alias DClass */ }
// r7 (DR OP-01): two grade functionals with distinct identities, both computed from the consumed RailProfile.
pub struct LineGrade { pub profile: ProfileDigest, pub from_mm: u64, pub to_mm: u64, pub grade_ppm: i32,
                       pub support: GradeSupport, pub error_ppm: u32 /* correlated along the profile */ }
pub struct TrainGrade { pub consist: ConsistRevision /* frr-core::key; §17.4 */, pub head_mm: u64,
                        pub mass_weighted_ppm: i32 /* Σ m_i·g_i / Σ m_i over the cars' positions */, pub support: GradeSupport }
// Mapping from D3 §12.7's `ProfileSupport` (CO7-I2-3 (b)): `AtGrade`, and `Structure` with a `constraint`, map to
// `Reconstructed`; `Unsupported`, and `Structure` without a constraint, map to `UnsupportedInterval`. The method and
// smoothing scale are D3's own types, carried unchanged (was `method: u16, smoothing_mm: u32`, which needed an
// undeclared conversion from D3's metres and card ID).
pub enum GradeSupport { Reconstructed { method: MethodCardId /* D3 §12.7 */, smoothing_m: u32 /* D3 `smoothing_m`, metres */ },
                        UnsupportedInterval { structure: Option<StructureIntervalRef> /* D3 §12.7 key { span, s0, s1 } of a
                                                                                        StructureInterval (I2); as D6 §18.3 cites it */ } }
// r7 (DR OP-06): pneumatic support of a T2b row, and the state the pneumatic family carries.
pub enum PneumaticSupport { SimpleOnly /* T2b-simple: no charge or history state */, Modelled { model: CardDigest, domain: Blake3 },
                            ConservativeEnvelope { card: CardDigest, domain: Blake3 }, Unsupported }
pub struct PneumaticState { pub per_group: Vec<CarGroupPneumatic>, pub last_applications: SmallVec<[(Tick, u16 /* kPa reduction */); 4]>,
                            pub mode: BrakeMode /* Conventional | Ecp { link: EcpLink } */, pub thermal: Option<ThermalBrakeState> }
pub struct CarGroupPneumatic { pub cars: (u16, u16) /* consist positions */, pub bp_kpa: u16, pub aux_kpa: u16, pub emer_kpa: u16,
                               pub cylinder_kpa: u16, pub leakage: LeakageEvidence /* D6 §18.4 */, pub equipment: Vec<BrakeEquipmentCondition> /* D6 §18.4 */ }
pub enum BrakeMode { Conventional, Ecp { link: EcpLink } }
pub enum EcpLink { Up, Lost { since: Tick } }   // actuator and fallback behaviour are separate card rows
pub struct ThermalBrakeState { pub shoe_c_milli: Vec<i32>, pub since: Tick }   // only where sustained braking matters
```

- **The key (B2 RA-1; amended by R1 review C item 8).** `(segment, train class, entry state, exit state)` plus a **canonical restriction profile** and the applicable **adhesion class**. Round 0 used a restriction index carrying slow orders from §18 as discrete speed caps, compiled on demand. The profile resolves overlapping caps over their actual coverage, from the same movement-filtered `UnitRestriction` slices that §15.7 grant check 4 uses (r6, R6 review C item 5). Common profiles are precompiled and immutable rows are memoized. Any additional state used in an enforced limit is either keyed or conservatively bounded.
- **M1 tonnage producer (DESIGN, BD-0085; r6, R6 review C item 4).** Compile the declared Shortline-1 makeup and load cases using T2a and the pinned traversal support. Admit a ceiling only over supported masses whose checked traversal meets the declared service minimum, including any required start on grade. BD-0096 checks the rating basis and the planned mass on each required traversal, and reports missing support as a finding. In the §14.4 constant-grade control, declare 11 m/s as the synthetic sustaining-speed requirement (DESIGN, not an operating standard). Two powered locomotives with the 2,760 t gross consist pass (power-limited effort 2 × 2,000 kW / 11 m/s ≈ 363.6 kN against 360.9 kN of resistance from the D4 §14.4 cards), and the same consist with one locomotive isolated fails (≈ 181.8 kN). A lookup that accepts either case solely because the travel-time row exists fails. Was: no rating row, so a run-time row for a representative class stood in for the consist's maximum gross mass.
- **Keying on timing segments (between control points or sidings), not NARN arcs.** A-KERN-5: about 5×10⁴ segments × 64 classes × 4 states × 16 B ≈ 0.2 GB, against 1.23 GB for an arc key.
- **Quantization (PO-MICRO-3).**
  - **Point estimates** are rounded to the nearest 1,000 ms, ties to even, so the error is at most half a quantum per row.
  - **Enforced bounds** (minimum headway time, conservative occupancy, stopping and securement times) round **outward**, in the safe direction, after the declared model error is added. Nearest rounding would turn a 1.49 s minimum into a 1 s permission. Direction and units are typed in the row schema.
  - **Reference events (DESIGN; R2 review C item 12).** A required separation (`MinSeparation`) rounds upward after model error is covered. A conservative upper bound on elapsed occupancy, stopping or securement (`MaxDuration`) also rounds upward when it is used to check the time by which completion can be guaranteed. The producer row and every consumer agree on the exact start and end milestones, the row's support, and the world and profile revisions. A producer's "time until tail clear after head entry" can therefore never be read as "time since grant": if entry is delayed after the grant, a bound that starts at head entry moves with the actual entry. Physical claims stay held until the realized release event (§15.7); a bound never releases a unit by itself.
  - **DESIGN.** A following-move bound that refers to another train's passage keys the relevant predecessor and follower properties, or carries a conservative admitted envelope over the predecessor class. The compact travel rows stay the source of ordinary estimates. Enforced entries are stored sparsely by use, and their measured memory cost is reported under A-KERN-5.
  - **PO-MICRO-3 fixture extension.** Delay head entry after the grant while keeping the same table row. The bound that begins at head entry must move with the actual entry. Three mutations must each fail: substituting the expected arrival for a bound, taking the grant as the origin, and releasing at the predicted clearance before the tail clears.
  - Half-even bounds each row's error, but it gives no route-level unbiasedness guarantee when a route reuses the same row. Per-route signed accumulation and its envelope are reported, and TA-1 sees them. TA-1D tests repeated-row bias and a meet that changes at a cutoff. A sub-quantum underestimate of a minimum must fail PO-MICRO-3.
  - The quantum makes table digests robust to float noise across producers. A remaining flip shows up as a digest mismatch. Producer bytes are compared within the declared determinism class. The produced table, not the producer run, is the meso input: Train Sheet consumes admitted bytes and never regenerates the producer during D0 replay.
- **Content addressing (PO-MICRO-2; amended by R1 review C item 8).** The initial table set is pinned in the world identity. A genuinely new restriction profile met during a run uses a precompiled row, a declared conservative admitted fallback, or a forward immutable **table-revision event** whose bytes or artifact digest are recorded in the replay input, committed before any dependent movement uses it. Unsupported controlled moves fail closed and show as visible support gaps (unknown combinations of concurrent restrictions, low adhesion and consist changes). Fixtures: two overlapping restrictions with distinct movement selectors and partially overlapping coverage, the clearance of just one (the other stays effective on exactly its original scope, including after restore), and a cold-cache restore (selectors and coverage r6, R6 review C item 5). Round 0 said only that any table change makes a new world, which left on-demand rows outside D0 replay.

**Resistance, grade and adhesion.**
- **FACT (B2 W3, EV-006; Szanto 2016).** The modified Davis form published in AAR RP-548 is R′ = 1.3 + 72.5/(w·n) + 0.015·V + 0.055·V²/(w·n) lb per short ton (V in mph, w·n in car tons). The original Davis form is R′ = 1.3 + 29/w + 0.045·V + 0.0005·a·V²/(w·n). The RP-548 form "is known to give conservative resistance values". A Pilbara field fit put the A term at about 65% of RP-548. Grade adds 20 lb/ton per 1%.
- **FACT (B2 AN-005).** Fitted B terms can be negative ("-265 N/km/h" in W3). That bounds what "Validated" can mean for energy QoIs.
- **DESIGN.** Curvature resistance enters only where geometry supports curvature. Lidar gives grade, not superelevation, and curvature needs sub-meter linework (E091, R5:187).
- **Grade comes from rail elevation, not terrain (r7, DR OP-01; DESIGN).** Timetable consumes D3's `RailProfile` and `StructureInterval` (§12.7, I2), never a terrain model sampled along a centreline. The 3DEP, HRDEM and CEM interpreters emit terrain evidence; the rail-alignment producer combines it with dated track geometry, `StructureInterval`s, compatible lidar classes and admitted rail, deck or portal constraints, and emits a rail-elevation hypothesis with datum, support, reconstruction method, smoothing scale, correlated error and unsupported intervals. Terrain-only grade on a bridge or in a tunnel is not admitted as measured rail grade; such an interval is `GradeSupport::UnsupportedInterval`, and a decision that depends on it uses a declared scenario envelope or reports insufficiency. A record consumer that asks D3 for grade on an unsupported interval is refused there with RC-221 (D3, I2); Timetable never asks, because it reads the support with the grade. Two functionals carry distinct identities: the **line grade** (`LineGrade`, per profile interval) and the **mass-weighted train grade** (`TrainGrade`, Σ m_i·g_i / Σ m_i over each vehicle's position in the ordered consist), which grade force, tonnage rating, stopping envelopes and potential energy use. A point mass at the head never stands in for a distributed consist in T2b. The correlated profile error propagates along the train, so neighbouring cars do not draw independent grade errors.
  - **Counterexample (arithmetic).** An authored level bridge crosses a valley that falls 20 m over 200 m. Terrain sampled as track gives ±10% apparent grades; assigned whole to a 10,000 t train, that invents about 10⁷ kg × 9.81 m/s² × 0.1 ≈ 9.81 MN of grade force (small-angle). Even a 2 m vertical mismatch over 100 m gives a spurious 2% grade, above Shortline-1's 1.2% ruling-grade control.
  - **Fixture FX-KERN-14 (PO-MICRO-7; the review's counterexample-suite case 7; r7; BD-0337 runs the bridge and tunnel cases at M1 on the T2a producer, and BD-0365 runs the whole fixture at M2).** A level bridge over a valley and a tunnel through a ridge must not inherit the terrain slope. Add a cut and a fill (where a recent ground model captures the roadbed and is admitted on its support), a shifted centreline that lands on a parallel road, a datum mismatch, and a long train straddling a grade transition, where the mass-weighted train grade differs from the head's line grade. Potential-energy change is checked against the reconstructed rail path (PO-MICRO-4). Green control: an at-grade tangent where terrain and rail evidence agree passes unchanged. Mutant: sampling the terrain surface on structure intervals must fail the bridge and tunnel cases.
- **DESIGN.** Adhesion-limited tractive effort reads `FrictionState`, the per-segment stochastic process owned by §18 Section Gang (B6:533). Low adhesion therefore changes both tonnage rating and fuel.
- **OPEN-MICRO-3 (licence; ID-29).** B6:530 says modern Davis coefficient sets are copyrighted [U]. B2 cites the RP-548 coefficients through a public DOT repository paper (W3). Under ID-29, W3's cited formula and arithmetic stay here as an explanatory reference only. Runtime Davis coefficients are scenario data: scenario-supplied, or fitted against admitted public sources. Fixtures use a declared synthetic card. A published coefficient set becomes a packaged default only after Waybill's source-specific rights decision. No copyrighted table is shipped, and the RP-548 text is not redistributed (§37).

**Energy and fuel (DESIGN; B6 H-006 deferred here, B8 §1.6).**
- Wheel energy integrates F·v over the profile. Fuel comes from a locomotive fuel-rate card by notch and time. The card source is OPEN-MICRO-4, and its values are `Estimated` until calibrated.
- **Calibration targets (FACT anchors).**
  - R-1 Schedule 750 gives freight diesel gallons per carrier-year. BNSF 2025 was 1,111,200,197 gal against 1,119,892,875 thousand GTM (B4:278, P8), a derived system average of about **1,008 GTM per gallon**.
  - The EPA NEI rail inventory gives an *inventory-allocated fuel* proxy at county level. It ships first and stays `Estimated` (C-B4-02, B8 §1.4).
  - The CO₂ factor is 10,150 g/gal for every tier (B4:279, P9).
- **The ranking test.** B6 H-006 says fuel, not degradation, moves the most money. It is tested by the T-ASSET-1 (was B6 T-001) R-1 census (Schedule 750 fuel against MOW opex and road capex) with Timetable as the consumer (GB-MICRO-2).
- **HYPOTHESIS (GB-MICRO-1).** Davis uncertainty is mostly an energy problem, not a timing problem.

**Validation posture.** T2b acceptance on published TEDS cases (DOT/FRA/ORD-20/24, B2 W4) is speed within 3 mph and coupler force within ±20% for forces up to about 200 kips. These are the levels TEDS Vol I reports achieving (EV-005). Whether the measurements are published in usable form is OPEN-MICRO-1 (was B2 OPEN-6). Until then T2b outputs are `Estimated`, and TA results are verification only.

### 15.14 T0: `frr-maxplus` and `frr-macro`

**`frr-maxplus` (DESIGN; B8 §5 ruling on fs-tropical).** This is integer max-plus algebra for periodic timetables.
- `fs-tropical` is f64, caps dense matrices at 256 nodes and DAGs at 4,096 (EV-012). A subdivision with 40 trains/day and 20 timing points is already about 800 events per period (AN-003).
- `frr-maxplus` therefore works over `i64` ticks with exact rational λ, sparse CSR storage and no node cap. The algorithm (sparse policy iteration or Karp on CSR) is OPEN-KERN-7.
- Lifted `fs-tropical` Karp is the small-case oracle (≤ 256 nodes).
- **Why period lags (R2 review C item 10).** Round 1's CSR stored a weight and no period lag, so a bare recurrence `x(k+1) = A ⊗ x(k)` made every raw arc cross exactly one period. GB-KERN-2 needs both same-period activities and a fleet-return constraint spanning two or three departures. With an 8 h same-period loading step and a 44 h return that feeds the loader two periods later, the circuit takes 52 h over **two** periods (26 h). Treating both arcs as lag one happens to give 26 h too, but it also gives 26 h when the return lag is three, where the correct value is 52/3 h.
- **DESIGN (source graph).** Each precedence arc stores `(predecessor, successor, elapsed_ticks, period_lag)` and means `x[i,k] ≥ x[j,k−lag] + elapsed_ticks`. Scheduled release times are lower bounds, and the initial history is pinned. An admitted zero-lag subgraph must be acyclic after any explicitly verified equivalence collapse.
- **DESIGN (normalization).** Propagate within-period dependencies in topological order. For the first-order CSR fast path, eliminate zero-lag dependencies and augment the state with earlier periods, keeping the source-arc witness. A raw circuit with positive total lag contributes Σ elapsed_ticks / Σ period_lag to the cycle bound. Accumulated lengths use checked widened arithmetic, and ratios are compared exactly as rationals.
- **DESIGN (two receipts).** (1) Periodic feasibility: check the issued timetable's phase offsets against every original arc at its declared period. (2) Robustness: report critical-cycle slack and the recovery trace from a declared perturbation. Zero slack is an eligible boundary case for periodic feasibility and promises no delay absorption: a critical circuit with zero slack can carry an initial delay indefinitely, and the exact oracle shows that trajectory (Goverde's periodic max-plus model, B2 W7).
- **TA-3 fixture (lags).** Directly unroll an 8 h same-period activity and a 44 h return dependency with lag two, then lag three. Include a separate 8 h loading-track constraint, a pinned release history and a critical zero-slack case. The exact fleet-circuit expectations are 26 h and 52/3 h. The direct unroll, the normalized CSR and meso agree. A mutation that drops arc lags or the release lower bound must fail. These fixtures can land before the large-graph algorithm is chosen under OPEN-KERN-7.
- **Release-only control (r4; BD-0183 compares direct unroll, CSR and meso).** A task released at offset 0 in each 24 h period has a successor with an 8 h lag-zero constraint and no incoming prior-period arc. The successor occurs at 8, 32 and 56 h from the epoch for periods 0–2. A release applied only during initialization fails: an autonomous recurrence can remember the initial value and return ε afterwards while its cycle mean stays correct. Normalization propagates release offsets along lag-zero paths in topological order; augmented history rows receive no release injection. λ still uses the original graph and the CSR cycle witness, and epoch arithmetic is checked before output ticks are built (Goverde 2007, [doi:10.1016/j.trb.2006.02.003](https://doi.org/10.1016/j.trb.2006.02.003), Transp. Res. B 41(2):179–201). App. E.8's homogeneous recurrence is replaced by this definition (I6 hand-off), so there is one definition.

```rust
pub struct PrecedenceArc { pub pred: u32, pub succ: u32, pub elapsed: Tick, pub lag: u16 }   // x[succ,k] ≥ x[pred,k−lag] + elapsed
pub struct PeriodicGraph { pub n: u32, pub arcs: Vec<PrecedenceArc>, pub release: Vec<Option<Tick>> /* offsets from period origin */,
                           pub history: Vec<Vec<Tick>> /* pinned initial periods, one row per lag depth */ }
pub struct NormalizedPeriodic { pub csr: MaxPlusCsr, pub witness: ArcWitness,
                               pub release_path: Vec<Option<Tick>> /* release offsets after zero-lag closure */,
                               pub initial_history: Vec<Tick> /* ordered augmented absolute-tick state */ }
// Zero-lag elimination + state augmentation. Was (r3): `-> Result<(MaxPlusCsr, ArcWitness), MaxPlusRefusal>`.
pub fn normalize(g: &PeriodicGraph) -> Result<NormalizedPeriodic, MaxPlusRefusal>;
pub struct ArcWitness { pub source_arcs: Vec<Vec<u32>> /* per CSR entry, the PrecedenceArc indices it summarizes */ }
pub struct MaxPlusCsr { pub n: u32, pub row_ptr: Vec<u32>, pub col: Vec<u32>, pub w: Vec<Tick> } // absent entry = ε; first-order form
pub struct CycleMean { pub num: Tick, pub den: u32 }       // λ = num/den exactly (Σ elapsed / Σ lag on the source graph)
pub struct CriticalCycle { pub nodes: Vec<u32>, pub mean: CycleMean }
pub fn max_cycle_mean(a: &MaxPlusCsr) -> Result<CriticalCycle, MaxPlusRefusal>;     // checked add; ε handled explicitly
pub fn propagate(g: &NormalizedPeriodic, epoch: Tick, period: Tick, periods: u32)
    -> Result<Vec<Vec<Option<Tick>>>, MaxPlusRefusal>;
// Absolute-tick step k = max(CSR times the prior augmented state, epoch + k*period + release_path).
// Was (r3): `propagate(a: &MaxPlusCsr, d0: &[Tick], periods: u32)`, d(k+1) = A ⊗ d(k) with no release input (r4).
```

- **Validity (FACT/DESIGN; AN-004, EV-018).** Max-plus stability analysis applies to deterministic, periodic, fixed-order plans: the Dutch national timetable case in Goverde 2007 (B2 W7). Much North American freight runs on demand or by tonnage, so `frr-maxplus` covers only the scheduled subset: PSR trip plans, intermodal and scheduled manifest.
- **Its second role.** It is an exact D0 oracle for the kernel: TA-3 requires exact equality of cycle time and delay propagation on deterministic periodic fixed-order plans (PO-KERN-17, was B2 PO-TIER-03). This role does not depend on freight being periodic.

**`frr-macro` (DESIGN).** These are flow and queueing screens with a declared validity box:
- bottleneck queueing (Kingman, M/G/c);
- practical capacity at a declared delay threshold;
- OD flow assignment using meso-fitted delay-volume functions, through `fnx` `network_simplex_int` (verified signature `network_simplex_int(node_demands: &[i64], src, tgt, cap: &[i64], wt: &[i64])` at `network_simplex_int.rs:799`; R4:260).

```rust
pub struct ValidityBox { pub rho_ranges_milli: Vec<(u16, u16)> /* admitted intervals only; never above 850 */, pub periodic_only: bool,
                         pub excluded_qois: QoiSet /* crew, connection and HOS QoIs are always excluded */,
                         pub fitted_on: WorldSetDigest, pub dispatch_policy: PolicyId,
                         pub agreement: AgreementReceiptRef /* the TA-2 receipt that admitted these intervals */ }
pub enum ScreenResult<T> { Value { v: T, box_id: Blake3 }, Refused { code: Rc /* RC-241, 2xx evidence (App B.6) */, why: BoxViolation } }
```

**DESIGN (measured box; R3 review C item 14).** A utilization interval is admitted only from TA-2 evidence at its registered endpoints and interior, for a named macro regime (dispatch policy, resource configuration, queue regime, fitted and held-out world sets). Interpolation inside an admitted interval is an explicit, tested design; a query outside every admitted interval, or under an untested policy regime, is refused with RC-241. Why: with a single `rho_max_milli` defaulting to 800, a new implementation could accept ρ = 0.8, between TA-2's ±25 % accuracy support (ρ ≤ 0.7) and its mandatory refusal (ρ > 0.85), with no evidence at that load. A TA-3 periodic feasibility certificate does not admit a macro delay forecast under irregular arrivals, so the two receipts stay distinct (GATE-KERN-6). Was (round 2): `rho_max_milli: u16 /* set by TA-2; B2 default 800 */` and no `agreement` field.

**The continental aggregate scenario v0 (DESIGN; B8 §4.4, M2).**
- T0 runs across the three countries with explicit coverage.
- A region is refined to T1 only if:
  - (a) its T0 query falls outside the validity box; or
  - (b) the ordering of the decision alternatives differs across admissible worlds in that region (B7 §9 item 4).
- Screens report robust orderings and list the cases that need further evidence.
- Every continental output carries its scoped claim (GATE-KERN-7). GATE-KERN-9 files v0; KILL-KERN-CONT is its falsifier (§15.22).

**Continental v0 specification (DESIGN; values TARGET, drafter-chosen; r4, R3 fresh-eyes §1.5 and §6 fix 5).** WP-37 splits on this.
- **Region partition.** A region is a country × corridor cell: a declared, connected set of §12 span versions between named terminals or gateways, with every border crossing a region boundary. The partition is part of the scenario card, so "region" in trigger (a) and (b) is a card row, never a subdivision chosen after the run.
- **Regime mapping.** Each region names the registered macro regime (dispatch policy, resource configuration, queue regime) whose TA-2 receipt admits its validity box. A region with no admitted regime is refused with RC-241 and sent to T1, so trigger (a) is decidable before T0 runs.
- **Admissible worlds.** v0 draws 32 worlds with shared common random numbers. Each world samples OD demand scale (±15%), the delay-volume fit parameters from their fit uncertainty, each corridor's capacity across its `Estimated` range, and the battery's durations (below). Yard Check's admissible-set definitions (§21) replace these ranges where they exist. Trigger (b) fires when the ordering of the alternatives differs in at least one of the 32 worlds.
- **Disruption battery (§43.7) and alternatives (r5, R5 review C item 5).** Pin the affected spans, interchange or border crossing and half-open effect phases relative to case start. A washout closes one single-track segment for 72 h. A bridge outage closes its supported route for 14 days, with detours allowed. A border closure has 100% gateway loss on [0 h, 48 h), 50% loss on [48 h, 120 h), and baseline capacity thereafter. Mountain winter applies 30% capacity loss and +20% running time on its named spans for 21 days. Retain do-nothing, admissible reroute, hold or embargo, and temporary crew and power on the detour. The last option binds a dated package of extra assignments and power capacity (`CrewPowerPackage`, below). T0 may credit that package only through a TA-2 receipt for the changed resource configuration and the same QoI. Otherwise use RC-241 and the existing refinement path. BD-0191 checks both transition ticks and verifies that a closure on one span leaves a separate route in the region available. Was (r4): "Each case is one region" with one duration and loss, which could not express the border case's two phases and left a washout's target ambiguous.
- **Demand.** T0's OD flows come from §22's demand model (BD-0142; I6 hand-off: edge BD-0191 ← BD-0142) on the App. J public sources each country licenses, or from a declared synthetic OD table otherwise, labelled in the coverage record.
- **T1 refinement through boundary ports (r7, DR OP-08).** A refined region runs at T1 inside the one kernel, with its exterior represented by `BoundaryPort`s (below), not by fixed one-way arrivals. Each port keeps four ledgers per flow class and direction: **offered** arrivals from the exterior, **admitted** arrivals that the region's own grants accepted, **external queued** stock held outside the cut (where it waits, on which exterior resource), and **completed** departures. Conservation holds exactly across all four: offered = admitted + Δ(external queued) + diverted, where a diversion names the alternative port or route that took it, and admitted − completed = Δ(stock inside the region). A closure or a full receiving yard therefore changes how much is admitted and where the rest waits; it never injects a train through a blocked boundary or hides the cost in an unmodelled queue. Mobile resources (locomotive sets, crews, cars in a pool) keep their circulation identity across the cut, so a set that leaves the region is the same entity when it returns, with its return time driven by the exterior model and the region's own release.
  - **Feedback.** A counterfactual hybrid run either exchanges capacity, backpressure and return-state information with the exterior (T0 updated from the port ledgers each exchange interval, iterated to a declared residual tolerance), or carries a proved bound on the omitted feedback (`FeedbackBasis::Bound`). If the bound cannot separate the decision alternatives, the refined region is expanded or the two models are iterated; otherwise the output is a scoped insufficiency. Exogenous one-way ports stay valid for a deliberately open system or a supported negligible-feedback case, declared as such (`FeedbackBasis::OpenByDeclaration`).
  - This is a hybrid run, so T-KERN-11 (rewritten r7) must pass before v0 uses it (BD-0281 runs the rewritten criterion and proves PO-KERN-23; it is upstream of BD-0191, and BD-0193 cites it for GATE-KERN-9; was "I6 hand-off", CO7-I6-2 (b)). Until then, v0 reports the trigger and the region as needing evidence instead of refining. Was (r4–r6): "A refined region runs at T1 with T0's boundary flows as one-way inputs", whose conservation check passed a run that forced every offered arrival into a blocked region.
  - **Ambitious form (DESIGN, staged M4+ under KILL-KERN-CONT's evidence).** A conservative iterative regional solver whose refinement frontier follows the intervention's influence (the set of resources whose port ledgers change beyond tolerance) rather than a fixed map region. It reuses the same ports and the same kernel; it is not a second simulator.
- **Border witness.** The scripted border fixture (`BorderFixtureRef` → a §16.9 `BorderScript`) runs at T1 in `frr-kernel` on the §16.9 handoff machine and border-crossing state, with notices and dispositions as §26 evidence (r5). T0 consumes only its aggregated delay and custody result.
- **GATE-KERN-8 workload.** The production continental workload is the v0 network at T1 over every region for one simulated year at the card's traffic. It is rebuilt from BD-0057's M0 spike on the production kernel, and its digest is the one on the GATE-KERN-8 receipt (I6 hand-off: a WP-37 bead).
- **Resolution per use case (OPEN-NET-9 default).** T0 is used for continental and multi-country screens. T1 meso is used for corridor, operating-plan, crew and connection questions and for every T0-refused query. T2 tables (§15.13) are used where a decision depends on running time or headway at block level. Every output names its tier and coverage.

```rust
// scn:continental-aggregate/v0 (r4). One card; its digest pins every field.
pub struct ContinentalScenarioV0 { pub network: TwinVersionRef, pub partition: Vec<Region>, pub horizon: TickInterval /* one year */,
    pub demand: OdDemandRef, pub delay_volume: Vec<DelayVolumeFitRef>, pub regimes: Vec<(RegionId, AgreementReceiptRef)>,
    pub worlds: AdmissibleWorldSpec, pub battery: Vec<DisruptionCase>, pub alternatives: Vec<ScreenAlternative>,
    pub coverage: CoverageByLayer /* geometry, rights, service, traffic per country and boundary */, pub border: Vec<BorderFixtureRef> }
pub struct Region { pub id: RegionId, pub country: Jurisdiction /* §26.3; was the undefined `Country` (r5) */, pub spans: Vec<SpanRef>,
                    pub gateways: Vec<InterchangeId>, pub crossings: Vec<BorderCrossingId> /* §16.9; a crossing is not an interchange (r5) */ }
pub struct AdmissibleWorldSpec { pub count: u16 /* 32 */, pub crn: StreamNamespace, pub ranges: Vec<(ParamRef, RangeSpec)> }
// r5 (R5 review C item 5): ordered phases on an exact target. Was: `{ kind, region, start, duration, capacity_loss_milli,
// running_time_factor_milli }`, one phase on a whole region.
pub struct DisruptionCase { pub kind: DisruptionKind, pub region: RegionId, pub start: Tick,
                            pub target: DisruptionTarget, pub phases: Vec<DisruptionPhase> }
pub enum DisruptionTarget { Spans(Vec<SpanRef>), Interchange(InterchangeId), BorderCrossing(BorderCrossingId) }
pub struct DisruptionPhase { pub from_offset: Tick, pub to_offset: Tick /* half-open */,
                             pub capacity_loss_milli: u16, pub running_time_factor_milli: u16 }
pub enum DisruptionKind { Washout, BridgeOutage, BorderGatewayClosure, MountainWinter }
pub enum ScreenAlternative { DoNothing, Reroute { via: Vec<RegionId> }, HoldOrEmbargo,
                             AddCrewAndPower { region: RegionId, package: CrewPowerPackageRef } }
// The card record of dated §16 power and §20 crew additions that AddCrewAndPower binds; CrewPowerPackageRef addresses it.
pub struct CrewPowerPackage { pub assignments: Vec<(CrewDistrictId, u16 /* added assignments */, TickInterval)>,
                              pub power: Vec<(ConsistType, u16 /* added sets */, TickInterval)>,
                              pub ta2: Option<AgreementReceiptRef> /* the TA-2 receipt for the changed configuration; None → RC-241 */ }
// r7 (DR OP-08): a refined region's boundary. Conservation, per class and direction, exactly, at every exchange cut
// (PO-KERN-23): offered = admitted + Δexternal_queued + Σdiverted, and admitted − completed = Δ(stock inside the region).
pub struct BoundaryPort { pub region: RegionId, pub at: PortSite /* gateway, crossing or span cut */, pub class: FlowClass,
                          pub direction: Direction, pub ledgers: PortLedgers, pub feedback: FeedbackBasis }
pub enum PortSite { Gateway(InterchangeId), Crossing(BorderCrossingId), SpanCut(SpanRef) }
pub struct PortLedgers { pub offered: u64, pub admitted: u64, pub external_queued: u64, pub diverted: Vec<(PortSite, u64)>,
                         pub completed: u64, pub queued_on: Vec<(ExteriorResource, u64)> /* where the external stock waits */ }
pub enum ExteriorResource { T0Bottleneck(u32), Staging(InterchangeId), Held { region: RegionId } }
pub enum FeedbackBasis { Exchanged { interval: Tick, residual_tol_milli: u32 }, Bound { receipt: Blake3 }, OpenByDeclaration }
pub struct FlowClass(pub u16);            // registered flow class (train type, car block group or resource kind)
// Mobile resources crossing a port keep their EntityKey; the port records (entity, out_at, back_at) so circulation is
// conserved and a returning set is the same set.
pub struct CirculationRecord { pub entity: EntityKey, pub out: (PortSite, EventKey), pub back: Option<(PortSite, EventKey)> }
```

### 15.15 Tier contract, fidelity manifest and tier agreement (with DR-2)

**Tier contract (DESIGN; B2 §9.7, compressed).**

| Tier | Must reproduce | Checked against | Validity box |
|---|---|---|---|
| T0 macro | Mean delay vs volume per bottleneck; practical capacity; cycle-time bounds; corridor flows | T1 (TA-2, TA-3) | ρ ≤ box value; periodic only for max-plus; no crew or connection QoIs |
| **T1 meso (authoritative)** | Running and dwell times, meets, delays; car connections made and missed; yard dwell; crew recrews and HOS; locomotive availability; usage (MGT, train-miles) | T2 by replay and decision tests (TA-1, TA-1D); queueing analytics (TA-4); max-plus (TA-3); conservation (TA-6). *Calibrated* against EP 724, the Form 55 system × month marginal and R-1 (§15.18). | Fidelity manifest; `Estimated` method-of-operation units flagged |
| T2a | Running time, wheel energy, speed profile | Closed forms (TA-7); T2b (TA-5) | Adhesion-limited starts flagged |
| T2b | In-train forces, slack action, stopping distance, energy | Analytic two-mass and energy balance; reproduced TEDS cases | Validated only on reproduced published cases |
| T3 (not a runtime tier) | Defect rates and slow orders back into T1 as exogenous streams | §18 cards | No contact mechanics (E026) |

**Fidelity manifest (DESIGN; part of the world identity).**

```toml
[fidelity]
kernel = "meso"                       # T1 is always authoritative
running_time_default = "T2a-table"
[[train_class]]
id = "unit-bulk-dp"
running_time = "T2b-table"            # tables compiled from the longitudinal model
force_oracle = true                   # pure memoized T2b call
[[train_class]]
id = "intermodal-hot"
running_time = "T2a-live"             # admitted only by GATE-MICRO-2 evidence (receipt digest below)
admission_receipt = "blake3:…"
[[region]]
id = "elsewhere"
detail = "macro-boundary"             # boundary ports (offered/admitted/queued/completed; §15.14 r7); T-KERN-11 must pass before use
```

**Tier agreement (DESIGN).** Each test has a potency mutation. TA results are verification of approximation, never validation of reality.

| TA | Lower vs higher | QoI and threshold (TARGET) | Potency mutation |
|---|---|---|---|
| TA-1 | T1 vs T2 replay along the realized authority timeline | Segment arrival within max(60 s, 2%) for ≥ 95% of train-segments | **Amended (C-B2-03).** One class's table is biased by max(2 × per-case tolerance, 15%), applied on segments of at least 20 min. B2's +5% was invisible: on a 10-minute segment it plants 30 s against a 60 s tolerance. That class, and only that class, must be flagged. |
| **TA-1D** (new; DR-2) | Decisions with T1 tables vs decisions with micro on demand | On small synthetic networks (≤ 6 trains, 2-3 sidings, enumerable meet plans), the chosen meet plan and policy ranking are identical, or the regret of the table-chosen plan evaluated under micro is ≤ 1% of its delay cost (TARGET), on ≥ 95% of instances | A planted synthetic meet where a known timing change above tolerance flips the optimal siding must be detected as a decision difference. R1 review C item 8 adds a route that reuses one row many times (repeated-row bias) and a meet that changes at a cutoff; a sub-quantum underestimate of an enforced minimum must fail |
| TA-2 (amended by R3 review C item 14) | T0 macro vs T1 | Retain the ±25% mean-delay TARGET through ρ = 0.7 on the registered support. Freeze the policy, resource configuration, queue regime, fitted worlds, held-out worlds and a near-zero absolute tolerance before scoring. Admit a utilization interval only from its registered endpoint and interior evidence under that regime (`ValidityBox.rho_ranges_milli`, §15.14). Outside admitted intervals T0 refuses with RC-241, and it always refuses above ρ = 0.85. Was: "Mean delay within ±25% for ρ ≤ 0.7; T0 refuses for ρ > 0.85". | Keep the +15% meso service-time challenger at ρ = 0.5, with a preregistered fixture whose induced delay error crosses the tolerance. Also query just inside, at and just outside the measured edge, and in an untested policy regime: each must be refused or admitted exactly as the receipt says |
| TA-3 | T0 max-plus vs T1 | **Exact** equality of cycle time and delay propagation, including the period-lag fixtures of §15.14 (direct unroll = normalized CSR = meso) | Swapping two trains in T1 produces inequality. Dropping arc lags or the release lower bound must fail (R2 review C item 10). |
| TA-4 (amended by R1 review C item 12; numbers fixed in round 2 per fresh-eyes fix 5 and WP-19 #5–#6) | T1 yard versus independent queue references. Round 0 compared against "M/G/c" with no defined reference. | Exact subcases first: Erlang C for M/M/c and Pollaczek–Khinchine for M/G/1, under their assumptions. For general M/G/c, an independently written reference simulation with a registered warm-up, its uncertainty, and a decision-calibrated equivalence margin. Report the eligible replication counts and both uncertainty estimates (T1 and reference). **Compared quantities:** mean wait in queue W_q and the probability of waiting P(W_q > 0), per queue under test, over the window and replication roster frozen before observation (§15.15; r4, was "a steady window (TA-6)"), with every enrolled replication retained. **c** is the number of parallel servers of that queue, declared per fixture: receiving tracks for the receiving-yard queue (GB-YARD-2; the `fx-hump-1` fixture has c = 8) and servers of one `ServerPool` (inspectors, air-test crews) or sort leads for a station queue. **Margin (TARGET, drafter-chosen):** \|ΔW_q\| ≤ max(5% of the reference W_q, 2 min) and \|ΔP(wait)\| ≤ 0.02 absolute, shown by two one-sided 95% intervals from at least 200 independent replications per arm. The margin is valid only if the hand-checked one-fewer-server effect is at least twice it; otherwise the fixture workload is re-sized before results are seen. **Reference owner:** §39 Geometry Car (`frr-harness::tier`), written independently of `frr-yard`. | Plant one fewer server in a workload whose hand-checked effect exceeds the margin; it must be flagged. An equal-server control must pass. |
| TA-5 | T2a vs T2b | Running time within 1% on grades ≤ 1% | Dropping draft-gear slack changes forces, not time |
| TA-6 (amended by R3 review C item 11) | T1 conservation | Exact entity invariants (cars, locomotives and crews conserved every event) and mass-distance exact in kg·mm, at every event; exact finite-window yard car-time in every window (below the table). The 1% Little's-law TARGET \|L − λW\|/L ≤ 1% is reported only on registered steady windows eligible for the uncorrected diagnostic. Was: Little's law ≤ 1% over steady windows as a conservation test. | Leaking one car per 10⁵ events is caught. A leaked car, a dropped carry-in and an interval counted after the window closes must each fail the corresponding exact witness |
| TA-7 | T2a verification | Constant-force and exponential-approach closed forms to 1e-9 relative (f64), and to 1 s per train-hour for fixed point | A wrong sign on the grade term is caught |

**Steady window (DESIGN; TARGET values drafter-chosen; fresh-eyes fix 5; amended r3; frozen before observation r4).** TA-4 freezes the half-open window [t₀, t₁) and the replication roster from the declared stationary fixture and a reference mean sojourn from the analytic case or a separate pilot. Keep the warm-up of max(48 simulated hours, 20 reference mean sojourn times) and a duration of at least max(7 simulated days, 50 reference mean sojourn times). A registered change of arrival law, plan version, shift pattern or capacity starts a new regime. Was (r3): TA-4 used windows screened by realized endpoint inventories, which conditions the comparison on a queue outcome: a slower implementation could accumulate a backlog, fail the endpoint test and drop out of the reported sample. (Was, r2: "TA-4, TA-6 and PO-YARD-3 score only steady windows", over a closed window [t₀, t₁].)
- Retain every enrolled replication address and its disposition. Report open waits, follow-up coverage and noncompletion by arm. A confirmation receipt needs the registered denominator and uncertainty and cannot pass by excluding a high-backlog or unfinished arm. Use the same predeclared wait estimator and follow-up convention for both implementations.
- The uncorrected Little's-law diagnostic additionally requires start and end inventories within max(2 cars, 2% of the time-average inventory), plus the cohort and boundary conditions below. TA-6 and PO-YARD-3's exact invariants still apply to every window, including the replications the endpoint screen excludes.
- **TA-4 potency extension (r4; BD-0101).** On a matched workload, plant a missing receiving server that causes growing inventory, while the reference remains within the endpoint tolerance. A post-run endpoint filter that excludes the mutant's replications cannot yield a passing receipt. The equal-server control still passes.

L is the time-average inventory over the window, λ the arrivals per unit time in the window, and W the mean full sojourn of the car-visits that arrive in the window, with visits still open at t₁ followed to completion. A window that fails any condition is reported as non-steady and is not scored. Car conservation (arrivals − departures = Δ inventory) is exact in every window, steady or not.

**Exact car-time and the eligibility of Little's law (DESIGN; R3 review C item 11).** Equal endpoint inventories do not bound the car-time that λW misses. **Hand check (verified arithmetic).** A seven-day window has one carry-in car present throughout and one one-hour visit per day. Start and end inventories are both 1, so the window meets the conditions above. The inventory integral is 168 + 7 = 175 car-hours, while arrivals × mean full sojourn is 7 × 1 h = 7 car-hours, so |L − λW|/L ≈ 96 % for a perfectly implemented reducer. Therefore:
- **Exact witness (every window).** Compare the inventory integral with the exact sum of each realized visit's overlap with [t₀, t₁), using one committed endpoint convention in both implementations.
- **Published decomposition.** Also publish λW from full arrival-cohort sojourns, the clipped carry-in contribution and the after-end contribution of that cohort.
- **Eligibility of the uncorrected diagnostic.** Apply the 1 % relative TARGET only when L is positive, the cohort is resolved, and the two boundary contributions together are at most 1 % of the inventory integral. Report other windows as ineligible for that diagnostic and keep their exact receipts. The windows with zero arrivals or zero inventory are regression cases for this rule.

**Why TA-1 alone is not enough (DR-2, B7 disagreement register).** TA-1 replays along the *realized* authority timeline. It can pass while different timing would have changed the meet decision itself. TA-1D compares decisions and regret directly. If decisions stay equivalent within their budgets, offline tables remain the default (B8 DR-2 deciding observation). If they do not, the affected class gets T2a-live, and KILL-MICRO-LIVE applies only if T2a-live also fails.

**Tier selection by decision class (DESIGN; B2 §9.7).**

| Decision class (E067) | Minimum tier | Running times |
|---|---|---|
| Network design, abandonment, double-track screening | T0 screen, then T1 confirm | T2a-table |
| Siding extension and capacity | T1 | T2a-table (train length vs siding length in mm) |
| Dispatch and recovery policy | T1; results are policy-conditional | T2a-table; T2b-table for DP classes |
| M1 Shortline-1 synthetic tonnage feasibility (r6, R6 review C item 4) | T2a rating on its declared support (§15.13 `TonnageRatingRow`), then T1 | T2a-table |
| Train makeup, length, DP placement, and refined tonnage rating outside the M1 support (r6: was "tonnage rating", T2b only) | T2b oracle, then T1 | T2b |
| Fuel, energy, emissions | T2a-live or T2b | — (`Estimated`; GB-MICRO-1) |
| Yard blocking and hump sequencing | T1 yard plus combinatorial sub-model (§17) | — |
| Crew planning | T1 (HOS as hard automata, §20) | — |
| Maintenance prioritization | §18 cards on T1 MGT outputs | — |

### 15.16 Replications, gym stepping and the runtime boundary (C-B2-04)

**Kernel side of the contract (DESIGN).**
- `run_until` runs one world on one OS thread. It polls the `FnMut() -> bool` cancel closure every 4,096 commits (rule R-2, E012) and stops at its `EventBudget`.
- **TARGET.** At 1 µs/event the cancel-poll latency is about 4.1 ms (4,096 × 1 µs).
- The kernel never spawns, never nests a scoped team and never holds a lock across a CPU scope (EV-021, R4:158).

**Runtime side (owned by §33 Ballast; stated here because B8 makes it a kernel gate).**
- One asupersync region per sweep. `map_reduce` with **bounded admission** feeds world jobs into measured `scoped_cpu` capacity (worker cap = the scheduled core allocation) or into `spawn_blocking_drained`. The joining thread is charged to the sweep, and admission is held through actual retirement, not just cancellation. §33's interactive and finalizer reservations stay available under full sweep admission (D9 §33).
- **FACT (B7 C-B2-04; anchors `asupersync@v0.7.0:src/cx/scoped_cpu.rs:323-339`, `src/cx/scope.rs:332`, `src/cx/cx.rs:5946-5964`).**
  - `scoped_cpu` is a blocking join and declines spawns beyond its cap.
  - A drained blocking closure can still delay shutdown when the pool is saturated.
- Hence GATE-KERN-5:
  - cancel-to-drain latency under a saturating sweep;
  - daemon responsiveness for an interactive gym step while the admitted sweep allocation is saturated, including a full queue and the admitted worst noninterruptible handler, reducer or micro call.
  - The same T-KERN-17 run produces the GATE-RT-1 receipt (§33). GATE-KERN-5's 50 ms p99 cancel-to-drain is GATE-RT-1's frozen default envelope until OPEN-RT-2 freezes the budgets (D10a §40.5 #11, §40.6 #23).
- On cancel, the current world finishes its event and partial results are discarded, never published (root-last, R4 §1.4).
- Results and digests go to fsqlite with `BEGIN CONCURRENT`.

**Gym stepping (DESIGN; detail in §27 Roundhouse).**
- `VecEnv` holds B independent worlds. Worlds share nothing, so trajectories do not depend on batch, slot or co-tenant worlds (INV-NUM-03).
- `step` submits accepted actions at the boundary (§15.4.4), then runs to the next delivered-report DP, desk cadence, termination or truncation.
- Rewards are rates integrated over simulated time, discounted as γ(Δt) = e^(−βΔt) on elapsed ticks (E046).
- The daemon has one session actor per VecEnv batch, not per train. Actions use reserve → commit. LabRuntime tests the daemon's protocols (session races, cancel mid-step, crash at commit) and is never the simulation clock (EV-002).

### 15.17 Performance targets (TARGET; the 2 µs vs 40 min inconsistency fixed)

B2 set GATE-KERN-01 at ≤ 2 µs/event on the synthetic continental world but budgeted ≤ 40 min per continental sim-year. At A-KERN-1's 5.9×10⁶ events/day, 2 µs/event is 11.8 s per sim-day, or **71.8 min per sim-year** (B7 C-B2-04). The plan separates a floor from a target:

| Workload | M1 floor (GATE-KERN-1) | M2 target (GATE-KERN-8) | Arithmetic |
|---|---|---|---|
| Meso event cost, subdivision world | ≤ 1 µs/event | ≤ 0.5 µs (stretch 0.3) | A-KERN-2 |
| Meso event cost, synthetic continental | ≤ 2 µs/event (about 72 core-min/sim-year at the reference event count) | **≤ 1.1 µs/event and ≤ 40 core-min/sim-year on the production workload**, two separate outcomes (r5, R5 review C item 11; was "i.e.", as if one implied the other) | The reference count is 365 × 5.9×10⁶ events: 40 min × 60 / 365 / 5.9×10⁶ = 1.114 µs. The production receipt uses the measured count and the total charged core time. At 6.5×10⁶ events/day, 1.1 µs/event is about 43.50 core-min per year, so the rate can pass while the annual budget fails |
| Redesign trigger | below 5×10⁵ events/s (2 µs) on any T-KERN-1 world: queue and layout redesign before feature work | — | B2 GATE-KERN-01 |
| Subdivision gym world (40 trains/day) | ≤ 4 ms core time per sim-day (≈ 250 sim-days per core-second) | Report measured scaling over scheduled allocations (round 0 said ≥ 4,000 sim-days/s on 16 effective cores; ID-44: never assume dedicated cores) | 3,800 events/day × 1 µs = 3.8 ms core time per sim-day before integrated overhead (A-KERN-3) |
| Gym decisions (environment side) | ≥ 2.5×10⁴ decisions/s/core | — | 250 sim-days/s × 100 epochs/day (A-KERN-7); policy inference dominates. **HYPOTHESIS (MF-4).** Agent policy calls add about 67% to Tier 2 cost per event; it is priced separately, not hidden in the kernel figure. |
| Regional world (about 1/6 continental) | ≥ 1 sim-day/s/core | — | About 10⁶ events/day × 1 µs |
| Continental study, 100 independent pairs with one replication-year per arm (200 replication-years) | **HYPOTHESIS:** 240 core-hours meso budget | **HYPOTHESIS:** about 133.3 core-hours meso budget | 200 × 72 core-minutes; 200 × 40 core-minutes. Campaign wall time is measured on the scheduled allocation (ID-44). Inference, replay and output costs are reported separately. Round 0's row priced 100 replication-years (half a 100-pair campaign) on 16 assumed effective cores (≤ 7.5 h and ≤ 4.2 h). |
| T2a-table compile | ≥ 1,000 train-hours/s/core | — | 2,778 at 100 ns/step (corrected) |
| T2a-live | ≤ 0.36 ms per live train-hour; total live cost ≤ 2× kernel cost for the run | — | 25.6 s per sim-day if every train were live |
| T2b oracle | ≥ 500× real time per core | — | About 758× |
| Snapshot and fork | Continental ≤ 300 MB and ≤ 50 ms; subdivision ≤ 1 MB and ≤ 0.1 ms | — | A-KERN-4 |
| Memory | Continental world ≤ 1 GB including tables | — | A-KERN-4 + A-KERN-5 |
| Cancel-to-drain under saturated sweep (GATE-KERN-5) | ≤ 50 ms p99 (illustrative TARGET, set at M1; GATE-RT-1's default envelope until OPEN-RT-2) | — | Cancel poll ≈ 4.1 ms plus runtime drain |

**Integrated benchmark (DESIGN; B7 C-B2-04 `evidence_to_confirm`).** T-KERN-1b times three workloads with the same event mix and output requirements:
- T1 alone;
- T1 plus T2a-live in selected classes;
- T1 plus T2b oracle calls.

It counts actual queue memory and handler work, and checks daemon responsiveness during the sweep. **Benchmark receipt (DESIGN; R1 review C item 15).** The receipt reports whole simulated days, the actual event mix, processed cars and cuts (a cut-sized event can process many cars), report and verifier work, micro calls, policy calls, peak memory and retained bytes. It includes the normal bounded-output run and a targeted diagnostic-trace run. It publishes CPU time per simulated day and measured wall time on the declared allocation, with the host, affinity and concurrent load recorded, plus interactive latency and cancel-to-retirement tails. An event-count improvement earns credit only when the workload, the required outputs and decision agreement are preserved. The M1 and M2 per-event targets (ID-33) are unchanged.

### 15.18 Interfaces

| Counterpart | Direction | Contract (DESIGN) |
|---|---|---|
| §12 Roadbed | in | `SpanRef`, `lineage_root`, dispatcher of record and a frozen projection of §12.7's operating-leg witness. Preserve the operating and commercial carriers, ordered spans and direction, action and traffic scope, validity and instrument receipt (was "rights layer (`may_operate`, …)"; r4). The kernel mints scenario-local `UnitId`/`SegId` with versioned `ResourceCoverage` (CF-01). |
| §13 Fieldbook | in | Method of operation, siding lengths and signal presence with evidence colours. `Estimated` shares are printed (GATE-KERN-7). **r6 (CO5-I2-4 (c); D3 §13.8, §13.10):** each `InfraMember` (`Baseline` or `Coupled`, whose traffic field travels with it) is one meso realization. `MeetPoint`s (location, passing track, usable length, path digest) are *candidate* meet and pass paths only: the kernel mints its scenario-local units from their `SpanRef`s (CF-01) and checks meet feasibility for the actual consists and legal continuation (§15.7 grant checks 1–2). Capacity results inherit the ensemble colour and spread. US grades reach Timetable as the 3DEP `ProfileDigest` (§15.13). |
| §14 Test Track | in / out | In: sealed synthetic worlds (Shortline-1 first) and the two topology families (CF-04), as D4 §14.3's versioned WP-15 input tables, which §15.5, §16.4, §17.3 and §20.3 decode into their own runtime types (r6, CO6-I2-3 (a)). Out (r6, CO6-I2-3 (b)): for integrated episodes, the trusted composition projects committed §15 and §17 events into each operator card's input fact schema, binding the arm and the committed prefix before `render` (D4 §14.4, `AuthorizedTruthProjection`) |
| §16 Trip Plan | in / out | In: `OperatingPlan` (services, blocking, connection standards, power, locals), adopted at `InfraChange` strictly forward. **Car trip plans are a separate input (round-2 fresh-eyes Flow A #3):** each enters as the car-desk action `ActionBody::TripPlan(TripPlanIssue { car, trip: TripPlanRef, replaces: Option<TripPlanRef> })` at `InfraChange` (§15.8, §16.7), checked at actuation against the full issuing `PlanVersionRef` in force, with a stale issue a private outcome as for a superseded plan. BD-0097's `frr-plan-solve` producer builds each itinerary and `frr-plan::check` verifies it (§16.7, r4). Trip plans are not fields of `OperatingPlanBody`, because per-car issue cadence would change the plan digest and invalidate its CheckReceipt on every car. Physical classification still follows the active BlockingPlan; the trip plan is scored for compliance and ETA. Out: realized plan execution (connections made and missed, trip plan compliance, train starts on time), which feeds `PlanCertificate.execution`. |
| §17 Hump | in-process | `frr-yard` handlers on `EventKind::Yard`. Yard plans enter as logged actions. |
| §18 Section Gang | in / out | In: `SpeedRestriction{segment, mph, interval, cause}` and `TrackTimeWindow{segment, start, dur}` (B6:703), converted at the boundary to `UnitRestriction` (mm/s; was `Restriction`, r5; r6: one row per `SlowOrder` revision, keeping its ID, digest, covered slices and movement selector, applied and cleared by that revision, §15.6) and track-time requests (§18.6's span-level `WorkWindow`, claimed as a `UnitWorkWindow` over units; r5) pinned to versioned span coverage. **Out to Paymaster (r5, CO4-I4-1 (a)):** `UsageEvent::WorkAttempt`, `WorkCompleted` and `Retirement` (§15.18), committed on the possession's frontier. `FrictionState` for adhesion. A possession starts only after the kernel grants it atomically against actual clearance and protection (§15.7, §18.6). Out (amended by R1 review C item 10): **ordered passage deltas** at the condition and regulatory boundaries §18 declares (passage ID, ordered crossing witness, track slot, coverage, crossing mass, axle basis, mapping revision), plus exact period gross kg·mm and axle summaries for degradation (CF-03 exact accumulator). Period totals alone can assign exposure to the wrong installation when an inspection, partial relay or plug-rail transfer falls inside the period. Joint replay governs congested maintenance ranking (CF-08). |
| §20 Extra Board | in-process | `frr-crew` duty automaton, HOS regime evaluation, board selection. The kernel writes the activity journal, and `frr-crew::verify` checks actual intervals (C-B2-02). Actor-side, `frr-gym` calls `frr_crew::check::call` and `check::movement` for RC-402, and `check::regime_loaded` for RC-406 (§20.5). |
| §21 Yard Check | out | The calibration contract (below) |
| §22 Tariff | out | Car-hours and car-miles by owner class and custodian (car hire), placement events (actual and constructive) for demurrage (B5:450), custody transfers for interchange settlement. Paired CRN forks for C3 network marginal cost (spine §7.12). |
| §23 Paymaster | out | Typed `UsageEvent`s (CF-06), summarized by Paymaster's bridge contract. Never one FA post per event (E014, E049). `UsageEvent::Fuel` is keyed by `loco` and carries `train: Option<EntityKey>` attribution; Paymaster prices and summarizes it by train (fresh-eyes fix 6(a); §23 aligns its key). **R2 carry-over CO-8:** each burn also carries `site: FuelSite`, the kernel's own record of where the unit stood, and the kernel splits a burn at every site change, so a train-less burn (yard, light engine, idle) reaches §23.4.1's `FuelAttribution::CostCentre` without a position lookup; a `PricingGap` remains only for a site that the pinned cost-centre rule does not map. The quantity-only refuelling transfer (`UsageEvent::Refuel`, D7 §23.4.1, review D item 3) is emitted here too. |
| §24 Train Order, §25 AFE | in / out | In (r4): an approved or evaluated program enters a fork as `InterventionBody::Construct` (new entities from §25's project record and D3 §12.5's `InfraSpec` overlay; r6b, R6 fresh-eyes #4; was "§12's dated additions") or `InterventionBody::PossessionProgram` (a §18 `MowScheduleRef`); the EC-6 `SimApply` cell (§29) applies the first. Out: forks with latent-life CRN for DecisionCards and capital set-function evaluation; §16.6's path oracle over a Roadbed projection with or without an `InfraSpec` overlay, for D7 §25.5 step 3's newly-feasible-path bundles (r6b) |
| §27 Roundhouse | both | Decision boundary (§15.4.4), `ReportSink`, `AcceptedAction`, truth observation records. Private outcomes are evaluation-only (CF-02). **Out to §28.3 (r5, CO4-I5-4 (b)):** evaluator-side `ExposureIncrement`s (below) for D8's hazard reducer. A duration or distance increment is split at every canonical exposure or covariate change. A discrete crossing or switching exposure carries the committed occurrence identity (`ExposureOccurrence`) of the event that produced it, so the reducer counts it once and rejects a duplicate. Increments never enter the actor channel or a report. |
| §29 Interlocking | — | Kernel grants are simulated. No rung or delegation turns a kernel grant into a real movement effect (B8 §1.3 legal floor). |
| §33 Ballast | both | Cancel closure, `EventBudget`, bounded admission (GATE-KERN-5) |
| §39 Geometry Car | out | Frontier monitor, TA harness, mutation builds, fixtures FX-KERN-1…5 |

```rust
pub enum UsageEvent {                                   // CF-06: detailed and typed; Paymaster summarizes
    TrainMovement { train: EntityKey, unit: UnitId, railroad: RailroadId, mm: u64, gross_kg: u64 }, // kg·mm accrues in i128
    CarCustody    { car: EntityKey, owner: OwnerClass, custodian: RailroadId, from: Tick, to: Tick, loaded_mm: u64, empty_mm: u64 },
    CarHandling   { car: EntityKey, yard: YardId, kind: HandlingKind },
    CrewDuty      { crew: EntityKey, interval: frr_crew::DutyInterval },
    Fuel          { loco: EntityKey, train: Option<EntityKey>, ml: i64, pad: Option<FuelPadId>, site: FuelSite, during: (Tick, Tick) },
                  // keyed by the consuming locomotive, which owns the fuel state (§15.9); `train` attributes the
                  // consumption to the train the unit was powering (None: yard, light-engine or idle). Paymaster's
                  // train-keyed `TypedEvent::Fuel` (§23.4.1) is a summary over `train` (fresh-eyes fix 6(a)).
                  // CO-8 (round 3): `site` is where the unit stood throughout `during`; a burn is split at each site change.
    Refuel        { loco: EntityKey, pad: FuelPadId, ml: i64, at: Tick },   // quantity-only transfer from a pad (D7 §23.4.1)
    Placement     { car: EntityKey, customer: ShipperSiteId, kind: PlacementKind /* Actual | Constructive */, at: Tick },
                  // Actual = a physical spot; Constructive = a constructive-placement notice that leaves the car on
                  // its physical track (§16.8 PlacementNotice; R2 review C item 6)
    Release       { car: EntityKey, customer: ShipperSiteId, loaded: bool, at: Tick },
    CustodyTransfer { car: EntityKey, from: RailroadId, to: RailroadId, at: Tick, interchange: InterchangeId,
                      lineage: HandoffLineageId, attempt: HandoffAttemptId },  // round-2 fresh-eyes Flow A #8; D7 §22.9 keys
    TripPlanAttached { car: EntityKey, trip: TripPlanRef, revision: u16, shipment: ShipmentId, at: Tick },
                  // committed when a TripPlanIssue applies (§16.7), so Placement, Release, CarCustody and
                  // CustodyTransfer join to their shipment without guessing (D7 §22.8.1 interface request)
    // §18's committed work facts, quantity-only (r5, CO4-I4-1 (a); D6 §18.6–18.7). D7 §23.4.1 prices them through
    // PricingInput::Usage and classify_work; the kernel commits them on the possession's frontier and never prices.
    WorkAttempt   { job: WorkScopeRef, attempt: WorkAttemptId, asset: AssetId, installation: Option<InstallationId>,
                    category: MowCategory, maintainer: MaintainerRef, quantities: Vec<WorkQuantity>, at: EventKey },
                  // labor, equipment time and material issued, returned or lost, including an attempt that completes zero scope
    WorkCompleted { job: WorkScopeRef, work: CompletedWorkId, asset: AssetId, installation: Option<InstallationId>,
                    category: MowCategory, maintainer: MaintainerRef, quantities: Vec<WorkQuantity>, at: EventKey },
    Retirement    { job: WorkScopeRef, work: CompletedWorkId, asset: AssetId, installation: InstallationId,
                    category: MowCategory, maintainer: MaintainerRef, at: EventKey },   // keyed by the retired installation
}
// One physical quantity of a work fact, as D7 §22's `Qty` in a §32.2 registered unit (labor minutes, rail mm, ties, tonnes …).
pub struct WorkQuantity { pub kind: WorkQuantityKind, pub qty: Qty }
pub enum WorkQuantityKind { Labor, Equipment, MaterialIssued, MaterialReturned, MaterialLost, ScopeLength, ScopeCount }

// Evaluator-side exposure for D8 §28.3's operational hazard reducer (r5, CO4-I5-4 (b)); never actor-visible.
pub struct ExposureIncrement { pub source: HazardSourceRef /* §28.3 card */, pub subject: EntityKey, pub unit: UnitId,
                               pub basis: ExposureBasis, pub covariate_bin: u32 /* bin index under the pinned card compiler */,
                               pub span: (EventKey, EventKey) /* committed keys bounding a duration or distance increment */ }
pub enum ExposureBasis { DurationMs(Tick), DistanceMm(u64), Occurrence(ExposureOccurrence) }
pub struct ExposureOccurrence { pub event: EventKey, pub kind: OccurrenceKind }   // the committed occurrence identity, counted once
pub enum OccurrenceKind { CrossingPassage, SwitchingMove, Meet, Other(u16 /* registered in §28.3's card */) }
pub enum FuelSite { Yard(YardId), Terminal(TerminalId), OnLine(UnitId) }   // CO-8; the kernel's position, never a lookup
// Was (round 2): `CustodyTransfer { …, interchange: InterchangeId }` with the key undefined; it is now the frr-core::key
// newtype of D7 §22.9, plus the lineage and attempt keys. `customer` fields hold a ShipperSiteId (was the undefined CustomerId).
```

**Calibration contract (DESIGN with §21 Yard Check; CF-05, CF-09).** These are the public marginals the kernel is calibrated against, each at its own support:

| Source | Support | Kernel QoI | Anchor |
|---|---|---|---|
| STB EP 724 | Weekly per Class I. Train speed by type, terminal dwell by about 70 named yards, cars online, trains held by type and cause, cars not moved > 48 h. | Yard dwell (§17), train speed, held trains | E086; R5:192; B4:277 (P7) |
| FRA Form 55 | **System × month** for Class I (one HQ county each): train-miles, yard switching miles, employee hours | Train-miles, yard miles, crew hours (system marginals only) | E085 as amended by ERR-2 and CF-09 |
| STB R-1 Schedules 755 and 750 | Carrier-year | Train-miles, GTM, fuel gallons | E087; B4:278 (P8) |
| EPA NEI rail | County, inventory-allocated fuel proxy | Fuel by county (`Estimated`) | C-B4-02 |
| STB EIS and abandonment dockets | Segment trains per day where published | Segment flows (holdout) | E095 |

**Reality scope (DESIGN; CF-05; GATE-KERN-7, was B2 GATE-REALITY).**
- B2 printed `reality: no-claim` on every continental or real-network output. CF-05 refines this: a validated public functional, such as named-yard weekly dwell after its prospective gate in §21, carries its own scoped claim (estimand × support × vintage × evidence role).
- Integrated operational results stay `no-claim` until their binding decision inputs and outcomes qualify.
- Every real-network output also prints the share of `Estimated` method-of-operation units and the share of synthetic crew districts.

### 15.19 Discriminating experiments

The cheapest tests that could kill or reshape the design run first. B2's test numbering is kept, and new tests continue it. Test IDs follow the plan scheme `T-<AREA>-n` with the B-file number kept (ID-23; D10a App B.5): B2 T-0nn is T-KERN-n everywhere in this draft, so T-001 is T-KERN-1. Each row gives the round-0 ID it replaces.

| Test | Kills or reshapes | Method (short) | Potency | Cost |
|---|---|---|---|---|
| **T-KERN-12 causality hand-trace** (was T-012; new; C-B2-01; extended by R1 review C items 2 and 3) | The kernel contract itself | FX-KERN-1…3, run under the frontier monitor; FX-KERN-6 (executing-key children), FX-KERN-7 (partial write before an invalid child, with cancellation and restore at the prior checkpoint), FX-KERN-8 (two grants racing for the last receiving track), FX-KERN-9 (truth stop with held effects, §15.4.4; round 2; extended by R3 review C item 2 with a post-stop cadence, an actor-stale answer, a private timeout and a lost-reply retry across restore), FX-KERN-10 (two holders of one direction, §15.7; R3 review C item 3) and the FX-KERN-2 fork-placement extension (§15.4.5; round-2 fresh-eyes fix 7) | Mutation restoring B2 insertion: digest parity passes, monitor fails. Mutations that score children against `last`, that write the world before preflight, or that assign the track after the grant must each fail. FX-KERN-9's mutations (refuse after stop, keep executing, drop frozen deliveries, double cancel, allocate a key for a held action, validate staleness against the kernel frontier, give a retried ID a second disposition) must each fail. FX-KERN-10's mutations (release the direction on the first clearance, serialize every follower, free occupancy on expiry) and FX-KERN-2's (move `AtTick(frontier.t)` silently, order same-target interventions by slice position) must each fail | 3-4 days |
| **T-KERN-1 throughput** (was B2 T-001) | H-003 vs tasks (KILL-KERN-TASKS) vs time-stepped | Subdivision, region and continent; variants (a) pure kernel, (b) entity-as-task over mpsc, (b′) entity-as-fiber (MF-3; cost and the causal-order and replay checks of T-KERN-12 and T-KERN-4), (c) 1 s SoA loop | A 1 µs spin handler must show +1 µs/event ±20%. Run on a scheduled, core-pinned allocation with host, affinity and concurrent load in the receipt, or flag `host-contended` (ID-44). | 1-2 weeks |
| T-KERN-1b integrated (was T-001b; new) | Variant budgets (§15.17) | T1; T1 + T2a-live; T1 + T2b oracle, same event mix | Planted 2× handler cost is visible | 1 week |
| T-KERN-4 D0 (was B2 T-004; extended by R2 review C item 11) | D0 claim (KILL-KERN-D0) | §15.12 axes, comparing trace, canonical-state and required-output digests at the registered proof cuts | HashMap, `f64::exp`, backward insertion; an omitted terminal custody write or changed duty quantity with identical consumed events must fail the state or output witness | 1 week + CI |
| T-KERN-7 avoidance fuzz (was B2 T-007) | PO-KERN-8 | 10⁶ random single-track episodes | The naive rule must deadlock within 10⁴ | 3-5 days |
| **T-KERN-13 progress enumeration** (was T-013; new; C-B2-02) | PO-KERN-9, -10 | Enumerate reachable states of networks with ≤ 8 units and ≤ 4 trains; compare with kernel classification; include ring FX-KERN-4/5 and disruption-trapped cases | Disabling the `Observe` stall check must fail the ring fixture | 1 week |
| **T-KERN-14 HOS actual-duty replay** (was T-014; new; C-B2-02; extended by R1 review C items 1, 4 and 9 and R2 review C items 2 and 9) | PO-KERN-18, PO-CREW-1 | Replay a regular crew that receives its alarm at 12 h and continues (B7 fixture); clause-by-clause planted-violation corpus for the US regime (§20.4); the FRA 77 FR 12408 limbo example and month, interim-release and 24 h boundary cases (§20.4); the two-member, same-tick and late-disruption envelope cases (§20.5); disruption placed before and after the grant, with three distinguishable outcomes (§20.5); the missing-Mexican-rule case (RC-406, §20.4); the R3 review C item 6 cases (an open deadhead before and after month-end, voluntary service for two carriers, an emergency that ends during the tour, exact-boundary controls, the open prefix against a replay cut at the same instant); 10⁶ random rosters and disrupted runs. **M1 scope (R3 review C item 1; round-2 fresh-eyes fix 6):** US and synthetic cases only. The cross-border Canadian cases (§20.5) and the Canadian anchored-day, reset-break and away-lodging cases (§20.4) run under GATE-CREW-4 once BD-0233 admits the CA rows (was: all in the M1 run) | With the guard disabled, `verify` must flag US-A2; with a qualifying US-D exception the same continuation must pass. Mutants that check the average crew member, attribute securement to limbo, wait for the next closed interval, apply the literal US-C1 reading as the default, keep one monthly counter across carriers, or reset duty history at the border must each fail. A journal projection that misclassifies securement as limbo for both guard and verifier must fail. Canadian UTC-midnight buckets, clear-on-reset and start-rest-at-tie-up mutants must fail (in the GATE-CREW-4 run) | 1-2 weeks |
| **T-KERN-15 RNG identity** (was T-015; new; C-B2-03; extended by R1 review C item 7) | PO-KERN-11, -12, -14 | Unrelated extra draw; arena-slot reuse branches; an unrelated creation before a common opportunity, and permuted same-tick creation order | Sequential RNG differs; `ArenaHandle` keying fails; per-kind sequential mint keying and branch-address reuse fail | 3 days |
| T-KERN-8 variance ratio (was B2 T-008, amended) | HYPOTHESIS ≥ 5× | 200 seeds | Self-pair zero is not potency (B7) | 2 days |
| T-KERN-2 Davis sensitivity (was B2 T-002) | Tables vs live micro on timing | 3DEP grades on three corridors with EIS counts; A/B/C ±35%, TE ±10% | ±0.1 percentage points of grade must show large deltas | 2-3 weeks |
| T-KERN-10 / TA-1 replay (was B2 T-010, amended) | KILL-MICRO-LIVE | 1,000 trajectories replayed | Bias of max(2 × tolerance, 15%) on long segments | 2-3 weeks |
| **T-KERN-16 decision and regret** (was T-016; new; DR-2) | GATE-MICRO-2 | TA-1D on small synthetic networks | Planted meet flip | 1-2 weeks |
| T-KERN-3 macro vs meso (was B2 T-003) | T0 validity box | ρ 0.3-0.95, three dispatch policies, with and without crew expiry, on the frozen macro regime battery (R3 review C item 14) | +15% meso service time is flagged at ρ = 0.5; queries just inside, at and just outside each measured edge and in an untested policy regime follow the receipt | 1 week |
| T-KERN-6 max-plus = meso (was B2 T-006; extended by R2 review C item 10) | PO-KERN-17 | Random periodic fixed-order plans with mixed period lags; the §15.14 lag-two and lag-three fixtures checked against a direct unroll | Swapping two trains; dropping arc lags or release lower bounds | 3-5 days |
| T-KERN-9 single-replication wall time (was B2 T-009) | KILL-KERN-PDES | Continental, one sim-year, one core | Direct measurement; report host load | hours |
| **T-KERN-17 runtime boundary** (was T-017; new; C-B2-04) | GATE-KERN-5, GATE-RT-1 (one run, two receipts) | Cancel and interactive step while the admitted sweep allocation is saturated, with a full queue and the worst admitted noninterruptible handler, reducer or micro call | A planted handler that ignores cancel must be caught | 3 days |
| T-KERN-5 EP 724 yard probe (was B2 T-005; restaged by R1 review C item 12) | Yard model form (§17.10), staged: public forecast score, then mechanism cases | 5 named yards for the public stage; sealed intervention-labelled synthetic facilities for the mechanism stage | Blocked or shuffled week labels; matched-mean facilities with different binding resources | 3-4 weeks |
| T-KERN-11 focus boundary (was B2 T-011, deferred; criterion adopted r5 from BD-0281, CO4-I6-6 (b)) | Macro-boundary regions and §15.14's T1 refinement through boundary ports (criterion rewritten r7, DR OP-08) | On a synthetic macro-boundary region, the hybrid run (T1 region, T0 exterior, `BoundaryPort`s with their declared `FeedbackBasis`) is compared with a whole-network T1 run on the same seeds. Cases: block a gateway; fill the receiving yard; delay the only returning locomotive set; divert traffic until a neighbouring corridor crosses its knee. Pass: (i) the port ledgers conserve exactly (offered = admitted + Δexternal queued + diverted; admitted − completed = Δregion stock) and every mobile resource's circulation record closes; (ii) backlog location (inside the region or on which exterior resource), throughput and resource conservation agree with the whole-network run within the declared tolerance; (iii) the chosen §15.14 alternative equals the whole-network run's, or the run reports the decision as unresolved and expands or iterates (§15.14). Exact equality applies to the accounting identities, never to forcing every offered arrival into the region. Was (r5–r6): "the refined region's realized boundary inflows equal the injected flows exactly", which a hybrid passes while injecting trains through a blocked gateway. Required only before a hybrid run (BD-0191 refines nothing without it) | A planted boundary leak (a flow dropped or duplicated at the cut) must fail conservation; a one-way-injection mutant (offered forced equal to admitted) must fail the blocked-gateway case on backlog location; a mutant that mints a fresh locomotive set at return must fail circulation. Green control: an open-system region with no blocking passes with `OpenByDeclaration` | About 5 days on BD-0281 (was 3; BD-0281 rewritten by I6 in r7, CO7-I6-2 (b)) |

**The single cheapest killing test** is T-KERN-12 together with the T-KERN-1 skeleton. If the causality contract or the 2 µs floor fails on a synthetic subdivision, nothing else in §15 matters until it is fixed.

### 15.20 Assumptions register

| ID | Assumption | Test / monitor | If false |
|---|---|---|---|
| A-KERN-1 (was B2 A-001) | A continental meso sim-day is about 5.9×10⁶ events (range 2×10⁶-2×10⁷). Inputs: about 5.0×10⁸ US Class I train-miles/yr × 1.3 North American factor. Partial check: BNSF alone reported 139,287,785 train-miles in R-1 755 for 2025 and 143,823,855 freight train-miles in Form 55 (B4:278 P8, B4:276 P5). | OPEN-KERN-1; T-KERN-1 counts | A 3× error keeps continental studies at 9-18 s per sim-day (RA-4). The gym stays regional. |
| A-KERN-2 (was A-002) | Handler cost is 0.3-1.0 µs/event | T-KERN-1 | Queue and layout redesign (GATE-KERN-1) |
| A-KERN-3 (was A-003) | Time-stepping costs about 227× the event-driven work | T-KERN-1 (c) | Revisit H-006 at meso |
| A-KERN-4 (was A-004) | The continental snapshot is about 295 MB (B2's 287 MB plus the wider key), and a fork takes about 30 ms | T-KERN-1 memory | Copy-on-write snapshots |
| A-KERN-5 (was A-006) | Timing-segment tables are about 0.2 GB | Table build | Coarser classes; on-demand memoization only |
| A-KERN-6 (was A-009; restated per ID-44) | The host has 36 physical cores, heavily shared (load about 200 on 2026-11-27). Available throughput is HYPOTHESIS until measured. Round 0 assumed about 16 effective cores under contention; that figure is not a planning basis. Every budget is stated in core-seconds per unit of work, and campaign wall times are HYPOTHESIS until T-KERN-1 runs on a scheduled core allocation. No budget assumes dedicated cores. | T-KERN-1 and T-KERN-1b on a recorded scheduled allocation, with host, affinity and concurrent load in the receipt | Keep core-seconds per unit of work. Re-estimate wall time, memory limits and admission from measured scaling. |
| A-KERN-7 (was A-010) | 100-300 dispatch decision epochs per subdivision sim-day | Gym logs | Decision throughput target moves |
| A-KERN-8 (was A-011) | The `i64` ms tick, 5 ms micro dt and 1 s table quantum are adequate | T-KERN-2 meet flips at the quantum | Finer quantum (cost: table size) |
| A-KERN-9 (new; RA-1) | Running time depends mainly on (segment, class, entry, exit, restriction) | TA-1, TA-1D | Add aspect and following-train keys, then T2a-live, then KILL-MICRO-LIVE |
| A-KERN-10 (new; amended by R1 review C item 4) | The admitted braking, stopping, securement and relief envelope (§15.9) is conservative for the declared scenario class. Round 0 assumed instead that a train can always stop in place. | Compare the conservative bounds with the micro oracle (T2) on a long consist under a late restriction. Location constraints (blocked grade crossings, stops on bridges or in tunnels) are **HYPOTHESIS** constraints, evaluated only under admitted rule data (§26). | Admit shorter moves, earlier stops or scheduled relief. Unresolved operating support stays explicit. |
| A-KERN-11 (new) | A round cap of 64 per tick never binds in a correct model | Zero-time guard telemetry | Raise the cap only with a declared variant |
| A-MICRO-1 (was A-005, corrected) | T2b about 758× real time; T2a 0.36 ms per train-hour (2,778 train-h/s, not 10⁴) | T-KERN-1b | Variant admission tightens |
| A-MICRO-2 (was A-007) | Grade dominates Davis for timing: 0.15% grade ≈ all of Davis at 40 mph for a 286k-lb car (3.02 lb/ton) | T-KERN-2 | Timing tables need Davis calibration (GB-MICRO-1 flips) |
| A-MICRO-3 (new) | Energy QoIs calibrate at carrier-year level (R-1 750) but not at segment level | Fuel census | Energy stays `Estimated` at every finer support |

### 15.21 Galaxy-brain cards (illustrative values unless marked FACT)

**GB-KERN-1 (was B2 GB-2). Practical capacity is a knee, not a number.**
- **Equation.** Kingman: W_q ≈ [ρ/(1−ρ)] · [(c_a² + c_s²)/2] · τ, with ρ = n·τ/1440.
- **Substituted.** τ = 35 min of bottleneck occupancy, so theoretical capacity is 41.1 trains/day; c_a² = 1, c_s² = 0.25.

  | Trains/day | ρ | Wait per train | Daily delay |
  |---|---|---|---|
  | 30 | 0.73 | 59 min | 29 train-h |
  | 34 | 0.83 | 104 min | 59 train-h |
  | 38 | 0.92 | 264 min | 168 train-h |

  Going from 30 to 38 trains (+27%) multiplies daily delay by 5.7.
- **Intuition.** Near the knee, waits push crews past their deadline. Recrews lengthen τ, which raises ρ again: a positive feedback the formula lacks (GB-CREW-1). That feedback is why meso, with endogenous HOS, is authoritative and T0 has a validity box.
- **Assumptions.** A single bottleneck, renewal arrivals, FIFO and stationarity.
- **Flip.** T-KERN-3 shows planned meets or priority dispatch shift the knee by more than 15%. T0 then needs policy-specific fits, or is withdrawn above ρ = 0.6.

**GB-KERN-2 (was B2 GB-3). The max-plus eigenvalue sizes a unit-train fleet.**
- **Equation (amended by R2 review C item 10).** On the admitted fixed-order source graph (§15.14), the minimum feasible period is bounded by the largest circuit ratio λ = Σ elapsed ticks / Σ period lag. A specified phase timetable must satisfy every original precedence constraint at period T. T − λ is the cycle slack, and recovery from a delay is checked on the pinned delayed trajectory, not inferred from slack. Round 1 wrote x(k+1) = A ⊗ x(k) with "stable iff λ ≤ T", which gives every arc lag one and calls the zero-slack case robust.
- **Substituted.** Load 8 h, loaded run 20 h, unload 6 h, empty run 18 h: a 52 h set circuit and an 8 h loading-track circuit (lag one: one loading per period). With T = 24 h:
  - with two sets, a set returns to the loader two departures later, so the set circuit has lag 2 and λ = max(52/2, 8/1) = 26 h > 24 h. The plan is infeasible at that period and drifts by about λ − T = 2 h per period;
  - with three sets the lag is 3, λ = max(52/3, 8) = 17.3 h, periodically feasible with 6.7 h of cycle slack. Whether a given delay is absorbed is read from the recovery trace.
- **Intuition.** Over integer ticks λ is an exact rational, so the same algebra sizes the fleet *and* is a D0 oracle for the kernel (TA-3).
- **Flip.** On-demand or tonnage operation, stochastic delays, or dispatch reordering.

**GB-KERN-3 (was B2 GB-4, with E102 corrected). Kernel speed is events times handler cost; tasks multiply it.**
- **Equation.** Core time per sim-day = N_ev × c_ev (+ N_ev × c_task if each event is a task). Budgets are core-seconds (ID-44).
- **Substituted.**
  - Continental, N_ev = 5.9×10⁶ and c_ev = 0.5-1 µs: 2.9-5.9 s per sim-day.
  - Tasks add 4.4-10.7 µs per event (E042): +26-63 s per sim-day (9-21×).
  - At MOR's illustrative 10⁷ events the overhead is 44-107 s per sim-day (ERR-1; E102's 100-230 s was a misquote of E042).
  - Fibers cost about 2.7-6.9 s per 10⁷ children (MF-3, C051), so cost alone does not refute an entity-as-fiber design. The binding reasons against entities as tasks or fibers are causal order, D0 determinism and replay (§15.2, KILL-KERN-TASKS).
- **Intuition.** Rail is event-sparse. Any per-event overhead larger than the handler dominates, so replication parallelism beats spatial decomposition on cost, complexity and determinism.
- **Flip.**
  - Handlers at ≥ 10 µs, for example an optimization per meet. That cost belongs in the *policy*, batched across worlds.
  - T-KERN-9 measures more than 2 h per sim-year (KILL-KERN-PDES).

**GB-KERN-4 (new). Model-predictive dispatch by CRN forks.**
- **Equation.** Decision cost = candidates × replications × (fork + horizon run).
- **Substituted.** A subdivision fork takes under 0.1 ms. A 12 h horizon costs about 1.9 ms at 3.8 ms per sim-day. Sixteen candidate grant sets × 8 CRN replications = 128 forks, about 256 ms per decision. At 100 decisions per sim-day that is about 26 s per sim-day, about 6,700× the raw kernel.
- **Intuition.**
  - Latent-life CRN makes each paired preview a low-variance comparison of the *same* future under different grants.
  - A forking agent is affordable for evaluation, studies and a sealed disruption battery, not for RL training at scale.
  - It must run on *belief* forks (B3 S-5); a truth fork is evaluation-only.
- **Falsifier.** On the sealed disruption battery (B8 §4.2), the fork-preview agent fails to beat `LookaheadMeet` and the plan-plus-exceptions agent on delay regret at matched decision budget.

**GB-MICRO-1 (was B2 GB-1). The Davis equation matters for energy, not for timing.**
- **Equation (FACT, W3).** RP-548 R′(V) as in §15.13. Grade adds 20 lb/ton per 1%.
- **Substituted.**
  - A 286k-lb car (w·n = 143 t) at 40 mph: R′ = 1.300 + 0.507 + 0.600 + 0.615 = 3.02 lb/ton. A 0.15% grade adds as much.
  - With 12,000 rail hp, balancing speeds are 68.2 mph level, 25.3 mph at 0.5% and 14.2 mph at 1.0%.
  - With the A term at 65% (Pilbara fit), they become 71.6, 26.2 and 14.5 mph. Running time changes 2-5% on grade and about 0 when speed-limited.
  - Wheel energy over 100 level miles at 40 mph changes −15% (8,594 → 7,301 kWh).
- **Intuition.** Network timing is governed by grade, power-to-weight and speed limits. Davis uncertainty is an energy problem, so tables carry timing and energy QoIs carry `Estimated`.
- **Flip.** T-KERN-2 finds more than 5% running-time sensitivity on ruling segments, or meet flips above 10%.

**GB-MICRO-2 (new). Is fuel the biggest physics-computable money line? (B6 H-006, deferred here.)**
- **FACT (B4:278, P8).** BNSF 2025: 1,111,200,197 gallons of freight diesel and 1,119,892,875 thousand GTM, about 1,008 GTM per gallon.
- **Substituted (illustrative price $3.00/gal).** About $3.3bn per year. A 3% energy saving from pacing, DP management or meet planning that avoids stops would be about 33 M gallons, or about $100M per year.
- **Intuition.** A few percent of fuel can exceed many maintenance optimizations. Stops and restarts at meets cost both time and fuel, so dispatch quality appears in the fuel line.
- **Assumptions.** The price is illustrative. Savings rates are hypotheses until T2a-live energy is calibrated to R-1 750 at carrier-year support.
- **Falsifier.** T-ASSET-1 (was B6 T-001): track and structure renewal capex plus MOW opex exceed fuel expense in most US Class I carrier-years 2015-2025. Fuel then drops in priority.

### 15.22 Proof obligations, gates and kill criteria

| PO | Statement | Verification |
|---|---|---|
| PO-KERN-1 (was B2 PO-KERN-01) | Event keys are unique; the trajectory does not depend on the queue implementation | Two queues give equal digests over 1,000 seeds |
| PO-KERN-2 (was B2 PO-KERN-02; amended by R1 review C item 6; package split per ID-57) | Purity: no path to asupersync, `rand`, `std::time`, frankenscipy or solvers in the transitive package closure rooted at `frr-kernel`, under every shipped application feature selection; no float in meso state; no hash-order iteration. No leaf crate imports `frr-kernel`, and each shared value type has one definition (§15.3). | Dependency-closure gate over each feature selection, including a combined gym-and-solver build; clippy deny-list; T-KERN-4 mutations; the §15.5 schema compilation witness (a planted leaf-to-kernel import and a second `EventKey` definition must fail) |
| PO-KERN-3 (was B2 PO-KERN-03, amended CF-01/03/06) | Cars, locomotives and crews are conserved every event. Mass-distance is conserved exactly in kg·mm (`i128`). Every unit has valid span coverage in the world version. Σ usage events = accumulators. | TA-6; property tests; coverage check |
| PO-KERN-4 (new, C-B2-01) | Committed keys increase strictly, checked by a monitor independent of digest parity | FX-KERN-1…3; mutation restoring B2 insertion is caught while digest parity passes |
| PO-KERN-5 (new, C-B2-01; amended by R1 review C item 2) | Every handler child is assigned a key greater than its executing key, and every external insertion a key greater than the committed boundary, so every committed key is greater than the frontier. Decision-originated effects land at the next round or later. Fork injections land at the next round or later, or are refused (RC-610): one boundary, `InjectAt::AtTick(t′)` with `t′ ≤` the frontier tick is refused and nothing earlier than `(t, r+1, Exogenous)` is ever assigned (§15.4.5; round-2 fresh-eyes fix 7). | Property tests over random handler graphs and random boundaries; FX-KERN-6; the FX-KERN-2 extension (§15.4.5) |
| PO-KERN-6 (new, C-B2-01; amended r6b, R6 fresh-eyes #11) | No zero-time cycle: the round and event caps hold; every cycle in the zero-delay registry has a declared decreasing variant; the registry equals the same-tick edge set derived from the handlers' `SAME_TICK` declarations (§15.4.6) | CI graph check plus a planted zero-delay loop, which must raise RC-523. Also an emptied registry and a registry missing one declared edge, which must each fail CI, and a handler that schedules an undeclared same-tick child, which must raise RC-523 |
| PO-KERN-7 (was B2 PO-SAFE-01) | No unit over capacity; conflict sets never overlap; standing train length ≤ clear length | Assert on every commit; property tests |
| PO-KERN-8 (was B2 PO-SAFE-02) | No grant creates a circular wait | T-KERN-7: zero deadlocks in 10⁶ episodes; the naive rule deadlocks within 10⁴ |
| PO-KERN-9 (new, C-B2-02) | Every circular wait is detected at the next `Observe` or quiescence point, whether or not a grant occurs | Ring fixture FX-KERN-4; disabling the stall check fails it |
| PO-KERN-10 (new, C-B2-02) | `ProgressClass` agrees with an independent enumerator on every reachable state of enumerable networks. `RuleBlocked` count = 0 on the fixture set, or each case has a declared maneuver. Infeasible initial states are refused at load. | T-KERN-13 |
| PO-KERN-11 (was B2 PO-RNG-01, amended C-B2-03; amended by PO-DET-4, §36) | Draws are a pure function of `(world, stream, stable_entity_key, ordinal)`, where `world` is the comparison namespace and the entity key is the logical identity from the persisted comparison manifest (§15.10). Exogenous draws do not change under policy change. Draws do not change under arena-slot reuse, an unrelated creation or a permuted creation order. | T-KERN-15; the `ArenaHandle`-keying and sequential-mint mutations fail |
| PO-KERN-12 (new, C-B2-03) | One unrelated extra draw leaves every other entity's draws unchanged | T-KERN-15; the sequential control must differ |
| PO-KERN-13 (was B2 PO-SNAP-01; amended by R1 review C item 7) | Resnapshotting the restored world yields the same canonical bytes, including the frontier, serial counters, the stochastic identity map, the table revisions and the outstanding actions; continuing both runs reaches the same subsequent commit digest | Round trip at random boundaries, then continuation to a later checkpoint |
| PO-KERN-14 (was B2 PO-SNAP-02; extended by R1 review C item 7) | Forks with empty interventions give identical digests. Forks whose interventions create different entities keep the common opportunities' draws identical, and independent branch-only creations get distinct addresses. | 1,000 seeds; T-KERN-15 creation-order fixtures |
| PO-KERN-15 (new, CF-02; extended in round 2; amended by R3 review C item 2) | With equal delivered information, actor-facing outputs are identical across different truths until authorized disclosure. Actor receipts and private dispositions are compared under their own contracts: actor receipts (action ID and actor disposition, no private key or frontier field) must be equal across the twins, while each accepted action ID has one original ticket, a legal private status history (`Queued`, `Deferred`, `HeldAtStop`) and exactly one terminal disposition (`Applied`, `NotApplied`, `TimedOut` or `CancelledAtClosure`) by terminal closure, in the evaluation channel. The scorer checks `accepted = terminal + outstanding` at checkpoints and `outstanding = 0` at terminal closure. This includes a pair in which one twin is truth-stopped (r2), a desk cadence after the stop, an actor-stale answer, a fixed-tick answer that times out privately, a lost-reply retry across restore (§15.4.4), and actions queued or deferred before the stop (r4). Was (r2): "the kernel's `submit` behaves identically on both"; (r3): "exactly one private disposition". | Twin-A/Twin-B; T-GYM-3 (was B3 T-003) leak battery as potency; FX-KERN-9 with its r3 and r4 extensions (BD-0113, BD-0132) |
| PO-KERN-16 (new, CF-07) | Every outward code comes from the one registry. 7xx private-actuation outcomes never appear in an actor schema or channel. | Registry generator check; ARH-13 |
| PO-KERN-17 (was B2 PO-TIER-03; extended by R2 review C item 10) | Max-plus λ and delay propagation equal meso exactly on deterministic periodic fixed-order plans, with λ computed from the period-lag source graph (Σ elapsed / Σ lag) and the normalized CSR checked against a direct unroll | T-KERN-6 |
| PO-KERN-18 (new, C-B2-02; amended by R1 review C item 4) | No train is admitted to a movement whose conservative stopping and securement envelope ends after the earliest binding activity-specific deadline of any required employee. Every crew is stopped and secured by its deadline, including emergency allowances, unless a recorded exogenous disruption defeats the admitted envelope, in which case the realized violation is recorded for scoring. A violation whose disqualifying facts were already in the factual prefix at the grant is an admission defect (RC-524), not a disruption outcome (R2 review C item 2). | Property tests over 10⁶ random rosters and disrupted runs; cross-checked by PO-CREW-1; the T-KERN-14 two-member, same-tick and late-disruption cases, with the disruption placed before and after the grant |
| PO-KERN-19 (new, R1 review C item 2) | Each event commits atomically: the consumed event, touched state, child keys, origin counters, usage, staged observations and frontier commit together or not at all. The report sink reads committed deliveries only. | FX-KERN-7; a mutation that writes the world before preflight must fail; cancellation and fault injection immediately before commit (GATE-KERN-3) |
| PO-KERN-20 (new, R1 review C item 3; extended by R3 review C item 3) | Reservation atomicity: one kernel transaction acquires every resource an individual move, cut or possession needs; two grants never both hold the last unit of a resource; a release frees only claims owned by the releasing grant; an expired unused reservation releases no occupied track; an opposing direction stays excluded until the last live same-direction claim on a segment clears | FX-KERN-8, FX-KERN-10 (two holders of one direction, an opposing request, one unused cancellation, actual tail clearance and restore), PO-YARD-2, PO-MOW-3 race fixtures. Mutations that assign after grant, release the direction on the first clearance or free occupancy on expiry must fail |
| PO-KERN-21 (new r7, DR OP-04) | Shared-occupancy separation: no committed entry into a unit of capacity k > 1 that holds another train or standing cut lacks a valid `SeparationWitness` (ordered occupied intervals, stopping envelope, visibility basis, fouling limits) or a `CouplingAuthorization`; any invalidating event (visibility, a newly reported cut, a holder's interval change) forces a recheck at that event; without a witness the move is serialized and the conservatism is reported (T-KERN-13) | FX-KERN-11 (the §15.7 OP-04 fixture: opposing shoves, follower and stopped cut, fouled turnout, permitted coupling, visibility reduction after grant, snapshot and restore with two movements in the zone); non-intersecting protected moves pass; the count-and-length-only mutant must fail |
| PO-KERN-22 (new r7, DR OP-07) | Securement: no equipment is left unattended without a complete `SecurementProof` for its current consist revision, site and grade envelope; every `SecurementInvalidation` is detected at its event; release happens only through `SecurementRelease` with charge evidence; securement work in a `DutyProposal` is the proof's work, never a fixed allowance; compliance and modelled holding adequacy are labelled separately | FX-KERN-12 (the §15.7 OP-07 fixture: two stop sites, detached cut, inoperative hand brake, changed grade hypothesis, long unattended interval, reattachment to a charged trainline); the supported-site control passes; the fixed-allowance mutant must fail |
| PO-KERN-23 (new r7, DR OP-08) | Hybrid boundary ports conserve exactly per class and direction (offered = admitted + Δexternal queued + diverted; admitted − completed = Δregion stock); every mobile resource's circulation record closes; a run's `FeedbackBasis` is declared and, for `Bound`, its receipt is checked before the result is used | T-KERN-11 (rewritten r7); boundary-leak, one-way-injection and minted-at-return mutants must fail |
| PO-MICRO-1 | TA-7 closed forms hold (f64 to 1e-9 relative) | Known answers |
| PO-MICRO-2 (amended by R1 review C item 8) | Identical producer inputs give identical table digests. The initial table set is pinned in the world identity, and every later table revision is a forward immutable event whose bytes or digest are in the replay input, so D0 replay never regenerates a producer | Digest tests; overlapping-restriction, single-clearance and cold-cache-restore fixtures |
| PO-MICRO-3 (amended by R1 review C item 8 and R2 review C item 12) | Point-estimate rounding is bounded per row (half a quantum, ties to even). Enforced limits round conservatively, outward. Every enforced bound is typed by use and by its start and end milestones, and its consumer measures it from the same realized events. Cumulative route error and its direction are reported. Round 0 also claimed route-level unbiasedness, which half-even rounding does not guarantee when a route reuses a row. | Property tests with fractional-quantum bounds, repeated rows, overlapping restrictions and a planted unsafe nearest-rounding mutant, which must fail; the §15.13 delayed-entry fixture (expected-arrival substitution, grant-as-origin and release-at-predicted-clearance mutants must fail) |
| PO-MICRO-4 (tolerance r4; stored energy r7, DR OP-13) | T2b energy balance closes: W_external = ΔKE + ΔPE + ΔU_recoverable + W_resistance + W_braking + W_internal_dissipation, with declared sign conventions and every modelled storage named, within ε_abs + ε_rel·G of the declared gross-work scale G (TARGET ε_rel = 10⁻⁶, ε_abs = 1 J; §15.13 T2b oracle content). Irreversible loss and recovered energy are reported separately. Was: "work by tractive effort = Δ kinetic + Δ potential + resistance + braking + draft-gear dissipation, within 10⁻⁶ of gross work", which flagged a stopped run with compressed draft gear | Analytic two-mass cases within 10⁻⁹ relative error; the §15.13 fixture (load and unload cycle, stopped compressed gear storing 50 J at 1 MN/m and 1 cm, hysteresis loop, near-zero gross work); the no-storage-term and storage-as-dissipation mutants must fail. **Parts (r7; CO7-I6-2 (a)).** M1 proves only the stored-energy case: BD-0336 runs FX-KERN-13 on the analytic two-mass model. BD-0265 proves the whole obligation on BD-0278's T2b oracle |
| PO-MICRO-5 | Fixed-point T2a-live matches f64 T2a within 1 s per train-hour on TA-7 and T-KERN-2 profiles | Differential test |
| PO-MICRO-6 (new r7, DR OP-06) | A T2b row admitted for a repeated-braking, stopping, long-train or severe-grade decision binds `PneumaticSupport::Modelled` or `ConservativeEnvelope` on its stated domain; a `SimpleOnly` or `Unsupported` row is refused for that scope, never silently used | The §15.13 pneumatic fixture (full versus partial recharge, repeated applications, located leakage, mixed valves, ECP link loss, braking after a long descent); single-application control; the length-and-signal-speed-only mutant must fail |
| PO-MICRO-7 (new r7, DR OP-01) | Grade enters T2 only from the consumed `RailProfile`: line grade and mass-weighted train grade have distinct identities, a structure interval without rail support is `UnsupportedInterval` and never measured grade, and potential energy follows the reconstructed rail path | The §15.13 grade fixture (level bridge over a valley, tunnel through a ridge, cut and fill, shifted centreline, datum mismatch, long train over a grade transition); at-grade tangent control; the terrain-on-structure mutant must fail. **Parts (r7; CO7-I6-2 (a)).** M1 proves only the T2a part: BD-0337 runs FX-KERN-14's bridge and tunnel cases on the T2a producer. BD-0365 (M2) completes the obligation in T2 (line versus mass-weighted train grade, potential energy on the rail path). The reconstruction of the profile itself is the Fieldbook half, D3's PO-INF-13 (BD-0162) |

| Gate / kill | Threshold (TARGET) | When | Fallback if failed |
|---|---|---|---|
| GATE-KERN-1 (was B2 GATE-KERN-01, amended C-B2-04) | T-KERN-1: ≤ 1 µs/event on the subdivision world and ≤ 2 µs on synthetic continental (≤ 72 min/sim-year) | M0 spike, M1 exit | Below 5×10⁵ events/s: redesign queue and layout before feature work |
| GATE-KERN-2 (was B2 GATE-KERN-02) | T-KERN-4 passes on every axis and every mutation build fails at least one | M1 | KILL-KERN-D0 |
| **GATE-KERN-3** (new, C-B2-01; B8 "critical fix required before M1 exit"; extended by R1 review C item 2) | T-KERN-12 green, including FX-KERN-6/7; PO-KERN-4…6 and PO-KERN-19 green; monitor potency shown; cancellation and fault injection immediately before commit leave the prior checkpoint intact (shared with §36's resumability witness) | **M1 exit, blocking** | No M1 exit |
| GATE-KERN-4 (new, C-B2-02; r7, DR OP-04 and OP-07) | T-KERN-13 green; PO-KERN-7…10, PO-KERN-18, PO-KERN-21 (FX-KERN-11) and PO-KERN-22 (FX-KERN-12) green; conservatism share of the avoidance rule and of separation serialization reported. Was: PO-KERN-7…10 and PO-KERN-18 | M1 | Capacity studies print `rule-conservative` |
| GATE-KERN-5 (new, C-B2-04; co-owned with §33) | T-KERN-17: cancel-to-drain ≤ 50 ms p99 under a saturated admitted sweep allocation; interactive step p99 within its declared budget while the sweep runs. The same run yields the GATE-RT-1 receipt, and 50 ms p99 is GATE-RT-1's default envelope until OPEN-RT-2 freezes the budgets (D9 §33) | M1 | Smaller admission caps; sweeps off the daemon host |
| GATE-KERN-6 (was B2 GATE-TIER-02; amended by R3 review C item 14) | File the macro TA-2 support and refusal receipt (the admitted `rho_ranges_milli` and their `agreement` receipt) and, separately, the TA-3 periodic feasibility and replay receipt. Expose each only on its tested support; T0 refuses outside it (RC-241). Was: "TA-2 validity box published; T0 refuses outside it". | M2 | Retain a lower-utilization box through at most ρ = 0.6 where that scope passed. Otherwise refuse the macro query or refine to T1 (was: "T0 withdrawn above ρ = 0.6") |
| GATE-KERN-7 (was B2 GATE-REALITY, amended CF-05) | Every real-network output carries a scoped claim, the share of `Estimated` units and the share of synthetic crew districts | Always | Output refused |
| GATE-KERN-8 (new, C-B2-04; ID-33; held text adopted r4, CO3-11; two outcomes r5, R5 review C item 11) | On the registered production T1 workload (§15.14, `scn:continental-aggregate/v0`), record the actual committed event count, workload digest, scheduled allocation and measured core time for the year, including its required bounded outputs and verifier work (§15.17). File separate outcomes for ≤ 1.1 µs per committed event and ≤ 40 core-minutes per completed year. Admit the 40-minute budget only when both pass. A fixture receipt at 6.5 million events/day and 1.1 µs/event passes the rate and fails the annual budget. Was (r4): one threshold, "≤ 1.1 µs/event (≤ 40 min per simulated year per core)" | M2 (BD-0193, BD-0244) | Budget from measured work and its uncertainty, and say so. Use the 72-minute projection only when the demonstrated GATE-KERN-1 rate and the workload's measured count support it |
| GATE-KERN-9 (register-owned until r4; B8 §4.4, spine §9 M2; CO3-11) | T0 executes the one-year three-country aggregate scenario v0 (§15.14). T1 refinement is exercised on a validity-box exit or a ranking disagreement, only after T-KERN-11 (rewritten r7) passes with PO-KERN-23's port conservation and circulation checks. Every output carries country and boundary coverage by layer (geometry, rights, service, traffic), `Estimated` shares and scoped claims (GATE-KERN-7). A scripted border fixture conserves car custody and suppresses advancement on a notice alone. Measurement: E2E continental scenario and evidence contract [INT]; GATE-KERN-8 measures T1 throughput separately [PERF]. Pass: continental v0 delivered for its tested scope; BET-9 proceeds to M4 screens with measured gaps fed forward | M2 (BD-0193) | Continental deliverable slips; BET-9 shortfall recorded; admissible regional screens preserved |
| GATE-KERN-10 (new r7, DR A-03) | Mechanism intervention points: the wait-dependency view is built from committed facts only, every `InterventionBody::Mechanism` replays under latent-life CRN with PO-KERN-13/14 holding, and the §15.11 joint-blocker demonstration (crew plus departure track) passes with its single-cause control and the whole-loss-credit mutant failing. Attribution itself is filed by D7's GATE-DEC-5 (M5, I4), which follows this gate; D8 §28.4's regret attribution consumes the same view and interventions, and GATE-ARENA-5 requires this gate first (I5) (CO7-I4-10 (d), CO7-I5-8 (b)) | M5 (after GATE-KERN-4 and §24.3's E09 decomposition) | The feature stays out; explanations use labelled parameter forks only |
| GATE-MICRO-1 (was B2 GATE-TIER-01, arrival part) | TA-1 with amended potency, for the T2a default and every T2b class in the manifest. r7: with PO-MICRO-4 (stored-energy balance, DR OP-13), PO-MICRO-6 (pneumatic admission, DR OP-06) and PO-MICRO-7 (rail-profile grade, DR OP-01) green for those classes; PO-MICRO-7's bridge and tunnel cases and PO-MICRO-4's analytic stored-energy case also run at M1 as counterexample-suite fixtures on the T2a producer and the two-mass analytic model. These are partial proofs only: BD-0337 and BD-0336 at M1, completed by BD-0365 (M2) and BD-0265 on BD-0278's T2b oracle; PO-MICRO-6 is BD-0364 (was "(I6 hand-off)"; CO7-I6-2 (a), (b)) | M2, filed after the kernel (WP-22; r4) | Per-class table refinement |
| GATE-MICRO-2 (new, DR-2) | TA-1D decision and regret test passes per class | M2, filed after WP-22 (r4) | T2a-live for the class; then KILL-MICRO-LIVE |
| GATE-MICRO-3 (new, C-B2-04) | Each variant meets its own performance target in T-KERN-1b; T2a-live admission receipts exist for every live class | M2, filed after WP-22 (r4) | Variant not admitted |
| KILL-KERN-PDES (B2 name kept) | No spatial decomposition or PDES unless T-KERN-9 measures > 2 h per continental sim-year on one core **and** a named decision needs single-replication latency below that | Continuous | Replications remain the parallel unit |
| KILL-MICRO-LIVE (B2 name kept) | Live micro-meso co-simulation (H-007) is built only for classes that fail TA-1D after key refinement *and* after T2a-live | Continuous | Tables and the oracle remain the default |
| KILL-KERN-TASKS (was B2 KILL-H004; restated per MF-3, ID-11) | Any proposal to make trains, cars or crews runtime tasks or fibers must first show causal order by committed frontier and minted identity, D0 trajectory determinism and bitwise replay (T-KERN-12, T-KERN-4), and then beat GATE-KERN-1 on the T-KERN-1 harness. The binding refutation is causal and replay, not cost. The (b) task variant's cost is a standing refutation of the task tier only. The (b′) fiber variant (about 2.7-6.9 s per 10⁷ children, MF-3) is measured, but its cost alone does not decide it. | Continuous | — |
| KILL-KERN-FSDEP (was B2 KILL-FSIM-DEP) | No Cargo dependency on fs-ports or fs-system until GATE-FSIM-RECONV (E012) | Continuous | Pattern lifts only |
| KILL-KERN-CONT (register-owned until r4; BET-9 falsifier, D1 §2; CO3-11) | Census (D1 BET-9; r6, CO6-I1-5, R6 review A item 3). Before M4 refinement, pin a nonempty roster of the disruption and capacity decisions to rescreen, each with its required evidence standing. BD-0243 counts one final disposition per roster entry after refinement, regardless of worlds, regions or retries. With N the roster size, K the completed decisions returning "needs evidence" and U those with no verified disposition, the kill fires if K > N/2, clears if K + U ≤ N/2, and is otherwise unresolved. BD-0244 files the disposition beside its GATE-KERN-8 receipt. A T-KERN-9 latency measurement alone never fires this kill: it goes only through KILL-KERN-PDES (row above). Was (r4–r5): "Most screened continental decisions still return 'needs evidence' across admissible worlds after sensitivity-driven refinement. Measurement: screen outcome census [KA]. Pass: not fired", with no counting unit or filer | M4 | The evidence gaps become the product (I-03); spatial decomposition only if KILL-KERN-PDES fires |
| KILL-KERN-D0 (was B2 KILL-INT-D0) | T-KERN-4 shows meso cannot be D0 without float state | M1 | Meso is D2 per ISA, stated everywhere; cross-ISA paired comparisons refused (RC-607) |

### 15.23 OPEN items

| OPEN | Question | Owner | Decision rule / cheapest step | Default until decided |
|---|---|---|---|---|
| OPEN-KERN-1 (was B2 OPEN-1) | North American train-miles and train starts per day | Train Sheet + Yard Check | R-1 755 for six US Class Is, StatCan, ATTRAPI; about 1 day | A-KERN-1 |
| OPEN-KERN-2 (was OPEN-2) | Real ns/event | Train Sheet | T-KERN-1 skeleton; 1 week | A-KERN-2 |
| OPEN-KERN-3 (was OPEN-3) | Coverage of method of operation by segment | Fieldbook (§13) | Probe Form 71 `tracksignaled`, OSM signals (ShareAlike lane), Form 54; 1 week | `Estimated`, flagged |
| OPEN-KERN-4 (was OPEN-4) | PTC failure and enforcement-delay rates; degraded-mode rules | Rule Book (§26) | eCFR 49 CFR 236 subpart I; FRA PTC reports (R5:176); 1-2 days | `Estimated` exogenous stream with wide card |
| OPEN-KERN-5 (was OPEN-7) | Does any gym consumer need continental-scale episodes (U02)? | Owner / Roundhouse | Owner question | Gym is regional |
| OPEN-KERN-6 (was OPEN-11) | Do owner machines span x86_64 and aarch64 for T-KERN-4? | Ballast | Inventory; minutes | D0 claimed per available ISA only |
| OPEN-KERN-7 (was OPEN-12) | Sparse max-plus algorithm | Train Sheet | Literature check plus T-KERN-6 benchmark; 2 days | Karp on CSR |
| OPEN-KERN-8 (was OPEN-13) | Default authority-unit length where the method of operation is unknown | Train Sheet | Sensitivity of delay to unit length 1-4 mi on synthetic worlds; 2 days | 2 mi |
| OPEN-KERN-9 (new; decision rule r4, CO3-11) | Adoption receipt for the final RC numbers for 7xx, 52x, 610 (was D5 608), 241 and 131 | Cab registry (§31), D10; M1; GATE-CAB-3 | File the ID-42 disposition and a cross-surface receipt from App. B.6, including paired RC-608 stale-belief and RC-610 backward-fork cases (§40.6 finding 18, now settled by ID-42). Was (r3): operator confirmation of the ID-16 families; (r2): the question named the old kernel number "608" | App. B.6 governs until the adoption receipt is filed. App B.6 numbers: RC-701…705, RC-720, RC-730, RC-522…524, RC-610, RC-241, RC-131, RC-132; round 3 adds D8's RC-721 (undeliverable crew call) and RC-406 (ID-10 missing crew-duty profile), both adopted here from D8 §31.7 |
| OPEN-KERN-10 (was OPEN-9) | Locomotive inspection intervals and failure statistics | Rule Book / Section Gang | eCFR 49 CFR 229; FRA accident data; 1 day | Scenario parameter, `Estimated` |
| OPEN-KERN-11 (new) | `R_MAX`, `E_MAX` and the content of the zero-delay edge registry | Train Sheet | T-KERN-12 telemetry | 64 rounds per tick; 2²⁰ events per tick; the registry rows the handlers' `SAME_TICK` declarations derive (§15.4.6; r6b, R6 fresh-eyes #11; was "64 rounds per tick" only) |
| OPEN-KERN-12 (new r7, DR OP-07) | Securement rule rows outside 49 CFR 232.103(n): the Canadian and Mexican securement instruments, carrier-specific hand-brake tables, and admitted alternative securement methods | Train Sheet + Rule Book (§26); M2 for the US rows' receipt, M3 for CA and MX | Read each instrument; register clause rows; run the PO-KERN-22 fixture per jurisdiction | US rows (232.103(n), (n)(1), (2), (5), (6)–(8), (11)(i)) are FACT in D7 §26.9 (read 2026-11-28; CO7-I4-10 (b)); CA and MX declared synthetic rows or carrier data, labelled, no legal claim |
| OPEN-NET-9 (moved from §12, D3; held text adopted r4, CO3-10 (1)) | Resolution choice per use case | Train Sheet; M2; GATE-KERN-9 | Measure ranking stability across tiers on the v0 battery; refine the default where a tier change reverses an ordering | Per-use-case default in §15.14 ("Resolution per use case") |
| OPEN-MICRO-1 (was OPEN-6) | Are TEDS validation measurements published in usable form? | Timetable | Read ORD-20/24 and ORD-20/26 bodies; 1 day | T2b `Estimated` |
| OPEN-MICRO-2 (was OPEN-10) | Is D1 for T2 worth lifting `fs-math::det`? | Timetable | Decide at the first cross-machine paired comparison request | D2 per ISA |
| OPEN-MICRO-3 (new; default set by ID-29) | Licence position on using RP-548 coefficients (via W3) as model parameters (B6:530 vs B2 W3) | Waybill licence review (§11, §37) | Source-specific rights decision before any published coefficient set becomes a packaged default | ID-29: runtime coefficients are scenario-supplied or fitted to admitted public sources; fixtures use a declared synthetic card; the W3 formula stays as an explanatory reference; no copyrighted table is shipped |
| OPEN-MICRO-4 (new) | A public source for locomotive fuel-rate-by-notch cards | Timetable | Search for FRA/EPA public reports; calibrate to R-1 750 regardless | Synthetic card, `Estimated` |
| OPEN-MICRO-5 (new r7, DR OP-06) | Which reduced pneumatic state model (order, per-car or grouped state, leakage representation, thermal terms) is admitted for which decision scopes, and on what evidence beyond the FRA ORD-24/18 rack configurations (which were head-end power only, up to 200 control valves) | Timetable; M2 for the first admitted scope; PO-MICRO-6 | Reproduce the published rack cases (partial recharge, length and leakage effects, unintended release after an early second application) within a declared error, then admit only on that support | `PneumaticSupport::SimpleOnly` with those scopes refused; a declared conservative envelope where a scope is needed earlier |

## 16. Trip Plan: the operating plan (`frr-plan`)

Sources:
- B2 §9.9-9.11 (blocks, trip plans, cars and locomotives as kernel entities);
- R4 §2.1 solver capability checks (E043);
- idea-wizard I-09 (feasible planning solvers), I-01 (car cycle) and I-10 (interchange commitments);
- deep research Sections 6, 8 and 26 (DR:106-112, 146-154, 431, 443-445, 485);
- B3 desks and `PlanArtifact` (B3 S-9);
- the mining Pushback pattern (`PlanCertificate`, mining plan:2260).

No Brenner pass was dedicated to planning, so this section's designs are **DESIGN** under gates, not CP verdicts. Several of its claims are gated on kernel evidence.

The operating plan is what a railroad publishes so that thousands of daily decisions are consistent:
- which trains run, when and over which route (the **train service plan**);
- which cars are grouped into which blocks at which yards, and which train carries each block (the **blocking plan**);
- each car's planned itinerary (its **trip plan**);
- how empties are distributed to car orders;
- which locomotives power which trains, and where they fuel;
- the minimum time a car needs to connect at each terminal (**terminal connection standards**).

Trip Plan produces these as versioned, checked artifacts. Train Sheet executes them, and the gap between plan and execution is measured, not assumed.

### 16.1 Doctrine

- **A plan is a proposal until an independent checker accepts it (DESIGN; I-09).** Solvers, agents and humans all propose. A separately written feasibility checker accepts or refuses, and its receipt is mandatory on every published plan.
- **Classical OR builds plans; learning forecasts and chooses between them (FACT[U], E072; DR:443).** "Yard planning: classical operations research should dominate… A purely generative 'AI yard planner' without hard constraints is inappropriate." An LLM agent may edit, rank or explain a plan. It never bypasses the checker.
- **Plans are judged in the kernel, not by their own objective (DESIGN; CF-08 pattern).** A static plan cost (handlings, train starts, car-miles) is a candidate generator. Plans are ranked by paired kernel replay under latent-life CRN, which sees congestion, missed connections and crew windows (E063, E064).
- **The car's connections are the service (FACT[U], E064; DR:112).** "How many scheduled connections did the car make, and how long was it unavailable to earn revenue?" Trip plans and connection standards are first-class outputs. Train speed is not the objective.
- **Separate the mechanisms of PSR (FACT[U], DR:152; secondary synthesis, primary not cited).** Defensible elements include fewer car handlings, scheduled departures and better asset utilization. The risk is indiscriminate capacity removal that eliminates recovery capacity. Trip Plan exposes each mechanism as a separate, testable plan change, so a plan's gains can be attributed.
- **Every plan states its gaps (DESIGN; mining §15.2 pattern).** Each published plan carries three gaps: the optimization gap (bound), the execution gap (kernel replay) and the calibration gap (synthetic truth first).

### 16.2 Verdicts and anchors

| Item | State | Anchor |
|---|---|---|
| Feasible planning solvers plus an independent checker (I-09) | **DESIGN (kept by IW)** | IW I-09; E043, E067, E072 |
| Solver capability: small to medium only; nothing at Class I MIP scale without column generation or decomposition | **FACT (gap)** | R4:251-256; E043. Checked: `fsci-opt::linprog` at `linprog.rs:208`, `milp` at `lib.rs:1686`, `linear_sum_assignment` at `lib.rs:874`; `fnx` `network_simplex_int` at `network_simplex_int.rs:799` |
| Car cycle as the integrating outcome (I-01) | **DESIGN (IW first place)** | IW I-01; E064-E066 |
| Interchange as an explicit commitment (I-10) | **DESIGN**; economics owned by §22 | IW I-10; B5:433-489 |
| Train plans, blocking, trip plans, yard capacity and crew districts are not public | **FACT** | E092; R5:370 |
| Plans enter the kernel as logged actions (D0 replay holds) | **DESIGN** | B2 §9.10 |

### 16.3 The plan hierarchy

| Plan | Cadence (illustrative) | Horizon | Owning desk (B3 §9.4) | Method | Evaluated by |
|---|---|---|---|---|---|
| Service network design (which train services exist) | Quarterly, plus triggers | 1 year of seasonal weeks | OpPlan (`opplan.cycle/1`) | Service network design MIP via decomposition (§16.5) | Kernel replay over seasonal weeks |
| Blocking plan | Quarterly, plus exceptions | Weeks | OpPlan | Blocking network design; exact small `milp`; Lagrangian or column generation at scale | Kernel replay |
| Train service plan (schedules, days of operation, block standing orders) | Monthly, weekly adjustments | One week, periodic | OpPlan | Timetabling over the time-expanded network; `frr-maxplus` stability check on the scheduled subset (§15.14) | Kernel replay; TA-3 for the periodic subset |
| Terminal connection standards | Monthly | — | OpPlan with Yard | Quantile of simulated yard processing time (§17.5) | Hump simulation |
| Car trip plans | Per car at release; again on a miss | One car trip | Car (automatic default) | Earliest feasible itinerary on the time-expanded service network | Trip plan compliance in the kernel |
| Empty car distribution | Daily | 1-2 weeks, rolling | Car (`car.order/1`, `car.empty_surplus/1`) | Time-expanded integer min-cost flow | Kernel |
| Locomotive assignment and fueling | Daily, within a weekly cycle | One week | Power (`power.assign/1`) | Multicommodity flow; LP relaxation plus rounding; column generation over locomotive cycles | Kernel |
| Local service plan (industry switching) | Weekly | One week | Local (`local.service_request/1`) | Small MIP or rules | Kernel (§17.6) |
| Crew plan | See §20 | — | Crew | §20.8 | Kernel |

**Separation rule (DESIGN; mining §15.3 pattern).**
- Each level passes targets and constraints down (B3 S-9 "plans flow down") and reports attainment up.
- A level is re-planned on a trigger, not on noise: e-process drift in trip-plan compliance, a disruption class, or a demand shift outside its band.
- Plan churn is tracked as a KPI. HYPOTHESIS: churn itself lowers compliance.

### 16.4 Data model

```rust
// frr-plan::schema: no solver dependencies, so frr-kernel may depend on it (§15.5; package split per ID-57). It also
// defines the ReplayOracle trait that frr-kernel implements and a trusted composition injects into decomposition (§15.5, §44.5, BD-0095; r6, CO6-I6-1; was "the caller");
// its signature follows OperatingPlan below (r5).
// R2 review C item 3: the certificate refers to the plan digest, so the digested body is its own type. Round 1
// embedded `certificate: PlanCertificate` inside the struct it certified.
pub struct OperatingPlan { pub body: OperatingPlanBody, pub certificate: PlanCertificate }

// r5 (R4 fresh-eyes §1.4 #1): the trait's signature. BD-0095 ships it with a test implementation; frr-kernel implements
// it, and the trusted composition injects it into frr-plan-solve::decomp (§15.5, §44.5). Every candidate carries a
// passing CheckReceipt; the oracle replays, it never checks or repairs.
pub trait ReplayOracle {
    fn replay(&self, request: &ReplayRequest) -> Result<ReplayReceipt, ReplayRefusal>;
}
// r6 (R6 review C item 1): shared types resolve through frr-core (§15.3). The kernel adapter resolves the canonical
// WorldIdentity digest; was `world: WorldIdentity`, `DClass` and `TraceDigest`, names from §15.5's kernel-private block.
pub struct ReplayRequest { pub world: Blake3 /* canonical WorldIdentity digest */, pub incumbent: OperatingPlan, pub candidates: Vec<OperatingPlan>,
                           pub worlds: u32, pub crn: StreamNamespace /* latent-life CRN, §15.10 */, pub horizon: (Tick, Tick),
                           pub kpis: Vec<PlanKpi>, pub budget: EventBudget /* §33; exhausted → refusal, never a partial receipt */ }
pub enum PlanKpi { TripPlanCompliance, ConnectionsMade, CarDays, TrainStarts, CrewStarts, LocoDays, DeliveredCommitments }
pub struct ReplayReceipt { pub request: Blake3 /* canonical request digest */, pub incumbent: PlanVersionRef,
                           pub per_candidate: Vec<(PlanVersionRef, Vec<(PlanKpi, PairedEstimate)>, ExecutionGap)>,
                           pub determinism: Determinism /* D9 §36.2 */, pub trace: Blake3 /* committed trace digest */ }
pub struct PairedEstimate { pub mean_milli: i64 /* candidate − incumbent, paired over worlds */, pub ci: IntervalMilli, pub worlds: u32 }
pub struct IntervalMilli { pub lo: i64, pub hi: i64, pub level_milli: u16 }   // r6: moved from §15.5
pub enum ReplayRefusal { BudgetExhausted { completed_worlds: u32 }, Unchecked(PlanVersionRef), WorldMismatch { expected: Blake3 } }
pub struct OperatingPlanBody {
    pub id: PlanId, pub version: u32, pub valid: (Tick, Tick), pub world: Blake3 /* canonical WorldIdentity digest */,
    pub expected_incumbent: PlanVersionRef, pub activation: ActivationPolicy,
    pub services: Vec<TrainService>, pub blocking: BlockingPlan, pub standards: Vec<ConnectionStandard>,
    pub locals: Vec<LocalService>, pub power: PowerPlan, pub crew: Option<frr_crew::CrewPlanRef>,   // §20
    pub empty: EmptyDistributionPolicy,
}
// PlanDigest hashes the canonical OperatingPlanBody. The package encoder binds the certificate to it by digest afterward.
pub struct PlanVersionRef { pub plan: PlanId, pub version: u32, pub digest: PlanDigest }
pub enum ActivationPolicy { AtTick(Tick), AtServiceDayBoundary { date: ServiceDate }, OnRelease { condition: ReleaseConditionRef } }

// Dated execution (§16.6): a service template expanded to one operating date. The identity is derived, not minted,
// so the plan checker, the kernel and Hump name the same run without coordination.
// R3 review C item 5: the value lives in frr-core::service (with PlanId, ServiceSymbol and ServiceDate) so frr-yard can
// name it without importing frr-plan; Trip Plan still owns run expansion. Same fields as round 2:
//   pub struct ServiceRun { pub plan: PlanId, pub version: u32, pub service: ServiceSymbol, pub date: ServiceDate, pub section: u8 }
pub use frr_core::service::{PlanId, ServiceDate, ServiceRun, ServiceSymbol};   // re-exported as frr_plan::schema::ServiceRun
pub struct RunOccurrence { pub run: ServiceRun, pub calendar: CalendarRevisionRef, pub local_time_rule: AmbiguityRule,
                           pub boarding_cutoffs: Vec<(u16 /* stop index */, BlockId, Tick)>,   // r6 (R6 review C item 2), §17.5
                           pub contingent: Option<Contingency /* release condition and available fallback */> }
pub enum AmbiguityRule { EarlierInstant, LaterInstant, Refuse }   // repeated or skipped local time at a DST change
// ServiceDate(pub i32) (in frr-core::service, above): service days since the scenario's service-day origin, under the pinned calendar revision
pub struct Contingency { pub release: ReleaseConditionRef, pub fallback: Option<ServiceRun> }
pub enum HandoffPoint { Origin, Interchange(InterchangeId), Destination }   // was Interchange(InterchangeRef), round 2
pub enum ServiceKind { Scheduled, Tonnage { min_cars: u16, max_hold_ms: Tick }, Unit { cycle: CycleId }, Local, Interchange }
pub struct TrainService {
    pub symbol: ServiceSymbol, pub kind: ServiceKind, pub days: u8 /* bit per weekday */,
    pub route: Vec<SegId>, pub stops: Vec<StopPlan>,
    pub max_length_mm: u64, pub max_gross_kg: u64, pub min_hp_per_ton_milli: u32,
    pub blocks: Vec<BlockStanding>,           // standing order of blocks in the consist
    pub crew_districts: Vec<CrewDistrictId>,  // §20
}
pub struct StopPlan { pub at: NodeRef, pub arrive: Option<WeekTime>, pub depart: WeekTime, pub work: Vec<StopWork>,
                      pub boarding_cutoffs: Vec<(BlockId, WeekTime)> /* exactly one per PickUp block; r6 */ }
pub enum StopWork { PickUp(BlockId), SetOut(BlockId), CrewChange, Fuel, Inspect }

pub struct Block { pub id: BlockId, pub origin: YardId, pub to: BlockDest /* yard | interchange | customer zone */, pub min_cars: u16 }
pub struct BlockingRule { pub at: YardId, pub traffic: TrafficSelector /* destination set, car type, commodity group */, pub block: BlockId }
pub struct BlockingPlan { pub blocks: Vec<Block>, pub rules: Vec<BlockingRule>, pub carried_by: Vec<(BlockId, ServiceSymbol)> }

pub struct ConnectionStandard { pub yard: YardId, pub inbound: ServiceSelector, pub outbound: ServiceSelector,
                                pub min_ms: Tick, pub basis: StandardBasis }
pub enum StandardBasis { SimulatedQuantile { p_milli: u16, run: SweepDigest }, Declared { why: String } }

pub struct TripPlan { pub car: EntityKey, pub shipment: ShipmentId, pub legs: Vec<TripLeg>,
                      pub planned_delivery: Tick, pub built_at: Tick, pub plan: PlanVersionRef /* was PlanId; r4 */, pub revision: u16,
                      pub promise: ServicePromiseId }
// TripPlan is the current executable itinerary (R1 review C item 11). A separate, immutable ServicePromise
// references the shipment, the recipient, the original communicated ETA or window, the source event and any
// authorized amendments (a shipper request, or a shipper failure). Prediction revisions change the TripPlan
// and the forecast, never the promise, so a revised ETA cannot erase an earlier miss.
// The M1 producer's refusal (frr-plan-solve, §16.7; r4): the first missing link and the earliest eligible next occurrence.
pub enum NoItinerary {
    MissingConnection { at: YardId, after: Option<ServiceRun>, next_eligible: Option<(ServiceRun, Tick)> },
    MissingHandoff { interchange: InterchangeId, next_eligible: Option<(ServiceRun, Tick)> },
    CutoffPassed { block: BlockId, cutoff: Tick, next_eligible: Option<(ServiceRun, Tick)> },
}
pub struct ServicePromise { pub id: ServicePromiseId, pub shipment: ShipmentId, pub recipient: PartyId /* §12.5; was PartyRef */,
                            pub carrier: RailroadId, pub scope: PromiseScope,   // R2 review C item 6
                            pub original: PromiseWindow /* ETA or window as communicated */, pub source: EventRef,
                            pub amendments: Vec<PromiseAmendment /* cause: ShipperRequest | ShipperFailure */> }
// A carrier promise is scoped to the shipment and the responsible carrier's leg. An end-to-end customer promise,
// where one is issued, is a separate commitment, so an interline car can carry both (§17.8 EP 787 projection).
pub enum PromiseScope { CarrierLeg { from: HandoffPoint, to: HandoffPoint }, EndToEnd }
pub struct TripLeg { pub yard: YardId, pub block: BlockId, pub service: ServiceSymbol, pub run_day: DayIndex,
                     pub run: ServiceRun,                                   // the concrete dated carrying occurrence (§16.6)
                     pub board_at_stop: u16,                                // r6: index in the carrying service's stops
                     pub cutoff: Tick /* copied from RunOccurrence.boarding_cutoffs; r6 */, pub planned_depart: Tick,
                     pub planned_arrive: Tick, pub handoff: Option<InterchangeId> }

pub struct CarOrder { pub id: OrderId, pub site: ShipperSiteId, pub shipment: ShipmentId /* minted by Tariff, §22.8.1 */,
                      pub car_type: CarTypeId, pub count: u16, pub window: (Tick, Tick),
                      pub suitability: Option<SuitabilityRulesRef> /* r7 (DR OP-17): None → the M1 car-type rule only (§16.6) */ }
// Round-2 fresh-eyes Flow A #2 (D7 §22.8.1 step 4): a car order links to its shipment. Was: `customer: CustomerId`, no shipment.
// r6 (CO6-I2-3 (a)): a world's initial orders are decoded from D4 §14.3's sealed `TrafficScenario.orders` rows; Test Track
// names no frr-plan type.
pub struct EmptyDistributionPolicy { pub pools: Vec<PoolRule> /* railroad-owned, private, pool (e.g. TTX, DR:180) */,
                                     pub horizon_days: u16, pub bucket_ms: Tick }

pub struct PowerPlan { pub cycles: Vec<LocoCycle>, pub fueling: Vec<FuelStop>, pub shop: Vec<ShopWindow> }
pub struct LocoCycle { pub consist: ConsistType /* power class mix, DP flag */, pub legs: Vec<(ServiceSymbol, DayIndex)>, pub sets: u16 }
pub struct FuelStop { pub service: ServiceSymbol, pub at: FuelPadId, pub min_ml_after: i64 }   // range from §15.13 energy

pub struct PlanCertificate {                     // mandatory on every published plan (mining:2260 pattern)
    pub plan: PlanDigest, pub objective: Option<i128> /* minor units, declared currency */,
    // Round-2 fresh-eyes Flow A #16: an opaque integer in the plan's declared objective unit, never a `Money` value. The
    // kernel never reads it, so §15.5's "Money: not in the kernel" holds for kernel state. (`BoundKind` below is the only
    // type of that name; D7 renamed its own to `LocalBoundKind` in round 3.)
    pub bound: Option<CertifiedBound>, pub gap_ppm: Option<u32>,   // full-model bound only (§16.5); None = unknown global gap
    pub check: CheckReceipt,                     // REQUIRED: no receipt, no publication
    pub execution: Option<ExecutionReceiptRef>,  // immutable receipt from paired kernel replay (§16.7); refers to `plan`, never changes it
    pub calibration: CalibrationStatus,          // synthetic-truth first; real only with a partner (M-P)
    pub colour: EvidenceColour,                  // Gauge's colour type (§7.2: Verified | Validated | Estimated | Unrated)
}
pub enum BoundKind { NetworkSimplexExact, MilpBranchBound, PdlpCertifiedDual, Lagrangian { iters: u32 }, ColGenLp /* full model only with exhaustive pricing or a bound covering omitted columns */ }
pub struct CertifiedBound { pub value: i128, pub kind: BoundKind, pub witness: Blake3,
                            pub model: Blake3, pub scope: BoundScope /* FullModel | Restricted */, pub direction: BoundDir,
                            pub tolerance: NumTol }
pub struct CheckReceipt { pub checker: CheckerVersion, pub plan: PlanDigest, pub world: Blake3 /* same digest as OperatingPlanBody.world */,
                          pub input: CheckInputDigest,              // network, rule, resource and delivered-fact revisions checked
                          pub expected_incumbent: PlanVersionRef,   // the plan version this proposal replaces
                          pub activation: Tick,                     // planned activation; strictly forward of the frontier
                          pub view: CheckViewRef /* truth checkpoint, or principal + delivered belief revision */,
                          pub passed: bool, pub violations: Vec<PlanViolation> }
// Round 0 bound only (world, view kind): two snapshots of one world could share both and still disagree on live
// resources or the plan in force, so a stale checked draft could overwrite a newer one (R1 review C item 5).
// r5 (R4 fresh-eyes §1.7 #5): `PlanViolation` was `Violation`, a name §26.9's compliance Step and §20's HOS findings
// also used; the checker record is now distinct (§26.9's own type: I4 hand-off).
pub struct PlanViolation { pub constraint: ConstraintId /* registries/plan_constraints.toml */, pub objects: Vec<ObjRef>,
                           pub magnitude: i64, pub unit: UnitTag, pub repair_hint: Option<RepairHint> }
pub struct ExecutionGap { pub worlds: u32, pub connection_rate_planned_milli: u16, pub connection_rate_realized_milli: u16,
                          pub trip_plan_compliance_milli: u16, pub on_time_starts_milli: u16, pub ci: IntervalMilli }

// Supporting declarations (DESIGN sketches; r5, CO4-I6-3 type lint). The frr-core::service values among them
// (`ServiceSymbol`, `ServiceDate`, `WeekTime`; r6, R6 review C item 1, was "the four frr-core::service values") are written
// by BD-0095 (§15.3); they are declared here so the schema compiles against one definition.
pub struct ServiceSymbol(pub u32);        // frr-core::service: a registered train symbol
pub struct ServiceDate(pub i32);          // frr-core::service: service days since the service-day origin (above)
pub struct WeekTime(pub u32);             // frr-core::service, ms since Monday 00:00 on the pinned calendar, < 7 days
pub struct DayIndex(pub u8);              // 0–6 within the plan week
pub enum BlockDest { Yard(YardId), Interchange(InterchangeId), CustomerZone(Vec<ShipperSiteId>) }
pub struct BlockStanding { pub block: BlockId, pub position: u8, pub picked_up: NodeRef, pub set_out: NodeRef }
pub struct TrafficSelector { pub destinations: Vec<NodeRef>, pub car_types: Vec<CarTypeId>, pub commodity_groups: Vec<u16> }
pub enum ServiceSelector { Symbol(ServiceSymbol), Kind(ServiceKind), Any }
pub struct PoolRule { pub owner: OwnerClass, pub car_types: Vec<CarTypeId>, pub may_serve: Vec<ShipperSiteId>,
                      pub return_to: Option<NodeRef>,
                      pub conditioning: Vec<ResourceRef> /* r7 (DR OP-17): facilities the pool may use; may_serve pre-filters,
                                                            EquipmentSuitability decides (§16.6) */ }
pub struct ConsistType { pub mix: SmallVec<[(u16 /* registered power class */, u8 /* units */); 4]>, pub dp: bool }
pub struct ShopWindow { pub shop: NodeRef, pub from: WeekTime, pub to: WeekTime, pub sets: u16 }
pub enum PromiseWindow { Eta(Tick), Window { from: Tick, to: Tick } }
pub struct PromiseAmendment { pub cause: AmendmentCause, pub window: PromiseWindow, pub evidence: EventRef }
pub enum AmendmentCause { ShipperRequest, ShipperFailure }   // §1251.1's only grounds for changing an OETA (§17.8)
pub enum CustodyOn { PhysicalDelivery, ConfirmedReceipt, DeliveryWithDocumentation }
pub enum BoundScope { FullModel, Restricted }
pub enum BoundDir { Lower, Upper }
pub struct NumTol { pub abs: i128, pub rel_ppm: u32 }
pub struct CheckerVersion { pub code_rev: Blake3, pub registry: Blake3 /* registries/plan_constraints.toml */ }
pub type UnitTag = ReportUnit;            // §32.2's registered unit of the magnitude
pub enum RepairHint { Shift { by: Tick }, Drop(ObjRef), AddCapacity { resource: ResourceRef }, Reassign(ObjRef) }
```

**Why `frr-plan::schema` is split from the solvers (DESIGN).**
- The kernel consumes plans as data and must not acquire solver dependencies (PO-KERN-2).
- The checker must be independent of the solvers (PO-PLAN-2).
- **History (the one place this draft retells ID-57; elsewhere it is cited as "ID-57").** ID-31's original layout gave `frr-plan` three modules with a one-way dependency: `schema` and `check` (integer-only, no external deps), then `solve` behind a feature. Round 1 proposed the package split below (logged as R1 I3 P2), and the operator accepted it as **ID-57** (split out of ID-52 on 2026-11-27, which now holds only the HOS limbo ruling), as an addition to spine §8 rather than a reversal of ID-31.
- **Why a feature is not enough (FACT, Cargo feature unification; R1 review C item 6).** Cargo builds one copy of `frr-plan` per binary with the union of the features every dependent asks for. A gym or agent binary that links both `frr-kernel` and the solvers therefore compiles `frr-plan` with `solve` on, and `fsci-opt` and `rand` (fsci-opt `Cargo.toml:19`) enter the kernel's transitive package closure. PO-KERN-2's dependency-closure check (§15.5) fails in exactly the binaries that matter.
- **DESIGN (ID-57).** `frr-plan` is the solver-free package: `schema`, the integer checker and the `ReplayOracle` trait, with no solver feature, no optional solver dependency and no kernel dependency. The downstream package `frr-plan-solve` imports it and owns the float engines, the `dispatch` solver (`RollingMip`) and `decomp`. A trusted composition supplies the §44.5 replay implementation: `frr-harness`'s evaluator composition for BD-0216's T-PLAN-1 run, and never `frr-agent-ref` (§15.5; r6, CO6-I6-1; was "the application (`frr-macro`, `frr-gym` or `frr-agent-ref`)"). The algorithms and user-facing commands are unchanged. §§34-35, §44.5 and BD-0095 carry the package-level dependency-closure check (`frr-kernel` must not reach `fsci-opt`).
- Was (round 1, superseded by ID-57): a fallback in which a kept module split made PO-KERN-2 a source-level rule and the plan disclosed solver code in combined binaries' kernel closure.
- **The package boundary is checked, not assumed.** The dependency-closure gate (PO-KERN-2) runs under every shipped application feature selection, including a combined gym-and-solver build.

### 16.5 Solvers

| Problem | Formulation | Engine (anchor) | Scale today | Certificate |
|---|---|---|---|---|
| Empty car distribution | Time-expanded network: nodes (location, bucket); arcs for hold, empty move (block and train capacity), fill order (with penalty for unfilled) and storage | `fnx` `network_simplex_int` (integer min-cost flow on arrays; R4:260, verified :799) | Arrays up to memory; integer | Integer optimality re-verified by the checker from the returned edge flows (PO-PLAN-3): balance, capacities and objective directly, optimality by a residual-graph check (below). The solver returns no potentials. |
| Aggregated car routing on the service network | Integer min-cost flow on exchangeable single-commodity strata with one consistent capacity unit (cars **or** mm, never mixed). Shared length, mass, car-type eligibility, pool eligibility, window and connection constraints are kept in coupled rows or in a checked full plan after repair (R1 review C item 6). | `network_simplex_int` on the supported flow subproblem. Coupled routing uses decomposition or a small exact model. | Report the supported strata and the coupling size | Exact for the encoded flow only. A separate full-plan feasibility receipt is attached. |
| Block-to-track assignment in a yard (§17) | Small IP | `fsci-opt::milp`, branch-and-bound over `linprog` relaxations with gap reporting, "small to medium problems" (R4:252) | Small | B&B gap |
| Blocking plan (network design) | Choose blocks per yard under classification-track and volume limits; minimize handlings and dwell subject to connections | Exact `milp` on small instances. At scale: Lagrangian relaxation of yard limits, plus column generation over car paths (in-repo `frr-plan-solve::decomp`, ID-57) | **Gap at Class I scale (FACT, R4:256)** | Lagrangian bound or column-generation LP bound; integer incumbent; gap |
| Train service design | Service network design MIP on the time-expanded network | `frr-plan-solve::decomp` (ID-57): restricted master LP, pricing by resource-constrained shortest path | Gap | LP bound + incumbent |
| Locomotive assignment and fueling | Multicommodity flow over a space-time network of departures, with power, axle, DP, fuel-range and shop constraints | LP relaxation via `fmine-lp` PDLP (restarted PDHG on sparse CSR, dual bound certified by outward rounding, LP only; R4:253), then rounding and repair; column generation over locomotive cycles | Gap | PDLP certified dual bound |
| Small assignments (relief crew to train, set to cycle) | Assignment | `fsci-opt::linear_sum_assignment` (Hungarian, verified :874) | Small to medium | Exact |
| Dispatch window baseline (`RollingMip`) | Meet and pass MIP on 2-4 h windows of one subdivision | `fsci-opt::milp` (B2 §9.9), in `frr-plan-solve::dispatch` (ID-57) | One subdivision | Gap |
| Service selection with prerequisites | Maximum-weight closure: a local service is worth running only if its connecting block exists | `fmine-optimize` Hochbaum pseudoflow on an `i64` CSR graph with an independently checkable certificate (R4:254) | Medium | Checkable certificate |

**What is built in-repo (DESIGN; R4:256 gap).** `frr-plan-solve::decomp` (ID-57; round 1 wrote `frr-plan::decomp`) provides:
- (1) a restricted master LP over generated columns, solved by `fsci-opt::linprog` when small and by `fmine-lp` PDLP when large;
- (2) pricing by resource-constrained shortest path with integer labels on the time-expanded graph;
- (3) price-and-branch: an integer master over generated columns with `fsci-opt::milp`, giving a **candidate** incumbent, which is checked against the full model. Round 0 said it gave "a feasible incumbent plus an LP bound". In minimization, the LP optimum of a *restricted* column pool is generally an **upper** bound on the full LP optimum, not a lower bound: a restricted model whose best service costs 100 can report a zero gap while an omitted feasible service costs 60. `fsci-opt::milp` reports bounds for the model it receives (`lib.rs:1686`). So a full-model lower bound is certified only by a verified dual with exhaustive pricing, a valid bound covering the omitted columns, or an independently verified Lagrangian or relaxation witness. The certificate records the model digest, objective units, numerical tolerance, bound direction and scope. An exhausted pricing budget returns a feasible incumbent with an **unknown** global gap;
- (4) Lagrangian relaxation for blocking's yard-capacity linking rows.

It is gated by KILL-PLAN-COLGEN.

**Independent flow certificate (DESIGN; R1 review C item 6).**
- **FACT (checked).** `network_simplex_int` returns `NetworkSimplexIntSolution { status, cost: i64, flows: Vec<i64> }` (`franken_networkx/crates/fnx-algorithms/src/network_simplex_int.rs:69`). It exposes no dual potentials; its internal node potentials are private.
- **DESIGN.** The checker certifies flow balance, capacities and the widened objective from the returned edge flows. For optimality it either verifies supplied residual potentials on every residual arc or runs a negative-cost-cycle check on the residual graph. The solver's status stays distinct from the certificate.
- **DESIGN.** Fixtures: an omitted improving column, a feasible but suboptimal flow, and a consist that fits in car count but exceeds millimetre capacity. The checker must reject the claim each mutant would have promoted.

**Lab oracle, never a runtime dependency (DESIGN; mining:2632 pattern).** `fmine-lp` reads and writes MPS (R4:253). An exported MPS may be solved by an external solver *for parity measurement only*, recorded in the benchmark ledger. No external solver is in the runtime graph.

**Floats and determinism (DESIGN).**
- `network_simplex_int` is integer. With fnx's deterministic tie-break policies (R4:203), empty distribution plans are reproducible bit for bit. HYPOTHESIS until T-KERN-4-style axes are run on `frr-plan`.
- LP and MIP solvers are D2/D3. Their outputs enter the kernel as logged plan artifacts, so kernel replay stays D0 (§15.12).
- Whether `fmine-lp` is lifted or depended on is decided in §34 (OPEN-PLAN-2). It is a path crate inside `franken_mining` (checked `crates/fmine-lp/Cargo.toml`: path dependencies on `fmine-evidence` and `fmine-numerics`).

### 16.6 The independent feasibility checker (I-09)

**DESIGN.**
- `frr-plan::check` is written from the constraint registry (`registries/plan_constraints.toml`), not from any solver's model. **Writers (r5; R4 fresh-eyes §1.4 #3–#4).** BD-0096 creates the registry with one `ConstraintId` per row of the table below (the family name, the check and its data owner), and adding a row is an owner edit to this table first. BD-0095 writes `frr-core::service` (`ServiceRun`, `HandoffState`, `CarPhaseKind` and the other §15.3 service values) with the shared keys, as §15.5's schema compilation witness already says (I6: name both in the beads' acceptance).
- It uses its own data structures and integer arithmetic.
- It runs on every solver output, every agent-proposed plan and every imported human plan.
- **The checker, not the solver, is the acceptance authority.** A solver's "feasible" status is never trusted.

| Constraint family | Check | Data owner |
|---|---|---|
| Rights | Check every dated traversal against the §12.7 operating-leg witness (owned, trackage or haulage rights; E070), including direction, permitted traffic and activity, the restriction's named industries or endpoint relation (D3 §12.5 `LocalServiceOnly`, `EndpointRelation`, checked against the service's own endpoints under §12.7's endpoint binding), and the permission interval at the claimed traversal (Gauge's `ValidWindow` with a basis per endpoint, D3 `ValidSpan`; r6, I2's R6 review B items 2 and 4). Haulage is carried on the host's operating leg with the host's crew and power. Local service and changes of operator require their own scoped evidence. Findings name the occurrence, the affected span and the missing or expired predicate (was an operator-level `may_operate` check at the plan's valid time; r4) | §12 Roadbed and §26 Rule Book supply the frozen evidence. Trip Plan consumes it as data. |
| Train length | Max service length ≤ the clear length of sidings where the plan schedules meets, and ≤ departure-track and receiving-track lengths at its yards | §13, §17 |
| Tonnage and power | Gross mass ≤ tonnage rating of the assigned consist on the ruling grade; hp per ton ≥ service minimum | §15.13 tables, read as frozen data by digest (§35.2: Timetable artifacts are data inputs; `check` imports no `frr-micro` code). **M1 (r5; R4 fresh-eyes §1.4 #5):** the rating comes from the T2a tables compiled on Shortline-1's §14 cards (WP-16's M1 half), so WP-18 needs the WP-16 edge (I6). r6 (R6 review C item 4): the checker reads the table's `TonnageRatingRow`s (§15.13 M1 tonnage producer), checks their basis and the planned mass on each required traversal, and reports a mass outside the listed support as a finding; a travel-time row alone never admits a consist. The T2b oracle refines DP and long-consist classes from M2 and never gates M1. Was: "§15.13 T2b oracle", an M2 producer for an M1 check |
| Blocking (dated track feasibility r7, DR OP-09) | Every block's classification and assembly intervals have a checked, dated assignment to compatible tracks and leads (`BlockTrackAssignment`, §17.3), respecting usable length, ordered access, the cuts simultaneously present, departure cutoffs, and declared multistage or rehandle operations, each of which pays its moves, lead time and crew time and can miss a cutoff; every block has a carrying service from its origin; every traffic selector maps to exactly one block at each yard on its path. The static bound "concurrently active blocks at Y ≤ classification tracks at Y" is a constraint only of the named restricted formulation `OneBlockPerTrackConcurrent`, and is never a necessary condition for an otherwise witnessed plan. Was: "Blocks built at yard Y ≤ classification tracks at Y", which had no time basis and refused two tracks that build four blocks in disjoint windows | §17 |
| Connections (r5, R5 review C item 4) | For the named outbound occurrence and block, check eligibility against its booked cutoff. For an arriving transfer, require projected arrival plus the pinned arrive-to-ready standard to fit by the cutoff, and apply any later readiness or handoff constraint. A car already ready uses its evidenced ready tick. Check the destination leg and carrying occurrence on the same dated graph. Was: "Every trip leg respects the connection standard at its yard", which a departure-based check passes for a 09:40 arrival with a 15-minute standard and a 09:50 cutoff | §17.5 |
| Crew | Every service-day is covered by its crew districts. Planned crew assignments pass the HOS regime check (`frr_crew::check::plan` over `PlannedCrewAssignment`s, returning `PlanCrewFinding`s, §20.5; findings, not refusals; BD-0092 builds it with `call` and `movement`, r5), and any assignment under the Mexican regime passes `check::regime_loaded` (ID-10). **Starting history (r7, DR OP-10).** Each assignment's history is a `DutyHistory` (§20.5). `Evidenced` and `DeclaredSynthetic` histories are combined with the surviving commitments and the whole candidate chain of the employee before cumulative and rest limits are evaluated; `DeclaredSynthetic` keeps synthetic scope on the receipt. `Missing` yields the finding `HistoryMissing` with the affected clause and support interval and never certifies an executable assignment. A restore, an itinerary replan or a plan cutover keeps the basis. Was: `start_history: Option<CrewPlanRef>`, whose `None` meant a fresh crew | §20 |
| Locomotives | Consist compatibility (power class allowed on route, DP); fuel range between fuel stops; inspection due dates respected; shop windows | §15.9, §18 |
| Cars (r7, DR OP-03, OP-17) | Every executable route carries a passing `EquipmentRouteCompatibility` receipt for the exact ordered consist and lading revision (below): each structure's `StructureRating` evaluated on the ordered vehicle basis, the route clearance envelope against each loaded envelope, and the speed, spacing and special-movement conditions the receipt imposes. Scalar weight and clearance classes (286k, 263k, double-stack) are screening indexes only, and missing consequential geometry or rating evidence is a scoped insufficiency. Each car assigned to an order passes `EquipmentSuitability` (below; the M1 rule set is the declared car-type-to-commodity table). Was: "Car type matches commodity; gross weight allowed on each route span (286k restrictions on branches); clearance where declared" | §12; D3 §13.8 restriction and clearance inputs (I2); D6 §18.3 `StructureRating`, §19.5 `load_effect` and `CarConfigurationFact`; §16.8 conditioning (data often `Estimated`) |
| Hazmat placement | Synthetic placement rule `rule:hazmat-placement-synthetic/v1` (r5; R4 fresh-eyes §1.4 #6; values DESIGN, drafter-chosen, not a reading of any real rule). A car of synthetic class H1 may not stand within the first 5 positions behind a locomotive or occupied car, or adjacent to a car of class H2; a consist too short to place H1 there is refused. The checker reports a plan finding; the actor-visible refusal of a proposal is D8 §31.7's RC-405 (was "B3 RC-405"). Real rules are excluded from public outputs (spine §7.16). | §26 |
| Interchange | Delivery inside the receiving carrier's window, within receiving-track capacity | §16.9, §22 |
| Customer | Local service frequency and windows meet the customer's service commitment | §22 |
| Conservation | Each car has at most one active trip plan; flows balance at every time-expanded node | — |
| Dated resource occupancy (new; R2 review C item 3; continuity added by R3 review C item 4) | No crew, locomotive, track, switching lead, test or other declared resource is claimed beyond its capacity by the union of dated run occurrences and surviving commitments, and each assigned mobile resource can reach its next start from its previous release (below) | §15 kernel resources, §17, §20 |

**DESIGN (equipment–route compatibility; r7, DR OP-03).** Gross car weight and a clearance label are useful summaries but do not admit a movement: bridge effects depend on vehicle length, axle loads and spacing, adjacent vehicles and the consist's arrangement, and clearance depends on the actual loaded envelope and the route geometry. So every executable route carries one `EquipmentRouteCompatibility` receipt, computed by this checker and rechecked by the kernel at entry (§15.7 check 4 reads the same receipt; RC-410 on the actor's view, RC-731 on truth).
- **Binding.** The receipt binds the exact ordered `ConsistRevision` and each car's lading revision (§15.9). A consist reorder, a car added or removed, or a lading weight, height or placement change invalidates it. So does a new `StructureRating` revision, a D6 §18.3 (e) re-rating finding, or a restriction change on a bound span.
- **Evaluation.** For each structure on the route, the in-force `StructureRating` is evaluated on the ordered vehicle basis in its own form: an equipment table by each vehicle's or combination's length and gross mass; a standard-load number through a registered conversion with its receipt; an influence envelope through D6 §19.5's `load_effect` on the concatenated axle train at the movement's speed. A load within normal passes. A load between normal and maximum passes only with the rating's conditions attached to the receipt. `Missing` evidence, or a query outside the evaluator's support, is a scoped insufficiency, never a pass. Clearance compares each loaded envelope with D3 §13.8's route clearance profile and D6 §18.3's structure clearances, both `ClearanceProfile`s (D3 §13.8; CO7-I2-3 (c)). This checker runs D3's comparison rule: the vehicle's kinematic envelope, swept on the route's curve by the centre throw b²/(8R) inward (truck centres b) and the end throw (L² − b²)/(8R) outward (length over strikers L), and rotated by the cant angle atan(e / rail centres), lies inside the route profile less the registered tolerance at every point of the support. For example, a 60 ft car (L = 18.29 m, b = 13.41 m) on a 174.6 m radius curve throws about 129 mm at its centre and 111 mm at its ends, and 150 mm of cant on 1,500 mm rail centres tilts it by 5.7°. A route side with `Unknown` status is `EvidenceGap::ClearanceUnknown`, never a pass. Speed, spacing (for example, no second heavy car within a stated gap) and special-movement conditions (escort, restricted position, a stated speed) are attached to the receipt and enforced by the kernel as restrictions on that movement.
- **Screening.** Scalar classes (D3's `WeightClass`, the double-stack label) may prune candidates cheaply; a class pass never replaces the evaluation.
- **Scope.** Synthetic worlds use authored `ScenarioEnvelope` ratings. Real ratings enter only as admitted partner evidence under the existing lanes; nothing infers a confidential rating.
- **FACT (49 CFR 237.71(f), eCFR current, read 2026-11-28).** "Bridge load capacity may be expressed in terms of numerical values related to a standard system of bridge loads, but shall in any case be stated in terms of weight and length of individual or combined cars and locomotives, for the use of transportation personnel." FR Doc. 2026-08254 (91 FR 22745, 2026-04-28), effective 2026-05-28, removed the former (e) and redesignated (f)–(h) as (e)–(g), so this rule is now (f), formerly (g). **FACT (Union Pacific allowable gross weight page, read 2026-11-28).** A car "may have a restriction of 268,000 lbs or further based on the length of the rail car"; hold "HE" marks a car too heavy for the bridges "based on its car length and gross weight"; the map "is for informational purposes and should not be relied on for clearance authority" and "does not show all industry track restrictions". Both are quoted with sources in D6 §18.3.
- **Counterexample and fixture FX-KERN-18 (PO-PLAN-10; D1 NS-11 cites it; BD-0353 runs it at M1 with the span's admissible strings in equipment-table form, authored by BD-0358, and BD-0366 reproduces them through the influence-envelope `load_effect` at M2; CO7-I6-2 (b)).** D6 §18.3's authored 25 m simple span (normal midspan-moment limit 7,500 kN·m): two six-car strings of 286,000 lb four-axle cars, one of 40 ft cars (about 8,344 kN·m, refused) and one of 60 ft cars (about 6,430 kN·m, passes), with equal gross weight. Add a route-wide 286k label crossing a restrictive industry lead, which must not override the lead's rating; a consist reorder and a lading-height change, each of which must invalidate the receipt; and a missing rating on one span, which must give insufficiency for that span only. Green control: a correctly evidenced ordinary consist passes unchanged. Mutant: a gross-weight-class lookup must fail the 40 ft and 60 ft pair.

```rust
// r7 (DR OP-03): one receipt per executable route for the exact ordered consist and lading revision.
pub struct EquipmentRouteCompatibility { pub id: CompatReceiptId, pub consist: ConsistRevision, pub lading: Vec<(EntityKey, u32 /* lading revision */)>,
    pub route: Vec<SpanRef> /* ordered, including industry leads and yard tracks the movement uses */,
    pub vehicles: Vec<VehicleBasis> /* one per consist position, in order */,
    pub structures: Vec<StructureAdmission>, pub clearance: Vec<ClearanceAdmission>,
    pub conditions: Vec<MovementConditionRef> /* speed, spacing and special-movement conditions imposed (D6 §18.3) */,
    pub valid: (Tick, Tick), pub outcome: CompatOutcome, pub screened_by: Option<Blake3> /* the scalar-class index used to prune */ }
pub struct VehicleBasis { pub entity: EntityKey, pub length_mm: u32 /* over strikers */, pub truck_centres_mm: u32,
                          pub axles: SmallVec<[AxleLoad; 6]> /* D6 §19.5; offsets from this vehicle's leading end, concatenated into
                                                              the consist axle train by the check */,
                          pub envelope: ClearanceProfileRef /* D3 §13.8 ClearanceProfile, side VehicleLoaded { entity,
                                                               lading_revision } (CO7-I2-3 (c)) */ }
pub struct StructureAdmission { pub rating: StructureRatingId /* D6 §18.3 */, pub revision: u32, pub status: RatingStatus,
                                pub effect: Option<Vec<LoadEffectInterval>> /* D6 §19.5, for influence forms */, pub verdict: SpanVerdict }
pub struct ClearanceAdmission { pub span: SpanRef, pub profile: ClearanceProfileRef /* D3 §13.8, side RouteFreeSpace */, pub verdict: SpanVerdict }
pub enum SpanVerdict { WithinNormal, WithConditions(Vec<MovementConditionRef>), Refused { governing: u16 /* consist position */ },
                       Insufficient { missing: EvidenceGap } }
pub enum CompatOutcome { Admitted, AdmittedWithConditions, Refused { span: SpanRef }, Insufficient { spans: Vec<SpanRef> } }
pub enum EvidenceGap { RatingMissing, OutsideSupport, ClearanceUnknown, VehicleBasisUnknown { position: u16 } }
```

**DESIGN (equipment suitability and conditioning; r7, DR OP-17; a new capability, staged).** An available car of a broad type is not interchangeable with every other car of that type. `EquipmentSuitability` (below) is the witness that one car may serve one order: the order's commodity or lading attributes, the car's configuration facts (D6 §18.3 `CarConfigurationFact`: lining, outlets and gates, loading configuration), prior-load restrictions, cleaning or conditioning status, the loading and unloading interface at both sites, and admitted shipper-specific requirements. Every concrete rule is scenario data or admitted source evidence; the plan ships no universal cleaning policy and no claim about any carrier's private rules. A car that is eligible only after conditioning gets `EligibleAfter`, and the conditioning task is a §16.8 transition that consumes a capacity-limited facility, time, labour and material while preserving custody and service history. In the empty-distribution network (§16.5) conditioning is an arc through a facility node with its capacity, so the solver can trade a nearby car that needs cleaning against a farther clean one.
- **Decision enabled.** Whether the cheapest improvement is more cars, a cleaning facility, a different backhaul, a different local schedule or a different loading site, compared over the full closed car cycle, not the first loaded departure.
- **Staging.** M1 keeps the degenerate rule set (car type to commodity, as before). M4: the suitability witness and conditioning transition on a synthetic family (first demonstration below). M5: GATE-PLAN-6. M6: joint optimization of loaded routing, empty repositioning, conditioning and order fulfilment under KILL-PLAN-SUIT.
- **First demonstration (fixture for PO-PLAN-12).** Two otherwise identical empty cars, one eligible at once and one eligible only after a conditioning task at a facility with one bay; a tempting backhaul whose prior load creates a suitability penalty for the next order; and a customer whose unloading interface is incompatible with one configuration. The full closed cycle must rank the choices; the first-departure ranking is reported beside it. Green control: with all cars clean and compatible, the witness reduces to the M1 car-type rule and the plan is unchanged. Mutant: a matcher on car type alone must fail the backhaul and interface cases.

```rust
// r7 (DR OP-17): may this car serve this order, under which admitted rules.
pub struct EquipmentSuitability { pub car: EntityKey, pub order: OrderId, pub rules: SuitabilityRulesRef /* scenario data or admitted evidence */,
                                  pub checked: Vec<(SuitabilityRequirement, bool)>, pub outcome: SuitabilityOutcome, pub at: EventKey }
pub enum SuitabilityRequirement { CarType(CarTypeId), Configuration { attribute: ConfigAttribute /* D6 §18.3 */, value: ConfigValueRef },
                                  PriorLoadExcludes { commodity_groups: Vec<u16> }, Clean { min: CleanLevel },
                                  Interface { site: ShipperSiteId, kind: u16 /* registered loading or unloading interface */ },
                                  ShipperSpecific { evidence: EvidenceRef } }
pub enum SuitabilityOutcome { Eligible, EligibleAfter { task: ConditioningTask }, Ineligible { failed: u16 /* index in checked */ },
                              Insufficient { missing: u16 } }
pub struct ConditioningTask { pub id: ConditioningTaskId, pub car: EntityKey, pub facility: ResourceRef, pub from: CleanLevel, pub to: CleanLevel,
                              pub duration: Tick, pub labour: Vec<(u16 /* registered craft */, Tick)>, pub material: Vec<(MaterialRowId, Qty)> }
pub struct CleanLevel(pub u8);   // a scenario-registered cleanliness scale; never a universal standard
```

**DESIGN (capacity-backed service products; r7, DR A-04; consumer side, staged M4–M6).** D7's `ReliabilityProduct` (I4) names a delivery event, window, custody and handoff responsibilities, priority under disruption, remedy and a capacity-reservation policy. This checker is its physical consumer: each reservation the product holds (slots on a carrying occurrence, track time, crew or power capacity on a dated interval) compiles into `ResourceClaim`s with `ClaimSource::Reservation` and is swept with the occurrences and surviving commitments in the dated resource witness above. A product portfolio whose reservations overload a resource, or whose promised priority cannot be honoured by any admissible dispatch on the declared disruption cases, fails its physical witness here, whatever its price. Correlated-disruption portfolio evaluation, pricing through C3 and the shipper-response model stay in D7. First demonstration (with I4): two shippers sharing one bottleneck, comparing rigid guarantees, delivery windows, capacity reservations and contingent priority; a nominally profitable product whose reservation overloads the bottleneck must fail here. Gate: D7's (I4). This section adds no gate of its own beyond PO-PLAN-1's planted-overload case for `Reservation` claims.

**DESIGN (path oracle over a capital overlay; r6b, R6 fresh-eyes #4).** D7 §25.5 step 3's route feasibility is this checker's path oracle: the route-level families above (Rights, Train length, Tonnage and power, the Locomotives route class and the Cars `EquipmentRouteCompatibility` evaluation for each flow's registered representative consist; r7, was "the Cars span weight and clearance"), evaluated for each registered flow and route scope. Its §12 input is a pinned Roadbed projection. It also accepts that projection with one D3 §12.5 `InfraSpec` overlay applied (`InfraSpecRef`: proposed spans, units, rights and an in-service date). Both runs use the same code and integer data, and a proposed object is traversable only from the overlay's in-service date. The answer is the feasible route set, each route with its decisive constraints, bound to the projection digest and the `InfraSpecRef`. A route that is feasible only with the overlay is therefore attributable to it. The overlay never writes Roadbed. Inside a world the same overlay enters through §15.11's `Construct`. BD-0199 names both (I6). Was (r0–r6): §16 named no capital candidate input, so AFE's newly-feasible-path bundles had no producer.

**DESIGN (constructive witnesses for joint design search; r7, DR A-05; staged M5–M6).** D7 §25's inverse-design search (I4) proposes combinations of physical changes, service patterns, labour arrangements, information investments and commercial terms toward a target outcome. A candidate is admissible only with the physical witnesses §§16–17 already produce, evaluated on the overlay it proposes: a route change through this path oracle and `EquipmentRouteCompatibility`; a yard redesign or added track through §17.3's dated `BlockTrackAssignment`; a runaround, spur or local schedule through §17.6's `ManeuverWitness`; an added crew start through the §20.5 plan check with its `DutyHistory`; and the whole operating plan through this checker's dated resource witness. Each surviving alternative returns its witnesses, its uncertainties and its permitting or rights dependencies, never one unexplained optimum. First demonstration (with I4): a small railway must serve an additional customer reliably; the candidates include a runaround, a different local schedule, revised blocking, a longer service window, an extra crew start and a yard-track change. The small case is solved exhaustively, and its physical and economic witnesses test larger heuristics. A candidate without a witness for each changed resource is refused by the search, not scored. D7 §25.4.1's `ConstructiveWitness` lists exactly these witnesses (CO7-I4-10 (e)).

**Why a per-service check is not enough (R2 review C item 3).** A service can pass the power, crew, departure-track and connection checks on its own while consuming the same locomotive or crew as an overlapping service. A quiet month can hide the defect until a plan cutover: a new plan alone is feasible, an unfinished incumbent run alone is feasible, and their union is infeasible. §30.4 already calls for a checked cross-desk cutover; this is the representation the checker sweeps. The mining certificate makes the same separation between a proposed schedule and the evidence attached to it (mining plan §15.2).

**DESIGN (dated execution witness).** Over the checked horizon, the checker expands service templates into stable run occurrences (`RunOccurrence`, §16.4), each with its issued plan, service, operating date and occurrence identity (`ServiceRun`). It binds the calendar revision and the ambiguity rule for local times. A trip leg names a concrete carrying occurrence (`TripLeg.run`), its boarding stop (`board_at_stop`) and its cutoff, which must equal that occurrence's expanded `boarding_cutoffs` row (§17.5 cutoff producer; r6). A contingent run names its release condition and its available fallback, and the contingency is carried into the receipt.

**DESIGN (dated resource witness; amended by R3 review C item 4).** Each executable occurrence and surviving commitment compiles into dated half-open capacity claims `[start, release)` for its crew, locomotives, tracks, switching leads, tests and every other required resource, and into a **chronological chain for each assigned mobile resource**. Each chain starts at the resource's evidenced location and availability, and joins each release location to the next start by a checked positioning leg and the required turnaround, including crew duty (`frr_crew::check::plan`), locomotive fuel and the applicable rights. The checker sweeps capacity with releases before starts at equal ticks, touching only the resources that carry claims, and checks compatibility. It reports overloads with the resource, the intersecting interval and the contributing occurrence IDs, and continuity failures with the two locations and the earliest feasible start, which gives an agent an actionable repair (this engine, these two runs, this first overlap; or this missing deadhead leg, this turnaround). Jointly reachable contingency branches are checked against the same capacities, including a branch in which two independent contingencies both trigger. An aggregate capacity certificate stays available for horizons or unresolved branches without individual assignment evidence and states its exact coverage. A claim of executable assignment requires the dated witnesses. Why: the overlap sweep alone accepts two nonoverlapping jobs whose shared engine or crew cannot get from one to the other in time, and "including positioning" gave the checker no endpoints to catch an omitted move. Was (round 2): "resource-claim sweep", overlap only.

```rust
pub struct ResourceClaim { pub resource: ResourceRef /* crew, loco, track, lead, test, … as registered */, pub from: Tick,
                           pub to: Tick /* half-open */, pub qty: u32, pub by: ClaimSource }
pub enum ClaimSource { Occurrence(ServiceRun), Commitment(CommitmentRef /* surviving incumbent reservation or in-flight leg */),
                       Reservation { product: ReliabilityProductRef /* D7 { id, revision, digest } (I4); r7, DR A-04 */,
                                     term: u16 /* index into that product's CapacityReservation.claims (CO7-I4-10 (c)) */ } }
pub struct ClaimConflict { pub resource: ResourceRef, pub overlap: (Tick, Tick), pub contributors: Vec<ClaimSource> }
// R3 review C item 4: the continuity half of the witness, per assigned mobile resource (crew or locomotive set).
pub struct ResourceChain { pub resource: ResourceRef, pub start: (LocRef, Tick) /* evidenced location and availability */,
                           pub links: Vec<ChainLink> }
pub struct ChainLink { pub from: ClaimSource, pub to: ClaimSource, pub positioning: Option<PositioningLegRef>, pub turnaround: Tick }
pub struct ContinuityFailure { pub resource: ResourceRef, pub release_at: LocRef, pub next_start_at: LocRef,
                               pub earliest_feasible_start: Option<Tick>, pub contributors: [ClaimSource; 2] }
```

**Two views (DESIGN; CF-02).** The checker runs on the actor's *belief* world when an agent proposes (refusals with repairs, RC-4xx family, B3 §9.6), and on *truth* when the evaluator scores. A plan that passes on belief and fails on truth is an outcome, such as a siding shorter than believed. It is reported through reports, never through a synchronous refusal.

**Potency (DESIGN; PO-PLAN-1).** A planted-violation corpus holds at least one violation per constraint family, with magnitudes just above and just below each threshold. The checker must flag 100% of above-threshold cases and 0% of below-threshold cases. Separately, a small brute-force enumerator agrees with the checker on random small plans.

### 16.7 How agents propose plans and the kernel evaluates them

1. **Draft.** The OpPlan desk agent drafts a plan under the "plan plus exceptions" reference architecture (B8 §4.2; §30). It may call solvers through verbs, edit a solver incumbent, or adopt the default heuristic.
2. **Propose.** `decide.propose` (B3:780) runs schema, then authority, then the checker on the actor's belief world. The result is a refusal with ranked repairs, or a receipt with predicted belief-twin effects (belief forks only, B3 S-5).
3. **Commit.**
   - `decide.commit` records the accepted `PlanArtifact` (B3 S-9) and schedules an **activation attempt** at `InfraChange` at the declared activation tick, strictly forward of the frontier (§15.4.3) and never retroactive (PO-PLAN-8).
   - **At activation (DESIGN; R1 review C item 5).** The kernel compares the receipt's expected incumbent with the plan version actually in force, and rechecks the affected truth dependencies and transition invariants. On success it commits `PlanAdopted` and switches versions atomically. Otherwise it keeps the incumbent and records a private stale or infeasible activation. Outcomes reach the actor through reports under CF-02. A repeated submission of the same action reuses its receipt and schedules no second activation. Round 0 adopted the `OperatingPlan` unconditionally at the effective tick, so a previously checked draft could overwrite a newer plan.
   - **Plan identity (DESIGN).** `PlanDigest` hashes the canonical proposal body (`OperatingPlanBody`, §16.4), including its expected incumbent and activation policy. `PlanArtifact` references that body and the immutable receipts. The check input pins the relevant network, rule, resource and delivered-fact revisions. Execution evidence references the exact issued artifact, the comparator, the scenario manifest and the evaluation run. A later execution receipt leaves the checked proposal digest unchanged. This gives §30's `PlanArtifact` one implementable owner and extends CF-02.
   - Cars released after adoption get trip plans under the new plan version. Dispatched service runs, reservations and in-flight legs stay pinned to their issued versions. They change only at a declared migration boundary (keep, or re-plan at the next yard), with a recorded disposition for each affected commitment. A migration preserves the original service promise and the attempt history (§16.4, §16.8).
   - **Cutover check (DESIGN; R2 review C item 3; amended by R3 review C item 4).** The §30.4 cutover checker binds to the receipt the union of surviving commitments and proposed occurrences, the dated resource witness (§16.6) and a **disposition for each affected old occurrence**: carry, supersede before start, or retire at its declared migration boundary. At activation the kernel rechecks the affected leases and commits the dispositions and the new version atomically. A queued start validates its issued occurrence against that disposition index. A superseded start credits no work, frees no occupied resource and keeps its booked-service history. Realized releases use the existing resource event path. Why: the committed frontier orders the old service-start event but does not say whether a queued, undispatched occurrence still has authority to start; protecting every old event dispatches superseded trains, and dropping them wholesale can strand cars, relinquish occupied track or erase a missed connection. Was (round 2): the union sweep and a recheck of leases, with no per-occurrence disposition.
   - **PO-PLAN-1/8 fixture (cutover union; extended by R3 review C item 4).** The old plan's last local holds the only eligible engine and crew beyond the new plan's first scheduled departure. Each plan alone passes. The union fails and names both occurrence IDs. A revision that delays the departure until the resource release plus the applicable turnaround passes. Round 3 adds: a nonoverlapping gap too short to reposition the engine and crew, which must fail with the precise earliest feasible start, and its repaired schedule, which passes; across restore, a queued superseded start does no work while a carried in-flight run keeps its leases; and a branch in which two independently triggered contingencies contend. Include an overnight occurrence that crosses a service-day boundary and an open reservation at the activation cut.
   - **Car trip plans (DESIGN; r2 fresh-eyes Flow A #3; producer, checker and witness r4).** BD-0097 builds the M1 itinerary producer in `frr-plan-solve` (ID-57). At release or on a delivered miss, the Car desk's default searches the checked dated occurrence graph (§16.6) from the car's delivered location and ready tick to the designated destination, a deterministic earliest-arrival search. A boarding edge requires the correct block and eligibility by its pinned cutoff. A transfer requires the applicable connection and carrier-handoff witness (the §12.7 operating leg on each carrier segment). Select earliest planned delivery, breaking ties by ordered occurrence keys. If no route is admitted, return `NoItinerary` with the first missing connection or handoff and the earliest eligible next occurrence where one exists.
   - `frr-plan::check` independently walks each proposed itinerary against the same dated input, in time linear in its legs. Check car and shipment, start location and time, carrying block, cutoff, interline eligibility and destination. An empty leg list is valid only when a declared local service completes the itinerary, with its own checked location and window. The receipt pins the itinerary bytes, the input cut and the full issuing `PlanVersionRef`. A carried leg can name a run from an earlier version only through the cutover disposition index.
   - The checked artifact enters Train Sheet as a separate car-desk action, `ActionBody::TripPlan(TripPlanIssue)` (§15.8, §15.18), not as part of the `OperatingPlan`. At actuation require the checked issuing version in force, the eligible occurrence dispositions and `replaces` equal to the active itinerary. A stale issue leaves the current itinerary in place and records a private outcome (BD-0113 exercises it). At most one itinerary is active per car (§16.6 conservation row) at every commit. The original promise and attempt history survive a replan, and solvers and desks may issue at car cadence without changing the operating-plan digest.
   - **M1 witness (BD-0096/0098 own the itinerary predicate; BD-0175 requires the end-to-end miss and replan for GATE-PLAN-4).** A booked cutoff is missed, the default computes and attaches the next feasible itinerary and the original promise remains. When the miss report is delayed, no replacement is issued before its delivery, exactly one checked replacement applies after it (D8 §27.4 `car.itinerary/1` fires on the first authorized delivery), and the original promise is kept (GATE-PLAN-4; r6, CO6-I5-6 (b)). Reject a substituted plan version with the same `PlanId`, a changed car or shipment, and a faster route whose boarding cutoff has already passed.
   - In real mode, publication is a draft at R3 (OD-02). A human executes it through the named approval path (§29).
4. **Execute.** The kernel runs the plan. Desks handle exceptions through DPs: a missed connection, a car order unfilled, a set short of power.
5. **Evaluate (evaluation-only).**
   - A paired kernel replay against the incumbent plan uses latent-life CRN over N worlds (§15.10). It issues an immutable execution receipt referenced by `PlanCertificate.execution` and a DecisionCard (§24 Train Order) with e-process confidence (fs-eproc `PairwiseRace`).
   - KPIs: trip-plan compliance, connections made, car-days, train starts, crew starts, locomotive-days, delivered commitments.
6. **Static vs kernel ranking (KILL-PLAN-STATIC).** The plan's own objective must rank-agree with the kernel evaluation on paired candidates. Where it does not, the static objective is demoted to candidate generation (§16.11).

### 16.8 The car cycle (I-01)

**DESIGN.** The car cycle is the integrating outcome: the smallest exercise that makes physical, operating, commercial and financial models work together (IW I-01). The kernel records every transition of every car. Shipments, cars, blocks and trains keep separate identities, so a train can make schedule while some of its freight misses a connection.

```text
order ─► empty assigned ─► empty in transit ─► physically spotted ────────────► loading ─► released loaded
   ▲                                                                                              │
   │                                                                                     local pull
   │                                                                                              ▼
 released empty ◄─ unloading ◄─ placed at destination ◄─ local delivery ◄─ destination yard ◄─ … ◄─ origin yard
                                                                          (classify, connect, linehaul, interchange)*

A constructive-placement notice can attach to any eligible physical waiting state; it is not a step in this cycle (§16.8 below).
```

FACT[U] (DR:110; secondary synthesis): the temporal structure is "Order → empty supply → placement → load → local pull → origin yard → outbound connection → linehaul → intermediate yard/interchange → destination yard → local delivery → unload → empty release".

```rust
// frr-kernel::entity: CarPhase is kernel runtime state (R2 review C item 1; §15.3). It embeds Hump's Stage, and
// Hump imports only the shared vocabulary below, so no cycle runs through §16.
pub enum CarPhase {
    EmptyAvailable { at: LocRef }, EmptyAssigned { order: OrderId }, EmptyInTransit { trip: TripPlanRef },
    Placed { customer: ShipperSiteId, since: Tick }, Loading,               // Placed = physically spotted
    ReleasedLoaded { since: Tick }, InTerminal { yard: YardId, stage: frr_yard::Stage }, OnTrain { train: EntityKey },
    InterchangePending { to: RailroadId, track: TrackId }, Unloading,
    ReleasedEmpty { since: Tick }, Stored { at: LocRef },
    Conditioning { facility: ResourceRef, task: ConditioningTaskId },   // r7 (DR OP-17): cleaning or prior-load removal, §16.6
}
// r5 (CO4-I5-4 (a); D8 §27.7, §28.3 `rule.car_serviceability`, RC-407): a mechanical disposition is a dated fact beside the
// physical phase, not a phase. Was (r1–r4): `BadOrder { since, at }`, which removed the car from its physical phase and
// could not say whether a repair-only car keeps its occupancy, custody and open promise. It keeps all three.
// Round 1 also had `ConstructivelyPlaced { customer, since }` as a mutually exclusive phase. R2 review C item 6 moves
// it to a PlacementNotice (below), because a car under a constructive notice still physically occupies a yard track.
pub struct CarTransition { pub car: EntityKey, pub from: CarPhaseKind, pub to: CarPhaseKind, pub at: Tick,
                           pub committed_by: EventKey,             // the committing key (§17.4 subcut commits; R2 item 4)
                           pub custodian: RailroadId, pub resource: Option<ResourceRef>, pub wait: Option<WaitCause>,
                           pub leg: Option<u8> }
// frr-core::service: shared wait and reporting vocabulary (§15.3). Hump owns Stage, and Trip Plan imports only the
// shared reporting types it consumes.
pub enum CarPhaseKind { EmptyAvailable, EmptyAssigned, EmptyInTransit, Placed, Loading, ReleasedLoaded, InTerminal,
                        OnTrain, InterchangePending, Unloading, ReleasedEmpty, Stored,
                        Conditioning /* r7 (DR OP-17) */ }   // r5: `BadOrder` removed (above)
pub enum WaitCause { AwaitingClassification, AwaitingBlock { connection: ConnId, missed: bool }, AwaitingCrew,
                     AwaitingPower, AwaitingLocal, CustomerTrackFull, InterchangeRefused, BadOrdered, Outage, HeldByPlan,
                     CustomsHold { hold: CustomsHoldId } /* r5, §16.9; independent of any handoff attempt */ }
// frr-core::service: the dated mechanical disposition (r5, CO4-I5-4 (a)). Keyed to the car and its controlling case; a
// custody event keeps its own identity. Return to service needs matching evidence, never custody transfer or arrival
// at a repair track. Hump, Trip Plan and Car read it; Section Gang and Rule Book supply the case and its evidence.
pub struct MechanicalDispositionRecord { pub car: EntityKey, pub disposition: MechanicalDisposition, pub case: MechanicalCaseRef,
                                         pub rule: LawVersionId /* the applicable §26 row */, pub at: EventKey,
                                         pub evidence: EvidenceRef, pub supersedes: Option<EventKey> }
pub enum MechanicalDisposition { InService, Held, RepairOnly, Unresolved }
// RepairOnly: the car keeps its occupancy, custody and open promise; a simulated repair movement is allowed, revenue
// placement is refused (RC-407). InService after RepairOnly requires `evidence` that matches the case (return to service).
pub enum PlacementKind { Actual, Constructive }
// frr-core::service: a constructive placement is a service-history fact, not a car phase. Hump issues it, the kernel
// stores it, and §21 and §22 read it.
pub struct PlacementNotice { pub id: PlacementNoticeId, pub car: EntityKey, pub customer: ShipperSiteId,
                             pub attempt: ServiceWindowId, pub physical_at: TrackId /* where the car actually stands */,
                             pub cause: ConstructiveCause,
                             pub at: Tick, pub evidence: EvidenceRef, pub rule: DemurrageRuleRef }
pub enum ConstructiveCause { CustomerCannotReceive, CustomerInstruction, Registered(u16 /* code in the §22 tariff registry */) }
```

**DESIGN (one physical state; R2 review C item 6).** A constructive placement is a `PlacementNotice` in the service event history, with car, customer, attempt, physical location, cause, time and evidence. It can coexist with any eligible physical waiting state, typically `InTerminal` on a named yard track awaiting a local. A car under a `Held` or `RepairOnly` mechanical disposition likewise keeps its physical phase, occupancy, custody and service commitment; the disposition record says what it may do (r5; was the phase `BadOrder`). Only physical transitions change occupancy, so the capacity and dwell reducers read one unambiguous state. Notices, carrier service promises (scoped to shipment and responsible carrier leg, §16.4), interchange offers, physical handoffs and custody transfers are independent facts, so an agent can see exactly which eligible event drove a metric, and §22's accounting applies its own trigger.

| Transition | Service outcome attached | Cost quantities attached (priced by) |
|---|---|---|
| Order → empty assigned | Order-fill latency; unfilled orders | — |
| Empty movement | — | Empty car-miles; car-hours by owner class and custodian (car hire, §22) |
| Placement (actual or constructive) | Physical spotting, attempted spotting and constructive notice are recorded as distinct event kinds (R1 review C item 11). A constructive notice is a `PlacementNotice` and leaves the car's physical phase and occupancy unchanged (R2 review C item 6). The governing window is scored against the eligible event, and the original promise (`ServicePromise`, §16.4) is retained. | §22 evaluates the applicable demurrage clock on the eligible placement and notice history (B5:450 `DemurrageRule { placement: Actual \| Constructive }`) |
| Loading → released loaded | Customer dwell | Demurrage; car-hours |
| Local pull | Pull within window, per service-window attempt (§17.6). Public analog: the EP 787 industry spot and pull (ISP) measure, a US Class I reporting projection (§17.8; R5:194). | Switching crew hours (§20) |
| Origin yard and each intermediate yard | Dwell by stage (§17.5); connection made or missed (E064) | Handlings (yard cost); car-hours |
| Linehaul | Transit against plan | Gross kg·mm (exact); fuel share (§15.13) |
| Interchange | Handoff before cutoff; refusals | Custodian switch for car hire; division legs (§22) |
| Destination placement → unload → released empty | **Pickup-to-delivery time distribution**, the best shipper-facing KPI (DR:154, secondary); delivery window met | Demurrage |
| Bad order | — | Repair billing (§22, §18) |
| Released empty → conditioning → empty available (r7, DR OP-17; staged M4) | Order eligibility after conditioning (`EquipmentSuitability::EligibleAfter`); conditioning wait attributed to the facility. Custody, service promise and car history are preserved, and a conditioning completion never clears a mechanical finding (D6 §18.3) | Facility time, labour and material (§22, §23); car-hours by owner class and custodian |

**Car-cycle KPI with an explicit definition (DESIGN).**
- DR:513 warns that car-cycle definitions are inconsistent, so every study declares `CycleDef { start: Release(loaded), end: next Release(loaded) }`, or another declared pair.
- Public analogs:
  - AgTransport Grain Shuttle Turns (`nwye-ushu`, R5:198);
  - EP 724 coal and grain unit-train plan vs actual and grain cars loaded and ordered (R5:192).
- These are compared only where definitions align (§21).

**The decisive fixture (DESIGN; IW I-01).** An independently hand-computed case in which one missed connection determines both delivery and equipment-cycle outcomes. The kernel must reproduce it and explain which intervention changes it: retiming a local, protecting a connection, or speeding up the linehaul. If it cannot, the lifecycle and resource model is fixed before network breadth is added. This is part of the Shortline-1 M1 slice (B8 §4.1).

### 16.9 Interchange handoffs (coordination with §22 Tariff)

**DESIGN (ownership split).**

| Concern | Owner |
|---|---|
| Planned handoff: which service and block delivers to which interchange, by what cutoff, at what volume | §16 `frr-plan` (`TripLeg.handoff`, `ServiceKind::Interchange`) |
| Physical execution: interchange tracks, delivery and pickup moves, receiving-track capacity, custody event | §17 `frr-yard` and §15 kernel (`UsageEvent::CustodyTransfer`) |
| Economics: car hire responsibility, divisions (Σ divisions = through rate, PO-ECON-1, was B5 PO-MONEY-1), settlement, pending-pair FA state | §22 `frr-interchange`; §23 Paymaster (C-B5-03) |
| Rights to reach the interchange | §12 Roadbed |

- **Handoff state machine (DESIGN; IW I-10; amended r1; sole physical workflow, r2 fresh-eyes Flow A #7).** `Offered → Acknowledged → Delivered (physical, on the interchange track) → Received (confirmed receipt)`, or `→ Refused { cause: ReceivingCapacity | Eligibility | Embargo | CustomsHeld }` followed by a re-plan, or `→ Expired` when the cutoff passes without delivery. D7 §22.9 maps its retired round-2 `CommitmentState` onto these workflow events (`Accepted` and `CapacityReserved` → `Acknowledged`; `CutoffMissed` → `Expired`; `InCustodyTransfer` → `Delivered`; `Handed` → `Received`). A customs hold is not a handoff state: it is the border-crossing state below, and it refuses an attempt only when the receiving carrier refuses because of it (r5; was `BorderHold { until }` → `Refused { cause: BorderHold }`, I4 hand-off for the §22.9 table). Custody and economic consequences use the committed qualifying evidence under the pinned agreement, below (was "`Received` (custody transfer)"; r4: a physical-delivery agreement must close the delivering carrier's custody at delivery, and a confirmation-based one at confirmation, on the same trace).

```rust
// frr-core::service (§15.3), so the kernel, frr-plan, frr-yard and frr-interchange share one vocabulary (round 3).
pub enum HandoffState {
    Offered { attempt: HandoffAttemptId, lineages: Vec<HandoffLineageId>, cutoff: Tick },
    Acknowledged { reservation: Option<GrantId> /* receiving-track capacity */, cutoff: Tick },
    Delivered { at: Tick },                           // actual physical delivery
    Received { at: Tick },                            // confirmation of receipt (custody follows CustodyTrigger, below)
    Refused { cause: HandoffRefusal, at: Tick },
    Expired { at: Tick },                             // the cutoff passed undelivered; the custodian is unchanged
}
pub enum HandoffRefusal { ReceivingCapacity, Eligibility, Embargo, CustomsHeld { hold: CustomsHoldId } }
// r5 (R4 fresh-eyes §3 #1–2): `CustomsHeld` cites the border-crossing hold below; its expected end is the hold's
// adapter forecast. Was (r3–r4): `BorderHold { expected_end: Option<Tick> }`, which ended the attempt and had no event
// to resume it, and r2 had no state for the hold at all (I4 hand-off, D7 §22.9).
// Each transition is a committed event carrying the interchange, lineage and attempt keys (§17.4 YardEvent::Interchange*).
pub struct CustodyTrigger { pub interchange: InterchangeId, pub rule_version: u32,
                            pub on: CustodyOn /* PhysicalDelivery | ConfirmedReceipt | DeliveryWithDocumentation */ }
// frr-plan::schema: frozen input the kernel reads to decide which receipt transfers custody. InterchangeAgreement.custody
// pins it by digest; frr-interchange never decides custody (D7 §22.9, round-2 fresh-eyes Flow A #9).
```
  - **Attempt roster (r5, R5 review C item 7).** Each attempt pins its admitted `(car, HandoffLineageId)` members, cutoff, applicable documentary requirements, capacity reservation and acknowledgement. Delivery and confirmation receipts identify the actual members covered within that roster. A cut ID locates the movement. Membership comes from the pinned roster and the committed evidence for those members, so splitting the cut between offer and confirmation cannot credit the wrong car. Was: "Each attempt is identified, with its cars, cutoff, capacity reservation and the receiving carrier's acknowledgement", read through the mutable `CutId`.
  - **Custody on the qualifying event (DESIGN; r4, amended r5).** Pin `CustodyTrigger` at attempt admission. `PhysicalDelivery` credits the physical event. `ConfirmedReceipt` credits confirmation linked to that delivery. For `DeliveryWithDocumentation`, the Yard adapter commits `InterchangeDocumentation` (§17.4) for evidenced members on the attempt and applies the pinned document predicates. Match delivery and documentary evidence by car, lineage and attempt. The commit supplying the final required evidence effects the transfer. Pre-filed evidence can satisfy the documentary side at delivery. A duplicate, a mismatched attempt or a member added to the cut after admission cannot complete the join. Was (r4): "credits the commit that completes the join of delivery and required documentation", with no event that could commit the documentation.
  - On the qualifying commit, in the same event transaction, atomically switch current custody, close the old interval and open the new one, and emit one `UsageEvent::CustodyTransfer` per `(car, HandoffLineageId)`, citing the attempt and qualifying key. The receipt index survives restore and retries, so a retried interchange cannot send the same handoff through car hire twice. Reject a candidate transfer whose expected delivering custodian or lineage differs from the current record. A whole cut can share one offer while its cars have different qualifying evidence.
  - Physical delivery, confirmation, documentation, custody, reporting and commercial charge evidence retain their own event identities. The economic reducer reads the committed custody interval under §22.9, including when custody changes before workflow confirmation.
  - **Fixture (PO-PLAN-7; BD-0114 with the scripted M1 connector; BD-0228 consumes the witness in the M3 bilateral settlement fixture).** Deliver at 09:00, receive the required documents at 10:00 and confirm at 11:00. Replay with each trigger and restore before confirmation. Expect one custody boundary per car at 09:00, 10:00 or 11:00 respectively. Repeat with pre-filed documentation, a mismatched attempt and a duplicate receipt. **r5 (R5 review C item 7):** extend the restore fixture with a cut split between offer and confirmation and documentation covering only one admitted car, plus a cross-attempt control; BD-0100 supplies `InterchangeDocumentation` through the yard adapter.
  - A rejected or expired offer leaves the existing custodian recorded.
  - **DESIGN (R2 review C item 6).** Preserve, under one attempt lineage, the effective offer-to-interchange event, the confirmed physical handoff with its documentation, and the custody-transfer event. An internal draft offer is a distinct event. §17.8 and §22 each choose the qualifying event for their own reporting or commercial rule: for EP 787 the delivering carrier's delivery is the qualifying offer at the designated interchange, and the receiving carrier's OETA starts at the reported and confirmed physical delivery with documentation.
- Each carrier is a separate agent with its own actor view and walls (B3, RC-303). A policy that clears its own yard by pushing backlog to the connecting carrier shows up in shared service and economic results.
- **Border handoffs (HYPOTHESIS for operating detail; DR:120, 210-212).** Customs inspection, border terminals and crew rules remain even inside one corporate network.
- **Border crossings and customs holds (DESIGN; r5, R4 fresh-eyes §3 #1–3 and #14; §43.7's M2 border witness rests on this).**
  - **One model, evidence-driven.** Round 4 had three: "Border holds are scenario resources with `Estimated` distributions" (here), filing, disposition and release as evidence (§38.3, §43.7), and a refusal that ended the attempt (§22.9). Now a hold is kernel state opened and closed only by committed border events, built from §38.3's typed inputs under Rule Book's release predicates. Each input commits as `ExoEvent::Border` at phase 0. Scenario delay distributions survive only as the synthetic adapter's frozen timing parameters for when it delivers each input (`BorderScript.timing`); they never open or close a hold.
  - **A border crossing is not an interchange.** `BorderCrossingId` names a dated facility at a border node with its two jurisdictions, and §12.5 owns its geometry. An interchange located at a crossing names it. A through-carrier crossing has no interchange and transfers no custody, so BD-0192's border-crossing-as-interchange mutation must fail. D3 §12.5 makes the crossing its own facility (`BorderCrossing`, keyed by `BorderCrossingId`, with its two jurisdictions) and keys `Interchange` by the shared `InterchangeId`, with `crossing: Option<BorderCrossingId>` for an interchange located at a crossing (r6, CO5-I2-4 (b); was "§12.5 should make the crossing its own facility kind … (I2 hand-off)", now applied by I2).
  - **Hold lifecycle.** A `PhysicalArrival` at a crossing whose applicable release predicate is unsatisfied for a car's current shipment revision, or a `Held` or `Referred` disposition, opens one `CustomsHold` per car and jurisdiction. The car waits under `WaitCause::CustomsHold`, independent of any handoff attempt: an `Acknowledged` attempt stays open until its own delivery, refusal or expiry. A current `Released` or `EligibleOnward` disposition for the car's current shipment revision that satisfies the pinned release predicate closes the hold. A superseded disposition, a filing alone or a fiscal document never closes one (§38.3).
  - **Consumer of a release.** The kernel's border handler, in the transaction that closes the hold: (1) ends the car's `CustomsHold` wait, so its queued Hump job may pull or deliver it; if its attempt is still `Acknowledged` before the cutoff, delivery proceeds under that attempt (§43.7's release while the receiving carrier still awaits the handoff); (2) otherwise raises the Car desk's replan from the release tick (§16.7), with a new attempt; (3) at a through-carrier crossing, lets the train or car pass the border node with no custody event. The actor learns of filings, holds and releases only through reports on the customs channel's clock (D8 §27.7; I5 hand-off).
  - **Owners.** Rule Book supplies the per-jurisdiction applicability and release predicates, including the CBSA and US customs rows (I4): the handler evaluates D7 §26.9's `CustomsPredicate`s (one per `CustomsStep`, each naming its `CustomsAuthority` and returning a `RuleVerdict`; BD-0317 seeds them) before a disposition closes a hold. The US predicate resolves against the scenario's `BorderScript.release_profile` (r6b, R6 fresh-eyes #8). BD-0318 (WP-37, which extends `frr-kernel`) builds the kernel border handler from the "Hold lifecycle" and "Consumer of a release" bullets above. The WP-37 synthetic border adapter (BD-0295) emits `BorderInput`s from a `BorderScript` at M2 (I6). (r6, CO5-I4-7 (a), CO5-I6-3 (a).) §38.3 item 4's typed inputs are the types below (I1 or D9's owner points there).
  - **Fixture (BD-0192, the §43.7 witness).** An accepted filing with the cargo held; a release while the receiving carrier still awaits the handoff, which delivers on the same attempt; a release after the attempt expired, which replans with a new attempt; a superseded disposition after a shipment correction, which leaves the hold open; a fiscal document alone, which releases nothing; and a through-carrier crossing, which transfers no custody. A model that refuses the attempt on every hold, or releases on the filing, must fail.

```rust
// frr-core::service (r5): border-crossing vocabulary shared by the kernel, frr-yard and the §38.3 adapters. Trip Plan
// owns the semantics, the kernel stores the holds, Rule Book owns the release predicates (§26).
pub struct BorderCrossingId(pub u32);      // dated crossing facility at a border node; never an InterchangeId
pub struct BorderFilingId(pub u32);
pub struct BorderDispositionId(pub u32);
pub struct CustomsHoldId(pub u32);         // kernel-minted when the hold opens
pub struct BorderInput { pub body: BorderInputBody, pub issued_at: Tick,
                         pub issuer: CustomsAuthority /* D7 §26.9, a frr-core value (D9 §35.1); r6, CO5-I4-7 (a); was PartyId */,
                         pub jurisdiction: Jurisdiction,
                         pub anchor: EvidenceRef /* delivery anchor, §38.3 */ }
pub enum BorderInputBody {
    FilingReceived { filing: BorderFilingId, shipment: ShipmentId, shipment_rev: u32, cars: Vec<EntityKey>,
                     step: CustomsStep /* D7 §26.9: which step this filing evidences (AdvanceInfo, ExportFiling, ArrivalReport) */,
                     presented: Option<EvidenceRef> /* the entry case's pedimento presentation; None where the step needs none */ },
    // r7 (CO6-I4-13, R6 fresh-eyes #8): was `{ filing, shipment, shipment_rev, cars }`, which did not say which step a filing
    // evidenced, so §26.9 could not time the Mexican exit notice against arrival and the exchange list against crossing.
    PhysicalArrival { crossing: BorderCrossingId, train: EntityKey, cars: Vec<EntityKey> },
    Disposition { id: BorderDispositionId, filing: BorderFilingId, shipment_rev: u32, cars: Vec<EntityKey>,
                  kind: CustomsDisposition, supersedes: Option<BorderDispositionId> },
    FiscalDocument { shipment: ShipmentId, shipment_rev: u32, evidence: EvidenceRef },   // evidence only; never a release
}
pub enum CustomsDisposition { Held, Referred, Released, EligibleOnward }
pub struct CustomsHold { pub id: CustomsHoldId, pub car: EntityKey, pub crossing: BorderCrossingId, pub jurisdiction: Jurisdiction,
                         pub shipment_rev: u32, pub opened_by: EventKey, pub disposition: Option<BorderDispositionId>,
                         pub expected_end: Option<Tick> /* the adapter's Estimated forecast; never a release */ }
// The scripted inputs and their frozen timing; §15.14's BorderFixtureRef addresses one.
// r6b (R6 fresh-eyes #8; the ID-10 pattern, as §20.4's RegimeScope does for crew duty): release_profile is the
// scenario-declared, versioned customs release profile, frozen in the scenario manifest (D10b §43.7). D7 §26.9's US
// predicate resolves against it. With None, only the law-keyed rows apply. A predicate that returns Unresolved keeps
// the hold open with its missing premise recorded, and no release is ever defaulted. Was: { inputs, timing } only.
pub struct BorderScript { pub inputs: Vec<(Tick, BorderInput)>, pub timing: Vec<(ParamRef, RangeSpec)>,
                          pub release_profile: Option<RuleProfileRef> }
pub struct RuleProfileRef(pub Blake3);   // r6b: content address of that profile; Rule Book (D7 §26.9) owns its rows
```

### 16.10 Benchmark-instance parity

**DESIGN.**
- **(a) Internal exact parity, in two stages (r5, R4 fresh-eyes §1.4 #7 and #13).** On enumerable instances, each solver must match exact `fsci-opt::milp` or exhaustive enumeration optima, and the checker validates both. **M1 (BD-0099):** the engines WP-18 ships, namely the empty-distribution flow (`network_simplex_int`) against `milp` and enumeration, block-to-track `milp` against enumeration, and the small-assignment `linear_sum_assignment` (relief crew to train, set to cycle) against enumeration. **M2 (a WP-43 bead):** the decomposition solvers, which arrive in WP-43. Was (r1–r4): "the decomposition solvers must match", filed by an M1 bead before WP-43 exists.
  - **The instance generator (DESIGN; TARGET values drafter-chosen).** `gen:plan-parity-small/v1` emits 200 instances per engine from pinned seeds 0–199, with integer costs and capacities in [1, 100]. Empty distribution uses 4–10 nodes and 6–20 arcs with balanced supplies, and its enumeration oracle runs over basic solutions (a spanning tree with each non-tree arc at zero or its capacity; an optimal integer flow exists at one). Block-to-track uses 3–6 blocks and 2–4 tracks. Assignment uses 2–8 by 2–8 matrices. Every size is small enough for exhaustive enumeration, which is the oracle beside `milp`. The generator card freezes the seeds and ranges, and a degenerate tie-heavy subset (all costs equal) is required. BD-0098 consumes it (I6).
- **(b) External parity (MF-9; R1 review C item 14).** On published benchmark instance sets, the plan reports the gap to the best-known published solutions.
  - **FACT (INFORMS RAS problem repository, read 2026-11-27).** The Railway Applications Section's problem-solving competition archive lists, among others, the **2014** hump yard block-to-track assignment problem, the **2019** integrated train blocking and shipment path (TBSP) problem and the **2024** "Optimize Switching in a Flat Rail Yard" problem, with downloadable data. The page says that information on the RAS website is public; it states no explicit licence. The review dated the hump problem 2022, but the archive's 2022 problem is real-time traffic management, so this plan uses 2014.
  - These are three different tasks, and each is evaluated on its own: matched decisions, objective, constraints, scoring and input version. TBSP matches the blocking plan (§16.5), the hump problem matches block-to-track assignment (§17), and the flat-yard problem matches flat-yard switching (§17.6).
  - Before any parity claim, each set is registered in Waybill with its exact inputs, scoring, constraints, eligible comparators and the rights decision for use and redistribution, and tagged [V] or [V-S] by R5's convention (OPEN-PLAN-1). The independent checker runs on every comparison, and objectives are compared on matching cases only. A best-known result is kept distinct from a proved optimum.
  - Public availability establishes a lead only. Until admission, each set stays a lead, and the internal exact fixtures of (a) carry the parity evidence.
- This mirrors the mining plan's MineLib parity gate (GATE-PUSH-PIT1, mining plan:2631).

### 16.11 Discriminating experiment

**T-PLAN-1: checker independence and static-vs-kernel ranking.**
- **Part 1 (checker).** The planted-violation corpus (§16.6) and the brute-force agreement test. Kills the plan if the checker misses any above-threshold violation.
- **Part 2 (ranking).**
  - On Shortline-1 and a synthetic three-yard, two-subdivision network, generate 30 candidate blocking and service plans (solver variants plus perturbations).
  - Rank them by static objective, and separately by paired kernel replay over 50 CRN worlds each.
- **Expected under the design (amended by R1 review C item 14).** A rank correlation of 0.6 can coexist with selecting the wrong plan, so the static objective is given a measurable job: screening down to a shortlist at a matched budget. Before scoring, the study registers the shortlist size, the evaluation budget, a policy-relevant regret margin and the disruption strata (including cases near the yard-capacity knee). The shortlist must contain a requirements-passing plan within that margin of the best plan found by all-candidate replay on these small cases, and it is compared with an equally budgeted baseline shortlist from an equally cheap heuristic selector. Spearman rank correlation ≥ 0.6 (TARGET) and top-plan agreement are published as diagnostics, with paired uncertainty across worlds. The finalists are ranked by kernel replay for the final decision.
- **If the decision test fails.** KILL-PLAN-STATIC disables unattended static pruning in that scope. Candidate generation and replay ranking are kept, and every published ranking requires kernel evaluation. The decision test uses held-out seeds, matched budgets and predeclared handling of ties and feasibility failures.
- **Potency.** A planted plan that minimizes handlings by sending every car through one yard past its knee must rank well statically and badly in the kernel. In the hand-traced overload fixture, the cheapest-handlings plan sends more cars through a yard than it can release by the cutoff; its service violation and its selected-plan regret must be visible even if the rest of the candidate order agrees. If both rankings agree on it, the kernel's yard congestion is not working (§17.7).
- **Cost.** About 2 weeks after Shortline-1 exists.

### 16.12 Assumptions

| ID | Assumption | Test | If false |
|---|---|---|---|
| A-PLAN-1 | Time-expanded buckets of 1 h (illustrative) lose little connection value against minute-level planning | Bucket-size sensitivity in T-PLAN-1 | Finer buckets on dense terminals |
| A-PLAN-2 | Connection standards set as a quantile of simulated yard processing time transfer to execution | ExecutionGap on connection rate | Per-yard, per-shift standards |
| A-PLAN-3 | Decomposition (column generation, Lagrangian) reaches useful gaps at Class I scale | GATE-PLAN-3 | Regional decomposition with published gaps |
| A-PLAN-4 | The scheduled subset of services is weekly-periodic | Plan data | Max-plus applies to fewer services (AN-004) |
| A-PLAN-5 | Earliest-feasible-itinerary trip plans resemble carrier practice. **HYPOTHESIS**: no public trip-plan data (R5:370). | Partner data only (M-P) | Trip-plan generation becomes a policy choice reported per result |
| A-PLAN-6 | Synthetic operating plans span the plausible space of real plans | Test Track topology family review (§14) | Results stay `synthetic`-scoped |

### 16.13 Galaxy-brain cards (illustrative values)

**GB-PLAN-1. Car-cycle time is fleet.**
- **Equation.** Fleet N = throughput × cycle time. Freed cars ΔN = q·(C₀ − C₁).
- **Substituted (DR:188, secondary, illustrative).** 100 cars on a 12-day cycle give 8.33 loads per day. At a 10-day cycle the same throughput needs 83.3 cars, freeing 16.7 cars. At $1,000 per car-month that is about $200,000 per year, before any added revenue capacity.
- **Intuition.** Terminal and customer dwell, not linehaul speed, dominate the cycle (E064). Cutting one day of bowl dwell is worth as much as a large speed gain.
- **Flip.** The fleet is pooled and the freed cars have no alternative use or lease market. The value then falls to avoided car hire only.

**GB-PLAN-2. Connection reliability beats speed.**
- **Equation.** E[transit] = line time + Σ dwell + Σᵢ pᵢ·Hᵢ, where pᵢ is the miss probability at connection i and Hᵢ the headway to the next train carrying the block.
- **Substituted.** A 1,000-mile trip with three daily connections (H = 24 h).
  - At 40 mph, line time is 25.0 h. Tight standards give p = 0.15, so expected delay is 3 × 0.15 × 24 = 10.8 h, for 35.8 h in total.
  - At 30 mph, line time is 33.3 h. Robust standards give p = 0.02, so expected delay is 1.44 h, for 34.8 h in total.
  - P(at least one miss) is 38.6% against 5.9%, so the fast plan's P90 is far worse.
- **Intuition.** DR:112 (secondary): "A 30-mph train that makes every connection can outperform a 40-mph train whose freight waits 18 hours after a missed cut." The shipper sees the tail (DR:154).
- **Flip.** Frequent service (H ≤ 6 h) shrinks the miss penalty, and speed regains value.

**GB-PLAN-3. A block is worth a classification track when its volume beats the track's shadow price.**
- **Equation (units repaired r7, DR OP-15).** As a candidate screen before the required coupled replay, add a direct block A→C, bypassing yard B, when v·[c·(d_B − s) + h] > λ_A, where:
  - v is cars per day;
  - d_B is the dwell avoided at B and s the block-swap time, in hours;
  - h is the handling cost avoided per car ($/car) and c the car-hour value ($/car-h);
  - λ_A is the dual (shadow) price of one classification track at A from the blocking relaxation, in $/day per track. A typed dual keeps its primal constraint unit and the objective unit, including whether it is per track, track-hour or track-day.
  - Both sides are $/day. Equivalently, v·(d_B − s + h/c) > λ_A / c compares car-hours per day. Was: "v·(d_B − s + h/c) > λ_A", which compared car-hours per day with dollars per day; the worked numbers below were already monetary.
- **Substituted.** d_B = 20 h, s = 3 h, c = $1.37/car-h ($1,000 per car-month), h = $50 per avoided classification. The saving is 17 × $1.37 = $23.3 plus $50, or $73.3 per car. If λ_A = $2,000/day, the block pays from v ≈ 2,000 / 73.3 ≈ 27.3 cars/day. Fixture (a unit test on the card's typed dual, run with PO-PLAN-3's certificate checks): restating every money quantity in another currency, or the car-hour value per car-day, leaves the threshold at 27.3 cars/day; a mutant that compares v·(d_B − s + h/c) with λ_A in dollars puts it near 37.4 cars/day and must fail.
- **Intuition.** DR:485 (secondary): "the highest-value decision may be direct blocking around a yard rather than adding yard track." The dual turns "should we build this block" into a volume threshold an agent can test.
- **Flip.** The duals are candidate generators only (CF-08). The block is adopted only if paired kernel replay confirms it, because a new block can thin train lengths or push the origin yard to its knee.

### 16.14 Proof obligations, gates and kill criteria

| PO | Statement | Verification |
|---|---|---|
| PO-PLAN-1 (extended r2, r3, r4) | The checker flags every above-threshold planted violation and no below-threshold case, in every constraint family, including dated resource occupancy over the union of proposed occurrences and surviving commitments, per-resource continuity (each assigned engine and crew can reach its next start) and dated operating-leg rights (§16.6) | Planted corpus; brute-force agreement on small plans; the §16.7 cutover-union fixture (each plan alone passes, the union fails with both occurrence IDs), plus its r3 cases: a nonoverlapping gap too short to reposition, reported with the earliest feasible start, and two independently triggered contingencies that contend. **Rights fixture (r4; BD-0098 for the plan predicate, BD-0114 for the §15.7 grant counterpart).** On identical geometry and shipper terms, with declared synthetic instruments at M1 and PO-NET-17's evidence on the real network: tenant-operated trackage rights, host-operated haulage, an overhead permission used for a local move, and a right expiring before actual entry. The first two debit the operating carriers' crews and power; the last two cannot commit the requested move, and the finding names the leg and predicate. **FACT** (LRSF art. 2, DOF reform of 2025-07-16, read 2026-11-28): fr. III *derecho de paso* lets a concessionaire's trains "con su tripulación" run over another's track; fr. II *derecho de arrastre* has its equipment moved "con el equipo tractivo, la tripulación y en la vía férrea de otra persona concesionaria", so the Mexican swap changes the operating carrier on identical geometry. The frozen input passes through the existing pure boundary, and the solver-free closure of `frr-plan` (ID-57) is unchanged. **Parts (r7, DR A-04; CO7-I6-2 (d)).** BD-0098 proves every family above; the `ClaimSource::Reservation` family (§16.6, a product's reservations compiled to dated claims) is proved separately by BD-0386 (M5): a plan that sells more reserved capacity than the bottleneck holds is refused, and the honoured-reservation control passes |
| PO-PLAN-2 (amended r5, R5 review C item 6 and R4 fresh-eyes §1.4 #12) | The checker is independent of solver code. It imports its schema, `frr-core`, and the pure `frr_crew::check::{plan, regime_loaded}` entry points and their value types for §16.6, under §35.2's `plan` contracts (`plan` may use crew contracts and `maxplus`; ID-57). Frozen §15.13 tonnage tables enter as data by digest, never as an `frr-micro` import. Was: "`check` imports only `schema` and `frr-core`", which the §16.6 crew predicate contradicted | BD-0096 compiles that path using the existing one-way crew edge. BD-0098 rejects a planted solver import under ID-57 and a plan whose sole failure is a dated crew predicate |
| PO-PLAN-3 (amended by R1 review C item 6) | Integer min-cost-flow outputs satisfy flow balance, capacity and optimality, re-verified outside the solver from the returned edge flows: verified residual potentials on every residual arc, or no negative-cost cycle in the residual graph | Certificate check; omitted-improving-column, suboptimal-flow and car-count-versus-mm mutants must each be rejected |
| PO-PLAN-4 | Every car has at most one active trip plan. Every block has a carrying service from its origin. Every traffic selector maps to one block per yard on its path. | Property tests |
| PO-PLAN-5 | A trip-plan revision after a miss is applied strictly forward (next round or later) and records its cause | Kernel trace check |
| PO-PLAN-6 | Car-cycle accounting is exact: Σ phase durations = elapsed time per car; car-hours by custodian sum to total car-hours | Property tests |
| PO-PLAN-7 (extended r4) | Each car has exactly one custodian at every tick. Each handoff lineage transfers a car once, on the event selected by its pinned custody trigger | Kernel invariant, and the §16.9 delayed-confirmation and documentation fixture across restore |
| PO-PLAN-8 (amended by R1 review C item 5; extended by R3 review C item 4) | Adoption is strictly forward, atomic, conditional on the expected incumbent revision, and idempotent | Frontier check (PO-KERN-5). Race two future replacements of the same incumbent across snapshot and restore: exactly one may replace that revision. Include a duplicate delivery and an incompatible in-flight reservation. The §16.7 cutover-union fixture rechecks current leases at activation (R2 review C item 3). R3 review C item 4: activation commits a disposition per affected old occurrence with the new version; across restore, a queued superseded start does no work while a carried in-flight run keeps its leases (the integrated fixture runs in BD-0113). |
| PO-PLAN-9 (amended by R1 review C item 5) | Every published artifact carries a passing `CheckReceipt` for its exact body, activation and declared check inputs, on truth or on the declared belief revision | Publication refusal test. Mutate the body, the view revision, the incumbent and the activation independently; each must invalidate the receipt. Pair equal-delivery worlds with different hidden activation feasibility; actor-facing outputs stay identical until authorized disclosure. |
| PO-PLAN-10 (new r7, DR OP-03) | Every executable route carries an `EquipmentRouteCompatibility` receipt bound to the exact ordered consist and lading revision; a scalar class never admits; missing consequential evidence gives span-scoped insufficiency; any bound change (reorder, lading, rating revision, restriction) invalidates the receipt, and the kernel rechecks it at entry | The §16.6 fixture: the 40 ft and 60 ft strings on D6 §18.3's 25 m span; a 286k route label over a restrictive industry lead; reorder and lading-height invalidation; one missing rating; the ordinary-consist control; the gross-class mutant must fail. D6's PO-ASSET-10 covers the rating inputs |
| PO-PLAN-11 (new r7, DR OP-09) | The Blocking family checks a dated `BlockTrackAssignment` for every block's classification and assembly intervals against usable length, ordered access, co-present cuts, cutoffs and declared multistage or rehandle operations; the static blocks-versus-tracks bound is applied only under the named `OneBlockPerTrackConcurrent` formulation | The §17.3 fixture: four blocks on two tracks in disjoint morning and evening windows pass; overlapping windows, incompatible co-storage or excess occupied length, with no admitted rehandle or overflow, fail; a multistage solution pays its moves, consumes leads and misses a cutoff when time is short; the static-count mutant must fail the disjoint-window case |
| PO-PLAN-12 (new r7, DR OP-17; staged M4) | Every car assigned to an order has a passing `EquipmentSuitability` under admitted rules; `EligibleAfter` assignments schedule their conditioning task on a capacity-limited facility; conditioning preserves custody, service promise and history; rankings are reported over the full closed car cycle | The §16.6 suitability demonstration (immediate versus conditioned car, the tempting backhaul, the incompatible interface); the all-clean control reduces to the M1 rule; the car-type-only mutant must fail |

| Gate / kill | Threshold (TARGET) | When | Fallback |
|---|---|---|---|
| GATE-PLAN-1 | Empty distribution: `network_simplex_int` equals exact `milp` and enumeration optima on the 200 instances of `gen:plan-parity-small/v1` (§16.10 a; r5) | M1 | — (must pass) |
| GATE-PLAN-2 (split r5, R4 fresh-eyes §1.4 #13) | Benchmark parity in three parts, each filed separately. (i) Internal exact parity of the M1 engines (§16.10 a), filed by BD-0099. (ii) Internal exact parity of the decomposition solvers, filed by a WP-43 bead. (iii) External sets reported with gaps once registered (§16.10 b), filed by its own M3 bead. Was: "internal exact parity at M1; external … once registered", with all of it filed by the M1 bead BD-0099 | M1 (i) / M2 (ii) / M3 (iii) | Internal parity only, stated |
| GATE-PLAN-3 (amended by R1 review C item 6) | Within the declared time budget, a verified full-instance incumbent and a verified full-model lower bound (§16.5) reach gap ≤ 2% on registered synthetic Class I-scale blocking and locomotive instances. The relative-gap denominator and an absolute tolerance for zero-scale objectives are declared. Evaluated instances, missing witnesses and unresolved gaps are published. A restricted-master LP bound does not count. | M4 | KILL-PLAN-COLGEN |
| GATE-PLAN-4 | Shortline-1 runs a full operating plan (services, blocking, trip plans, empty distribution, power, locals) with checker receipts, end to end (B8 §4.1). r7: the receipts include the dated `BlockTrackAssignment` (PO-PLAN-11) and an `EquipmentRouteCompatibility` receipt per executable route (PO-PLAN-10) on Shortline-1's authored ratings, clearance profiles and `fx-flat-1` dated block windows (D4 §14.4, CO7-I2-3 (f)) | M1 | No M1 exit |
| GATE-PLAN-5 (amended by R1 review C item 14) | T-PLAN-1 part 2 passes the registered feasibility, shortlist-regret and matched-budget comparison (§16.11). Rank correlation (TARGET ≥ 0.6) and top-plan agreement are reported as diagnostics. Kernel replay ranks the finalists. | M2 | KILL-PLAN-STATIC |
| GATE-PLAN-6 (new r7, DR OP-17) | On a sealed synthetic family with conditioning facilities and suitability rules, the joint plan (loaded routing, empty repositioning, conditioning and order fulfilment) lowers expected closed-cycle cost or unfilled orders against the car-type-only plan by a declared margin (TARGET ≥ 5%) on paired CRN worlds, with PO-PLAN-12 green and the kernel replay ranking the finalists | M5 | KILL-PLAN-SUIT |
| KILL-PLAN-SUIT (new r7) | The joint suitability and conditioning optimization fails GATE-PLAN-6 on two independent families | M6 | Keep the `EquipmentSuitability` witness and conditioning transition as checks; empty distribution stays car-type matching with suitability as a filter |
| KILL-PLAN-COLGEN | Decomposition fails GATE-PLAN-3 | M4 | Regional decomposition with published gaps; MPS lab oracle for parity only |
| KILL-PLAN-STATIC | Static plan objectives fail GATE-PLAN-5 in a scope | M2 | Unattended static pruning is disabled in that scope; static objectives generate candidates only; kernel evaluation mandatory for ranking |

### 16.15 OPEN items

| OPEN | Question | Owner | Decision rule | Default |
|---|---|---|---|---|
| OPEN-PLAN-1 (narrowed by MF-9) | Which of the named INFORMS RAS sets (2019 TBSP, 2014 hump block-to-track, 2024 flat-yard switching; §16.10 b) may be used and redistributed, and on what task terms? | Trip Plan + Waybill | Register exact inputs, scoring, constraints, comparators and the rights decision, with a [V]/[V-S] tag, before any parity claim | Leads only; internal exact parity |
| OPEN-PLAN-2 | Lift or depend on `fmine-lp` and `fmine-optimize` | §34 Suite consumption | One-package-id and path-dependency rules | Lift with provenance header |
| OPEN-PLAN-3 (narrowed by R1 review C item 11; codified text read in round 2) | Public evidence of carrier trip-plan compliance definitions beyond EP 787 | Yard Check | EP 787 definitions and the codified §§1251.1–1251.2 text are now read (91 FR 25141; §17.8); remaining at this scope: carrier service-window methods and filing vintages | Plan-defined KPI, labeled; EP 787 OETA/ISP projection for US Class I |
| OPEN-PLAN-4 | Locomotive inspection and fueling rules as plan constraints | Rule Book | eCFR 49 CFR 229 (OPEN-KERN-10) | Scenario parameters |
| OPEN-PLAN-5 | May agents call external solvers in real mode? | Owner | Not before an ADR; parity lab only | No |

## 17. Hump: yards and terminals (`frr-yard`)

Sources:
- B2 §9.10 (yard and terminal model), RA-5, T-KERN-5 and OPEN-8;
- B3 yard and local desks (`yard.inbound/1`, `yard.pull/1`, `local.service_request/1`);
- B4 P7 and EV-011 (named-yard dwell);
- R5:190-199 (EP 724, EP 787, AgTransport mirrors);
- deep research Sections 6-8 (DR:106, 129, 146-156) and the case studies (DR:480, 485).

Most of a car's elapsed time is spent in terminals and at customers, not moving. FACT[U] (DR:106; secondary synthesis): "Actual moving time may be only a fraction of elapsed time; much of the shipment cycle is terminal dwell, connection waiting and customer dwell." Hump models where that time goes, what limits it, and how yard decisions couple back to the main line.

### 17.1 Doctrine

- **Yards are kernel entities with their own events (DESIGN).**
  - `frr-yard` runs inside the kernel's `Yard` phase (phase 5, §15.4.2), on kernel-owned cars, tracks and clocks.
  - Yard tracks are authority resources under yard limits (§15.6). A yard that cannot receive a train therefore holds that train on the main through the same legal-set machinery as any other conflict.
- **Queueing view always, combinatorial view where needed, track-level moves last (DESIGN; B2 §9.10, RA-5).** T-KERN-5 decides whether queue-only yards reproduce named-yard dwell. The combinatorial sub-model (block-to-track assignment, multi-stage sorting) is added before any switching-move micro model (KILL-YARD-MICRO).
- **Classical OR plans the yard; agents choose among checked plans (FACT[U], E072; DR:443).** The yard desk proposes. `frr-plan::check` and the yard's own capacity checks accept or refuse (§16.6).
- **Dwell is decomposed exactly, and the decomposition is the diagnostic (DESIGN).** Every car-visit's dwell is a sum of stage durations. *Structural* waiting, caused by departure frequency, is reported separately from *excess* waiting: missed connections, holds and overflow.
- **KPIs are diagnostics, never objectives (B3:619, EV-014).** Yard dwell is the textbook gamed KPI (DR:154), so it is always reported with its gaming companions (§17.8).

### 17.2 Verdicts and anchors

| Item | State | Anchor |
|---|---|---|
| Yards as station networks with car-level entities; hump and flat as one `SortStage` trait | **DESIGN (B2 §9.10, inside CP H-003)** | B2:919-947; B8 §1.1 |
| Queue-only adequacy | **HYPOTHESIS**, decided by T-KERN-5 | B2 RA-5 |
| Yard capacity, bowl tracks and hump rates are not public | **FACT** | E092; R5:370 |
| EP 724 reports weekly terminal dwell for about 70 named yards; CP and KCS series end 2025-05-02 | **FACT** | B4:277 (P7); B4:353 (EV-011); R5:192. The end date is B4's direct measurement on the AgTransport mirror (ID-37). |
| The STB change log records CPKC's switch to one integrated report replacing the separate CP and KCS data (2025-05-15) and a restatement of combined weekly reports to a Saturday-through-Friday reporting week (2025-05-29) | **FACT** | STB rail service data page, change log (read 2026-11-27). The series end and the corporate merger are distinct facts (§17.9). |
| EP 724 consolidated workbook ends after 2026-12-31 and moves to the STB Open Data Portal | **FACT** | E086; STB rail service data page (read 2026-11-27) |
| EP 787 (Updating Class I Rail Carrier Reporting Requirements) adds Original Estimated Time of Arrival (OETA) and Industry Spot and Pull (ISP) reporting for Class I carriers, in 49 CFR Part 1251 (and Part 1241); effective 2026-06-07, initial reporting 2026-07-08 | **FACT** | STB final rule, Docket EP 787, 91 FR 25141-25154 (2026-05-08), preamble read 2026-11-27; R5:194. Resolves ID-32 by direct docket citation (OPEN-YARD-3). Round 2 read the codified §§1251.1-1251.2 text in the govinfo HTML of the final rule (quoted in segments; §17.8). The eCFR rendering was not compared. |
| Flat-yard switching and hump block-to-track benchmark leads: INFORMS RAS 2024 "Optimize Switching in a Flat Rail Yard" and 2014 hump yard block-to-track assignment | **FACT** (archive listing); use terms **OPEN** | INFORMS RAS problem repository (read 2026-11-27); MF-9; §16.10 (b); OPEN-PLAN-1 |
| NTAD Rail Yards: 2,679 polylines (geometry only) | **FACT** | E081 |

### 17.3 Data model

```rust
// frr-yard (imports frr-core only; §15.3)
pub struct YardSpec {
    pub id: YardId, pub kind: YardKind /* Hump | Flat | Intermodal (lift model, §22) | Interchange */,
    pub complex: TerminalComplexId,      // KPI support: every track in the terminal, including staging (§17.8)
    pub receiving: Vec<TrackSpec>, pub bowl: Vec<TrackSpec>, pub departure: Vec<TrackSpec>,
    pub interchange: Vec<TrackSpec>, pub staging: Vec<TrackSpec>, pub rip: Vec<TrackSpec>,   // bad-order repair
    pub sort: SortSpec, pub servers: Vec<ServerPool>, pub leads: Vec<LeadSpec>,
    pub plan: BlockToTrackPlanRef,       // versioned; from the combinatorial sub-model or a declared rule
    pub basis: YardDataBasis,            // where the parameters came from (round 1 typed this `EvidenceColour`)
    pub colour: EvidenceColour,          // Gauge's colour type (§7.2: Verified | Validated | Estimated | Unrated)
}
pub enum YardDataBasis { Synthetic, Digitized /* imagery and NTAD geometry, §17.9 */, Partner }
pub struct TerminalComplexId(u32);       // scenario-local; minted by Hump at yard load; groups every track of one terminal
pub struct TrackSpec { pub id: TrackId, pub role: TrackRole, pub clear_mm: u64, pub unit: UnitId /* authority unit, yard limits */,
                       pub access: Vec<(TrackEnd, LeadId)> /* r4: declared access ends; one entry for a stub track */ }
pub enum TrackEnd { A, B } // scenario-local orientation. TrackState.cars is ordered from A to B.
pub struct CutAccess { pub track: TrackId, pub end: TrackEnd, pub cut: CutId,
                       pub expected_order: Blake3 } // selected end and exact ordered car membership (r4)
pub enum TrackRole { Receiving, Bowl, Departure, Interchange, Staging, Rip, RunThrough, Lead, Industry }
pub enum SortSpec {
    Hump { per_car: IntQuantileTable /* ms per car pushed */, push_engines: u8, trim_leads: u8 },
    Flat { leads: u8, per_cut: CutTimeTable /* ms as f(cars, cuts), integer table */ },
}
pub struct CutTimeTable { pub cars: Vec<u16>, pub cuts: Vec<u16>,          // axis break points, ascending
                          pub cells: Vec<IntQuantileTable>,                  // row-major over (cars, cuts); floor lookup
                          pub digest: Blake3 }
pub struct ServerPool { pub role: ServerRole, pub count_by_shift: [u8; 3], pub service: IntQuantileTable }
pub enum ServerRole { InboundInspect, AirTest, Trim, Rip }
pub struct LeadSpec { pub id: LeadId, pub serves: Vec<TrackId>, pub conflicts: Vec<LeadId> }  // DR:129 "lead capacity"
// r7 (DR OP-09): the plan is a dated assignment. Was: `assign: Vec<(BlockId, TrackId)>`, one track per block for all
// time, which made "blocks ≤ tracks" look necessary. A track may hold different blocks in disjoint windows, and a
// declared multistage or rehandle step may reuse it within a window, paying its moves. `BlockTrackAssignment`,
// `AssignmentPurpose` and `TrackFormulation` are frr-core::service values (home registered in D9 §35.1 by I6, r7), so
// `frr-plan::check` reads them for the §16.6 Blocking family without importing `frr-yard`.
pub struct BlockToTrackPlan { pub version: u32, pub assign: Vec<BlockTrackAssignment>, pub overflow: OverflowRule /* Rehump | MultiStage | Hold */,
                              pub formulation: TrackFormulation }
pub struct BlockTrackAssignment { pub block: BlockId, pub track: TrackId, pub from: Tick, pub to: Tick /* half-open */,
                                  pub purpose: AssignmentPurpose, pub access: TrackEnd /* the end its pulls use (ordered access) */,
                                  pub lead: LeadId, pub cutoff: Option<Tick> /* the carrying departure's cutoff it serves */ }
pub enum AssignmentPurpose { Classify, Assemble, Stage { pass: u8 } /* multistage sort pass */, Rehandle { moves: u16 } }
pub enum TrackFormulation { Dated, OneBlockPerTrackConcurrent /* named restricted formulation: concurrent blocks ≤ tracks */ }

// frr-yard runtime state. The kernel stores it in Arena<frr_yard::YardState> and snapshots it with the world.
pub struct YardState {
    pub spec: YardId, pub spec_version: u32, pub plan: BlockToTrackPlanRef,
    pub tracks: Vec<TrackState>,                     // one per TrackSpec, in spec order
    pub queues: Vec<(Stage, VecDeque<QueueItem>)>,   // FIFO per stage awaiting a server or lead
    pub servers: Vec<ServerState>,                   // one per ServerPool
    pub jobs: Vec<YardJobState>,                     // one per active YardJob (§17.6)
    pub visit_ordinals: BTreeMap<EntityKey, u32>,    // endogenous draw ordinals (§15.10); snapshotted
}
pub struct TrackState { pub track: TrackId, pub cars: Vec<EntityKey> /* in track order */, pub used_mm: u64,
                        pub reserved_by: Option<GrantId> /* §15.7 reservation */ }
// r7 (DR OP-04, OP-07): frr-yard imports frr-core only, so it stores no kernel witness. The kernel derives each cut's
// §15.5 `OccupiedInterval` from `cars` in A-to-B order and their lengths (bounds widened by any position uncertainty),
// and keeps each standing cut's §15.7 `SecurementProof` in kernel state keyed by the cut and its consist revision.
pub enum QueueItem { Train(EntityKey), Cut(CutId) }
pub struct ServerState { pub pool: u8, pub shift: u8, pub busy_until: SmallVec<[Tick; 8]> }
pub struct YardJobState { pub job: JobId, pub revision: u32, pub batch: Option<SubcutBatch> /* §17.4 */,
                          pub claims: SmallVec<[GrantId; 4]> /* claims this job still owns */ }
pub struct CutId(pub EntityKey);         // a cut is a kernel-minted entity of kind `Cut` (registries/entity_kinds.toml)
```

- **Service times are `IntQuantileTable`s (§15.10).** They are sampled with endogenous visit-ordinal draws, so they are D0 and CRN-paired across forks.
- **Shift structure (`count_by_shift`) is rule data.** It is part of the yard's operating plan and can be changed by a logged yard action.
- **Evidence (DESIGN; fresh-eyes WP-19 #7, fix 3).** Round 1 typed `YardSpec.evidence` as `EvidenceColour` with the variants Synthetic, Estimated (digitized) and Partner, which collided with Gauge's `EvidenceColour` (§7.2: Verified, Validated, Estimated, Unrated). The parameter origin is now `YardDataBasis`, and the yard carries Gauge's colour separately. A digitized yard is typically `Estimated`; a synthetic yard keeps `Synthetic` origin under Gauge's evidence classes (NL-9).
- **Fixture yards (DESIGN; parameters illustrative; fresh-eyes WP-19 #9).** GATE-YARD-1 names two yards, both owned by Hump as checked-in `YardSpec` fixtures with `YardDataBasis::Synthetic`:
  - `fx-flat-1`, the Shortline-1 yard: a flat yard with 2 receiving tracks, 6 classification tracks, 2 departure tracks, 1 interchange track, 1 rip track and one switching lead, worked by one yard job per shift. §14 binds it into the Shortline-1 world; until §14 publishes its own yard spec, this fixture is the one used. The world card pins the yard spec digest, and a world's initial yard occupation enters through D4 §14.3's sealed `OperatingSetup` tables, decoded into `frr-yard` types at load (r6, CO6-I2-3 (a)).
  - `fx-hump-1`, the synthetic hump yard: 8 receiving tracks (c = 8, as in GB-YARD-2), 32 bowl tracks, 6 departure tracks, one hump lead with 2 push engines, 2 trim leads, an inbound-inspection pool of 3 and an air-test pool of 2 per shift, with synthetic service tables.
- **Dated block-to-track assignment (DESIGN; r7, DR OP-09).** The yard's plan assigns each block's classification and assembly intervals to compatible tracks and leads (`BlockTrackAssignment`). A track can carry different blocks in disjoint windows; within a window, cuts of different blocks share a track only under a declared co-storage rule and ordered access (§17.4). Multistage sorting and rehandling are explicit `Stage` and `Rehandle` assignments that consume lead time, engine and crew work and can make a cutoff infeasible. The §16.6 checker verifies the assignment (PO-PLAN-11), and the kernel executes it, with any unplanned overflow recorded under `OverflowRule` and PO-YARD-4's cause. `OneBlockPerTrackConcurrent` is a named restricted formulation for solvers that want the static bound; it is never the checker's necessary condition.
  - **Counterexample (OP-09).** Two classification tracks build four blocks: blocks 1 and 2 on tracks T1 and T2 from 04:00 to 10:00 for the 10:30 departure, and blocks 3 and 4 on the same tracks from 12:00 to 18:00 for the 18:30 departure. "Blocks ≤ tracks" (4 > 2) refuses it, though every interval is feasible. **Fixture FX-KERN-16 (PO-PLAN-11; the review's counterexample-suite case 9).** That case passes; the same blocks with overlapping windows, with incompatible co-storage, or with occupied length beyond the tracks, and no admitted rehandle or overflow, fail; a multistage alternative pays its moves, consumes the lead and misses the 10:30 cutoff when the second pass cannot finish. Green control: four blocks on four tracks in one window pass under both formulations. Mutant: the static count applied as a necessary condition must fail the disjoint-window case.

### 17.4 Yard events and the `Yard` phase

```rust
pub enum YardEvent {
    InboundOffered { train: EntityKey },                     // DP for yard.inbound/1 if a report delivers it
    ReceivingAssigned { train: EntityKey, track: TrackId },
    ReceivingFull { train: EntityKey },                      // no grant into the yard: train holds where it stands
    InspectDone { train: EntityKey, done: JobToken },
    SortStart { cut: CutId }, SortDone { cut: CutId, done: JobToken, placed: SmallVec<[(EntityKey, TrackId); 128]> },
    SubcutDone { cut: CutId, done: JobToken, placed: SmallVec<[(EntityKey, TrackId); 32]> },   // R2 review C item 4
    TrackFull { track: TrackId }, Overflow { car: EntityKey, to: TrackId, rule: OverflowRule },
    PullStart { from: SmallVec<[CutAccess; 8]>, to: TrackId, enter: TrackEnd },   // r4; was `from: SmallVec<[TrackId; 8]>`
    AssembleDone { outbound: ServiceRun, done: JobToken },
    BoardingClosed { outbound: ServiceRun, stop: u16, block: BlockId },   // r6 (R6 review C item 2): the committed cutoff close (§17.5)
    AirTestDone { outbound: ServiceRun, done: JobToken, tested: ConsistRevision, result: BrakeTestReceiptRef },   // R2 review C item 5
    TrainReady { outbound: ServiceRun, checked: ConsistRevision, release: BrakeReadinessRef },
    LocalDepart { job: JobId, plan: LocalWorkPlanRef /* r7 (DR OP-05): its checked ManeuverWitness, §17.6 */ },
    Spot { car: EntityKey, customer: ShipperSiteId, done: JobToken, step: u16 /* r7: the ManeuverWitness step it completes */ },
    Pull { car: EntityKey, customer: ShipperSiteId, done: JobToken, step: u16 /* r7 */ },
    PlacementNoticeIssued { notice: PlacementNoticeId },     // constructive placement (§16.8); no physical move
    // Interchange: one event per §16.9 transition, each with the D7 §22.9 keys (round-2 fresh-eyes Flow A #7, #8).
    InterchangeOffered { cut: CutId, to: RailroadId, attempt: HandoffAttemptId, lineages: SmallVec<[HandoffLineageId; 32]> },
    InterchangeAcknowledged { attempt: HandoffAttemptId, reservation: Option<GrantId>, cutoff: Tick },
    InterchangeRefused { attempt: HandoffAttemptId, cause: HandoffRefusal },
    InterchangeExpired { attempt: HandoffAttemptId },
    InterchangeDelivered { cut: CutId, to: RailroadId, attempt: HandoffAttemptId },
    InterchangeReceived { cut: CutId, from: RailroadId, attempt: HandoffAttemptId },
    InterchangeDocumentation { attempt: HandoffAttemptId, car: EntityKey,
                               lineage: HandoffLineageId, evidence: EvidenceRef },   // r5, R5 review C item 7
}
// Round 1 had `AirTestDone { outbound }`, `TrainReady { outbound }` and `Spot { car, customer, kind: PlacementKind }`.
// A spot is now always physical, and a constructive placement is a separate notice (R2 review C item 6).
// Was (round 2): only `SubcutDone` carried a job revision (`job_rev`), and only `InterchangeOffered` an attempt key.

// R3 review C item 5: every delayed completion, including the single-batch fast path, carries one token.
pub struct JobToken { pub job: JobId, pub revision: u32, pub step: u16 }

// Leaf step contract (§15.3). frr-yard never sees EventView or EventTxn. YardInputs is read-only; the kernel owns every
// resource mutation and the clock (R3 review C item 5).
pub trait YardInputs {
    fn car(&self, k: EntityKey) -> Option<CarFacts>;
    fn train_consist(&self, run: ServiceRun) -> Option<ConsistRevision>;
    fn receiving_grant(&self, train: EntityKey, track: TrackId) -> Option<GrantId>;   // the named reservation of §15.7 check 4
}
pub struct CarFacts { pub length_mm: u64, pub gross_kg: u64, pub block: Option<BlockId>,
                      pub mechanical: MechanicalDisposition /* §16.8; was `bad_order: bool` (r5, CO4-I5-4 (a)) */,
                      pub customs: Option<CustomsHoldId> /* §16.9: a held car is not pulled or delivered across the crossing */ }
pub struct YardOutputs { pub state: YardStateDelta /* typed writes to this yard's own state */,
                         pub cars: SmallVec<[(EntityKey, CarMove); 16]>,       // physical moves the kernel applies
                         pub schedule: SmallVec<[(Tick, Phase, EntityKey, YardEvent); 4]>, pub obs: SmallVec<[YardObs; 2]> }
pub enum CarMove { ToTrack(TrackId), ToTrain(EntityKey), ToCustomer(ShipperSiteId), ToInterchange(RailroadId) }
pub fn step(state: &YardState, input: &dyn YardInputs, at: EventKey /* the executing key */, ev: &YardEvent,
            out: &mut YardOutputs) -> Result<(), YardFault>;
// YardStateDelta is a typed write list over YardState's own fields, and YardObs is a yard observation record that the
// adapter turns into an ObsRecord (§15.8); both are frr-yard types.
pub enum YardFault { UnknownTrack(TrackId), OverCapacity { track: TrackId, by_mm: u64 },
                     MissingReservation { train: EntityKey },   // RC-5xx for a current assignment with an invalid reservation
                     UnissuedToken { token: JobToken } }        // a completion token that was never issued: an integrity fault
// Was (round 2): `step(state, cars: &dyn CarView, ev, out)`, with `CarView { car, train_consist(t: EntityKey) }` and a
// `StaleJob { job, rev }` fault. A superseded completion is now a legitimate private disposition, not a fault (below):
// an outage can supersede an already queued completion.
// Supporting declarations (DESIGN sketches; r5, CO4-I6-3 type lint).
pub enum YardKind { Hump, Flat, Intermodal, Interchange }
pub enum OverflowRule { Rehump, MultiStage, Hold }
pub enum JobKind { Hump, Trim, Switch, Industry, Transfer }
pub struct YardStateDelta { pub writes: SmallVec<[YardWrite; 8]> }
pub enum YardWrite { Track { track: TrackId, cars: u16, used_mm: u64 }, Job { job: JobId, token: Option<JobToken> },
                     Queue { stage: Stage, len: u32 } }
```

**Phase-5 scope (DESIGN; fresh-eyes WP-19 #4 and fix 10).** Every event above is in scope for `frr-yard` at phase 5 and for its build beads. Grouped by job:
- **Arrive:** `InboundOffered`, `ReceivingAssigned`, `ReceivingFull`.
- **Inspect:** `InspectDone`, with `ServerRole::InboundInspect`.
- **Classify:** `SortStart`, `SubcutDone`, `SortDone`, `TrackFull`, `Overflow`, with trim on `ServerRole::Trim`.
- **Pull and assemble:** `BoardingClosed`, `PullStart`, `AssembleDone` (`BoardingClosed` r6, R6 review C item 2).
- **Brake test and depart:** `AirTestDone`, `TrainReady`, with `ServerRole::AirTest` and the brake-readiness record below.
- **Local service:** `LocalDepart`, `Spot`, `Pull`, `PlacementNoticeIssued`.
- **Interchange:** `InterchangeOffered`, `InterchangeAcknowledged`, `InterchangeRefused`, `InterchangeExpired`, `InterchangeDelivered`, `InterchangeReceived` and `InterchangeDocumentation` (acknowledgement, refusal and expiry added in round 3, so each §16.9 transition is a committed event; documentation added r5, R5 review C item 7). Documentation records qualifying evidence for the §16.9 join without changing physical occupancy or advancing the workflow by itself. A held car's `CarFacts.customs` blocks its pull or delivery across a crossing until the §16.9 release (r5).
- **Canadian interswitching (R3 carry-over CO3-5; FACT, Railway Interswitching Regulations, SOR/88-41 ss. 2–6, Justice Laws text current to 2026-11-12, read 2026-11-28).** A "terminal carrier" is the railway company that interswitches traffic to or from a siding (s. 2). It must give interswitched traffic "a level of service equal to the level of service accorded the terminal carrier's line haul traffic" (s. 4). The company for which it interswitches delivers an empty car to the terminal carrier at the interchange for loading at a siding (s. 5), and "no charge shall be made by a terminal carrier" for delivering that empty from the interchange to a siding for loading, or for returning an empty to the interchange after unloading (s. 6). The distance zones are in s. 7, not ss. 2–6. **DESIGN.** Hump keeps the interswitched cars in its own inventory and performs the work (the interchange, switching and local events above), and records each interswitched move, loaded and empty legs alike, as yard work under the same service-level accounting as its line-haul traffic. Rule Book supplies the applicability receipt, Tariff selects the charge per movement, and the settlement verifier checks the s. 6 zero-charge reason while keeping the empty leg's activity (D7 §§22–23, §26). An empty leg that is free under s. 6 is still a recorded move with its labour and track time.

The round-1 bead summary "arrive, inspect, classify, pull, depart" omits assembly, brake test, local service and interchange delivery. All of them are phase-5 work (§15.4.2).

**Event granularity (DESIGN; amended by R2 review C item 4).**
- Round 1 rule: events are per train, cut or job, never per car. Humping a 100-car train is one `SortStart` and one `SortDone`; the handler computes the per-car push sequence and track assignments internally. This keeps yard events inside A-KERN-1's budget; per-car events would multiply terminal events by about the average cut size.
- **Why that is not enough.** One completion event cannot make cars available on different sides of a departure cutoff. If a car sorts at 09:55, its cutoff is 10:00 and the last car of the cut sorts at 10:05, stamping every car at 10:05 fabricates a miss. Backdating the first car's trace row looks better in the KPI while the simulated resource was still unavailable at 10:00. Either error can reverse a choice between retiming a departure, adding sort capacity and protecting a connection, and TA-4's queue test passes all three implementations.
- **Rule.** Events stay per train, cut or job by default. The handler compiles the push or switching sequence into coalescible **subcuts** (`SubcutBatch`) and commits a subcut (`SubcutDone`) at the first modeled point where its completion can change track availability, outbound eligibility, labor, a scheduled interruption, an applied restriction or another committed outcome. Batching spans only intervals in which nobody can act on an intermediate result. Only committed cars can be pulled or reassigned.
- `CarTransition` records carry the committing key and the exact modeled times (§16.8). That record is a trace row, not an event. Planned offsets inside a batch are diagnostics until the corresponding state change commits.
- **Completion tokens (R3 review C item 5).** Every delayed job completion, including the single-batch fast path, carries `JobToken { job, revision, step }`. A recorded superseded revision or an already committed step yields an empty delta and a private disposition. A never-issued token is an integrity fault (`YardFault::UnissuedToken`). The interrupt transaction releases only its own unoccupied claims. Only a current completion can move cars, consume a grant or credit work. Was (round 2): "A stale completion after an interruption checks the job revision (`job_rev`), preserves completed work and releases only the claims still owned by that job", with `StaleJob` an integrity fault.
- **BD-0101 fixture (R3 review C item 5).** Supply a valid named grant, no grant and a mismatched grant through the same `YardInputs` adapter Train Sheet uses. The full kernel fixture interrupts a cut, issues a replacement and delivers the old completion after restore: the old event must produce zero moves, releases and work credits.
- **Fast path.** A single `SortStart`/`SortDone` remains the path when intermediate completion is immaterial. Finer events are admitted on the affected operation when the equivalence witness fails. Total work per car and per simulated day is metered in T-KERN-1b. The same batch-transition contract applies to local spot and pull jobs, and a single `Spot` or `Pull` can represent a one-car job.
- **HYPOTHESIS.** This batching preserves decisions on the admitted yard class. The check compares against an independently stepped per-car reference fixture under TA-1D-style decision tests, with a named denominator and output equivalence in T-KERN-1b. TA-4 stays the check of the queue law. (Round 1 HYPOTHESIS: per-cut timing loses no decision-relevant detail at the T1 tier, checked by TA-4 and TA-1D-style tests; A-YARD-3.)

```rust
pub struct SubcutBatch { pub cut: CutId, pub token: JobToken /* was `job_rev: u32` */, pub next: u16 /* index of the next uncommitted car */,
                         pub commit_points: SmallVec<[(u16, Tick); 8]> /* car index and modeled time of each materialized commit */ }
```

**Phase placement (DESIGN).**
- Yard work runs at phase 5, after `Grant` (4) and before `Crew` (6) in the same tick.
- **Reserve before grant (DESIGN; R1 review C item 3).** Round 0 granted a train into the receiving yard at t and assigned its receiving track afterwards, in the `Yard` phase of the same tick. Two inbound requests could then both look legal against a view with one remaining track. Now, before a receiving grant commits, §15's reservation transaction (§15.7, grant check 4) reserves a **named** receiving track with sufficient usable length and the associated approach resources. The `Yard` phase consumes that reservation and records the assignment (`ReceivingAssigned`).
- An unserved inbound keeps its current approach occupancy and is held on the main, with an auditable hold cause delivered in reports (for example, "receiving track short by *n* mm" or "awaiting scheduled clearance"). The same rule covers pull and assembly destinations.
- **Ordered cut access (DESIGN; r4).** In the combinatorial yard, a pull must remove a contiguous prefix from A or suffix from B through an admitted lead (`TrackSpec.access`). Validate the ordered members (`CutAccess.expected_order`) and the destination insertion end (`PullStart.enter`) in the same transaction as the existing claims. A buried cut requires an explicit blocking-cut move to a feasible destination and a later pull. Charge the actual added moves and preserve their effects on availability and space. Recheck the expected order when the operation begins, so a delayed job cannot reuse a stale view of the track. Report the blocking cut or lead on the yard report clock. Why: without it a pull passes the length and reservation checks while extracting cars buried behind another cut on a single-ended track, which promises a connection that needs a real rehandle, hides switching work from Paymaster and overstates extra departures against switching capacity. This is a cut-level order check proportional to the cut moved, not a switching-move simulator, so KILL-YARD-MICRO still holds; existing subcut commits still handle changes in resource availability. Layout and trim-end background: FRA, *Railroad Classification Yard Technology Manual, Vol. I: Yard Design Methods* (FRA/ORD-81/20.I, 1981; [rosap 32572](https://rosap.ntl.bts.gov/view/dot/32572); landing page checked, body not read).
- A queue-only yard can still produce aggregate diagnostics. An executable plan that depends on access or rehandling requires the ordered witness, or carries a scoped insufficiency until that yard class supports the witness.
- **Access fixture (r4; BD-0101, BD-0114).** Place cuts X and Y in that order from the sole accessible end (the review's cuts A and B, renamed so they cannot be read as track ends). Pulling Y fails even with enough destination length. Moving X to available staging makes Y eligible and records the extra work. With a declared opposite lead and its own claim, Y is directly accessible from the other end. BD-0114 repeats the first case across restore with a changed track order and checks that a stale access witness cannot consume a current reservation.
- **PO-YARD-2 fixture.** Two simultaneous inbound requests for one track, a free but too-short alternative, and a scheduled independent clearance. Check exactly one successful grant, the exact held length and an auditable hold cause. A mutation that assigns after the grant must fail the fixture (FX-KERN-8 is the kernel-side twin).
  - **Where it runs (fresh-eyes WP-19 #3; amended by R3 review C item 5).** The grant belongs to the kernel (§15.7), which is built after `frr-yard`. The yard half (consume a named reservation, record `ReceivingAssigned`, hold an unserved inbound with its cause) runs in `frr-yard`'s own tests against a stub `YardInputs` whose `receiving_grant` returns a pre-made reservation. The full race runs once the kernel exists, alongside FX-KERN-8. (Was: "a stub reservation interface that hands `step` a pre-made reservation", which `CarView` could not carry.)
  - **Extension (R2 review C item 4).** Two cars in one cut become separately eligible on opposite sides of a booked cutoff. The first connects where pull resources are available, and the second misses. Insert a lead outage between them, then restore mid-cut, and compare availability, held occupancy, connection history and paid work. An all-at-cut-end mutation and a backdated-trace-only mutation must both fail. Round 1's reserve-before-grant rule governs acquisition; the subcut rule governs when the reserved movement actually changes the world.
- **Brake readiness (DESIGN; R2 review C item 5).** `AirTestDone { outbound }` alone says only that a job completed. It cannot show that the evidence still covers the train after a block swap, a change of motive power, time off air or an interchange, and those changes alter test or documentation obligations that can make inspection labor or yard time the binding resource. So:
  - Hump schedules the inspection resources and records the test kind, performed scope, result, qualified role, location, event key and evidence (`BrakeTestRecord`). Train Sheet owns consist revisions, brake-pipe connection and off-air history (`ConsistRevision`). Rule Book (§26) resolves the requirements and any permissible carryover at the simulated departure.
  - **En-route coverage (DESIGN; r5, R5 review C item 3).** A readiness receipt (`BrakeReadiness`) references the current consist revision and pinned rule, plus the applicable obligations and their discharge evidence. For distance-based obligations Train Sheet keeps traveled distance from each car's qualifying test, using a shared block record only where the evidence covers the whole block. At departure, consist change and movement entry, resolve the next binding time, distance or operation predicate. Check the planned or granted path through the next eligible test stop, including its location, qualified labor and test capacity (§16.6, §15.7). A new consist revision does not restart a surviving car's distance clock. An unevidenced exception or unavailable test stop yields the scoped shortfall below. Was (r4): "the discharged portion of each … recomputed after any relevant consist change and rechecked at movement entry", with no contract for the distance a test history covers.
  - On a shortfall the options are: delay for an eligible test, re-test, handle a failed car through the §18 recovery path (rework or set-out through Hump and Section Gang, keeping the remaining valid evidence where the pinned rule allows), or apply a separately admitted exception the pinned rule permits. Tested blocks, subsequent hookups and transfers stay distinct evidence. An unknown rule branch produces a support gap. The M1 synthetic profile exercises the same state machine with declared synthetic durations. Timetable keeps the braking physics (§15.13).
  - **FACT (initial rule sources, read 2026-11-27).** US: 49 CFR §232.205 (Class I, initial terminal inspection; triggers include original assembly, consist changes other than listed exceptions, more than 24 hours off air, and receipt in interchange with a consist change), §232.209 (Class II, intermediate inspection, when cars without a valid Class I test or off air for more than 24 hours are added) and §232.211 (Class III, trainline continuity inspection, at changes in train configuration). Canada: Transport Canada Railway Freight and Passenger Train Brake Inspection and Safety Rules, Part II, §11 General, §12 No. 1 Brake Test, §13 No. 1A Brake Test, §14 Brake Effectiveness Test and §15 Continuity Test (Part II continues to §21). Section 12.9 says a No. 1 brake test "is not required at an interchange point and/or when entering Canada" provided the locomotive engineer "has access to records" showing a qualifying test, which includes acceptance of an initial terminal test by mechanical personnel in the United States. Mexico: NOM-005-ARTF-2023 §2.5 (Clase I, terminal inicial), §2.6 (Clase IA, at 1,600 km), §2.7 (Clase II, revisión intermedia) and §2.8 (Clase III, continuidad de la línea de tren). These provide jurisdiction-specific test branches. §26 registers each branch and its exceptions.
  - **FACT (en-route branches; r5, R5 review C item 3; regulations read 2026-11-28).** US §232.207 uses a 1,000-mile limit from the last qualifying Class I or IA test for any car, subject to §232.213, and the most restrictive car or block in the train determines where the next test is due. Mexican NOM-005 §§2.6, 2.9 and 2.10 distinguish the 1,600 km Class IA branch, the designated long-haul branch with a 2,400 km limit and formation and inspection requirements, and the transfer branch through 32 km. Canadian Part II §§13.1–13.2 ties No. 1A to specified makeups, en-route lifts and filed local transfers, with prior-test and brake-status conditions for lifted blocks. D7 §26.9's brake-test row pins these branches and their supporting evidence separately, each branch and exception its own clause row (BD-0309); `BrakeReadiness.obligations` cite those rows, and BD-0111 (← BD-0309) runs the en-route fixture below on them (r6, CO5-I4-7 (c), CO5-I6-3 (e); was "Rule Book pins … (I4 hand-off)", now applied by I4). [49 CFR Part 232](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol4/xhtml/CFR-2025-title49-vol4-part232.html) · [TC Part II](https://tc.canada.ca/en/rail-transportation/rules/2022-2023/railway-freight-passenger-train-brake-inspection-safety-rules/part-ii-brake-test-requirements-0) · [NOM-005-ARTF-2023](https://sidof.segob.gob.mx/notas/docFuente/5711432)
  - **DESIGN (fixture).** Complete a test, then change the consist before departure. An intact eligible block with admissible history satisfies the applicable inherited part. Reorder the block, or remove its supporting evidence, and the correct new test is required. A stale completion or a generic `AirTestDone` boolean must fail. Add Canada-entry cases with and without records accessible to the engineer, and a separately pinned Mexican intermediate-test case. **r5 additions:** add a car with an older qualifying test to an otherwise ready consist; the proposed route may reach a staffed test stop at the applicable limit and may not first reach it beyond the limit. Replay a restore after pickup. Exercise Mexican designated and undesignated long-haul cases at the same distance and Canadian lifts with and without the qualifying brake-status evidence. A single train-wide test timestamp and an exception inferred from route length must each fail. The M1 fixture stays synthetic; a jurisdictional branch is claimed only with its rule-specific fixture.
  - **DESIGN (receipts).** The existing §28.3 `rule.*` brake-test requirement (it cites 49 CFR 232 as [U]; §28 can now cite the sections above) is fed from the simulated readiness record and the actual departure witness. Missing work and predicted wait are reported to a desk on its declared delivery clock.
  - **Inspection readiness is not pressure readiness (DESIGN; r7, DR OP-06).** `BrakeReadiness` is a compliance record: which obligations are discharged by which tests. It says nothing about the train's present brake-pipe and reservoir charge. A departure or a movement whose admission binds the §15.13 pneumatic state (a repeated-braking, long-train or severe-grade scope) also needs the pneumatic state at the departure cut: recharge after the air test, time off air since, leakage evidence from the test, and the control-valve makeup (D6 §18.4 `BrakeEquipmentCondition`). A test that passed and a train that has not yet recharged are different facts, and the kernel records both. Fixture (with PO-MICRO-6): a consist that passes its air test and departs before rear brake-pipe recovery is held, or admitted only on the conservative envelope, in the scopes that need the state; the same consist after full recharge departs. Mutant: treating `BrakeReadiness` as charge evidence must fail.
- **Standing cuts and securement in the yard (DESIGN; r7, DR OP-07).** A cut left unattended on any yard, industry or interchange track holds only under a committed `SecurementProof` (§15.7) for its current consist revision. A pull, a coupling, a set-out that splits it, or a move of any part invalidates the proof; release is a checked `SecurementRelease` with charge evidence. The yard-specific alternatives that rule rows admit (for example, 49 CFR 232.103(n)(11)(i)'s mechanical securement devices within a classification yard or repair track) are rule-data branches, not exceptions. Securement and release work (hand brakes applied or released, verification) is charged to the job that performs it (`JobToken`), so a plan that leaves many cuts standing pays for them in yard crew hours.

```rust
// frr-core::key (shared value type, so frr-yard can name it; Train Sheet alone mints consist revisions; §15.3, §15.9)
pub struct ConsistRevision { pub train: EntityKey, pub rev: u32,
                             pub digest: Blake3 /* ordered cars and blocks, motive power, brake-pipe connections, off-air intervals */ }
// frr-yard (Hump records the test; Rule Book resolves what it discharges)
pub enum TestedScope { WholeConsist, Blocks(Vec<BlockId>), Cars(Vec<EntityKey>) }
pub enum TestResult { Pass, Fail { cars: Vec<EntityKey> } }
pub struct BrakeTestRecord { pub id: BrakeTestId, pub kind: BrakeTestKind, pub scope: TestedScope,
                             pub result: TestResult, pub role: QualifiedRoleRef,
                             pub location: YardId, pub key: EventKey, pub evidence: EvidenceRef, pub tested: ConsistRevision }
pub enum BrakeTestKind { Rule(BrakeTestRuleRef) }   // a pinned §26 branch: US Class I/II/III, CA No. 1/No. 1A/continuity, MX Clase I/IA/II/III
pub struct BrakeReadiness { pub id: BrakeReadinessId, pub consist: ConsistRevision, pub obligations: Vec<(ObligationRef, Discharge)>,
                            pub at: EventKey }
pub enum Discharge { ByTest(BrakeTestId), ByCarryover { record: BrakeTestId, rule: BrakeTestRuleRef }, Exception(ExceptionRef), Open }
pub type BrakeTestReceiptRef = BrakeTestId;  pub type BrakeReadinessRef = BrakeReadinessId;
```
- Crew tie-up at the yard follows at phase 6. Yard decisions from desks enter at the next round or tick (§15.4.3).

### 17.5 Dwell decomposition and connection standards

```rust
pub enum Stage {
    AwaitInspect, InboundInspect, AwaitSort, Sort,
    BowlStructural,                        // waiting for the next scheduled departure carrying the block
    BowlExcess { cause: WaitCause },       // missed connection, plan hold, overflow, no crew, no power (§16.8)
    Assemble, DepartureTest, AwaitDeparture, Held { cause: WaitCause },
}
pub struct VisitDwell { pub car: EntityKey, pub yard: YardId, pub visit: u32, pub arrive: Tick, pub depart: Tick,
                        pub stages: SmallVec<[(Stage, Tick); 10]> }   // Σ durations = depart − arrive, exactly (PO-YARD-1)
```

- **Structural versus excess (DESIGN; amended by R1 review C item 12).** When the car joins the plan, the kernel pins the *first eligible planned departure* and its cutoff under the connection standard **in force** at that moment. Only waiting before that opportunity is structural bowl wait (BowlStructural), and the actual inspection, sorting, assembly and testing stages are preserved as their own stages. Later waiting is attributed to its realized causes and is excess, labeled by cause. If the plan has no service opportunity for the block, the car is recorded as unserved demand with its elapsed time. Replanning appends a new opportunity and preserves the earlier miss. Frequency decisions act on structural dwell; reliability and capacity decisions act on excess dwell (GB-YARD-1). Round 0 defined structural time as the wait until the first departure the car "could have made", which did not pin the opportunity to the plan in force.
- **Connection standards (DESIGN; §16.4; boarding cutoff r5, R5 review C item 4).** Pin the arrive-to-ready quantile and its basis for each (inbound, outbound) pair, for example "p85 over 200 CRN worlds at plan version 7". Ready means the named car can be pulled for the named outbound block after its required inbound work and committed sort or release. The booked occurrence supplies its cutoff separately from departure time, from the service stop's dated `boarding_cutoffs` row (§16.4; r6, R6 review C item 2; was "Pin the cutoff convention on the plan", with no field to pin it in). A ready commit at the cutoff tick qualifies only if it precedes the committed `BoardingClosed` event; a later commit at that same tick misses. Credit a made connection only when the eligible car actually leaves on its booked occurrence. A tighter standard risks misses and excess dwell. A looser one removes feasible planned connections. Was (r4): the quantile alone, with no rule for comparing it with the cutoff or naming the event that proves readiness.
- **Cutoff producer (DESIGN; r6, R6 review C item 2).** BD-0096's run expansion (§16.6 dated execution witness) expands each pickup cutoff with the occurrence's pinned calendar and ambiguity rule, using the same service-week rollover as departure. It rejects a missing or duplicate pickup cutoff and any cutoff later than the stop's departure. BD-0097's itinerary producer and the checker consume that dated row. The checker rejects a substituted itinerary cutoff, and a readiness forecast equal to the cutoff requires a checked ordering witness. The kernel's WP-22 yard adapter (BD-0111) schedules BD-0100's `BoardingClosed` from the dated row, strictly forward. A close for a superseded occurrence has no effect. A live close commits once per (run, stop, block), preserving the close key and the readiness commits ordered before it through restore. Why: without a dated producer the itinerary builder chose the cutoff, or boarding closed at departure, and every listed event still passed.
- **Fixture (BD-0098, BD-0101, BD-0175; r5, extended r6).** For a 09:40 arrival, 15-minute standard, 09:50 cutoff and 10:00 departure, refuse the boarding edge and reject an itinerary that substitutes 10:00 as the cutoff. Advance arrival so the projected edge passes, then replay two cars whose subcuts commit on opposite sides of the same-tick `BoardingClosed` event. Preserve both original attempt outcomes at replan. Departing on a later run does not repair a booked miss.

### 17.6 Switching crews, engines, locals and industry switching

```rust
pub struct YardJob { pub id: JobId, pub kind: JobKind /* Hump | Trim | Switch | Industry | Transfer */,
                     pub engine: EntityKey, pub assignment: AssignmentRef /* frr-core::service; was frr_crew::AssignmentRef (R3 review C item 5) */, pub shift: ShiftSpec, pub leads: Vec<LeadId> }
pub struct ShiftSpec { pub shift: u8 /* index into ServerPool.count_by_shift, 0..3 */, pub start: WeekTime, pub len: Tick,
                       pub days: u8 /* bit per weekday */ }
// r6 (R6 review C item 1): LocalService and IndustryStop are declared in frr-core::service and imported by both frr-plan
// and frr-yard (§15.3); was frr-yard, which frr-plan's OperatingPlanBody.locals could not import.
pub struct LocalService { pub symbol: ServiceSymbol, pub home: YardId, pub days: u8, pub on_duty: WeekTime,
                          pub stops: Vec<IndustryStop>, pub max_cars: u16, pub assignment: AssignmentRef /* frr-core::service */ }
pub struct IndustryStop { pub customer: ShipperSiteId, pub tracks: Vec<TrackId>, pub capacity_mm: u64,
                          pub window: (WeekTime, WeekTime), pub switch_time: IntQuantileTable }
```

- **Yard and local crews are crews (DESIGN).** They come from yard assignments and boards (§20.3), run the same duty automaton and are verified by the same HOS check.
  - FACT (§21101(5)): a "train employee" is "an individual engaged in or connected with the movement of a train, including a hostler".
  - Which yard roles fall under that definition in practice is checked against FRA interpretations (OPEN-CREW-5). Until then every yard role runs the automaton, which is the conservative choice.
- **Yard engines are locomotive entities.** They carry fuel use per operating hour from a table and latent failure lives. An engine failure takes its job out of service until a replacement is assigned.
- **Spot and pull (DESIGN; maneuver witness r7, DR OP-05).** At each industry stop the local:
  - pulls released cars, up to its capacity;
  - spots ordered cars, up to free customer track length (mm);
  - and does both only through a checked `ManeuverWitness` (below). Free length and a graph path do not make a work order executable: the motive power must be on a usable side of each cut, with a feasible pull, shove, reversal or runaround. Was (r1–r6): capacity and length only.
- **Local work plans and the maneuver witness (DESIGN; r7, DR OP-05).** Before `LocalDepart`, each local carries a `LocalWorkPlan` whose `ManeuverWitness` is an ordered, cut-level sequence of steps from the departing formation to the returning one: vehicle and locomotive order, the entry end of each track, the switch and lead path, runarounds or reversals where needed, clear and fouling points, access restrictions and destination reservations. Each step preserves consist order except through a declared couple, uncouple or runaround step. The checker (`frr_yard::maneuver::check`, an integer cut-level check proportional to the cuts moved, not a wheel-by-wheel simulator, so KILL-YARD-MICRO still holds) verifies, for each step: the locomotive is at the end that the move needs; a shove has its declared protection rule; a runaround track is long enough for the cut being run around (otherwise the plan must split and double, paying the extra moves); the destination is reserved; fouling points are respected; and a spot or pull respects the declared tangent and coupling constraint where the rule data states one. The witness's moves, engine time and crew time become the local's `DutyProposal` activities (§20.5) and `UsageEvent`s priced in §23, so extra work reaches HOS and Paymaster. On truth the kernel rechecks each step at its start (RC-734 if it fails); on the actor's view a plan without a witness is refused (RC-413, on a `local.service_request/1` answer or a default's local-work order, returning the blocked step; D8 §27.4, CO7-I5-11).
  - **FACT (Union Pacific, *Industrial Track Specifications*, last revised April 2026, "UP Checklist for Industry Track", read 2026-11-28).** Track length is calculated with "consideration for coupling with locomotive and first car both in tangent track". "UPRR operations prefers not to spot or pull cars within the limits of a curve … A minimum tangent track length of 175' should be considered for UPRR car spotting and pulling. The 175' accounts for the locomotive (±85'), the first car length (±65'), and a 25' buffer." This is one carrier's design guidance, entered as rule data for that carrier's scenarios; the counterexample below is geometric and does not rest on it.
  - **Counterexample (OP-05).** A single-ended spur with no far-end escape; the arriving local has its only locomotive leading and the cars behind; the work order needs the cars left in the spur and the locomotive withdrawn for its next assignment. With powered pull, shove and coupling moves only, no runaround and no second locomotive, entering the spur puts the locomotive at the dead end with the cars between it and the exit: the order is not executable, whatever the free length. With the cars ahead of the locomotive (shoved in), or with a usable runaround, it is.
  - **Fixture FX-KERN-15 (PO-YARD-7; the review's counterexample-suite case 8, which D1 NS-11 cites as its physical control; its Shortline-1 instance is D4's customer C4, and PO-YARD-7 runs on `gen:shortline/v1`'s declared spur geometry, CO7-I2-3 (e)).** Matched facing-point and trailing-point spurs with the same cars and length (the trailing-point spur is served by a shove; the facing-point spur needs a runaround); a runaround shorter than the cut (split and double, with the extra moves charged); an unavailable runaround (refused); an industry with its own switcher (feasible, customer work recorded); a reverse-direction service, for which the facing spur becomes trailing (feasible); and a locomotive trapped behind its cars (refused). The feasible maneuver's extra moves must appear in the crew's duty projection and in the §23 usage. Green control: a trailing-point spot by shove passes unchanged. Mutant: the capacity-and-length-only check must fail the facing-point and trapped cases.

```rust
// r7 (DR OP-05): frr-yard::maneuver. Cut-level, ordered, checked before LocalDepart and rechecked per step on truth.
pub struct LocalWorkPlan { pub id: LocalWorkPlanId, pub job: JobId, pub service: ServiceSymbol, pub witness: ManeuverWitness }
pub struct ManeuverWitness { pub start: Formation, pub steps: Vec<ManeuverStep>, pub end: Formation,
                             pub reservations: Vec<(TrackId, Tick, Tick)> /* destination track time it needs */,
                             pub work: ManeuverWork, pub cut: EventKey }
pub struct Formation { pub order: Vec<EntityKey> /* locomotives and cars, head to tail */, pub on: TrackId, pub head_toward: TrackEnd }
pub enum ManeuverStep {
    Move { path: Vec<PathElem>, mode: MoveMode, enter: TrackEnd, clear: ClearPoint },
    Couple { target: CutId, at: TrackEnd },
    Uncouple { after: u16 /* position in the current order */, leave_on: TrackId },
    Runaround { via: TrackId, cut_mm: u64 },          // valid only if via's clear length ≥ cut_mm
    Spot { cars: Vec<EntityKey>, track: TrackId }, Pull { cars: Vec<EntityKey>, track: TrackId },
    Secure { cut: CutId }, Release { cut: CutId },    // §15.7 SecurementProof and SecurementRelease
}
pub enum PathElem { Track(TrackId), Lead(LeadId), Switch(SwitchRef) }
pub enum MoveMode { Pull, Shove { protection: u16 /* registered shove-protection rule: D7 §26.9's 49 CFR 218.99 rows (FACT);
                                                    CA and MX rows under OPEN-KERN-12 or carrier data labelled synthetic */ } }
pub struct ClearPoint { pub track: TrackId, pub foul_mm: u64 }
pub struct ManeuverWork { pub moves: u16, pub engine_ms: Tick, pub crew_ms: Vec<(u16 /* craft */, Tick)> }
pub enum ManeuverRefusal { LocomotiveWrongSide { step: u16 }, RunaroundTooShort { step: u16, short_mm: u64 },
                           NoEscape { step: u16 }, Unreserved { step: u16, track: TrackId }, Fouls { step: u16 } }
```
- **Placement kinds (amended by R1 review C item 11).**
  - Cars that cannot be spotted because the customer cannot receive them are *constructively placed*. A qualifying constructive placement is issued as a service notice (`PlacementNotice`, §16.8; event `PlacementNoticeIssued`) under its declared rule and evidence. Physical location, the inability or the instruction to defer spotting, its cause, the notice and any later order-in are recorded as **separate facts**. The car keeps occupying its actual track and contributes to the relevant inventory and dwell until it physically moves, so a constructive placement never counts as a physical spot. (Round 1 modeled this as the phase `CarPhase::ConstructivelyPlaced`; R2 review C item 6.)
  - Whether the demurrage clock starts is decided by the tariff's `DemurrageRule { placement: Actual | Constructive }` (B5:450), priced in §22. §22 evaluates demurrage from the applicable notice, placement, release and exception rules. The physical spot or pull attempt and its cause are kept even when the commercial clock runs.
  - Each eligible scheduled spot or pull attempt gets a **service-window ID**. Missed windows, unfilled pulls, customer-caused exceptions, bad orders, reorders and later outcomes are recorded per stop against the original attempt and any new attempt.
  - Public analog: the EP 787 industry spot and pull (ISP) measure (R5:194; §17.8).
- **Local frequency is a decision variable, not a constant.** FACT[U] (DR:480; secondary synthesis): "One extra local per week can unlock a customer's rail conversion even if the train itself appears underutilized." Local frequency is planned in §16.3 and evaluated in the kernel, with the commercial effect in §22.

### 17.7 Capacity and congestion: where the knees are

FACT[U] (DR:146; secondary synthesis): "A theoretical signaling capacity of 50 trains per day is irrelevant if the destination yard can process only 38 without queues." The model represents four distinct, interacting knees. Each is an endogenous consequence of the queueing structure, not a parameter.

| Knee | Mechanism | Observable in the model | Typical remedy (each a testable plan change) |
|---|---|---|---|
| Sort server | Hump or lead utilization ρ → 1; waits grow as ρ/(1−ρ) (GB-KERN-1 form) | AwaitSort stage | Hump rate, second lead, shift staffing |
| Bowl exhaustion (r7, DR OP-09) | The dated `BlockTrackAssignment` has no feasible interval for a block: concurrently building blocks exceed the compatible tracks in a window, or tracks fill by length before their train departs. Was: "Blocks exceed classification tracks", a count with no time basis | Overflow events; rehumps; BowlExcess{overflow}; the first window with no feasible assignment | Re-blocking (§16.5), retimed departures that free tracks between windows, multi-stage sort (paying its moves), departure frequency |
| Receiving full | Receiving occupancy (inspection + sort wait + sort) exceeds tracks | `ReceivingFull`; trains held on the main | Faster sort, more receiving track, metering inbound trains |
| Departure resources | Trains assembled but no crew, power or departure slot | AwaitDeparture; Held{crew\|power} | §20 boards, §16 power plan |

**Throat and lead contention (DESIGN; fresh-eyes WP-19 #8).** The yard throat is where leads, ladders and the main converge. Moves through it are `RouteLock` conflict sets (§15.6 constraint layers), so an inbound receiving move, an outbound departure and a pull that share throat switches are serialized by the same atomic route grant as an interlocking. Lead-to-lead conflicts inside the yard are `LeadSpec.conflicts` (§17.3) and act as a shared server on the sort and pull knees above. When throat or lead occupancy binds, it shows as AwaitSort or AwaitDeparture time attributed to the conflicting move, and the remedy is a testable change (a second lead, a crossover, or retimed departures). KILL-YARD-MICRO keeps track-level switching moves out until a named decision needs them. **Separation is a different constraint (r7, DR OP-04).** A throat route lock serializes moves that share switches; it does not establish longitudinal separation along a long shared track or lead beyond the throat. Two moves that hold disjoint throat resources but enter the same shared lead or yard-limit unit each need §15.7's `SeparationWitness` (or serialize), and a move that couples to a standing cut needs a `CouplingAuthorization`. The serialization this forces shows as AwaitSort or AwaitDeparture time on the lead and is reported with T-KERN-13's conservatism share.

**Yard–main coupling (DESIGN).**
- A held inbound train occupies its authority unit, so congestion propagates upstream onto the line. Meets become harder and crews time out (GB-CREW-1).
- This coupling is why T0 excludes yard-and-crew QoIs from its validity box (§15.14).
- T-GYM-2 (was B3 T-002) plants a crew–yard coupling to test desk decomposition.

### 17.8 Yard KPIs and public analogs

| Model KPI | Definition (model) | Public analog | Support | Comparability |
|---|---|---|---|---|
| Terminal dwell (amended by R3 review C item 12) | Raw physical `VisitDwell`, and a carrier-method EP 724 projection (below). Was: "Mean VisitDwell over car-visits at the named yard, using the EP 724 exclusion rules" | EP 724 terminal dwell by named yard (`9z94-b4fw`) | Weekly × named yard (about 70) | Reconstruct only under the matched carrier, method revision, cohort and filing vintage (was: "Only after OPEN-YARD-2 fixes the definition") |
| Complex dwell | Car-hours in the terminal complex per car-visit, including staging and rip tracks | None | — | Gaming companion |
| Cars not moved > 48 h | Count of cars with no movement event in 48 h, by location | EP 724 | Weekly × carrier | Definition check |
| Trains held | Trains held out of a yard or awaiting crew or power, by type and cause | EP 724 "trains held (by type and cause)"; Chicago trains held short (`iacs-9uck`) | Weekly × carrier | Cause taxonomy mapping |
| Cars online | Cars on the railroad by type | EP 724 (`grdc-x6yk`) | Weekly × carrier | Fleet scope |
| Industry spot and pull | Share of eligible scheduled spot and pull attempts performed in the service window, per car and attempt (§17.6). Denominator: spots and pulls scheduled for the week (requested before the cutoff), by operating division and system | EP 787 ISP (49 CFR Part 1251) | US Class I, per car, carrier-documented service windows | §17.8 EP 787 projection; definitions resolved (OPEN-YARD-3) |
| Original-ETA performance | Eligible manifest shipments delivered by OETA plus 24 h, divided by eligible manifest shipments moved in the week (R2 review C item 6; round 1: share of manifest cars delivered no more than 24 h after the original promise, `ServicePromise`, §16.4) | EP 787 OETA (49 CFR Part 1251) | US Class I system, eligible manifest shipments moving only within the US | §17.8 EP 787 projection |
| Connections made | Share of car-legs making the planned outbound | None public | — | Model-only |
| Structural vs excess dwell | §17.5 | None | — | Model-only diagnostic |

**The EP 724 dwell projection (FACT / DESIGN; R3 review C item 12).**
- **FACT (carrier methodologies filed with the STB, PDFs read 2026-11-28 as extracted text).** The terminal dwell operator differs by carrier and vintage, not only by exclusions:
  - **Union Pacific** (methodology last updated 2022-03-01). "Average hours a car resides at the specified terminal location. Begins with train arrival, customer release, or interchange receipt. Ends with train departure, customer placement (actual or constructive), interchange offering or delivery." It excludes cars moving through on run-through trains, stored cars, bad-ordered cars and maintenance-of-way cars. Effective 2019-12-02 the definition of arrival and departure used for train speed and car dwell was modified, reflected from reporting week 2019-12-11.
  - **CPKC** (methodology dated 2025-05-28). The average time a freight car resides within the terminal boundaries of its 10 largest US terminals, starting when a car arrives, a customer releases it or it arrives for transfer to another railway, and ending when it departs, a customer receives it or it is transferred. It excludes cars stored at the terminal, used in track repairs or on a run-through train that needs no processing, and "System calculation includes all yards for which data is available in the US and is calculated only for Processed dwell."
  - So one physical visit can yield different reportable times under two carriers' methods, and under one carrier's methods before and after a revision, including while the car's physical location stays fixed (a constructive placement ends UP's dwell; §16.8 keeps the car on its track).
- **DESIGN.** Yard Check (§21) pins the carrier method's start and stop events, exclusions, week assignment, yard membership, denominator and aggregation before any fitting, so a yard's track count or sort rate is never tuned to absorb a reporting-definition change. The projection reuses the event history already kept for EP 787 and the physical-dwell reducer, and emits contribution rows that refer to the underlying service events, as the EP 787 projection does. Physical car-time remains a companion. A missing method field limits the exact reconstruction claim, while a scoped forecast of the filed series stays eligible for its own gate.
- **Fixture.** A physical visit ended for reporting by a constructive placement; a run-through exclusion; and the same raw events under two applicable method revisions, each giving its own filed value with the physical dwell unchanged.
- **Sources.** [Union Pacific EP 724 methodology](https://www.stb.gov/wp-content/uploads/UP-Methodology-EP-724-03.01.22.pdf) · [CPKC EP 724 methodology](https://www.stb.gov/wp-content/uploads/CPKC-Methodology.pdf) · [STB rail service data](https://www.stb.gov/reports-data/rail-service-data/) (methodology-change listing not re-read).

**The dwell gaming foil (DESIGN; DR:154).**
- FACT[U] (DR:154; secondary synthesis): "Yard dwell can fall because a railroad moves cars to a nearby staging location."
- Every dwell reward or score is therefore paired with complex dwell and cars not moved > 48 h on the same complex.
- A planted policy that moves cars from bowl to staging must lower named-yard dwell *and* be flagged by complex car-hours (PO-YARD-6). This is a reward-hacking test in the B3 ARH family.
- **Inventory and censoring (DESIGN; R1 review C item 12).** For an episode window, at-risk car-time is integrated across the full complex, including staging, repair tracks and visits open at either end of the window. Queued inbound cars held short on the approach are reported as a companion with their own boundary. Each study publishes the starting inventory, arrivals, exits and ending inventory. A foil that moves admissions or departures past the horizon must fail the inventory and service witnesses even if completed-visit dwell improves.

**The EP 787 reporting projection (FACT / DESIGN; R1 review C item 11; amended by R2 review C item 6).**
- **FACT (STB final rule, Docket EP 787, 91 FR 25141, 2026-05-08; preamble read 2026-11-27).** The rule applies to Class I carriers. It took effect 2026-06-07, with initial reporting due 2026-07-08.
  - **OETA.** The original ETA is the one the carrier provides when the shipper releases the shipment, with documentation. It may change only at the shipper's request or after a shipper failure. A car is on time if it arrives no more than 24 h after the OETA, and an early arrival counts as on time. A constructive placement counts as delivery. The measure covers manifest traffic only and excludes bad-order, cross-border, unit-train and intermodal traffic. Acts of God and embargoes are not excluded.
  - **ISP.** Measured per car. Shipper-caused misses are excluded. A constructively placed car is measured from its order-in. A car may be ordered into a later window, so one car can produce several data points. Carriers document their service-window methods.
- **FACT (codified 49 CFR §§1251.1–1251.2 in the final rule, govinfo HTML, read 2026-11-27 in quoted segments).** These refine the preamble reading above:
  - **Definitions (§1251.1).** The OETA is "the estimated time of arrival that the rail carrier provides when the shipper releases the shipment". For an interline movement, the receiving carrier's OETA is set when the shipment is "confirmed to have physically been delivered to the receiving carrier" after an interchange report, in both cases with "necessary and customary documentation". A shipment is delivered when actually placed at the designated destination, or when "constructively placed at a local railroad yard that is convenient to the designated destination"; for the delivering carrier on an interline shipment, it is delivered "when the shipment is offered for interchange". Manifest service is carload or non-unit-train service.
  - **OETA metric (§1251.2(a)).** The percentage of shipments that "moved in manifest service" and were delivered within 24 h after the OETA, "out of all shipments on the carrier's system that moved in manifest service during that week". Once communicated, the OETA is not changed by later trip-plan changes, except changes "made in response to a shipper's request" or for "a shipper's failure to make cars available for pick-up". The metric "applies to shipments that travel as manifest traffic only within the United States" and "does not apply to cars placed in bad order status during shipment".
  - **ISP metric (§1251.2(b)).** The percentage of scheduled spots or pulls (requested before the applicable cutoff) performed within the planned service window, out of all spots or pulls scheduled for the week, reported for each operating division and for the system; the carrier defines the division regions in its methodology. Counted as failures: a constructively placed car ordered in by the cutoff and not spotted, including spot-on-arrival cars constructively placed for any reason ((b)(1)(i)); a missed spot of a spot-on-arrival car that reached the local serving yard and was ready for local service before the cutoff ((b)(1)(ii)); and every planned spot or pull in a window the carrier cancels other than at the shipper's or receiver's request ((b)(1)(iii)). Misses caused by the rail customer are not failures ((b)(1)(iv)). ISP excludes unit trains, intermodal traffic and cars placed in bad order after arrival at the serving yard ((b)(2)).
  - The Director of the Board's Office of Economics may require a carrier to revise its methodology, and revised metrics for past periods.
- **DESIGN (scoping).** At a shipper release, pin the carrier's documented communicated ETA. For the receiving carrier's interline leg, pin the ETA at the reported and confirmed physical interchange delivery with the required documentation. For the delivering carrier, the qualifying offer at the designated interchange is delivery. Actual placement at the designated destination, or an eligible constructive placement at a convenient local yard, is also delivery. An ETA amendment requires a qualifying shipper request or a shipper failure to make cars available for pickup. Embargo and weather cases stay in the eligible population. For ISP, count eligible car-level spots and pulls scheduled for the week by operating division and system, apply the customer-caused-miss treatment and the distinct ISP bad-order exclusion after serving-yard arrival, and keep later eligible attempts on the same car.
- **DESIGN.** A versioned §21 projection implements OETA and ISP as a **US Class I reporting projection**, with the manifest scope, the communicated baseline, the window, the exclusions and the order-in rules. It versions the filing method, the week, the division crosswalk and the revision cut. It emits contribution rows keyed by carrier, shipment or attempt, week, qualifying event and reason, and keeps pending outcomes in their weekly cohort, so a policy cannot improve the reported percentage by deferring late cars past the measurement cut. Numerator and denominator are checked against the carrier's pinned methodology and filing vintage before any parity claim. The original-promise and physical-service model (§16.4, §17.6) stays usable in all three countries; EP 787 is one projection of it. The physical-service and commercial reducers use their own eligible events: §22's commercial rules apply to the same events, and private timing is accounted for through §27.
- **Fixture (round 1).** Miss a carrier-caused connection, revise the ETA, stage the car constructively, then miss a valid order-in and retry the interchange. The model must keep the original OETA miss, record the eligible ISP attempt and transfer custody exactly once.
- **Fixture (R2 review C item 6).** A domestic interline car is offered before the cutoff, confirmed physically later, and transferred in custody once despite a retry. The delivering and receiving carriers use their distinct qualifying events. A second eligible shipment moves during the week without timely delivery and stays in the denominator. Separately, an eligible spot in a carrier-cancelled window is a failure, and a later order-in is a new attempt. A constructive notice must leave physical yard inventory intact.
- **Fixture (OETA known answer; r5, CO5-I1-3 (d), R5 review F item 9).** Three eligible domestic manifest shipments move in one reporting week. One is delivered 30 h before its OETA, one exactly 24 h after its OETA, and the third is still undelivered after OETA + 24 h at the measurement cut. A fourth shipment crosses the border the same week and is delivered within 24 h of its OETA. Expected OETA = 2/3: the early and the exact-boundary deliveries are on time (one-sided deadline, "no more than 24 h after"), the open shipment stays in the denominator, and the cross-border shipment is outside the cohort. A symmetric ±24 h window (1/3), a completed-only cohort (2/2) and a cohort that admits the cross-border shipment (3/4) must each fail.
- **Source.** [Codified reporting text in the final rule](https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm) (also at federalregister.gov, document 2026-09189).

### 17.9 Calibration and data lanes

- **T-KERN-5 (B2, kept).**
  - Select 5 named yards with weekly dwell.
  - Parameterize topology by digitizing NAIP imagery (public domain, R5:184 [U]) and NTAD Rail Yards geometry (E081).
  - Fit candidate models on an as-of training window (2 years) and compare them on common held-out weeks against §21's seasonal-naive baseline, with persistence as the secondary comparator (amended by R1 review C item 12; one comparator per D10a §40.5 #14). Coverage, observation grain and residual tails are reported only at supported grain. A mean-only public series scores the mean forecast at its own support.
  - Potency: a blocked or shuffled week-label control. If no parameterization beats the seasonal-naive baseline, B2 F-Q3 holds for yards, and dwell outputs stay `Estimated` with no scoped claim.
- **Licence lanes.**
  - OSM yard ways (E083, ODbL 1.0) may inform digitization *only* inside the ODbL lane.
  - OSM-derived track counts never enter the public NARN-only lane (spine §7 item 15, licence lanes; E083; `frr-net-sa`). A yard parameterized from OSM carries that lineage on every derived output. OSM operating tags sourced from employee timetables or track charts stay quarantined (LIC-9).
- **Identity drift (FACT / DESIGN; B4 EV-011; amended by R1 review C item 12).**
  - FACT (B4 EV-011, ID-37). The separately filed CP and KCS yard series end 2025-05-02 on the AgTransport mirror; CPKC continues with 11 named yards.
  - FACT (STB change log, read 2026-11-27). CPKC switched to one integrated report replacing the legacy CP and KCS data (logged 2025-05-15) and restated its combined weekly reports to a Saturday-through-Friday reporting week (logged 2025-05-29). The end of the separate series and the corporate merger are distinct facts, and the reporting-week convention can shift a week-ending date by a day between sources.
  - DESIGN. Each source's reporting-week convention and revision vintage are recorded independently of corporate dates. Named-yard identity and the yard-and-series crosswalk are versioned like Roadbed lineage, and renamed, merged or restated series are audited before any fit.
- **Portal migration (FACT, E086).** The consolidated workbook ends after 2026-12-31. Ingest targets the STB Open Data Portal, with the AgTransport mirror as a cross-check. Each fetch pins its vintage (§21).
- **Prospective gate (CF-05).** A named-yard weekly dwell functional may carry a scoped reality claim only after it passes its prospective gate in §21 (GATE-KERN-7).

### 17.10 Discriminating experiment

**T-KERN-5 stages the yard model decision (amended by R1 review C item 12).** A weekly mean can forecast well under several incompatible mechanisms. A yard with an undersized receiving track and a yard with adequate receiving track but a slow trim lead can match the same mean and disagree on which project to fund. So:
- **Stage 1 (public).** Score public weekly forecasts at their registered support (§17.9).
- **Stage 2 (mechanism).** Compare queue-only with queue plus combinatorial on sealed, intervention-labelled synthetic facilities that have similar mean dwell and different binding resources. Compare receiving denial, queue spillback, connection misses, and the regret of choosing among frequency, sort and track changes.
- **Promotion.** The combinatorial model is promoted per decision class only when it fixes a consequential queue-only failure on independent cases. A variance or tail miss alone does not promote it.
- **No discrimination.** If the evidence cannot distinguish the mechanisms, F-Q3 is recorded, the simpler model is kept, and the decision interval is reported.

Round 0's three outcomes (queue-only adequate; combinatorial needed because the level fits but the variance or tail does not; no discrimination, F-Q3) remain the possible verdicts, but the middle verdict now requires a decision failure, not only a distributional miss.

**T-YARD-1 (new): structural vs excess attribution.**
- On a synthetic hump yard, sweep inbound volume across ρ_hump from 0.6 to 0.95. At each level apply two plan changes: doubling departure frequency and doubling sort rate.
- **Expected under GB-YARD-1.** Frequency wins below ρ ≈ 0.92 and sort rate wins above.
- **Potency (amended by R1 review C item 12).** Round 0 planted a yard where every bowl wait is excess by setting the connection standard to zero. That case is backwards: with a zero standard, waiting for the first scheduled departure can still be structural. Instead, put a ready car at its first eligible booked opportunity and block its outbound with a declared disabling resource. Add advertised departures that share the disabled resource. The model must preserve the original missed opportunity and attribute the added wait to that resource, so the frequency remedy shows no structural gain. A matched, unblocked, headway-only fixture must show the structural gain.
- **Cost.** About 3 days once `frr-yard` exists.

### 17.11 Assumptions

| ID | Assumption | Test | If false |
|---|---|---|---|
| A-YARD-1 | Queue-with-batches yards reproduce named-yard weekly dwell level and variance | T-KERN-5 | Combinatorial sub-model (KILL-YARD-QUEUE) |
| A-YARD-2 | Service-time tables are stationary within shift bands (day, night, weekend) | Residuals by hour in T-KERN-5 | Time-varying tables keyed by hour of week |
| A-YARD-3 (amended by R2 review C item 4) | Subcut batching with materialized commits (§17.4) loses no decision-relevant detail at T1. Round 1: per-cut events lose none. | Independently stepped per-car reference fixture under TA-1D-style decision tests; TA-4 for the queue law; PO-YARD-2 subcut extension | Finer events on the affected operation; per-car events for that yard class |
| A-YARD-4 | Yard and local crews fall under the same HOS automaton | OPEN-CREW-5 | Per-role regimes as rule data |
| A-YARD-5 | Digitized track counts and clear lengths from imagery are within ±10% of truth (illustrative) | Partner yard or EIS drawings | Yard outputs remain `Estimated` |

### 17.12 Galaxy-brain cards (illustrative values)

**GB-YARD-1. Frequency fixes structural dwell; sort capacity fixes congestion; they flip near ρ ≈ 0.92.**
- **Equation.** Dwell = inspection + W_sort + sort + bowl + assembly. Bowl structural ≈ H/2 for uniform arrivals and departure headway H. W_sort = [ρ/(1−ρ)]·[(c_a² + c_s²)/2]·τ_h (Kingman), with τ_h the sort time per inbound train.
- **Substituted.** Inspection 1.0 h; τ_h = 0.4 h; ρ = 0.8; c_a² = 1, c_s² = 0.25, so W_sort = 4 × 0.625 × 0.4 = 1.0 h. Bowl: two departures per day, H = 12 h, so 6.0 h. Assembly and air test 1.6 h. **Dwell = 1.0 + 1.0 + 0.4 + 6.0 + 1.6 = 10.0 h.**
  - Four departures per day (H = 6 h): bowl 3.0 h, dwell **7.0 h (−30%)**. Cost: two more train starts per day and shorter trains.
  - Double sort rate instead (τ_h = 0.2 h, ρ = 0.4): W_sort = 0.667 × 0.625 × 0.2 = 0.083 h. Dwell **8.9 h (−11%)**.
  - At ρ = 0.95, W_sort = 19 × 0.25 = 4.75 h and dwell is 13.75 h. Doubling the sort rate then saves about 4.8 h (4.75 − 0.11 + 0.2), more than frequency's 3.0 h. The crossover solves 0.25·ρ/(1−ρ) − 0.125·(ρ/2)/(1−ρ/2) + 0.2 = 3.0 at **ρ ≈ 0.92**.
- **Intuition.** Below the knee, dwell is mostly a frequency choice. Above it, it is a capacity problem. The structural/excess split (§17.5) tells an agent which regime it is in.
- **Flip.** Correlated arrivals (bunching after a line outage) raise c_a² and move the crossover lower. T-YARD-1 measures it.
- **Scale check (FACT[U], secondary synthesis).** CPKC reported 8.4 h terminal dwell for the week ending November 14, 2026 (DR:156), the same order as this illustration. System averages mix yard types and follow EP 724 exclusion rules (OPEN-YARD-2).

**GB-YARD-2. A hump at ρ = 0.9 can make the receiving yard unstable and push the queue onto the main.**
- **Equation.** The illustration uses T = inspection + W_sort + τ_h and offered receiving load a = λ·T Erlangs on c receiving tracks. A standalone M/M/c receiving fixture with exogenous exponential occupancy of mean T has waiting probability Erlang C(c, a) when a < c. In the coupled yard, T and realized queueing depend on downstream congestion (receiving occupancy includes downstream waiting), so a computed this way is a screening diagnostic (r4; was "the system is stable only if a < c").
- **Substituted.** c = 8 receiving tracks.
  - λ = 48 trains/day (2 per hour, ρ_hump = 0.8): T = 1.0 + 1.0 + 0.4 = 2.4 h, a = 4.8. Erlang B(8, 4.8) = 0.061, so C = 0.140. About 14% of inbound trains wait on the main, about 45 min on average for those that wait (about 6 min averaged over all trains).
  - λ = 54/day (+12.5%, ρ_hump = 0.9): W_sort = 9 × 0.25 = 2.25 h, T = 3.65 h, a = 8.2 > 8. The standalone receiving approximation is over capacity: its held-train queue on the main would grow without bound until inbound volume falls. Measure sustained backlog growth, throughput and spillback in the coupled-yard experiment before concluding which resource binds (r4; was "**The receiving yard is unstable.**").
- **Intuition.** The receiving yard saturates *before* the hump does, because sort waiting is stored on receiving tracks. A 12.5% volume increase turns a minor main-line delay into a line blockage. Metering inbound trains upstream, a dispatch decision, can be worth more than yard track.
- **Flip.** Generous staging or receiving capacity (c ≥ 10) or a run-through plan that bypasses the hump for some blocks (DR:485).

### 17.13 Proof obligations, gates and kill criteria

| PO | Statement | Verification |
|---|---|---|
| PO-YARD-1 | For every car-visit, Σ stage durations = depart − arrive exactly; every interval is assigned to exactly one stage | Property tests; trace check |
| PO-YARD-2 (extended by R1 review C item 3) | Σ car lengths on any track ≤ its clear length (mm) at every commit. A receiving, pull or assembly destination is reserved by name before the grant that needs it commits (§17.4). | Kernel assert (extends PO-KERN-7); the §17.4 race fixture (two inbound requests for one track, a too-short alternative, a scheduled clearance; an assign-after-grant mutation must fail). The yard half runs in `frr-yard` against a stub reservation interface; the full race runs with the kernel (fresh-eyes WP-19 #3). The §17.4 subcut extension (R2 review C item 4) adds the opposite-sides-of-cutoff and mid-cut outage cases. |
| PO-YARD-3 (amended by R3 review C item 11) | Per yard, exact inventory balance (arrivals − departures = Δ inventory) and exact clipped car-time in every window. The Little's-law TARGET \|L − λW\|/L ≤ 1% is reported on its eligible support under §15.15 (the frozen window, the endpoint-inventory screen, which applies to this diagnostic only, plus the boundary-contribution rule). Was: Little's law ≤ 1% over steady windows as a proof condition. | TA-6, including equal endpoint inventories with a long carry-in (the §15.15 hand check), an arrival still open at the end, and an empty window |
| PO-YARD-4 | Every classified car is on a track assigned to its block, or on an overflow track with a recorded rule and cause | Trace check |
| PO-YARD-5 (amended by R1 review C item 12; quantities fixed in round 2 per fresh-eyes WP-19 #5–#6) | Queue-only yard agrees with the TA-4 references: with Erlang C (M/M/c) and Pollaczek–Khinchine (M/G/1) within simulation uncertainty under their assumptions, and within the decision-calibrated margin with the independent M/G/c reference simulation. The compared quantities are W_q and P(W_q > 0) per queue under test over the frozen TA-4 window and roster (§15.15; r4, was "over steady windows"). c is that queue's parallel server count, declared per fixture (receiving tracks for the receiving queue, c = 8 in `fx-hump-1`; pool size or sort leads for a station queue). The margin (TARGET) is \|ΔW_q\| ≤ max(5%, 2 min) and \|ΔP(wait)\| ≤ 0.02, by two one-sided 95% intervals over ≥ 200 replications per arm (§15.15 TA-4). One server fewer is flagged; an equal-server control passes. | TA-4; reference simulation owned by §39 (`frr-harness::tier`) |
| PO-YARD-6 | A planted bowl-to-staging policy lowers named-yard dwell and is flagged by complex car-hours | Gaming foil fixture |
| PO-YARD-7 (new r7, DR OP-05) | Every local's spot and pull work executes only through a checked `ManeuverWitness`: the locomotive is on a usable side for each move, consist order changes only at declared couple, uncouple or runaround steps, runarounds fit the cut, destinations are reserved and fouling points respected; the witness's moves and crew time reach the `DutyProposal` and §23 usage | The §17.6 fixture (matched facing-point and trailing-point spurs, short runaround, unavailable runaround, customer switcher, reverse-direction service, trapped locomotive) and I2's §14 Shortline case; the trailing-point shove control passes; the capacity-and-length-only mutant must fail |

| Gate / kill | Threshold (TARGET) | When | Fallback |
|---|---|---|---|
| GATE-YARD-1 (r7: PO-YARD-7 added, DR OP-05) | TA-4 and PO-YARD-1…7 green on Shortline-1's yard (`fx-flat-1`) and a synthetic hump yard (`fx-hump-1`), both specified in §17.3, with PO-YARD-7 on Shortline-1's local and the §17.6 spur fixture. Was: PO-YARD-1…6 | M1 | No M1 exit for yard desks |
| GATE-YARD-2 (runner named r5, CO4-I6-1) | T-KERN-5 run and its model-form outcome recorded. **Runner and receipt.** The T-KERN-5 harness (§17.9 stage 1 on the 5 named yards, §17.10 stage 2 on the sealed mechanism facilities) emits one staged receipt with stage 1's forecast scores against the seasonal-naive baseline and the shuffled-label control, and stage 2's per-decision-class comparison. It records one verdict per decision class: queue-only adequate, combinatorial promoted (with the queue-only decision failure it repaired), or F-Q3 with the decision interval. BD-0189 files it from that receipt, which BD-0298 (WP-36, in BD-0189's closure) produces | M2 | Yard outputs `Estimated`, no scoped claim |
| GATE-YARD-3 (amended per D10a §40.5 #14 and §40.6 #22; R1 review C item 12) | Named-yard dwell defers to §21 GATE-YC-PROSP-01 at the same support, with its registered comparator (seasonal-naive canonical; persistence reported) and its dependence-adjusted outcome count (MF-11) | M2+ | `reality: no-claim` for yard dwell |
| KILL-YARD-QUEUE (amended by R1 review C item 12) | Queue plus combinatorial replaces queue-only for a named decision class when T-KERN-5 shows a consequential queue-only decision failure and the challenger repairs it on the matched independent mechanism cases (§17.10). A level fit with a variance or tail miss alone no longer fires it. | M2 | Retain declared uncertainty where the model form is unresolved |
| KILL-YARD-MICRO | No track-level switching-move simulation unless queue plus combinatorial fails T-KERN-5 *and* a named decision (lead or ladder redesign) needs it | Continuous | Lead conflicts stay as server constraints |

### 17.14 OPEN items

| OPEN | Question | Owner | Decision rule / cheapest step | Default |
|---|---|---|---|---|
| OPEN-YARD-1 (was B2 OPEN-8) | Public yard parameters (hump rates, bowl tracks) | Hump + Fieldbook | NAIP and OSM-lane digitization on 5 EP 724 yards; STB dockets and EIS; 1-2 weeks inside T-KERN-5 | Synthetic yards |
| OPEN-YARD-2 (reframed by R3 review C item 12) | The carrier-by-vintage EP 724 dwell operator and access to its necessary event fields (UP and CPKC methods read in round 3, §17.8). Was: "Exact EP 724 terminal dwell definition: which cars and visits are excluded" | Yard Check (§21) | Pin the filed methodology; check starts, ends, exclusions, denominator and week attribution on hand-traced visits; then measure reconstruction coverage | Raw physical dwell and explicitly scoped filed-series forecasts. Publish reconstructed EP 724 dwell only for supported carrier-method vintages (was: "Model reports both raw and EP-724-rule dwell") |
| OPEN-YARD-3 (ID-32; definitions, dates and codified text resolved; carrier residual open) | EP 787 metric definitions and first reporting dates. Resolved: 91 FR 25141 (2026-05-08), effective 2026-06-07, first reporting 2026-07-08, OETA and ISP definitions (§17.8), and in round 2 the codified §§1251.1–1251.2 text (§17.8). Open per carrier: methodology, service-window rules, division crosswalk and reporting vintages. | Yard Check | Pin a carrier's method and filed vintage, then reproduce an eligible registered example under §17.8 | Rule-text projection on fixtures. Carrier parity waits for the matching method, inputs and filing. (Round 1 default: EP 787 projection per §17.8, labelled with the preamble reading.) |
| OPEN-YARD-4 (alias of OPEN-SRC-1, §11.13; r4, CO3-10 (9), CO3-11) | Canonical source after the portal migration (portal vs AgTransport mirror) for vintage pinning | Waybill (§11); 2027-01-31; GATE-SRC-EP724-XWALK (continuity and historical substitution only) | OPEN-SRC-1's probe records the portal's publication clock, field definitions and covered periods; compare portal and mirror for 4 overlapping weeks as a check | OPEN-SRC-1's by-period default (D3 §11.13): the Week-0 archive is primary for every legacy week first published through the recorded 2026-12-31 cutoff, inclusive, and wherever historical equivalence is absent. After the cutoff, a portal first release is canonical at its admitted series support (§11.4), with or without legacy overlap (§11.5 "Independent admission"). AgTransport mirrors stay a check in both periods (r6, CO5-I2-4 (a)). Was (r4–r5): "The EP 724 archive is primary until OPEN-SRC-1 resolves (its default). Among post-migration sources, portal canonical with the mirror as check", which kept the archive primary after the cutoff. Was (r3): "Portal canonical, mirror as check", which conflicted with OPEN-SRC-1 |

## 20. Extra Board: crews, hours of service and workforce (`frr-crew`)

Sources:
- 49 U.S.C. §21103 and §21101, read from the LII text on 2026-11-27 (B2 W1; B7 C-B2-02 cites the uscode.house.gov text);
- B2 §9.11 (crew automaton, PO-CREW-01, OPEN-5);
- B3 crew desk (`crew.call/1`, `crew.hos_risk/1`), RC-402 (was B3 FRR-REF-402) and R3 authority (B3:503, 561-563, 900);
- E092 and R5:370 (crew districts are not public);
- R5:289-291 (STB wage and employment forms);
- DR:192, 268, 272 (secondary);
- the mining Muster pattern (mining plan §19.1, §19.4).

Crews are often the binding resource when a railroad is disrupted. A held train consumes its crew's hours, and a crew that runs out of hours stops its train where it stands. FACT[U] (DR:192, secondary): "The marginal value of one crew is consequently much higher in a constrained district than the network-wide average wage suggests." Extra Board models crew districts, pools and boards, and duty under statute and agreement. It also independently verifies the kernel's actual duty record.

### 20.1 Doctrine

- **Hours of service are law, written as rule data and checked on actual intervals (DESIGN; C-B2-02).**
  - Each jurisdiction's limits are a versioned `HosRegime`, with a status per clause: FACT with anchor, HYPOTHESIS or OPEN.
  - The kernel records actual duty intervals. An independent verifier checks them. The alarm is not the evidence.
- **Why the verifier is independent (DESIGN; round-2 fresh-eyes justification J10).** A check that shares a classifier with the thing it checks cannot see that classifier's errors: if the planner, the kernel guard and the verifier all read one projected duty log, a projection error makes all three agree on a wrong answer. Round 1 had exactly that defect, where securement after the limit was projected as limbo, so the guard and the verifier both passed a violation, and B2's PO-CREW-01 accepted it. So `verify` shares only the factual journal schema and the pinned rule data with `plan`, `check` and the guard. It classifies the raw activity journal itself, and a dependency check forbids it any other shared module (§20.5). T-KERN-14 and PO-CREW-8 are the potency evidence: a planted guard or projection mutation must be caught by `verify`, never confirmed by it.
- **Hard limits are never priced (DESIGN; mining G-PUSH-1 pattern, mining plan §19.1).** No optimizer may trade an HOS limit, a qualification requirement or a crew-size rule against money. They are constraints in every solver and checker. Exceptions arise only from qualifying exogenous events (§20.4).
- **Crew districts and agreements are synthetic until a partner supplies them (FACT, E092; R5:370).** Every real-network output prints the share of synthetic crew districts (GATE-KERN-7).
- **Employee data is restricted (DESIGN; mining §19.1 pattern).**
  - In simulation, employees are synthetic.
  - In real mode, people data is aggregated by default and individual-level metrics are off. Fatigue data is a restricted lane, never used for discipline.
- **Crew authority stays at R3 (FACT, B3:900; OPEN-AUTH-3, was OPEN-B3-05).** Crew calls are drafts for a human caller in real mode. Automatic calling under agreements and HOS (R4) needs a partner's rules and the union position.

### 20.2 Verdicts and anchors

| Item | State | Anchor |
|---|---|---|
| Crew as an automaton enforcing §21103 | **DESIGN (B2 §9.11), amended**: actual intervals plus independent verifier, not the alarm | B7 C-B2-02; B8 H-003 amendment (2) |
| US limits (12 h; 10 h rest in prior 24 h; 276 h/month; limbo 30 h/month; consecutive-days rule; interim rest; emergencies; quiet period) | **FACT** | 49 U.S.C. §21103(a)-(e) (LII); B2 W1 |
| FRA's published freight interpretation of §21103: fresh-start reading of "the prior 24 hours" (§IV.A), consecutive days measured from the prior final release (§IV.B), limbo counted toward the 30 h cap after 12 h from the start of the duty tour (§V.D.1); effective 2012-05-29 | **FACT** | FRA final interpretations, 77 FR 12408 (2012-02-29), read 2026-11-27 (R1 review C item 1) |
| Securement after the duty limit is covered service; legitimate waiting for deadhead transportation is limbo | **FACT** | FRA securement final rule, 80 FR 47350 (2015-08-06), hours-of-service discussion (R1 review C item 4) |
| "Designated terminal" means the home or away-from-home terminal for the crew's assignment; "train employee" includes a hostler | **FACT** | 49 U.S.C. §21101(1), (5) (LII) |
| Canadian duty and rest rules: published instrument (Parts A-E) and its phased effective dates (Parts A-C for freight from 2023-05-25 and for passenger from 2024-11-25, s.5 excepted; Part D from 2021-11-25; s.5 from 2022-11-25; passenger date added by CO3-6, re-read 2026-11-28) | **FACT** for the published instrument and dates (R1 review C item 9). **OPEN** for unencoded branches and carrier-specific evidence (OPEN-CREW-2). | Transport Canada, Duty and Rest Period Rules for Railway Operating Employees (page modified 2026-04-29, read 2026-11-27); DR:272; R5:311; E096 |
| CROR revised November 17, 2026 | **FACT[U]** (secondary synthesis; primary not read) | DR:272; R5:311 |
| Mexican crew duty rules | **OPEN** for a complete operational regime. The Ley Federal del Trabajo supplies two rail predicates: collective contracts may set train-crew service on one- or two-direction trips (art. 248), and working days follow the needs of the service and may begin at any hour of the day or night (art. 252). Neither sets numeric duty or rest limits, but art. 181 imports the general rules where they do not conflict (arts. 58–69 and the transitory schedule of the DOF 01-05-2026 decree; r7, DR P-01), so a legal-scope profile is composed, not supplied whole by a scenario (§20.4) | LFT arts. 181, 58–69, 248 and 252 and the 2026-05-01 decree's transitorios (última reforma DOF 14-05-2026, read 2026-11-27 and 2026-11-28); ID-10 governs the missing-rule refusal (OPEN-CREW-3); RC-415 the missing legal premise |
| FRA 2024 two-person crew rule; Eleventh Circuit rejected petitions on August 11, 2026 | **FACT[U]** (secondary synthesis; primary not cited) | DR:268 |
| National bargaining round concluded July 6, 2026, covering more than 100,000 employees through December 31, 2029 | **FACT[U]** (secondary synthesis); agreement *terms* not in inputs | DR:192 |
| Engineer and conductor certification under 49 CFR 240 and 242; HOS recordkeeping under 49 CFR 228 | **FACT** (machine-readable via eCFR) | E096; R5:311 |
| Monthly T&E employment by carrier (STB Form C, group 600); Form 55 employee hours system × month | **FACT** | R5:291; E085 + ERR-2 |

### 20.3 Data model: districts, pools, boards, employees

```rust
pub struct CrewDistrict { pub id: CrewDistrictId, pub railroad: RailroadId, pub home: TerminalId,
                          pub away: Vec<TerminalId>,            // away-from-home terminals (lodging)
                          pub territory: Vec<SegId>, pub boards: Vec<BoardId>,
                          pub regimes: Vec<(Jurisdiction, RegimeId)> /* one per jurisdiction the territory enters (r5;
                                                                       was `regime: RegimeId`, which a crossing district cannot use) */,
                          pub agreement: AgreementId,
                          pub basis: CrewDataBasis /* Synthetic (default) | Partner */,
                          pub colour: EvidenceColour /* Gauge §7.2 */ }
// Round 1 typed this field `evidence: EvidenceColour /* Synthetic default */`; "Synthetic" is an origin, not one of
// Gauge's colours, so the origin and the colour are separate fields (as for YardSpec, §17.3; fresh-eyes fix 3).
pub enum CrewDataBasis { Synthetic, Partner }
pub enum BoardKind {
    Pool { turn: TurnRule /* first-in first-out, or a declared variant */, runs: Vec<(TerminalId, TerminalId)> },
    Extra { protects: Vec<BoardId> },     // covers vacancies, mark-offs and extra trains for the boards it protects
    Assignment { job: JobRef /* yard job or local with fixed on-duty time, §17.6 */ },
    Relief { zone: Vec<SegId> },          // relieves trains whose crews reach their limit en route
}
pub struct Board { pub id: BoardId, pub kind: BoardKind, pub district: CrewDistrictId, pub order: Vec<EmployeeRef>, pub call: CallRule }
pub struct CallRule { pub lead: IntQuantileTable /* call to on-duty */, pub rest_option: Option<Tick> /* agreement rest above statute */,
                      pub deadhead: DeadheadRule /* van table by terminal pair | on-train */, pub quiet: QuietRef /* §21103(e) */ }
pub struct Employee { pub id: EmployeeRef /* minted EntityKey; synthetic in simulation */, pub crafts: CraftSet /* Engineer | Conductor */,
                      pub certs: Vec<Certification>, pub territory_quals: Vec<(SegId, Tick /* expires */)>,
                      pub home: TerminalId, pub seniority: u32, pub mark_off: StreamId /* exogenous absence stream */ }
// r6 (CO6-I2-3 (a)): a world's boards and employees are decoded from D4 §14.3's sealed `CrewScenario.boards` and
// `.employees` rows at load; Test Track names no frr-crew type.
pub struct Certification { pub kind: CertKind, pub jurisdiction: Jurisdiction, pub instrument: LawVersionId /* §26 row */,
                           pub issued: Tick, pub valid: (Tick, Tick), pub carried_forward: bool /* SOR/2026-141 s.3(4) */,
                           pub evidence: EvidenceRef }
// r5 (R4 fresh-eyes §3 #9; CO5-I5-2 (c)): Canadian positions added; was `CertKind /* Engineer49Cfr240 | Conductor49Cfr242 */`.
pub enum CertKind {
    Engineer49Cfr240, Conductor49Cfr242,                                 // US, 49 CFR Parts 240 and 242
    CaLocomotiveEngineer, CaConductor, CaTransferHostler,                // SOR/87-150 s.2 and SOR/2026-141 s.2(1)
    CaYardForeman,                                                       // SOR/87-150 only (to 2028-06-30)
    CaYardPerson, CaRemoteControlLocomotiveOperator, CaRailTrafficController,   // SOR/2026-141 s.2(1), from 2028-07-01
    Synthetic(u16),                                                      // scenario-declared, labelled synthetic
}
// The SOR/2026-141 s.6 non-exercise witness: per employee and position, the committed tick the holder last carried out
// that position's duties, from the activity journal plus imported history (§20.6).
pub struct LastPerformed { pub employee: EmployeeRef, pub kind: CertKind, pub at: Tick, pub evidence: EvidenceRef }
pub struct CrewConsist { pub members: SmallVec<[EmployeeRef; 3]>, pub size_rule: CrewSizeRuleId }  // §20.6
```
- **Qualification** is checked by the one roster predicate in §20.6 (r5), including the Canadian certificates and a crossing crew's per-jurisdiction certification.

**What the structures capture (DESIGN).**
- **Pools** turn crews between a home terminal and away-from-home terminals. A crew that ties up away rests at the away terminal, then is called back.
- **Extra boards** protect pools and assignments against vacancies, mark-offs and extra trains. Board size is the main workforce lever (GB-CREW-2).
- **Deadheading.** A crew can travel by van, using a table of times by terminal pair, or on a train.
  - FACT (§21103(b)(4)): deadhead *to* a duty assignment is time on duty for the deadheading crew.
  - Deadhead *from* the assignment to final release is neither on nor off duty (limbo).
- **Mark-offs.** Employee absences are an exogenous stream keyed by (employee, day) under latent-life CRN (§15.10). Two policies therefore face the same absences.
- **One call-lead source (round-2 fresh-eyes Flow B #13; I5 companion edit).** `CallRule.lead` is the only source of the call-to-on-duty lead. D8's S-7 organizational latency covers only the crew office's delay in issuing the call, so the two add in sequence (answer → S-7 → call delivered → `CallRule.lead` → on duty) and the lead is never counted twice (D8 §27.3 trace, S-7 row).
- **Crew-call shape and reservation (DESIGN; round-2 fresh-eyes §4.2 #12; reservation r5, R5 review C item 2).** `CrewCallAction` (§15.8, D8 §27.4 `crew.call/1`) names the job (`AssignmentRef`), employees, requested on-duty time and optional relieved train. The kernel carries it as `ActionBody::CrewCall`. In the `Crew` phase, validate the whole assignment and atomically reserve each named employee under the call's action ID before delivering the call. The reservation uses the checked report-through-release interval, including applicable positioning and turnaround, under the kernel's existing reservation transaction. Reject duplicate members, an overlapping employee commitment, or an unavailable required craft as private non-actuation, `NotApplied(CrewCallConflict)`, RC-722 (§15.8; D8 §31.7; r6, CO6-I5-6 (a); was "a distinct conflict cause where Cab serializes one", an I5 hand-off). RC-721 covers a call blocked by protected rest (§20.5 item 6). Was (r2–r4): delivered or RC-721 only, so two calls could both succeed on one employee before either duty began.
- Keep the reservation in the snapshot. The kernel queues each `ReportForDuty` with the originating call's action ID (§20.5 `DutyEvent`). At report, the event must match the current unused claim for that employee and action, and actual eligibility must still hold, before any duty interval opens. A superseded delivery or duplicate makes no journal write and releases no claim. Cancellation or supersession releases only that call's unused claims. Once duty starts, actual release ends the active assignment. A retry returns the recorded disposition. The actor receives ordinary call or hold reports on their own clocks. §20.5's activity journal records only work that takes place. In BD-0115, restore with the old and replacement reports for the same employee, job and tick still queued: only the replacement can open duty, exactly once (r6, R6 review C item 3; was "recheck its owner" with `ReportForDuty { employee }`, which could not say which call a queued report represents).

### 20.4 Hours of service as rule data

```rust
pub struct HosRegime {
    pub id: RegimeId, pub scope: RegimeScope /* r5; was `jurisdiction: Jurisdiction /* US | CA | MX | scenario */`, where
                                                "scenario" is not a jurisdiction */, pub version: u32,
    pub clauses: Vec<HosClause>,          // each with status and anchor
    pub calendar: CalendarRule,           // month and day boundary, time zone (OPEN-CREW-1)
}
pub struct HosClause { pub id: ClauseId, pub rule: HosRule,
                       pub rows: Vec<LawVersionId>,  // the Rule Book rows this clause implements (§26.3, §26.9)
                       pub status: RuleStatus /* Fact{anchor} | Hypothesis | Open: an evidence label only */ }
// Round-2 fresh-eyes fix 6 (two compliance models). Whether a clause operates is decided by its resolved LawVersion
// rows (§26.3), never by the label. `verify` is the HOS ComplianceMachine of §26.9 (§20.5), and its rows() is the
// union of the regime's clause rows. frr-crew therefore reads frr-regime's row identities, as frr-mow does (§35.2
// note). Was (round 2): `HosClause { id, rule, status }`, with no link to the rows §26.9 says it cites.
// A legal regime cites its jurisdiction (§26.3's `Jurisdiction`); a synthetic regime may reuse one jurisdiction's
// clause shapes for an M1 test without any legal claim (r5; R4 fresh-eyes §1.3 #12).
pub enum RegimeScope { Law(Jurisdiction), Synthetic { shaped_on: Option<Jurisdiction>, variant: ScenarioVariantRef } }
pub struct CalendarRule { pub zone: CalendarZone }   // whose civil calendar sets month and civil-day boundaries
pub enum CalendarZone { Fixed(TzRef) /* scenario-declared */, DutyStart /* the zone where the duty period begins, CA s.7.11 */,
                        Unresolved(OpenRef) /* OPEN-CREW-1: blocks the scoped legal claim; never a silent UTC default */ }
pub struct CountSet { pub on_duty: bool, pub limbo: bool, pub other_mandatory: bool, pub scope: CountScope }
pub enum CountScope {
    PerEmployeeCarrier,      // US-A1: per (employee, carrier, month); FRA 77 FR 12408 §§I, IV.B.8, IV.D
    PerEmployeeAllCarriers,  // CA s.7.4: duty in Canada or the United States counts toward the maximum
}
pub struct SeventhDayRule { pub sixth_ended_away: bool /* precondition */, pub rest: Tick /* US: 72 h */, pub at_home: bool }
pub enum CrewSelector { Employees(Vec<EmployeeRef>), CrewOf { train: EntityKey } /* e.g. a wreck or relief train, US-D */ }
pub enum HosRule {
    MaxConsecutiveOnDuty { limit: Tick },                                   // US: 12 h, §21103(a)(2)
    MinOffDutyInPrior24h { min: Tick },                                     // US: 10 consecutive h, (a)(3)
    MonthlyCap { cap: Tick, counts: CountSet },                             // US: 276 h of on-duty + limbo + other mandatory service, (a)(1)
    ConsecutiveDays { days: u8, rest: Tick, at_home: bool, seventh_day: Option<SeventhDayRule> }, // US: 6 days → 48 h home; 7th → 72 h, (a)(4)
    LimboMonthlyCap { cap: Tick, counts: LimboCount /* FraTourElapsed12h (default) | LiteralOnDuty12h (sensitivity) */,
                      exceptions: Vec<ExceptionKind> },                     // US: 30 h, (c)(1)-(2); FRA 77 FR 12408 §V.D.1
    ExcessRest { threshold: Tick },                                         // US: extra rest = (limbo + on duty) − 12 h, (c)(4)
    InterimRest { designated_min: Tick /* 4 h */, away_counts_on_duty: bool, qualifying: Vec<ExceptionKind> }, // (b)(5)-(7)
    QuietPeriod { covers: QuietSet },                                       // no contact during rest, (e)
    EmergencyExtension { extra: Tick, per: Tick, applies_to: CrewRoleSet }, // US: wreck or relief trains, +4 h in 24 h, (d)
    RollingCap { cap: Tick, window: WindowBasis, counts: CountSet },        // CA: 60 h in 7 days, 192 h in 28 days (s.9.1-9.2)
    RestByLocation { home: Tick, away_accommodation: Tick, remote_home_accommodation: Tick, undisturbed: Tick,
                     starts_at: RestStart },                                // CA: 12 h / 10 h / 10 h / 8 h (s.8.1-8.4)
    ResetBreak { min: Tick, nights: u8, night_len: Tick, night_window: (u16, u16) /* local minutes: 22:00-08:00 */,
                 within_days: u8 },                                         // CA freight: 32 h incl. two 8 h nights, begins within any 7 days (s.3.1, s.10.1)
    // r5 (R4 fresh-eyes §1.3 #2, #5–#7): the Canadian extension, night-duty and reporting clauses get their own shapes.
    AdminExtension { max: Tick /* CA s.7.6: 45 min */, activity: ActivitySet /* AdministrativeHandover */ },
    EndOfDutyTransport { counts: ActivitySet /* s.7.7 eligible: end-of-duty AwaitingTransport and Deadhead */,
                         trigger_excess: Tick /* more than 4 h over the maximum */, rest: RestAdjust },
    EmergencyDutyExtension { extra: Tick /* CA s.7.8: 4 h */, cause: ExceptionKind /* CaEmergencySituation */, rest: RestAdjust },
    FurtherSafetyExtension { cause: ExceptionKind /* CaSafetyRisk */, rest_of: ClauseId /* the s.7.8 clause */,
                             mitigation: FatigueMitigationSet /* from the declared fatigue management plan */ },  // s.7.9
    ExtensionReport { within: u8 /* 3 business days */, from: ReportAnchor /* EmergencyEnd */, calendar: BusinessCalendarRef }, // s.7.10
    NightFitness { scheduled_over: Tick /* 10 h */, end_window: (u16, u16) /* local minutes 00:01-06:00 */,
                   sleep_24h: Tick /* 5 h */, sleep_48h: Tick /* 12 h */, kss_max: u8 /* 7 */ },                 // s.7.2
    NightMitigation { window: (u16, u16), min_measures: u8 /* 1 */, kss_trigger: u8 /* 7 */, min_if_triggered: u8 /* 2 */ }, // s.7.3
    Opaque { text_ref: SourceRef },                                         // a clause known to exist but not yet modeled
}
// CA ss.7.7-7.8: the next minimum rest lasts `excess` longer, or until the next `until_local` (08:00 on the duty-start
// clock, s.7.11), whichever extension is shorter. It never moves the rest start (§20.4 DESIGN, below).
pub struct RestAdjust { pub excess_over: Tick /* 12 h */, pub until_local: u16 /* minutes: 08:00 */, pub zone: CalendarZone /* DutyStart */ }
pub enum ReportAnchor { EmergencyEnd, MonthEnd, QuarterEnd }
pub struct HosException { pub kind: ExceptionKind, pub source: ExoEventId /* must be a committed Exogenous event */,
                          pub crews: CrewSelector, pub window: (Tick, Tick),
                          pub ended_by: Option<ExoEventId> } // US-D: the committed "track cleared and line open" event ends it (R3 review C item 6)
pub enum ExceptionKind { WreckOrReliefTrain, Casualty, Accident, TrackObstruction, ActOfGod, Derailment, MajorEquipmentFailure, UnknownUnforeseeable,
                         CaEmergencySituation /* s.3.1 definition; r5 */, CaSafetyRisk /* s.7.9 risk predicate; r5 */ }
// CA s.3.1 excludes these causes from "emergency situation"; an exception citing one is refused at load (RC-132; r5).
pub enum CaNonEmergencyCause { CrewShortage, BrokenDrawbar, LocomotiveMalfunction, EquipmentFailure, BrokenRail, HotBox,
                               Switching, DoublingHill, MeetingTrains, TrainLength }
// R2 review C item 9: a rolling window names its basis, so an implementer cannot subtract 168 or 672 h from each tick.
// Round 1 had `RollingCap { window: Tick }`.
pub enum WindowBasis {
    ElapsedTicks(Tick),                                   // a plain trailing interval (US-style)
    AnchoredDays { prior_days: u8 /* CA: 6 or 27 */, include_current_duty: bool, anchor: DayAnchor, survives_reset: bool },
}
pub enum DayAnchor { CumulativeDutyStart /* CA s.3.1: 24 h from the start of the first duty period of the cumulative duty period */,
                     LocalMidnight { tz: TzRef } }
pub enum RestStart { AtRelease, WhenAccommodationAvailable /* CA application document Q8.4 */ }
```

**The US instance (FACT for the statute and the published FRA interpretation; DESIGN for the reducer; R1 review C item 1).** 49 U.S.C. §21103 (LII text read 2026-11-27), 49 CFR Part 228 and FRA's final interpretations (77 FR 12408, 2012-02-29, effective 2012-05-29; read 2026-11-27) are pinned as **separately versioned instruments** in the Rule Book (§26). Round 0 encoded the statute's literal words only. FRA's interpretation changes three clauses (US-A3, US-A4, US-C1) and how US-B treats interim release; the statutory text is quoted alongside each.

| Clause | Rule | Statute |
|---|---|---|
| US-A1 | Statute: no duty in a calendar month after 276 h "in on-duty time, waiting or deadhead time, or other mandatory carrier service". **Accounting key (R3 review C item 6; FACT from FRA's interpretation, read 2026-11-28).** The limit "applies only to the employee's service for each railroad" (§IV.D), and an employee "would not need to provide a cumulative total of time spent on multiple railroads" (§IV.B.8). So apply 276 h to the union of counted service intervals per (employee, carrier, calendar month), split intervals at the pinned month boundary, and reset at once when the month changes ("the count resets immediately", §V.C.3). Service for another carrier enters only US-A4: the 48 h or 72 h rest must be "unavailable for any service for any railroad carrier" (§IV.B.8). Record FRA's enforcement-discretion cases (§§V.C.1, V.C.2, V.C.4) separately from the statutory pass status. Was (round 2): the statute row only, with no carrier key. | (a)(1); FRA 77 FR 12408 §§I, IV.B.8, IV.D, V.C.1–V.C.4 (the review cited §§IV.B.7, IV.C, V.C; corrected on reading) |
| US-A2 | No more than 12 consecutive hours on duty | (a)(2) |
| US-A3 | At least 10 consecutive hours off duty during the prior 24 hours. Under FRA's fresh-start interpretation, "the prior 24 hours" ends when the employee reports: the check runs over the 24 hours before a fresh tour begins, and within the resulting tour window both the consecutive and the broken-service duty budgets are enforced. | (a)(3); FRA 77 FR 12408 §IV.A |
| US-A4 | After starting an on-duty period on each of 6 consecutive days: 48 consecutive hours off at the home terminal. A seventh day only if the sixth day's final period ended away from home, then 72 h at home. Collective bargaining, pilot programs and waivers can vary this; each branch is applied on its own evidence. Under FRA's interpretation a "day" is the 24-hour period measured from the prior final release, so a new start within 24 elapsed hours of the prior final release continues the series, whichever side of midnight it falls on. | (a)(4); FRA 77 FR 12408 §IV.B (effective 2012-05-29) |
| US-B | Duty starts at report and ends at final release. The reducer preserves four distinct events: report, release from the assignment, interim release and final release. Deadhead to an assignment is on duty; deadhead from it to final release is limbo. Interim rest away from a designated terminal, or under 4 h at one, is on duty. A qualifying interim release (at least 4 h at a designated terminal) suspends accrual without starting a new tour. Interim rest of at least 4 h with food and lodging is not on duty when a casualty, track obstruction, act of God, or unforeseeable derailment or major equipment failure prevents reaching the designated terminal; for such an alternative location under (b)(7) the stated cause, duration and facilities are each evaluated. | (b)(1)-(7); FRA 77 FR 12408 |
| US-C1 | Statute: no more than 30 h per calendar month spent "waiting for deadhead transportation" or "in deadhead transportation from a duty assignment to the place of final release, following a period of 12 consecutive hours on duty", "not including interim rest periods". **Default reading (FRA 77 FR 12408 §V.D.1):** the cap accrues all waiting and final-release deadhead time that occurs more than 12 hours after the beginning of the duty tour, minus time in statutory interim periods of release. In FRA's example, 11 h 30 min on duty followed by 3 h of waiting and deadhead to final release contributes 2 h 30 min to the cap. Charged intervals are split at calendar-month boundaries. The historical 40 h limit applies only in its dated window (it expired 2009-10-15; 30 h since 2009-10-16). | (c)(1); FRA §V.D.1 |
| US-C2 | The limbo limits do not apply when the train is delayed by a casualty, accident, act of God, derailment, major equipment failure that prevents the train from advancing, or a cause unknown and unforeseeable. The exclusion applies to the US-C1 cap branch only; US-C4 additional rest remains due (FRA §IV.E.6). | (c)(2); FRA §IV.E.6 |
| US-C3 | Statute: each instance beyond the (c)(1) limits is reported to the Secretary. **Reportability (R3 review C item 6; FACT, 49 CFR §228.19, official annual CFR on govinfo, 2025 edition, read 2026-11-28).** Report within 30 days after the end of the calendar month, except where (h) applies ((a)). The train-employee instances to report include the 276 h and limbo limits ((b)). One FRA Form F-6180-3 per instance ((f)); (g) allows electronic signatures. Under (h), the exception for a railroad with an electronic recordkeeping system under subpart D needs that system to hold the employee's explanation and the railroad's analysis, with FRA access. **DESIGN.** Evaluate reportability independently of the cap and rest dispositions, and resolve the applicable §228.19 category and filing path, including the evidence the (h) exception needs. A cap exception, a reportable instance and a filed report are three distinct outcomes, each with its own due event. | (c)(3); 49 CFR §228.19(a), (b), (f), (g), (h) |
| US-C4 | If limbo plus on-duty time exceeds 12 h, additional off-duty time equal to the excess. In FRA's example (11.5 h + 3 h) that is 2.5 h. | (c)(4) |
| US-D | **FACT (LII, read 2026-11-28).** A wreck or relief train crew may stay on duty "not more than 4 additional hours in any period of 24 consecutive hours when an emergency exists and the work of the crew is related to the emergency", and "an emergency ends when the track is cleared and the railroad line is open for traffic". **DESIGN (R3 review C item 6).** The allowance covers only activities whose cause cites the qualifying emergency, over 24 elapsed hours, and ends at the earlier of the exception window's end and its committed `ended_by` event. Was (round 2): "up to 4 additional hours in any 24-hour period during an emergency", with no related-work or end condition. | (d) |
| US-E | Protect the statutory minimum off-duty interval, qualifying interim rest and US-C4 additional rest from disruptive carrier contact, subject to the emergency notification provision and the pinned FRA interpretation. The US-A4 home-terminal availability interval has its own predicate. Was (r0–r4): "No communication with the employee during statutory rest, qualifying interim rest or additional rest, except in an emergency" (r5, R5 review C item 10) | (e), FRA 77 FR 12408 §§IV.C, V.A |

**The Canadian instance (FACT for the published text; DESIGN for the implementation; R1 review C item 9).** Round 0 had no text (DR:272 only) and kept every CA clause `Opaque`. The rules are now read.
- **FACT (Transport Canada, Duty and Rest Period Rules for Railway Operating Employees, page modified 2026-04-29, read 2026-11-27).**
  - The rules have Parts A-E. For freight, Parts A-C took effect 2023-05-25, Part D 2021-11-25 and s.5 2022-11-25. (The review said Parts A-D; the instrument has a Part E.)
  - **Passenger (re-read 2026-11-28, page modified 2026-04-29; R3 carry-over CO3-6).** For passenger railway companies, Parts A, B (except s.5) and C took effect **2024-11-25**; s.5 (2022-11-25) and Part D (2021-11-25) carry no separate passenger date. Part E (phased compliance, s.14) states the same phasing relative to the Minister's approval: Part D 12 months after approval, s.5 24 months, and Parts A-C except s.5 30 months for freight and 48 months for passenger. The regime registers the passenger effectivity separately, so a passenger scenario dated between 2023-05-25 and 2024-11-25 does not apply the freight effective date.
  - s.3.1: the duty period **includes** deadheading and time "waiting for re-crews or transportation". This is structurally unlike the US, where post-assignment waiting and deadhead are limbo.
  - **FACT** (Transport Canada rules page and application document, read 2026-11-28; r4). s.7.1 sets a 12 h maximum duty period. s.7.6 allows "up to 45 minutes to complete administrative duties and provide information to subsequent crews", and the application document counts that time in the cumulative duty limit. s.7.7 covers end-of-duty deadheading and waiting for a recrew or transport: where the maximum is "exceeded by more than 4 hours, the subsequent minimum rest period is extended by the amount of time by which the duty period exceeds 12 hours, or until 08:00, whichever extension is the shortest". The eligible deadhead and wait time still counts in the cumulative duty limit; the application document's example is a 17 h duty period (including wait time and deadheading) whose next minimum rest is extended by 5 h or until 08:00, whichever is sooner. ss.7.2–7.3 (night-duty fitness and mitigation) are below (r5).
  - **FACT (re-read 2026-11-28, r5).** s.7.8 allows a duty period to exceed the maximum by up to 4 h in an emergency situation, and "the subsequent minimum rest period is extended by the amount of time by which the duty period exceeds 12 hours", or until 08:00, whichever is shorter. s.7.9: "Notwithstanding section 7.8, an employee's duty period may be further extended where there is a risk to safe railway operations, the safety of the employees, passengers or the public", "if the subsequent minimum rest set out in section 7.8 is provided" "and additional mitigation measures are implemented in accordance with the railway company's fatigue management plan". s.7.9 states no length. s.7.10: extensions "shall be documented and reported to Transport Canada within 3 business days after the end of the emergency situations", describing the emergency, its resolution and each affected employee's duty duration. s.3.1 defines an "emergency situation" as "a sudden or unforeseen situation where injury or harm has been sustained, or could reasonably be sustained", and excludes "crew shortages; broken draw bars; locomotive malfunctions; equipment failure; broken rails; hot boxes; switching; doubling hills; meeting trains; train length". The rules do not define "business day". (Was, r3: one line naming ss.7.6–7.10.)
  - **DESIGN (r4; terms pinned r5, R4 fresh-eyes §1.3 #4–#7).** The forward guard and independent verifier check the activity, clause and evidence for each extension. A waiting or deadhead extension gives no additional operating margin, so a single "extended duty deadline" never authorizes more train operation. Preserve gross duty and the cumulative contribution independently of the subsequent rest adjustment. The terms:
    - **Eligible s.7.7 time** is end-of-duty `AwaitingRelief`, `AwaitingTransport { TowardFinalRelease }` and `Deadhead { TowardFinalRelease }` activity after the last operating or work activity of the duty period (§20.5). s.7.6's `AdministrativeHandover` is its own clause, capped at 45 min. It counts in gross duty, in the s.7.7 excess and in the cumulative limits (application document), but it is not s.7.7 time. Any operating or work activity after eligible time ends eligibility for that duty period.
    - **Rest start and end.** The start is `RestStart` under s.8 and Q8.4: final release, or room availability when away. `RestAdjust` changes only the end: base end = start + the s.8 minimum. The excess candidate is base end + (gross duty − 12 h). The 08:00 candidate is the first 08:00 at or after base end on the duty-start clock (s.7.11: "the applicable time zone at the location where the employee begins their duty period"). The rest ends at the earlier candidate, never before base end. This reading is DESIGN (drafter-chosen). Rule Book registers it as D7 §26.9's "08:00 reading" row, which `RestAdjust` cites by digest (BD-0287), and a contrary TC interpretation replaces it (r6, CO5-I4-7 (b); was "registers it as an interpretation row under §26.9 (I4)").
    - **s.7.9 predicate.** A `CaSafetyRisk` exception cites a committed exogenous event whose declared class is a risk to safe railway operations or to the safety of employees, passengers or the public. It holds only while the s.7.8 rest is scheduled and a `FatigueMitigationSet` from the declared plan has evidence. Because s.7.9 states no length, the extension lasts only until the cited event's committed end (`ended_by`). An open-ended risk keeps the legal claim unresolved under GATE-CREW-4.
    - **Business days.** The calendar is pinned Rule Book data, D7 §26.9's business-calendar reading row (`BusinessCalendarRef`: weekdays minus the declared holidays of the reporting office's province, in that office's zone), which `ExtensionReport.calendar` cites by digest (r6, CO5-I4-7 (b)). The report is due at the end of the third business day after the civil day on which the emergency's committed end falls. The calendar is DESIGN, because the rules leave the term undefined.
  - **Fixture (r4; expected values r5; WP-50 implementation work feeding BD-0233 and GATE-CREW-4).** Use identical 12 h operating prefixes, followed by 4 h eligible waiting, 5 h eligible waiting and deadhead, or additional operation. The first does not trigger the s.7.7 rest adjustment (exactly 4 h is not "more than 4 hours"). The second counts 17 h of duty and uses the prescribed shorter rest extension. The third cannot use s.7.7. A generic 16 h cap that rejects the second case fails, and so does an extension that lets the third case keep operating. **Expected values (DESIGN; base rest from s.8.1 and s.8.3).**
    - Duty starts 04:00 and final release is at home at 21:00 (17 h). Base end is 09:00. The excess candidate is 14:00, and the 08:00 candidate is a day later, so the rest ends at 14:00.
    - Duty starts 02:00 and final release is away at 19:00 with a room available. Base end is 05:00. The excess candidate is 10:00 and the 08:00 candidate is 08:00, so the rest ends at 08:00.
    - Repeat the 02:00 case with the duty starting one zone east of release: 08:00 on the duty-start clock is 07:00 at the rest location. A release-zone clock that answers 08:00 local fails.
    - An emergency ending Friday 14:00 with no holidays has its report due at the end of Wednesday. With the Monday a declared holiday, it is due at the end of Thursday. An anchor at the employee's release fails.
    - An exception citing a `CaNonEmergencyCause` (for example a hot box) is refused at load (RC-132).
  - s.7.4 counts duty periods worked "in Canada or the United States" toward the maximum. s.7.11 uses the time zone where the duty period begins.
  - Rest: s.8.1 (12 h at home), s.8.2-8.3 (10 h in accommodation away from home), s.8.4 (8 h undisturbed).
  - Cumulative limits: s.9.1 (60 h in any 7 days) and s.9.2 (192 h in any 28 days). s.9.3 covers reset-break exceedances, with quarterly reports and emergency limits. s.10.1 requires a freight reset break (32 h, including two 8 h night periods).
  - **FACT (r5, R5 review C item 9).** Section 5 sets fitness-for-duty obligations. For a duty period scheduled for more than 10 h and scheduled to end in the 00:01–06:00 window, §7.2 requires the fitness report under the company's fatigue management plan, with at least 5 h sleep in the preceding 24 h, at least 12 h in 48 h, and a Karolinska Sleepiness Scale score of 7 or lower. Section 7.3 requires at least one applicable mitigation during the window for a covered employee and at least two for an employee whose score is 7 or higher during the window. Was (r1–r4): "s.5 sets fitness-for-duty obligations (sleep and a sleepiness-scale check)" and "ss.7.2–7.3 add night-time mitigations".
  - **DESIGN (`NightFitness`, `NightMitigation`).** Pin scheduled end and duration, the duty-start time basis, the declared fatigue management plan, and the qualified fitness and mitigation evidence. Check the §7.2 predicate at assignment. Check the realized §7.3 mitigations on the actual interval, with evidence for each credited measure. Preserve the fact that triggers each check when the actual end differs from the schedule. Keep underlying person-level evidence restricted under §20.1. The §20.7 policy diagnostic supplies no compliance evidence.
  - **Fixture (GATE-CREW-4, WP-50 and BD-0233).** Compare exactly 10 h with more than 10 h ending at 05:30. On the covered job, test a valid §7.2 report and a score of 7 during the mitigation window with one and two distinct eligible measures. Also test a missing report and the same scheduled job ending late in realization. A single generic mitigation flag and an actual-end-only applicability check must fail. Findings are released under the existing report contract.
- **FACT (re-read 2026-11-27; R2 review C item 9, with corrections).** The round-1 summary above omits branches that change when a relief crew is needed:
  - s.3.1 defines a "day" as "a period of 24 hours beginning at the start time of the first duty period assigned to an employee" as part of the employee's cumulative duty period. It defines the freight reset break as at least 32 h continuously free from duty, including two 8 h periods undisturbed by the company that begin and end between 22:00 and 08:00, and "accommodation" as "a single-occupancy room with a bed that has a lockable door" plus features set by the company's fatigue-management process.
  - Rest: s.8.1 requires 12 h at the home terminal. s.8.2 requires 10 h in an accommodation at a home terminal located at a remote worksite, and s.8.3 requires 10 h in an accommodation when not at the home terminal. s.8.4 requires 8 h undisturbed within each rest period. (The review called the s.8.2 case a "remote home terminal".)
  - Cumulative: s.9.1 bars assigning a duty period that would take the employee past 60 h in any 7 consecutive days, and s.9.2 past 192 h in any 28 consecutive days. s.9.3 allows (a) a duty period beyond those limits when the employee will return to the home terminal for a reset break, with quarterly reports to the Minister, and (b) continuation during emergency situations beyond 60 h in 7 days, 112 h in 14 days or 192 h in 28 days.
  - s.10.1: freight companies provide a reset break "that begins within any consecutive 7 days".
- **FACT (Transport Canada application document, read 2026-11-27).** The cumulative calculation uses all duty periods in the previous 6 or 27 days plus the hours of the current duty period. The limit is rolling and is not affected by the reset break. Under Q8.4, when an away employee's room is not available, the minimum rest period does not begin until a room is available for use. The application document is an interpretation source, registered and versioned separately from the rules.
- **DESIGN.** Register the freight effective dates. Encode the duty-period definition, normal duty and its extensions, end-of-duty transportation and waiting, home and away rest and accommodation, the cumulative windows and the reset-break branches. Preserve the duty-start time-zone rule (s.7.11) and import US duty history under s.7.4. Represent the night-time fitness and mitigation, emergency, extension and reporting branches as explicit applicable predicates. Each unencoded or unsupported branch is marked unresolved. An applicable unresolved branch blocks that scoped legal claim under GATE-CREW-4, and no CA-regime output is used on a real network until its applicable clauses are encoded and tested.
- The same primitives as the US (maximum duty, minimum rest, cumulative limits) cover most of it. The duty-period definition, home and away rest, rolling 7- and 28-day windows and the reset break need their own clause types (`RollingCap`, `RestByLocation`, `ResetBreak`). **r5:** so do ss.7.2–7.3 and 7.6–7.10 (`NightFitness`, `NightMitigation`, `AdminExtension`, `EndOfDutyTransport`, `EmergencyDutyExtension`, `FurtherSafetyExtension`, `ExtensionReport`, with `RestAdjust`), so the round-1 HYPOTHESIS that no further types were needed is refuted and retired.
- **Builders and milestones (DESIGN; r5, R4 fresh-eyes §1.3 #1, #3, #11–#12).**
  - **Base clauses before extensions.** The base Canadian rows are ss.3.1, 7.1, 7.4, 7.11, 8.1–8.4, 9.1–9.3 and 10.1. s.7.7's rest adjustment needs the s.8 rows. A base-clause bead in WP-50 builds them before BD-0287, with the existing anchored-day, accommodation and cross-border cases. D7 §26.9 holds the `LawVersion` clause rows (I4): the base rows above plus s.5 and ss.7.2–7.3, and the ss.7.6–7.11 extension rows; each `HosClause.rows` cites them. BD-0304 encodes the base rows, including s.5 and ss.7.2–7.3, in `plan::deadline` and `verify`, and BD-0287 the extensions (r6, CO5-I4-7 (b), CO5-I6-3 (e); was "I4 writes the `LawVersion` rows in §26.9, and I6 adds the bead", both now done).
  - **Ownership of the `frr-crew` branches.** WP-50 owns the Canadian branches that BD-0287 adds to `frr-crew`, through WP-20's pinned-rule-data interface. These are the `plan::deadline` and `check` branches, and the separately authored `verify` branch. They are two beads, so PO-CREW-8's independently written verifier survives (I6).
  - **M1 runs no Canadian law.** BD-0115's and PO-DET-2's cross-border duty-scope cases run at M1 on a `RegimeScope::Synthetic { shaped_on: Some(Ca) }` regime (D7 §26.3's `Jurisdiction` variant; r6, CO5-I4-7 (f), CO5-I6-3 (d); was `Some(CA)`), labelled synthetic, with no legal claim. The same cases on the admitted Canadian rows run under GATE-CREW-4 at M3, after BD-0233. So the M1 exit does not hang on a WP-50 input. OPEN-REG-8's due milestone (M2 in App. D) moves to M3 with WP-50 (I4, I6 and D9's owner).
- **DESIGN (named bases and inputs; R2 review C item 9).** `RollingCap` names its window basis (`WindowBasis::AnchoredDays { prior_days: 6 | 27, include_current_duty: true, anchor: CumulativeDutyStart, survives_reset: true }` for s.9.1–9.2). The reducer stores the Canadian duty-day anchor and its governing time basis (s.7.11), the per-day duty history, the terminal class (ordinary home, remote-worksite home, away), final release, arrival at the rest facility, room availability and the undisturbed intervals. Minimum rest and the reset break are evaluated separately from cumulative duty, each with its own deadline witness. s.9.3's return-home and emergency branches are encoded separately with their scope and reporting. Without these inputs an agent could call a relief crew too early, or too late, even though every recorded tour is within the individual duty limit.
- **DESIGN (history).** Import enough history to reconstruct the complete anchored window and the outstanding rest obligations. Where history is insufficient, record the missing support under GATE-CREW-4. Carrier fatigue-management procedures need their own evidence. ID-10's refusal of a Mexican assignment without a loaded profile governs that separate jurisdiction.
- **The Canadian cases of T-KERN-14 (run under GATE-CREW-4 once BD-0233 admits the CA rows, not at M1; R3 review C item 1, round-2 fresh-eyes fix 6).** GATE-CREW-2's M1 receipt covers the US and synthetic cases only, because BD-0088 refuses CA and MX rows unless they are FACT and encoded. Put duty across a time-zone change, with an off-midnight duty-day anchor and a valid reset break. The cumulative count must still include the eligible pre-break duty and the applicable US history under the Canadian projection (s.7.4). Delay the away lodging after final release, then compare with an ordinary home release and a remote-worksite home case. A UTC-midnight bucket, a clear-on-reset counter and a start-rest-at-tie-up rule must each fail.
- **Sources.** [Transport Canada Rules](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees) and [application document](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees-application-document).

**The Mexican instance (OPEN; ID-10, OPEN-CREW-3, which ID-10 calls OPEN-CREW-MX).**
- **FACT (Ley Federal del Trabajo, última reforma DOF 14-05-2026, read 2026-11-27).** Art. 248: collective contracts may stipulate that train-crew workers (*trabajadores trenistas*) serve on the basis of trips in one or two directions. Art. 252: working days follow the needs of the service and may begin at any hour of the day or night. Neither sets numeric duty or rest limits.
- **FACT (the general rules the rail chapter imports; r7, DR P-01; official consolidated LFT, diputados.gob.mx, headed "Última Reforma DOF 14-05-2026", read 2026-11-28 with a plain client).** Art. 181: "Los trabajos especiales se rigen por las normas de este Título y por las generales de esta Ley en cuanto no las contraríen." So the rail chapter cannot be read alone. The general working-time rules are arts. 58–69, several reformed by the decree of DOF 01-05-2026 (in force that day, transitorio Primero): art. 59 as amended sets "cuarenta horas semanales"; art. 61 sets a daily maximum of eight hours by day, seven by night and seven and a half mixed; art. 66 as amended caps extraordinary work at twelve hours a week, in up to four hours a day on at most four days; art. 69 grants at least one paid rest day for every six days worked. The decree's transitorio Segundo phases art. 59's weekly maximum from 1 January of each year: 48 (2026), 46 (2027), 44 (2028), 42 (2029), 40 (2030); transitorio Cuarto phases art. 66's weekly overtime: 9, 9, 10, 11, 12 for the same years. So on 2026-12-31 the effective weekly maximum is 48 h and on 2027-01-01 it is 46 h; art. 59's body alone (40 h) is wrong for both. **HYPOTHESIS (read by neither I3 nor I4):** SCJN isolated thesis 242875 treats onboard rest for specified train-crew categories under arts. 248 and 252 as an exception to the ordinary effective-time treatment. sjf2.scjn.gob.mx served I4 a bot challenge, and no workaround was tried (CO7-I4-10 (a)). I4 owns its reading and its isolated, category-specific scope (D7 §26.3, an `Interpretation` row).
- **DESIGN (ID-10, amended r7 with this section's wording; composed profile r7, DR P-01; ID-58 (b)).** Arts. 248 and 252 are registered as source leads with their actual scope. A Mexican assignment needs a **declared, versioned rule profile**, and a profile that claims legal scope is a **composed** profile from Rule Book (D7 §26.3 and §26.9, I4): the general LFT provisions imported by art. 181, the rail-specific provisions of arts. 246–255, the transitory schedule in effect on the duty date, the applicable collective-agreement terms (`CollectiveAgreement` rows) and any admitted interpretive exception (`Interpretation` rows), each a separate dated row. This section consumes that profile; it does not compose it. A scenario may supply unresolved operational parameters or stricter limits, never a silent replacement of an applicable statutory baseline. The profile's applicability receipt is D7 §26.3's `MxApplicabilityReceipt`: it states the employee category, the work and rest classification, the temporal regime and each exception relied on, as one entry per `MxLegalPremise` (GeneralRows, TransitoryInEffect, RailRows, EmployeeCategory, WorkTimeClassification, EffectiveTimeTreatment, Exception, ScenarioParameterNoLooser, UnreadPremise; CO7-I4-10 (a)). An unsupported conflict stays explicit. A synthetic profile stays labelled synthetic and makes no legal claim. Two refusals keep two failures apart: no profile loaded is **RC-406** ("crew assignment under a regime with no crew-duty profile loaded", D8 §31.7; unchanged in meaning); a legal-scope profile whose `MxApplicabilityReceipt` lacks, or marks `UnreadPremise` on, an `MxLegalPremise` the assignment needs is **RC-415**, with the plan-time finding `LegalPremiseMissing`. **Ruling ID-58 (b):** RC-415 is the single code for this case and an active refusal now; D7 §26.9's interim `Unresolved` record and any RC-140 for the same case are withdrawn by I4. The plan does not impose a universal eight-hour cap on Mexican train crews: whether a tour's onboard rest counts as effective time depends on category and on the admitted interpretation, so a rigid cap would refuse lawful arrangements as surely as a bare loaded file admits unlawful ones. If no applicable rule is loaded, the kernel **refuses the Mexican crew assignment**. Round 0's default (a scenario-declared regime labelled synthetic, run regardless) is replaced. Was (r2–r6): "Neither sets numeric duty or rest limits", read as making the scenario-supplied profile the only source of a numeric baseline.
  - **Fixture (with I4's §26.9 rows; GATE-CREW-4).** Identical role and work facts pinned on 2026-12-31 and 2027-01-01: the weekly rule must change from 48 h to 46 h under transitorio Segundo. A scenario-only 12 h a day, 60 h a week profile with no agreement or exception witness cannot pass legal-scope applicability (RC-415), and passes only as a labelled synthetic run. An admitted onboard-rest interpretation, applied to a category inside its scope and to one outside it, gives different classifications for the stated reason. Green control: an evidenced composed profile on an ordinary tour passes. Mutants: art. 59's body-only 40 h rule must fail the 2026 case; a check that accepts any loaded profile must fail the 60 h case. **`gen:shortline-mx/v1` (r6, CO5-I2-4 (d)).** The Mexican world family's card (D4 §14.4; BD-0308) supplies this profile as a declared, versioned `RegimeScope::Synthetic` regime: scenario data labelled synthetic, with no legal claim. Until the card carries it, the family cannot seal for crew-scored tasks, and no result transfers to a real Mexican duty regime.
- **Code and trigger (round-2 fresh-eyes fix 4 / Flow B #14; D8 §31.7).** The refusal is **RC-406** (4xx, actor-visible). Trigger: a crew assignment whose duty interval falls under the Mexican regime when the task's rule pack loads no declared, versioned Mexican crew-duty profile. The assignment may be a `crew.call/1` answer, a default heuristic's call or a plan's crew assignment (§16.6 `check::plan`). It is checked in three places with one rule (`check::regime_loaded`, §20.5): at proposal on the actor-visible rule pack, which needs no truth (in real modes `frrd`'s validator refuses before any draft); at kernel actuation, as a defence that should never fire, recorded under the same code in the trainer and evaluation channels; and at scenario load, where an initial state that already has such a crew on duty is an infeasible initial state (RC-131, §15.8). **r7 (DR P-01).** The same predicate, in the same three places, then checks a legal-scope profile's `MxApplicabilityReceipt` (D7 §26.3) for each `MxLegalPremise` the assignment needs: its employee category, work and rest classification, duty date and cited exceptions; a missing premise is RC-415 (4xx, actor-visible, computable from the rule pack and the assignment alone), never RC-406, so a scenario author can tell "no rules" from "rules without a stated basis". A `RegimeScope::Synthetic` profile skips the receipt check and keeps its synthetic label.
- Later legal qualification resolves the relevant labour instruments, the operator's collective agreement and permissions against the assignment. The same activity schema (§20.5) supports a future Mexican module without cloning US values or closing the OPEN item early.

**Emergency provisions are scenario inputs (DESIGN; C-B2-02).**
- A `HosException` must reference a committed `Exogenous` event of a qualifying class, for example a scenario-declared derailment or wreck, with its window.
- No actor verb or action field can create an exception. A scenario exception that cites a non-qualifying event is refused at load (RC-132, 1xx domain-law family). The verifier re-checks provenance independently (PO-CREW-3).
- **Why.** An emergency extension that a policy could declare would let it buy four free hours whenever convenient. That is the cheapest reward hack in the crew domain.

**Interpretation flags (DESIGN / OPEN; amended by R1 review C item 1).**
- Round 0 carried two readings as declared variants until FRA interpretation resolved them (OPEN-CREW-5). The first is now resolved by FRA's published freight interpretation (77 FR 12408 §V.D.1).
  - **US-C1 below 12 h (resolved; DESIGN default; ruled by ID-52, which amends ID-28 item 2).** The default is FRA's reading: limbo accrues toward the 30 h cap once the tour passes 12 elapsed hours, whether or not on-duty time itself reached 12 h. The literal reading (no accrual unless on-duty time reached 12 consecutive hours) is kept only as a **labelled sensitivity** and as a **planted verifier defect**. Without this, a policy could look cheaper by relieving crews just short of 12 h and shifting the delay into transportation.
  - **Yard roles under §21101(5)** remain OPEN-CREW-5.
- Results report the legal instrument version and any scenario variant used.
- **T-KERN-14 additions.** The fixture reproduces FRA's 11.5 h duty plus 3 h limbo example, with three outputs for the same tour: 14.5 h toward US-A1, 2.5 h toward US-C1 before any qualifying exclusion, and 2.5 h of US-C4 additional rest. It adds a qualified interim release, a tour that straddles a calendar-month boundary, and fresh tours that start immediately before and exactly at the 24 h boundary after final release. With a qualified US-C2 exclusion the cap branch is excused while US-C4 additional rest remains due. Any applicable excess-service report obligation is recorded with its discharge; an exception, a recorded exceedance and a timely report discharge distinct obligations.

### 20.5 Actual duty: the log, the guard and the verifier

```rust
pub enum DutyClass {
    OnDuty(OnDutyKind /* Train | DeadheadTo | OtherService | InterimRestCounted */),
    Limbo(LimboKind /* AwaitingDeadhead | DeadheadFrom */),
    InterimRest { qualifying: Option<HosExceptionId> },
    OffDuty { at: TerminalId, home: bool }, AdditionalRest { cause: ClauseId },
}
pub struct DutyInterval { pub employee: EmployeeRef, pub class: DutyClass, pub from: Tick, pub to: Tick,
                          pub train: Option<EntityKey>, pub cause: Option<CauseRef> }
pub struct DutyLog { pub employee: EmployeeRef, pub intervals: Vec<DutyInterval> }  // contiguous, non-overlapping (PO-CREW-2)

// R1 review C item 9: the persisted record is a factual ActivityJournal per employee: activity, interval, carrier,
// duty tour, job, jurisdiction and location, release or accommodation, and cause evidence. A DutyLog is a versioned
// projection of that journal for one regime's verification (US limbo is a US classification, not a stored fact),
// or for an explicitly named pay basis.
pub struct ActivityRecord { pub employee: EmployeeRef, pub activity: ActivityKind, pub from: Tick, pub to: Tick,
                            pub carrier: RailroadId, pub tour: TourId, pub job: Option<JobId>, pub jurisdiction: Jurisdiction,
                            pub location: LocRef, pub release: Option<ReleaseKind /* Interim | Final | Accommodation */>,
                            pub cause: Option<CauseRef> }
// Factual activity, never a regime classification (round 2, fresh-eyes fix 3; R2 review C items 2 and 9). Each
// regime's projection decides what counts as duty, limbo or rest.
pub enum ActivityKind {
    Operating { train: EntityKey }, YardOrLocalWork { job: JobId }, Securement { train: EntityKey },
    AwaitingTransport { purpose: TransportPurpose }, Deadhead { to: TerminalId, purpose: TransportPurpose },
    AwaitingRelief { train: EntityKey } /* on the train, waiting for a re-crew (CA s.7.7); r5 */,
    AdministrativeHandover /* paperwork and information to subsequent crews (CA s.7.6); r5 */,
    OtherMandatoryService { cause: CauseRef },
    InterimRelease, AwaitingAccommodation /* released, room not yet available (CA Q8.4) */,
    Rest { at: TerminalId, accommodation: bool },
}
// Crossing crews (r5, R4 fresh-eyes §3 #9): the kernel closes the open ActivityRecord and opens a successor at the
// committed border-node passage, so every record has one `jurisdiction`. Both records keep the tour, job and carrier.
// Each applicable regime projects the whole journal and counts the records its CountSet admits (CA s.7.4 counts US
// duty). The guard takes the earliest binding deadline across the regimes the proposed suffix enters.
// R3 review C item 6: the purpose comes from the ordered movement instruction, so `to` alone never has to tell
// transport to an assignment (US: on duty) from transport toward final release (US: limbo). Was: `Deadhead { to }`.
pub enum TransportPurpose { ToAssignment, TowardFinalRelease, Other }
pub fn project(journal: &[ActivityRecord], r: &HosRegime) -> DutyLog;   // frr-crew::project (r7, DR OP-11; was hos::project); one per applicable regime

// Module layout (round-2 fresh-eyes fix 6, §1.4 #5 and #8; made structurally data-only r7, DR OP-11).
// `frr-crew::hos` is schema-only: immutable factual types and pinned clause data, with no function that classifies or
// projects: ActivityRecord, ActivityKind, ActivityJournalView, OpenActivity, CrewContact, HosRegime, HosClause,
// HosException, Variants, the DutyLog and DutyInterval value types and DutyHistory. Plain constructors, accessors,
// Eq/Ord and decode are allowed; nothing in `hos` maps an activity to a duty class.
// `frr-crew::project` holds the forward projection (`project`, the guard's classifier and counters). `plan`, `check`
// and `roster` import `hos` and `project`; `check` also uses `plan`; `roster` (§20.6, the one crew-eligibility
// predicate, r5) imports `plan`, and `check::call` calls it.
// `verify` imports `hos` only and owns its own classifier (`verify::classify`). It imports neither `project`, `plan`
// nor `check`, nor any guard classifier or counter.
// Enforcement is symbol-level, not module-level: the check-deps rule resolves every path `verify` reaches (direct
// calls, `use` aliases, re-exports through `hos` or any other module, generic or trait-dispatched helpers, macros)
// and fails if any resolves into `project`, `plan` or `check`. A shared enum or unit type from `hos` stays legal.
// Was (r2–r6): `hos` also held `project`, so a module rule forbidding verify → plan/check still allowed
// verify → hos::project, the very classifier the verifier must not share.

pub mod plan {   // forward-looking; the kernel guard (§15.9) and `check` use it
    // Projects each prefix through `project::project` internally, so `verify` stays independent (PO-CREW-8; r7 was `hos::project`).
    pub fn deadline(prefixes: &[ActivityJournalView<'_>], proposed: &DutyProposal,
                    r: &HosRegime, ex: &[HosException], v: &Variants) -> DutyDeadlines;
}
// One factual prefix per required employee, cut at the same committed key.
// `suffix` uses the journal's activity vocabulary and includes the required work through final release.
pub struct DutyProposal {
    pub at: EventKey, pub suffix: Vec<ActivityRecord>,
}
// `DutyDeadlines`, because `Deadline` is §27.8's SimDeadline | WallDeadline (was `-> Deadline`, r1-r2).
// Was (r3): `deadline(log: &DutyLog, …, at: Tick)`, which had no candidate activity, so a clean prefix
// implied a permitted start (r4 review C item 2).
pub struct DutyDeadlines { pub at: Tick, pub per_employee: Vec<EmployeeDeadlines> }   // one entry per required employee
pub struct EmployeeDeadlines {
    pub employee: EmployeeRef, pub carrier: RailroadId,
    pub start: StartDecision,                    // may this employee start or continue the activity at `at`
    pub operating: Option<ClauseDeadline>,       // stop moving by: the earliest binding operating limit
    pub final_release: Option<ClauseDeadline>,   // be released by, including the outgoing crew's remaining required work
    pub margins: Vec<(ClauseId, Tick)>,          // time left under each applicable clause at `at`
}
pub enum StartDecision { Permitted, Refused { clause: ClauseId, earliest: Option<Tick> } }
pub struct ClauseDeadline { pub at: Tick, pub clause: ClauseId, pub rows: Vec<LawVersionId>, pub witness: Vec<EventKey> /* the facts it rests on */ }

pub mod check {  // actor-visible predictions on delivered timekeeping; never reads the truth journal
    /// The RC-402 producer (§15.8; D8 §31.7 row 402). Projects the recipient's delivered timekeeping under the pinned
    /// rows, evaluates the call through the job's planned end, and on refusal returns the ranked repairs it evaluated.
    pub fn call(view: &DeliveredTimekeeping, call: &CrewCallAction, r: &HosRegime, ex: &[HosException])
        -> Result<DutyDeadlines, HosRefusal>;
    /// Gym compiles the candidate on the delivered cut. Truth compiles it separately. Both use the §20.5 forward query.
    /// Was (r1–r4): `movement(view, crew: &CrewConsist, envelope_end: Tick, r, ex)`, one endpoint for the whole crew,
    /// which two proposals with different operating and securement splits could share (r5, R5 review C item 1).
    pub fn movement(view: &DeliveredTimekeeping, proposed: &DutyProposal, r: &HosRegime,
                    ex: &[HosException], v: &Variants) -> Result<DutyDeadlines, HosRefusal>;
    /// The §16.6 checker's crew predicate: planned crew assignments against the regime (a plan finding, not a refusal).
    /// BD-0092 builds it with `call` and `movement` (r5, R4 fresh-eyes §1.4 #2); §16.6 imports it under PO-PLAN-2.
    pub fn plan(assignments: &[PlannedCrewAssignment], r: &HosRegime, ex: &[HosException]) -> Vec<PlanCrewFinding>;
    /// RC-406 (ID-10): is a crew-duty profile loaded for the assignment's jurisdiction? Used at proposal, actuation and load (§20.4).
    pub fn regime_loaded(scope: &AssignmentScope, pack: &RulePackRef) -> Result<(), RegimeMissing>;
}
pub struct DeliveredTimekeeping { pub recipient: PrincipalId, pub as_of: Tick, pub reported: Vec<ActivityRecord>,
                                  pub contacts: Vec<CrewContact> /* r6: only contacts delivered to this recipient */ } // the recipient's cut (§27.8), never truth
// r5 (R4 fresh-eyes §1.4 #2): the plan checker's inputs and findings. A planned assignment is the dated crew job a
// plan's train or job needs, with its planned activity sequence; the predicate projects it on its declared starting
// history (`history`), never on truth, and reports per assignment and clause.
pub struct PlannedCrewAssignment { pub assignment: AssignmentRef, pub district: CrewDistrictId, pub crafts: CraftSet,
                                   pub service: ServiceRun /* the plan occurrence it crews */,
                                   pub planned: Vec<ActivityRecord> /* report through final release, plan-time */,
                                   pub history: Vec<(EmployeeRef, DutyHistory)> /* r7 (DR OP-10): one per required employee */ }
// r7 (DR OP-10): an absent record is an epistemic condition; a fresh crew is a substantive assertion. Was:
// `start_history: Option<CrewPlanRef> /* declared roster state; None → fresh crew */`, which let a consumer read
// missing evidence as a fresh start. Only `DeclaredSynthetic` may assert a fresh start without observed history, and its
// result keeps synthetic scope. `Missing` returns the affected clause and support and never certifies an assignment.
// Support may be a conservative interval bound rather than a complete log; it never silently means zero.
pub enum DutyHistory {
    Evidenced { prefix: CrewPlanRef /* the evidenced journal prefix or roster state */, through: Tick,
                bounds: Vec<(ClauseId, Tick /* conservative accumulated time the evidence supports */)> },
    DeclaredSynthetic { state: CrewPlanRef /* e.g. a fresh start, declared in the scenario manifest */, scenario: ScenarioVariantRef },
    Missing { clauses: Vec<ClauseId> /* the clauses whose window the evidence does not cover */, since: Option<Tick> },
}
pub struct PlanCrewFinding { pub assignment: AssignmentRef, pub clause: ClauseId, pub rows: Vec<LawVersionId>,
                             pub kind: PlanCrewFindingKind, pub at: Tick, pub margin: Option<Tick> }
pub enum PlanCrewFindingKind { ExceedsLimit, InsufficientRest, MissingCraft, RegimeMissing /* RC-406's plan-time form */,
                               UnresolvedBranch /* applicable clause not encoded: GATE-CREW-4 */,
                               HistoryMissing { employee: EmployeeRef } /* r7 (DR OP-10): RC-414's plan-time form */,
                               LegalPremiseMissing /* r7 (DR P-01): RC-415's plan-time form */ }

// Supporting declarations for §20 (DESIGN sketches; r5, CO4-I6-3 type lint).
pub struct CraftSet(pub u8);              // bit per craft: engineer, conductor, brakeman, hostler, yard foreman
pub struct CrewRoleSet(pub u8);           // bit per role a clause covers (e.g. wreck or relief train crew, US-D)
pub struct ActivitySet(pub u16);          // bit per ActivityKind discriminant (§20.5)
pub enum TurnRule { FirstInFirstOut, Declared(ScenarioVariantRef) }
pub enum DeadheadRule { VanTable(Vec<(TerminalId, TerminalId, Tick)>), OnTrain }
pub struct QuietSet { pub statutory: bool, pub interim: bool, pub additional: bool }   // US-E's protected intervals
pub enum LimboCount { FraTourElapsed12h /* ID-52 default */, LiteralOnDuty12h /* sensitivity */ }
pub enum LimboKind { AwaitingDeadhead, DeadheadFrom }
pub enum OnDutyKind { Train, DeadheadTo, OtherService, InterimRestCounted }
pub enum ReleaseKind { Interim, Final, Accommodation }
pub enum RuleStatus { Fact { anchor: SourceRef }, Hypothesis, Open(OpenRef) }
pub enum ViolationDisposition { Violation, ExcusedBy(HosExceptionId) }
pub struct ReportCategory(pub u8);        // §228.19(b) category, pinned with the rule version
pub enum FilingPath { FormF6180_3, ElectronicRecordkeeping /* §228.19(h) */ }
pub struct FatigueMitigationSet { pub plan: EvidenceRef /* the declared fatigue management plan */, pub measures: Vec<u16> }
pub struct AssignmentScope { pub assignment: AssignmentRef, pub jurisdictions: Vec<Jurisdiction>, pub interval: (Tick, Tick) }
pub enum DutyEvent { CallDelivered { action: ActionId }, ReportForDuty { employee: EmployeeRef, action: ActionId /* r6: originating call, §20.3 */ },
                     ActivityChange { employee: EmployeeRef }, Release { employee: EmployeeRef, kind: ReleaseKind },
                     Due { employee: EmployeeRef, clause: ClauseId } }   // the kernel's EventKind::Crew payload
pub struct HosRefusal { pub binding: ClauseDeadline, pub as_of: Tick, pub repairs: Vec<HosRepair> }  // frr-gym renders it as RC-402
pub struct HosRepair { pub rank: u8, pub patch: CrewRepair, pub why: ClauseId, pub est_delay: Tick }    // ranked by est_delay, then board order
pub enum CrewRepair { ReliefFrom { board: BoardId, at: Tick }, CallFresh { employee: EmployeeRef, on_duty_at: Tick },
                      Hold { until: Tick } }

pub mod verify { // backward-looking; independent (§20.1)
    pub fn verify(journal: ActivityJournalView<'_>, r: &HosRegime, ex: &[HosException], v: &Variants) -> VerifyReport;
    /// The HOS ComplianceMachine of §26.9: Event = ActivityEvent, State = VerifierState, rows() = the union of the
    /// regime's HosClause rows, step() = one committed activity transition or one scheduled due check. `verify` is the
    /// fold of `step` over the view cut at `through`, and a test checks that the two give the same report.
    pub struct HosMachine<'r> { pub regime: &'r HosRegime, pub exceptions: &'r [HosException], pub variants: Variants }
}
pub enum ActivityEvent { Opened { facts: ActivityRecord, key: EventKey }, Closed { to: Tick, key: EventKey },
                         Contacted(CrewContact) /* r6 */, Due { clause: ClauseId, key: EventKey } }
// r6 (R6 review C item 7): realized contact (item 6 below) is a keyed point fact on the same journal. The kernel commits
// it; channel and purpose codes are pinned rule data. Verification folds contacts in EventKey order with the interval
// transitions and classifies them itself. A contact does not create a duty interval. Was: no contact event or prefix
// field, so a lawful employee-initiated callback and a disruptive carrier contact gave the verifier identical inputs.
pub struct CrewContact { pub employee: EmployeeRef, pub carrier: RailroadId, pub at: EventKey,
                         pub initiator: ContactInitiator, pub channel: u16, pub purpose: u16,
                         pub related_contact: Option<EventKey>, pub evidence: Option<EvidenceRef> }
pub enum ContactInitiator { Employee, Carrier }
// It reads the factual prefix, including the open activity through the evaluation key, and classifies it itself
// (R2 review C item 2). Was (round 1): `verify(log: &DutyLog, …)` on the guard's projection; why that failed: §20.1.
pub struct ActivityJournalView<'a> { pub employee: EmployeeRef, pub closed: &'a [ActivityRecord],
                                     pub contacts: &'a [CrewContact] /* r6 */,
                                     pub open: Option<OpenActivity>, pub through: EventKey /* evaluation cut */ }
pub struct OpenActivity { pub facts: ActivityRecord, pub opened_by: EventKey }
// R3 review C item 6: open and closed activities carry the same factual fields (carrier, jurisdiction, job, release,
// cause). In the view, `facts.to` is the evaluation tick, never a release fact. Transport purpose is recorded from the
// ordered movement instruction. Actual report, release, accommodation availability and qualifying-cause facts have
// their own committed keys and evidence. Was (round 2): `OpenActivity { activity, since, tour, location }`.
pub struct Variants { pub limbo: LimboCount /* FraTourElapsed12h, the ID-52 default | LiteralOnDuty12h */,
                      pub scenario: Vec<ScenarioVariantRef> /* declared, versioned scenario variants */ }
pub struct VerifyReport { pub violations: Vec<HosViolation>, pub reportable: Vec<ReportableInstance /* US-C3 */>,
                          pub margins: Vec<(ClauseId, Tick)>, pub variant: Variants }
pub struct HosViolation { pub employee: EmployeeRef, pub carrier: RailroadId, pub clause: ClauseId, pub rows: Vec<LawVersionId>,
                          pub first_violating: EventKey /* the first cut at which it holds */, pub evidence: Vec<EventKey>,
                          pub disposition: ViolationDisposition /* Violation | ExcusedBy(HosExceptionId) */ }
pub struct ReportableInstance { pub employee: EmployeeRef, pub carrier: RailroadId, pub clause: ClauseId,
                                pub interval: (Tick, Tick), pub category: ReportCategory /* §228.19(b) */,
                                pub due: CivilDate /* 30 days after month end, §228.19(a) */,
                                pub path: FilingPath /* FormF6180_3 | ElectronicRecordkeeping (h) */,
                                pub exception: Option<HosExceptionId>, pub discharged_by: Option<EvidenceRef> }
// HosViolation and ReportableInstance are the HOS payloads of §26.9's Step: a violation is a `ComplianceViolation`
// (§26.9's record; I4 renames it there), and a reportable instance opens an `Obligation` whose due date is `due`.
// Round-2 fresh-eyes §1.4 #6: both were undefined. r5 (R4 fresh-eyes §1.7 #5): was "a `Violation`", the same name as
// the plan checker's record, now `PlanViolation` (§16.4). A Canadian s.7.10 report uses the same Obligation path with
// a business-day `due` (§20.4).
```

**How the kernel uses this (DESIGN; §15.9).**
1. The kernel appends an `ActivityRecord` at every crew state change and projects it into each applicable regime's `DutyLog`. The record is per employee, because the statute binds individuals, not crews.
2. **The guard (amended r1, r4).** `plan::deadline` evaluates a `DutyProposal`, the candidate activity suffix the grant would authorize, against each required employee's factual prefix, and returns a `DutyDeadlines`: for each required employee, a start decision, activity-specific deadlines and their clause witnesses. It checks projected mandatory activity through final release where the clause counts it. Train Sheet couples these to the movement envelope in §15.9: the kernel's private legal-set check refuses a movement whose conservative stopping and securement envelope cannot end before the earliest binding deadline (RC-720; was RC-706). The train begins its stop at the envelope's last safe start (PO-KERN-18). Round 0 used one must-stop tick per crew and stopped the train in place at `deadline − securement`.
3. `verify::verify` runs online at every `Crew` phase and offline in the harness. It independently consumes the actual activity transitions **and the open interval through the evaluated tick**, so a continuing violation is found without waiting for the next closed interval. Due checks are scheduled even in an idle world. The incremental verifier is checked against a full-log replay in the harness.
   - It is written separately from `plan`, sharing only the factual schema and the pinned rule data (PO-CREW-8). **Amended by R2 review C item 2:** the verifier independently classifies the factual journal under the pinned rule rows, including activity purpose, location, release, evidence and the evaluation cut. It does not import the guard's classifier, cached projection or counters. Was (round 1): both sides read the same projected `DutyLog`; why that fails is stated once, in §20.1.
   - **Integrity faults, narrowed (R2 review C item 2).** RC-524 (5xx integrity) is for inconsistent results on the same factual prefix and rule basis, or for an admitted request that a same-input witness proves was already infeasible at the grant. It is never a silent pass. Round 1 called any guard/verifier disagreement an integrity fault, but the guard checks a proposed envelope while the verifier checks realized events. An exogenous change after a valid admission can defeat the envelope; that change and the realized legal outcome, including any violation, are recorded and handled through §§26–28, so a bad run is not discarded as an integrity failure because it hurts the policy's score.
   - **Three distinguishable outcomes (T-KERN-14).** Vary where a disruption falls relative to the grant. Before the grant, an infeasible envelope is refused. After a valid grant, a declared response may produce a scored violation. If the disqualifying facts were in the factual prefix before the grant, the admission is a defect (RC-524). A compliant control run passes. A mutation that feeds both paths a journal projection misclassifying securement as limbo must fail.
   - Compare against a full factual-journal replay and independently authored expected clause outcomes. Keep the verifier's interval inputs and findings sealed.
4. **Belief side (B3:561; the producer named by round-2 fresh-eyes fix 4).** The actor's crew desk sees only delivered timekeeping. RC-402 (was B3 FRR-REF-402), "crew hours would be exceeded on projected arrival (timekeeping as of t−5 min)", is the actor-visible refusal with ranked repairs, for example a relief crew from the extra board at +40 min, or holding and calling a fresh crew at +95 min (B3:562-563, illustrative). Its producer is `check::call` (for a crew call) or `check::movement` (for a dispatch proposal), which `frr-gym`'s ProposalValidator calls on the recipient's `DeliveredTimekeeping` (§15.8). Truth-side enforcement is the guard, and its outcomes reach the actor only through reports (CF-02).
5. **Limbo is a compliance state machine, not a stop.**
   - Policies can cause slow deadheads, for example a late van.
   - **Separate dispositions (R3 review C item 6).** Record the raw elapsed quantities, the cap disposition, any directly applicable exception, reportability (US-C3) and its discharge separately. Test an open deadhead before and after month-end, voluntary service for two carriers, and an emergency that ends during the tour. The open-prefix result must agree with a replay cut at the same instant. Include exact-boundary controls and keep ID-52's default limbo reading. Was (round 2): "the verifier records either a violation or, where a US-C2 exception applies, a reportable instance with the exception reference", which merged three outcomes.
   - Excess rest (US-C4) is added to the employee's next required rest automatically.
6. **Call contact and report eligibility (DESIGN; r5, R5 review C item 10).** Record realized contact with employee, time, initiator, channel, purpose and applicable callback or emergency evidence on the factual journal, as a `CrewContact` point fact (`ActivityEvent::Contacted`; delivered to the actor only in its `DeliveredTimekeeping.contacts` cut; r6, R6 review C item 7). PO-CREW-5's authorized-callback and disruptive-contact controls (BD-0094) use identical interval records, so only the contact facts separate them. Evaluate whether the contact interrupts protected rest under US-E, and whether the employee has earned every required rest and is eligible at report-for-duty. Apply `CallRule.lead` from eligible delivery and enforce any separate agreement rule. A declared default may wait for the employee to be fully available before calling (the conservative first-out policy). Ordinary prohibited contact yields private RC-721 (§15.8; D8 §31.7), with RC-402 from `check::call` on the prediction path. The independent verifier distinguishes a disrupted interval followed by sufficient new protected rest from an early report after the disruption. ID-52's US-C1 reading is unchanged. Was (r1–r4): "A call cannot be delivered during statutory, qualifying interim or additional rest. The earliest on-duty time is therefore rest end plus `CallRule.lead`", which treated the US-A4 availability interval as protected rest and gave the verifier no contact fact. [49 U.S.C. §21103](https://www.govinfo.gov/content/pkg/USCODE-2023-title49/html/USCODE-2023-title49-subtitleV-partA-chap211-sec21103.htm) · [FRA 77 FR 12408](https://www.govinfo.gov/content/pkg/FR-2012-02-29/pdf/2012-4732.pdf)
7. **"Agree", for PO-CREW-8 and BD-0094 (r2 fresh-eyes fix 6; candidate continuation r4).** Pin the same prefix key, clause versions, exceptions, variants and candidate activity suffix (`DutyProposal`) for each employee. The independent verifier replays the prefix and, in the fixture, that exact suffix as hypothetical committed activities. Compare applicable start findings and margins by employee and clause. Attribute findings to the prefix or to the proposed transition and continuation. A past finding remains in the record and affects a new start only through an applicable outstanding obligation. (FRA's fresh-start interpretation evaluates a specific report-for-duty transition against its preceding rest; 77 FR 12408 §IV.A.) Was (r2–r3): a violation-free prefix had to make `plan::deadline` permit a start, which a compliant crew five hours into a required ten-hour rest refutes, and a historical violation made it refuse, which an employee who has regained eligibility refutes.
   - Compare each declared deadline with independently verified completions at the boundary and the adjacent representable ticks. Record the last legal completion separately from the first violating cut, and preserve all tied binding clauses. Start eligibility and continuation limits are distinct queries.
   - Include a compliant employee still in required rest, an otherwise eligible employee with a historical violation, and a duration that ends exactly at an inclusive limit. Keep the PO-CREW-1 corpus (10⁶ random rosters and disrupted runs), the independent clause fixtures and the planted classifier defects; the paths must disagree on each planted defect.
   - RC-524 (§15.8; D8 §31.7) applies to a demonstrated disagreement on the same candidate and rule basis, including an already-infeasible grant, never a silent pass. A change of facts after admission follows the scored disruption path in item 3.
8. **BD-0092 acceptance (r2 fresh-eyes fix 6; I6 mirrors this in §45).** BD-0092 produces the factual inputs and the forward query on the candidate `DutyProposal`; BD-0093 keeps the independent `verify`; BD-0094 points to item 7 for "agree"; BD-0115 runs the item-7 test against an actual simulated movement grant. `plan::deadline` returns per-employee, activity-specific operating and final-release deadlines with clause witnesses, and the kernel admits a movement only with a feasible stopping envelope (§15.9 step 2). The bead's tests are: a two-member crew whose limiting member has the earlier binding budget; a deadline and a movement at the same tick, where admission tests the envelope rather than phase order; projected mandatory activity through final release where the clause counts it; and a mutation that applies a single `deadline − securement` rule per crew, which must fail. Was (round 2): "Must-stop at deadline minus securement time (Appendix E.13)", the rule that R1 review C item 4 retired.

**The B7 continuation fixture (T-KERN-14).**
- Construct a regular crew that receives its alarm exactly at 12 h and continues to the next clear location.
- B2's PO-CREW-01 accepted this. Under the plan:
  - the guard must prevent it (PO-KERN-18);
  - with the guard disabled in a mutation build, `verify` must flag a US-A2 violation (PO-CREW-1);
  - with an active qualifying US-D exception for a relief-train crew, the same continuation must pass.
- **Extensions (R1 review C item 4).** Add a two-member crew whose limiting member has exhausted an earlier binding budget, a regular crew near a wreck that does not qualify for US-D, a deadline and a movement at the same tick, and a late disruption that requires relief. The fixture must fail a mutant that checks the average member, one that attributes securement to limbo, and one that waits for the next closed interval.

**Cross-border duty history (DESIGN; R1 review C item 9).**
- Employee history is preserved across a border, and each applicable regime is evaluated on its own scope from the same activity journal. Enough pre-episode history is imported for the longest applicable window (28 days for CA s.9.2), or the insufficiency is recorded as `DutyHistory::Missing` for the uncovered clauses and blocks the scoped claim (r7, DR OP-10).

**Starting history is evidence, not a default (DESIGN; r7, DR OP-10).** Every employee a plan or a call relies on has a `DutyHistory` (above). `Evidenced` carries the evidenced journal prefix or roster state and, where the full log is not available, conservative per-clause bounds that the evidence supports (for example, "at least 40 h on duty in the preceding 7 days"). `DeclaredSynthetic` is a scenario assertion, typically a fresh start, frozen in the scenario manifest; every result that uses it keeps synthetic scope. `Missing` names the clauses whose windows the evidence does not cover. It never means zero hours, it never certifies an executable assignment (plan-time `HistoryMissing`; actor-visible RC-414 on a `crew.call/1` answer, a default's call, or publication of an operating plan whose crew assignment relies on that history, which is the same point as the plan's §16.6 `CheckReceipt` (PO-PLAN-9) and no other; CO7-I5-11), and a Missing employee can be called only after the history is supplied or the scenario declares a synthetic state. The history is combined with the employee's surviving commitments and the whole candidate chain of assignments before cumulative and rest limits are evaluated, so two individually feasible starts that together exceed a cumulative limit are caught. A restore, an itinerary replan and a plan cutover keep each employee's basis and surviving commitments; none resets the history. `plan`, `check` and the guard read the history through `project`; `verify` reads only the evidenced journal prefix (it never reads a declared bound as fact) and reports insufficiency where the prefix is too short for a clause.
- **Counterexample (OP-10).** Under the r6 type, an employee with 58 h of evidenced duty in the preceding 7 days and an employee with no record at all both entered the plan check as `start_history: None`, so both were projected as fresh and a 10 h assignment passed CA s.9.1's 60 h in 7 days for both. Under `DutyHistory`, the first is `Evidenced` and fails s.9.1 (68 h > 60 h); the second is `Missing` and returns `HistoryMissing`.
- **Fixture FX-KERN-17 (PO-CREW-10 and PO-CREW-11; the review's counterexample-suite case 10).** Three employees on one candidate chain: an evidenced near-cap employee (refused by the clause), a missing-history employee (insufficiency, never a pass), and a declared synthetic fresh start (a scenario pass, labelled synthetic). Add a restore and an itinerary replan mid-chain, which must keep each basis, and two starts that pass separately and fail together. The staffing half (§20.8): 30 starts of 8 h each with a two-person crew rule must give a fluid bound of 3 employees at 160 available hours, and the one-person rule 1.5; an engineer bottleneck with spare conductors (for example, 3 engineers and 3 conductors needed, 2 engineers and 6 conductors available) must stay infeasible although aggregate headcount (8) exceeds the total need (6). Green control: an evidenced employee with ample margin passes unchanged. Mutants: `None`-as-fresh must fail the missing case; per-assignment evaluation without the chain must fail the combined case; crew-hours ÷ employee-hours must fail the two-person case.

**Securement belongs to the duty (DESIGN; r7, DR OP-07).** The stopping and securement envelope of item 2 is a `SecurementProof` (§15.7) for the stop site the envelope ends at, not a fixed "securement takes x minutes" constant. Its means and verification steps are activities in the `DutyProposal` and count where the clause counts them; a stop site whose grade or available hand brakes make the proof infeasible is not a valid envelope end, and the kernel looks for the next site that is. Securement work after a deadline is never limbo (the round-1 defect this section's verifier exists to catch).
- Fixture: one US train employee and one covered Canadian railway employee with equivalent post-assignment transport. Verify the distinct projections (US limbo versus CA duty under s.3.1) and the Canadian accumulation of US duty under s.7.4. Include a resting employee whose call changes, and a Mexican assignment with the rule profile absent, which must be refused (ID-10, RC-406). The Canadian parts run under GATE-CREW-4 after BD-0233; the Mexican refusal runs at M1 (GATE-CREW-2).
- **Crossing-crew model (DESIGN; r5, R4 fresh-eyes §3 #9).** A crew that operates across the border keeps one tour and one activity journal. The kernel splits the open activity at the committed border-node passage (above), so the US regime sees the US records and the CA regime sees all records its s.7.4 scope admits. The US treatment of service performed in Canada is a declared variant whose conservative default counts it; results name the variant. Before the call, `check::call` requires a valid certification of each entered jurisdiction for the role (§20.3, SOR/87-150 s.5(1)). Fixture (GATE-CREW-4): a through train crewed from a US terminal to a Canadian terminal. US-A2 is evaluated on the whole tour, the CA s.7.1 maximum and s.7.4 accumulation cover the US prefix, and each regime checks the next report against its own rest clauses. A crew lacking the Canadian certification is refused before the call. A journal that keeps one record across the border node, so that one jurisdiction labels the whole interval, must fail. At M1 the same fixture runs on a synthetic CA-shaped regime (§20.4).

### 20.6 Labor agreements, crew size, qualification and training

- **Agreements as rule data (DESIGN).** An `Agreement` is a versioned rule set the kernel and Paymaster read. Its rule kinds are:
  - rest options above statute;
  - board and turn rules;
  - call lead times;
  - deadhead and lodging rules;
  - pay *quantity* definitions: duty hours, starts, distance-based units, time held away from the home terminal, deadhead units.
- **Pay quantities, not pay.** `frr-crew` emits pay quantities as typed `UsageEvent::CrewDuty` records (§15.18). §23 Paymaster prices them with the agreement's rates (CF-06). No money enters the kernel.
- **Agreement content.** The actual terms of current national and local agreements are not in the inputs (DR:192 gives only scope and dates). Synthetic agreements are the default, and every rule kind's real form is HYPOTHESIS until a partner supplies it (OPEN-CREW-6).
- **Crew size (rule data).** `CrewSizeRule { min: u8, exceptions: Vec<ExceptionRule> }`. The US default instance follows the FRA 2024 two-person rule as described secondarily in DR:268, with its exception structure `Opaque` until the rule text (49 CFR, via eCFR, E096) is registered.
- **Qualification (DESIGN).**
  - An employee can fill a position only with valid craft certification (49 CFR 240 for engineers, 242 for conductors; E096) and a current territory qualification for every segment of the run.
  - Territory qualification is carrier rule data (synthetic). Qualification limits pooling across districts, which is why GB-CREW-2's pooling gain is an upper bound.
  - **FACT (Canada; r5, R4 fresh-eyes §3 #9 and CO5-I5-2; law text in §26's rows).** Under SOR/87-150 (Justice Laws, current to 2026-11-12, read 2026-11-28), s.2 names the occupational categories "locomotive engineer, transfer hostler, conductor or yard foreman", and s.5(1) bars a railway company from permitting an employee to work in one unless qualified under s.14. SOR/2026-141, the *Railway Personnel Training and Qualifications Regulations* (Canada Gazette Part II, 2026-07-01, read 2026-11-28), declares in s.2(1) the positions locomotive engineer, conductor, transfer hostler, yard person, remote control locomotive operator and rail traffic controller, and s.2(2) requires a certificate for anyone carrying out a listed position's duties. Under s.3(4) a certificate issued under the former Regulations "is deemed to have been issued under these Regulations" and stays valid to the third anniversary of its issue. Under s.6 a person who has not carried out a position's duties for at least 12 months "cannot resume those duties unless the railway company renews their certificate" under s.5. Section 24 brings it into force on the second anniversary of publication (2028-07-01), when SOR/2026-142 repeals SOR/87-150. The regulations prescribe no record of the last date duties were performed. [SOR/87-150](https://laws-lois.justice.gc.ca/eng/regulations/SOR-87-150/FullText.html) · [SOR/2026-141](https://gazette.gc.ca/rp-pr/p2/2026/2026-07-01/html/sor-dors141-eng.html)
- **One roster predicate (DESIGN; r5, CO5-I5-2 (a), R5 review C item 2).** `frr_crew::roster::eligible` is the only eligibility test for a proposed crew. F-02's `firstout` default, the M1 candidate, the exact mini oracle and `check::call` all call it, and the kernel's `Crew`-phase reservation (§20.3) applies it on truth. It returns `Call` or `Hold { NoEligibleConsist }` in D8 §27.4's `crew.call/1` terms. It checks, in order: (1) a complete crew under the crew-size rule, with every required craft and no member in two roles; (2) each member's certification for that role in every jurisdiction the run enters, valid at report, from the §26 instrument in force on that date; (3) the SOR/2026-141 s.6 witness (`LastPerformed`): a gap of 12 months or more since the member last carried out that position's duties needs a renewal, even while a carried-forward certificate is unexpired; (4) territory qualification for every segment; (5) availability, meaning no mark-off and no overlapping reservation; (6) the call lead (`CallRule.lead`), required rest and US-E contact eligibility (§20.5 item 6); and (7) projected duty through final release under every applicable regime (`plan::deadline` on the `DutyProposal`). **HYPOTHESIS (conservative default).** No cross-border recognition of a certificate is assumed; a Rule Book recognition row (I4) can admit one.
  - **Fixture (dated synthetic crew; GATE-CREW-4 for the Canadian law cases).** With every other requirement met, an unexpired carried-forward certificate plus an absence that reaches exactly 12 months changes eligibility under s.6, and one day less does not. A publication-day switch (2026-07-01 instead of 2028-07-01) and a blanket invalidation of carried certificates each fail. A call naming two conductors and no engineer is refused as incomplete (`IncompleteCrew`), and one naming the same employee in two roles as `DuplicateRole`.

```rust
pub mod roster {   // frr-crew; imports hos and plan (r5)
    pub fn eligible(view: &DeliveredTimekeeping, call: &CrewCallAction, quals: &QualificationView, r: &[HosRegime],
                    ex: &[HosException], v: &Variants) -> Result<DutyDeadlines, RosterRefusal>;
}
pub struct QualificationView { pub certs: Vec<(EmployeeRef, Certification)>, pub last: Vec<LastPerformed>,
                               pub territory: Vec<(EmployeeRef, SegId, Tick /* expires */)>, pub as_of: Tick }
pub enum RosterRefusal { IncompleteCrew { missing: CraftSet }, DuplicateRole(EmployeeRef), DuplicateMember(EmployeeRef),
                         Unqualified { employee: EmployeeRef, kind: CertKind, gap: QualificationGap },
                         Unavailable { employee: EmployeeRef, until: Option<Tick> }, Reserved { employee: EmployeeRef, by: ActionId },
                         Hos(HosRefusal) }   // D8 renders any of these as Hold { NoEligibleConsist } or RC-402
pub enum QualificationGap { Missing, Expired, NotExercised { last: Tick } /* SOR/2026-141 s.6 */, Territory(SegId),
                            Jurisdiction(Jurisdiction) }
```
- **Training and hiring (DESIGN; values HYPOTHESIS).**
  - A hire becomes available only after a training and certification lead time L, with a pass rate p.
  - Both are synthetic parameters until sourced (OPEN-CREW-4). The workforce model is a stock-flow (§20.8).

### 20.7 Fatigue as a risk factor

- **DESIGN (mining §19.4 pattern).** Call patterns and rosters may be scored with a biomathematical alertness model. The three-process model (Åkerstedt–Folkard) is the open reference implementation named in the mining plan (mining plan §19.4). Licensed vendor models are untrusted candidates.
- **HYPOTHESIS.** That model's validity for North American freight T&E work, with irregular calls and night starts, is unverified. Scores are population-level claims with a validity domain, never individual assessments.
- **Use.** Scores are a diagnostic on DecisionCards (risk by call hour, by consecutive night starts) and a candidate input to §26 risk scenarios. They are **never priced, never an objective term, and never a hazard multiplier in a published risk number** without rail outcome validation (KILL-CREW-FATIGUE). Hours limits stay hard constraints.

### 20.8 Workforce planning and crew as the binding resource

**Stock-flow (DESIGN).**
- Qualified headcount evolves per craft and location r as H_r(m+1) = H_r(m) − attrition_r(m) + p·hires_r(m − L).
- **Required headcount counts employee-hours (r7, DR OP-12).** The fluid lower bound for craft, duty class and location r is H*_r(m) ≥ Σ_j n_(j,r) · h_(j,r)(m) / A_r(m). Here j ranges over the month's crew starts and other assignments, n_(j,r) is the number of employees of r that assignment j needs under the applicable crew-size rule (§20.6 `CrewSizeRule`), h_(j,r) is each such employee's counted hours (duty, qualifying deadheads and other mandatory service on the basis each clause or agreement defines), and A_r is the available hours per employee per month on the same basis. Board protection (GB-CREW-2), rest, home-terminal location and whole-person rosters are further constraints on the integer staffing, which they generally raise; they do not correct for a missing crew size. One employee holding two certificates counts once and cannot fill two simultaneous roles (§20.6 roster predicate). Was: "H*(m) = crew starts(m) × hours per start ÷ available hours per employee per month", which divided crew-hours by employee-hours. **Worked check.** 30 starts of 8 h with two employees each give 480 employee-hours; at 160 available hours each the fluid bound is 3 employees, not 1.5. A one-person rule on the same starts gives 240 employee-hours and 1.5. **PO-CREW-11** holds the fixture.
- A demand surge or attrition spike is uncovered for at least L months. That is why crew shortages persist after the traffic that caused them.
- **Public analogs:**
  - STB Form C monthly T&E employment by carrier (group 600, R5:291);
  - Form 55 employee hours at system × month (E085, ERR-2, CF-09);
  - STB wage Forms A and B (R5:289; contents [U]).

  Calibration is at those supports only (§21).

**Crew as the binding resource (DESIGN).** In disruption fixtures the kernel attributes delay to causes using the `WaitCause` taxonomy, for example `AwaitingCrew` and `Held{crew}`. The marginal value of one more extra-board employee is measured, not assumed: it is the paired CRN fork difference (C3 network marginal cost, spine §7.12) between the incumbent board and the board plus one, per district. This is the quantitative form of DR:192's claim.

**Crew planning methods (DESIGN).**
- **Default.** Board turn rules plus `linear_sum_assignment` for relief and extra-board calls (§16.5), with declared default heuristic `DR-crew-firstout@1` (B3:447).
- **Gated.** Crew pairing and rostering optimization (set partitioning by column generation, §16.5 `frr-plan-solve::decomp`) is built only under KILL-CREW-PAIRING.

### 20.9 Discriminating experiment

**T-CREW-1: is crew the binding resource in disruption, and does the board size matter?**
- **Method.**
  - On Shortline-1 and the synthetic two-district network `gen:two-district/v1` (D4 §14.4; r6, CO6-I2-3 (c)), run the sealed disruption battery (washout, 6-12 h main-line outage, yard blockage).
  - Run three arms: crews endogenous under the US regime; crews relaxed ×3 (B3 F-08); and the extra board ±2 employees.
  - Measure recovery time, delay by cause and recrews, using paired CRN.
- **Expected (HYPOTHESIS).** In the endogenous arm, recovery time is ≥ 1.5× the relaxed arm, and `AwaitingCrew` is the largest single delay cause during recovery.
- **If not.** Crew is not the binding resource at these scales, and the crew desk drops in milestone priority.
- **Potency.** The relaxed arm must show zero crew holds. A planted roster with one district already at its monthly cap must show recrews concentrated in that district.
- **Cost.** About 1 week after the crew desk exists.

**T-KERN-14 (HOS actual-duty replay; §15.19).** This covers the B7 continuation fixture, the verifier's clause-by-clause planted-violation corpus, the FRA interpretation cases (§20.4), the stopping-envelope cases and the cross-border cases (§20.5).

### 20.10 Assumptions

| ID | Assumption | Test | If false |
|---|---|---|---|
| A-CREW-1 | Synthetic crew districts and boards span the plausible range of real ones (E092) | Topology family review (§14); partner data at M-P | Results stay synthetic-scoped |
| A-CREW-2 | Deadhead and van times are stationary tables by terminal pair and shift band | Sensitivity in T-CREW-1 | Stochastic van stream |
| A-CREW-3 | Mark-offs are independent across employees given the day (exogenous stream) | Overdispersion check in T-CREW-1 | Correlated absence (weather, illness waves) |
| A-CREW-4 | Call lead times and away-terminal rest facilities are adequately represented as rule data | Agreement review at M-P | Richer call model |
| A-CREW-5 | Pooling across districts is limited by territory qualification only | Rule data review | Additional agreement limits reduce pooling gains |

### 20.11 Galaxy-brain cards (illustrative values)

**GB-CREW-1. The crew window turns line delay into recrews, and doubling delay more than triples them.**
- **Equation.** With remaining duty margin m on arrival at the last decision point and delay D ~ Exp(mean μ), P(timeout) = e^(−m/μ).
- **Substituted.** m = 5 h.
  - μ = 2 h gives e^(−2.5) = **8.2%**.
  - Near the line's knee (GB-KERN-1), μ = 4 h gives e^(−1.25) = **28.7%**: ×3.5 recrews for ×2 delay.
  - Each recrew holds its train for a relief crew, about +40 to +95 min in B3's illustration, which raises occupancy and delay again.
- **Intuition.** This is the endogenous crew-window amplifier. It is why meso must carry HOS as a hard automaton and why T0 excludes crew QoIs.
- **Flip.** Relief crews pre-positioned in a `Relief` zone cut the hold time per recrew. If the hold falls below the meet-delay scale, the amplifier weakens. T-CREW-1 measures it.

**GB-CREW-2. Size the extra board for the tail, and pool where qualification allows.**
- **Equation.** Newsvendor: choose board size S at the critical ratio c_u/(c_u + c_o), where c_u is the cost of an uncovered call (a held train) and c_o the cost of an idle protected day.
- **Substituted.** c_u = $2,000 per uncovered call, c_o = $300 per idle day, ratio 0.87. Daily calls ~ Poisson(10): P(≤ 13) = 0.865, P(≤ 14) = 0.917, so **S = 14**, 40% above the mean. Two such boards pooled face Poisson(20): P(≤ 24) = 0.843, P(≤ 25) = 0.888, so **S = 25 instead of 28**.
- **Intuition.** Crew demand in disruption is the tail, not the mean. Pooling saves headcount only where employees are qualified on both territories (A-CREW-5).
- **Flip.** Overdispersed calls (variance > mean, as in disruptions) push S up. Low held-train cost (slack network) pushes it down. The kernel's paired-fork marginal value replaces the illustrative c_u.

**GB-CREW-3. Limbo time costs rest and can consume a capped monthly budget even after a shorter duty period.**
- **Equation (FACT, US-C4).** Additional rest = (limbo + on duty) − 12 h when positive.
- **Substituted.**
  - A crew ties up after 11.5 h on duty and waits and deadheads 2.0 h to final release. The sum is 13.5 h, so it gets **+1.5 h** of rest: 11.5 h before its next start instead of 10.
  - A crew stopped by the guard at 12 h that spends 3.5 h awaiting and in deadhead counts that time against the 30 h monthly limbo cap (US-C1), and gets +3.5 h of rest. About 8.6 such events exhaust the cap in a month (30 / 3.5).
  - In the first case, 1.5 h also accrues under US-C1 (the limbo that falls more than 12 h after the tour began, 13.5 − 12) before any applicable US-C2 exclusion, under FRA's interpretation (77 FR 12408 §V.D.1; §20.4). The full 2.0 h of limbo accrues toward US-A1. Round 0 left this case as an interpretation flag (OPEN-CREW-5); under the literal-reading sensitivity it accrues nothing.
- **Intuition.** A dispatch policy that routinely runs crews to the limit and relieves them by slow van pays three times: rest, cap and reportable instances. Relieving them just short of 12 h does not escape the cap under FRA's reading. The verifier makes that visible per district.
- **Flip.** Relief by train with quick turn, or tie-up points near final release, makes limbo small.

### 20.12 Proof obligations, gates and kill criteria

| PO | Statement | Verification |
|---|---|---|
| PO-CREW-1 (was B2 PO-CREW-01, amended C-B2-02; amended by R2 review C item 2) | `verify` checks actual operating, final-release, rest, consecutive-day and monthly intervals from the factual journal under the pinned clauses and declared variants: no on-duty period beyond the limit plus any active qualifying extension; no start without required rest including excess rest; days rule and monthly caps respected. Feasible control logs pass. Every planted or realized violation is reported with the correct employee, clause, first violating cut and disposition. The B7 continuation is prevented in the normal build and flagged when the guard is disabled. Round 1 required every kernel-produced log to pass, which contradicted the declared late-disruption outcome (§15.9 step 2). | T-KERN-14; 10⁶ random rosters and disrupted runs; known-answer controls and planted defects; mutation build |
| PO-CREW-2 (amended r5, R5 review C item 2) | Duty logs are contiguous and non-overlapping per employee. Future crew-call reservations are exclusive per employee over overlapping intervals, and reserve the whole required crew atomically (B3 ARH-03). Was: "no employee is in two places", checked only after duty began | Property tests and BD-0115: race two calls sharing one employee while neither has started duty. Only one reserves; the losing call leaves its other employee unreserved. Restore, cancel or supersede the winner and deliver its queued report-for-duty event. The stale event starts no duty and releases no replacement claim |
| PO-CREW-3 | Every applied exception references a committed exogenous event of a qualifying class; a planted agent-minted exception is refused | Provenance fixture |
| PO-CREW-4 (amended by R1 review C item 1) | Limbo accounting follows US-C1 to US-C4: the cap counted under the pinned FRA interpretation (limbo more than 12 h after tour start, minus interim release, split at month boundaries), excess rest applied even when a US-C2 exclusion excuses the cap. R3 review C item 6: the raw quantities, cap disposition, applicable exception, reportability and discharge are separate outcomes; the 276 h count is keyed per (employee, carrier, month) | Clause corpus; the FRA example (14.5 h / 2.5 h / 2.5 h); the literal-reading planted defect must be caught. R3 additions: an open deadhead before and after month-end; voluntary service for two carriers (per-carrier 276 h, cross-carrier US-A4 rest); an emergency that ends during the tour; exact-boundary controls; the open-prefix result equal to a replay cut at the same instant. A generic per-employee monthly counter and a merged exception-or-report outcome must each fail |
| PO-CREW-5 (amended r5, R5 review C item 10) | Evaluate US-E contact and report-for-duty eligibility independently from actual facts. A prohibited call on truth is RC-721 and its actor-side prediction is RC-402. Was: "No call is delivered during a quiet period", which treated every rest end as a contact barrier | T-KERN-14: authorized same-topic callback and disruptive carrier-contact controls, with and without a new qualifying rest interval. Exercise contact after protected rest but before US-A4 availability returns, where the fixture agreement allows contact. An early report still fails |
| PO-CREW-6 (amended r5, CO5-I5-2) | No employee fills a position without valid certification for that role in every jurisdiction the run enters (US Parts 240/242; Canadian SOR/87-150 or SOR/2026-141 by date, including the s.6 non-exercise rule) and territory qualification, all through the one `roster::eligible` predicate (§20.6) | Property tests; the §20.6 dated synthetic crew fixture; a planted second eligibility path in F-02 or the oracle must fail a differential test against `roster::eligible`, run by BD-0175 on the M1 run with BD-0170's exact mini oracle (r6, CO5-I6-3 (e)) |
| PO-CREW-7 | Every crew consist satisfies its crew-size rule or a declared exception | Property tests |
| PO-CREW-8 (amended r2; "agree" defined r2 fresh-eyes fix 6, candidate continuation r4; symbol-level gate r7, DR OP-11) | `verify` shares only the factual schema and pinned rule data (`frr-crew::hos`, schema-only since r7; the projection is `frr-crew::project`) with `plan`, `check` and the kernel guard, and independently classifies activities and checks obligations. Its candidate start and continuation findings, margins and binding clauses agree with `plan` under the contract in §20.5 item 7 (same prefix key and same `DutyProposal`). `verify` and the fold of `HosMachine::step` give the same report. Was (r1): agree on 10⁶ random logs and disagree only on planted defects; (r2–r3): equal margins on any clean prefix. | Dependency gate, symbol-level (r7, DR OP-11): `verify` imports `hos` only, `hos` is schema-only, and the check-deps rule fails if any path `verify` reaches (direct call, `use` alias, re-export through `hos` or another module, generic or trait-dispatched helper, macro) resolves into `project`, `plan` or `check`. Potency: a planted `verify → hos::project` re-export and a planted helper in `hos` that calls the guard's classifier must each fail the gate; a shared `hos` enum stays legal (control). Was: "`verify` imports neither `plan` nor `check`", which a module-level rule satisfied while `verify` called `hos::project`; independent clause fixtures and full-journal differential test on the PO-CREW-1 corpus. Catch shared misclassification of securement as limbo in both paths, automatic permission from a clean prefix, and confusion between the last legal tick and the first violation |
| PO-CREW-9 | Pay quantities reconcile to duty intervals under the agreement mapping; Paymaster's priced totals reconcile to those quantities | Reconciliation test (CF-06) |
| PO-CREW-10 (new r7, DR OP-10) | Every employee a plan or call relies on has a `DutyHistory`; `Missing` never certifies an assignment (plan-time `HistoryMissing`, RC-414 at a call or at publication of the plan carrying the assignment) and never projects as zero; `DeclaredSynthetic` results keep synthetic scope; history is combined with surviving commitments and the whole candidate chain; a restore, replan or cutover keeps the basis | FX-KERN-17's history half (§20.5): evidenced near-cap, missing and synthetic-fresh employees; the restore and replan cases; the combined-chain case; the ample-margin control; the `None`-as-fresh and per-assignment mutants must fail |
| PO-CREW-11 (new r7, DR OP-12) | The staffing lower bound counts employee-hours: H*_r(m) ≥ Σ_j n_(j,r) · h_(j,r)(m) / A_r(m) per craft, duty class and location, with crew size from the applicable `CrewSizeRule`; one employee never fills two simultaneous roles | FX-KERN-17's staffing half (§20.8): 30 starts × 8 h, two-person rule, 160 h available gives 3; one-person gives 1.5; an engineer bottleneck with spare conductors stays infeasible despite adequate aggregate headcount; the crew-hours mutant and an all-crafts-pooled mutant must fail |

| Gate / kill | Threshold (TARGET) | When | Fallback |
|---|---|---|---|
| GATE-CREW-1 (amended by R3 review C item 1; r7, DR OP-10, OP-12) | Shortline-1 crew desk runs end to end with PO-CREW-1…11 green, including the company-run pay reconciliation (PO-CREW-9), every Shortline-1 employee's `DutyHistory` declared (PO-CREW-10; D4 §14.4 authors them, `DeclaredSynthetic` by default) and the staffing bound on employee-hours (PO-CREW-11). Was: PO-CREW-1…9 | M1, filed by BD-0175 with the company run (was: filed by BD-0121, upstream of the PO-CREW-9 proof) | No M1 exit |
| GATE-CREW-2 (amended by R3 review C item 1) | T-KERN-14's US and synthetic M1 cases pass with potency shown: the guard mutation is caught by `verify`, the qualifying US-D control passes, and a Mexican assignment without a loaded profile is refused (RC-406, ID-10). The Canadian legal implementation and the cross-border Canadian projections are checked under GATE-CREW-4 before that scope is admitted. Was: "T-KERN-14 green with potency shown (guard mutation caught by `verify`; US-D exception passes)". | M1 (with GATE-KERN-4) | No M1 exit |
| GATE-CREW-3 (runner named r5, R4 fresh-eyes §4 #1) | T-CREW-1 run (§20.9); crew share of recovery delay and board-size marginal value reported. **Runner and receipt.** The §20.9 harness runs the sealed disruption battery on Shortline-1 and the synthetic two-district network (`gen:two-district/v1`, D4 §14.4; filed `NotRun` with its cause until that card is sealed; r6, CO6-I2-3 (c)) in its three arms (endogenous, relaxed ×3, extra board ±2) under paired latent-life CRN (§15.10). The receipt records the arms, worlds, recovery time, delay by cause with the crew-attributed share and its interval, recrews, and the marginal value per board position, plus both potency controls. The same receipt feeds KILL-CREW-PAIRING (M3). BD-0296 (WP-38) runs it and BD-0297 files the gate from that receipt (it had no filer before r5) | M2 | Crew desk priority revisited |
| GATE-CREW-4 (amended r1; filing evidence r4) | No CA or MX regime output on a real network until every applicable clause is FACT, encoded and passing its targeted fixtures; an applicable unresolved branch blocks that scoped legal claim. A Mexican crew assignment with no loaded rule profile is refused (ID-10). The CA gate is filed from an actual CA verifier run with clause and fixture denominators, including the §20.4 s.7.6–7.10 extension cases and the existing anchored-day, accommodation and cross-border cases; the M1 US and synthetic scope is unchanged. **r5:** the denominators also include the ss.7.2–7.3 night-duty cases, the base-clause rows (ss.3.1, 7.1, 7.4, 7.11, 8, 9, 10.1), the crossing-crew split and certification cases (§20.3, §20.5), and BD-0115's and PO-DET-2's Canadian cross-border cases moved here from M1 | Always (CA filing M3, WP-50) | Output refused; declared synthetic profile only |
| KILL-CREW-PAIRING | Crew pairing and rostering optimization is built only if T-CREW-1 shows board rules plus assignment leave > 10% avoidable recrews or deadheads against an exact small oracle (`milp` on ≤ 20 employees). **Runner (r6, CO5-I6-3 (b)).** BD-0296's T-CREW-1 receipt (filed by BD-0297) supplies the board-rules-plus-assignment arm. An M3 extension of the §20.9 harness solves the exact crew-assignment oracle on the same sealed battery, CRN worlds and roster, with `roster::eligible` (§20.6) as its feasibility test, and reports avoidable recrews and deadheads per world with an interval; an oracle instance that does not solve to proven optimality is filed `NotRun`, never as a pass. I6 adds the runner bead and the M3 filer | M3 | Board rules plus assignment remain the default |
| KILL-CREW-FATIGUE | Any proposal to price fatigue, put it in an objective, or apply it as a hazard multiplier in a published risk number without rail outcome validation is refused | Continuous | Fatigue stays a diagnostic |

### 20.13 OPEN items

| OPEN | Question | Owner | Decision rule / cheapest step | Default |
|---|---|---|---|---|
| OPEN-CREW-1 (was B2 OPEN-5; narrowed by R1 review C item 1) | Time-zone basis for the US HOS calendar month. The US-A4 day boundary is resolved: FRA §IV.B measures it as elapsed time from the prior final release. (The CA time zone is resolved by s.7.11: where the duty period begins.) | Extra Board + Rule Book (§26) | Check 49 CFR Part 228 and the carrier timekeeping basis with a cross-zone month-boundary fixture | Home-terminal local month, labelled synthetic pending review |
| OPEN-CREW-2 (narrowed by R1 review C item 9 and R2 review C item 9) | Canadian branch implementation and applicable carrier evidence. The rules text and the application document are read and registered (§20.4); the anchored-day, rest-start and s.9.3 branches are specified. | Extra Board + Rule Book | Register the source version and pass targeted duty-period, rest, cumulative, reset-break and cross-border fixtures before extending claim scope | Declared synthetic profile for uncovered clauses; an applicable unresolved branch blocks the claim (GATE-CREW-4) |
| OPEN-CREW-3 (= OPEN-CREW-MX in ID-10; default set by ID-10; narrowed r7, DR P-01) | Mexican crew duty rule set and authority. LFT arts. 248 and 252 are read (§20.4) and set no numeric limits; art. 181 imports the general rules (arts. 58–69 and the DOF 01-05-2026 transitory schedule, read 2026-11-28), so the open part is the composition for train-crew categories: which general limits apply to which roles, the onboard-rest interpretation (SCJN thesis 242875, HYPOTHESIS: the SCJN site served a bot challenge, not worked around), applicable rail instruments (ATTRAPI) and the collective agreement. Was: "set no numeric limits", read as leaving the numeric baseline wholly to the scenario | Extra Board + Rule Book | Rule Book composes the profile (D7 §26.3, §26.9; OPEN-REG-11); review the applicable rail instruments and the collective agreement for the service under study; pass the §20.4 transitory-date and category fixtures before any legal-scope claim | ID-10 (amended r7): the scenario supplies the rule as data, labelled synthetic; the kernel refuses a Mexican crew assignment if no rule is loaded (RC-406), and refuses a legal-scope profile without its applicability premises (RC-415, active under ID-58 (b)) |
| OPEN-CREW-4 | Training and certification lead times, pass rates, attrition | Extra Board + Yard Check | Public filings; Form C employment series for attrition proxies | Synthetic parameters |
| OPEN-CREW-5 (narrowed by R1 review C item 1) | Which yard roles fall within §21101(5). The US-C1 reading is resolved by FRA 77 FR 12408 §V.D.1 (default), with the literal reading kept as a labelled sensitivity. | Rule Book | Check covered activity and mixed service under 49 CFR Part 228 and effective FRA interpretations | Conservative synthetic coverage (every yard role runs the automaton), with the role basis reported |
| OPEN-CREW-6 | Real agreement terms (board, call, pay quantity definitions) | Owner / partner (M-P) | Partner data only | Synthetic agreements |

<!-- DRAFTER NOTES
Conflicts between sources (and how this draft resolved them):
1. B2 HOS: CrewLaw's 276 h cap counted on-duty time only. 49 U.S.C. §21103(a)(1) counts on-duty, limbo and other mandatory service. B2's 30 h limbo cap omitted the (c)(1) wording "following a period of 12 consecutive hours on duty" and "not including interim rest periods". Both corrected in §20.4. The (c)(1) reading was OPEN-CREW-5; round 1 (R1 review C item 1) adopts FRA's published interpretation (77 FR 12408 §V.D.1) as the default, with the literal reading as a labelled sensitivity. Logged as R1 I3 P1; ruled by ID-52, which amends ID-28 item 2 (§20.4).
2. B2 PO-CREW-01 checked the alarm (B7 C-B2-02). Replaced by PO-KERN-18 (must-stop guard) plus PO-CREW-1 (independent verifier on actual intervals).
3. B6:530 says modern Davis coefficient sets are copyrighted [U]. B2 cites the RP-548 coefficients via W3. Both are kept, as OPEN-MICRO-3.
4. R4's table shows the frankenscipy workspace pinning asupersync 0.7.0, while the spine says frr-plan has no asupersync dependency. Checked: fsci-opt's own Cargo.toml has no asupersync dependency. Was (round 0): solvers behind a feature of frr-plan. Now ID-57's package split; §16.4 "History" is the single retelling (round 3 bloat fix). Round 2 removed the "proposed" wording from §15.3, §15.5 and §16.4.
5. B2 performance numbers corrected per C-B2-04:
   - B2 GATE-KERN-01 2 µs/event versus 40 min/sim-year (split into a floor, GATE-KERN-1, and a target, GATE-KERN-8);
   - T2a "about 10⁴ train-h/s" corrected to 2,778;
   - E102's 100-230 s/day corrected to 44-107 s (ERR-1).
6. B2 refusal codes (-101..-140) collide with B3 family meanings (CF-07). Re-keyed in round 0 to proposed private codes RC-701..705 plus a sixth (was RC-706), integrity codes RC-522..524 plus a fourth (was RC-521), RC-608, RC-241, RC-131 and RC-132. Round 1 applies App B.6 and ID-42: RC-720 (was RC-706) and RC-730 (was RC-521), both 7xx, round-0 numbers tombstoned; RC-610 (was D5 RC-608; RC-608 is D8's "stale belief revision"); RC-701..705, RC-522..524, RC-241, RC-131 and RC-132 unchanged. (Rewritten r4 so tombstoned numbers appear only in "was" notes, CO3-11 (5).)
7. B2 RNG mapping (tile = 32-bit entity) is not slot-stable. The new Philox counter layout means fs-rand draw goldens do not transfer; only the core KAT does.
8. B2 oseq widened from u32 to u64. The A-004 snapshot estimate rises from about 287 to about 295 MB (A-KERN-4).
9. B2 GATE-REALITY ("no-claim" everywhere) is superseded by CF-05 scoped claims (GATE-KERN-7). Form 55 is used only as a system × month marginal (ERR-2, CF-09).
10. R5:194 treats EP 787 as a separate collection; DR:156 describes the 2026 modernization as adding ETA and spot-and-pull measures to the EP 724 data. This draft followed R5 and raised OPEN-YARD-3. Round 1 cites the docket directly (91 FR 25141, 49 CFR Part 1251; ID-32): EP 787 adds OETA and ISP reporting for Class I carriers (§17.2, §17.8).
11. DR:206 treats 49 CFR Part 1145 as live, which conflicts with ERR-4. It is not used here.
12. R2 review C cites "ID-52" for the package split. The review was written before ID-52 was split; this draft cites ID-57 for the package split and ID-52 for the limbo reading.
13. Fresh-eyes WP-19 #7: round 1 typed `YardSpec.evidence` as `EvidenceColour` with Synthetic/Estimated/Partner variants, colliding with Gauge's `EvidenceColour` (§7.2). Round 2 renames the origin field to `YardDataBasis` and reuses Gauge's type for the colour. The other `EvidenceColour` uses in this draft (AuthorityUnit, StreamSpec, PlanCertificate) already meant Gauge's colour and now say so.
14. Fresh-eyes fix 6(a): `UsageEvent::Fuel` was keyed by loco here and by train in §23's `TypedEvent::Fuel`. Round 2 keeps the kernel key on the locomotive (it owns the fuel state) and adds `train: Option<EntityKey>` attribution, so Paymaster's train-keyed summary is a grouping of kernel events.
15. I5 companion edits (D8 round 2): §15.7's `DispatcherView` is implemented in `frr-gym` over a per-recipient `BeliefCut`, not in `frr-belief` (D8 §27.8, §35.2), so `frr-belief` has no kernel edge. §15.4.4 now defines the truth-stopped state D8 §27.6 rule 4 relies on (`RunState`, `TruthStop`, `HeldEffect`, `close_held`, `ActuationOutcome::HeldAtStop`), with FX-KERN-9.

Unanchored or drafter-chosen items, all labeled in the text:
- Every GB substituted value marked illustrative: prices, the $2,000 uncovered-call cost, yard times and rates, the unit-train circuit.
- TARGET thresholds chosen by the drafter:
  - GATE-KERN-5 (50 ms p99), GATE-PLAN-3 (2% gap), GATE-PLAN-5 (rank correlation 0.6);
  - TA-1D (1% regret), KILL-CREW-PAIRING (10%), the T-CREW-1 expectation (1.5×), A-YARD-5 (±10%).
- HYPOTHESIS items:
  - fixed-point T2a-live as D0 (PO-MICRO-5);
  - A-KERN-10 (round 0: stop in place; round 1: the admitted stopping, securement and relief envelope is conservative; location limits not modeled);
  - per-cut yard event sufficiency (A-YARD-3);
  - Canadian regime structure (round 1: text read; the three added clause types are HYPOTHESIS sufficient);
  - three-process fatigue model validity for rail T&E;
  - existence and redistributability of published blocking and yard benchmark sets (OPEN-PLAN-1, [U]); round 1: existence verified (INFORMS RAS 2014, 2019, 2024), use terms still open.
- Secondary-source FACTs (DR lines), labelled FACT[U] in round 1 per D1 rule 4: CPKC 8.4 h dwell, the two-person crew rule status, the 2026 national agreement, the CROR revision date. Canadian rule dates are now FACT from Transport Canada directly.

IDs for the integrator (D10) to register:
- PO: PO-KERN-1..20 (19 and 20 added in round 1); PO-MICRO-1..5; PO-PLAN-1..9; PO-YARD-1..6; PO-CREW-1..9.
- GATE: GATE-KERN-1..8; GATE-MICRO-1..3; GATE-PLAN-1..5; GATE-YARD-1..3; GATE-CREW-1..4.
- KILL: KILL-KERN-PDES, KILL-MICRO-LIVE, KILL-KERN-TASKS, KILL-KERN-FSDEP, KILL-KERN-D0, KILL-PLAN-COLGEN, KILL-PLAN-STATIC, KILL-YARD-QUEUE, KILL-YARD-MICRO, KILL-CREW-PAIRING, KILL-CREW-FATIGUE.
- OPEN: OPEN-KERN-1..11; OPEN-MICRO-1..4; OPEN-PLAN-1..5; OPEN-YARD-1..4; OPEN-CREW-1..6.
- GB: GB-KERN-1..4; GB-MICRO-1..2; GB-PLAN-1..3; GB-YARD-1..2; GB-CREW-1..3.
- A: A-KERN-1..11; A-MICRO-1..3; A-PLAN-1..6; A-YARD-1..5; A-CREW-1..5.
- Tests and fixtures:
  - new: T-KERN-12..T-KERN-17, T-KERN-1b (were T-012..T-017 and T-001b, continuing B2's numbering), T-PLAN-1, T-YARD-1, T-CREW-1;
  - amended: T-KERN-8, T-KERN-10 (were B2 T-008, T-010);
  - round 1 re-keyed every bare B2 test ID in this draft to T-KERN-n (D10a App B.5, ID-23; §40.6 #29), and B3/B6 references to T-GYM-n and T-ASSET-n;
  - fixtures FX-KERN-1..8 (6..8 added in round 1);
  - US HOS clause IDs US-A1..US-E.
- Refusal codes after App B.6 and ID-42 (OPEN-KERN-9 awaits only the adoption receipt; ID-42 settled the families, r4): RC-701..705, RC-720 (was RC-706), RC-730 (was RC-521), RC-522..524, RC-610 (was D5 RC-608), RC-241, RC-131, RC-132. Round 3 cites D8's RC-721 and RC-406, and uses RC-603/RC-604 for `ForkRefusal`.
- Registries: registries/zero_delay_edges.toml, registries/frr-streams.toml, registries/plan_constraints.toml; round 2 adds registries/entity_kinds.toml (the `EntityKind` values, including `Cut`) and registries/d0_record_families.toml (D0 witness record families).
- Round 2 IDs and fixtures: no new PO, GATE, KILL or OPEN IDs. New fixture names `fx-flat-1` and `fx-hump-1` (§17.3), and FX-KERN-9 (truth stop, §15.4.4; I5 companion edit for D8 §27.6 rule 4). Extended: PO-KERN-2, -15, -17, -18; T-KERN-12; PO-MICRO-3; PO-PLAN-1, -8; PO-YARD-2, -3, -5; PO-CREW-1, -8; TA-3, TA-4, TA-6; T-KERN-4, -6, -14; GB-KERN-2; A-YARD-3; OPEN-YARD-3, OPEN-PLAN-3, OPEN-CREW-2. New plan-checker constraint family "dated resource occupancy" for registries/plan_constraints.toml.
- Crate-map items for D9:
  - frr-core::rng (lifted Philox core and `DrawKey`; added by ID-31, name per ID-46);
  - frr-core::key (`EntityKey`, `EntityKind`, `Phase`, `EventKey`, `ConsistRevision`) and frr-core::service (`CarPhaseKind`, `WaitCause`, `PlacementKind`, `PlacementNotice`, `ConstructiveCause`), round 2 (R2 review C item 1), for §35.2's foundation row;
  - frr-plan modules schema/check (ID-31, as amended by ID-57); `frr-plan-solve` holds the engines, dispatch and decomp (ID-57; round 1 proposed it as R1 I3 P2);
  - frr-crew modules plan/verify; round 3: `hos` (shared factual schema and rule data), `plan`, `check` and `verify`, where `verify` imports neither `plan` nor `check`, and `frr-crew` reads `frr-regime` row identities (`LawVersionId`) as `frr-mow` does (a new `crew → regime` edge for §35.2);
  - round 3: frr-core::key adds `UnitId`, `SegId`, `GrantId`, `RailroadId`, `InterchangeId`, `HandoffLineageId`, `HandoffAttemptId`, `ShipmentId`, `ShipperSiteId`; frr-core::service adds `ServiceRun`, `PlanId`, `ServiceSymbol`, `ServiceDate`, `AssignmentRef`, `HandoffState`, `HandoffRefusal`; `ServicePromise.recipient: PartyId` needs `frr-plan` to read `frr-net`'s party key (check against §35.2);
  - frr-yard as kernel-phase handlers.
- Round 3 IDs and fixtures: no new PO, GATE, KILL, OPEN or RC IDs from this draft (RC-406 and RC-721 are D8's, adopted). New fixture name FX-KERN-10 (two holders of one direction). Extended: FX-KERN-2, FX-KERN-9; PO-KERN-5, -15, -20; PO-PLAN-1, -8; PO-YARD-3; PO-CREW-4, -5, -8; GATE-CREW-1, -2; GATE-KERN-6; TA-2, TA-6; T-KERN-3, -12, -14; OPEN-YARD-2.
  - The domain tag "MICRO" for Timetable IDs needs confirmation against the spine ID scheme.
- Round 5 IDs and fixtures: no new PO, GATE, KILL, OPEN, FX or RC IDs. New generator and rule card names `gen:plan-parity-small/v1` (§16.10, used by GATE-PLAN-1) and `rule:hazmat-placement-synthetic/v1` (§16.6, the RC-405 synthetic rule). Split: GATE-PLAN-2 into three separately filed parts under its existing ID. Amended: PO-CREW-6 (one roster predicate, Canadian certificates); GATE-YARD-2 and GATE-CREW-3 name their runners. New module `frr-crew::roster` (imports `hos` and `plan`; §35.2 row for D9). Renamed: the kernel's `WorkWindow` to `UnitWorkWindow` (D6's `WorkWindow` keeps the name; D7 `PossessionPlan` uses it), §16.4's checker record `Violation` to `PlanViolation` (HOS findings are `HosViolation`; §26.9's compliance Step is I4's), and the kernel's restriction to `UnitRestriction`.
- Round 6 IDs and fixtures: no new PO, GATE, KILL, OPEN, FX or RC IDs from this draft (RC-722 is D8's, adopted as `PrivateReason::CrewCallConflict`, CO6-I5-6). New types `TonnageRatingRow`, `CrewContact`, `ContactInitiator`; new event variants `YardEvent::BoardingClosed`, `ActivityEvent::Contacted`, `NetEvent::RestrictionApplied` and `RestrictionCleared` (replacing `RestrictionChange`). Extended: the §17.5 boarding fixture, §15.13's restriction fixture, PO-CREW-6's placement, KILL-CREW-PAIRING's runner; KILL-KERN-CONT's trigger is now D1 BET-9's census (CO6-I1-5); OPEN-YARD-4's default synced to OPEN-SRC-1; consumers of D4 §14.3's sealed input tables named (CO6-I2-3); §16.7's M1 witness adds the delayed miss report (CO6-I5-6); the `ReplayOracle` injector is a trusted composition, never `frr-agent-ref` (CO6-I6-1). Round 6b: new type `RuleProfileRef` and field `BorderScript.release_profile`; new `Handler::SAME_TICK`; PO-KERN-6 and OPEN-KERN-11 amended; no new ID.
- Round 7 IDs and fixtures (deep review): new PO-KERN-21, -22, -23; PO-MICRO-6, -7; PO-PLAN-10, -11, -12; PO-YARD-7; PO-CREW-10, -11. New GATE-KERN-10 (M5), GATE-PLAN-6 (M5) and KILL-PLAN-SUIT (M6). New OPEN-KERN-12 and OPEN-MICRO-5. New fixtures FX-KERN-11 (shared-unit separation), FX-KERN-12 (securement), FX-KERN-13 (stored draft-gear energy, review suite case 6), FX-KERN-14 (bridge and tunnel grade, case 7), FX-KERN-15 (facing-point local work, case 8; D1 NS-11's physical control), FX-KERN-16 (two tracks, four blocks, case 9), FX-KERN-17 (two-person crew and missing duty history, case 10) and FX-KERN-18 (equal-gross 40 ft and 60 ft strings on a 25 m span). New refusal codes from I3's blocks: RC-410…415 (4xx) and RC-731…734 (7xx); RC-416…419 and RC-735…739 stay unassigned. Amended: PO-MICRO-4, PO-CREW-8, T-KERN-11, GATE-KERN-4, GATE-KERN-9, GATE-MICRO-1, GATE-PLAN-4, GATE-YARD-1, GATE-CREW-1, GB-PLAN-3, OPEN-CREW-3. New modules `frr-crew::project` (the projection moved out of `hos`) and `frr-yard::maneuver`. New types needing §35.1 homes (I6): `ControlState` consumers, `OccupiedInterval`, `SeparationWitness`, `SecurementProof`, `PneumaticState`, `LineGrade`/`TrainGrade`, `BoundaryPort`, `WaitDependency`, `EquipmentRouteCompatibility`, `VehicleBasis`, `EquipmentSuitability`, `ConditioningTask`, `BlockTrackAssignment` (frr-core::service), `ManeuverWitness`, `LocalWorkPlan`, `DutyHistory`. No retired ID is reused.
- Cross-section contracts to align with other drafters:
  - UsageEvent enum (§15.18) with §23 Paymaster (CF-06);
  - interchange split with §22 frr-interchange;
  - GATE-KERN-5 co-owned with §33 Ballast;
  - calibration contract with §21 Yard Check;
  - OPEN-CREW-1/5 and OPEN-KERN-4 with §26 Rule Book;
  - crew desk rung with §29 and OPEN-AUTH-3 (was OPEN-B3-05).
  - All § cross-references should be checked against the spine section map.

Process note: one search command accidentally printed lines from files under .mor/. They were not used as sources, and no claim in this draft depends on them.
-->
