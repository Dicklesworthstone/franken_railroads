# franken_railroads — Audited Multi-Mode Analysis

**Primary question.** What architecture, scope, sequencing and evidence discipline should `COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md` commit to? The plan must make franken_railroads both:
- a bottom-up railroad-management simulation system and gym; and
- an agent-legible system through which AI agents can manage railroad companies end to end.

It must also be built on asupersync and the franken suite, extend frankensim, and stay within US, Canadian and Mexican freight rail.

**Scope.**
- Included: planning decisions only. No product code exists yet.
- Excluded: urban transit, passenger operations as a business, regions outside the three countries, and excluded data sources (MOR_CASE E093, as corrected by ERR-3).

**Decision horizon.** About 36 months of work (M0–M6).

**Evidence cutoff.** 2026-11-27. The sources are:
- the model-project checkouts as surveyed in R1–R5;
- the deep-research documents in the project folder;
- public sources checked on that date.

**Run ID.** 20261127T233033Z.

**Ledger.**
- 122 canonical claims:
  - 69 VERIFIED;
  - 40 PARTIALLY_SUPPORTED;
  - 7 HYPOTHESIS;
  - 1 REJECTED;
  - 5 DUPLICATE.
- Every claim was audited by an auditor from the other model family from its author.

## Bottom Line

**What appears true.**
- Free public data supports strategic network studies and specific functionals at their own supports. It leaves dispatch-grade and car-level calibration underdetermined (C005, C006, C034).
- The first credible public artifact is a pinned NARN-based graph with a reconciliation ledger for US Class I mileage, not a calibrated operating twin (C063).
- Class I Form 55 supplies carrier-system monthly totals only (ERR-2). The plan's county-month Form 55 baseline is therefore wrong as proposed (C062, REJECTED).
- frankensim lacks the early operations and commercial core: DES, queueing, network flow, LP/MIP and currency (C001, C032). It also lacks rail materials (C003). It is valuable as a physics and materials partner, not as the kernel.
- A deterministic per-world event kernel, with asupersync orchestrating sessions and bounded CPU admission, is the supported kernel design (C051, C055).

**Which values govern.**
- The owner wants (E001–E007; C014–C019):
  - full-ambition, end-to-end, agent-managed railroads;
  - long-run productivity and money;
  - asupersync and franken-suite substrates with real frankensim expansion;
  - continental scope limited to the three countries.
- Several items in MOR_CASE are defaults, not owner statements (C027, C105, MOR_CASE ERR-5):
  - the loss ranking;
  - "no real-time control";
  - "public data only until a partner";
  - any distributional weighting.

**What to do.**
- Commit to the public-evidence-first ladder, with a sealed synthetic gym running in parallel from the start (C087, C055).
- Keep real effects disabled by default, pending an explicit owner decision (C031, C109).
- Gate every claim about a real carrier on measured error at that claim's own support (C064, C066).

**Most important reversal condition.** The owner's answer on the real-world authority ceiling (C109) and on the licence rider (C110). Either can change what the system may connect to and who may run it.

### Recommended posture

**Action class: ROBUST.** The milestone order does not depend on the unresolved owner decisions:
- public known-answer artifacts and a sealed synthetic full-company gym first;
- partner-dependent products later.

Every branch of those decisions keeps M0–M2 intact. The decisions change only what the system may later connect to, and who may run benchmarks.

### Confidence basis

**Moderate to high** for architecture and sequencing. The supporting claims are mostly VERIFIED observations of the model projects and public sources, plus checked arithmetic. In several places two evidence paths are independent, for example:
- mining's documented integration failures (C004, C013, C025, C083);
- asupersync benchmark tables (C008, C009).

**Low** for all compute-budget forecasts. Their arithmetic reproduces, but every per-unit cost is unmeasured. The assumed 24 dedicated cores conflict with the owner's host load of about 200 recorded on 2026-11-27 (C046, C048, C052, C058; HYPOTHESIS).

## Decision Contract

- **Decision owner.** The project owner, who commissioned the plan (E001–E007). Implementation agents consume the plan.
- **Success criterion.** A fresh implementation agent can start from the plan without asking what to build. The first milestones produce checkable value from data that can actually be obtained. The plan is honest about known, assumed and unknown.
- **Most costly errors.** The ranking below is a default chosen by the case author and not stated by the owner (C027):
  1. overclaiming realism or authority;
  2. a data dead end;
  3. substrate stall;
  4. licence or ethics contamination;
  5. under-ambition;
  6. delay.
- **Attributed values.** E001–E006, quoted in MOR_CASE §1. The workspace rules are in E007 (C020).
- **Non-negotiables.**
  - Pure-Rust franken-suite substrates on asupersync 0.7.0.
  - The three-country scope.
  - Legal floors. Movement authority stays with qualified, railroad-designated persons under US and Mexican rules (C088, C089). E-SIGN does not reach train control (C092, C093).
- **Reversible choices.** Crate map, milestone order and solver choices.
- **Expensive-to-reverse choices.**
  - The authority model.
  - Licence segregation.
  - Identifier and evidence-schema freezes, including the per-principal availability field (C113).
  - Anything published.

## Verified Material Findings and Decision Inputs

### C063 / C034 / C062 — What the first public artifact can honestly be

**Status.** PARTIALLY_SUPPORTED (C063, C034); REJECTED (C062).

**Supported statement.**
- A pinned NARN-based graph is a credible first public known-answer candidate. It needs:
  - a reconciliation ledger for US Class I mileage;
  - separate denominators for crossing linkage and yard linkage.
- Canada and Mexico coverage are recorded at the support of their own sources.
- A partner-free public flow hindcast can score predictions only at genuinely held-out supports, after checking geography, vintage, measurement basis and overlap with fit data.
- Class I Form 55 supports only carrier-system monthly checks. A carrier × county × month baseline built from it supplies no independent county observation. Apportioning a system total by length reduces algebraically to a system-wide length allocation.

**Evidence.**
- E080–E092, with ERR-2 applied.
- B4's Form 55 probe, as recorded in the case errata.

**Action implication.**
- M0 delivers the rights graph and mileage ledger.
- M1 flow claims are scored at their actual supports.
- The plan's Yard Check must not use Form 55 geographically.

### C116 — Four claim types that must never be conflated

**Status.** PARTIALLY_SUPPORTED, design option.

**Supported statement.** Declare three separate supports and name them with mining's never-conflated claim types:
- **known-answer:** checks against sealed truth in simulation, such as unique cars and in-transit custody;
- **parity:** consistency with public records;
- **reconciliation:** agreement with an operating partner's records, available only with partner data;
- **performance:** kept as a separate fourth type.

**Action implication.**
- No public-data output may be called "reconciled".
- The plan's truth-signal subsystem (Yard Check) must label its public legs as parity, holdout validation and prospective scoring, and reserve "reconciliation" for partner data.
- This is the main protection against the costliest error, overclaiming realism.

### C113 — The evidence schema needs per-principal availability time

**Status.** PARTIALLY_SUPPORTED, design option.

**Supported statement.**
- The mining epistemic contract transfers: append-only authority with supersession, claims at declared support with KK/KU/UU states, as-of-decision queries and frozen registered forecasts.
- One part does not transfer. Mining stamps a single `availability_time`: when a site decision-maker could see the datum.
- Rail is multi-firm. A datum is known to one carrier, a shipper or a regulator at different times. Rail therefore needs availability per principal, or an explicit visibility relation, alongside the four clocks.

**Action implication.** Settle this before the evidence schema freezes at M0. It is listed as expensive to reverse.

### C051 / C055 / C023 / C024 — Kernel design and the real reason to reject one task per entity

**Status.** VERIFIED (C051, C055, C023, C024).

**Supported statement.**
- Start with one deterministic event queue per world. It has a kernel-owned simulated clock: integer ticks, a total-order event key and an entity-keyed counter RNG.
- asupersync handles sessions and bounded admission of CPU-bound world runs.
- Prove an end-to-end synthetic corridor and yard, with sealed truth and a scoring harness, on the same engine intended for continental loads.
- The corrected task-tier cost is 44–107 s of overhead per 10⁷ events.
- At the fiber tier, the same 10⁷ fan-out children cost only 2.7–6.9 s (C024). Cost alone therefore does not refute fiber-per-entity designs.

**Action implication.**
- The plan's rejection of "entities as asupersync tasks" must rest on causal order, D0 determinism and replayability, with cost as a secondary reason. It must not rest on cost alone.

### C064 / C066 / C095 — Why gym scores are not efficiency claims

**Status.** VERIFIED.

**Supported statement.**
- Making real-carrier qualification of car-level ETA, maintenance, repositioning, yard planning or dispatch an early acceptance gate ties acceptance to operating data that may never arrive (C064).
- An uncalibrated gym score establishes performance only within its scenario (C066).
- A money-optimizing gym will prefer a deployment-prohibited action whenever the simulator allows it and the modeled gain exceeds the modeled penalty (C095).

**Action implication.**
- Gate claims at their own support.
- Encode binding obligations as feasibility constraints, not prices (C096, C106).
- The "massive efficiency gains" the owner wants are demonstrated first as sealed-world performance, with transfer claims gated separately.

### C001 / C003 / C032 / C073 / C121 — frankensim's role

**Status.** PARTIALLY_SUPPORTED (C001); VERIFIED (C003, C032, C073, C121).

**Supported statement.**
- frankensim has generic contact, tribology, FE and fatigue primitives (C002).
- It lacks:
  - a railroad DES, queueing, transport network flow, general LP/MIP and currency (C001). It does have Pareto shortest-path search, but only for geometry-representation conversion.
  - rail and wheel steels, ballast and subgrade properties, and RCF and fracture data (C003).
- A rail material pack without a demonstrated result from an approved physical consumer fails frankensim's own delivery step 3 (C073).
- The rail-owned adapter needs:
  - bounded cancellation;
  - provenance headers;
  - a lift registry with drift checks;
  - independent known answers.

**Action implication.**
- frankensim expansion runs as a consumer-led parallel lane (C074).
- It stays off the M0–M2 operational critical path, with no direct Cargo edge while pins drift (C004, C072).

### C011 / C043 / C070 / C119 — franken_accounting's role

**Status.** PARTIALLY_SUPPORTED (C011, C119); VERIFIED (C043, C070).

**Supported statement.** FA lacks:
- MXN;
- cross-book consolidation;
- group depreciation;
- an ASC 842 lease engine;
- more than one writer per book.

R3's growing-cost row counts measure a procedure-query vertex scan, so per-post scaling is unverified (C011). The mining FA bridge crate does not exist at the inspected HEAD (C070).

The rail bridge needs upstream changes that mining never needed (C119):
- an MXN unit;
- a carrier party kind;
- car-hire and interline document kinds (closed lists today);
- cross-book translation.

These gaps need not block early simulator economics, provided statutory books stay outside those milestones (C043).

**Action implication.**
- Use the local exact ledger in training (C071).
- FA certification is sampled.
- Raise FD-FA-RAIL asks for MXN, a carrier party kind, car-hire and interline documents, and cross-book translation.
- Re-measure FA posting cost directly. Do not cite the query-scan counts as posting cost.

### C038 / C098–C101 / C110 — The asupersync licence rider

**Status.** VERIFIED (C038, C098–C100); PARTIALLY_SUPPORTED (C101); question (C110).

**Supported statement.**
- The rider names a licensor and requires express prior written permission for Restricted Parties. It covers benchmarking and evaluation-harness use, and it must be included unmodified with any derivative distribution.
- Benchmark participation that requires a Restricted Party to execute covered software needs that permission (C100).
- Applying the rider to hosted model use depends on the actual parties, materials and access (C099).
- Exercising the owner's own rights differs from a third party relying on the rider (C098).

**Action implication.** OD-01 must be settled before any third-party or public benchmark, and before covered distribution (C101). The architecture keeps provider identity as a manifest field and segregates results by provider, so the build does not wait on the answer.

### C088–C093 / C107 — Legal floors and governance options for agent authority

**Status.** VERIFIED (C088, C089, C092, C107); PARTIALLY_SUPPORTED (C090, C093).

**Supported statement.**
- US and Mexican rules constrain particular qualified roles and controlled changes:
  - engineer and conductor qualification, plus a general two-person crew rule (US);
  - railroad-designated authority for radio directives (US);
  - FRA approval of PTC amendments (US);
  - LRSF article 40 licensing (Mexico).
- E-SIGN supports attributable contracts formed by electronic agents in interstate commerce. Per-effect approval and bounded standing delegation are therefore governance options to evaluate act by act, for otherwise permissible commercial transactions.
- For a Part 271-covered railroad, an advisory tool can fall within hazard analysis.

**Action implication.**
- Movement authority is outside the effect type.
- Commercial standing delegation is an owner option (OD-02, OD-03), not a legal impossibility.
- Partner pilots need traceable hazard evidence mapped to the carrier's safety-review process (C108).

### C056 / C057 — Sample sizes for paired comparisons

**Status.** VERIFIED.

**Supported statement.**
- Mean comparisons need about n ≈ (1.96 sΔ/h)² independent pairs. That is 25, 97 or 385 pairs for sΔ/h = 2.5, 5 or 10.
- Rare-outcome precision can need thousands of runs.

**Action implication.** Size the arena's paired worlds by precision targets, and report rare-event claims separately.

## Conditions and Pivotal Unknowns

| Claim | Unknown or condition | Why pivotal | Current evidence | Cheapest resolving step | Decision under each branch |
|---|---|---|---|---|---|
| C109 | Owner's real-world authority ceiling | Determines whether `frr-release` is ever connected | Legal floors known (C088–C093) | Owner decision OD-02 | Gym-only or R3: no real connection. Standing commercial delegation: build the EC-2 path with caps and audits |
| C110 | Licence rider applicability to providers and benchmarks | Determines who may run the gym and the benchmarks | Rider text verified (C038) | Owner decision OD-01; written permission where required | Permission granted: open benchmark lane. Not granted: owner-only internal runs, with results segregated by provider |
| C042 / C046–C058 | Compute fit at continental scale | Sets tier budgets and campaign sizes | Arithmetic reproduces; per-unit costs unmeasured; host heavily loaded | T-001 kernel micro-benchmark on a scheduled core allocation | Fits: continental replications in M2. Does not fit: aggregate continental scenario plus regional refinement only |
| C081 / C082 | Enough verified facility-service transitions for prospecting lift | Decides whether prospecting can claim lift | No label census | Time-cut label audit before modelling | Enough: lift claim. Too few: evidence-pack product without lift claim |
| C085 | Prospective EP 724 sample size | About 26 weekly observations in 6 months, fewer independent-equivalent | Structural | Pre-register the forecasts now | Few effective observations: descriptive scores only until the record grows |
| C021 | NARN–ATTRAPI overlap in Mexico | Mexican network identity | NARN metadata reports Mexican coverage | Overlap census of the pinned releases | Use ATTRAPI as authority where NARN is thin |
| C033 | Which rail-material classes have admissible data plus a consumer with an independent reference | Gates the first Rail Mill pack | Gaps verified (C003) | Per-row rights and source audit | Pick the first pack that passes all three |

## Recommended Actions and Experiments

Every recommendation below is a canonical claim that has been independently audited.

### R001 — Public known-answer graph first (C063, C060, C076)
- **Class.** ROBUST.
- **What to do.**
  - Pin NARN.
  - Build the US Class I mileage reconciliation ledger, with separate crossing and yard linkage denominators.
  - Carry each attribute's source and transformation dependencies from the first public table.
  - Freeze readers and admit each new source version through an unmodified-reader run.
- **Acceptance test.**
  - The ledger reproduces R-1 mileage identities.
  - Refusal and input-dependence mutations fail as designed.
- **Reversal.** A partner arrives with operating data before M0 ends.

### R002 — Sealed synthetic full-company gym in parallel (C055, C051, C065)
- **Class.** ROBUST.
- **What to do.**
  - Build one deterministic event engine.
  - Run an end-to-end synthetic corridor and yard with sealed truth and scoring.
  - Admit published OR instances (the INFORMS flat-yard and blocking competitions) where their reuse terms fit.
- **Acceptance test.** Known-answer recovery on sealed worlds, and parity with published benchmark instances.
- **Reversal.** The kernel micro-benchmark shows meso events cannot meet the budget even for regional scale.

### R003 — Claim-type discipline and per-principal availability before the schema freeze (C116, C113, C059)
- **Class.** DOMINANT. The cost is low, and reversing it later is expensive.
- **What to do.**
  - Name known-answer, parity, reconciliation and performance as distinct claim types.
  - Add per-principal availability to the evidence schema.
  - Track imputed and synthetic contributions downstream.
- **Acceptance test.** A public-data output labelled "reconciled" fails a lint. An as-of query by principal returns only the data that principal could see.

### R004 — Real effects fail closed until the owner decides (C031, C094, C044)
- **Class.** ROBUST.
- **What to do.**
  - Simulated autonomous actions are fully enabled.
  - Real effects are disabled behind a versioned authority ceiling.
  - Record each owner decision, or a bounded interim default with an owner and review date, before the commitment it affects.
- **Acceptance test.** No route from any surface to a real effect without a release token and the separate release process.

### R005 — frankensim as a consumer-led parallel lane (C072, C074, C121)
- **Class.** CONDITIONAL. The condition is that a lawful source, a consumer and an independent reference are all identified.
- **What to do.**
  - Keep authority types independent of frankensim.
  - Lift bounded kernels with drift checks.
  - Use frankensim's pack compiler as an external tool.
- **Acceptance test.** One pack reaches frankensim step 3 with an independent reference.

### R006 — Capital screens stay internal until robust (C079, C080)
- **Class.** CONDITIONAL.
- **What to do.** Before any capital ranking is presented as a real-corridor ranking:
  - measure flow errors;
  - test robustness to material input uncertainty;
  - compare against a predeclared capacity outcome.
- **Acceptance test.** The ranking is stable across admissible flow and infrastructure worlds, or it is reported as unresolved.

### R007 — Prospecting label audit before any lift claim (C082)
- **Class.** EXPERIMENT_FIRST.

### R008 — Source refusal bases and publication self-limit tracked separately (C102, C103, C111)
- **Class.** ROBUST.
- **What to do.**
  - Record the legal, contractual, proprietary or policy basis for each source refusal.
  - Track the output-publication self-limit as its own owner decision (OD-06).

### R009 — Show nonfinancial effects alongside value (C106, C112)
- **Class.** ROBUST.
- **What to do.**
  - Keep binding obligations as feasibility constraints.
  - Show supportable effects on shippers, labor, community and safety next to the financial results.
  - Any composite weighting is an owner decision (OD-07).

## Genuine Conflicts or Value Tradeoffs

No genuine conflict survived the aligned, audited conflict gate. Three apparent conflicts dissolved:

1. **Fiber-per-entity feasibility (C024) versus the single deterministic kernel (C051).**
   - These are different questions.
   - C024 shows cost alone does not refute fiber-per-entity designs.
   - C051 recommends a single deterministic kernel on causal-order and determinism grounds.
   - Both hold. The plan must cite the second reason.
2. **Standing commercial delegation (C093) versus "agents prepare, humans authorize" (C028).**
   - The first is a lawful governance option. The second is a mining precedent with no direct evidence that the owner has adopted it for railroads.
   - This is a choice for the owner (C109), not a factual conflict.
3. **The case's public-only constraint (C027) versus partner-contingent products (C064).**
   - The case constraint is an author default, not an owner statement.
   - The partner branch remains an option gated on a signed agreement.

## Rejected Tempting Claims Worth Remembering

- **C062 (REJECTED).** A Class I carrier × county × month baseline from Form 55. The inspected view has one headquarters county per Class I railroad. Length apportionment of a system total is algebraically a system-wide allocation.
- **The original E102 figure (C022).** 10–23 µs per spawn plus join misquoted the benchmark. The correct figure is 4.4–10.7 µs, and the fiber tier is far cheaper (C024).
- **"FA per-post cost grows with book size", as evidence (C011).** The cited counts measure a query scan, not posting.
- **"Reconciliation" for public-data agreement (C116).** It is parity, not reconciliation.

## Bounded Tail Hypotheses

- **C046 / C048 / C052 / C058 — compute forecasts.**
  - Kept as HYPOTHESIS. Promote only on measured per-event and per-touch costs.
  - Two side findings: policy calls add about 67% to Tier 2 cost per event, and full tracing is about 0.7–5.4 TB per 100-pair campaign. Tracing must therefore be bounded by default (C049).
- **C081 — prospecting lift may be unmeasurable with public labels.** Retire it if the label audit finds too few verified transitions.
- **C085 — EP 724 prospective scoring.** It may yield too few effective observations for confirmatory claims inside six months.

## Provenance and Limitations

**Passes.**
| Pass | Operator | Author |
|---|---|---|
| P00 | Baseline | Claude |
| P01 | Fermi (quantitative scale) | Codex |
| P02 | Failure mode and wedge | Claude |
| P03 | Normative and legal authority | Claude |
| P04 | Analogy, mining to rail | Codex |

**Normalization.** Done by Codex.

**Audit.**
- Batches X1 and X2 (95 claims) were audited by Codex.
- Batch Y (22 claims) was audited by a fresh Claude subagent.
- Batches were blinded to author, mode and assignment.
- No auditor read the raw passes or the Brenner and planning files.

**Limitations.**
- No product code exists, so no claim is backed by executing franken_railroads.
- Some sources block automated clients and were confirmed only through search indexes ([V-S] in R5).
- One BTS page returned 403 during audit.
- The adjudicator of the separate Brenner session belongs to the same model family as its passes. This report does not depend on that adjudication.
