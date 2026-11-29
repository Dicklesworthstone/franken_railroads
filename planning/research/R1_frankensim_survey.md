# R1 — frankensim deep survey

> Provenance: subagent survey run 2026-11-27 during the franken_railroads planning session (study phase, before any planning skill). Verbatim hand-back kept as research evidence. Claims inside are the surveying agent's; they were spot-checked, not independently audited, unless the plan cites them with an audit ID.

  # frankensim study for `franken_railroads`: platform, materials database, rail gaps, extension rules
  
  **HEAD:** `fa79f7eb05` (2026-11-27 17:42, "kitchen-web: keep the hood…"). The working tree has 151 uncommitted paths, including `Cargo.lock` and `README.md`.
  
  **Method:** read-only. I read docs, contracts, Cargo manifests, source and data, and grepped. I built nothing, because a build would write `target/`. LOC means `.rs` lines including tests; "tests" means `#[test]` attributes.
  
  **Tags:** **[V]** means I checked it in code, data or registry files. **[D]** means I took it from a doc or contract and did not confirm it in code.
  
  **Full per-crate table:** `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/crates.txt` (columns: crate|LOC|tests|description).
  
  ---
  
  ## 1. What frankensim is
  
  ### 1.1 Thesis and doctrine [D]
  Source: `COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md` §0–§4, marked "technical constitution" as of 2026-11-24.
  
  - **Mission:** "given a physics-based objective and constraints, synthesize the geometry that optimizes it."
  - **Approach:** one typed algebra in pure safe Rust, in which geometry, fields, operators, derivatives, error bounds, budgets, provenance and cancellation travel together (`Certified<Field>`). It explicitly rejects the "archipelago" of separate CAD, mesher, solver and optimizer tools.
  - **Decalogue P1–P10:**
    - P1: Franken-only dependencies, no FFI or BLAS.
    - P2: determinism as a contract.
    - P3: everything differentiable or certifiable.
    - P4: budgets first.
    - P5: structure preservation (FEEC, symplectic integrators, ports).
    - P6: matrix-free and roofline-honest.
    - P7: cancellation-correct compute.
    - P8: complexes and cochains as the one data model.
    - P9: provenance-complete.
    - P10: agent-first, with the "Five Explicits" (units, seeds, budgets, versions, capabilities) never implicit.
  - **Twelve Big Bets:** chart-based geometry with a Rep Router, PGA/CGA, FEEC+CutFEM+port-Hamiltonian coupling, adjoints everywhere, e-processes/conformal, Riemannian optimization, certificates/SOS, cancellation as a numerical primitive, learned surrogates under certificates, the Design Ledger, sheaves, and a self-optimizing pipeline.
  - **Ambition tags:** [S] solid, [F] frontier, [M] moonshot. [M] never sits on the critical path.
  
  ### 1.2 Reality versus vision [D, cross-checked against registries]
  - **No validated or integrated capability exists yet.** `capability-maturity.json` registers 27 capabilities [V]:
    - 10 at L1, 17 at L2.
    - 0 at L3 (integrated workflow), L4 (experimentally validated) or L5 (supported product).
    - `thermal.conduction-solve` was demoted L3→L2 on 2026-11-24 because its receipt was stale.
  - **3-D solver scope (README "Limitations"):** "The only production-grade 3-D solver is steady conduction; the nonlinear solid and fluid solvers are 2-D on fixture meshes."
  - **Retired from v1:** IGA shells, turbulence on a mesh, compressible flow, FMM-VPM. No field-level FSI or transient multiphysics exists.
  - **Active governance:** convergence epic `frankensim-rc-1109-root-3gc12` (label `reality-check-2026-11-09`). AGENTS.md "Operating Rules" bind every agent [V, `AGENTS.md:233-331`]:
    1. **Compose, do not enumerate.** Coupled physics lands only as a `Component`, a connection/interface law, or a description plus an oracle test. No new pairing modules and no `*_with_*` entry points. This is enforced by `xtask check-enumeration` against `enumeration-ratchet.json`, for `fs-couple` and `fs-material`.
    2. **Behaviour is computed, never put in.**
    3. **Uncompiled source never lands on main.**
    4. Large files: no length limit, and no write-back of a partial read.
    5. Deletion during migration needs written owner approval (RULE 1: no file deletion stands without exception).
    6. Byte controls for instrument renders.
  - **Other house rules:** no branches or worktrees; no machine-hogging runs.
  
  ### 1.3 Layering [V, from `[package.metadata.frankensim] layer` in each Cargo.toml]
  Order: UTIL → L0 SUBSTRATE → L1 BEDROCK → L2 MORPH → L3 FLUX → L4 ASCENT ∥ L5 LUMEN → L6 HELM. `xtask check-layers` enforces direction.
  
  Counts [V]: UTIL 15, L0 7, L1 14, L2 22, L3 52, L4 34, L5 4, L6 46, TOOL 1.
  
  ### 1.4 Crate inventory
  - 195 `fs-*` directories: 174 in the root workspace and 21 standalone workspaces (mostly wasm) [V].
  - About 9.8M Rust lines: 6.5M in `src`, 3.4M in `tests`, across 7,455 test files [V].
  - About 70k `#[test]` attributes [V].
  - Every crate has a `CONTRACT.md` [D].
  - Size is not maturity. `fs-couple` (1.84M LOC) and `fs-material` (864k) grew by "enumeration". AGENTS.md records +822,563 lines in `fs-couple/src` in two weeks.
  
  Format below is kLOC/tests, then purpose.
  
  **UTIL**
  - `fs-qty` 9.9/96: compile-time dimensional analysis with 6 base dims including mol. Needs nightly `generic_const_exprs` [V `fs-qty/src/lib.rs:20`].
  - `fs-blake3` 13.8: content hashes.
  - `fs-evidence` 57/326: `Evidence<T>`/`Certified<T>`, `Color`, `ValidityDomain`, model cards.
  - `fs-obs`: event schema.
  - `fs-vvreg` 30/189: V&V benchmark registry.
  - `fs-vmanifest` 76.
  - `fs-govern` 40: governance-as-data.
  - Also: `fs-casebook`, `fs-propcheck`, `fs-detaudit` (G5 determinism audits), `fs-crosswalk` (regulatory vocabulary), `fs-wedge`, `fs-benchmark`, plus two proc-macro crates.
  
  **L0**
  - `fs-exec` 38.5/270: two-lane executor on asupersync; owns `Cx`, `CancelGate`, `StreamKey`, `TileKernel`, fixed-shape reductions.
  - `fs-math` 7.6/109: deterministic libm.
  - Also: `fs-substrate`, `fs-simd`, `fs-alloc`, `fs-soa`, `fs-tilelang`.
  
  **L1**
  - `fs-la` 33: dense, eigen, randomized NLA.
  - `fs-sparse` 14: CSR/BSR/SELL, AMG, deterministic assembly.
  - `fs-fft` 25; `fs-ivl` 11: intervals, Taylor models, exact predicates; `fs-cheb` 10; `fs-ad` 4; `fs-rand` 12: Philox keyed by logical identity, Sobol.
  - `fs-spectral` 25; `fs-symmetry`; `fs-modal` 67: certified eigenproblems; `fs-mms`.
  - `fs-tropical` 1: max-plus critical path and Karp cycle mean.
  - `fs-matdb` 26.7/160; `fs-thermochem` 124/907: NASA-9, equation-of-state laws.
  
  **L2**
  - `fs-geom` 62: Region/Chart.
  - Representations: `fs-rep-{sdf,mesh,frep,nurbs,voxel,neural}`.
  - `fs-mesh` 26: Delaunay tets; `fs-query` 21; `fs-topo`; `fs-ga` 4.9: PGA/CGA; `fs-motion` 7: certified motor tubes; `fs-xform`.
  - `fs-io` 29: STL/OBJ/PLY and strict faceted STEP behind a quarantine.
  - `fs-asbuilt` 16; `fs-conform`; `fs-fmm`; `fs-atmo` 17; `fs-airfoil`; `fs-orbit` 24: harmonic balance; `fs-phs` 121: port-Hamiltonian; `fs-shapeprog`.
  
  **L3**
  - Multibody and contact: `fs-mbd` 307/1925; `fs-mbd-material` 61; `fs-contact` 147/997; `fs-dcontact`; `fs-tribo` 90/754.
  - Solids and structures: `fs-solid` 451/2807; `fs-cutfem` 35; `fs-feec` 105; `fs-plate` 78; `fs-plate-transient`; `fs-nlmodal`; `fs-modalid`.
  - Materials and thermal: `fs-material` 864/6693; `fs-thermal` 124; `fs-conduction` 212; `fs-convection` 14; `fs-multiphase` 13; `fs-porous` 14.5.
  - Fluids and air: `fs-airflow` 241; `fs-flux` 289: incompressible NS; `fs-lbm` 519; `fs-gas` 250.
  - EM and control: `fs-em` 264; `fs-control` 2.6: three-phase current control.
  - Acoustics and aero: `fs-nuclear` 104; `fs-duct` 145; `fs-aeroac` 119; `fs-bem` 122; `fs-vpm` 40; `fs-wing`; `fs-airscrew`; `fs-wakeref`; `fs-psycho`.
  - Composition: `fs-couple` 1.84M/13.4k (mostly instrument acoustics); `fs-ports` 16.6; `fs-system` 78.
  - Scenario, time and solvers: `fs-scenario` 71; `fs-scene`; `fs-time` 57; `fs-solver` 18; `fs-adjoint` 16; `fs-dwr`; `fs-dd`; `fs-opdsl`.
  - Contracts and checks: `fs-iface`; `fs-contract`; `fs-ladder`; `fs-probe`; `fs-regime`; `fs-verify`; `fs-vfit`.
  - `fs-iga` is 0.4k lines (effectively a stub).
  
  **L4**
  - Optimizers: `fs-ascent` 47: L-BFGS, trust-region, augmented Lagrangian, NSGA-II; `fs-dfo` 37: CMA-ES, Nelder-Mead, Wasserstein DRO; `fs-bo` 16; `fs-opt` 26: problem IR; `fs-constraint`.
  - Topology and layout: `fs-topopt` 69; `fs-topols`; `fs-truss` 17: PDHG LP for truss layout; `fs-sos` 5.8: SDP/SOS.
  - UQ and inference: `fs-uq` 24; `fs-assimilate` 22: Kalman/EnSRF; `fs-voi`; `fs-robust`: CVaR; `fs-eproc`; `fs-race`.
  - Other: `fs-surrogate`, `fs-archive`, `fs-gen`, `fs-geocon`, `fs-lattice`, `fs-fab`, `fs-toleralloc`, `fs-dimine`; `fs-flyer` 83: Wright Flyer aircraft; `fs-vkplate`; and about 10 `*-e2e` campaign crates.
  
  **L5**
  - `fs-render` 488: spectral path tracer; `fs-viz` 9.6; `fs-img` 14; `fs-neuroshape-e2e`.
  
  **L6**
  - Product and agent surface: `fs-cli` 234; `fs-project` 29: `.fsim`; `fs-ledger` 50: on FrankenSQLite; `fs-matdb-store` 4; `fs-session` 36: capabilities and resource governor; `fs-ir` 79: FrankenScript IR.
  - Infrastructure: `fs-plan`; `fs-roofline`; `fs-report`; `fs-package` 15; `fs-checker`; `fs-recompute`; `fs-bisect`; `fs-spececo`.
  - Flagships: `fs-frame`, `fs-ornith`, `fs-vessel`, `fs-marquee`, `fs-vskeleton`.
  - Campaigns: `fs-euler-disc-e2e` 146 and other e2e crates.
  - Browser: `fs-wasm`, `fs-flyer-wasm`, 13 patent-demo `*-wasm` crates.
  - `fs-g1-train`: PPO/GAE on a stand-in environment; the only gym-like precedent.
  
  **TOOL**
  - `fs-evidence-runner` 107.
  
  ### 1.5 Core abstractions
  - **Units:** `Qty` with typed six-base `Dims` [V].
    - The parser recognises SI plus `in`, `min`, `h`, `d`, `L`, `degC`, `deg` [V, `fs-qty/src/parse.rs`].
    - There is no mile, mph, lbf, short ton or BTU, and no currency. The R1 survey notes money is deliberately excluded.
  - **Execution:** `Cx`, `CancelGate`, `StreamKey{seed,kernel_id,tile,iteration}` and `TileKernel` [V, `fs-exec/CONTRACT.md`].
  - **Geometry:** `Region`/`Chart`. `Chart::eval` takes `&Cx`, so all geometry is coupled to asupersync [D, R1].
  - **Evidence:** `Evidence<T>` and `Certified<T>` [V, `fs-evidence/src/lib.rs:927,964`]. `Color` [V, `color.rs:209`] has three values:
    - Verified (interval bounds);
    - Validated;
    - Estimated.
    - Composition can never be stronger than its weakest input ("no laundering").
  - **Composition kernel:** `fs_ports::component::Component` [V, `crates/fs-ports/src/component.rs:1537`]. It declares:
    - `ports()`, `class()`;
    - `stored_energy_j`, `stored_mass_kg`, carried-quantity and reaction-basis audits;
    - `limit_dt_s`, `next_event_s`;
    - `propose`/`admit`, which are pure and two-phase;
    - `encode_state`/`decode_state`, for durable snapshots.
    - `fs_system::System` steps Components atomically with an energy, mass and entropy ledger.
  - **Data model:** `.fsim` projects, `scenario.ir`, `scenario.assembly`, and content-addressed identities.
  
  ### 1.6 asupersync
  - Root `Cargo.toml` has `[patch.crates-io] asupersync = { path = "../asupersync" }`. Crates use `path = "../../../asupersync"` [V, `fs-exec/Cargo.toml:26,29`]. 38 crate manifests declare it [V].
  - **Version drift [V]:**
    - `constellation.lock` pins asupersync 0.5.0 @ `7a0f2f55`.
    - The committed `Cargo.lock` resolves 0.6.2.
    - The dirty working-tree `Cargo.lock` contains both registry 0.6.2 and path 0.7.0.
    - The local sibling is 0.7.0 @ `9c64d5d89`.
  - **Toolchain:** `nightly-2026-07-06` [V].
  - **Sibling Franken crates:** FrankenSQLite is a runtime dependency of `fs-ledger`, `fs-matdb-store` and `fs-vskeleton`. FrankenScipy and FrankenNetworkx are mostly dev dependencies or oracles.
  
  ### 1.7 Determinism model [V, `docs/DETERMINISM_CLASSES.md`]
  - Every contract declares one class:
    - `Deterministic`: bit-identical across runs, workers, build modes **and ISAs**. Transcendentals go through `fs_math::det`.
    - `DeterministicPerIsa`.
    - `Fast`: tolerance envelopes only, with the mode stamped in provenance.
  - Mechanisms: fixed-shape reduction trees, counter-based Philox keyed by logical identity, deterministic tie-breaks.
  - Audits: G5 audits by `fs-detaudit`. Goldens are pinned in `golden-couplings.json` under `docs/GOLDEN_POLICY.md`.
  - The claims registries compose determinism by the weakest owner: one-host < same-isa < cross-isa.
  
  ### 1.8 Evidence, provenance and gates
  - **Records:** content-addressed artifacts and events in the FrankenSQLite ledger (L1: 4 GC tests red on an upstream cascade-ordering bug [D]). Merkle evidence packages are re-checkable by `fs-checker`.
  - **Gauntlet:** tiers G0–G5 [D].
  - **xtask gates:** 41 `check-*` gates [V, `xtask/src/main.rs`], including layers, deps, contracts, unsafe, goldens, identities, schemas, maturity, claims, kitchen-claims, instrument-claims, enumeration, docs, libm, powi and constellation.
  - **Known-red suite:** `suite-known-red.json` is empty [V].
  - **Bridge-plan rules [D]:**
    - R1: claims read receipts.
    - R2: falsifier before feature.
    - R4: refuse by name, never approximate.
    - R6: no process porn.
    - R7: permutation and order are inputs.
  
  ---
  
  ## 2. The materials database
  
  ### 2.1 Where it lives [V]
  **Crates**
  - `crates/fs-matdb` (L1): typed, immutable schema plus the query evaluator. Contract is 1,396 lines.
  - `crates/fs-matdb-store` (L6): FrankenSQLite index plus a canonical-bytes vault.
  - `crates/fs-material` (L3): executable constitutive laws (`LawRegistry`).
  - `crates/fs-mbd-material`: material plus geometry → `SpatialInertia`.
  
  **Compiler and catalog**
  - `xtask/src/matdb_pack.rs` (8,951 lines) is the offline compiler. It owns parsing, licence admission and SI normalization.
  - `xtask matdb-catalog` provides discovery (`--search`, `--pack`, `--at`, `--range AXIS=LOW:HIGH`).
  
  **Data**
  - `data/matdb/seed-v1/`: 873 packs; its README is 4,723 lines.
  - `data/matdb/kitchen-v1/`: 118 packs (foods, oils, refrigerants, gases, kinetics, surfaces, dielectrics).
  - `data/matdb/textile-examples/`.
  
  **Docs**
  - `docs/MATERIAL_DATA_INVENTORY.md`, `docs/MATERIAL_DATA_EXPANSION_PLAN.md`, `docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md`.
  
  ### 2.2 Storage format [V]
  - **Source:** human-reviewable TSV. Each pack has a `manifest.tsv` and source files such as `properties.tsv`.
  - **Manifest grammar** (`frankensim.matdb-manifest.v1…v9`):
    - required rows: `pack_id`, `redistribution permitted|…`, `citation`, `license`;
    - `source <id> <path> <profile>`;
    - v2+ adds `property`/`axis` alias rows; v3 adds typed axis kinds.
  - **Source rows:** `observation`, `scalar`, `curve`, `sample`, `surface2d`, `uncertainty`, `validity`, `frame`, `joint`, plus `parameter`/`model`/`coefficient` for constitutive cards.
  - **Units:** every number carries an explicit unit field.
  - **Compiled binaries:** FSMATPK v8, FSINTPK, FSMCDPK v1/v2, FSMODPK, FSSPCPK. They are **not committed** and must reproduce from source.
  - **Frozen schema:** `matdb.pack` is frozen at v8 in `schema-policy.json`.
  
  **Profiles by corpus [V]**
  
  | Corpus | material-tsv-v1 | interface-tsv-v1 | contact-tsv-v1 | nasa9-v1 | species-v1 | constitutive-v1 |
  |---|---|---|---|---|---|---|
  | seed-v1 | 814 | 35 | 6 | 8 | 10 | 0 |
  | kitchen-v1 | 0 | 0 | 0 | 0 | 2 | 116 |
  
  All 116 constitutive model cards are kitchen laws: GAB sorption, Peng–Robinson, Maillard and similar.
  
  ### 2.3 Schema [V, `fs-matdb/CONTRACT.md` and `src/lib.rs`]
  - **`PropertyKey`:** a name plus `Dims`. One name cannot alias two dimensions.
  - **`Provenance`:** an empty source or licence is refused.
  - **`ObservationDataset`:** specimen, process, method and caveats. A claim that cites only a reference and has no observations can never become Validated.
  - **`PropertyValue`:** `Scalar`, `Curve` (strictly increasing knots), or `Surface2D` (two simultaneous axes with source-declared triangles), plus tensor components.
  - **`UncertaintyModel`:** `Unstated`, which is admitted but can never become a certified band; `HalfWidth`; `RelativeHalfWidth`.
  - **`InterpolationPolicy`:** `LinearInside`, `ConstantWithinValidity`, `TabulatedOnly`. Extrapolation is never implicit.
  - **`PropertyClaim`:** carries a `ValidityDomain`. Conflicting claims coexist, and there is no canonical overwrite.
  - **Statistics and normalization:** `JointStatistics` (PSD covariance/correlation blocks) and `NormalizationReceipt` (affine SI transform plus a hash of the source literal).
  - **Cards:**
    - `MaterialCard`/`MaterialStateId`: chemistry + phase + temper/process + revision, with `supersede` lineage.
    - `ConstitutiveModelCard`: data only; the law executes in `fs-material`.
    - `InterfaceSystemCard`: ordered surface A/B plus medium, third body, environment and named history. `(a,b)` and `(b,a)` hash differently.
  
  ### 2.4 Size and quality [V, counted over all TSVs]
  **Size**
  - 991 manifests.
  - About 6,394 property claims: 5,611 scalar + 746 curve + 37 sample.
  - 2,023 distinct property names. Most common: density 340, thermal_conductivity 263, specific_heat_capacity 211, tensile_strength 91, young_modulus 69.
  - 2,735 observations and 31,248 validity rows.
  
  **Uncertainty**
  - 6,218 of 6,397 uncertainty rows (97%) are `unstated`.
  - 172 absolute, 5 relative, 2 bounded.
  
  **Temperature dependence**
  - About 650 of the 746 curves are on temperature-type axes (`temperature` 529, `test_mean_temperature` 93, and others). `Surface2D` supports (T, x).
  
  **Strain rate**
  - Only 12 curves in 2 packs: `steel-a572-grade50-rate-murray2020` (the plate is "also certified A709-50") and `steel-a992-web-rate-murray2020`.
  - These are discrete target-rate groups (2e-5 to 2 s⁻¹), and interpolation is disabled.
  
  **Fatigue, fracture and wear data**
  - Essentially absent:
    - one endurance-limit row;
    - two Charpy rows (4140);
    - about 10 kinetic-friction rows.
  - No S-N curves, no Paris C/m and no K_IC.
  
  ### 2.5 Consumption API [V]
  **Direct queries on `ClaimSet`**
  - Methods: `query`, `query_typed`, `query_pinned(_typed)`, `query_envelope(_typed)` (box support), `query_line_typed`, `query_path_pinned_typed`, `query_joint(_typed)`.
  - Selection: `SelectionPolicy::{SingleClaimOnly, PreferObservationBacked}`. Ambiguity is a typed refusal.
  - Result: `MaterialAnswer`, which carries `Evidence<PropertySample>` plus a replay-verifiable `PropertyUsageReceipt`.
  
  **Store (`MaterialStore`)**
  - Methods: `open`, `ingest_pack/_bundle`, `seal_corpus`/`require_sealed`, `packs`, `properties_of`, `materials_with(range)`, `valid_at`, `evaluate(_typed)`, `discover(&DiscoveryRequest, &LawRegistry)`, `load_by_hash`.
  - Discovery reports Complete/Partial/Unavailable per candidate and gives ranked gaps.
  - Store answers are bit-identical to in-memory answers.
  
  **Projects**
  - `.fsim` projects bind regions to cards with optional `:claim <hex>` pins.
  
  **Consumers**
  - 37 crates depend on `fs-matdb`, and 42 depend on `fs-material`.
  
  ### 2.6 Rail-relevant materials
  
  **Present [V]**
  
  | Need | What exists |
  |---|---|
  | Bearing steel | `aisi-52100-cvm-hot-hardness`: NASA TN D-6632 chemistry and HRC versus temper. Seven 52100/100Cr6 interface packs (`lineira-del-rio-2025-100cr6-*` ×4 oil, `bougoffa-2024-*` ×2, `nasa-52100-{dry-air,gxl320a-vacuum}`). `pennzane-shf-x-2000-bearing-oil`, `rheolube-2000-pennzane-grease`. |
  | Structural/bridge steel | `steel-a36-onlinemetals-reference` (10 properties), `steel-a572-grade50-millplate-ssab-reference` (spec minimums), the A572-50/A709-50 and A992 rate packs, `steel-a500-grade-c-hss-sti-2021`, `rebar-a615-grade60-zhao2016-{m1,m4}`, AISI 1018/1045/4130/4140 (with CVN)/9310-carburized, `carbon-steel-cast-c033` (hardness only). |
  | Cast iron (brake shoe proxy) | `gray-cast-iron-s2-s`: pearlitic EN1561 grey iron; composition, microstructure, UTS 326 MPa, k 58.8 W/m/K. Not an AAR shoe specification. |
  | Concrete | CFAST normal-weight and lightweight (thermal only), `concrete-nsc-mix-iv-nistir6475` (f′c, static and dynamic E), four Moreno-2019 mixes, `quikrete-5000`, mortars, AAC blocks. |
  | Timber | `oak-white-fpl-gtr282`, `oak-northern-red-fpl-gtr282` (12% moisture content: MOE, MOR, compression ∥ and ⊥, shear, side hardness, shrinkage, transverse k, cp), ash, pines, Douglas-fir plywood. `waterborne-preservative-treated-lumber-fpl-gtr282` holds only process thresholds. |
  | Aggregate | `granite-jining-chen-yin-2024`: UCS, E, ν, ρ, Vp. Quartz, calcite, dolomite and kaolinite, mostly thermochemistry from mining work. |
  | Elastomers | `parker-e3609-epdm-2023`, `parker-n0674-nbr-2024`, nitrile/JP-8, Smooth-On silicones and VytaFlex urethane, PU foams. |
  | Polymers/composites | HDPE/LDPE/LLDPE/PP/PVC/PA12/PTFE/PEEK/UHMWPE, Hexcel and Toray CFRP/GFRP, FSRI composite deck board (thermal only). |
  | Conductors | `copper-annealed-iacs-nbs-hb100`, C11000, OFHC, `aluminum-ec-h19-nbs-hb109` (resistivity), plus many aluminium alloys. |
  | Lubricants and fuels | NAPC gear oils, Shell S2, Krytox, Braycote. Methane, iso-octane, FACE-G gasoline surrogate. |
  
  **Missing [V, by name and property grep]**
  - Rail steels: AREMA standard and head-hardened, EN 13674 R260/R350HT, bainitic.
  - Wheel steels (AAR Class A–D, ER7/ER8) and axle steels.
  - Weathering steel (A588, A709-50W, A847) and A709 HPS.
  - Prestressing strand (A416) and prestressed tie concrete.
  - Creosote and treated-tie properties.
  - Trap rock and basalt, LA abrasion, gradation.
  - **Any soil or subgrade material.**
  - Rail pads and their dynamic stiffness versus frequency.
  - Composite and recycled-plastic ties.
  - Composite brake shoes and pads.
  - Wheel–rail interface data (μ versus creepage, third body, sand, top-of-rail friction modifiers, flange grease).
  - Diesel, biodiesel and renewable diesel.
  - Catenary alloys (CuAg, CuMg).
  - All fatigue, RCF and fracture data.
  
  ---
  
  ## 3. Physics and simulation capabilities relevant to railroads
  
  | Area | What exists (crate path) | Rail gap |
  |---|---|---|
  | Multibody | `fs-mbd` [V]: articulated Featherstone ABA/RNEA with free-flight base, `rigid_rattle` prismatic carriage-on-rail joints (`src/rigid_rattle/distance/graph/prismatic.rs:9`), `rotordynamics`, `articulated_contacts`, `frictional_impact`, `tangential_friction`. `fs-time` [D]: Lie-group SE(3), generalized-α, symplectic, IMEX. | No wheelset, bogie, suspension, coupler or draft-gear model; no longitudinal train dynamics; no vehicle–track interaction. |
  | Contact and creep | `fs-tribo` [V]: Hertz closed forms, Cattaneo–Mindlin partial slip with longitudinal/lateral `creepage` plus spin kinematics (`src/partial_slip.rs:349-380`), Stribeck, rolling-loss rungs, Reynolds films, `ArchardLaw` (`src/lib.rs:1980`). `fs-contact`: certified broad phase, multi- and frictional contact. `fs-dcontact`. | **No Kalker linear theory, FASTSIM, CONTACT, Polach or Shen–Hedrick–Elkins** (zero grep hits). No non-Hertzian or conformal contact, no wheel/rail profile geometry. |
  | FEM structural | `fs-solid` [V/D]: small and finite strain, B-bar, CutFEM, J2/Chaboche/Hill plasticity (2-D and some 3-D modules), shells, rods, `frame2d`, buckling, Timoshenko and Euler-Bernoulli beams. `fs-plate` (DKT), `fs-truss`, `fs-frame`, `fs-modal`. | README: nonlinear solid is 2-D on fixture meshes. No Winkler/Pasternak foundation, no moving-load track model, no CWR thermal buckling. |
  | Fatigue, fracture, wear | `fs-material/src/fatigue/` [V]: Coffin–Manson–Basquin strain-life, Paris/Walker crack growth, critical-plane SWT/Fatemi–Socie, cyclic. `fs-solid/src/fatigue*` (rainflow, Miner). Ductile and cohesive damage, Johnson-Cook mentions, Archard wear. | No RCF (shakedown maps, Ekberg index, Dang Van: 0 hits). No profile-wear evolution. No data to feed these laws. |
  | Thermal | `fs-conduction` (3-D steady P1 FEM, the L2 capability), `fs-thermal` (enthalpy timelines, conduction networks), `fs-convection` (12 Nusselt correlation cards), gray radiosity [D]. | Brake, bearing (hot-box) and rail-temperature models would have to be composed from these. |
  | Fluids and air | `fs-flux` (FEEC incompressible NS), `fs-lbm` (D2Q9, D3Q19, voxel conjugate heat transfer), `fs-airflow` (fan and loss networks with certified operating points), `fs-gas` (conservative gas dynamics, reactors), `fs-thermochem`. | No train aerodynamics, tunnel pressure waves or diesel-cycle model. |
  | EM, drives, control | `fs-em` (planar magnetostatics), `fs-control` (three-phase current control with voltage limits), `fs-couple/src/induction_rotor` [V names]. | Traction motor and inverter at research-seed level only. |
  | Vehicle dynamics | Only `fs-flyer` (aircraft 6-DOF) and robot models. | None for rail. |
  | Discrete-event simulation | None. `Component::next_event_s` plus `fs-system` step negotiation is continuous-time hybrid event handling. Kitchen crew flow lives in `fs-mbd/src/kitchen_flow.rs` (spatial agents plus max-plus makespan). | No event queue, queueing or resource DES. Yards, crews and dispatch must be built. |
  | Graphs and network flow | `fs-tropical`: max-plus CPM and Karp max cycle mean. This is the classic railway-timetable stability algebra, a useful link. In the constellation, `franken_networkx/crates/fnx-algorithms` has Dijkstra, `preflow_push.rs` and `network_simplex_int.rs` [V filenames]. | frankensim itself has no shortest-path, flow or multicommodity layer. |
  | LP/MIP | None generic in frankensim. `fs-truss` uses PDHG for truss layout and `fs-sos` is an SDP solver. In the constellation, `frankenscipy/crates/fsci-opt` has `linprog` and a `milp` integrality API [V `lib.rs:1380`]. | MIP scale is unverified. |
  | Stochastic | `fs-rand`, `fs-uq` (Karhunen–Loève, polynomial chaos, QMC, multilevel Monte Carlo), `fs-eproc`/`fs-race` (anytime-valid tests), `fs-bo`, `fs-dfo` DRO, `fs-robust` CVaR, `fs-assimilate` Kalman/EnSRF, `fs-voi`, `fs-scenario` seeded stochastic loads. | Good substrate for a gym's uncertainty and evidence layer. |
  | Co-simulation | `fs-ports` Component plus `fs-system` kernel is the sanctioned path. `fs-couple` holds legacy pairings with Aitken and an `iqn_ils` module. Capability `coupled.multiphysics` is L1. | — |
  | Real-time | Wright Flyer plan §4.1/§7.2: three planes (TypeScript/three.js presentation, Rust→wasm simulation, native offline referee). Fixed 120 Hz tick in a Web Worker; compute p99 ≤ 6 ms against an 8.33 ms tick; hard lateness gates. Runs on `fs-flyer-wasm` and `fs-system`. Registered `demos.wright-flyer` at L1. | Template for an interactive railroad view. |
  | Rendering | `fs-render` (spectral path tracer), `fs-viz`, `fs-img`, `fs-wasm`, three.js apps in `apps/`. | — |
  | RL | `fs-g1-train`: PPO/GAE on a stand-in environment. | No gym API. |
  
  **`golden-couplings.json` is not physics coupling [V].** It records 143 semantic surfaces and 31 goldens, binding golden-hash tests to source version constants. `check-goldens` fails on drift.
  
  ---
  
  ## 4. The other plan docs and the extension protocol
  
  ### 4.1 `COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md` (3,043 lines) [D]
  - **Status:** superseded as a feature-stream plan by the convergence epic, but still the machine-domain charter. Its target was Geneva, gears, Wankel, PMSM, generator and ICE.
  - **Structure:**
    - §0: eight missing pillars (motion, interaction, fields, gas, matter/interfaces/history, coupling, machine stack, assurance).
    - §2 Extension Doctrine D1–D12, notably:
      - D2: matter is a typed constitutive graph;
      - D3: certified events;
      - D4: nonholonomic rolling lives in a Pfaffian distribution;
      - D5: typed ports;
      - D6: correlations stay Validated or Estimated, never promoted by code verification;
      - D7: reduced fidelity is a lane, not a lie;
      - D8: adjoint or a written excuse;
      - D9: verification is not validation;
      - D10: machines age;
      - D11: closed loop is part of the plant;
      - D12: one research bet per proof lane.
    - §3: mathematical spine. §4: new crate atlas.
    - §5: domain plans; §5.2 MBD, §5.3 contact, §5.10 matdb and tribology vocabulary, §5.12 degradation.
    - §6: coupling. §10: phases E0–E8 as capability ratchets. §15: operationalization (beads; contracts first; layer/cycle admission via a manifest fixture; dev-only oracles such as Chrono/Siconos; DSR lanes; a research-bet ledger).
    - Appendix B: material card sketch.
  
  ### 4.2 `COMPREHENSIVE_ADDENDUM_TO_FRANKENSIM_PLAN.md` [D]
  - 19 scored proposals that reframe frankensim as "an epistemic engine for physical claims".
  - **Flywheel:**
    - P9 certified speculation;
    - P2 tolerance-aware incremental recompute;
    - P10 version control for physics;
    - PE swarm memory and tombstones.
  - **Epistemic type system:**
    - P3 three-colour ledger;
    - PF colours applied to the objective itself;
    - P6 falsifier pairing;
    - PD Goodhart guard;
    - P12 evidence packages.
  - Also: P8 declarative queries, P11 "reality is just another chart", PC value-of-information queries, and P7 wedge/plugin surface.
  
  ### 4.3 `COMPREHENSIVE_BRIDGE_PLAN_FOR_FRANKENSIM.md` [D]
  - Historical (September). It closed the plan-to-code gap for two journeys: Cooling 0.1 and the P2 marquee.
  - Rules R1–R7, and "convergence before breadth".
  
  ### 4.4 How a new domain extends frankensim in practice
  The commercial-kitchen program is the live template [V, files]:
  
  1. **Zero domain crates, generic physics only.** Generic L3 crates were added where needed (`fs-porous`, `fs-multiphase`). Domain behaviour sits in existing crates as Components (for example `fs-gas::burner`). Some domain modules landed inside core crates (`fs-mbd/src/kitchen_flow.rs`, `kitchen_human.rs`).
  2. **Domain description data.**
     - `data/kitchens/{descriptions,appliances,catalog,recipes,scenarios,grades}`.
     - Each family has `status.json`, recording `physics_present`, `physics_missing` and `provenance` with a source tier.
     - Each family also has an `unknowns.tsv`.
     - OEM specifications are anonymized on the wire.
  3. **Domain materials corpus** `data/matdb/kitchen-v1/` in the standard pack format.
  4. **Frozen domain schema** `scenario.kitchen` v1 [V, `crates/fs-scenario/src/kitchen.rs`], registered in `schema-policy.json`. The generic alternative is `scenario.assembly`.
  5. **Claims registry** `kitchen-claims.json` (schema `frankensim-kitchen-claims-v1`, 19 rows, all ungated) with `xtask check-kitchen-claims`:
     - A row is (subsystem, numerical_image, qoi) with owner_crates, exactness, implementation_status, gate (ungated/green/refused), live_default, determinism, evidence[], budget_row, and corpus_refs (`vvreg:`).
     - Rows are never deleted.
     - `live_default=yes` requires green plus a budget within 16 GiB, 8 cores and 3,600 s.
     - `instrument-claims.json` is the same pattern: 61 rows, 23 green, 1 refused, 37 ungated [V].
  6. **Maturity entry** in `capability-maturity.json`: id, level, crates, evidence refs and notes. L3 and above needs a cited lane plus a retained receipt at a HEAD no older than that lane; staleness window is 90 days.
  7. **Identities.** New content-hash domains must be registered in `identity-schemas.json` (105 identities, each with implementation and byte-schema fingerprints, `check-identities`) and in `identity-authorities.json` (125 required ids).
  8. **Schemas.** Only the 17 schemas in `schema-policy.json` are promised. Everything else can break.
  9. **Apps** follow the three-plane pattern (`apps/kitchen-lab`, `apps/kitchen-explorer`).
  
  **Material delivery definition** [D, `docs/MATERIAL_DATA_EXPANSION_PLAN.md` "What counts as delivery"]:
  1. Cited source with conditions, units, validity and uncertainty meaning.
  2. Pack compiles, ingests and is discoverable, including an unsupported-state refusal.
  3. A real physical consumer produces a material-dependent result against an independent reference.
  4. Inventory updated, with coverage measured by material × use case × operating domain.
  
  The same plan lists "asphalt/bitumen, sand, gravel, clay/soil, granite and limestone" as priority B–C. It says they "need stateful granular/porous constitutive support as well as data."
  
  ### 4.5 Rail keyword grep (repo-wide, excluding target/.git/.beads/node_modules) [V]
  - **Zero hits:** railroad, locomotive, bogie, sleeper, crosstie, AREMA, AAR, catenary, pantograph, derail, switchyard.
  - **False positives only:**
    - "railway": the "Railway Minute Track" watch dial (`apps/pocket-watch/src/watchScene.ts:3262`).
    - "wheelset": oven-cart wheels in `apps/kitchen-web`.
    - "freight": an 1861 Otis freight hoist (`fs-otis-wasm`).
    - "ballast": hydrostatic-test ballast and an arc-ballast resistor.
    - "rail": the Wright Flyer launch rail (`fs-flyer/src/simloop.rs:8`, `hcampaign.rs:220`), `fs-mbd` prismatic carriage/rail joints, and plywood `rail_shear_strength`.
    - "train": gear trains, ML training, `fs-g1-train`.
    - "track": tracking.
  - **Generic machinery that could be reused:** `fs-tribo` rolling creepage (used by the Euler disc) and the max-plus algebra.
  
  ---
  
  ## 5. How `franken_mining` consumes frankensim
  
  **Sources:** `planning/research/R1_frankensim_survey.md`, surveyed at frankensim `20463525d` on 2026-10-26. Plan sections §13.9 (line 1885), §13.10 (line 1960) and §27.1 (line 6190).
  
  ### 5.1 Pattern
  - **"Lift-only until re-convergence"** in every production posture.
  - **Why a Cargo dependency was refuted:**
    - two asupersync versions (0.5 vs 0.6) giving two `Budget` types and two runtimes;
    - nightly-2026-07-06 versus the suite's nightly-2026-08-31;
    - `cargo check --workspace --all-targets` exiting 101 on 15 targets;
    - out-of-repo `../../../asupersync` paths that break git dependencies.
  - **"Reimplement everything" was also refuted**, on cost.
  
  **Lift waves**
  - Wave 0:
    - `fs-math::det`;
    - `fs-rand` Philox/Sobol;
    - `fs-evidence` types with a stable-Rust `QuantitySpec` shim;
    - `fs-ivl` predicates;
    - `fs-sparse` (LDLᵀ, AMG);
    - `fs-eproc`, `fs-voi`, `fs-robust`, `fs-tropical`;
    - the Cx-free EnSRF core;
    - `fs-blake3`.
  - Wave 1: `VdbGrid`, and `winding.rs` with `atan2` swapped to `det::atan2`.
  - `fs-qty` is not lifted (nightly). A stable `fmine-units` is built instead.
  
  **Guards**
  - Each lifted file starts with `//! Provenance: frankensim <path> @ <commit>; licence; Changes; Left out`.
  - `registries/lifts.toml` holds `{source, commit, sha256_at_lift, target, guard_test}`, checked by `xtask check-lifts`.
  - Golden-hash or known-answer tests guard behaviour.
  - GATE-FSIM-DRIFT (quarterly diff of lifted regions) and GATE-FSIM-RECONV gate any Cargo dependency. RECONV requires all of:
    - exact asupersync rev equal to the suite pin;
    - green check;
    - matching toolchain;
    - a one-package-id spike.
  - Only after RECONV may a single `fmine-simbridge` exist. It is the only crate that may mention `fs_exec::Cx`, and it implements `fs_geom::Chart` so frankensim solvers (airflow networks, conduction-as-seepage, future Mohr–Coulomb FEM) can consume mining fields.
  - KILL-3 if RECONV never holds.
  
  **Rules**
  - R-1: no FrankenMining authority type mentions a frankensim type.
  - R-2: kernels take an `FnMut() -> bool` cancellation closure, avoiding a second `Cx`.
  
  **Materials (§13.10)**
  - Pattern plus format-compatible export: geomaterial packs in `frankensim.matdb-manifest.v1`, never editing frankensim's corpus.
  - Confidential client data goes only into **sealed** corpora (`seal_corpus`).
  - Three kinds of knowledge are kept separate:
    1. material properties → matdb;
    2. spatially varying properties → fields and block models;
    3. empirical laws → correlation cards modelled on `fs-convection::CorrelationCard` and D6, coloured Validated or Estimated.
  
  ### 5.2 Lessons, with updates since R1
  1. **R1 is a month stale [V].**
     - Crate directories went from 188 to 195.
     - The asupersync drift has worsened: lock 0.5.0, committed `Cargo.lock` 0.6.2, sibling 0.7.0.
     - Mining physics **did land upstream after all**. `fs-material/src/{comminution, cyanide_leach, separation, recovery}` and about 143 mining thermochemistry packs (`*-nbs1989`, `*-usgs-b2131`, `*-janaf-mining`, …) arrived from 2026-11-02 (for example `6454d962fe` Bond milling, `d6094c1a87` tenorite leaching), with about 71 related commits since 2026-10-28.
     - So contributing upstream is possible. It is subject to the enumeration ratchet on `fs-material`/`fs-couple` and to the frozen `matdb.pack` v8 schema; new axis kinds and property vocabulary are governed changes.
  2. **Platform maturity is low.** Everything a railroad needs is L1–L2 or unregistered, and there is no L4 validation. Any `franken_railroads` claim built on it can be Estimated at most until its own validation exists.
  3. **Spike first.** Try a path or git dependency in a separate clone, with a pinned commit and one asupersync package id, before choosing a posture. Plan for nightly and `Cx` coupling.
  4. **Licence gate.** Pack admission rejects an empty licence, and each manifest declares `redistribution`. AREMA, AAR, EN and ASTM specification values are copyrighted, so they likely cannot enter public `seed-v1`. Use public-domain or CC sources (FRA, NIST, NASA, FPL, open papers) or sealed private corpora.
  5. **Mining gaps that recur for rail:**
     - geomechanics constitutive models (Mohr–Coulomb, Hoek–Brown, critical state; R1 §6.2);
     - DEM;
     - unsaturated or Richards seepage;
     - MIP scheduling;
     - money and imperial units;
     - mining-scale data volumes.
     - Ballast, subgrade and track geotechnics will hit the same walls, and the expansion plan states that soil/aggregate data without a constitutive consumer fails step 3 of the delivery definition.
  6. **Doctrine traps:**
     - False-friend names: `fs-dimine` is dimensional knowledge mining; `fs-frame` is a seismic frame flagship.
     - Evidence colour is not regulatory classification. For rail, FRA, AAR or AREMA compliance is a separate type from Verified/Validated/Estimated.
     - Lift drift without headers and goldens.
  
  ### 5.3 Implication for `franken_railroads`
  The kitchen pattern is the fit if frankensim's physics and materials are to be extended:
  - generic Components;
  - a `data/matdb/rail-v1` corpus;
  - `data/railroads/*` descriptions with `status.json`/`unknowns.tsv`;
  - a `railroad-claims.json` plus a `check-*` gate;
  - a frozen scenario schema or `scenario.assembly`.
  
  The mining "lift plus bridge" pattern fits the layers frankensim lacks entirely: network, timetables, DES of yards and crews, commercial pricing, capital allocation, money, and the gym API. Those would use frankensim conventions (Five Explicits, colours, receipts, determinism classes) plus the allowed constellation crates (fnx-algorithms for flow and shortest path, fsci-opt for LP/MILP, FrankenSQLite). `fs-tropical` max-plus is a direct fit for timetable stability analysis.
agentId: a8e7cd22be2f2c9d1 (use SendMessage with to: 'a8e7cd22be2f2c9d1', summary: '<5-10 word recap>' to continue this agent)
<usage>subagent_tokens: 355174
tool_uses: 117
duration_ms: 1075426</usage>