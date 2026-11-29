# B4 — Data acquisition, hidden-attribute inference and the calibration truth signal

Session `RS-20261127-franken-railroads` · Pass B4 · Mode `fresh-question`, tier T4 · Date 2026-11-27 · Independent Claude pane (subagent). Ledger: this file only.

**Inputs read.**
- `planning/brenner/BRIEF.md` (binding).
- `MOR_CASE.md` (all of it).
- `planning/research/R5_free_rail_data_sources.md` (all of it).
- `planning/research/R4_asupersync_suite_and_gym_survey.md` §3 (gym and sim-to-real, L355–390).
- Mining plan `~/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`:
  - §20 Touchstone (L3944–4110);
  - §33 Testpit and `fmine-gen` (L7160–7290);
  - §34.4 data-acquisition gates (L7365–7395).
- Mining `planning/brenner/B2_prospectivity_and_epistemics.md` (format; knowledge states; fs-evidence survey).
- `~/projects/frankensim/crates/fs-evidence/src/color.rs:209` (the `Color` enum).
- The BNSF 2025 R-1 workbook that the R5 survey left in the session scratchpad (`scratchpad/dl2/r1.xlsx`). I parsed it read-only with a stdlib script.

**Probes.** I ran 14 read-only probes of public APIs (§4.0). They were small, used a generic client string and sent no owner details. Scratch is in `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/B4/`. I touched no excluded source (E093).

**Labels.**

| Label | Meaning |
|---|---|
| FACT[E###] | From MOR_CASE. |
| FACT[file:line] | I read it in that file. |
| FACT[P#] | I measured it today with probe P# (§4.0). The query is recorded so it can be re-run. |
| FACT[U] | Background knowledge I did not verify today. Verify before normative use. |
| DESIGN | What the plan should build. |
| HYPOTHESIS | A testable claim. |
| TARGET | A number we aim for. It is not a measurement. |
| OPEN | Unresolved, with the cheapest resolving step. |

All values in galaxy-brain cards and worked examples are **illustrative** unless tagged FACT.

---

## 0. Verdict at a glance

| ID | Hypothesis | State | Role in the plan |
|---|---|---|---|
| H-001 | Free data calibrates a segment-level twin (trains/day, MGT) to about ±25% across the network | **Refuted as stated** | Survives only as one *regime* inside H-003: Class I main line, single carrier, with crossings. |
| H-002 | Free data supports only system-level calibration; anything finer waits for a design partner | **Refuted as stated** | Its partner-necessity half survives for car-level and dispatch products (H-008). |
| H-003 | *Third alternative.* "Calibrate the twin" is the wrong estimand. Free data identifies specific **functionals** on a resolution lattice, and resolution is an output of an identifiability analysis | **Confirmed-provisional** | The core of `frr-recon` ("Yard Check") and `frr-ident`. |
| H-004 | Sealed synthetic railroads alone are enough; calibration is unnecessary | **Superseded (level split)** | It answers the *training* level, not the *claims* level. It becomes "Test Track" (`frr-gen`), which validates the inference itself. |
| H-005 | Hidden attributes by discriminative ML transfer from labelled regions | **Refuted as object of record** | Survives as a cross-fitted covariate supplier. |
| H-006 | Hidden attributes by deterministic rules (regulatory implications, OSM tags taken as truth) | **Refuted as sole method** (EV-008, EV-017) | Survives as hard one-sided constraints inside H-007. |
| H-007 | *Third alternative.* One joint latent "engineering grammar" model with source-specific observation models, producing posterior ensembles of whole consistent configurations | **Confirmed-provisional** | The core of `frr-infra-infer` ("Fieldbook"). |
| H-008 | A design partner becomes necessary only for products whose decision functional is publicly unidentified. For network products, partner data buys validation more than calibration | **Active** | GATE-B4-PARTNER (§9.10). |

**Headlines for the plan.**

1. **The answer to the seed question is "yes, but for functionals, not for the field".** Free data supports decision-grade claims about:
   - county Class I gross ton-miles (2022 vintage);
   - density class (A–D) of Class I main-line segments;
   - crossing-point train counts;
   - system × month train-miles;
   - weekly dwell at about 70 named yards.

   It does **not** support:
   - per-operator flows on shared track (at least 19,233 Class I main-line miles, FACT[P11]);
   - directional splits;
   - signal block layout;
   - per-segment siding lengths as anything stronger than Estimated;
   - anything car-level.
2. **The evidence base needs a correction (AN-001).** Form 55 (`8wvp-gjhh`) reports each Class I railroad at its **headquarters county**:

   | Railroad | Reported county |
   |---|---|
   | BNSF | Tarrant, TX |
   | UP | Douglas, NE |
   | CSX | Duval, FL |
   | NS | Fulton, GA |
   | CPKC | Jackson, MO |
   | CN (CNRW) | Cook, IL |

   (FACT[P5].) E085 and R5:204 call it "the finest free spatial volume measure". For Class I railroads it is not spatial at all. It is a **monthly system train-miles series**, still useful as a temporal marginal.
3. **The most valuable spatial constraint is EPA's NEI county line-haul inventory.** It is built from the confidential 2022 FRA MGT layer, and inverting it is a clean linear transform: one national emission factor (CO₂ 10,150 g/gal for every tier), so county fuel is exact and county GTM follows (FACT[P9]). Three caveats:
   - it covers Class I only;
   - it is one vintage;
   - it splits MGT **evenly** among the Class I operators on a link, so it carries zero information about operator shares.

   NEI Class II/III fuel is allocated **by segment length**, so it carries zero density information for short lines.
4. **The truth signal ("Yard Check") has four public legs and one partner leg:**
   - record parity: posted identities reproduce. The R-1 720 histogram × miles equals 755 GTM to 0.002% (FACT[P8]).
   - sealed out-of-family public holdouts: STB EIS segment counts, WSDOT tiers, a NAIP-audited sample, held-out states and years.
   - prospective scoring on public series as they are released: EP 724 weekly, Form 55 monthly, StatCan and ATTRAPI monthly.
   - known answers on sealed synthetic railroads built on the real NARN topology.
   - partner data, used as a sealed regional holdout *before* any use for calibration.

   Every public source has exactly one role per method version: Calibrate, Validate or Monitor.
5. **Hidden attributes need source-specific error models. Rules alone are not enough.**
   - Form 71's own fields contradict the 49 CFR 236.0 signal rule on 15% of main-track crossings with speed ≥50 mph (FACT[P13]).
   - On the BNSF Emporia Sub, 59% of crossings last changed their train counts in 2019. Their current revision dates are mostly 2024 (FACT[P3, P4]).
   - Revision date is therefore not count vintage. Count vintage must come from the history table.
6. **Urgent and time-boxed.** The EP 724 consolidated workbook ends after 2026-12-31 (E086), 34 days from today. Snapshot every workbook, the AgTransport mirrors and the STB Open Data Portal series now, and build the crosswalk in the overlap window (GATE-B4-EP724-XWALK).

---

## 1. Question of record (Q-001)

**Question.** Using only free, legally clean data for the US, Canada and Mexico (E080–E096, with E093 excluded), which **decision-relevant functionals** of the freight network's hidden physical and traffic state are identifiable? At what spatial × temporal support, and with what *out-of-sample* error? And what public **truth signal** can score those claims, given that segment density, car events and train sheets are confidential (E084, E092)?

**How the seed was sharpened.** The seed asked whether we can "calibrate a network twin". A twin is a field, and a field-level yes/no hides the structure that matters. A single network-wide error bar mixes two kinds of track:
- track that is nearly pinned by public marginals (single-carrier Class I main line with crossings, inside a county whose NEI integral is known);
- track that is structurally unpinned (operator shares on shared track, short lines, grade-separated urban segments).

Plan decisions depend on which functional a product needs, not on an average.

**Why it is pivotal.** The answer changes these plan decisions:
1. Whether M1 can ship public-data network products (E068) and at what evidence colour (loss #1).
2. Whether a design partner sits on the critical path (loss #2, U05).
3. What the gym may claim about real carriers (`reality: no-claim`, R4 L365, L387).
4. Which ingestion choices must be frozen early because they are expensive to reverse: licence segregation, identifier policy, the source-role partition, the reconstruction-disclosure policy (MOR §0 Changeability).

**Falsifier (the question is mis-posed if any of these holds).**
- **F-Q1.** The decisions the plan serves do not change when the traffic and infrastructure state is wrong by a factor of 2. Then calibration is irrelevant. Test: a decision-flip analysis on three representative decisions over the prior range (T-012 variant).
- **F-Q2.** A free source publishes segment-level density or train counts directly. Examples: FRA releases the MGT layer, or the STB Open Data Portal adds segment data. Then the inverse problem dissolves into ingestion. Watch item in the registry (`S-STB-ODP`).
- **F-Q3.** Identifiability turns out uniform across functionals, with no structure. Then the "which functionals" framing adds nothing over one error bar. Test: T-005 and T-004 show a δ (data share) distribution with no dependence on regime.

**Scope.**
- In scope:
  - the physical and traffic layers, plus the parts of the service layer that public data touches (yard dwell, train speed by type, train-type mix);
  - calibration of the twin's state;
  - validation of the inference machinery itself;
  - the ingestion architecture.
- Out of scope:
  - car-level ETA models;
  - dispatch algorithms;
  - commercial-layer price calibration beyond OD demand;
  - gym reward design;
  - compute fidelity tiers (U02);
  - the authority envelope (U03);
  - the licence rider for agent use (U04).

---

## 2. Hypothesis slate

Two coupled sub-questions get separate slates. Traffic-field calibration is H-001 to H-004. Hidden-attribute inference is H-005 to H-007. Partner necessity is H-008. ⊘ level splits are recorded at the end of this section.

### H-001 — Public segment-level calibration (the optimist's obvious answer)
- **Claim.** With free data, the US Class I network twin can be calibrated at junction-to-junction segment resolution, for annual trains/day and MGT, to within ±25% (80% PI) on most main-line miles. Canada and Mexico can follow at similar resolution on main corridors. Per-operator flows follow from ownership and trackage-rights fields.
- **Mechanism.** Interpolate Form 71 crossing counts along subdivisions. Constrain with Form 55 county train-miles, NEI county GTM and R-1 totals. Route PUWS OD flows over NARN.
- **Falsifier.** Any of these: a key spatial constraint is not spatial (Form 55); a major mileage share is structurally degenerate (shared track, short lines); or leave-one-state-out holdout MALE (median absolute log error) on Form 54 densities exceeds 0.25.
- **Expected evidence if true.** Form 55 rows per county for Class Is; NEI allocation by railroad; fresh Form 71 counts; uniform holdout errors across regimes.
- **Category:** identifiability/estimation. **Origin:** seed (obvious answer A). **Prior:** 0.25.

### H-002 — System-level only (the pessimist's obvious answer)
- **Claim.** Below railroad × year (or month) and named-yard × week, free data is too degenerate to calibrate. Segment flows in the twin must stay synthetic (`reality: no-claim`) until a design partner arrives (E068).
- **Mechanism.** Segment density and train sheets are confidential (E084, E092). Crossing counts are self-reported and stale (E082). Every other source is aggregate.
- **Falsifier.** A public sub-system constraint exists that pins segment- or county-level quantities with a data share δ ≥ 0.75 on a material mileage share. Or holdout density-class accuracy is ≥ 0.65 at segment level.
- **Expected evidence if true.** No county or segment integral constraints; Form 54 densities absent or unusable; holdout skill no better than baselines.
- **Category:** identifiability. **Origin:** seed (obvious answer B). **Prior:** 0.25.

### H-003 — Functional identifiability on a resolution lattice (third alternative)
- **Claim.** Both H-001 and H-002 are wrong because they ask about *the field*. Public data pins specific functionals and leaves others prior-dominated, in a predictable structural pattern:
  - **pinned:** county integrals; density-class membership; corridor rankings; totals across operators; crossing-point counts; system × month series;
  - **prior-dominated:** per-operator splits; direction; train-type mix; hour-of-day; siding lengths; block layout.

  Resolution is therefore an *output*. Every product requests a functional, `frr-ident` reports its data share δ and prior sensitivity, and the engine refuses unidentified requests. The truth signal is out-of-family holdout plus prospective scoring on public series, not reconciliation against hidden segment truth.
- **Mechanism.** The observation operator H has a structured row space:
  - county line integrals (NEI);
  - point samples (Form 71, Form 54, EIS);
  - permutation-invariant histograms (R-1 720);
  - system sums (R-1 755, Form 55);
  - OD-routed priors (PUWS).

  A functional aᵀθ is data-dominated iff a lies near row(H) once prior precision is weighted in. Shared-track shares lie in null(H), because NEI splits evenly.
- **Falsifier.** On Test Track worlds rendered through realistic source simulators (T-005), δ does **not** vary with regime (single-carrier vs shared, crossings vs none, Class I vs short line). Or real holdouts (T-004) show equal error across those regimes.
- **Expected evidence if true.** Structural degeneracies in source methods (even split, length allocation, HQ-county reporting). Point data that map robustly to wide density classes. Regime-dependent holdout errors.
- **Category:** problem framing/identifiability. **Origin:** `third_alternative`. **Prior:** 0.40.

### H-004 — Synthetic-only (calibration unnecessary)
- **Claim.** For goal (a), the gym, and goal (b), agent competence, sealed synthetic railroads are enough. Public calibration adds little.
- **Mechanism.** Agents learn policies over distributions of worlds. Realism of any one world is secondary.
- **Falsifier.** Loss #1 (E001–E002 vs MOR §0 loss function): any claim about a real carrier needs calibration. Also, if generator parameters set without public anchors produce worlds whose rendered public observables differ from real ones (KILL-B4-05), agents trained there overfit generator artefacts.
- **Expected evidence if true.** Agent rankings are invariant to generator re-anchoring.
- **Category:** scope/level. **Origin:** alternative. **Prior:** 0.10.

### H-005 — Hidden attributes by discriminative ML transfer
- **Claim.** Train classifiers and regressors on regions with labels (state DOT GIS track class, OSM-complete territories, Form 54 points). Predict sidings, signals, track class and speed elsewhere.
- **Mechanism.** Covariates such as NARN NET, TRACKS, Form 71 speed, density proxies, terrain and OSM tags correlate with the hidden attributes.
- **Falsifier.** Severe covariate shift between labelled and target regions, for example labels nearly absent in Canada and Mexico. Or predictions that violate hard regulatory constraints at a material rate. Or leave-region-out skill no better than the regional prior.
- **Category:** method. **Origin:** obvious answer. **Prior:** 0.25.

### H-006 — Hidden attributes by deterministic rules
- **Claim.** Read attributes off deterministic implications and treat sources as truth:
  - timetable speed implies a minimum track class (49 CFR 213.9);
  - freight speed ≥50 mph implies block signals (49 CFR 236.0(c));
  - OSM `service=siding` marks the sidings;
  - Form 71 counts give segment train counts.
- **Mechanism.** Regulations are hard law, and the fields are official.
- **Falsifier.** The official fields contradict the rules at a material rate, or the fields' own vintage is far older than their revision date.
- **Category:** method. **Origin:** obvious answer. **Prior:** 0.25.

### H-007 — Joint latent engineering-grammar model (third alternative)
- **Claim.** Neither "learn it" (H-005) nor "read it off" (H-006). Treat each segment's infrastructure configuration Z_s as a latent variable: sidings as a marked point process, control method, class, speed profile, tracks. Couple it to the traffic field through capacity and regulation. Give every source an explicit observation model:
  - OSM detection probability;
  - Form 71 block-copy and vintage;
  - field error rates estimated from contradictions;
  - Form 54 preferential sampling.

  Output posterior **ensembles of whole consistent configurations**, not per-attribute point guesses.
- **Mechanism.**
  - Contradictions between sources and regulations identify source error rates. For example, 15% of "speed ≥50 and unsignalled" crossings make up a mixture of PTC-only territory and field error.
  - System totals (R-1 700 passing-track miles; R-1 720 speed means) calibrate detection probabilities.
  - Capacity couples siding spacing to observed train counts.
- **Falsifier.** On Test Track worlds and on a NAIP-audited sample, the joint model's 80% intervals for siding counts and control method do not beat H-005 and H-006 in coverage-adjusted interval score. Or it cannot recover seeded source error rates.
- **Category:** method. **Origin:** `third_alternative`. **Prior:** 0.50.

### H-008 — When a design partner becomes necessary
- **Claim.** A partner is necessary only for products whose decision functional has δ < 0.25 after public calibration *and* high decision value:
  - car-level ETA and missed connections (E067 #1);
  - dispatch (E067 #10);
  - yard planning beyond dwell;
  - maintenance.

  For network and corridor products, a partner's operating data mainly buys **a sealed regional truth set**. That set upgrades Estimated to Validated inside a regime and measures transfer error. It is worth more as validation than as calibration.
- **Falsifier.** On Test Track, adding a synthetic "partner territory" (train sheets for about 5% of segments) shrinks posterior width on *non-partner* segments by more than 30%. That would make calibration value dominate. Or network products show δ < 0.25 for their decision functional.
- **Category:** sequencing/value of information. **Origin:** seed (E068). **Prior:** 0.50.

### ⊘ Level split
- **H-004 vs H-001/2/3.** They answer different levels.
  - H-004 is about *training* worlds: what the gym needs to teach.
  - H-001/2/3 are about *claims* about real carriers.

  They are not rivals. H-004 survives at its level as Test Track, and Test Track is also the validator for H-003's inference.
- **H-005/6/7 vs H-001/2/3.** These are layers (physical vs traffic), but they are coupled: siding spacing and control method bound capacity, and capacity bounds trains/day. The verdict therefore makes `frr-infra-infer` and `frr-flow` exchange posterior samples rather than run in sequence.
- **H-002 vs H-008.** The partner-necessity part of H-002 is a statement about car-level and operational *products*. H-008 restates it at that level, and it survives there.

---

## 3. Opportunity matrix

Score = (Mind × Falsify × Option) / (Cost × Ambig × Infra), each on a 1–5 scale. "Option" is how much a result keeps future plan options open. Advance at ≥ 2.0.

| Item | Mind | Falsify | Option | Cost | Ambig | Infra | Score | Advance |
|---|---|---|---|---|---|---|---|---|
| H-001 | 5 | 4 | 4 | 3 | 2 | 2 | 6.7 | yes |
| H-002 | 5 | 4 | 3 | 2 | 2 | 1 | 15.0 | yes |
| H-003 | 5 | 4 | 5 | 3 | 3 | 2 | 5.6 | yes |
| H-004 | 3 | 3 | 2 | 2 | 3 | 2 | 1.5 | no: absorbed by the level split |
| H-005 | 3 | 4 | 3 | 3 | 2 | 3 | 2.0 | yes (borderline) |
| H-006 | 3 | 5 | 2 | 1 | 2 | 1 | 15.0 | yes (tested today) |
| H-007 | 4 | 4 | 4 | 3 | 2 | 3 | 3.6 | yes |
| H-008 | 4 | 3 | 4 | 3 | 3 | 3 | 1.8 | no: deferred to GATE-B4-PARTNER after T-005 |
| T-001 Form 55 granularity audit | 5 | 5 | 3 | 1 | 1 | 1 | 75 | **done (P5)** |
| T-002 R-1 posted-identity parity | 3 | 5 | 3 | 1 | 1 | 1 | 45 | yes |
| T-003 NEI inversion vs Form 54 | 5 | 4 | 4 | 2 | 2 | 2 | 10 | yes |
| T-004 Leave-one-state-out holdout | 5 | 4 | 4 | 3 | 2 | 3 | 4.4 | yes |
| T-005 Test Track sealed synthetic | 4 | 4 | 5 | 4 | 2 | 4 | 2.5 | yes |
| T-006 EIS segment anchors | 4 | 4 | 3 | 3 | 3 | 1 | 5.3 | yes |
| T-007 WSDOT tier holdout | 2 | 3 | 2 | 1 | 3 | 1 | 4.0 | yes |
| T-008 Prospective EP 724 and Form 55 | 4 | 4 | 4 | 2 | 2 | 2 | 8.0 | yes |
| T-009 Siding completeness (OSM vs R-1 700 vs NAIP) | 3 | 4 | 3 | 2 | 2 | 2 | 4.5 | yes |
| T-010 Regulatory-rule contradiction | 3 | 5 | 2 | 1 | 2 | 1 | 15 | **done (P13)** |
| T-011 Mexico O-D routing closure | 3 | 4 | 3 | 3 | 3 | 2 | 2.0 | yes (borderline) |
| T-012 Partner VOI on Test Track | 4 | 3 | 4 | 3 | 3 | 4 | 1.3 | defer until after T-005 |
| T-013 EP 724 overlap crosswalk | 3 | 4 | 4 | 1 | 1 | 1 | 48 | **yes, urgent** |
| T-014 Form 71 vintage and block-copy generalization | 4 | 4 | 3 | 1 | 2 | 1 | 24 | yes |
| T-015 PUWS routed-distance closure | 3 | 4 | 3 | 2 | 2 | 2 | 4.5 | yes |

---

## 4. Evidence pack (refuter-first)

### 4.0 Probe log (all read-only; scratch in `…/scratchpad/B4/probes/`)

| P# | Endpoint and query (abridged) | Result |
|---|---|---|
| P1 | `data.transportation.gov/resource/m2f8-22s6` count; group by `crossingclosed`, `crossingposition`, `reportingagencytype` | 438,967 rows. 242,741 open (196,226 closed). Open by position: 203,134 at grade, 18,232 RR over, 21,375 RR under. Open by reporter: Railroad 193,711, State 47,096, FRA 1,934. |
| P2 | m2f8: fill rates on open crossings; revision year; 2026 reasons | Through trains > 0: 166,174 (68.5%). Timetable speed > 0: 218,430 (90.0%). Revised 2024–26: 197,426 (81.3%). 2026 reasons: "Change in Data" 70,798, "Admin Correction" 11,868, "Date Change Only" 11,396, "No Train Traffic" 2,453. |
| P3 | m2f8: BNSF `EMPORIA` sub, main track (335 crossings; branch KC–WELLINGTON 309) | Through trains/day median 40, mode 60. Speed mode 70 mph (215). Current revision year 2024 for 264. Adjacent pairs within 2 mi on the same branch: 303. Exact agreement 185 (61%); >20% disagreement 83 (27%). |
| P4 | `vhwz-raag` (Form 71 historical): BNSF `EMPORIA`, all versions | 489 crossings, 9,849 rows, median 25 versions each. Of 9,360 transitions, 1,665 (17.8%) changed through-train counts. Year counts were last changed (or first loaded): **2019: 289 (59%)**; ≤2005: 140 (29%); 2021–24: 52 (11%). |
| P5 | `8wvp-gjhh` (Form 55): years; Class I state/county; distinct counties per railroad, 2025 | A "6 Year View", 2021 to 2026-08. 838 railroads in 2025. Each Class I has **one** county, its HQ: BNSF Tarrant TX, UP Douglas NE, CSX Duval FL, NS Fulton GA, CPKC Jackson MO, CNRW Cook IL. No railroad has more than 3 counties. BNSF 2025 freight train-miles: 143,823,855. |
| P6 | `85tf-25kj` (Form 54): main-track records by year; fill rates | 774–962 main-track records a year (2013–2025); density filled 82–96% each year; lat/long and method of operation filled about 100% in recent years. Class I main track 2016–2025: 5,302 records. |
| P7 | `agtransport.usda.gov` `9z94-b4fw` (dwell), `2wy9-nmz4` (speed) | Both updated 2026-11-19; last week 2026-11-13. Named yards per railroad: BNSF 11, CN 11, CPKC 11, CSX 12, NS 13, UP 12. **CP (20 yards) and KCS (14 yards) series end 2025-05-02.** |
| P8 | R-1 BNSF 2025 (scratch `dl2/r1.xlsx`): schedules 700, 720, 750, 755 | **720:** A 18,844 track-mi @ 54.26 MGT; B 8,121 @ 11.28; C 2,316 @ 2.29; D 1,635 @ 0.30; E 9,533. Average running speed limits 59.19 / 47.76 / 35.09 / 30.70 mph. Slow-order track-mi 336 / 436 / 155 / 70. **755:** total GTM 1,119,892,875 thousand; train-miles 139,287,785 (unit 44.07M, way 7.74M, through 87.48M); road train-hours 7,857,049; revenue ton-miles 569.7 bn. **700:** miles of road 32,858; passing tracks, crossovers and turnouts 2,395 mi. **750:** freight diesel 1,111,200,197 gal. |
| P9 | `gaftp.epa.gov/.../2023_NEI_Rail_Feb_2_2026.pdf` (sha256 `15959160…7744a8`, 932,158 B, Last-Modified 2026-02-03) | Method excerpts in EV-002 and EV-003. The CO₂ emission factor is 10,150 g/gal for every tier. |
| P10 | StatCan WDS `getCubeMetadata` 23100274, 23100216, 23100062 | 0274 ends 2023-04-01 (released 2023-05-05). 0216 ends 2026-09-01 (released 2026-11-27). 0062 ends 2024 (released 2026-04-28). |
| P11 | NTAD NARN Lines FeatureServer: fields; US `NET='M'` miles by `RROWNER1`; counties; Class I sharing | 34 fields, including `FRAARCID`, `FRFRANODE`, `TOFRANODE`, `STCNTYFIPS`. maxRecordCount 2,000. Class I-owned US main miles: UP 24,982, BNSF 24,092, CSXT 15,940, NS 14,305, CPKC 5,869, CN 5,635 (Σ **90,823**). Counties containing them: **2,110**. Class I-owned main shared with another Class I (RROWNER2 or TRKRGHTS1–4): 12,650 arcs, **19,233 mi** (a lower bound). |
| P12 | open.canada.ca CKAN package `d0f54727…`; first rows of the 2023-update CSV | OGL-Canada; metadata modified 2024-12-09. Fields include `Trains Daily`, `Train Max Speed (mph)`, `Tracks`, `Subdivision`, `Mile`, plus a `Rank` column. |
| P13 | m2f8: open main-track crossings, `tracksignaled` × timetable speed | Speed ≥50: Yes 47,652 / **No 8,496 (15.0%)** / null 647. Speed ≥80: Yes 932 / No 85 (8.3%). Class I, no passenger trains, speed ≥60, "No": 4,494. |
| P14 | eCFR versioner API: 49 CFR 213.9 and 236.0 (as of 2026-11-01) | Verbatim in EV-013. |

### 4.1 Evidence items

**EV-001 — Form 55 is HQ-county for Class Is.** Anchor: FACT[P5]. Contradicts R5:203–204 and E085.
- Excerpt (R5:204): "This is the **finest free spatial volume measure**: county train-miles per railroad per month."
- Measured: 12 rows a year per Class I, one state and one county each, and that county is the HQ county.
- **refutes:** H-001, whose mechanism leans on county train-miles.
- **supports:** H-003, because Form 55 still pins the monthly profile φ_{r,m}, a temporal functional.

**EV-002 — NEI builds county line-haul from the confidential MGT layer, splitting evenly.** Anchor: FACT[P9], NEI pp. 2, 5. Excerpts:
- "the Class I railroads granted EPA permission to use the confidential link-level line haul activity … (NARN) maintained and updated annually by the … (FRA). … million gross ton (MGT) data from 2022 was the most recent"
- "the value in FRA's MGT was divided by the number of railroad companies with ownership or trackage rights on that segment. … this approach splits the line-haul MGT activity data on each link evenly between all the Class I railroads"
- "The link-level fuel use value for each railroad was calculated by multiplying the railroad company's total fuel use by the fraction of total railroad company-specific MGTM found on that link."

Classification:
- **refutes:** H-002, because 2,110 county line integrals of the hidden field exist (P11).
- **refutes:** H-001's per-operator claims. The even split means NEI carries no information about operator shares.
- **supports:** H-003.

**EV-003 — NEI carries no density information for short lines.** Anchor: FACT[P9], NEI p. 9 ff. Excerpt: "[Class II and III] fuel use was allocated to each railroads' segments based on length then summed to the county level".
- **refutes:** H-001 for Class II/III. Using NEI as an "MGT proxy" for short lines would launder a length allocation into a density.
- **supports:** H-003 (regime structure).

**EV-004 — R-1 720 × miles = 755 GTM.** Anchor: FACT[P8].
- Σ_{A..D} miles × density = 18,844·54.26 + 8,121·11.28 + 2,316·2.29 + 1,635·0.30 = **1,119,874** million GTM.
- 755 line 104 = **1,119,893** million GTM. The difference is −0.0017%.
- **supports:** the record-parity leg; GATE-B4-PARITY-01 is feasible.
- **refutes:** none. Also shows that 720 is a *per-track-mile* density histogram (A-002).

**EV-005 — Form 54 carries point samples of the hidden density.** Anchor: FACT[P6].
- Each year about 800–900 main-track accidents carry a railroad-reported "Track Density" (MGT) at a georeferenced point.
- **supports:** H-003 and H-001: direct samples of the target.
- **refutes:** H-002.
- Caveats: the sample is preferential (accidents scale with exposure, A-006), and per-track vs per-route semantics are OPEN (OPEN-B4-02).

**EV-006 — Form 71 revision dates are dominated by re-stamping.** Anchor: FACT[P2].
- 81.3% of open crossings were revised 2024–26.
- In 2026 alone there were 11,396 "Date Change Only" revisions.
- **refutes:** R5:156's advice "Filter on `revisiondate`" as a freshness test.
- **supports:** H-007 (a vintage observation model).

**EV-007 — Form 71 counts are block-copied and old.** Anchor: FACT[P3, P4].
- 61% of adjacent crossings on the same branch agree exactly, while 27% differ by more than 20%.
- 59% of the sub's counts were last changed in 2019 and 29% in 2005 or earlier, under current revision dates mostly in 2024.
- **refutes:** H-006 (counts taken as truth) and H-001's ±25% claim, since stale vintage alone can exceed that.
- **supports:** H-007 (a block-copy × vintage-batch mixture).
- Scope caveat: one subdivision. T-014 generalizes.

**EV-008 — Regulatory rules contradict Form 71's own fields.** Anchor: FACT[P13, P14].
- 15.0% of main-track crossings with timetable speed ≥50 report `tracksignaled = No`.
- 49 CFR 236.0(c)(2) requires a block signal system there "unless an FRA approved PTC system … is installed" (EV-013).
- The contradiction is therefore a mixture of PTC-only territory, speed semantics (passenger vs freight) and field error.
- **refutes:** H-006 as a sole method.
- **supports:** H-007, since a disjunctive constraint with an exception channel needs an error model.

**EV-009 — Shared Class I track is structurally degenerate for operator shares.** Anchor: FACT[P11] plus EV-002.
- At least 19,233 of 90,823 Class I-owned US main miles (21%) are shared with another Class I.
- Nothing public apportions them except EIS documents for specific corridors (E095).
- **refutes:** H-001's per-operator flows.
- **supports:** H-003, with refusal FRR-REF-202.

**EV-010 — Constraint geometry.** Anchor: FACT[P11, P1, P6].
- 2,110 counties with Class I main track.
- 102,670 open Class I main-track crossings with positive counts, across 1,521 subdivisions.
- 5,302 Class I main-track Form 54 records in 2016–2025.
- **supports:** H-003 and H-001, because sub-system information is dense.
- **refutes:** H-002.

**EV-011 — EP 724 covers about 70 named yards; identity drifted at the CPKC merger.** Anchor: FACT[P7]. About 70 yards are reported now, against 2,679 NTAD yard polylines (E081).
- **refutes:** any claim of public yard-level calibration for the other ~2,600 yards.
- **supports:** prospective scoring on the named yards, and the need for an identity-drift detector (CP and KCS end 2025-05-02).

**EV-012 — Canada.** Anchor: FACT[P10, P12].
- The weekly terminal table is frozen at 2023-04-01.
- Monthly carloadings are current to 2026-09.
- Province O-D runs to 2024.
- The TC Grade Crossings Inventory carries `Trains Daily` and `Train Max Speed (mph)`, as a 2023 update. R5:38 says "last update shown April 2026"; CKAN says 2024-12-09.
- **supports:** H-003 (Canada is a partial regime with crossing points but no county integral).
- **refutes:** H-001 for Canada.

**EV-013 — Regulatory implications are one-sided.** Anchor: FACT[P14], eCFR. Excerpts:
- §213.9(a) freight / passenger maximum speeds: "Class 1 track 10 15 Class 2 track 25 30 Class 3 track 40 60 Class 4 track 60 80 Class 5 track 80 90".
- §236.0(c)(2): "where a passenger train is permitted to operate at a speed of 60 or more miles per hour, or a freight train is permitted to operate at a speed of 50 or more miles per hour, a block signal system … shall be installed, unless an FRA approved PTC system … is installed."
- §236.0(d)(2): at 80 mph or more, "a PTC system".

Classification:
- **supports:** H-007, as hard lower bounds and disjunctions.
- **refutes:** H-006's converse use. Signals at low speed are legal, so "slow" never implies "dark".

**EV-014 — Mining precedent for reconciliation as joint estimation, with refusal.** Anchor: mining plan L4001 (R0 Parity "we get your numbers first, and every difference is explained") and L4085 (FMINE-REF-104 when "two biases are not separately identifiable").
- **supports:** the Yard Check level structure (R0–R3) and FRR-REF-201/202.
- **refutes:** the naive "Touchstone transplant". In mining the measured outturn is *downstream and independent* of the model (L3944–3960). Rail public marginals are aggregates *of the hidden field itself*, so a source role partition is needed (§9.6).

**EV-015 — Sealed synthetic truth precedent.** Anchor: mining plan L7207–7233, and L7268 "GATE-GEN-01 | The sealed-truth harness: a test that reads truth outside the scoring harness fails CI".
- **supports:** H-004 at its level, and Test Track as validator of H-003 and H-007.

**EV-016 — Partner timing.** Anchor: E068 (DR L455): "Operator-grade ETA, maintenance and dispatch products should wait until a design partner provides transaction/telemetry history."
- **supports:** H-008.
- **refutes:** H-002's implication that *all* sub-system products wait.

**EV-017 — Count vintage ≠ revision vintage (a second view of EV-007).** Anchor: FACT[P3 vs P4].
- 264 of 335 main-track crossings carry a 2024 revision date.
- 289 of 489 crossings last changed counts in 2019.
- **refutes:** H-006, which takes the fields as current.
- **supports:** H-007, because vintage must be inferred from history.

**EV-018 — Cross-source discrepancies exist even at system level.** Anchor: FACT[P5, P8, P11].
- BNSF 2025: Form 55 freight train-miles 143.82M vs R-1 755 total train-miles 139.29M (+3.3%).
- NARN BNSF-owned main 24,092 mi vs R-1 700 line 11 ("Total 1 and 1J", miles of road) 22,925 mi (+5.1%).
- **supports:** the R0 discrepancy-register design. System "as-reported" figures are Validated, not Verified, as statements about the world.

**EV-019 — The gym's own doctrine.** Anchor: R4 L365. "`reality: no-claim` until real data is admitted … because 'agreement between tiers cannot reveal a wrong card.'"
- **refutes:** H-004 as sufficient for real-carrier claims.

**EV-020 — OD estimation from link counts is classically underdetermined without a prior OD.** Anchor: FACT[U] (Van Zuylen & Willumsen 1980, entropy maximization; Cascetta 1984, GLS).
- **supports:** H-003's use of PUWS as the prior OD with design variance, and routing as the estimated nuisance. Verify the citations before quoting them in the plan.

**EV-021 — Single-sub sanity check: point counts land in the right density class.** Anchor: FACT[P3, P8], derivation in GB-1.
- 60 trains/day × 8,040 t/train gives about 176 MGT per route, about 88 per track on double track: class A.
- This matches the Transcon's known class-A status FACT[U].
- **supports:** H-003 (class-level functional robust to W uncertainty) and, weakly, H-001.
- **refutes:** H-002 at class resolution.

**EV-022 — Labels for ML are nearly absent in Canada and Mexico.** Anchor: E083. OSM signal nodes: US 24,995, CA 1,842, MX 159.
- **refutes:** H-005 for CA/MX.
- **supports:** H-007, whose structural prior plus regulation transfers where labels do not.

Every hypothesis had at least one refutation attempt:

| H | Refuted by |
|---|---|
| H-001 | EV-001, 003, 007, 009, 012 |
| H-002 | EV-002, 005, 010, 021 |
| H-003 | Attempted with EV-014 (circularity) and F-Q3. Survives only with the role partition. T-005 is the decisive pending test. |
| H-004 | EV-019 |
| H-005 | EV-022 |
| H-006 | EV-007, 008, 017 |
| H-007 | Attempted. Its cost and its dependence on Test Track realism (KILL-B4-05) are the live risk. |
| H-008 | Attempted with T-012's falsifier (pending) |

---

## 5. Tests

Costs are in agent-days (ad), excluding human review. All can run in the first three months on public data.

**T-001 — Form 55 granularity audit.**
- **Status:** DONE today (P5).
- **discriminates_between:** H-001 vs H-002/H-003.
- **Signal:** H-001 needed county-resolved Class I rows; observed one HQ county.
- **Potency:** the same query on short lines returns up to 3 counties, so the query can see multi-county reporting where it exists.
- **Cost:** 0.1 ad.

**T-002 — R-1 posted-identity parity.**
- 6 Class Is × 2016–2025.
- Identities:
  - 720 Σ miles × density = 755 GTM;
  - 700 column sums;
  - 755 train-miles by type sum to the total;
  - Form 55 Σ months vs 755 train-miles (discrepancy register);
  - NEI Σ county Class I fuel vs Σ R-1 750 freight fuel (2023).
- **discriminates_between:** none directly. It is the prerequisite that makes every other test interpretable.
- **Expected:** identities hold to 0.1%; cross-source gaps of a few percent are registered.
- **Potency:** inject a ×1.01 perturbation and a units ×1000 swap in a copy. Both must be caught.
- **Cost:** 2 ad.

**T-003 — NEI inversion vs Form 54 in single-carrier counties.**
- Invert NEI county Class I CO₂ (or NOx) to county fuel, then to county GTM (A-004).
- Predict Form 54 densities in counties with one Class I and one main line.
- Fit the per-railroad κ scale and the per-track vs per-route semantics.
- **discriminates_between:** H-001/H-003 (MALE ≤ 0.35) vs H-002 (MALE > 0.7).
- **Potency:**
  - With about 500 qualifying Form 54 points and log σ ≈ 0.5, the standard error of a bias estimate is about 0.022. A seeded κ shift of 10% is detectable.
  - Also run a negative control: shuffle counties. Skill must vanish.
- **Cost:** 4 ad. It needs NEI county-SCC rows (OPEN-B4-03).

**T-004 — Leave-one-state-out holdout (spatially blocked).**
- Fit on all states but one, with a one-segment buffer.
- Predict the held-out state's Form 54 densities and its vintage-corrected Form 71 counts.
- Stratify by regime: single-carrier, shared, short line, no-crossing.
- **discriminates_between:** H-001 (uniform error) vs H-003 (regime-dependent error, with class accuracy high where δ is high).
- **Potency:** an ablation without NEI and without Form 71 must score materially worse. If it does not, the holdout lacks power.
- **Cost:** 8 ad after `frr-flow` R2 exists.

**T-005 — Test Track sealed synthetic.**
- Build worlds on the *real* NARN topology, with synthetic hidden truth: Z_s, X_s, N_s, W, ρ.
- Render public observations through source simulators:
  - Form 71 with block-copy and vintage batches calibrated to T-014;
  - Form 54 with preferential sampling;
  - NEI with the even split and length allocation;
  - R-1 histograms;
  - PUWS sampling.
- Run the inference. Score coverage, SBC and identifiability refusals.
- **discriminates_between:** H-003 vs F-Q3 (uniform δ), and H-007 vs H-005/H-006.
- **Potency:** the mandatory misspecification variants (wrong W prior, missed junction, stale Form 71, NEI vintage shift, OSM detection correlated with density) must trip SBC or coverage. A deliberately wrong-prior inference must fail SBC.
- **Inverse-crime guard:** the generator's traffic comes from a train-level movement model, not from the inference's GMRF.
- **Cost:** 15 ad.

**T-006 — EIS segment anchors (sealed public holdout).**
- Extract base-year trains/day by segment from STB FD environmental documents: FD 36500 (CP–KCS) and others. Target n ≥ 30 segments.
- Never use them in fitting.
- **discriminates_between:** H-001 vs H-003 on trains/day for segments with and without crossings.
- **Potency:** with n = 30 and log σ ≈ 0.4, the standard error of MALE is about 0.07. A 0.2 difference between regimes is detectable.
- **Cost:** 5 ad, mostly manual PDF extraction. Search mechanics are [U] (E095).

**T-007 — WSDOT FGTS tier holdout.**
- Predict R-1…R-5 tiers for Washington segments.
- **Expected:** ordinal accuracy ≥ 0.6 under H-003.
- **Potency:** a random-tier baseline gives 0.2.
- **Cost:** 1 ad. The unit is OPEN-B4-05.

**T-008 — Prospective scoring.**
- Register forecasts before each release:
  - weekly EP 724 dwell for about 70 named yards;
  - system train speed by type;
  - monthly Form 55 system train-miles.
- Score with CRPS and interval score, plus an e-process against a seasonal-naive baseline.
- **discriminates_between:** calibrated temporal service models vs H-004 (synthetic-only). Under H-004, no prospective skill over baseline is expected.
- **Potency:** 26 weeks × 70 yards gives about 1,820 forecasts. Power to detect CRPS skill of 0.05 is high. Also run a negative control: shift forecasts one week late.
- **Cost:** 4 ad to set up, then continuous.

**T-009 — Siding completeness.**
- Compute OSM `service=siding` length per Class I territory against the R-1 700 "passing tracks, cross-overs and turnouts" total. BNSF has 2,395 mi (P8).
- Audit a stratified random sample of 50 subdivision-segments on NAIP imagery (public domain, desk-based, no field collection).
- **discriminates_between:** H-006 (OSM is truth) vs H-007 (detection-modelled).
- **Potency:** the audit sample alone must estimate p_det to ±0.1.
- **Cost:** 4 ad.

**T-010 — Regulatory-rule contradiction.**
- **Status:** DONE today (P13).
- **Signal:** H-006 predicted about 0% contradictions; observed 15.0% at ≥50 mph and 8.3% at ≥80 mph.
- **Potency:** at ≤25 mph, "Yes" appears on 10,561 crossings. Signals at low speed are legal, so the converse rule has no force, as expected.
- **Cost:** 0.1 ad.

**T-011 — Mexico O-D routing closure.**
- Route ATTRAPI O-D tonnes over the ATTRAPI network (CC BY 4.0, manual acquisition).
- Compare the implied operator tonne-km with the monthly reported tonne-km.
- **discriminates_between:** AN-008 (Mexico segment flows identifiable) vs the null.
- **Potency:** the O-D pairs' share of total tonnes must exceed about 70% for the closure to be informative (OPEN-B4-11).
- **Cost:** 4 ad.

**T-012 — Partner VOI on Test Track.**
- Add synthetic train sheets for about 5% of segments.
- Measure the posterior-width change on partner and on non-partner segments, and the decision-flip rate on three canned decisions (siding addition, density-class screening, corridor ranking).
- **discriminates_between:** H-008 vs its falsifier.
- **Cost:** 3 ad after T-005.

**T-013 — EP 724 overlap crosswalk.**
- Snapshot all consolidated workbooks, the AgTransport mirrors and STB Open Data Portal series before 2026-12-31.
- Match (railroad, metric, yard, week) cells across the three.
- **Expected:** ≥ 95% of cells equal within rounding.
- **Potency:** seeded cell mutations must be flagged.
- **Cost:** 2 ad, urgent.

**T-014 — Form 71 vintage and block-copy generalization.**
- Repeat P3 and P4 on ≥ 20 subdivisions across 6 Class Is and on ≥ 20 short lines.
- Estimate the block-copy probability, the vintage-batch years, and leave-one-out neighbour skill.
- **discriminates_between:** KILL-B4-03 (Form 71 usable only as ordinal) vs a usable count source.
- **Potency:** simulated block-copy data with a known copy probability must be recovered to ±0.05.
- **Cost:** 1 ad.

**T-015 — PUWS routed-distance closure.**
- For each PUWS record, compare the routed path length between BEA-region nodes, under candidate routing rules (shortest path; owner-preferred with interchange penalty), with the waybill's distance field.
- **discriminates_between:** routing models inside R3.
- **Potency:** the two rules must differ by more than the record-level noise on at least 20% of records, or the test is uninformative.
- **Cost:** 3 ad. The field semantics are OPEN-B4-14.

---

## 6. Assumptions

**A-001 — Gross tons per train (scale_physics).** System W from R-1 is a usable prior centre for N ↔ X conversion.
```
calculation:
  W_sys(BNSF 2025) = GTM_total / train_miles
                   = 1,119,892,875e3 t·mi / 139,287,785 train·mi = 8,040 t/train   (FACT[P8])
  by type, cars+contents only:
     unit    = 447,333,207e3 / 44,065,747 = 10,151 t
     through = 546,310,129e3 / 87,483,295 =  6,245 t
     way     =  22,258,146e3 /  7,738,743 =  2,876 t
  spread across types: factor 3.5 → log-SD of W at segment level ≈ 0.4 (illustrative prior)
```
Breaks if a segment's train mix is extreme, for example a coal-only branch. The type-mix π_s then dominates.

**A-002 — Per-track vs per-route density (scale_physics).** R-1 720 is per track-mile. NEI uses link MGT × link length (route basis). Form 54 semantics are OPEN.
```
calculation:
  class A mean (BNSF 2025) = 54.26 MGT per track-mile per year  (FACT[P8])
  trains/day per track = 54.26e6 t / (365 d × 8,040 t) = 18.5 trains/day
  double-track route at class A mean ≈ 37 trains/day (equal loading assumed)
  ⇒ a route-basis 40 MGT double-track line is per-track 20 MGT: on the A/B boundary.
     Mixing conventions moves a segment by exactly one class near 20 MGT.
```

**A-003 — Fuel intensity κ (scale_physics).** κ_r = F_r / GTM_r is near-constant within a railroad-year, and spreads about ±15% across Class Is (FACT[U] for the spread).
```
calculation:
  κ(BNSF 2025) = 1,111,200,197 gal / 1,119,892,875e3 GTM = 9.92e-4 gal/GTM  (≈ 1,008 GTM/gal)
  on a link shared by two railroads with κ1/κ2 = 1.2, NEI's equal split uses κ̄ = 1.1·κ2
  versus a true share-weighted κ in [κ2, 1.2·κ2] → error in [−8%, +10%] on the inverted GTM
```

**A-004 — NEI inversion is exact up to κ (scale_physics).** NEI applies one national fleet-weighted emission factor per pollutant (FACT[P9]).
```
calculation:
  F_c [gal] = E_CO2,c [short ton] × 907,185 [g/short ton] / 10,150 [g/gal] = 89.38 gal per short ton CO2
  G_c [GTM] = F_c / κ̄_c
  NOx route (if CO2 is not in the public county file): EF_NOx,fleet = 121.76 g/gal (FACT[P9], Table 5)
```
Vintage: the MGT pattern is 2022, scaled by line-haul fuel of the inventory year (FACT[P9]). Whether CO₂ appears in the public county-SCC file is OPEN-B4-03.

**A-005 — Unknowns vs constraints (scale_physics).**
```
calculation (US Class I main only):
  route miles R = 90,823 mi (FACT[P11])
  mean junction-to-junction segment length L̄ = 5–10 mi (ASSUMPTION) → |S| ≈ 9,000–18,000 segments
  unknowns per segment-year: X_s (1) + type mix π_s (3 free of 4) + ρ on shared segments
     totals-only unknowns ≈ 2|S| ≈ 18k–36k ; with mix ≈ 5|S| ≈ 45k–90k
  constraints:
     NEI county integrals    : 2,110 (one vintage)
     Form 71 points          : 102,670 raw; effective ≈ 1 per (segment, copy-block): ~0.4–0.7 |S| (ASSUMPTION from P3)
     Form 54 points          : ~530 per year
     R-1 per railroad        : ~12 moments × 6
     EIS anchors             : O(10^2)
  ⇒ totals are roughly determined where crossings exist; type mix and ρ are prior-dominated
```

**A-006 — Form 54 spatial density and preferential sampling (scale_physics).**
```
calculation:
  5,302 Class I main-track records 2016–2025 / 90,823 route-mi = 0.058 per route-mi per decade
  mean spacing ≈ 17 route-mi per decade
  P(accident on s) ∝ train-miles_s × hazard(class_s): high-density track oversampled
  ⇒ conditional on location the measurement is unbiased, but coverage is biased.
     Model the location process (Poisson in exposure) and the value separately.
```

**A-007 — Crossing coverage (scale_physics).**
```
calculation:
  102,670 open Class I main crossings with counts / 90,823 route-mi = 1.13 per mi
  BUT clustered: plains high, mountains and urban grade-separated low (FACT[P1]: 39,607 open
  grade-separated crossings, which carry counts less reliably — ASSUMPTION)
```

**A-008 — Capacity bound on siding spacing (scale_physics, illustrative).** On single track, opposing trains alternate through each siding-to-siding section.
```
calculation (illustrative values):
  N = 30 trains/day, v = 40 mph, clearance overhead τ = 8 min, practical utilization u = 0.65
  section time t = 60·s/v min; need N·(t + τ) ≤ 1440·u
  ⇒ t ≤ 1440·0.65/30 − 8 = 23.2 min ⇒ s ≤ 23.2·40/60 = 15.5 mi
  ⇒ a 120-mi single-track segment carrying 30/day implies ≥ 7 sidings (lower bound)
```
This is a soft likelihood term, not a hard constraint. Real meets cluster, and trains run fleeted.

**A-009 — OSM siding detection (statistical).** p_det varies by railroad, region and mapper density. It is calibrated against R-1 700 passing-track miles (a system total that includes crossovers and turnouts) and a NAIP audit (T-009). OPEN-B4-06.

**A-010 — NEI vintage drift (temporal).** The 2022 county pattern carries to other years via a segment random walk with innovations scaled so that the system change matches R-1 755. Segment innovations are Estimated only. Breaks under re-routing events such as mergers (E062), mine closures and port shifts.

**A-011 — Separable seasonality (temporal).** Monthly variation is a railroad × month profile φ_{r,m} (Form 55; EP 724 carloads) shared across that railroad's segments. Space × time interaction is not identified.

**A-012 — Regulatory compliance as prior, not certainty (legal-physical).** The 213.9 and 236.0 implications hold for *authorized* speeds. Form 71 "maximum timetable speed" may be a passenger speed, or a stale value. The constraint enters as a disjunction with an error channel whose rate is estimated (EV-008).

---

## 7. Anomalies (facts that fit no hypothesis cleanly)

- **AN-001.** Form 55 is HQ-county for Class Is (P5), against R5:204 and E085. The evidence base mislabelled it. Every downstream pass that leaned on E085 must re-check.
- **AN-002.** NEI length-allocates Class II/III fuel (EV-003). The "county MGT proxy" exists for Class I track only. R5 key finding 1 omits this.
- **AN-003.** Form 71 "Date Change Only" re-stamps (11,396 in 2026) and 2019 count batches under 2024 revision dates (P2, P4). The field's semantics are unclear (OPEN-B4-01).
- **AN-004.** 15% of ≥50 mph crossings are "unsignalled" (P13). This is PTC-only territory, passenger-speed semantics or error; no single hypothesis explains it. It is the error-rate identification target for H-007.
- **AN-005.** CP (20 yards) and KCS (14 yards) dwell series end 2025-05-02. CPKC continues with 11 (P7). The merged carrier reports fewer named yards than its predecessors combined, so yard-level continuity across the merger needs a crosswalk.
- **AN-006.** Form 55 vs R-1 train-miles (+3.3%) and NARN vs R-1 700 miles (+5.1%) for BNSF (EV-018). Which definition (work trains, non-US operations, owned vs operated) explains each gap is unknown.
- **AN-007.** Canada has a Form 71 analogue with `Trains Daily` (P12). R5 did not list it as a traffic source, and its vintage (2023 update) is older than R5 states.
- **AN-008 (HYPOTHESIS).** Mexico may be *more* identifiable at corridor level than the US. It has O-D tonnes, monthly operator tonne-km, a small network and few alternative routes (E090). That inverts the usual "Mexico is data-poor" prior. T-011 tests it.
- **AN-009.** The R-1 720 histogram is permutation-invariant. It pins *how much* track is in each density class, but not *where*. It constrains rankings only together with point data. This is an identifiability fact, not a defect.
- **AN-010.** StatCan 23-10-0274 was released 2023-05-05 (P10); R5 says 2023-04-14. Minor, but it shows R5 dates need a check before they are frozen into the registry.

---

## 8. Adjudication

| H | State | refuted_by / supported_by |
|---|---|---|
| H-001 | **refuted** (as stated) | refuted_by: EV-001, EV-003, EV-007, EV-009, EV-012, EV-017. Survives as a regime in H-003. |
| H-002 | **refuted** (as stated) | refuted_by: EV-002, EV-005, EV-010, EV-021. Partner part carried to H-008. |
| H-003 | **confirmed-provisional** | supported_by: EV-001…003, EV-009, EV-010, EV-012, EV-021, AN-009. Decisive pending tests: T-005, T-004, T-003. Its kill route is F-Q3 (uniform δ). |
| H-004 | **superseded** (level split) | refuted_by (as sufficient): EV-019. Absorbed as Test Track (EV-015). |
| H-005 | **refuted** as object of record | refuted_by: EV-022 (CA/MX labels), EV-008 (hard constraints need enforcing). Absorbed as covariate supplier. |
| H-006 | **refuted** as sole method | refuted_by: EV-007, EV-008, EV-017. Absorbed as constraints (EV-013). |
| H-007 | **confirmed-provisional** | supported_by: EV-007, EV-008, EV-013, EV-017, EV-022. Pending: T-005, T-009, T-014. Kill route: KILL-B4-06. |
| H-008 | **active** (deferred) | supported_by: EV-016. Pending: T-012 → GATE-B4-PARTNER. |

---

## 9. Verdict for the plan (DESIGN unless marked)

### 9.1 Crates and codenames (provisional, easily reversed)

| Crate | Codename | Responsibility |
|---|---|---|
| `frr-registry` | **Manifest** | Source registry, deny-list, licence lanes, source-role partition |
| `frr-ingest` | Manifest | Fetchers, manual-acquisition inbox, snapshots, CAS, canonicalization, drift detectors |
| `frr-lrs` | — | Linear referencing: NARN arcs ↔ mileposts ↔ Form 71 / Form 54 / TC GCI points, with match probabilities |
| `frr-conflate` | — | NARN ↔ OSM ↔ ATTRAPI ↔ state GIS conflation. ODbL-tainted outputs live in the ODbL lane. |
| `frr-flow` | — | The traffic-field model: X, N, W, π, ρ, φ |
| `frr-infra-infer` | **Fieldbook** | The hidden-attribute model (H-007) and its posterior ensembles |
| `frr-recon` | **Yard Check** | Reconciliation and truth signal: R0–R3, discrepancy register, holdout scoring |
| `frr-ident` | — | Functional identifiability: δ, prior sensitivity, refusals, measurement VOI |
| `frr-gen` | **Test Track** | Sealed synthetic railroads on real topology, plus source simulators |
| `frr-score` | — | Forecast registry, prospective scoring, e-process monitors |

"Yard Check" is named after the clerk's walk that reconciles the yard record against the cars actually present. That is the railroad analogue of mining's Touchstone. Owner may rename.

**Rule R-B4-1 (inherits E012 R-1).** No authority type mentions a frankensim type. `EvidenceColour` is our own type and projects to `fs_evidence::Color` at the boundary.

### 9.2 Calibration estimands and the resolution lattice

Each estimand names a segmentation version, a support and a vintage.

| ID | Estimand | Support (space × time) | Public best colour | TARGET out-of-sample error | Regime limits |
|---|---|---|---|---|---|
| EST-1 | Annual gross tonnage X_{s,y} (MGT, all operators, both directions, route basis) | segment × year | Estimated. Validated only in regime R-SC (below) if GATE-B4-HOLD-01 passes. | MALE ≤ 0.35 (about ×1.4) in R-SC; reported, not targeted, elsewhere | — |
| EST-2 | Density class C_{s,y} ∈ {A,B,C,D} per track (R-1 720 definition) | segment × year | Validated in R-SC; Estimated elsewhere | accuracy ≥ 0.65, weighted κ ≥ 0.5 | — |
| EST-3 | County Class I GTM G_{c,y} | county × year | Validated for y = 2022; Estimated for other years | ±10% (2022) | US Class I only |
| EST-4 | Through trains/day N_{s,y} (total) | segment × year | Estimated. Validated in R-SC if GATE-B4-HOLD-02 passes. | MALE ≤ 0.4 vs EIS anchors | crossings present |
| EST-5 | Railroad × month train-miles; railroad × year GTM, car-miles, train-hours | system | Validated (as-reported world claim); Verified about the Record | discrepancy register < 5% | — |
| EST-6 | Weekly dwell D_{yard,w} and train speed by type | about 70 named yards × week; system × week | Validated after GATE-B4-PROSP-01 | CRPS skill ≥ 0.1 vs seasonal-naive | EP 724 yards only |
| EST-7 | OD flows d_{o,d,c,y} | BEA-region pair × STCC × year | Estimated{design-based variance} | coverage of design intervals | PUWS masking |
| EST-8 | Operator tonne-km; O-D tonnes (MX) | operator × month; O-D × month | Validated as-reported; segment MX flows HYPOTHESIS | T-011 closure within 20% | MX |
| EST-9 | Crossing trains/day (CA) | crossing, 2023 | as-reported | — | CA |

**Regimes (DESIGN).** These are the `ValidityDomain`s attached to each Validated colour. Leaving a regime auto-demotes to Estimated, as `fs_evidence::check_regime` does (B2 §1, `color.rs:974`).

| Regime | Definition |
|---|---|
| **R-SC** | US Class I main line, single Class I operator, ≥ 1 vintage-corrected crossing per 10 mi, county share known |
| **R-SH** | Shared by ≥ 2 Class Is. Operator split refused. |
| **R-NC** | No crossings (grade-separated, urban, mountain) |
| **R-SL** | Class II/III |
| **R-CA** | Canada |
| **R-MX** | Mexico |

**What is not supported without a partner.** Each item gets a refusal or a capped colour:
- per-operator flows on shared track (FRR-REF-202);
- directional split;
- hour-of-day patterns (only Form 71 day/night shares, Estimated);
- block and signal layout;
- per-siding length as anything above Estimated;
- yard track counts and hump rates (simulator-mediated, Estimated);
- car-level anything;
- interchange volumes by gateway beyond PUWS regions.

### 9.3 The inverse problem (Yard Check, levels R0–R3)

**Segmentation (DESIGN).** S is the set of maximal NARN paths between flow-change nodes:
- junctions of degree ≥ 3 on the operating network;
- NTAD yard limits;
- terminals;
- border crossings;
- industry leads evidenced by Form 71 `numberofindustrytracks` or OSM spurs (the latter in the ODbL lane).

`SegmentationId` is content-hashed. Every estimand cites it.

**Latent state θ.**
```
log X[s,y]          traffic field (GMRF on the line graph; breaks allowed at flow-change nodes)
π[s,y] ∈ Δ^K        train-type mix (unit, through/manifest, intermodal, local/way)
log W[r,g,k,y]      gross tons per train by railroad × region × type (hierarchical)
ρ[s,r] ∈ Δ          operator shares on shared s (prior from rights fields; mostly unidentified)
φ[r,m]              seasonal profile
Z[s]                infrastructure configuration (Fieldbook; §9.5)
ψ                   routing parameters (interchange penalty, owner preference)
ξ                   source error parameters (Form 71 copy prob, vintage batches, ε_sig,
                    NEI κ_r scale, Form 54 track/route convention)
N[s,y] = 1e6·X / (365 · Σ_k π_k W_k)      derived
```

**Observation operators** (each source has exactly one *role* per method version; §9.6):

| Op | Source | Operator | Noise model |
|---|---|---|---|
| O1 | R-1 755 GTM | GTM_{r,y} = Σ_s ρ_{s,r} X_{s,y} ℓ_s · 1e6 | Gaussian, 1%. Non-US operations correction for CN and CPKC. |
| O2 | R-1 720 | per bin b: Σ_{s∈own(r)} tracks_s ℓ_s · 1[X_s/tracks_s ∈ b] = TM_{r,b}; bin means | Sigmoid-relaxed indicator. Permutation-invariant (AN-009). |
| O3 | R-1 755 train-miles | TM_{r,y} = 365 Σ_s ρ N_s ℓ_s | Gaussian, 1% |
| O4 | Form 55 | TM_{r,m} = φ_{r,m} · TM_{r,y} | Identifies φ only |
| O5 | NEI 2023 | F_c = Σ_{s∩c} X_{s,2022} ℓ_{s∩c} · κ̄_s, with κ̄_s = mean of κ_r over the Class I operators on s | κ_r scale nuisance. Carries **no ρ**. |
| O6 | Form 54 | log D_i = log(X_{s(i)} / tracks^{c_r}) + ε_i, with c_r ∈ {0,1} the railroad's reporting convention | Student-t plus gross-error component. The location process is modelled separately (A-006). |
| O7 | Form 71 | count_j ~ BlockCopy(N_{s, v_j}), where v_j is the count vintage from history (P4) | Mixture: exact copy / fresh-noisy / stale-batch |
| O8 | TC GCI | Trains Daily (all trains) at crossing, 2023 | As O7, single vintage |
| O9 | EIS | N_{s, base year} | Small σ; base year explicit |
| O10 | WSDOT FGTS | X_s ∈ tier interval | Interval-censored; units OPEN |
| O11 | PUWS | d̂ with design variance; prior predictive X^pred_s = Σ R_{s,od}(ψ) · gross(d) | gross = net + tare + loco + empty-return model |
| O12 | FCS, CARSSTATE | Aggregate constraints on d | — |
| O13 | ATTRAPI | Operator × month tonne-km; O-D tonnes | MX |
| O14 | StatCan 23-10-0062 / 0216 | Province O-D (annual); carloadings (monthly) | CA |
| O15 | EP 724 | Dwell and speed → service-model parameters (simulator-mediated, R3) | — |

**Levels.**

| Level | Method | Output | Gate |
|---|---|---|---|
| **R0 Parity** | Ingest and reproduce posted identities: R-1 720×miles = 755 GTM; 700 sums; Σ NEI fuel = Σ R-1 freight fuel; EP 724 workbook = AgTransport cell values; ATTRAPI Σ months = Anuario | `DiscrepancyRecord`s citing both sources; Verified{lo,hi} about the Record | GATE-B4-PARITY-01 (mandatory before R1) |
| **R1 Linear reconciliation** | WLS on the *extensive, linear* constraints (O1, O3, O5, O9) in X space, with the R3 prior predictive as the prior mean: x̂ = x₀ + ΣAᵀ(AΣAᵀ + R)⁻¹(b − Ax₀). Global χ² and per-constraint gross-error tests. | Fast reconciled field; inconsistency flags (for example a NEI vintage shift) | Commit refusal FRR-REF-207 on a failed χ² |
| **R2 Hierarchical Bayesian field** | Log-space GMRF along the line graph with breaks; all O-operators with robust likelihoods; source error parameters ξ learned jointly; NUTS, or Laplace with sparse LDLᵀ reuse (fs-sparse pattern, lift-only, E012) | Posterior samples; δ per functional | GATE-B4-SYN-01, GATE-B4-HOLD-01/02 |
| **R3 Model-integrated** | PUWS OD × routing R(ψ) as prior predictive; R-1 by-type W; simulator-mediated calibration of service parameters against EP 724 (simulation-based inference) | Structure-informed priors; yard and line service parameters | GATE-B4-PROSP-01 |

**Mining guards that carry over.**
- G-TOUCH-3 becomes **G-YC-1**: never compute a period ratio across a decoupling inventory. Example: cars online vs dwell × throughput across weeks with different car counts.
- Reconcile extensive quantities only. GTM, train-miles and tons are linear. Density and W are derived after reconciliation, never reconciled directly (mining L3968–3972).

### 9.4 Identifiability: the argument and the table

**Procedure (`frr-ident`, DESIGN).**
1. Linearize at the R2 posterior mode. Prior precision is Q, data information is J = Hᵀ R⁻¹ H, and posterior precision is P = Q + J.
2. For each requested functional φ = aᵀθ, compute the data share δ(φ) = 1 − (aᵀ P⁻¹ a)/(aᵀ Q⁻¹ a). Variances come from posterior samples, because fs-sparse has no selected inversion (B2 OPEN-4); Hutchinson trace estimators serve batches.
3. Prior sensitivity: refit with the prior scale × 2 and the location +1 prior SD. The result is *robust* if |Δmedian| ≤ 0.25 × the PI80 width.
4. Classify:
   - **Identified** (δ ≥ 0.75 and robust): emit with colour up to the regime ceiling.
   - **Partial** (0.25 ≤ δ < 0.75, or not robust): emit an interval flagged `prior-dependent`.
   - **Unidentified** (δ < 0.25): **FRR-REF-201**. Report the identified neighbours (sum, difference, class) and the measurement that would separate them, ranked by VOI.

   The thresholds are a TARGET, recalibrated on Test Track.

**Structural table: which unknowns are pinned by which marginal constraints.**

| Unknown | Pinned by | Status | Remaining degeneracy |
|---|---|---|---|
| System GTM, train-miles, car-miles by railroad | R-1 755 | identified (as reported) | reporting definitions (AN-006) |
| Seasonal profile φ_{r,m} | Form 55; EP 724 carloads | identified at system level | space × time interaction |
| Density distribution per railroad | R-1 720 (bins and bin means) | identified as a *distribution* | **locations** (permutation-invariant) |
| County Class I GTM, 2022 | NEI (A-004) | identified up to κ̄ (−8% to +10% on shared counties, A-003) | within-county split; operator shares |
| Split among parallel lines in one county | Form 71 N × W prior | partial | the W ratio between lines |
| Segment N where crossings exist | Form 71 (vintage-corrected), TC GCI | partial → identified with a fresh vintage | block-copy, vintage |
| Segment X, N without crossings | Continuity, county integrals, junction triangle inequalities x_a ≤ x_b + x_c | partial → unidentified | — |
| Train-type mix π | PUWS-routed prior; R-1 by-type totals | prior-dominated | **π vs W** (X = N Σ π W) |
| W by type | R-1 755 by type | identified at system level | regional variation |
| Operator shares ρ on shared track | One R-1 GTM equation per railroad over *all* its shared segments; EIS anchors | **unidentified** except at EIS points | NEI even split carries none |
| Direction | PUWS loaded direction plus empties model | prior-dominated | — |
| Year-to-year segment change | Form 54 (sparse), Form 71 updates, R-1 system change | weak | — |
| Short-line X | Form 71, Form 54, state rail plans | partial where data exist | **NEI carries none** (EV-003) |
| Canada X | TC GCI (2023), StatCan O-D (province), carloadings | partial at crossings | no county integral |
| Mexico X | ATTRAPI O-D tonnes, operator tonne-km, network | HYPOTHESIS: identified on corridors (AN-008) | parallel routes |
| Sidings (count, length) | OSM (thinned), Form 71 siding points, R-1 700 total, capacity (A-008) | partial | p_det vs true count |
| Control method | Form 71 `tracksignaled`, Form 54 method of operation, OSM signals, 236.0 disjunction | partial | PTC vs signals; **block layout unidentified** |
| Track class | 213.9 lower bound from speed; Form 54 points; state GIS | bounded below; partial | the upper side |
| Timetable speed | Form 71 points (vintage), Form 54, R-1 720 means, GTFS | partial | change-point locations |
| Grade | 3DEP lidar along conflated centrelines | identified where QL2 lidar exists and conflation QA passes | — |
| Curvature | OSM or NAIP geometry | partial | superelevation unknown (E091) |
| Yard capacity, hump rate | EP 724 dwell through the simulator | weak | dwell vs volume vs capacity |

**The argument in one paragraph.**

- Public data supplies three kinds of row in H:
  - *integrals* (NEI county line integrals, R-1 system sums);
  - *point evaluations* (Form 71, Form 54, EIS, TC GCI);
  - *distributional moments* (R-1 720).
- A functional is data-dominated when it is (close to) a combination of these rows. Examples: a county total; a segment value next to fresh point data; a class membership whose bins are wide relative to the posterior.
- Shared-track operator shares are orthogonal to every row:
  - NEI was built with the even split;
  - Form 71 and Form 54 count all operators together;
  - R-1 gives only one sum per railroad.

  So shares are structurally unidentified, whatever the sample size.
- The π–W product is identified while its factors are not.
- The R-1 720 histogram fixes the *distribution* of density but not its *placement*.

These are statements about the structure of H. Test Track (T-005) checks them numerically before any real-data claim.

### 9.5 Hidden-attribute inference (Fieldbook)

**Model (DESIGN, H-007).** Per segment s there is a latent configuration Z_s:
- sidings as a marked point process along s: intensity λ(s | N, v, tracks, railroad, region), mark = length L;
- turnouts and crossovers as a point process;
- control method c_s ∈ {CTC, ABS, cab/ATC, TWC/DTC-dark, PTC-only-dark}, with a PTC overlay flag;
- authorized speed profile v_s(x), piecewise constant with change points;
- track class q_s ∈ {X, 1…5};
- main-track count (NARN TRACKS, main only);
- grade and curvature profiles.

**Priors.** An "engineering grammar" fitted hierarchically by empirical Bayes, pooled by railroad × region × NET, where truth is dense:
- OSM-complete territories, as measured by T-009;
- state DOT GIS (NC, MN, IA, OH, WA);
- the Form 54 point set;
- the NAIP-audited sample.

H-005 learners enter only as cross-fitted covariates inside these priors.

**Hard constraints** (one-sided, with an exception channel):

| ID | Constraint |
|---|---|
| HC-1 | q_s ≥ q_min(v_freight) and ≥ q_min(v_passenger), from the 213.9 table (EV-013) |
| HC-2 | v_freight ≥ 50 or v_passenger ≥ 60 ⇒ c_s ∈ {CTC, ABS, cab} ∨ PTC (236.0(c)(2)) |
| HC-3 | v ≥ 80 ⇒ PTC (236.0(d)(2)) |
| HC-4 | Capacity: a soft likelihood linking siding spacing to N and v (A-008) |

**Observation models.**

| Source | Model |
|---|---|
| OSM | Detection probability p_det(tag, railroad, region, mapper density), false-positive rate, positional error. Absence of an OSM siding is weak evidence of absence, weighted by p_det (the mining B2 thinning logic). |
| Form 71 | `numberofsidingtracks > 0` is a point-in-extent observation of a siding. `tracksignaled` has error rate ε_sig, identified from HC-2 contradictions. Speed and counts come with a vintage from history. |
| Form 54 | Class, method of operation, signalization, maximum speed and density at points, with preferential location. |
| R-1 700 / 720 | System totals: passing-track miles; speed means by density class; slow-order miles. These calibrate p_det and the length distribution per railroad. |
| 3DEP | Grade with stated vertical accuracy. |
| NAIP | A human- or agent-digitized, desk-based audit sample. These are the gold labels. No field collection (E093). |

**Inference.** Blocked Gibbs or MCMC over Z_s, conditioned on `frr-flow` posterior samples of N and X, alternating with `frr-flow` conditioned on Z (capacity coupling). Two rounds are enough at M1 (TARGET; check convergence on Test Track).

**Uncertainty representation (types).**
```rust
enum Knowledge<T> {
    Known     { value: T, source: SnapshotId },          // e.g. NARN TRACKS on main
    Estimated { posterior: Posterior<T> },               // samples or quantiles
    Bounded   { lo: Option<T>, hi: Option<T>, rule: RuleRef }, // HC-1..3; about = Rule
    Conflicted{ candidates: Vec<(T, SourceRef)> },       // unresolved source disagreement
    Stale     { value: T, vintage: Date },               // count vintage ≠ revision date
    NotObservable,                                       // e.g. block layout
    Unknown,
}
struct InfraEnsemble {            // the unit the simulator consumes
    segmentation: SegmentationId,
    members: Vec<InfraWorld>,     // K jointly consistent configurations (TARGET K = 32)
    weights: Vec<f64>,
    seed: PhiloxKey,              // (world, entity, stream), E046
    method_card: MethodCardId,
    colour: EvidenceColour,       // weakest input wins
    taint: TaintSet,              // ODbL if OSM was used
}
```
The simulator consumes **ensemble members**, not marginals. Capacity, sidings, signals and counts stay mutually consistent, and simulated outputs carry ensemble spread. Knowledge states follow FrankenSurveillance via mining B2: "`unknown` is not false; `not_observable` is not no detection".

**Ethics guard (DESIGN).**
- Fieldbook and Yard Check never infer or output PIH/TIH or hazmat routing.
- The PTC mandate criteria involve hazmat traffic; we use only public PTC line lists and never invert them into hazmat routes (49 CFR 172.820 analyses are SSI, E093).
- No product ranks bridges or chokepoints by vulnerability or hazmat exposure (E093).

### 9.6 Truth signal and validation protocol (Yard Check)

**Why mining's Touchstone needs adapting.** In mining, the reconciled downstream measurement (mill outturn, refinery settlement) is independent of the model being scored (mining L3944–3972). In rail, the public marginals are aggregates *of the very field we estimate*. Using one marginal both to fit and to "validate" is circular.

**DESIGN: the source-role partition.** In each method version, every registry source is assigned exactly one role per regime: `Calibrate`, `Validate` (sealed) or `Monitor` (prospective). The assignment is a versioned, content-hashed `RolePlan`. A validation claim citing a source in the `Calibrate` role of the same run fails review (PO-B4-09).

**Default RolePlan v1 (DESIGN).**

| Role | Sources |
|---|---|
| Calibrate | R-1 (all schedules), NEI, Form 71 (fit states), Form 54 (fit states and years), PUWS, FCS/CARSSTATE, TC GCI, ATTRAPI monthly, StatCan, OSM, 3DEP |
| Validate (sealed) | STB EIS segment counts; WSDOT FGTS tiers; NAIP audit sample; Form 54 and Form 71 in held-out states (rotating, leave-one-state-out with a buffer) and held-out years (fit ≤ 2023 → predict 2024–25) |
| Monitor (prospective) | EP 724 / STB ODP weekly; Form 55 monthly; StatCan 23-10-0216 monthly; ATTRAPI monthly; FCS quarterly; R-1 annual; NEI triennial |

**Five legs, one claim type each** (mining §33.1; a gate names exactly one claim type):

| Leg | Claim type | Evidence | Permitted wording |
|---|---|---|---|
| L1 Record parity | Parity | R0 identities and the discrepancy register | "reproduces R-1 720/755 for 6 carriers × 10 years within 0.1%" |
| L2 Sealed public holdouts | Reconciliation | EIS, WSDOT, NAIP, held-out states and years | "80% intervals covered k of n held-out EIS segments" |
| L3 Prospective | Reconciliation (prospective) | Registered forecasts vs public releases; CRPS, interval score, e-process, coverage confidence sequences | "26-week CRPS skill 0.12 vs seasonal-naive at 70 yards" |
| L4 Known answers | Known answers | Test Track replicates, SBC, coverage, refusals on seeded degenerate pairs | "recovers seeded segment MGT with 80% coverage 0.79 over 50 worlds" |
| L5 Partner truth | Reconciliation (partner) | Partner territory held out **first**, scored once per registered method version | "in partner territory, MALE 0.21 (n = 412 segments)" |

**Holdout mechanics (DESIGN).**
- Spatial blocking with a one-segment buffer, so GMRF adjacency cannot leak.
- Temporal holdouts use as-known-at inputs only (mining §33.4 hindcast rule).
- Holdout reuse follows the FrankenRobotics blinded qualification: request i spends α_i = α/[i(i+1)]; the index advances even on inconclusive requests; the agent receives a receipt and nothing else (R4 L355–360). Sealed sets are retired after N_max = 5 uses (TARGET) and replaced from the rotation.
- **Baselines the model must beat:**
  - B0: subdivision-median Form 71 × system W;
  - B1: NEI county total spread by length;
  - B2: PUWS shortest-path assignment only.
- **Metrics:** MALE; 80% PI coverage; interval score; class accuracy and weighted κ; CRPS; Spearman ρ for ranking functionals.

**Test Track (`frr-gen`, DESIGN).**
- **Topology:** worlds use the real NARN topology ("real-topology, synthetic-truth").
- **Sealed truth** is sampled from priors fitted to public marginals: Z, X, N, W, π, ρ, φ.
- **Truth realism:** traffic comes from a *train-level* movement generator (trains on routes with schedules and meets). That is a different model class from the inference GMRF, which guards against the inverse crime.
- **Source simulators:**
  - Form 71: block-copy plus vintage batches (calibrated to T-014);
  - Form 54: preferential sampling;
  - NEI: even split and length allocation;
  - R-1: exact aggregation;
  - PUWS: stratified sampling and masking;
  - OSM: thinning correlated with region;
  - EP 724: yard dwell from the yard model.
- **Misspecification variants (mandatory):** wrong W prior; a missing junction; a NEI vintage shift of +15% on 10% of counties; OSM p_det correlated with density; Form 54 convention flipped for one railroad.
- **Sealing:** truth is readable only by the scoring harness (PO-B4-06, mirroring GATE-GEN-01).

### 9.7 Evidence-colour ceilings per output

**Rule (DESIGN).** Every derived quantity carries `EvidenceColour × About`, with About ∈ {Record, Rule, World}.
- *Verified* about **Record** means an interval-certified recomputation of posted figures.
- *Verified* about **Rule** means a certified implication from regulation, conditional on its stated inputs.
- **World claims from public data are capped at Validated.**
- The composite colour is the weakest input colour, and the composite About is the weakest About (World < Rule < Record for claims about the world).

| Output | Ceiling without a partner | Condition | With a partner (in partner regime) |
|---|---|---|---|
| A reproduced posted figure (an R-1 line, an EP 724 cell) | Verified{lo,hi} · Record | R0 identity passes | same |
| System aggregates (GTM, train-miles) | Validated · World (regime "as-reported") | Parity plus discrepancy register < 5% | same |
| County Class I GTM, 2022 | Validated · World | T-003 passes (Form 54 in single-carrier counties) | same |
| County GTM, other years | Estimated | — | Validated |
| Segment density class | Validated in R-SC; Estimated elsewhere | GATE-B4-HOLD-01 | Validated |
| Segment MGT (continuous) | Estimated; Validated in R-SC only if MALE ≤ 0.35 | GATE-B4-HOLD-01 | Validated |
| Segment trains/day (total) | Estimated; Validated in R-SC if GATE-B4-HOLD-02 | — | Validated |
| Trains/day by type | Estimated (prior-dominated) | — | Validated |
| Operator split on shared track | **Refused** (FRR-REF-202), except at EIS points: Estimated | — | Validated |
| Direction split | Refused by default; Estimated on request | — | Validated |
| Named-yard weekly dwell model | Validated | GATE-B4-PROSP-01 | Validated |
| Dwell at other yards | Estimated | — | Validated |
| Siding existence, location, length | Estimated (detection-modelled) | T-009 | Validated |
| Control method | Estimated, plus Verified · Rule lower bounds (HC-2, HC-3) | — | Validated |
| Track class | Estimated, plus Verified · Rule lower bound from speed (HC-1) | — | Validated |
| Grade | Validated (3DEP QL2 regime) | Conflation QA | same |
| OD flows | Estimated{design-based} | — | — |
| Simulated KPIs of a real carrier | Weakest input, so Estimated at best | — | Validated in the partner regime |
| Agent policy fitness for real operations | **no claim** (`reality: no-claim`) | — | Requires partner validation plus the human authorization envelope (U03) |

### 9.8 Ingestion architecture (Manifest)

**Layout (DESIGN).**
```
data/registry/sources/<source_id>.toml      one per source (schema below)
data/registry/deny/<class>.toml              excluded classes (E093); registry refuses matches
data/registry/roles/<roleplan_id>.toml       source-role partition per method version
store/<lane>/raw/<blake3>                    content-addressed raw bytes, per licence lane
store/<lane>/canon/<table_digest>            canonical typed tables
store/snapshots.jsonl                        append-only snapshot log (anchors)
store/drift/<snapshot_id>.json               drift reports
inbox/manual/<source_id>/                    human-acquired files awaiting registration
```
The lanes are separate directories and separate databases. There are no cross-lane joins in the PD lane.

**Source record (DESIGN).**
```rust
struct SourceRecord {
    id: SourceId,                       // e.g. "S-FRA-F71"
    title: String, publisher: Publisher, jurisdiction: Jurisdiction, // US | CA | MX | NA
    layers: Vec<Layer>,                 // Physical | Rights | Service | Traffic | Commercial (E073)
    endpoints: Vec<Endpoint>,           // url, kind: Soda|ArcGisRest|Wds|Ckan|File|Pdf|Portal
    licence: Licence,                   // PdUsGov | OglCanada2 | CcBy4 | Odbl1 | StatCanOpen
                                        // | NoExplicitLicence | CopyrightModelOnly | PartnerDua
    redistribution: RedistClass,        // R0 PD | R1 Attribution{text} | R2 ShareAlike(Odbl)
                                        // | R3 InternalOnly{reason} | R4 ModelOnly | R5 PartnerSealed
    lane: Lane,                         // derived from licence; never set by hand
    cadence: Cadence,                   // Weekly|Monthly|Quarterly|Annual|Triennial|Irregular|Frozen{since}
    vintage: VintageSemantics,          // reference period, as_of, release, revision policy,
                                        // freshness_evidence: e.g. "count vintage from history table"
    staleness_slo: Duration,            // alarm when data_period_end is older than this
    mirror: MirrorPolicy,
    schema: SchemaContract,             // columns, types, keys, granularity contracts, unit invariants
    identity_keys: Vec<FieldPath>,      // e.g. crossingid; FRAARCID (stability OPEN)
    lrs_keys: Vec<FieldPath>,           // railroad, subdivision, milepost
    quirks: Vec<Quirk>,                 // verified, each with probe evidence and date
    evidence_ceiling: ColourCeiling,    // max colour of a direct derivation
    status: SourceStatus,               // Active | Frozen{since} | Migrating{to, deadline}
                                        // | Quarantined{snapshot} | Retired
    exclusion_attestation: Attestation, // checked against data/registry/deny (E093)
}
enum MirrorPolicy {
    DirectOnly,
    MirrorAllowed { serve_public: bool },            // licence permits redistribution
    ManualAcquisition { instructions: String },      // a human downloads; never evade bot controls
    MultiSource { primary: SourceId, mirrors: Vec<SourceId>, crosswalk: CrosswalkId },
    ArchiveBeforeDeadline { deadline: Date },        // e.g. EP 724 workbook, 2026-12-31
}
```

**Snapshot and provenance (DESIGN).**
```rust
struct Snapshot {
    id: SnapshotId,                    // BLAKE3 over the canonical manifest bytes
    source: SourceId, retrieved_at: Timestamp,
    retrieval: Retrieval,              // Automated{client, http: HttpMeta{etag, last_modified, status, len}}
                                       // | Manual{operator_role, attestation, browser: bool}
    raw: Vec<BlobRef>,                 // {sha256 (interop), blake3 (CAS), bytes}
    upstream: UpstreamMeta,            // Socrata rowsUpdatedAt; ArcGIS lastEditDate; WDS releaseTime
    data_period: Interval,             // what the data covers (not when it was "updated")
    canonical: Option<TableDigest>,    // {schema_fp, row_count, key_set_digest, merkle_root over
                                       //  sorted (key, row_hash) → row order never changes digests}
    parser: ParserVersion,
    drift: DriftVerdict,               // Accept | AcceptWithNotice | Quarantine
    taint: TaintSet,
}
```
- Mining's split is retained: BLAKE3 for content, SHA-256 for chains and interop (mining L592).
- Every derived claim cites `{snapshot ids, segmentation id, RolePlan id, method card, seed, D-class}`.
- As-of replay is bit-identical under D0/D1 (PO-B4-05).

**Drift detection (DESIGN).** These come straight from what today's probes found.

| Detector | Detects | Today's example | Action |
|---|---|---|---|
| D1 schema | Columns added, removed, renamed or retyped; fingerprint change | — | Quarantine |
| D2 identity | Entity code sets change | CP and KCS → CPKC, 2025-05-02 (P7) | Notice; crosswalk required before use |
| D3 granularity | The granularity contract is violated | Form 55 asserts "Class I: 1 county (HQ)" (P5) | Notice; block spatial use |
| D4 semantic | Fill rates, quantile sketches and category frequencies shift; scored by e-process over snapshots, alarm at e > 20 | — | Notice or quarantine |
| D5 unit | Magnitude invariants break | R-1 720×miles vs 755 GTM (P8) | Quarantine |
| D6 vintage | `data_period` end lags "updated" metadata | StatCan 23-10-0274 ends 2023-04 (P10) | Status `Frozen` |
| D7 location | Endpoint 3xx, 403, 404 or a migration notice | EP 724 → STB ODP (E086); ATTRAPI 403 (R5:145) | Migration workflow |
| D8 re-stamp | Revision advances without a content change | Form 71 "Date Change Only" (P2) | Freshness **not** updated |

On quarantine, derived products stay pinned to the last good snapshot until a human reviews the change. There is no silent recalibration (mining §20.5 safeguard).

**Licence lanes and taint (DESIGN).**

| Lane | Contents | Publishable as |
|---|---|---|
| `pd` | US federal (NARN, Form 71/54/55, R-1, EP 724, PUWS, NEI, 3DEP, NAIP, eCFR) | Anything |
| `attr` | OGL-Canada, StatCan, CC BY 4.0 (ATTRAPI, Iowa DOT) | Anything, with attribution strings carried in the product |
| `odbl` | OSM, Overture rail, and every conflation or derivative table that read them | ODbL databases; Produced Works with attribution (R5:120) |
| `internal` | No explicit licence (Quorum GMODS), Railinc-derived port dashboards, Amtrak GTFS until its terms are checked | Not redistributed; derived facts only after review |
| `model-only` | GCOR and NORAC (E096): our paraphrased rule models, never the text | Our models only |
| `partner` | Design-partner data under a data-use agreement | Never public; sealed holdout first |

```rust
struct TaintSet(BTreeSet<Taint>);   // Odbl | Attribution(id) | Internal(src) | Partner(id)
// propagation: taint(output) = ∪ taint(inputs); lane(output) = most restrictive lane of taint
// publishing to `pd` requires taint ⊆ {} ; a database product with Odbl taint is ODbL-licensed
```
**Consequence the plan must accept.** The richest twin (with OSM sidings and switches) is an ODbL database. The plan therefore builds two:
- a **PD-clean twin**: NARN plus federal data, inference run without OSM;
- an **ODbL twin**.

Whether model *parameters* fitted on OSM are a derivative database is a legal question (OPEN-B4-08). The default is conservative: they are tainted.

**Mirror rules (DESIGN).**
- Never evade access controls: no user-agent spoofing to defeat bot managers, no CAPTCHA solving.
- ATTRAPI's 403 is handled by `ManualAcquisition`. A human downloads in a browser; the file goes to `inbox/manual/`; the snapshot records `Retrieval::Manual`; the content hash is then mirrored under CC BY 4.0 with attribution.
- Equivalence across mirrors requires cell-level equality on overlapping keys (T-013), not just matching titles.

**Initial registry rows (DESIGN; quirks verified today where marked).**

| id | Source | Lane / redistribution | Cadence; vintage semantics | Access; mirror | Load-bearing quirk | Direct-derivation ceiling |
|---|---|---|---|---|---|---|
| S-NARN-L / -N | NTAD NARN lines and nodes | pd / R0 | Irregular (2026-10-19) | ArcGIS REST, 2,000 per page; MirrorAllowed | TRACKS main only; FRAARCID stability OPEN-B4-13 | Validated (topology) |
| S-NTAD-MP, -BR, -YD | Mileposts, bridges (2022), yards | pd / R0 | Irregular | ArcGIS; MirrorAllowed | No owner on mileposts; no bridge condition | Validated |
| S-FRA-F71 | Form 71 current `m2f8-22s6` | pd / R0 | Daily rows; **count vintage from S-FRA-F71H** | SODA; MirrorAllowed | "Date Change Only"; block-copy; 15% HC-2 contradiction (P2–P4, P13) | as-reported points |
| S-FRA-F71H | Form 71 history `vhwz-raag` | pd / R0 | Daily | SODA | Source of count vintage | — |
| S-FRA-F54 | Form 54 `85tf-25kj` | pd / R0 | Monthly | SODA | Preferential sampling; track vs route convention OPEN | as-reported points |
| S-FRA-F55 | Form 55 `8wvp-gjhh` | pd / R0 | Monthly; **6-year rolling view** | SODA; ArchiveBeforeDeadline(yearly) | **Class I at HQ county** (P5) | Validated (system × month) |
| S-STB-R1 | R-1 per Class I | pd / R0 | Annual | xlsx; MirrorAllowed | 720 per track-mile; non-US operations note | Verified·Record / Validated·World |
| S-STB-EP724 | EP 724 workbooks | pd / R0 | Weekly; **ends after 2026-12-31** | xlsx; ArchiveBeforeDeadline(2026-12-31) | ~70 named yards; CP/KCS → CPKC | Validated (yard × week) |
| S-STB-ODP | STB Open Data Portal | pd (OPEN) | Weekly (after 2027) | Portal; MultiSource(primary) | Coverage OPEN-B4-07 | — |
| S-USDA-AGT | AgTransport mirrors (`9z94-b4fw`, `2wy9-nmz4`, …) | pd / R0 | Weekly (updated 2026-11-19) | SODA; mirror of S-STB-EP724 | Identity drift (P7) | as primary |
| S-STB-PUWS | Public Use Waybill 2024 | pd / R0 | Annual | File | Revenue masked; routing not public | Estimated{design} |
| S-STB-FCS / CARSSTATE / URCS | Commodity statistics and costs | pd / R0 | Quarterly / annual | xlsx | — | Validated (system) |
| S-EPA-NEI23R | NEI 2023 rail county-SCC and method PDF (sha256 `15959160…`) | pd / R0 | Triennial; **MGT 2022** | File | Even split; Class II/III by length (P9) | Validated (county, Class I) |
| S-WSDOT-FGTS | FGTS rail tiers | attr? (OPEN-B4-05) | Irregular (2025-12-15) | ArcGIS | Units OPEN | Validate role |
| S-STB-DOCKET | Abandonment and EIS documents | pd / R0 (cite) | Irregular | ManualAcquisition | Base-year semantics | Validate role |
| S-OSM | Geofabrik NA extracts | **odbl** / R2 | Daily | MirrorAllowed under ODbL | Sparse signals; p_det varies | Estimated |
| S-OVERTURE-RAIL | Overture transportation (rail) | **odbl** / R2 | Monthly | GeoParquet | OSM-derived | Estimated |
| S-USGS-3DEP, S-NAIP | Lidar, DEMs, imagery | pd / R0 | Irregular | TNM API | Grade, not superelevation | Validated (grade) |
| S-ECFR | 49 CFR parts | pd / R0 | Daily | eCFR API (compression required, P14) | — | Verified·Rule |
| S-TC-GCI | TC Grade Crossings Inventory | attr / R1 (OGL-Canada) | Annual; **2023 update** | CKAN → blob redirect | `Trains Daily`, `Rank` (P12) | as-reported points |
| S-STATCAN-* | 23-10-0216 / 0062 / 0063 / 0055… | attr / R1 | Monthly / annual | WDS | **0274 Frozen 2023-04-01** (P10) | Validated (system) |
| S-NRCAN-NRWN | NRWN | attr / R1 | **Frozen 2019** | File | — | Estimated |
| S-QUORUM | Grain Monitoring | **internal** / R3 | Weekly | File | No explicit licence | internal |
| S-ATTRAPI-RFN | Red Ferroviaria Nacional | attr / R1 (CC BY 4.0) | Irregular (2025 layers) | **ManualAcquisition** (403) | — | Validated (topology) |
| S-ATTRAPI-MON | Monthly tonnes, tonne-km, O-D | attr / R1 | Monthly (to 2026-09) | ManualAcquisition (Google Drive links) | Links may break | Validated (operator) |
| S-AMTRAK-GTFS | Static GTFS | internal until terms checked | Irregular | File | — | Estimated (passenger slots) |

**Deny-list (`data/registry/deny/`, DESIGN; E093).** The registry refuses (FRR-REF-210) any source whose kind matches one of these classes, and the refusal has its own test:
- `X-RADIO`: intercepted ATCS, PTC 220 MHz, EOT/HOT or voice.
- `X-AEI-SELF`: self-deployed AEI readers.
- `X-SSI`: 49 CFR 15/1520, 172.820, 174.312, AskRail.
- `X-STB-CONF-WAYBILL`: the confidential waybill.
- `X-FRA-MGT`: the confidential layer itself.
- `X-LEAK`: leaked timetables, track charts, special instructions.
- `X-RAILINC`: Railinc and UMLER data.
- `X-PORTAL-SCRAPE`: scraped customer portals.
- `X-AMTRAKER`: the decrypted Amtrak feed.
- `X-ROW-FIELD`: trespass or drone collection over rights-of-way and yards.

**Reconstruction-disclosure policy (DESIGN default, owner to confirm: OPEN-B4-09).** Yard Check approximates a confidential federal layer (FRA MGT) from public aggregates. That is legal inference from published data, but the product must not pass for the layer.
- Public outputs default to density class and county GTM, with intervals.
- Every output is labelled "franken_railroads estimate; not FRA data".
- Outputs are never combined with hazmat or vulnerability overlays.
- Continuous segment MGT stays internal or gym-only unless the owner approves.

### 9.9 Design partner: when necessary, and what its data buys

**Decision rule (DESIGN, GATE-B4-PARTNER).** A product puts partner acquisition on its own critical path iff both hold:
1. After the public calibration, its *decision functional* has δ < 0.25.
2. Test-Track VOI (T-012) shows the partner subset flips that decision with probability ≥ 0.2.

No milestone before M3 may depend on partner data (loss #2; mining §34.4 fallback discipline).

| Product (E067 rank) | Decision functional | Public δ (expected, HYPOTHESIS) | Partner needed? | What partner data buys |
|---|---|---|---|---|
| Network and corridor intelligence | County GTM, density class, corridor rank | high (R-SC) | No | A sealed regional holdout: Estimated → Validated in regime, and a transfer-error estimate |
| Industrial prospecting (#3) | Spur and shipper candidates | n/a (FRS, TRI, ERDC) | No | Hit-rate labels |
| Capacity screening (#8) | Siding spacing, N, control method | partial | Helpful | Track charts for one territory: OSM p_det truth, ε_sig, speed change points |
| ETA and missed connections (#1) | Car-event timing | ≈ 0 | **Yes** | Car events and trip plans; the only route to ETA |
| Yard blocking and train planning (#6) | Block plan, yard capacity | weak | **Yes** | Hump and bowl data, block plans |
| Maintenance prioritization (#4) | Defect and inspection state | ≈ 0 (waiver dockets only) | **Yes** | Geometry car and inspection history |
| Dispatch and recovery (#10) | Meets, signals, delays | ≈ 0 | **Yes** | Dispatch logs: capacity–delay curve calibration |

**Protocol on arrival (DESIGN).**
1. The partner's data enters the `partner` lane.
2. Its territory becomes a **sealed holdout first**, scored once per registered method version (L5).
3. It enters calibration only afterwards, with a new RolePlan.
4. Results from the partner regime never flow into public products (taint).

### 9.10 Proof obligations, gates, kills

| ID | Obligation or threshold | Claim type | When |
|---|---|---|---|
| PO-B4-01 Registry closure | Every derived claim's input closure resolves to registered snapshots; no unregistered bytes | — | From commit 1 |
| PO-B4-02 Taint monotonicity | Taint never shrinks along the derivation DAG; no Odbl, Internal or Partner taint in `pd` outputs | — | From commit 1 |
| PO-B4-03 Exclusion | Registering a deny-listed class fails with FRR-REF-210 (tested) | — | From commit 1 |
| PO-B4-04 No colour laundering | colour(out) ≤ min(colour(inputs), method ceiling); World claims never Verified | — | M1 |
| PO-B4-05 As-of replay | A calibration at anchor t is bit-identical (D0/D1) after later snapshots arrive | — | M1 |
| PO-B4-06 Sealed truth | Test Track truth is readable only by the scoring harness; CI fails otherwise (mirrors GATE-GEN-01) | Known answers | M1 |
| PO-B4-07 Refusal | δ < 0.25 ⇒ FRR-REF-201; a shared-track operator split ⇒ FRR-REF-202 | — | M1 |
| PO-B4-08 Parity | The R0 identities in T-002 hold for every ingested carrier-year | Parity | M1 |
| PO-B4-09 Role partition | No validation claim cites a source in the same run's Calibrate role | — | M1 |
| GATE-B4-PARITY-01 | R-1 720×miles = 755 GTM within 0.1% for 6 Class Is × ≥ 5 years; the discrepancy register is populated for Form 55 vs 755 and NARN vs 700 | Parity | M1 |
| GATE-B4-SYN-01 | Over ≥ 50 Test Track worlds plus the misspecified variants: 80% PI coverage of segment log X in [0.75, 0.85] in R-SC; SBC uniform (χ² p > 0.01); ≥ 95% of seeded degenerate pairs refused; misspecification detected in ≥ 4 of 5 variants | Known answers | M1 |
| GATE-B4-HOLD-01 | Leave-one-state-out, Form 54 densities, Class I main, R-SC: MALE ≤ 0.35; 80% coverage in [0.72, 0.88]; class accuracy ≥ 0.65; beats max(B0, B1, B2) MALE by ≥ 15% | Reconciliation | M2 |
| GATE-B4-HOLD-02 | EIS anchors (n ≥ 30): trains/day MALE ≤ 0.4; 80% coverage in [0.70, 0.90] | Reconciliation | M2 |
| GATE-B4-PROSP-01 | ≥ 26 weeks of registered EP 724 dwell forecasts at named yards: CRPS skill ≥ 0.1 vs seasonal-naive; 80% coverage in [0.72, 0.88] | Reconciliation (prospective) | M2 |
| GATE-B4-EP724-XWALK | All EP 724 workbooks archived by **2026-12-31**; ≥ 95% of overlapping cells equal across workbook, AgTransport and ODP by **2027-01-31** | Parity | **Now** |
| GATE-B4-LIC-01 | CI proves PO-B4-02 on the full derivation DAG; the PD-clean twin builds without OSM | — | M1 |
| GATE-B4-DRIFT-01 | Every source has a schema contract and sketches; injected drifts are 100% detected (column rename, ×1000 units, Form 55-style granularity collapse, identity rename, re-stamp without change) | — | M1 |
| GATE-B4-PARTNER | At month 9: the identifiability map plus T-012 decide, per product, whether partner data is critical-path (§9.9) | — | Month 9 |
| ✖ KILL-B4-01 | GATE-B4-HOLD-01 MALE > 0.7, or no beat over baselines. **Fallback:** kill continuous segment MGT output; ship density class + county + system only. | — | M2 |
| ✖ KILL-B4-02 | Class accuracy < 0.5 in R-SC. **Fallback:** no segment-level traffic outputs at all; county and corridor aggregates only (the H-002 world). The gym keeps synthetic traffic with `reality: no-claim`. | — | M2 |
| ✖ KILL-B4-03 | T-014: Form 71 leave-one-out neighbour skill ≤ subdivision median on ≥ 60% of subdivisions. **Fallback:** Form 71 counts enter only as ordinal bands. | — | M1 |
| ✖ KILL-B4-04 | T-011: routed ATTRAPI O-D tonne-km misses reported operator tonne-km by > 20%. **Fallback:** Mexico segment flows Estimated only; drop AN-008. | — | M2 |
| ✖ KILL-B4-05 | Test Track realism: rendered public observables (Form 71 adjacent-disagreement rate, NEI county distribution shape, Form 54 density histogram) differ from the real ones by KS D > 0.15. **Fallback:** retune the generator; no GATE-B4-SYN result counts until fixed. | — | M1 |
| ✖ KILL-B4-06 | H-007: the joint Fieldbook model's interval score on the NAIP audit is not better than H-006 rules + H-005 learner by ≥ 10%. **Fallback:** ship the simpler stack with explicit source error rates, and drop ensemble coupling. | — | M2 |

### 9.11 Galaxy-brain cards

**GB-1 — Why density class is robust while continuous MGT is not.**
- **Equation:** X = 365 · N · W / 10⁶ (MGT per route). Per-track class uses X / tracks.
- **Substituted (illustrative):**
  - N = 60 trains/day (Emporia mode, P3);
  - W = 8,040 t (BNSF system, P8);
  - X = 365 × 60 × 8,040 / 10⁶ = **176 MGT** per route, **88** per track on double track.
  - The class A floor is 20.
  - Even with W at its 3.5× spread low end (2,876 t, way-train mix), per-track density is 31: still class A.
- **Intuition.** The bins are wide (A starts at 20 MGT, B at 5, C at 1). The W uncertainty (log-SD about 0.4) is smaller than the log-distance to a bin edge on most dense segments. Class survives; the decimal does not.
- **Assumptions:** A-001, A-002 (per-track convention), equal loading on double track.
- **What would flip it:** segments near 20 MGT per track, where a convention error (route vs track) moves exactly one class; or a unit-train-dominated branch with few trains.

**GB-2 — NEI inversion.**
- **Equation:** G_c = E_c · 907,185 / (EF · κ̄_c).
- **Substituted (illustrative county):**
  - E_CO₂ = 50,000 short tons/yr;
  - F_c = 50,000 × 89.38 = 4.469 × 10⁶ gal;
  - κ̄ = 9.92 × 10⁻⁴ gal/GTM (BNSF 2025, P8);
  - G_c = **4.50 × 10⁹ GTM**.
  - On 30 route-miles of one line, X = 150 MGT.
- **Intuition.** EPA ran the confidential layer through a *linear* allocation with one national emission factor per pollutant. The county totals are therefore linear integrals of the hidden field, which is the best spatial constraint available for free.
- **Assumptions:** A-003, A-004; MGT vintage 2022; Class I only.
- **What would flip it:**
  - EPA changes method or loses Class I permission for the next inventory (single point of failure; registry watch);
  - county CO₂ and NOx are absent from the public file (OPEN-B4-03);
  - κ heterogeneity is larger than ±15%.

**GB-3 — The identifiability count.**
- **Equation:** δ(φ) = 1 − aᵀ(Q + HᵀR⁻¹H)⁻¹a / aᵀQ⁻¹a.
- **Substituted (illustrative, A-005):**
  - |S| ≈ 12,000 segments;
  - effective Form 71 blocks ≈ 0.5 |S| = 6,000;
  - NEI rows = 2,110.

  For totals X_s on segments with fresh crossings, δ ≈ 0.8. For the unit-train share π_unit on the same segments, δ ≈ 0.2, because only R-1 system by-type totals and PUWS routing touch it. For ρ on a shared segment, δ ≈ 0: no row touches it.
- **Intuition.** Data does not run out uniformly. It runs out along specific directions in parameter space, and those directions are known in advance from how each source was built.
- **Assumptions:** linearization at the mode; segment length 5–10 mi.
- **What would flip it:** fresh EIS-style anchors on shared track (raises ρ's δ locally); a public train-type split at crossings (`typeoftrainservice` fields could add mix information, OPEN-B4-16).

**GB-4 — What a design partner is worth for a corridor decision.**
- **Equation:**
  - P(wrong) = Φ(−|μ − log X*| / σ);
  - EVPI ≈ P(wrong) × L.
- **Substituted (illustrative):**
  - siding-addition threshold X* with μ − log X* = 0.3;
  - public σ = 0.6 → P(wrong) = Φ(−0.5) = 0.31;
  - partner σ = 0.05 → P(wrong) ≈ 0;
  - with L = $2M per wrong call, EVPI ≈ **$0.62M per decision near threshold**.
  - With μ − log X* = 1.5, P(wrong) = Φ(−2.5) = 0.006 and EVPI ≈ $12k.
- **Intuition.** Partner data pays where public posteriors straddle a decision threshold, not uniformly. `frr-ident` can list those segments before any partner conversation.
- **Assumptions:** Gaussian log posterior; a symmetric loss.
- **What would flip it:** decisions with asymmetric loss (safety), or ones that are insensitive to X (F-Q1).

### 9.12 OPEN items (cheapest resolving step)

| ID | Question | Cheapest step |
|---|---|---|
| OPEN-B4-01 | Form 71 "Date Change Only" and `revisiondate` semantics | Read field reference `6phk-249c` and the FRA Form 71 instructions (1 h) |
| OPEN-B4-02 | R-1 720 scope (does it include tenant traffic on the respondent's track?) and Form 54 per-track vs per-route density | Read the R-1 720 instructions; fit the convention bit c_r in T-003 (2 h plus T-003) |
| OPEN-B4-03 | Does the public NEI county-SCC file include CO₂ (or NOx) for SCC 2285002006? Did NEI 2017 and 2020 also use MGT (a multi-year panel)? | Download the NEI 2023 nonpoint county file; read the 2020 rail method (½ d) |
| OPEN-B4-04 | The κ_r anchor: FRA-layer MGTM vs R-1 GTM per railroad | Estimated inside T-003 |
| OPEN-B4-05 | WSDOT FGTS tonnage units (gross or net, annual) and licence | Read the layer metadata (1 h) |
| OPEN-B4-06 | OSM siding completeness per Class I vs R-1 700 | Geofabrik extract plus a length sum (1 d; T-009) |
| OPEN-B4-07 | STB Open Data Portal: EP 724 series coverage after 2026-12-31, API, licence | Probe opendata.stb.gov **now** (½ d; urgent) |
| OPEN-B4-08 | Are posteriors or parameters fitted on OSM an ODbL derivative database? | Owner and legal decision; the conservative default stands |
| OPEN-B4-09 | Reconstruction-disclosure policy for link-level MGT-like estimates | Owner decision; the default in §9.8 stands |
| OPEN-B4-10 | A Canadian density proxy (Locomotive Emissions Monitoring reports, provincial inventories) | Search the RAC and ECCC publication lists (½ d) |
| OPEN-B4-11 | The share of total tonnes covered by ATTRAPI O-D pairs (T-011 potency) | Manual download and sum (½ d) |
| OPEN-B4-12 | Do the Emporia vintage and block-copy findings generalize? | T-014 (1 d) |
| OPEN-B4-13 | FRAARCID identity stability across NARN vintages | Diff two vintages (BTS archive or DataLumos) (½ d) |
| OPEN-B4-14 | PUWS `distance` field semantics and the BEA-region geography | Read the PUWS record layout (½ d) |
| OPEN-B4-15 | TC GCI vintage, and what `Rank` means (if it is risk-ranked, it falls under the publication policy) | Read the preamble PDF (1 h) |
| OPEN-B4-16 | Can Form 71 `typeoftrainservice1–6` and `numberpassengertrainperday` give train-type mix at points? | Fill-rate query on m2f8 (1 h) |

### 9.13 Proposed vocabulary and MOR amendments (not silently adopted)

- **Amend E085.** "Form 55 (`8wvp-gjhh`, a 6-year rolling view) reports Class I railroads at their HQ county. It is a monthly *system* train-miles series, not a spatial measure (B4 P5)."
- **Amend E084.** "NEI splits link MGT evenly among Class I operators. Class II/III fuel is allocated by length. The proxy is Class I only, vintage 2022 (B4 P9)."
- **Add.**
  - "Form 71 count vintage ≠ revision date. Derive it from `vhwz-raag` (B4 P4)."
  - "TC Grade Crossings Inventory carries `Trains Daily` (2023 update) (B4 P12)."
  - "R-1 720 × miles = 755 GTM (B4 P8)."
- **Vocabulary.**
  - Qualify the evidence colours with `About ∈ {Record, Rule, World}`; World claims from public data are capped at Validated.
  - Add the knowledge states of §9.5.
  - Add "data share δ" and the regime names R-SC/R-SH/R-NC/R-SL/R-CA/R-MX.
  - Add "RolePlan" (Calibrate / Validate / Monitor).
  - Codenames Manifest, Fieldbook, Yard Check, Test Track (owner may rename).

---

## 10. Residual risk and self-critique

**Where I am least sure.**
1. **Probe breadth.** The block-copy and vintage findings (P3, P4) come from one BNSF subdivision. If other carriers refresh counts annually, KILL-B4-03 is far from firing, and H-001's regime grows. T-014 is a one-day fix and should run first.
2. **The NEI single point of failure.** The design leans on one inventory built with one vintage of a confidential layer, published under the railroads' permission. If NEI 2026 does not repeat the method, the spatial anchor ages with no replacement. Mitigation: archive now; Form 54 provides a slower, independent refresh. But the regime R-SC colour could decay to Estimated by about 2029.
3. **Independence of "out-of-family" holdouts.** NEI and Form 54 are both ultimately railroad-reported density. Their *errors* differ (EPA's allocation vs per-accident reporting), but a shared upstream bias would not show up when one is checked against the other. That is why the RolePlan puts EIS, WSDOT and NAIP, which have different upstreams, in the sealed Validate role. Even EIS counts are railroad-supplied.
4. **The TARGET thresholds** (MALE 0.35, class accuracy 0.65, δ cut-offs 0.25 and 0.75) are judgment, not measurement. They should be re-set from Test Track before any real-data gate is scored, and frozen in a registered RolePlan before seeing holdout results.
5. **Inverse crime.** Test Track's truth comes from the same priors that inference uses. The train-level generator mitigates this, but a reviewer will rightly ask for a generator family that the inference team did not write.
6. **Interpretation of P13.** The 15% "unsignalled ≥50 mph" share mixes legal PTC-only territory with error. I cannot split them without PTC line lists, and I deliberately do not infer hazmat routes. So ε_sig may stay weakly identified.
7. **Mexico (AN-008)** is a hypothesis built on the structure of ATTRAPI's tables, not on data I loaded today (403).

**What a hostile reviewer from another model family would attack first.**
- **"Yard Check is not a truth signal; it is consistency with aggregates you also fit."** Answer: the RolePlan partition, sealed EIS/WSDOT/NAIP sets, and prospective scoring. The attack lands on any run that breaks PO-B4-09, so that obligation must be CI-enforced, not policy.
- **"You reconstruct a confidential federal layer and call it legal."** Answer: inference from EPA-published aggregates; the default disclosure policy (§9.8) and OPEN-B4-09. The owner must decide before anything is published.
- **"The ODbL two-twin design doubles the work."** It does. The alternative, a single ODbL twin, makes every public product share-alike. That is an expensive-to-reverse choice the owner should make knowingly.
- **"Form 55 was a cheap check; why did the evidence base get it wrong?"** R5 described the dataset's columns, not its fill pattern. Every registry quirk should carry a probe like P5 before it is frozen (GATE-B4-DRIFT-01 enforces the contract thereafter).
