# Round 7 — external deep review: routing and shared contract (operator)

**Input.** `/Users/jemanuel/Downloads/FRANKEN_RAILROADS_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md` is a GPT-family deep review of the r6 plan: 1,279 lines, about 23,000 words. It contains 47 revisions (EX-01…06, E01…E14, OP-01…OP-18 and P-01…P-13), eight expansion directions (A-01…A-08), the GitHub findings (§4), a revision sequence (§6) and derivative-text propagation (§9). The user also pasted a summary of the review that adds no new items; the report is the canonical text.

**Line numbers.** The report's line numbers refer to the r6 assembled plan, `planning/rounds/PLAN_round6.md`. Its SHA-256 begins `022ac113e2a17d66`, which matches the report header. Those lines predate the round-6b sweep, so locate each finding in the drafts by its section and quoted text, not by line number.

**The user's instruction.** "Reflect ALL of that in revising the comprehensive plan in-place." Every item must end in one of three states: integrated, integrated with corrections, or explicitly declined with a reason. The coverage check after the round greps every ID against the integration logs.

**Ambition posture.** The review's own stance applies. Keep the full three-country, whole-company ambition. Integrate the expansions as real designs, staged at the milestone where their prerequisites exist. Do not put them on the M0–M1 mandatory path, except for the counterexample suite (§6 "First") and the EX-02 early synthetic company loop. Label everything honestly: FACT (verified), DESIGN, TARGET, HYPOTHESIS, OPEN.

## Routing (primary owner first; secondary owners touch their own consumer or producer text)

| Item | Primary (owner) | Secondary |
|---|---|---|
| EX-01 FAF6 | I2 (§11 source registry, App. J; verify FAF6.0 release 2026-07-31 on bts.gov) | I1 (§5 around FAF, App. A FAF row), I4 (§22.7 demand fit pin), I6 (App. I). Operator amends ID-4 after I2 verifies |
| EX-02 decouple generated worlds | I6 (§43.2, §44, §45: BD-0032, -0036, -0065, -0066, -0082) | I2 (§14 generated families vs Roadbed-derived families; pure schemas vs source adapters) |
| EX-03 FA money core | I6 (§32, §34–35, App. F) | I4 (§23 Paymaster uses it via the adapter) |
| EX-04 executable semantic contracts | I6 (§39–40, §44.4 plan-check, §45.7, generated appendices) | I1 (§0, §8–9) |
| EX-05 exclusion vs legal impossibility | I1 (NONGOAL-01 in §4) | I4 (§26), I5 (§29), I6 (§37). ID-51 and MF-13 are binding: propose wording, and the operator rules |
| EX-06 value claimant and financing basis | I4 (§23.4.1, §25.9: defines `ValueBasis`) | I5 (§28.4 consumes) |
| E01 likelihood region vs confidence region | I1 (§8: defines `SensitivityDomain`, `ConfidenceRegion`) | I2 (§21.3–21.4 consumers) |
| E02 noncompensating safety endpoints | I5 (§28.3, §28.8) | — |
| E03 integrated hazard / Rao–Blackwell | I5 (§28.14 GB-ARENA-2, §28.3) | I6 (App. E.13) |
| E04 Δhazard × consequence | I4 (§25.1, G-CAP-6) | I3 (§18 renewal-need producer text, if it states the product) |
| E05 bundles vs commitment groups | I4 (§25.3, §25.15 G-CAP-10) | I6 (beads) |
| E06 native-unit flip boundary | I4 (§24.3 `FlipCondition`) | I1 (§9.3, PO-EPI-11 text) |
| E07 bounds-only results end to end | I4 (§24.3 `TerminalReport`, `ValueDecomp`; §25.3) | I5 (§28.7 producer), I6 (registers `AmountResult` in §32/§35.1) |
| E08 epistemic variants in Gym tensors | I5 (§27.12) | I1 (§8 variant list) |
| E09 decomposition semantics | I4 (§24.3, PO-DEC-5) | I5 (A-03 regret attribution consumer) |
| E10 frozen-policy feed gain | I5 (§27.16 GB-GYM-2) | I4 (§24 VOI wording, if it repeats the claim) |
| E11 data-dependent SBC and mutants | I2 (§21.9 GATE-YC-SYN-01, §14.6) | I6 (beads) |
| E12 drift null calibration | I2 (§11.4) | — |
| E13 causal transportability as decision product | I4 (§24/§25.4 decision product) | I1 (§10 anchor), I5 (§29.8) |
| E14 robust belief and adaptive experimentation | I5 (§27.6/§27.8 `frr-belief`) | I4 (§24 EVSI), I2 (§21.4 step 6) |
| OP-01 rail elevation before grade | I2 (§12.7, §13.3: defines `RailProfile`) | I3 (§15.13 grade, mass-weighted grade), I1 (App. A glossary row), I6 (BD-0305) |
| OP-02 factored control state | I2 (§13.8–13.9: defines `ControlState`) | I3 (§15.6 consumer), I5 (§27 view, if any) |
| OP-03 consist-specific compatibility | I3 (§16.6: defines `EquipmentRouteCompatibility`; §18.3–18.4, §19.5 rating inputs) | I2 (§13.8 restriction inputs) |
| OP-04 separation witness | I3 (§15.5–15.7, §17.3, §17.7) | — |
| OP-05 local maneuver witness | I3 (§17.4, §17.6: defines `ManeuverWitness`) | I2 (§14 Shortline fixture case) |
| OP-06 pneumatic history | I3 (§15.13 T2b, §17.4, §18.4) | — |
| OP-07 securement proof | I3 (§15.7, §15.9, §15.13, §17, §20.5) | — |
| OP-08 hybrid boundary backpressure | I3 (§15.14, T-KERN-11) | I6 (BD-0281) |
| OP-09 dated track feasibility | I3 (§16.6, §17.3–17.4, §17.7) | — |
| OP-10 missing crew history | I3 (§20.4–20.5, §16.6) | — |
| OP-11 verifier data-only dependency | I3 (§20.5, PO-CREW-8) | I6 (BD-0093/0094; §35 dependency rule) |
| OP-12 employee-hours | I3 (§20.8) | — |
| OP-13 stored draft-gear energy | I3 (§15.13, PO-MICRO-4) | I2 (§14 T2b card, if the balance is stated there) |
| OP-14 RNG address uniqueness | I3 (§15.10) | I6 (§36, if restated) |
| OP-15 block shadow-price units | I3 (§16.13 GB-PLAN-3) | — |
| OP-16 capacity inference conditioning | I2 (§13.3, §13.9 HC-4, A-INF-1) | — |
| OP-17 car cycle suitability and conditioning | I3 (§16.4, §16.6, §16.8, §17, §18) | — |
| OP-18 Rail Mill experiment design | I3 (§18.4–18.8, §19.4–19.10) | — |
| P-01 Mexican labor composition | I4 (§26.3, §26.9, OPEN-REG-11: verify LFT art. 181 and the current transitories on diputados.gob.mx) | I3 (§20.4 consumer), I5 (RC-406 text in §31.7) |
| P-02 role instance isolation | I5 (§27.9, §30.8–30.10: defines `CompanyArtifact`, `RoleInstance`) | I6 (beads) |
| P-03 exposure bound receipt | I5 (§29.7, GB-AUTH-1: defines `ExposureBoundReceipt`) | I4 (§22.4 names its independent producer) |
| P-04 promotion bound to intervention mode | I5 (§28.7, §29.4, §29.7–29.8) | — |
| P-05 recovery rights after write-off | I4 (§23.4.1: defines `RecoveryState`) | I5 (§28.4) |
| P-06 penalties counted once | I4 (§22.4.2, GB-ECON-5) | — |
| P-07 settlement modes | I4 (§23.6) | — |
| P-08 assertion-specific evidence | I4 (§23.5.2, G-FA-3) | — |
| P-09 leakage test causal boundary | I4 (§22.7, T-ECON-12a) | I5 (§27.11) |
| P-10 variance vs standard deviation | I4 (GB-ECON-2, GB-ECON-5) | I6 (App. D/E, if repeated) |
| P-11 demurrage clock law | I4 (§22.8.1) | I2 (§14 Shortline-1 tariff, if restated) |
| P-12 UtcMillis time scale | I6 (§32.4, §33) | — |
| P-13 milestone summaries vs owner rules | I6 (§43.7, §43.10) | — |
| §4 GitHub: consumer admission record | I6 (§34–36, App. F) | — |
| §6 sequence: counterexample suite (12 cases), earliest loop | I6 (beads and WPs at M0–M1, §43) | Every owner names the case for its own finding and its green control and mutant |
| §9 derivative-text propagation | I1 (App. A items 1–2), I6 (App. D items 3–4), I2 (App. J item 5) | I5 confirms the §28.6 foil and GB-ARENA-3 canonical texts |
| A-01 decision validity atlas | I4 (§24) | I6 (WP and beads) |
| A-02 choose how to learn | I5 (§27 measurement actions) | I4 (§24 EVSI costing) |
| A-03 causal explanations of delay, cost, regret | I4 (§24.3 with E09) | I5 (§28 regret attribution), I3 (§15 journal provides the intervention points) |
| A-04 capacity-backed reliability products | I4 (§22) | I3 (§16 capacity reservation consumer) |
| A-05 joint infrastructure, service, commercial design | I4 (§25) | I3 (§16–17 constructive witness) |
| A-06 adversarial mechanism discovery | I2 (§14 truth families) | I5 (§28 qualification on fresh held-out mechanisms) |
| A-07 industrial scenario contract (mining, rail, accounting) | I6 (§34) | I2 (§14 world card, if any) |
| A-08 flagship reproducible decision case | I1 (§5 North-Star scenario) | I6 (§43 milestone demonstration) |

## Shared names (use exactly; the defining owner writes the definition, and others cite it)

- `SensitivityDomain`, `ConfidenceRegion { level, target, construction, assumptions, calibration }`. Defined in D2 §8 (I1). The numerical enclosure certificate certifies extrema over the supplied region only.
- `AmountResult<T> { Point { value: T, bounds: Option<(T, T)> }, Bounded { lo: T, hi: T }, Unresolved { bounds: Option<(T, T)>, reason } }`, plus a paired-difference rule. Defined in D9 §32.2 beside `Money` (I6), with its home in `frr-core`. Used by D7 §24.3/§25.3 and D8 §28.7.
- `FlipBoundary { axis, direction, tie, kind, domain, bound, witness }`, replacing `FlipCondition.threshold`. Defined in D7 §24.3 (I4).
- `AttributionBasis { baseline, intervention_graph, convention, interaction }`. Defined in D7 §24.3 (I4).
- `ValueBasis { target: ValueTarget, method, eligible_cash, financing_tax, discount_kernel, bridge }`. Defined in D7 §23.4.1 (I4); consumed by D8 §28.4.
- `RecoveryState` (separate from accounting status and legal disposition). Defined in D7 §23.4.1 (I4).
- `ValuationBundle`, `EnablementGraph`, `CommitmentGroup`. Defined in D7 §25 (I4).
- `EndpointConstraint` (one per mandatory safety endpoint) and `EndpointVector`. Defined in D8 §28.3 (I5).
- `HazardEstimand { ExogenousExposure, EndogenousCounting, SurrogateScore }`. Defined in D8 §28.14 (I5).
- `CompanyArtifact`, `RoleInstance`. Defined in D8 §30.10 (I5). Cross-role flow uses only the existing delivered-memo mechanism.
- `ExposureBoundReceipt { payload, portfolio, horizon, support, model_version, expiry, kind: ExposureClaimKind { DeterministicBound, CalibratedRiskLimit, BudgetEstimate } }`. Defined in D8 §29.7 (I5). Its independent producer is named by I4 in §22.4.
- `InterventionMode`, `ReviewerPolicyRef`. Defined in D8 §28.7/§29 (I5).
- `RailProfile`, `StructureInterval`. Defined in D3 §12.7/§13.3 (I2); consumed by D5 §15.13.
- `ControlState { authority, protection, signals, interlocking, enforcement }`. Defined in D3 §13.8 (I2); consumed by D5 §15.6.
- `EquipmentRouteCompatibility`. Defined in D5 §16.6 (I3).
- `ManeuverWitness`. Defined in D5 §17.6 (I3).
- `SecurementProof`. Defined in D5 §15.7 (I3).
- `DutyHistory { Evidenced, DeclaredSynthetic, Missing }`. Defined in D5 §20.5 (I3).
- `DecisionAtlas` (A-01) and `ReliabilityProduct` (A-04). Defined in D7 (I4).
- `MeasurementAction` (A-02). Defined in D8 §27 (I5).
- `IndustrialScenarioContract` (A-07). Defined in D9 §34 (I6).

If you need another cross-file type, name it in your hand-off row. I6 registers every new `frr-core` home in D9 §35.1.

## ID allocation (prevents collisions between parallel owners)

- **Your own prefixes.** Mint new PO, GATE, KILL, OPEN and T IDs only under the prefixes your sections already use, and continue from the highest existing number.
- **Refusal codes, pre-assigned blocks:**
  - I2: RC-220…229
  - I3: RC-410…419 and RC-731…739
  - I4: RC-140…149 and RC-250…259
  - I5: RC-320…329, RC-620…629 and RC-850…859
  - I6: RC-530…539

  Every new code needs a D8 §31.7 registry row (I5) and an App. B.6 row (I6). Hand both off.
- **Beads.** Owners do not mint beads. List each needed bead (title, milestone, upstream, the gate it files) in a hand-off to I6, who mints from the next free number.

## Rules (restated; mandatory)

- Edit only the files you own, and only with the Edit tool.
- Never delete any file, including scratch files and partial downloads, even if the disk fills.
- Do not download archives or any file over 50 MB.
- Never work around a 403, block or captcha with spoofed or browser headers. Send a plain tool User-Agent from the first request, never one that begins with "Mozilla/". Record any refusal and label the fact HYPOTHESIS.
- Verify every new FACT the review introduces (FAF6, LFT art. 181 and transitories, 49 CFR 237.71(f), 232.103, 236.1005, TC CROR OCS-in-ABS, the FRA long-train rack tests, the USGS DEM specification, AASB 7, PCAOB AS 1105, the NIST LR material) before labelling it FACT. Otherwise label it HYPOTHESIS.
- Keep scratch output small, under the scratchpad.
- Pass these rules on to any subagent.
- Keep labels, anchors, heading format and IDs. Never reuse a retired ID.
- Replace superseded text rather than appending errata (§6 "Second" of the review). Keep the old meaning only as a short "was" note.
