# B5 — The commercial, capital and financial layer, and the decision layer

> Brenner pass B5, session RS-20261127-franken-railroads, mode `fresh-question`, tier T4. Written 2026-11-27 by an independent subagent pane under `planning/brenner/BRIEF.md`.
>
> Inputs read: MOR_CASE (E001–E102, U01–U07); R2 §6; R3 in full; R4 §3; R5 §6–§9; the DR report in full (`deep-research-results-chatgpt.md`, cited as DR:line); the mining plan §22–§23 (lines 4800–5360); mining Brenner B3 §6–§7.
>
> Read-only spot checks: franken_accounting at HEAD `86f817fa`; web verification of seven regulatory facts (URLs in §11).
>
> Labels: **FACT** (cited), **DESIGN**, **HYPOTHESIS**, **TARGET**, **OPEN**. Every dollar figure in an example is **illustrative** unless a citation is attached.

---

## 0. Bottom line (one screen)

1. **No single cost model is valid for railroad decisions.** HYPOTHESIS → confirmed-provisional. The worked counterexample is in §9.13 GB-2.
   - URCS average costs and LP shadow prices under hard capacity both accept traffic that destroys about $52k/day of network value (illustrative) on a corridor at 85% utilization.
   - On an idle branch, URCS rejects traffic that is worth +$9k/day.
   - Own-activity costing from the simulator (ABC) also fails, because it charges the delay to the trains that suffer it, not to the train that causes it.
   - DESIGN: adopt a **decision-indexed cost hierarchy** (C0–C4, R, S). The only valid cost for a decision on a congested resource is the **paired-counterfactual network marginal cost (C3)**, computed with common random numbers. URCS is kept as a regulatory side view and is never added into a decision.
2. **Mining's CapitalProgram does not transfer as is.** FACT/DESIGN. Mining gives each `CapitalCandidate` its own cash-flow ensemble, so portfolio value is additive. Rail projects are a set function.
   - Example (GB-3, illustrative): a siding and a terminal lead track are worth +$5.1M and −$3.5M alone, but +$26.4M together. The interaction is +$24.8M.
   - DESIGN: an interaction graph, then cluster-level portfolio oracles evaluated by paired simulation, then a small two-stage stochastic MIP across clusters.
3. **The objective is long-run economic value, not OR.** FACT, E061.
   - Dropping a shipment whose own VC/revenue is 75% improves a 60% system OR to 58.3% while cutting operating income by 2.5 (§4 EV-010).
   - DESIGN: OR is reported and carries a shadow price. It is never an objective.
   - Every KPI is paired with the metric its gaming action degrades, and must survive a foil suite under sealed truth.
4. **Decisions must not depend on how cash is classified.** PO-MONEY-2: relabelling opex as capex, or leasing as owning, with identical cash flows changes no DecisionCard ranking.
5. **FA posture.** DESIGN; the doctrine is refined, not reversed.
   - FA stays the only book of record for real entities, and for any gym result that makes an accounting claim.
   - FA stays out of the training loop. Throughput refutes putting it there (A-002).
   - Inside the gym, a non-authoritative projection computes KPIs. Sampled episodes are certified by replaying them into fresh FA books through the subprocess bridge, and must match to the cent (PO-FA-1).
   - Lane- and shipment-level economics never enter FA. That drops R3's P0 "Custom dimension" ask to P2 for rail.
   - MXN and FA scale (V34) become the true P0 asks.
6. **Regulation is versioned data with a legal status.** FACT, AN-001: Part 1145, the reciprocal-switching rule this pass's seed question names, **was vacated by the Seventh Circuit on 2025-07-08** (*Grand Trunk Corp. v. STB*, 143 F.4th 741). Part 1144 is under a repeal NPRM (EP 788, January 2026).
   - The DR report and the seed question both treat Part 1145 as live.
   - DESIGN: a `RegimeVersion` register (status, source URL, retrieval date) with a 90-day re-verification gate.
7. **Other firms' private information.**
   - DESIGN: each firm's private facts (contracts, costs, divisions, capacity plans) are sealed types drawn at reset.
   - Agents see only their own firm's channels, plus a **disclosure mirror**: synthetic analogs of PUWS, R-1, EP 724, Form 55 and tariffs, generated from sealed truth under the real disclosure rules. This makes the gym's information structure match reality's. It also prices the value of a design partner's data (U05).

---

## 1. Question of record (Q-001)

**Question.** Which representation of the money side should franken_railroads commit to so that agents maximize long-run economic value of rail assets while every number stays honest about its basis? The money side covers demand, prices, contracts, costs, contribution, capital, regulation and books. The representation must satisfy two conditions:
- no decision is reversed by a more correct accounting of network effects (congestion externalities, density economies, bottleneck shifts, feeder value);
- the boundary between decision economics in `frr`, regulatory costing (URCS, MRE, interswitching) and the book of record in FA is drawn so that none contaminates the others.

**Why it is pivotal (plan decisions that change).**
- Whether every pricing and capital decision needs the network simulator in the loop (expensive), or a unit-cost table is enough (cheap).
- Whether mining's `CapitalCandidate`/`CapitalProgram` can be lifted unchanged (E014, R2 §6).
- What the gym rewards. Reward design is the most expensive thing to reverse once agents are trained against it.
- Whether FA is on the M1 critical path, and which upstream FA asks are truly P0 (U07).
- Which commercial facts are agent-visible, which fixes the observation schema (an identifier and schema freeze, MOR "expensive to reverse").

**Falsifier (the question is mis-posed if…).** Run on synthetic networks with sealed truth (`frr-gen`, after `fmine-gen`, E015), spanning utilization ρ ∈ [0.3, 0.95]. Two observations would each make the question mis-posed:
- Decisions made with URCS-style average costs and decisions made with paired-counterfactual network marginal costs agree on ≥ 98% of value-weighted accept/reject, pricing-floor and capital choices. Then cost-model choice does not matter.
- The value of information of the better cost model is ≈ 0 for all decision classes, because demand uncertainty swamps it.

In either case one cheap cost table suffices, and this layer collapses to "use URCS plus R-1 and spend the effort on demand". T-002 and KILL-COST-1 operationalize this.

**Scope.**
- Commercial layer of the five-layer model: customers and roles, demand and shipper choice, tariffs, contracts, fuel surcharge, demurrage, interline divisions and revenue.
- The cost model and contribution ladder.
- Capital allocation across all classes, including rolling stock, technology and disposal (branch lines).
- Maintenance capex vs opex, replacement cost and real options.
- Regulation in the US, Canada and Mexico as it touches money.
- KPIs and anti-gaming; DecisionCards and VOI.
- FA integration: the domain pack, the bridge, posting granularity and the upstream asks.
- Confidentiality and the gym's model of private information.

**Out of scope.**
- Dispatch and yard algorithms (other passes), except as cost oracles.
- Tax engines, payroll mechanics and GAAP judgments. These are human or skill work by FA doctrine (R3 §1.1).
- Any real-world commercial action. Publishing a tariff, signing a contract or making a regulatory filing is an EFFECT draft that a human authorizes (doctrine, E011).
- Excluded data (E093). The design uses none of it.

---

## 2. Hypothesis slate

| ID | Claim | Mechanism | Falsifier | Expected evidence if true | Category | Origin | Prior |
|---|---|---|---|---|---|---|---|
| **H-001** | Use **URCS Phase III** unit costs (per car-mile, GTM, switching and so on) as the variable cost of each movement. Contribution = revenue − URCS VC. Capital by the NPV of contribution deltas | Public, annual, comparable and auditable for every US Class I (E087, R5 §7). Regulators already use it | A small network where URCS and network-marginal costs flip a material decision (§9.13 GB-2); or URCS VC errors that are systematically signed by utilization | URCS rankings track truth across ρ in synthetic worlds | cost model | obvious answer A | 0.15 as the decision model; 0.95 as the regulatory artifact |
| **H-002** | Use **LP/MIP dual prices** from a service-network-design model as marginal costs. Capital is valued as dual × capacity added | Convex duality. Duals are exact marginal values at an optimum | A slack constraint (dual 0) on a corridor whose convex queueing delay is already large; a discrete project outside the dual's validity range; directional peak windows hidden by daily capacity | Dual-based decisions match paired simulation within the MC SE | cost model | obvious answer B | 0.30 |
| **H-003** | Use **simulation-derived activity costs (ABC)**: each simulated shipment's own car-hours, train-mile share, handlings and fuel × FA-certified driver rates | The simulator observes activity directly. No averaging | Own-activity cost attributes delay to its victims, not its cause (congestion externality). Shown in GB-2 | Own-activity cost ≈ network marginal cost for all decisions | cost model | obvious answer C | 0.30 |
| **H-004** | **Third alternative: no single cost model is right.** Use a typed hierarchy keyed by the *decision question*. Decisions on congested resources use the paired-counterfactual network marginal cost (C3, CRN), or a convex meta-model fitted from C3 within a validated trust region. URCS is a regulatory view, FA allocations are a reporting view, and LP duals are an internal price and candidate generator | Marginal ≠ average under convex congestion and joint costs. Avoidability is horizon- and scope-specific (DR:234). The simulator is the only source of counterfactuals | C3 ≈ C2 within MC SE for ≥ 98% of value-weighted decisions (KILL-COST-1); or CRN fails, so C3 is unaffordable (KILL-CRN-1) | Decision flips concentrated at ρ_window > ~0.7 and at idle branches; meta-model accurate inside its trust region | cost model plus decision rule | `third_alternative` | 0.60 |
| **H-005** | **Demand dominance.** For most commercial decisions, shipper response (TLC alternatives, elasticity, competitor price) dominates value uncertainty. Effort beyond C2 costing has lower VOI than demand calibration | The TLC (E065) and the next-best feasible chain (DR:94) set willingness to pay. Costs are better known than demand | VOI(C2→C3) > VOI(demand elasticity) for > 50% of value-weighted decisions | Demand-VOI dominant on uncongested networks; cost-VOI dominant on congested ones | which uncertainty matters | refuter of H-004 | 0.45 |
| **H-006** | **Mining transfer as is.** One `CapitalCandidate` per project with its own `CashflowEnsemble`; portfolio value = Σ candidate values; MIP under budget | It works for mining (R2 §6, mining plan §23.2–23.3) | Normalized pairwise interaction ≥ 15% of single-project value for material pairs (GB-3) | Interactions < 5% of value | decision object | model-project transfer | 0.20 |
| **H-007** | **Minimize OR** (or maximize operating income) as the agent objective | The industry headline metric (E061) | A value-destroying action that improves OR (EV-010) | No foil improves OR while lowering economic value | objective | obvious | 0.05 |
| **H-008** | **FA in the gym loop.** One FA book per (episode, company), monthly summaries posted live, rewards read from FA certificates | Honest accounting by construction (R3 §3.7) | Posting cost × posts per episode × episodes needed exceeds the compute budget by orders of magnitude (A-002) | Episodes certify in seconds | integration | R3 suggestion | 0.15 |
| **H-009** | **Third alternative (integration).** Decision economics never touch FA. KPIs come from a pure, non-authoritative projection (a fold over cash and events plus policy objects; no persisted balances). FA certifies real books and a **sampled certification lane** of gym episodes. Projection = FA to the cent is a proof obligation | Separates throughput from authority. Keeps "FA is the only book of record" true for every published claim | Projection and FA diverge in ways that cannot be fixed; or the projection grows into a second GL (violates "never build a GL", R3 §2) | PO-FA-1 holds on sampled episodes; the projection stays < ~3k LOC with no posting or period law | integration | `third_alternative` | 0.60 |
| **H-010** | **Disclosure mirror is necessary.** Agents trained where competitors' private data are visible learn policies that fail when only public data exist. The gym must generate public datasets from sealed truth under the real disclosure rules | Policies exploit whatever information is available. Real Class I agents see only public data about rivals (E092, E093) | The full-information-trained policy, evaluated under mirror information, loses ≤ 5% of value against a mirror-trained policy | A large gap | gym information | design | 0.65 |

### ⊘ Level-split

- **H-001, H-002 and H-003 are not rivals of H-004 at the same level.** They are cost *estimators*; H-004 is a *selection rule over estimators* keyed by decision. The real dependency chain is:
  1. the simulator, as truth generator (C3);
  2. fitted convex delay-cost surfaces, the meta-model;
  3. LP duals on those surfaces (S);
  4. paired verification of the chosen discrete change (C3);
  5. URCS as a side view (R).

  H-002 is valid only when its curves come from H-003's simulator and a C3 audit passes. So H-002 is a *consumer* of C3, not an alternative to it.
- **H-005 answers a different question:** which uncertainty to spend on. It is settled per decision by VOI, not globally. It is absorbed into the DecisionCard's information options.
- **H-006 and H-004 are coupled:** non-additivity of capital value is the capital-scale version of the congestion externality.
- **H-008 vs H-009** is about *where* honesty is enforced, not *whether*.

---

## 3. Opportunity matrix

Scale: each factor 1–5. Mind = would the result change the plan; Falsify = how crisp the kill is; Option = reuse and option value; Cost = effort; Ambig = interpretive ambiguity; Infra = new infrastructure needed. Score = (M×F×O)/(C×A×I); advance if ≥ 2.0.

| Item | M | F | O | C | A | I | Score | Advance |
|---|---|---|---|---|---|---|---|---|
| H-001 URCS as decision cost | 3 | 5 | 2 | 1 | 2 | 1 | 15.0 | yes (cheap kill, done analytically here) |
| H-002 LP duals | 4 | 4 | 3 | 2 | 3 | 2 | 4.0 | yes |
| H-003 Sim ABC | 3 | 4 | 3 | 2 | 2 | 3 | 3.0 | yes |
| H-004 Decision-indexed hierarchy + C3 | 5 | 3 | 5 | 3 | 3 | 4 | 2.1 | yes (infrastructure-heavy; gated) |
| H-005 Demand dominance | 4 | 3 | 4 | 2 | 4 | 2 | 3.0 | yes |
| H-006 Additive CapitalProgram | 5 | 5 | 4 | 2 | 2 | 3 | 8.3 | yes |
| H-007 OR objective | 3 | 5 | 2 | 1 | 1 | 1 | 30.0 | yes (trivial kill) |
| H-008 FA in loop | 4 | 5 | 2 | 2 | 1 | 2 | 10.0 | yes |
| H-009 Projection + certification lane | 4 | 4 | 4 | 3 | 2 | 3 | 3.6 | yes |
| H-010 Disclosure mirror | 4 | 3 | 5 | 3 | 3 | 4 | 1.7 | **test deferred**; the design is adopted on reversal cost (§8) |
| T-001 Corridor counterexample in code | 4 | 5 | 3 | 1 | 1 | 2 | 30.0 | yes |
| T-002 Synthetic flip-rate study | 5 | 4 | 4 | 3 | 2 | 4 | 3.3 | yes |
| T-004 CRN correlation | 4 | 5 | 5 | 2 | 1 | 3 | 16.7 | yes (first in the C3 chain) |
| T-005 Interaction magnitude | 5 | 4 | 4 | 3 | 2 | 4 | 3.3 | yes |
| T-006 FAF mode-share TLC fit | 4 | 4 | 5 | 2 | 3 | 1 | 13.3 | yes (public data, month 1) |
| T-007 KPI foil suite | 4 | 5 | 4 | 2 | 2 | 3 | 6.7 | yes |
| T-009 FA certification throughput | 4 | 5 | 3 | 2 | 1 | 2 | 15.0 | yes |
| T-012 Info-leak and mirror-gap test | 3 | 3 | 4 | 3 | 3 | 4 | 1.0 | leakage half yes (cheap, in T-012a); gap half deferred |
| T-013 Known-answer regulatory reproductions | 3 | 5 | 5 | 2 | 1 | 1 | 37.5 | yes (public, M1) |
| T-014 Abandonment-docket hindcast | 3 | 2 | 3 | 3 | 4 | 2 | 0.75 | no (deferred) |

---

## 4. Evidence pack (refuter-first)

Each item gives the source anchor, a verbatim excerpt where a source is quoted, and supports[] / refutes[].

**EV-001.** STB URCS page, https://www.stb.gov/reports-data/uniform-rail-costing-system/ (fetched 2026-11-27).
- Verbatim: "general purpose costing system"; Phase I is where the ICC "developed regression coefficients needed to calculate cost variabilities", run only in the original 1980s development; Phase II "calculates system average variable unit costs"; URCS "is statutorily required for making the jurisdictional determination".
- refutes [H-001 as a decision model]: variabilities are 1980s regressions, and costs are system averages, not location- or time-window-specific. supports [H-004: an R-level view is mandatory].

**EV-002.** DR:236. Verbatim: URCS "is therefore useful for regulatory comparability but not evidence that a given train actually incurred the modeled variable cost."
- refutes [H-001]; supports [H-004].

**EV-003.** 49 U.S.C. 10707(d)(1)(A), https://www.law.cornell.edu/uscode/text/49/10707.
- Verbatim: the Board "shall find that the rail carrier … does not have market dominance" if "the rate charged results in a revenue-variable cost percentage … that is less than 180 percent".
- supports [H-004: an exact URCS engine is required for regulatory exposure, whatever the decision cost model]. refutes [any design that drops URCS].

**EV-004.** Worked counterexample, §9.13 GB-2. The arithmetic was checked in scratch.
- A corridor at ρ = 0.846 accepts traffic X under URCS (+$11.0k/day), under a hard-capacity LP (dual = 0) and under own-activity ABC (+$2.0k/day).
- Paired-counterfactual network cost gives −$51.6k/day.
- refutes [H-001, H-002 (hard capacity), H-003]; supports [H-004].

**EV-005.** DR:262. Verbatim: "A siding that appears only 60% utilized may be economically full during its critical four-hour directional peak."
- refutes [H-002 with daily or average capacity rows]; supports [H-004: C3 resources are indexed by direction × time window].

**EV-006.** E063, DR:146–148. Verbatim: "Congestion is nonlinear… rail networks can appear stable until they reach a threshold and then degrade quickly."
- refutes [H-002 with linear costs]; supports [H-004].

**EV-007.** DR:234. Verbatim: "avoidable cost and allocated accounting cost answer different questions."
- supports [H-004: ladder rungs defined as counterfactual deltas]; refutes [H-003 as the sole ladder].

**EV-008.** Mining plan §23.2 and B3 §7.2 (R2:332). `CapitalCandidate{…, cashflows: CashflowEnsemble, …}` is per candidate, and the CapitalProgram sums them.
- With GB-3's super-additive pair (+$24.8M interaction) and a sub-additive sibling-siding pair, this refutes [H-006]. supports [the interaction-graph design, §9.7].

**EV-009.** DR:492. Verbatim: "Extending two sidings may unlock much of the value of continuous double-track at a fraction of cost. The model must simulate actual meet patterns; route miles alone cannot answer it."
- refutes [H-006, H-001]; supports [H-004].

**EV-010.** E061 and DR:46. Verbatim: "A railroad with a 58% OR can be economically worse than one at 62%…"
- OR-trap arithmetic (illustrative): revenue 100, opex 60 (OR 60%). Drop a shipment with revenue 10 and fully avoidable VC 7.5 (its own ratio 75%). OR becomes 52.5/90 = 58.3%; operating income falls from 40 to 37.5.
- refutes [H-007].

**EV-011.** DR:154. Verbatim: "Yard dwell can fall because a railroad moves cars to a nearby staging location."
- supports [paired-KPI and foil design, §9.8].

**EV-012.** R3 §1.14 and E049. FA's "vertex scan went from 4,174 to 40,473 rows between 1,000 and 10,000 entries"; one writer per book.
- refutes [H-008] (A-002). supports [H-009].

**EV-013.** R3 §3.7: `Book::create_memory` and `fa scenario fork|run|diff --certify` exist.
- supports [H-008, partially: an embedded in-process book is possible]. refutes it on posture: the embedded book needs FA's nightly toolchain and pins, against mining's "zero FA crates in Cargo graph" (E014).

**EV-014.** FA spot-check at `86f817fa` (this pass, read-only):
- `registries/units.toml` has no MXN;
- `crates/fa-statements/src/regulatory.rs:29–37` gives `enum RegulatoryForm { Ffiec031, Ffiec041, FrY9C }`;
- `crates/fa-journal/src/external_subledger.rs:38` gives `MAX_EXTERNAL_DETAIL_ROWS: usize = 128`.
- supports [H-009 posting design; MXN as P0].

**EV-015.** FR 2026-00241 (91 FR 945, 2026-01-09), https://www.govinfo.gov/content/pkg/FR-2026-01-09/html/2026-00241.htm.
- Verbatim: Part 1145 "was subsequently vacated after the reviewing court found that the 'practicable and in the public interest' standard in section 11102(c) requires a finding of inadequate service", citing *Grand Trunk Corp. v. STB*, 143 F.4th 741 (7th Cir. 2025). The same notice proposes repealing Part 1144 (EP 788).
- Corroboration: Sidley release of 2025-07 ("exceeded the STB's statutory authority").
- Fits no hypothesis; recorded as AN-001. supports [the regime-register design].

**EV-016.** 49 CFR 1145.2, https://www.law.cornell.edu/cfr/text/49/1145.2 (text still hosted). Definitions:
- OETA reliability: on time = within 24 h; standard ≥ 70% over 12 weeks.
- Transit consistency: > 20% year on year, or > 25% vs any of the prior 3 years, with ≤ 36 h excluded.
- Industry spot and pull: ≥ 85% over 12 weeks; 90% for two years if local frequency was cut.
- Lane = "same commodity from the same origin to the same destination… regardless of route".
- supports [reusing these as KPI definitions, not as law; the `Lane` key, §9.2].

**EV-017.** 49 U.S.C. 10709(c)(1), https://www.law.cornell.edu/uscode/text/49/10709. Verbatim: "transportation under such contract, shall not be subject to this part".
- supports [Contract as a type distinct from Tariff; regulatory engines take an `is_regulated` predicate; contracts are confidential and bilateral].

**EV-018.** 49 U.S.C. 11904, https://www.law.cornell.edu/uscode/text/49/11904. Covered information is the "nature, kind, quantity, destination, consignee, or routing of property tendered", plus §10709 contract contents that could be used to the shipper's detriment.
- supports [use-restriction labels on information, §9.10].

**EV-019.** 49 U.S.C. 11101, https://www.law.cornell.edu/uscode/text/49/11101. Verbatim: "shall provide the transportation or service on reasonable request"; rate changes wait "20 days … after written or electronic notice".
- refutes [any agent action "refuse marginal traffic" in regulated common-carrier service; the OR-trap foil is also illegal in reality]. supports [the action space is price, terms and service, with 20-day notice latency].

**EV-020.** Canada Transportation Act ss. 127 and 127.1, https://laws-lois.justice.gc.ca/eng/acts/C-10.4/page-14.html.
- s. 127(2): origin or destination "within a radius of 30 km of an interchange".
- s. 127.1: the per-car rate is set "no later than December 1 of every year" and may not fall below variable cost.
- R5:332: the 2026 rates are interim (R-2025-197) pending redetermination after 2025 FCA 184.
- page-15: s. 135(1)(a) says that for long-haul interswitching, "for the first 30 km, the rate is to be the interswitching rate".
- supports [a regulated-rate pricing authority; `Interim` status] (AN-002).

**EV-021.** CTA ss. 147, 150 and 151, https://laws-lois.justice.gc.ca/eng/acts/C-10.4/page-18.html.
- Crop year: "August 1 … to July 31".
- s. 150(2): "the company shall pay out the excess amount, and any penalty that may be specified in the regulations".
- s. 151(1): [A/B + ((C − D) × $0.022)] × E × F.
- DR:270, 2024–25: CN MRE C$1.4605bn vs C$1.4546bn actual; CPKC MRE C$1.0643bn vs C$1.0669bn actual.
- supports [MRE as a portfolio constraint with a shadow price (AN-004); the MRE engine lives in the pack because Canon has no var×var (E050)].

**EV-022.** STB EP 661 (2007-01-26) per the STB archived release (search, §11).
- Fuel surcharges computed as a percentage of the base rate are prohibited for regulated traffic.
- "Double-dipping" is prohibited: a fuel surcharge plus an index-based increase that includes fuel.
- supports [`FscProgram.basis` validated against the `is_regulated` predicate].

**EV-023.** E065 and DR:84–92, 160–176: TLC and intermodal break-even.
- GB-1 refute attempt on H-005: for an $80k load the reliability terms (safety stock $39 plus expected disruption $240, about $279) are a small part of a roughly $1,745 premium dominated by dray and terminal cost. The market boundary there is set by cost structure, not by shipper-specific demand parameters. For JIT freight (stockout $50k) the same reliability gain is worth $1,026 per load, and shipper parameters dominate.
- Mixed: supports [H-005 for some segments], refutes [H-005 as a global claim].

**EV-024.** DR:447. Verbatim: the pricing system "must not learn from historical negotiated price alone because that can perpetuate stale segmentation and hidden discrimination."
- supports [guard G-MONEY-6].

**EV-025.** DR:264 and 490; CTA s. 145 "Offer to governments" (page-17 table of contents).
- DR:264 verbatim: "Once a corridor is abandoned and property fragmented, recreating it can be nearly impossible… irreversible abandonment demands a higher hurdle."
- supports [the `BranchLineOption` real-options object, §9.7].

**EV-026.** E068 and E069: public-data products first; defensibility lies in "feedback from real commercial outcomes".
- supports [M1 money deliverables on public data: the URCS, MRE and interswitching reproductions, the tariff and FSC engine, TLC on FAF].

**EV-027.** E084, E092, E093: segment density, train plans and car events are confidential or excluded.
- refutes [calibrating C3 for *real* carriers from public data to better than Estimated]. supports [synthetic-first C3, with real carriers labelled `reality: no-claim` (E046)].

**EV-028.** R4 §3.1, E-8 and E-9. Channels are classed `actor`, `critic-only` or `evaluation-only`: "A read outside it is refused." E-9 is a causality test that perturbs hidden quantities.
- supports [H-010 machinery and PO-GYM-1].

**EV-029.** E050 and R3 §1.12. Canon nodes are only `Literal|Resource|Input|Slot|Add|Sub|Scale`, with "no variable×variable multiplication, no division by an input and no tables".
- supports [group depreciation (rate × balance) and MRE (E × F) computed in the pack and posted as Adjusting summaries with Workpapers].

**EV-030.** DR:188. Verbatim: improving the car cycle from 12 to 10 days "allows the same throughput with 83.3 cars … 16.7 cars … freed".
- supports [contribution per binding-constraint unit, GB-4].

---

## 5. Tests (runnable in the project's first months)

| ID | discriminates_between | Expected signal under each H | Potency check (could it have detected the effect?) | Cost |
|---|---|---|---|---|
| **T-001** Corridor counterexample in code. The analytic ρ/(1−ρ) model, then a single-track DES with sidings | H-001/H-002/H-003 vs H-004 | H-004: sign flip at ρ ≈ 0.85 as in GB-2. H-001/H-002/H-003: no flip | Plant the analytic externality. The DES estimate must recover 41.75 train-h/day ±15% before any comparison counts | 2 agent-days after the event kernel exists; the analytic part is done here |
| **T-002** Synthetic flip-rate study. 200 candidate traffics and 30 candidate projects per world, 20 worlds from `frr-gen`, ρ spread 0.3–0.95 | H-001 vs H-004 (and the Q-001 falsifier) | H-004: value-weighted flip rate ≥ 10%, concentrated at ρ_window > 0.7 and on idle branches. H-001 holds: < 2% | Sealed truth includes planted externalities and planted idle-branch traffic. Recall of planted flips must be ≥ 0.9, or the study is inconclusive | 2–3 agent-weeks plus about 9 core-hours per world (A-003) |
| **T-003** Dual vs paired marginal cost by ρ and increment size | H-002 vs H-004 | H-002 holds: dual within 15% of paired Δ for 1- and 2-train increments. H-004: the dual underestimates by > 2× at ρ > 0.85 for discrete increments (GB-2: $15.5k vs $31.3k per train) | Known-answer queue (M/D/1 corridor) where the exact Δ is computable | 1 agent-week |
| **T-004** CRN effectiveness. Correlation of paired runs' annual system cost | H-004 affordable vs KILL-CRN-1 | ρ_CRN ≥ 0.7: C3 affordable. < 0.3: not | Introduce a known 1% cost perturbation. The paired estimator must detect it at n ≤ 50 if ρ_CRN ≥ 0.7 | 3 agent-days |
| **T-005** Interaction magnitude. Singles, pairs and held-out triples on 10 synthetic corridors | H-006 vs coupled design | H-006 holds: median normalized interaction < 5% and p95 < 15%. Coupled: p95 > 25% (bottleneck shifts, sibling sidings) | Plant one complementary pair (GB-3 type) and one substitute pair per corridor. Both must be recovered | 2 agent-weeks plus about 1 core-day |
| **T-006** TLC mode-choice fit on FAF mode shares by distance band × SCTG group, with a held-out region | H-005 (demand predictability) | Good fit (MAE ≤ 8 pp): demand-induced terms admissible in cards. Poor fit: demand terms flagged uncalibrated, so H-005's "demand dominates VOI" grows | Shuffled-distance negative control must fit worse. Recover synthetic logit parameters from FAF-shaped synthetic data within CI | 1–2 agent-weeks; **public data, month 1** |
| **T-007** KPI foil suite. Defer maintenance; cut locals; drop marginal traffic; capitalize more; lease↔own swap; move cars off terminal limits; store locomotives; raise FSC; cherry-pick OETA lanes; end-of-horizon deferral | H-007 and the KPI designs | Each foil must not raise K-EV under sealed truth. Expected: OR improves for ≥ 5 foils | A known value-creating action (removing a genuinely useless yard job) must raise K-EV, or the suite is blind | 1 agent-week after M2 KPIs exist |
| **T-008** Accounting-policy invariance. Metamorphic relabelling of opex↔capex and lease↔own with equal cash timing | PO-MONEY-2 | DecisionCard rankings identical; KPI price list shows only OR shifts | Deliberately inject a bug that reads book depreciation into the objective. The test must fail | 2 agent-days |
| **T-009** FA certification throughput. One synthetic railroad, 10 years × monthly summaries through `frr-fa-bridge` into a fresh FA book | H-008 vs H-009 | H-008 infeasible: ≥ 20 min per episode at 3,600 posts. H-009: ≥ 20 episodes per week feasible | Time a single-entry baseline to show the harness measures FA, not the bridge | 3 agent-days |
| **T-010** Projection vs FA conformance | H-009 | Trial balances equal to the cent across 20 sampled episodes | Inject a one-cent rounding-law difference. It must be caught | Part of T-009 |
| **T-011** Regime-register audit. Every `RegimeVersion` re-fetched from its primary source | design sanity (AN-001) | At least one stale status per 20 rows found at first audit (Part 1145 already one) | Seed the register with the Part 1145 row as "InForce" (the DR version). The audit must flag it | 2 agent-days, then 1 per quarter |
| **T-012a** Information-leak causality test | PO-GYM-1 | Perturbing firm G's sealed parameters changes firm F's actor observations only through public-mirror channels | A planted leak (G's contract rate in F's observations) must be detected | 2 agent-days |
| **T-012b** Mirror gap (deferred) | H-010 | Gap > 5% | Train both policies with matched compute | 2+ agent-weeks; deferred to the gym milestone |
| **T-013** Known-answer regulatory reproductions: URCS 2024 Phase III on test movements vs the STB program; MRE 2024–25 for CN and CPKC from CTA inputs; 2026 interim interswitching tables | engine correctness | Within $1 or 0.1% (URCS); rounding (MRE, interswitching) | The oracle is the regulator's own published output | 1–2 agent-weeks; **public, M1** |
| **T-014** (deferred) Hindcast of branch-option rankings vs outcomes in STB abandonment and line-sale dockets (E095) | option model plausibility | Sold-to-short-line cases rank sell > abandon | Weak: survivorship and selection in dockets | 2 agent-weeks |

---

## 6. Assumptions

**A-001 (scale_physics): CRN makes C3 affordable.**
```
calculation:
  σ_sys  = 2.0 $M/yr   (illustrative SD of annual system cost across replications, one corridor cluster)
  target SE of Δ = 0.25 $M/yr
  no CRN: σ_Δ = σ·√2 = 2.83 $M/yr → n = (2.83/0.25)² = 128 replications per arm
  CRN ρ=0.7: σ_Δ = σ·√(2(1−0.7)) = 1.55 → n = 38
  CRN ρ=0.9: σ_Δ = 0.894 → n = 13
```
- Risk (HYPOTHESIS): dispatch chaos decorrelates paired runs. A one-train change re-sequences every meet downstream.
- Mitigation (DESIGN): Philox streams keyed by (scenario, entity, stream) (fs-rand, R4 §3.1), so a given train's dwell, failure and weather draws are identical across arms. Dispatch rules are deterministic given state.
- Gate: GATE-CRN-01 (ρ_CRN ≥ 0.7).

**A-002 (scale_physics): FA cannot sit in the training loop.**
```
calculation:
  posts/episode = 10 yr × 12 mo × 30 summary slots = 3,600 posts
  FA per-post cost (target p99 ≤ 2 s at 1e5 entries; mining FA-ACC; current V34 UNPROVEN; grows ~linearly with book size, R3 §1.14)
  at 0.5 s/post → 30 min/episode of accounting alone
  RL needs O(1e4–1e6) episodes → 0.2–57 core-years of FA time
  certification lane: 20 sampled episodes/week × 30 min = 10 core-hours/week (feasible)
```
- Per-shipment posting at Class I scale (7×10⁶ shipments/yr, an illustrative order of magnitude) at 1 s/post = 81 days of a single writer per year. Infeasible. This confirms E014 and G-BULL-5 for rail.

**A-003 (scale_physics): the portfolio-oracle compute budget.**
```
calculation:
  one corridor cluster: 40 trains/day × 365 d × ~200 events/train-run ≈ 2.9e6 events/yr
  pure event kernel ≈ 1 µs/event (no task per entity; E042, E102) → ≈ 3 s per simulated year
  naive: 56 portfolios (base + 10 singles + 45 pairs) × 13 CRN reps × 200 scenarios × 20 yr × 3 s
         = 8.7e6 core-s ≈ 101 core-days  (infeasible)
  year-type decomposition: 15 year-types (5 demand levels × 3 disruption regimes) simulated once each;
         scenario path value = Σ_t δ^t · V(year-type_t)
         56 × 15 × 13 × 3 s = 32,760 core-s ≈ 9.1 core-hours ≈ 15 min on 36 idle cores
  caveat: load was ~200 on 2026-11-27 (MOR constraints) → budget wall-clock as 4–8× slower
```
- HYPOTHESIS: year-type decomposition is valid when inter-year state carry-over (fleet, condition) is captured by state variables at year boundaries. T-005 checks this against full 20-year runs on two clusters.

**A-004 (scale_physics): congestion delay form for the counterexample.**
```
calculation:
  W(λ) = w0 · ρ/(1−ρ), ρ = λ/μ, w0 = 0.25 h, μ = 26 trains/day (illustrative)
  λ=22: ρ=0.846, W=1.375 h, total 30.25 train-h/day
  λ=24: ρ=0.923, W=3.000 h, total 72.00 train-h/day
  Δ = 41.75 train-h/day (own 6.00, external 35.75)
  marginal d(λW)/dλ = w0·ρ(2−ρ)/(1−ρ)²: 10.3 h at λ=22; 42.0 h at λ=24
```
- The M/M/1-shaped curve is a stand-in. Real single-track meet delay is not M/M/1 (HYPOTHESIS). T-001 replaces it with DES.

**A-005: delay cost per train-hour (illustrative).**
```
calculation:
  crew 2 × $150/h = $300; 3 locomotives × $150/h = $450; 100 cars × $2/car-h = $200
  service and retention (missed connections → shipper TLC → share) ≈ $550
  total ≈ $1,500 per train-hour
```

**A-006.** Interaction locality (HYPOTHESIS). Projects whose affected-flow sets have weighted overlap < τ (TARGET τ = 0.05) interact negligibly. GATE-CAP-02 checks this on sampled cross-cluster pairs.

**A-007.** Demand–service equilibrium (HYPOTHESIS). Damped fixed-point iteration (service → TLC → traffic → service) converges within 10 iterations for most capital cases. Non-convergence or multiple equilibria are reported on the card, never hidden (AN-005 watch).

**A-008.** TLC parameters for shippers (load value, carrying rate, z, stockout cost) are private shipper facts. In the gym they are sealed types; in public mode they are elicited priors (Estimated at best).

---

## 7. Anomalies

- **AN-001 (FACT): Part 1145 was vacated (7th Cir., 2025-07-08), yet the DR report (2026-11-25) and this pass's seed question present it as a live mechanism.** No hypothesis explains a source error. The consequences are design-level:
  - regulation must be status-versioned data with primary-source re-verification (T-011, GATE-REG-01);
  - the US reciprocal-switching regime is in flux. Part 1144 is under a repeal NPRM (EP 788). Reciprocal switching would be adjudicated case by case under 49 U.S.C. 11102(c), which after *Grand Trunk* needs an inadequate-service finding.

  This must be modelled as a `RegimePath` scenario, not a fixed rule.
- **AN-002 (FACT): Canadian 2026 interswitching rates are interim** (R-2025-197), pending redetermination after 2025 FCA 184 (R5:332). A regulated price can be provisional and later revised retroactively in principle (OPEN on retroactivity). `RegimeStatus::Interim` is required.
- **AN-003 (FACT): URCS variabilities come from a one-time 1980s regression** (EV-001), yet remain statutorily binding for jurisdiction (EV-003). The regulatory artifact and economic truth are permanently decoupled. This is why R must never be summed into decisions, and why a reconciliation bridge (URCS vs C3) is a reported artifact.
- **AN-004 (FACT, interpretation HYPOTHESIS): both Canadian carriers landed within 0.6% of their 2024–25 MRE.** CN was 0.4% under; CPKC was 0.24% over and therefore owes the excess plus any regulatory penalty (DR:270, CTA s. 150(2)).
  - A per-movement TLC pricing model predicts no such clustering.
  - The proximity suggests the cap binds as a portfolio constraint that carriers steer toward. The design consequence is that MRE is a constraint with a shadow price in pricing, not an after-the-fact accrual only.
  - OPEN: check five or more crop years of CTA determinations for the same clustering.
- **AN-005 (HYPOTHESIS, watch): reliability is under-priced.** Shippers' valuation of reliability can exceed its production cost (E065, GB-1). Yet North American carload pricing rarely sells explicit reliability tiers [DK/U].
  - Candidate explanation: carriers cannot credibly commit on a stochastic network, and penalty clauses would expose them to correlated tail payouts.
  - Gym consequence: make service-level contracts an action (`Contract.service_terms`) and watch whether agents find them profitable. If they find them very profitable, either the model is missing a cost or the industry is leaving money on the table. Either finding is valuable.

---

## 8. Adjudication

| H | State | Basis |
|---|---|---|
| H-001 URCS as decision cost | **refuted** as a decision model; **retained** as the R-level regulatory view | refuted_by: EV-001, EV-002, EV-004, AN-003. supported_by (as R-level): EV-003 |
| H-002 LP duals as decision cost | **refuted** as the sole model; **superseded** by H-004 (S-level internal price and candidate generator; decision-valid only on C3-fitted curves within the validity range) | refuted_by: EV-004, EV-005, EV-006, GB-2 marginal-vs-discrete arithmetic |
| H-003 Sim ABC | **refuted** as a decision model; **superseded** (it becomes rung C2 of the ladder) | refuted_by: EV-004 (externality misattribution), EV-007 |
| H-004 Decision-indexed hierarchy + C3 | **confirmed-provisional** | supported_by: EV-001–EV-009, GB-2, GB-3. Open kills: KILL-COST-1 (T-002), KILL-CRN-1 (T-004) |
| H-005 Demand dominance | **active, level-split** (settled per decision by VOI; not a global rule) | supported_by: EV-023 (segment-dependent). refuted_by (global form): GB-2, where the cost-model error ($51.6k/day) exceeds any plausible demand error for that decision |
| H-006 Additive CapitalProgram | **refuted** | refuted_by: EV-008, EV-009, GB-3. Revival only via KILL-CAP-1 (T-005 shows small interactions) |
| H-007 OR objective | **refuted** | refuted_by: EV-010, EV-019 |
| H-008 FA in training loop | **refuted** | refuted_by: EV-012, A-002, EV-013 (posture) |
| H-009 Projection + certification lane | **confirmed-provisional** | supported_by: EV-012, EV-014, A-002. Risk: "a second GL" (§10). Pending T-009 and T-010 |
| H-010 Disclosure mirror | **deferred** (test T-012b); **design adopted** | Retrofitting information partitions means changing the observation schema, which is "expensive to reverse" (MOR Changeability). EV-027 and EV-028 support adopting it now |

---

## 9. Verdict for the plan (DESIGN unless labelled)

### 9.1 Layer architecture, crates and codenames (provisional)

DESIGN. These are mining-style subsystem codenames. Crate names use the `frr-` prefix.

| Codename | Crates | Owns | Never owns |
|---|---|---|---|
| **Manifest** (commercial model) | `frr-money`, `frr-commercial`, `frr-demand` | Parties and roles, Shipment/Leg/Lane, Tariff/Contract/FSC/Demurrage/Division engines, the shipper-choice (TLC) model | Balances; GAAP judgments |
| **Ladder** (costing) | `frr-cost` | CostDriverCards, the cost-level hierarchy, the URCS engine (R), the contribution ladder | Decisions |
| **Interlocking** (value and capital) | `frr-value`, `frr-capital`, `frr-decide` | Paired-counterfactual estimator, meta-models, value decomposition, interaction graph, portfolio oracle, NetworkCapitalProgram, branch options, DecisionCards (lifting the `fmine-decide` pattern over `franken_decision`, `fs-voi` and `fs-robust`; R2 §6, R1:113) | Authorization (no field exists) |
| **Tariff Bureau** (regulation) | `frr-reg` (core plus `us`, `ca`, `mx` modules) | RegimeVersion register, regulatory engines, regime paths | Kernel branching on jurisdiction |
| **Scoreboard** (KPIs) | `frr-kpi` | KPI definitions, the foil suite, the KPI price list, Goodhart monitors | Rewards that read book depreciation |
| **Clearing** (books) | `frr-acct` (projection plus pack data), `frr-fa-bridge` | Non-authoritative projection, FA pack data (chart, Canon rules, statements), the subprocess bridge and outbox | Any authoritative balance; any FA crate in the Cargo graph |
| **Mirror** (disclosure) | `frr-disclose` | Public-dataset analogs generated from sealed truth; access classes and use labels | Real confidential data (E093) |

**Five-layer mapping.**
- Manifest and Ladder are the Commercial layer.
- Shipment and Leg straddle Traffic and Commercial. Commercial objects reference Traffic objects by ID and never copy them.
- Tariff Bureau reads the Rights layer (concessions, trackage rights) and writes only determinations.
- Interlocking calls the Service and Physical simulators as oracles.

### 9.2 Money model (Rust-ish sketch)

```rust
// ---- exact money at the boundary; FA computes balances (mining fmine-units pattern, R2 §7) ----
pub struct Money { ccy: Ccy /* USD | CAD | MXN */, minor: i128 }   // no float on any authority path (PO-MONEY-7)
pub struct MoneyRate<D: Driver> { amount: Money, per: D }          // e.g. $/car-hour, $/GTM
pub enum Basis { Nominal, Real { deflator: IndexSeriesRef, base: Period } } // a ratio never mixes bases (G-MONEY-3)

// ---- parties and roles: the contracting customer is not necessarily the cargo owner (DR:78) ----
pub enum PartyKind { Shipper, Consignee, Payer, Imc, OceanCarrier, Carrier, CarOwner, Lessor, Broker, Government, Regulator }
pub struct CommercialRoles {
    cargo_owner: PartyId, contracting_party: PartyId, payer: PartyId, rate_negotiator: PartyId,
    equipment_owner: PartyId, routing_decider: PartyId, receiving_facility: FacilityId,
}

// ---- one economic movement; never double-counted across carriers (DR:102) ----
pub struct Shipment {
    id: ShipmentId, waybill: WaybillRef, roles: CommercialRoles,
    origin: FacilityId, destination: FacilityId, commodity: Stcc7, units: Vec<UnitRef /* car | container */>,
    tons: Qty<ShortTon>, equipment: EquipmentClass, ownership: CarOwnership /* RrOwned | Private | Leased | Pool */,
    authority: PricingAuthority, legs: Vec<Leg>,                 // Σ leg revenue == through revenue (PO-MONEY-1)
    commitment: Option<ServiceCommitment /* oeta, window */>,
    access: AccessClass, colour: Colour, evidence: EvidenceSummary,
}
pub struct Leg { carrier: CarrierId, from: NodeId, to: NodeId, right: RightRef, division: DivisionRule, settlement: SettlementPath }
pub enum SettlementPath { SeparatelyQuoted /* each carrier bills its own segment ("Rule 11", DK/U) */, JointThroughRate { clearing: ClearingRef } }
pub enum DivisionRule { MileageProrate { weights: ProrateTable }, FixedPerUnit(Money), Agreement(ContractRef), Regulated(DeterminationRef) }

// ---- aggregation keys ----
pub struct Lane { origin: ZoneOrFacility, destination: ZoneOrFacility, commodity: CommodityGroup,
                  equipment: EquipmentClass, service: ServiceType /* Unit | Manifest | Intermodal | Auto */ }  // route-independent (EV-016)
pub struct Corridor { id: CorridorId, segments: Vec<SegmentId>, terminals: Vec<TerminalId> }

// ---- pricing authority: public tariff vs confidential contract vs regulated rate ----
pub enum PricingAuthority { Tariff(TariffItemRef), Contract(ContractRef), Quote(QuoteRef), Regulated(DeterminationRef /* CTA interswitching */) }
pub struct Tariff { id: TariffId, issuer: CarrierId, source: SourceVersion /* public */, items: Vec<TariffItem>,
                    rules: Vec<TariffRule>, valid: ValidTime, notice: NoticeRule /* 20-day, 49 USC 11101(c) */ }
pub struct TariffItem { scope: LaneScope, base: RateBasis /* PerCar | PerTon | PerUnit | MileageScale(Table) */,
                        minimums: Minimums, accessorials: Vec<AccessorialRef>, fsc: FscProgramRef, escalator: Option<IndexEscalator> }
pub struct FscProgram { index: IndexSeriesRef /* e.g. EIA weekly on-highway diesel */, lag: Weeks, strike: Money, step: Money,
                        basis: FscBasis /* PerMile | PerUnit | PctOfLinehaul */ }   // PctOfLinehaul refused on regulated traffic (EP 661; G-MONEY-5)
pub struct DemurrageRule { free_time: Duration, placement: Placement /* Actual | Constructive */, ladder: Vec<(DayRange, Money)>,
                           credits: Option<CreditDebit>, billing: RegimeRef /* 49 CFR 1333, status OPEN */ }
pub struct Contract {                                                // 49 USC 10709: not subject to Part A rate regulation (EV-017)
    id: ContractRef, parties: Vec<PartyId>, term: ValidTime, lanes: Vec<ContractLane>,
    volume: Option<VolumeCommitment { min: Qty<Unit>, period: Period, shortfall: ShortfallRule }>,
    tiers: Vec<IncentiveTier>, escalator: Option<IndexEscalator /* RCAF, PPI */>, fsc: FscProgramRef,
    service_terms: Option<ServiceLevel { window: Duration, penalty: PenaltyRule }>,   // AN-005 action
    access: AccessClass::Bilateral, use_labels: Vec<UseLabel /* 11904 */>,
}
```

### 9.3 Demand and shipper choice (E065)

DESIGN.
- **Choice set.** Each `ShipperSite` × product × destination has a choice set of `AlternativeChain`s:
  - feasible rail chains built from the Rights layer (carrier, gateway, switching, transload);
  - truck, barge, pipeline where relevant;
  - "relocate or do not ship" as the outside option (DR:202).
- **Systematic utility = −TLC**, where TLC = linehaul price + dray + lifts + storage + equipment + insurance + damage + pipeline inventory + safety stock + expected disruption (E065).
  - Reliability enters through σ_transit and P(late beyond buffer), both outputs of the simulator.
  - Shipper-private parameters (load value, carrying rate, z, stockout cost, switching cost, contract lock-in) are sealed types (A-008).
- **Choice model.** Nested logit, with nests for rail vs non-rail and carrier within rail. It is calibrated on FAF mode shares by distance band × commodity (T-006) and on PUWS lane distributions. Contracts impose inertia: a shipper re-chooses only at renewal, or on breach of service terms.
- **Market boundary.** GB-1's break-even distance d* is the analytic slice that the logit generalizes.
- **Equilibrium.** Capital and service-plan cards iterate service → TLC → traffic → service with damping, and report `EquilibriumStatus { Converged{iters}, Oscillating, MultipleFixedPoints }` (A-007).
- **Guards.**
  - The pricing model must not train on historical negotiated prices alone (DR:447; G-MONEY-6).
  - Competitor prices are estimated from public tariffs and the mirror, never read from another firm's channel (§9.10).

### 9.4 Pricing and contract engines

DESIGN. Deterministic engines with LLM-assisted extraction only (DR:439: "a deterministic engine should perform the money calculation").
- **Tariff and FSC engine.**
  - Inputs: published tariffs (public, E067 #7), the index series and the shipment.
  - Outputs: an itemized charge with every rule application cited.
  - The first public product: short-line 2026 tariffs (DR:98) and STB/USDA fuel-surcharge series (R5:199, 295).
- **Demurrage engine.**
  - Inputs: tariff rules and car events. In the gym these are kernel events; in reality they are design-partner data only (E093 excludes portal scraping).
  - Output: an invoice with every constructive-placement day justified.
  - Gym task family: **demurrage and billing audit** with planted leakage (E067 #2).
- **Interline division engine.** It computes the division per leg and checks Σ divisions = through rate (PO-MONEY-1). It emits a settlement digest that both carriers' books must agree on (§9.11).
- **Contract engine.** Volume tiers, shortfall penalties, escalators and service-term penalties, evaluated over simulated months. ASC 606 variable-consideration estimates go to FA as Workpapers (pack part 7).

### 9.5 Cost-model hierarchy (when each level is valid)

| Level | What it computes | Valid for | Invalid for | Colour cap |
|---|---|---|---|---|
| **C0** FA certified actual | What was spent (book of record) | Reporting, variance, calibrating C1 | Any forward decision (sunk) | Verified (real); Validated (gym certification lane) |
| **C1** CostDriverCard | $ per driver unit by avoidability horizon {Immediate, Quarter, Year, LongRun}, with fixed share | Inputs to C2–C4. In public mode, derived from R-1 and URCS (Estimated) | Direct use as "the cost" of a shipment | Weakest source |
| **C2** own activity | The shipment's own simulated activity × C1 | Ladder rung 1; uncongested resources (all touched ρ_window ≤ 0.5) | Anything touching ρ_window > 0.7 (G-MONEY-1) | ≤ simulator calibration colour |
| **C3** network marginal | Paired-counterfactual Δ total system cost with CRN (`PairedCrn{reps}`); or a convex `MarginalCostSurface` per resource (segment × direction × window, terminal × shift, fleet pool, crew pool), fitted from paired runs (`MetaModel{trust_region}`) | Accept/reject, price floors, service-plan changes, capital, abandonment | Outside the trust region (refuse and fall back to PairedCrn) | ≤ simulator calibration colour; real carriers ≤ Estimated (EV-027) |
| **C4** long-run incremental | C3 plus capacity capital needed to hold the service standard as volume grows; replacement-cost basis | Multi-year contracts, franchise valuation, network-growth pricing | Short-run spot decisions | ≤ capital-model colour |
| **R** URCS Phase III | Regulatory variable cost; R/VC | Jurisdictional threshold (180%, EV-003), rate-case screening, abandonment cost per STB rules | Any decision sum (G-MONEY-2) | Verified as a reproduction of the regulator's model; says nothing about truth |
| **S** LP/MIP duals | Shadow prices inside optimization (with validity ranges) | Candidate generation; prices inside the service-design optimizer | Decisions unless the curves are C3-fitted and the change lies within the validity range | ≤ the C3 surface colour |

DESIGN rules.
- `CostModelLevel` is a field on every cost number, and guards check it.
- Every DecisionCard that touches a congested resource shows a **URCS-vs-C3 reconciliation line**: URCS VC, C2, the externality and C3, each with its basis. The regulatory view is therefore visible and never added in.

### 9.6 Contribution ladder (E066), as nested counterfactuals

```rust
pub struct ContributionLadder<S: Scope /* Shipment | Lane | Corridor | Line | Network */> {
    scope: S, period: Period, basis: Basis,
    revenue: RevenueBreakdown { base: Money, fsc: Money, accessorial: Money, demurrage: Money, incentives_contra: Money },
    own_variable: Rung,                 // C2
    congestion_externality: Rung,       // C3 − C2 (signed; can be negative where density lowers others' cost)
    avoidable_local: Rung,              // Δcost of counterfactual "drop S" at S's level (locals, yard job, branch MoW)
    jointness_residual: Money,          // Σ children's rungs − parent's rung; reported, never allocated away
    allocated_overhead: ReportingOnly<Money>,   // never decision-relevant (type prevents use in frr-decide)
    capital_charge: Rung,               // WACC × capital on a declared basis (ReplacementCost | Book | RegulatoryNib)
    economic_profit: Money,
    per_binding_unit: Vec<(ResourceRef, MoneyRate<ResourceUnit>)>,   // per car-day, per slot-hour, per crew-start
    urcs_view: Option<UrcsView { vc: Money, r_vc: Ratio }>,          // side view, R-level
    colour: Colour, evidence: EvidenceSummary,
}
pub struct Rung { amount: Money, level: CostModelLevel, counterfactual: CounterfactualSpec, se: Option<Money> }
```

- **Each rung is a declared counterfactual** (drop the shipment, the lane, the corridor service, the line). Rungs are therefore *not additive* across children, and `jointness_residual` makes the economies of density explicit instead of hiding them in an allocation.
- **Contribution per binding unit** ranks traffic when a resource binds. For a single binding resource it is GB-4. With several binding resources, use LP duals on C3-fitted curves: contribution − Σ dual × usage.
- **"Car-day" counts every day the car cannot earn other revenue, wherever it is.** Moving cars off terminal limits does not shorten it (DR:154 foil).

### 9.7 Decision objects: what transfers from mining and what changes

| Mining object (R2 §6; plan §22–23) | Transfers? | Change for a network business |
|---|---|---|
| `DecisionCard` (do-nothing alternative, VOI, flips, weakest colour, no authorization field, registered forecasts) | **Yes, as is** | Add `value_decomp: ValueDecomp`, `fidelity: FidelityTier`, `equilibrium: EquilibriumStatus`, `regime_branches: Vec<RegimeBranch>`, `cost_levels_used`, `interaction_cluster` |
| `CapitalCandidate{cashflows: CashflowEnsemble}` | **No** (H-006 refuted) | The candidate holds scope, cost ensemble, stages, exclusions and precedences, and an AACE estimate class. **Value lives in a `PortfolioValueOracle` over sets**, not in the candidate |
| `CapitalProgram` (two-stage stochastic, CVaR, KPI shadow prices) | **Yes, over cluster portfolios** | `NetworkCapitalProgram`: binaries choose one portfolio per cluster (or none), plus cross-cluster budget, liquidity, CVaR and precedence. Additive only *across* clusters (GATE-CAP-02) |
| `ScenarioIndex{market, inflation, country, geology, execution, climate}` | **Yes, re-keyed** | `{demand: DemandPathId (commodity × region), fuel: FuelPathId, modal: ModalCostPathId (truck cost incl. autonomy branch, DR:282), rates: RatePathId, inflation, regime: RegimePathId (access rules, UP–NS outcome E062, MRE parameters, Mexican trackage-rights actions), disruption: DisruptionPathId (per-corridor outage and weather), execution, competitor: CompetitorDrawId, labor: LaborPathId}` |
| "Sustaining capex is risk reduction, not an NPV project" | **Yes, extended** | The renewal value is Δhazard × **network consequence (C3 of the slow order or outage)**, not the segment-local repair cost (DR:278) |
| KPI price list; M-HELM-8 Goodhart alarm (> 5% of E[NAV]) | **Yes** | KPIs: OR, OR targets, train-length or PSR targets, dwell targets (§9.8). Safety is hard and never priced |
| Reference-class priors for overrun and slip | **Yes** | Rail and civil reference classes (OPEN: source; FRA/CRISI BCAs, R5:329, are candidates) |
| Country regime Markov chain | **Yes, generalized** | Jurisdiction regime paths (US access rules, CTA rates, Mexican concession actions) |

**Capital-decision procedure (DESIGN).**
1. **Generate candidates** from:
   - delay attribution in the simulator (which resource caused the delay, by window);
   - S-level duals on C3-fitted surfaces;
   - engineering condition, for renewal and hazard;
   - commercial prospects (spurs, transloads; E067 #3);
   - mandates (PTC, crossings; hard constraints).

   Type each candidate as Renewal | SafetyRegulatory | Productivity | Resilience | Growth | Technology | RollingStock | Disposal (DR:244–252).
2. **Build the interaction graph.** Edge weight = volume-weighted overlap of the flow sets the candidates affect, plus shared resources within the delay-propagation radius. Threshold at τ (A-006) and form clusters (target ≤ 10 candidates; split larger ones by mutual exclusion and precedence).
3. **Evaluate each cluster with a portfolio oracle**: V(S, ω) by paired simulation with CRN, using year-type decomposition (A-003).
   - Evaluate singles and pairs, fit a pairwise-interaction surrogate, and test it on held-out triples (GATE-CAP-01).
   - Evaluate the top-M portfolios directly.
   - Output `ValueDecomp { direct, spillover_pos, spillover_neg, demand_induced, resilience_tail, competitor_response, regulatory, equilibrium }`, which sums exactly to the total (PO-VAL-2).
4. **Select** with a two-stage stochastic MIP across clusters. Constraints: budget by year, liquidity floor, CVaR_α, stage-gate recourse, KPI soft constraints with shadow prices.
   - Scale is small by construction (≤ 200 binaries), within `fsci-opt` MILP reach (E043). A greedy-plus-Lagrangian fallback reports its gap.
5. **Robustness**: 200-bootstrap selection frequency (< 0.8 is flagged "fragile"), regret, and DRO over contested regime and demand weights (mining §22.5).
6. **VOI of studies** (mining §22.4 estimator). Information options are a capacity study with partner data, engineering estimate upgrades (AACE class 5→3), geotechnical work, customer commitments (letters of intent) and traffic counts.
   - "VOI is zero when no outcome of the test can flip the decision."
   - Worked example (illustrative, from GB-3). Prior P(terminal T congested) = 0.5.
     - E[S1 alone] = 0.5×5.11 + 0.5×29.88 = $17.5M; E[S1+L1] = $26.4M (the same in both states); so choose the pair.
     - With perfect information: congested → pair ($26.4M); not congested → S1 alone ($29.9M). E = $28.1M.
     - EVPI = $1.75M against a $0.4M study, so buy the study first.
7. **Emit a DecisionCard.** `execution_authorized` is hard-wired false. Sign-offs: chief engineer, CFO, board. Every effect (AFE release, construction contract) is an EFFECT draft (E011).

**Real options: branch lines (E063, DR:264, 490).** DESIGN:

```rust
pub struct BranchLineOption {
    line: LineId,
    actions: [Retain, Rightsize /* downgrade class, lower MoW */, SellToShortLine, LeaseOut, Railbank /* US; DK/U */, Discontinue /* CA s.143–146 */, Abandon],
    irreversible: ActionSet,          // Abandon (corridor fragmentation, DR:264); others partly reversible
    valuation: LsmResult { static_npv: Money, option_value: Money /* shown separately; no option-value laundering */,
                           prospect_option: Money /* industrial-arrival process */ },
}
```

Worked example (illustrative; 30 years, 8%, annuity factor 11.258). A branch carries 2,000 cars/yr. Through contribution is $1,400/car, of which $300/car is internally "attributed to the branch". Branch avoidable cost is $1.4M/yr. A $6M bridge renewal falls in year 3 (PV $4.76M).

| Alternative | Class I annual cash | PV | Notes |
|---|---|---|---|
| Static "branch-only" DCF (the common mistake) | 0.6 − 1.4 = −0.8 | **−$13.8M** → "abandon" | Ignores feeder value |
| Retain and operate | 2.8 − 1.4 = 1.4 | $15.8M − $4.8M = **$11.0M** | Keeps the prospect option |
| Abandon | 30% transload retention × 2.2 = 0.66 | $7.4M + $2.0M salvage = **$9.4M** | Irreversible; kills the prospect option |
| Sell to a short line ($500/car division; 95% retention) | 0.95 × 2,000 × $900 = 1.71 | $19.25M + $0.4M price = **$19.7M** | Bridge transfers to the buyer (50% grant-funded in this example). Buyer's value ≈ +$0.4M, so the price is feasible |

- The prospect option (10%/yr arrival of 1,500 cars/yr at $1,400/car) is worth **≈ $12.0M** under Retain or Sell and $0 under Abandon.
- **The static view picks the worst alternative.** Network-aware valuation with the full action set picks the sale, as DR:194 predicts ("A Class I and a short line can rationally value the same branch differently").

**Maintenance: capex vs opex (DESIGN).**
- Accounting classification is a pack policy (units of property → capitalize; spot work → expense; part 9).
- Decisions are made on cash timing, hazard and network consequence, and are **invariant to classification** (PO-MONEY-2).
- The classification's only effect is on reported KPIs, which the KPI price list exposes ("capitalizing the surfacing program lowers reported OR by x pp and changes E[value] by $0").

**Replacement cost (DESIGN).** `AssetValuationBasis` is one of:
- `HistoricalBook` (FA);
- `RegulatoryNib` (STB revenue-adequacy investment base; DK/U on method);
- `ReplacementMea { civil, land, permitting, network_maturation }` (DR:56, four layers);
- `EconomicValue`.

Guard G-MONEY-3 refuses any ratio that mixes bases. The economic-profit KPI uses `ReplacementMea`. Abandonment hurdles use replacement cost as the irreversibility measure.

### 9.8 KPIs resistant to gaming

| KPI | Definition (DESIGN) | Role | Paired guard metric (what the gaming action degrades) |
|---|---|---|---|
| **K-EV** economic value | Σ δ^t FCF_t over the horizon + δ^T[−PV(maintenance debt_T) + franchise value_T]. FCF from sealed-truth cash; franchise value from retention in the demand model | **Objective and gym reward** (rates integrated over simulated time, E046) | Terminal valuation blocks end-of-horizon deferral (PO-VAL-3) |
| K-EP economic profit | NOPAT − WACC × replacement-cost capital | Board KPI | Maintenance debt |
| K-OR reported OR | OpEx/Revenue (GAAP basis) | Reported; soft constraint with shadow price | Maintenance debt, retained share, service |
| K-ORx OR ex-fuel and ex-gains | (OpEx − fuel)/(Revenue − FSC revenue), excluding property gains | Reported (DR:100: separate fuel) | — |
| K-ORc condition-adjusted OR | (OpEx + annualized Δ maintenance debt)/Revenue ex-FSC | Reported | — |
| K-OTD lane service | P(delivered within 24 h of OETA), per lane, over 12 weeks (borrowed from the vacated §1145.2(a) definition, now a KPI only) | Service KPI | Traffic dropped from the denominator (cherry-pick foil) |
| K-ISP local service | Spot-and-pull success in window (§1145.2(e) definition) | Service KPI | Local frequency cuts (90% rule mirror) |
| K-CYC car cycle | Load-to-load days, counting every day the car is unavailable regardless of location | Asset KPI | Dwell moved off terminal limits |
| K-CPU contribution per binding unit | Contribution per car-day, per slot-hour, per crew-start (GB-4) | Commercial ranking | — |
| K-RQ revenue quality | LMDI decomposition into price, mix, volume and fuel (mining PO-PUSH-10 pattern) | Reported | FSC inflation |
| K-FR franchise | Retained share of the TLC-feasible market; captive share (R/VC > 180%) as regulatory exposure | Strategy KPI | Pricing that harvests captives |

DESIGN rules.
- **KPI price list** (mining §23.6): for example, "holding OR ≤ 60% in 2028 costs $Y of E[K-EV]". M-KPI-1 (the Goodhart alarm) fires when a shadow price exceeds 5% of programme E[K-EV].
- **Safety and the common-carrier obligation (EV-019) are hard constraints, never priced.**
- **Foil suite** (T-007; GATE-KPI-01). No registered foil may raise K-EV under sealed truth by more than 2 SE. Every new KPI ships with at least one foil.
- **Honest accounting in the gym.** Agents see their own firm's *projected statements* (actor class), never the sealed cost parameters (evaluation-only). They must infer unit costs from their books, as managers do.

### 9.9 Regulatory module boundaries ("Tariff Bureau")

```rust
pub struct RegimeVersion {
    id: RegimeId, jurisdiction: Jurisdiction /* US | CA | MX */, instrument: Instrument /* statute | rule | determination | docket */,
    provision: String, status: RegimeStatus, valid: ValidTime,
    sources: Vec<SourceRef { url: Url, retrieved: Date, digest: Blake3 }>, verified_on: Date,   // ≤ 90 days before any citing card (PO-REG-1)
}
pub enum RegimeStatus { InForce, Interim { pending: DocketRef }, Proposed { docket: DocketRef, comments_close: Date },
                        Vacated { court: String, date: Date, cite: String }, Expired { date: Date }, Repealed { date: Date } }
pub trait RegulatoryEngine { type In; type Out; fn determine(&self, regime: &RegimeVersion, input: &Self::In) -> Determination<Self::Out>; }
```

**Boundary rules.**
- Engines are pure functions of (regime, typed input). Kernel code never branches on jurisdiction.
- The gym uses regimes as rules of the game: a "petition for switching" action exists only if a regime with status `InForce` grants it.
- Planning uses `RegimePath` scenario branches with elicited, docket-informed priors (colour Estimated).
- The FA pack consumes determinations (MRE accruals, interswitching revenue).

| Module | Contents (status as verified 2026-11-27) |
|---|---|
| `us` | URCS Phase II/III reproduction (EV-001; T-013). Market-dominance quantitative threshold R/VC < 180% (EV-003). Rate methodologies (SAC, simplified, FORR: OPEN, screening only). Revenue adequacy (annual ROI vs COC; DK/U). Common carriage and the 20-day notice (EV-019). Contract exemption (EV-017). Shipper-information protection (EV-018). **Reciprocal switching: Part 1145 `Vacated{7th Cir., 2025-07-08}`; Part 1144 `Proposed{EP 788 repeal}`; the statutory 11102(c) path needs an inadequate-service finding** (EV-015). FSC rules (EP 661, EV-022). Demurrage (Part 1333: OPEN). Abandonment (10903; OFA 10904; railbanking: DK/U). UP–NS (FD 36873) as a regime path (E062) |
| `ca` | Interswitching within 30 km, per-car rate set annually, ≥ VC (EV-020); 2026 `Interim`. Long-haul interswitching (ss. 129–136; first 30 km at the interswitching rate). MRE (ss. 147–151 formula, crop year, excess plus penalty; EV-021). Discontinuance (ss. 143–146, s. 145 offer to governments). Level-of-service and final-offer arbitration (DK/U) |
| `mx` | Concessions and assignments as Rights objects (E070, E071). Trackage rights: title-contained, agreed, or imposed after a competition determination (DR:54; Ley Reglamentaria amended 2025-07-16). The February 2026 preliminary competition action stays `Proposed`-like, "not a final nationwide access order" (DR:274). Passenger use of freight corridors (DR:214). Concession duty and PTU rates (OPEN, R3 §3.8). Tariff registration with ATTRAPI (DK/U) |

### 9.10 Confidential commercial facts and the gym's private-information model

| Fact | Real-world status | Gym access class | Public-mode treatment (real carriers) |
|---|---|---|---|
| Contract rates and terms | Confidential, bilateral (10709) | `Bilateral(shipper, carrier)` | Distribution inferred from PUWS revenue/ton-mile by lane class; label `inferred-not-disclosed` |
| Interline divisions | Confidential (DR:98) | `Bilateral(carriers)` | Mileage-prorate prior |
| Shipper volumes, routing, consignees | Protected (11904) | `Firm(carrier)` + `UseLabel::NoCompetitorSolicitation`; interline-learned data `UseLabel::InterlineOnly` | Not modelled at shipper level for real carriers |
| Segment density, train plans, car events | Confidential or excluded (E084, E092, E093) | `Firm` (own); `EvaluationOnly` (truth) | Estimated from Form 55, NEI and EIS documents (E085, E095) with bands |
| Own cost parameters | Internal | `EvaluationOnly` (truth); actor sees its own projected statements | R-1 and URCS-derived C1 (Estimated) |
| Tariffs, FSC programs, demurrage tariffs | Public | `Public` | Real published documents |
| R-1, URCS, PUWS (masked), FCS, EP 724, Form 55, CTA determinations, ATTRAPI monthly | Public | `Public` via `frr-disclose` mirror | Real public data (R5) |
| Confidential waybill sample | Regulator-only (49 CFR 1244; excluded, E093) | `Regulator(US)` (the gym's regulator agent may use the synthetic one) | Never used |

DESIGN.
- **Sealed types.** At reset, each other firm's private parameters (cost rates, contract book, reservation prices, capacity plans, strategy family for scripted rivals) are drawn from versioned `TypePrior` cards. A firm's actor never reads another firm's channel (refusal, E-8).
- **Disclosure mirror.** `frr-disclose` generates PUWS-, R-1-, EP 724-, Form 55-, FCS- and tariff-analogs from sealed truth, applying the real aggregation, masking, sampling and lag rules.
  - The gym's regulator computes URCS from the mirrored R-1 exactly as the STB does, so in-gym rate cases use the real regulatory artifact.
  - The public-data pipelines (R5) are tested end to end against synthetic truth.
- **Value of private data.** The policy value with `Firm`-class partner data minus the value with mirror-only data is the VOI of a design partner (U05). The project can price that before one exists.
- **No collusion channel.** There is one principal per firm and no cross-firm side channel. A "colluding pair" foil tests the market-competitiveness metrics. Real deployments must never feed a competitor's confidential data to a pricing agent (antitrust exposure; DK).
- PO-GYM-1 / T-012a: the causality perturbation test (E-9).

### 9.11 FA integration ("Clearing")

**Doctrine (refined, not reversed).**
1. FA is the only book of record for real entities and for any published gym claim about accounting quantities.
2. Decision economics (Manifest, Ladder, Interlocking) never post to FA and never read FA allocations as decision costs. FA certified actuals flow *into* `frr` only as evidence that calibrates C1 driver rates and for variance analysis.
3. In the gym, `frr-acct-proj` is a pure fold from (cash events, accrual events, policy objects) to statement lines. It persists no balance, enforces no period law and is never cited as authority. Sampled episodes are replayed into fresh FA books through the bridge, and PO-FA-1 requires trial balances equal to the cent.
   - Risk acknowledged: this is close to "a second GL" (§10). The mitigation is a hard size and feature ceiling (no posting API, no corrections, no periods) and the conformance oracle.
4. **Posting granularity.** One entry per (book, month, slot kind, USOA function × object account family), with ≤ 128 detail rows (EV-014) by region (subdivision or terminal), party (partner carrier or car owner) or AFE.
   - Shipment-, car- and train-level posting is prohibited (G-RAIL-FA-1; A-002).
   - Lane, corridor and shipment economics stay in `frr`. **This is why Custom dimensions fall from P0 to P2 for rail**: USOA function × object is encoded as chart leaves, as the USOA itself does (R3 §3.2).
5. **Bridge.** `frr-fa-bridge` is a subprocess to `fa --json` plus a signed intent outbox, with zero FA crates in the Cargo graph (E014). It reuses mining's posting-slot automaton (Planned → Prepared → Imported → Reviewed → Planned@FA → Committed, with Refused, Replan, Indeterminate and Drift side paths) and the evidence triple.
   - Idempotency key grammar: `frr1:<book>:<slot_kind>:<entity>:<family>:<period>:g<gen>`.
   - Interline settlement across *two firms' books*: `frr` checks that both settlement digests are equal before posting both sides with a shared settlement ID, because FA lacks commit-time cross-book pairing (`fa-76hy`).
   - Neither `fmine-fa-bridge` nor `frr-fa-bridge` exists (E016). Build `frr-fa-bridge` so that mining can lift it (one shared envelope schema as data, not a shared crate).
6. **Book topology.** One book per (legal-entity functional-currency group × basis). A management-basis book carries Memo and Statistical accounts for maintenance debt and replacement cost (pack part 20). Gym certification uses one fresh book per (sampled episode, firm).
   - Interim mitigation for O(n) per-post cost: annual book rotation with certified Migration of opening balances (OPEN; prefer the upstream V34 fix).

**Domain pack: R3's 19 parts refined (tiered; two added).**

| # | Part | Tier | frr computes | FA path | Upstream dependency / interim |
|---|---|---|---|---|---|
| 1 | Chart (USOA function × object leaves), dimension map, Canon rules, StatementDefinitions | A | — | `fa chart open`, dimension add, custom statements | None (works now) |
| 2 | Freight revenue and in-transit (ASC 606) | A | In-transit share from kernel or waybill events | Original summaries + Adjusting accrual with Workpaper | None |
| 3 | Interline divisions and settlement | B | Division engine; cross-book digest pairing | Party AR/AP, `settles`, `settlement_group` | Party kind `Carrier`, doc kind `InterlineSettlement` (P1); interim Other + Workpaper |
| 4 | Car hire (per diem, mileage) | A | Car-hours and car-miles per owner class | Party AP/AR summaries (≤ 128 owners) | `CarHireStatement` (P1); interim Workpaper |
| 5 | Demurrage and accessorials | A | Demurrage engine | Summaries in gym; invoice-level AR in real mode is OPEN (volume vs V34) | `DemurrageInvoice` (P1) |
| 6 | Fuel surcharge and fuel inventory | A | FSC with index lag; true-up | Revenue leaves; inventory lots | Non-currency index documents (P1); interim Workpaper citing the series digest |
| 7 | Contracts: incentives, rebates, shortfalls | B | Variable consideration | Accrue/Defer + Adjusting EstimateChange | None |
| 8 | Group depreciation and study register | A | Rate × average gross plant per property account and vintage; retirements at original cost to reserve | One Adjusting summary per property account per month | Canon var×var (P1), group family + `InstrumentKind::FixedAsset` (P1); interim pack computes (EV-029) |
| 9 | Capital programs and units-of-property capitalization | A | AFE/CIP from `frr-capital`; UoP policy object | `project` dimension; CIP → in-service Reclass | None |
| 10 | Leases (locomotives, cars) | B | ROU and liability engine | Monthly Adjusting summaries | Lease family (P2) |
| 11 | Casualty reserves (FELA, environmental, derailment) | C | Actuarial and environmental estimates | Accrue + EstimateChange + Workpaper | `ActuarialReport` (P2) |
| 12 | Labor, RRTA/RUIA, pension/OPEB | C | External payroll summaries | Summaries; AOCI leaf | OCI subtypes (P2) |
| 13 | Joint facilities, affiliates, pools | B | Joint-facility billing; equity pickups | Party; single-book consolidation | Shared FD-FA-13 |
| 14 | Canada MRE | C (CA) | MRE engine, running cap accrual, plus the pricing shadow price (AN-004) | Revenue-contra Adjusting with Workpaper; `EFFECTIVE BETWEEN` crop year | Crop-year window (P2) |
| 15 | Mexico concession, duty, PTU, remeasurement | C (MX) | Duty and PTU accruals; concession policy per basis | Accrue/Adjusting | **MXN (P0)**; until then, Mexico is decision economics only, out of FA |
| 16 | STB R-1, CBS/QCS, wage forms | B | Assembly: FA custom statements (money) + `frr` statistics (non-money) | Custom StatementDefinitions | RegulatoryForm as registry data (P2); statistical units (P1) only if statistics move into FA |
| 17 | URCS and revenue adequacy | B | URCS engine (R); ROI vs COC | Reads certificates; posts nothing | None |
| 18 | Metric engine | A | One function on plan and actuals (mining PO-PUSH-9) | Reads certificates | None |
| 19 | Close orchestrator and controls | B | About 20-task DAG (R3 §3.4) | CloseRun | Auto task generation (P2) |
| **20** | **Management book**: maintenance-debt memo, replacement-cost register, economic depreciation | A | Condition models → maintenance debt PV; MEA replacement cost | Management-basis book, Memo/Statistical accounts | None (Memo type exists, R3 §1.4) |
| **21** | **Certification lane and projection conformance** | A (gym) | `frr-acct-proj`; sampler; replay | Fresh FA books per sampled episode | V34 scale (P0) |

Tier A is needed by M2 (honest gym KPIs and the certification lane). Tier B is needed by M3–M4. Tier C is needed when the jurisdiction or entity type is in scope.

**Upstream asks, ranked (* = shared with mining).**
- **P0**
  1. MXN unit row (a trivial registry row; blocks every Mexican book).
  2. *Per-post cost at scale (V34; p99 ≤ 2 s at 10⁵ entries); blocks the certification lane at volume and any real Class I book.
  3. *Authenticated SoD (V19), for real-world production only.
- **P1**
  4. *Group-depreciation schedule family + `InstrumentKind::FixedAsset`.
  5. *Canon var×var, division and table inputs (`fa-c34`).
  6. *Non-currency index and Rate documents (diesel, RCAF, VRCPI).
  7. Party kind `Carrier`; document kinds `Waybill`, `InterlineSettlement`, `CarHireStatement`, `DemurrageInvoice`.
  8. *Cross-book consolidation, translation and CTA, plus commit-time cross-book pairing (`fa-76hy`); needed when a real multi-country group is booked.
  9. *Statistical units; only if R-1 statistics go into FA.
- **P2**
  10. *Custom dimension kinds (demoted for rail; see doctrine item 4).
  11. RegulatoryForm as registry data (`STB_R1@<year>`).
  12. Crop-year measurement window.
  13. Lease family.
  14. OCI/AOCI subtypes.
  15. Automatic CloseRun generation.
  16. `ActuarialReport`.

### 9.12 Guards, proof obligations, gates and kills

**Guards (deterministic; first match wins).**

| ID | Condition | Action |
|---|---|---|
| G-MONEY-1 | A decision touches a resource with ρ_window > 0.7 using a cost level below C3 | Refuse the card |
| G-MONEY-2 | An R-level (URCS) or `ReportingOnly` amount enters a decision sum | Refuse (a type error where possible) |
| G-MONEY-3 | A ratio mixes valuation bases or nominal and real | Refuse |
| G-MONEY-4 | C3 meta-model queried outside its trust region | Fall back to PairedCrn, else refuse |
| G-MONEY-5 | `FscBasis::PctOfLinehaul` on traffic with `is_regulated = true` | Refuse (EP 661) |
| G-MONEY-6 | Pricing model trained only on historical negotiated prices, or reading another firm's channel | Refuse training or evaluation |
| G-MONEY-7 | A card cites a `RegimeVersion` verified more than 90 days earlier, or one whose status is not `InForce` without a scenario branch | Refuse |
| G-RAIL-FA-1 | A posting at shipment, car or train granularity | Refuse at the bridge |
| G-HELM-1…7 (lifted) | No do-nothing alternative; colour laundering; hindsight; and so on | As in mining (plan §22.7) |

**Proof obligations.**

| ID | Statement | Verification |
|---|---|---|
| PO-MONEY-1 | Σ leg divisions = through revenue; each Shipment is counted once in Traffic aggregates | Property tests (split and merge legs) |
| PO-MONEY-2 | DecisionCard rankings are invariant to capex↔opex and lease↔own relabelling with equal cash timing | Metamorphic test T-008 |
| PO-MONEY-3 | On networks with all ρ_window < 0.3, C3 = C2 within the MC SE | Property test on synthetic worlds |
| PO-MONEY-4 | The URCS engine reproduces the STB 2024 Phase III output within $1 or 0.1% per test movement | Known answer (T-013) |
| PO-MONEY-5 | The MRE engine reproduces CTA's 2024–25 CN and CPKC determinations from published A–F | Known answer (T-013) |
| PO-MONEY-6 | Interswitching engine = CTA 2026 interim tables | Known answer |
| PO-MONEY-7 | No float on authority money paths; FX only through a named law | Lint plus type check |
| PO-VAL-1 | The paired-counterfactual estimator is unbiased on the analytic corridor (A-004) | Known answer, χ² over seeds (mining GATE-HELM-02 style) |
| PO-VAL-2 | `ValueDecomp` components sum exactly to the total | Exact identity test |
| PO-VAL-3 | An end-of-horizon deferral foil gains no K-EV | Foil test |
| PO-GYM-1 | No cross-firm leakage except through public-mirror channels | Causality perturbation (T-012a) |
| PO-FA-1 | Projection trial balance = FA certified trial balance to the cent on sampled episodes | T-010 |
| PO-REG-1 | Every `RegimeVersion` has a source URL, retrieval date, digest and a status verified within 90 days | Register audit (T-011) |

**Gates (TARGET thresholds).**
- **GATE-COST-01.** On `frr-gen` worlds, the C3 estimator recovers planted externalities with median relative error ≤ 15% and decision-flip recall ≥ 0.9.
- **GATE-CRN-01.** CRN correlation ρ_CRN ≥ 0.7 on annual system cost.
- **GATE-CAP-01.** Pairwise surrogate error on held-out triples ≤ 10% of the portfolio value range. Chosen-portfolio selection frequency ≥ 0.8 over 200 bootstraps, else "fragile".
- **GATE-CAP-02.** Sampled cross-cluster pair interactions ≤ 5% of combined value.
- **GATE-KPI-01.** 0 of N foils raise K-EV by more than 2 SE; the value-creating control raises it.
- **GATE-DEMAND-01.** FAF rail-share MAE ≤ 8 pp on the held-out region, else demand-induced card terms are labelled uncalibrated and shown only as ranges.
- **GATE-FA-01.** ≥ 20 sampled episodes per week certified with PO-FA-1 passing; FA p99 ≤ 2 s per post at 10⁵ entries.
- **GATE-REG-01.** Register audit passes before M2.
- **GATE-T13.** All T-013 known-answer reproductions pass before any public "tariff/regulatory intelligence" output (E068).

**Kills.**
- **KILL-COST-1 (Q-001 falsifier).** If T-002 shows a value-weighted flip rate < 2% between R/C2 and C3 across the ρ range: drop C3 from pricing and use C2 + R. Keep C3 for capital only if T-005 shows interactions.
- **KILL-CRN-1.** If ρ_CRN < 0.3 and cluster evaluation exceeds 24 core-hours for k = 10: capital cards drop to "screening only" on mesoscopic queueing or flow meta-models, and pricing uses C2 plus a surface fitted from unpaired runs with a widened band.
- **KILL-CAP-1.** If T-005 shows median interaction < 5% and p95 < 15%: revert to mining's additive CapitalProgram.
- **KILL-FA-1.** If FA cannot post a 10-year monthly synthetic railroad book within 8 h, or MXN has not landed by month 12:
  - keep the certification lane only for US and Canadian entities;
  - keep Mexico in decision economics only;
  - "never fork FA, never build a GL" (R3 §2).
- **KILL-MIRROR-1.** If mirror generation costs more than 30% of episode compute: precompute mirrors per world at the real cadence (weekly or annual) instead of per step.

### 9.13 Galaxy-brain cards (all values illustrative)

**GB-1 · TLC break-even: where rail stops winning, and what reliability is worth.**
- **Equation.** d* = [C_dray + C_lift + V·r·Δt/365 + V·r·z·(σ_rail − σ_truck)/365 + (P_late,rail − P_late,truck)·L_stockout] / (P_truck − P_rail).
- **Substituted.**
  - Inputs: dray plus terminal $1,400 (DR:118); V = $80k; r = 12%/yr; Δt = 2.5 d → $65.8. z = 1.65, σ_rail 1.2 d vs σ_truck 0.3 d → $39.1. P_late 4% vs 1%, L = $8k → $240.
  - Premium = $1,744.8. P_truck − P_rail = $2.25 − $0.85 = $1.40/mi, so **d\* = 1,246 mi**.
  - Halve rail variance and late probability: premium $1,558.8, d* = 1,113 mi (−133 mi). Cutting terminal and dray cost by $200 gives d* = 1,103 mi (−143 mi).
  - For JIT freight with L = $50k: d* = 2,146 → 1,413 mi. The same reliability gain is worth **$1,026/load**.
- **Intuition.** For ordinary freight the market boundary is set by terminal and dray cost. For JIT freight it is set by tail reliability, and the shipper's value of reliability exceeds the railroad's cost of producing it (E065). The rate is the least informative input.
- **Assumptions.** A deterministic cost-minimizing shipper; rail capacity is available; truck reliability is fixed. Shipper parameters are private (A-008).
- **What would flip it.** Autonomous trucking cutting P_truck to $1.60/mi moves d* to 2,326 mi (DR:282). Most domestic intermodal below that distance becomes truck-favoured, and intermodal-terminal capital becomes a stranded-asset question for the CapitalProgram's `modal` scenario path.

**GB-2 · Does URCS costing make decisions that network marginal cost reverses? Yes, in both directions.**
- **Equation.** ΔC_net = c_h·[λ₁W(λ₁) − λ₀W(λ₀)], with W = w0·ρ/(1−ρ) (A-004) and c_h = $1,500/train-h (A-005). Network contribution = R − C2 − ΔC_net. The LP dual on a hard cap μ is 0 for λ < μ.
- **Substituted.** Traffic X is one loaded unit train per day plus its empty: +2 movements on a corridor at μ = 26, λ: 22 → 24.
  - URCS: R = $25,000, VC = $14,000, R/VC = 179%. Contribution **+$11,000/day**, accept. (Below 180%, so the rate is also regulatorily unchallengeable; EV-003.)
  - Hard-cap LP: λ < 26, so the dual is 0. **Accept.**
  - ABC (own activity): own delay 6 train-h × $1,500 = $9,000. Contribution **+$2,000/day**, accept.
  - C3 (paired): Δ = 41.75 train-h/day, of which 35.75 h fall on *other* trains. ΔC = $62,625. Contribution **−$51,625/day**, reject at this price.
  - Break-even rate ≈ $76,600 per round trip; or accept X *bundled with* a siding that raises μ to 30. Then 24 trains incur 24.0 train-h, less than today's 30.25.
  - The convex-curve LP dual at the starting point is 10.3 h/train ($15.5k). The true average over this discrete step is 20.9 h ($31.3k), so even a "correct" dual understates a discrete change by 2×.
  - Reverse error: on an idle branch (ρ ≈ 0.2), URCS VC is $18k against R = $16k (R/VC 0.89), so URCS says reject. The avoidable cost is $7k (the local runs anyway), so C3 says **accept, +$9k/day**, and the extra density helps retain the branch.
- **Intuition.** Averages undercharge traffic on congested resources and overcharge traffic on idle ones. The error is signed by utilization, so it does not wash out over a portfolio. It systematically pushes traffic onto the wrong parts of the network.
- **Assumptions.** An M/M/1-shaped delay curve stands in for meet delay; c_h includes a service-retention term; URCS numbers are hypothetical, not computed.
- **What would flip it.** Real meet-delay curves much flatter below ρ = 0.9 (T-001); a shipper that would pay $77k; or μ much higher than assumed. Any of these collapses the gap, and KILL-COST-1 then prunes C3.

**GB-3 · Siding NPV with network spillover: the portfolio is not the sum of its projects.**
- **Equation.** NPV(S) = AF·[direct + spillover_pos − spillover_neg + demand_induced + resilience] − capex. Interaction I(A,B) = V(A∪B) − V(A) − V(B). AF(30 y, 8%) = 11.258.
- **Substituted.**
  - Siding S1 ($12M): direct +$2.70M/yr; bottleneck shift into terminal T −$2.20M/yr; demand +$0.72M/yr (800 loads × $900); resilience +$0.30M/yr. **NPV +$5.1M.** A segment-local view (direct only) says +$18.4M.
  - Lead track L1 ($8M) alone: +$0.40M/yr, **NPV −$3.5M**.
  - Pair {S1, L1}: the bottleneck shift disappears. Annual $4.12M, **NPV +$26.4M**. **I = +$24.8M.**
  - With a $20M budget, additive selection picks {S1} (+$5.1M). The network optimum {S1, L1} is +$26.4M. The additive program leaves $21.3M on the table.
  - Substitute case: a sibling siding S2 on the same subdivision. Two sidings together save $3.6M/yr, not $5.4M (I < 0).
- **Intuition.** Fixing a bottleneck moves it. Value lives in sets of projects that clear a flow path end to end, which is the theory of constraints in capital form.
- **Assumptions.** Single terminal state; no competitor response; the equilibrium converged.
- **What would flip it.** Terminal T not congested (then S1 alone is worth $29.9M and L1 is not needed). This is why the study VOI in §9.7 step 6 is positive (EVPI $1.75M).

**GB-4 · Contribution per car-day: when the fleet binds, rank by the scarce resource.**
- **Equation.** Maximize Σ_k (c_k/T_k)·n_k·365, subject to Σ_k n_k ≤ N_fleet and n_k ≤ demand_k. Here c is contribution per load, T is cycle days and n is cars assigned.
- **Substituted.** Fleet 500 cars.
  - Traffic P: c = $1,200, T = 12 d, so $100/car-day; demand 400 cars.
  - Traffic Q: c = $800, T = 5 d, so $160/car-day; demand 300 cars.
  - Rank per load (P first): 400P + 100Q = $14.60M + $5.84M = **$20.44M/yr**.
  - Rank per car-day (Q first): 300Q + 200P = $17.52M + $7.30M = **$24.82M/yr** (+21%, same fleet).
- **Intuition.** Per-load margin is the wrong ranking when cars bind. Q's short cycle is worth more than P's fat margin. This is DR:188's car-cycle economics turned into a pricing rule.
- **Assumptions.** One binding resource; cycles are independent of assignment; car-days are counted wherever the car sits (§9.6).
- **What would flip it.** Spare fleet (≥ 700 cars), so both are served and per-load ranking is harmless. Or Q's cycle routes through a congested terminal whose C3 externality per car-day exceeds $60: then use duals on two constraints.

### 9.14 OPEN items (cheapest resolving step)

| ID | Item | Cheapest resolving step |
|---|---|---|
| OPEN-1 | URCS Phase III program and workbook mechanics, and whether test movements can be costed reproducibly | Download the URCS 2024 workbook (R5:33) and cost five PUWS-like movements (T-013) |
| OPEN-2 | 49 CFR 1333 demurrage billing rules (R3 §3.8 [U]) | Fetch eCFR Part 1333 through LII (eCFR blocks automated clients; seen this session) |
| OPEN-3 | Rate-reasonableness methodology status (SAC, simplified, FORR) and revenue-adequacy method | Read the STB pending-proceedings report, 2Q 2026 (search result, §11) |
| OPEN-4 | MRE clustering across years (AN-004) | Collect five or more CTA MRE determinations |
| OPEN-5 | Mexican concession duty, PTU, ATTRAPI tariff registration, and whether COFECE's successor acts on trackage rights | One pass over ATTRAPI and DOF sources (Spanish) |
| OPEN-6 | Year-type decomposition validity (A-003) | T-005 on two clusters with full 20-year runs |
| OPEN-7 | Railbanking and OFA mechanics (US) as action semantics | Read 16 USC 1247(d) and 49 USC 10904 |
| OPEN-8 | Invoice-level AR (demurrage) in FA for real mode, vs summary-only | Measure FA AR open-item scale in T-009 |
| OPEN-9 | Reference classes for rail capex overrun and slip | Mine CRISI/RAISE BCAs and FD EIS cost histories (R5:329, E095) |
| OPEN-10 | Interface asks to the simulation passes: entity-keyed RNG, delay attribution by resource × window, year-boundary state, fidelity tiers usable by the C3 oracle | Cross-read B1–B4 and B6 at adjudication |
| OPEN-11 | Whether interswitching redetermination can change rates retroactively (AN-002) | Read the CTA interim determination R-2025-197 |

---

## 10. Residual risk and self-critique

- **Least sure: whether C3 is affordable and stable** (A-001, A-003). Paired simulation of a rail network may decorrelate fast, because one train re-sequences every meet. The plan could then spend months on a C3 machine whose answers are noise.
  - Mitigation: T-004 runs first and is cheap, and KILL-CRN-1 defines a fallback.
  - A hostile reviewer will say "you replaced a known-biased cheap model with an unknown-variance expensive one". The answer is GATE-COST-01 plus the signed bias of GB-2, but only T-002 can settle it.
- **The counterexamples use an M/M/1-shaped curve** (A-004). Single-track meet delay is not M/M/1, and flatter real curves could shrink GB-2's gap by multiples. T-001 must be run with DES before the plan cites GB-2's magnitudes. Only the sign argument (average ≠ marginal under convexity) is robust.
- **"The projection is a second GL."** H-009 keeps the mining doctrine in letter (it is non-authoritative and certified by FA), but a hostile reviewer will argue it violates the spirit of "never build a GL". The feature ceiling and PO-FA-1 are the defense. If the projection grows corrections, periods or a posting API, kill it and accept lower gym throughput.
- **Demand calibration is weak.** FAF and PUWS give mode and O-D shares, not elasticities or reservation prices. Demand-induced value terms (GB-3's $0.72M/yr) may be the least defensible line on every capital card. GATE-DEMAND-01 keeps them out of headlines when uncalibrated.
- **The regulatory register will decay.** AN-001 shows a high-quality November 2026 research report already wrong on a central US access rule. Ninety-day re-verification is a cost the plan must budget; it is not optional.
- **Interaction clustering may fail at Class I scale** if the network is too connected for small clusters (Chicago-like hubs couple everything). The fallback is to treat hub clusters as single large clusters evaluated only on top-M heuristic portfolios, labelled "heuristic, unbounded" (mining guard 2 style).
- **The GPT-family attack will likely target:**
  1. the pairwise-surrogate assumption (third-order bottleneck chains);
  2. the K-EV terminal value (franchise value from an uncalibrated demand model is itself gameable);
  3. whether a gym rewarding K-EV under sealed truth teaches anything transferable while `reality: no-claim` holds (E046, U01);
  4. the legal exposure if agents later run real commercial pricing (antitrust, 11904). This needs counsel the owner must engage. It is not design.
- **Scope I did not cover deeply:** casualty and FELA actuarial modelling; pension; tax; rolling-stock lease-vs-buy beyond invariance; and PTC/technology capital (typed as Technology/SafetyRegulatory, hard-constraint where mandated, otherwise ordinary oracle candidates).

---

## 11. Sources verified this pass (web, 2026-11-27)

- 49 CFR 1145.1, 1145.2, 1145.6 (text and thresholds): https://www.law.cornell.edu/cfr/text/49/part-1145, https://www.law.cornell.edu/cfr/text/49/1145.2, https://www.law.cornell.edu/cfr/text/49/1145.6. eCFR redirected the automated client to an unblock page.
- Part 1145 vacatur: FR 2026-00241 (EP 788 NPRM; cites *Grand Trunk Corp. v. STB*, 143 F.4th 741 (7th Cir. 2025)), https://www.govinfo.gov/content/pkg/FR-2026-01-09/html/2026-00241.htm. Decision date 2025-07-08 corroborated by https://www.sidley.com/zh-hans/newslanding/newsannouncements/2025/07/sidley-secures-appellate-decision-vacating-surface-transportation-board-reciprocal-switching-rule.
- STB URCS description, phases and 2024 availability: https://www.stb.gov/reports-data/uniform-rail-costing-system/
- 49 U.S.C. 10707 (180% R/VC; market dominance): https://www.law.cornell.edu/uscode/text/49/10707
- 49 U.S.C. 10709 (contracts): https://www.law.cornell.edu/uscode/text/49/10709
- 49 U.S.C. 11101 (common carriage; 20-day notice): https://www.law.cornell.edu/uscode/text/49/11101
- 49 U.S.C. 11904 (disclosure of shipper information): https://www.law.cornell.edu/uscode/text/49/11904
- Canada Transportation Act ss. 127 and 127.1: https://laws-lois.justice.gc.ca/eng/acts/C-10.4/page-14.html. Ss. 128–136 (long-haul interswitching; s. 135 first 30 km): https://laws-lois.justice.gc.ca/eng/acts/C-10.4/page-15.html. Ss. 147, 150, 151 (MRE): https://laws-lois.justice.gc.ca/eng/acts/C-10.4/page-18.html. Ss. 143–146 table of contents: https://laws-lois.justice.gc.ca/eng/acts/C-10.4/page-17.html
- EP 661 fuel surcharge rules (via search; the full decision text was not read): https://www.govinfo.gov/content/pkg/FR-2007-08-14/pdf/E7-15863.pdf and the STB archived release https://stb.gov/wp-content/uploads/archived-press-release/htmls/606420C7F58066458525726F0059A591.html.pdf
- CTA 2026 interim interswitching determination and consultation (via search; the CTA site failed TLS from this client): https://otc-cta.gc.ca/eng/consultation/consultation-on-commercial-market-factors-to-be-considered-in-determining-fair-and-reasonable-interswitching-rates
