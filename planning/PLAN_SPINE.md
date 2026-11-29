# PLAN_SPINE — binding drafting brief for COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md

Every drafter of any part of the plan reads this file first and follows it exactly. When this spine conflicts with a B-file, `planning/brenner/B8_adjudication_and_verdict_register.md` wins. When B8 is silent, the B-file wins. When both are silent, follow the mining plan's pattern (`~/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`).

---

## 1. What the project is (one paragraph every drafter must internalize)

**FrankenRailroads** (`franken_railroads`, binary prefix `frr`) is a pure-Rust, bottom-up simulation system and "gym" for studying and doing every part of freight railroad management, so that rail assets produce the most value over the long run. It is designed to be the most agent-intuitive, agent-ergonomic and agent-legible system for AI agents to manage whole railroad companies end to end, inside a strict authority model.

It covers the freight railroads of the **United States, Canada and Mexico only**. It is built on **asupersync 0.7.0** and the franken suite, and it extends **frankensim** and its materials database. **franken_mining** is the worked example; **franken_accounting (FA)** is the book of record.

The plan has the same honesty discipline as the mining plan:
- every claim is labelled;
- realism is earned per functional, never asserted;
- agents prepare and humans authorize;
- dispatch output is advice and never a movement authority.

## 2. Owner mandate (quote, do not paraphrase away)

Use MOR_CASE.md E001–E007. In particular:
- E001, "complete bottoms up simulation system and 'gym'";
- E002, "optimal agent-intuitive, agent-ergonomic, agent-legible system for AI agents to manage entire railroad companies and assets end to end autonomously and unlock massive performance improvements";
- E003, "built on asupersync and the franken suite… really leverage and expand on frankensim and frankensim's existing elaborate materials database";
- E005, "simulate the entire freight railroad system across the US, Canada, and Mexico";
- E006, "sources of detailed free data about railroads (tracks, switches, yards, depots, etc.)".

The plan must be **ambitious in scope and strict in claims** (B8 §3 pattern). Under-ambition is a named loss (MOR_CASE loss #5). Do not cut scope to protect claims; protect claims with labels and gates instead.

## 3. Sources every drafter may read (all read-only)

| Path | What it is |
|---|---|
| `/Users/jemanuel/projects/franken_railroads/MOR_CASE.md` | Neutral evidence base. E### and U## IDs. **Read its Errata section (ERR-1…5).** |
| `/Users/jemanuel/projects/franken_railroads/planning/brenner/B1_network_twin_representation.md` | Network twin pass (Roadbed) |
| `…/planning/brenner/B2_simulation_kernel.md` | Kernel pass (Train Sheet) |
| `…/planning/brenner/B3_gym_agent_surface_authority.md` | Gym, surface and authority (Roundhouse, Interlocking, Cab) |
| `…/planning/brenner/B4_data_calibration_truth_signal.md` | Data, calibration, truth signal (Waybill, Yard Check, Fieldbook, Test Track) |
| `…/planning/brenner/B5_commercial_capital_finance.md` | Commercial, capital, finance, regulation (Tariff, AFE, Paymaster, Rule Book) |
| `…/planning/brenner/B6_assets_degradation_frankensim.md` | Assets, degradation, frankensim (Section Gang, Rail Mill) |
| `…/planning/brenner/B7_cross_family_attack.md` | GPT-family attack on B1–B6 |
| `…/planning/brenner/B8_adjudication_and_verdict_register.md` | **Binding adjudication.** Final states, amendments, CF resolutions, owner decisions |
| `…/planning/idea_wizard/IW_codex_30_5_15.md` | Idea-wizard 30→5→15 |
| `…/planning/research/R1_frankensim_survey.md`, `R1b_frankensim_crate_table.txt` | frankensim survey |
| `…/planning/research/R2_mining_plan_template.md` | Mining plan structure and patterns |
| `…/planning/research/R3_franken_accounting_fit.md` | FA fit |
| `…/planning/research/R4_asupersync_suite_and_gym_survey.md` | asupersync, suite inventory, gym patterns (FrankenRobotics §23–24, §35) |
| `…/planning/research/R5_free_rail_data_sources.md` | Free data sources (US, Canada, Mexico) |
| `/Users/jemanuel/projects/franken_railroads/deep-research-results-chatgpt.md` | Domain deep research. Secondary source: figures need their own citation or are marked unverified |
| `/Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md` | The worked example (9,496 lines). Mirror its section templates, density and rigor |
| `~/projects/frankensim`, `~/projects/franken_accounting`, `~/projects/asupersync`, `~/projects/fastmcp_rust`, `~/projects/franken_robotics` | Model projects. Read-only. Verify any API name you cite |

Do **not** read `.mor/` raw files. Their claims are under independent audit.

## 4. Labels, provenance and style (normative)

- **Labels.** Every substantive statement carries one label in bold small caps style: **FACT** (checked, with an anchor), **DESIGN** (a commitment of this plan), **HYPOTHESIS** (believed, with a falsifier), **TARGET** (a number we aim for, with a measurement), **OPEN** (undecided, with an owner and a decision rule). Mining §0.1 is the model.
- **Anchors.** Cite E### IDs, B-file anchors (`B4:278`), B7 critique IDs (`C-B2-01`), B8 sections, or URLs actually present in the sources. Never invent a number, dataset ID, URL, statute, API or crate. If unsure, label it HYPOTHESIS or OPEN.
- **Errata.** Apply MOR_CASE ERR-1…5 everywhere. For example, Form 55 is not spatial for Class I railroads, Part 1145 is vacated, and the E102 figure is corrected.
- **Rust sketches.** Give type and trait sketches for every core data model, in fenced `rust` blocks. Keep them compilable-looking and minimal: names, fields, invariants in comments.
- **Tables over prose** for registers, verdicts, gates and crosswalks. Prose explains *why*.
- **Every non-obvious design choice gets a "Why" paragraph**: what was rejected, and the evidence.
- **Plain, direct English.** No marketing words ("revolutionary", "seamless"). No emoji. Use American spelling, except quoted titles.
- **Numbers.** Write units (ms, kg, mm, short tons, USD). Mark illustrative numbers "(illustrative)".
- **Railroad terms.** Use them correctly, and define each on first use or point to Appendix A (Glossary). Examples: subdivision, siding, main track, yard track, interchange, haulage rights, trackage rights, car hire, per diem, demurrage, blocking plan, trip plan, dwell, velocity, terminal, hump, bowl, PTC, track warrant, CTC, ABS, slow order, MGT, GTM, tie, turnout, frog, Class I/II/III.

## 5. Codenames (railroad argot; use exactly these)

| Codename | Subsystem | Primary crates | Plan section |
|---|---|---|---|
| **Gauge** | Epistemic core: planes, clocks, evidence classes, Claim, guards, forecast ledger | `frr-claim` | Part II §6–10 |
| **Waybill** | Source registry, provenance, licence lanes, holdout manifests, the free-data catalog | `frr-src`, `frr-ingest` | §11, App. J |
| **Roadbed** | Network and rights twin: claim ledger, link carrier, projections, lineage | `frr-net`, `frr-net-sa` | §12 |
| **Fieldbook** | Hidden-infrastructure inference (sidings, signals, track class, capacity) | `frr-infer` | §13 |
| **Test Track** | Sealed synthetic railroads, disclosure mirror, topology families | `frr-gen` | §14 |
| **Train Sheet** | Authoritative mesoscopic integer-tick DES kernel | `frr-kernel` | §15 |
| **Timetable** | Micro tier: running-time and headway compiler (point-mass and longitudinal), energy | `frr-micro` | §15.x |
| **Trip Plan** | Operating plan: blocking, train plan, car trip plans, empty distribution, power | `frr-plan` | §16 |
| **Hump** | Yards and terminals: classification, dwell, interchange tracks | `frr-yard` | §17 |
| **Section Gang** | Assets, degradation cards, inspection, maintenance of way, mechanical | `frr-assets`, `frr-degrade`, `frr-mow` | §18 |
| **Rail Mill** | Materials and physics generators; the frankensim `rail-v1` extension | `frr-wheelrail`, `frr-track`, `frr-fatigue`, `packs/rail-v1` | §19 |
| **Extra Board** | Crew, workforce, labor agreements, hours of service | `frr-crew` | §20 |
| **Yard Check** | Calibration, identifiability and the truth signal | `frr-recon` (with `ident` module) | §21 |
| **Tariff** | Commercial: demand, shippers, pricing, cost hierarchy, interchange economics | `frr-econ`, `frr-demand`, `frr-interchange` | §22 |
| **Paymaster** | Truth ledger, statement projection, metric engine, FA bridge | `frr-ledger`, `frr-fa-bridge` | §23 |
| **Train Order** | DecisionCards, VOI/EVSI, scenario index | `frr-decide` | §24 |
| **AFE** | Capital program as a set function; executive optimization | `frr-capital` | §25 |
| **Rule Book** | Regulation and operating rules as versioned data; compliance state machines; disclosure mirror rules | `frr-regime` | §26 |
| **Roundhouse** | The gym: environment, desks, decision points, belief twin, arena, foils, qualification | `frr-gym`, `frr-belief`, `frr-arena` | Part IV §27–28 |
| **Interlocking** | Authority: effect classes, rungs R0–R5, tokens, delegations, policy matrix, release process | `frr-authz`, `frr-release` | §29 |
| **Dispatcher** | The reference company agent ("plan plus exceptions") | `frr-agent-ref` | §30 |
| **Cab** | Surfaces: verb registry, `frr` CLI, `frrd`, `frr-mcp`, `frr-tui`, Gymnasium annex | `frr-verbs`, `frr-cli`, `frr-daemon`, `frr-mcp`, `frr-tui`, `frr-py` | §31 |
| **Ballast** | Runtime: asupersync regions, budgets, CapSet, daemon, sweeps | `frr-runtime` | §33 |
| **Geometry Car** | Verification: acceptance harness, fixtures, mutation potency, goldens | `frr-harness`, `frr-bench` | §39 |

## 6. Identifier scheme (stable; never renumber; retired IDs are tombstoned)

| Prefix | Meaning | Example |
|---|---|---|
| `PO-<AREA>-n` | Proof obligation (an invariant with a test) | `PO-KERN-3` |
| `GATE-<AREA>-n` | Gate: a measured condition that must hold to advance | `GATE-YC-PARTNER` |
| `KILL-<AREA>-n` | Kill criterion: if it fires, the named design is demoted or removed | `KILL-PHYS-GYM` |
| `OPEN-<AREA>-n` | Open question with owner and decision rule | `OPEN-NET-2` |
| `OD-nn` | Owner decision (B8 §6; OD-01…OD-11 are fixed) | `OD-02` |
| `ADR-nn` | Architecture decision record | `ADR-07` |
| `NL-n` | No-laundering rule | `NL-4` |
| `EC-n` | Effect class EC-0…EC-6 (B3). EC-5, movement and safety-critical, is deliberately absent from the effect type | `EC-2` |
| `R0`…`R5` | Authority rungs (B3) | `R3` |
| `D0`…`D4` | Determinism classes (FrankenRobotics: D0 exact, D1 bitwise across backends, D2 bitwise per backend, D3 tolerance, D4 unspecified/external) | `D2` |
| `T0`/`T1`/`T2` | Fidelity tiers: macro screen / meso kernel / micro compiler | `T1` |
| `C0`…`C4`, `R`, `S` | Cost classes (B5) | `C3` |
| `ARH-nn`, `F-nn`, `NC-n` | Anti-reward-hacking audits, foil agents, negative controls (B3) | `ARH-06` |
| `RC-nnn` | Refusal codes, from one registry (CF-07) | `RC-402` |
| `LIC-n` | Licence rules | `LIC-9` |
| `FD-<UPSTREAM>-n` | Upstream asks: `FD-FSIM-RAIL-n`, `FD-FA-RAIL-n`, `FD-ASUP-n`, `FD-SUITE-n` | `FD-FA-RAIL-1` |
| `TF-x` | Truth families for sealed evaluation | `TF-C` |
| `SRC-<CC>-nnn` | Source registry entries (CC = US, CA, MX, NA for multi-national, OSM) | `SRC-US-001` |
| `M0`…`M6`, `M-P` | Milestones; `M-P` is the partner branch | `M2` |
| `WP-nn` | Work packages | `WP-07` |
| `BD-nnnn` | Seed beads | `BD-0042` |
| `NS-n` | North-Star scenarios | `NS-3` |
| `BET-n` | Bets with falsifiers | `BET-4` |
| `A-<AREA>-n` | Assumption-register entry (what breaks if false) | `A-KERN-3` |
| `G-<AREA>` | Gauge guard on a claim or verb (§8) | `G-ECON` |
| `DH-<DESK>-n` | Default heuristic for a desk (B3; was DR-*) | `DH-YARD-1` |
| `TASK-<DESK>-n` | Gym task family (B3; was TF-*) | `TASK-DISP-2` |
| `GB-<AREA>-n` | Galaxy-brain cards (mining pattern: a bold idea with its own falsifier) | `GB-ECON-2` |

AREA codes: `EPI` Gauge, `SRC` Waybill, `NET` Roadbed, `INF` Fieldbook, `GEN` Test Track, `KERN` Train Sheet, `MICRO` Timetable, `PLAN` Trip Plan, `YARD` Hump, `ASSET`/`MOW` Section Gang, `MAT` Rail Mill, `CREW` Extra Board, `YC` Yard Check, `ECON` Tariff, `FA` Paymaster, `DEC` Train Order, `CAP` AFE, `REG` Rule Book, `GYM`/`ARENA` Roundhouse, `AUTH` Interlocking, `AGENT` Dispatcher, `CAB` Cab, `RT` Ballast, `SEC` security, `HARN` Geometry Car verification and harness, `DET` determinism, `PERF` performance, `SUITE` suite.

**Carrying B-file IDs.** Where a B-file named a gate or obligation (`G-NET-CARRIER`, `PO-INT-04`, `GATE-B4-PARTNER`, `KILL-CAP-1`), re-key it into this scheme and keep the provenance inline, for example "`GATE-NET-CARRIER` (was B1 G-NET-CARRIER)". The integrator builds a crosswalk in Appendix B.

## 7. Global design commitments (all drafters must be consistent with these)

1. **Five-layer railroad model.** Physical → Rights → Service → Traffic → Commercial (B1). Every object belongs to one layer. Cross-layer links are explicit.
2. **Four clocks.** Valid time (when it was true in the world), record/first-known time (when the twin learned it), publication time (source release), and simulation tick. Valid time is derived from effective instruments or bounded-lag observation intervals, never from publication brackets (C-B1-01). The kernel tick is `i64` milliseconds from a fixed scenario epoch (CF-03). (This replaces mining's "quad-temporal"; same idea, railroad clocks.)
3. **Planes.** Truth (sealed, simulation only), Belief (estimated from delivered reports; the same code runs in simulation and on real data), Actor (what one firm or desk sees), Record (what the books and filings say).
4. **Evidence colours and claims.** A result's reality flag is scoped to estimand × support × vintage × evidence role (CF-05). Integrated operational results are `no-claim` until their binding inputs and outcomes qualify.
5. **Pure core, runtime shell.** `frr-kernel`, `frr-plan`, `frr-yard`, `frr-econ`, `frr-capital`, `frr-degrade`, `frr-recon` and the other model crates have **no asupersync dependency**. They are pure, deterministic functions of their inputs. asupersync (`frr-runtime`, `frr-daemon`, sweeps, fetchers, the FA subprocess bridge) orchestrates them. The parallel unit is a world (replication), never an entity.
6. **Integer state.** Meso state is integers. Mass in kg, length in mm, time in ms, money in minor units (`i128` cents or centavos) with an explicit currency (USD, CAD, MXN). Mass-distance accumulates as kg·mm in `i128`. Short-ton-miles appear only at the reporting boundary, with explicit rounding.
7. **Common random numbers.** Philox streams keyed by `(world, stream, stable_entity_key, ordinal)`. Draw keys are stable across arena-slot reuse (C-B2-03).
8. **Kernel causality.** A committed frontier with a strictly forward insertion rule. Decision-originated effects apply at the next round or next tick. Committed keys increase strictly (C-B2-01).
9. **Safety is a kernel invariant, not a reward.** The kernel computes the legal grant set. Policies choose inside it. Safety, deadlock detection and feasible progress are separate obligations. HOS compliance is checked on actual duty intervals (C-B2-02).
10. **Authority.** "Agents prepare, humans authorize." There is no movement or safety-critical effect type. One exhaustive policy matrix generates every surface, constructor, router, envelope and receipt (C-B3-01). R3 means drafts only. Standing delegation covers only EC-2 plus an approved EC-4 subset, at R4 or above. Real-effect release runs in a separate process and capability domain (DR-3). The default real-world envelope is R3 (OD-02).
11. **Scoring.** Requirements decide acceptance. Long-horizon discounted truth cash value ranks the accepted. Terminal value is productive continuation or realizable proceeds (C-B3-03). Operating ratio (OR) is never an objective.
12. **Costing.** Decision-indexed cost hierarchy. C3 (paired-counterfactual network marginal cost with CRN) is the reference on congested resources. A bounded local approximation is admissible where its whole error band preserves the decision (DR-5). URCS is a regulatory side view and is never added into a decision.
13. **Capital is a set function** (B5, amended by C-B5-01).
14. **FA is the sole book of record** for real entities and for any accounting claim. FA stays out of the training loop. Sampled episodes are certified by replay into fresh FA books through the subprocess bridge, matching to the cent. Two-book settlement uses a pending-pair state (C-B5-03).
15. **Licence lanes.** Open, ShareAlike (OSM, physically separate store) and Private (partner) lanes. Taint propagates by read-set. OSM operating tags sourced from employee timetables and track charts are quarantined (LIC-9).
16. **Exclusions (hard).** No ATCS/PTC radio or telemetry intercepts. No SSI. No confidential waybill sample or MGT layer. No leaks. No drones or trespass. No ranking of assets by attack consequence or hazmat exposure (OD-06). No real-time control of any real train.
17. **frankensim.** Lift laws in-repo. Validate `rail-v1` packs with frankensim's pack compiler, run as an external tool (no Cargo edge). Upstream contributions are data first, then laws after the Component contract freezes. Nothing frankensim-dependent is on the M0–M2 critical path. Every pack is gated pack by pack: acquired → queryable → numerically reproduced → independently checked (C-B6-03).
18. **The gym runs on sealed synthetic truth first** (Test Track), from M1. Claims about real carriers wait for measured error on their own functional.
19. **Free data identifies functionals, not the field** (B4 H-003, amended by C-B4-01). Resolution is the *output* of identifiability analysis.
20. **Under-ambition corrections (B8 §4)** are binding:
    - Shortline-1 runs the full company in M1;
    - "plan plus exceptions" is the reference agent;
    - public products ship from M2;
    - the continental aggregate scenario ships in M2;
    - an early Rail Mill pack lands in M1–M2.

## 8. Crate map (names are binding; LOC budgets are caps, refine in §35)

| Crate | Codename | asupersync? | Role | LOC cap |
|---|---|---|---|---|
| `frr-core` | — | no | Units, money, typed IDs, time/epoch/ticks, CRS, refusal registry, errors | 12k |
| `frr-claim` | Gauge | no | Claim, evidence classes, knowledge states, guards, NL checks, forecast ledger, surprise monitors | 10k |
| `frr-store` | — | no (sync fsqlite) | Versioned relational store on fsqlite, content-addressed blobs, snapshots | 8k |
| `frr-src` | Waybill | yes (fetchers only, behind a feature) | Source registry, snapshots (sha256), schema versions, roles, licence lanes, holdout manifests | 14k |
| `frr-ingest` | Waybill | no | Per-source parsers (NARN, Form 71, Form 55, R-1, EP 724, PUWS, FAF, NEI, StatCan, ATTRAPI, NRWN, 3DEP, OSM-SA) | 20k |
| `frr-net` | Roadbed | no | Claim ledger, link carrier, projections, rights graph, lineage | 22k |
| `frr-net-sa` | Roadbed | no | ShareAlike lane store and micro projection (physically separate) | 6k |
| `frr-infer` | Fieldbook | no | Latent attributes, constraint sets, source error models, rules baseline, joint model (ACTIVE) | 15k |
| `frr-gen` | Test Track | no | Synthetic railroads, sealed truth, disclosure mirror, topology families | 18k |
| `frr-recon` | Yard Check | no | Identifiability, observation operators, parity, holdouts, prospective scoring | 16k |
| `frr-flow` | Yard Check | no | Traffic-field estimation and flow assignment as posterior ensembles at identified supports (B4) | 12k |
| `frr-kernel` | Train Sheet | **no** | Meso DES, event queue, authority units, entities, grant set, invariants | 30k |
| `frr-maxplus` | Train Sheet T0 | no | Integer max-plus algebra, periodic timetable analytics | 4k |
| `frr-macro` | Train Sheet T0 | no | Flow and queueing screens with declared validity box | 8k |
| `frr-micro` | Timetable | no | Running-time and headway compiler, point-mass and longitudinal oracle, energy, table quantization | 14k |
| `frr-yard` | Hump | no | Yard and terminal models, classification, dwell | 12k |
| `frr-plan` | Trip Plan | no | Solver-free: plan schema, integer feasibility checker, `ReplayOracle`. The kernel depends on this crate only (ID-57) | 12k |
| `frr-plan-solve` | Trip Plan | no | Blocking, train plan, trip plans, empty distribution, locomotive assignment engines; `dispatch` (`RollingMip`) and `decomp`. Depends on `frr-plan` and the solver stack (`fsci-opt`); never a dependency of `frr-kernel` (ID-57) | 15k |
| `frr-crew` | Extra Board | no | Crew boards, HOS rules (US, Canada, Mexico), agreements as rules | 10k |
| `frr-assets` | Section Gang | no | Asset registry (track, turnouts, bridges, cars, locomotives), span mappings | 8k |
| `frr-degrade` | Section Gang | no | Degradation cards and transition kernels | 10k |
| `frr-mow` | Section Gang | no | Inspection and maintenance processes, work windows, §213.237 state machine | 10k |
| `frr-wheelrail`, `frr-track`, `frr-fatigue` | Rail Mill | no | Offline physics generators and response surfaces | 20k total |
| `packs/rail-v1` (data) | Rail Mill | — | frankensim-format manifests, validated by frankensim's tool | data |
| `frr-econ` | Tariff | no | Cost hierarchy, C3, URCS side view, pricing | 18k |
| `frr-demand` | Tariff | no | Shipper and market models, FAF baseline, sealed private facts | 8k |
| `frr-interchange` | Tariff | no | Interchange commitments, car hire, divisions, haulage, settlement economics | 8k |
| `frr-ledger` | Paymaster | no | Truth cash event stream, statement projection, metric engine | 8k |
| `frr-fa-bridge` | Paymaster | yes (subprocess) | FA subprocess bridge, posting contract, pending pairs, receipts, certification | 10k |
| `frr-decide` | Train Order | no | DecisionCard, VOI/EVSI, scenario index | 10k |
| `frr-capital` | AFE | no | Interaction graph, cluster oracles, two-stage stochastic MIP | 12k |
| `frr-regime` | Rule Book | no | RegimeVersion register, law and docket versioning, compliance state machines | 14k |
| `frr-belief` | Roundhouse | no | Belief twin estimation from delivered reports | 10k |
| `frr-gym` | Roundhouse | no core dep; sweep runner via `frr-runtime` | Env, desks, decision points, defaults, VecEnv | 18k |
| `frr-arena` | Roundhouse | no | Qualification, foils, ARH audits, negative controls, α-spending, receipts | 12k |
| `frr-agent-ref` | Dispatcher | no | Reference "plan plus exceptions" company agent | 10k |
| `frr-authz` | Interlocking | no | Policy matrix, effect classes, rungs, tokens, delegations, caps | 10k |
| `frr-release` (bin) | Interlocking | yes | Separate real-effect release process; built, not connected until OD-02 | 4k |
| `frr-verbs` | Cab | no | Verb and schema registry that generates all surfaces | 6k |
| `frr-cli` (bin `frr`) | Cab | yes | Robot-first CLI | 6k |
| `frr-daemon` (bin `frrd`) | Cab/Ballast | yes | Long-running daemon: sessions, sweeps, gym serving | 8k |
| `frr-mcp` (bin) | Cab | yes, **=0.6.2 via fastmcp_rust** | Separate MCP binary talking to `frrd` over a local socket | 4k |
| `frr-tui` (bin) | Cab | optional 0.7.0 | frankentui dispatcher console, string-line charts | 10k |
| `frr-py` | Cab | no | Gymnasium annex across a process boundary | 3k |
| `frr-runtime` | Ballast | yes | Regions, budgets, CapSet mapping, bounded admission, sweeps | 6k |
| `frr-harness` | Geometry Car | no | Acceptance harness, fixtures, goldens, metamorphic and mutation potency | 10k |
| `frr-bench` | Geometry Car | yes | Benchmarks (T-001 etc.) | 3k |

## 9. Milestones (skeleton; the integrator details them)

| M | Months | Main ladder (no partner, no sibling on the critical path) | Parallel lanes | Exit gates (examples) |
|---|---|---|---|---|
| **Week 0** | now | Archive the EP 724 consolidated workbook, AgTransport mirrors and STB portal series before 2026-12-31 | — | `GATE-SRC-EP724-ARCHIVE` |
| **M0** | 0–3 | Waybill registry with provenance and licence schema freeze; Roadbed rights graph with R-1 702/700 mileage parity (ID-40); holdout manifests hashed; acceptance harness red in CI in week 1; robot CLI skeleton; Train Sheet throughput spike T-001 | Test Track v0 plus observation operators; frankensim dependency spike (verdict by week 4); owner decisions scheduled | provenance freeze, carrier coverage, identity replay |
| **M1** | 3–6 | Train Sheet v1 (D0 meso, causality and invariants); Roundhouse v0; **Shortline-1 full-company trajectory**; segment flows on holdouts vs the proportional baseline; first EP 724 blind run; forecast ledger pre-registered | First Rail Mill pack (consumer-led); synthetic coverage gate (≥200 worlds); Interlocking policy matrix (R0–R1) | kernel causality, foil audits, coverage |
| **M2** | 6–12 | Corridor simulator calibrated against EP 724 and the Form 55 marginal; capacity screen hindcast vs EIS (internal); Dispatcher reference agent (plan plus exceptions); Tariff and AFE DecisionCards; Paymaster sampled certification (US/CAD); `frr-mcp`; **continental aggregate scenario v0**; **public products** (tariff intelligence, industrial prospecting) | Partner branch M-P on a signed agreement plus a data steward | flows beat baseline, certification to the cent |
| **M3** | 12–18 | Program gate on the scored record; multi-carrier interchange; Section Gang cards plus MOW and §213.237 state machine; Rule Book v1; qualification arena campaigns | Rail Mill tranche 1 upstream (data) | program gate |
| **M4** | 18–24 | Continental three-country scenario with sensitivity-driven refinement; Fieldbook joint model head-to-head; capital program on real public network (labelled) | R2 shadow with a partner (if M-P) | — |
| **M5** | 24–30 | R3 recommend on the belief twin with qualified Dispatcher policies; main-ladder evidence only. *Conditional, never blocking:* the R3 recommendation with a partner (GATE-AUTH-4, which needs M-P) and FA certification including MXN (GATE-FA-3, which needs FA's MXN support). Their dispositions are recorded at the exit review (ID-54) | — | GATE-AUTH-4 and GATE-FA-3 dispositions (BD-0256) |
| **M6** | 30–36 | R4 delegated (EC-2 standing delegation) in simulation, and real only if OD-02 allows; production hardening | — | — |

## 10. Plan outline and drafter assignment

Each section follows the mining per-subsystem template. Include each element where it applies:
1. Doctrine (what this subsystem believes, in 3–6 bullets).
2. Brenner verdicts (final states from B8, with anchors).
3. Data model (Rust sketches).
4. Algorithms and mechanics.
5. Interfaces (inputs and outputs to other codenames).
6. Discriminating experiment (the cheapest test that could kill the design).
7. Assumptions register (A-<AREA>-n, with what breaks if false).
8. Galaxy-brain cards (GB-<AREA>-n): bold, high-upside ideas, each with a falsifier.
9. Proof obligations, gates and kill criteria (PO/GATE/KILL tables).
10. OPEN items (owner, decision rule, default).

| Part / § | Title | Drafter file | Main sources |
|---|---|---|---|
| Title block, Part 0 (§0.1–0.7), Part I (§1–5), Appendix A (Glossary) | Document control; thesis, bets, readers, goals/non-goals/anti-goals, North-Stars | `planning/drafts/D1_part0_partI.md` | spine, B8, MOR_CASE, IW, mining Parts 0–I, deep research |
| Part II (§6–10) | **Gauge**: semantic truth model; evidence classes and no-laundering; the Claim; KK/KU/UU; forecast ledger and surprise | `planning/drafts/D2_partII_gauge.md` | mining Part II, B1 clocks, B4 identifiability, B3 planes, B8 CF-05 |
| Part III §11–13, Appendix J | **Waybill**, **Roadbed**, **Fieldbook**; the free-data catalog with coverage matrix and exclusions | `planning/drafts/D3_waybill_roadbed_fieldbook.md` | B1, B4, R5, MOR_CASE §4 |
| Part III §14, §21 | **Test Track**, **Yard Check** | `planning/drafts/D4_testtrack_yardcheck.md` | B4, B3 §truth, B7 C-B4-* |
| Part III §15–17, §20 | **Train Sheet** (+ Timetable, T0), **Trip Plan**, **Hump**, **Extra Board** | `planning/drafts/D5_trainsheet_tripplan_hump_crew.md` | B2, R4 solvers, deep research, IW I-01/I-05/I-09 |
| Part III §18–19 | **Section Gang**, **Rail Mill** (frankensim rail-v1) | `planning/drafts/D6_sectiongang_railmill.md` | B6, R1, R1b, B7 C-B6-* |
| Part III §22–26 | **Tariff**, **Paymaster**, **Train Order**, **AFE**, **Rule Book** | `planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md` | B5, R3, B7 C-B5-*, mining §21–24 |
| Part IV §27–31 | **Roundhouse** I–II, **Interlocking**, **Dispatcher**, **Cab** | `planning/drafts/D8_partIV_gym_agent.md` | B3, R4 gym, B7 C-B3-*, mining §26/§30 |
| Part V §32–38 | Units/money/time/CRS; **Ballast** runtime; suite consumption; workspace and crate map; numerics and determinism; security, confidentiality and exclusions; industry interoperability | `planning/drafts/D9_partV_substrate.md` | R4, R1, R3, B2, spine §8, mining Part IV |
| Part VI §39–42, Part VII §43–45, Appendices B–I, K | **Geometry Car** verification; gate register; risks and pre-mortem; open questions and decision rule; milestones; work packages; seed beads; appendices | `planning/drafts/D10_partVI_VII_appendices.md` | all drafts D1–D9, B8, IW, MOR audit |

Section numbering is global and fixed:

| Part | Sections |
|---|---|
| Part 0 | §0.1–0.7 |
| Part I | §1–5 |
| Part II | §6–10 |
| Part III | §11 Waybill · §12 Roadbed · §13 Fieldbook · §14 Test Track · §15 Train Sheet · §16 Trip Plan · §17 Hump · §18 Section Gang · §19 Rail Mill · §20 Extra Board · §21 Yard Check · §22 Tariff · §23 Paymaster · §24 Train Order · §25 AFE · §26 Rule Book |
| Part IV | §27 Roundhouse I (environment) · §28 Roundhouse II (scoring, anti-reward-hacking, qualification) · §29 Interlocking · §30 Dispatcher · §31 Cab |
| Part V | §32 Units, money, time, CRS · §33 Ballast · §34 Suite consumption · §35 Workspace, crate map, budgets · §36 Numerics and determinism · §37 Security, confidentiality, safety, exclusions · §38 Industry interoperability inside a closed universe |
| Part VI | §39 Geometry Car (verification) · §40 Gate register · §41 Risks and pre-mortem · §42 Open questions and the decision rule |
| Part VII | §43 Milestones · §44 Work packages · §45 Seed beads |
| Appendices | A Glossary · B Brenner verdict register and ID crosswalk · C Idea-wizard · D EV matrices and galaxy-brain index · E Mathematics compendium · F Upstream asks and foundation dependency ledger · G Evidence register index · H Audit fold-in (MOR and B7) · I Deep research corpus · J Free public data catalog · K Process record |

**Headings.** Use `# PART …` for parts, `## N. Codename: title` for sections, `### N.k` for subsections. Do not include parts other than your own.

**Length.** Aim at the mining plan's density.
- Most Part III sections: 300–700 lines each.
- Part II: 600–900 lines in total.
- Part IV: 900–1,300 lines in total.
- Part V: 700–1,000 lines.
- D10: as needed; seed beads may be a compact table.

Quality beats length. Do not pad.

**Cross-references.** Refer to other sections by number and codename, for example "(§15 Train Sheet)". Do not redefine another section's types. Reference them instead. If you need a type that another drafter owns, sketch only the fields you consume, and mark it "owned by §N".

## 11. What "implemented" means (copy into §0.2; mining's seven conditions adapted)

A capability is implemented only when all seven hold:
1. The code exists in the named crate.
2. Its proof obligations have passing tests in `frr-harness`.
3. Mutation potency is shown: a planted defect makes the tests fail.
4. It is reachable from the Cab verb registry, or explicitly marked internal.
5. Its determinism class is declared and checked.
6. Its claims carry Gauge labels with evidence roles.
7. Its docs and `doctor` checks are updated.

## 12. Free-data posture (for every drafter)

- US: BTS/NTAD NARN (with FRAARCID), FRA Form 71 crossing inventory and history, FRA Form 55 (a system × month marginal for Class I), FRA accident and incident (Form 54/57), STB R-1 (Schedules 700/702/720/755), STB EP 724 weekly performance data (archive before 2026-12-31), STB public use waybill sample (PUWS, public), URCS (side view only), FAF5.7 (the committed pin; FAF5.7.1, released 2025-08-15, and FAF 6, released 2026-07-31, are candidate vintages; R7, ID-4 amended), EPA NEI rail line-haul (inventory-allocated fuel proxy), USGS 3DEP, USDA AgTransport, NAIP imagery for audits.
- Canada:
  - NRWN (frozen at 2019-07-25; NARN's Canadian coverage is probably better);
  - Transport Canada grade-crossing inventory (yearly);
  - StatCan carloadings 23-10-0216 and other WDS tables (the TC weekly performance tables are stale since 2023-04);
  - the Freight Rail Services Price Index 18-10-0212;
  - HRDEM elevation;
  - Canadian Rail Operating Rules text.
- Mexico:
  - ATTRAPI Red Ferroviaria Nacional (datos.gob.mx, CC BY 4.0);
  - ATTRAPI monthly open data (tonnes and tonne-km by operator, main O-D pairs, accidents and blockades);
  - INEGI CEM elevation.
- OSM: ShareAlike lane only.

R5 is the authoritative list. Use the dataset IDs and URLs that R5 and MOR_CASE §4 record. Exclusions are in §7 item 16.
