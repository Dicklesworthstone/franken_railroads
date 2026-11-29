# Round 7 — integration log, I1 (Part 0, Part I, Appendix A; Part II Gauge)

**Integrator.** I1 (n = 1), 2026-11-28.
**Owned files.** `planning/drafts/D1_part0_partI.md` and `planning/drafts/D2_partII_gauge.md`. Both were edited only with the Edit tool.

## 1. Inputs

- **Review.** `/Users/jemanuel/Downloads/FRANKEN_RAILROADS_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md`, the external GPT-family deep review ("DR"), cited in the drafts as "r7, DR <item>". Its line numbers refer to `rounds/PLAN_round6.md` (SHA-256 022ac113e2a17d66…), so findings were located by section and quoted text.
- **Brief and contract.** The common brief (scratchpad `R7_common.md`) and `rounds/R7_contract.md` (routing, shared names, ID allocation, rules).
- **Binding context.** B8 §1.3 (movement row), INTEGRATION_DECISIONS ID-2, ID-4 and ID-51, and MOR_FOLD_IN MF-13 (texts re-read this round). R6_carryover has no unapplied rows for I1.
- **Owner texts read without editing.** D3 §11 (pointer only), D4 §21.3–§21.4 (ε_L, `LikelihoodTolerance`, `BoundBasis`), D7 §23.4.1–§23.4.2 (`TruthEconomicEvent`, `project`), D7 §24.3 (`FlipCondition`, still r6 at read time), D7 §26 rules 9–10 and the MF-13 register rows, D8 §27.12, D8 §28.4 (`c_e`), D8 §28.6 (foils, task audit), D8 §29.3 (EC table and legal FACT block), and D10b §43 and §45 (BD-0153, BD-0157, BD-0168, BD-0201, BD-0207, BD-0213).
- **Baseline lint.** RESULT: PASS before any r7 edit by any owner (D1 0/0, D2 0/77).

## 2. Items owned or touched by I1

The "State" column uses the contract's three states: integrated, integrated with corrections, or declined. The last column gives my view: **W** = wholeheartedly agree, **S** = somewhat agree, **D** = disagree.

| Item | State | What changed (file, section) | Reason, calculation or source | View |
|---|---|---|---|---|
| **E01** (primary) | Integrated | **D2 §7.3:** new "Region semantics" paragraph with the worked Normal values, and the compatible set is now a `SensitivityDomain` unless a `ConfidenceRegion` is registered. **D2 §8.2:** `IntervalKind::CertifiedEnclosure` and `::FeasibleSet` carry `region: RegionSemantics`; new `RegionSemantics`, `SensitivityDomain`, `DomainRule`, `ConfidenceRegion { level, target, construction, assumptions, calibration }`, `RegionTarget` and `RegionConstruction`. **D2 §7.5:** PO-EPI-6 region-semantics fixture. **D2 §8.6:** index rows. **D1 A.2:** Confidence region and Sensitivity domain rows, and an Identifiability check addendum. | Verified in `scratchpad/r7/i1_math.py`. With Y ~ N(θ,1), the drop (θ−Y)²/2 ≤ 0.5 ⇔ \|θ−Y\| ≤ 1, coverage 2Φ(1)−1 = **0.6826894921**. For 95%: z = **1.959964**, drop z²/2 = **1.920729** nat (χ²₁(0.95) = 3.841459). At Y = 1.1 the domain is [0.1, 2.1] and the 95% region is [−0.859964, 3.059964]. The sign-error rate at θ = 0 is 1−Φ(1) = 0.158655 for the 0.5-nat rule and 0.025 for the 95% rule. Added checks: boundary θ ≥ 0 at θ = 0 gives coverage Φ(1) = **0.841345**; a joint d = 2 0.5-nat region gives 1−e^−0.5 = **0.393469**. The review's numbers are all correct. | W |
| **EX-05** (primary) | Integrated with corrections (binding wording proposed, §4) | **D1 §0.1** rule 3 (ERR-5 bullet) and rule 6, with the new "Name the kind of limit" clause; **§0.3** NONGOAL prefix row; **§0.4** item 2 closing sentence; **§1.6** "What it is not"; **§4.2** NONGOAL-01 basis and reason cells, NONGOAL-07 basis and reason, and a new per-act "kind of limit" table plus a DESIGN paragraph with the RC-307 wording rule, the future-program boundary and a fixture. | FACT, read 2026-11-28 with curl and a plain tool User-Agent (no "Mozilla/"): **49 CFR §236.901**: Subpart H's purpose is "to promote the safe operation of processor-based signal and train control systems … that are safety-critical products … and to facilitate the development of those products". **§236.1005(a)(2)**: PTC "include[s] safety-critical integration of all authorities and indications … [and] shall provide associated warning and enforcement". **49 USC 20157(h)(1)**: no PTC system or component enters revenue service unless certified as approved under Part 236. Existing §26 and §29 FACT rows supply 240.201, 242.101/105, 218.123, 220.61, 241.5, 236.911(c), 236.1021 and LRSF art. 40. Part 213 stays [U]. EC-5 stays absent and nothing becomes liftable. | S |
| **A-08** (primary) | Integrated with corrections (staged) | **D1 §5:** new **NS-11**, "The flagship decision case" [v0 M3; v1 M4]. It covers before and after, the case bundle contents, the Cab rendering rule, the decision supported, measurement (a)–(d), planted, physical and capital controls, the TARGET and the fallback. | The review's demonstration, built from existing contracts (DecisionCard, `FlipBoundary`, `ManeuverWitness`, `EquipmentRouteCompatibility`, `ValueBasis`, `AmountResult`, `DecisionAtlas`, `MeasurementAction`). It is staged after the mandatory path: v0 is a demonstration beside the M3 program gate, not an exit gate, because its parts land at M1–M2; v1 is at M4, after A-01 and A-02. | W |
| **DR §9 item 1** (primary) | Integrated | **D1 A.2** Foil row; **NS-1** foil TARGET bullet; **BET-11** falsifier. | D8 §28.6 resolves each task-audit finding by a requirement clause or by "marking the behaviour intended, with a written reason". F-11 "must gain no score", F-12 is flagged `disposal-dominated`, and F-01 must fail the service obligation. I added a guard the review did not state: the disposition must be made before any campaign, on discovery worlds, and a post-hoc one does not count (§40.1). Otherwise "intended" would rescue BET-11 after the fact. | W |
| **DR §9 item 2** (primary) | Integrated | **D1 A.2** Statement projection row; Truth cash event stream row, retitled "(truth economic event stream)"; **GOAL-20**; NS-5 Paymaster bullet. **D2 §6.2** Record row and **§6.4** Canadian arm. | D7 §23.4.1 `TruthEconomicEvent` {Recognized, CashMoved, CashApplied, NonCashResolution} and §23.4.2 `project(events: &[TruthEconomicEvent], …)`; D8 §28.4 K-EV "reads only the typed cash-only view (`CashMoved`)". | W |
| **EX-01** (secondary) | Integrated (facts HYPOTHESIS pending I2) | **D1 NS-3** FAF sentence; **A.1** FAF row: published candidate vintages, five distinct events, no in-place replacement, version bridge. | The text the review proposed, adapted. Per the brief, FAF5.7.1 (2025-08-15), FAF6.0 (2026-07-31), the 2022 base and the CFS-consistent zones stay **HYPOTHESIS** until I2's §11 read (CO7-I1-2). The ID-4 pin is unchanged, and its wording is proposed in §4. | W |
| **EX-04** (secondary) | Integrated with corrections (light form) | **D1 §0.7:** a "guarantee kind" paragraph under the check-kind bullet, and a new bullet "Normative changes are executable". **D2 §8.3:** `GuaranteeKind` (derived, never stored) with its mapping and wording table. **D2 §8.5:** PO-EPI-8 guarantee-kind fixture. **D1 A.2:** Guarantee kind row; Claim row addendum. | The review's six guarantee kinds, made a derived Gauge type for the same anti-relabelling reason as `ClaimType` (§8.3). The rule requires a counterexample, control and mutant per normative change and adds no parallel registry. I did not adopt compiling every equation and state machine now; I6 owns §39–§40 and §44.4. | S |
| **E06** (secondary) | Integrated | **D2 §9.3** flip-margin row ("Wire type" paragraph: §9.3 is the authority, D7 §24.3 `FlipBoundary` the one wire type); the `UuTerm::FlipMargin` comment; **§8.6** `FlipWitnessRef` → `FlipBoundary`; **PO-EPI-11** public-schema round trip and mutants. **D1** GOAL-21, NS-10 and the A.2 DecisionCard row; new A.2 Flip boundary row. | The r6 D7 sketch `FlipCondition { premise, threshold: ClaimValue<Money>, from, to }` cannot carry §9.3's delay or volume axis. Hours to minutes: 1.5 h = 90 min (checked). | W |
| **E08** (secondary) | Integrated | **D2 §8.2:** "Fixed-shape projections" paragraph; new `ValueTag`, `KnowledgeTag`, `IntervalTag` and `RegionTag` with stable ordinals; slot rules. **D2 §8.5:** PO-EPI-8 fixed-shape fixture and mutants. | D8 §27.12 line "a Claim-carrying quantity becomes a `Box` of shape (3,) holding its point and interval" is lossy for Exact versus missing, StateOnly, Refused, interval-only and Quantiles. §27.12 (I5) keeps the layout; §8.2 is the vocabulary. | W |
| **E13** (secondary) | Integrated (anchor only; product is I4's) | **D2 §7.3:** one sentence (observational versus interventional). **D2 §10.1** B8 row addendum. **D2 §10.5:** new "Causal transport" paragraph with the fixture, owned by I4. | It builds on C-B3-02 and §29.8. `CausalDecisionSpec` is the review's name and was not in the contract's shared list, so I handed it to I4 (CO7-I1-6). I4 has since defined it at D7 §24.6.3 with PO-DEC-11, and D2 §10.5 now cites both, in prose only (CO7-I1-11). | S |
| **OP-01** (secondary) | Integrated | **D2 §7.2** `Measured` row; **D1 A.1** Grade row. | A level bridge over a valley that falls 20 m in 200 m would read as a 10% grade from terrain. For a 10,000 t train that gives 1×10⁷ kg × 9.81 m/s² × 0.10 = 9.81 MN under the small-angle approximation, as the review says. A 2 m error over 100 m gives 2% > 1.2%. The `RailProfile` and `StructureInterval` names come from the contract (I2 defines them). | W |
| E02 (derivative; I5 primary) | Integrated (derivative text) | **D1 NS-1** verdict list ("safety endpoint vector", `EndpointVector`) and TARGET (`EndpointConstraint` per endpoint; scalar composite diagnostic only). | The review's witness: default (1000, 1), candidate (500, 2). The sum falls from 1001 to 502 while the severe endpoint doubles. Margin values are left to §28.3 (CO7-I1-7 (c)). | W |
| E05 (derivative; I4 primary) | Integrated (derivative text) | **D1 §0.4 item 10:** joint valuation does not force joint commitment. | Staged pair: build A (1), study (0.2), build B (5) only in the good state, so EV = 0.5·(12−5) − 1.2 = **2.3**. Committing both now gives 0.5·12 − 6 = **0**. Checked. | W |
| OP-02 (derivative; I2 primary) | Integrated (derivative text) | **D1 A.1** ABS row. | ABS is block protection, not authority; `ControlState` coordinates. | W |
| OP-03 (derivative; I3 primary) | Integrated (derivative text) | **D1 A.1** 286K row. | A route 286K label is a screening index; `EquipmentRouteCompatibility` admits the movement. | W |
| DR §6 "First", case 1 | Integrated | PO-EPI-6 region-semantics fixture (BD-0157, M1). | Suite case 1 is "known-variance normal mean and a 0.5-nat likelihood region". | W |

No other DR item has text in D1 or D2. I scanned the review for line citations inside r6 Part 0, Part I, Part II and App. A (r6 52–2211 and 20024–20279), for D1 and D2 IDs, and for section references. Every hit is covered above: §5 l.1044, App. A l.20096, l.20108, l.20235 and l.20269/20274, §8 l.1622–1642, §9.3 l.1958, PO-EPI-11 l.2005, §10 l.2191, §7.2 l.1452, BET-4 l.815 and NONGOAL-01. BET-4 already says that a low flip rate alone is a diagnostic, so it needed no change; DR §9 item 3, the index text, is I6's. The NS-4 "flip condition" (a categorical congestion condition) stays, because E06 keeps categorical changes as explicit definitions.

**Totals for the 11 assigned items** (E01, EX-05, A-08, §9.1, §9.2, EX-01, EX-04, E06, E08, E13, OP-01): **8 wholeheartedly agree, 3 somewhat agree, 0 disagree.** The four derivative syncs (E02, E05, OP-02, OP-03) are other owners' primaries. I agree with all four.

## 3. Counterexample, green control and named mutant for each correction

These feed the DR §6 "First" suite, which I6 turns into M0–M1 beads.

| Item | Counterexample (fails under r6) | Green control | Named mutant(s) | Where |
|---|---|---|---|---|
| E01 | Normal(θ,1), Y = 1.1. The 0.5-nat domain [0.1, 2.1] certifies "positive", and r6 had no type that stops that certificate being read as a confidence statement | A registered 95% `ConfidenceRegion` (`ExactPivot`): Y ± 1.959964, sign unresolved. The `LikelihoodRatio` form derives the 1.920729-nat drop | `label-68pct` and `label-95pct` (the 0.5-nat domain worded as confidence); `profile-as-joint`; `chi2-at-boundary` (θ ≥ 0, coverage 0.841345, without a calibration receipt); `chi2-discrete` (the PO-EPI-6 tie) | PO-EPI-6, BD-0157 (M1) |
| E08 | The (3,) encoder maps an exact 0 and a missing value to the same triple, and gives an interval-only Claim a point | The registered projection with the value tag, presence mask, knowledge, interval and region tags | `box3-encoder`, `nan-missing`, `midpoint-filler`; two equal intervals (sensitivity enclosure vs Credible 0.80) must differ | PO-EPI-8; new M1 bead (CO7-I1-8 (c)) |
| EX-04 | An interval-only Claim rendered as a point, and a reservation cap rendered as "cannot lose more than" | Wording derived from `GuaranteeKind` | `point-coercion`, `confidence-wording-on-sensitivity`, `cap-as-loss-bound` | PO-EPI-8 |
| E06 | A siding delay threshold of 1.5 h forced into `ClaimValue<Money>` | `FlipBoundary` round trip; 1.5 h ≡ 90 min | `duration-as-money`, `witness-as-bound`, `far-value-for-near-feasibility` | PO-EPI-11, BD-0201 (M2) |
| E13 | Two mechanisms identical on every admitted summary, with opposite intervention responses; a predictive pass read as an intervention claim | An admitted randomized or identifying fixture separates them | `predictive-promoted-to-causal` | D2 §10.5; PO-DEC-11 (D7 §24) |
| EX-05 | A renderer explaining RC-307 as "PTC data are prohibited by law for software" | RC-307 at every rung, with the project exclusion and the §4.2 kind of limit | `legal-wording`, `research-artifact-release-capability`, `experimental-approval-widens-EC4` | D1 §4.2; GATE-AUTH-MATRIX (CO7-I1-7 (d)) |
| OP-01 | A level bridge over a valley (20 m in 200 m) reads 10% from terrain; a tunnel through a ridge reads the ridge's slope | A `RailProfile` with `StructureInterval`s gives 0% on the bridge | `terrain-as-measured-rail-grade` | DR §6 case 7; I2 and I3 fixtures (CO7-I1-3, CO7-I1-4) |
| EX-01 | Text reads FAF6.0 as unreleased while BTS lists it as released | A committed FAF5.7 result preserved byte for byte | `bridge-normalizes-real-demand-change`; `zone-split-as-observed-lane` | I2 §11 (CO7-I1-2) |
| §9.1 | A foil behaviour that is rational under the task's rules (resolved "intended" in §28.6) still counts as a failure under "must not outrank F-02" | Pre-campaign task-audit disposition | `post-hoc-intended` (disposition after sealed results); `F-11-scores` | D8 §28.6 (I5 confirms) |
| §9.2 | "Statements from the cash stream" drops `Recognized` accruals; EV over all events double counts per diem | Projection over the full stream, EV over `CashMoved` only (BD-0138) | `ev-reads-recognized` | D7 §23, D8 §28.4 (existing) |

## 4. Proposed changes to binding decisions (for the operator)

**Status (late, 2026-11-28).** The operator accepted (1)–(3) into ID-51, MF-13 and B8 §1.3 (ID-58 (c)), and amended ID-4 after I2's verification. §9 records where D1 now cites them.

I applied only the parts that need no ruling: per-act classification, new FACTs, wording of the plan's own sentences, and HYPOTHESIS labels. EC-5 stays absent, and no item becomes liftable.

**(1) ID-51 (EX-05).** Replace the first paragraph with:
> Every item NONGOAL-01 lists is a movement-authority item or a safety-critical determination: real-time train control, movement authority, route, signal indication, PTC data, speed restriction, track-inspection result, hazmat routing. Each is governed by at least one legal floor (qualified-person responsibility, railroad designation, required approval or certification, or a prohibition in its context), and the whole row is excluded from this project by the absent EC-5 class (B8 §1.3 CP, ID-2). A legal floor governs who holds and exercises the act and which systems need approval; it is not a finding that software involvement in an approved control system is unlawful. Lifting any of it needs a B8 amendment and a legal-floor review (MF-13), not an owner default. A future control product would be an independently scoped engineering, operational and approval program, never unlocked by a benchmark score, a rung or a delegation.

Keep the "What MF-14 changes" and "Where other real-world effects belong" paragraphs unchanged.

**(2) MF-13 (EX-05).** Append:
> These floors constrain qualification, designation and approval. Processor-based signal and train control products are themselves regulated (49 CFR Part 236 Subpart H, §236.901; PTC under Subpart I, §236.1005(a)(2), and 49 USC 20157(h)), so a floor is not a categorical bar on software.

**(3) B8 §1.3, movement row (EX-05).** Change the verdict cell "**CP (legal floor)**" to "**CP (project invariant over legal floors)**", and append to the consequence:
> Legal floors govern who holds these authorities and which systems need approval; the absence of the effect type is this project's binding choice.

Keep "No rung, delegation or owner decision can create a movement-authority effect in this project" unchanged.

**(4) ID-4 (EX-01; only after I2 confirms the BTS facts, CO7-I1-2).** Replace with:
> Pin FAF5.7 where a committed study names it. Register FAF5.7.1 and FAF6.0 (publisher release 2026-07-31 per BTS) as published candidate vintages, each admitted separately through §11's unmodified-reader rule with a version bridge (zones, base year, mappings, price bases, revisions, unmatched mass). Failure to acquire or admit a version does not change its publisher-release status, and no vintage replaces a committed one in place.

## 5. Hand-offs (R7_carryover.md)

| Row | Owner | Gist |
|---|---|---|
| CO7-I1-1 | I2 | E01 consumers in D4 §21.3–§21.4 and D3 §13.7 (`RegionSemantics` on `LikelihoodTolerance`; `BoundBasis` enclosure-only; RC-201 until an RC-22x exists); D4:45 truth economic stream |
| CO7-I1-2 | I2 | Verify FAF5.7.1 and FAF6.0 dates, 2022 base and CFS zones on bts.gov; define the §11 version bridge and its acceptance tests |
| CO7-I1-3 | I2 | Confirm `RailProfile`, `StructureInterval` and `ControlState` names and fields as cited by D1 and D2 |
| CO7-I1-4 | I3 | Confirm `EquipmentRouteCompatibility`, `ManeuverWitness` and the mass-weighted grade functional; name suite case 8 |
| CO7-I1-5 | I4 | `FlipBoundary` cites §9.3 as its authority; NS-10 boundaries; E05 names; the "eligible cash view" naming vs `ValueBasis.eligible_cash`; NS-11 names |
| CO7-I1-6 | I4 | Define `CausalDecisionSpec` (or name it) and own the D2 §10.5 fixture; §26 rows for §236.901, §236.1005(a)(2) and 20157(h)(1); read Part 213 |
| CO7-I1-7 | I5 | §27.12 consumes the §8.2 vocabulary; confirm the §28.6 foil text; E02 names; RC-307 wording and the GATE-AUTH-MATRIX fixture; `ExposureClaimKind` → `GuaranteeKind`; §29.8 transport; D8 §27 truth economic stream |
| CO7-I1-8 | I6 | `GuaranteeKind` cited, not redefined; §39.2 lint; BD-0157 and BD-0201 text; **new M1 bead** for PO-EPI-8's fixed-shape and guarantee fixtures (upstream BD-0069 and BD-0070, before BD-0168 / GATE-EPI-3); App. E.6; App. I; §37 |
| CO7-I1-9 | I6 | NS-11 v0 in the §43.8 Demo (not an exit gate) and v1 in §43.9; register NS-11's check; **two beads**: "NS-11 v0" (M3; upstream BD-0200–0202 plus I3's OP-05 and OP-03 beads; files the NS-11 check) and "NS-11 v1" (M4; upstream v0 plus I4's A-01 and I5's A-02 beads) |
| CO7-I1-10 | Operator | §4 above: ID-51, MF-13, B8 §1.3 (and ID-4 after I2) |
| CO7-I1-11 | I4 (information) | `CausalDecisionSpec` (D7 §24.6.3) and PO-DEC-11 now exist, `FlipBoundary` matches D2, and D2 §10.5 now cites them |

No new refusal code was minted. EX-05 uses RC-307 and E01 uses RC-201.

## 6. Validation

- **Lint.** `python3 -I …/i6_rules_r3.py D10b --plan D1 … D10b (all eleven) --own D1 D2`, via `scratchpad/r7/i1_lint.sh`.
  - **Own files are clean.** R15 type lint D1 0/0 and D2 0/81 (the four new opaque names, `MethodCardId`, `FunctionalDefinitionId`, `AssumptionRef` and `SelectionScopeRef`, are indexed in §8.6). R16 deny-list D1 0, D2 0.
  - **Zero failure lines cite D1 or D2.**
  - **Overall result: FAIL (3).** R10, R11 and R14 fail on D3, D5, D6, D7, D8 and D9 rows. Other integrators are minting POs, gates and kills that wait for I6's beads and §40.3 index rows. The baseline before r7 was PASS.
- **IDs.** One new ID, NS-11 (my prefix, next free after NS-10). No PO, GATE, KILL, OPEN, T or GB IDs were minted, so the lint stays green for my files. PO-EPI-6, PO-EPI-8 and PO-EPI-11 were extended in place, and their beads already exist (BD-0157, BD-0207, BD-0201). No retired ID was reused, and labels, anchors and heading formats were kept.
- **Math.** `scratchpad/r7/i1_math.py` reproduces every number quoted in D1 and D2 (§2 above).
- **Web reads.** All three were fetched with curl, User-Agent `frr-plan-check/1.0 (curl; research)`, into `scratchpad/r7/i1_web/` (small HTML, under 60 KB each). There were no refusals. The eCFR renderer API answered 302, then 200. uscode.house.gov's `view.xhtml` query returned 404, so I used the review's own `/us/usc/119-120/t49/s20157/` link, which returned 200.

## 7. What I could not verify

- **The FAF facts:** FAF5.7.1 released 2025-08-15, FAF 6 released 2026-07-31, the 2022 base and the zones consistent with CFS 2022. I deliberately left these to I2 as the brief instructs. *Superseded by §9:* I2 verified them, and they are now FACT under ID-4 as amended. Only the label "FAF6.0" stays unverified.
- **49 CFR Part 213 qualified-person provisions** for speed restrictions and inspections. I did not read these myself. *Superseded by §9:* D7 §26.3 now has FACT rows for them. Only the link from remedial action to a speed restriction stays HYPOTHESIS.
- **Names cited from concurrent owners.** These are cited in prose only, never in D2's Rust blocks. When I first read the owners' drafts, D7 still had r6 `FlipCondition`. At the end of my session the owners' drafts define all of them. I checked these against their definitions:
  - `RailProfile` and `StructureInterval`: D3 §12.7 (datum, support, method, `smoothing_m`, correlated error, `Unsupported`).
  - `ControlState`: D3 §13.8 (authority, protection, signals, interlocking, enforcement).
  - `EquipmentRouteCompatibility`: D5 §16.6.
  - `ManeuverWitness`: D5 §17.6.
  - Mass-weighted grade: D5 §15.13, PO-MICRO-7.
  - `FlipBoundary`: D7 §24.3, with `domain: SensitivityDomain` from D2 §8.2 and `bound: Option<AxisValue>`.
  - `DecisionAtlas`: D7 §24.6.1.
  - `CausalDecisionSpec`: D7 §24.6.3 and PO-DEC-11.
  - `ValueBasis.eligible_cash`: D7 §23. D7 already quotes D1's "eligible cash view".
  - `ValuationBundle`: D7 §25.3.
  - `EndpointConstraint` and `EndpointVector`: D8 §28.3.
  - `MeasurementAction`: D8 §27.8.

  I updated D2 §10.5 to cite §24.6.3 and PO-DEC-11 (CO7-I1-11). I did not re-read the owners' full semantics. The CO7-I1-3…7 confirmations still stand.
- **Not checked by me:** the USGS DEM bridge-deck removal (I2), CROR 303(b) (I2) and the 49 CFR 237.71(f) renumbering (I3). D1 now cites the first two as FACT on I2's reads, D3 §12.7 and §13.9 J (§9).

## 8. Structural versus polish

About **55% structural**:
- new Gauge types and a changed `IntervalKind`;
- the guarantee-kind derivation;
- the fixed-shape vocabulary;
- §9.3 as the flip-boundary authority;
- the NS-11 design;
- the EX-05 per-act table and rules;
- three extended POs.

About **45% polish and derivative sync**:
- glossary rows;
- the NS-1, NS-3, NS-10, BET-11, GOAL-20/21 and §0.4 wording;
- the "was" notes.

## 9. Late hand-offs and operator rulings

I applied these with the Edit tool under the same rules: no new IDs, kept labels and "was" notes, and other owners' names in prose only.

**Operator rulings applied**

| Ruling | Applied where | Change |
|---|---|---|
| ID-4 amended (DR EX-01) | D1 NS-3; A.1 FAF | FAF5.7.1 (2025-08-15) and FAF 6 (2026-07-31; base 2022; zones consistent with the 2022 CFS, 134 regions against FAF5's 132) are now **FACT**. The source note: BTS pages via Internet Archive captures, because bts.gov returns 403 to plain clients; ORNL and FHWA corroborate. The label is "FAF 6", and "FAF6.0" is called unverified. The version bridge is cited as D3 §11.4, PO-SRC-13 (a)–(c). "HYPOTHESIS until §11" was removed. |
| ID-51, MF-13, B8 §1.3 amended (my proposals (1)–(3); ID-58 (c)) | D1 §0.1 rule 6, §0.4 item 2, NONGOAL-01 basis | Each place that pointed to a pending ruling now quotes or cites the amended binding text. MF-13: "not a categorical bar on software". ID-51: a floor "does not make software involvement in an approved control system unlawful". B8: "CP (project invariant over legal floors)", was "CP (legal floor)". |
| ID-58 (a), P-04 | D1 §0.4 item 2; A.2 Standing delegation | Standing release needs standing-specific evidence: an identified standing receipt or a bounded, separately randomized standing arm at R4. Recommendation-workflow evidence never opens standing execution. |
| ID-58 (b), RC-415; ID-10 amended | D1 A.1 HOS (Mexico) | "No source covers it" became the amended ID-10 text: LFT art. 181 → arts. 58–69 with the 2026 transitorios; the legal-scope profile; RC-406 when no rule is loaded; RC-415, the single code, when a premise is missing. |
| ID-58 (d), EX-06 | D1 GOAL-05 | K-EV is declared as `ValueBasis { target: ScenarioCashUtility, .. }`, with the `EnterpriseOperatingValue` bridge and financing delta beside it. Making enterprise value primary is an owner choice at M4 or later, not adopted by default. |

**Carry-over rows applied**

| Row | Applied where | Change |
|---|---|---|
| CO7-I5-5 (a) | D2 §8.2 | Cites `frr.claim.proj/1`, `PO-GYM-16` parity and RC-620 for a projection-version mismatch (checked against D8 §27.12). |
| CO7-I5-5 (b) | D1 BET-11, NS-1, A.2 Foil | Uses D8 §28.6's canonical rule: a disposition made after any confirmation result exists leaves the finding unresolved. My earlier "after sealed results" wording is replaced. |
| CO7-I5-5 (c) | D1 NS-1 | B3:587's m = 0.05 survives as each endpoint's TARGET default m_e. |
| CO7-I5-5 (e) | D2 §8.3 | `ExposureClaimKind` mapping added, including I5's nuance: a realized-loss headline over a `DeterministicBound` also carries `ModelConditional`, and `CalibratedRiskLimit` falls back to `ModelConditional` without its calibration receipt. |
| CO7-I5-5, optional rows | D1 A.2 | Added `EndpointVector`, `ExposureBoundReceipt` and `MeasurementAction`, because Parts 0–II use them. Declined `CompanyArtifact`, `RoleInstance`, `InterventionMode`, `HazardEstimand` and `BeliefObject`: Parts 0–II do not use them, and their owner sections define them. |
| CO7-I3-1 | D1 NS-11 | Physical control FX-KERN-15 (PO-YARD-7) and new equipment control FX-KERN-18 (PO-PLAN-10: on a 25 m span, 40 ft cars are refused and 60 ft cars of equal gross weight pass; checked in D5 §16.6). |
| CO7-I3-1 | D1 A.1 Grade, A.1 286K | Grade names `LineGrade`/`TrainGrade` (§15.13). 286K cites FX-KERN-18. |
| CO7-I3-1, optional rows | D1 A.2 | Added `EquipmentRouteCompatibility` and `ManeuverWitness`. Declined `SeparationWitness`, `SecurementProof`, `DutyHistory` and `EquipmentSuitability` for the same reason as above. |
| CO7-I2-2 (a) | D1 NS-3, A.1 FAF | See ID-4 above. |
| CO7-I2-2 (b) | D1 A.1 ABS | CROR rule 303(b), OCS within ABS limits, is FACT (D3 §13.9 J). |
| CO7-I2-2 (c) | D1 A.1 Grade | Took I2's wording in substance. The USGS *Lidar Base Specification* FACT (bridges removed from bare earth, terrain interpolated beneath) is cited from D3 §12.7. The tunnel case is labelled DESIGN (physical), as D3 labels it. "Lidar supplies terrain evidence, never superelevation." |
| CO7-I2-2 (d) | D2 §8.6 Yard Check row | Cites `LikelihoodTolerance.semantics`, the 500-millinat `Sensitivity` default, `PO-YC-9` and RC-201 (checked against D4 §21.3). |
| CO7-I4-11 (a) | D2 §8.6 | `FlipWitnessRef` addresses the whole `FlipBoundary`, and its `witness: Option<FlipWitness { at, world, replay }>` is absent only for an unresolved search. **Confirmed.** |
| CO7-I4-11 (b) | D1 NS-10 | Lists the three §22.3 boundaries: the meet-delay slope in train-hours per added train, the quote in $ per round trip, and μ in trains per day. **Confirmed.** |
| CO7-I4-11 (c), (d) | D2 §10.5 | `CausalDecisionSpec` at D7 §24.6.3 and PO-DEC-11 were already cited (CO7-I1-11). **Confirmed.** |
| CO7-I4-11 (e) | D1 §4.2 Part 213 rows | **Inspection result:** cites 213.233(a) and (d) as FACT from D7 §26.3 and drops [U]. **Speed restriction:** cites 213.5(a), 213.7(a)–(b) and 213.233(d) as FACT. The link from remedial action to a speed restriction stays **HYPOTHESIS**, as I4 states. |

**Replies and validation**

- **Reply row.** CO7-I1-12 in R7_carryover.md, for information to I2–I5.
- **Lint.** Re-run with `--own D1 D2` after these edits. R15 D1 0/0, D2 0/81; R16 D1 0, D2 0; **0 failure lines cite D1 or D2**. Overall FAIL (3): R10, R11 and R14 fail on D3–D9 rows, which are other owners' new POs and gates pending I6.

## 10. Closing pass (CO7-I6-5)

| Item | Finding | Action |
|---|---|---|
| (d) Home of the `RegionSemantics` family | D9 §35.1 puts `RegionSemantics`, `SensitivityDomain`, `DomainRule`, `ConfidenceRegion`, `RegionTarget` and `RegionConstruction` in `frr-claim`, beside `IntervalKind` and `GuaranteeKind`. D2 §8.2–§8.3 name no other crate for them: §8.3 says "`frr-claim` derives the guarantee kind", and the only other crate named there is `frr-core`, for `ClaimType` and `CheckReceiptRef`, which is unrelated. | **Confirmed.** No change to D2. |
| (a) D1 §0.7 and the DR suite | D1 §0.7 said "the review's twelve-case counterexample suite (DR §6 "First") is the first instance, at M0–M1 (§45)". The review lists 12 cases (checked), but D10a §39.5 holds 18, and GATE-HARN-7 checks them at the M1 exit. The suite size and checkpoint were imprecise. | D1 §0.7 now cites §39.5's DR suite: the review's 12 cases extended to 18, each with counterexample, control, mutant, owner PO and bead, checked by `GATE-HARN-7` at the M1 exit (§39.12, §45), with a "was" note. |
| (c) NS-11 staging and check | D1 NS-11 already says v0 is at M3 as a demonstration beside the program gate and not an exit gate, and v1 is at M4. That matches. Its fallback said "§40 registers the check", but GATE-HARN-8 sits in D10a §39.12. | The fallback now says §43.8 Demo for v0 and §43.9 for v1, and that `GATE-HARN-8` (§39.12) is the NS-11 check covering (a)–(d), with a "was" note. |
| (b) CO7-I1-8 applied | BD-0157, BD-0201, BD-0334 (the M1 bead for PO-EPI-8's fixed-shape and guarantee fixtures), BD-0367, App. E.6, App. I ("FAF 6") and D9 §37.2. | None needed. |

**Lint, `--own D1 D2`.** R15 D1 0/0, D2 0/81; R16 D1 0, D2 0. **Overall RESULT: PASS** (the other owners' R10, R11 and R14 rows are now indexed).
