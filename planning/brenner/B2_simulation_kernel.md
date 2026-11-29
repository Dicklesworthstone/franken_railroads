# B2 — The simulation kernel: event model, fidelity tiers, authority, dispatch, yards, crews, determinism and parallelism

- Session: `RS-20261127-franken-railroads` · Pass **B2** · Mode `fresh-question`, tier T4 · Written 2026-11-27.
- Inputs read:
  - `MOR_CASE.md` (E001–E102, U01–U07);
  - `planning/research/R1_frankensim_survey.md`, `R2_mining_plan_template.md` (grep), `R4_asupersync_suite_and_gym_survey.md`, `R5_free_rail_data_sources.md` (grep);
  - `deep-research-results-chatgpt.md` (DR) lines 100–160;
  - frankensim `crates/{fs-tropical,fs-ports,fs-system,fs-rand,fs-uq,fs-eproc}/CONTRACT.md`, `fs-tropical/src/lib.rs`, `capability-maturity.json`;
  - asupersync `README.md` (§ "Measured against tokio"), `asupersync_plan_v4.md` §4, `src/cx/scoped_cpu.rs` module docs;
  - FrankenRobotics plan §35 (lines 24065–24140);
  - FrankenMining plan line 2800 and `planning/brenner/B6_*.md` for format.
- Labels:
  - **FACT** (cited: E###, file:line or URL);
  - **DESIGN** (what the plan should build);
  - **HYPOTHESIS** (testable; arithmetic whose inputs are assumptions is a HYPOTHESIS with a `calculation:` block);
  - **TARGET** (a number we aim for, not a measurement);
  - **OPEN**.
- All numbers in examples, cards and budgets are **illustrative** unless they carry a FACT label.
- Web verification log (each fact used is quoted in the evidence pack):
  - W1 `https://www.law.cornell.edu/uscode/text/49/21103`: hours-of-service limits (12 h on duty, 10 h off duty, 6/7-day rules, 276 h/month, 30 h/month limbo).
  - W2 `https://www.law.cornell.edu/uscode/text/49/20157`: statutory definition of a PTC system, §20157(i)(5).
  - W3 `https://rosap.ntl.bts.gov/view/dot/79083/dot_79083_DS1.pdf`: Szanto, "Rolling Resistance Revisited", CORE 2016 (RTSA). Gives the original and AAR RP-548 Davis forms and a field fit.
  - W4 `https://rosap.ntl.bts.gov/view/dot/49645/dot_49645_DS1.pdf`: FRA, *TEDS Revenue Service Validation: Volume I Unit Train*, DOT/FRA/ORD-20/24, June 2020 (abstract read).
  - W5 `https://railtec.illinois.edu/?p=143`: University of Illinois RailTEC page describing RTC (Berkeley Simulation Software).
  - W6 `https://lup.lub.lu.se/record/fab6b645-3e37-4d38-8a86-eedc351e72a2`: Johansson et al., "Microscopic and macroscopic simulation of early freight train departures", *J. Rail Transport Planning & Management* 21 (2022) 100295.
  - W7 `https://trid.trb.org/View/795264` and RePEc listing: Goverde, "Railway timetable stability analysis using max-plus system theory", *Transportation Research Part B* 41(2) (2007) 179–201. Bibliographic data and abstract only.
  - Not verified, and therefore not cited as FACT:
    - RailSys/OpenTrack internals;
    - blocking-time theory references;
    - UIC 406;
    - Howard policy iteration for max-plus;
    - US Class I train-mile totals. These are an ASSUMPTION with a named resolving step.

---

## 0. Verdict in one screen

| H | Claim (short) | State | Role in the plan |
|---|---|---|---|
| H-001 | One microscopic simulator (train dynamics + blocks + interlockings) at all scales, parallelised by spatial decomposition | **refuted** | Its parts survive: T2 micro tier offline, and interlocking/route locking inside the meso authority model |
| H-002 | Macroscopic flow, queueing and max-plus analytics only, with no train-level DES | **refuted as the kernel; survives as tier T0** | A screen and an oracle with a declared validity box, fitted to and checked against meso |
| **H-003** | *(third alternative)* One **authoritative mesoscopic integer-tick DES** in which trains hold authority units and cars, crews, locomotives and yards are entities. Micro and macro are **not live co-simulated tiers**: micro *compiles* running-time and headway tables (and is a pure, memoised oracle on demand), macro is a *validated surrogate and screen*. Parallelism comes from replications, never from tasks per entity | **confirmed-provisional** | The kernel. Pending T-001, T-002, T-004 and T-010 |
| H-004 | Trains, crews and yards as asupersync tasks or actors, with LabRuntime virtual time as the simulation clock (the mining precedent) | **refuted** | asupersync orchestrates sweeps, the daemon and the gym, and its lab runtime tests the daemon. It is never the simulation clock |
| H-005 | fs-ports/fs-system hybrid continuous kernel as the railroad kernel | **refuted as kernel; deferred as a T2b substrate** | Possible upstream home for in-train-force Components after GATE-FSIM-RECONV |
| H-006 | Fixed time-step, vectorised (SoA) kernel for gym throughput | **refuted at meso level; confirmed inside micro integrators (⊘ level split)** | Fixed dt is used only inside T2 integrators |
| H-007 | Live multi-resolution co-simulation: micro in focus regions, meso elsewhere, coupled at run time | **superseded by H-003** | Replaced by the memoised pure micro oracle plus the micro-replay agreement test TA-1. Live coupling is built only if KILL-MICRO-LIVE fires |

**Headline DESIGN commitments:**
1. **`frr-kernel` has no asupersync dependency.**
   - Its time is an `i64` millisecond tick.
   - Its event order is total: `(t, phase, target, origin, oseq)`.
   - Meso state is integer-only, and stochasticity is drawn from integer quantile tables over lifted Philox. The meso kernel is therefore **class D0** (bitwise identical across ISAs) given its inputs.
2. **Quantize at the tier boundary.** A micro result enters meso only as a content-addressed, tick-quantized table whose digest becomes part of the world identity.
3. **Latent-life common random numbers.** Exogenous randomness (failures, weather, demand) is keyed by `(world, stream, entity, ordinal)` and drawn in usage units. A fork or a policy change therefore sees the same latent world.
4. **Safety and deadlock-freedom are kernel invariants, not rewards.** The kernel computes the legal grant set, and policies choose inside it.
5. **The parallel unit is a world.** Replications and VecEnv batches run on asupersync `scoped_cpu` or `spawn_blocking_drained` in one region per sweep. Spatial decomposition is behind KILL-KERN-PDES.

---

## 1. Question of record (Q-001)

**Question.** What simulation-kernel architecture should franken_railroads commit to so that one engine supports:
- (a) *studying* railroad management questions from a single train to the US/CA/MX network;
- (b) a *high-throughput, deterministic agent gym*.

The architecture covers:
- event model and time;
- fidelity tiers and how they couple;
- the movement-authority, dispatch, yard and crew abstractions;
- stochasticity and determinism;
- snapshot and fork;
- parallelism.

It must fit the owner's compute and the substrates as they actually are (asupersync 0.7.0 per E040; frankensim lift-only per E012/E021).

**Why it is pivotal.**
- The kernel's event key, state model and determinism class are **identifier and schema freezes**, which the MOR case lists among the expensive-to-reverse choices (Changeability).
- Every later subsystem plugs into the kernel: dispatch agents, yard planning, crews, capital studies, the gym and the FA usage bridge.
- Choosing wrongly costs one of three things:
  - throughput (the gym is unusable);
  - replayability (no paired policy evaluation, which breaks the FrankenRobotics gym discipline in E046);
  - data feasibility (a tier that free data cannot populate; E092).

**Falsifier of the question (it is mis-posed if…).**
- **F-Q1.** One tier answers every decision class in the plan within its error budget, so there is no tier question. *Observation:* T-003 shows macro screens match meso within ±10% at every utilisation and under every dispatch policy, **and** T-010 shows meso matches micro replay. Then "the kernel" is just macro.
- **F-Q2.** The first 12 months of milestones (public-data products per E068) need no simulator at all, so the kernel is not on the critical path and its architecture is not yet pivotal. *Observation:* B5/B6-style sequencing passes place no simulator consumer before M3.
- **F-Q3.** Continental simulation can never be checked against anything (U01), so "simulate the continent" is mis-posed as a *study* tool and must be reposed as a *synthetic-world* gym with `reality: no-claim`. *Observation:* T-005 finds that no public aggregate (EP 724 dwell and speed, Form 55 train-miles) can discriminate between materially different meso parameterisations.

F-Q3 does not dissolve the kernel question, but it changes what tiers are *for*. The adjudication keeps this alive (§8).

**Scope.**
- In scope:
  - the kernel itself (time, events, state, handlers, snapshot);
  - fidelity tiers T0–T3 and their contracts;
  - authority and signalling;
  - dispatch and deadlock avoidance;
  - yards;
  - crews, locomotives and cars as kernel entities;
  - stochastic inputs;
  - determinism classes;
  - the replication and gym execution architecture;
  - frankensim lift-or-depend for kernel-adjacent crates;
  - performance budgets.

**Out of scope.**
- Here, or deferred to other passes:
  - the authority model for real-world effects (U03; doctrine "agents prepare, humans authorize");
  - data ingestion and licence segregation (E083 ODbL);
  - commercial and FA posting design (E014, E049), beyond the kernel emitting usage summaries;
  - the gym's reward, task and qualification design beyond the step contract (another pass);
  - wheel–rail contact physics (E026).
- Real-time control of any real train (MOR scope).

---

## 2. Hypothesis slate

Prior confidences are this pane's subjective priors before the evidence pack. The hypotheses are not all mutually exclusive (see ⊘).

### H-001 — Microscopic everywhere, spatially decomposed
- **Claim.** Simulate every train with longitudinal dynamics on a track-level graph with fixed blocks, interlockings and aspects, as RailSys/OpenTrack-class tools do. Scale to the continent with parallel DES (conservative synchronisation, with lookahead equal to the minimum boundary-crossing time) across cores.
- **Mechanism.** Fidelity is uniform, so no tier-coupling error. Every question is answered by the same model.
- **Falsifier.** Either of:
  - (i) free data cannot populate signal and block layout, siding lengths or speeds for most of the network (E092), so most micro parameters are *assumed*;
  - (ii) the arithmetic of A-005 puts one continental sim-day over 1 core-day.
- **expected_evidence (if true).** Block-layout data obtainable; micro cost per sim-day ≤ minutes at continental scale; micro needed to get delay right.
- category: architecture · origin: obvious_answer_A · prior: 0.05.

### H-002 — Macroscopic only (flow + queueing + max-plus)
- **Claim.** Use network flow assignment, queueing delay–volume functions and max-plus timetable algebra, with no train-level DES.
- **Mechanism.** It is cheap, analytic, differentiable-ish and easy to calibrate to aggregates. Max-plus is "the classic railway-timetable stability algebra" (R1:328).
- **Falsifier.** Any of these cannot be represented:
  - meet/pass decisions;
  - crew hours-of-service expiry;
  - car-level connections (E064);
  - the congestion knee with its feedback loops (E063);
  - so gym actions have no state to act on.
  Or T-003 shows macro error > 25% at ρ ≥ 0.7.
- **expected_evidence.** Macro matches meso and observed punctuality across utilisations. Decision value does not depend on individual meets or connections.
- category: architecture · origin: obvious_answer_B · prior: 0.15.

### H-003 — Authoritative meso integer DES; micro compiles, macro screens *(third alternative)*
- **Claim.** Both obvious answers are wrong:
  - "micro everywhere" is unpopulatable and unaffordable;
  - "macro only" cannot express the actions and feedbacks that matter.

  The kernel is a **mesoscopic discrete-event simulator** with these properties:
  - integer ticks and a total event order;
  - trains occupy **authority units** (signal blocks, warrant limits, interlocking routes, yard-limit zones);
  - cars, crews, locomotives and yards are first-class entities with state machines;
  - all running times come from **tables compiled by micro tiers** (T2a point-mass TPC, T2b lumped-mass longitudinal dynamics), quantized to ticks.
  - The micro tiers are also callable on demand as **pure memoised functions** for decisions that need forces or energy.
  - Macro (T0) is a validated surrogate and screen with a validity box.
  - Parallelism comes from replicating whole worlds.
- **Mechanism.**
  - Rail operations are event-sparse: a train sits on a block for minutes, so DES does work only when state changes.
  - The decisions in E067 (dispatch, connections, yard blocking, crew, capacity) are about *discrete resource conflicts*, which meso represents exactly. Continuous physics changes them mainly through running times, which tables carry.
  - Integer state makes D0 cheap.
- **Falsifier.** Any of:
  - (i) T-010: micro replay of meso trajectories disagrees by more than max(60 s, 2%) on more than 5% of train-segments after table keys are refined, so running time depends on dynamics that tables cannot key;
  - (ii) T-001: meso costs more than 2 µs/event;
  - (iii) T-004: D0 not attained without float state.
- **expected_evidence.**
  - Event counts around 10⁶–10⁷ per continental sim-day.
  - Running-time sensitivity to micro parameters small next to grade and speed limits (GB-1).
  - Public truth exists at the meso aggregate level (EP 724 yard dwell) rather than at segment physics.
- category: architecture · origin: **third_alternative** · prior: 0.55.

### H-004 — Entities as asupersync tasks or actors on LabRuntime virtual time
- **Claim.** Model each train, crew and yard as an asupersync task or actor. Run on `LabRuntime`, whose seeded virtual time and deterministic scheduling make the simulation reproducible. This is the mining plan's choice for its haul DES (FrankenMining plan line 2800).
- **Mechanism.** Natural agent decomposition. The runtime gives scheduling, cancellation and replay for free.
- **Falsifier.** Either:
  - per-event runtime overhead (spawn+join 4.4–10.7 µs, mpsc round trip 1.3–2.1 µs; E042) exceeds the whole handler cost by more than 5×;
  - lab-runtime determinism is a *schedule* property that does not give a world-level D0/D2 class independent of batch or co-tenants (INV-NUM-03).
- **expected_evidence.** Per-event overhead ≤ 0.5 µs; lab replay digest stable across worker counts.
- category: substrate · origin: model_project_precedent · prior: 0.05.

### H-005 — fs-ports/fs-system hybrid kernel
- **Claim.** Build the railroad as `fs_ports::Component`s (trains, yards) stepped by `fs_system::System` with its event negotiation and durable snapshot and fork.
- **Mechanism.** It reuses frankensim's composition kernel and snapshot envelope, fulfilling E003 "leverage frankensim".
- **Falsifier.** fs-system has:
  - no discrete event queue;
  - a float clock;
  - v0 status;
  - asupersync and nightly coupling through `fs-exec::Cx` (E021).
- **expected_evidence.** An fs-system discrete-event facility; L3 maturity; a single asupersync pin.
- category: substrate · origin: owner_value (E003) · prior: 0.05.

### H-006 — Fixed time-step vectorised kernel
- **Claim.** Advance all trains in all worlds every Δt (for example 1 s) in structure-of-arrays form for SIMD and gym batch throughput (Isaac-style).
- **Mechanism.** Branch-free batched updates, constant step cost, simple gym stepping.
- **Falsifier.** The ratio of time-stepped work to event work (A-003) exceeds the achievable SIMD and batching gain (≤ 16×).
- **expected_evidence.** Event density of order one per train per Δt.
- category: architecture · origin: gym_precedent · prior: 0.05.

### H-007 — Live multi-resolution co-simulation
- **Claim.** A fidelity manifest marks focus regions as micro and the rest as meso. Trains crossing a boundary are converted live (micro state ↔ meso block times), as some RailSys/OpenTrack-plus-network setups do.
- **Mechanism.** Detail where it matters, and cheap elsewhere.
- **Falsifier.** Either:
  - no decision class needs micro *state* to feed back into network dynamics beyond running time and rare failure events (T-002, T-010);
  - boundary conversion breaks determinism or conservation.
- **expected_evidence.** Decisions whose network outcome depends on in-train forces or speed trajectories, not on running times alone.
- category: coupling · origin: obvious_hybrid · prior: 0.10.

### ⊘ Level split
- **H-006 vs H-003.** Different levels. Fixed Δt is correct **inside** T2 integrators (longitudinal dynamics must be integrated on a grid). DES is correct for the **network clock**. Both survive at their own level, so the conflict is only apparent.
- **H-004 vs H-003.** asupersync is the **orchestration** level (sweeps, daemon, sessions, gym server), not the **model** level. "Use asupersync" survives at the orchestration level. "Entities as tasks" dies at the model level.
- **H-002 vs H-003.** Macro is the right answer at **planning-horizon** level (network design, multi-year capital screens). Meso is right at **operations** level. The hypotheses compete only on "which is authoritative". H-003 makes meso authoritative and macro a validated surrogate of it.
- **H-005 vs H-003.** fs-system is a candidate *implementation substrate for T2b*, not a kernel architecture. Different levels.
- **H-007 vs H-003.** Live coupling versus compiled tables is a *coupling-mechanism* choice **inside** the multi-tier architecture. It is decided per train class by a test (T-010), not by architecture.

---

## 3. Opportunity matrix

Score = (Mind × Falsify × Option) / (Cost × Ambig × Infra), each on a 1–5 scale; advance if ≥ 2.0. Mind means how much the result would change the plan.

| Item | Mind | Falsify | Option | Cost | Ambig | Infra | Score | Advance? |
|---|---|---|---|---|---|---|---|---|
| H-001 micro everywhere | 3 | 5 | 1 | 5 | 2 | 4 | 0.38 | no (refuted by arithmetic and E092 without a build) |
| H-002 macro only | 3 | 4 | 2 | 2 | 3 | 1 | 4.0 | yes (T-003) |
| H-003 meso authoritative | 5 | 4 | 5 | 3 | 2 | 2 | 8.3 | yes |
| H-004 tasks/LabRuntime | 3 | 5 | 1 | 1 | 1 | 2 | 7.5 | yes (cheap kill, T-001) |
| H-005 fs-system kernel | 2 | 4 | 2 | 2 | 2 | 4 | 1.0 | no (refuted on contracts) |
| H-006 time-stepped | 3 | 5 | 2 | 2 | 1 | 2 | 7.5 | yes (T-001 / A-003) |
| H-007 live co-sim | 4 | 4 | 3 | 4 | 3 | 3 | 1.3 | no as a build; its falsifier T-010 advances |
| T-001 kernel throughput bench | 4 | 5 | 3 | 2 | 1 | 2 | 15 | yes |
| T-002 Davis/TPC sensitivity | 3 | 4 | 3 | 2 | 2 | 2 | 4.5 | yes |
| T-003 macro vs meso queue | 4 | 4 | 4 | 2 | 2 | 2 | 8.0 | yes |
| T-004 D0 cross-ISA gate | 3 | 5 | 4 | 2 | 1 | 3 | 10 | yes |
| T-005 EP 724 yard calibration probe | 4 | 3 | 4 | 3 | 3 | 2 | 2.7 | yes |
| T-006 max-plus = meso (deterministic) | 2 | 5 | 3 | 1 | 1 | 1 | 30 | yes |
| T-007 deadlock fuzz | 3 | 5 | 3 | 2 | 1 | 1 | 22.5 | yes |
| T-008 CRN variance ratio | 3 | 4 | 4 | 1 | 2 | 1 | 24 | yes |
| T-009 single-replication wall time | 3 | 4 | 2 | 2 | 2 | 2 | 3.0 | yes |
| T-010 micro replay of meso | 5 | 4 | 4 | 3 | 2 | 2 | 6.7 | yes |
| T-011 focus-region boundary test | 3 | 3 | 3 | 3 | 3 | 2 | 1.5 | no (after T-010) |

---

## 4. Evidence pack (refuter-first)

Each entry gives the source anchor, the verbatim excerpt, and the hypotheses it supports and refutes.

**EV-001 — asupersync per-task cost.**
- Source: `~/projects/asupersync/README.md:1217-1239` (row at :1232); E042.
- Excerpt: "spawn + join from a task, 4 workers | 4.4–10.7 µs | 0.30–0.74 µs | 12–23×"; "mpsc ping-pong round trip, 4 workers | 1.37–2.13 µs".
- refutes: [H-004] · supports: [H-003].
- Note: with ~5.9×10⁶ events per continental sim-day (A-001), the task overhead alone is 26–63 s per sim-day, against 2.9–5.9 s for the whole meso kernel (A-002).

**EV-002 — survey recommendation on the lab runtime.**
- Source: `R4_asupersync_suite_and_gym_survey.md:189`.
- Excerpt: "Lab runtime to test the daemon, not to be the simulation clock."
- refutes: [H-004] · supports: [H-003].

**EV-003 — counter-evidence: mining ran its DES on LabRuntime.**
- Source: `~/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:2800`.
- Excerpt: "A discrete-event simulation runs on deterministic virtual time (asupersync `LabRuntime`, E012)".
- supports: [H-004] · refutes: [] (refutation attempt *against H-003's posture*).
- Adjudication: a haul fleet is about 10²–10³ entities with about 10⁴–10⁵ events per shift. Rail at continental scale is about 10⁶–10⁷ events per day. The precedent does not address the cost regime, nor INV-NUM-03 independence from co-tenant worlds. Recorded as AN-002.

**EV-004 — no free signal or block data.**
- Source: `R5_free_rail_data_sources.md:179`, `:367-368`; E092.
- Excerpt: "**Signals and blocks**: no authoritative free source. Partial coverage from OSM, Form 54 'Method of Operation', and Form 71 `tracksignaled`."
- Excerpt: "Signal locations, block layout, control method by segment (CTC, automatic block, dark territory)…" listed as a gap.
- refutes: [H-001, H-007 for real networks] · supports: [H-003 with evidence-coloured authority units].

**EV-005 — what micro validation costs.**
- Source: W4, TEDS Vol I abstract (DOT/FRA/ORD-20/24, June 2020).
- Excerpt: "Train speed predictions are within 2–3 mph of the measured speed. Coupler forces, as high as 200 kips, are within ± 20%, and brake system pressures are within 3–5 psi, of measured data."
- Note: the validation used data "collected from a revenue service unit train", an instrumented test. Comparable telemetry is unobtainable to us without a partner (E068, E093).
- supports: [H-003 (micro as bounded offline tier, validated against published cases)] · refutes: [H-001 (its realism rests on validation we cannot do at scale)].

**EV-006 — Davis coefficients are uncertain and conservative.**
- Source: W3, Szanto 2016, pp. 1–4.
- Excerpts:
  - "The original form of the Davis equation for freight cars was: R' = 1.3 + 29/w + 0.045v + 0.0005av²/wn";
  - "The 'Modified' Davis equation for Freight Cars published in AAR RP-548 takes the form: R' = 1.3 + 72.5/wn + 0.015v + 0.055v²/wn";
  - "It is known to give conservative resistance values";
  - Pilbara fit "A = 4.5 N/tonne (= 0.9 lb/ton ~ 65% of the RP-548 value)".
- supports: [H-003]. GB-1 shows the timing effect is small (2–5% on grade, about 0 when speed-limited) while the energy effect is −15%.
- refutes: [H-007, H-001 claims that live micro is needed for *network timing*].

**EV-007 — macro tools can replicate punctuality.**
- Source: W6, Johansson et al. 2022.
- Excerpt: "both the microscopic and the macroscopic tools replicated the empirical punctuality fairly well"; also "further studies are needed".
- refutes: [H-001 (micro is not necessary for punctuality on a line)].
- supports (weakly): [H-002 for line-level punctuality].
- Limits: one Swedish line between two freight yards. Yards, crews and car connections are not tested.

**EV-008 — North American practice is dispatch-emulating train-level simulation.**
- Source: W5 (RailTEC).
- Excerpt: RTC is "The de facto North American standard rail simulation standard", and "RTC emulates real dispatcher decisions in moving trains across a rail network."
- refutes: [H-002 as sole kernel (the reference practice for NA capacity studies is train-level with dispatch logic)] · supports: [H-003, H-001].

**EV-009 — congestion is nonlinear and capacity is stochastic.**
- Source: DR:146, DR:148; E063.
- Excerpts: "Railroad capacity is a stochastic operating property rather than a fixed trains-per-day number"; "Congestion is nonlinear… it increases meet/pass conflicts and schedule variance, which creates terminal bunching and missed crew windows; those delays then reduce effective capacity further."
- refutes: [H-002 (static delay functions do not include the crew-window feedback)] · supports: [H-003 (crew HOS expiry as an endogenous event)].

**EV-010 — car connections dominate the car cycle.**
- Source: DR:112; E064.
- Excerpt: "How many scheduled connections did the car make, and how long was it unavailable to earn revenue?"
- refutes: [H-002, and any meso variant without car identity] · supports: [H-003 (cars as entities with trip plans)].

**EV-011 — fs-system is a continuous hybrid kernel with no event location.**
- Source: `fs-system/CONTRACT.md:3` ("Status: version 0"), `:786` ("The kernel locates no event"), `:144-146` (float `event_times_s`), `:1285` ("Deterministic. Sequential"); `capability-maturity.json` `coupled.multiphysics` L1; R1:327 ("No event queue, queueing or resource DES").
- refutes: [H-005 as kernel] · supports: [H-003].
- Partial support for H-005 at T2b only:
  - `:233` "One opened snapshot resumes into several systems, which then go on alone (a fork)";
  - the fs-ports `LoadLine` for dry friction (`fs-ports/CONTRACT.md` "The load line"), a natural fit for friction draft gear.

**EV-012 — fs-tropical is small, float-based and capped.**
- Source: `fs-tropical/src/lib.rs:26-32`; `fs-tropical/CONTRACT.md:23-26`.
- Excerpt: `MAX_TASK_DAG_NODES: usize = 4_096`, `MAX_TROPICAL_MATRIX_NODES: usize = 256`; "`max_cycle_mean(&[Vec<f64>])`… Dense dimensions are capped".
- refutes: [the R1:328 / R1 §5.3 reading that fs-tropical is a "direct fit" at subdivision scale].
- supports: [H-003's lift-and-extend: an i64 sparse max-plus with fs-tropical as the small-case oracle].

**EV-013 — Philox draws are pure functions of identity.**
- Source: `fs-rand/CONTRACT.md:9`, `:126`.
- Excerpts: "`StreamKey { seed: u64, kernel: u32, tile: u32 }`"; "A draw is a pure function of (seed, kernel, tile, index) — never of thread/worker/order".
- supports: [H-003 RNG design]. It is neutral on the others.

**EV-014 — determinism classes and the weakest-input rule.**
- Source: FrankenRobotics plan:24089 (D0 includes "exact-integer kernels… integer and uniform random draws"), :24091 (D2 includes independence from "batch size, slot, co-tenant worlds… shard count"), :24099 ("The weakest input wins (INV-NUM-06)").
- supports: [H-003 (integer meso ⇒ D0; quantize-at-boundary keeps floats out)] · refutes: [H-004 (a schedule-seeded runtime is not a world-addressed class)].

**EV-015 — hours of service are hard limits.**
- Source: W1, 49 USC 21103.
- Excerpts: "remain or go on duty for a period in excess of 12 consecutive hours"; "has had at least 10 consecutive hours off duty during the prior 24 hours"; "in any calendar month where the employee has spent a total of 276 hours"; limbo "to exceed a total of 30 hours per calendar month spent".
- supports: [H-003 (crew automata with expiry events)] · refutes: [H-002 (no crew state)].

**EV-016 — what PTC is.**
- Source: W2, 49 USC 20157(i)(5).
- Excerpt: "a system designed to prevent train-to-train collisions, over-speed derailments, incursions into established work zone limits, and the movement of a train through a switch left in the wrong position."
- supports: [H-003 (PTC modelled as constraints on authority, speed, work zones and switch position, not as a dynamics tier)].

**EV-017 — public truth exists at meso-aggregate level.**
- Source: E086; R5:192-198.
- Excerpt: "terminal dwell by named yard, cars online, trains held (by type and cause)…" (weekly, per Class I).
- supports: [H-003 (meso yards are calibratable against free data)] · refutes: [H-001 (no free truth at micro level)].

**EV-018 — max-plus stability applies to periodic timetables.**
- Source: W7, Goverde 2007.
- Abstract: the paper "evaluates timetable realizability and stability using max-plus spectral analysis and quantifies robustness using critical path algorithms" on "the Dutch national railway timetable".
- supports: [H-002/T0 for periodic plans] · refutes: [max-plus as a general NA freight model]. Freight is often on demand (W6 abstract, paraphrased: freight trains on the studied line often depart on demand rather than strictly by timetable; AN-004).

**EV-019 — the time-stepping work ratio.**
- Source: A-003 calculation.
- refutes: [H-006 at meso].

**EV-020 — `scoped_cpu` is a borrowing fork/join with no task per item.**
- Source: `asupersync/src/cx/scoped_cpu.rs` module docs.
- Excerpts: "Lending CPU scope: scoped OS threads that BORROW run-local state while observing asupersync cancellation and budgets"; "No task is created here."
- supports: [H-003 replication architecture].

**EV-021 — orchestration hazard.**
- Source: `R4…:158` (FrankenNLP rule).
- Excerpt: "NEVER enter `spawn_blocking`/`scoped_cpu` while holding an engine lock; NEVER recursively create a scoped CPU team; NEVER nest a second asupersync runtime…; NEVER let a leaf kernel spawn work."
- supports: [H-003 (the kernel never spawns, and the orchestrator owns all parallelism)] · refutes: [H-004].

**EV-022 — scale of the track model.**
- Source: E100, E101.
- Excerpt: "a track-level graph would hold about 0.3M–3M elements… Switch-level topology at continental scale is therefore O(10⁵–10⁶) objects."
- refutes: [H-001 (populating aspects and interlockings for 10⁶ objects from absent data)] · supports: [H-003 (authority units aggregated at about 1–2 mi or control points; A-006)].

**EV-023 — mesoscopic as a recognised level.**
- Source: W6 search context (Cui & Martin, *Promet* 2011, as summarised by the search index; **not opened**, so treated as unverified).
- Used only as orientation and not as support. Listed so that the cross-family attack knows it was not relied on.

### Refutation attempts against the favoured H-003 (required)
- **RA-1: running time is not a function of the segment alone.** Following trains see restrictive aspects. Meets impose stop/start. PTC target braking adds time.
  - *Status:* a real threat.
  - *Mitigation:* key tables by `(segment, train class, entry state ∈ {stopped, at-speed, approach}, exit state ∈ {stop, pass, approach})`. Run T-010 (micro replay of meso trajectories, which re-simulates each train in T2a against the **realised** authority timeline).
  - *Kill:* if more than 5% of train-segments still disagree after refinement, KILL-MICRO-LIVE fires for the affected classes.
- **RA-2: agents exploit meso coarseness** (for example, an unrealistically quick restart after a meet).
  - *Mitigation:* the FrankenRobotics `tier-sensitive` perturbation flag (R4 §3.1): finalist policies are re-scored under micro replay, and a ranking flip marks them `model-conditional`.
  - *Residual:* exploitation the micro tier shares (a wrong Davis card) is undetectable by tier agreement ("agreement between tiers cannot reveal a wrong card", R4 §3.1).
- **RA-3: D0 breaks the moment a dispatcher uses floats** (LP or NN).
  - *Answer:* the dispatcher is a policy outside the kernel. Its outputs are logged actions, and replay from the action log is D0. The *policy's* class is recorded separately (weakest input wins for policy-evaluation claims, not for trajectory replay).
- **RA-4: the event count is underestimated** (aspect cascades, yard switching moves).
  - Even ×3 (about 1.8×10⁷ events per day) keeps continental meso at 9–18 s per sim-day per core (A-002). The threat to the architecture is small, but the threat to the gym budget at continental scale is real, so the gym is regional.
- **RA-5: meso yards without track-level switching moves misstate dwell.**
  - T-005 tests this against EP 724. If queue-only yards cannot reach the dwell level and variance, add the combinatorial sub-model (§9.10) before adding micro yard moves.

---

## 5. Tests (first months)

**T-001 — Kernel throughput benchmark (synthetic worlds).**
- discriminates_between: H-003 / H-004 / H-006.
- Method: build `frr-gen` synthetic worlds at three scales and measure ns per committed event and sim-days per wall-second:
  - a subdivision with 40 trains/day and 30 units;
  - a region about 1/6 of the continent;
  - the continent at about 5.9×10⁶ events/day.
- Variants:
  - (a) the pure kernel;
  - (b) the same handlers, with each entity as an asupersync task and messages over mpsc;
  - (c) a 1-s time-stepped SoA loop with the same semantics.
- Expected signal:
  - H-003: (a) ≤ 1 µs/event;
  - H-004: (b) ≥ 5× slower than (a);
  - H-006: (c) work ≥ 50× (a) in events-equivalent, with SIMD gain ≤ 16×.
- **Potency check:** a variant whose handler spins exactly 1 µs must show +1 µs/event (±20%), proving the harness resolves µs differences under host load. Run on a core-pinned, quiesced host or flag the result `host-contended`. Load was about 200 on 2026-11-27 (MOR constraints).
- Cost: 1–2 engineer-weeks after the kernel skeleton.

**T-002 — Davis/TPC sensitivity on public grade profiles.**
- discriminates_between: H-003 (micro compiles tables) / H-007 (micro must be live).
- Method:
  - build T2a point-mass TPC profiles over USGS 3DEP-derived grades (E091) for three corridors that have public train counts (STB EIS, E095);
  - vary A, B and C by ±35% (the EV-006 range) and the TE curves by ±10%;
  - measure running-time deltas per segment against the meso table quantum (1 s) and against dispatch tolerance (meet-point choice flips).
- Expected:
  - H-003: running-time deltas ≤ 2–5% and few meet-point flips;
  - H-007: deltas large enough to flip meet points routinely (> 10% of meets).
- **Potency:** perturb grade by ±0.1 percentage points (a known strong effect: 2 lb/ton, of the order of the whole Davis term at 40 mph). The test must show large deltas there, or it is blind.
- Cost: 2–3 weeks; data are public.

**T-003 — Macro vs meso on a synthetic single-track line.**
- discriminates_between: H-002 / H-003.
- Method: sweep ρ from 0.3 to 0.95 under three dispatch policies (FIFO-priority, look-ahead heuristic, rolling MIP), with and without crew expiry. Compare meso mean and p90 delay with the Kingman and M/G/1 screens (GB-2).
- Expected:
  - H-002 survives if macro is within ±10% at all ρ and under all policies;
  - H-003 if macro diverges above ρ ≈ 0.7, or under crew expiry, or by policy.
- **Potency:** inject a known +15% service-time inflation into meso only. The comparison must flag it at ρ = 0.5.
- Cost: 1 week once the kernel exists.

**T-004 — D0 gate.**
- discriminates_between: H-003's D0 claim versus "D2 at best".
- Method: identical trace digests across:
  - x86_64 and aarch64 (owner has both classes of machine: OPEN-11);
  - debug and release;
  - 1 and N replication workers;
  - batch size 1 and 256 (VecEnv);
  - a straight run versus snapshot → restore → continue;
  - 1,000 seeds.
- **Potency (mutation):** a build that (i) iterates a `HashMap` in a handler, or (ii) uses one `f64` `exp` in a service-time draw, must fail the gate on at least one axis. Otherwise the gate cannot see what it is meant to forbid.
- Cost: 1 week plus CI time.

**T-005 — Yard calibration probe against EP 724.**
- discriminates_between: queue-only meso yards / queue + combinatorial yards / F-Q3 (no discrimination possible).
- Method:
  - pick 5 named yards (weekly dwell, E086);
  - parameterise the yard topology from OSM, NAIP and Rail Yards (E081, E083);
  - fit hump/server rates on 2 years;
  - forecast held-out weeks' dwell;
  - compare with a persistence baseline.
- Expected:
  - queue-only adequate if it beats persistence and matches week-to-week variance within 30%;
  - combinatorial needed if the level fits but variance or tail does not;
  - F-Q3 holds if no parameterisation beats persistence.
- **Potency:** shuffle the week labels of the input volumes. A model that still "fits" is fitting noise.
- Cost: 2–3 weeks.

**T-006 — Max-plus equals meso (deterministic periodic plan).**
- discriminates_between: kernel correctness / max-plus tier correctness (a mutual oracle).
- Method: generate random periodic plans with fixed train order, no stochasticity and no reordering dispatch. Compare λ (exact rational over i64 ticks) with meso's realised cycle time, and delay propagation of injected initial delays.
- Expected: **exact equality** (PO-TIER-03).
- **Potency:** swap two trains' order in meso only. The test must report inequality.
- Cost: 3–5 days.

**T-007 — Deadlock fuzz.**
- discriminates_between: avoidance rule correct / rule incomplete.
- Method: random single-track networks with siding lengths, train lengths straddling siding lengths, and a random legal dispatcher, over 10⁶ episodes. Assert no circular wait.
- **Potency:** run the same fuzz with the naive rule ("grant if the next unit is free"). It must find deadlocks within 10⁴ episodes.
- Cost: 3–5 days.

**T-008 — CRN variance ratio.**
- discriminates_between: entity-keyed latent-life RNG / naive sequential RNG.
- Method: paired comparison of two dispatch policies over 200 seeds each way. Compute Var(Δ) for each RNG design.
- Expected: entity-keyed gives a variance ratio ≥ 5× (HYPOTHESIS).
- **Potency:** compare policy A against itself. Var(Δ) must be exactly 0 under entity-keyed RNG and nonzero under naive RNG.
- Cost: 2 days.

**T-009 — Single-replication wall time at continental scale.**
- discriminates_between: KILL-KERN-PDES fires / does not fire.
- Method: run T-001's continental world for one sim-year on one core.
- Expected: ≤ 1 h (A-002). PDES is needed only if > 2 h **and** a named decision needs single-replication latency (§9.16).
- **Potency:** none needed; it is a direct measurement. Report host load.
- Cost: hours.

**T-010 — Micro replay of meso trajectories (TA-1).**
- discriminates_between: H-003 (tables suffice) / H-007 (live coupling needed).
- Method: take 1,000 meso trajectories. For each train, re-simulate T2a (and T2b for the heavy classes) along its realised authority timeline (the same stops, aspect states and holds). Compare arrival times per segment.
- Expected: H-003 if ≥ 95% of train-segments agree within max(60 s, 2%).
- **Potency:** inject a deliberate +5% bias into one train class's table. TA-1 must flag that class and only that class.
- Cost: 2–3 weeks; needs T2a.

**T-011 — Focus-region boundary test** (deferred; runs only if a macro/meso hybrid run is requested). Compare a meso focus region with macro boundary injection against an all-meso run on synthetic networks.

---

## 6. Assumptions

**A-001 — Event volume of a continental meso sim-day** (scale_physics).

```
calculation:
  train_miles_US_ClassI ≈ 5.0e8 train-mi/yr   # ASSUMPTION; resolve with STB R-1 sched. 755 (E087)
  NA_factor ≈ 1.3                              # + CA, MX, regionals; ASSUMPTION
  train_mi_day = 5.0e8/365 × 1.3 = 1.78e6 train-mi/day
  authority unit length ≈ 2.0 mi               # ASSUMPTION (ABS/CTC block order)
  unit events = 1.78e6 / 2.0 × 2 (enter, release) = 1.78e6 ev/day
  dispatch/grant events ≈ 0.5 × unit events   = 0.89e6 ev/day
  yard: 1.2e5 loads/day × 2 (load+empty) × 2.5 yard visits × 5 events/visit = 3.0e6 ev/day
  crews: 1.5e4 crew starts/day × 6 = 9.0e4 ; locomotives: 2.5e4 × 4 = 1.0e5
  total N_ev ≈ 5.9e6 events / sim-day  (plausible range 2e6 – 2e7)
```
FACT cross-check: E102 assumed 10⁷ as an order of magnitude. A-001 agrees within 2×.

**A-002 — Meso handler cost** (TARGET, not physics).

```
calculation:
  c_ev = 0.3 – 1.0 µs/event (heap pop/push O(log n) with n ≤ 1e6 pending, handler, cache misses)
  continental: 5.9e6 × (0.5 µs) = 2.9 s/sim-day → 0.34 sim-day/s → 17.8 min/sim-year (per core)
               5.9e6 × (1.0 µs) = 5.9 s/sim-day → 0.17 sim-day/s → 35.7 min/sim-year
  task-per-event overhead (E042): 5.9e6 × 4.4 µs = 26 s ; × 10.7 µs = 63 s  per sim-day
```

**A-003 — Time-stepped versus event-driven work, subdivision** (scale_physics).

```
calculation:
  subdivision: 40 trains/day, mean ~10 trains present, Δt = 1 s
  time-stepped train-updates/day = 86,400 × 10 = 8.6e5
  event-driven events/day ≈ 40 × 30 units × 2 × 1.5 (+dispatch) + 200 ≈ 3.8e3
  ratio ≈ 8.6e5 / 3.8e3 ≈ 227×  ≫ SIMD/batch gain (≤ 16×)
```

**A-004 — Snapshot size and fork cost, continental** (scale_physics).

```
calculation:
  authority units 3e6 × 32 B = 96 MB ; cars 2e6 × 64 B = 128 MB ; locomotives 4e4 × 256 B = 10 MB
  crews 6e4 × 128 B = 8 MB ; pending events 1e6 × 40 B = 40 MB ; trains 1e4 × 512 B = 5 MB
  total ≈ 287 MB ; fork by memcpy at ~10 GB/s ≈ 29 ms
  subdivision world: < 1 MB ; fork < 0.1 ms
```

**A-005 — Micro cost** (scale_physics).

```
calculation:
  T2b lumped-mass LTD: N = 110 bodies, dt = 5 ms (stiff draft gear), ~60 flop/body/step
  steps per train-hour = 3600/0.005 = 7.2e5 ; flop/step = 6.6e3
  at ~1 GFLOP/s effective scalar: 4.75 s per train-hour → ~760× real time
  corridor 40 trains × 8 h = 320 train-h → 25 min per sim-day per core (micro everywhere: H-001)
  continental micro-everywhere: ~1.78e6 train-mi/day ÷ ~25 mph ≈ 7.1e4 train-h/day × 4.75 s
        ≈ 3.4e5 s ≈ 3.9 core-days per sim-day      → refutes H-001 on cost
  T2a point mass, dt = 1 s, ~100 ns/step: 0.36 ms per train-hour → ~10^4 train-h/s/core
```

**A-006 — Running-time table size** (scale_physics).

```
calculation:
  naive key over NARN arcs: 3.0e5 arcs × 64 train classes × 4 entry/exit states × 16 B = 1.23 GB
  timing-segment key (between control points/sidings): ~5e4 segments × 64 × 4 × 16 B ≈ 0.2 GB
  → key tables on timing segments; memoise on demand; content-address each table
```

**A-007 — Davis and grade magnitudes** (scale_physics). Values are illustrative; the formula is FACT from W3.

```
calculation:
  car 286,000 lb = 143 short tons, 4 axles → w·n = 143 t ; V = 40 mph
  RP-548: 1.3 + 72.5/143 + 0.015×40 + 0.055×40²/143 = 1.300 + 0.507 + 0.600 + 0.615 = 3.02 lb/ton
  grade: 2000 lb/ton × 1% = 20 lb/ton per percent → 0.15% grade ≈ 3.0 lb/ton = all of Davis at 40 mph
  100 cars = 14,300 t → R = 43,200 lbf ; at 1% grade +286,000 lbf
```

**A-008 — Bottleneck capacity of single track** (scale_physics, illustrative).

```
calculation:
  bottleneck section occupancy per train τ = 30 min run + 5 min clearance = 35 min
  theoretical capacity ≈ 1440/35 = 41.1 trains/day (both directions, if meets fit)
```

**A-009 — Compute.**
- 36 cores on the largest owner machine (MOR constraints).
- Assume 16 effective cores under contention for budgets. This is an ASSUMPTION; load was about 200 on 2026-11-27.

**A-010 — Gym decision epochs.**
- About 100–300 dispatch decision epochs per subdivision sim-day: grants at control points, meets and crew calls. This is an ASSUMPTION.
- Policy inference, not the environment, is the gym bottleneck (A-003 and §9.15).

**A-011 — Tick.**
- 1 ms ticks in `i64` cover 2⁶³ ms ≈ 2.9×10⁸ years, so overflow is not a concern (arithmetic).
- The micro dt of 5 ms is an integer number of ticks.
- The meso table quantum is 1 s (DESIGN).

---

## 7. Anomalies

- **AN-001 — E102 misquotes E042.**
  - E102 computes "at 10–23 µs per asupersync spawn+join (E042)". The README table gives **4.4–10.7 µs**; "12–23×" is the *ratio* to tokio (`asupersync/README.md:1232`).
  - Corrected: 10⁷ events × 4.4–10.7 µs = 44–107 s per sim-day, not 100–230 s. The conclusion that tasks per event are unaffordable is unchanged, but the MOR number should be corrected by the adjudicator.
- **AN-002 — Doctrine conflict between the model project and the survey.**
  - Mining's DES runs on LabRuntime virtual time (EV-003). R4 says the lab runtime should test the daemon and not be the sim clock (EV-002), and the session doctrine says "pure deterministic event kernel".
  - It fits no single hypothesis cleanly: mining had a smaller scale and different needs.
  - B2 resolves it for rail in favour of the pure kernel (§8) and recommends the mining plan be re-examined by its owners. This pass does not change it.
- **AN-003 — "Direct fit" claim versus caps.**
  - R1 §5.3 calls `fs-tropical` "a direct fit for timetable stability analysis". The crate caps dense matrices at 256 nodes and DAGs at 4,096 nodes, uses f64, and is 721 lines (EV-012).
  - A subdivision with 40 trains/day × 20 timing points is about 800 events per period, already past the cap. "Direct fit" holds for the *algebra*, not the *implementation*.
- **AN-004 — Max-plus presumes periodic plans; much NA freight is not periodic.**
  - Tonnage, unit and on-demand trains break the x(k+1) = A⊗x(k) premise. W6's abstract (paraphrased) says freight trains on its Swedish line often depart on demand rather than strictly by timetable.
  - Max-plus therefore covers only the scheduled subset: PSR trip plans, intermodal and scheduled manifest.
  - This fits H-002 only partially and H-003 without contradiction. It is recorded because it limits T0's validity box.
- **AN-005 — The B term of Davis may be negative in fits** (W3: "the B term was negative, i.e -265 N/km/h").
  - A model-form uncertainty in T2 that no current hypothesis needs, but it bounds what "Validated" can mean for energy QoIs.
- **AN-006 — The physics-richest tier is the least calibratable.**
  - Free truth exists at yard-dwell and system-speed level (EV-017), not at segment dynamics (EV-004, EV-005).
  - This is the reverse of what a "bottom-up" simulation (E001) would want. It fits H-003, but it means the bottom-up claim must be carried by *verification* (micro is internally correct) and *aggregate calibration* (meso), never by segment validation. That is a credibility risk under Loss #1.

---

## 8. Adjudication

| H | State | Reason |
|---|---|---|
| H-001 | **refuted** | refuted_by: EV-004 (no block/signal data), A-005 (≈ 3.9 core-days per sim-day for micro everywhere), EV-005 (validation needs telemetry we cannot get), EV-007 (micro is not needed for line punctuality). Its *components* survive as T2 and as interlocking route locking inside meso |
| H-002 | **refuted as kernel; survives as T0** | refuted_by: EV-009 (feedback via crew windows), EV-010 (connections), EV-015 (crew law), EV-008 (NA practice). supported_by (as a screen): EV-007, EV-018. T-003 decides its validity box |
| H-003 | **confirmed-provisional** | supported_by: EV-001, EV-002, EV-006, EV-011, EV-013, EV-014, EV-017, EV-020, EV-021, A-001–A-003. Open threats RA-1 to RA-5; must pass T-001, T-004 and T-010 at M1 (GATE-KERN-01/02, GATE-TIER-01) |
| H-004 | **refuted** | refuted_by: EV-001 (26–63 s per sim-day of pure overhead against 2.9–5.9 s for the kernel), EV-002, EV-014 (INV-NUM-03), EV-021. EV-003 is precedent at another scale (AN-002) |
| H-005 | **refuted as kernel; deferred as T2b substrate** | refuted_by: EV-011 (no event queue, float clock, v0, L1), E021 (asupersync split), E012 (lift-only). Deferred: draft gear as an fs-ports `LoadLine` Component, contributed upstream under the kitchen pattern (E028) after GATE-FSIM-RECONV |
| H-006 | **refuted at meso; confirmed inside T2 integrators** | refuted_by: A-003 (≈ 227× work against ≤ 16× gain) |
| H-007 | **superseded by H-003** | superseded_by: the pure memoised micro oracle plus TA-1 (T-010). Revived only by KILL-MICRO-LIVE |

On **F-Q3** (continental not checkable):
- **Partially upheld.** Continental meso is a *study* instrument only for questions whose answer is robust across the parameterisations that the public aggregates cannot rule out.
- It must print `reality: no-claim` (E046) until segment truth arrives (U05).
- The gym runs on regional and synthetic worlds.

---

## 9. Verdict for the plan (DESIGN)

### 9.1 Architecture in one picture

```
                 ┌──────────── frr-run (asupersync 0.7: regions, budgets, scoped_cpu, fsqlite results) ───────────┐
                 │  sweep region ─ map_reduce(bounded) ─► [world 1] [world 2] … [world N]  (one OS thread / world)  │
                 │  gym daemon: one session actor per VecEnv batch; reserve→commit actions; LabRuntime tests only   │
                 └───────────────────────────────────────────────▲────────────────────────────────────────────────┘
                                                                 │ cancel: FnMut()->bool (R-2), event budget
   T0 macro (frr-macro, frr-maxplus)  ◄── fitted/validated ──  T1 MESO KERNEL (frr-kernel)  ── quantized tables ──◄ T2a point-mass TPC (frr-tpc)
   screens, flow, λ, delay–volume         (TA-2, TA-3)         integer ticks, total order,                         T2b lumped-mass LTD (frr-ltd)
   validity box; refuses outside                               authority units, yards, crews,  ── pure memoised ──◄  (on-demand oracle; TA-1)
                                                               cars, locos; D0; snapshot/fork
                                                                 │ usage summaries (per period)            T3 VTI/degradation (offline consumers of MGT,
                                                                 ▼                                             axle-load spectra; correlation cards, Estimated)
                                                   commercial layer / FA bridge (E014: one summary per period, never per event)
```

### 9.2 Time and the event key

- **DESIGN.** `Tick = i64` milliseconds since the scenario epoch.
  - The epoch is a declared UTC instant.
  - Calendar mapping (crew months, local day/night) is a pure function of declared time-zone rule data, which are part of the scenario identity. The tz rule for HOS calendar months is OPEN-5.
- **DESIGN.** The event order is total and lexicographic:

```rust
pub type Tick = i64;                                 // ms since scenario epoch (A-011)

#[repr(transparent)] #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct EntityId(u64);                            // kind:u8 | generation:u16 | index:u32 (index fits fs-rand `tile: u32`)

#[repr(u8)] #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {                                     // order WITHIN a tick (DESIGN)
    Exogenous   = 0,  // weather cell changes, demand arrivals, latent failures realised, interventions (forks)
    InfraChange = 1,  // slow orders, outages, method-of-operation changes, work-zone limits
    Release     = 2,  // authority units cleared by tail; resources returned  (release-before-grant)
    Movement    = 3,  // head enters unit, arrival at timing point, stop/start
    Grant       = 4,  // dispatcher grants committed (validated against legal set)
    Yard        = 5,  // inspect / hump / pull / assemble / air test
    Crew        = 6,  // on-duty, HOS expiry, relief, rest complete
    Decision    = 7,  // policy decision epoch boundary (gym step returns here)
    Observe     = 8,  // observation & usage emission, snapshots, digest checkpoints
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct EventKey {
    pub t: Tick,
    pub phase: Phase,
    pub target: EntityId,   // entity whose handler runs
    pub origin: EntityId,   // entity whose handler scheduled it (or Scenario/Intervention pseudo-entities)
    pub oseq: u32,          // origin's monotone schedule counter, stored IN origin's state (snapshotted)
}   // (origin, oseq) is unique ⇒ keys are unique ⇒ order is total and independent of queue implementation
```

- **DESIGN.** The queue is any correct priority queue: a 4-ary heap first, a ladder or calendar queue later if T-001 profiles say so. Because keys are unique and totally ordered, **the choice of queue cannot change the trajectory**. This is PO-KERN-01, and the T-004 mutation catches a violation.

### 9.3 State, handlers and purity

```rust
pub struct World {
    clock: Tick,
    queue: EventQueue<Event>,              // Event = { key: EventKey, kind: EventKind /* ≤ 32 B payload enum */ }
    net:   NetState,                       // AuthorityUnit occupancy, direction locks, route locks, slow orders
    trains: Arena<Train>, cars: Arena<Car>, locos: Arena<Loco>, crews: Arena<Crew>, yards: Arena<Yard>,
    tables: TableSet,                      // content-addressed running-time / headway / dwell quantile tables
    rng:   RngCtx,                         // world seed + stream-registry digest; NO mutable counters
    usage: UsageAccumulators,              // per-period summaries (train-mi by unit×railroad, car-days, crew-h, fuel)
    trace: TraceDigest,                    // rolling BLAKE3 over committed (key, payload-digest), checkpoint every 4096
    id:    WorldIdentity,                  // scenario digest, code rev, fidelity-manifest digest, table digests, D-class
}

pub trait Handler {
    /// Pure in (world-slice, event): no clock, IO, ambient RNG, threads or allocation-order dependence.
    fn apply(w: &mut World, ev: &Event, fx: &mut Effects) -> Result<(), KernelRefusal>;
}
pub struct Effects { pub schedule: SmallVec<[Event; 4]>, pub obs: SmallVec<[ObsRecord; 2]> }

pub fn run_until(w: &mut World, stop: StopRule, policy: &mut dyn Policy,
                 cancel: &mut dyn FnMut() -> bool,      // Rule R-2 (E012): polled every 4096 events
                 budget: EventBudget) -> RunReport;      // maps to asupersync cost_quota in frr-run
```

**Purity rules (DESIGN, enforced as lints and dependency gates):**
- no `std::time`, `rand`, `HashMap`/`HashSet` iteration, threads or asupersync in `frr-kernel`;
- no `f32`/`f64` in **meso state or meso transition arithmetic** (floats are allowed in policies, in T0/T2, and in reporting);
- every quantity in meso state is integer:
  - ticks;
  - millimetres for positions and lengths;
  - kilograms for masses;
  - counts;
  - fixed-point money is not in the kernel (commercial layer).

### 9.4 Stochasticity and RNG

- **DESIGN.** Lift the `fs-rand` Philox4x32-10 core with its KAT (Wave-0 lift, as mining did; R1 §5.1), with the provenance header and `registries/lifts.toml` guard.
- The draw is `draw(world_seed, stream: u32, entity: u32, ordinal: u64) -> u64`. This maps directly onto fs-rand's `StreamKey{seed, kernel=stream, tile=entity}` and `index=ordinal` (EV-013).
- **Ordinals live in entity state.** For example, `Loco.failure_ordinal` and `Car.yard_visit_ordinal` are snapshotted, so there are no global counters.
- **DESIGN — integer distributions.** Every meso distribution is an `IntQuantileTable { q: [Tick; 4097] }` (or a count table) built offline, with its own digest. Sampling takes a uniform `u32` and does integer linear interpolation between knots, so it is **D0**.
  - The tables are built from fitted laws by an f64 tool and are then *data* (quantize-at-boundary). The fitting tool's class is recorded on the table.
- **DESIGN — exogenous versus endogenous streams.**
  - *Exogenous* streams depend only on `(world, stream, entity, ordinal)`, never on policy:
    - latent equipment lives, drawn in **usage units** (locomotive operating hours, car-miles, track MGT);
    - weather-cell Markov states per (cell, day);
    - demand arrivals per (OD, day).
  - *Endogenous* streams (service times at a visit) are keyed by `(entity, visit ordinal)`.
  - The result is **latent-life CRN**: two policies, or two fork branches, face the same broken locomotives at the same *usage*, the same storms on the same days and the same shipments. Paired comparisons (fs-eproc `PairwiseRace`, `fs-eproc/CONTRACT.md:17`) get their variance reduction by construction (T-008).
- **DESIGN — stream registry.** `frr-streams.toml` lists every stream with:
  - id;
  - physical meaning;
  - keying entity kind;
  - exogenous/endogenous flag;
  - unit;
  - source card and evidence colour (Verified/Validated/Estimated);
  - `beyond-card` flag for randomisation ranges (E046).
- **OPTION (HYPOTHESIS).** Multilevel Monte Carlo across tiers: macro as level 0, meso as level 1, with levels coupled by sharing the exogenous streams. The `fs-uq` `mlmc_estimate` contract already requires that "level ℓ returns the correction Y_ℓ driven by one germ" (`fs-uq/CONTRACT.md:37-43`). Its value is unproven; it is a candidate for capital-study cost reduction after T-003.

### 9.5 Determinism classes per tier

| Component | Class (DESIGN/TARGET) | Why |
|---|---|---|
| T1 meso kernel given (scenario, tables, action log) | **D0** | Integer state and integer draws (EV-014: "exact-integer kernels… integer and uniform random draws") |
| Content-addressed tables (outputs of T2/fitting) | D0 *as data*; the producing run's class is recorded on the table | Quantize-at-boundary |
| T2a TPC, T2b LTD | D2 per ISA (f64, fixed order); D1 if lifted `fs-math::det` transcendentals are used (OPEN-10) | Floats |
| T0 macro (LP/flow, queueing in f64) | D2 / D3 | Solver tolerance |
| Policies (heuristic: D0/D2; NN or LP dispatchers: D2/D4) | Recorded per policy | Weakest input wins for *evaluation claims* (INV-NUM-06) |
| Gym `fast-training` | D4, learner only; never evidence (E046) | FrankenRobotics §35.2 |

**DESIGN.** The **trajectory replay class** is the meso class given the logged actions, which is D0. The **policy-evaluation class** is min(D0, policy class, table-producer class). Both are printed on every result.

### 9.6 Snapshot, restore and fork

**DESIGN.**

```rust
pub struct SealedSnapshot { header: SnapHeader, body: Vec<u8> /* canonical LE, queue in key order */, digest: [u8; 32] }
pub struct SnapHeader { schema: u32, world_identity: Blake3, clock: Tick, events_committed: u64, trace_digest: Blake3 }

fn snapshot(w: &World) -> SealedSnapshot;
fn restore(s: &SealedSnapshot, expect: &WorldIdentity) -> Result<World, SnapshotRefusal>; // ForeignWorld, Schema, Decode
fn fork(s: &SealedSnapshot, interventions: &[Intervention]) -> Vec<World>;               // lineage recorded
```

- The pattern is lifted from fs-system: it hashes the description plus parameters into a problem identity and refuses a foreign snapshot. fs-system's own words are "One opened snapshot resumes into several systems… (a fork)" (`fs-system/CONTRACT.md:233`).
- B2 lifts the **pattern**, not the code, which avoids `fs-exec` and asupersync coupling (R-1).
- **Interventions** are events at `Phase::Exogenous`, with `origin = Intervention(branch)` and a branch-local `oseq`. For example:
  - close a unit;
  - add a siding;
  - change a dispatch policy;
  - inject a storm.
- **Counterfactual discipline.** Because exogenous randomness is latent-life keyed, a fork's only differences are the intervention and its consequences. **PO-SNAP-02:** two forks with identical (empty) interventions produce identical digests.
- **Gym.** `VecEnv::snapshot(mask)` and `restore` operate per world. A subdivision world is under 1 MB (A-004), so teleport and restore cost microseconds.

### 9.7 Tier contract, fidelity manifest, tier-agreement tests

**DESIGN — tiers.**

| Tier | What it is | Must reproduce (QoIs) | Validated against | Validity box (refuse outside) |
|---|---|---|---|---|
| **T0 macro** | Bottleneck queueing screens (Kingman, M/G/c), max-plus λ and delay propagation for periodic fixed-order plans, OD flow assignment (fnx `network_simplex_int`, E043) with meso-fitted delay–volume functions | Mean delay vs volume per bottleneck; practical capacity at a declared delay threshold; cycle-time bounds; corridor flows | **T1 meso** (TA-2, TA-3) | ρ ≤ 0.8 (TA-2 sets the exact value); periodic plans only for max-plus; no crew or connection QoIs |
| **T1 meso** (authoritative) | §9.2–9.11 | Train running and dwell times, meets, delays; car connections made/missed; yard dwell; crew recrews and HOS; locomotive availability; usage (MGT, train-miles) | **T2a/T2b by replay** (TA-1); queueing analytics (TA-4); max-plus (TA-3); conservation laws (PO-KERN-03); *calibrated* (not validated) against EP 724, Form 55 and NEI aggregates | Declared by the fidelity manifest; authority units with `Estimated` method of operation are flagged in outputs |
| **T2a point-mass TPC** | Train as one mass: TE/DB curves, Davis, grade, curvature (when geometry permits), speed limits, PTC target-braking profile | Running time, energy at the wheel, speed profile | Closed forms (verification); T2b (TA-5) | Adhesion-limited starts flagged |
| **T2b lumped-mass LTD** | N-body chain, draft-gear and coupler laws, brake-pipe propagation, distributed power | In-train forces, slack action, stopping distance, energy | Analytic two-mass and energy balance (verification); published TEDS validation cases, digitised, with acceptance **speed within 3 mph, coupler force within ±20% for forces up to about 200 kips** (the levels TEDS Vol I reports achieving, EV-005; Vol II's "> 100 kips" criterion is unverified here) | Validated only on reproduced published cases; otherwise Estimated |
| **T3 VTI / degradation** | Not a runtime tier: offline consumers of T1 MGT and axle-load spectra (track-quality correlation cards, Estimated) | Defect rates and slow-order generation as an exogenous stream back into T1 | Literature cards only (E023, E024, E026 gaps) | No contact mechanics until frankensim has Kalker/FASTSIM (E026) |

**DESIGN — the fidelity manifest** (per scenario, part of the world identity):

```toml
[fidelity]
kernel = "meso"                        # T1 always authoritative
running_time_default = "T2a"           # tables compiled from point-mass TPC
[[train_class]]
id = "unit-bulk-dp"                    # train-makeup / DP / tonnage-rating decisions
running_time = "T2b"                   # tables compiled from LTD; forces available via oracle
force_oracle = true                    # pure memoised T2b call (key: consist, route profile, control policy)
[[region]]
id = "focus:sub-A"
detail = "meso"
[[region]]
id = "elsewhere"
detail = "macro-boundary"              # trains injected at boundary as arrival processes (T-011 before use)
```

**DESIGN — tier selection by decision class.**

| Decision class (E067) | Minimum tier | Running times | Notes |
|---|---|---|---|
| Network design, abandonment, double-track screening | T0 screen, then T1 confirm | T2a | T0 refuses outside its box |
| Siding extension and capacity | T1 | T2a (train length vs siding length in mm) | — |
| Dispatch and recovery policy | T1 | T2a; T2b for DP classes | Results are *policy-conditional* |
| Train makeup, length, DP placement, tonnage rating | T2b oracle, then T1 | T2b | Makeup feasibility becomes a T1 constraint |
| Fuel, energy, emissions | T2a/T2b | — | Estimated (Davis; GB-1) |
| Yard blocking and hump sequencing | T1 yard + combinatorial sub-model | — | E072: classical OR dominates |
| Crew planning | T1 | — | HOS as hard automata |
| Maintenance prioritisation | T3 on T1 MGT outputs | — | Estimated |

**DESIGN — tier-agreement tests.** Each has a potency mutation. "Agreement between tiers cannot reveal a wrong card" (R4 §3.1), so a TA result is *verification of approximation* and never validation of reality.

| TA | Lower vs higher | QoI and threshold (TARGET) | Potency mutation |
|---|---|---|---|
| TA-1 | T1 vs T2a/T2b replay | Segment arrival within max(60 s, 2%) for ≥ 95% of train-segments | +5% bias in one class's table must be flagged, and only that class |
| TA-2 | T0 vs T1 | Mean delay within ±25% for ρ ≤ 0.7; T0 refuses for ρ > 0.85 | +15% meso service time must be flagged at ρ = 0.5 |
| TA-3 | T0 max-plus vs T1 | **Exact** equality of cycle time and delay propagation (deterministic, periodic, fixed order) | Swap two trains in T1 → inequality |
| TA-4 | T1 yard vs M/G/c analytics | Steady-state mean wait within the 95% CI over 200 replications | Server count −1 in T1 → flagged |
| TA-5 | T2a vs T2b | Running time within 1% on grades ≤ 1% | Drop draft-gear slack → difference only in forces, not time (checks sensitivity direction) |
| TA-6 | T1 conservation | Cars, locomotives and crews conserved every event; Little's law per yard \|L − λW\|/L ≤ 1% over steady windows | Leak one car per 10⁵ events → caught |
| TA-7 | T2a verification | Constant-force and exponential-approach closed forms to 1e-9 relative | Wrong sign on the grade term → caught |

### 9.8 Signalling and movement-authority abstraction

**DESIGN.** All track is partitioned into **AuthorityUnits**, the meso resource. These are what trains hold, what PTC enforces and what dispatchers grant.

```rust
pub enum MethodOfOperation { Ctc, Abs, TrackWarrant /* dark */, YardLimits, Interlocking, OtherDeclared(u16) }
pub struct AuthorityUnit {
    id: UnitId, length_mm: u64, tracks: u8,
    method: MethodOfOperation, method_colour: EvidenceColour,   // E092: rarely Verified; from Form 71 `tracksignaled`, OSM, Form 54
    capacity: u8,               // 1 for signal blocks / warrant limits; k for restricted-speed yard-limit zones
    aspect_class: AspectClass,  // None (dark) | ThreeAspect | FourAspect  → blocks needed ahead for "clear"
    dispatcher: RailroadId,     // Rights layer (E070): who grants; tenants request from host
    ptc: PtcTerritory,          // Equipped | Excepted | Unknown
    timing_segment: SegId,      // key into running-time tables
}
pub struct TrafficSegment { units: Vec<UnitId>, direction_lock: Option<(Direction, TrainId)> } // single-track runs between control points
pub struct RouteLock { interlocking: IlId, conflict_set: BitSet<UnitId> } // conflicting routes through switches/diamonds
```

- **Fixed blocks, CTC and ABS.**
  - A train's occupancy of unit u runs from "head reserves u" to "tail clears u + release time".
  - A train runs at track speed only if `aspect_class.blocks_ahead` further units are clear. Otherwise its running time is taken from the *approach* entry/exit state of the table.
  - In CTC, grants at control points are dispatcher decisions (Grant phase). Intermediate signals are automatic (kernel-computed).
- **Track warrant and dark territory.** The unit is the warrant limit between named points. A grant covers the whole limit and is exclusive. There are no aspects. Running times use the declared maximum authorised speed, and restricted-speed sub-zones are units with capacity > 1.
- **Interlockings and diamonds.** A route grant claims its conflict set atomically (route locking). Approach and time locking are modelled as release delays.
- **PTC as constraint, not tier** (EV-016). The kernel enforces by construction:
  - (i) no movement beyond authority, because entry requires a grant;
  - (ii) no overspeed, because tables are compiled with PTC target-braking profiles in PTC territory;
  - (iii) no work-zone incursion, because work zones are `InfraChange` events that remove units from grantable sets;
  - (iv) no movement through a misaligned switch, because route locks.

  PTC-specific *delays* (initialisation failures, en-route failures with degraded operation) are exogenous streams with `Estimated` cards. Their rates and the governing degraded-mode rules are **OPEN-4**.
- **Rules text.** Operating rules are *modelled, not redistributed* (GCOR and NORAC are copyrighted; E096). Each `MethodOfOperation` behaviour cites the public CFR or CROR section it encodes.

### 9.9 Dispatch, meet/pass and deadlock avoidance

**DESIGN.** The kernel computes the **legal grant set**, and the policy chooses within it.

```rust
pub struct AuthorityRequest { train: TrainId, units: SmallVec<[UnitId; 8]>, purpose: Purpose /* run | enter siding | hold main */ }
pub trait Dispatcher {               // one per dispatching railroad (Rights layer); agents implement this
    fn decide(&mut self, view: &DispatchView, legal: &LegalGrants) -> Vec<GrantChoice>;
}
```

**Legal = safe ∧ deadlock-free (PO-SAFE-01/02).**
1. **Safety.** No unit exceeds its capacity. Route conflict sets are disjoint. The grant respects train length ≤ the clear length of any unit where the train is intended to stand clear (siding length in mm versus train length in mm).
2. **Deadlock avoidance on single track (DESIGN; T-007).** A grant that takes a train into a `TrafficSegment` is legal only if both hold:
   - (a) the segment's direction lock is free or already held in the same direction;
   - (b) the train holds a **clearance reservation** at the far end: a siding or multi-track unit whose clear length ≥ the train length and which is not promised to another train, or the segment end itself if that is multi-track.

   Reservations form a two-phase reserve-then-commit pair (the obligation idea from asupersync I4, implemented as kernel data, not runtime obligations). Releasing a lock requires the tail to clear the segment.

   This is a *sufficient* condition, so it can forbid some feasible schedules. A "saw-by" for trains longer than the siding is an explicit multi-step maneuver with its own reservation, not an emergent behaviour.
3. **Backstop.** After every Grant phase the kernel checks the wait-for graph for cycles (Tarjan, incremental). A cycle is a `KernelRefusal::DeadlockDetected` *bug report* (`FRR-REF-130`), not a gym outcome. PO-SAFE-02 says it never fires.

**Baselines (DESIGN).** These are what agents are compared against:
- `FifoPriority`;
- `LookaheadMeet` (an RTC-like heuristic; RTC's internals are proprietary, so this is ours and is labelled as such);
- `RollingMip` (fsci-opt `milp` on 2–4 h windows of one subdivision; E043 says nothing scales beyond that without decomposition);
- `NeverMove` and `Omniscient` as foils (E046).

**Refusal codes (agent-legible).**
- `FRR-REF-101` capacity;
- `-102` direction lock;
- `-103` no clearance reservation;
- `-104` train longer than standing unit;
- `-105` route conflict;
- `-110` step on an ended world;
- `-120` crew would exceed HOS during the granted movement (warning-class; see §9.11).

### 9.10 Yard and terminal model

**DESIGN — the queueing view (always on).** A yard is a network of stations with car-level entities:

```rust
pub struct Yard {
    receiving: TrackGroup,                  // tracks with clear lengths (mm)
    inspect:   ServerPool,                  // carmen; service ~ IntQuantileTable per car
    sort:      SortStage,                   // Hump { rate_cars_per_h, push_engines } | Flat { switch_engines, cut_time_table }
    bowl:      Vec<ClassTrack>,             // clear length, assigned BlockId (or None), occupancy
    trim:      ServerPool,                  // pull-down engines
    departure: TrackGroup,
    air_test:  ServerPool,                  // Class I brake test; service table
    plan:      BlockToTrackPlan,            // versioned, from the combinatorial sub-model or a rule
}
```

- A car's trip plan is a sequence of `(BlockId, outbound TrainId, cutoff Tick)` entries.
- A connection is *made* if the car is classified, pulled, assembled and air-tested before cutoff. Otherwise it *misses* and is re-planned to the next departure carrying its block.
- Connections made and missed per car are first-class outputs (E064).

**DESIGN — the combinatorial view (optional per yard; E072).**
- When the bowl overflows or each shift, solve block-to-track assignment as a small IP (fsci-opt `milp`, E043) or by an exact rule.
- Flat yards and small terminals may use multi-stage sorting for train makeup.
- The solver is a policy, so its decisions enter as logged actions (D0 replay holds).

**Hump versus flat.**
- Hump: a single sort server with rate and push-engine constraints, plus trim engines.
- Flat: switch engines as servers, with time = f(cars, cuts) from a table.
- Both are the same `SortStage` trait.

**Calibration.** The targets are EP 724 dwell by named yard (E086), with T-005 deciding whether queue-only suffices. Yard topology comes from OSM, NAIP and NTAD Rail Yards (E081, E083), with ODbL segregation per the data pass.

### 9.11 Crews, locomotives and cars

**Crews (DESIGN).** Each crew is an automaton enforcing 49 USC 21103 (EV-015), with the 49 CFR 228 recordkeeping fields as outputs.

```rust
pub enum CrewState { Rest { since: Tick, at: TerminalId }, OnDuty { since: Tick, train: Option<TrainId> },
                     Limbo { since: Tick }, Deadhead { since: Tick } }
pub struct CrewLaw { on_duty_max: Tick /* 12 h */, rest_min: Tick /* 10 h in prior 24 h */,
                     days_rule: DaysRule /* 6→48 h | 7→72 h, home terminal */, month_cap: Tick /* 276 h */,
                     limbo_month_cap: Tick /* 30 h */ }      // values FACT (W1); calendar month tz OPEN-5
```

- At `on_duty_since + 12 h` the kernel raises `Crew::HosExpiry`. The train must stop at the next unit where it can stand clear, or where it is, and a relief crew is called (taxi or deadhead time from a table).
- This is the crew-window amplifier of EV-009. It is endogenous, not a parameter.
- Crew pools and extra boards sit per crew change point. Crew districts are not public (E092), so they are synthetic or Estimated.
- **PO-CREW-01.** No crew is ever on duty past 12 h without an expiry event at exactly the 12 h tick. No crew starts duty without the rest condition. Both are property-tested over 10⁶ random rosters.

**Locomotives (DESIGN).**
- Each unit has:
  - a power class (key to TE/DB curves for T2);
  - a fuel state;
  - a latent failure life in operating hours (exogenous stream);
  - inspection and fuelling events;
  - a consist membership.
- DP is a consist attribute that selects T2b tables and constrains allowable length and tonnage.
- Inspection intervals (49 CFR 229) are **OPEN-9** (verify via eCFR).

**Cars (DESIGN).**
- Each car has: type, load state, length (mm), gross mass (kg), owner class (railroad or private, which drives car-hire in the commercial layer), trip plan, latent bad-order life in car-miles, and `yard_visit_ordinal`.
- About 2×10⁶ cars is affordable (A-004).

**Trains (DESIGN).** A train has an ordered consist (blocks), locomotives, a crew, a route (sequence of timing segments), an optional schedule (for periodic plans, T0-eligible), a priority class, and train length and mass, computed in integers.

### 9.12 Five-layer mapping and kernel outputs

- **Physical:** AuthorityUnits, TimingSegments, yards, interlockings, with geometry by reference to the data layer (not in kernel state).
- **Rights:** the `dispatcher` of each unit and the `may_operate(RailroadId)` sets (trackage and haulage rights, E070). These decide *which agent* grants which unit, which is how multi-railroad worlds become multi-agent.
- **Service:** trains, blocks, crews, locomotives and plans. **Traffic:** cars and demand streams.
- **Commercial:** out of the kernel. The kernel emits **period summaries** (train-miles by unit × railroad, car-days by owner, crew-hours, fuel, connections). This matches E014 and E049 (one summary per period; FA per-post cost grows with book size).

### 9.13 Parallel replications and gym stepping on asupersync

**DESIGN (frr-run).**
- One asupersync region per sweep. `map_reduce` with bounded admission feeds world jobs into a `scoped_cpu` team (worker_cap = the core budget) or `spawn_blocking_drained` (EV-020).
- Each world runs `run_until` on one OS thread with the R-2 cancel closure, polled every 4,096 events.
- `cost_quota` maps to `EventBudget`. On cancel the sweep drains: the current world finishes its event, then partial results are discarded. They are never published (root-last; R4 §1.4 item 2).
- Results and digests go to fsqlite (`BEGIN CONCURRENT`).
- The kernel never spawns. No scoped team is nested. No lock is held across `scoped_cpu` (EV-021).

**DESIGN (gym).**
- `VecEnv` holds B independent worlds. A worker thread steps its slice of worlds sequentially, with no SIMD requirement. D2 independence from batch, slot and co-tenants holds trivially because worlds share nothing (INV-NUM-03).
- **Step semantics are semi-Markov.** `step(actions)` inserts Decision-phase grant events, then runs until the next *decision epoch* (a pending request needing policy, a yard plan point or a crew call) or a max Δt.
- It returns `{obs, reward_integrated_over_[t0,t1], dt_sim, terminated, truncated, final_obs}`. Rewards are rates integrated over sim time, and discounting is γ(Δt) = e^(−βΔt) (E046).
- **Observation access classes.**
  - Latent lives, future demand and future weather are `evaluation-only`. They are never in `actor` channels, and a causality test perturbs them (E046 E-9).
  - Dispatcher-visible state is unit occupancy, train positions at unit granularity, and published plans and ETAs.
- **Daemon.**
  - One session actor per VecEnv batch, *not per train*.
  - Actions use reserve→commit.
  - Spork supervision.
  - LabRuntime tests the daemon's protocols (session races, cancel mid-step, crash at commit) and is never the simulation clock (EV-002).

### 9.14 frankensim: lift or depend

| frankensim item | Posture | What we take | Guard |
|---|---|---|---|
| `fs-rand` Philox core + KAT | **Lift** (Wave 0) | Integer core only; distributions replaced by `IntQuantileTable` | Provenance header, `lifts.toml`, KAT golden |
| `fs-tropical` | **Lift as oracle + extend** | Karp, critical path and tests as a *small-case oracle*. New `frr-maxplus` over **i64 ticks** with exact rational λ and sparse policy iteration (algorithm choice OPEN-12) with no 256-node cap | TA-3 equality; cross-check against lifted Karp on ≤ 256 nodes |
| `fs-eproc` | **Lift** | `PairwiseRace`, e-BH for policy comparisons and qualification | Golden tests |
| `fs-uq` MLMC | **Lift later (option)** | `mlmc_estimate` contract for tier-coupled estimation | After T-003 |
| `fs-ports` / `fs-system` | **Do not depend** (E012, E021, EV-011). **Contribution option**: T2b draft gear as a `LoadLine` Component and a lumped-mass chain upstream under the kitchen pattern (E028), only after GATE-FSIM-RECONV | Pattern only now: problem-identity hashing and foreign-snapshot refusal for `SealedSnapshot` | KILL-FSIM-DEP |
| `fs-math::det` | **Lift if OPEN-10 says D1 is worth it** | Cross-ISA transcendentals for T2 | Goldens on two ISAs |
| matdb | Not a kernel input; T2 consumes vehicle and brake parameters as **cards** (not matdb packs) until rail materials exist (E024) | — | — |

### 9.15 Performance budgets

All rows are **TARGET**s on one core; the arithmetic is in A-001 to A-006.

| Workload | Budget | Arithmetic |
|---|---|---|
| Meso kernel event cost | **≤ 1 µs/event** (stretch 0.3 µs) | A-002 |
| Subdivision gym world (40 trains/day) | **≥ 250 sim-days/s/core**; ≥ 4,000 sim-days/s on 16 effective cores | 3,800 ev/day × 1 µs = 3.8 ms/sim-day (A-003) |
| Gym decision throughput (environment side) | ≥ 2.5×10⁴ decisions/s/core | 250 sim-days/s × 100 epochs/day (A-010); policy inference will dominate |
| Regional world (about 1/6 continental) | **≥ 1 sim-day/s/core** | ~1×10⁶ ev/day × 1 µs |
| Continental meso | **≥ 0.15 sim-day/s/core**; ≤ 40 min/sim-year/core | 5.9×10⁶ × 1 µs = 5.9 s/sim-day (A-002) |
| Continental study: 100 replication-years | ≤ 4 h on 16 effective cores | 100 × 36 min / 16 ≈ 3.7 h |
| T2a TPC table compile | ≥ 1,000 train-hours/s/core | 0.36 ms per train-hour (A-005) |
| T2b LTD oracle | ≥ 500× real time per core (110 bodies) | ~760× (A-005) |
| Snapshot/fork | Continental ≤ 300 MB and ≤ 50 ms; subdivision ≤ 1 MB and ≤ 0.1 ms | A-004 |
| Memory | Continental world ≤ 1 GB including tables | A-004 + A-006 (timing-segment keys) |

### 9.16 Proof obligations, gates and kill criteria

**Proof obligations.**
- **PO-KERN-01 (total order).** Event keys are unique, and the trajectory is invariant to the queue implementation. *Check:* run with two queue implementations and get equal digests over 1,000 seeds.
- **PO-KERN-02 (purity).** `frr-kernel` has no dependency on asupersync, `rand` or `std::time`, has no float types in meso state, and does no hash-order iteration. *Check:* a dependency gate plus a clippy deny-list and the T-004 mutations.
- **PO-KERN-03 (conservation).** Cars, locomotives and crews are conserved every event. Little's law per yard holds within 1% over steady windows (TA-6).
- **PO-SAFE-01.** No AuthorityUnit is ever over capacity, and route conflict sets never overlap. *Check:* an assertion on every Grant plus property tests.
- **PO-SAFE-02.** The deadlock-avoidance rule admits no circular wait. *Check:* T-007 finds zero deadlocks in 10⁶ episodes, while the naive rule finds one within 10⁴ (potency).
- **PO-CREW-01.** HOS expiry fires at exactly 12 h, and the rest and monthly caps are never violated. *Check:* property tests over 10⁶ rosters.
- **PO-RNG-01.** Draws are a pure function of `(seed, stream, entity, ordinal)`. Exogenous draws are invariant under policy change. *Check:* T-008 self-pair variance is exactly 0.
- **PO-SNAP-01/02.** `restore(snapshot(w))` is byte-identical to `w`. Forks with empty interventions give identical digests.
- **PO-TIER-03.** The max-plus λ equals the meso cycle time exactly on deterministic periodic fixed-order plans (T-006).

**Gates.**
- **GATE-KERN-01 (throughput, M1).** T-001 shows ≤ 1 µs/event on the subdivision world and ≤ 2 µs on the synthetic continental world. Below 5×10⁵ events/s, the kernel is redesigned (queue, data layout) before any feature work.
- **GATE-KERN-02 (determinism, M1).** T-004 passes on every axis, and its mutation builds fail.
- **GATE-TIER-01 (M2).** TA-1 passes for the T2a default and for every T2b class in the fidelity manifest.
- **GATE-TIER-02 (M2).** The TA-2 validity box is published. T0 refuses outside it with `FRR-REF-140`.
- **GATE-REALITY (always).** Every continental or real-network output prints `reality: no-claim`, the share of `Estimated` method-of-operation units, and the share of synthetic crew districts, until a design partner provides segment truth (U05, E046).

**Kill criteria.**
- **KILL-KERN-PDES.** No spatial decomposition or PDES is built unless T-009 measures more than 2 h per continental sim-year on one core **and** a named decision needs single-replication latency below that. Replications remain the parallel unit.
- **KILL-MICRO-LIVE.** Live micro–meso coupling (H-007) is built only for train classes that fail TA-1 after table keys are refined with entry/exit and aspect states.
- **KILL-H004.** Any proposal to make trains, cars or crews runtime tasks must beat GATE-KERN-01 on the T-001 harness. The (b) variant result is kept as the standing refutation.
- **KILL-FSIM-DEP.** There is no Cargo dependency on fs-ports or fs-system until GATE-FSIM-RECONV (inherited, E012).
- **KILL-INT-D0.** If T-004 shows meso cannot be D0 without float state (for example, a needed law has no integer form), meso drops to D2 per ISA. The plan then states this everywhere, and cross-ISA paired comparisons are refused.

### 9.17 Galaxy-brain cards

**GB-1 — The Davis equation: timing versus energy.**
- **Equation (FACT, W3; AAR RP-548 modified form).** R′(V) = 1.3 + 72.5/(w·n) + 0.015·V + 0.055·V²/(w·n), in lb per short ton (V in mph, w·n = car tons). Grade adds 20 lb/ton per 1%.
- **Substituted (illustrative).**
  - A 286k-lb car (w·n = 143 t) at 40 mph: R′ = 1.300 + 0.507 + 0.600 + 0.615 = **3.02 lb/ton**. A 100-car train (14,300 t) needs 43,200 lbf.
  - A **0.15% grade adds as much as the entire Davis term.**
  - Balancing speed with 12,000 rail hp: level 68.2 mph (capped by the speed limit), 0.5% grade 25.3 mph, 1.0% grade 14.2 mph.
  - With the Davis A term at 65% (W3's Pilbara fit): 71.6 / 26.2 / 14.5 mph, so **running time changes 2–5% on grade and about 0 when speed-limited**. Wheel energy over 100 level miles at 40 mph changes **−15%** (8,594 → 7,301 kWh).
- **Intuition.** Network timing is governed by grade, power-to-weight and speed limits. Davis uncertainty is mostly an **energy** problem. Hence micro *compiles tables* for timing (H-003), and energy QoIs carry an Estimated colour.
- **Assumptions.** Steady state, power-limited (not adhesion-limited), no curvature, 3 × 4,000 rail hp, RP-548 frontal area.
- **What would flip it.** T-002 finds more than 5% running-time sensitivity on ruling segments, or meet-point flips above 10%. Or the decision is about fuel or emissions, in which case T2 calibration becomes first-order.

**GB-2 — Practical capacity is a knee, not a number (Kingman).**
- **Equation.** W_q ≈ [ρ/(1−ρ)] · [(c_a² + c_s²)/2] · τ, with ρ = n·τ/1440.
- **Substituted (illustrative).** τ = 35 min, so the theoretical capacity is 41.1 trains/day; c_a² = 1, c_s² = 0.25.

  | trains/day | ρ | Wait per train | Daily delay |
  |---|---|---|---|
  | 30 | 0.73 | 59 min | 29 train-h |
  | 34 | 0.83 | 104 min | 59 train-h |
  | 36 | 0.875 | 153 min | 92 train-h |
  | 38 | 0.92 | 264 min | 168 train-h |

  Going from 30 to 38 trains (+27%) multiplies daily delay by **5.7**.
- **Intuition.** This is E063's nonlinearity. "Practical capacity" is the volume at which delay crosses a threshold, not 41. Near the knee, waits push crews past 12 h. Recrews lengthen τ, which raises ρ again: a positive feedback the formula lacks. That feedback is exactly why meso, with endogenous HOS expiry, is authoritative and T0 has a validity box (TA-2).
- **Assumptions.** A single bottleneck, a renewal approximation, FIFO and stationarity.
- **What would flip it.** T-003 shows planned meets or priority dispatch shift the knee by more than 15%. T0 then needs policy-specific fits, or is withdrawn above ρ = 0.6.

**GB-3 — The max-plus eigenvalue is the throughput limit of a cyclic plan.**
- **Equation.** x(k+1) = A ⊗ x(k), with λ = the maximum cycle mean of A. A plan with period T is stable iff λ ≤ T. The recovery slack is T − λ, and delays propagate as d(k+1) = A ⊗ d(k).
- **Substituted (illustrative).** A unit-train loop: load 8 h, loaded run 20 h, unload 6 h, empty run 18 h. One trainset's circuit is 52 h, and the single loading track is an 8 h circuit. With period T = 24 h (one train per day):
  - n = 2 sets: λ = max(52/2, 8) = 26 h > 24 h. **Unstable**: about 2 h of delay accrues per cycle.
  - n = 3 sets: λ = 17.3 h, stable with **6.7 h slack**.
- **Intuition.** The eigenvalue sizes the fleet and the slack is resilience. Over integer ticks λ is an exact rational. That makes max-plus a **D0 oracle for the meso kernel** (TA-3/T-006) as well as a T0 tool.
- **Assumptions.** Deterministic, periodic, fixed order.
- **What would flip it.** On-demand or tonnage operations (AN-004). Stochastic delays, which need simulation or Lyapunov-exponent methods. Dispatch reordering, which breaks the fixed-order premise.

**GB-4 — Kernel speed is events times handler cost; tasks multiply it.**
- **Equation.** Wall time per sim-day = N_ev × c_ev (+ N_ev × c_task if each event is a task).
- **Substituted (illustrative).**
  - Continental: N_ev ≈ 5.9×10⁶ (A-001) and c_ev = 0.5–1 µs, giving **2.9–5.9 s per sim-day**. Per-event tasks add 4.4–10.7 µs (E042), or **+26–63 s per sim-day** (9–21×).
  - Subdivision: 3,800 events/day gives 1.9–3.8 ms per sim-day, or **263–526 sim-days/s/core**.
  - Time-stepped at 1 s: about 227× more work (A-003).
- **Intuition.** Rail is event-sparse. Any per-event overhead larger than the handler dominates. With one continental sim-year costing about 36 core-minutes, replication parallelism beats spatial decomposition on cost, complexity and determinism.
- **What would flip it.** Handlers at ≥ 10 µs (for example, an optimisation per meet). The cost then lives in the *policy*, which should be batched across worlds and not moved into the kernel. Or T-009 exceeding 2 h per sim-year (KILL-KERN-PDES).

### 9.18 OPEN items (cheapest resolving step)

| OPEN | Question | Cheapest step |
|---|---|---|
| OPEN-1 | NA train-miles and train starts per day (A-001 input) | Read STB R-1 schedule 755 (E087) + FRA Form 55 (E085) + StatCan; 1 day |
| OPEN-2 | Real ns/event | T-001 skeleton benchmark; 1 week |
| OPEN-3 | Coverage of method of operation by segment | Probe Form 71 `tracksignaled`/`traindetectionid*` + OSM signals + Form 54; 1 week |
| OPEN-4 | PTC failure and enforcement delay rates; degraded-mode rules | eCFR 49 CFR 236 subpart I read + FRA PTC performance report availability (R5:176); 1–2 days |
| OPEN-5 | Time zone of the HOS "calendar month" and the definition of a day boundary | eCFR 49 CFR 228 + FRA interpretations; 2 hours |
| OPEN-6 | Are TEDS validation measurements published in usable form (tables, digitisable plots)? | Read ORD-20/24 and ORD-20/26 bodies; 1 day |
| OPEN-7 | Does any gym consumer need continental-scale episodes (U02)? | Owner question or the gym pass; minutes |
| OPEN-8 | Public yard parameters (hump rates, bowl tracks) | NAIP + OSM digitisation on 5 EP 724 yards; STB dockets/EIS; 1–2 weeks (inside T-005) |
| OPEN-9 | Locomotive inspection intervals and failure statistics | eCFR 49 CFR 229; FRA accident/incident data; 1 day |
| OPEN-10 | Is D1 (cross-ISA) for T2 worth the `fs-math::det` lift? | Decide after the first paired cross-machine comparison request; 0 cost until then |
| OPEN-11 | Do owner machines span x86_64 and aarch64 for T-004? | Inventory; minutes |
| OPEN-12 | Sparse max-plus algorithm (policy iteration or Karp on CSR) | Literature check + bench on T-006 plans; 2 days |
| OPEN-13 | Granularity of authority units where method of operation is unknown (default 2 mi?) | Sensitivity run on synthetic worlds (unit length 1–4 mi vs delay); 2 days |

### 9.19 Proposed vocabulary additions (for the adjudicator)

- **AuthorityUnit:** the meso resource that trains hold.
- **TimingSegment:** the table key.
- **Tier T0–T3**, with T1 authoritative.
- **Fidelity manifest.**
- **Quantize-at-boundary.**
- **Latent-life CRN.**
- **Legal grant set.**
- **Decision epoch** (semi-Markov gym step).
- **Correction to MOR E102:** 4.4–10.7 µs, not 10–23 µs (AN-001).

### 9.20 Crate sketch (provisional `frr-` prefix)

- `frr-time`: Tick and calendar mapping.
- `frr-rng`: lifted Philox and `IntQuantileTable`.
- `frr-kernel`: queue, World, handlers, snapshot and digest; no asupersync.
- `frr-net`: AuthorityUnits, interlockings and PTC constraints.
- `frr-dispatch`: legal set, deadlock avoidance and baselines.
- `frr-yard`, `frr-crew`, `frr-power`, `frr-cars`.
- `frr-tpc` (T2a) and `frr-ltd` (T2b).
- `frr-maxplus`, `frr-macro`.
- `frr-tier`: the TA harness and potency mutations.
- `frr-gen`: synthetic railroads with sealed truth (the `fmine-gen` precedent, R2:505).
- `frr-run`: the asupersync orchestration.
- `frr-gym`: VecEnv, channels and reward integration.

**First milestone (DESIGN).**
- `frr-kernel`, `frr-net`, `frr-dispatch`, `frr-gen` and `frr-tpc` run on **synthetic** worlds.
- T-001, T-004, T-006, T-007 and T-008 must be green.
- No real-network data is required, which avoids Loss #2 (data dead end).

---

## 10. Residual risk and self-critique

**Where this pass is least sure.**
1. **The calibration of continental meso (AN-006, F-Q3).**
   - The architecture is sound, but it can produce a precise, deterministic and wrong continent.
   - The public aggregates (EP 724 weekly dwell and speed, Form 55 county train-miles, NEI county emissions) may be unable to distinguish between parameterisations that give different policy answers.
   - The mitigation (`reality: no-claim`, Estimated shares) is honest. It does not solve the problem.
2. **Event cost at continental scale.**
   - 0.3–1 µs/event is a TARGET from general DES experience, not a measurement. Cache misses over about 300 MB of state could push it to 2–3 µs.
   - Studies survive at that cost (≈ 1.5–2 h per sim-year). Continental gym episodes would not, which is why the gym is regional.
3. **The blocking approximation for following moves on dense double track.**
   - Aspect-keyed tables (RA-1) may still miss the speed-trajectory interactions of closely following trains.
   - T-010 is the arbiter, and it may push some corridors to KILL-MICRO-LIVE.
4. **Dispatcher realism.**
   - Meso delay is *policy-conditional*. Without RTC-grade dispatch logic (proprietary), our baseline dispatcher may systematically over- or under-state delay.
   - Every result must carry its dispatcher identity, and studies should report a policy spread, not one policy.
5. **The deadlock rule is sufficient, not necessary.** It may forbid schedules real dispatchers run (saw-bys, double-stacked meets), which biases capacity downward. This is measurable on synthetic worlds by comparison with an exhaustive search on small instances.

**What a hostile reviewer from another model family would attack first.**
- **"D0 integer-only meso is a fetish."**
  - Their case: acceleration inside units, partial-block occupancy and continuous ETAs all want floats.
  - Answer: the tables carry continuous physics, and positions inside a unit are interpolated *for observation only*, outside the transition arithmetic.
  - The attack is fair if a needed law has no integer form (KILL-INT-D0 exists for that).
- **"You dismissed spatial decomposition, but the owner wants the whole continent with many railroad agents at once."**
  - Answer: multi-railroad worlds are expressed through the Rights layer (one dispatcher agent per railroad) inside one world thread. Wall time is bounded by A-002, not by agent count.
  - A reviewer could still argue that interactive continental play needs sub-second sim-days. That is a real requirement gap; KILL-KERN-PDES gives it a measurable entry condition.
- **"The event estimate rests on an assumed train-mile total."** True. OPEN-1 resolves it in a day, and a 2–3× error does not change the architecture (RA-4).
- **"Mining used LabRuntime successfully; you are diverging from the worked example."**
  - Answer: the divergence is scale-driven and quantified (EV-001, GB-4, AN-002).
  - The reviewer might push the opposite way: if mining's choice is wrong at its own scale, that is a mining-plan issue outside this pass.
- **"Max-plus is irrelevant for North American freight."**
  - Partly conceded (AN-004). Its retained roles are (i) the scheduled subset and (ii) a *D0 test oracle for the kernel* (TA-3). The second role does not depend on NA freight being periodic.
- **"Tier agreement proves nothing about reality."** Conceded and built in: TA results are labelled verification, and GATE-REALITY prints `no-claim`.
