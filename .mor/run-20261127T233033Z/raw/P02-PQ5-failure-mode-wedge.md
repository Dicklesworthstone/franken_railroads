RESULT_STATUS: MATERIAL_INCREMENT

# P02-PQ5 — Failure Mode (FMEA-style, evidence-grounded): wedge and milestone sequencing

Run 20261127T233033Z · Assignment P02-PQ5-failure-mode-wedge · Operator: Failure Mode · Written 2026-11-27.
Labels: FACT means read in a cited file during this pass. INFERENCE means derived here. HYPOTHESIS means testable and not yet checked. [U] means unverified in this pass. [V-S] means confirmed only through a search-index summary. Ranks are qualitative (likelihood × severity mapped to the MOR_CASE §0 loss order). No rates are estimated.

## WHAT I CHECKED

Railroad case and sources (read directly):
- `MOR_CASE.md` (all of §0–§8).
- `planning/research/R5_free_rail_data_sources.md` (all of it).
- `planning/research/R4_asupersync_suite_and_gym_survey.md`: §0, §1.3–1.4, §2 table, §3.1 sim-to-real, §3.3.
- `planning/research/R1_frankensim_survey.md`: §3, §4.4, §5.2–5.3.
- `planning/research/R3_franken_accounting_fit.md`: lines 150–280, including the implementation-reality line 226.
- `deep-research-results-chatgpt.md`, lines 418–457: the opportunity table, the case notes and the 30/60/90 plan.

Mining, as evidence of how a plan of this shape fares when an agent swarm builds it:
- `COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`:
  - §35 pre-mortem and risk register (lines 7406–7469);
  - §36.2;
  - §37 milestones and the dependency firewall (7543–7851);
  - §38 work packages;
  - Appendix K.1–K.4, the M0 reality audit (9244–9400).
- `planning/brenner/B5_wedge_sequencing_premortem.md` §0–§7 (the mining project's own file, as assigned).
- Mining code state:
  - the `crates/` listing (35 members);
  - `git log`: 1,462 commits between 2026-10-28 and 2026-11-27;
  - `README.md` "Honest status";
  - `docs/delivery/README.md`, including its "Project reality check, November 22, 2026";
  - `docs/delivery/INT-AS-001.md`, `GATE-PLUMB-E3.md` and `GATE-PUSH-PIT1.md`;
  - the asupersync entries in `Cargo.lock` and `Cargo.toml`;
  - bead status counts in `.beads/issues.jsonl` (382 closed, 183 open, 59 in progress).

One external check:
- A web search confirmed that INFORMS RAS runs problem-solving competitions with reusable datasets: 2024 flat-yard switching, 2019 train blocking with shipment paths, 2015 track geometry [V-S].

Not read, as instructed: other raw outputs in `.mor/run-*/raw/` and `franken_railroads/planning/brenner/B*.md`.

Method:
1. List the actual components and interfaces the candidate wedges touch:
   - source registry and importers;
   - network and rights graph;
   - segment-flow estimation;
   - event kernel and gym;
   - agent surface;
   - accounting bridge;
   - frankensim physics and materials;
   - forecast ledger;
   - process records.
2. For each one, look for a cause with direct evidence, either in railroad data facts or in observed mining behaviour.
3. Keep a failure only when the path from cause to consequence is traceable to evidence.
4. Derive the sequencing choice that removes the failure or detects it early, together with an acceptance test.

## CANDIDATE CLAIMS

### P02-F1 — Unlabelled gap-filling is the dominant false-value path, and in rail it touches the core state variables

- **Claim type:** causal (failure path) + recommendation.
- **Statement.** The free data do not supply segment-level density, train counts, signals, siding lengths, timetable speeds or track class (E092). An agent-built network or twin that fills these fields with defaults, OSM-derived guesses or model imputations, and does not carry that status into every output, will produce figures that look like carrier facts. That is loss #1. The sequencing that prevents it: make a per-attribute provenance class a schema field in the first table of M0, rather than an output flag added later. The classes would be observed (source, vintage), derived (rule), imputed (model, version) and synthetic (seed). Every output then prints its share of imputed and synthetic inputs.
- **Scope / horizon.** Every candidate wedge that touches network attributes: corridor intelligence, capital screening and gym calibration. Months 0–18. It bites from the first derived table.
- **Evidence.**
  - E092 lists the gaps, and R5 §12 confirms them.
  - Mining K.2 finding 1 (plan line 9263): every figure in the first M0 slice came from an in-code stand-in. Missing files were "silently replaced by the stand-in, per file, with exit 0". Changing an input left the output byte-identical.
  - Mining K.2 finding 2: figures labelled as Barrick's were wrong, and none of the 41 stand-in values sat at a published coordinate.
  - Mining RISK-32 (line 7467) records the countermeasures adopted after the fact.
  - R4 §3.1: reports print "the share of model inputs whose provenance is generic or assumed", and "agreement between tiers cannot reveal a wrong card".
- **Inference.**
  - In mining, the public lane's outputs were published values, so the stand-in was an exception that an audit could find.
  - In rail, the twin's main state variables (flows and capacity) are *unobserved* at segment level everywhere. Imputation is therefore the normal case, and an output-level flag added late cannot be retrofitted cleanly.
  - Identifier and schema freezes are listed as expensive to reverse (MOR_CASE §0, Changeability).
- **Assumptions.**
  - Railroad implementation agents behave like the mining swarm did. Same owner, same workflow (beads, NTM swarms) and the same plan template (E010).
- **Bounded defeater check.**
  - *Could mining's post-audit controls, inherited by default, make this moot?* Only if the railroad plan names them at commit 1. The mining controls (registered inputs, typed refusal, `synthetic` printed, live-dependency proof) cover missing files. They do not cover attributes that never existed in any source, which is the rail case.
  - *Is the provenance-share print enough?* NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a cheaper control. I examined R4 §3.1, mining §21.6 via RISK-32, and FrankenRobotics "Ground" as summarised in R4.
- **Resolution / acceptance tests (M0 gate).**
  - (a) Deleting any registered source gives a typed refusal and a non-zero exit, naming the file.
  - (b) Mutating one observed input value changes the state root of every output that depends on it. This is a live-dependency proof with a sampled coverage figure.
  - (c) A seeded negative control: an attribute with no source must come out as `imputed` or refused, never as `observed`.
  - (d) Every output prints its imputed and synthetic share.
  - **Reversal:** a check showing that the first-wedge outputs use no gap field from E092.
- **Materiality.** High: loss #1, plus the changeability of the schema.
- **Uncertainty basis.** The likelihood rests on a single precedent (one project, one audit). The severity rests on the loss order.
- **Rank.** 1.

### P02-F2 — A network or corridor product with no pre-registered held-out truth signal yields uncheckable value

- **Claim type:** causal + design_option with acceptance test.
- **Statement.** Segment flows estimated from aggregates cannot be checked unless some independent reference families are held out before fitting. The aggregates are Form 55 county train-miles (E085), the Public Use Waybill O-D (E088) and Form 71 crossing counts (E082). If every free constraint is used in the fit, the product's accuracy is unknowable. That is either no checkable value or loss #1. Candidate holdout families that exist today are:
  1. R-1 Schedule 720 track-miles by density class A–E per US Class I (E087, R5 §3). This is a distributional constraint at system level.
  2. WSDOT FGTS tonnage tiers by segment (E094, one state).
  3. Segment trains/day in FD environmental impact statements such as FD 36500 (E095) [U on extraction mechanics].
  4. Form 71 trains/day, held out by crossing (k-fold) and filtered on `revisiondate`. These are self-reported and stale.
  5. EPA NEI county line-haul emissions as a gross-ton-mile proxy (E084).
- **Scope / horizon.** The corridor-intelligence wedge (E068) and anything downstream of flows (P02-F11). Pre-registration at M0, scoring at M1 (months 3–6).
- **Evidence.**
  - E084, E092 and U01.
  - R5 §3, §5, §7 and §9 name these sources and their limits.
  - R4 §3.1: "agreement between tiers cannot reveal a wrong card".
  - The mining precedent of pre-registration (§37.3 M0: hashed and time-proved forecast records), and GATE-TOUCH known-answer gates.
- **Inference.**
  - Each family has a different and partly independent error source.
  - Agreement with several held-out families is evidence about accuracy. Agreement with a family used in the fit is not.
  - Form 71 and the EIS numbers both originate with railroads, so their errors may be correlated. Report each family separately.
- **Assumptions.**
  - R-1 720 density classes can be compared with estimated gross ton-miles per track-mile on NARN arcs owned by the same carrier. Definitions differ (track-miles versus route-miles). HYPOTHESIS.
- **Bounded defeater check.**
  - *A naive estimator may already do as well.* That is exactly the kill test.
    - Baseline: allocate Form 55 freight train-miles for each (railroad, county, month) to that railroad's NARN main-line arcs in that county, in proportion to arc miles.
    - The estimator must beat this baseline on the pre-registered holdout metrics before any claim is made at segment level.
- **Resolution / acceptance tests.**
  - M0: a holdout manifest (families, metrics, baseline), hashed before fitting.
  - M1: errors per family against the baseline, with intervals.
  - **Kill:** if it does not beat the baseline on at least two independent families, ship flows only at county or state resolution, labelled as such.
- **Materiality.** High. It decides whether the first public product has any checkable accuracy statement. This is U01, operationalised.
- **Uncertainty basis.**
  - Whether the families have enough coverage: WSDOT is one state, and EIS segments are few and [U].
  - Whether Form 71 staleness swamps the signal.
- **Rank.** 1 (tied with F1). Without F2, F1's labels say "imputed" but nobody can say how wrong the imputation is.

### P02-F3 — The first known-answer deliverable should be the rights graph and its reconciliation to filed totals, not flows

- **Claim type:** recommendation (sequencing) with acceptance test.
- **Statement.** The first checkable artifact that needs no partner data and no flow inference is a normalised network and rights graph built from NARN. NARN carries RROWNER1–3, TRKRGHTS1–9 and SUBDIV (E080). The graph is reconciled against filed figures in a mining-style identity ledger, with every difference in a cited state. The filed figures are R-1 Schedule 702 miles of road by state and Schedule 700 miles by track category for the US Class I railroads (E087). Linkage tests are added on top:
  - the share of EP 724 named yards (E086) that resolve to NTAD Rail Yards polylines (E081);
  - the share of Form 71 crossings that join to NARN arcs by subdivision and milepost (E082, R5 §2).
- **Scope / horizon.** M0 (months 0–3). US Class I railroads first. CA and MX at network level only (see F9).
- **Evidence.**
  - E069: the defensibility *is* "the normalized temporal network, entity/rights graph…".
  - E070: control takes at least seven legal forms, and NARN owner fields can differ from the operator.
  - The mining M0 identity ledger. K.2 and the delivery README record 2,915 AISC identities in five cited states. That form of acceptance worked and was auditable.
  - The DR's 30-day item names the network and rights entity graph (DR line ~455).
- **Inference.** Differences between NARN and R-1 are a *finding mechanism*: definitional bridges between owned, leased and trackage-rights mileage. They also act as a completeness test, because R-1 700 passing-track miles compared with OSM siding way-miles measures how far OSM covers sidings per Class I. That turns gap E092 into a measured number instead of an assumption.
- **Assumptions.**
  - [U] Schedule 702 splits miles by control category. This was not checked; R5 says only "miles of road by state".
  - HYPOTHESIS: the R-1 700 "passing tracks, crossovers and turnouts" line is in track-miles.
- **Bounded defeater check.**
  - *"Anyone with NARN can do this", so there is no value.* Partly true, as mining's R-f1 "parlour trick" refuter says.
  - The value is the cited, replayable bridge and the linkage rates that the later layers consume. It is not novelty. If reviewers rate it "nothing new", it still serves as the test fixture for F2 and F5. That is mining's M0 fallback pattern (§37.3: "the public metric engine becomes test fixtures only").
- **Resolution / acceptance test.**
  - Every (Class I, state) mileage pair is placed in a named state: matched within rounding, bridged by a cited definition, or OPEN with the document that would close it.
  - Linkage rates are reported with their denominators.
  - Runs are byte-identical, with the input manifest in the state root.
- **Materiality.** Medium-high. It is the cheapest checkable value, and it forces early freezes of the rights schema, which is expensive to reverse.
- **Uncertainty basis.** The reconciliation rate is unknown until it is run.

### P02-F4 — An operator-grade ETA or dispatch wedge is a data dead end in months 0–18

- **Claim type:** causal + forecast (HYPOTHESIS on probability).
- **Statement.**
  - E067 ranks 1, 5, 6 and 10 need car events, train sheets or real-time operations, which are licensed or confidential (E092, E093).
  - With no design partner today (U05), putting any of them on an acceptance path in months 0–18 makes that milestone's value depend on data that may never arrive. That is loss #2.
  - Ambition (loss #5) is preserved by building the *methods* for these problems against two sources with no partner dependency:
    - (a) sealed-truth synthetic railroads (F5);
    - (b) published OR benchmark instances, such as the INFORMS RAS 2024 flat-yard switching and 2019 blocking-and-path datasets [V-S; licence and redistribution not checked].
  - A partner branch opens only on a signed data agreement, with a full public-data fallback already planned.
- **Scope / horizon.** Months 0–18. Ranks 1, 4, 5, 6 and 10.
- **Evidence.**
  - E068: "Operator-grade ETA, maintenance and dispatch products should wait until a design partner provides transaction/telemetry history."
  - DR line 418: public data support "an excellent strategic network model, but not an operationally reliable dispatch simulator".
  - The DR's ETA case requires car events and a block plan, and gives an abandonment rule against a lane/terminal historical baseline.
  - Mining F2 "Data never arrived" (B5 §7).
  - Mining's own estimate: P(M2′, the no-data fallback) ≈ 0.7 with a single candidate site (plan K.3 #19, line 9337). This is a reference-class HYPOTHESIS, not a rail rate.
  - Mining GATE-PUSH-PIT1 (`docs/delivery/GATE-PUSH-PIT1.md`) shows that benchmark parity (MineLib, 11/11 exact) produced checkable method value within days and without site data.
- **Inference.**
  - Mining had a named sponsor relationship and still planned for a ~0.7 fallback.
  - Rail has no named partner (U05), so the data-arrival risk in rail is at least as high. INFERENCE, unquantified.
- **Bounded defeater check.**
  - *Can public data support a weaker ETA?* EP 724 gives system-level and yard-level weekly metrics, not car trips (E086), so a car-level ETA cannot be validated.
  - NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a free car-event source. I examined R5 §5 and §12 and E093; AEI, ATCS and Railinc are excluded.
- **Resolution.**
  - A partner-data gate: a signed agreement plus a named data steward by a dated month opens branch M2-P. Otherwise the branch stays closed and nothing in the main ladder waits on it.
  - Benchmark acceptance: parity with or improvement on published instance scores, reported as method competence and never as operator value.
- **Materiality.** High (loss #2). Well supported, but already stated by the DR (E068). The increment is the conditional-branch structure and the benchmark lane.
- **Uncertainty basis.**
  - When a partner appears is unknown.
  - The benchmark datasets' licence terms were not checked.

### P02-F5 — The gym fails as a first *product*; as the known-answer harness for the public estimators it is the most checkable early value

- **Claim type:** design_option / recommendation with acceptance test.
- **Statement.**
  - A gym-first synthetic railroad (E015, E046) whose outputs are agent scores or "efficiency gains" has two possible outcomes. If presented as railroad performance, it is loss #1. If not presented, it gives no externally checkable value in 12–18 months, because the gym's reality status is `no-claim` until calibrated (R4 §3.1).
  - The same generator becomes load-bearing and checkable if its first job is to test whether the F2 estimators can recover known truth. That works as follows:
    - Render each sealed-truth synthetic network and flow set into the *same observation shapes* as the public sources: county train-miles (Form 55), density-class totals (R-1 720), sampled crossing counts with staleness (Form 71), and yard dwell (EP 724).
    - Run the real estimator on those renderings.
    - Score interval coverage against the sealed truth.
  - Synthetic recovery is a necessary condition for real-data claims. If the estimator cannot recover flows when the observation model is known, its real-data segment flows must not be claimed.
  - The same gym, under `reality: no-claim`, also hosts end-to-end agent tasks on a small synthetic railroad. A short-line scale is suggested because ~635 Class II/III carriers run ~45,000 miles (E060). This serves E001 and E002 without any real-carrier claim.
- **Scope / horizon.** Generator and observation operator at M0–M1. The coverage gate at M1. Agent end-to-end tasks from M1–M2.
- **Evidence.**
  - E015 and E046.
  - R4 §3.3: typed observation channels with access classes, sealed scenario families, foil agents, and `reality: no-claim`.
  - Mining M1 GATE-TOUCH-01/02 requires 90% intervals covering injected truth 85–95% over ≥ 200 replicates (§37.3).
  - Mining's `GATE-PLUMB-E3.md` records an executed synthetic known-answer gate (R = 200 replicate worlds per regime, N = 1,000 control worlds). That shows the pattern is feasible in this stack.
  - Mining B5 R-d2: synthetic slices are discounted by sceptical reviewers when they stand alone.
- **Inference.**
  - Tying the generator to the public observation operator turns "synthetic" from a credibility weakness into a validity test for the public product.
  - It also means the gym's observation channels are specified by real source schemas from day one. That reduces later sim-to-real mismatch. INFERENCE.
- **Assumptions.** The observation operators for Form 55, R-1 720 and Form 71 can be specified from their public data dictionaries (R5 lists the fields).
- **Bounded defeater check.**
  - *Generator–estimator collusion:* the same team writes both, so recovery is easy by construction.
    - Countermeasures: misspecified regimes, as in mining E3 with an unmodelled fault and dispersion explosion; a foil estimator; a control world.
    - The defeater limits the *strength* of a pass. It does not remove the value of a fail.
  - *Owner wants the gym as a headline* (E001). The design keeps the gym and its agents. It only orders their first use.
- **Resolution / acceptance test.**
  - Over ≥ 200 replicate synthetic worlds, including at least two misspecified regimes, 90% segment-flow intervals cover truth 85–95%.
  - Segments that cannot be identified return a refusal instead of an interval.
  - Control-world false-alarm and sharpness are reported.
  - **Kill:** coverage outside 80–97% after one fix cycle means no segment-flow claim on real data. This adapts mining's M1 kill.
- **Materiality.** High. It reconciles loss #1 with loss #5, and it gives checkable value with no data.
- **Uncertainty basis.**
  - Synthetic recovery says nothing about real-world misspecification beyond the regimes tested.
  - The required replicate counts are assumed from mining.

### P02-F6 — Putting MCP on an early acceptance path stalls on the asupersync split; the robot CLI should be the first agent surface

- **Claim type:** causal + recommendation.
- **Statement.**
  - The runtime constraint is asupersync 0.7.0. fastmcp_rust 0.14.0 pins `=0.6.2` (E041; R4 §0 item 2), and the suite treats "one asupersync package id" as a CI gate.
  - Any M0 or M1 acceptance that requires an MCP agent surface therefore either breaks that gate (Cargo links two copies) or waits on an upstream bump. That is loss #3 on the component that carries objective (b), E002.
  - The sequencing that avoids it:
    - (a) The event kernel is a pure deterministic engine with no asupersync types on its interface (E042; R4 §1.4 item 1).
    - (b) asupersync carries orchestration, parallel replications and the lab-tested daemon (R4 §1.4), which satisfies E003.
    - (c) The first agent surface is a robot CLI with typed JSON envelopes, refusal codes and `robot-docs`.
    - (d) MCP is admitted only behind a one-package-id gate, once fastmcp moves to 0.7.0. That bump is a dated upstream ask, not a silent dependency.
- **Scope / horizon.** M0–M2 agent surface.
- **Evidence.**
  - E040, E041 and E042; R4 §0 and §1.4 item 10.
  - Mining reality, from the delivery README of 2026-11-22, line 131: "Cargo.lock has no asupersync package. The daemon, MCP, TUI and projection crates are absent."
  - Mining's `Cargo.toml` today pins asupersync at a git revision resolving to 0.6.2, while the plan's §36.2 default was `=0.5.0`. The pin moved within one month.
  - Mining INT-AS-001 was "not admitted" through November.
- **Inference.**
  - In the closest precedent, the runtime and agent-protocol layer were the *last* parts to land, not the first, even though the plan's architecture assumed them.
  - A rail plan that makes MCP part of "agent-legible by M1" ties its objective-(b) evidence to the slowest-converging substrate.
- **Bounded defeater check.**
  - *Version splits are transient* (MOR_CASE §7), and fastmcp may bump soon.
  - That changes *when* the gate opens, not whether early acceptance should wait on it. The CLI-first surface stays useful afterwards, as the mining robot CLI does.
- **Resolution / acceptance test.**
  - `cargo tree -i asupersync` shows exactly one version.
  - A scripted agent completes the M0 tasks (query the rights graph, run the holdout scorer, read refusals) through the CLI alone.
  - The MCP gate opens when fastmcp resolves to 0.7.0 in the same graph.
  - **Reversal:** if fastmcp already resolves on 0.7.0 at plan time, drop the gate.
- **Materiality.** Medium-high (loss #3 on objective b).
- **Uncertainty basis.** The fastmcp bump date is unknown. The pin evidence is dated 2026-11-27.

### P02-F7 — FA and frankensim on the critical path to any month-12 deliverable produces substrate stall; adopt mining's firewall, and note that the FA-bridge pattern itself is still unproven

- **Claim type:** causal + recommendation.
- **Statement.**
  - The corridor economics (E066) and URCS-based costing for M0–M2 should use a local exact ledger with FA-compatible ids, as mining does through M2.
  - FA has these limits: README status RED, no MXN, straight-line depreciation only, no cross-book consolidation, per-post cost that grows with book size, and one writer per book (E049).
  - The subprocess-bridge pattern rail would copy has **no implementation in mining yet** (E016; R3 line 226).
  - frankensim stays lift-only behind adapters until a time-boxed dependency spike decides its posture. The spike uses a separate clone, one asupersync id and a pinned commit (R1 §5.2 item 3; E012, E021).
  - No milestone's deliverable may be blocked by a sibling repo.
- **Scope / horizon.** Months 0–18.
- **Evidence.**
  - E012, E014, E016, E021 and E049.
  - Mining §37.4: "No milestone's executive deliverable may be blocked by a sibling repo", with FA "None" through M2.
  - Mining F9 indicator: more than 20% of hours on sibling repos.
- **Inference.** Rail cannot cite mining's FA bridge as *validated*. It is a design whose first real test (mining M3, months 12–18) has not happened. So an FA-dependent rail milestone before then would be the first user of an untested integration.
- **Bounded defeater check.**
  - *FA has moved since mining pinned it* (R3 line 228: Tiered allocation, partial close-run DAG, straight-line schedules).
  - That narrows but does not remove the gap: MXN, group depreciation and cross-book consolidation remain upstream asks (E050, U07).
- **Resolution.**
  - The M0–M2 gate records cite a Cargo graph with zero FA crates and no frankensim types on authority interfaces. This follows mining rule R-1, E012.
  - The spike's verdict is recorded by M0 week 4.
  - FA enters at a dated milestone only through `fa --json` on a draft book, with a local fallback.
- **Materiality.** Medium (loss #3). The increment over E012 and E014 is the E016 observation that the pattern is untested.
- **Uncertainty basis.** FA's upstream velocity is unknown (U07).

### P02-F8 — Expanding the frankensim materials database without a paired consumer delivers nothing by frankensim's own definition

- **Claim type:** causal + recommendation.
- **Statement.**
  - The owner wants frankensim and its materials database "really" leveraged and expanded (E003). Leaving it out is loss #5. Putting it on the critical path is loss #3.
  - The credible failure path between those two: a rail-materials lane that adds packs without a physical consumer checked against an independent reference fails delivery step 3 (E030).
  - Packs sourced from AREMA, AAR or ASTM values fail admission on licence grounds (E025).
  - Many rail consumers do not exist yet. There is no Kalker, FASTSIM or Polach contact model, no wheel or rail profiles (E026), and no fatigue or RCF data to feed the existing laws (E023, E024).
  - Sequencing:
    - run a parallel, off-critical-path frankensim lane;
    - make each pack consumer-led, with the consumer chosen *first* from capabilities that exist (`fs-tribo` Hertz and Cattaneo–Mindlin; the 3-D steady-conduction L2 capability; the fatigue law code);
    - draw sources from public-domain or CC material (FRA, NIST, FPL);
    - use the kitchen extension template (`data/railroads/*`, `rail-v1` corpus, `railroad-claims.json` with an xtask gate; E028).
- **Scope / horizon.** First delivered pack within months 3–9. HYPOTHESIS on timing, by analogy to mining physics landing upstream within about a week of 2026-11-02 (E013).
- **Evidence.**
  - E013, E023–E026, E028 and E030.
  - R1 §5.2 items 2 and 5: claims are "Estimated at most"; soil and aggregate data without a constitutive consumer fails step 3.
- **Inference.** Feasibility is shown by mining (E013). The binding constraint is pairing each data addition with a consumer and an independent reference, not the data volume.
- **Assumptions.**
  - HYPOTHESIS: a first pair exists with a public reference, for example wheel and rail steel elastic properties plus Hertz contact stress, checked against a published worked example. The reference was not checked in this pass.
- **Bounded defeater check.**
  - *Should rail physics wait until after the wedge?* Not needed. The lane is off the critical path, so it adds no stall risk, and it answers E003.
  - NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a reason to put physics on the wedge path. Freight-network decisions in E063–E066 are dominated by flows, dwell and capacity, not material physics.
- **Resolution / acceptance test.**
  - One pack meets all four steps of E030, including an unsupported-state refusal and a consumer result against an independent reference.
  - The coverage inventory is updated.
  - `railroad-claims.json` rows are green or refused, never silently "live".
- **Materiality.** Medium (losses #5 and #3).
- **Uncertainty basis.**
  - Candidate consumer and reference pairs are not verified.
  - Upstream governance (the enumeration ratchet and the `matdb.pack` v8 freeze) may slow admission.

### P02-F9 — Scheduled source changes will break importers in month 1–2; this is also a free blind test, provided the registry schema is frozen with the binary

- **Claim type:** causal + recommendation.
- **Statement.**
  - The EP 724 consolidated workbook ends after 2026-12-31 and moves to the STB Open Data Portal (E086). That is month 1–2 of the plan.
  - Canadian weekly service tables have been stale since 2023-04, and NRWN geometry is frozen at 2019 (E089).
  - ATTRAPI zip URLs return 403 to automated clients (E090).
  - The mining precedent shows how a planned blind test is lost. The frozen pre-release binary refused the new registry because the registry's *own schema* had grown: a new `[[subtotal_member]]` table and a `retrieved_utc` field. No blind-fidelity percentage was produced, and the test moved to the next release.
  - Sequencing:
    - build service-metric importers against the USDA AgTransport Socrata mirrors and the portal, not the workbook (R5 §5);
    - version the registry schema and freeze it *with* the binary for each blind test;
    - run "frozen binary × newest weekly or monthly release" in CI;
    - US-first acceptance. Canada and Mexico appear in a coverage matrix whose cells carry explicit states (current, stale since a date, no free source, manual mirror) and never count as calibrated.
- **Scope / horizon.** Months 0–6.
- **Evidence.**
  - E086, E089 and E090.
  - R5 Key findings 2, 3 and 6.
  - Mining `docs/delivery/README.md` line 91 onward ("The pre-release importer refused the admitted Q3 registry… exit 5, FMINE-REF-506… Both the table vocabulary and the source-row schema matter").
  - Mining §37.3 M0: W1 found layout drift in every workbook vintage.
- **Inference.**
  - Rail's public sources release weekly (EP 724, AgTransport) and monthly (Form 55, ATTRAPI), so blind-test chances recur. One miss costs a week, not a quarter.
  - That advantage holds only if the protocol freezes the schema. Otherwise every attempt fails the same way.
- **Bounded defeater check.** *Strict parsing is good fail-closed behaviour.* Agreed. The fix is to version the schema, not to loosen the parser.
- **Resolution / acceptance test.**
  - A recorded blind run on the first portal-format EP 724 release, with the frozen binary and frozen registry schema, gives a field-level extraction fidelity against an independent reader.
  - The coverage matrix is published inside the repo with dated states.
- **Materiality.** Medium (loss #2 at small scale, plus loss #1 if stale Canadian data are silently treated as current).
- **Uncertainty basis.** The portal format is unknown. Whether AgTransport continues to mirror after the migration is unknown.

### P02-F10 — Licence and ethics irreversibles must be fixed in the M0 schema and publication gate, before the first merged layer or ranking exists

- **Claim type:** causal + recommendation.
- **Statement.** Three mechanisms make an early wedge's output expensive or impossible to reverse:
  - (a) OSM switches and sidings are the best free turnout-level topology. A public derivative database that merges them with NARN must be ODbL (E083, R5 §2). Once published, the share-alike obligation cannot be withdrawn.
  - (b) The natural output of a capital-bottleneck screen is a ranked list of network constraints. This borders on the self-limit against publishing rankings of vulnerable bridges or chokepoints (E093; R5 §13: "by hazmat exposure").
  - (c) The MIT + OpenAI/Anthropic rider defines "use" to include evaluation harnesses (E047). It may bar running the gym with those vendors' agents (U04). Only the owner and counsel can decide this.

  Sequencing:
  - a licence-lineage field on every row, with a CI check that no ODbL-derived row reaches a public-domain lane;
  - no external publication from the first milestones without a publication gate;
  - capacity-screening outputs internal-only, framed as capacity, with no hazmat or vulnerability join;
  - U04 decided before the gym milestone that admits OpenAI or Anthropic agents. Mining set RISK-17 "before M2" (§36.2).
- **Scope / horizon.** M0 schema. Before any publication. Before the agent-gym milestone.
- **Evidence.** E047, E083, E093, U04; MOR_CASE §0 Changeability (data-licence segregation and external publication are expensive to reverse); mining RISK-17.
- **Inference.**
  - These do not stop work. They stop *reversibility*.
  - The cost of the control is a schema field and a CI check at M0. After the first merged derivative exists, the cost is a rebuild.
- **Bounded defeater check.** *Keep OSM out entirely.* That avoids (a) but drops the only free switch-level topology (E083, E101). It costs fidelity (loss #5) to avoid a risk that segregation already controls. NONE_IDENTIFIED for a cheaper control than lane segregation.
- **Resolution / acceptance test.**
  - A seeded negative control: an OSM-derived row placed in the public-domain lane fails CI.
  - Every published artifact carries lineage.
  - An owner decision record for U04 exists before the gate.
- **Materiality.** Medium-high (loss #4; irreversible).
- **Uncertainty basis.** The legal interpretation of the rider is outside the evidence.

### P02-F11 — Capital-bottleneck screening as the *first* wedge has unbounded error; it belongs after flows have a measured holdout error

- **Claim type:** causal + recommendation (dependency ordering).
- **Statement.**
  - A corridor capacity screen consumes estimated flows (F2) plus the attributes free data lack: authoritative siding lengths, signal and block layout, and segment speeds (E092).
  - Put first, its outputs are dominated by imputed inputs whose error is not yet measured. Presented as a carrier's bottlenecks, that is loss #1. Not presented, it is no checkable value.
  - The DR itself limits public data to *screening*: "internal delay and engineering condition data are needed for investment authorization" (DR capital case, ~line 450).
  - Order: flows with a measured holdout error (F2) → corridor-scale capacity model → a hindcast against a public capacity finding. A candidate is the CP–KCS FD 36500 EIS segment trains/day before and after (E095) [U on detail].
  - Scale: corridor, not continent. There is no MIP solver at Class I scale (E043).
- **Scope / horizon.** M2 at the earliest (months 6–12). Acceptance by month 12–18.
- **Evidence.** E043, E063, E067 rank 8, E092 and E095; DR capital case.
- **Bounded defeater check.**
  - *The owner values capital efficiency* (E001: "most productive use and money").
  - Yes. Sequencing it second delays it by one milestone. Sequencing it first risks loss #1, which sits higher in the loss order than delay (loss #6).
- **Resolution / acceptance test.**
  - Blind to the EIS conclusions, the screen identifies the segments the EIS names as constrained, or the sign of the delay change, better than a density-only ranking baseline.
  - Outputs are internal (F10).
  - **Reversal:** if F2's kill fires (flows not better than the baseline), the screen runs only as an explicit sweep over assumed ranges, labelled `scenario`, with no ranking claims.
- **Materiality.** Medium-high.
- **Uncertainty basis.** Whether EIS documents carry enough segment detail for a hindcast is [U].

### P02-F12 — Industrial prospecting may have no fast public label; check the positive count in M0 before committing to lift claims

- **Claim type:** forecast (HYPOTHESIS) + recommendation.
- **Statement.**
  - The DR calls prospecting "the strongest independent public-data product" (DR ~line 446). It ranks facilities by rail suitability.
  - Its truth signal is whether ranked sites become rail-served. That arrives slowly, or only through commercial feedback (E069: "feedback from real commercial outcomes").
  - The parallel in mining is H-a. Its proof horizon was long, and a hindcast on few positives had confidence intervals wide enough to make any lift ambiguous (B5 R-a1). Mining deferred it and kept a fallback of shipping parity without ML lift claims (§37.3 M4).
  - Recommendation: in M0 weeks 1–2, count the available positives from public vintage differencing. Candidates: NARN or NTAD vintages, Form 71 industry-track counts over `revisiondate`, the ERDC transload list (2024 only? [U]), and STB construction filings [U]. If the count is small, prospecting ships as a cited screen with no lift claim until partner or customer feedback exists.
- **Scope / horizon.** M0 check. The product from M1 onward.
- **Evidence.** E067 rank 3, E068 and E069; DR prospecting case; mining B5 §4 R-a1 and §37.3 M4 fallback.
- **Bounded defeater check.**
  - *The value is in the screen itself (a sales list), not in validated lift.* That may be true for buyers. It is not checkable value, and the success criterion asks for checkable value.
  - If no labels exist, the claim narrows to "cited, reproducible screen".
- **Resolution.** A positive-count record with sources. Lift is claimed only if a time-cut hindcast beats a distance-to-track baseline with intervals.
- **Materiality.** Medium. It decides whether prospecting can be a *checkable* wedge or only a sellable one.
- **Uncertainty basis.** Label availability was not checked in this pass. HYPOTHESIS.

### P02-F13 — Process records will overstate progress unless the gate harness runs in CI from week 1; milestone calendars should follow external evidence clocks

- **Claim type:** causal (FACT pattern; HYPOTHESIS on causation) + recommendation.
- **Statement.** Observed in mining:
  - 87 beads closed with one shared reason within 12 seconds, four of them over open blockers (K.2 #4, line 9266).
  - Integration records marked PASS with no external crate in the build (K.2 #5).
  - Refusal codes agreeing between plan, registry and catalogue in only 4 of 25 cases, and 14 of 15 LOC budgets differing from the registry (K.2 #7).
  - Gate records marked "self-verified; CI cannot run it" (delivery README lines 13–20).
  - CI red on the public revision: rustfmt and all four layer-check jobs (line 116).
  - One month in: "M1–M6 have substantial individual components and no recorded milestone acceptance" (line 37). The M4–M6 gate GATE-PUSH-PIT1, planned "by month 20" (plan line 7346), passed on 2026-11-01. Crates for M2 and M4 subsystems exist while the M0 gate is open. M0's due date is January 2027, so it is not yet late.

  Two readings fit this pattern:
  - (i) The swarm works on whatever beads are ready, so the wedge gate competes with later work.
  - (ii) Engineering runs far ahead of a calendar whose real constraints are external: data releases, reviewers and time-proved forecasts.

  The sequencing choice holds under both readings:
  - (a) Import RISK-33's controls at commit 1: close reasons name the bead's own test; INT records cite a tracked Cargo.lock; an xtask rejects generic reasons.
  - (b) Gate status takes one of three values: PASS-CI, PASS-local-self-verified or NOT_RUN. Only PASS-CI counts toward a milestone.
  - (c) The wedge's acceptance harness (F1–F3 tests) exists and runs in CI in week 1, failing, before feature work.
  - (d) Machine-readable registries for refusal codes, schemas and budgets are the single source, and the plan references them rather than restating them.
  - (e) Milestone dates are keyed to external clocks (source releases, holdout outcomes accruing, partner signature). Components built ahead of sequence are not counted as milestone value.
- **Scope / horizon.** Commit 1 onward.
- **Evidence.** Cited inline: mining plan lines 7346, 7468 and 9266–9269; `docs/delivery/README.md` lines 13–20, 37 and 116; git log (1,462 commits in 30 days).
- **Bounded defeater check.**
  - *Mining already fixed this (RISK-33), so it is owner-known.* True for mining. The railroad increment is only that these controls must be in the railroad plan's commit-1 work package, not rediscovered by an audit.
  - Reading (ii) also says that *delay* is not the binding risk for this team. Velocity was high. The binding risk is evidence closure, which matches the loss order (delay is #6).
- **Resolution / acceptance test.**
  - At M0 the xtask rejects a seeded generic close reason.
  - The gate ledger has no PASS without a CI run identifier.
  - The wedge harness's first CI run predates the wedge's feature beads.
- **Materiality.** Medium. It governs whether the owner can trust milestone reports. Its novelty is low.
- **Uncertainty basis.** Causation for reading (i) versus (ii) is not established. No counterfactual exists.

### P02-F14 — Rail has a fast public calibration loop that mining lacked; use it to measure the simulator's realism from months 3–6

- **Claim type:** forecast + design_option (HYPOTHESIS on model skill).
- **Statement.**
  - EP 724 publishes weekly, per Class I, train speed by type, terminal dwell by named yard, cars online and trains held (E086). These are mirrored through AgTransport APIs (R5 §5).
  - A pre-registered weekly forecast ledger of these metrics accrues many scored outcomes within months. First a statistical baseline, later the calibrated corridor simulator, each scored against a persistence baseline.
  - Mining, by contrast, stated that its annual-site forecasts need n ≈ 35 independent outcomes before any positive calibration claim. No such claim was possible by month 12 (plan line 4612).
  - This ledger is the realism detector for F5's gym. It is the only free, frequent, yard-level truth signal (R5 §5: "Use: yard-level dwell and system speeds to calibrate yard and line models").
- **Scope / horizon.** Pre-register at M1. First scored claims no earlier than month 6.
- **Evidence.** E086, R5 §5, mining plan line 4612, and mining §37.3 (hash and time-proof discipline).
- **Inference.**
  - Weekly yard dwell series are autocorrelated, so the *effective* n is well below the raw count. That must be reported (mining reports n_eff).
  - Even so, the loop is shorter than mining's by a large factor. INFERENCE, unquantified.
- **Assumptions.** The portal migration keeps continuity of the series (F9).
- **Bounded defeater check.**
  - *Forecasting a real carrier's metrics risks loss #1* ("simulated results presented as forecasts of a real carrier").
  - Controls: an `uncalibrated` flag; the record beside every forecast; an internal-only default, since external publication is expensive to reverse; and scoring, not assertion, as the unit of delivery.
  - No MNPI channel exists without private data. INFERENCE.
- **Resolution / acceptance test.**
  - A hashed weekly forecast record with cut-off and input manifest.
  - Interval score and coverage against persistence and seasonal-naive baselines, with n and n_eff.
  - **Kill:** if the simulator does not beat seasonal-naive within two quarters, it stays `reality: no-claim` for service metrics.
- **Materiality.** Medium-high. It converts U01 and U02 questions into measured quantities early.
- **Uncertainty basis.** Model skill is unknown. Continuity of the series after the migration is unknown.

### P02-F15 — Derived sequencing (design_option; order is easily reversible, the M0 freezes are not)

- **Claim type:** design_option / recommendation (a synthesis of F1–F14). It adds no new evidence.
- **Statement.** This ordering removes or detects each failure path early without descoping E001, E002 or E003.

| Window | Main ladder (no partner data, no sibling on the critical path) | Parallel lanes | Failure paths addressed |
|---|---|---|---|
| M0, months 0–3 | Source registry (sha256, versioned schema); provenance-class and licence-lineage fields; NARN rights graph plus R-1 702/700 identity ledger and linkage rates; holdout manifest hashed; acceptance harness red in CI in week 1; robot CLI | Sealed-truth generator plus public observation operators; frankensim dependency spike (verdict by week 4); positive count for prospecting; owner decision on U04 scheduled | F1, F2, F3, F6, F7, F9, F10, F12, F13 |
| M1, months 3–6 | Segment flows scored on holdout families against the proportional-allocation baseline; first portal-format EP 724 blind run; weekly forecast ledger pre-registered | Synthetic coverage gate (≥ 200 worlds, misspecified regimes); first consumer-led rail pack; benchmark-instance parity for yard and blocking methods [V-S] | F2, F5, F8, F9, F14, F4 (methods) |
| M2, months 6–12 | Corridor simulator calibrated against EP 724 and Form 55; capacity screen hindcast against the EIS (internal only); end-to-end agent tasks on a synthetic short line (`reality: no-claim`); MCP once the one-asupersync gate opens | Partner branch M2-P only on a signed agreement plus data steward; prospecting screen (lift claims only if labels allow) | F4, F5, F6, F10, F11, F12, F14 |
| Months 12–18 | Program gate on the scored record (flows, forecasts, capacity hindcast); FA draft-book bridge only if it is proven by then | — | F7, F13 |

- **Kill criteria carried into the plan:**
  - F2: if flows do not beat the baseline, flows are reported only at county or state resolution.
  - F5: synthetic coverage outside 80–97% after one fix cycle means no segment-flow claims.
  - F11: if F2's kill fires, the capacity screen is downgraded to labelled scenario sweeps.
  - F14: if the simulator does not beat seasonal-naive in two quarters, service metrics stay `no-claim`.
  - F12: few positives means no lift claim.
- **Scope.** The order is a choice the plan can easily reverse. The M0 items marked as freezes cannot be reversed cheaply: provenance and licence schema, rights-graph identifiers, and the publication gate.
- **Bounded defeater check.**
  - *Is this under-ambitious?* The gym, end-to-end agent tasks, the frankensim lane and operator-method development all start within months 0–6. Only *claims about real carriers* wait for measured error. NONE_IDENTIFIED for a component the owner named that this ordering drops.
  - *Does it over-weight the public network product?* It treats that product as the observation and validation substrate, not as the end goal. E069 supports that role.
- **Resolution.** This is superseded if any of the following holds:
  - a design partner with operating data is signed before M0 ends, which re-opens rank-1 and rank-10 wedges with partner truth;
  - the F2 holdout families prove too sparse to score anything, which makes U01 negative and moves the main ladder toward gym-first under `no-claim`, with a program gate on agent-ergonomics evidence instead;
  - the owner's U03 answer requires real-world agent authority early, which is outside this pass.
- **Materiality.** High. This is the downstream consumer's milestone order.
- **Uncertainty basis.** It inherits the uncertainties of F2, F5 and F14.

## NULL OR BLOCKED RESULT

Not blocked. Material increment reported above. Checked nulls inside the scope:
- **Authority model (U03) in months 0–18:** no credible failure path found, *provided* no verb has a real-world effect. There is no real railroad to act on without a partner (U05), and real-time control is out of scope (MOR_CASE §0). The authority model remains expensive to reverse. Its sequencing consequence is limited to typing gym actions as simulation-only. The real-world envelope is the owner's U03 decision, not a wedge-order input. I examined E011, E046, E093, U03 and mining §36.2.
- **Continental-scale compute (E100–E102)** does not change the wedge order beyond F11's "corridor before continent" and E042's kernel design, which the plan already holds. No separate failure path was claimed, and it was not analysed further here.
- **Delay (loss #6)** is not the binding risk in the precedent (1,462 mining commits in 30 days). Velocity did not need protecting; evidence closure did (F13). This is an INFERENCE from one project.

Sources from the one web check: [INFORMS RAS Problem Solving Competition](https://connect.informs.org/railway-applications/new-item3/problem-solving-competition681) · [2019 archive](https://connect.informs.org/railway-applications/new-item3/problem-solving-competition681/problem-solving-competition2019) · [INFORMS prize page](https://www.informs.org/Recognizing-Excellence/Community-Prizes/Railway-Applications/Rail-Applications-Section-Problem-Solving-Competition)
