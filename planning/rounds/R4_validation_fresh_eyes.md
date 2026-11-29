# R4 validation: fresh-eyes checks on PLAN_round4.md

Reviewer: a fresh implementer with no prior context, using only `PLAN_round4.md` (19,972 lines, dated 2026-11-28).
Line numbers refer to that file. Quotes are verbatim and kept short. External files the plan cites (the spine, B1–B8,
D1–D10, `_ID_INDEX.md`, the mining and robotics plans) were deliberately **not** opened, so a gap that only an external
file fills counts as a missing input. Appendix L reproduces the binding rulings, so they count as in-plan. Items already
queued in `R4_carryover.md` are not re-reported. Where a finding touches one, it is marked "(queued, CO4-…)".

**Method.**
- **Sample.** Six new items were picked by hand under the brief's constraints. None of them was sampled by R1–R3 (BD-0077,
  -0162, -0225, -0106, -0073, -0219, -0153, -0178, -0230; WP-16, -17, -19, -20, -27, -32, -37, -42, -51). The set
  includes an M0 item (BD-0040), M4+ items (WP-56, WP-61), Tariff and Paymaster items (BD-0277, WP-61) and Fieldbook and
  Roadbed items (WP-56, BD-0040). The other two cover parts no earlier round sampled: Trip Plan (WP-18, on the longest
  blocking chain) and the round-4 Canadian hours-of-service (HOS) bead (BD-0287).
- **Parallel reviews.** The self-containment passes (three pairs) and the Flow D trace ran as four parallel fresh-reader
  reviews. None was shown the others' findings or this reviewer's hypotheses. The fix-landing check, the dependency graph
  and the steady-state judgment were done directly.
- **Independent agreement.** Two reviewers found two blockers independently:
  - the commercial front end has no bead (Flow D and BD-0277);
  - the base Canadian HOS clauses have no bead, and BD-0115 runs Canadian cases at M1 (Flow D and BD-0287).
- **Quote check.** About 75 quotes were re-checked against the file, including every quote behind a top-10 fix. One
  reviewer claim was corrected: `frr_crew::check::plan` is sketched (8296). It is not built: no bead names it, and its
  argument types are undefined.
- **Graph.** The scripts `dag_check.py`, `facts2.py` and `rules79.py`, written for this report, read only §44.2, §44.3
  and the §45 tables, and are kept in the session scratchpad.

| Kind | Item | Plan line | Milestone | Why picked |
|---|---|---|---|---|
| Seed bead | BD-0040 Rights graph with R-1 Schedule 702/700 parity residuals per Class I × state | 18018 | M0 (WP-08) | M0; Roadbed; feeds the M0 wedge gate GATE-NET-RIGHTS |
| Seed bead | BD-0277 `frr-econ::pricing` M1 engines and the `price_episode` dispatcher | 18171 | M1 (WP-26) | Tariff; a round-4 bead built from R3's queued CO3-14 (a) |
| Seed bead | BD-0287 Canadian ss.7.6–7.10 duty-extension rows (with its consumer BD-0233, GATE-CREW-4) | 18284 | M3 (WP-50) | A round-4 bead; Rule Book with Extra Board; a Flow D cross-check |
| Work package | WP-18 Trip Plan core (BD-0095…0099) | 17702 | M1 | Never sampled; on the 27-WP blocking chain |
| Work package | WP-56 Fieldbook head-to-head (BD-0245, -0246) | 17740 | M4 | Fieldbook; M4 |
| Work package | WP-61 MXN certification (BD-0255) | 17745 | M5 | Paymaster; M5 branch terminal |

## 1. Self-containment check

### 1.0 Results at a glance

| Item | Rating | Missing inputs | Biggest blocker |
|---|---|---|---|
| BD-0040 rights parity (M0) | **Implementable with guesses** (heavy) | 12 | No rule maps NARN spans, marks and track classes to R-1 respondent × state × column cells, and the acceptance cannot fail |
| BD-0277 pricing dispatcher (M1) | **Not implementable** | 13 | No bead builds `frr-econ::quote`, `::shipment` or `::billing`, so `PricingInput::Commercial` has no producer. BD-0143, whose pricers the dispatcher calls, is outside the closure |
| BD-0287 + BD-0233 Canadian extensions (M3) | **Not implementable** | 10, plus 2 contradictions | No bead builds the base Canadian clauses that ss.7.6–7.10 extend, so the extensions extend nothing, and GATE-CREW-4's "actual CA verifier run" has no clause denominator |
| WP-18 Trip Plan core (M1) | **Implementable with guesses**, except that BD-0099 **cannot be filed** | 11, plus 2 contradictions | Internal GATE-PLAN-2 compares decomposition solvers that arrive in WP-43 at M2. The checker's crew predicate has no builder and contradicts "Imports only `schema`" |
| WP-56 Fieldbook head-to-head (M4) | **Not implementable** as an experiment; the harness and the gate record can be built | 12 | No bead produces the sealed NAIP truth labels (SRC-US-020 has endpoint "—", [U]), and none fits the learner or J on real regimes |
| WP-61 MXN certification (M5) | **Not implementable** | 12 | The WP has only a gate bead. GATE-FA-3 has no throughput threshold, and the Mexican books' functional currency is open (OPEN-FA-7) |

**Trend.**

| Round | Implementable | With guesses | Not implementable | Split ratings |
|---|---|---|---|---|
| R1 | 0 | 4 | 2 | — |
| R2 | 0 | 5 | 1 | — |
| R3 | 0 | 3 | 1 | 2 |
| R4 | 0 | 2 | 4 | 1 (WP-18) |

- Across four rounds, none of the 24 sampled items has been implementable as written.
- Two of this round's "not implementable" verdicts are M4–M5 work packages, which §45.1 says are split before their
  milestone (17933). The brief required them.
- The significant result is the full-detail items: the M0 bead (BD-0040) and both M1 items (BD-0277, WP-18) still need
  the owner.

**The class of blocker has moved again.**
- R1: WP wiring.
- R2: bead edges and undefined types.
- R3: gate evidence that is not a PO.
- R4: producers named only by module or section, never by bead. Examples:
  - "`frr-econ::quote`, `::shipment` and `::billing`" (9840);
  - the base Canadian clause rows;
  - `frr_crew::check::plan` (6338);
  - `frr-core::service`;
  - `registries/plan_constraints.toml` (6326);
  - the NAIP labels;
  - Mexican episodes.

  Rule 12's producer map is a "Declared producer map" (17810) held in the prototype script, not in the plan. It
  therefore lists only what its author knew to declare, and all of these pass.
- A second R4 class is gate timing that no rule checks. Examples:
  - GATE-PLAN-2's M3 external part is filed by the M1 bead BD-0099 (16767);
  - its M1 internal part needs M2 solvers (6509);
  - OPEN-REG-8 is due "M2" (17332), but its implementer is the M3 bead BD-0287;
  - BD-0115 runs Canadian cases at M1, which §20.4 forbids (8202).

### 1.1 BD-0040 · Rights graph with R-1 Schedule 702/700 parity residuals (18018; WP-08; M0)

**Asks.** Compare the Roadbed rights graph with R-1 Schedules 702 (by state) and 700 (system) for each Class I, and
class every residual. The acceptance reads "Every residual classed; called parity (MF-1, ID-40)".

**Well specified.**
- The BNSF 2025 known answer and its arithmetic.
- The residual-class list (3296).
- The registration fields, and the ID-40 naming.
- GATE-NET-RIGHTS's "unexplained system residual per Class I ≤ 5%" (3459).
- The closure: 20 beads, which include the R-1 700/702 parser (BD-0032).

| # | Missing input | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | No twin-side mileage mapping | 3295 "NARN's BNSF-owned main proxy is 24,092 mi" | No rule says which NET classes, which of RROWNER1–3 and which TRKRGHTS fields feed the owned, class, trackage-rights, road-mile or track-mile cells. This mapping is the computation |
| 2 | Unit mismatch | 18018 "per Class I × state"; 3446 "Every expected respondent × state cell" | App. J lists respondents (BNSF, CSX, GTC, NS, SOO/KCSR, UP). The alias table folds subsidiaries into parents, against 3224 "Affiliated legal entities are never merged." Nothing maps NARN marks to GTC or SOO |
| 3 | No state assignment | 3294 Schedule 702 "by state" | No rule assigns spans to a state or province, and no boundary source is named |
| 4 | Party inputs have no source row | 3221 "Mint parties from the FRA owner-code list and from STB FD control decisions." | App. J has no FRA owner-code row, and the STB docket source is "[U]". BD-0076 (party resolution) is M1 and depends on BD-0040, so the M0 parties have no producer |
| 5 | The gate has no denominator | 3459 "≤ 5%" | It does not say whether that is of Schedule 700 Total 1 and 1J, the grand total or the 702 sum. The filing year and its pairing with a NARN release are unpinned |
| 6 | The acceptance cannot fail | 18018 "Every residual classed" | "unexplained mileage" (3296) is itself a class. The 5% test lives only in BD-0042 |
| 7 | Producer missing from the closure | 3296 "unavailable coverage" | That class needs BD-0039's coverage report, which is not upstream of BD-0040 |
| 8 | No source row for the known answer | 3297 the publisher PDF `25R1.pdf` | App. J registers only "Excel per carrier". 12119 calls R-1 "System-level only; schedule numbers to verify (OPEN-FA-6)", against §12.7's state-level FACT |
| 9 | Unstated scope | 3356 "and §26's applicability checks" | PO-NET-17's rights view is proved at M0 by BD-0041, whose only rights producer is BD-0040, while Rule Book v0 is M1 (partly queued, CO4-I4-4) |
| 10 | Name collision | 3048 `restrictions: Vec<Restriction>` | This clashes with §15's kernel `Restriction` (5176). No parity-report or residual type exists. `InstrumentRef` is "owned by §26", which never defines it (queued, CO4-I6-3) |
| 11 | Index against owner | 17234 "M2 \| GATE-NET-RIGHTS residual classes" | The owner row says "Non-blocking for GATE-NET-RIGHTS (M0)" (3493) |
| 12 | External-only endpoint | 19494 "As recorded in B1 W3" | The 2021 NARN copy that BD-0038 (upstream) replays has no in-plan endpoint |

### 1.2 BD-0277 · `frr-econ::pricing` M1 engines and `price_episode` (18171; WP-26; M1)

**Asks.** Price quote, contract and tariff linehaul with minimums and an escalator, the fuel-surcharge (FSC) program,
switching, storage, accessorials and demurrage behind `ChargeAuthorityReceipt`. `price_episode` routes each
`PricingInput` to its pricer.

**Well specified.**
- The `ChargeAuthorityReceipt` fields and the `PricingInput` enum.
- The closed 13-variant `TypedEvent`, and `PricingGap`/`GapKind`.
- The Part 1333 FACT text, the exposure-floor formula, and the amendment known answer (USD 100 + 12 − 80 − 3 = 29).
- The §35.2 reverse-closure check on `ledger`.

| # | Missing input | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | No bead for the front end | 9840 "The front end above, and the triggers of §22.9."; 9844 "one M1 bead for these engines inside WP-26" | That one bead became BD-0277, the pricers. Nothing mints `ShipmentId`, commits `QuoteAcceptance`, derives `ChargeId` or builds the `CommercialTrigger` fold, so `PricingInput::Commercial` has no producer. Flow D found the same gap independently (§3 #7) |
| 2 | Producer outside the closure | 18171 "the §22.9 charges in BD-0143's `frr-interchange`" | BD-0277 depends on "0140, 0147" only. A dispatcher that calls `frr-interchange` cannot compile first |
| 3 | No builder named for the ledger pricers | 9857 (keys only); 10206 "composes this routing with the stateful-in-input fuel fold" | No bead is named for the crew-pay, fuel-fold and realized-work pricers it routes to |
| 4 | No signatures | 10206 | Only `price(input, ctx)` is typed. `price_episode`'s input, output and gap aggregation are not, and neither is any per-family pricer |
| 5 | Type contradiction | 9727 `competing: Vec<PricingAuthority>`; 10090 "Refuse; return the missing premises and competing instruments" | `PricingGap` (10285) has `missing` and `blocks`, but no `competing` field |
| 6 | Missing numbers | 9708 `pub lag: Weeks, pub strike: Money, pub step: Money,` | No surcharge per step, index averaging window or index rounding, and no bead produces the index series |
| 7 | Undefined types | 9706–9725 `Minimums`, `IndexEscalator`, `UnitLaw`, `RoundingLaw`, `RateBasis`, `LaneScope`, `PricingContext` | No default rounding for linehaul and no mass law for per-ton rates (queued, CO4-I6-3) |
| 8 | No instruments to price | 4403 "tariff and contract books" | Shortline-1's list rates, contract, FSC program, accessorial rates, demurrage rule and approved-band table have no contents and no producing bead |
| 9 | Input after its consumer | 9739 "stay OPEN-REG-4"; 17328 OPEN-REG-4 "M2" | PO-ECON-11 (BD-0145, M1) needs the notice and calendar terms, and no synthetic default is given |
| 10 | No applicability rows | 12267 "Part 1333 rows seeded" | No bead seeds the Part 1333, EP 661 or §11101 rows the receipt cites. The pointer at 9724 says §26.5, but `Applicability` is in §26.3 |
| 11 | The acceptance is thin | 18171 | The only failing condition is the missing-receipt gap. There are no known answers for linehaul, FSC, escalator or minimums, and §35.2's "BD-0277's dispatcher build exercises the four producer paths" (15839) is not in the acceptance |
| 12 | Two routings for demurrage | 10228 (`Usage`, Placement and Release) against 9909 `Accessorial { … }` (`Commercial`) | A `Revenue` event needs a `ChargeId`, which only the missing billing module derives |
| 13 | No trigger attribute | 9737 "joint notice to the serving Class I carrier" | Shortline-1 is a short line, and no carrier-class attribute selects the §1333.3 branch |

### 1.3 BD-0287 · Canadian ss.7.6–7.10 duty extensions, with BD-0233 (18284, 18249; WP-50; M3)

**Well specified.**
- The fixture: three identical 12 h prefixes, then 4 h and 5 h of waiting, the 08:00 branch, and the emergency report
  timed from the emergency's end.
- The "no additional operating margin" rule.
- The §20.5 interfaces (`DutyProposal`, `plan::deadline`, `verify`).
- Both acceptance texts can fail.

| # | Missing input | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | No base Canadian clauses | 18071 BD-0088: "CA and MX rows refused unless FACT"; 8483 GATE-CREW-4 | Nothing builds ss.3.1, 7.1, 7.4/7.11, 8, 9 or 10.1. s.7.7's rest extension needs the s.8 rest rows, and BD-0233 must run "the existing anchored-day, accommodation and cross-border cases" |
| 2 | Clause types still a hypothesis | 8199 "`HosRule` gains `RollingCap`, `RestByLocation` and `ResetBreak`; HYPOTHESIS" | No variant exists for s.7.6, s.7.7's shorter-of rest or s.7.8–7.9. `EmergencyExtension` (8140) is shaped for the US clause |
| 3 | An interface named once | 18284 "through WP-20's pinned-rule-data interface" (one occurrence in the plan) | WP-50 owns only "(extends `frr-regime`)", yet the bead adds branches to WP-20's `frr-crew::plan` and `::verify` (§44.4 rule 18). One bead writing both also weakens PO-CREW-8's separately written verifier |
| 4 | Rest-start rule not pinned | 8186 "Compute the rest start from the applicable release or accommodation facts" | The FACT text extends the rest period, while the DESIGN text moves its start. It does not say which day's 08:00, or in which zone. The "pinned interpretation" has no source or register row |
| 5 | Undefined term | 8187 "4 h eligible waiting" | "Eligible" is undefined, `ActivityKind` has no recrew-waiting kind, and it is not said whether s.7.6's 45 minutes count toward s.7.7 |
| 6 | Predicate not given | 8185 "A further extension under s.7.9 requires the stated safety predicate" | No predicate, extension length or Canadian emergency class (`ExceptionKind`, 8151, lists US causes) |
| 7 | No calendar | 8185 "within 3 business days" | No business-day calendar exists, and `ReportableInstance` is US-only (8334) |
| 8 | No denominator | 18249 "filed from an actual CA verifier run with clause and fixture denominators" | No bead writes the Canadian `LawVersion` rows that §26.9 asks for ("ss.7.1 and 7.6–7.10 as separate clauses", 12158) |
| 9 | No expected values | 8187 "Exercise the 08:00 branch independently" | No release times, base rest (12 h home or 10 h away) or expected rest ends, although 12157 makes Rule Book own "expected verdicts" |
| 10 | Source status | 19630 "Rule text by number is unverified here" | §20.4 labels ss.7.6–7.10 FACT, but SRC-CA-022's licence is Unchecked, and BD-0233 admits Canadian rows only as FACT |
| 11 | Contradiction (timing) | 17332 OPEN-REG-8 "M2 \| GATE-CREW-4 (CA)" | The implementer (WP-50) is M3 |
| 12 | Contradiction (milestone) | 18098 BD-0115 (M1) "cross-border duty-scope cases on the admitted Canadian clauses" against 8202 "run under GATE-CREW-4 once BD-0233 admits the CA rows, not at M1" | PO-DET-2 needs "the Canadian maximum-duty calculation" (15382), and GATE-DET-INPUTS says "Fail: no M1 exit for the affected inputs" (15385). So the M1 exit hangs on an M3 input |

### 1.4 WP-18 · Trip Plan core (17702; BD-0095…0099; M1)

**Well specified.**
- The ID-57 package split and its closure check with planted failures (BD-0095, §35.2).
- The `PlanCertificate` and `CheckReceipt` fields.
- The negative-cycle flow certificate and its mutants.
- The itinerary producer and checker, with the M1 witness.
- The dated resource witness (6351).
- PO-PLAN-1's potency rule.

| # | Missing input | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | Trait with no signature | 6171 "defines the ReplayOracle trait that frr-kernel implements" | No `trait ReplayOracle` exists anywhere: no inputs, seeds, receipt or KPIs. BD-0095 must still ship it with a test implementation |
| 2 | Crew predicate unbuilt | 6338 "`frr_crew::check::plan`, §20.5; findings, not refusals" | It is sketched at 8296, but BD-0092 (18075) and the crate row (15732) name only `call`, `movement` and `regime_loaded`. `PlannedCrewAssignment` and `PlanCrewFinding` are undefined |
| 3 | Module with no writer | 18078 "the shared service vocabulary (`frr-core::service`)" | The WP-03 row lists only `::time`, `::rng`, `::refusal` (17687). No bead writes `ServiceRun`, `HandoffState` or `CarPhaseKind` |
| 4 | Registry with no writer | 6326 "the constraint registry (`registries/plan_constraints.toml`)" | No bead creates it, and no `ConstraintId` list exists |
| 5 | Producer after its consumer | 6335 "hp per ton ≥ service minimum \| §15.13 T2b oracle" | The T2b oracle is BD-0278 at M2, and WP-18 has no edge to WP-16. The continuity check also needs running and deadhead times |
| 6 | External-only rule | 6341 "Synthetic placement rule (B3 RC-405)" | RC-405 appears only here, so the hazmat cases cannot be written |
| 7 | No instance generator | BD-0098 "200 instances vs `milp` and enumeration" | No generator, size range or seeds |
| 8 | Lifts not scheduled | 6298 "LP relaxation via `fmine-lp` PDLP" | No bead lifts `fmine-lp` or `fmine-optimize`, although OPEN-PLAN-2 is due at M1 |
| 9 | Acceptance with no criterion | 18080 "Solves `gen:shortline-mini/v1` instances" | No objective values, no penalty for unfilled orders (6293), and no formulation for `RollingMip` (6300). The mini world's freeze (BD-0273) is outside the closure |
| 10 | Missing producers | 6381 "searches the checked dated occurrence graph" | The itinerary producer needs the checker's run expansion and §12.7's operating-leg witness, both outside BD-0097's closure (partly queued, CO4-I3-4) |
| 11 | Undefined schema types | `TrafficSelector`, `BlockDest`, `WeekTime`, `PoolRule`, `NumTol` and others | (queued, CO4-I6-3) |
| 12 | Contradiction (imports) | 18079 "Imports only `schema`." | This conflicts with item 2's crew predicate, item 5's T2b data and §35.2's "`plan` may use crew contracts". PO-PLAN-2's dependency gate would fail the checker the plan describes |
| 13 | Contradiction (gate timing) | 6509 "the decomposition solvers must match exact `fsci-opt::milp`"; 16767 "M1 (internal) / M3 (external) \| BD-0099" | The decomposition solvers are WP-43 (M2). The M3 external part is filed by an M1 bead titled "internal GATE-PLAN-2" (18082) |

### 1.5 WP-56 · Fieldbook head-to-head (17740; BD-0245, BD-0246; M4)

**Well specified.**
- J's functional forms and priors (§13.9).
- The lowest-baseline rule (≥ 10%, strictly positive gain).
- PO-INF-8's ≥ 0.9 posterior and its M1 fixture.
- KILL-INF-3's 2% threshold and its filer.
- The four arms, the M2/M4 split (ID-34), and the WP and bead edges.

| # | Missing input | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | No truth producer | 3850 "A NAIP desk audit, stratified random over subdivision-segments" | BD-0027 commits only the sample manifest. No bead labels imagery, and SRC-US-020 has endpoint "—" and "[U]" (19516) |
| 2 | No size or power | 3859 "an unpowered comparison leaves the scope unresolved" | No audit size, power target or minimum group count |
| 3 | Holdout reuse unstated | 3936 "Audit 50 NAIP subdivision-segments" (GATE-INF-SIDING, M2) against 3865 "The M2 rehearsal spends no real-holdout α (r3)." | It is not said whether M2's audit and M4's share the one sealed "Val" sample |
| 4 | Three of four estimands have no reference | 3850 "Usable extent, class or control is scored only where an independent applicable record" | No bead acquires such records. Partner evidence is on the firewalled M-P branch |
| 5 | Canada and Mexico have no truth | 3850 "jurisdiction-appropriate admitted references" | None is named, and NAIP is US-only |
| 6 | Decisions undefined | 3858 "three canned decisions (siding addition, capacity-screen pass, corridor ranking" | These are never defined. DR-4's "decision gain" (18688) conflicts with 3862's "decision use unresolved" admission |
| 7 | No real-regime fit | 3628 "A learner, trained on labelled regions" | BD-0219 fits only on Test Track. WP-56 is size L but has one test bead and one gate bead |
| 8 | Missing numbers | 3864 shuffled-label control; 3938 coverage band; 3859 issuance rule; 3862 adjustment method | No procedure or default for any of them |
| 9 | Undefined scores | 3854 "coverage-adjusted interval score"; 3852 "the B0 analogue" | Neither the score nor B0 is defined (the `BaselineRule` body is queued, CO4-I6-3) |
| 10 | Regime vocabulary drift | 3851 "R-SC, R-SH, R-SL, R-CA" against §21's tags (8574) | R-NC and R-MX are dropped without a reason |
| 11 | No aggregation rule | 3943 "by ≥ 2%" | No rule for aggregating across estimands and regimes |
| 12 | Weak acceptance; vacuous map | 18262 "KILL-INF-1 evaluated."; 18261 "PO-INF-11 at M4 scale"; 17832 the PO-INF-8 map row lists only 0219 | 18262 is the pattern rule 22 says round 4 removed (§2, fix 2). Rule 8 passes with no M4 inputs listed |

### 1.6 WP-61 · MXN certification (17745; BD-0255; M5)

**Well specified.**
- The pending-pair saga and `PairState`, the slot automaton and the evidence triple.
- PO-FA-1 (to the cent) and PO-FA-6.
- The interim posture.
- The branch-terminal placement and BD-0275's dated month-12 filer.
- The WP-61 row, BD-0255, the §40.3 row and §43.10 agree with each other.

| # | Missing input | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | No work beads | 17745 "(extends `frr-fa-bridge`)"; BD-0255 is the only `WP-61` row | Nothing implements the MXN books, the chart import or the bridge changes |
| 2 | No threshold | 10896 "Mexican sampled episodes certified, measured by certification." | Compare GATE-FA-1's "≥ 20 sampled US episodes per week certified" (10894). FA-RAIL-ACC-16 covers "(US, CA)" only |
| 3 | No Mexican world | 4592 "Canadian and Mexican variants are later family versions" | No bead builds a Mexican world family, and the kernel refuses Mexican crews with no loaded profile (8493) |
| 4 | No pack part | 10695 "Duty and PTU accruals (rates OPEN-REG-6)" | Pack part 15 (Tier C, MX) has no bead, and no bead resolves OPEN-REG-6 |
| 5 | Book topology open | 10918 "KCSM's functional currency; IFRIC 12 applicability" | OPEN-FA-7 is tied to "M5 \| GATE-FA-3" (17317). No Mexican chart is named |
| 6 | Re-pin undefined | BD-0255 "on the eligible pin"; 10615 "Refused by FA" | After the unit lands, this test inverts, but no bead re-pins FA or reruns GATE-FA-1/-2/-5/-6 |
| 7 | Cross-currency missing | 15165 "cross-book consolidation and translation posting are outstanding" | GATE-FA-3 names only FD-FA-RAIL-1, not FD-FA-RAIL-9, and the MX FX source is still a candidate (15161) |
| 8 | Timing by design | 10905 "MXN has not landed by month 12" against 16885 "When FD-FA-RAIL-1 lands (M5 target)" | By the plan's own target, the kill fires. "Landed" is undefined (FA trunk, release, or the frr pin), and the kill has no lifting condition |
| 9 | No producer for the M5 demo | 17600 "show a Mexican episode's MXN-denominated analytical close" | No task bead produces it, and BD-0256 depends only on 0249 |
| 10 | No ask-tracking bead | 10904 "file the upstream ask" | Rail Mill has BD-0239 for its asks, but FA has none |
| 11 | Open-period rule unclear | 10599 "First open period after FA ships the unit row; no back-posting" | It is unclear how this applies to 10-year episodes that start before the landing |
| 12 | Acceptance cannot fail | BD-0255 "or the current certification gap recorded" | It passes rule 22, but as a deliverable it can never fail |

### 1.7 Cross-cutting patterns

1. **Producers named by module or section, not by bead.** This was the most common blocker in every item (§1.0).
   - Rule 12 checks a declared map that lives in the prototype script, so it cannot see these gaps. R3 asked for rule 8's
     map to move into the plan, and it did (17822). Rule 12's map needs the same move.
   - The rule should also derive candidate producers from owner prose: "built by", "owned by §", "from §n.m".
2. **Gate timing is unchecked.**
   - Rule 13 orders beads, not gate evidence.
   - No rule compares a gate's §40.3 "When" with its filer's milestone, or with the milestones of the evidence it cites:
     GATE-PLAN-2, OPEN-REG-8, BD-0115 and WP-61's "landed".
3. **Acceptance still passes on any outcome in places.**
   - Rule 22 reports PASS, but BD-0223 "IDFREEZE not before M2" (18220), BD-0246 "KILL-INF-1 evaluated." (18262) and
     BD-0125 "R0–R1 rows exercised end to end" (18108) are gate beads with no pass or fail clause.
   - BD-0040's "Every residual classed" and BD-0255's "or the current certification gap recorded" let a bead close on
     "unexplained" or "gap recorded".
4. **Truth and reference data feed gates without an acquisition bead.**
   - Examples: the NAIP labels, the FRA owner-code list, the BNSF R-1 PDF, the STB dockets and the Mexican chart.
   - Several have "[U]" or "—" endpoints in App. J.
5. **Granularity terms drift.** Examples: "Class I" against "respondent" (BD-0040), "regime" against "tag" (WP-56), the
   ID families `ChargeId` against `ChargeComponentRef` and `Ccy` against `Currency` (§3), and
   `Violation` (a plan-checker record at 6274, used for HOS and compliance violations at 8336 and 12146).
   `Restriction` is defined in both §12 and §15.

## 2. Fix landing check (round 3's ten fixes)

Verdicts: **landed** (every named sub-item is in the plan), **partly** (some named sub-items are missing, or designed
but not executed), **not landed**. A residue already in `R4_carryover.md` is marked "queued".

| # | R3 fix | Verdict | Evidence (line · quote) | Still missing |
|---|---|---|---|---|
| 1 | Close the capital lifecycle seam (Flow C) | **Landed** | 11404 `pub struct AfeId(pub Blake3);`; 11405 `AfeRecord`; 11393 `SelectedProgram`. 7461 `renewal_needs(…) -> Vec<RenewalNeed>`, and 11437 "one `CapitalCandidate { kind: Renewal, need: Some(id) }` per `RenewalNeed`". 5511 `Construct { project: CapitalProjectRef …`. 10391 "one capex emitter, one lineage"; 10339 `Retirement { installation: InstallationId, vintage: PropertyUnitRef }`. 10890 PO-FA-11 "CIP → in-service equals the renewal lineage". 11438 "One renewal encoding rule". 10204 "§18 emits … quantity-only". 11680 G-CAP-10 refuses a split bundle. 18232 BD-0283 TASK-CAPITAL. 11439 and 17723: M2 renewal values "rest on §18's default empirical priors" | Residues, all queued: the desk table still offers "`approve: [AFE]`, `defer: [AFE]`, `reject: [AFE]`" (12418; G-CAP-10 refuses the split, queued CO4-I4-2 (a)); 11439 says PO-FA-11 lands with WP-49 (M3), while BD-0147 proves it at M1 (17848; queued CO4-I6-6 (e)); `AffordabilityReceiptRef` has no owner (15792; queued CO4-I4-2 (e)) |
| 2 | Close the checker's blind spots | **Landed**, with new counterexamples | 17808 rule 10 "Extended (r4, R3 fresh-eyes §6 fix 2)" for TA-, T- and FX- checks; 17822 the in-plan verification-input map; 17820 rule 22 "Acceptance criterion"; 17813 and 17814 rules 15 and 16 "FAIL (handed off)" | Rule 22's PASS has three counterexamples (BD-0223, BD-0246, BD-0125; §1.7 #3). GATE-CREW-3 is an M2 exit gate with no filer, which rules 9 and 20 cannot see (§4). Rule 12's map is still script-only (§1.7 #1). The §45.7 prose is round 3's (§4) |
| 3 | Make Cab recovery and refusals unambiguous | **Landed** | 14650 "`op.status --key <k> \| --request-ref <r>` … across sessions and `frrd` restarts"; 14679 "A missing or expired token is RC-313"; 14680 renewal; 14753 "Retry class"; 14920 `Refusal { … pub retry: RetryClass …`; 14725–14730 exits 4, 5, 6, 8 and 9 with codes RC-612…617 and RC-314; 14732 "One exit per code"; 14791 "`restart` (defined r4)" | App. B.6 registration of the new codes (queued, CO4-I5-2 (a)); §33.3 session durability (queued, CO4-I5-1 (c)) |
| 4 | Re-home GATE-MICRO-1…3 and give WP-16's M2 half its content | **Landed** | 17719 WP-35 "GATE-MICRO-1…3, GATE-DET-TABLE (BD-0266; r4, moved from WP-16)"; 18227 BD-0278 T2b oracle and TA-5; 18228 BD-0279 TA-1 and TA-1D with numbers; 18229 BD-0280 T-KERN-1b and T-KERN-2; 5584 the coupler law; 5587 PO-MICRO-4's tolerance; 5588 "Model error for outward rounding"; 4431, 4436, 4441 the Shortline-1 Davis, TE/DB and profile cards | T-KERN-2's 3DEP grade profiles have no producer: 18229 says "no bead yet produces the 3DEP grade profiles" (queued, CO4-I6-6 (d)) |
| 5 | Specify the continental scenario before WP-37 splits | **Landed** | 5715 "Continental v0 specification … WP-37 splits on this"; 5716 region partition; 5718 "32 worlds"; 5719 battery parameters and four alternatives; 5727 the `ContinentalScenarioV0` card; 17922 edge BD-0191 ← BD-0142; 18230 BD-0281 T-KERN-11; 18231 BD-0282 workload; 18189 BD-0192 "PO-NET-6 (M2 query and e2e part" | T-KERN-11's criterion is drafter-chosen: 18230 says "D5's T-KERN-11 row has no criterion yet" (queued, CO4-I6-6 (b)) |
| 6 | State WP-51's trust boundaries | **Landed** | 13880 "an EffectDraft is unsigned; frrd holds no key"; 14047 "It trusts ℓ, bounded below"; 18251 "At R3 there are no delegation epochs"; 18252 the defined red-team pass; 13823 authentication, `DoaRow` roles and `ReviewBundle`; 13937 `DoaRow`; 13948 `trait Connector`; 14117 macaroon audience, mode and verb; 16073 the deployment identity and custody manifest; 13824 multi-party sign-off; 14045 the EC-6 ℓ | — |
| 7 | Give BD-0230's split its inputs | **Landed** | 18282 BD-0284 authors the three predicates and the CA and MX rows; 18246 BD-0230 ← 0284, 0289, 0291; 7522 "v1 card scope … three families"; 7443–7447 `MaintenanceProgram`, `MaintenanceProgramRef`, `MowScheduleRef`; 18234 BD-0289 `WindowValuation` with `InterventionBody::PossessionProgram`; 18235 BD-0291 `gen:corridor-fallback/v1`; 7576 and 7590 the TARGET tolerances; 7397 the Mexican unit default | — |
| 8 | Make Cab paging, budgets and discovery explicit | **Landed** | 14636 paging with "`--limit` default and maximum (TARGET 50 and 500)"; 14639 the CLI and MCP name mapping; 14654 `frr verbs`, `frr next`, `frr retry`; 14713 "stdout carries only envelopes"; 14714 the `est_tokens` estimator; 14943 `omitted` entries with `fetch: NextAction`; 14656 the meta-verb paragraph sits after the table; 14835 the sample "is generated from" the goldens | — |
| 9 | Apply the index cure to the remaining derived text | **Landed** | 19051 "This entry is an index (r4, R3 fresh-eyes §6 fix 9"; 16514 "was "the single register … Section gate tables are views of it""; 7880 "Was (r1): a parallel-path paragraph … merged" | One stale pointer: 7877 still says "This replaces round 1's HYPOTHESIS below", which no longer exists. The §45.7 bullets are stale (§4) |
| 10 | State the numbers and admissions for BD-0153 and BD-0178 | **Landed** | BD-0153 (18136): the M1 scope, step 6 out of scope, the certificate checker, and "The solver is admitted to `frr-recon` by §35.2"; 8663 `AdmissibleState`; 8695 `BoundStatus`; 8935 "Default tolerances"; 15804 the solver admission. BD-0178 (18161) retitled "numerical reproduction"; 18172 BD-0286; 17664 the calendar row; 19622 SRC-NA-005; 7882–7884 the evaluation points, tolerance and closed-form check | BD-0178 "Reproduces the published fit within §19.6 step 3's tolerance", but step 3 defines that factor-of-two tolerance for "The held-out material comparison" (7881). A reproduction of a published fit should be held to something tighter |

**Summary.** All ten fixes landed (R3: 9 landed and 1 partly; R2: 7 and 3). Every residue is either queued or a
one-line edit. For the items a review names, the loop is now complete.

The new findings (§1, §3, §4) are not regressions. They come from parts no earlier round traced. Two observations:
- **The carry-over list has no status column.** Several rows are adopted in the plan text: CO4-I3-1 (10204), CO4-I5-1 (b)
  (16073), CO4-I2-2 (b) (15804), CO4-I5-5 (e) (10985). Others are still open: CO4-I1-1 (c), where `pub type Tick = i64`
  (4889) stands against `pub struct Tick(i64)` (15054), and CO4-I4-2 (a) (12418). A reader cannot tell queued from done
  without grepping.
- **Fix 1's G-CAP-10 is a guard over an unchanged desk schema.** The agent is still offered the per-AFE action it will be
  refused for.

## 3. Coherence check: Flow D, end to end

**The trace.** A US-origin carload for a Canadian consignee passes through these stages: quote and shipment (§22) →
trip plan and interchange handoff (§16) → custody transfer and border hold → crew and HOS at the crossing (§20) → car
hire and settlement (§22.9, §23) → regulatory rows (§26).

**Why Canada.**
- **Canada:** CAD is certified at M2 (GATE-FA-2, BD-0212). The Canadian HOS text is FACT with its own clause types.
  Interswitching, including the dated Prairie branches, is typed with M2 known answers (BD-0203). §26.9 includes the
  "when entering Canada" freight-car inspection branch.
- **Mexico:** a crew assignment is refused without a loaded profile (RC-406), and there is no MXN book through M4.
- **Where Mexico is ahead:** customs and fiscal paperwork. RMF and RGCE are in the §26.3 register (11886), the §38.3
  fiscal predicate is stated (12132), and BD-0192 runs its known answer (12134). Canada has no customs row at all.

### 3.1 Hop by hop

| Hop | Producer type / function (line) | Consumer | Bead(s), milestone | Status |
|---|---|---|---|---|
| 1. RFQ → quote | `ShipperMessage::Rfq` (9753), `Quote` (9782), §29 release | `commercial.rfq/1` | BD-0142 (demand), BD-0277 (pricing); no bead builds `frr-econ::quote`; M1 | **Break** |
| 2. Acceptance → shipment and car order | `QuoteAcceptance` (9788), `ShipmentRecord` (9794), `CarOrder` (6241) | §16 empty distribution | None for `::shipment`; M1 | **Break** |
| 3. Trip plan | `TripPlan` (6217), `TripPlanAttached` (5901); BD-0097's itinerary producer | Kernel; BD-0096 checker | BD-0096, -0097; M1 | OK |
| 4. Rights to the gateway and the Canadian leg | §12.7 operating-leg witness, `Interchange.ca_interchange`; §26.10 rights-evidence row | §16.6 rights predicate | BD-0098, BD-0079; M1 | OK (name issue, #14) |
| 5. Handoff and custody | `HandoffState` (6480), `YardEvent::Interchange*` (6714), `CustodyTrigger` (6491), `UsageEvent::CustodyTransfer` (5899) | §22.9 `frr-interchange` | BD-0114 (M1), BD-0228 (M3) | OK |
| 6. Border filing, hold, release | §38.3 item 4 prose (16210); `HandoffRefusal::BorderHold` (6488) | §16.9, as a refusal only; no §26 predicate | BD-0191/0192 (M2); adapters only in BD-0250–0252 (M-P) | **Break** |
| 7. Crew at the crossing | `HosRegime` (8108), `plan::deadline`, `check::regime_loaded` (8298), `verify` | Kernel guard | BD-0088/0092/0093/0115 (M1, US); BD-0287/0233 (M3, CA extensions only) | **Break and contradiction** |
| 8. Car hire | `CarCustody` (5886) → `InterchangeCharge::CarHire` (9882) → `TypedEvent::CarHire` (10293) | Paymaster | BD-0143, -0145; M1 | OK (currency unstated) |
| 9. Linehaul revenue | `CommercialTrigger` (9901) from `frr-econ::billing` → `price_episode` | `TypedEvent::Revenue` | BD-0277; no bead for `::billing`; M1 | **Break** |
| 10. Settlement | `SettlementStatement` (9920) → pending pair (§23.6) | Two FA books | BD-0143 (M1); BD-0209–0212 (M2, US and CAD measured separately); BD-0228 (M3) | **Contradiction and gap** |
| 11. Regulatory rows | `LawVersion` (11760), `AccessRemedy` (11939), `ComplianceMachine` (12141), the car-serviceability row | §22, §16, §27–§29 | BD-0087/0091 (M1), BD-0203/0206 (M2), BD-0233 (M3) | OK for access; **break** for customs |

### 3.2 Breaks, contradictions and name mismatches

1. **A hold at a crossing with no interchange has no state.**
   - The M2 witness tests "a through-carrier crossing that grants no second custody transfer" (17547).
   - The only hold is `BorderHold { expected_end: Option<Tick> }`, and only on an interchange refusal (6488).
   - `WaitCause` ends "InterchangeRefused, BadOrdered, Outage, HeldByPlan }" (6430). There is no customs-hold wait and no
     refusal code for one.
   - *Fix (§16.8/§16.9):* add a customs-hold wait keyed to the disposition and independent of any handoff attempt.
2. **Three models of a border hold.**
   - §16.9 says "Border holds are scenario resources with `Estimated` distributions" (6504).
   - §38.3 and §43.7 make holds evidence-driven (filing, disposition, release).
   - §22.9 maps a hold to "`Refused { cause: BorderHold { expected_end: Option<Tick> } }` and a re-plan" (9964), which
     ends the attempt. Yet §43.7 tests "a release while the receiving carrier still awaits the handoff" (17547), and no
     event turns a release into a resumed or new attempt.
   - *Fix (§16.9):* choose one model and name the consumer of the release.
3. **The "typed border inputs" have no types.**
   - §43.7 cites "the typed border inputs of §38.3 item 4" (17547), but item 4 is prose (16210).
   - No filing, arrival, disposition or fiscal-document struct or enum exists.
   - The card field `pub border: Vec<BorderFixtureRef>` (5731) is opaque, and nothing owns its target.
   - *Fix (§38.3, §15.14):* define the types and the `BorderFixtureRef` target.
4. **No US or Canadian customs rows or release predicates.**
   - §38.3 says "Rule Book supplies the scenario's applicability and release predicates" (16210).
   - §26.3 seeds only the Mexican fiscal and customs rows (11886). The CBSA and 19 CFR citations appear only in prose.
   - For a southbound-to-Canada car, only the CBSA branch applies, and it has no row.
   - *Fix (§26.3, §26.9, §26.10).*
5. **The M2 witness consumes an interface whose beads sit in M-P.**
   - §38's adapter obligations are proved only "in the actual deployment" (BD-0251, 18267, in WP-59, which opens on
     OD-11).
   - M2's BD-0192 "exercises PO-SRC-22's custody mutations" (18189), and §26.8 says "This fixture uses §38's data-only
     interface".
   - No M2 bead builds that interface.
   - *Fix (§45):* a WP-37 task bead for the synthetic border adapter.
6. **No customs observation channel or desk.**
   - The §27.7 "Regulator notices" row (12525) names STB, FRA, CTA, Transport Canada and the Mexican agency, but no customs
     authority.
   - The "Customs exception desk" was cut (18838).
   - So the witness's actor receipt "on its own clock" has no registered channel.
   - *Fix (§27.7).*
7. **The commercial front end has no bead.**
   - §22.8.1 lists "`frr-econ::quote`, `::shipment` and `::billing`" (9840) as M1 components.
   - The bead hand-off created "one M1 bead for these engines inside WP-26" (9844), which became the pricing bead
     BD-0277.
   - Hops 1, 2 and 9 have no builder. §1.2 #1 found the same gap independently.
   - *Fix (§45, WP-26; owner §22.8.1).*
8. **No bead encodes the base Canadian HOS clauses.**
   - BD-0088 has "CA and MX rows refused unless FACT" (18071), and BD-0287 adds only ss.7.6–7.10.
   - GATE-CREW-4 is filed from "an actual CA verifier run" (18249).
   - CO4-I3-3 queues only the extension work. §1.3 #1 found the same gap independently.
   - *Fix (§20.4, §45 WP-50).*
9. **Milestone inversion on the Canada–US duty crossing.**
   - BD-0115 (M1) runs "cross-border duty-scope cases on the admitted Canadian clauses" (18098).
   - PO-DET-2 needs "the Canadian maximum-duty calculation" (15382).
   - GATE-DET-INPUTS says "Fail: no M1 exit for the affected inputs" (15385).
   - §20.4 says the Canadian cases "run under GATE-CREW-4 once BD-0233 admits the CA rows, not at M1" (8202).
   - *Fix (§32.7, §20.4):* move PO-DET-2's Canadian case out of M1, or schedule a base-clause bead before M1.
10. **The crew model cannot represent a crossing crew.**
    - `CrewDistrict` has one `pub regime: RegimeId` (8073).
    - `ActivityRecord` has one jurisdiction, and no rule splits an activity at a border node.
    - `Certification` kinds are "Engineer49Cfr240 | Conductor49Cfr242" (8091), US only.
    - "each applicable regime is evaluated on its own scope" (8369), but scope is undefined.
    - *Fix (§20.3, §20.5).*
11. **`ChargeId` against component in settlement.** §23.6 says "the line-level difference by `ChargeId`" (10657), but
    §22.9 resolves mismatches "by component and revision" (9968). *Fix (§23.6).*
12. **`Ccy` is used but `Currency` is defined.** "`Money`, `Ccy`, typed IDs and the tick come from `frr-core`" (9450).
    `SettlementTerms` and `SettlementStatement` carry `pub currency: Ccy` (9915, 9923), while §32.3 defines
    `pub enum Currency { Usd, Cad, Mxn }` (15120). *Fix (§22.3, §22.9).*
13. **Cross-currency settlement is unspecified.**
    - Each statement carries one currency, and each book has "one functional currency per book" (10663).
    - FA's "cross-book consolidation and translation posting are outstanding" (15165).
    - Certification runs "with US and CAD measured separately" (BD-0212).
    - Yet PO-ECON-12 (M1) wants "a cross-currency payment with explicit FX" (10108).
    - No rule says which currency the bilateral statement uses or how the other book records it.
    - *Fix (§22.9, §23.6, with §32.3).*
14. **The interchange identity is split, and a crossing is classed both ways.**
    - §12's `Interchange` has `id: FacilityId` (3051), while §22.9 defines `pub struct InterchangeId(u32)` (9865).
    - Its kind list "Junction | InterchangeYard | InterswitchingZone | BorderCrossing" (3052) makes a crossing an
      interchange.
    - BD-0192 plants "border-crossing-as-interchange" as a mutation that must fail (18189).
    - The comment at 3059 still cites the retired "§22 `CommitmentState`".
    - *Fix (§12.5).*
15. **Stale field lists.**
    - §23.4.1's row "`CustodyTransfer { car, from, to, at, interchange }`" (10229) omits `lineage` and `attempt` (5900).
    - §22.9 asks the PO-ECON-1 fixture to keep "the border hold, the challenged charge and the later corrected payment"
      (9952), but the PO-ECON-1 row and BD-0145 omit all three.
    - *Fix (§23.4.1, §22.15).*

Queued, not re-reported:
- RC-131 against RC-406 for a Mexican crew already on duty at load (CO4-I5-4 (c)).
- `Jurisdiction` and `Country` are defined nowhere (CO4-I6-3). Not queued: their variant lists differ, "US | CA | MX |
  scenario" (8109) against "US | CA | MX" (11761).
- No bead authors the RMF/RGCE fiscal rows BD-0192 uses (CO4-I4-3 (c)).

**Well specified along the flow.**
- **The handoff machine.** One handoff state machine (§16.9) with the §22.9 mapping table. The custody trigger is pinned
  at admission, and one atomic `CustodyTransfer` is emitted per (car, lineage). The PO-PLAN-7 fixture runs in BD-0114 at
  M1 and is consumed by BD-0228 at M3, in the right order.
- **Commercial identities.** Replay-stable `ShipmentId`, `ChargeId` and `SettlementId`. Rule 11 segment bills are kept
  apart from joint through rates.
- **Rights and access.** Operating-leg rights search; the CTA s.111 witness; dated Prairie interswitching; s.6
  zero-charge empty legs.
- **Crew rules.** The Canadian s.7.7 4 h/5 h fixture, and the single RC-406 check used at proposal, actuation and load.
- **Money and clocks.** Money in `i128` minor units; FX as an exact rational with a selection witness; the four clocks.
- **Settlement saga.** The §23.6 pending-pair saga.
- **M2 against M3.** §43.7 explicitly reconciles the scripted M2 witness with M3's multi-carrier milestone.

**Verdict.**
- **The domestic interline backbone is sound.** It is fully typed from trip plan to car hire: hops 3–5 and 8, plus
  rights and access.
- **The border-specific hops are prose or unbuilt:** the hold and its release, the customs predicates, the crew who
  crosses, and the cross-currency statement. The commercial front end (hops 1, 2, 9) has types but no bead.
- **This is the pattern of Flows A and C:** rich sections, with an unowned seam between them. It is narrower this time.
  Hops 3–5 and 8 did not break, while R3's Flow C broke at both ends. All 15 fixes are bounded edits to named sections,
  not redesigns.
- **The M2 exit demo depends on it.** §43.7's synthetic border witness is an M2 demo, and it currently rests on
  breaks 1–6.

## 4. Dependency graph (§44 and §45)

Three scripts, written for this report (`dag_check.py`, `facts2.py` and `rules79.py` in the session scratchpad), parse
only §44.2's dependency cells, §44.3's level listing and the §45 bead tables.

| Check | Result |
|---|---|
| §44.2 cells equal the §44.3 listing (ranges such as "WP-36…WP-44" expanded) | **PASS**: 65 WPs and 201 edges in both |
| WP graph: all predecessors exist; acyclic | **PASS** |
| WP root and sinks | WP-01; sinks WP-53, -60, -61, -65 (the named branch terminals plus the main sink) |
| Every WP reachable from WP-01; every WP owns at least one bead | **PASS** |
| Bead graph: 291 beads, 611 edges, IDs 1–291 with no gaps; all predecessors exist; acyclic | **PASS** |
| Bead root and leaves | BD-0001; BD-0241, -0254, -0255, -0263 |
| Every bead's predecessors lie in its own or an ancestor WP | **PASS** |
| Every WP edge has a direct bead edge (ID-55) | **PASS**; only the advisory WP-36 → WP-37 has none |
| No bead depends on a bead in a later §45 table; every bead's table lies in its WP's milestone span | **PASS** |
| §45.1 map pairs present in the consumers' "Depends on" cells (rule 7) | **PASS**: 26 rows |
| Each WP's "Gates closed" gates are named by a gate bead of that WP, or marked "closed in WP-nn" (rule 9) | **PASS** |
| Every BD-nnnn and WP-nn cited anywhere in the plan exists | **PASS** |
| §45.7 facts table | Reproduced exactly: 148/74/64/3/2 by type; 217/65/9 by priority; 68/122/57/44 by table; 88/107/54/42 by WP first milestone; longest bead chain 51; longest blocking WP chain 27 |

**Verdict: the graph is a DAG with no orphan WP or bead.** Three findings sit outside the graph shape.

1. **An orphan gate.** GATE-CREW-3 is an M2 exit gate. §43.7 lists "GATE-PLAN-5 (§16), GATE-CREW-3 (§20)" (17540), and
   its owner row is "T-CREW-1 run; crew share of recovery delay and board-size marginal value reported | M2" (8482).
   - Its §40.3 filing-bead cell is "—" (16814). No §45 bead names GATE-CREW-3 or T-CREW-1, and no WP's "Gates closed"
     cell lists it.
   - Rule 9 reads only those cells, and rule 20 checks only the M1 exit set, so both pass.
   - The M2 exit bead BD-0224's acceptance is "Every M2 gate of §43.7 filed" (18221), which cannot be met.
   - KILL-CREW-PAIRING also depends on T-CREW-1 (8484).
   - The other 40 gates in the M2 exit set, and the M3 and M4 exit sets, have filers.
2. **The §45.7 prose is round 3's.** The table above it is current, but the bullets underneath say:
   - "65 WPs and 199 edges" (18334);
   - "The 20-row map in §45.1 binds 33 edges" (18338);
   - "The longest blocking chain has 26 WPs" (18340);
   - "273 beads and 547 edges" (18343);
   - "By type: 133 task, 73 test, 62 gate" (18345);
   - "The longest chain has 49 beads" (18349);
   - "The count is 273" (18366).

   None carries a round label, so a reader gets two answers.
3. **Arrow notation flips.**
   - §22.8.1 writes "WP-26 → WP-27, so that the pricers come after the `frr-ledger` contract they return" (9846), to mean
     WP-26 depends on WP-27.
   - §44.3 writes producer → consumer: "WP-27 → WP-26 (BD-0143 ← BD-0147 …)" (17753).
   - The §44.2 cell is correct.

## 5. Steady-state judgment

**Is the plan at the point where further review rounds produce marginal rather than structural changes?** Mostly, but
not yet everywhere.
- **The process layer is steady**, and so are Parts 0–II, Part VI and most of Part V.
- **The structural remainder is narrow and named.** It is the cross-border and commercial seam: §16.9, §20 for Canada,
  §22.8.1/§22.9, §23.6 FX, §26 customs and §38.3. To it add the M4–M5 experiment content (WP-56, WP-61) and two
  checker rules.

**Evidence.**

| Signal | R1 | R2 | R3 | R4 | Reading |
|---|---|---|---|---|---|
| Plan length (lines, output) | 15,786 | 17,470 | 18,968 | 19,972 | Growth slowing: +1,684, +1,498, +1,004 |
| Churn (App. K.3; `VALIDATION_round4.md`) | 28.7% | 19.7% | 22.7% | 16.6% | Falling; still above a 10% bar |
| Review items (high impact) | 94 (83) | 72 (62) | 66 (46) | 61 (46) | High-impact count flat for two rounds |
| Integrators' own estimate | — | — | — | "55–80% structural" (K.3) | Not yet marginal |
| Fresh-eyes items implementable as written | 0/6 | 0/6 | 0/6 | 0/6 | No change |
| Prior round's fixes landed | — | 7 + 3 partly | 9 + 1 partly | 10 | The loop is closed for named items |
| Flow traces with a missing hop | — | 2/2 | 1/1 | 1/1 (Flow D) | Narrower each time; the domestic backbone held |
| Graph and checker | — | PASS | PASS | PASS; one orphan gate; checker blind spots | Mechanically steady |
| OD and OPEN items in §42.2 (all; due by M1) | — | — | — | 167; 58 | Normal for a plan; not a structural signal |

Where round-4 churn concentrated (`VALIDATION_round4.md`):
- §44 76%, §45 73%, §40 48%, §31 44%, §37 39%, §35 33%, §25 32%, §21 27%, §14 24%;
- every other section of Parts 0–III at 0–17%.

**Per-part verdict.**

| Part (sections) | Verdict | Why | What a final round must fix |
|---|---|---|---|
| Part 0 and Part I (§0–§5) | **Steady** | Churn 0–6%, apart from 5 lines in §2. Nothing sampled in four rounds broke here | — |
| Part II Gauge (§6–§10) | **Steady** | Churn 2–17%, with 0 undefined non-opaque types. Every sampled Claim and ledger dependency resolved | — |
| §11 Waybill | **Steady** | R2's admission fix held | App. J rows with "[U]" or "—" endpoints that feed gates need an acquisition bead (with §1.7 #4) |
| §12 Roadbed | **Nearly steady** | The algorithms are rich, but BD-0040's M0 computation has no mapping rule | The NARN → R-1 respondent × state × column mapping, the gate denominator and a party source row (§1.1); one interchange identity (§3 #14); the OPEN-NET-16 index row |
| §13 Fieldbook | **Steady to M2; structural for M4** | J and the baseline are written, but the M4 head-to-head has no truth or fit beads | The NAIP labelling bead and size, the reference records per estimand and country, the real-regime fit bead, the three canned decisions, and the score definitions (§1.5) |
| §14 Test Track | **Nearly steady** | Physical cards and the corridor world landed | Canadian and Mexican world families (WP-61, Flow D) |
| §15 Train Sheet | **Nearly steady** | R3 fixes 4 and 5 landed | The `Tick` type conflict (queued); a customs-hold wait (with §16) |
| §16 Trip Plan | **Structural (bounded)** | M1 critical path; contract gaps | The `ReplayOracle` signature; a built crew predicate; the constraint registry; the T2b dependency or a T2a fallback; GATE-PLAN-2's timing; one border-hold model (§1.4, §3 #1–2) |
| §17 Hump | **Steady** | 5% churn; not implicated | — |
| §18 Section Gang, §19 Rail Mill | **Steady** | R3 fixes 7 and 10 landed fully | BD-0178's reproduction tolerance (one line) |
| §20 Extra Board | **Steady for the US; structural for Canada** | The US guard and verifier are independent and sound | A base Canadian clause bead; clause types beyond the HYPOTHESIS; a crossing-crew model; BD-0115's Canadian case and OPEN-REG-8 moved to match WP-50 (§1.3, §3 #8–10). GATE-CREW-3's filer and T-CREW-1 runner (§4) |
| §21 Yard Check | **Steady** | R3 fix 10 landed; 27% churn was that fix | — |
| §22 Tariff | **Structural** | The M1 front end has no bead, and the dispatcher contract is incomplete | Front-end beads; the `price_episode` and pricer signatures; `PricingGap.competing`; FSC numbers; Shortline-1's instruments; one demurrage routing; `Ccy` → `Currency` (§1.2, §3 #7, #12) |
| §23 Paymaster | **Steady for US/CAD; structural for MXN and FX** | The saga and posting map are sound | The cross-currency statement rule; `ChargeId` against component; WP-61 work beads, a GATE-FA-3 threshold, the meaning of "landed", the re-pin (§1.6, §3 #11, #13) |
| §24 Train Order, §25 AFE | **Steady** | Flow C is closed | The desk-table residue (queued) |
| §26 Rule Book | **Nearly steady** | Access and compliance machines are typed | US and Canadian customs rows and release predicates; the Canadian clause `LawVersion` rows; applicability seeds for Part 1333 (§3 #4, §1.2 #10) |
| Part IV (§27–§31) | **Steady** (§29, §31); **nearly steady** (§27) | R3 fixes 3, 6 and 8 landed in full | A customs observation channel in §27.7 (§3 #6) |
| Part V (§32–§38) | **Nearly steady** | Type-lint clean; the custody manifest landed | The §38.3 border types (§3 #3); the §32.7 PO-DET-2 Canadian timing (§3 #9) |
| Part VI (§39–§42) | **Steady** | The index form holds; open §40.6 rows are queued | — |
| Part VII (§43–§45) | **Nearly steady** | The DAG is clean and reproducible; the checker grows each round | Rules for exit sets at every milestone and for gate timing; rule 12's map in the plan; rule-22 misses; the §45.7 prose; and the missing beads named above (front end, Canadian clauses, border adapter, WP-61 work, WP-56 truth, GATE-CREW-3) |

**Recommendation.** One more **targeted** round, not a full six-slice review. Its scope:
- the cross-border and commercial seam, with owners §16, §20, §22, §23, §26 and §38;
- the M0–M1 contract gaps in BD-0040 and WP-18;
- the two checker rules (exit sets at every milestone, and gate timing) and rule 12's map in the plan.

Then re-run the steady-state test from R3. It asks for churn under 10%, no flow trace with a missing hop or undefined
seam type, and at least three of six fresh samples implementable as written, in two consecutive rounds. Restrict the
sample to full-detail beads and WPs (M0–M1), because §45.1 expects outline epics to be split before their milestone.
R4 meets none of the three tests yet. Churn is 16.6%, Flow D broke, and 0 of 6 samples passed.

## 6. The ten most valuable fixes, ranked

Ranked, as in rounds 1–3, by how many implementers each fix unblocks, times how likely the problem is to cause wrong
work rather than a question, weighted toward the nearer milestone.

1. **Give the commercial front end its beads, and close the pricing contract.** *Owner: §22.8.1 Tariff, with §45 (WP-26)
   and §23.4.1 Paymaster.* M1; found independently twice.
   - Add WP-26 M1 beads for `frr-econ::quote`, `::shipment` and `::billing`: `ShipmentId` minting, `QuoteAcceptance`
     commit, the `CarOrder` build, the `ChargeId` derivation, the `CommercialTrigger` fold, and the lost-acknowledgement
     and last-car race fixture.
   - Add BD-0277 ← BD-0143.
   - Define the `price_episode` and per-family pricer signatures, and add `competing` to `PricingGap` (or drop it from
     G-ECON-10).
   - Give the FSC step amount and index window, and Shortline-1's tariff, contract, FSC and demurrage instruments.
   - Choose one routing for demurrage.
   - Give known answers for linehaul, FSC, escalator and minimums in BD-0277's acceptance.
2. **Specify the border crossing as typed state.** *Owner: §16.9 Trip Plan, with §38.3, §26.3/§26.9/§26.10, §27.7,
   §12.5 and §45 (WP-37).* The M2 exit demo rests on it.
   - Pick one border-hold model, and add a customs-hold wait that is independent of handoff attempts.
   - Name the consumer of a release.
   - Define the §38.3 filing, arrival, disposition and fiscal types and the `BorderFixtureRef` target.
   - Add CBSA and US customs rows and release predicates.
   - Add a customs observation channel.
   - Settle `Interchange.id: FacilityId` against `InterchangeId`, and whether `BorderCrossing` is an interchange kind.
   - Add a WP-37 bead for the synthetic border adapter, so the M2 witness does not depend on M-P's BD-0251.
3. **Close WP-18's contract before M1 work starts.** *Owner: §16.6 and §16.10 Trip Plan, with §20.5, §35.2 and §45.*
   WP-18 is on the 27-WP blocking chain.
   - Write the `ReplayOracle` signature.
   - Have BD-0092 build `check::plan` (with `PlannedCrewAssignment` and `PlanCrewFinding`), and reword "Imports only
     `schema`" to the §35.2 contracts.
   - Add a writer for `registries/plan_constraints.toml` and for `frr-core::service`.
   - Make the tonnage-and-power check use T2a at M1, or add the WP-16 edge.
   - Re-time GATE-PLAN-2's internal part to WP-43 (M2), or scope it to M1 engines. Give the M3 external part its own
     filer.
   - Define the 200-instance generator and the RC-405 synthetic placement rule.
4. **Make Canadian hours of service buildable and consistent in time.** *Owner: §20.3–§20.5 Extra Board, with §26.9,
   §32.7 and §45 (WP-50).*
   - Add a bead for the base Canadian clauses (ss.3.1, 7.1, 7.4/7.11, 8, 9, 10.1) as `LawVersion` rows with fixtures,
     and promote the clause types from HYPOTHESIS.
   - Define the s.7.6–7.9 terms (eligible waiting, the 08:00 zone, the s.7.9 predicate, the business-day calendar).
   - Add a crossing-crew model: per-activity jurisdiction split at the border node, and Canadian certifications.
   - Move BD-0115's and PO-DET-2's Canadian case out of M1, or schedule the base-clause bead before M1.
   - Align OPEN-REG-8 (M2) with WP-50 (M3).
   - State which WP owns the `frr-crew` branches BD-0287 adds.
5. **Close the checker's new blind spots.** *Owner: §44.4 and §45, BD-0003.*
   - Extend rule 20 from M1 to every milestone exit set. That would catch GATE-CREW-3; then give it a filer and a T-CREW-1
     runner (owner §20.12).
   - Add a gate-timing rule: §40.3's "When" against the filer's milestone, and against the earliest availability of the
     evidence the owner row names.
   - Move rule 12's producer map into the plan, as rule 8's was, and derive candidates from owner prose.
   - Fix rule 22's misses: BD-0223, BD-0246 and BD-0125.
6. **Make BD-0040's rights parity computable.** *Owner: §12.7 Roadbed, with App. J.* GATE-NET-RIGHTS is the M0 wedge
   gate.
   - Specify the NARN → R-1 mapping: NET classes, RROWNER and TRKRGHTS fields to owned, class, trackage-rights and
     road-mile or track-mile cells.
   - Specify the respondent unit and the mark-to-respondent table (GTC, SOO), the span-to-state assignment and its
     boundary source, the 5% denominator, and the filing-year pairing.
   - Add source rows for the FRA owner-code list and the BNSF R-1 PDF.
   - Make the acceptance cite GATE-NET-RIGHTS's threshold.
   - Fix the OPEN-NET-16 index row (17234 against 3493).
7. **Specify cross-currency interline settlement.** *Owner: §22.9 and §23.6, with §32.3.*
   - Say which currency a USD–CAD bilateral statement uses, how each book records the other side, and which FX law
     applies.
   - Add a certification case for a cross-currency pair, or state that M2 excludes it.
   - Replace `Ccy` with `Currency`.
   - Key the settlement dispute on `ChargeComponentRef`, as §22.9 does.
   - Update §23.4.1's `CustodyTransfer` fields and the PO-ECON-1 fixture (border hold, challenged charge, corrected
     payment).
8. **Give WP-56 its truth and fit beads before M4 splits.** *Owner: §13.11 Fieldbook, with §21, App. J and §45.*
   - Add the NAIP labelling bead with its size and power, and an acquisition route for SRC-US-020.
   - Say whether the M2 GATE-INF-SIDING audit and the M4 test share the sealed sample.
   - Name reference records per estimand and for Canada and Mexico.
   - Add a real-regime fit bead for the learner and J.
   - Define the three canned decisions, the coverage-adjusted interval score, B0 and the cross-estimand aggregation.
   - Give BD-0246 a pass or fail clause.
9. **Give WP-61 work beads and a measurable gate.** *Owner: §23.16 Paymaster, with §14, App. F.2 and §45.*
   - Add task beads for the MXN books and chart, the bridge extension, Mexican episodes on a Mexican world family, pack
     part 15 (and OPEN-REG-6), and the M5 analytical close.
   - Give GATE-FA-3 a threshold like GATE-FA-1's.
   - Define "landed", and the re-pin and rerun of GATE-FA-1/-2/-5/-6.
   - Settle OPEN-FA-7's functional currency.
   - Say whether KILL-FA-2 is expected to fire at month 12 given the M5 target, and what lifts it.
   - Add an ask-tracking bead for FD-FA-RAIL-1 and -9.
10. **Sweep the derived text and the carry-over list.** *Owner: §45.7, with §19.6, §22.8.1, §16.4/§20.5/§26.9 and the
    round integrators.*
    - Replace the §45.7 bullets (18334–18366) with round-4 figures, or label them round 3.
    - Fix the "HYPOTHESIS below" pointer (7877) and BD-0178's reproduction tolerance (7881).
    - Make §22.8.1's arrow match §44.3 (9846).
    - Give the HOS and compliance `Violation` a distinct name from the checker record (6274), and resolve the §12/§15
      `Restriction` collision.
    - Add a status column (open, adopted at line n) to `R4_carryover.md`, so the next reviewer can tell queued from done.
