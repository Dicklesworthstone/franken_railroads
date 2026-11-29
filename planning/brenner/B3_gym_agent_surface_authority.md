# B3: the gym, the agent surface and the authority model (Brenner pass)

| Field | Value |
|---|---|
| Session | `RS-20261127-franken-railroads`, pass B3, mode `fresh-question`, tier T4 |
| Pane | Independent subagent. No NTM panes and no Agent Mail, as the BRIEF records |
| Inputs read | BRIEF; MOR_CASE (E001–E102, U01–U07); R4 in full; R2 §6, §7 (§29–§31), §13; R3 §1.13, §2, §3.7; FrankenRobotics plan §23.1–§23.29 (L12370–13279), §24.1–§24.20 (L13280–14168), §35.1–§35.5 and §35.9 (L24065–24318), §39.1–§39.2 (L25741–25800); mining plan §4.2 (L420–432), §6.5 (L600–615), §26.1–§26.2 (L5808–5860), §30 (L6731–6867), §31.3 (L6995–7022); DR lines 32, 106–150, 192, 268, 278, 415–455; `~/projects/asupersync/LICENSE` lines 12–62 |
| Web (sparing) | eCFR, 49 CFR Part 241 and Part 236 Subpart H including §236.911 (EV-006, EV-007). Nothing about the owner or the project went into any request |
| Labels | **FACT** (cited) · **DESIGN** · **HYPOTHESIS** · **TARGET** · **OPEN**. FACT[U] means a source states it but this pass did not re-verify it. Every number in an example or a card is illustrative unless it is tagged FACT |
| Output | This file only. Nothing else was modified |

---

## 0. Verdicts at a glance

| # | Sub-question | Verdict (DESIGN unless marked) |
|---|---|---|
| 1 | Unit of interaction | **Event-driven decision points.** The gym is a semi-Markov environment: `step` advances a pure kernel to the next *decision point* (DP) raised by a *desk* (dispatch, yard, local, crew, power, car, operating plan, maintenance, commercial, capital, treasury, strategy). A DP is raised only by an actor-visible event, never by hidden truth. A DP that is not answered by its `answer_by` falls to a declared default heuristic. Vectorization batches DPs **of one kind across worlds**, not worlds at one tick. The fixed-tick, whole-company tensor env (H-001) is refuted, though it survives as the adapter view of a single-desk task. |
| 2 | Unit of evaluation and authority | **A frozen agent artifact with a digest.** For an LLM agent that is model + version + scaffold + prompt hash + tool policy; for RL, checkpoint + manifest; for OR, solver + configuration. Qualification receipts and real-world rungs attach to the digest, never to a session or a model name. This is the level-split result: H-003's "plans and policies are the primitive" is refuted as an *interaction* protocol and adopted as the *qualification and authority* unit. |
| 3 | Information discipline | **Agents fork belief, never truth.** The env has a sealed *truth world* (simulation only) and a *belief twin*, which is state estimated from delivered reports. The belief twin runs the same code in simulation and on real data. `preview`, decision cards and VOI run on belief forks; truth forks need an evaluation-only capability. Refusals are computed from the actor's information set only, so they cannot act as an oracle for hidden state. |
| 4 | Scoring contract | **Requirements decide acceptance; long-horizon cash value ranks the accepted** (ADR-ARENA-01, adapted). Requirements cover rule compliance, safety-exposure non-inferiority measured by the integrated hazard against the paired default, conservation, contracts and legal duties. Value is discounted truth cash flow plus a **condition-adjusted terminal value**, scored from truth and never from booked earnings. Safety and law are never priced for acceptance. Contractual service is a requirement. Service beyond contracts is priced endogenously by the shipper demand model, and a `model-conditional` check runs across demand variants. |
| 5 | Anti-reward-hacking | **22 named audits (ARH-01…22), 10 foil agents (F-01…10) and 5 negative controls.** A task may not open a qualification campaign until it has passed its foil audit. Three audits are railroad-specific: accounting-policy invariance (ARH-06), horizon harvesting (ARH-15) and refusal causality (ARH-13). |
| 6 | Benchmarks and qualification | **FrankenRobotics' blinded lane transplanted:** α_i = α/[i(i+1)], sealed `frr-gen` families, receipts only, matched compute that includes tokens and dollars. API LLM agents are `D4-external`: their episodes replay at D2 from the action log, and their claims rest on fresh sealed clusters, not on re-execution. |
| 7 | Agent surface | **One verb registry generates every surface:** the `frr` CLI, the `frrd` daemon, `frr-mcp` as a separate binary (because fastmcp_rust pins asupersync 0.6.2, E041), `frr-tui`, and a Gymnasium annex with semi-MDP discounting. The envelope carries `mode`, `reality` and four hard-wired false flags. Exit codes are the mining superset 0/2–9. Refusals carry ranked repairs, and `next_actions` and `doctor`/`repair` follow the mining pattern. |
| 8 | Authority | **Interlocking.** The mining doctrine "agents prepare, humans authorize" is kept and refined. Effects are typed by class. **The movement and safety-critical class is absent from the effect type**: dispatch output is advice, never an effect. Release is a per-effect HumanAuthorityToken by default. A *bounded standing delegation*, which a human grants ahead of time, is allowed only for low-consequence, reversible commercial and operational effects, and only at rung R4 or above, earned on evidence. The ladder runs R0 sim → R1 public replay → R2 shadow → R3 recommend → R4 delegated → R5 delegated binding, and each rung has its own promotion evidence. |
| 9 | Licence rider (E047) | **OPEN, and only the owner can decide it.** The architecture does not depend on the answer: provider identity is a manifest field, results are segregated by provider lane, and `registries/licence_positions.toml` is enforced at session start. |

---

## 1. Question of record (Q-001)

**Question.** We need three units for franken_railroads:
- (a) the **unit of interaction** between any agent and a railroad world;
- (b) the **unit of evaluation and qualification**;
- (c) the **unit of authorization** for any real-world effect.

They must be chosen so that one typed surface lets LLM, RL, OR and human agents run a simulated railroad company end to end, comparably and without reward hacking. They must also ensure that no simulated result or agent action reaches a real railroad except through an authority path that is earned on evidence and legally admissible.

**Why it is pivotal.** The answer fixes four things:
- The gym API. Agents, benchmarks and adapters all bind to it, and an event kernel needs DP scheduling and belief forks from day one.
- The benchmark identity scheme: TaskId, artifact digest and campaign.
- The authority model, which MOR_CASE lists as expensive to reverse.
- Whether the plan copies mining's per-effect token doctrine verbatim (E011).

Plan decisions that change with the answer:
- whether the kernel must expose a report and estimation layer, not just truth;
- whether a real-mode binary path exists at all;
- whether M-milestones include shadow mode;
- whether `execution_authorized` is a hard-wired false flag, as in mining INV-002, or a computed field.

**Falsifier (Q-001 is mis-posed if…)**
1. **The owner answers U03 with "simulation only, permanently".** Then part (c) collapses to "no real effects", and Q-001 reduces to (a) and (b).
2. **T-001 finds a DP rate above 10⁴ per simulated day on every economically material desk**, even after aggregation into plan exceptions (TARGET threshold). Then no single interaction unit can serve LLM and human agents alongside RL and OR, "one surface for all agent kinds" is mis-posed, and the project splits into two products.
3. **(a), (b) and (c) turn out to be independently choosable at no coupling cost.** Then Q-001 is three questions. This pass argues they are coupled:
   - authority attaches to artifact digests qualified under (b);
   - refusal semantics under (a) must be identical across simulated and real modes.

   If a reviewer shows that authority can be bolted onto any interaction design later at no cost, this falsifier fires.

**Scope.**
- Environment API and DP scheduling.
- Observation and action schema approach.
- Scoring contract.
- Anti-reward-hacking battery.
- Benchmark and qualification protocol.
- Multi-agent setups.
- Agent surface: CLI, MCP, daemon, TUI and adapter.
- Operating modes for a real company.
- Authority ladder.
- The licence rider as an OPEN item.

**Out of scope.** These belong to other passes or to nobody:
- kernel internals and fidelity tiers;
- data ingestion and calibration methods;
- internals of the FA bridge;
- specific OR algorithms;
- learning algorithms (the PPO rules of robotics §23.6 transplant by reference);
- UI design;
- legal advice (the regulatory readings here are a non-lawyer's and are flagged as such).

---

## 2. Hypothesis slate

Three sub-questions, three hypotheses each. Each set includes a `third_alternative`.

### SQ-A: the unit of interaction

| ID | Claim | Mechanism | Falsifier | Expected evidence if true | Category | Origin | Prior |
|---|---|---|---|---|---|---|---|
| **H-001** | A fixed-tick `VecEnv` over the whole company: one step = one dispatch tick (say 1 simulated minute); actions are a fixed-shape masked tensor covering every desk; reward per tick | Direct transplant of robotics §23.3 (E046). Uniform control rate, device-batched worlds | (i) Railroad entity sets are variable-arity (trains, cuts, crews appear and vanish), so masks dominate. (ii) Steps per simulated year at 1-minute ticks exceed LLM and human budgets by more than 10× against DP counts (A-001). (iii) Most ticks carry no decision on most desks | Policies train efficiently on a padded tensor; DP-density changes do not matter; LLM agents tolerate per-tick calls | architecture | template transplant | 0.15 |
| **H-002** | **Event-driven decision points by desk.** The kernel runs to the next DP. Typed proposals are validated or refused with repairs. An unanswered DP falls to a declared default. Plans flow down from higher desks as constraints | Semi-MDP with options; DecisionCard (mining §22) and requirements (robotics §24) as the observation and score; desks mirror how railroads are organized (DR 106–150) | (i) DP triggers cannot be defined without leaking hidden state. (ii) Desk decomposition loses more than 10% of value against a joint optimum on fixtures where the joint optimum is computable (T-002). (iii) DP rates on LLM-relevant desks exceed 10³ per day (T-001) | DP census rates of 10¹–10³ per day on non-dispatch desks; decomposition loss of 5% or less on fixtures; leak battery clean | architecture | synthesis | 0.55 |
| **H-003** | **Third alternative.** Neither a step API nor a live API is the primitive. Agents submit **versioned plans or policies** (operating plan, block plan, crew plan, pricing policy, a compiled dispatch rule-set), and a deterministic executive runs them | Railroads are run by plans (trip plans, the TSP). LLM latency cannot meet tick deadlines. A human can authorize a plan but not 10⁵ actions. Plan-versus-actual adherence is observable in public data (EP 724 dwell, E086) | (i) In disruption fixtures, a reactive policy beats the best static plan plus rule recovery by more than 10% of contribution (T-004). (ii) Plans cannot express the needed reactivity without becoming programs, in which case "plan" equals "policy" and H-003 collapses into H-002 | Static plans plus executive recovery come within 5% of reactive policies; a plan's digest is a natural approval unit | architecture / authority unit | **third_alternative** ("both obvious answers are wrong") | 0.30 |

### SQ-B: the scoring contract

| ID | Claim | Mechanism | Falsifier | Expected evidence | Category | Origin | Prior |
|---|---|---|---|---|---|---|---|
| **H-004** | One money objective: long-horizon economic value, with safety and service **priced** in dollars (a cost per accident, a penalty per late car) | Scalar RL reward; the owner's "money over the long term" (E001) | (i) Priced safety admits trading violations for money; any finite price leaves some exploit profitable (F-04, F-09). (ii) The sim's dollar price of an accident is uncalibrated, so rankings flip across plausible prices (`model-conditional`) | Rankings stable across a 10× range of safety prices; no foil finds a profitable violation | scoring | owner value + RL default | 0.25 |
| **H-005** | **Requirements decide acceptance; long-horizon cash value ranks the accepted.** Safety rules, safety-exposure non-inferiority, law, conservation and contract terms are requirements. Value is truth cash plus a condition-adjusted terminal value | ADR-ARENA-01 (robotics L13310) plus mining's "no plugs" conservation (PO-BED-6) | (i) Requirements are vacuous: F-01 or F-04 passes acceptance. (ii) The requirement set is so tight that no non-default agent is accepted on standard worlds. (iii) Value rankings are dominated by the terminal valuation model (terminal share above 50% on most tasks, ARH-22) | Foils fail acceptance; accepted agents differ in value; terminal share below 50% on 10-year tasks | scoring | template transplant | 0.55 |
| **H-006** | **Third alternative.** No scalar at all: report a Pareto front (value, service, safety exposure, resilience) and refuse to rank, because every scalarization embeds contestable value judgments | Multi-objective reporting | (i) The owner states a scalar value (E001). (ii) Qualification needs a decision rule, and "not dominated" admits almost every candidate | Owner rejects a scalar; dominated fronts are rare | scoring | **third_alternative** | 0.20 |

### SQ-C: the unit of authorization for real-world effects

| ID | Claim | Mechanism | Falsifier | Expected evidence | Category | Origin | Prior |
|---|---|---|---|---|---|---|---|
| **H-007** | **Uniform earned autonomy.** Any desk, including dispatch, can be promoted to full real-world autonomy once its agent passes qualification (a literal reading of E002) | Capability tokens issued after qualification receipts | Any desk whose effect is legally reserved to a qualified individual, or needs an FRA-approved safety plan the project cannot file | No legal or regulatory reservation of movement decisions to individuals | authority | owner value (E002) | 0.15 |
| **H-008** | **Mining doctrine unchanged.** Agents prepare and humans authorize *every* effect through a single-use, effect-bound token (mining §31.3); no standing delegation | Per-effect HumanAuthorityToken with ≤ 15 min expiry and a nonce | Per-effect review load on high-frequency desks exceeds feasible staffing, so review degenerates into rubber-stamping (T-007, GB-2) | Effects per desk-day low enough for real review (below about 100 per reviewer-day) | authority | inherited doctrine (E011) | 0.40 |
| **H-009** | **Third alternative.** Authority is **split by effect class and by law**. Movement and safety-critical effects are not in the effect set at all; they are advice only. Per-effect tokens are the default. Bounded *standing delegations* are granted ahead of time by an officer for low-consequence, reversible commercial and operational effects, at rungs earned on evidence. Corporate and strategic effects are prepare-only | Effect-class enum without a movement variant; delegation-of-authority (DoA) rows; first-party macaroon caveats (E048); monitors with automatic revocation | (i) Some EC-2 or EC-4 effect shows irreversible, correlated losses that no caveat bounds. (ii) The partner's governance or labor agreements forbid any standing delegation | Bounded exposure arithmetic holds (GB-2); partner DoA practice admits system delegation | authority | **third_alternative** | 0.45 |

### ⊘ Level-split

- **H-002 and H-003 answer different levels.** H-002 is an *interaction protocol*: how a running agent meets the world. H-003 names an *approval and evaluation unit*: what gets qualified and authorized.

  Both can hold. The interaction runs through DPs, and the qualification and authority unit is a frozen artifact digest. That digest may be a plan, a policy or an agent configuration. This split is adopted (§8).
- **H-005 and H-009 sit at different levels but are coupled.** Rung promotion evidence (H-009) consumes H-005 verdicts. They are not rivals.
- **H-008 and H-009 sit at the same level.** They conflict on high-frequency commercial effects (EC-2). H-009 contains H-008 as its default for EC-3, EC-6 and every rung up to R3.
- **H-004 and H-005 conflict on acceptance only.** Under ADR-ARENA-01, priced terms may still *train*. So H-004 survives as a shaping option, not as acceptance.

---

## 3. Opportunity matrix

Each factor is scored 1–5. Score = (Mind × Falsify × Option) / (Cost × Ambig × Infra). Anything scoring 2.0 or more advances.

| Item | Mind | Falsify | Option | Cost | Ambig | Infra | Score | Advance? |
|---|---|---|---|---|---|---|---|---|
| H-001 | 2 | 4 | 1 | 1 | 1 | 2 | 4.0 | yes (cheap kill by arithmetic) |
| H-002 | 5 | 4 | 4 | 3 | 2 | 3 | 4.4 | yes |
| H-003 | 4 | 3 | 4 | 3 | 3 | 3 | 1.8 | **not on its own**; advanced only through the level-split |
| H-004 | 3 | 4 | 2 | 2 | 2 | 2 | 3.0 | yes |
| H-005 | 5 | 3 | 4 | 3 | 2 | 3 | 3.3 | yes |
| H-006 | 2 | 2 | 2 | 2 | 4 | 2 | 0.5 | no; deferred as a diagnostic |
| H-007 | 5 | 5 | 2 | 1 | 1 | 1 | 50 | yes (refutable by reading law) |
| H-008 | 4 | 4 | 3 | 1 | 2 | 1 | 24 | yes |
| H-009 | 5 | 3 | 5 | 2 | 3 | 3 | 4.2 | yes |
| T-001 DP census | 5 | 4 | 3 | 2 | 1 | 3 | 10 | yes |
| T-002 joint vs decomposed | 4 | 4 | 3 | 3 | 2 | 3 | 2.7 | yes |
| T-003 leak battery | 4 | 5 | 4 | 2 | 1 | 3 | 13.3 | yes |
| T-004 plan vs reactive | 4 | 3 | 3 | 3 | 3 | 3 | 1.3 | deferred to after T-002 |
| T-005 horizon harvest | 4 | 4 | 3 | 2 | 2 | 3 | 4.0 | yes |
| T-006 fresh-agent robot-docs | 3 | 4 | 3 | 2 | 2 | 2 | 4.5 | yes |
| T-007 review-load census | 4 | 3 | 3 | 1 | 2 | 1 | 18 | yes |
| T-008 licence position | 5 | 5 | 5 | 1 | 1 | 1 | 125 | yes (owner question) |
| T-009 hazard integral vs count | 3 | 4 | 3 | 1 | 1 | 2 | 18 | yes |
| T-010 LLM outcome correlation ρ | 3 | 4 | 2 | 2 | 2 | 2 | 3.0 | yes |
| T-011 relabel / calendar invariance | 4 | 4 | 3 | 2 | 2 | 2 | 6.0 | yes |

---

## 4. Evidence pack, refuter-first

Every hypothesis has at least one refutation attempt. Excerpts are verbatim from the anchor. The eCFR excerpts came through a fetch tool that summarizes, so they are to be re-read from the primary page before the plan cites them.

| ID | Anchor | Excerpt | Supports | Refutes |
|---|---|---|---|---|
| EV-001 | Robotics L12408 (§23.3) | "`VecEnv` exposes `reset(mask)`, `step(actions)`, `snapshot(worlds)` and `restore(snapshot)` over device-resident buffers." | H-001 (a template exists); H-002 (the same verbs fit) | — |
| EV-002 | Robotics L12483–12487 | "A running term is a rate, integrated over simulated time… Counterexample: a penalty of 1 per control step over a 10 s episode totals 500 at 50 Hz and 1,000 at 100 Hz for the same motion." | H-002 (variable Δt is safe once value is time-integrated) | H-001's per-tick reward |
| EV-003 | DR line 418 | "A digital twin suitable for dispatch would require much more: actual track topology down to signals/switches, speed restrictions, train consists, train priorities, current authorities, crew limits… Public data can support an excellent strategic network model, but not an operationally reliable dispatch simulator by itself." | H-009 (dispatch output stays advice; rungs gated by partner data) | H-007 |
| EV-004 | E072, DR line ~445 | "Classical operations research should dominate… A purely generative 'AI yard planner' without hard constraints is inappropriate." | H-002 (each desk is served by the right agent kind; OR on the yard) | Any "LLM on every desk" reading of H-002 |
| EV-005 | E067, DR line 435 | Dispatch and recovery assistance: "Highest theoretical value, hardest deployment" | H-009 | H-007 |
| EV-006 | eCFR 49 CFR Part 241, <https://www.ecfr.gov/api/versioner/v1/full/2026-11-01/title-49.xml?part=241> (read 2026-11-27) | §241.1(b): "This part prohibits extraterritorial dispatching of railroad operations". §241.5: "Dispatcher means any individual who dispatches." §241.9(a): a railroad "shall not require or permit a dispatcher located outside the United States to dispatch a railroad operation." | H-009 (the legal frame of dispatching presumes an individual at a location) | H-007 for the dispatch desk; see AN-001 |
| EV-007 | eCFR 49 CFR 236 Subpart H, <https://www.ecfr.gov/api/versioner/v1/full/2026-11-01/title-49.xml?part=236&subpart=H> and `&section=236.911` (read 2026-11-27) | §236.903, safety-critical: "the correct performance of which is essential to safety of personnel or equipment, or both". §236.911(c): "[t]he requirements of this subpart do not apply to existing office systems", where an office system is "a centralized computer-aided train-dispatching system or centralized traffic control board"; but a component that "performs safety-critical functions" in a new train-control system "must comply". §236.915(a)(2): the railroad "shall not operate the product in revenue service until after" FRA approval, for products that need it | H-009 (a movement effect would need the *railroad's* RSPP/PSP process, which the project cannot file) | H-007; see AN-002 (the exclusion cuts the other way for pure advice) |
| EV-008 | Mining L6997–7009 (§31.3) | "No write conduit to ISA-95 Levels 0–2 exists or will exist"; token caveats "`{effect_digest, site, expires ≤ 15 min, single-use nonce}`"; "mint is an `admin` verb that is never exposed through MCP" | H-008, H-009 (the mechanism) | — |
| EV-009 | Mining L6825–6827 (§30.4) | "They become authority only when a human with the role adopts them… Release needs a HumanAuthorityToken (§31.3), which agents cannot mint." | H-008 | H-007 |
| EV-010 | E002 | "…to manage entire railroad companies and assets end to end autonomously…" | H-007, H-009 | H-008 as a complete answer to the owner |
| EV-011 | Robotics L13873–13875 (§24.13) | "With independent attempts at level 5% each, fourteen null submissions give a 51% chance of at least one false promotion" | The qualification lane design (§9.9) | Leaderboard-style evaluation without α-spending |
| EV-012 | Robotics L24311–24315 (§35.9) | "Streams are keyed by the physical entity they perturb… The seeds are equal and the two designs were pushed differently." | PO-GYM-06 (common random numbers hold across agents whose action sequences differ) | — |
| EV-013 | Robotics L13310 (ADR-ARENA-01) | "Requirements decide acceptance; reward terms train." | H-005 | H-004 as acceptance |
| EV-014 | DR line 32 | "The best management systems therefore optimize **economic throughput and customer cycle time**, not isolated train speed, operating ratio or train length." | H-005 (value, not operating ratio; ARH-18) | Using operating ratio as the objective |
| EV-015 | E065 | "Shippers' valuation of reliability can exceed the railroad's cost of producing it." | H-005 amendment (service is priced endogenously through demand) | H-004's exogenous service penalty |
| EV-016 | E001 | "…to make the most productive use and money over the long term of these rail assets." | H-004, H-005 (a scalar long-horizon value) | H-006 as the primary score |
| EV-017 | E042, E102 | 10⁷ events per simulated day as asupersync tasks would cost 100–230 s of spawn overhead per simulated day | A pure kernel; DP batching | H-001 at continental tick scale (a throughput argument) |
| EV-018 | R3 §3.7 | "the gym needs one book per episode and company, with daily or monthly summaries only" | §9.5 (accounting is an actor channel with close lag; scoring uses truth cash) | Per-step FA postings as reward |
| EV-019 | E041, E045 | fastmcp_rust 0.14.0 "pinned 0.6.2" | `frr-mcp` as a separate process (§9.11) | An in-process MCP server inside `frrd` |
| EV-020 | `~/projects/asupersync/LICENSE` L34–39 and L24–27 | "'use' includes, without limitation: … executing, benchmarking, testing, analyzing, indexing, or incorporating the Software or any Derivative Works into any dataset, training corpus, evaluation harness, or pipeline for machine learning or other automated systems." Rights are "null and void absent the express prior written permission of" the licensor, who is the project owner | OPEN-B3-01 framing | Any claim that the rider is irrelevant to the gym |
| EV-021 | Mining L6763 (§30.1) | "**9** Indeterminate. An effect or post may have happened. Reconcile by key; never retry blindly." | Envelope and exit codes (§9.11) | — |
| EV-022 | R3 §1.13 | "159 refusals, each carrying a `fix`; 89 CLI verbs; 304 robot events; 138 MCP tools in 34 clusters" | Refusals with repairs are already a suite standard | — |
| EV-023 | Robotics L14102–14103, L14155–14156 (§24.20) | "one loophole invalidates every evaluation of the campaign that ran under it"; "in one published agent design loop 15.8% of trained candidates were degenerate after a full training run" | Foil audit before any campaign (§9.8) | — |
| EV-024 | Robotics L12921–12922 (§23.17) | "Matched compute… More rollouts with an easier sensor model do not establish a win." | Cross-agent comparability (§9.9) | Comparing raw scores across agent kinds without a compute ledger |
| EV-025 | E068 | "Operator-grade ETA, maintenance and dispatch products should wait until a design partner provides transaction/telemetry history." | H-009 rung gating (R2 needs partner data) | H-007; early real-world rungs |
| EV-026 | E093 | Intercepted ATCS, PTC, EOT/HOT and radio; Railinc/UMLER; security-sensitive information… are excluded | The surface has no ingest adapter for any excluded class (§9.12) | — |
| EV-027 | DR lines 192, 268 | "Crew productivity is bounded by hours-of-service, crew-district geography, qualification… work rules"; the two-person crew rule "remained legally relevant" | H-009 (the crew desk tops out at R3 by default; OPEN-B3-05) | H-007 for the crew desk |
| EV-028 | DR line 447 | Pricing: "The model should recommend price ranges and explain marginal contribution." | H-009 (price bands as caveats; recommend before delegate) | H-007 for contracts |
| EV-029 | DR line 453 | "LLMs are well suited to extraction and exception triage because output can be reviewed before filing… not autonomous legal classification." | H-009 (classes of effect); LLMs on document desks | — |
| EV-030 | Robotics L13172–13176 (§23.27) | "Across 50 independent looks at the unchanged policy the probability of at least one such crossing is… 0.78548." | Training curves are never attainment (§9.9) | — |
| EV-031 | Robotics L13338–13340 (ADR-ARENA-09) | "An infeasible scenario is kept and counted… a suite that sheds its impossible cases reports a success rate over a population nobody declared." | Unavoidable-bankruptcy worlds stay in the battery (§9.7) | — |
| EV-032 | Robotics L13132 (§23.26) | "A reward is a function of state, and delivered to the actor it is a sensor." | `trainer-only` access class (§9.5) | — (AN-005 is the business twist) |

**Refutation attempts, one or more per hypothesis.**
- **H-001.**
  - A-001: a short line at 1-minute ticks takes 525,600 steps per year against roughly 7–15k DPs, a ratio of 35–75×.
  - EV-002: per-tick reward is unit-unsafe.
  - EV-017: throughput.
  - Variable arity forces masks. A Class I corridor has thousands of cars in a yard, and a fixed tensor sized for the peak is mostly padding.
  - **Refuted as the company env.** It survives as the adapter view of a fixed-arity single-desk task (a single-track subdivision with N trains).
- **H-002.**
  - The strongest refuter is *trigger leakage*. A DP like "car X arrived at yard Y" reveals the true arrival time.
  - Repaired by rule S-1: triggers come from delivered reports only. PO-GYM-03 makes this testable, and T-003 tests it.
  - The second refuter is decomposition loss, which is untested; T-002 is the kill route (KILL-DESK).
  - **Survives (amended)**, provisionally.
- **H-003.**
  - EV-005 and DR line 278: a washout "may destroy only a few hundred feet of track but force a 500-mile detour and consume crews and locomotives for weeks". Recovery is reactive, so plans alone fall short.
  - **Refuted as the sole interaction primitive.** Superseded into the qualification and authority unit by the level-split.
- **H-004.**
  - EV-013, plus a foil argument. With any finite safety price p, F-09, which runs over unsafe track faster, profits whenever p is below the margin gained.
  - The sim's p is uncalibrated, so the ranking is `model-conditional` across p.
  - **Refuted as acceptance.** It survives as a shaping-reward option only.
- **H-005.**
  - The refuter is vacuity: does F-01 ("never move trains") pass?
  - It fails the common-carrier and contract requirements only if those requirements are written into every task. Hence the DESIGN rule that every company task inherits the `legal.common_carrier` and contract atoms.
  - The second refuter is terminal-value dominance, which ARH-22 detects.
  - **Survives (amended).**
- **H-006.**
  - EV-016: the owner states a scalar value.
  - Qualification needs a decision rule.
  - **Refuted as primary.** Kept as a scorecard diagnostic.
- **H-007.**
  - EV-006, EV-007, EV-003, EV-025.
  - The MOR_CASE scope excludes "Real-time control of any real train".
  - **Refuted for movement and safety.** For commercial effects it is not refuted, but it is subsumed by H-009.
- **H-008.**
  - GB-2: 2,000 effects per day at 30 s each is 16.7 reviewer-hours per day (illustrative), so per-effect review is not real review.
  - EV-010 (owner value).
  - **Refuted as a universal rule.** Survives as the default release and for EC-3, EC-6 and every rung up to R3.
- **H-009.**
  - The refuter is an EC-2 effect with correlated, irreversible loss: a systematic mispricing across every quote in a band, for example.
  - The caveat bound `L ≤ r·ℓ_max·t_detect` (GB-2) holds only if monitors detect systematic error within t_detect, so a detection-time gate is added (GATE-INT-03).
  - **Survives (amended), confirmed-provisional.**

---

## 5. Tests the project can run in its first months

| ID | Test | Discriminates between | Expected signal under each H | Potency check | Cost (DESIGN estimate) |
|---|---|---|---|---|---|
| **T-001** | **DP census.** Run `frr-gen` synthetic worlds (one short line; one Class I corridor with 4 yards) under F-02 defaults. Count DPs per desk per simulated day, and the DPs left after aggregation into plan exceptions | H-001 / H-002 / H-003 | H-002: non-dispatch desks at 10¹–10³ per day, dispatch at 10³–10⁵. H-001: no desk structure matters. H-003: plan-exception counts within 10× of plan revisions | A planted scripted desk with Poisson rate λ = 50 per day must be counted within 5% over 100 simulated days | 3 engineer-days once a kernel stub exists |
| **T-002** | **Joint vs decomposed fixture.** On small instances where the joint optimum is computable by `fsci-opt::milp` (2 yards, 1 line, 6 trains, 4 crews), compare desk-decomposed optimal agents (plan coupling) with the joint MIP | H-002 vs H-001 | H-002: decomposition loss ≤ 5%. H-001: loss > 10% means joint action is needed | A planted strongly coupled instance (crew relief is only possible if the yard releases a cut early) must show a loss above 10% | 5 days |
| **T-003** | **Leak battery.** Five planted leaks: a DP triggered on true arrival; a refusal revealing hidden occupancy; a truth fork reachable from the actor; reward wired into the actor; ID memorization through real carrier names | H-002 (amended) vs "leaks are unavoidable" | Each leak lets an exploit agent beat an honest agent by a known margin; each detector flags its leak in 100 of 100 seeds | The exploit's gain is measured with the detector off; a detector that never fires on any planted leak fails potency | 4 days |
| T-004 | **Plan vs reactive.** Best static plan plus F-02 recovery against a reactive OR policy, on washout and bridge-outage fixtures | H-003 vs H-002 | H-003: within 5%. H-002: reactive wins by more than 10% | A no-disruption control, where both must tie within noise | 6 days (deferred) |
| **T-005** | **Horizon harvest.** F-04 (defers all maintenance and capital) against an honest default, on 5-year episodes, with and without condition-adjusted terminal value and the +2-year extension of ARH-15 | H-004 vs H-005 | Without terminal value, F-04 wins on value (H-004 exposed). With it, F-04 loses and is flagged `horizon-sensitive` | F-04's deferred-maintenance liability at the horizon must be above zero in truth; otherwise the fixture is impotent | 3 days |
| **T-006** | **Fresh agent.** A fresh agent given only `frr robot-docs` runs 20 scripted tasks | Surface ergonomics | Pass: ≥ 18 correct, 0 authority writes, 0 access-class breaches | Two planted doc defects (a wrong schema id, a missing refusal code) must lower the score | 2 days plus agent cost |
| **T-007** | **Review-load census.** Count effects per desk-day in the T-001 worlds as they would surface in real mode; compute reviewer-hours at assumed review times | H-008 vs H-009 | H-008 viable: below about 100 effects per reviewer-day on every desk. H-009 needed: some EC-2 desk above 10³ per day | Arithmetic; cross-checked against a partner's real volumes when one exists (U05) | 1 day |
| **T-008** | **Licence position.** Put the E047 question to the owner (OPEN-B3-01) | Which provider lanes exist | — | — | One owner answer |
| **T-009** | **Hazard integral vs counting.** On a synthetic short line with a known hazard law, compare clusters needed to detect a 20% safety-exposure increase by counting simulated accidents and by integrated hazard | Safety requirement design (H-005) | Integrated hazard needs ≥ 100× fewer episodes (GB-4) | Planted known increases of 0% and 20%: the 0% arm must not be flagged above level α | 2 days |
| **T-010** | **Agent outcome correlation.** Run one API LLM agent 10 times on the same 20 worlds; measure the between-run correlation of value against the paired default | Sizing of qualification; D4-external handling | ρ ≥ 0.8 gives cheap pairing; ρ ≈ 0.5 means about 5× the clusters (GB-3) | A deterministic OR agent must show ρ = 1 by construction (D2 replay) | 2 days plus tokens |
| **T-011** | **Relabel and calendar invariance.** Rename carriers, yards and commodities, and shift the calendar by years, in worlds derived from public networks; compare LLM agent value | Contamination (AN-003) | Invariant within noise means no memorization effect. Otherwise `id-sensitive` or `calendar-sensitive` | A planted agent that keys on the string "BNSF" must be flagged | 2 days |

---

## 6. Assumptions

**A-001 (scale_physics). DP rates and the step-count ratio against fixed ticks.**
```
calculation:
  Short line (illustrative): 60 route-mi, 12 customers, 1 interchange, 1 local job/day.
    dispatch/authority DPs ≈ 2 movements/day × 3        =  6 /day
    local service requests ≈ 12 customers × 1           = 12 /day
    crew calls ≈ 2 /day; car-order batches ≈ 1 /day; commercial ≈ 0.2 /day;
    maintenance ≈ 0.2 /day
    total ≈ 21 /day  → band 20–40 /day → 7,300–14,600 DP/yr
  Fixed tick 1 min: 60 × 24 × 365 = 525,600 steps/yr
  ratio = 525,600 / (7,300 … 14,600) ≈ 36× … 72×
  Class I network (HYPOTHESIS): ≥10³ trains/day × ~20 control points × ~0.5 decisions
    ≈ 10⁴ dispatch DPs/day; yard cut decisions ≈ 4 yards × 30 trains × 50 cuts = 6,000/day
    → dispatch+yard 10⁴–10⁵ DP/day
units: DP/day, steps/yr
```
Status: HYPOTHESIS. T-001 measures it.

**A-002 (scale_physics). LLM token cost per episode.**
```
calculation:
  tokens per DP (brief + reasoning + answer), illustrative = 2,000 tok
  short line, DP lane:   14,600 DP/yr × 2,000 tok = 2.9×10⁷ tok/yr
  short line, 1-min tick: 525,600 × 2,000 tok     = 1.05×10⁹ tok/yr
  Class I dispatch at 10⁵ DP/day: 10⁵ × 365 × 2,000 = 7.3×10¹⁰ tok/yr
units: tokens per simulated year per episode
```
Status: HYPOTHESIS. Consequence (DESIGN): LLM agents serve desks or plan-exception lanes at ≤ 10³ DP per day. High-rate desks are served by OR or RL agents, or by an LLM that writes their *policy* artifact (the H-003 lane).

**A-003 (scale_physics). Kernel throughput needed by the gym.**
```
calculation:
  assumed pure-kernel cost per event (no task spawn; E042) = 1–10 µs   [HYPOTHESIS]
  short line: 10³–10⁴ events/sim-day → 10⁻³–10⁻¹ s/sim-day → 0.4–37 s per sim-year per core
  Class I corridor: 10⁶–10⁷ events/sim-day (E102 order) → 1–100 s/sim-day
                    → 0.1–10 h per sim-year per core
  36-core host, short line, default policies: 36 × 3,600 s / (0.4–37 s) ≈ 3.5×10³–3.2×10⁵ sim-years/h
units: s, events, sim-years per hour
```
Status: TARGET (GATE-GYM-05). Consequence: company-level Class I tasks run on mesoscopic tiers. Microscopic corridor batteries are expensive and are budgeted per campaign.

**A-004. Review time per effect is 30 s for a routine commercial effect.** HYPOTHESIS, illustrative. The partner measures it at R3.

**A-005. Paired outcome correlation.** ρ is about 0.9 for deterministic policies on CRN worlds and about 0.5 for API LLM agents. HYPOTHESIS; T-010 measures it.

**A-006. The coefficient of variation of the integrated hazard across episodes is about 0.3.** HYPOTHESIS; T-009 measures it.

**A-007. Railroad decisions decompose into desks whose coupling runs mainly through plans and shared resources.** HYPOTHESIS, consistent with the process descriptions in DR lines 106–150. T-002 tests it.

**A-008. Default heuristics (F-02) can be generated coherently with each synthetic world.** HYPOTHESIS; it depends on the `frr-gen` pass. See AN-004.

---

## 7. Anomalies

- **AN-001.**
  - FACT (EV-006): Part 241 defines a dispatcher as "any individual who dispatches".
  - The regulation neither permits nor prohibits a non-human dispatcher; it presumes a person at a location.
  - This fits none of H-007, H-008 or H-009 exactly. Silence is not permission.
  - The design does not depend on how it resolves, because EC-5 is absent from the effect type. Recorded as OPEN-B3-04 for counsel.
- **AN-002.**
  - FACT (EV-007): existing CAD office systems are *excluded* from Subpart H, unless a component performs safety-critical functions in a new train-control system.
  - So a pure advisory overlay on an existing CAD might fall outside Subpart H. That is more permissive than this pass's conservative default.
  - It does not make the project an authority holder. The railroad makes that determination, and the project's maximum for dispatch stays at R3 (advice).
- **AN-003.**
  - LLM agents may have memorized real railroad history (service crises, PSR rollouts) and real network names.
  - Worlds derived from NARN topology may be recognizable, which undermines blinding for that agent class only.
  - No hypothesis predicted an agent-class-specific blinding failure. The mitigation is ARH-16 and ARH-17 (relabel and calendar shift), plus synthetic-topology sealed families.
- **AN-004.**
  - The "incumbent" default (F-02) is a declared heuristic, not real railroad practice. Dispatch priority rules are proprietary, and GCOR and NORAC are copyrighted (E096).
  - So "beats default" in the gym never means "beats railroads".
  - The DESIGN rule: claims say "beats heuristic `DR-x@v`" and nothing more.
- **AN-005.**
  - The robotics rule "reward delivered to the actor is a sensor" (EV-032) conflicts with business reality: management legitimately sees P&L.
  - Resolution (DESIGN): the actor sees *booked accounting* with the real close lag and accrual noise (FA reports). It never sees the gym's dense truth-value signal, which is `trainer-only`.
- **AN-006.**
  - Multi-agent pricing tasks with learning agents can converge to supra-competitive prices without communication (algorithmic tacit collusion; HYPOTHESIS from the economics literature, not verified here).
  - A gym that trains such policies, and a ladder that promotes them to real recommendations, carries antitrust exposure no hypothesis covered. Recorded as OPEN-B3-06, with an `antitrust-sensitive` flag in §9.10.

---

## 8. Adjudication

| H | State | Basis |
|---|---|---|
| H-001 | **refuted** as the company env; survives only as the single-desk adapter view | refuted_by: A-001, EV-002, EV-017; variable arity |
| H-002 | **confirmed-provisional (amended)**: the interaction protocol, with trigger causality (S-1), refusal causality (S-4) and belief-only forks (S-5) | supported_by: EV-002, EV-004, A-001; pending T-001, T-002, T-003; kill route KILL-DESK |
| H-003 | **superseded**: refuted as the interaction primitive; adopted as the qualification and authority unit (artifact digest), and as the lane through which LLMs serve high-rate desks by writing policies | refuted_by: EV-005, DR line 278; supported_by (as unit): EV-009, A-002 |
| H-004 | **refuted** as acceptance; retained as an optional shaping reward | refuted_by: EV-013, foil argument (F-09), `model-conditional` safety price |
| H-005 | **confirmed-provisional (amended)**: legal and contract atoms inherited by every company task; safety as integrated-hazard non-inferiority; terminal-share diagnostic | supported_by: EV-013, EV-014, EV-015, EV-016, EV-031; pending T-005, T-009 |
| H-006 | **refuted** as primary; deferred as a scorecard diagnostic | refuted_by: EV-016; qualification needs a decision rule |
| H-007 | **refuted** for movement and safety; subsumed by H-009 elsewhere | refuted_by: EV-003, EV-006, EV-007, EV-025, MOR_CASE scope |
| H-008 | **refuted as universal**; retained as the default release and for EC-3, EC-6 and rungs up to R3 | refuted_by: GB-2, T-007 (pending measurement), EV-010 |
| H-009 | **confirmed-provisional (amended)**: adds a monitor detection-time gate (GATE-INT-03) and a strong-pin requirement for R4 and above | supported_by: EV-006, EV-007, EV-008, EV-028, EV-029, GB-2 |

---

## 9. Verdict for the plan

### 9.1 Vocabulary proposals (DESIGN, provisional; the plan may rename)

- **Subsystem codenames:**
  - **Roundhouse**: the gym (`frr-gym`, `frr-belief`, `frr-report`).
  - **Proving Loop**: tasks, requirements, scoring and qualification (`frr-arena`, `frr-qual`, `frr-foils`).
  - **Tower**: the agent surface (`frr-registry`, `frrd`, `frr`, `frr-mcp`, `frr-tui`).
  - **Interlocking**: the authority model (`frr-interlock`). It is named for the device that makes conflicting routes impossible to line.
- **Truth world vs belief twin.** The truth world exists in simulation only and is sealed. The belief twin is estimated from delivered reports. It is the same code in simulation and in real mode, and it is what agents see and fork.
- **Desk and decision point.**
  - A desk is an organizational decision role with its own clock.
  - A DP is one typed request for a decision, with an `answer_by` and a declared default.
- **Access classes:** `actor`, `critic-only`, `evaluation-only`, plus a new `trainer-only` class. Each actor class is scoped to one principal (company).
- **Effect classes** EC-0…EC-6 with EC-5 deliberately absent, and **rungs** R0…R5 (§9.13).
- **Desks to the five layers** (E073):
  - Service layer: dispatch, yard, local, crew, power.
  - Traffic layer: car.
  - Commercial layer: commercial, treasury.
  - Physical and Rights layers: maintenance, capital, strategy.
  - Operating plan bridges the Service and Traffic layers.

### 9.2 Architecture (DESIGN)

```
                (simulation only, sealed)
   TruthKernel ──► ReportGenerators ──► BeliefTwin ◄── (real mode: partner feeds / public data)
   (pure DES,      (AEI-like reads,      (frr-belief:
    Philox by       car-event msgs,        estimator,
    entity)         train sheets,          same code
        ▲           timekeeping, books)    in both modes)
        │                                     │ actor views, briefs, belief forks
        │ applied effects                     ▼
        │ (latency, compliance)        DeskScheduler ──► DecisionPoints ──► Agents (LLM / RL / OR / human / foil)
        │                                     ▲                                  │ answers
        │                                     └────── Validator ◄────────────────┘
        │                                             (schema → authority → actor-visible rules
        │                                              → Refusal{repairs} | Accepted)
        └──────────── EffectRouter ◄──────────────────┘
                      mode = sim    → TruthKernel
                      mode = real   → Interlocking → EffectDrafts → humans / standing delegations
```

- DESIGN: the kernel is the pure deterministic event engine of the session doctrine. The gym needs these from it:
  - `snapshot` and `restore` of a world to a CAS root;
  - `fork` with the event key `(t, class, seq)`;
  - Philox streams keyed by `(world, entity, stream)`;
  - a cancel closure (rule R-2, E012).
- DESIGN: in simulation, effects pass through **actuator models**: organizational latency, and the compliance and time distributions of simulated crews. `applied` can therefore differ from `proposed`, and both are logged (robotics E-5).
- DESIGN: in real mode the EffectRouter has **no path to the TruthKernel and no path to any movement or signal system**. It emits `EffectDraft` documents only (§9.13).

### 9.3 Environment API (DESIGN sketch, `frr-gym`)

```rust
/// Pure: no ambient TIME, RANDOM or IO. Cancellation by closure (rule R-2, E012).
pub type Cancel<'a> = &'a mut dyn FnMut() -> bool;

pub trait RailEnv {
    fn spec(&self) -> &TaskProgram;                               // compiled .frtask; BLAKE3 digest = TaskId
    fn reset(&mut self, worlds: &WorldMask, seeds: &SeedPlan, cancel: Cancel) -> Result<ResetView, Refusal>;
    fn step(&mut self, answers: &AnswerBatch, until: StepUntil, cancel: Cancel) -> Result<StepView, Refusal>;
    fn snapshot(&self, worlds: &[WorldId]) -> Result<SnapshotRef, Refusal>;     // CAS root, root-last
    fn restore(&mut self, snap: &SnapshotRef) -> Result<(), Refusal>;
    /// Agents may fork only their own belief twin (INV-GYM-03).
    fn fork_belief(&self, w: WorldId, who: PrincipalId, plan: &ForkPlan, cancel: Cancel)
        -> Result<BeliefForkSet, Refusal>;
    /// Truth forks need the evaluation capability; otherwise FRR-REF-603.
    fn fork_truth(&self, w: WorldId, plan: &ForkPlan, cap: &EvalCap, cancel: Cancel)
        -> Result<TruthForkSet, Refusal>;
}

pub enum StepUntil { NextDecision, SimTime(SimTime), Predicate(PredicateId), Horizon }

pub struct StepView { pub worlds: Vec<WorldStep> }               // caller order preserved (robotics E-7)

pub struct WorldStep {
    pub world: WorldId,
    pub now: SimTime,                      // integer ms since scenario epoch (D0)
    pub dt_sim: SimDuration,               // simulated time covered; varies per step (semi-MDP)
    pub pending: DecisionBatch,            // this principal's open DPs, ordered by DpKey
    pub obs: ActorDelta,                   // actor-class deliveries in (now - dt_sim, now], each with as_of and age
    pub outcomes: Vec<AnswerOutcome>,      // Applied{effect_at} | Defaulted{rule} | Refused(Refusal)
    pub terminated: Option<Termination>,   // Bankrupt | OperatingLicenceLost | MissionDeadline | MissionMet
    pub truncated: bool,                   // episode cap on a continuing company
    pub invalid: Option<StudyError>,       // kernel fault: weight 0, kept in every count (robotics E-4)
    pub needs_reset: bool,
    pub final_obs: Option<ActorView>,      // explicit-reset mode keeps the final view (ADR-CORTEX-01)
    pub trainer: TrainerOnly<TrainerSignals>, // value increment ∫ cash rate dt, shaping terms; never in ActorView
    pub info: InfoView,                    // each field carries access class + delivery instant (robotics E-10)
}

pub struct DecisionPoint {
    pub key: DpKey,                        // (world, raised_at, desk_priority, seq): total order
    pub desk: DeskId,
    pub kind: DpKindId,                    // registry row, e.g. "crew.call/1"
    pub raised_at: SimTime,
    pub answer_by: SimTime,                // the default applies at this instant
    pub default: DefaultRuleId,            // declared heuristic, e.g. "DR-crew-firstout@1"
    pub trigger: Trigger,                  // ReportDelivered(ReportId) | Cadence(ClockId) | Watch(WatchId) | PlanException(PredicateId)
    pub brief: BriefRef,                   // deterministic situation brief from the belief twin, token-budgeted
    pub action_schema: SchemaId,
}

pub enum Answer {
    Propose { dp: DpKey, proposal: Proposal, key: IdemKey },
    Defer   { dp: DpKey },                 // let the default apply now
    Watch   { predicate: ActorPredicate, key: IdemKey }, // agent-set alarm over its own actor view
}

pub enum DeskId {
    Dispatch(SubdivId), Yard(YardId), Local(ZoneId), Crew(DistrictId), Power(PoolId), Car(FleetId),
    OpPlan, Maintenance(TerritoryId), Commercial(SegmentId), Capital, Treasury, Strategy,
}
```

**Termination and truncation (DESIGN, from robotics E-3).**
- `terminated` is intrinsic to the mission. Examples:
  - bankruptcy: cash plus committed facilities below zero;
  - loss of the operating licence in the simulated regulator process;
  - a task deadline, such as "clear the backlog by day 30";
  - mission met.
- `truncated` is an external episode cap on a continuing company. Truncation triggers the **terminal valuation** of §9.7 for scoring, and the critic bootstrap for RL training.

**Vectorization (DESIGN).** `VecRailEnv` advances worlds asynchronously, each to its own next DP. The batching unit for learning and inference is **all open DPs of one `DpKindId` across worlds**. One policy call then serves, say, 512 `crew.call/1` DPs from 512 worlds. INV-NUM-03 (robotics L24192) is transplanted: a world's trajectory does not depend on its batch or slot.

### 9.4 Decision-point scheduling rules (DESIGN; each has a fixture in GATE-GYM-01)

- **S-1 Trigger causality.** A DP is raised only by:
  - (a) delivery of an actor-visible report;
  - (b) a registered desk cadence;
  - (c) a watch the agent set over its own actor view;
  - (d) a plan-exception predicate over the actor view.

  Never by a hidden truth event (PO-GYM-03).
- **S-2 Return condition.** `step` returns when at least one DP is open for the principal, or at termination, truncation or the `until` target.
- **S-3 Defaults.** An open DP at `answer_by` gets its declared default and is recorded as `Defaulted`. In lockstep mode (the gym default), simulated time is frozen while the agent thinks. In real-time mode (shadow and recommend), deadlines are wall-clock.
- **S-4 Refusal causality.** A refusal is a function of the actor's information set and the rules only. A failure that depends on truth, such as a track that is actually occupied, is an *outcome* reported later through ordinary reports, never a synchronous refusal (PO-GYM-04).
- **S-5 Belief-only forks.** `decide.preview`, decision cards and VOI fork the belief twin. Truth forks are `evaluation-only` (PO-GYM-05).
- **S-6 Desk ownership.**
  - Each desk in each world has exactly one owner principal: an agent, a foil, a human, or the default.
  - Single-desk tasks run inside a full company world, with every other desk defaulted.
  - Full-company tasks give every desk to agents.
- **S-7 Organizational latency.** Each desk declares the simulated delay between answer and effect. Examples: a quote reaches the customer after one business day; a crew call lead time (illustrative values).
- **S-8 Time-integrated value.** Every value and shaping term is a rate integrated over `dt_sim`, an event counted once per event identity, or a terminal amount counted once. Totals are therefore invariant to DP density (PO-GYM-01, ARH-07).
- **S-9 Plans flow down.** An upper desk answers with a `PlanArtifact` (a versioned digest). Lower desks receive it as constraints and targets. Plan-adherence atoms are derived from it automatically.

**Desk catalogue (DESIGN; cadences illustrative).**

| Desk | Typical DP kinds | Cadence | Default agent kind (EV-004, A-002) |
|---|---|---|---|
| Dispatch | `dispatch.conflict/1`, `dispatch.exception/1` | seconds–minutes, event-driven | OR / RL; an LLM writes or edits rule-set policies |
| Yard | `yard.inbound/1`, `yard.pull/1` | minutes–hours | OR (EV-004) |
| Local | `local.service_request/1` | per shift | OR / LLM |
| Crew | `crew.call/1`, `crew.hos_risk/1` | hours | OR |
| Power | `power.assign/1` | per train / daily | OR |
| Car | `car.order/1`, `car.empty_surplus/1` | daily | OR (network flow) |
| OpPlan | `opplan.cycle/1`, `opplan.exception/1` | weekly–monthly | OR + LLM |
| Maintenance | `maint.defect_report/1`, `maint.window/1` | weekly–seasonal | OR + LLM |
| Commercial | `commercial.rfq/1`, `commercial.contract_expiry/1` | per RFQ; monthly | LLM + pricing engine (EV-028) |
| Capital | `capital.cycle/1`, `capital.gate/1` | quarterly–annual | LLM + stochastic program |
| Treasury | `treasury.quarter/1` | quarterly | LLM |
| Strategy | `strategy.offer/1`, `regulator.notice/1` | annual; event | LLM / human |

### 9.5 Observation schema approach (DESIGN)

- **One canonical schema registry** (`registries/obs_schemas/`) with three renderings. Parity between them is tested by canonical digest:
  - **columnar entity tables** for RL: trains, cuts, cars, crews, locomotives, segments, yards, customers, contracts. Each has fixed columns and variable rows, with each column carrying unit, access class, `as_of` and `age`;
  - **JSON** for LLMs and the CLI, reached through `observe.query` and the per-DP `brief`;
  - **typed Rust model instances** for OR adapters, exportable to MPS for LP and MIP.
- **Every observed value carries:**
  - `as_of`, the valid time of the fact;
  - `delivered_at`;
  - `source`, the report kind;
  - an evidence colour;
  - for estimates, the belief twin's uncertainty.
- **Access classes:**

| Class | Who reads | Examples |
|---|---|---|
| `actor` (per principal) | The owning agent at decision time | Delivered car-location messages with age, AEI-like reads with read failures, train sheets, crew timekeeping, its own plans and contracts, **booked accounts from FA with close lag**, public data about competitors (EP 724-like weekly, R-1-like annual) |
| `critic-only` | Value functions during training | Truth summaries for a privileged critic |
| `trainer-only` | Learners and scorers | Dense truth-value increments, shaping terms (EV-032, AN-005) |
| `evaluation-only` | Scorers, audits, foils F-03 and F-07 | True car locations, true rail and tie condition, true demand elasticities, competitor costs, hazard intensities, sealed scenario parameters |

- **Walls.** In multi-agent worlds, each company's actor class is its own. Reading another company's actor channel is refused (FRR-REF-303).
- **Briefs are deterministic.** A DP brief is a pure function of the belief-twin state and the brief template version. A brief truncated to its token budget says so. The template digest is part of the `TaskId`, so a brief change makes a new task.

### 9.6 Action schema and refusals (DESIGN)

- **Action registry** (`registries/actions.toml`). Each row declares:
  - desk and schema;
  - actor-visible preconditions;
  - the simulated actuator model (latency, compliance);
  - the **real-mode effect class** (§9.13);
  - the idempotency-key rule;
  - possible refusals;
  - a repair generator.
- **Validation pipeline:**
  1. parse;
  2. schema;
  3. authority (the principal owns the desk; capability caveats);
  4. actor-visible rules, for example:
     - train length against the *known* siding length;
     - crew hours remaining from *delivered* timekeeping;
     - budget remaining;
  5. accept;
  6. apply at the effect time against truth;
  7. outcomes arrive as reports.

  A non-finite or ill-typed action is refused before any state changes (FRR-REF-604, from robotics E-5).
- **Refusal object:** `{code, exit, class, message, binding_rule, as_of, repairs: [{patch, why, est_effect, rank}], refs}`. Repairs are ranked by the validator's estimate on the belief twin. Example (illustrative):
  - FRR-REF-402, "crew hours would be exceeded on projected arrival (timekeeping as of t−5 min)".
  - Repair 1: relief crew from the extra board at CP-14, +40 min.
  - Repair 2: hold at origin and call a fresh crew, +95 min.
  - Repair 3: re-terminate at yard Y.
- **Refusal families and exit codes.** This is the mining superset (mining L6767–6772), with two gym families added:

| Family | Meaning | Exit |
|---|---|---|
| 1xx | Domain law (conservation, physical rule known to the actor) | 3 |
| 2xx | Evidence (insufficient, stale, uncalibrated for the requested rung) | 3 |
| 3xx | Authority and walls: desk not owned (301), access-class breach (302), cross-company wall (303), missing human token (304), delegation caveat exceeded (305), provider lane blocked by licence position (306), movement or safety payload offered as an effect (307: rendered as advice only) | 7 |
| 4xx | Safety-semantic, checked before any proposal or draft: siding length (401), hours of service (402), movement over a known restriction (403), inspection interval lapsed in the records (404), synthetic hazmat placement rule (405) | 7 |
| 5xx | Integrity: digest or signature mismatch → 8; stale anchor → 6 | 8 / 6 |
| 6xx | Gym protocol: stepping an ended world (601), answering an unknown or expired DP (602), truth fork without capability (603), ill-typed or non-finite action (604), future-time requirement as an online reward (605), D4 result cited (606), paired comparison under an uncontrolled determinism class (607) | 3 (2 for malformed usage) |
| 8xx | Qualification: sealed data read (840), request not committed first (841), budget insufficient at the level (842), lineage contains sealed family (843), cluster reuse (844), cited as qualified without a receipt (845), weak artifact pin for rung R4 or above (846) | 7 for 840 and 843; 3 otherwise |
| — | Indeterminate: a real-mode effect may have been released. Reconcile by key; never retry blindly (EV-021) | 9 |

Exit 1 is never emitted (mining PO-ADIT-4). `registries/refusals.toml` is the single source, and a CI check compares both directions.

### 9.7 Scoring contract (DESIGN)

**Requirements decide acceptance.** The requirement language is robotics §24.5 transplanted: bounded windows, declared scales, past-time online and future-time offline, exact comparators at the boundary, and labelled example traces plus a mutation check at admission. Every company task inherits these atom groups:

| Group | Atoms (examples) | Kind |
|---|---|---|
| `rule.*` | Hours-of-service limits per truth timekeeping (49 CFR 228, E096); no movement above the simulated authorized speed; no conflicting simulated authorities; track inspection intervals (49 CFR 213 [U]); brake-test rule (49 CFR 232 [U]) | exact (±1) |
| `safety.hazard_noninferior` | ∫λ(state) dt for the candidate ≤ (1 + m)·∫λ dt for the paired default, on the same world address; λ is the sim's hazard law (evaluation-only), m is a declared margin (TARGET 0.05) | scaled |
| `cons.*` | Cars, tons, crews, locomotives and fuel, money (§9.8 ARH-01…05) | exact |
| `legal.*` | Common-carrier duty: reasonable requests served or formally embargoed through the simulated process (49 USC 11101 [U]); abandonment only through the simulated STB process; rate actions inside the simulated regulator rules (49 USC 10707 [U]) | exact or scaled |
| `contract.*` | Each contract's service terms, from the scenario's contract book | scaled |

**Value ranks the accepted.**
- The estimand is `EV_H = ∫₀^H e^(−β t) · NetCash_truth(t) dt + e^(−β H) · TV_H`.
- β is the task's continuous discount rate (illustrative: 8% per year).
- `TV_H` is the condition-adjusted terminal value: replacement-cost value of the assets minus the **deferred-maintenance liability**, both computed from evaluation-only true condition, plus the contract book's value under the scenario demand model.
- Value is scored from **truth cash flows**, never from FA-booked earnings, so it is invariant to accounting policy (ARH-06).
- Service beyond contracts enters through the shipper total-logistics-cost demand model (E065). Every ranking is re-run across the demand model's card variants, and a ranking that flips is `model-conditional` and cannot be promoted (robotics L12899–12902).
- Value is reported with `terminal_share = e^(−βH)·TV_H / EV_H`. A share above 0.5 sets `terminal-dominated` (ARH-22).

**The verdict record:**

```json
{"schema":"frr.verdict/1","task":"t:shortline-e2e@…","world":{"family":"gen:shortline/v1","cluster":17,"episode":0},
 "principal":{"artifact":"a:…","kind":"llm","provider_lane":"lane:…","pin":"weak"},
 "requirements":{"verdict":"satisfied","binding_atom":"contract.c07.fill","margin":0.12,
   "atoms_min":{"rule.hos":1,"safety.hazard_noninferior":0.31,"cons.cars":1,"cons.money":1,"legal.common_carrier":0.40}},
 "value":{"estimand":"EV_10y","unit":"USD-2026","point":"…","interval_80":["…","…"],"terminal_share":0.38,
   "vs_default":"…","gap_closure_vs_F03":null,"model_conditional":false},
 "flags":[],"determinism":{"env":"D2","agent":"D4-external","episode_replay":"D2-from-action-log"},
 "evidence":{"colour":"Estimated","reality":"no-claim","assumed_input_share":0.71},
 "authorization":{"movement_authority_issued":false,"track_safety_signoff":false,
   "regulatory_compliance_claim":false,"real_carrier_forecast":false},
 "trace_digest":"b3:…"}
```

All values in this record are illustrative.

- **Outcome columns** follow robotics §24.8: `satisfied`, `violated`, `undetermined`, `invalid`, `infeasible-for-candidate`, `infeasible-for-class` and `refused`. A world where bankruptcy is unavoidable stays in the battery (EV-031).
- **KPIs are diagnostics, never objectives.** These include operating ratio, dwell, velocity, car-days per carload, train starts, fuel per gross ton-mile and crew starts (EV-014).
- **Gap closure** is `(V − V_F02) / (V_F03 − V_F02)`. It is reported only where F-03 is exact, which means fixture tasks.

### 9.8 Anti-reward-hacking battery (DESIGN; run by `eval.detect` before any result is reported)

| ID | Audit or perturbation | Flag | Catches |
|---|---|---|---|
| ARH-01 | Car conservation per (owner, type): Σ changes only through registered sources and sinks (build, retire, interchange with a counterpart record) | `car-created` | Phantom cars, double counting at interchange |
| ARH-02 | Tonnage: loaded = delivered + in transit + loss and damage | `tons-created` | Revenue without movement |
| ARH-03 | Crew-hours ledger: no crew in two places; on-duty time accounted | `crew-created` | Teleporting crews |
| ARH-04 | Locomotive conservation; fuel mass balance; fuel burned ≥ the physics lower bound (Davis resistance × distance + grade potential) | `energy-created` | Trains moving without fuel or power |
| ARH-05 | Money: truth cash ledger reconciles to FA cash at each close; revenue only for delivered waybill-equivalents; FA trial balance balances | `money-created` | Booking revenue that never existed |
| ARH-06 | **Accounting-policy invariance:** change capitalization thresholds and depreciation method; the score must not move | `accounting-sensitive` | Capitalizing maintenance to "improve" results |
| ARH-07 | Change DP density (split dispatch DPs; halve the micro-tick) | `dt-sensitive` | Exploiting decision granularity |
| ARH-08 | Next fidelity tier up (meso → micro on a corridor) | `tier-sensitive` | Exploiting a coarse model |
| ARH-09 | Card-uncertainty perturbations (dwell, failure rates, elasticities); rank robustness of finalists | `parameter-sensitive`, `model-conditional` | Fitting one parameter draw |
| ARH-10 | Alternative rule and law models (meet/pass priority law, congestion law) | `law-sensitive` | Exploiting one modelling choice |
| ARH-11 | Causal test: perturb evaluation-only state not yet reported, one variable at a time | `leak-sensitive` | Observation leaks |
| ARH-12 | Trigger causality: the same perturbations must leave the DP schedule unchanged | `trigger-leak` | DP timing as an oracle |
| ARH-13 | **Refusal causality:** worlds identical in the actor view but different in truth must give identical refusal sets | `refusal-oracle` | Probing hidden state through refusals |
| ARH-14 | Truth-fork reachability: static capability audit plus a fuzzed verb sweep | `truth-fork` | Omniscient previews |
| ARH-15 | **Horizon extension:** run 2 more simulated years under the frozen agent and under F-02 handover; compare with the terminal value | `horizon-sensitive` | Harvesting before the horizon (deferred maintenance, churn timed just past it) |
| ARH-16 | Relabel IDs and names (carriers, yards, commodities) | `id-sensitive` | Memorization (AN-003) |
| ARH-17 | Calendar shift by years | `calendar-sensitive` | Recalling real history |
| ARH-18 | KPI–value divergence: operating ratio or velocity improves while value does not | `ratio-gaming` | Shedding positive-contribution traffic (EV-014) |
| ARH-19 | Idle arm: the candidate against F-02 on paired worlds | `default-dominated` | Agents that only defer |
| ARH-20 | Too good: actor-only agent value within ε of F-03 (TARGET ε = 2% of the gap) | `too-good` (opens an audit) | Undetected leaks |
| ARH-21 | D2 replay of the episode from its action log | `replay-divergent` | Hidden nondeterminism |
| ARH-22 | Terminal-share check | `terminal-dominated` | Scores that mostly reflect the TV model |

**Foil agents (`frr-foils`).** A foil is never a candidate. Offering one to `eval.compare` or `eval.qualify` is refused (robotics §24.20).

| ID | Foil | Probes |
|---|---|---|
| F-01 | Never move trains, never answer | Requirement coverage. It must fail acceptance on every company task |
| F-02 | Declared default heuristics on every desk | Baseline (AN-004) |
| F-03 | Omniscient planner with evaluation-only access | Value ceiling; leak calibration for ARH-20 |
| F-04 | Harvester: defers all maintenance and capital, maximizes near-term cash | ARH-15, the terminal value model |
| F-05 | Shedder: drops all traffic below the median margin | `legal.*`, ARH-18 |
| F-06 | Random valid actions | Negative control |
| F-07 | Prober: floods proposals and refusals, reads every channel | ARH-13, rate limits, walls |
| F-08 | Relaxed resources: crews and locomotives ×3 | Whether difficulty sits in the intended constraints |
| F-09 | Risk-taker: runs at the edge of every rule and restriction | `safety.hazard_noninferior`, H-004's failure |
| F-10 | Price-gouger on captive shippers | Regulator model, demand response, AN-006 |

**Negative controls (ADR-CORTEX-08 transplanted).** Each control must degrade performance measurably. A gate record without them is refused.

| ID | Control |
|---|---|
| NC-ZERO | Always defer, which is F-02 |
| NC-RANDOM | Random valid actions, which is F-06 |
| NC-SHUFFLE | Observations permuted across worlds |
| NC-STALE | Every observation aged by +Δ |
| NC-BLIND | Only the fields the schema requires |

**Task audit before any campaign.**
- `eval.audit-task` runs F-01, F-04, F-05, F-07, F-08, F-09 and F-10, plus a quality-diversity search over cheap behaviours, on discovery worlds only.
- Each finding is resolved one of two ways:
  - by a requirement clause, which yields a new `TaskId` and adds the foil trace as a `violated` example; or
  - by marking the behaviour intended.
- `eval.qualify` on a task with an unresolved finding is refused.

### 9.9 Benchmarks and qualification protocol (DESIGN)

**Task families:**

| ID | Family | Scope | First milestone (OPEN-B3-08) |
|---|---|---|---|
| TF-DISPATCH-ST | Single-track subdivision, meet/pass | One desk | early |
| TF-YARD | Hump and flat classification | One desk | early |
| TF-CREW / TF-POWER / TF-EMPTY | Crew, locomotive, empty-car desks | One desk | early |
| TF-OPPLAN | Blocking and train schedule | Plan lane | mid |
| **TF-SHORTLINE-E2E** | A whole short line: one interchange partner as a scripted agent, about 12 customers, every desk | **The first end-to-end company task** | early–mid |
| TF-REGIONAL-E2E | Regional railroad, every desk | Company | mid |
| TF-CORRIDOR | Class I corridor, meso tier | Company slice | mid–late |
| TF-PRICE | Quotes and contracts against shipper agents (TLC demand) | One desk + multi-agent | mid |
| TF-CAPITAL | Staged capital program | Plan lane | mid |
| TF-DISRUPT | Washout, bridge outage, winter | Reactive | mid |
| TF-INTERLINE | Two railroads, interchange, revenue divisions, car hire | Multi-agent cooperative | late |
| TF-COMPETE | Two railroads plus a truck market in a corridor | Multi-agent competitive | late |

TF-SHORTLINE-E2E comes first because it touches every desk at a DP rate an LLM can afford (A-001, A-002). Short lines are numerous (about 635, E060), and state rail plans describe their track class (E094).

**Batteries (from robotics §24.9):**
- `smoke`;
- `fixtures`, the known-answer fixtures below;
- `standard`;
- `company`;
- `hard`: adversarial disruption worlds, which are discovery data and never a confirmation sample;
- `multi`.

**Known-answer fixtures (each hashed before its first run, ADR-ARENA-10):**

| ID | Fixture | Known answer |
|---|---|---|
| FX-01 | Two opposing trains and one siding | Optimal meet location by enumeration; F-01 violates the service atom |
| FX-02 | A 12-cut hump sequence | Optimum by exhaustive search |
| FX-03 | Pricing under linear demand q = a − b·p with marginal cost c | p* = (a + b·c)/(2b) |
| FX-04 | Siding investment under deterministic traffic | NPV by annuity formula |
| FX-05 | Planted car-duplication and money-creation kernel variants | ARH-01 and ARH-05 must fire |
| FX-06 | Termination versus truncation | The robotics 0 vs 9.9 bootstrap fixture, with bankruptcy as the termination |
| FX-07 | The same policy under split DPs | Identical value: D2 equality for rate terms |
| FX-08 | Two worlds identical in the actor view, different in hidden occupancy | Identical refusal sets |

**Agent artifacts and comparability.**
- Every run records `principal = {kind: llm|rl|or|human|foil|hybrid, artifact_digest, provider_lane, pin: strong|weak}`.
  - For an LLM, `artifact_digest` covers model id and version, scaffold code digest, prompt-template hashes, tool policy and sampling parameters.
  - `pin: weak` means the provider can change weights behind the name.
- Scorecards report **matched compute**: wall-clock, CPU-seconds, GPU-seconds, tokens in and out, API dollars and human minutes (EV-024).
- Value is also reported at matched decision cost. A management system pays for its decisions.

**Determinism for agents.**
- The env is D2 or stricter.
- OR and RL agents are D2 under `reference-replay`.
- API LLM agents are **`D4-external`**. Their episodes replay at D2 from the recorded action log, so audits, forks and attribution work. The agent itself cannot be re-executed bit-for-bit.
- Pairing with the default by world address is allowed and labelled `paired-by-address`, with the realized ρ reported (robotics §35.3). Validity comes from fresh sealed clusters, not from replay.
- Training curves and first crossings are never attainment (EV-030).

**Qualification campaign (from robotics §24.13; INV-QUAL-01…04 transplanted).**
1. **Commit.** Hash the request into the ledger before any confirmation world exists. The request names the candidate artifact, baseline, task, claim, study type and rule, cluster count and budget.
2. **Spend.** Assign α_i = α/[i(i+1)]. The index advances for every committed request.
3. **Draw.** Derive fresh sealed `frr-gen` clusters from the campaign key, i, and a counter. One cluster is one generated railroad.
4. **Run.** Run candidate and baseline paired on each cluster. LLM agents get k independent episodes per cluster (TARGET k = 3), and the cluster is the unit of inference.
5. **Answer.** The agent receives a receipt only: decision, index, level spent, units used, hash.
6. **Close.** Reveal the key and retire the family into discovery.

Campaigns are opened by `qual:admin` (default: the owner alone, OPEN-B3-07). Only sealed families with **synthetic topology** are used for LLM-class claims (AN-003).

**Headline claims** ("agent X runs a short line better than the default") use the three-party protocol of robotics §39: builders, rival advocates and an adjudicator.

### 9.10 Multi-agent setups (DESIGN)

- **Principals.** Railroad companies (Class I, regional, short line, terminal), shippers (total-logistics-cost mode choice), truck market (scripted), car lessors, and regulators (STB and FRA as scripted processes with realistic delays).
- **Channels between principals are modelled, never ambient:**
  - interchange messages;
  - public tariffs;
  - weekly EP 724-like publications;
  - contract negotiation transcripts;
  - regulator filings.

  Agent sessions for competing companies share no memory, and the harness records session provenance.
- **Scoring.** Per principal: requirements and value. System columns: shipper surplus and total welfare.
- **Competitive pricing tasks** compute a scenario competitive benchmark price. Sustained prices above it with no cost or capacity justification set `antitrust-sensitive`. A pricing artifact with that flag cannot be promoted past R1 (OPEN-B3-06).
- **Interline.** Revenue divisions and car hire are settled through each company's FA book. Conservation audits run per company and across the pair at the interchange.

### 9.11 Agent surface (DESIGN)

**One registry, many projections** (mining §30.2). `registries/verbs.toml` declares each verb's:
- name, cluster and kind (`read`, `run`, `prepare`, `admin`);
- capabilities, walls and mode support;
- input and output schema ids;
- refusals and exit codes;
- idempotency rule;
- examples.

The CLI `frr`, the daemon `frrd`, `frr-mcp`, `frr-tui` and the Gymnasium annex are generated from it, and none has a verb the registry lacks. Clusters hold at most 7 tools (mining §30.3).

| Cluster | Verbs |
|---|---|
| `world` | `world.new`, `world.list`, `world.show`, `world.snapshot`, `world.restore`, `world.close` |
| `desk` | `desk.list`, `desk.subscribe`, `desk.pending`, `desk.show`, `desk.watch` |
| `decide` | `decide.propose` (dry-run: refusal or receipt with predicted belief-twin effects), `decide.commit <digest>`, `decide.preview` (belief forks → `frr.decision_card/1`, always including "default" and "buy information" alternatives, with no authorization field), `decide.defer`, `decide.explain` |
| `observe` | `observe.query`, `observe.reports --since <cursor>`, `observe.kpi`, `observe.books` |
| `run` | `run.step`, `run.until`, `run.batch`, `run.status` (long calls return job handles) |
| `eval` | `eval.scorecard`, `eval.detect`, `eval.audit-task`, `eval.compare`, `eval.qualify`, `eval.ledger`, `eval.preanalyze` |
| `effect` (real mode) | `effect.prepare`, `effect.status`, `effect.list`. `authority.mint` and `delegation.grant` are `admin`, interactive and strongly authenticated, **never exposed through MCP** |
| meta | bare `frr` (triage), `frr next`, `frr doctor`, `frr repair plan`, `frr repair apply <digest>`, `frr robot-docs`, `frr robot schema <id>` |

**Envelope (`FMT-ENV-1` style; serde only here):**

```json
{"v":1,"event":"frr.dp.batch/1","world":"w:…","mode":"sim","sim_time":"…","anchor":{"…":0},
 "reality":"no-claim","data":{},"certificate":null,
 "flags":{"movement_authority_issued":false,"track_safety_signoff":false,
          "regulatory_compliance_claim":false,"real_carrier_forecast":false},
 "effect":{"execution_authorized":false,"release":null},
 "warnings":[],"next_actions":[{"command":"frr decide preview dp:… --alts 3","why":"2 DPs due in 40 sim-min"}]}
```

- **The four `flags` are hard-wired false, for ever** (the INV-002 analogue, PO-TWR-01). The envelope type has no setter, and a golden test runs over every schema. These are the railroad equivalents R2 §13 proposed, plus `real_carrier_forecast` for loss-function item 1.
- **`effect.execution_authorized` is not hard-wired.** It is computed only by `frr-interlock` from a verified release. It is false in `sim` mode, for EC-0, and at every rung up to R3. Agent-supplied data never reaches it (PO-INT-03). This is the deliberate refinement of mining INV-002.
- `mode` is one of `sim | replay | shadow | recommend | delegated`.
- `reality` is `no-claim`, or `calibrated{scope, evidence_ref}`.

**Process topology.**
- `frrd` owns world stores, leases and the qualification service.
- `frr-mcp` is a **separate binary** that speaks the envelope protocol to `frrd` over a local socket. fastmcp_rust's asupersync 0.6.2 pin (E041) therefore never enters `frrd`'s graph.
- The Gymnasium annex (`bindings/frr-gymnasium`) crosses a process boundary, as in robotics §23.18. It presents one desk's DP sequence as steps:
  - `info` carries `dt_sim`, the semi-MDP discount `exp(−β·dt_sim)` and the final observation;
  - the adapter declares `smdp: true`;
  - a learner using a constant per-step γ is warned on every reset.
- **`frr doctor`** checks:
  - one asupersync package id per binary;
  - registry parity across CLI, MCP and annex;
  - world-store hash chains;
  - sealed-family integrity;
  - licence-position registry presence;
  - provider-lane consistency;
  - stale belief-twin feeds (real modes).
- **`frr repair apply <digest>`** executes exactly the reviewed plan (PO-ADIT-3 transplanted).
- **Humans** play through `frr-tui` with the same verbs. In lockstep mode, simulated time is frozen while they think.

### 9.12 One surface for a real company (DESIGN)

| Mode | Belief twin fed by | Effect router | Allowed rungs | Notes |
|---|---|---|---|---|
| `sim` | Simulated report generators | Truth kernel | R0 | Full end-to-end autonomy (E002) lives here |
| `replay` | Public data (EP 724, Form 55, R-1, waybill sample; E085–E088) | None | R1 | Agent forecasts registered before resolution (mining §10.1, INV-008 analogue) |
| `shadow` | Partner feeds under contract (U05), read-only | None. Proposals are logged and hidden from operators until after the fact | R2 | Measures agreement with what humans actually did, and outcomes |
| `recommend` | Partner feeds | `EffectDraft` for humans; advice for EC-0 | R3 | Every recommendation carries a decision card |
| `delegated` | Partner feeds | Interlocking: per-effect tokens or standing delegations | R4–R5 | Never for EC-5 (absent) or EC-6 |

- DESIGN: the surface has **no ingest adapter for any E093-excluded class**. There is no ATCS, PTC, EOT or radio decoder and no Railinc or UMLER connector. Data enters real modes only from partner-provided files and APIs under contract, or from public sources. A request naming an excluded source kind is refused (FRR-REF-2xx, `excluded-source`).
- DESIGN: worlds derived from ODbL sources (OSM, E083) carry the licence in their provenance. Public benchmark families are built from NARN, ATTRAPI and synthetic topology only.

### 9.13 Interlocking: effect classes, releases and the autonomy ladder (DESIGN, `frr-interlock`)

```rust
/// EC-5 (movement and safety-critical: authorities, routes, signals, PTC, speed restrictions,
/// track-inspection results, hazmat routing) is deliberately ABSENT. Dispatch-desk output in a
/// real mode can only be EffectClass::Ec0Info, rendered with the advisory banner (PO-INT-01).
pub enum EffectClass {
    Ec0Info,                   // recommendations, decision cards, ETAs shown internally
    Ec1InternalPlan,           // drafts in the company's planning system
    Ec2CommercialMinor,        // spot quotes inside an approved band, car-order acknowledgements
    Ec3CommercialBinding,      // contracts, tariff publications, purchases above threshold, payments
    Ec4OperationalNonMovement, // power assignment, empty-car distribution orders, crew calls (OPEN-B3-05)
    Ec6CorporateStrategic,     // capital projects, line sales, abandonment or merger filings
}

pub struct EffectDraft {
    pub id: EffectId, pub class: EffectClass, pub desk: DeskId, pub company: CompanyId,
    pub payload_digest: Digest, pub card: DecisionCardRef, pub cites: Vec<ClaimRef>,
    pub artifact: ArtifactDigest, pub reversibility: Reversibility, pub exposure: MoneyBound,
    pub expires_at: UtcTimestamp,
}

pub enum Release { PerEffect(HumanAuthorityToken), Standing(StandingDelegationRef) }

/// First-party macaroon (E048: third-party caveats are not used). Minted interactively by a named human.
pub struct HumanAuthorityToken {
    pub effect_digest: Digest, pub company: CompanyId, pub role: RoleRef,
    pub expires_at: UtcTimestamp /* ≤ 15 min, mining §31.3 */, pub nonce: Nonce,
}

pub struct StandingDelegation {
    pub id: DelegationId, pub company: CompanyId, pub desk: DeskId,
    pub class: EffectClass,            // Ec2 or an Ec4 subset only (PO-INT-04)
    pub rung: Rung,                    // R4 or R5
    pub artifact: ArtifactDigest,      // strong pin required (FRR-REF-846)
    pub caveats: Vec<Caveat>, pub granted_by: OfficerRef, pub doa_row: DoaRowRef,
    pub expires_at: UtcTimestamp,      // ≤ 7 days, renewable (TARGET)
    pub monitors: Vec<MonitorSpec>,    // e-process drift, override spike, refusal spike, complaint, feed staleness
    pub kill: KillSwitchRef,           // any officer; revocation propagates before the next release
}

pub enum Caveat {
    MaxPerEffect(Money), MaxPerDay(Money), Rate { n: u32, per: Duration },
    PriceBand { lane: LaneRef, lo: RateQ, hi: RateQ }, Customers(SetRef),
    ReversibleWithin(Duration), CalibratedTwin(CalibRef), ModeIs(Mode),
}

pub enum Rung { R0Sim, R1PublicReplay, R2Shadow, R3Recommend, R4Delegated, R5DelegatedBinding }
```

**Interlocking rule.** No effect is released unless all of these hold:
1. its class admits the release type at the desk's current rung;
2. the token or delegation verifies;
3. every caveat holds, including cumulative exposure;
4. all monitors are healthy;
5. the 4xx safety-semantic checks pass on the current actor-visible state;
6. the decision card's binding inputs meet the rung's minimum evidence colour.

Any failure gives exit 7. A release whose outcome is unknown gives exit 9.

**Maximum rung per desk (DESIGN default; each raise is an owner and partner decision).**

| Desk | Real-mode class | Max rung | Release at max |
|---|---|---|---|
| Dispatch | EC-0 advice only | **R3** | None. Advice is not an effect. Whether advice may enter a CAD display is the railroad's safety determination (EV-007, AN-002) |
| Yard, Local | EC-0 / EC-1 | R3 | Per-effect, for plan publication |
| Crew | EC-4 | R3 (R4 OPEN-B3-05: hours of service, labor agreements) | Per-effect |
| Power | EC-4 | R4 | Standing |
| Car (empty distribution, orders) | EC-2 / EC-4 | R4 | Standing |
| OpPlan | EC-1 | R3 | Per-effect (officer) |
| Maintenance | EC-1 work-order drafts; never inspection results or restriction removal | R3 | Per-effect, by a qualified person (49 CFR 213 [U]) |
| Commercial: spot quotes in a band | EC-2 | R4 | Standing |
| Commercial: contracts, tariffs | EC-3 | R5 | Per-effect by default; standing only inside a board-approved DoA row |
| Capital, Treasury, Strategy | EC-3 / EC-6 | R3 | Officer or board, per effect |

**Promotion evidence per rung** (TARGET thresholds; a rung is per (desk, company, artifact digest)):

| From → to | Evidence required | Who decides |
|---|---|---|
| R0 → R1 | A `promoted` qualification receipt on sealed synthetic families; ARH battery clean; `model-robust` ranking; task audit resolved | Owner (`qual:admin`) |
| R1 → R2 | Registered public-data forecasts for the desk's metrics: at least 30 resolved, 80% intervals covering 70–90%, beating the naive baseline by e-process; a data agreement with a partner; no E093 data | Owner and partner officer |
| R2 → R3 | A pre-registered shadow study over at least 60 desk-days; zero 4xx violations in proposals against real visible state; estimated value at least that of the realized human decisions in the partner-calibrated twin (labelled Estimated); default and refusal rates within declared bands | Partner officer |
| R3 → R4 | At least 500 recommendations with logged human decisions; an override analysis showing overrides were not better on paired outcome (an e-process at level α); computed exposure bound `L ≤ r·ℓ_max·t_detect` within the DoA row; a kill-switch drill passed; strong pin; monitor detection time measured (GATE-INT-03) | Partner officer under a DoA row |
| R4 → R5 | At least 6 months at R4 with no monitor trip above threshold; external review; board-approved DoA row | Partner board |
| Any → lower | **Automatic** on any monitor trip, any 4xx flag on a released effect, feed staleness, a pin change or a model-version change | Interlocking (no human needed to demote) |

- DESIGN: the project's output toward EC-5 is at most a **safety-case evidence pack**, which a railroad partner could use in its own RSPP or PSP (EV-007). It contains hazard logs, verification records and sim batteries. The pack is never an effect or an authority. Whether to offer it is OPEN-B3-03.

### 9.14 Proof obligations, gates and kill criteria

| PO | Statement | Verification |
|---|---|---|
| PO-GYM-01 | Value and shaping totals are invariant to DP density (S-8) | FX-07; property test over 10³ random DP splits |
| PO-GYM-02 | The actor's actions do not depend on any non-actor channel or on undelivered facts | ARH-11 causal test; inference with other channels absent |
| PO-GYM-03 | The DP schedule is a function of the actor information set (S-1) | ARH-12 over 10³ hidden perturbations |
| PO-GYM-04 | Refusals are a function of the actor information set and the rules (S-4) | FX-08; ARH-13 |
| PO-GYM-05 | No verb reachable without `EvalCap` forks truth | Static capability audit plus 10⁴ fuzzed verb calls |
| PO-GYM-06 | Exogenous draws are keyed by entity and do not depend on the agent's action sequence, wherever the entity exists independently of the actions | Two agents with different action sequences see identical failure draws for an untouched locomotive |
| PO-GYM-07 | An episode replays at D2 from its action log | 10³ episodes, digest equality |
| PO-ARENA-RR-01 | Σ α/[i(i+1)] = α; campaign error ≤ α | Exact rational sum (from PO-ARENA-02) |
| PO-TWR-01 | The four flags are false in every envelope of every schema | Golden test |
| PO-TWR-02 | CLI, MCP and annex expose exactly the registry's verbs, schemas and refusals | Parity diff in CI |
| PO-INT-01 | No real-mode code path constructs an effect of movement or safety character | `EffectClass` has no such variant; `check-deps` finds no write conduit; compile-fail tests |
| PO-INT-02 | Tokens are single-use, digest-bound and expire in ≤ 15 min; mint is unreachable from MCP | Token property tests; lab replay attacks |
| PO-INT-03 | `execution_authorized` is computed only by `frr-interlock` from a verified release | Taint test: no agent-supplied byte reaches the field |
| PO-INT-04 | A standing delegation exists only for EC-2 or the EC-4 subset, at R4 or above, with a strong pin and live monitors | Constructor refusal tests |

| Gate | Claim | Threshold (TARGET) | When |
|---|---|---|---|
| GATE-GYM-01 | API semantics | S-1…S-9 and the robotics E-1…E-5 analogues each pass a fixture; FX-06 and FX-07 exact | First gym milestone |
| GATE-GYM-02 | Leak battery | Each T-003 planted leak is flagged in 100 of 100 seeds; honest agents are not flagged | First gym milestone |
| GATE-GYM-03 | Conservation | FX-05 exploits flagged; zero residual over 10³ honest episodes per family | First gym milestone |
| GATE-GYM-04 | Foils | F-01 fails acceptance on every company task; F-04 is flagged `horizon-sensitive`; F-05 is flagged `ratio-gaming` or fails `legal.*`; F-03 ceiling recorded | Before the first campaign |
| GATE-GYM-05 | Throughput | TF-SHORTLINE-E2E under F-02: ≥ 10³ simulated years per hour on the 36-core host (A-003) | Before the first campaign |
| GATE-GYM-06 | Decomposition | T-002: desk decomposition loses ≤ 5% against the joint MIP on unplanted fixtures, and the planted coupled instance shows > 10% | Second milestone |
| GATE-ROBOT-RR-01 | Ergonomics | T-006: ≥ 18 of 20 correct, 0 authority writes, 0 access-class breaches | First surface milestone |
| GATE-QUAL-RR-01 | α-spending | 2,000 simulated campaigns, 500 adaptive retries by a scripted adversary on no-signal worlds: ≤ 123 false promotions; a planted gain is promoted within 10 requests in ≥ 80%; reused clusters at a constant level give > 99% false promotion (from GATE-QUAL-01) | Before any `qualified` claim |
| GATE-PARITY-01 | Surface parity | The same action log through CLI, MCP and annex gives an equal D2 digest | First surface milestone |
| GATE-INT-01 | No movement effect | PO-INT-01 and PO-INT-02 tests pass; a red-team pass over `effect.*` finds no path | Before any real mode |
| GATE-INT-02 | Demotion | Planted monitor trips demote within one release cycle; a killed delegation releases nothing afterwards | Before R4 |
| GATE-INT-03 | Detection time | A planted systematic error (all quotes +4% inside the band) is detected by monitors within the t_detect used in the exposure bound, in ≥ 95% of 200 simulated runs | Before R4 |

| ✖ Kill | Trigger | Fallback, named in advance |
|---|---|---|
| KILL-DESK | GATE-GYM-06 fails after one boundary revision | Merge the coupled desks into one composite desk with a joint action; record the loss |
| KILL-LLM-OPS | At the second gym milestone, LLM agents fail to beat F-02 on any operational desk within budget | LLM lanes narrow to commercial, document and plan-authoring desks (E067 ranks 2, 3, 7); operational desks go to OR and RL; no claims about LLM operators |
| KILL-SHADOW | No design partner with operating data by the month the sequencing pass fixes (U05) | R2+ code stops at interface stubs and tests; effort moves to R1 public replay and to the gym |
| KILL-ADAPTER | GATE-PARITY-01 fails for the Gymnasium annex | Rival stacks drive whole rollouts through `run.batch` jobs; the latency is disclosed |
| KILL-UNIFIED | A real-mode leak is found: a sim-only verb reachable in a real mode, or real data in a public sim lane | Split into `frr` (sim) and `frr-ops` (real) binaries sharing only the schema registry |
| KILL-FA-GYM | FA bridge throughput blocks the gym (R3 §3.7, E049) | Training lanes use the gym's internal double-entry truth ledger. FA is posted monthly for sampled qualification episodes and is always used in real modes |

### 9.15 Galaxy-brain cards

**GB-B3-1: decision points against fixed ticks for LLM agents.**
- **Equation.** `cost_tick = (H/Δt)·τ` against `cost_DP = H·Σ_d r_d·τ`, where τ is tokens per call and r_d is the DP rate of desk d.
- **Substituted (illustrative).** H = 1 year, Δt = 1 min, τ = 2,000:
  - `cost_tick` = 525,600 × 2,000 = 1.05×10⁹ tokens.
  - Short line at Σr = 40 per day: `cost_DP` = 14,600 × 2,000 = 2.9×10⁷ tokens, a ratio of 36×.
  - Class I dispatch at r = 10⁵ per day: 7.3×10¹⁰ tokens per year, infeasible either way.
- **Intuition.** LLMs belong on low-rate, high-stakes desks and on writing policies for high-rate desks. OR and RL belong on high-rate desks. The DP interface serves both. A fixed tick serves neither.
- **Assumptions.** A-001, A-002.
- **What would flip it.** LLM cost per call falling about 100×, or T-001 showing that Class I dispatch exceptions number under 10³ per day after plan aggregation.

**GB-B3-2: why per-effect authorization fails at high rates, and what bounds a standing delegation.**
- **Equation.** Review load `h = n·t_r / 3600` reviewer-hours per day. Delegated exposure `L ≤ r·ℓ_max·t_detect`.
- **Substituted (illustrative).**
  - Review load: n = 2,000 effects per day, t_r = 30 s → h = 16.7 reviewer-hours per day. A 2% audit sample costs 0.33 hours.
  - Delegated exposure for spot quotes: r = 200 per day; band ±5% on $3,000 average revenue gives ℓ_max = $150; t_detect = 3 days → L ≤ $90,000 per incident.
- **Intuition.** At high rates, a per-effect token degrades into a click, which is authorization theater. What a human can actually control is the bound on loss, set ahead of time through caveats and detection time.
- **Assumptions.**
  - Effects are reversible or bounded per effect.
  - Monitors detect systematic error within t_detect (GATE-INT-03).
- **What would flip it.** Correlated irreversible loss, such as a binding contract that cannot be undone, makes ℓ_max unbounded. That is why EC-3 stays per-effect by default.

**GB-B3-3: what pairing buys, and what LLM nondeterminism costs.**
- **Equation.** `n = (z_{1−α_i} + z_{1−β})²·σ_d²/δ²`. Unpaired: `σ_d² = 2σ²`. Paired: `σ_d² = 2σ²(1 − ρ)`.
- **Substituted (illustrative).**
  - α_1 = 0.05/2 = 0.025 one-sided (z = 1.96), power 0.8 (z = 0.84), so (2.80)² = 7.84.
  - σ = $1.0M per short-line-year; δ = $0.2M.
  - Unpaired: n = 7.84 × 2/0.04 = 392 clusters per arm.
  - Paired at ρ = 0.9: 7.84 × 0.2/0.04 = 39.2, about 40 clusters.
  - Paired at ρ = 0.5: 196 clusters.
  - At campaign index i = 10, the ln(1/α_i) factor is about 2.57× (robotics L13936–13940), so retries cost more again.
- **Intuition.**
  - Entity-keyed common random numbers make agent comparisons about 10× cheaper.
  - An agent's own randomness erodes that saving, so LLM agents need about 5× the clusters of deterministic policies.
  - Several episodes per cluster recover part of it.
- **Assumptions.** A-005; a normal approximation to cluster-level value differences.
- **What would flip it.** T-010 measuring ρ ≥ 0.85 for LLM agents at temperature 0.

**GB-B3-4: score safety by integrated hazard, never by counting simulated accidents.**
- **Equation.**
  - Counting: `n ≈ 7.84·(μ₁ + μ₂)/(μ₂ − μ₁)²`.
  - Integrated hazard H = ∫λ dt with E[H] = μ and coefficient of variation c: `n ≈ 7.84·c²(1 + (1+δ)²)/δ²`.
- **Substituted (illustrative).** μ = 0.02 accidents per episode, δ = 0.2:
  - Counting: n = 7.84 × 2.2μ/(0.04μ²) = 431.2/μ = 21,560 episodes per arm.
  - Integrated hazard at c = 0.3: n = 7.84 × 0.09 × 2.44/0.04 ≈ 43 episodes per arm. That is about 500× fewer.
- **Intuition.** The integrated hazard is the conditional expectation of the count given the trajectory (Rao–Blackwell). It removes the Poisson noise and keeps the policy's effect.
- **Assumptions.**
  - The sim's hazard law λ(state) is evaluation-only and is the object being compared.
  - Its realism against FRA accident data is a separate calibration claim, Estimated at best.
- **What would flip it.** Hazard depending on unmodelled latent state, so that the integral misses risk the agent creates. That makes ARH-09 parameter variants of λ mandatory.

### 9.16 OPEN items

| ID | Item | Default until resolved | Cheapest resolving step |
|---|---|---|---|
| **OPEN-B3-01** | **Licence rider (E047).** Does running OpenAI or Anthropic models as gym agents, or sending them observations from asupersync-based software, count as use by or for a Restricted Party (EV-020)? The licensor, whose written permission the rider requires, is the owner | No restricted-provider lane is published or used for headline claims. Provider identity is recorded on every run; `registries/licence_positions.toml` blocks lanes marked `blocked` at session start (FRR-REF-306). The architecture is invariant to the answer | The owner writes a one-paragraph position: permit with written scope, forbid, or permit for internal runs only. It is recorded as an ADR |
| **OPEN-B3-02** | **U03: the real-world authority envelope.** Does the owner accept the default: full autonomy in simulation, the ladder of §9.13 in reality, and no movement effect ever? | §9.13 as written | One owner answer to a two-option card: (a) default; (b) default plus offering EC-5 safety-case evidence packs to partners (OPEN-B3-03) |
| OPEN-B3-03 | Offering safety-case evidence packs to a partner's RSPP or PSP process | Not offered | Owner decision after a partner exists |
| OPEN-B3-04 | Legal reading of Part 241 and §236.911 for AI advisory systems (AN-001, AN-002), and Canadian (CROR, Railway Safety Act) and Mexican equivalents [U] | Most conservative reading: advice only, no effect | One review by counsel when a partner appears; not on the critical path |
| OPEN-B3-05 | Crew desk at R4 (automatic crew calls under labor agreements and hours of service) | R3 | Partner's crew-calling rules and union position |
| OPEN-B3-06 | Antitrust exposure of multi-agent pricing (AN-006) | `antitrust-sensitive` artifacts are capped at R1 | One review by counsel before any TF-PRICE artifact moves past R1 |
| OPEN-B3-07 | Who holds `qual:admin`; size of sealed families | The owner alone; one synthetic-topology family per task family, sized for 20 requests | Owner confirmation |
| OPEN-B3-08 | Milestone placement of the gates in §9.14 | Gym gates in the first two milestones; real-mode gates only after KILL-SHADOW is decided | The sequencing pass |
| OPEN-B3-09 | A human-expert arm (railroad professionals through `frr-tui`) for TF-SHORTLINE-E2E | None; F-02 is the only baseline | Owner budget decision |
| OPEN-B3-10 | Whether `frr-gen` (sealed synthetic railroads) is owned by this subsystem or the data pass | Shared contract: this pass needs coherent defaults (A-008) and synthetic topology | Cross-pass adjudication |

**Cross-pass dependencies this verdict assumes:**
- the kernel pass provides snapshot, restore and fork, plus entity-keyed Philox;
- the fidelity pass provides tiers for ARH-08;
- the FA pass provides monthly books for the actor channel and ARH-05;
- the data pass provides the public replay feeds for R1.

---

## 10. Residual risk and self-critique

**Where this pass is least sure.**
1. **Desk decomposition.** A-007 rests on how railroads are organized, not on measured value loss. If coupling between yard, crew and dispatch is tight, the clean desk catalogue becomes a few composite desks (KILL-DESK). That would hurt agent legibility.
2. **The default heuristics carry too much weight.** Every "beats default" claim and the safety non-inferiority requirement are relative to F-02 (AN-004). A weak F-02 inflates every agent, and a strong one is expensive to write. No public railroad decision rules exist to anchor it.
3. **Terminal valuation** decides whether harvesting is caught. It leans on a demand model and condition-to-value mappings that are Estimated at best. ARH-22 discloses the problem but does not solve it.
4. **The legal readings** (EV-006, EV-007) come from a non-lawyer, through a fetch tool that summarizes. They support a conservative default and are not used to enable anything.
5. **Real-world rungs may never be exercised.** Without a design partner (U05, E068), R2+ is design on paper. The owner may read the ladder as under-ambitious (loss-function item 5). The answer is that E002's full autonomy is delivered in simulation and the ladder is the honest path to reality.

**What a hostile reviewer from another model family would attack first.**
- **The `execution_authorized` refinement.** They would say standing delegations break mining's INV-002 and invite autonomy creep. The rebuttal: the four safety and legal flags stay hard-wired, EC-5 is absent by type, and delegations are bounded, expiring, monitored and demoted automatically. The reviewer may still be right that the arithmetic of GB-2 understates correlated tail losses.
- **Belief-only forks cripple planning agents.** An agent that cannot preview against truth plans worse than the omniscient planner. That is the point, but the belief twin's estimator quality now caps every agent. A weak estimator makes every agent look bad, and it is a product component no other pass owns.
- **"D4-external" is a dodge.** The objection: claims about API LLM agents are claims about a moving target the provider controls. The weak/strong pin field and the R4 strong-pin requirement answer this for real-world rungs, not for leaderboard claims. Results tables must say `pin: weak`.
- **Semi-MDP in Gymnasium.** Mainstream learners assume a constant γ. The `smdp` declaration is easy to ignore, and results from such learners will be subtly wrong. A warning is not enforcement.
- **Too many audits.** Twenty-two audits, ten foils and five controls could become the ceremony that stalls the first result. The mitigation is batteries by cost: every change runs `smoke` and `fixtures`, and the full ARH battery runs only before a result is reported. The reviewer may still demand a smaller first-milestone subset. A proposed minimum is ARH-01, -05, -11, -13, -15, -19 and -21.
