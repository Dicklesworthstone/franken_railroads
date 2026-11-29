# Round 7: integration log for I5 (Part IV, §27–§31: Gym, Arena, Interlocking, Agent reference, MCP surface)

**Integrator.** I5 (n = 5), 2026-11-28.
**Owned file.** `planning/drafts/D8_partIV_gym_agent.md`, edited only with the Edit tool. Every edit is marked "r7 (DR <id>)".
**Pre-edit copy.** Scratchpad `r7/i5/D8_r7_start.md`. Lint before the edits: PASS (`r7/i5/lint_before.txt`).

## 1. Inputs

- **Review.** `/Users/jemanuel/Downloads/FRANKEN_RAILROADS_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md` ("DR"), read in full. Its line numbers refer to `rounds/PLAN_round6.md`, so each finding was located by section and quoted text.
- **Brief and contract.** The common brief (scratchpad `R7_common.md`) and `rounds/R7_contract.md` (routing, shared names, ID and RC allocation). I5 owns RC 320–329, 620–629 and 850–859.
- **Binding context.** B8 §1.3 and §5, ID-10, ID-51, MF-13 and PLAN_SPINE. During the round, the operator's ID-58 ruled on this log's proposals ((a)–(c)) and on the v1 value target ((d)). All four are applied (§4).
- **Carry-over.** No unapplied R6 row is addressed to I5. These R7 rows are applied:
  - CO7-I1-7 (§5.1);
  - CO7-I3-5 (§5.2);
  - CO7-I2-7 (§5.3);
  - CO7-I4-4, CO7-I4-5 and CO7-I4-6 (§5.4).
- **Owner texts read without editing.**
  - D1 §4.2's per-act table. I1 verified §236.901, §236.1005(a)(2) and 49 U.S.C. 20157(h)(1) as FACT on 2026-11-28.
  - D2 §8.2 tags and slot rules; D2 §8.3 `GuaranteeKind`; D2 §10.5.
  - D3 §13.8 `ControlState` (factored, r7).
  - D4 §14 TF-E, `HeldOutMechanismSet` and GATE-GEN-ADVERSARY.
  - D5 §15.8 RC table, §15.11 wait-dependency view and GATE-KERN-10, §20.4 composed profile.
  - D7 §22.4.6 `ExposureMeter` and PO-ECON-15, §23.4.1 `ValueBasis` and `RecoveryState`, §24.3 `AttributionBasis`, §24.6.3 `CausalDecisionSpec`, §25 `ValuationBundle`, `CommitmentGroup` and `EnablementGraph`, §26.3 `MxCrewRuleProfile`.
  - D9 §32.2 `AmountResult<T>`.

## 2. Items owned (primary and secondary)

Decisions: **W** wholeheartedly agree, **S** somewhat agree (adopted with corrections), **D** disagree.

| Item | Decision | What changed (D8 section) | Reason (calculation or source) |
|---|---|---|---|
| **P-02** role execution isolation | W | §30.10 `CompanyArtifact` (a factory) and `RoleInstance` per `RoleBinding` (episode, company, role, principal, owner epoch, namespace, conversation, tool channel, allotment, lane), with `RoleSnapshot`; `CompanyAgent` retired with a "was" note. §27.6 rule 6 and §27.9: VecEnv partitions every batch by binding, and a mixed batch is RC-320. §30.8: memory is per instance. §30.17: PO-AGENT-4 covers the execution-state cases. RC-320 | The `r7_checks.py` `Leaky` artifact gives Yard option 0 or 1 under the same Yard view, according to a Commercial secret. Per-role instances give 0 in both worlds. A mixed batch leaks with no persistent storage at all, so view isolation alone is insufficient |
| **P-03** enforced reservation versus loss bound | W | §29.6 `ExposureBoundReceipt` and `ExposureClaimKind { DeterministicBound, CalibratedRiskLimit, BudgetEstimate }`, plus `level`, `effect_bound`, `joint_bound`, `composition`, `producer` and `signature`. §29.7 step 5: the meter (its own service profile and key, §31.4) is called on the frozen digest, and the writer rechecks the head, expiry and joint bound. §29.4 matrix; §29.5. §29.14 A-AUTH-5; §29.15 GB-AUTH-1 rewritten so that caps enforce charged exposure and a loss bound needs a receipt. §29.16 PO-AUTH-13 enters GATE-AUTH-5. RC-321 | ℓ_floor = max(0, band_ref − offered)·vol = 0 at the band reference rate. Modelled adverse exposure is USD 100,000 against a USD 25,000 cap, so the cap accepts a reported 0 that violates the claimed bound. Joint fixture: the first quote has a joint bound of 10k, and the second's isolated bound is 10k but the joint is 30k, so its `effect_bound` is 20k and it is refused at the 25k cap, although the isolated sum of 20k fits. Netting control: a joint of 12k charges the second quote 2k |
| **P-04** intervention-specific promotion | W | §28.7 `InterventionMode { Simulated, Forecast, Shadow, RecommendationOffer, StandingRelease }`; `PromotionScope` gains intervention, `ReviewerPolicyRef`, eligibility, `VolumeBand` and `ExposureRegime`. §29.6 `StandingBasis { Identified, StandingTrial }`, checked in the constructor and in `begin_send` (RC-322). §29.8 adds the R4 standing-arm row, and transport reassessment under D7 §24.6.3. §29.13 experiment 2. GATE-AUTH-4 and GATE-AUTH-5 amended; PO-AUTH-14. Binding reading: ID-58 (a) | A policy whose reviewers reject its worst 10% of suggestions has a positive workflow ITT. Standing release removes exactly that filter, so the workflow receipt identifies a different intervention |
| **E02** noncompensating safety endpoints | W | §28.3 `EndpointConstraint` (event, exposure unit, population, horizon, estimand, target, process, baseline, normalization, margin, links) and `EndpointVector { mandatory, composite }`. `BaselineRule { Relative, ZeroAbsolute, ZeroStructural }`; `Normalization { Total, PerDeliveredUnit, Both }`. Each endpoint has its own margin m_e (TARGET 0.05; B3:587's m survives per endpoint). A composite may only rank. §28.2, §28.5, §28.6, §28.7, §28.8, §28.12, §28.13, §27.10. PO-ARENA-10; GATE-ARENA-3 amended; RC-850 | Default (1000, 1) against candidate (500, 2): the sum passes (502 ≤ 1.05·1001 = 1051.05), but endpoint 2 doubles. Zero baseline: (1 + m)·0 = 0 admits only zero, hence the explicit zero rules. Expanded service, 100 → 200 units with the total 10 → 15: per unit 0.075 ≤ 0.105 passes, but the total of 15 > 10.5 fails, hence a declared normalization |
| **E03** integrated hazard and Rao–Blackwell | W | §28.14 GB-ARENA-2 rewritten. §28.7 `HazardEstimand { ExogenousExposure, EndogenousCounting, SurrogateScore }` (v1 default `SurrogateScore`), `RiskTarget` and `ProcessWitness`. The Rao–Blackwell reading is valid only under exogenous exposure with conditionally Poisson incidents and no feedback. §28.13 assumption; T-GYM-9 extension; PO-ARENA-11; RC-851 | Stopped exponential with T ~ Exp(λ), N = 1[T ≤ H] and Λ = λ·min(T, H): the means are equal (1 − e^−x). At λH = 3, Var N = 0.04731 and Var Λ = 0.69880 (14.8× noisier). At λH = 1 the values are 0.23254 and 0.12891, so the order reverses. Monte Carlo (400k) gives 0.04746 and 0.69986. Control: fixed exposure with a Poisson count gives Var N = E[I] + Var I ≥ Var I. The "500-fold" figure is kept only as illustrative arithmetic: 7.84·0.044/0.004² = 21,560 against 7.84·0.09·2.44/0.04 = 43.04 (≈ 501×) |
| **E07** bounds-only results | W | §28.7 `TerminalValue.tv: AmountResult<Money>`, `DiagnosticStatus { Established, Refuted, Unresolved }`, `PairedAmounts`, `ValueEstimate.amount`; §28.4; §28.5. PO-ARENA-9 amended with bounds-only fixtures | A straddling ΔTV* interval cannot give an Established sign. A midpoint substitution fabricates a point (D9 F-DR-13: Bounded{0,10} − Point 3 = Bounded{−3, 7}) |
| **E08** epistemic variants in the tensor | W | §27.12 Claim projection `frr.claim.proj/1` on D2 §8.2's `ValueTag`(9), `KnowledgeTag`(6), `IntervalTag`(5) and `RegionTag`(3) slots; the (3,) `Box` is removed. The projection version is recorded per artifact (RC-620). PO-GYM-16; GATE-CAB-2 parity on the registered projection; §31.17 | A (3,) Box maps exact zero and missing to the same features, and an interval to a mean |
| **E10** frozen-policy gain is not information value | W | §27.16 GB-GYM-2 separates `G_frozen`, `G_adapted` and `U_info`. Falsifier: "`G_adapted` and `U_info` both below paired noise on every desk" | Two equiprobable states; safe pays 1; risky pays +10 matched and −10 mismatched. No information: 1. Perfect information: 10. EVPI = 9, but the frozen safe policy gains 0 |
| **E14** robust belief and adaptive experimentation | S | §27.8 `BeliefObject { ProbabilisticLaw, LawFamily, SupportSet }` (was particle-only `sample`), with `FamilyMember`, `FamilyBasis`, `SupportPoint` and `BeliefProvenance`. Robust preview rule: a support set yields no weight, mean, quantile or CVaR (RC-621). Budgeted solver. §27.6; PO-GYM-17; GATE-GYM-8 (M5); KILL-GYM-ACTIVE; OPEN-GYM-2 amended | Correction: staged M4–M6, not a v1 core replacement. Particles remain the `ProbabilisticLaw` path. The honesty half (no invented mean) survives even if the kill fires |
| **A-02** choosing how to learn | W | §27.8 `MeasurementAction { kind, target, mechanism, cost, permission, serves }` and `MeasurementCost { money, staff_min, track_window, latency }`. §27.14 experiment; §27.15 A-GYM-13 and A-GYM-14; §27.17 PO-GYM-18, T-GYM-12, GATE-GYM-8 and KILL-GYM-ACTIVE. RC-323 | Expansion design: purpose, types, the decision it enables (when to inspect, survey or audit), milestones (M4 demo, M5 gate), first demonstration (T-GYM-12 on Shortline-1), gate and kill. A result after its decision is charged and credits no value |
| EX-05 project exclusion versus legal impossibility | S | §29.1 and §29.3 consume D1 §4.2's per-act kind of limit. "Legal floor" names the project's exclusion. RC-307 renders the act, the exclusion and its kind of limit, never "unlawful". GATE-AUTH-MATRIX has an EX-05 fixture. ID-51 and B8 §1.3 are cited as amended by ID-58 (c) | Correction: EC-5 stays absent and nothing becomes liftable. The binding wording went through CO7-I1-10 and is now ruled |
| EX-06 / P-05 value basis and recovery rights (consumer) | W | §28.4 and §28.7 read D7 §23.4.1's `ValueBasis`, `ValueTarget` and `RecoveryState`. A written-off receivable keeps its recovery right, and the continuation reads `.legal` and `.recovery`, never `.accounting`. β is `ValueBasis.discount_kernel`'s rate, and the eligible cash view is defined as `eligible_cash.families`' `CashMoved` events. v1 K-EV is `ScenarioCashUtility`, with the `EnterpriseOperatingValue` bridge reported (ID-58 (d)) | Financing draw: 100 − 105/1.10 = 4.545 (β = ln 1.10 checked). A 20 write-off with a later 8 recovered nets 12, and the recovery is still credited |
| E13 causal transportability (consumer) | S | §29.8 cites D7 §24.6.3's `CausalDecisionSpec` (`review`, `mode`, `population`, `interference`). A changed reviewer policy, eligibility or interference population requires reassessment | Correction: I4 owns the decision product, and D8 is only a consumer |
| P-09 commercial leakage boundary | S | §27.11 now has two arms, generated from the §27.7 channel registry's mediators, and PO-GYM-15 is amended to match | D8 §27.11 was already the correct core contract that the review cites. The stale owner test is D7 §22.7 and T-ECON-12a (I4). D8 is tightened, not reversed |
| P-01 Mexican labor composition (consumer) | W | §28.3 and §31.7: RC-406 means no profile; RC-415 means a legal-scope gap; a synthetic profile stays labelled. ID-58 (b) cited | D5 §20.4 and D7 §26.3 own the profile |
| A-03 regret attribution by intervention | W | §28.4 `RegretAttribution` on D7 §24.3's `AttributionBasis`; no convention of its own (a local `AttributionConvention` was removed). It consumes D5 §15's wait-dependency view and `InterventionBody::Mechanism`. PO-ARENA-12; GATE-ARENA-5 (after D5's GATE-KERN-10 and D7's GATE-DEC-5); KILL-ARENA-ATTRIB | Complements: each single removal recovers 0 and the joint removal recovers L, so the interaction is L. Substitutes: each single removal recovers L and the joint removal recovers L, so the interaction is −L. Any split that sums to the total is therefore a convention, not a discovery |
| A-06 adversarial mechanisms | S | §28.8: a discovery-seen mechanism or its lineage never enters confirmation (RC-852). `ExecutionManifest.held_out` is D4 §14's `HeldOutMechanismSet` commitment. PO-ARENA-13 | Correction: D8 owns only the qualification side; the campaign and its robustness receipt are I2's GATE-GEN-ADVERSARY |
| OP-02 factored control state (consumer) | W | §27.7 territory slice uses D3 §13.8's factored `ControlState`, plus track-use regime and indication coverage | — |
| E05 valuation bundles versus commitment groups (consumer) | W | §27.4 capital row consumes `ValuationBundle` and `CommitmentGroup` | — |
| §9 item 1, foil glossary | W | §28.6 is confirmed canonical. Added: a disposition made after any confirmation result exists leaves the finding unresolved | App. A's wording belongs to I1 (CO7-I5-5 (b)) |
| §9 item 4, GB-ARENA-3 index | W | D8 §28.14's card ("Share the handover branch and meter both continuations") is canonical and unchanged | The D10a:1460 index title is stale and handed to I6 |
| P-13 milestone fidelity | W | No D8 change. §29.7 step 8, PO-AUTH-9 and KILL-AGENT-PLANEX already say that an admitted send finishes, stays charged and reconciles once | The milestone text is I6's. D8's §30.17 already selects the evidenced winner with its registered coordinator |

**Counts.**
- 17 wholeheartedly agree, counting EX-06/P-05 as one item.
- 5 somewhat agree: E14, EX-05, E13, P-09, A-06.
- 0 disagree.

## 3. Counterexample, green control and named mutant for each correction

These items feed the review's §6 "First" suite (items 2–5 are I5's; CO7-I5-3).

| Item | Counterexample | Green control | Named mutant |
|---|---|---|---|
| P-02 | A Commercial bit kept in `self` changes Yard's option under identical Yard views | Separate `RoleInstance`s: Yard is equal in both worlds | `shared-self`, `mixed-batch` (RC-320), `snapshot-rebind` |
| P-03 | ℓ_floor = 0 at the band reference rate, with modelled exposure of 100k against a 25k cap | A meter receipt charges 100k and the cap refuses it (RC-309) | `floor-as-receipt`; `isolated-sum` (10k + 10k fits, joint 30k refused); `agent-signed-receipt` |
| P-04 | A reviewer-filtered workflow ITT is positive; standing removes the filter | A matching `StandingTrial` receipt passes | `offer-receipt-as-standing` (RC-322); `policy-swap` (other reviewer policy or eligibility) |
| E02 | (1000, 1) → (500, 2) passes the summed rule but endpoint 2 doubles | Equal scaling passes per endpoint | `summed-hazard`; `zero-baseline-relative`; `total-only-normalization` |
| E03 | Stopped exponential at λH = 3: Var Λ = 0.699 > Var N = 0.047 | Fixed exposure with a Poisson count: Rao–Blackwell holds | `rao-blackwell-everywhere` (RC-851) |
| E07 | Both arms `Bounded` with no paired point; ΔTV* straddles 0 | A paired witness gives a narrow difference | `midpoint-fill` |
| E08 | A (3,) Box conflates a missing value with an exact 0 | Round trip over every D2 §8.2 ordinal | `mean-from-interval`, `zero-for-missing`, `interpolated-quantile`, `projection-version-swap` (RC-620) |
| E10 | A frozen safe policy gains 0 while EVPI = 9 | The adapted policy gains 9 under perfect information | `frozen-gain-as-voi` |
| E14 | A support set previewed with uniform weights | A `ProbabilisticLaw` preview with a declared law | `uniform-on-support`, `cvar-on-family`, `frequency-as-weight`, `duplicate-support-row` (RC-621) |
| A-02 | A late audit result credited to the decision it missed | An on-time inspection with permission | `late-credit`, `sealed-parameter-mechanism`, `no-permission` (RC-323) |
| EX-05 | RC-307 renders "unlawful for software" | It renders the exclusion and D1 §4.2's kind of limit | `statutory-wording` |
| A-03 | Two necessary blockers, where single removals recover 0 | A crew-only block recovered by the crew branch | `single-cause-whole-loss`; `hidden-fact-explanation` |
| A-06 | A discovery-proposed mechanism in the confirmation roster | Fresh sealed addresses of admitted TF-E families | `discovery-in-confirmation` (RC-852) |
| P-09 | A raw private rate in F's payload | A capacity change seen only via the interchange mediator after delivery | `raw-rate-leak` |
| P-01 | A legal-scope 60 h profile with no premise | The same profile labelled synthetic runs | `body-only-40h` (D5), refused by RC-415 |

## 4. Proposed changes to binding decisions (now ruled by ID-58)

- **EX-05.** I5 concurred with CO7-I1-10's wording for B8 §1.3, ID-51 and MF-13. **Ruled in ID-58 (c):** those texts are amended. D8 §29.3 cites them. EC-5 stays absent.
- **P-04.** The proposal (CO7-I5-10 (b)) read B8 §5's "earned at R4" as "earned for the standing intervention". **Ruled in ID-58 (a):** accepted. D8 §29.1 and §29.8 cite it.
- **RC-415 against RC-140** (CO7-I5-9). **Ruled in ID-58 (b):** RC-415 is the single code. If D7 minted RC-140, it is tombstoned to RC-415. D8 §28.3 and §31.7 cite this.
- **v1 value target** (I4's CO7-I4-12). **Ruled in ID-58 (d):** K-EV is declared as `ScenarioCashUtility`, with the `EnterpriseOperatingValue` bridge reported. D8 §28.4 cites it.
- **E14 staging (M4–M6).** This needs no ruling: it adds no v1 dependency and keeps the M1 path.

## 5. Hand-offs (R7_carryover.md, CO7-I5-1…14)

| Owner | Rows | Need |
|---|---|---|
| I6 | CO7-I5-1 | App. B.6 rows for RC-320…323, 620…621 and 850…852. Adopted codes 220–221, 410–415, 530–533 and 731–734. RC-307's message rule |
| I6 | CO7-I5-2 | Beads for PO-GYM-16…18, GATE-GYM-8, KILL-GYM-ACTIVE, T-GYM-12, PO-ARENA-9…13, GATE-ARENA-5, KILL-ARENA-ATTRIB, PO-AUTH-13…14 and PO-AGENT-4, each with title, milestone, upstream beads and the gate it files. §40.3 and §42.2 index rows |
| I6 | CO7-I5-3 | Review §6 "First" items 2–5 as M0–M1 beads |
| I6 | CO7-I5-4 | App. E.13 GB-ARENA-2 text; App. D GB-ARENA-2, GB-GYM-2, GB-AUTH-1 and the stale GB-ARENA-3 title; D9 §35.1 homes for the new types |
| I6 | CO7-I5-12 | ID-58 applied; RC-140 tombstone row if it was minted |
| I1 | CO7-I5-5 | Answers to CO7-I1-7 (§5.1) |
| I4 | CO7-I5-6, CO7-I5-14 | The meter's key and the `effect_bound`/`joint_bound` alignment; A-02 EVSI costing; the E14 mapping to `SupportOnly` and `Elicited`; `AttributionBasis` used directly; `DiagnosticStatus`. CO7-I5-6 is closed by CO7-I4-5; the answer to CO7-I4-4…6 is CO7-I5-14 (§5.4) |
| I2 | CO7-I5-7, CO7-I5-13 | Confirm the `HeldOutMechanismSet` commitment handle (confirmed in CO7-I2-7 (d)); ControlState consumed; answer to CO7-I2-7 (§5.3) |
| I3 | CO7-I5-8, CO7-I5-11 | RC registrations; wait-dependency view consumed; answer to CO7-I3-5 (§5.2) |
| I3, I4, Operator | CO7-I5-9 | RC-415 against RC-140 (resolved by ID-58 (b)) |
| Operator | CO7-I5-10 | EX-05 concurrence and P-04 reading (resolved by ID-58 (a) and (c)) |

### 5.1 I1 hand-offs (CO7-I1-7, applied)

- **(a) Claim projection.** §27.12 consumes D2 §8.2's tags and slot rules exactly. The (3,) Box is gone, and the projection version is recorded (RC-620; PO-GYM-16; GATE-CAB-2).
- **(b) §9 item 1.** §28.6 is canonical. The no-post-hoc disposition sentence is added.
- **(c) Names.** `EndpointVector` and `EndpointConstraint` are confirmed. m_e = 0.05 is the per-endpoint TARGET default.
- **(d) EX-05.** RC-307 and §29.3 render D1 §4.2's kind of limit, and GATE-AUTH-MATRIX has the fixture.
- **(e) Mapping, written into §29.7.**
  - The enforced cap maps to `PolicyBound`.
  - `DeterministicBound` maps to `DeterministicEnclosure` over its support, and its real-loss headline also carries `ModelConditional`.
  - `CalibratedRiskLimit` maps to `StatisticalCoverage` only with a calibration receipt, and otherwise to `ModelConditional`.
  - `BudgetEstimate` maps to `ModelConditional`.
- **(f) Transport.** §29.8 requires transport reassessment under `CausalDecisionSpec`.
- **(g) Interface row.** §27.13 now reads "Truth economic event stream (`TruthEconomicEvent`)".

The answer is row CO7-I5-5.

### 5.2 I3 hand-offs (CO7-I3-5, applied)

- **§31.7 4xx row.** It carries RC-410…415 with D5's meanings, and the 7xx row carries RC-731…734.
- **RC-406.** It now reads "crew assignment under a regime with no crew-duty profile loaded", the no-profile case only (was "no loaded crew-duty rule").
- **RC-413.** It names `local.service_request/1` answers and a default's local-work order, and returns the blocked step.
- **RC-414.** It names `crew.call/1` answers, a default's call, and a plan's crew assignment at publication (`HistoryMissing`).
- **§27.4.** The crew-call paragraph lists RC-402, 406, 414 and 415 and the local-work RC-413.
- **Unassigned codes.** §31.7 records RC-416…419 and RC-735…739 as unassigned.

The answer is row CO7-I5-11.

### 5.3 I2 hand-offs (CO7-I2-7, applied)

- **(a) 2xx row.** §31.7 now carries RC-220 (raised by Waybill's query layer) and RC-221 in I2's wording: bridge, tunnel, unknown structure, failed alignment, unknown datum. The "was" note keeps the old two-case text. RC-222…229 are recorded as unused.
- **(b) RC-201 reuse.** Confirmed and listed in §31.7 with D2 §8.3's meaning ("unidentified functional or unsupported domain"). D4 §21.4's uncalibrated confidence label fits the unsupported-domain half: the coverage claim has no supported domain. The repair attaches a calibration receipt or relabels the set as a sensitivity domain. I1 owns the text.
- **(c) Belief-object names.** Confirmed, and defined in §27.8, not §27.6. §27.8 now cites D4 §21.4 step 6's separating measurements as `MeasurementAction`s, with the per-object valuation (law → EVSI, family → EVSI range, support set → interval or regret reduction).
- **(d) Discovery findings.** The handle is confirmed. §28.8 adds that an adversary's reversal is a discovery finding, never a confirmation score.
- **(e) Standing arm.** §29.8's standing-arm row cites D4 §14.5's sandbox. Its reviewer script digest is the incumbent arm's `ReviewerPolicyRef`. The row also asks for eligibility, volume band, exposure caps and interference population as registered world parameters.

The answer is row CO7-I5-13.

### 5.4 I4 hand-offs (CO7-I4-4, CO7-I4-5, CO7-I4-6, applied; ID-58 (d))

- **CO7-I4-4.** All three points are confirmed and written into §28.4: `ReceivableStatus.legal` and `.recovery`, `ValueBasis.discount_kernel`, and `eligible_cash.families`. The §28.7 `DiagnosticStatus` comment names `TerminalReport.paired` and `TerminalDiagnostic`.
- **ID-58 (d).** §28.4 declares v1 K-EV as `ScenarioCashUtility`, reports the `EnterpriseOperatingValue` bridge and the paired financing delta, and cites G-FA-10. `EnterpriseOperatingValue` as the primary target is an owner choice at M4 or later.
- **CO7-I4-5.**
  - (a) The meter alignment is accepted, and both joint fixtures are kept.
  - (b), (c) §27.8 cites D7 §24.4's EVSI costing, the late-result rule and PO-DEC-12 with PO-GYM-18.
  - (d) `RegretAttribution` cites §24.6.2. GATE-ARENA-5 now also requires D7's GATE-DEC-5; both are M5.
  - (e), (f) No change is needed: §29.8 already matches, as do GB-GYM-2 and PO-GYM-15.
- **CO7-I4-6.** §31.7 records "RC-140 → RC-415 (ID-58 (b)), never reused" and "D7 mints no refusal code in r7". §29.3 has RC-307 read the kind of limit from `LawVersion.limits` (`LimitBasis`; G-REG-7, PO-REG-10). I6 adds the B.6 tombstone (CO7-I5-12).

The answer is row CO7-I5-14.

## 6. Validation

- **Math.** Scratchpad `r7/i5/r7_checks.py` (read-only, prints only) reproduces every figure in §2. The failure-frequency bound n = 368 at a = 0.025 comes from ln 0.025 / ln 0.99 = 367.04.
- **Tables.** A column-count check of every markdown table found 0 mismatches in D8 before and after the edits, and 0 in R7_carryover.md.
- **Lint (literal command, `--own D8`).** The result is FAIL (3) on R10 (c), R11 and R14. D8's flags are only the IDs that are waiting for I6's beads and index rows (CO7-I5-2):
  - PO-GYM-16…18, PO-ARENA-10…13 and PO-AUTH-13…14 are unproved.
  - GATE-ARENA-3, GATE-AUTH-5 and GATE-CAB-2 now name POs without beads.
  - GATE-GYM-8, KILL-GYM-ACTIVE, GATE-ARENA-5 and KILL-ARENA-ATTRIB have no index rows.

  R15 for D8 is 0 undefined non-opaque types out of 89, and R16 has 0 deny-list hits. Owners do not mint beads, so these failures are expected until I6 runs.

## 7. What I could not verify

- **The review's legal citations behind EX-05.** D8 relies on I1's 2026-11-28 reads in D1 §4.2. D8 adds no new external FACT this round.
- **49 CFR 213 and 172.820.** Their rows remain unverified [U] in their owners' tables.
- **Mexican law (P-01).** The LFT readings are I3's and I4's. SCJN thesis 242875 is HYPOTHESIS in D5.
- **TARGET figures.** These include KILL-GYM-ACTIVE's 10× preview-cost threshold, KILL-ARENA-ATTRIB's 3× compute and m_e = 0.05. They are design targets, not measurements.
- **GB-ARENA-2's CV of 0.3.** It is an assumption. Campaigns are sized from T-GYM-9's measured per-endpoint variance.

## 8. Structural versus polish

About 75% structural:
- new or changed contracts: `RoleInstance`, `ExposureBoundReceipt`, `StandingBasis`, `EndpointVector`, `HazardEstimand`, `AmountResult` carriage, the Claim projection, `BeliefObject`, `MeasurementAction`, `RegretAttribution` and the held-out mechanisms;
- 15 new PO, GATE, KILL, T and A IDs;
- nine new refusal codes.

About 25% is consumer alignment and wording: EX-05 rendering, P-01, OP-02, E05, E13, §9 items, P-13 and the RC registry.

## Closing pass (CO7-I6-3)

1. **Homes, aligned to D9 §35.1; meanings unchanged.**
   - `RegretAttribution` and `RegretChannel` are declared in `frr-core` and emitted by `frr-arena`. The §28.7 doc comment and the §28.7 home cell are updated with a "was" note.
   - `MeasurementCost` is declared in `frr-core`. Its §27.8 declaration comment and home cell are updated.
   - `MeasurementAction` and `MeasurementTarget` stay in `frr-gym`.
2. **DR suite naming (D10a §39.5).** D8 has no F-DR IDs. Each case now carries its D10a §39.5 name, bead, green control and mutant, with the exact spellings:

   | Case | Where in D8 | Bead | Mutant(s) |
   |---|---|---|---|
   | DR suite case 2 | §28.14 E03 counterexample | BD-0343 | `rao-blackwell-everywhere` |
   | DR suite case 3 | §28.3 E02 counterexample | BD-0343 | `summed-hazard` |
   | DR suite case 4 | §30.8 P-02 rules | BD-0335; BD-0196 reruns it; BD-0272 carries the mixed batch | `shared-self`, `mixed-batch` |
   | DR suite case 5 | §29.7 P-03 | BD-0342; BD-0258 reruns it | `floor-as-receipt` (already present) |

3. **Placements.** D8 had no "new bead" text to replace.
   - The one contradiction was GATE-ARENA-5's "M5 (first demonstration at M4)" and §28.4's "staged M4–M5" and "First demonstration (M4)". GATE-ARENA-5 needs GATE-KERN-10 and GATE-DEC-5, which are both M5, and BD-0390 and BD-0391 are M5. So D8 now says M5 and cites BD-0390 and BD-0391, with "was" notes.
   - All other placements match D8's milestones: BD-0367 (M2), BD-0378 and BD-0379 (M4), BD-0388 (rehearsed at M4, filed at M5) and BD-0400 (M5).
4. **Lint (`--own D8`).** **RESULT: PASS.** D8 R15 has 0 undefined types out of 89, and R16 has 0 deny-list hits. The R10, R11 and R14 failures cleared once I6 minted the beads and index rows. Output: scratchpad `r7/i5/lint_closing.txt`. The table check found 0 mismatches.
5. **Observation, not edited.**
   - D9 §35.1 cites `CompanyArtifact`, `RoleInstance`, `RoleBinding` and `RoleSnapshot` as "[§30.8]". They are defined in D8 §30.10, and §30.8 holds the rules and case 4, so "[§30.8, §30.10]" would be exact.
   - No bead placement looks wrong.
