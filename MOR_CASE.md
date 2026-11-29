# MOR_CASE — franken_railroads planning decision

> Run: `20261127T233033Z` · Built 2026-11-27 by the lead agent from direct reading of the model projects, the two deep-research documents in this folder, and four study-phase survey reports (`planning/research/R1…R5`). This file is a neutral evidence base. It states the question, the evidence, and the unknowns. It does not argue for an answer.

## Decision Contract

*(Phase 0; formerly §0.)*

**Primary question.** What architecture, scope, sequencing and evidence discipline should `COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md` commit to, so that franken_railroads becomes both:
- (a) a bottom-up simulation system and "gym" for doing and studying all aspects of railroad management; and
- (b) an agent-legible system through which AI agents can manage railroad companies and assets end to end?

It must be built on asupersync and the franken suite, extend frankensim and its materials database, and stay within the freight rail systems of the United States, Canada and Mexico.

**Decision owner.** The project owner, who commissioned the plan (E001–E007). Implementation agents consume the plan. They do not own its scope or values.

**Horizon.**
- The plan is meant to steer roughly 36 months of work, like the mining plan's M0–M6 (E010).
- Individual choices in it are reversible at very different costs (see Changeability).

**Scope.**
- In scope:
  - Class I, regional and short-line freight railroads, terminal and switching carriers, and the Mexican concessionaires.
  - Their physical, rights, service, traffic and commercial layers.
  - Capital, maintenance, workforce, safety, regulation and finance.
  - Passenger trains appear only as users of shared freight infrastructure.
- Out of scope:
  - Any region outside the US, Canada and Mexico.
  - Urban transit.
  - Passenger operations as a business.
  - Real-time control of any real train.
  - Any data excluded on legal or ethical grounds (E093).

**Success criterion.** The plan is useful if:
- a fresh implementation agent can start from it without asking the owner what to build;
- its first milestones produce checkable value from data that is actually obtainable;
- it is honest about what is known, assumed and unknown;
- it uses and expands the named substrates where they are fit, and refuses them where they are not.

**Loss function, from most to least costly error.**
1. **Overclaiming realism or authority.** An agent policy learned in an uncalibrated twin is presented as fit to run real railroad operations, or simulated results are presented as forecasts of a real carrier. This is a safety, legal and credibility loss.
2. **A data dead end.** The first milestone depends on proprietary operating data (car events, train sheets, track charts, MGT) that never arrives.
3. **Substrate stall.** Critical-path work depends on immature or version-split substrates (frankensim, FA, asupersync pins) and stops.
4. **Licence or ethics contamination.** For example, ODbL share-alike leaking into public layers, security-sensitive information, or intercepted radio and telemetry.
5. **Under-ambition.** The owner explicitly wants large performance and efficiency gains and end-to-end agent management. A timid plan is also a loss.
6. **Delay.** The least costly error.

**Actual constraints.**
- Pure Rust franken-suite substrates, with asupersync 0.7.0 as the runtime.
- frankensim is low-maturity and on split asupersync versions.
- Only free and public data unless a design partner appears.
- Owner workspace rules: no deletions, builds through rch, scratch on `$BUILD_SSD`.
- Legal exclusions (E093).
- Compute is the owner's own machines (one has 36 cores; load was about 200 on 2026-11-27).

**Changeability.**
- Easily reversed: crate map, milestone order, solver choices.
- Expensive to reverse:
  - the authority model (how agent actions reach anything real);
  - data-licence segregation;
  - identifier and schema freezes;
  - anything published externally.

## 1. Owner facts, values and authority (verbatim from the commissioning message)

- **E001.** "A complete bottoms up simulation system and 'gym' for doing and studying all aspects of railroad management to make the most productive use and money over the long term of these rail assets."
- **E002.** "…to be the optimal agent-intuitive, agent-ergonomic, agent-legible system for AI agents to manage entire railroad companies and assets end to end autonomously and unlock massive performance improvements and efficiencies."
- **E003.** "It should also be built on asupersync and the franken suite, and should really leverage and expand on frankensim and frankensim's existing elaborate materials database."
- **E004.** "franken_mining is a very good worked example given that it's another asset intensive, operationally intensive industry with a lot of data, and where digital twin simulations…"
- **E005.** "…we could literally simulate the entire freight railroad system across the US, Canada, and Mexico — restrict your attention to those regions."
- **E006.** "…think as you go about sources of detailed free data about railroads (tracks, switches, yards, depots, etc) in the US and Canada from the government and various regulators and other entities."
- **E007.** Workspace rules (`~/AGENTS.md`, `~/projects/AGENTS.md`):
  - never delete files without explicit permission;
  - no destructive git commands;
  - cargo only through the rch shim;
  - large outputs on `$BUILD_SSD`;
  - never kill processes the agent did not start.

## 2. Model-project facts

### franken_mining (the worked example)
- **E010.** Its plan, `~/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`, runs 9,496 lines (811 KB).
  - Parts: 0 document control; I thesis; II epistemic core ("Plumb"); III end-to-end subsystems with industry codenames; IV substrate, suite and engineering; V verification, gates, risks; VI delivery (M0–M6, work packages, 357 beads).
  - Appendices A–K (`planning/research/R2_mining_plan_template.md`).
- **E011.** Doctrine: "agents prepare, humans authorize", with a robot gate GATE-ROBOT-01 and hard-wired false flags in the robot envelope (R2).
- **E012.** Posture toward frankensim (R1 §5.1):
  - "lift-only until re-convergence";
  - a Cargo dependency was refuted because of two asupersync versions, a nightly mismatch, a red workspace check and out-of-repo paths;
  - "reimplement everything" was refuted on cost;
  - gates GATE-FSIM-DRIFT and GATE-FSIM-RECONV;
  - rules R-1 (no authority type mentions a frankensim type) and R-2 (kernels take an `FnMut() -> bool` cancel closure).
- **E013.** Mining physics did land upstream in frankensim after all: `fs-material` comminution, cyanide leach, separation and recovery, plus about 143 mining thermochemistry packs from 2026-11-02 on (R1 §5.2.1). Upstream contribution is possible under the enumeration ratchet and the frozen `matdb.pack` v8 schema.
- **E014.** Mining consumes franken_accounting (FA) only through `fmine-fa-bridge`:
  - a subprocess to `fa --json` plus a signed intent outbox;
  - "zero FA crates in Cargo graph";
  - one summary posting per (site, flow family, month, book);
  - a 17-part mining accounting pack (R3 §2).
- **E015.** Mining's `fmine-gen` generates synthetic mines with sealed truth and a scoring harness (R4 §2.1).
- **E016.** Implementation reality: no `fmine-fa-bridge` or `fmine-acctpack` crate exists yet (R3 §2).

### frankensim
- **E020.** 27 capabilities are registered: 10 at L1, 17 at L2, none at L3–L5. "The only production-grade 3-D solver is steady conduction" (R1 §1.2).
- **E021.** asupersync drift (R1 §1.6):
  - `constellation.lock` pins 0.5.0;
  - the committed `Cargo.lock` resolves 0.6.2;
  - the dirty tree mixes 0.6.2 and path 0.7.0;
  - the toolchain is `nightly-2026-07-06`.
- **E022.** Operating rule "Compose, do not enumerate": coupled physics lands only as a `Component`, a connection law, or a description plus an oracle test. This is enforced by an enumeration ratchet (R1 §1.2).
- **E023.** The materials database (R1 §2.4):
  - 991 manifests and about 6,394 property claims;
  - 97% of uncertainty rows are `unstated`;
  - strain-rate data for only two structural steels;
  - essentially no fatigue, fracture or wear data (no S-N curves, no Paris C/m, no K_IC).
- **E024.** For rail (R1 §2.6):
  - *Present:* bearing steels, structural and bridge steels, grey cast iron, concretes, oak and other timber, granite, elastomers, polymers, conductors, lubricants.
  - *Missing:* rail steels, wheel and axle steels, weathering steel, prestressing strand and tie concrete, creosote-treated ties, ballast rock properties, all soil and subgrade, rail pads, composite ties and brake shoes, wheel–rail interface data, diesel and renewable diesel, catenary alloys, and all fatigue, RCF and fracture data.
- **E025.** Pack admission requires a licence and a redistribution row. AREMA, AAR, EN and ASTM specification values are copyrighted and likely inadmissible to the public seed. Public-domain or CC sources (FRA, NIST, NASA, FPL, open papers) or sealed private corpora are required (R1 §5.2.4).
- **E026.** Contact (R1 §3): `fs-tribo` has Hertz, Cattaneo–Mindlin partial slip with creepage and spin, and Archard wear. Kalker, FASTSIM, CONTACT, Polach and Shen–Hedrick–Elkins have zero hits. There are no wheel or rail profiles.
- **E027.** frankensim has no discrete-event simulation, no queueing, no shortest path, no network flow and no general LP/MIP. `fs-tropical` provides max-plus critical path and Karp cycle mean (R1 §3).
- **E028.** The live domain-extension template is the commercial kitchen (R1 §4.4):
  - generic Components;
  - `data/<domain>/*` with `status.json` and `unknowns.tsv`;
  - a `data/matdb/<domain>-v1` corpus;
  - a frozen scenario schema;
  - a `<domain>-claims.json` registry with an xtask gate;
  - maturity and identity entries.
- **E029.** `fs-qty` (nightly) has no mile, mph, lbf, short ton or BTU, and no currency. Money is deliberately excluded (R1 §1.5).
- **E030.** Material "delivery" means four things (R1 §4.4):
  1. a cited source;
  2. a compiled, discoverable pack that refuses unsupported states;
  3. a real physical consumer checked against an independent reference;
  4. updated coverage.
  Soil or aggregate data without a constitutive consumer fails step 3.

### asupersync and the suite
- **E040.** asupersync 0.7.0 (tagged 2026-11-21) is "experimental, pre-1.0… No independent production user is known" (R4 §0.1).
- **E041.** The suite is split across asupersync versions. fastmcp_rust and frankensearch pin 0.6.2. Mining treats "one asupersync package id" as a CI gate (R4 §0.2).
- **E042.** Spawn plus join costs 4.4–10.7 µs, which is 12–23× tokio. Recommendation: a pure deterministic event kernel, with asupersync for orchestration, the daemon and parallel replications (R4 §0.3).
- **E043.** Optimization exists only at small to medium scale (R4 §2.1):
  - `fsci-opt` linprog and milp (dense rows, no presolve);
  - `fmine-lp` (sparse PDLP, LP only);
  - `fnx` `network_simplex_int`, preflow-push and k-shortest paths;
  - nothing at Class I MIP scale without decomposition.
- **E044.** Geospatial support is thin (R4 §2.1): the fsqlite R-tree, a KDTree, UTM and Helmert in `fmine-crs`, and WGS84/ECEF/ENU. There is no PROJ/EPSG catalog and no shapefile or GeoJSON stack.
- **E045.** fastmcp_rust 0.14.0 is the MCP framework (on asupersync, pinned 0.6.2). frankentui 0.11.1 is the TUI. frankensqlite 0.5.1 offers MVCC concurrent writers (R4 §2).
- **E046.** The gym design template is FrankenRobotics §23–24 and §35 (R4 §3.1):
  - VecEnv with reset/step/snapshot/restore;
  - terminated ≠ truncated;
  - typed observation channels with access classes;
  - time-integrated rewards, with requirements deciding acceptance;
  - determinism classes D0–D4;
  - Philox keyed by (world, entity, stream);
  - perturbation flags against reward hacking, foil agents, negative controls;
  - blinded qualification with α-spending;
  - a Gymnasium adapter across a process boundary;
  - `reality: no-claim` until calibrated.
- **E047.** Licence rider: asupersync and many siblings ship "MIT + OpenAI/Anthropic Rider", which grants no rights to OpenAI, Anthropic or anyone acting for them. "Use" includes incorporation into "any dataset, training corpus, evaluation harness, or pipeline for machine learning" (R4 §0.8). Mining tracks this as RISK-17.
- **E048.** asupersync primitives (R4 §1.2):
  - region tree with request → drain → finalize cancellation;
  - budgets (advisory in production);
  - two-phase obligations;
  - `CapSet` rows and macaroons (first-party caveats only; third-party caveat stripping is unchanged);
  - lab runtime with seeded virtual time, DPOR, chaos and crashpacks;
  - Spork supervision;
  - `scoped_cpu`.
- **E049.** franken_accounting (FA) (R3 §1):
  - no MXN unit;
  - straight-line per-acquisition depreciation only (no group depreciation);
  - no ASC 842 leases;
  - `RegulatoryForm` is a closed enum (FFIEC/FR Y-9C);
  - one functional currency per book; cross-book consolidation is not built;
  - per-post cost grows with book size;
  - one writer per book;
  - README status "RED".
  - Custom StatementDefinitions, chart accounts, dimension values, parties and Canon rules are journaled data a consumer can add.
- **E050.** FA extension points that need an upstream change (R3 §1.12): units, laws, dimension kinds (fixed at 8), REA event kinds (closed at 8), document kinds (closed at 22), party kinds, instrument kinds and regulatory forms. Canon has no var×var product, no division by an input and no tables.

## 3. Railroad-domain facts (deep research, this folder)

All are from `deep-research-results-chatgpt.md`, abbreviated DR, unless noted.

- **E060.** In the US, six Class I railroads hold about 67% of freight-rail mileage, 86% of employment and 93% of revenue. About 635 Class II/III short lines operate about 45,000 miles. Canada is dominated by CN and CPKC. Mexico is concession-based, with ATTRAPI as the agency (DR line 7).
- **E061.** 2025 financials (DR lines 36–44):
  - UP: $24.5bn revenue, OR 59.8%.
  - NS: $12.18bn, OR 64.2%.
  - CSX: $14.1bn.
  - BNSF: about 65.5% implied OR.
  - CN: C$17.3bn, OR 61.9%.
  - CPKC: C$15.1bn, OR 62.8%.
  - GMXT: Mexican reporting.
- **E062.** The UP–NS control application (STB FD 36873) was not approved or completed as of 2026-11-25. Merits proceedings run into 2027 (DR line 26).
- **E063.** Economics (DR lines 32, 58, 146–150):
  - Traffic density beats geographic scale.
  - Congestion is nonlinear near practical capacity.
  - Higher utilization lowers unit cost but reduces resilience.
  - Capacity is stochastic, not a fixed trains-per-day number.
- **E064.** Car cycle (DR lines 106–112): elapsed time is dominated by terminal and customer dwell. "How many scheduled connections did the car make" matters more than train speed.
- **E065.** Total logistics cost (DR lines 84–94): TLC = rail + dray + lifts + storage + equipment + insurance + damage + inventory carry + expected disruption. Shippers' valuation of reliability can exceed the railroad's cost of producing it.
- **E066.** Unit-economic ladder (DR lines 218–236): revenue → variable movement cost → contribution → terminal/local cost → corridor contribution → allocated overhead → economic return. URCS is a regulatory average-cost system, not shipment-level management accounting.
- **E067.** AI-opportunity ranking (DR lines 424–435):
  1. ETA and missed connections;
  2. billing and demurrage audit;
  3. public-data industrial prospecting;
  4. maintenance prioritization;
  5. equipment repositioning;
  6. yard blocking and train planning;
  7. contract and tariff intelligence;
  8. capital bottleneck prioritization;
  9. machine vision;
  10. dispatch and recovery ("highest theoretical value, hardest deployment").
- **E068.** 30/60/90 plan (DR line ~455): public-data products come first (network/corridor intelligence, industrial prospecting, tariff/regulatory intelligence). "Operator-grade ETA, maintenance and dispatch products should wait until a design partner provides transaction/telemetry history."
- **E069.** "The key defensibility is not the language model. It is the normalized temporal network, entity/rights graph, cleaned facility/customer database and feedback from real commercial outcomes" (DR line ~457).
- **E070.** Asset control takes at least seven legal forms: fee, easement, structures on others' land, leasehold, trackage rights, haulage and concessions. NARN `RROWNER1–3` covers operation, maintenance and/or ownership, and its documentation warns these can differ (DR line 52).
- **E071.** Mexico (DR line 54): the network is public property operated through concessions and assignments. The Ley Reglamentaria (amended 2025-07-16) provides for trackage rights, including rights imposed after a competition determination.
- **E072.** "Yard planning: classical operations research should dominate… A purely generative 'AI yard planner' without hard constraints is inappropriate" (DR line ~445).
- **E073.** The research spec (`deep_research_prompt.md`) defines 28 sections across industry, finance and regulation, public data, AI opportunities and case studies. It explicitly asks for a canonical schema (company, operating entity, track segment, node, right, facility, asset, service pattern, traffic, service metric, incident, customer site, capital project, source version) and a coverage matrix.

## 4. Data facts (R5, verified 2026-11-27 unless marked)

- **E080.** NTAD North American Rail Network (NARN) Lines/Nodes:
  - updated 2026-10-19;
  - 302,774 arcs and 250,204 nodes;
  - fields include DIVISION, SUBDIV, BRANCH, YARDNAME, TRACKS (main line only), RROWNER1–3, TRKRGHTS1–9 and NET;
  - unrestricted public use; covers the US plus Canadian and Mexican lines;
  - cannot support sidings or switches as objects, speed, signals or density.
- **E081.** Other NTAD layers:
  - Rail Mileposts: 126,324 points, no owner field;
  - Railroad Bridges: 69,510 points, no condition data;
  - Rail Yards: 2,679 polylines;
  - Grade Crossings: 242,073 points, with timetable speed and day/night through trains;
  - TOFC/COFC terminals: 241 (2022);
  - ERDC transload facilities: 9,003 (2024).
  - There is no national rail tunnel inventory.
- **E082.** FRA Form 71 crossing inventory (`m2f8-22s6`, 265 columns): trains per day by type and day/night, timetable speed, main, siding, yard and industry track counts, signalization, milepost and subdivision. Self-reported and often stale.
- **E083.** OpenStreetMap as of 2026-11-26:
  - `railway=switch` nodes: US 198,508, Canada 26,612, Mexico 2,075;
  - signals are sparse (US 24,995, CA 1,842, MX 159);
  - siding, spur and yard ways are substantial in the US;
  - licence is ODbL 1.0, so a public derivative database that merges OSM with NARN must be ODbL.
- **E084.** FRA's link-level MGT density layer is confidential. EPA's 2023 NEI publishes only county line-haul emissions derived from it, a free proxy for county gross ton-miles.
- **E085.** FRA Form 55 (`8wvp-gjhh`): monthly freight train-miles, yard switching miles and employee hours by railroad × state × county. The finest free spatial volume measure.
- **E086.** STB EP 724: weekly per Class I (train speed by type, terminal dwell by named yard, cars online, trains held, cars not moved >48h, carloads by commodity, Chicago data). The consolidated workbook ends after 2026-12-31 and moves to the STB Open Data Portal. USDA AgTransport mirrors it via Socrata APIs.
- **E087.** STB R-1 is available through 2025 for the US Class Is. Useful schedules:
  - 700: miles of road and track, including passing tracks, crossovers and turnouts;
  - 702: miles by state;
  - 710: equipment;
  - 720: track-miles by density class A–E, average running speed limit, slow-order miles;
  - 755: train-miles, locomotive unit-miles, car-miles.
  - URCS 2024 gives unit costs. Both are system-level only.
- **E088.** STB Public Use Waybill Sample 2024: BEA-region origin-destination, STCC commodity, car type, tons, distance, and revenue (may be masked). Routing is not public. Also CARSSTATE and quarterly Freight Commodity Statistics.
- **E089.** Canada: the NRWN geometry is frozen at 2019. The Transport Canada weekly performance tables in StatCan are stale since 2023-04. StatCan carloadings run through September 2026. Quorum grain monitoring is weekly.
- **E090.** Mexico: the ATTRAPI Red Ferroviaria Nacional layers (2025 vintage: track, nodes, O-D, structures, kilometre posts) are CC BY 4.0. Monthly CSVs of tonnes and tonne-km by operator and O-D pair run 2014–2026-09. Direct zip URLs returned 403 to an automated client.
- **E091.** Elevation: USGS 3DEP lidar and 1 m DEMs (near-national, public domain); Canada HRDEM (partial); INEGI CEM (15 m, Mexico). Lidar gives grade, not superelevation. Curvature needs sub-metre linework.
- **E092.** Gaps no free source fills:
  - segment-level density and train counts;
  - signal and block layout and control method;
  - authoritative siding lengths and switch inventory;
  - timetable speeds, slow orders and track class by segment;
  - train plans, blocking and yard capacity;
  - car-level movement and equipment registers (Railinc);
  - clearances and rail tunnels;
  - interchange volumes by gateway;
  - siding-to-shipper mapping;
  - current Canadian service data and geometry.
- **E093.** Excluded on legal or ethical grounds:
  - intercepted ATCS, PTC, EOT/HOT or voice radio (47 USC 605, ECPA);
  - self-deployed AEI readers;
  - security-sensitive information (49 CFR 15/1520, 172.820 hazmat routes, 174.312, AskRail);
  - the confidential STB waybill and FRA MGT;
  - leaked timetables and track charts;
  - Railinc and UMLER data;
  - scraping customer portals;
  - the decrypted Amtrak feed;
  - trespass or drone collection over rights-of-way and yards;
  - publishing rankings of vulnerable bridges or chokepoints.
- **E094.** Segment-level free tonnage exists only in places, for example WSDOT FGTS tonnage tiers R-1…R-5. State DOT rail GIS (NCDOT, MN, IA, OH) and state rail plan PDFs map FRA track class and 286K capability for short lines.
- **E095.** STB dockets: abandonment filings (traffic on the line) and merger and construction EIS documents (segment trains per day before and after, for example FD 36500 CP–KCS) are among the best free segment-flow numbers [U on search mechanics].
- **E096.** Regulations are machine-readable through the eCFR API: 49 CFR 213 (track classes and speeds), 214, 218, 228 (hours of service), 229, 232, 236 (signals/PTC), 237 (bridges), 240/242. The Canadian Rail Operating Rules are published. GCOR and NORAC are copyrighted: model the rules, do not redistribute the text.

## 5. Transparent derivations (checkable arithmetic only)

- **E100.** NARN carries 302,774 arcs (E080). At an assumed mean of 1–10 track-model elements per arc after splitting at switches and signals, a track-level graph would hold about 0.3M–3M elements. *Derivation; the multiplier is an assumption.*
- **E101.** The US alone has 198,508 OSM switch nodes (E083) against 242,073 FRA crossings (E081). Switch-level topology at continental scale is therefore O(10⁵–10⁶) objects. *Derivation.*
- **E102.** At 10–23 µs per asupersync spawn+join (E042), 10⁷ train-movement events per simulated day as tasks would cost 100–230 s per simulated day in spawn overhead alone, before any physics. *Derivation; the 10⁷ event count is an assumed order of magnitude.*

## Pivotal Unknowns

*(Formerly §6, "Unknowns that could reverse the answer".)*

- **U01.** Whether free data (E080–E096) can calibrate segment-level train counts and flows within errors useful for decisions, and what the truth signal is (E084, E092).
- **U02.** Whether continental simulation at the needed fidelity fits the owner's compute, and which fidelity tiers each decision actually needs (E042, E100–E102).
- **U03.** The owner's intended **real-world** authority envelope for "manage… end to end autonomously" (E002), against the mining doctrine "agents prepare, humans authorize" (E011) and safety regulation of train movement (E096).
- **U04.** Whether the licence rider (E047) constrains running the gym with OpenAI or Anthropic agents. Only the owner can decide this.
- **U05.** Whether a railroad design partner with operating data will exist, and when (E068).
- **U06.** Whether frankensim re-converges on one asupersync version within the horizon (E021, E041).
- **U07.** Whether FA's upstream asks (MXN, statistical units, custom dimensions, group depreciation, cross-book consolidation) will land, and when (E049, E050).

## 7. Transient vs structural state
- **Transient:**
  - asupersync version splits (E021, E041);
  - FA "RED" status (E049);
  - stale Canadian data (E089);
  - the EP 724 portal migration (E086);
  - the pending UP–NS merger (E062).
- **Structural:**
  - confidentiality of segment density and car events (E084, E092);
  - copyright on AREMA/AAR specifications (E025);
  - ODbL share-alike (E083);
  - the legal exclusions (E093);
  - the economics of nonlinear congestion and density (E063).

## 8. Prior negative evidence carried from model projects
- A direct Cargo dependency on frankensim was refuted for mining (E012).
- Each simulated entity as an asupersync task was refuted on cost (E042).
- FA per-post cost grows with book size, so per-event postings are infeasible (E049, E014).
- "Purely generative AI yard planner" was rejected by the domain research (E072).

## Source Access

What every pass, normalizer and auditor in this run could inspect, and how.

- **Owner material.** The commissioning message (E001–E007, quoted verbatim in §1) and the workspace rules in `/Users/jemanuel/AGENTS.md`. Read-only.
- **Model projects, read-only on local disk.** `~/projects/franken_mining`, `~/projects/frankensim`, `~/projects/franken_accounting`, `~/projects/asupersync`, `~/projects/franken_robotics`, `~/projects/fastmcp_rust`. Verbatim survey hand-backs are in `planning/research/R1…R5`.
- **Deep research in this folder.** `deep_research_prompt.md` and `deep-research-results-chatgpt.md`. These are secondary syntheses; any figure taken from them carries its own citation or is marked as unverified.
- **Public web sources.** Federal, provincial and Mexican government portals and regulators listed in §4 (BTS/NTAD NARN, FRA, STB, EPA NEI, USDA AgTransport, Transport Canada, StatCan, ARTF/ATTRAPI, OSM). Each data fact in §4 records the dataset ID or URL and was checked on 2026-11-27 unless marked otherwise.
- **Not accessible, by design.** Confidential waybill sample, segment MGT and density layers, carrier car-event feeds, train sheets, employee timetables and track charts, AREMA/AAR specifications, and anything in the E093 exclusions. No pass may treat these as inspected.
- **Executions.** Passes could run read-only shell inspection, small arithmetic and local data probes in the scratchpad. No product code exists yet, so no claim in this run is backed by executing franken_railroads itself.

## Errata (recorded after the generation passes; original entries are left unchanged above)

These corrections came from the Brenner passes (B4, B5), the cross-family attack (B7) and the baseline pass (P00). Claims citing the affected entries must be read with these corrections.

- **ERR-1 (E102).** E102 misquotes E042. E042 gives 4.4–10.7 µs per spawn plus join, which is 12–23× tokio; the fiber tier costs 0.27–0.69 µs. At the assumed 10⁷ events per simulated day, task-per-event overhead is therefore about 44–107 s per simulated day, not 100–230 s. The conclusion (no task per simulated entity) is unchanged.
- **ERR-2 (E085).** FRA Form 55 (`8wvp-gjhh`) is not spatial for Class I railroads. In the inspected 2025 view each Class I railroad reports at one headquarters county (BNSF Tarrant TX, UP Douglas NE, CSX Duval FL, NS Fulton GA, CPKC Jackson MO, CN Cook IL). For Class I railroads it is a system × month train-miles series, useful as a temporal marginal only. Source: B4 FACT[P5].
- **ERR-3 (E093).** The vulnerability-ranking exclusion is narrower in its source, which concerns rankings by hazmat exposure. The broader self-limit in this project is a choice that the owner should confirm, not a legal requirement.
- **ERR-4 (regulation).** 49 CFR Part 1145 (the 2024 reciprocal-switching rule for inadequate service) was vacated and remanded by the Seventh Circuit on 2025-07-08 (*Grand Trunk Corp. v. STB*, No. 24-1811). Part 1144 is the subject of a repeal proposal (EP 788, Federal Register 2026-01-09). Any pass or source that treats Part 1145 as live is wrong on that point. Sources: B5 AN-001, checked again in B7 C-B5-04.
- **ERR-5 (decision contract).** The loss-function ranking and the scope exclusions "real-time control of any real train" and "only free and public data unless a design partner appears" are choices made by the author of this case, not statements by the owner. P00 flagged this. The plan must present them as defaults that the owner may override, except where the law independently bars an action (movement and safety-critical authority).

## Evidence Index

Every evidence ID used in this run, with the section that defines it. The full text of each entry is in that section; this index exists so that tools can resolve IDs.

- E001 — 1. Owner facts, values and authority (verbatim from the commissioning message) — "A complete bottoms up simulation system and 'gym' for doing and studying all aspects of railroad management to make the most productive use and mo…
- E002 — 1. Owner facts, values and authority (verbatim from the commissioning message) — "…to be the optimal agent-intuitive, agent-ergonomic, agent-legible system for AI agents to manage entire railroad companies and assets end to end…
- E003 — 1. Owner facts, values and authority (verbatim from the commissioning message) — "It should also be built on asupersync and the franken suite, and should really leverage and expand on frankensim and frankensim's existing elabora…
- E004 — 1. Owner facts, values and authority (verbatim from the commissioning message) — "franken_mining is a very good worked example given that it's another asset intensive, operationally intensive industry with a lot of data, and whe…
- E005 — 1. Owner facts, values and authority (verbatim from the commissioning message) — "…we could literally simulate the entire freight railroad system across the US, Canada, and Mexico — restrict your attention to those regions."
- E006 — 1. Owner facts, values and authority (verbatim from the commissioning message) — "…think as you go about sources of detailed free data about railroads (tracks, switches, yards, depots, etc) in the US and Canada from the governme…
- E007 — 1. Owner facts, values and authority (verbatim from the commissioning message) — Workspace rules (`~/AGENTS.md`, `~/projects/AGENTS.md`):
- E010 — 2. Model-project facts — Its plan, `~/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`, runs 9,496 lines (811 KB).
- E011 — 2. Model-project facts — Doctrine: "agents prepare, humans authorize", with a robot gate GATE-ROBOT-01 and hard-wired false flags in the robot envelope (R2).
- E012 — 2. Model-project facts — Posture toward frankensim (R1 §5.1):
- E013 — 2. Model-project facts — Mining physics did land upstream in frankensim after all: `fs-material` comminution, cyanide leach, separation and recovery, plus about 143 mining…
- E014 — 2. Model-project facts — Mining consumes franken_accounting (FA) only through `fmine-fa-bridge`:
- E015 — 2. Model-project facts — Mining's `fmine-gen` generates synthetic mines with sealed truth and a scoring harness (R4 §2.1).
- E016 — 2. Model-project facts — Implementation reality: no `fmine-fa-bridge` or `fmine-acctpack` crate exists yet (R3 §2).
- E020 — 2. Model-project facts — 27 capabilities are registered: 10 at L1, 17 at L2, none at L3–L5. "The only production-grade 3-D solver is steady conduction" (R1 §1.2).
- E021 — 2. Model-project facts — asupersync drift (R1 §1.6):
- E022 — 2. Model-project facts — Operating rule "Compose, do not enumerate": coupled physics lands only as a `Component`, a connection law, or a description plus an oracle test. Th…
- E023 — 2. Model-project facts — The materials database (R1 §2.4):
- E024 — 2. Model-project facts — For rail (R1 §2.6):
- E025 — 2. Model-project facts — Pack admission requires a licence and a redistribution row. AREMA, AAR, EN and ASTM specification values are copyrighted and likely inadmissible to…
- E026 — 2. Model-project facts — Contact (R1 §3): `fs-tribo` has Hertz, Cattaneo–Mindlin partial slip with creepage and spin, and Archard wear. Kalker, FASTSIM, CONTACT, Polach and…
- E027 — 2. Model-project facts — frankensim has no discrete-event simulation, no queueing, no shortest path, no network flow and no general LP/MIP. `fs-tropical` provides max-plus…
- E028 — 2. Model-project facts — The live domain-extension template is the commercial kitchen (R1 §4.4):
- E029 — 2. Model-project facts — `fs-qty` (nightly) has no mile, mph, lbf, short ton or BTU, and no currency. Money is deliberately excluded (R1 §1.5).
- E030 — 2. Model-project facts — Material "delivery" means four things (R1 §4.4):
- E040 — 2. Model-project facts — asupersync 0.7.0 (tagged 2026-11-21) is "experimental, pre-1.0… No independent production user is known" (R4 §0.1).
- E041 — 2. Model-project facts — The suite is split across asupersync versions. fastmcp_rust and frankensearch pin 0.6.2. Mining treats "one asupersync package id" as a CI gate (R4…
- E042 — 2. Model-project facts — Spawn plus join costs 4.4–10.7 µs, which is 12–23× tokio. Recommendation: a pure deterministic event kernel, with asupersync for orchestration, the…
- E043 — 2. Model-project facts — Optimization exists only at small to medium scale (R4 §2.1):
- E044 — 2. Model-project facts — Geospatial support is thin (R4 §2.1): the fsqlite R-tree, a KDTree, UTM and Helmert in `fmine-crs`, and WGS84/ECEF/ENU. There is no PROJ/EPSG catal…
- E045 — 2. Model-project facts — fastmcp_rust 0.14.0 is the MCP framework (on asupersync, pinned 0.6.2). frankentui 0.11.1 is the TUI. frankensqlite 0.5.1 offers MVCC concurrent wr…
- E046 — 2. Model-project facts — The gym design template is FrankenRobotics §23–24 and §35 (R4 §3.1):
- E047 — 2. Model-project facts — Licence rider: asupersync and many siblings ship "MIT + OpenAI/Anthropic Rider", which grants no rights to OpenAI, Anthropic or anyone acting for t…
- E048 — 2. Model-project facts — asupersync primitives (R4 §1.2):
- E049 — 2. Model-project facts — franken_accounting (FA) (R3 §1):
- E050 — 2. Model-project facts — FA extension points that need an upstream change (R3 §1.12): units, laws, dimension kinds (fixed at 8), REA event kinds (closed at 8), document kin…
- E060 — 3. Railroad-domain facts (deep research, this folder) — In the US, six Class I railroads hold about 67% of freight-rail mileage, 86% of employment and 93% of revenue. About 635 Class II/III short lines o…
- E061 — 3. Railroad-domain facts (deep research, this folder) — 2025 financials (DR lines 36–44):
- E062 — 3. Railroad-domain facts (deep research, this folder) — The UP–NS control application (STB FD 36873) was not approved or completed as of 2026-11-25. Merits proceedings run into 2027 (DR line 26).
- E063 — 3. Railroad-domain facts (deep research, this folder) — Economics (DR lines 32, 58, 146–150):
- E064 — 3. Railroad-domain facts (deep research, this folder) — Car cycle (DR lines 106–112): elapsed time is dominated by terminal and customer dwell. "How many scheduled connections did the car make" matters m…
- E065 — 3. Railroad-domain facts (deep research, this folder) — Total logistics cost (DR lines 84–94): TLC = rail + dray + lifts + storage + equipment + insurance + damage + inventory carry + expected disruption…
- E066 — 3. Railroad-domain facts (deep research, this folder) — Unit-economic ladder (DR lines 218–236): revenue → variable movement cost → contribution → terminal/local cost → corridor contribution → allocated…
- E067 — 3. Railroad-domain facts (deep research, this folder) — AI-opportunity ranking (DR lines 424–435):
- E068 — 3. Railroad-domain facts (deep research, this folder) — 30/60/90 plan (DR line ~455): public-data products come first (network/corridor intelligence, industrial prospecting, tariff/regulatory intelligenc…
- E069 — 3. Railroad-domain facts (deep research, this folder) — "The key defensibility is not the language model. It is the normalized temporal network, entity/rights graph, cleaned facility/customer database an…
- E070 — 3. Railroad-domain facts (deep research, this folder) — Asset control takes at least seven legal forms: fee, easement, structures on others' land, leasehold, trackage rights, haulage and concessions. NAR…
- E071 — 3. Railroad-domain facts (deep research, this folder) — Mexico (DR line 54): the network is public property operated through concessions and assignments. The Ley Reglamentaria (amended 2025-07-16) provid…
- E072 — 3. Railroad-domain facts (deep research, this folder) — "Yard planning: classical operations research should dominate… A purely generative 'AI yard planner' without hard constraints is inappropriate" (DR…
- E073 — 3. Railroad-domain facts (deep research, this folder) — The research spec (`deep_research_prompt.md`) defines 28 sections across industry, finance and regulation, public data, AI opportunities and case s…
- E080 — 4. Data facts (R5, verified 2026-11-27 unless marked) — NTAD North American Rail Network (NARN) Lines/Nodes:
- E081 — 4. Data facts (R5, verified 2026-11-27 unless marked) — Other NTAD layers:
- E082 — 4. Data facts (R5, verified 2026-11-27 unless marked) — FRA Form 71 crossing inventory (`m2f8-22s6`, 265 columns): trains per day by type and day/night, timetable speed, main, siding, yard and industry t…
- E083 — 4. Data facts (R5, verified 2026-11-27 unless marked) — OpenStreetMap as of 2026-11-26:
- E084 — 4. Data facts (R5, verified 2026-11-27 unless marked) — FRA's link-level MGT density layer is confidential. EPA's 2023 NEI publishes only county line-haul emissions derived from it, a free proxy for coun…
- E085 — 4. Data facts (R5, verified 2026-11-27 unless marked) — FRA Form 55 (`8wvp-gjhh`): monthly freight train-miles, yard switching miles and employee hours by railroad × state × county. The finest free spati…
- E086 — 4. Data facts (R5, verified 2026-11-27 unless marked) — STB EP 724: weekly per Class I (train speed by type, terminal dwell by named yard, cars online, trains held, cars not moved >48h, carloads by commo…
- E087 — 4. Data facts (R5, verified 2026-11-27 unless marked) — STB R-1 is available through 2025 for the US Class Is. Useful schedules:
- E088 — 4. Data facts (R5, verified 2026-11-27 unless marked) — STB Public Use Waybill Sample 2024: BEA-region origin-destination, STCC commodity, car type, tons, distance, and revenue (may be masked). Routing i…
- E089 — 4. Data facts (R5, verified 2026-11-27 unless marked) — Canada: the NRWN geometry is frozen at 2019. The Transport Canada weekly performance tables in StatCan are stale since 2023-04. StatCan carloadings…
- E090 — 4. Data facts (R5, verified 2026-11-27 unless marked) — Mexico: the ATTRAPI Red Ferroviaria Nacional layers (2025 vintage: track, nodes, O-D, structures, kilometre posts) are CC BY 4.0. Monthly CSVs of t…
- E091 — 4. Data facts (R5, verified 2026-11-27 unless marked) — Elevation: USGS 3DEP lidar and 1 m DEMs (near-national, public domain); Canada HRDEM (partial); INEGI CEM (15 m, Mexico). Lidar gives grade, not su…
- E092 — 4. Data facts (R5, verified 2026-11-27 unless marked) — Gaps no free source fills:
- E093 — 4. Data facts (R5, verified 2026-11-27 unless marked) — Excluded on legal or ethical grounds:
- E094 — 4. Data facts (R5, verified 2026-11-27 unless marked) — Segment-level free tonnage exists only in places, for example WSDOT FGTS tonnage tiers R-1…R-5. State DOT rail GIS (NCDOT, MN, IA, OH) and state ra…
- E095 — 4. Data facts (R5, verified 2026-11-27 unless marked) — STB dockets: abandonment filings (traffic on the line) and merger and construction EIS documents (segment trains per day before and after, for exam…
- E096 — 4. Data facts (R5, verified 2026-11-27 unless marked) — Regulations are machine-readable through the eCFR API: 49 CFR 213 (track classes and speeds), 214, 218, 228 (hours of service), 229, 232, 236 (sign…
- E100 — 5. Transparent derivations (checkable arithmetic only) — NARN carries 302,774 arcs (E080). At an assumed mean of 1–10 track-model elements per arc after splitting at switches and signals, a track-level gr…
- E101 — 5. Transparent derivations (checkable arithmetic only) — The US alone has 198,508 OSM switch nodes (E083) against 242,073 FRA crossings (E081). Switch-level topology at continental scale is therefore O(10…
- E102 — 5. Transparent derivations (checkable arithmetic only) — At 10–23 µs per asupersync spawn+join (E042), 10⁷ train-movement events per simulated day as tasks would cost 100–230 s per simulated day in spawn…
