# B6 — Physical assets, degradation, maintenance and the frankensim / materials-database extension (Brenner pass)

- Session: RS-20261127-franken-railroads · Pass: **B6** · Mode: fresh-question · Tier T4.
- Inputs read: `planning/brenner/BRIEF.md`; `MOR_CASE.md` (E001–E102, U01–U07); `planning/research/R1_frankensim_survey.md`, R2, R5 (targeted), `deep-research-results-chatgpt.md` (DR, targeted greps); franken_mining plan §13.9–13.10 (lines 1885–1976) and §16.5 (lines 2855–2889).
- frankensim read-only at HEAD `6638c9d303` (2026-11-27 18:22, "kitchen-web: hood figure…"). R1 surveyed `fa79f7eb05`, so HEAD has moved one or more commits since R1. Files read: `crates/fs-tribo/{CONTRACT.md, src/partial_slip.rs, src/lib.rs §ArchardLaw}`; `crates/fs-material/src/fatigue.rs` and `fatigue/*`; `crates/fs-solid/src/{moving_load,stability,continuation,prestress,beamcol,bridge}.rs` (headers); `crates/fs-matdb/CONTRACT.md` (purpose, no-claim); `docs/MATERIAL_DATA_EXPANSION_PLAN.md` (§Materials, §Delivery); `data/matdb/seed-v1` (licence tally, sample manifests); `data/matdb/kitchen-v1` (one pack); `kitchen-claims.json`; `crates/fs-scenario/src/kitchen.rs` (header); `data/kitchens/descriptions/*/status.json` and `unknowns.tsv` (one each); `AGENTS.md:233-300`; `enumeration-ratchet.json`; `capability-maturity.json`; bead `frankensim-rc-1109-root-3gc12.8.3`.
- Nothing was built. Only this file was written. Scratch arithmetic is in `…/scratchpad/B6/arith.txt`.
- Labels: **FACT** (cited), **DESIGN**, **HYPOTHESIS**, **TARGET**, **OPEN**. **[U]** marks domain knowledge I did not re-verify in this pass. All galaxy-brain values are **illustrative**.

---

## 0. Verdict in one screen

| # | Hypothesis | State | Role in the plan |
|---|---|---|---|
| H-001 | Physics-first: model all degradation bottom-up with frankensim laws, and land the rail laws upstream first | **REFUTED as a programme** | Its physics survives only as *offline response-surface generators* inside H-003 |
| H-002 | Empirical-first: MGT life curves and survival models only, in-repo | **SUPERSEDED** | Default model class for the physics-poor phenomena (ties, turnouts, wheels and bearings, locomotives), inside H-003 |
| H-003 | Third alternative: physics-informed empirical cards. Physics sets regime, scaling and growth life offline; data sets levels; the runtime evaluates cards and kernels only | **CONFIRMED-PROVISIONAL** | Core design. KILL-PHYS-GYM can demote physics to explanation only |
| H-004 | Posture: frankensim is extended now with *data plus oracle tests on existing leaf laws*. New rail laws live in-repo first and go upstream after the Component contract freezes | **CONFIRMED-PROVISIONAL** | Upstream contribution list FD-FSIM-RAIL-01…12 |
| H-005 | Condition-state Markov chains (bridge-management style) are enough for the gym | **SUPERSEDED** | Kept as the *planner interface*: H-003 exports transition kernels over hidden-state grids |
| H-006 | Fuel/energy, not track degradation, is the phenomenon that moves the most money | **DEFERRED (T-001), level-split** | Fuel is service-layer physics. It is ranked here and handed to the service pass |
| H-007 | The licence wall (E025) is the binding constraint on a rail materials corpus | **REFUTED** | The binding constraints are (a) delivery step 3 (a physical consumer exists) and (b) the absence of public asset-population data |

**Recommended design (DESIGN), in three tiers:**
1. **Tier M, material and interface data.** A `rail-v1` corpus in frankensim manifest format, authored in this repo. It is validated with frankensim's own pack compiler, run as an external *tool* (no Cargo edge). It is offered upstream as data-only patches, which the current frankensim work menu accepts.
2. **Tier P, physics generators run offline.** In-repo `frr-wheelrail`, `frr-track` and `frr-fatigue`:
   - lifted frankensim fatigue laws;
   - re-implemented Hertz/Archard;
   - new creep, shakedown, beam-on-foundation and CWR-buckling laws;
   - a grid of response surfaces with receipts.
3. **Tier C, degradation cards evaluated at runtime.** `frr-degrade` cards plus `frr-mow` inspection and maintenance processes. They emit state, risk rates, slow orders, track-time demand and capex/opex events to the service, commercial and accounting layers, and transition kernels to the planner and the gym.

---

## 1. Question of record (Q-001)

**Question.** Which physical degradation phenomena actually move money and safety for North American freight-rail assets? For each, which model class (physics, empirical, hybrid) gives decision-useful predictions from licence-clean, obtainable data? Which parts belong upstream in frankensim (generic laws, Components, rail-v1 packs) and which inside franken_railroads? How does maintenance planning turn those models into capital, commercial and gym decisions?

**Why it is pivotal (plan decisions that change):**
- whether frankensim extension sits on the M0–M2 critical path (loss #3, substrate stall);
- the asset and maintenance crate map (`frr-asset`, `frr-degrade`, `frr-mow`, `frr-wheelrail`, `frr-track`, `frr-fatigue`);
- what "really leverage and expand on frankensim's materials database" (E003) concretely commits to (loss #5, under-ambition);
- the gym's maintenance action and observation spaces;
- which data acquisitions start in month 1 (loss #2, data dead end).

**Falsifier of the question (it is mis-posed if…):**
- (Q-F1) T-001 shows that degradation-driven spend is small, specifically maintenance-of-way plus degradation-driven maintenance-of-equipment plus track/structure renewal capex below 10% of US Class I (opex + capex). Separately, T-002 shows that track- and equipment-caused derailments are below 30% of derailment cost. Under those results degradation is a fixed cost line, and B6 collapses into one parameter.
- (Q-F2) No free source anchors any card's *level* within a factor of 3 at system scale. The anchors that fail would be R-1 renewal quantities, 213.237 failure targets and Form 54 rates. In that case the question becomes "model nothing until a design partner exists" (E068, U05), not "which model".

**Scope.** Track (rail, welds, ties, fastenings, ballast, subgrade, geometry, CWR), turnouts, bridges, wheel and bearing hazards *as they affect the railroad*, the friction/adhesion state, inspection and maintenance processes, and their coupling to the service, commercial, accounting and gym layers.

**Out of scope.**
- Train energy, longitudinal dynamics and locomotive fleet planning. They are ranked here and handed to the service pass.
- Car-owner economics (AAR billing).
- Signals and communications assets.
- Real-time detector integration with real carriers.
- Anything under E093. In particular, no published ranking of vulnerable real bridges or segments.

---

## 2. Hypothesis slate

### H-001 — Physics-first, upstream-heavy
- **Claim.** Model every material degradation mechanism with frankensim physics, and land the generic rail laws upstream first:
  - wheel–rail creep (Kalker/FASTSIM/Polach in fs-tribo);
  - RCF (shakedown, Ekberg index, Dang Van in fs-material);
  - wear (Archard/Tγ);
  - track as a beam on a Winkler/Pasternak foundation (fs-solid);
  - CWR buckling (fs-solid stability/continuation);
  - bridge fatigue (rainflow/Miner).

  franken_railroads then consumes them.
- **Mechanism.** Physics transfers across regimes (axle load 286K→315K, new rail grades, friction management) where empirical curves cannot. frankensim's typed evidence carries uncertainty.
- **Falsifier.** Any one of the following:
  - (a) frankensim's accepted-work rules do not admit new laws on the plan's timeline;
  - (b) the required inputs (per-curve lateral forces, wheel profile populations, friction state, segment MGT) are not obtainable free (E084, E092), so the physics cannot be calibrated;
  - (c) the runtime cost of physics per segment-epoch makes gym episodes infeasible.
- **Expected evidence if true.** An existing or imminent creep, RCF or foundation law in frankensim; an open menu for new laws; public per-segment inputs.
- **Category:** architecture/model-class. **Origin:** owner value (E003). **Prior:** 0.20.

### H-002 — Empirical-first, statistical
- **Claim.** Degradation is a set of in-repo statistical cards, with frankensim used for conventions only:
  - MGT-based life curves;
  - Weibull/Cox survival on defect and accident data;
  - exponential track-quality-index (TQI) growth after tamping;
  - NHPP for repairables.
- **Mechanism.** This is how railroads plan maintenance of way (MOW) in practice: tonnage- and condition-based programs [U]. It is cheap and calibratable at the level the data exist.
- **Falsifier.** Either:
  - (a) policies the gym must explore change the load regime (heavier axles, premium rail, lubrication, longer trains), so curves fitted in-regime mis-rank actions out of regime; or
  - (b) free data cannot fit per-segment curves at all (E084, E092).
- **Expected evidence if true.** Public segment-level condition and tonnage data; decisions insensitive to regime shifts.
- **Category:** model-class. **Origin:** industry practice. **Prior:** 0.35.

### H-003 — Physics-informed empirical cards (third alternative)
- **Claim.** Both obvious answers are wrong.
  - The decisive quantities are a few *damage indices and growth lives per (load class × geometry class × friction state × material class)*:
    - wear energy Tγ;
    - surface-RCF index;
    - shakedown ratio p0/k;
    - Paris growth life N_g from a detectable to a critical defect;
    - settlement exponent on axle load;
    - CWR allowable ΔT.
  - Physics computes these *offline* on a coarse grid, with receipts.
  - They enter empirical cards as covariates and scalers. The cards' *levels* are calibrated to the public aggregates that exist: R-1 renewal quantities and slow-order miles, 213.237 service-failure targets, Form 54 cause rates, FRA/Volpe test results.
  - The runtime evaluates only cards and kernels.
- **Mechanism.** Physics carries regime transfer and sign/rank information. Data carries levels. Neither alone suffices (E084 kills per-segment fitting, and model-form error kills uncalibrated physics).
- **Falsifier.** Either:
  - (a) physics-derived scalers disagree in *sign or rank order* with published effects (lubrication, curvature, rail hardness, axle load; T-003); or
  - (b) in synthetic worlds from ≥2 truth families, a physics-informed policy does not beat an empirical-card policy out of regime (T-007 / KILL-PHYS-GYM).
- **Expected evidence if true.** Public physics references exist for the indices (FRA buckling, defect-growth and RCF reports). Aggregate calibration anchors exist. No segment-level condition data exist.
- **Category:** model-class. **Origin:** third_alternative. **Prior:** 0.40.

### H-004 — Posture: extend frankensim with data and oracles now, laws later
- **Claim.**
  - During M0–M2, the frankensim extension consists of:
    - rail-v1 *card data*;
    - *analytic/manufactured oracle tests for existing leaf laws* in rail regimes (Hertz, Archard, Paris, rainflow/Miner, the buckling pencil);
    - capability-maturity entries.
  - New rail laws (creep, shakedown/RCF index, beam on foundation, CWR buckling, resilient modulus, cumulative plastic strain) live in franken_railroads under frankensim conventions. They are offered upstream as interface/connection laws after the Component contract reaches v1.
  - Code reuse is lift-only (E012), plus a new **Tool** posture: frankensim's pack compiler is run as an external validator.
- **Mechanism.** frankensim's governance currently admits data and tests but not new laws, and it has no rail physics today. Lifting avoids the asupersync/nightly split (E021).
- **Falsifier.** Either:
  - (a) the frankensim coordinator states that new leaf laws are accepted now (then laws can go upstream earlier; the posture loosens rather than breaks); or
  - (b) rail-v1 data cannot be admitted under the frozen `matdb.pack` v8 schema without governed vocabulary changes that frankensim refuses.
- **Expected evidence if true.** Menu text; contract version below v1; liftable law files with no `fs_qty`/`Cx` imports.
- **Category:** posture/integration. **Origin:** evidence (frankensim governance). **Prior:** 0.50.

### H-005 — Condition-state Markov is enough
- **Claim.** Use 4–6 discrete condition states per asset with stationary transition matrices, as bridge-management systems do [U]. Physical models are unnecessary for the gym.
- **Mechanism.** Planners need transition probabilities, not mechanics.
- **Falsifier.** A regulatory or economic outcome depends on a continuous hidden quantity whose dynamics relative to the inspection cadence change with policy. Example: the rail service-failure rate depends on defect growth life versus the ultrasonic interval (49 CFR 213.237), which a stationary matrix cannot re-derive when the interval or load changes.
- **Category:** decision-representation. **Origin:** infrastructure asset-management practice. **Prior:** 0.30.

### H-006 — Fuel/energy dominates
- **Claim.** The biggest physics-driven money line is train fuel/energy: resistance, grade, curvature, adhesion-limited tractive effort, braking. Prioritise it over track degradation.
- **Falsifier.** T-001 shows US Class I track and structure renewal capex plus MOW opex exceeding fuel expense across 2015–2025. T-002 shows degradation-caused derailments dominate the safety cost.
- **Category:** ranking. **Origin:** economic prior (fuel ≈ 15–20% of Class I opex [U]). **Prior:** 0.35.

### H-007 — The licence wall binds
- **Claim.** AREMA/AAR/ASTM copyright (E025) makes a useful rail corpus impossible without paid sources.
- **Falsifier.** frankensim already admits attributed numerical facts from copyrighted or commercial sources, and public-domain or CC sources exist for the load-bearing rail properties.
- **Category:** data/licence. **Origin:** E025. **Prior:** 0.40.

### ⊘ Level split
- H-001, H-002 and H-003 answer the **model-class** level, per phenomenon.
- H-004 answers the **code-home/posture** level. It is compatible with H-002 or H-003 and incompatible only with H-001's "upstream first".
- H-005 answers the **planner-interface** level. It is not a rival to H-003: H-003's cards can *export* Markov kernels over hidden-state grids. Only the "stationary, physics-free" version of H-005 competes, and that is what EV-009 attacks.
- H-006 is a **ranking** claim across layers (service versus physical). Fuel is not degradation. It belongs to the service layer's train-energy model and shares only the adhesion/friction state with this pass.
- H-007 is a **data-access** claim. It can be refuted independently of every other H.

---

## 3. Opportunity matrix

Scores are 1–5. Score = (Mind × Falsify × Option) / (Cost × Ambig × Infra). Rows at or above 2.0 advance.

| Item | Mind | Falsify | Option | Cost | Ambig | Infra | Score | Advance |
|---|---|---|---|---|---|---|---|---|
| H-001 physics-first | 5 | 4 | 2 | 5 | 3 | 5 | 0.53 | no (pieces tested via T-003/4/5) |
| H-002 empirical-first | 4 | 4 | 3 | 2 | 3 | 2 | 4.0 | yes |
| H-003 hybrid | 5 | 4 | 4 | 3 | 3 | 3 | 2.96 | yes |
| H-004 posture | 5 | 5 | 4 | 1 | 2 | 1 | 50 | yes |
| H-005 Markov | 3 | 3 | 3 | 2 | 3 | 2 | 2.25 | yes (merged) |
| H-006 fuel dominates | 3 | 5 | 3 | 2 | 2 | 2 | 5.6 | yes (via T-001) |
| H-007 licence wall | 4 | 5 | 3 | 1 | 2 | 1 | 30 | yes |
| T-001 R-1 materiality census | 5 | 5 | 4 | 2 | 2 | 2 | 12.5 | yes |
| T-002 Form 54 cause-rate census | 4 | 5 | 4 | 2 | 2 | 2 | 10 | yes |
| T-003 physics sign/rank test | 5 | 4 | 4 | 3 | 3 | 3 | 2.96 | yes |
| T-004 Paris safe-life replication | 5 | 5 | 4 | 2 | 2 | 2 | 12.5 | yes |
| T-005 CWR buckling vs ORD-13/16 | 4 | 4 | 3 | 3 | 2 | 2 | 4.0 | yes |
| T-006 rail-v1 tranche-1 delivery dry run | 3 | 5 | 3 | 2 | 1 | 3 | 7.5 | yes |
| T-007 gym value-of-physics | 5 | 3 | 4 | 4 | 4 | 4 | 0.94 | **no, not early** (circularity; after M2) |
| T-008 historical R-1 721/722 renewal anchors | 3 | 4 | 3 | 1 | 2 | 1 | 18 | yes |

T-007 scores below the bar because its truth generator is our own model family (see §10). It becomes worth running only once ≥2 independent truth families exist.

---

## 4. Evidence pack (refuter-first)

Each entry is listed with the hypotheses it was sought to refute first.

**EV-001. frankensim's Component contract is unfrozen (v0).**
- `crates/fs-ports/src/component.rs:97`: `pub const COMPONENT_CONTRACT_VERSION: u16 = 0;`
- `AGENTS.md:262-265`: "Until the Component contract is frozen at v1, the accepted work is the menu on bead `frankensim-rc-1109-root-3gc12.8.3`: compile repairs, Component implementations for existing physics owners, adapters, the kernel slices, card data, and oracle tests for existing leaf laws."
- refutes [H-001 "upstream first"]; supports [H-004].

**EV-002. The accepted-work menu admits data and tests.** Bead `frankensim-rc-1109-root-3gc12.8.3` (status open), verbatim:
- "Now, before the trait exists: … interface-card data hunts; analytic or manufactured-solution tests for existing leaf laws; the triage table."
- "After contract v0: Component implementations for physics owners with the conformance kit; adapters; slices."
- "After v1: family migrations with deletion lists; assemblies and oracle cases."
- supports [H-004]; refutes [H-001].

**EV-003. Rail laws have zero hits at HEAD `6638c9d303`.** This pass grepped `crates/**/*.rs`:
- Zero files for: shakedown, Dang Van, Ekberg, Kalker, FASTSIM, Polach, Winkler, Pasternak, "thermal buckling", Mohr-Coulomb, Weibull.
- The only "elastic foundation" hit is one test comment (`fs-solid/tests/solid_linear_dynamics.rs:508`).
- This confirms E026 and the R1 §3 rows at a newer HEAD.
- refutes [H-001 near-term feasibility]; supports [H-003, H-004].

**EV-004. `partial_slip` is not a creep-force law.**
- `crates/fs-tribo/src/partial_slip.rs:8-10`: "The law is a two-region Jenkins/Iwan *return-mapping rung*, not a resolved Cattaneo--Mindlin pressure/traction field. … `PartialSlip` means one region yields; it is **not** a resolved slipping-area fraction."
- It does take creepage and spin (`partial_slip.rs:344-356`), but it cannot produce a Kalker-type creep curve.
- R1 §3 ("Cattaneo–Mindlin partial slip with creepage") overstates readiness.
- refutes [H-001 "fs-tribo already covers wheel–rail creep"]; supports [H-003: creep law built in-repo].

**EV-005. The fatigue laws exist, are bounded, and are liftable.**
- `crates/fs-material/src/fatigue.rs:3-4`: "This is an empirical Palmgren-Miner baseline, not a constitutive softening law, a multiaxial failure criterion, or a validated component-life claim."
- `fatigue/crack_growth.rs:25-27`: "This is the Paris region of long-crack, small-scale-yielding Mode-I LEFM. Only nonnegative tensile stress ratios within declared support are admitted. The lower fit bound is NOT a threshold".
- Imports are `fs_math::det` and `std` only (`fatigue.rs:15-16`; `crack_growth.rs:40-44`; `strain_life.rs:18-20`; `critical_plane.rs:38-41`).
- The matdb-resolving `source.rs` files import `fs_matdb` and `fs_qty`, which is nightly (E029).
- The fatigue modules also include Walker, SWT/Fatemi–Socie/Findley critical plane and the Coffin–Manson–Basquin strain-life law.
- supports [H-003: physics for crack growth is available; H-004: lift the laws, not the resolvers]; refutes [H-002 "no usable physics exists"].

**EV-006. No rail materials or degradation data exist in the corpus (E023, E024).**
- R1 §2.4: no S-N curves, no Paris C/m, no K_IC. R1 §2.6: no rail, wheel or soil materials.
- `capability-maturity.json` registers 27 capabilities. None covers fatigue, tribology, contact or materials (read this pass).
- refutes [any reading of E003 that the existing database can be "leveraged as-is" for rail]; supports [rail-v1 as genuine *expansion*].

**EV-007. frankensim already admits attributed numerical facts.**
- Licence tally of 873 seed-v1 manifests (this pass):
  - 461 `Attributed-Numerical-Facts-Only-No-Source-Document-License`;
  - 110 `Work-of-the-US-Government-Public-Use-Permitted`;
  - 103 `Published-Scientific-Facts-Attribution-Retained`;
  - 55 NIST public information;
  - 46+13+2 CC BY 4.0;
  - 2 CC BY-NC-ND 4.0;
  - all 873 `redistribution permitted`.
- `steel-a572-grade50-millplate-ssab-reference/manifest.tsv` admits ASTM A572 *specified minimums* from a producer page under that licence. Its observation row says: "Specified minimum yield 50 ksi and tensile strength 65 ksi are product requirements, not measured coupons, statistical means, constitutive yield points or design allowables."
- refutes [H-007]; partially refutes [E025 "likely inadmissible"]. The gate is about redistributing the *document*, not about using facts.

**EV-008. Soil and aggregate data need a constitutive consumer.**
- `docs/MATERIAL_DATA_EXPANSION_PLAN.md:316`: "A generic “soil” modulus would be misleading; these need stateful granular/porous constitutive support as well as data."
- Delivery step 3 (`:399`): "Run the selected existing physical consumer and show a material-dependent result with a suitable independent reference or bounded numerical check. If consumer integration is still blocked, report the dataset as acquired/queryable and keep the physical-delivery item open."
- refutes [early ballast/subgrade packs under H-001/H-003]; supports [soils as *field covariates* in-repo until a resilient-modulus law exists].

**EV-009. The rail inspection rule ties failure rate to tonnage and time.**
- 49 CFR 213.237, eCFR API fetched 2026-11-27 (https://www.ecfr.gov/api/renderer/v1/content/enhanced/current/title-49?part=213&section=213.237).
- §213.237(a): "0.1 service failure per year per mile of track for all Class 4 and 5 track". 0.09 if the track carries regularly scheduled passenger trains *or* is a hazmat route; 0.08 if both.
- §213.237(c), for Class 4–5 and the qualifying Class 3 track: interval "shall not exceed a time interval of 370 days between inspections or a tonnage interval of 30 million gross tons (mgt) between inspections, whichever is shorter".
- §213.237(d)(1): missing the target two years running forces a 10-MGT interval or a downgrade to Class 2.
- Outcome = initiation rate × P(no detection before failure). P(miss) depends on growth life N_g relative to the interval and on probability of detection (POD), so it moves when the interval or the load changes.
- refutes [H-005 stationary Markov]; supports [H-003: Paris growth life feeds a hidden-state kernel; GB-B6-3].

**EV-010. Broken rails or welds are the leading derailment cause.**
- Liu, Saat & Barkan, *TRR* 2289:154-163 (2012), FRA data 2001–2010. Abstract via https://railtec.illinois.edu/article/analysis-of-causes-of-major-train-derailment-and-their-effect-on-accident-rates/: broken rails or welds were the leading derailment cause on main, yard and siding track. Bearing failures, broken wheels and axle/journal defects dominate equipment causes at speeds above 25 mph.
- TRB copyright, so facts only. Full text not read [U on exact shares].
- supports [ranking rail integrity #1]; refutes [H-006 on the safety dimension].

**EV-011. Public FRA physics and test references exist** (existence verified 2026-11-27; bodies not read):
- DOT/FRA/ORD-13/16, *Track Buckling Prevention: Theory, Safety Concepts, and Applications* (Kish & Samavedam, March 2013), https://rosap.ntl.bts.gov/view/dot/9808 and the FRA PDF. Per the ROSAP abstract, it covers the CWR-SAFE deterministic and probabilistic model, safe/critical temperature limits, annual buckling probability and a "risk-based framework for slow order policies at high rail temperatures".
- DOT/FRA/ORD-93/26, *Parametric Analysis and Safety Concepts of CWR Track Buckling*.
- DOT/FRA/ORD-24/23, *Defect Growth Characterization in Modern Rail Steel* (July 2024), https://railroads.dot.gov/sites/fra.dot.gov/files/2024-07/Defect%20Growth%20Characterization%20in%20Modern%20Rail.pdf. Per the summary, "toughness and fatigue crack growth rates are similar across all investigated rails" (head-hardened versus legacy).
- FRA *Fatigue Crack Growth and Fracture Behavior of Bainitic Rail Steels* (search snippet: pearlitic average K_IC 41 MPa√m, bainitic 52 MPa√m [U pending PDF read]).
- DOT/FRA/ORD-11/24, *Rolling Contact Fatigue: A Comprehensive Review*.
- DOT/FRA/ORD-88/13 (crack-growth review); the 1991 *Fatigue Defect Origination and Growth Experiment* (FAST); Volpe *Progress in Rail Integrity Research* (2001).
- supports [H-003: independent references for growth life and buckling exist]; refutes [H-002 "physics has no public anchor"].

**EV-012. Segment-level inputs are confidential or absent.**
- E084: FRA link-level MGT is confidential.
- E092: no free segment density, track class or slow orders.
- E081: the NTAD bridges layer has no condition data.
- refutes [H-002 per-segment fitting; H-001 per-segment calibration]; supports [H-003: aggregate calibration plus physics transfer].

**EV-013. System-level aggregate anchors exist.**
- E087: R-1 Schedule 720 (track-miles by density class A–E, slow-order miles); 755 (train-miles and locomotive-miles).
- R5 §5: Schedules 721/722 (ties and rail laid) are absent from the 2025 workbook but exist in earlier years.
- URCS 2024 unit costs.
- supports [H-002/H-003 level calibration].

**EV-014. The kitchen template has no green claims yet.**
- `kitchen-claims.json`: 19 rows, 19 `ungated`, 19 `unimplemented` (counted this pass).
- Doctrine string: "Wave-0 seed rows enter ungated with implementation_status=unimplemented and empty evidence; no family may be marked green before its executable oracle passes."
- refutes ["the kitchen pattern is proven", implicit in E028]; supports [adopting its *form* while gating on its *results*].

**EV-015. Mining kept three kinds of knowledge in separate homes.**
- Mining plan §13.10 (line ~1966): "Empirical laws | L3 correlation cards (`fmine-materials::cards`) | … Archard wear coefficients … | Validated(regime, dataset) or Estimated; never promoted by verification".
- supports [H-003/H-004: degradation cards are in-repo correlation cards, not matdb packs].

**EV-016. Mining's equipment reliability pattern.**
- Mining plan §16.5 (lines 2857–2865): Weibull for renewal parts, power-law NHPP for repairables, Cox PH with condition covariates, hierarchical pooling, censoring honoured.
- Maintenance decisions are "DecisionCards… priced in avoided unplanned downtime × production value at the bottleneck, which comes from the Pushback duals".
- supports [H-002 for locomotives, bearings and turnouts; the planner pricing design].

**EV-017. Public subgrade resilient-modulus data exist.**
- FHWA LTPP InfoPave publishes Protocol P46 resilient-modulus test output for unbound base, subbase and subgrade at 15 stress states per layer (tables TST_UG07_SS07), plus ARMAD. See https://infopave.fhwa.dot.gov and FHWA-RD-02-051 (https://www.fhwa.dot.gov/publications/research/infrastructure/pavements/ltpp/reports/02051/02051.pdf).
- US government, so public [licence row to verify].
- supports [a future resilient-modulus consumer for FD-FSIM-RAIL-09]; refutes nothing now. There is still no consumer (EV-008).

**EV-018. Predictions only pay inside work management.**
- DR line 190: "the economic system begins only when a detected anomaly becomes a prioritized work order with a safe operating restriction and a feasible repair window. A predictive model that produces alerts without integrating engineering work management has little value."
- refutes [H-001 sufficiency]; supports [the frr-mow coupling design].

**EV-019. Branch decisions use avoidable cost.**
- DR line 490: "The correct analysis uses avoidable cash maintenance plus bridge/tie renewals, not system-average cost allocation."
- supports [time-driven versus traffic-driven card drivers; GB-B6-4].

**EV-020. Accounting constraints.**
- E049: FA supports straight-line per-acquisition depreciation only; no group depreciation.
- 49 CFR 1201 (eCFR, partially read) cross-references track Accounts 8 (ties), 9 (rail and other track material) and 11 (ballast) in Instruction 2-10 (track additions and retirements). [U on full titles; text truncated in fetch.]
- supports [capex events typed by property account; a handoff to the accounting pass].

**EV-021. No NIST rail-steel dataset found.**
- One targeted search found none. NIST appears only in ORD-24/23 acknowledgements (residual stress, per summary).
- refutes [the seed question's assumption that NIST rail-steel data exist as a primary source]; OPEN-B6-02.

**EV-022. Wheel–rail friction is an interface/system property with restrictive OA licences.**
- *Tribology International* 185:108529 (2023, leaf low adhesion) is CC BY-NC-ND. Other Sheffield papers are Elsevier author-accepted manuscripts (search 2026-11-27).
- `fs-matdb/CONTRACT.md:993-996`: "Interface/system properties (friction, wetting, contact conductance) are NOT expressible as bulk claims — they wait for InterfaceSystemCard (PR-3), because they are system+history properties".
- supports [friction as an InterfaceSystemCard plus a stochastic state; facts-only extraction]; refutes [a single μ constant in rail-v1].

**EV-023. Runtime physics is too expensive for the gym** (A-005).
- Per-segment, per-epoch physics costs about 125 days per continental replication. A precomputed response grid costs about 1.3 h once.
- refutes [H-001 runtime]; supports [H-003].

**EV-024. Rail-relevant generic solvers exist upstream but are 2-D or estimate-only, and one name is a false friend.**
- `fs-solid/src/continuation.rs:1`: "Pseudo-arclength continuation through limit points". This is a future oracle for CWR snap-through.
- `fs-solid/src/stability.rs`: a linear buckling pencil with eigen-derivatives.
- `fs-solid/src/prestress.rs:1` is "Initial-stress linearization…", i.e. geometric stiffness. It is **not** prestressed concrete (false friend).
- `fs-solid/src/moving_load.rs:1` is a moving force on a "flat shell surrogate", estimate-only.
- R1 §1.2: the nonlinear solid is 2-D on fixture meshes.
- supports [H-004: oracle tests on existing owners, e.g. buckling of a beam on springs against 2√(kEI)]; refutes [H-001 "fs-solid can run track models now"].

**EV-025. The enumeration ratchet caps fs-material declarations.**
- `enumeration-ratchet.json`: `"fs-material.errors": 303`, `"fs-material.with_fns": 424`. AGENTS.md: "A count may not rise."
- Any new upstream rail law in fs-material must reuse existing error enums (e.g. `FatigueError`) or live in a crate outside the ratchet (fs-tribo, fs-solid).
- supports [H-004 timing and placement].

---

## 5. Tests (first months; run by the project)

**T-001. R-1 and 10-K materiality census.**
- `discriminates_between`: H-006 vs the degradation-first ranking; Q-F1.
- Method: for the six US Class Is, 2015–2025, extract from STB R-1:
  - MOW and MOE operating expenses by account (Schedule 410);
  - road-property capex by account (Schedules 330/335: Accounts 6, 8, 9, 11, …);
  - fuel expense and gallons (Schedule 750);
  - slow-order miles and density class (720).

  Normalise per gross ton-mile.
- Expected: under the degradation-first ranking, track/structure renewal capex plus MOW opex is at least fuel expense in most carrier-years. Under H-006, fuel exceeds it by a clear margin (more than 1.5×).
- Potency check: the R-1 totals must reproduce the 10-K operating expense and capex within 2% for ≥5 of 6 carriers. If they do not, the extraction is wrong, not the hypothesis.
- Cost: 3–5 agent-days. OPEN-B6-06 covers schedule availability.

**T-002. Form 54 cause-rate census.**
- `discriminates_between`: the safety leg of the ranking; Q-F1.
- Method: pull FRA Form 54 (data.transportation.gov `85tf-25kj`; source table `aqxq-n5hy`). Map primary cause `cause` (with `cause2` as secondary) to phenomenon groups:
  - rail/weld T2xx;
  - geometry and roadbed T0xx/T1xx, with buckling/sun kink separated;
  - ties/wide gauge;
  - turnouts T3xx;
  - bearings, wheels and axles (E-codes).

  Cross by track class (`acctrkcl`) and year. Normalise by train-miles (R-1 755 or Form 55). Monetise with the reported damage fields.
- Expected: rail/weld is first by count on main track (EV-010). Equipment causes rank high at speed.
- Potency check: reproduce Liu/Saat/Barkan's 2001–2010 ordering ("broken rails or welds" first). If the pipeline cannot, it is broken.
- Cost: 3–4 agent-days. OPEN-B6-05 covers the Appendix C mapping.

**T-003. Physics sign and rank test.**
- `discriminates_between`: H-003 vs H-002.
- Method: with in-repo reduced-order wheel–rail physics, compute Tγ, p0/k and FI_surf. The physics is Hertz (A-001), a steady-curving creepage estimate, FASTSIM or Polach, and Archard/Tγ. Grid:
  - curvature 0–10°;
  - axle load 263K/286K/315K;
  - friction dry, wet, lubricated, TOR-FM;
  - standard vs head-hardened rail.

  Compare signs and rank orders with published effects:
  - lubrication lowers high-rail gauge-face wear;
  - head hardening lowers wear and raises the shakedown limit;
  - wear rises with curvature;
  - wear and RCF rise with axle load.
- Expected under H-003: all signs correct and published ratios reproduced within a factor of 2 where they exist. Under H-002: no consistent agreement (physics adds noise).
- Potency check: include a manufactured case with a known answer (pure Hertz p0 against the closed form; Archard volume for a prescribed slip field) and a positive control (lubrication sign). A model that cannot get the lubrication sign right is impotent for this test.
- Cost: 10–15 agent-days, dominated by the creep and curving model. OPEN-B6-03 covers the reference wear rates.

**T-004. Paris safe-life replication.**
- `discriminates_between`: H-003 (physics sets inspection-interval adequacy) vs H-002/H-005.
- Method: lift `fs-material` `crack_growth` and `fatigue` (EV-005). Use rail Paris and K_IC values from ORD-24/23 or ORD-88/13 and bending plus thermal stress from A-002/A-003. Compute MGT from detectable to critical detail-fracture size. Compare with Volpe/FRA published growth lives.
- Expected under H-003: within ±30% of the published value for the matched case.
- Potency check:
  - a manufactured case with constant geometry factor Y, where the analytic Paris integral is exact;
  - a case where the stress range is changed by 10%, so life must change by about 1.1^m, i.e. m-power sensitivity, about 1.33× for m=3.
- Cost: 4–6 agent-days.

**T-005. CWR buckling against ORD-13/16.**
- `discriminates_between`: whether CWR is physics-first (H-003 strong form) or card-only.
- Method: build a reduced-order energy-method model in-repo using lateral resistance (peak/limit), curvature, misalignment and the vehicle uplift term. Reproduce ORD-13/16 parametric buckling-temperature curves.
- Expected: T_b,min within ±3 °C over the published parameter range.
- Potency check: a manufactured linear limit (beam on elastic lateral foundation, P_cr = 2√(kEI)), also run through fs-solid `stability` as an upstream oracle test (FD-FSIM-RAIL-05). A monotonicity control: T_b must fall with curvature and rise with lateral resistance.
- Cost: 6–8 agent-days.

**T-006. rail-v1 tranche-1 delivery dry run.**
- `discriminates_between`: H-004 vs the alternative that the frozen v8 schema rejects the needed vocabulary.
- Method: in a separate frankensim clone at a pinned commit, run `xtask matdb-pack` and `xtask matdb-catalog` through rch on the tranche-1 packs (§9.4). Run the step-3 consumers through frankensim's own tests.
- Expected: packs compile, are discoverable, and refuse out-of-domain queries. Consumers reproduce their independent references.
- Potency check: a deliberately malformed pack (missing licence; a property name aliased with different dimensions) must be refused.
- Cost: 3–5 agent-days.

**T-007. Gym value-of-physics test (deferred).**
- `discriminates_between`: H-003 vs H-002 at the decision level.
- Method: in `frr-gen` worlds from ≥2 truth families (§9.7), compare policies in-regime and out of regime (axle load +10%, new rail grade, lubrication programme): regulatory-minimum, fixed-cycle, empirical-card and physics-informed.
- Expected under H-003: physics-informed ≥ empirical in-regime, and ≥5% lower expected cost out of regime in ≥2 families. Under H-002: no difference.
- Potency check:
  - a negative-control family whose truth *is* the empirical card (physics should not win there);
  - an oracle policy with truth access as an upper bound;
  - a random policy as a floor.
- Cost: 20+ agent-days. Not run before M2.

**T-008. Historical renewal anchors.**
- `discriminates_between`: level calibration of the tie and rail cards (H-002/H-003).
- Method: from earlier-year R-1 Schedules 721/722 (ties and rail laid), derive implied mean renewal cycles: ties per track-mile per year ÷ 3,249 (A-006), and rail tons laid ÷ rail tons in track. Compare with the cards' implied mean lives.
- Expected: within a factor of 2. Otherwise the card levels are wrong.
- Potency check: recompute one carrier-year by hand from the workbook.
- Cost: 1–2 agent-days.

---

## 6. Assumptions

**A-001 (scale_physics). Wheel–rail contact is a ~1.5 GPa, ~1.6 cm² Hertz patch.**
```
calculation:
  wheel load F = 286,000 lbf / 8 wheels = 35,750 lbf = 1.590e5 N
  E = 207 GPa, ν = 0.3 → E* = E / (2(1−ν²)) = 1.137e11 Pa
  crossed cylinders R_wheel = 0.4572 m (36 in), R_crown = 0.254 m (10 in)
  → equivalent sphere R_e = sqrt(R1·R2) = 0.3408 m   (circular approximation of an elliptic patch)
  a  = (3 F R_e / (4 E*))^(1/3) = 7.10e-3 m
  p0 = 3F / (2π a²) = 1.51e9 Pa ;  area π a² = 1.58e-4 m² (1.58 cm²)
  shear yield k ≈ σy/√3: standard pearlitic σy ≈ 520 MPa → k ≈ 300 MPa [U];
    head-hardened σy ≈ 830 MPa → k ≈ 480 MPa [U]
  p0/k ≈ 5.0 (standard) vs 3.1 (HH): above vs near the elastic-shakedown limit (~4 frictionless line contact)
```
Consequence (DESIGN): rail grade changes the RCF *regime*, not just a rate. The shakedown ratio is a card covariate. The elliptic-patch details use `fs-tribo` `EllipticHertzSlidingPatch` (supplied semi-axes) or `HertzSpherePlane` as the pattern.

**A-002 (scale_physics). Track behaves as a beam on an elastic foundation at the planning scale.**
```
calculation:
  136RE: I = 94.9 in⁴ = 3.950e-5 m⁴ ; EI = 207e9 × 3.950e-5 = 8.18e6 N·m²
  track modulus u = 3,000 lbf/in/in ≈ 20.7e6 N/m² (moderate track; 2,000–6,000 typical [U])
  β = (u / (4EI))^(1/4) = 0.892 m⁻¹
  y0 = Fβ/(2u) = 3.43e-3 m ;  M0 = F/(4β) = 4.46e4 N·m
  rail-base bending stress = M0 · c / I, c_base ≈ 0.0864 m → 97.5 MPa (static, single wheel)
  load on the tie under the wheel = (Fβ/2) × 0.495 m spacing = 35.1 kN (22% of F; AREMA design factors are more conservative [U])
```
Consequence: the closed-form Winkler solution is enough for stress inputs to Paris growth (T-004) and for settlement drivers. No FEM is needed at runtime.

**A-003 (scale_physics). CWR thermal force is about 20.5 kN per °C per rail.**
```
calculation:
  136RE area A = 13.35 in² = 8.613e-3 m² ; α = 11.5e-6 /°C ; E = 207 GPa
  E·A·α = 2.050e4 N/°C per rail (= 2,561 lbf/°F, matching the common ~2,500 lbf/°F rule of thumb [U])
  ΔT = 32 °C → 656 kN per rail, 1.31 MN per track
```

**A-004 (scale_physics). One MGT is about 28,000 axle passes.**
```
calculation:
  286K car = 143 short tons on 4 axles = 35.75 short tons/axle
  1 MGT = 1e6 short tons → 1e6 / 35.75 = 2.80e4 axle passes per MGT
  a 1,000-MGT rail life ≈ 2.8e7 axle passes ; 60 MGT/yr ≈ 1.68e6 passes/yr
```

**A-005 (scale_physics). Runtime budget.**
```
calculation:
  segments ≈ 3e5 (order of NARN arcs, E080) ; monthly epochs × 30 yr = 360
  card evaluation ≈ 2 µs per segment-epoch (TARGET) → 3e5 × 360 × 2e-6 = 216 s per replication on one core
  1e4 episodes on 36 cores → 1e4 × 216 / 36 = 6.0e4 s ≈ 16.7 h (continental); corridor scale 1e3–1e4 segments is 30–300× cheaper
  runtime 3-D contact physics at ~0.1 s per segment-epoch → 3e5 × 360 × 0.1 = 1.08e7 s ≈ 125 days per replication: infeasible
  offline response grid: 12 curvature × 4 axle-load × 5 friction × 4 rail-class × 5 wheel-profile = 4,800 points × ~1 s ≈ 1.3 h once
```

**A-006 (scale_physics). Tie population and steady-state renewal.**
```
calculation:
  19.5 in spacing → 5,280 × 12 / 19.5 = 3,249 ties per track-mile
  mean main-line wood-tie life 30–40 yr [U] → 81–108 ties per track-mile per year in steady state
```

**A-007 (governance). frankensim's menu holds at least six months.** COMPONENT_CONTRACT_VERSION stays below 1 through M2. If it reaches v1 earlier, FD-FSIM-RAIL-06…09 move forward (this is upside, not risk).

**A-008 (legal). Facts are not protected by copyright.** Numerical facts with attribution are usable in the US under the facts doctrine [U, legal]. This is frankensim's existing posture (EV-007). Canada and Mexico reuse, and any EU redistribution of a compiled corpus, need owner review (§10).

**A-009 (data). No segment-level condition data before a design partner arrives (E068, U05).** All per-segment degradation states in public mode are synthetic or prior-driven and colour **Estimated**.

---

## 7. Anomalies

- **AN-001.** The "live template" (E028) has produced no green claim: `kitchen-claims.json` is 19/19 ungated and unimplemented (EV-014). We copy a form whose value is unproven.
- **AN-002.** E025 calls ASTM/AREMA values "likely inadmissible", yet seed-v1 admits ASTM A572 specification minimums from a producer page as attributed facts (EV-007). The licence gate is narrower than R1 §5.2.4 implied.
- **AN-003.** R1 §3 describes `partial_slip` as Cattaneo–Mindlin with creepage, but the module disclaims being a resolved Cattaneo–Mindlin field (EV-004). Survey drift: physics claims in R1 need source re-reading before planning on them.
- **AN-004.** The menu (EV-002) lists no new leaf laws. Even so, the kitchen domain landed a new physics owner, `fs-solid/src/cutting/*` ("culinary cutting and size reduction", commit `a934272637`, 2026-11-23). In practice the rule seems to be "no pairings and no `_with_`" rather than "no new owners". Whether rail laws could land before v1 is therefore ambiguous (OPEN-B6-01).
- **AN-005.** A kitchen pack (`kitchen-surface-cookware-cast-iron-seasoned`) declares `CC-BY-4.0-Literature-Derived-Parameters` for textbook-derived values (Incropera & DeWitt). That is a licence label the source did not grant. rail-v1 must not copy that pattern.
- **AN-006.** The ROSAP record for ORD-13/16 states no rights (WebFetch 2026-11-27), and its co-author is a contractor. "FRA report ⇒ public domain" is not automatic. Default licence class: attributed numerical facts.
- **AN-007.** No frankensim capability covers fatigue, tribology or matdb, yet 37 crates depend on fs-matdb and 42 on fs-material (R1 §2.5). Large, unregistered owners: any rail claim built on them is uncoloured upstream.

---

## 8. Adjudication

| H | State | Basis |
|---|---|---|
| H-001 | **refuted** (as a programme) | refuted_by: EV-001, EV-002, EV-003, EV-004, EV-012, EV-023, EV-024. Its laws reappear as offline Tier-P generators in H-003 and as post-v1 upstream asks (H-004) |
| H-002 | **superseded** by H-003 | refuted_by: EV-009 (an interval-dependent outcome needs growth life), EV-012 (no per-segment fit). supported_by: EV-013, EV-016 for physics-poor phenomena, where it remains the default card class |
| H-003 | **confirmed-provisional** | supported_by: EV-005, EV-009, EV-011, EV-012, EV-013, EV-015, EV-023. Pending T-003, T-004, T-005. Demotion by KILL-PHYS-GYM |
| H-004 | **confirmed-provisional** | supported_by: EV-001, EV-002, EV-005, EV-007, EV-024, EV-025. Pending T-006 and OPEN-B6-01 |
| H-005 | **superseded** | refuted_by: EV-009 (stationary form). Retained as the kernel interface of H-003 |
| H-006 | **deferred**, level-split | refuted on safety by EV-010; money leg pending T-001. Ownership moves to the service pass |
| H-007 | **refuted** | refuted_by: EV-007, EV-011, EV-017. Residual: AREMA/AAR-only values with no public source stay out unless the owner supplies a sealed corpus (OPEN-B6-10) |

---

## 9. Verdict for the plan (DESIGN)

### 9.1 Ranked degradation phenomena and chosen model class

The ranking is a HYPOTHESIS until T-001/T-002. It weighs money (capex + opex + delay), monetised safety, and *decision leverage* (how much a better model changes a decision). The last criterion is why ties rank below rail integrity despite large unit volumes [U].

| Rank | Phenomenon | Money channel | Safety channel | Model class (DESIGN) | Home | Calibration / reference anchors |
|---|---|---|---|---|---|---|
| 1 | **Rail integrity**: internal defects (detail fractures from RCF, transverse defects, welds) → service failures / broken rails | UT testing, defect remediation, relay, slow orders, derailment cost | #1 derailment cause (EV-010) | **Hybrid**. Physics growth life N_g (lifted Paris + Walker; BOEF bending + CWR thermal stress) → hidden defect-size kernel × POD × interval. Empirical initiation rate λ(MGT, curvature, rail grade, grinding state) | `frr-fatigue`, `frr-degrade`, `frr-mow`; packs R1–R4 | 213.237 targets (EV-009); ORD-24/23, ORD-88/13; Form 54 T2xx |
| 2 | **Rail wear and surface RCF** (gauge-face and head wear, head checks, shelling), with grinding and friction management | Relay capex, grinding opex, lubricator/TOR programmes | Feeds #1 | **Hybrid**. Offline response surfaces (Hertz + steady-curving creepage + FASTSIM/Polach + Tγ/Archard + p0/k + FI_surf) as scalers on empirical life-vs-MGT cards; "magic wear rate" interaction with RCF | `frr-wheelrail` (offline), `frr-degrade` (runtime); packs R1–R2, I1–I2 | FRA RCF review ORD-11/24; FAST/HAL wear data [OPEN-B6-03] |
| 3 | **Crossties** (wood decay, plate cutting, spike killing; concrete rail-seat deterioration) | Largest unit-count renewal programme [U] | Wide gauge, mostly low-class and yard track [U] | **Empirical**. Weibull/Cox survival by cohort. Covariates: Scheffer climate decay index [U source], MGT, curvature, tie and plate type. Time-driven and traffic-driven terms kept separate | `frr-degrade` | R-1 721 historical (T-008); Form 54 tie-related codes |
| 4 | **Ballast, subgrade and geometry** (settlement, fouling, drainage) → surfacing and undercutting | Surfacing and undercutting programmes, geometry slow orders | Geometry/roadbed causes | **Hybrid-light**. Empirical TQI growth (exponential in MGT, with "track memory" after tamping). The axle-load exponent comes from a cumulative-plastic-strain law (Li–Selig form [U]) in `frr-track`. Soils enter as hazard covariates (SSURGO drainage/plasticity [U]), **not** as matdb packs | `frr-track`, `frr-degrade` | R-1 720 slow-order miles; Form 54 T0xx/T1xx |
| 5 | **Wheels and bearings** (equipment-cause hazards; wheel-profile population as an input to #2) | Mostly car-owner cost; railroad sees delay, detector set-outs and track damage from wheel impacts [U] | Top equipment causes at speed (EV-010) | **Empirical** survival plus a wayside-detector POD model. Wheel-profile class is an input dimension of the #2 response surfaces | `frr-degrade` (equipment) | Form 54 E-codes |
| 6 | **CWR buckling and rail neutral temperature (RNT)** | Heat slow orders (capacity), destressing, post-tamp restrictions | Sun-kink derailments; high consequence | **Physics-first reduced order**: an energy-method buckling margin (ORD-13/16 style) over an RNT *belief*, lateral-resistance state (consolidation after tamping) and rail temperature from NOAA GHCN plus a solar term. Probabilistic buckling hazard per hot day | `frr-track`; pack R5 (α, E) | ORD-13/16, ORD-93/26 (T-005) |
| 7 | **Bridges** (fatigue, deterioration, load rating for 286K/315K) | Lumpy renewal capex; load rating gates heavier cars | Rare, catastrophic | **Hybrid**. Physics fatigue: influence line × axle spectrum → rainflow → Miner with detail S-N (lifted fs-material). Condition-state Markov for corrosion and timber decay. **All real-bridge condition is a synthetic prior** (EV-012) | `frr-fatigue`, `frr-degrade`; pack B1 | FHWA-HIF-16-002 Vol. 12; 49 CFR 237 |
| 8 | **Turnouts** (frog and point wear, component failures) | Per-unit renewal and maintenance | Turnout-cause derailments (T3xx) | **Empirical** MGT-life per component. Archard optional and later | `frr-degrade` | OSM switch counts (E083); Form 54 |
| 9 | **Locomotive reliability** | En-route failures → delay, shop capex | Low | **Empirical** NHPP/Weibull/Cox, hierarchical (mining §16.5) | Handoff to service/fleet pass | No public unit-level data (synthetic priors) |
| — | **Fuel/energy and adhesion** (service layer; cross-cutting) | Possibly the largest physics-computable opex line (H-006, T-001) | Low-adhesion braking events | **Physics**: resistance (the 1926 Davis form is public; modern coefficient sets are copyrighted [U]) + grade + curvature + adhesion-limited tractive effort; calibrated to R-1 750 fuel per GTM | Service pass; shares `FrictionState` with #2 | R-1 750; EPA NEI rail |
| 10 | **Braking thermal loads** (wheel thermal damage, shoe wear) | Small | Feeds #5 | Card. A lumped thermal model (fs-thermal pattern) only for steep-grade scenarios | Defer | FRA wheel thermal reports [U] |

**Friction management is a multiplier, not a row.** `FrictionState` is a per-segment stochastic process: dry, wet, leaf-contaminated, grease-lubricated, TOR-modified, sanded. It scales #2 (wear, RCF), #1 (crack growth through surface damage), fuel, and adhesion-limited train tonnage. Lubricators and TOR applicators are maintenance actions with coverage and decay.

### 9.2 Three-tier model architecture

1. **Tier M, data.**
   - `data/matdb/rail-v1/` holds packs in `frankensim.matdb-manifest` format (§9.4).
   - `data/railroads/assets/<family>/{status.json, unknowns.tsv}` follows the kitchen pattern. Each status file carries `physics_present`, `physics_missing`, source tiers, and `authority_boundary: "PrePlanningScreen / NoRegulatoryCertification"`.
2. **Tier P, offline physics.** `frr-wheelrail`, `frr-track` and `frr-fatigue` produce content-addressed **ResponseSurface** artefacts on declared grids. Each artefact has a receipt (generator id, commit, pack hashes, grid, error estimate). Its colour is never above Estimated without validation.
3. **Tier C, runtime.**
   - `frr-degrade` evaluates DegradationCards per segment and epoch. It is pure and deterministic, with time and seeds as inputs.
   - `frr-mow` evaluates inspection processes, the regulatory rule engine, maintenance actions and planners.
   - Outputs go to the service, commercial and accounting layers and to the gym.

### 9.3 Upstream frankensim contribution list (FD-FSIM-RAIL-*)

All are submitted as *asks with ready patches* to frankensim's landing lane. Rule 3 permits patches marked UNCOMPILED for the coordinator. franken_railroads agents never push to frankensim (mining doctrine: "Sibling repos are read-only to this program").

| Id | Kind | Content | Menu-eligible now? (EV-002) | Timing | Fallback if declined |
|---|---|---|---|---|---|
| FD-FSIM-RAIL-01 | Card data | rail-v1 tranche 1: rail-steel packs R1–R5 (§9.4) | **Yes** ("interface-card data hunts"; "card data") | M1 | Keep in-repo `data/matdb/rail-v1`; compile with the Tool posture |
| FD-FSIM-RAIL-02 | Card data | Bridge fatigue detail S-N pack B1 (FatigueScope `surface_and_geometry` = detail category) | Yes | M1 | Same |
| FD-FSIM-RAIL-03 | Interface data | Wheel–rail InterfaceSystemCards I1 (saturated traction by third body) and I2 (Archard/wear-regime coefficients) | Yes ("interface-card data hunts") | M1–M2 | Same; step 3 stays open if no consumer |
| FD-FSIM-RAIL-04 | Oracle tests | Analytic tests for *existing* leaf laws in rail regimes: Hertz at wheel–rail geometry (A-001); Paris closed-form integral at rail ΔK; Archard on an elliptic Hertz patch; `fs-solid` stability pencil for a beam on lateral springs against P_cr = 2√(kEI); RainflowMiner against the FHWA worked example | **Yes** ("analytic or manufactured-solution tests for existing leaf laws") | M1–M2 | Same tests run in-repo against the lifted copies |
| FD-FSIM-RAIL-05 | Maturity | Register `materials.fatigue-crack-growth` and `contact.hertz-archard` capabilities at L2 with rail oracle lanes. Add a `rail-claims.json` registry with an `xtask check-rail-claims` gate (kitchen pattern) | Probably (governance data) | M2 | In-repo `registries/rail-claims.json` only |
| FD-FSIM-RAIL-06 | Interface law | Rolling-contact creep laws: Kalker linear, FASTSIM, Polach. These are generic (bearings, traction drives, rolling robots) and live in fs-tribo, outside the ratchet (EV-025) | No (new law) | After Component v1 or explicit coordinator yes (OPEN-B6-01) | In-repo `frr-wheelrail::creep`; lift back later |
| FD-FSIM-RAIL-07 | Fatigue criterion | Shakedown map (p0/k vs μ), Ekberg surface/subsurface RCF indices, Dang Van. Generic (gears, bearings). Must reuse `FatigueError` (ratchet) | No | After v1 | In-repo `frr-fatigue::rcf` |
| FD-FSIM-RAIL-08 | Connection law | Beam on Winkler/Pasternak foundation as a distributed elastic connection, with moving loads. Generic (pipelines, foundations); in fs-solid | No | After v1 | In-repo `frr-track::boef` (closed form) |
| FD-FSIM-RAIL-09 | Constitutive law + data | Stress-dependent resilient modulus (MEPDG-style k1–k3 [U form]) and a cumulative-plastic-strain settlement law, plus an LTPP-derived soil pack. **Unlocks soil and ballast packs at step 3** | No | After v1 | Soils stay field covariates in-repo (KILL-GEOMAT-PACK) |
| FD-FSIM-RAIL-10 | Oracle (post-RECONV) | CWR snap-through via `fs-solid` pseudo-arclength continuation (EV-024) as an independent check of `frr-track` buckling | Partially (an oracle on an existing owner) | After GATE-FSIM-RECONV | T-005 against ORD-13/16 only |
| FD-FSIM-RAIL-11 | Units | fs-qty parse of mile, short ton, lbf, °F (E029) | Low priority | Any | `frr-units` (stable Rust) |
| FD-FSIM-RAIL-12 | Vocabulary | Register rail property names and axis names (e.g. `cumulative-gross-tonnage` as a mass axis, `rail-head-depth`) under the frozen v8 schema | Governed change | M1 (with -01) | Use existing generic axes; record the gap |

**What "really leverage and expand" means here (DESIGN, answering E003):**
- rail-v1 becomes frankensim's first fatigue, fracture and wear corpus. It fills E023's "essentially no fatigue, fracture or wear data" for *every* frankensim user, not only rail.
- Rail oracle lanes give fs-material fatigue and fs-tribo their first maturity entries.
- After v1, four generic laws (creep, RCF criteria, beam on foundation, resilient modulus) are offered.
- None of this is on franken_railroads' critical path (KILL-UPSTREAM-CRITPATH).

### 9.4 rail-v1 pack list (source, licence, physical consumer for step 3)

| Pack id (DESIGN) | Content | Source (verification status) | Licence class to declare | Step-3 consumer (existing upstream owner) | Independent reference | Tranche |
|---|---|---|---|---|---|---|
| R1 `rail-steel-pearlitic-standard-fra-*` | E, ν, ρ, α, HB, σy, UTS; K_IC; Paris (reference rate, ΔK_ref, exponent) at declared R and temperature | FRA ORD-24/23 (verified exists); ORD-88/13 (exists); bainitic-steels report (snippet: pearlitic K_IC 41 MPa√m) | `Attributed-Numerical-Facts-Only…` (contractor-authored USDOT reports; AN-006) | `fs-material::fatigue::crack_growth` Paris/Walker integration (+ geometry Y(a)) | Published growth life from detectable to critical size in the same report (not the input table) | 1 |
| R2 `rail-steel-head-hardened-fra-ord-24-23` | Same, with a hardness/property curve on a `rail-head-depth` axis (microstructural gradient) | FRA ORD-24/23 | Same | Same + `fs-tribo` Hertz (`HertzSpherePlane`) for p0/k | ORD-24/23 comparative results; closed-form Hertz | 1 |
| R3 `rail-steel-bainitic-fra` | K_IC, Paris | FRA bainitic/manganese/pearlitic report [U pending read] | Same | Paris integration | Report's own growth-test curves | 1 |
| R4 `rail-steel-hypereutectoid-schotsman2025` | Fatigue, Paris-regime, K_IC | Schotsman et al., *Eng. Fract. Mech.* 313:110657 (2025), DOI 10.1016/j.engfracmech.2024.110657, TU Delft repository **CC BY 4.0 (verified)** | `CC-BY-4.0` | Paris integration; strain-life (`strain_life` CMB) if parameters are reported | The paper's reported crack-growth data points held out of the fit | 1 |
| R5 `rail-steel-thermoelastic-*` | α(T), E(T) for rail steel | FRA reports / NIST structural-steel physical properties (the expansion plan lists the NIST lead) [OPEN-B6-02] | US-Gov or attributed facts | `fs-solid` `stability` pencil: rail column on lateral springs under thermal axial load | Closed-form P_cr = 2√(kEI) and ΔT_cr = P_cr/(EAα) | 1 |
| B1 `bridge-fatigue-detail-sn-fhwa-hif-16-002` | Detail categories A…E′: S-N constant and constant-amplitude fatigue threshold, R and scope | FHWA-HIF-16-002 Vol. 12, *Design for Fatigue* (2015), ROSAP dot/49751 (verified exists; constants originate in AASHTO LRFD, so **facts only**; values not yet transcribed) | `Attributed-Numerical-Facts-Only…` | `fs-material::fatigue::RainflowMiner` with `SnCurve` | Handbook worked example; the NHI-16-016 manual as a cross-check | 1 |
| I1 `ifc-wheel-rail-{dry,wet,leaf,grease,tor-fm}` | Saturated traction coefficient ranges, conditions (load, speed, slip, humidity, third body), history | OA/AAM tribology papers (one verified **CC BY-NC-ND**); FRA reports [U] | Attributed facts (NC-ND content is not redistributed) | `fs-tribo` `DryInterfaceSystemCard` / `EllipticHertzSlidingPatch` at full slip | A measured force from a *different* apparatus or paper; otherwise "acquired/queryable, step 3 open" | 1–2 |
| I2 `ifc-wheel-rail-wear-regimes` | Archard k by regime (mild / severe / catastrophic) with Tγ/A or slip-pressure boundaries | Wear-map literature [U OA status] | Attributed facts | `fs-tribo::ArchardLaw::advance_local_hardness_pressure_weighted_sliding` on an elliptic patch | A measured curve wear rate (mm²/MGT) from an FRA FAST report [OPEN-B6-03] | 2 |
| W1 `wheel-steel-class-c-like` | Wheel steel properties | Public producer pages or FRA wheel reports [OPEN-B6-04] | Attributed facts | Hertz + Archard | TBD | 2 |
| T1 (reuse) `oak-white-fpl-gtr282`, `oak-northern-red-fpl-gtr282` | Already in seed-v1 (FACT, R1 §2.6) | USDA FPL (US Gov) | existing | Tie bending as a beam on foundation (in-repo) | — | n/a: no new pack |
| G1 `subgrade-*-ltpp-p46`, ballast aggregates | Resilient-modulus stress-state data | FHWA LTPP InfoPave (verified exists) | US Gov [verify row] | **None exists**, so **blocked** (KILL-GEOMAT-PACK) until FD-FSIM-RAIL-09 | — | 3 (post-v1) |

Rules for every rail-v1 pack (DESIGN):
- Every pack declares the observation's specimen, process (rail grade, head-hardening process), test temperature and stress ratio. `uncertainty` is `unstated` rather than invented. This is expected to be the default.
- No pack contains an MGT life curve, a defect rate, a TQI law or a tie survival curve. Those are asset-population behaviour, policy-dependent, and belong to Tier C (EV-015; frankensim rule 2, "behaviour is computed, never put in").
- Licence labels must name what the source actually granted (AN-005). Contractor-authored USDOT reports default to the attributed-facts class (AN-006).

### 9.5 In-repo empirical card format (Tier C)

DESIGN. This is a sibling of `fs-convection::CorrelationCard` and mining's `fmine-materials::cards`. It is stored as reviewable TSV using the frankensim row grammar (`parameter`, `validity`, `uncertainty`, `observation`) under a new header `frr.degradation-card.v1`. It is compiled to a content-addressed binary in-repo; nothing is committed binary-only.

```rust
pub struct DegradationCard {
    pub id: CardId,                      // "frr.card.rail.gauge_face_wear.v1"
    pub phenomenon: Phenomenon,          // RailWear{Face}, RailRcfSurface, RailInternalDefect{kind},
                                         // TieSurvival{kind}, TqiGrowth, CwrBucklingHazard, TurnoutComponent{..},
                                         // BridgeDetailFatigue, BridgeCondition, BearingHazard, WheelHazard
    pub asset_selector: AssetSelector,   // rail section/grade, tie type, region, track class…
    pub form: CardForm,                  // LifeCurve | RateLaw | Hazard(Weibull|Cox|PowerNhpp)
                                         // | MarkovKernel | GrowthLaw(ParisRef) | MarginFn(ResponseSurfaceRef)
    pub drivers: Vec<DriverAxis>,        // each: name, Dims, unit, time_driven|traffic_driven|environment
                                         //   e.g. mgt, years, curvature_deg, axle_load_kips, friction_state,
                                         //   rail_temp_c, scheffer_index, soil_drainage_class, speed_band
    pub params: ParamSet,                // values with units + JointStatistics (PSD) or Unstated
    pub validity: ValidityBox,           // out-of-box ⇒ CardRefusal::OutOfValidity{axis, value, bounds}
    pub physics_link: Option<PhysicsLink>, // ResponseSurface hash + generator id + grid + interpolation policy
    pub calibration: Calibration,        // datasets[], method, level anchor (e.g. "R-1 721 2012-2016"),
                                         //   holdout: Option<HoldoutReport>
    pub colour: Colour,                  // Estimated by default; Validated only on held-out real data
    pub regime: RegimeTag,               // "na-heavy-haul-286k", "short-line-class-2", …
    pub discrepancy: Discrepancy,        // explicit model-form allowance (D6: never promoted by verification)
    pub sources: Vec<SourceRef>,         // with licence class
    pub no_claim: NoClaim,               // NoRegulatoryCertification; reality: no-claim (E046)
}

pub trait DegradationLaw {
    fn step(&self, s: &PhenomenonState, d: &DriverSample, dt: Epoch, rng: &mut PhiloxStream)
        -> Result<PhenomenonState, CardRefusal>;              // pure; Philox keyed (world, segment, stream)
    fn kernel(&self, grid: &HiddenStateGrid, d: &DriverSample, a: MowActionKind)
        -> Result<TransitionKernel, CardRefusal>;             // planner and gym interface (H-005 survives here)
    fn risk(&self, s: &PhenomenonState, d: &DriverSample) -> RiskRates; // service-failure, derailment, buckling
}
```

Card rules (DESIGN):
- Every card declares which drivers are **time-driven** and which are **traffic-driven** (EV-019, GB-B6-4).
- A card with a `physics_link` must also pass a sign/rank test against its response surface (T-003) before use.
- Extrapolation outside `validity` refuses by name (frankensim R4). It is never clamped.

### 9.6 Posture (consistent with E012/E021)

| frankensim item | Posture | franken_railroads target | Notes |
|---|---|---|---|
| `fs-material/src/fatigue.rs` (rainflow, SnCurve, Miner), `fatigue/crack_growth.rs` (+ `geometry.rs`), `walker.rs`, `strain_life.rs` (+ `mean_stress`), `critical_plane.rs` | **Lift** with `//! Provenance:` headers, `registries/lifts.toml`, golden tests | `frr-fatigue` | Imports only `fs_math::det` + std (EV-005). Lift `fs_math::det` as mining did (wave 0) |
| `fatigue/source.rs`, `crack_growth/source.rs` (matdb resolution) | **Don't lift** (fs_qty is nightly) | `frr-matdb-reader` (stable) reading the pack TSV | Pattern only |
| `fs-tribo` `HertzSpherePlane`/`HertzCylinderPlane`, `ArchardLaw` (+ local hardness quadrature), elliptic Hertz patch | **Pattern** (re-implement; small) or Lift selected functions | `frr-wheelrail::{hertz, wear}` | fs-tribo depends on fs-qty/fs-material; do not lift the crate |
| `fs-tribo::partial_slip` | **Don't** (not a creep law; EV-004) | `frr-wheelrail::creep` (FASTSIM/Polach, new) | Offered upstream as FD-06 |
| `fs-solid` stability/continuation | **Oracle** via upstream tests (FD-04) now; **Bridge** only after RECONV (FD-10) | — | |
| `fs-matdb` manifest grammar, compiler, catalog | **Pattern + Tool**: author packs in-repo; validate with frankensim `xtask matdb-pack`/`matdb-catalog` run as an external tool in a separate pinned clone through rch. **No Cargo edge** | `data/matdb/rail-v1` | New posture "Tool" (propose adding to the session vocabulary) |
| `fs-convection::CorrelationCard`, kitchen `status.json`/`unknowns.tsv`/claims registry | **Pattern** | `frr-degrade` cards; `data/railroads/assets/*`; `registries/rail-claims.json` | |
| `fs-rand` Philox, `fs-evidence` colours | **Lift** (as mining wave 0) | `frr-core` | |
| Any frankensim type in an frr authority type | **Forbidden** (mining R-1) | — | Kernels take an `FnMut() -> bool` cancel closure (R-2) |

### 9.7 How maintenance optimisation consumes degradation

**Per-segment state (DESIGN):**
```rust
pub struct SegmentAssets {
    pub id: TrackSegmentId,                 // owned by the network pass (NARN arc + milepost range)
    pub maintainer: PartyRef,               // Rights layer: maintainer may differ from owner (E070)
    pub rails: [RailState; 2], pub ties: TieCohorts, pub geometry: GeometryState,
    pub cwr: Option<CwrState /* rnt: Belief<°C>, lateral_resistance: ConsolidationState */>,
    pub turnouts: Vec<TurnoutState>, pub structures: Vec<StructureRef>,
    pub friction: FrictionMgmt, pub clocks: AssetClocks /* mgt_since_{install,grind,tamp,ut}, years */,
    pub track_class: FraClass, pub slow_orders: Vec<SlowOrder>,
}
// Truth side only (sealed in frr-gen worlds): LatentDefect{kind, size_frac_head_area, init_mgt}.
// Agent side: Belief over defect population, updated by inspection reports with POD(a).
```

**Processes:**
- Inspections (`UltrasonicTest`, `GeometryCar`, `Visual`, wayside detectors), each with POD or measurement-error models.
- A **regulatory rule engine** compiled from eCFR 49 CFR 213:
  - §213.237 intervals and targets (FACT, EV-009);
  - §213.113 remedial actions, whose table is images in eCFR and must be transcribed manually;
  - Subpart C geometry limits by class;
  - 237 bridges.
- Rules are *hard constraints and triggers*. They are never a reward term an agent may trade.

**Actions:**
```rust
pub enum MowAction {
    UltrasonicTest{ interval: Interval }, GeometryCarRun, VisualInspection,
    Grind{ passes: u8, profile: GrindProfileClass }, Relay{ grade: RailGrade, section: RailSection }, Transpose,
    InstallLubricator{ kind: LubeKind }, TorFrictionModifier{ on: bool },
    TieProgram{ ties_per_mile: u32, kind: TieKind }, Surface{ stabilize: bool }, Undercut, ShoulderClean, Drainage,
    Destress{ target_rnt_c: f64 }, Remediate{ defect: DefectRef, code: RemedialCode },
    SlowOrder{ mph: u8, until: Until }, TrackClassChange{ to: FraClass },
    TurnoutComponent{ which: TurnoutPart }, BridgeRepair{ .. }, BridgeReplace{ .. },
}
```

**Planner tiers (DESIGN):**
1. **Segment tier.** A threshold/DP policy on the hidden-state grid using `DegradationLaw::kernel` (a POMDP with defect-size and RCF-depth bins, belief updated by POD-weighted reports). It emits a **bid curve**: the value of each action at each time.
2. **Network-programme tier.** Annual programme selection as a knapsack/MIP. Constraints: capital and opex budgets, gang availability, and **track-time windows**. Track time is maintenance-window capacity priced by the service layer's capacity duals, so maintenance and service are coupled through prices, not shared state. Solved by Lagrangian decomposition over corridors (scale: E043 says no Class-I-scale MIP without decomposition).
3. **Gang scheduling tier.** Routing and sequencing of rail, tie and surfacing gangs per region (small MIP via `fsci-opt`/`fnx`, E043).
4. **Tactical tier.** Weekly defect remediation and slow-order choices. Heat-day slow orders come from the CWR margin.

Every programme item is a **DecisionCard** (mining §22 pattern) priced in avoided cost:
- avoided service failures × consequence;
- avoided slow-order delay × service-layer delay cost;
- avoided relay through life extension;
- minus action cost;
- minus track-time cost.

DecisionCards carry no authorisation field (agents prepare, humans authorise; E011).

**Effects emitted to other layers (typed events):**
- `SpeedRestriction{segment, mph, interval, cause}` and `TrackTimeWindow{segment, start, dur}` → service layer (run time, capacity, reliability) → commercial layer (service reliability in TLC, E065).
- `CapexEvent{property_account: Account8Ties | Account9RailOtm | Account11Ballast | Account6Bridges | …, units, amount}` and `OpexEvent{mow_category}` → FA bridge as summary postings per (maintainer, account, month, book) (E014). Group depreciation is not in FA (E049; OPEN-B6-07).
- `RiskEvent{kind: ServiceFailure | Derailment{cause} | Buckle, consequence}` → casualty expense and the safety ledger.
- `AvoidableCost{segment, time_driven, traffic_driven}` → branch economics (sell, abandon, downgrade class; EV-019) and trackage-rights maintenance-cost recovery (Rights/commercial).

**Gym (`MowEnv`, following E046):**
- Observations: inspection reports, detector alarms, traffic and weather forecasts, budget, open slow orders. Access classes forbid latent truth.
- Actions: programme tier and tactical tier.
- Reward: time-integrated −(capex + opex + delay cost + casualty cost).
- Regulatory violations **terminate** the episode with a violation flag, as distinct from truncation at the horizon.
- Foils: a regulatory-minimum policy; a fixed-cycle policy (e.g. grind every N MGT, ties on a fixed cycle).
- Upper bound: an oracle policy with truth access (evaluation only).
- Negative control: a random policy.
- Truth families in `frr-gen` (needed to avoid circularity):
  - **TF-A**: physics-informed truth plus model-form noise;
  - **TF-B**: empirical-only truth;
  - **TF-C**: literature-range truth with parameters drawn up to 1.5× outside the published ranges.

  A policy claim needs robustness across at least two families.
- Every output carries `reality: no-claim`.

### 9.8 Proof obligations, gates, kills

**Proof obligations:**
- **PO-DEG-1 (tonnage conservation).** For every epoch, Σ over segments (segment MGT × segment length) equals the traffic layer's gross ton-miles on those segments, exactly (integer short-ton-miles).
- **PO-DEG-2 (monotone damage).** Between maintenance events, every damage state (wear area, RCF depth, defect size, Miner sum, TQI) is non-decreasing. Each action's reset is typed and bounded. Grinding removes at most its declared depth; tamping resets TQI to a declared fraction, not to zero ("track memory").
- **PO-DEG-3 (truth separation).** No observation channel carries a latent defect size, true RNT or true lateral resistance. This is checked by an access-class audit test.
- **PO-DEG-4 (regulatory hard constraints).** Every simulated policy logs compliance with 213.237 interval, 213.113 remediation and Subpart C limits. A violation terminates the episode. A reward term cannot buy one.
- **PO-DEG-5 (colour).** A card is never above Estimated unless it has a held-out validation on real data (design partner, sealed corpus). A composite (card plus response surface) takes the weakest colour.
- **PO-DEG-6 (determinism).** `frr-degrade` and `frr-mow` stepping is bit-identical per seed across ISAs, using lifted `det` math (D1 target).
- **PO-DEG-7 (units).** Every imperial input (MGT, short tons, lbf, °F, mph, in) enters through `frr-units` with exact conversion constants (1 short ton = 907.18474 kg).
- **PO-DEG-8 (ethics).** Real-asset risk outputs (bridges, segments) are internal-only and never published as rankings (E093). Public demos use synthetic worlds only.

**Gates:**
- **GATE-DEG-RANK.** T-001 and T-002 complete before M1 degradation build-out. If the top-3 rows of §9.1 change by monetised materiality, re-sequence the M1 card work.
- **GATE-RAILV1-T1.** R1, R2, R4, R5 and B1 pass delivery steps 1–4 through T-006. Each step-3 consumer must match its independent reference:
  - Paris growth life within ±30%;
  - Hertz within 1% of the closed form;
  - RainflowMiner within 1% of the handbook example.

  Only then is FD-FSIM-RAIL-01/02 sent upstream.
- **GATE-PHYS-LINK.** No DegradationCard may carry a `physics_link` until T-003 passes for that phenomenon: all signs correct, and ratios within a factor of 2 where a published ratio exists.
- **GATE-CWR.** T-005 reproduces ORD-13/16 T_b,min within ±3 °C before the CWR margin drives heat slow orders in the gym.
- **GATE-INTERVAL.** T-004 within ±30% before the rail-integrity kernel uses physics N_g. Until then N_g is a literature-range prior with colour Estimated.

**Kill criteria:**
- **KILL-PHYS-GYM.** If, after M2, T-007 shows that the physics-informed policy does not beat the empirical-card policy by ≥5% expected cost out of regime in ≥2 truth families, remove `physics_link` from the runtime. Physics stays as offline explanation only.
- **KILL-GEOMAT-PACK.** No ballast, subgrade or soil matdb pack is authored until a stress-dependent resilient-modulus consumer exists (FD-FSIM-RAIL-09) (EV-008). Soils remain field covariates.
- **KILL-UPSTREAM-CRITPATH.** No M0–M2 milestone may depend on any FD-FSIM-RAIL item landing upstream. Each has an in-repo fallback (§9.3).
- **KILL-MGT-IN-MATDB.** Any proposal to put MGT life curves, defect rates or survival models into a matdb pack is rejected on sight (§9.4 rule).
- **KILL-RAILV1-LICENCE.** A pack whose licence row names a grant the source did not make (AN-005) is not committed.

### 9.9 Galaxy-brain cards (illustrative values)

**GB-B6-1 — Rail life versus MGT, curvature and lubrication (Archard).**
- **Equation.** Wear area per MGT is W = n_ax · k · N · γ / H, where:
  - n_ax is axle passes per MGT;
  - k is the Archard coefficient;
  - N is the gauge-corner normal load;
  - γ is the creepage (sliding per unit rolling);
  - H is hardness.

  Life L = A_allow / W.
- **Substituted (illustrative):**
  - n_ax = 2.8e4 (A-004), N = 60 kN, γ = 0.01, H = 3.5 GPa, A_allow = 600 mm²;
  - dry, severe regime, k = 5e-4 → W = 2.4 mm²/MGT → L ≈ 250 MGT;
  - lubricated, mild regime, k = 2e-5 → W = 0.096 mm²/MGT → L ≈ 6,250 MGT, so fatigue governs first (~1,000 MGT, illustrative).
  - At 60 MGT/yr that is about 4 years against about 15 years.
  - With relay at $500k per track-mile, illustrative, a 0.5-mile curve costs $62.5k/yr dry against $16.7k/yr lubricated, a saving of ~$46k/yr against a lubricator at ~$10–20k/yr.
- **Intuition.** The wear coefficient spans about two decades between regimes and swamps every other input. Physics cannot supply k. It supplies the *regime boundaries* and how N and γ scale with curvature, axle load and friction state. Data supply k per regime. That is H-003 in one line.
- **Assumptions.** Archard is linear in N·slip; γ comes from steady curving; hardness is constant (work hardening ignored); one contact zone.
- **What would flip it.**
  - RCF governs before wear on lubricated curves. Lubricant can promote crack growth, and too little wear lets cracks grow: the "magic wear rate". Then grinding policy, not lubrication, dominates.
  - Lubricator carry distance is short enough that most of the curve stays in the severe regime.
  - Premium rail shifts the dry regime boundary.

**GB-B6-2 — CWR buckling margin.**
- **Equation.**
  - Thermal force P = E·A·α·(T_rail − RNT) per rail.
  - Margin M = ΔT_allow(lateral resistance, curvature, misalignment) − (T_rail − RNT).
  - Heat slow order when P(M < 0) > p*.
- **Substituted (illustrative):**
  - E·A·α = 20.5 kN/°C per rail (A-003);
  - T_rail = 60 °C (air 38 + solar 22);
  - design RNT 38 °C, drifted to 28 °C, so ΔT = 32 °C and P = 656 kN per rail;
  - ΔT_allow ≈ 40 °C for consolidated tangent track and ≈ 25 °C for a freshly tamped curve (ORD-13/16-style values, illustrative);
  - margin +8 °C (safe) against −7 °C (slow order or destress).
- **Intuition.** Rail steel data (α, E) are known to about 2%. The decision is driven by the RNT *belief* (±5–10 °C [U]) and the post-tamp lateral resistance. So the value of information lies in RNT measurement and in not tamping curves just before the summer. Weather (NOAA) sets exposure, physics sets the margin function, and the matdb contributes two precise numbers.
- **Assumptions.** Uniform rail temperature along the segment; energy-method margin; lateral resistance consolidation recovers with MGT.
- **What would flip it.** RNT measured to ±2 °C; dynamic stabilisation after tamping; or buckling hazard per hot day low enough that slow-order capacity costs exceed avoided risk. The last case shows the policy is over-conservative.

**GB-B6-3 — Ultrasonic interval against the 213.237 service-failure target.**
- **Equation.**
  - Service failures per mile-year SF = λ · MGT_yr · P_miss.
  - P_miss = E[(1 − POD)^K], where K is the number of tests inside the growth window N_g (from detectable to critical, Paris).
- **Substituted (illustrative):**
  - λ = 0.01 defects/mile/MGT, MGT_yr = 60, N_g = 25 MGT, POD = 0.9.
  - I = 30 MGT: K ∈ {0, 1} with P(K=1) = 25/30 → P_miss = 0.25 → SF = 0.15, which **exceeds** the 0.1 Class 4–5 target (EV-009).
  - I = 15 MGT: K ∈ {1, 2} with P(K=2) = 0.667 → P_miss = 0.333·0.1 + 0.667·0.01 = 0.040 → SF = 0.024.
  - Extra cost about $150/mile-yr (two more tests at $75, illustrative), against avoided failures 0.126 × ~$70k ≈ $8.8k/mile-yr.
- **Intuition.** N_g, the frankensim Paris integral with rail Paris data, decides whether the regulatory maximum interval is safe. On heavy lines the extra testing is nearly free relative to consequences, so the binding constraint is test-vehicle capacity and track time: a scheduling problem for `frr-mow`.
- **Assumptions.** Uniform phase of initiation relative to tests; POD independent across passes; λ independent of interval.
- **What would flip it.**
  - N_g ≫ I (modern head-hardened rail at moderate stress): extra tests are waste.
  - Winter thermal tension shortens N_g, so intervals should be seasonal.
  - POD is correlated across passes (the same shadowed defect is missed repeatedly), which raises P_miss sharply.

**GB-B6-4 — Density economics: time-driven against traffic-driven maintenance.**
- **Equation.** Cost per track-mile-year C = a + b·MGT. Cost per kGTM = (a + b·MGT) / (1,000·MGT).
- **Substituted (illustrative):** a = $12,000 per track-mile-year (tie decay, vegetation, inspection, drainage), b = $1,500 per MGT. At 2 MGT: $7.50/kGTM. At 50 MGT: $1.74/kGTM, a 4.3× ratio.
- **Intuition.** Low-density branches are dominated by time-driven decay that losing traffic does not avoid. Branch sale, abandonment or class-downgrade analysis needs *avoidable* a and b separately (EV-019). So every card must type its drivers as time-driven or traffic-driven, or branch economics comes out wrong in sign.
- **Assumptions.** Linear in MGT; no deferred-maintenance backlog.
- **What would flip it.**
  - A short line accepts Class 1–2 speeds, making part of a avoidable. That is why `TrackClassChange` is an action.
  - Heavy-axle traffic makes b superlinear in axle load, so the axle-load exponent (row 4) matters more than density.
  - Cross-check b against URCS's variable maintenance unit cost (E087).

### 9.10 OPEN items (cheapest resolving step)

- **OPEN-B6-01.** Does frankensim accept new interface/connection laws (FD-06…09) before Component v1? AN-004 suggests yes for owner-sponsored domains. *Step:* one coordinator question citing bead `3gc12.8.3` and commit `a934272637`.
- **OPEN-B6-02.** Exact rail Paris C/m, K_IC, α(T) and E(T) values and rights statements in ORD-24/23, ORD-88/13 and the bainitic report. No NIST rail-steel source was found (EV-021). *Step:* open the PDFs, transcribe one table, read the SF-298 distribution block (1 agent-day).
- **OPEN-B6-03.** A public measured rail-wear-rate source (mm²/MGT against curvature and lubrication), the positive control for T-003 and the reference for I2. *Step:* a ROSAP search for FAST/HAL rail wear reports (0.5 day).
- **OPEN-B6-04.** A public wheel-steel property source. *Step:* search FRA wheel reports and producer pages (0.5 day).
- **OPEN-B6-05.** Form 54 cause-code to phenomenon mapping, including the code for buckled track/sun kink and tie-related codes. *Step:* download the Appendix C cause-code PDF (railroads.dot.gov "train accident cause codes") (0.5 day).
- **OPEN-B6-06.** Availability of R-1 Schedules 410/330/335/750 at account granularity in the 2025 workbooks, and 721/722 in earlier years. *Step:* open one carrier's 2025 and 2015 workbooks (0.5 day; R5 already extracted BNSF 2025).
- **OPEN-B6-07.** Group depreciation for railroad property accounts against FA's per-acquisition straight-line method (E049). *Step:* hand off to the accounting pass. Interim: summary postings per property account.
- **OPEN-B6-08.** A public rail-temperature prediction model (air → rail). *Step:* ROSAP search, "rail temperature prediction" (0.5 day).
- **OPEN-B6-09.** SSURGO and the Scheffer decay index: licence row and field list. *Step:* read the NRCS and FPL pages (0.5 day).
- **OPEN-B6-10.** Does the owner hold AREMA/AAR documents that could form a *sealed* private corpus (`seal_corpus`) for values with no public source? *Step:* ask the owner (one question).
- **OPEN-B6-11.** Design of the truth families TF-A/B/C for T-007, so that the gym is not circular. *Step:* a one-page design note in M1 before any policy result is reported.
- **OPEN-B6-12.** Transcribe the 49 CFR 213.113 remedial-action table (published as images). *Step:* manual transcription from the Federal Register (79 FR 4256), checked by a second agent.

### 9.11 Proposed vocabulary changes (for the session, not silently adopted)

- Add the posture **Tool**: using a sibling's binary or xtask as an external validator at a pinned commit, with no Cargo edge. It sits between Lift and Bridge.
- Add **DegradationCard** and **ResponseSurface** as Tier-C and Tier-P artefact names.
- Add the driver typing **time-driven / traffic-driven / environment-driven**.
- Keep evidence colour separate from regulatory status (R1 §5.2 item 6). `NoRegulatoryCertification` is a separate flag.

---

## 10. Residual risk and self-critique

- **The ranking rests on [U] priors.** T-001 and T-002 are cheap and could reorder the middle rows, especially ties against geometry and wheels against CWR. Rail integrity at #1 has the strongest support (EV-010, EV-009). "Fuel may be the largest physics-driven money line" is unresolved and has been handed off. A coordination gap is possible: if the service pass does not pick fuel up, nobody owns it.
- **H-003 could be "having it both ways".** A hostile reviewer from another model family would attack first here: response-surface scalers add parameters that free data cannot constrain, so "physics-informed" could be physics theatre. The defences are GATE-PHYS-LINK (a sign/rank test per card), KILL-PHYS-GYM, and the explicit statement that physics never supplies *levels*, only regimes, ratios and growth life. If T-003 fails for wear (row 2), the wear row reverts to H-002 and the frankensim tribology contribution shrinks to data plus oracle tests.
- **Gym circularity.** If the truth generator uses the same physics as the policy, the physics policy wins by construction. T-007 is deliberately deferred and needs ≥2 truth families plus a negative control. Until then no "physics improves maintenance" claim may be made (loss #1).
- **Upstream dependency on frankensim maintainers.** The convergence epic could pause data intake. The in-repo fallbacks make this a loss of *ambition* (E003), not of schedule. If the owner treats upstream landing as the success criterion, this design under-delivers until Component v1.
- **Licence.** The attributed-facts posture follows frankensim practice (EV-007) and US law [U]. Canadian and Mexican reuse and global redistribution of a compiled corpus are owner decisions. CC BY-NC-ND sources are used for facts only. A reviewer may argue that systematic extraction of a paper's full table is not "facts only". Mitigation: extract only the values a consumer needs, cite tables, and never reproduce layouts.
- **Verification depth.** The FRA reports were verified as *existing* (abstracts and covers), not read. Every pack row in §9.4 is a plan until OPEN-B6-02 closes. The 213.237 figures came from the eCFR API through a summarising fetch. Re-read the section text before encoding the rule engine.
- **Scope seams.** Wheels, bearings and locomotives straddle this pass and the equipment/service passes. Bridges are data-poor by structure (E081). Their rows may stay synthetic-only for the whole horizon, which is honest but limits the bridge-capital story to scenario analysis.
- **What a hostile reviewer would attack next.**
  - The choice to keep MGT life curves out of matdb. Defended by frankensim rule 2 and mining §13.10, but a reviewer may see it as under-using the database.
  - The claim that ties have low decision leverage. Tie programme *placement* (spot against out-of-face, clustering of bad ties) may have more leverage than assumed [U]; T-008 and a tie-cluster card should test that.
