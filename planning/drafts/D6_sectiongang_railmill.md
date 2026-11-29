## 18. Section Gang: assets, degradation, inspection and maintenance
<!-- D6, 2026-11-27. Sources read: drafter brief, PLAN_SPINE, B6 in full, B7 §6–10, B8, R1, R1b, targeted R5 and B1, MOR_CASE including Errata, FrankenMining §§0.1, 13.9–13.11, 16.5 and 27, the frankensim checkout at f2cc89fb856c, and the primary references identified below. Round 2 (integrator I3, 2026-11-27): R2 review C items 1 (shared `EventKey` home), 7, 8, 13 and 14, and the VALIDATION_round1 residuals for §§18–19. Sources read in round 2: 49 CFR §§213.237 and 213.240 (LII); Transport Canada Rules Respecting Track Safety, Part II Subpart F (2022-2023 page); NOM-003-ARTF-2023 (SIDOF text, partial: §1.2, chapter 3 and the index); the TU Delft author copy of Schotsman et al. (2025), Table 3 and the Data availability statement. -->

**DESIGN** `frr-assets` owns asset identity and history. `frr-degrade` owns the condition transition laws and planner kernels. `frr-mow` owns inspection, maintenance of way (MOW), physical work scope and scheduling. Train Sheet owns occupancy and execution of simulated track time. Rule Book owns the versioned legal predicates.

### 18.1 Doctrine

- **DESIGN** Register the physical thing that can age, fail or be replaced. Join it to Roadbed through dated mappings and to the Rights layer through dated responsibilities. Preserve the identity and history of each across changes to the others.
- **DESIGN** Maintain hidden condition in Test Track and beliefs from delivered observations. An inspection can change what a desk knows, what the rule engine requires, and what Train Sheet can admit, on three distinct clocks.
- **DESIGN** Use empirical cards where the decision evidence supports them. Let offline physics supply bounded covariates, regime changes and growth lives where its individual gates pass. Fit population levels to population evidence.
- **DESIGN** Put work, restrictions, unavailable equipment and missed connections into the operating plan. Compare complete intervention programs in paired replay before ranking them on congested resources.
- **DESIGN** Evaluate realized obligations as hard constraints. Rank feasible programs by the Roundhouse value contract, with model-conditional exposure and service reported on their own terms. Agents prepare and humans authorize, the owner default (OD-10, MF-14; stated once in D1 §0.4 item 2, r5, CO5-I1-3 (a)). Simulated work and restriction events travel through Train Sheet and cannot grant real movement authority. (B8 §§1.3, 1.6 and 2, OD-02, OD-07.)

### 18.2 Brenner verdicts

| Source | Final state | Consequence for Section Gang |
|---|---|---|
| B6 H-001, B6:62–78, 499–509 | **DESIGN** Physics-first rejected as the program. | Runtime condition stepping consumes cards and precomputed artifacts. A slow offline solver can improve a specific decision without dictating the operating architecture. |
| B6 H-002, B6:80–91, 519–531 | **DESIGN** Superseded as the exclusive model. | Empirical is the default for ties, turnout components, wheels, bearings and locomotive maintenance. Use explicit weak or synthetic priors where evidence is sparse. |
| B6 H-003, B8 §1.6, C-B6-01 | **DESIGN** Confirmed-provisional architecture. **HYPOTHESIS** Physics improves decisions under regime shift. | Runtime links are admitted by phenomenon and regime. A qualification fixture permits active surface cracks to shrink under wear while cumulative exposure increases. |
| B6 H-005, B6:127–131, 620–625 | **DESIGN** Superseded as a stationary plant model. | Retain condition-state Markov kernels as the planner interface, conditioned on action, exposure and the observation process. |
| B6 H-006, B8 §1.6 | **DESIGN** Deferred to Timetable and Train Sheet. | Hand over adhesion and friction-state inputs. The operating energy model owns resistance, traction, braking energy and fuel. The relative spend hypothesis awaits the T-ASSET-1 (was B6 T-001) census. |
| C-B6-02, B8 §1.6 | **DESIGN** Adopted. | Replay realized inspection, failure and response evidence through a distinct §213.237 machine. A modeled hazard threshold and a violated obligation have separate event types. |
| C-B6-03, B8 §1.6 | **DESIGN** Adopted. | Compute a replacement rate first. Infer its reciprocal as a life only under an explicit steady-state assumption. |
| CF-01, CF-06, CF-08, B8 §2 | **DESIGN** Adopted. | Use versioned span joins, Paymaster's single bridge contract and joint paired replay for congested programs. |

**DESIGN** Why. B6's level split preserves policy leverage where it could matter, such as an inspection interval that interacts with hidden defect growth. A uniform physics-first program would require local inputs the public data lack. A stationary life matrix would hide the effect of changing an interval, grinding strategy or axle-load mix. The hybrid supports both comparisons under the same planner contract. (B6:93–109, 257–266, 503–508.)

### 18.3 Asset taxonomy, identity and registry

**DESIGN** A turnout is the assembly that routes between tracks. Its frog is the component at the crossing of the wheel paths. A tie supports and locates the rails. Ballast is the granular support layer, and subgrade is the formation beneath the track structure. A maintenance cohort is a group carried together in the model under a declared common installation, exposure or replacement history.

| Physical family | Registry grain | Condition and actions |
|---|---|---|
| **DESIGN** Rail and welds | Track-slot and rail-side intervals, weld or joint points, installation lots where known. | Rail section, material and profile, wear, surface rolling contact fatigue (RCF), internal defects, grinding, transposition, repair, relay and retirement. |
| **DESIGN** Ties and fastenings | Individual items where observed or decision-relevant, otherwise dated cohorts with counts and footprints. | Type, age, decay or damage, restraint proxy, spot replacement and planned renewal. |
| **DESIGN** Ballast, subgrade and geometry | Layer and support intervals, plus located geometry observations tied to their measurement basis. | Settlement, fouling, drainage and track quality, with surfacing, tamping, stabilization, undercutting or drainage work. |
| **DESIGN** Turnouts and frogs | Assembly, components and the physical tracks served. | Points, frog and component wear and failures. Replace parts independently of the assembly where work scope identifies them. |
| **DESIGN** Bridges and culverts | Structure, supported track spans and identifiable components or openings. | Bridge structural condition, detail fatigue and load-rating evidence, the last as a dated `StructureRating` (below; r7, DR OP-03). Structure-imposed clearance (through truss, portal or overhead opening) is a dated structure attribute. Culvert drainage, blockage and condition. Repair, restrict or replace by scope. |
| **DESIGN** Signals and positive train control (PTC) wayside | Devices or assemblies, supported geometry and service dependencies. | Dated availability, inspection and renewal records, with empirical or scenario repair transitions. The registry contains no live control channel. |
| **DESIGN** Grade crossings | Crossing structure, track intersections and protection assemblies where supported. | Surface, warning system and availability, with inspections and renewal. The public inventory and the physical condition record carry separate provenance. |
| **DESIGN** Freight cars and locomotives | Fleet asset, positions and component installations. Location is a dated operating assignment. | Wheel wear or defects, bearing risk, brake wear or defects, detector observations, set-out, shopping and return to service. Brake-equipment condition (`BrakeEquipmentCondition`, §18.4) and suitability-relevant configuration (`CarConfigurationFact`, below) are dated installation facts (r7, DR OP-06, OP-17). |
| **DESIGN** Locomotive maintenance cycle | Unit plus component histories and shop visits. | Service hours, mileage, condition, next due work, queue, repair or overhaul, release and availability to Trip Plan. |

**FACT** The NTAD bridge layer inspected by the project supplies locations without condition. Form 71 contains self-reported crossing observations with varying vintages. Public materials omit many local track attributes and equipment histories. The inspected Form 55 view supplies a system-by-month train-mile marginal for Class I railroads. (E081, E082, E084, E092, MOR_CASE ERR-2, CF-09.)

**DESIGN** The registry can hold an observed object with unknown grade, condition, coverage or maintainer. A public crossing point or inventory row cannot stand in for an inspection. Applicable OSM features carry the ShareAlike lane and LIC-9 quarantine, and source-scoped state line inventories or verified operator disclosures retain their original support. Open and private observations flow through Waybill with independent attribution and read-set taint. (E083, E094, CF-04.)

**DESIGN** CF-01 defines three owners.

| Owner | Identifier and version | Rule for consumers |
|---|---|---|
| Roadbed (§12) | Immutable network IDs and versioned physical spans. | Section Gang references the pinned network `SpanRef` and revision. |
| Section Gang (§18) | Stable `AssetId`, dated installation history and versioned `SpanMapping`. | Asset work, inspection and exposure refer to the affected asset or installation and the mapping valid for the event. |
| Train Sheet (§15) | Scenario-local resource IDs with versioned span coverage. | Resolve windows and slow orders against the world resource projection before submitting simulated effects. |

**DESIGN** The registry uses immutable records for entity identity, installation, responsibility and mapping revisions. A serial, reporting mark, milepost, crossing number or NARN arc can locate evidence. It is a source or query reference. Valid time comes from effective records or bounded-lag observations. First-known and publication time are stored separately. A later record can correct a historical join with a new revision while preserving earlier as-known replay. (C-B1-01, CF-01, spine §7.)

```rust
// DESIGN sketches. Shared IDs, units, clocks and claims are owned by §§6–10,
// §12 and §32. Section Gang owns the asset, installation and mapping IDs.

pub enum AssetKind {
    Rail,
    Weld,
    TieCohort,
    Fastening,
    Ballast,
    Subgrade,
    Turnout,
    Frog,
    Bridge,
    Culvert,
    Signal,
    PtcWayside,
    GradeCrossing,
    FreightCar,
    Locomotive,
    Wheel,
    Bearing,
    Brake,
}

pub struct Asset {
    pub id: AssetId,
    pub kind: AssetKind,
    pub parent: Option<AssetId>,
    pub installed: Option<InstallationId>,
    pub physical_spec: Option<ClaimRef>,
    pub responsibility: Option<RightsClaimRef>,
    pub valid: ValidInterval,
    pub recorded_at: RecordTime,
}

pub struct SpanMapping {
    pub id: MappingVersionId,
    pub asset: AssetId,
    pub installation: Option<InstallationId>,
    pub network_version: TwinVersionRef,
    pub coverage: Vec<MappedSpan>,
    pub valid: ValidInterval,
    pub recorded_at: RecordTime,
    pub evidence: Vec<ClaimRef>,
    pub lineage: MappingLineage,
}

pub struct MappedSpan {
    pub span: SpanRef, // §12. Includes track slot.
    pub role: SpanRole,
}

pub enum SpanRole {
    InstalledOn,
    SupportedByAsset,
    ServedByAsset,
}

pub enum MappingLineage {
    Initial,
    Remapped { prior: MappingVersionId },
    Split { parents: Vec<MappingVersionId> },
    Renewal {
        retired: Vec<InstallationId>,
        work: CompletedWorkId,
    },
}

// What D2 §6.4's `SubjectRef::Asset(AssetVersionRef)` addresses (r5; CO4-I1-1 (b), CO5-I1-3 (b)). As for §12.5's
// network refs, Gauge keeps the ref opaque and it is the content hash of these canonical bytes: one record revision
// of one asset, with the installation and the SpanMapping version in force for its valid interval. A correction mints
// a new revision; an earlier revision still resolves for as-known replay.
pub struct AssetVersion {
    pub asset: AssetId,
    pub revision: u32,
    pub record: Asset,                         // the Asset row at this revision
    pub installation: Option<InstallationId>,  // installation in force over `valid`
    pub mapping: Option<MappingVersionId>,     // SpanMapping version in force over `valid`
    pub valid: ValidInterval,
    pub recorded_at: RecordTime,
}
pub struct AssetVersionRef { pub asset: AssetId, pub revision: u32, pub digest: ContentHash /* of AssetVersion */ }

// Clocks (D2 §6.3; r5 type lint): the valid clock is Gauge's window; the record clock is a ledger position and anchor.
pub type ValidInterval = ValidWindow;
pub struct RecordTime { pub ledger_position: u64, pub anchor: ContentHash }
```

**DESIGN** A split in the network projection remaps the same physical asset. If the physical registry itself is divided, record predecessor and successor coverage and carry the applicable installation and exposure histories into the resulting pieces. Physical renewal retires the affected installation, opens a successor for that scope and keeps the route or containing asset stable where appropriate. A replacement identifiable as a different physical item gets its own asset ID. Spot work can leave both old and new histories active on different parts of the same program segment.

**DESIGN** Reject ambiguous, gapped or double-covered assignments when exact coverage is required. A train can expose two rails and several supported assets on one passage. Count that passage once in the common track ledger, then project it onto each relevant component. Geographic remapping never creates extra traffic exposure. A documented regulatory segment has its own designation and may cover several maintenance planning units. (CF-01, CF-03, C-B6-02.)

**DESIGN** Why. Keying by milepost plus source arc changes the identity of surviving material when geometry or segmentation is corrected. Keying by the current installation alone loses the recurring site and work history. Explicit lineage allows both continuity and an auditable reset. Owner, operator, maintainer and paying entity are resolved independently under the dated rights record. (E070, B8 §2.)

**FACT (49 CFR §237.71, eCFR current text read 2026-11-28, amended at 91 FR 22747, 2026-04-28; r7, DR OP-03).** (e): where an inspection reveals that, in the railroad bridge engineer's determination, the condition of a bridge or component "might adversely affect the ability of the bridge to carry the traffic being operated, a new capacity shall be determined". (f): "Bridge load capacity may be expressed in terms of numerical values related to a standard system of bridge loads, but shall in any case be stated in terms of weight and length of individual or combined cars and locomotives, for the use of transportation personnel." (g): capacity "may be expressed in terms of both normal and maximum load conditions", and operation of equipment producing forces greater than the normal capacity "shall be subject to any restrictions or conditions that may be prescribed by a railroad bridge engineer". FR Doc. 2026-08254 (Docket FRA-2025-0129, RIN 2130-AD28), effective 2026-05-28, removed the former (e) and redesignated (f)–(h) as (e)–(g), so the weight-and-length rule is now (f), formerly (g). **FACT (Union Pacific allowable-gross-weight page, read 2026-11-28).** Where bridges cannot carry 286,000 lb cars, a car "may have a restriction of 268,000 lbs or further based on the length of the rail car"; shippers of cars "over 268,000 lbs. or less than 42 feet in length" request a clearance; hold "HE" marks a car "too heavy for the bridges based on its car length and gross weight"; and the map "is for informational purposes and should not be relied on for clearance authority" and "does not show all industry track restrictions". [49 CFR §237.71](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-237/subpart-D/section-237.71) · [FR Doc. 2026-08254](https://www.govinfo.gov/content/pkg/FR-2026-04-28/html/2026-08254.htm) · [UP allowable gross weight](https://www.up.com/about-us/maps/allowable-gross-weight)

**DESIGN (structure ratings are movement inputs; r7, DR OP-03).** Section Gang supplies the structural rating inputs of D5 §16.6's `EquipmentRouteCompatibility`. Each `StructureRating` revision is a dated claim about one structure on its carried track interval. It stays distinct from condition (§18.4) and fatigue (§19.5): the model never derives a rating from a condition state or a Miner sum. The consumer evaluates every rating in force on the route's structure intervals against the ordered vehicle basis of the exact consist and lading revision:
- `EquipmentTable` by each car's, locomotive's and declared combination's length and gross mass. A US `Authoritative` rating carries this (f) statement, and a standard-load number or influence envelope supplements it.
- `StandardLoadSystem` only through a registered conversion of the consist to that load system with its own receipt, never through a gross-weight class.
- `InfluenceEnvelope` through §19.5's `load_effect` on the ordered axle train at the movement's speed.
- Outcomes. A load within normal passes. A load between normal and maximum passes only with the `above_normal` conditions attached to the receipt (g). A load above maximum, or above normal where no maximum is stated, refuses that span. `Missing`, or a query outside the evaluator's support, is a scoped insufficiency, never a pass. `Estimated` screens and cannot admit a real loading decision. `ScenarioEnvelope` keeps synthetic scope.
- Re-rating (e). A structure finding recorded as possibly adverse to capacity ends the in-force revision's validity at the finding's committed key and opens a re-rating obligation. Until a new revision or a declared interim restriction exists, a real-loading claim on that span is insufficient.
- Scalar weight and clearance classes (D3 §13.8's restriction inputs, I2) stay screening indexes. A class pass never replaces the rating evaluation; a class failure may prune.

```rust
// r7 (DR OP-03): rating inputs for D5 §16.6's EquipmentRouteCompatibility.
pub struct StructureRating {
    pub id: StructureRatingId, pub revision: u32, pub structure: AssetId,
    pub interval: StructureIntervalRef,   // D3 §12.7's key { span, s0, s1 } of a `StructureInterval` (I2; was cited as §13.3): the carried track interval, by slot
    pub mapping: MappingVersionId,        // the SpanMapping in force (above)
    pub form: RatingForm,
    pub conditions: RatingConditions,
    pub speed_mm_s: Option<u32>,          // a speed condition the rating carries
    pub clearance: Option<StructureClearance>,
    pub valid: (Tick, Option<Tick>),      // a re-rating, restriction or (e) finding closes it and opens a new revision
    pub status: RatingStatus,
}
pub enum RatingForm {
    EquipmentTable(Vec<EquipmentRatingRow>),   // (f): weight and length of individual or combined cars and locomotives
    StandardLoadSystem { system: u16 /* registered standard bridge-load system */, normal: u32, maximum: Option<u32> },
    InfluenceEnvelope { card: InfluenceCardRef, limits: Vec<EffectLimit> },   // evaluated by §19.5's `load_effect`
}
pub struct EquipmentRatingRow { pub selector: EquipmentSelector, pub length_mm: (u32, u32) /* half-open */,
                                pub normal_gross_kg: u32, pub maximum_gross_kg: Option<u32>, pub max_axle_kg: Option<u32> }
pub enum EquipmentSelector { Car, Locomotive, Combination(u16 /* registered arrangement */) }
pub struct EffectLimit { pub effect: LoadEffectKind, pub location_mm: u32, pub normal: i64, pub maximum: Option<i64> }
pub struct RatingConditions { pub above_normal: Vec<MovementConditionRef> /* (g): prescribed restrictions */,
                              pub spacing: Option<SpacingCondition>, pub special: Vec<MovementConditionRef> }
pub struct SpacingCondition { pub min_gap_mm: u32, pub applies_above_kg: u32 }
pub struct StructureClearance { pub profile: ClearanceProfileRef /* the envelope form D3 §13.8 uses, I2 */, pub evidence: ClaimRef }
pub enum RatingStatus { Authoritative { evidence: EvidenceRef }, ScenarioEnvelope { card: CardId }, Estimated, Missing }
```

**Fixture (PO-ASSET-10; scratch-checked r7).** An authored 25 m simple span with a normal midspan-moment limit of 7,500 kN·m carries two six-car strings of four-axle 286,000 lb (129,727 kg) cars, 318 kN per axle, 1.78 m axle spacing in each truck. A 40 ft car (12.19 m over strikers, 7.32 m truck centres) produces about 8,344 kN·m and is refused; a 60 ft car (18.29 m, 13.41 m) produces about 6,430 kN·m and passes. On a 10 m span the same two strings differ by 0.2% (1,708 against 1,705 kN·m), because the two trucks across a coupler govern, so no length-free scalar ranks them on every span. Green control: an ordinary evidenced consist inside the equipment table passes unchanged. Named mutant `gross-only-rating`: a gross-weight lookup gives both strings the same outcome and must fail. Also: a rating whose (e) finding is open must give insufficiency, and a `ScenarioEnvelope` must never be reported as `Authoritative`.

**DESIGN (equipment configuration for suitability; r7, DR OP-17).** The registry holds a car's suitability-relevant configuration as dated installation facts (`CarConfigurationFact`): interior lining or coating, outlet and gate arrangement, loading configuration and other declared components. D5 §16.6's `EquipmentSuitability` reads them together with D5 §16.8's conditioning state.
- A configuration change made by shop work, such as relining or an outlet change, is a `RealizedIntervention` with its own completion identity (§18.6).
- A mechanical finding that removes suitability, such as damaged lining or an inoperable gate or outlet, is a mechanical finding. It routes to D5 §16.8's `MechanicalDispositionRecord` and clears only on matching return-to-service evidence.
- Conditioning (cleaning or prior-load removal) is not a defect and not §18 work. It is D5 §16.8's conditioning transition. It never clears a mechanical finding, and a repair never certifies conditioning.
- Concrete suitability rules (which lading needs which lining, which prior loads exclude which next loads) are scenario data or admitted source evidence. Section Gang ships no universal cleaning or compatibility policy.

```rust
// r7 (DR OP-17): suitability-relevant configuration, a dated installation fact.
pub struct CarConfigurationFact { pub asset: AssetId, pub installation: Option<InstallationId>, pub attribute: ConfigAttribute,
                                  pub value: ConfigValueRef, pub valid: ValidInterval, pub evidence: ClaimRef }
pub enum ConfigAttribute { InteriorLining, OutletsAndGates, LoadingConfiguration, Registered(u16) }
```

### 18.4 Runtime condition, degradation cards and kernels

**DESIGN** Tier C evaluates condition and exposure at declared epochs and at consequential events such as inspection, repair, renewal, weather regime change or the onset of an operating restriction. Section Gang uses the scenario's `i64` millisecond clock. It consumes exact traffic summaries with widened `i128` mass-distance in kg·mm. Million gross tons (MGT) denotes a million short tons in the US reporting convention used here. Conversion and rounding occur at the declared card or reporting boundary, with the original basis retained. (CF-03, B6:454–460.)

**DESIGN** Exposure is accounted at the crossing that incurred it (R1 review C item 10). §213.237 needs the passing gross mass over a specific rail length since a valid search. A train traversing two miles gives twice the mass-distance of the same train traversing one mile, yet contributes the same passing mass at each point it crosses. Even exact period totals can assign exposure to the wrong installation when an inspection, a partial relay or a plug-rail transfer falls inside the period, which can move an inspection due date or invert a renewal ranking. So Train Sheet emits ordered, spatially resolved **passage deltas** only at the boundaries where condition or duties depend on them (§15.18), alongside the exact period summaries. For each required physical interval, preserve the realized passage ID, the ordered crossing witness, track slot, coverage, crossing mass, axle basis and mapping revision. Project onto the in-force installation and designation. Accumulate passed mass per covered interval for MGT deadlines, and distance-weighted mass for usage. Split at partial-search, work and mapping boundaries. Coalesce a consist or a series of deltas only when doing so preserves every threshold crossing and its order relative to inspections and work. If position or intra-consist timing cannot resolve a binding threshold, refine that witness or record insufficiency. Accumulation is exact (CF-03), and the common track ledger is kept.

**DESIGN** Keep these quantities distinct throughout a run.

| Quantity | Examples | Transition |
|---|---|---|
| Cumulative exposure | Lifetime passed mass, axle count, calendar exposure and permanent wear removed from a specified installation. | Nondecreasing on its declared basis. Predecessor totals survive a replacement in history. |
| Active condition | Crack depth relative to the current surface, geometry deviation, ballast consolidation, neutral-temperature belief and remaining brake material. | State-specific transitions. Wear can remove material containing a surface crack. Weather and loading can shift geometry or margin. |
| Damage index | Cumulative Miner sum within a fixed detail and model basis, or a modeled wear integral. | Each law declares monotonicity and the effect of a typed, scoped repair or replacement. |
| Work-relative clock | Gross mass since grind, tamp or qualifying inspection, engine hours since a specific shop task. | Reset by the matching realized event, for the affected coverage only. |
| Realized outcome | Break, detector set-out, invalid search, shop return or regulatory response. | Discrete event linked to cause, realization tick and evidence. |
| Belief | Distribution or feasible interval over hidden state. | Predict with the admitted card, then update using what was delivered and its observation law. |

**DESIGN** Never apply a global monotonicity clamp to active condition. Carry crack growth and surface material removal as separately auditable increments. Compare their net change on the new surface. Grinding has a bounded removal depth. Tamping changes geometry and support state with declared residual track memory. A rail relay changes the installed item and resets the relevant installation state. None of these edits the event history of the old installation. (B8 §1.6, C-B6-01.)

```rust
// DESIGN. These references resolve to immutable, versioned specifications.

pub enum DriverBasis {
    Calendar,
    Traffic,
    Environment,
    InterventionHistory,
}

pub struct DriverAxis {
    pub quantity: QuantityId,
    pub unit: ReportUnit, // §32.2's registered measurement unit (r5; was `UnitId`, which §15 uses for an authority unit)
    pub basis: DriverBasis,
}

pub enum CardForm {
    LifeCurve,
    WeibullRenewal,
    CoxHazard,
    PowerLawNhpp,
    ConditionTransition,
    DefectInitiationAndGrowth,
    Margin,
}

pub struct DegradationCard {
    pub id: CardId,
    pub version: ContentHash,
    pub object: AssetSelector,
    pub phenomenon: PhenomenonId,
    pub form: CardForm,
    pub drivers: Vec<DriverAxis>,
    pub parameters: ParameterSet,
    pub valid: ValidityDomain,
    pub population_anchor: Option<EvidenceRef>,
    pub discrepancy: DiscrepancySpec,
    pub physics: Option<AdmittedSurfaceRef>, // §19 artifact plus §18 admission.
    pub evidence: ClaimRef,
    pub read_set: ReadSetRef,
}

pub struct KernelCell {
    pub next: ConditionCellId,
    pub weight: u64,
}

pub struct KernelRow {
    pub from: ConditionCellId,
    pub transitions: Vec<KernelCell>,
}

pub struct TransitionKernel {
    pub card: ContentHash,
    pub grid: ConditionGridRef,
    pub action: ActionSpecRef,
    pub driver_scenario: DriverScenarioRef,
    pub elapsed_ms: i64,
    pub weight_scale: u64, // Each row sums exactly to this positive denominator.
    pub rows: Vec<KernelRow>,
    pub observation: ObservationModelRef,
    pub evidence: ClaimRef,
}

pub trait DegradationLaw {
    fn advance(
        &self,
        prior: &ConditionState,
        exposure: &ExposureSlice,
        work: &[RealizedIntervention],
        draws: &DrawKeys,   // draw addresses only (§15.10); a usage-life or hazard card reads its persisted thresholds from `prior`
    ) -> Result<ConditionStep, CardRefusal>;

    fn kernel(
        &self,
        grid: &ConditionGrid,
        scenario: &DriverScenario,
        action: &ActionSpec,
    ) -> Result<TransitionKernel, CardRefusal>;

    fn risk(
        &self,
        state: &ConditionState,
        exposure: &ExposureSlice,
    ) -> Result<RiskRates, CardRefusal>;
}

// Latent clock of a usage-life or cumulative-hazard card (R3 review C item 9). It lives in ConditionState, keyed
// by mechanism, installation and recurrence, and survives checkpoints, inspections and remaps.
pub struct LatentThreshold { pub mechanism: MechanismId, pub installation: InstallationId, pub recurrence: u32,
                             pub draw: DrawKey /* the one keyed draw for this transition, §15.10 */,
                             pub threshold: i128, pub accrued: i128 /* both in the card's exposure unit */ }

// Supporting declarations (DESIGN sketches; r5, CO4-I6-3 type lint).
pub enum AssetSelector { Kind(AssetKind), Assets(Vec<AssetId>), Cohort { kind: AssetKind, basis: ClaimRef } }
pub struct ParameterSet { pub values: Vec<(QuantityId, i64 /* scaled integer in the axis unit */)>, pub scale: u8 }
pub struct DiscrepancySpec { pub form: u16 /* registered discrepancy form */, pub scale: i64, pub support: ValidityDomain }
pub struct ConditionState { pub cells: Vec<(InstallationId, ConditionCellId)>, pub thresholds: Vec<LatentThreshold>,
                            pub as_of: EventKey }
pub struct ConditionStep { pub next: ConditionState, pub findings: Vec<FindingRef>, pub hazards: Vec<(MechanismId, i128)> }
pub struct ExposureSlice { pub installation: InstallationId, pub from: EventKey, pub to: EventKey,
                           pub axes: Vec<(QuantityId, i128)> /* exact kg·mm, passes, ms … per DriverAxis */ }
pub struct DrawKeys { pub keys: Vec<DrawKey> }
pub struct ConditionGrid { pub cells: Vec<ConditionCellId>, pub axes: Vec<DriverAxis> }
pub struct DriverScenario { pub axes: Vec<(DriverAxis, i128 /* rate per declared epoch */)>, pub epoch_ms: i64 }
pub struct ActionSpec { pub kind: MowCategory, pub scope: WorkScopeRef, pub reset: Option<ConditionCellId> }
pub struct RiskRates { pub per_mechanism: Vec<(MechanismId, i128 /* hazard per exposure unit, scaled */)>, pub unit: ReportUnit }
pub enum CardRefusal { OutsideValidity { axis: QuantityId }, MissingDriver(QuantityId), UnitMismatch, Unadmitted(ContentHash) }
```

**DESIGN** Author cards as reviewable, versioned source rows with units, state meaning, support, provenance, missing uncertainty and calibration role. Compile them to content-addressed runtime artifacts. Each load checks the support of the complete query, including categorical regime, intervention history and the version pin. Out-of-support evaluations refuse by name or use a separately declared fallback card, and the receipt records which path ran.

**DESIGN (latent thresholds persist; R3 review C item 9).** For a usage-life or cumulative-hazard card, persist the mechanism, installation and recurrence identity, the accrued exposure and one keyed threshold per latent transition (`LatentThreshold`). `advance` moves exposure against that stored threshold and places the crossing at its first supported tick. It never takes a fresh draw per call. A new observation, a checkpoint, a no-information inspection or an administrative remap does not resample the threshold. An inspection can detect a defect that already exists without changing its clock. A real intervention changes the law or the clock only as its typed action specifies. A law with a discrete cadence (an empirical card or a transition kernel) declares its canonical step and any limit on comparing different partitions, and its claim is narrowed to match. Why: stable draw addresses (§15.10) do not stop a redraw-per-call law from handing a policy that adds an inspection, splits a passage stream or uses a finer epoch a different sequence of latent failures, so an inspection plan could look valuable through bookkeeping alone. (B6:592–632, CF-05, CF-07, §15.10.)

**DESIGN** The default families and their discriminators are as follows.

| Family | Default card and exposure | Evidence and escalation |
|---|---|---|
| Rail integrity | Separate initiation and growth, competing inspection/removal/failure events, and a conditional detection model. | Grow an empirical defect prior until the domain-specific Tier P growth input passes `GATE-ASSET-5`. Keep regulatory text and realized failures out of the calibration prior's role as state labels. |
| Rail wear and RCF | Empirical wear levels with optional admitted physics scalers for friction, load, curvature and material. Wear, grinding and crack growth interact. | Test sign, rank and magnitude against measured effects before enabling the link. Treat the net interaction as a hypothesis in alternate worlds. |
| Ties and turnout components | Cohort survival or component life on age, exposure and observed condition. Model clustered condition explicitly when the maintenance decision uses placement. | Use historical renewal and applicable incident marginals. Treat replacement campaigns as a selection process and distinguish planned removals and failures. |
| Ballast, subgrade and geometry | Track quality evolves with load, drainage, season and intervention history. Post-tamp residual condition and stabilization are state. | Use geometry observations where admitted and system slow-order miles as a separate aggregate. Use a settlement-exponent surface only when its own support and gates hold. |
| CWR | Continuous welded rail (CWR) margin depends on rail temperature, rail neutral temperature (RNT), lateral restraint, alignment and recent work. | Pass an Estimated scenario or a qualified margin through `GATE-ASSET-4`. The weather feed and RNT belief retain their own evidence and provenance. |
| Structures | Bridge fatigue from an applicable load spectrum and detail card, plus empirical condition states. Culvert condition uses inspection evidence or scenarios. | Keep condition, fatigue and an authoritative load rating as distinct claims. Use the scenario envelope or flag insufficient evidence for a real loading decision. |
| Signals, wayside and crossings | Inspection-backed condition and empirical availability or renewal priors. | Require dated device identity and support before emitting an affected simulated service dependency. Use sparse-data priors where justified by the scenario. |
| Mechanical assets | Renewal survival for replaced parts, condition-dependent hazards where supported, and a nonhomogeneous Poisson process (NHPP) challenger for repeated repairs. | Fit or simulate by component and fleet group. Wheels and bearings use detection and set-out pathways. Brakes use a condition and work card, which publishes each unit's `BrakeEquipmentCondition` (below; r7, DR OP-06). Severe-duty thermal physics is a scenario extension. |

**DESIGN** The locomotive cycle consumes projected duty such as unit-miles or engine hours from Trip Plan and Train Sheet. Exam due dates and condition observations create shop work. Shop capacity, parts and qualified labor determine the simulated queue. The completion changes only the serviced components and returns the unit to the available pool when its required checks pass. A road failure sends a unit into a realized recovery path that changes fleet and service capacity. Trip Plan assigns power. Section Gang supplies availability and work state. Loco fuel and energy stay with Timetable and Train Sheet under H-006. (B6:519–531, mining §16.5.)

**DESIGN (brake-equipment condition is a movement input; r7, DR OP-06, OP-07).** The brake card publishes a dated `BrakeEquipmentCondition` for each car and locomotive. It records equipment condition, not pneumatic state.
- D5 §15.13's pneumatic state owns the dynamic quantities: brake-pipe and reservoir charge, application and release history, and in-service leakage. It reads this record for equipment makeup and leakage inputs.
- Hand-brake operability comes only from a finding or test with evidence. It never comes from an air-brake test record or from D5 §17.4's `BrakeReadiness`, so D5 §15.7's `SecurementProof` can cite it.
- A hand brake or cylinder found defective is a mechanical finding. It routes to D5 §16.8's `MechanicalDispositionRecord`.
- `Unknown` in any field means the D5 consumer uses its declared conservative envelope or refuses that scope. It is never read as serviceable.

**FACT (DOT/FRA/ORD-24/18, *Very Long Trains – Phase II, Rack Tests*, Final Report, May 2024; read 2026-11-28 from a copy hosted by railwayage.com, because railroads.dot.gov returned HTTP 403 to a plain tool client and was not worked around).** Wabtec ran rack tests at Wilmerding, PA, in January–March 2021 with up to 200 control valves, head-end power only, at 100, 150 and 200 cars and three leakage levels, measuring brake-pipe, brake-cylinder and auxiliary and emergency reservoir pressures. With minimum leakage, 100 and 200 cars gave about the same cylinder pressure. At 60 CFM leakage a full-service application left the last car's cylinder 3.6 psi lower at 200 cars than at 100, and the train average 2.7 psi lower. Recharge after a release took about three times longer at 200 cars. "When subsequent brake applications were made without waiting for the BP pressure at the rear of the train to fully recover, the likelihood of unintended brake releases were higher with longer trains." Why this matters here: valve class and leakage are equipment facts, and a pneumatic model can distinguish those cases only if it receives them. The empirical claim is limited to the reported rack configurations.

```rust
// r7 (DR OP-06, OP-07): equipment facts for D5 §15.13's pneumatic state and D5 §15.7's SecurementProof.
pub struct BrakeEquipmentCondition {
    pub asset: AssetId, pub installation: Option<InstallationId>, pub as_of: EventKey,
    pub valve: ControlValveClass, pub leakage: LeakageEvidence, pub cylinder: CylinderCondition,
    pub hand_brake: HandBrakeState, pub ecp: EcpCapability,
    pub last_test: Option<EvidenceRef>,   // the test or inspection the fields rest on
}
pub enum ControlValveClass { Conventional(u16 /* registered class */), EcpOverlay, EcpStandalone, Unknown }
pub enum LeakageEvidence { Measured { value: i64, unit: ReportUnit, test: EvidenceRef }, Class(u8), Unknown }
pub enum CylinderCondition { InLimits { piston_travel_mm: u16 }, OutOfLimits { piston_travel_mm: u16 }, Unknown }
pub enum HandBrakeState { Operative { evidence: EvidenceRef }, Inoperative { finding: FindingRef }, Unknown }
pub enum EcpCapability { None, Capable { evidence: EvidenceRef }, Unknown }
```

**DESIGN** Fit replacement components with censored survival models. A functioning component retired during planned work contributes exposure and censoring, subject to a model for informative retirement when removal follows condition. Repeated repairs retain repair history. Use explicit competing risks where a population can exit for reasons other than the modeled failure. Aggregate marginals can calibrate a level or constrain a range. They convey no local validation by themselves. (B6:257–266, 278–281, CF-05.)

**DESIGN** Planner export uses a conditional Markov transition over a sufficiently rich grid. The state includes damage and any clocks or interference terms needed for the chosen transition horizon. Evaluate a row by integrating or sampling the same admitted conditional law against the same action and exposure basis. Export the observation model with the grid where a planner acts on partial information. Test bins near action changes using a finer state oracle and report regret. If two histories in the same cell reverse an action, refine the state or mark that action comparison unresolved.

**DESIGN** Why. Population-specific histories are cheap enough to retain and often dominate service decisions. A generic matrix would merge a lately tamped curve with a consolidated curve, or miss the difference between a functioning wheel removed on schedule and a failed wheel. Process-level cards preserve those distinctions while giving AFE a tractable transition interface. (B6:127–131, 519–533, 687–691.)

### 18.5 Inspection, probability of detection and the regulatory reducer

**DESIGN** A detection model states the probability of detection (POD) conditional on defect state and inspection conditions, the false-positive likelihood, the measurement or location-error model, and any shared blind conditions across passes. Cover ultrasonic internal-rail inspections, geometry cars, visual inspections, and recorded wayside or shop observations. A test report records what track was actually covered. Scheduled, attempted, validly searched and reported are different outcomes.

```rust
pub enum SearchValidity {
    Valid,
    Invalid { reason: SearchLimitation },
    NotSearched,
}

pub struct SearchCoverage {
    pub span: SpanRef,
    pub validity: SearchValidity,
}

pub struct InspectionEvent {
    pub id: InspectionId,
    pub target: InspectionTarget,
    pub method: InspectionMethod,
    pub actual_tick: Tick,
    pub delivered_at: Option<RecordTime>,
    pub applicable_mapping: Option<MappingVersionId>,
    pub coverage: Vec<SearchCoverage>,
    pub qualified_operator_record: Option<EvidenceRef>,
    pub instrument: ObservationModelRef,
    pub reports: Vec<InspectionReportRef>,
    pub evidence: Vec<EvidenceRef>,
}

pub struct Reg213_237State {
    pub regime: RegimeVersionRef, // §26 owns law, waivers and effective dates.
    pub designation: InspectionDesignationRef,
    pub evaluated_through: EventKey, // §15 committed event order; the type is frr_core::key::EventKey (§15.3), so Section Gang imports no kernel type.
    pub window: ReportingWindowRef,
    pub history: Vec<AnnualRateResult>,
    pub spans: Vec<RegInspectionSpan>,
    pub service_failures: Vec<ServiceFailureRef>,
    pub open_responses: Vec<PendingRegResponse>,
}

pub struct RegInspectionSpan {
    pub span: SpanRef,
    pub last_valid_search: Option<InspectionId>,
    pub gross_kg_since_search: Option<i128>,
    pub temporary_constraint: Option<RegConstraintRef>,
    pub plug_rail_history: Option<PlugRailHistoryRef>,
}

pub enum RegInspectionOutcome {
    InForce,
    ResponseDue { obligation: ObligationRef, due: Deadline },
    Discharged { obligation: ObligationRef, basis: EvidenceRef },
    Violation { obligation: ObligationRef, event: EventKey },
    InsufficientEvidence { requirement: RequirementRef },
}

pub struct ModeledExposureNotice {
    pub risk: RiskEstimateRef,
    pub threshold: ScenarioThresholdRef,
    pub tick: Tick,
}

// Supporting declarations (DESIGN sketches; r5, CO4-I6-3 type lint).
pub enum SearchLimitation { Contamination, SurfaceCondition, EquipmentFault, CoverageGap, Other(u16) }
pub enum InspectionTarget { Asset(AssetId), Spans(Vec<SpanRef>), Designation(InspectionDesignationRef) }
pub enum InspectionMethod { UltrasonicContinuous, UltrasonicStopAndVerify, Visual, Geometry, RailSeatAutomated,
                            JointBar, Registered(MethodId) }
pub struct AnnualRateResult { pub window: ReportingWindowRef, pub designation: InspectionDesignationRef, pub failures: u32,
                              pub designated_track_mm: u64 /* the rate denominator (§213.237(a)) */,
                              pub tested_miles_milli: u64 /* coverage diagnostic */, pub rate_milli: u32 /* display only */ }
// r6 (R6 review C item 6): was `{ window, failures, tested_miles_milli, rate_milli }`, whose only denominator was tested miles.
pub struct PendingRegResponse { pub obligation: ObligationRef, pub due: Deadline, pub response: u16 /* §26 response row */ }
```

**DESIGN** A covered negative report updates the belief with the negative likelihood. In a no-false-positive illustration it is `1 − POD(x)` for a defect in state `x`. An uncovered interval does not receive that likelihood. An invalid search can have observations of diagnostic value and separately fail the legal coverage test. Propagate to the acquisition time, use the actual coverage, then bring the updated belief forward from that time. A desk first receives the resulting update on the declared delivery clock. Correlated misses use a shared latent inspection condition or a bounded sensitivity case. (B6:650–672, 794–808, CF-02.)

**FACT** 49 CFR Part 213 contains the US track safety standards. Section 213.9 gives distinct freight and passenger maximum speeds by track class and specifies applicability and exceptions. The legal class is a dated operating designation subject to the applicable requirements. A public timetable speed is a different observation. (E096.) [49 CFR §213.9](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-213/subpart-A/section-213.9)

**FACT** Section 213.237(a)–(d) specifies realized service-failure rates and responses on designated segments. The annual targets are 0.10 failures per track-mile for applicable Class 4–5 track, 0.09 for Class 3–5 with either listed service predicate, and 0.08 with both. Covered Class 4–5 and qualifying Class 3 have the earlier of 370 days and 30 MGT between inspections. Other Class 3 has its own calendar/tonnage rule. The rule also specifies a 45-day deadline, a two-consecutive-year response, and treatment when a single failure would exceed the applicable rate. Paragraphs (g)–(h) address an invalid search and its remedies. (C-B6-02, B6 EV-009.) [49 CFR §213.237](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-213/subpart-F/section-213.237)

**FACT** (49 CFR §213.237, LII text read 2026-11-27; R1 review C item 10; corrected by R2 review C item 7 and re-read 2026-11-27). The details the reducer needs:
- (a) The rate is calculated within 45 days of the end of the defined 12-month period. Excluded are "service failures that occur in rail that has been replaced through rail relay since the time of the service failure": the exclusion applies to particular failures on rail subsequently replaced by a qualifying relay. "Rail used to repair a service failure defect is not considered relayed rail." (Round 1 summarized this as "rail replaced through relay is excluded".)
- (b) Within 30 days of receipt, FRA reviews a request for a new or changed designation and approves, disapproves or conditionally approves it by written notice. The existing designation stays in effect until then. After approval or conditional approval the track owner establishes the effective date and "shall advise in writing FRA and all affected railroad employees of the effective date". (Round 1 said only that the owner notifies FRA.)
- (c) Other Class 3 track is inspected "at least once each calendar year, with no more than 18 months between inspections, or at least once every 30 mgt, whichever interval is longer, but in no case may inspections be more than 5 years apart". Plug rail must be tested and may not have accumulated more than 30 mgt since its last test; plug rail that does not comply is operated at Class 2 speeds.
- (d) The owner informs FRA within 45 days of the end of the period when a rate is missed. The two-consecutive-year response is in **(d)(1)**: "If the performance target rate is not met for two consecutive years, then for the area where the greatest number of service failures is occurring", the owner either (i) reduces the test interval to 10 mgt or (ii) operates at Class 2 "until the target service failure rate is achieved". (d)(2) gives the single-failure rule.
- (e) Marking of defective rail: "highly visible marking on both sides of the web and base", with placement on or next to the head where the web and base are inaccessible. (Round 1 assigned the two-consecutive-year response to (e); it is (d)(1), r2.)
- (f) **FACT** (LII, read 2026-11-28): "Inspection equipment shall be capable of detecting defects between joint bars, in the area enclosed by joint bars." **DESIGN (r4).** Bind equipment capability to the method revision and join the tested coverage to the dated joint asset. If capability is absent or unsupported at a covered joint, preserve the rest of the search evidence and evaluate the unresolved or invalid length under (g)–(h) as applicable. Why: a valid-looking coverage interval does not prove the joint region was searched, and an optimizer could otherwise save qualified labor and possession time by crediting a method that cannot see it. A covered joint with and without the capability witness is an independent PO-MOW-1 fixture (BD-0231).
- (g)–(h) Before the time or tonnage limit expires, the owner does one of three things where a valid search could not be conducted: conducts a valid search, reduces speed to 25 mph until a valid search ((h)(2)), or replaces the rail. (i) requires a qualified operator. (j)(3) defines a service failure.

**DESIGN** Run the machine over a Rule Book version and a track-owner designation as of the event. Use the applicable lawful effective date when a designation changes. A Roadbed split does not change designation history, the rate denominator or any due response by itself.

1. **DESIGN** Bind track class, applicability, owner designation and any effective waiver to dated evidence. Restrict access to sensitive applicability inputs under §37. Synthetic worlds can carry those predicates inside Truth. In public analysis, an unknown predicate yields alternatives or insufficient evidence for a scoped compliance assessment.
2. **DESIGN** Advance calendar and traffic clocks for each covered interval from the ordered passage deltas (§18.4). Use realized traffic and validate performed searches over their actual coverage. Preserve uncovered intervals and the previous search history. Compile **both** paragraph (c) branches from pinned Rule Book rows (R1 review C item 10). Other Class 3 track uses the longer of the calendar interval (once each calendar year, no more than 18 months apart) and the 30 mgt interval, subject to the absolute five-year ceiling. A changed segment designation requires the FRA approval and effective-date evidence under (b); until then the prior designation governs. Treat a plug rail as a physical installation with transferable prior test and exposure history. A plug rail without a compliant test (or with more than 30 mgt since it) has its own clause and lifecycle: Class 2 speed until it complies.
3. **DESIGN** For an invalid search, open the paragraph (h) response for the **exact length** on which the qualified operator (paragraph (i)) could not conduct a valid search, with the applicable deadline. Close it only on evidence of a timely valid search, the (h)(2) speed cap of 25 mph, or replacement of the affected rail. A speed cap imposes its own continuing simulated constraint and keeps the prior valid-search clock; it leaves the search history intact. The obligation checks run on their own due events even when neither a train nor a new inspection report arrives.
4. **DESIGN** (amended by R2 review C item 7). Record every break occurrence with its as-of cause evidence. Count the paragraph (j)(3) subset: broken rails whose cause is one of the specified internal defects (compound fissure, transverse fissure, detail fracture or vertical split head), against the affected designation. Carry an unknown cause as unresolved, never silently in or out. For the paragraph (a) relay exclusion, join each failure to the subsequently relayed physical scope and its work evidence, and keep the reason for each exclusion. A local service-failure repair does not qualify as a relay. Use the pinned designation's exact track length for the owner-defined reporting period and preserve it across a mapping edit. Compare the count and the exact denominator against the rule's rational threshold before display rounding. Zero or unsupported denominator yields insufficient evidence. Apply the (d)(2) single-failure rule after classification and exclusions, before setting the period's result. (r6, R6 review C item 6; was "Reproduce the owner-defined reporting period, and preserve the designated track-mile denominator across a mapping edit", beside a record whose only denominator was tested miles.)
   - **PO-MOW-1 control (BD-0231; r6).** On a 25-mile Class 4 designation with the 0.10 target and neither service predicate, two countable failures give 0.08 even when only 15 miles were validly searched (2/15 ≈ 0.133 would wrongly open the (d) notice). Keep the independent (h) invalid-search response for the other ten miles. A tested-mile denominator or a denominator that changes under an administrative split fails. **FACT** (49 CFR §213.237(a), govinfo 2025 annual edition, read 2026-11-28): the targets are "service failure rates per rail inspection segment" of 0.1, 0.09 and 0.08 "per year per mile of track".
5. **DESIGN** (amended by R2 review C item 7). Record the §213.237(a) calculation, due 45 days after the end of the defined 12-month period. If the result is a reportable miss, check the (d) notice against that same period-end deadline (45 days). For two consecutive annual misses, apply the **(d)(1)** response (a 10 mgt test interval, or Class 2 until the target rate is achieved) to the area with the greatest number of service failures, with its geographic scope and verified disposition. Keep calculation, notification, remedy and paragraph (e) marking as separate evidence, and pin each through checkpoints and administrative remapping, so future response obligations survive both. A missed calculation is its own obligation failure even in a period with no service failures. Round 1 cited the two-year response as "(e)".
6. **DESIGN** Trace each violation to an applicable obligation and its realized facts. On a valid forward kernel event, the world terminates for a violation. An ended horizon is truncation. Open obligations and deadlines remain in the terminal receipt so a policy cannot improve its score by running out the clock. Exposure threshold crossings remain separately typed.

**FACT (49 CFR §213.240; LII text read 2026-11-27 (R2 review C item 7); re-read 2026-11-28 in the official annual CFR on govinfo, 2025-10-01 edition, which matches the 2024 edition; source rule 85 FR 63389, 2020-10-07).** A track owner may elect continuous rail testing for the internal rail inspection requirements, and an electing owner is exempt from §213.113(b). The rule separates the test, the suspect indication, its qualified interpretation and field verification. A suspect location must be field-verified within 84 h ((e)(1)), or within 36 h for indications of the defect types whose remedial action under §213.113(c) is A, A2 or B ((e)(2)). An indication of a separated broken rail requires immediate adequate protection ((e)(3)). A suspect location is not a defect until it is field-verified ((e)(4)). A location not verified in time receives the most restrictive applicable §213.113(c) remedial action pending verification ((e)(5)). A test properly designated as not for internal-inspection compliance is exempt from (e)(1), (e)(2) and (e)(5) ((e)(6)). Read in round 3:
- **(c) Designation before the test.** Before the test begins, the owner designates and records the type of test, continuous or stop-and-verify. A change of type during a test is documented with the time the test began and the time of the change, and the milepost of each. For a continuous test the owner also designates and records whether it is conducted to satisfy §213.237 or the §213.339 internal rail inspection requirement. The records are made available to FRA on request.
- **(g) Annual report.** "Within 45 days following the end of each calendar year", the owner reports to FRA for each segment that requires internal rail inspection: the owner's name, division and subdivision, the segment identifier with its milepost limits and length, the track number, the class of track, the annual million gross tons, the total numbers of stop-and-verify and continuous tests, the defects found and the service failures.
- **§213.237's clock is different (FACT, official annual CFR, 2024 edition).** §213.237(a) measures the failure rate "for a 12-month period, as determined by the track owner and calculated within 45 days of the end of the period", and (d) informs FRA "within 45 days of the end of the defined 12-month period". Both rules use 45 days, but §213.240(g) runs from the calendar year-end and §213.237 from the owner's period end.
- **Source note.** The eCFR page redirected to an automated-access block (`unblock.federalregister.gov`) and was not worked around; the official annual edition on govinfo was used instead. D7 §26.9 states the same (g) report on LII, so D6 and D7 now agree, and D7 can cite the govinfo edition. [49 CFR §213.240 (govinfo, 2025 edition)](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol4/xml/CFR-2025-title49-vol4-sec213-240.xml) · [49 CFR §213.240 (LII)](https://www.law.cornell.edu/cfr/text/49/213.240)

**DESIGN (continuous-test branch; R3 review C item 8).** Treating a survey pass as a fully disposed inspection outcome omits the follow-up demand and can make a tester schedule look feasible while it has no field-verification capacity. Keep the ordered passage ledger (§18.4) and the §213.237 reducer, and add a scoped branch that carries the test mode and purpose as declared and recorded **before** test start, plus the time and milepost of the start and of any mode change ((c)), so a retrospective declaration is never credited. The branch also carries actual coverage, indication key, severity class, suspect span, the qualified field verifier, the verification disposition, and applied or cleared protection events. Each indication creates identifiable follow-up work, scheduled from the indication time against its applicable limit, which consumes the same qualified workers and possession resources as other §18 jobs, including when Track Time is scarce (§18.6). Record verification timeliness and the prescribed pending protection as separate findings, so a later protection event cannot erase what happened at the verification deadline. Acquisition, disposition and delivered observation stay independent clocks. The pinned rule decides which inspection evidence credits which coverage, so fixtures for one method never admit another. An unimplemented applicable branch stays unqualified.

**FACT / DESIGN (annual report; R3 review C item 8; CO-9 and CO3-8).** 49 CFR 213.240(g), govinfo 2025 edition (read 2026-11-28 by this integrator and independently by I1; FACT, consistent with D7 §26.9), gets its own due event at 45 days after each calendar year-end. The report record keeps, per segment, the owner, division, subdivision, segment ID and milepost limits, length, track number, class, annual MGT, stop-and-verify and continuous test counts, defects and service failures, and binds its scope and filing evidence separately from §213.237(a)/(d)'s owner-defined window. Both obligations share the ledger and the due-event interface (below). Round 2 had only "keep any records or reports the pinned rule requires" because (g) had not been verified.

**PO-MOW-1 fixture extension (R2 review C item 7; R3 review C item 8).** Include a repaired service failure and another failure on subsequently relayed scope, a broken rail with unknown cause, two consecutive annual misses with the (d)(1) response, and a separate marking obligation under (e). On the continuous-test branch, restore service after an indication, miss the applicable field limit and require the prescribed pending protection, with the missed verification and the protection recorded as separate findings. Repeat with a properly designated alternate-purpose test and with a timely field-verification control. Round 3 adds: an owner-defined §213.237 period that does not end on December 31; a test whose mode changes mid-test, which must carry the dated and located change record; a test whose purpose was declared only after it started, which must not be credited; and a year with a timely §213.237 filing but a missing §213.240(g) report, whose calendar-year obligation must be detected independently. A scan-completion-only implementation fails, and so does one that reuses one due date for both reports. **FX-MOW-6, the continuous-test annual report (r4; CO3-op-5 and CO3-11 (3); defined in §39.5; BD-0231 runs it beside FX-MOW-5).** An owner uses continuous testing, its §213.237 period ends on a date other than December 31, and the retained calendar-year portfolio includes one otherwise covered segment with only stop-and-verify tests and zero service failures. Variants: a year-end with every indication disposed and no filing; a timely filing that omits a required segment; and a complete, on-time report, which alone discharges the (g) obligation. The report must include every eligible segment and its required fields, including zero values and both test-mode counts. Planted defects that must fail: a shared date reducer for the two 45-day clocks, a filter that drops segments without a continuous run, a filter that drops zero failures, and a reducer that discharges the annual filing from field verification.

**DESIGN (shared ledger, distinct rule paths; R2 review C item 8).** The §213.237 reducer shares regime references with the Rule Book lanes for defect remedies, geometry and bridges. Its event stream includes class transitions and qualifying restrictions. Model coverage for a jurisdiction is explicit. Every jurisdiction shares the §18.4 passage ledger, actual coverage, test and work events, versioned applicability and the due-event interface. Rule Book owns each jurisdiction's clauses. Section Gang emits the obligation instances, clearing evidence and calendar anchors each instrument produces, and the simulated class or restriction changes, on the same kernel frontier. A rule profile with a missing applicable branch stays unknown at that scope, and synthetic profiles stay identified as synthetic. Until a jurisdiction's reviewed profile is available, a synthetic world declares its operating rules and a public scenario yields scoped unknowns for legal questions. (E096, C-B6-02, B8 §1.6.)

**FACT (Canada, SRC-CA-019; R2 review C item 8, re-anchored r5, R5 review C item 8; page re-read 2026-11-28).** Transport Canada *Rules Respecting Track Safety*, Part II Subpart F (2022 version, effective 2023-05-31 per App. J; the page states no effective date and shows "Date modified: 2025-10-06"). Section 5.2 varies rail-flaw inspection from biennial to five times annually by class and annual tonnage (< 5, 5–15, > 15–35, > 35–80, > 80 MGT). Class 1 is outside that table. The annual through five-per-year rows specify maximum intervals of 500, 300, 250, 200 and 175 days and separate calendar-year counts. The winter period runs November 15 through March 31, with one required inspection in the three- and four-per-year rows and two in the five-per-year row. Under §5.2 item 1 (cited in earlier rounds as §5.2.1), qualifying new rail has full ultrasonic coverage and removal of all defects within six months of installation. Its next continuous search "need not be made until the passage of 100 mgt or three years after the inspection, whichever occurs first". Yard and inactive track are outside the §5.2 matrix. Sections 5.3–5.4 add rail-weight and car-loading predicates, §5.5 covers sidings and crossovers at 25 mph or greater, and §5.6 requires joint-bar detection capability. Under §5.8 a missed segment needs a valid search, a class reduction that restores compliance, or removal from service before the applicable limit. Section 9 requires annual continuous searches on Category 1 yard track and on rail lighter than 100 lb in Category 2 leads. When a required yard inspection cannot be performed, the maximum speed is 10 mph (§9.3; the page prints the label "9.3" twice). Section 2.3 requires inactive track to be inspected before it is used. Was (r2–r4): "§5.2.1 excludes yard track … in which case the next search is due after 100 MGT or three years", with no anchor for the clock, and "Yard track rail flaw inspection is in §9", which could be read as an exemption. [Transport Canada Subpart F](https://tc.canada.ca/en/rail-transportation/rules/2022-2023/rules-respecting-track-safety/subpart-f)

**DESIGN.** Pin category, coverage and method in the existing inspection ledger. Keep elapsed days, calendar-year counts and winter counts as independent obligations. Start the new-rail clock and post-search exposure on the exact qualifying coverage. Install date, report delivery and adjacent rail replacement leave that anchor intact. Route yard track through §9 and inactive track through its own pre-use check (§2.3). Reuse the joint-capability witness at §5.6 with Canadian rule and response data. Rule Book's BD-0284 supplies the Canadian rows and the category predicate: D7 §26.9's Subpart F clause rows (§§2.3, 5.2 item 1, 5.3–5.6, 5.8, 9.1–9.3) and the one `ca.subpart_f.category` predicate that routes a segment to §5.2, §5.5, §9.1, §9.2 or the §2.3 pre-use check (I4; r6, CO5-I4-7 (d)).

**Fixture (PO-MOW-1, BD-0231).** Keep the passing annual-count and elapsed-day case with a missing winter search. Install rail, wait five months, perform and document the qualifying search, then cross the inspection-based calendar limit or the tonnage limit first in separate runs. Add a missed Category 1 yard inspection and counterpart Category 2 leads below and at the rail-weight threshold. A class-only lookup, a clock keyed to installation, or a yard exclusion that suppresses the §9 response must fail.

**FACT / DESIGN (Mexico, SRC-MX-010; R2 review C item 8; R3 review C item 7).** The definitive NOM-003-ARTF-2023 was published in the DOF on 2024-05-24. Under §13.1 it takes effect 180 calendar days counted from the day after publication, which gives 2024-11-20, the App. J registry date. (Whether the standard binds on that day or the next is a counting convention, so a fixture that depends on the date pins the registry date.) FACT from the definitive SIDOF text, read in full on 2026-11-28 (round 2's fetch stopped before §4):
- **Scope.** §1.2 applies the standard to the general railway lines ("vías generales de comunicación ferroviaria") and to the concessionaires and assignees providing public rail transport. It excludes tracks inside an installation that are not part of the general system, and isolated urban rapid-transit tracks. Sections 3.1.1–3.1.2 send inspection requirements to "numeral 4, Tabla 9". Chapter 5 is the separate class-6 chapter ("Especificaciones de seguridad para vías clase 6"), for speeds above 145 km/h for passengers and 125 km/h for freight, so any §5.x provision, including §5.16, sits under that higher-class applicability.
- **Table 9 ("Frecuencia de las inspecciones").** Excepted track and Class 1–3 track, main track and sidings: at least once a week with at least 3 days between inspections, or before use if the track is used less than once a week. Twice a week with at least one day between inspections if passenger trains run on it or it moved "más de 10 MTB" in the prior year's traffic (a strict comparator). Excepted track, when it is to be used, is first inspected by the railway infrastructure personnel. Excepted and Class 1–3 tracks other than main track and sidings: at least monthly, with at least 20 days between inspections. Class 4–5 track: twice a week with at least one day between inspections. §2.57 defines MTB as "Millones de toneladas brutas".
- **§4 visual coverage.** Each inspection is made on foot or from a vehicle at a speed that lets the inspector see that the track complies, with mechanical, electrical or other devices allowed only as a supplement; a vehicle passes crossings and switches at no more than 8 km/h. One inspector in a vehicle may cover two tracks, and two inspectors four, within stated visibility and track-centre limits (9 m and 12 m). Each main track is actually traversed by vehicle or walked at least once every two weeks, and each siding at least once a month; this traversal rule does not apply on lines with a high density of daily round trips where track time does not permit a vehicle inspection and track centres are under 5 m (the text joins the two conditions with "y"). Records name the tracks traversed or walked. An inspector who finds a discrepancy starts corrective action at once.
- **§4.1.1 automated (vehicle-based) inspection.** For Class 3 track carrying passenger trains and for Class 4–5 track, automated inspection supplements the visual inspection. Above 40 MTB a year: at least twice per calendar year, at least 160 days apart. At or below 40 MTB: at least once per calendar year. Passenger-only Class 3–5 track: once per calendar year. Track not inspected because train operation was interrupted is re-inspected within 45 days after operation resumes, on foot or automated; if on foot, the next inspection is automated. Excluded: tangent sections of 180 m or less, including isolated, experimental or test segments, grade crossings and track detectors. The system measures crosstie **rail-seat deterioration** (3 mm accuracy, sampling every 1.50 m or less) and produces exception reports; each exception is located and field-verified within 48 h, readings of 10–13 mm are marked "alerta", records are kept at least two years, and training is annual.
- **§4.2 special inspections.** After fires, floods, landslides, severe storms, earthquakes or other events that may have damaged the track, the affected section is specially inspected "lo más rápido posible, inclusive antes de la operación de trenes en el tramo". In cases of accelerated or sudden deterioration the concessionaire or assignee orders joint special inspections.
- **§4.3.6 turnout inspections (FACT; SIDOF text read 2026-11-28, r4).** Track personnel inspect switches "como mínimo una vez a la semana todos los de la vía principal, y una vez al mes todos los de las otras vías", checking point alignment, gauge and wear and nine listed conditions. "Durante la inspección semestral en la zona de agujas, en los cambios de la vía principal se retirarán y revisarán cuidadosamente las varillas número uno, la barra de conexión y los pernos". In electrically signalled territory the semiannual inspection is coordinated with the signal department, and the supervisors examine the rod connecting the points to the circuit controller.
- **DESIGN (r4: adds turnout tasks).** Encode count, minimum spacing, pre-use, traversal, special response and turnout tasks as independent obligations on the shared ledger. Keep visual, automated rail-seat, geometry, internal-rail, special-inspection and turnout-component evidence as distinct typed inputs, so a visual receipt never satisfies the automated branch, a routine receipt never discharges a special case, and a passing Table 9 count never discharges a component task. A turnout task names the installed turnout (the §18.3 asset taxonomy already has turnouts), the applicable track role, the actual work and the inspection evidence. Pin the passenger-only, interrupted-operation and excluded-section branches of §4.1.1 separately. Keep unresolved calendar ("week", "month", "semestral") and special-response predicates explicit, with a pinned synthetic convention for fixtures. Apply chapter 5 only on its own track-class support; never import its internal-inspection cadence into the ordinary freight profile.
- **Fixture.** A main track, a siding and an installation track outside the rule's scope. Compare 10 MTB exactly with one source-unit increment above it; plant a twice-weekly count whose two inspections are less than one day apart; an infrequently used siding that needs its pre-use inspection; and an event that opens a special-inspection case on an affected span that then has only a routine receipt. Exercise the automated branch independently, including the 160-day spacing, an interrupted-operation re-inspection and a 180 m tangent exclusion. Each must be detected on its own branch.
- **Turnout fixture (r4; Rule Book registers the clauses; required before OPEN-MOW-3 admits the Mexican turnout functional).** Give a main-track turnout timely Table 9 inspections and timely weekly turnout checks, but omit the semiannual component task. The latter alone remains open. Repeat with a completed component witness and an adjacent turnout whose ID must not discharge the first one's obligation. Missing real component records yield a scoped unknown; the fixture needs only the synthetic inspection ledger and covered asset identities.
- **HYPOTHESIS.** The tonnage unit behind "MTB" (metric tonnes is the natural reading) is not stated in §2.57 or elsewhere in the text read. **DESIGN default (r4; fresh-eyes §1.3 #11).** Until OPEN-MOW-3 records the operator or ARTF reading, the Mexican profile pins the source unit as the metric tonne of gross traffic on the scenario's annual traffic record, at that record's resolution. "One source-unit increment" in the fixture is therefore 10,000,001 t against exactly 10,000,000 t. A short-ton variant (10 MTB read as 10⁷ short tons ≈ 9.07 × 10⁶ t) runs as a sensitivity case, and a result that flips between the two readings is reported as unit-dependent. [Definitive NOM-003-ARTF-2023](https://sidof.segob.gob.mx/notas/docFuente/5728410) · [DOF publication record](https://sidof.segob.gob.mx/notas/5728410)

Was (round 2): Table 9 and §4.2 were HYPOTHESIS because the text read stopped before §4. Was (round 1): "Canada and Mexico receive their own reviewed regime specifications." OPEN-MOW-3 tracks the independent transcription checks, the calendar and operator evidence, and any remaining branches.

**DESIGN** Why. Low expected failure exposure can coincide with a missed search deadline. A simulated failure can create a reporting response even when a hazard model is well calibrated. Combining the clocks would conflate prediction, what the operator did, and what the law required. Section Gang tests those three outcomes independently.

### 18.6 Slow orders, work windows and possession scheduling

**DESIGN** A slow order is a dated restriction on speed over defined track. A possession is time in which specified track resources are held for work under the applicable operating constraints. A candidate maintenance window expresses the demand for that track time. Train Sheet must grant the simulated possession before work consumes it. Proposed window, granted possession, work exposure, physical completion and release are separately recorded.

```rust
pub struct SlowOrder {
    pub id: SlowOrderId,
    pub coverage: Vec<SpanRef>,
    pub network_version: TwinVersionRef,
    pub effective_from: Tick,
    pub speed_cap_mm_per_s: u32,
    pub applies_to: MovementClassSet,
    pub cause: RestrictionCause,
    pub clearing: ClearingRequirement,
    pub basis: ClaimRef,
}

pub struct WorkWindow {
    pub id: WindowId,
    pub scope: WorkScopeRef,
    pub network_version: TwinVersionRef,
    pub affected_spans: Vec<SpanRef>,
    pub requested: TickInterval,
    pub minimum_work_ms: i64,
    pub setup_ms: i64,
    pub release_ms: i64,
    pub gang: GangRequirement,
    pub prerequisites: Vec<WorkPrerequisite>,
    pub diversion: Option<ServiceScenarioRef>,
}

pub enum WindowState {
    Proposed,
    Granted { possession: SimPossessionRef },
    Working { possession: SimPossessionRef },
    Released { disposition: WorkDisposition },
    Infeasible { witness: ScheduleConflictRef },
}

// Program and work identities that §22, §23 and §25 cite as "§18's" (r4; R3 fresh-eyes §1.3 #5, Flow C #15, #20).
pub struct MaintenanceProgram { pub id: MaintenanceProgramRef, pub jobs: Vec<WorkScopeRef>, pub windows: Vec<WindowId>,
                                pub dependencies: Vec<(WindowId, WindowId)>, pub basis: ProgramBasis }
pub struct MaintenanceProgramRef { pub program: ProgramId, pub revision: u32, pub digest: Blake3 }
// One dated, checked schedule of a program's windows: the unit §22 values and §15 injects (InterventionBody::PossessionProgram).
pub struct MowScheduleRef { pub program: MaintenanceProgramRef, pub schedule_revision: u32, pub digest: Blake3 }
pub enum ProgramBasis { Planner { level: u8 /* 1..=4 below */ }, Obligation(ObligationRef), Renewal(RenewalNeedId) }
pub enum MowCategory { Rail, Ties, Surfacing, Ballast, Turnout, Bridge, Signal, Inspection, Vegetation, Other } // closed; physical, not an account
pub struct MaintainerRef(pub RailroadId);       // maintainer of record (CF-06 detail dimension), from §12 responsibility inputs
pub struct CompletedWorkId { pub attempt: WorkAttemptId, pub ordinal: u16 }      // one completion fact per usable scope unit
pub struct WorkAttemptId(pub EntityKey);        // the attempt-usage identity (below), distinct from completion
pub enum WorkDisposition { Completed(Vec<CompletedWorkId>), Partial(Vec<CompletedWorkId>), ZeroScope, Abandoned { cause: WorkCause } }
pub struct RealizedIntervention { pub work: CompletedWorkId, pub asset: AssetId, pub installation: Option<InstallationId>,
                                  pub category: MowCategory, pub effect: InterventionEffectRef, pub at: EventKey,
                                  pub source: InterventionSource /* r5, CO4-I4-1 (c) */ }
// Which authorization the completed work answers: a §18 program schedule, or an approved AFE revision (D7 §25.11's Out
// row: the `AfeRecord` scope as `WorkScope`, its stage dates and `PossessionPlan`, which §18 schedules as windows).
pub enum InterventionSource { Program(MowScheduleRef), Afe { project: CapitalProjectRef, scope: u16 /* index into AfeRecord.scope */ } }
// §18 → §25 producer (Flow C hop 2a): renewal needs scoped by asset or installation, never by NetObjectRef alone.
pub struct RenewalNeed { pub id: RenewalNeedId, pub asset: AssetId, pub installation: Option<InstallationId>,
                         pub mapping: MappingVersionRef, pub finding: Vec<FindingRef>, pub category: MowCategory,
                         pub quantity: Qty, pub window: TickInterval /* earliest .. latest admissible */,
                         pub risk: RiskRates, pub support: ClaimRef }
// r7 (DR E04): `risk` carries rates with their unit and exposure basis, never a value. §25.1 (I4) values a renewal by
// the paired change in discounted network loss; a hazard-times-consequence product is only its admitted screening bound.
pub fn renewal_needs(registry: &AssetRegistryView<'_>, beliefs: &ConditionBeliefs, rules: &ObligationSet) -> Vec<RenewalNeed>;

// Supporting declarations (DESIGN sketches; r5, CO4-I6-3 type lint).
pub enum RestrictionCause { Condition { finding: FindingRef }, RuleResponse { obligation: ObligationRef },
                            Work { window: WindowId }, Weather, Other(u16) }   // §15's UnitRestriction carries it too, with the order's ID and digest (r6)
pub struct MovementClassSet(pub u16);                 // bit per movement class (freight, passenger, hazmat, light engine …)
pub enum ClearingRequirement { Repair { scope: WorkScopeRef }, Reinspection { method: InspectionMethod }, RuleResponse(ObligationRef), Elapsed(Tick) }
pub struct GangRequirement { pub crafts: Vec<(u16 /* registered MOW craft */, u8)>, pub equipment: Vec<u16>, pub qualification: Vec<EvidenceRef> }
pub enum WorkPrerequisite { Window(WindowId), Material { row: MaterialRowId, qty: Qty }, Inspection(InspectionId), Approval(EvidenceRef) }
pub enum WorkCause { PossessionRevoked, Overrun, Weather, EquipmentFailure, MaterialShort, Other(u16) }
pub struct AssetRegistryView<'r> { pub assets: &'r [AssetVersion], pub mappings: &'r [SpanMapping], pub as_of: RecordTime }
pub struct ConditionBeliefs { pub per_asset: Vec<(AssetId, ConditionState)>, pub as_of: EventKey }
pub struct ObligationSet { pub rows: Vec<LawVersionId>, pub open: Vec<ObligationRef> }
```
`PropertyAccount` and capex or opex classification are Paymaster's (§23, under `UnitsOfProperty`), not §18's; §18 supplies the physical basis (r4 hand-off to I4). **Opening register (r5, CO4-I4-1 (b)).** Paymaster seeds its `PropertyUnit` opening register (`source: None`, D7 §23) from this registry. Each in-service installation at scenario start gives one row, carrying `installation`, `asset`, the in-service date and the physical basis (`AssetKind`, `MowCategory`). §18 supplies no cost, so the original cost and account come from Paymaster's seed policy, and a missing one is its pricing gap.

**DESIGN** Condition can yield a proposed restriction, and a verified rule predicate can require one in the simulated world. Each `SlowOrder` revision projects its covered slices and movement selector into §15.6 (`UnitRestriction`) under its ID and canonical digest. Train Sheet filters the active rows by the requested movement, traversed coverage and applicable interval before taking the minimum cap or refusing passage. Timetable uses those same filtered slices for the running-time and headway profile. A unit-wide cached cap is valid only for all-movement, whole-unit coverage. Require a matching clearing event for repair, reinspection or a rule response. Apply and clear at the forward §15 committed frontier, and clear only the named revision. §15.13's overlapping-restriction fixture gives the two orders distinct selectors and partially overlapping coverage; clearing one must leave the other effective on exactly its original scope, including after restore. (C-B2-01, C-B6-02.) r6 (R6 review C item 5). Was: "Train Sheet constructs the legal simulated grant set and applies the most restrictive applicable cap or no-passage outcome for each movement and interval. Timetable converts the restriction into running-time and headway inputs", while the kernel row kept only a unit set and cap, so the movement selector and partial coverage were lost at the boundary.

**DESIGN** Inspections, grinding, relaying, stabilization, turnout work and bridge work each carry a physical scope and a directed effect on supported track. A program can change both running capacity and the feasible use of yards, routes, crews and power. Track time includes approach, setup, clearances and release activities represented by the world. A work overrun occupies or closes resources until a valid simulated release. Replay and retries identify completed scope through immutable work completion IDs, and a completion ID changes condition only for its completed scope.

**DESIGN (work attempts are usage facts; R3 review C item 10).** Each committed work-attempt activity has its own usage identity, separate from completion. It records the actual labor, equipment time and material issued, returned or lost, including an attempt that completes zero scope (a mobilization that is interrupted before any usable length is done). Replay and retry deduplicate each fact family (attempt usage and completion) on its own identity. Tariff and Paymaster price and classify the realized quantities under CF-06; Section Gang states quantities, never money. Why: pricing only completed jobs would let a policy reserve and abandon expensive possessions without bearing their resource cost, while posting the whole job at start would charge work that never happened. Round 2 said an interrupted job "emits costs only for its completed scope", which had that first defect.

**DESIGN** Possession grants are atomic (R1 review C item 3). A requested window may fence new conflicting simulated entries under the declared plan. Work starts only after §15 grants the possession atomically against actual clearance and protection (§15.7 grant check 4, PO-KERN-20). Committed occupancy is kept until the tail clears, so a possession never opens while a train still occupies one of its spans or holds an approach lock. If clearance is late, the schedule waits, shifts or becomes infeasible under its declared policy. A delivered report names the cause (for example, a work window waiting for tail clearance). An overrun keeps its protection until its own release. PO-MOW-3 races a possession against a late tail release and a different overlapping restriction.

**DESIGN** The planner has four levels.

1. **DESIGN** A segment threshold rule or small dynamic program converts beliefs and `TransitionKernel` rows into candidate actions and dates. Include compare-to actions such as inspection only, spot repair, full renewal, reschedule and inaction where admissible. Bound work reset effects and keep latent information out of policy inputs.
2. **DESIGN** A regional program selects jobs and candidate windows subject to budgets, gang capacity, materials, due obligations and alternative possessions. Decompose by corridor or work program at scale. Preserve dependencies across the cuts, such as a track closure and the yard required to handle the diversion. (E043, C-B5-01.)
3. **DESIGN** Sequence specialist gangs with travel, equipment setup, shop or gang availability and protected access. Independently check the resulting schedule and report unsigned or infeasible demand. Replan on a disrupted window from the last committed state.
4. **DESIGN** At the tactical horizon, realize restrictions, operations and work jointly. Feed the resulting release, inspection and condition records into the next program update.

**DESIGN** CF-08 is a ranking rule. Solver duals propose locations, times and perturbations only. Every congested program eligible for ranking has a paired replay against the declared comparison program from the same initial snapshot. The pair uses shared exogenous scenario draws with stable logical keys. Dispatch, detours, missed connections, crew and shop consequences and subsequent service all respond to the actual windows in each run. The comparison includes those responses along with avoided delays and failures, capital timing and work expense.

**DESIGN** Keep the whole selected program together during replay. A candidate closure can change which jobs elsewhere can be performed or which detour fits. Tariff evaluates the network marginal cost and adds each economic consequence once. **One owner (r4; fresh-eyes §1.3 #7):** `WindowValuation` belongs to Tariff (§22, D7): §22 runs the joint paired replay for each `MowScheduleRef` Section Gang supplies, forked by `InterventionBody::PossessionProgram` (§15.4.5), and the duals-only refusal is implemented once, in §22's valuation request (PO-ECON-13, D7 §22; r5, CO4-I4-1 (d)); this section and §25 cite it. Section Gang provides feasible physical intervention schedules, realized restrictions and work quantities. AFE handles capital interactions, including bundles that cross the candidate decomposition. A program missing a valid congested replay remains unranked. (CF-08, DR-5, C-B5-01, §§22 and 25.)

**DESIGN** Why. Adding two track-time shadow prices can price the same diverted train twice, or miss the only alternate route becoming unavailable. Marginal estimates are useful for proposing variations. The joint replay prices the actual detour and tests whether the service remains feasible.

### 18.7 Renewal arithmetic, calibration and subsystem interfaces

**DESIGN** Reconstruct renewal in the same asset population, geography, vintage and units as the denominator. For a stable in-service inventory \(N\), with replacement \(Q_{\mathrm{repl}}\) over \(t\) years, compute \(r = Q_{\mathrm{repl}}/(N t)\) per year. The steady-state equivalent mean life is \(1/r = Nt/Q_{\mathrm{repl}}\) years when a stable size and age mix and representative replacement rate are defensible. With a changing inventory, report the observed renewal intensity per inventory-year and keep age structure, deferred catch-up and recent expansion as scenario variables. A zero or unknown replacement denominator gives no finite life estimate. (C-B6-03.)

**FACT** In B7's illustrative fixture, \(100 / 3{,}249 \simeq 0.0308\) replacements per installed tie-year. Under steady state, \(3{,}249 / 100 = 32.49\) years. The same dimensional check applies to rail in matched mass units. (C-B6-03, B6 A-006.)

**DESIGN** Separate installed replacement, expansion, deferred catch-up, reclaimed material and any unclassified quantity. Use historical R-1 Schedules 721/722 only after checking definitions and availability for the carrier-year. A series giving total units laid may bound the renewal rate. It does not resolve the split. Use Schedule 720 slow-order track-miles as a system-level observation with its reported scope and timing. Use Form 54 outcomes with audited cause codes and matched exposure denominators. Keep Form 55 in its corrected temporal role. (E087, R5 §5, T-ASSET-2 (was B6 T-002) and T-ASSET-8 (was B6 T-008), MOR_CASE ERR-2.)

| Counterparty | What crosses the interface |
|---|---|
| Roadbed (§12), Fieldbook (§13) | **DESIGN** Dated physical span, provenance and responsibility inputs from Roadbed, with support and uncertainty on inferred attributes from Fieldbook. Return validated asset mappings and mapping conflicts. |
| Train Sheet and Timetable (§15) | **DESIGN** Receive exposure, simulated occupancy and actual resource grants. Send eligible state and availability changes, risk rates with units and denominator, slow orders and track-time demand with mapping revisions. Send `BrakeEquipmentCondition` (§18.4) to §15.13's pneumatic state and §15.7's `SecurementProof` (r7, DR OP-06, OP-07). Timetable owns energy and receives shared friction-state inputs. |
| Trip Plan and Hump (§§16–17) | **DESIGN** Share unit availability, set-out and return, work-induced cutoffs, track outages and equipment recovery. Supply `StructureRating` revisions for §16.6's `EquipmentRouteCompatibility` and `CarConfigurationFact` records for §16.6's `EquipmentSuitability` (§18.3; r7, DR OP-03, OP-17). |
| Extra Board (§20) | **DESIGN** Receive availability constraints and consume work qualifications and labor needs through the world planning interface. |
| Test Track, Yard Check (§§14, 21) | **DESIGN** Test Track owns sealed asset truth and observation generation. Yard Check gets scoped calibration and holdout packets, with exposure and censoring rules. |
| Tariff (§22) | **DESIGN** Supply physically feasible program alternatives, work scope and avoidable-cost components. Consume network valuation from the paired replay. Carry time-driven and traffic-driven costs separately for branch or trackage-rights decisions. |
| Paymaster (§23) | **DESIGN** Emit quantity-only work-attempt usage, completed scope, retirement, property and realized casualty facts, as D5 §15.18's `UsageEvent::WorkAttempt`, `WorkCompleted` and `Retirement` (r5, CO4-I4-1 (a)), and seed the `PropertyUnit` opening register (§18.6). Include the applicable attempt-usage or completion identity, asset and installation, committed key, quantity and unit, `MowCategory`, maintainer (`MaintainerRef`) and paying-entity evidence. Preserve the physical basis for capex and opex classification (asset class, installation and retired vintage), so a retirement is keyed by the retired installation's vintage. Pricing and classification occur once in the §22–23 composition (§23.4.1); Paymaster carries the resulting signed minor units, currency, book context and `PropertyAccount`. Was (r3): "signed amounts in minor units with currency", which invited a second pricing of the same labor and materials (r4). |
| Train Order and AFE (§§24–25) | **DESIGN** Supply kernels, inspection information values and schedule dependencies. Attach paired replay receipts to DecisionCards for congested programs. Produce renewal candidates for §25 through `renewal_needs` (§18.6), scoped by `AssetId` or `InstallationId` with the mapping valid for the event (CF-01); §25 decides the capital encoding. Receive completed AFE work back as `RealizedIntervention` records, which update the registry's `MappingLineage::Renewal` and the card scope (r4; fresh-eyes Flow C hops 2a and 6). **In from §25.11 (r5, CO4-I4-1 (c)):** approved AFE work orders (the `AfeRecord` scope as `WorkScope`, its stage dates and `PossessionPlan`). §18 schedules them as `WorkWindow`s, and each resulting `RealizedIntervention` cites its `CapitalProjectRef` (`InterventionSource::Afe`). |
| Rule Book (§26) | **DESIGN** Consume pinned applicability, predicate and response versions. Return event evidence for each evaluated obligation. |
| Roundhouse (§§27–28) | **DESIGN** Provide transition kernels, actor-visible reports, restriction and work options and scored outcomes. Release observations on the declared clocks and use the common authority and refusal registry. |

**DESIGN** CF-06 gives Paymaster the sole bridge contract. Maintainer is a detail dimension where admissible. Hash the typed event identity and carry it into the source batch so retries cannot double count. Paymaster owns summary keys and deterministic overflow partitioning, and reconciles summaries to the detailed event stream. Training uses the truth cash stream and the pure statement projection. FA alone produces book-of-record postings and accounting certification in its separate lane. Depreciation policy and group treatment belong to Paymaster. (E049, B8 §§1.5 and 2.)

**DESIGN (two rate inputs; r4).** PO-MOW-4 uses the same physical trace under two pinned rate inputs. The attempt and completion identities, asset state and physical quantities must match. The priced output changes by the hand-computed rate difference, including the attempt that completed zero scope. A missing applicable rate yields the §23 pricing gap for the affected quantity. BD-0231 runs the case through the pure usage-to-priced-event adapter and statement projection with declared fixture rates, without FA in the simulation loop.

**DESIGN** Qualification follows estimand × support × vintage × evidence role. A carrier-year renewal marginal with a good receipt can qualify at that marginal while its inferred defect map stays Estimated or synthetic. The integrated program remains `no-claim` until its binding inputs and outcomes qualify. OD-06 excludes ranking real assets by attack consequence or hazmat exposure. (CF-05, MOR_CASE ERR-3, B8 §6.)

### 18.8 Discriminating experiments

**DESIGN** Start with a short sealed synthetic corridor with a fallback route (`gen:corridor-fallback/v1`, D4 §14.4; r5, CO4-I2-6 (b)), a constrained yard, a track tester and one maintenance gang. Give it dated track classes, explicit inspection designations, an inventory with one partial relay, and both fixed-cycle and condition-based candidates. Use the same proposal and outcomes interface that Shortline-1 uses in M1.

- **DESIGN** Give two jobs the same local track-time shadow price. Close the only viable diversion for one candidate, or make a consequential connection unreachable. Exhaustively enumerate the small feasible schedule space. Compare the Section Gang ranking to the exact small oracle and show that dropping the joint replay can reverse the preference. Keep the wrong-dual fixture permanent. (CF-08.)
- **DESIGN** Hand-run an interval breach, a first reportable miss with timely notice and with missing notice, two consecutive misses with and without an eligible remedy, and the short-segment one-failure treatment followed by a second countable failure. Also test an incomplete search, a repair versus a qualifying relay, time and tonnage boundary events, and a designation that stays in force through a physical split. Independently audit both event ordering and role-visible effects. (C-B6-02.)
- **DESIGN** Create two worlds with the same delivered observations and different hidden defect sizes or RNT. Match actor-facing decision times, masks, refusal metadata and exposed score until authorized disclosure. Test true deterioration, intervention and inspected coverage through private replay. (CF-02.)
- **DESIGN** Recompute one historical carrier-year by hand. Retain the workbook definitions, installed inventory, observed replacement, expansion, unresolved quantities and all conversions. Perturb the expansion share and compare the resulting bound with the candidate life curve, the family's default empirical prior (BD-0102), under GATE-ASSET-2's sensitivity pass rule (§18.11; r6b, R6 fresh-eyes #3). (T-ASSET-8, C-B6-03.)
- **DESIGN** Run T-ASSET-1 materiality and T-ASSET-2 cause-rate censuses before choosing the detailed build order. Use the matched reported accounts and denominators, verify the extraction by an independent re-extraction, and report uncertainty due to cause mapping or exposure. The censuses update the ordering of work and the handoff priority for H-006. (B6:331–356, 846.)
- **DESIGN (v1 card scope, so BD-0230 can split before the censuses; r4, R3 fresh-eyes §1.3 #4).** v1 (M3) ships three families on default empirical priors: rail integrity (it carries the §213.237/§213.240 machine), ties and turnout components (it carries the §4.3.6 turnout tasks), and ballast, subgrade and geometry. The other families stay on the M1 empirical-prior stepping until the censuses reorder them. A census result reorders only the families after v1; it never removes a v1 family that a regulatory obligation needs. M2 renewal values in §25 rest on these default priors and say so (I4 and I6 hand-off).
- **DESIGN (field arm of a Rail Mill study; r7, DR OP-18).** Section Gang supplies the field-inspection arm of a §19.8 `StudyPlan`. The arm carries a §18.5 inspection method with its POD and observation model, its scope and the possession it needs (§18.6), and it is costed in the same paired replay as other work. A field arm that cannot get a possession, or whose observation model cannot separate the candidate mechanisms, is still offered, with its true discrimination and cost, so the designer can compare it rather than lose it.

**DESIGN** After M2, compare pure empirical and physics-informed cards in the same closed-loop policy stack. §19.8 defines the independent truth requirement, equal budgets and demotion rule. Evaluate near both inspection and capacity decision boundaries. A small numerical card error can change the selected portfolio, and a large state error can leave a decision unchanged. Report selected-program regret and actual constraints alongside prediction error.

### 18.9 Assumptions register

| ID | Assumption and test | What breaks if false |
|---|---|---|
| A-ASSET-1 | **HYPOTHESIS** Historical replacement and installed inventory can be matched at a common grain. Recompute a carrier-year (a parity check against the public filing) and bound unclassified work. (T-ASSET-8, was B6 T-008.) | Use renewal intensity bounds and scenario ages. Withdraw the point life anchor. |
| A-ASSET-2 | **HYPOTHESIS** Public evidence generally supports coarser condition functionals than segment-level decisions require. Check independently sampled local sources and partner coverage. (B6 A-009, E084, E092.) | Refine only qualified strata and retain uncertainty elsewhere. |
| A-ASSET-3 | **HYPOTHESIS** A finite condition grid preserves the relevant action ordering. Compare with a fine hidden-state reference and paired decisions. (B6 H-005.) | Enrich state, expose a decision interval or defer ranking at that resolution. |
| A-ASSET-4 | **HYPOTHESIS** The physical and accounting events identify the replacement scope well enough to distinguish repair, renewal and expansion. Audit a split, partial job and correction. (CF-01, CF-06.) | Quarantine the affected join and keep reset and replacement estimates interval-valued. |
| A-ASSET-5 | **HYPOTHESIS** A calibrated component or cohort law beats a fixed-cycle baseline on suitable holdouts. Test held-out components and campaigns, including informative removals. (B6 EV-016.) | Retain a transparent default and widen the predictive envelope. |
| A-MOW-1 | **HYPOTHESIS** Inspection blind spots can be represented by the chosen shared-state or bounded model. Repeat paired inspections and stress correlated misses. (B6:794–808.) | Report robust interval choices and stop claiming the nominal interval benefit. |
| A-MOW-2 | **HYPOTHESIS** The resource and disruption model preserves ordering near the capacity knee. Compare tiny exact cases and independent service evidence. (CF-08, DR-5.) | Leave the congested ordering unresolved and report the binding information gap. |
| A-MOW-3 | **HYPOTHESIS** Crew, tester and work material availability is known well enough to propose an executable window. Hold out disruption and late release. (B6:687–691.) | Use feasible recourse schedules or report an infeasible work program. |
| A-MOW-4 | **HYPOTHESIS** Partial repair and post-tamp recovery are decision-relevant and distinguishable at the chosen cadence. Refit with longer memory and compare work choices. (B6:524–526, 728.) | Keep competing reset models and bound the incremental value. |

### 18.10 Galaxy-brain cards

#### GB-MOW-1 — Choose inspection intervals and tester routes together

**HYPOTHESIS** The value of an added inspection is highly local in growth life, repeat POD and available rail time. A tester routing program can exchange little-used time on one segment for a materially different failure exposure on another. (Was B6 GB-B6-3.)

**DESIGN** In the illustrative model, the expected annual failure rate per mile is \(\lambda\,\mathrm{MGT}_{yr}\,E[(1-\mathrm{POD})^{K}]\), where \(K\) is the number of tests during the detectable growth window. Use a uniform initiation phase and independent repeat POD in the first fixture. With a 25 MGT growth window, POD 0.9, 60 MGT/year and 0.01 initiations/mile/MGT, a 30 MGT cadence produces 0.15 expected failures/mile-year. A 15 MGT cadence gives about 0.024. These are model-conditional exposures. The §213.237 machine independently evaluates realized searches and failures. (B6:794–808, C-B6-02.)

**DESIGN** Cheapest test. Replay the illustrative fixture with shared blind states and the tester consuming capacity. Compare to a fixed-calendar baseline with the same tester hours. The proposed priority loses if correlated misses or displaced work reverse the value ordering.

#### GB-MOW-2 — Price a branch under two distinct maintenance drivers

**HYPOTHESIS** Retaining time-driven and traffic-driven work can reverse the ranking of a branch change. A traffic loss reduces use, while decay, drainage, inspection or a looming structure renewal can remain. (Was B6 GB-B6-4.)

**DESIGN** Use \(C=a+bM\) USD per track-mile-year, with \(M\) in MGT/year. Test hold, reroute and permitted class-change alternatives with the same exposure and dated required work. Keep direct incremental cash distinct from a system-average cost view.

**DESIGN** Cheapest test. Fit the same branch under linear traffic and heavy-axle-sensitive alternatives. Recompute after a simulated service reroute and vary which portions of \(a\) are avoidable. Reject the simple card where it gives a different decision from the supported alternatives. (B6:810–818.)

#### GB-MOW-3 — Select tie placement using clustered condition

**HYPOTHESIS** Clustering of poor ties can favor a targeted program over the same number of evenly distributed replacements. The program matters when local restraint and a restriction interact with contiguous damage. (B6:854–855.)

**DESIGN** Use synthetic cohorts with the same bad-tie fraction and different spatial arrangements. Compare spot and contiguous replacement against a blinded geometry and restriction reference in equal work windows. Reject the placement policy if it has no reliable action advantage over the simple cohort schedule or requires unsupported locations.

### 18.11 Proof obligations, gates and kill criteria

| PO | Executable obligation and potency witness |
|---|---|
| PO-ASSET-1 (was B6 PO-DEG-1) | **DESIGN** Conserve gross mass-distance exactly on disjoint traversed coverage in kg·mm. A duplicate turnout projection or rail-side duplication must fail. |
| PO-ASSET-2 (was B6 PO-DEG-2; extended by R3 review C item 9) | **DESIGN** Cumulative exposure is monotone and typed resets are bounded. Wear that removes active crack depth must pass. With one pinned latent threshold (§18.4), compare one constant-regime exposure interval against the same interval split by a checkpoint, a zero-information inspection and a remap: each must give the same first supported crossing and the same successor draw identity. A global crack clamp, a redraw per `advance` call or a history reset on a map edit must fail. |
| PO-ASSET-3 (was B6 PO-DEG-3) | **DESIGN** Hidden state is isolated from actor content and metadata. Detect a leaked true defect size or latent-triggered mask under the equal-delivery replay. |
| PO-ASSET-4 (was B6 PO-DEG-5) | **DESIGN** Each result stays within its scoped evidence and validity. A physics solver check or carrier-wide fit cannot upgrade a local operational result. |
| PO-ASSET-5 (was B6 PO-DEG-6) | **TARGET** D1 condition stepping across supported ISAs under the declared deterministic math and quantization policy. Measure hashes under restore, worker count and stable draw keys. Train Sheet D0 replay uses fixed quantized inputs or recorded accepted outcomes. Report integrated determinism at the weakest participating class. |
| PO-ASSET-6 (was B6 PO-DEG-7) | **DESIGN** Normalize through §32. Use exact conversion factors and documented quantization. Mutate a short-ton/metric-ton input, or split checks at a half-open span endpoint. |
| PO-ASSET-7 (was B6 PO-DEG-8) | **DESIGN** Publication obeys OD-06, access control and taint. Test a forbidden rank output and a synthetic-only permitted fixture. |
| PO-ASSET-8 | **DESIGN** Replay asset split, physical renewal, expansion and correction, with no orphan inspections or double-counted replacement. A remap-only revision preserves installation exposure. |
| PO-ASSET-9 | **DESIGN** Kernel rows sum to the declared scale, preserve eligible outcomes and match a fine-state reference around program decision boundaries. Test a dropped rare failure cell. **TARGET (r4, drafter-chosen; fresh-eyes §1.3 #9):** rows sum to the scale exactly in the card's integer units; at each registered decision boundary the coarse kernel selects the fine-state reference's action, and its decision cost is within max(1% of the cost spread between the compared actions, one minor unit) of the reference; a reversal fails. |
| PO-ASSET-10 (new r7; DR OP-03, OP-06, OP-17) | **DESIGN** The movement-input facts §18 supplies to D5 keep their evidence scope. A `StructureRating` with `Estimated` or `ScenarioEnvelope` status is never served as `Authoritative`. No condition state or fatigue sum produces a rating. An open §237.71(e) finding ends the in-force revision, and the evaluation returns insufficiency, never a pass. `HandBrakeState::Operative` comes only from a hand-brake finding or test with evidence. A conditioning event never clears a mechanical finding, and a repair never certifies conditioning. Potency: the §18.3 25 m span fixture (the 40 ft car refused and the 60 ft car passing at equal gross mass, with the ordinary-consist control) must fail mutant `gross-only-rating`. Mutant `airtest-sets-handbrake`, which derives hand-brake operability from an air-brake test or `BrakeReadiness` record, must fail. Mutant `clean-clears-bad-order`, in which a conditioning completion clears a damaged-lining finding, must fail. Mutant `condition-as-rating`, in which a condition-state downgrade rewrites the rating instead of opening the re-rating obligation, must fail. |
| PO-MOW-1 (was B6 PO-DEG-4; extended by R1 review C item 10) | **DESIGN** Evaluate realized obligations, termination and response evidence independently of hazard. Mutate valid coverage, notification, short-segment treatment and designation history. Put identical period gross ton-miles on opposite sides of an inspection, an installation change and a tonnage boundary. Include a partial invalid search with a continuing 25 mph cap, an unapproved designation change, a plug rail with prior exposure, an other-Class-3 segment on the calendar-versus-tonnage branch, and a period with a missed calculation but no service failures. The period-only reducer must fail. R2 review C item 7 adds the §18.5 extension: a repaired failure and a failure on later-relayed scope, an unknown-cause break, two consecutive misses under (d)(1), a separate (e) marking obligation, and the §213.240 continuous-test branch (missed field limit with prescribed pending protection, a designated alternate-purpose test, a timely-verification control); a scan-completion-only implementation must fail. R2 review C item 8 adds the Canadian winter-count and Mexican special-inspection fixtures. R3 review C items 7 and 8 add the non-calendar owner period, the mid-test mode change, the late purpose declaration and the missing §213.240(g) report with a timely §213.237 filing, and the Mexican Table 9 (exactly 10 MTB versus one unit above, insufficient spacing, pre-use siding), §4.1.1 automated-branch and §4.2 special-case fixtures (§18.5). R4 adds the §213.237(f) covered joint with and without the capability witness, FX-MOW-6 (the §213.240(g) annual-report variants and its field-verification-discharge mutant), the §4.3.6 turnout fixture, and the short-ton MTB sensitivity case (§18.5). R5 review C item 8 adds the Canadian new-rail anchor (a qualifying search five months after installation, then the inspection-based three-year limit and the tonnage limit first in separate runs), a missed Category 1 yard search, and Category 2 leads below and at 100 lb (§18.5). A clock keyed to installation, a class-only lookup, or a yard exclusion that suppresses the §9 response must fail (BD-0231). |
| PO-MOW-2 | **DESIGN** A congested rank always cites the paired joint replay of track time, detours and service. The exact small fixture catches a dual-only rank or omitted connection. |
| PO-MOW-3 (extended by R1 review C item 3) | **DESIGN** No work starts outside its simulated possession, and a possession is granted atomically against actual clearance and protection (§18.6, PO-KERN-20). A late release, competing slow order or invalid same-frontier effect must fail independent replay. Race a possession against a late tail release and a different overlapping restriction; an overrun keeps protection until its own release. |
| PO-MOW-4 (extended by R3 review C item 10) | **DESIGN** A partial job replay emits the same eligible condition changes and detailed usage identities. Mobilize and occupy a possession, interrupt before any completed scope, then resume and complete a partial relay. The realized quantities of both attempts are charged once, and only the completed installation scope changes. After restore, and with duplicate delivery of both usage and completion, reconcile the detailed and summary ledgers through CF-06 (ledger bookkeeping, ID-40(b)). A completion-only cost reducer and an unconditional full-job debit must each fail. |

| Gate | Decision and fallback |
|---|---|
| GATE-ASSET-1 (was B6 GATE-DEG-RANK) | **DESIGN** Complete the materiality and cause-rate censuses for the detailed build order. Record unmatched carriers and denominators. Keep M1 full-company synthetic maintenance on the default policy while detailed scoring matures. |
| GATE-ASSET-2 | **DESIGN** Admit renewal-based level anchors only after the carrier-year parity check (T-ASSET-8) and the steady-state sensitivity pass. Use bounds where replacement and expansion are confounded. **Sensitivity pass rule (r6b, R6 fresh-eyes #3).** For the carrier-year, compute the steady-state life \(Nt/Q_{\mathrm{repl}}\) (§18.7) at each corner of the registered perturbation: the unclassified quantity assigned wholly to replacement or wholly to expansion, and \(N\) at the start or the end of the window. The life interval spans those corners. **Pass:** every corner is finite, the interval's upper end is at most 1.25 times its lower end (a DESIGN value, drafter-chosen, not an empirical reading), and the candidate life curve's mean life lies inside the interval. The candidate life curve is the family's default empirical prior (BD-0102), cited by digest. **Fail:** a zero or unknown replacement denominator at any corner, a wider interval, or a mean life outside it. The anchor then enters as that interval, not as a level. Was (r0–r6): "and the steady-state sensitivity", with no pass rule and no named life curve. |
| GATE-ASSET-3 (was B6 GATE-PHYS-LINK) | **TARGET** Correct sign and rank by phenomenon and regime, with ratios within a factor of two where a matched published ratio exists. Retain empirical defaults where the test is missing or fails. Evidence: T-ASSET-3 (§19.8), run by BD-0299 (WP-53) in BD-0241's closure (r5, CO4-I6-1). |
| GATE-ASSET-4 (was B6 GATE-CWR) | **TARGET** Match the preregistered ORD-13/16 minimum buckling-temperature cases within ±3 °C for the stated support before enabling the physics margin for default simulated heat slow orders. Evidence: T-ASSET-5 (§19.8), run by BD-0299 (WP-53) in BD-0241's closure (r5, CO4-I6-1). Report separately the evidence for RNT and restraint. Fail: empirical slow-order rule. (Held register text adopted r4, CO3-11.) |
| GATE-ASSET-5 (was B6 GATE-INTERVAL) | **TARGET** Before using physics growth life in the rail integrity kernel, require a nonempty frozen roster of eligible T-ASSET-4 (was B6 T-004) published detectable-to-critical life cases on the proposed support (§19.8 life receipt). Each scored life must be within ±30% of its matched published life in MGT. Record same-model reproduction and independent comparisons on their own evidence basis. An empty roster, a missing eligible case or an out-of-tolerance life leaves the link unadmitted. Use literature-range priors until admitted. (r6, R6 review C item 8. Was (r0–r5): "Match the eligible T-ASSET-4 published growth-life cases within ±30% … Label same-model reproduction and independent comparison separately", which BD-0178's coupon-rate and closed-form checks could satisfy without any life result.) |
| GATE-MOW-1 | **DESIGN** Condition: the rule, scope and frontier fixtures pass, including FX-MOW-1…5 (§39.5) and FX-MOW-6, the continuous-test annual report (§18.5; BD-0231), before claiming the integrated §213.237 lane (M3 via GATE-REG-3). Rule Book versions all applicable law and response tables. (Held register text adopted r4, CO3-11.) |
| GATE-MOW-2 | **DESIGN** Pass the paired-replay scheduling fixture and exact small-case regret check before promoting a congested program ranking. **TARGET (r4, drafter-chosen; fresh-eyes §1.3 #9):** "exact" means the replayed ranking selects the enumerated optimum on every small case and its computed regret equals the enumerated regret to the integer minor unit; a nonzero difference fails. |
| GATE-MOW-3 | **DESIGN** Reconcile detailed work events, including zero-completion attempt usage (§18.6), to Paymaster's summary replay (bookkeeping between ledgers, ID-40(b)), and preserve the provenance and outcomes of interrupted, resumed and completed work. Pass: MOW costs published. Fail: costs withheld. (Held register text adopted r4, CO3-11.) |

| Kill | Trigger and result |
|---|---|
| KILL-PHYS-GYM (B6 KILL-PHYS-GYM, amended by C-B6-01) | **DESIGN** Trigger (the BET-7 falsifier, D1 BET table; one wording plan-wide per D10a §40.5 #3 and §40.6 #25): after M2, the physics-informed policy does not beat the empirical-card policy by ≥ 5% expected cost out of regime in ≥ 2 truth families that share no equations or fitted parameters with it, and one family must reverse the sign of the wear and crack-growth interaction (C-B6-01). The comparison is the independent qualification in §19.8. Result: remove `physics_link` from the runtime; physics stays as offline explanation (B6:749). The tested runtime link is demoted and the empirical card is used; the card architecture stands. Per link, the independent test failing the predeclared comparison removes that link from decision-bearing Tier C and keeps its physics in the explanation lane. This is the single registration (consolidated from §19.11 in round 2; VALIDATION_round2 MULTI-DEF residual closed in round 3 by renaming the §19.11 cross-reference row). Was (round 0): "The independent qualification in §19.8 falsifies a physics policy advantage. Demote the tested runtime link to offline explanation and use the empirical card." |
| KILL-MOW-1 | **DESIGN** A local cost model or solver-dual method mis-ranks the congested witness. Remove it from ranking and retain it for candidate generation. |
| KILL-ASSET-1 | **DESIGN** Observationally indistinguishable asset states reverse an action on the proposed support. Withdraw the point decision claim and retain the decision interval or aggregate. |

### 18.12 OPEN items

| ID | Owner and decision rule | Default |
|---|---|---|
| OPEN-ASSET-1 (was B6 OPEN-B6-05) | **OPEN** Yard Check and Section Gang. Audit the Form 54 cause mapping, including sun kink and tie codes, against the effective cause-code guide and an independently reconstructed sample. **Producer (r6b, R6 fresh-eyes #3):** BD-0285 runs the audit on BD-0324's Form 54 interpretation before its T-ASSET-2 census. It writes the verified code-group list, each group with its guide version, sample size and agreement, and lists the unverified groups with their share of failures. Was: no producer. | Use only verified code groups for ranking. An empty verified list files T-ASSET-2 as `NotRun`, never as an empty ranking (r6b). |
| OPEN-ASSET-2 (was B6 OPEN-B6-06) | **OPEN** Waybill and Section Gang. Inspect available R-1 workbooks and produce a carrier-year coverage and definition ledger. **Producer (r6b, R6 fresh-eyes #3):** BD-0285 writes the ledger before T-ASSET-8. For each carrier-year and each schedule that T-ASSET-1, -2 or -8 reads, it records presence, the definition version and the unit basis, using BD-0290's Schedule 720 and its own 721–722 interpretations. A schedule with no interpreter or no definition check is marked missing. GATE-ASSET-2 reads the ledger. Was: no producer. | Mark missing schedules and use interval anchors. |
| OPEN-ASSET-3 (was B6 OPEN-B6-08) | **OPEN** Rail Mill and Section Gang. Compare a public air-to-rail temperature model against independent rail-temperature observations in the claimed regime. | Use declared weather and temperature scenarios. |
| OPEN-ASSET-4 (was B6 OPEN-B6-09) | **OPEN** Waybill and Section Gang. Check source rights and predictive relevance of soil and decay covariates on held-out segments or cohorts. | Use declared environmental classes as scenario inputs. |
| OPEN-ASSET-5 | **OPEN** Section Gang and Yard Check. Obtain dated mechanical, structures and wayside records through admitted sources and measure observation quality at the intended grain. | Use synthetic or Estimated states and refuse location-specific operational claims that depend on them. |
| OPEN-MOW-1 (was B6 OPEN-B6-12) | **OPEN** Rule Book. Independently transcribe and compare the §213.113 table and applicable effective instruments, then replay the resulting cases. | Keep incomplete legal paths explicitly unqualified. |
| OPEN-MOW-2 (was B6 OPEN-B6-07) | **OPEN** Paymaster. Resolve railroad group depreciation and retirements against FA's admitted behavior with a book replay. | Preserve detailed work and property events for §23. |
| OPEN-MOW-3 (narrowed r2, r3; turnouts r4) | **OPEN** Rule Book and Section Gang. Independently fixture-check the read Canadian and Mexican rows in §18.5 (SRC-CA-019; SRC-MX-010, NOM-003-ARTF-2023 Table 9, §4 traversal, §4.1.1, §4.2 and the §4.3.6 turnout tasks). The Mexican turnout functional is admitted only after the §18.5 turnout fixture passes. Record the regulator, version, track applicability, calendar and tonnage bases (including the MTB unit), operator evidence and any uncovered branch per functional. (Was, r2: transcribe Table 9 and §4.2, which could not be read; r1: review Canadian and Mexican inspection regimes and evidence coverage by functional.) | Use declared synthetic rules or scoped legal unknowns until the applicable branch and its evidence pass. MTB is pinned as metric tonnes with a short-ton sensitivity case (§18.5). |

## 19. Rail Mill: materials, physics generators and the frankensim rail-v1 extension

**DESIGN** Rail Mill consists of the offline `frr-wheelrail`, `frr-track` and `frr-fatigue` generators and the `packs/rail-v1` corpus. Section Gang owns the runtime cards. The first engineering deliverable is a rights-cleared rail-specific pack with a real consumer and a falsifiable reference in M1–M2. Shortline-1 and the M0–M2 operational ladder can run on in-repo empirical cards and synthetic priors before the engineering pack qualifies. (B8 §§4.5 and 5.)

### 19.1 Doctrine

- **DESIGN** A material row describes a tested or specified material state under declared conditions. An interface row describes a pair of surfaces in context. A population renewal or reliability law belongs to Section Gang.
- **DESIGN** Use expensive physics offline to generate audited, bounded response surfaces. Admit a linked surface only for the decision and query domain it can support.
- **DESIGN** Contribute data and oracle tests for existing leaves first. Compose generic components, connections and assemblies after the upstream contract admits new laws. Railway-specific planning stays in this workspace.
- **DESIGN** Gate by immutable pack revision, consumer and domain. Record byte and query reproducibility, model reproduction and independent evidence as separately testable accomplishments. (C-B6-03.)
- **DESIGN** Keep runtime independence. Use the upstream pack compiler as an external tool. Any future Cargo integration waits for `GATE-FSIM-RECONV` and a use case with its own acceptance evidence. (B8 §5, mining §27.1.)

### 19.2 Brenner verdicts and verified upstream posture

| Source | Verdict | Plan consequence |
|---|---|---|
| B6 H-001, B8 §1.6 | **DESIGN** Physics-first program rejected. | Use leaf laws in offline generators. Keep day-to-day dispatch and stewardship in Train Sheet and Section Gang. |
| B6 H-003, C-B6-01, B8 §1.6 | **DESIGN** Architecture confirmed-provisional. **HYPOTHESIS** Physics transfers decision value. | Admit each link narrowly. Test on a truth family without shared equations or fitted parameters, including a change in the sign of the wear/crack interaction. |
| B6 H-004, C-B6-03, B8 §§1.6, 5 | **DESIGN** Confirmed-provisional and amended. | Tools and oracles are external. Acquisition, query, reproduction and independent evidence are recorded for every pack. R3 requires its own pass. |
| B6 H-007, DR-6, B8 §1.6, OD-08 | **OPEN** Rights for the load-bearing rail data. | Establish rights per row, with acquisition and release permissions explicit. The default purchases no AREMA/AAR corpus. |
| B8 §4.5 | **DESIGN** Early substantive physics extension. | Deliver one scientifically usable rail-specific artifact in M1–M2 and stage the remaining contributions by readiness. |

**FACT** The R1/R1b survey distinguishes `fs-matdb`, the immutable typed property and query owner, `fs-matdb-store`, the indexed store, and `fs-material`, an executable law owner. R1 found useful structural steels, bearing steels, timber and other reference materials alongside major rail-specific gaps in fatigue, fracture, wear and interface data. Its counts and E020 maturity figures describe the surveyed revision. (E020, E023, E024, R1 §§1.2 and 2, R1b, `frankensim/crates/fs-matdb/Cargo.toml:2`, `frankensim/crates/fs-matdb-store/Cargo.toml:2`, `frankensim/crates/fs-material/Cargo.toml:2`.)

**FACT** At the read-only checkout inspected under HEAD `f2cc89fb856c`, `matdb.pack` names the FSMATPK material pack family and is at version 8. The compiler separately recognizes source manifests from `frankensim.matdb-manifest.v1` through `.v9`. It also handles profiles for other artifact families. The source manifest version, compiled family and compiled schema version are separate receipt fields. (`frankensim/schema-policy.json:433`, `frankensim/crates/fs-matdb/src/pack.rs:34`, `frankensim/xtask/src/matdb_pack.rs:108`.)

**FACT** Upstream `Color` carries three distinct payloads. `Verified` contains a numerical enclosure. `Validated` names an experimental regime and anchoring dataset. `Estimated` records an estimator and its dispersion. Composition cannot outrank its weakest operand. (R1 §1.5, `frankensim/crates/fs-evidence/src/color.rs:209`, `frankensim/crates/fs-evidence/src/color.rs:446`.)

**DESIGN** Rail Mill adopts those meanings at the evidence boundary and maps claims through Gauge. Numerical enclosure, empirical applicability, license, pack delivery, authority and determinism are separate fields. A manufactured force match can verify a numerical statement on its own fixture. A validated coupon-growth claim needs its own empirical support. Neither receipt confers regulatory certification or a scoped maintenance claim. (CF-05, E030.)

**FACT** Upstream's “Compose, do not enumerate” rule admits a Component for a physics owner, an interface or connection law, or an assembly description with an oracle. It ratchets declaration families in `fs-couple` and `fs-material`, and the pre-freeze menu admits card data and oracle tests for existing leaf laws. The inspected Component constant is v0. The contract has stable ports, system-owned state, a pure `propose` step and `admit` before publication. (`frankensim/AGENTS.md:238`, `frankensim/AGENTS.md:255`, `frankensim/AGENTS.md:262`, `frankensim/crates/fs-ports/src/component.rs:97`, `frankensim/crates/fs-ports/src/component.rs:1537`, `frankensim/crates/fs-ports/src/component.rs:1637`, E022.)

**FACT** The kitchen extension pairs description records and unknowns with materials, a frozen `scenario.kitchen` wire schema and a claims registry. The registry binds live claims to executable evidence and resource budgets. B6's snapshot found its seeded rows ungated. This establishes a governance pattern. (E028, B6 EV-014, `frankensim/crates/fs-scenario/src/kitchen.rs:33`, `frankensim/data/kitchens/descriptions/griddles-charbroilers-and-salamanders/status.json:4`, `frankensim/kitchen-claims.json:3`, `frankensim/xtask/src/main.rs:8690`.)

**DESIGN** Use that pattern for asset-family status and unknowns and for a rail claims registry with rows by owner, phenomenon, numerical image, quantity of interest and domain. Each row names the cohort or specimen support, artifact and reference receipts, determinism, budget and authority boundary. Seed rows start ungated. Use the existing compatible manifest grammar. A new upstream rail wire schema would need its own governed proposal and can wait while description data and leaf oracles stand on their own.

**FACT** The inspected `fs-tribo` source contains Hertz sphere and cylinder baselines, an elliptic sliding patch and Archard wear. Its `partial_slip` is a two-region Jenkins/Iwan return-mapping rung that accepts creepage and spin inputs. R1/E026's shorthand overstates what it resolves. It supplies neither a resolved Cattaneo–Mindlin traction field nor a Kalker-type rolling-contact creep curve. (B6 EV-004, `frankensim/crates/fs-tribo/src/lib.rs:1191`, `frankensim/crates/fs-tribo/src/lib.rs:1269`, `frankensim/crates/fs-tribo/src/lib.rs:1980`, `frankensim/crates/fs-tribo/src/sliding_patch/elliptic.rs:89`, `frankensim/crates/fs-tribo/src/partial_slip.rs:8`.)

**FACT** The upstream fatigue leaf describes Palmgren–Miner as an empirical baseline. The crack-growth leaf implements bounded Mode-I Paris growth, with an explicit full \(\Delta K\), supplied material scope and an optional calibrated Walker correction. The separate stress-life Walker module imports matdb and quantity types in its source resolution path. The upstream solid stability and continuation modules provide generic numerical machinery. They are distinct from a CWR model with rail restraint, alignment and temperature. (B6 EV-005 and EV-024, `frankensim/crates/fs-material/src/fatigue.rs:1`, `frankensim/crates/fs-material/src/fatigue/crack_growth.rs:1`, `frankensim/crates/fs-material/src/fatigue/walker.rs:15`, `frankensim/crates/fs-solid/src/stability.rs:1`, `frankensim/crates/fs-solid/src/continuation.rs:1`.)

**DESIGN** Why. Extending the upstream database and composing generic physics yields reusable engineering artifacts. Requiring a domain-specific upstream solver for railroad dispatch would put a separate project and its continuous-time orchestration between the railroad planner and its integer-tick operations. Rail Mill takes the database, law and oracle patterns. Train Sheet owns its discrete-event clock and railroad constraints. (E027, B8 §5.)

**FACT** (MF-8, MOR C001; spot-checked in the read-only checkout, 2026-11-27). frankensim's Pareto shortest-path search is the Rep Router in `fs-geom`, which solves geometry *representation conversion* as a Pareto shortest-path problem over a graph of chart kinds and converters (`frankensim/crates/fs-geom/src/router.rs:1–5`). frankensim has no transport network flow, discrete-event simulation engine, queueing model, general LP/MIP solver or currency type; a search of its crates found none. So the Pareto search is not a railroad routing or planning engine, and Trip Plan's solvers come from franken_networkx, frankenscipy and franken_mining (§16.5), not from frankensim (§34).

### 19.3 Tier M, material rows, manifest and rights

**DESIGN** Author `packs/rail-v1` here as reviewable text in upstream manifest format. Pin exact source editions and write new observations and transformations with the actual attribution and grant. Retain original unit literals, normalized values, specimen and process descriptors, validity axes and tests, observation IDs and transformation receipts. Keep manifest and artifacts reproducible from source.

```rust
pub enum RowBasis {
    Measured { observation: ObservationRef },
    SpecifiedMinimum { spec_observation: ObservationRef },
    Fitted { fit: FitReceiptRef },
    AuthoredProxy { basis: ProxyReceiptRef },
}

pub enum MaterialSubject {
    Bulk { state: MaterialStateRef },
    Interface { pair: OrderedSurfacePairRef, context: InterfaceContextRef },
}

pub struct MaterialRow {
    pub id: MaterialRowId,
    pub subject: MaterialSubject,
    pub property: QuantityId,
    pub value: PropertyValueSpec,
    pub original_unit: ReportUnit, // §32.2 registered unit (r5; was `UnitId`, §15's authority-unit name)
    pub validity: ValidityDomain,
    pub uncertainty: UncertaintySpec,
    pub basis: RowBasis,
    pub source: SourceLocator,
    pub rights: RightsReceiptRef,
    pub normalization: NormalizationReceiptRef,
}

pub struct PackManifestRef {
    pub source_id: CatalogSourceId,
    pub pack_id: PackId,
    pub source_manifest_version: u16,
    pub manifest_hash: ContentHash,
    pub source_envelope_hash: ContentHash,
    pub family: CompiledPackFamily,
    pub compiled_schema: u16,
    pub compiled_hash: ContentHash,
    pub compiler: ToolRevisionRef,
    pub rights: RightsReadSetRef,
}

// R3 review C item 13: one receipt subject for all four stages. Round 2 keyed the passport by
// `source_envelope_hash` alone, so a query of pack A, a reproduction with pack B and an independent check of
// consumer C could sit together under one source and use case.
pub struct PackDeliverySubject {
    pub pack: PackManifestRef,       // source envelope and compiled artifact identity (compiled_hash)
    pub rows: Vec<MaterialRowId>,    // canonical resolved order
    pub consumer: BuildIdentity,     // the consumer build that resolved the rows
    pub use_case: ConsumerUseCaseRef,
}

pub struct PackDelivery {
    pub subject: PackDeliverySubject, // every stage receipt below refers to this subject
    pub domain: ValidityDomainRef,
    pub acquired: Option<RightsReceiptRef>,
    pub queryable: Option<QueryReceiptRef>,
    pub reproduced: Option<ReproductionReceiptRef>,
    pub independently_checked: Option<IndependentCheckRef>,
}
```

**DESIGN** Requirements apply to a use case and the intersection of row support, consumer validity and evaluation conditions. A new heat treatment is a new material state. Preserve separate tests under different temperatures, load ratios, orientations, hardness gradients and test procedures. Preserve uncertainty as `Unstated` when the source leaves it unstated. Stop on ambiguous claims or missing support even if the test requested a pinned row. (E023, R1 §§2.2–2.5.)

**DESIGN** Put wheel–rail traction and wear coefficients in the appropriate interface representation with ordered faces, third body, coverage history and test conditions. Where a coefficient is fitted for an interface law, label the fit and keep the response measurements available to the independent check if rights allow. A localized substance, leaf layer or modifier changes a system state. Lifetime MGT curves, tie survival, follow-up behavior and action-conditioned hazard belong to the runtime degradation cards. (B6 EV-022 and B6:587–590.)

**DESIGN** License review records the version, rightsholder or permission basis, source locator, extraction method, exact intended redistribution and territory restrictions per row. An open-access page is an acquisition lead. An attributed numerical-facts precedent gives a representation that can be reviewed for a specific source. The review outcome for a row governs whether its derivatives, packs, receipts or response surfaces can leave their lane. Source text, tables and figure reproductions require their own rights basis. Do not infer blanket public-domain status from a contractor-authored government report. (E025, B6 AN-005 and AN-006, DR-6, CF-04.)

**FACT** The upstream A572 Grade 50 producer manifest declares a narrowly scoped attributed-facts basis. Its input is a specification-minimum example. It supplies neither measured rail fatigue coefficients nor authorization for a separate AREMA or AAR source. (B6 EV-007, `frankensim/data/matdb/seed-v1/steel-a572-grade50-millplate-ssab-reference/manifest.tsv:1`.)

**OPEN** The AREMA/AAR copyright and access issue stays open per actual row. OD-08 defaults to no purchase. The interfaces can consume an authorized, sealed private corpus if the owner changes that decision and the intended use is permitted. Private rows and tainted derivatives never silently enter a redistributable pack. A rights-restricted project may still produce a fully attributable no-claim internal result in its permitted lane. (E025, B8 DR-6 and OD-08.)

### 19.4 Pack passport, tool workflow and candidate register

| Status | Evidence required | Refusal or downgrade |
|---|---|---|
| **DESIGN** Acquired | Exact source and row identity, legal access, recorded redistribution decision for the intended lane, extracted observation/fit and conditions. | Missing rights or ambiguous row identity holds the row at its existing status and outside public staging. |
| **DESIGN** Queryable | Pinned compiler receipt, compiled artifact identity, discovery and permitted ingest, valid interior and boundary queries, independent unsupported query refusal. | A metadata listing or successful compile alone is insufficient. If the catalog and artifact disagree, hold the pass and retain both receipts. |
| **DESIGN** Numerically reproduced | Actual consumer resolves the intended rows and computes a material-dependent result. Reproduce a stated numeric case with a declared tolerance. | Report same-model/same-parameter checks in this lane. A changed material input must exercise the expected output sensitivity. |
| **DESIGN** Independently checked | Reference independent of fitted inputs for the claimed physical result, with frozen tolerance, usable support, read-set audit and reviewed pass or failure. | A reused fit curve can stay reproduced. A closed-form numerical check makes only its bounded mathematical claim. Update coverage by material × consumer × operating domain when the scope passes. |

**FACT** The checked `xtask` dispatches `matdb-pack` and `matdb-catalog` through the pack module. The pack command accepts `--manifest` and `--out` and compiles twice to check consistency of its inputs and derivation. Catalog `--pack` selects an exact source directory. State queries require declared properties and SI axis coordinates. At this checkout the catalog scans `data/matdb/seed-v1`. (`frankensim/xtask/src/main.rs:8571`, `frankensim/xtask/src/matdb_pack.rs:701`, `frankensim/xtask/src/matdb_pack.rs:939`, `frankensim/xtask/src/matdb_pack/catalog.rs:14`, `frankensim/xtask/src/matdb_pack/catalog.rs:365`.)

**DESIGN** Run T-ASSET-6 (was B6 T-006) as an offline campaign in an isolated, pinned validator checkout, under the build lane approved for that tool. The source of truth remains `packs/rail-v1` here. Stage the exact candidate source directory in the validator's seed tree for the current catalog scanner. Preserve the manifest and all referenced source file bytes and avoid collisions with existing source IDs. The following invocations are prescribed for that separate writable validator lane.

```bash
cargo run -p xtask -- matdb-pack --manifest "$rail_manifest" --out "$rail_pack_out"
cargo run -p xtask -- matdb-catalog --pack "$rail_source_id"
cargo run -p xtask -- matdb-catalog --pack "$rail_source_id" \
  --property "$rail_property" --at "$rail_in_support_axis"
cargo run -p xtask -- matdb-catalog --pack "$rail_source_id" \
  --property "$rail_property" --at "$rail_outside_support_axis"
```

**FACT (read-only source check, frankensim commit `b21249bd88`, 2026-11-28; R3 review C item 13).** `matdb-catalog --pack` filters discovery by source directory and calls `compile_manifest` on that directory's manifest during discovery (`frankensim/xtask/src/matdb_pack/catalog.rs:393–407`). It does not read the `--out` file the preceding `matdb-pack` command wrote, so a catalog result is evidence about the source directory, not about a particular compiled file. The pack crate already verifies a caller-pinned artifact identity before decoding: `NormalizedPack::from_bytes_verified(expected: ContentHash, bytes: &[u8])`, documented as "Verify an externally pinned artifact identity before decoding." (`frankensim/crates/fs-matdb/src/pack.rs:713–718`). The review named this `MaterialPack::from_bytes_verified`; the type is `NormalizedPack`.

**DESIGN (amended by R3 review C item 13)** For each property choose a fixture with the required applicable axes and repeat `--at` for a full point when needed. Treat catalog results as source discovery and map them to the compiled artifact named in the delivery subject. In the admitted external tool lane, verify the pinned output bytes with `NormalizedPack::from_bytes_verified` before decoding, and query those bytes through the candidate consumer, or through its verified export adapter, with tests for correct row binding, units and support. Bind every stage receipt to the same `PackDeliverySubject` (pack, resolved rows, consumer build, use case) and to its domain and supporting evidence; the rights receipt covers the subject's actual rows. Bind tool revision and toolchain, normalized artifact bytes, command inputs, exit status and accepted and refused outcomes to the receipt. Check that a missing-license manifest and a dimension-conflicting alias are rejected. Run the consumer with a materially distinct in-support input or known-answer perturbation to detect a disconnected lookup. The strongest cheap mutation swaps two internally valid packs built for the same source family under the original receipt, which an ordinary corrupted-byte test misses; it must be rejected. The independent comparison still needs a disjoint fitting read set (PO-MAT-4). The read-only source check establishes command and path availability. Binary and consumer receipts remain gates. This keeps the no-linked-dependency posture: the validator verifies bytes in its own lane.

**DESIGN** The register below lists candidate pack rows. Pack labels R1–R5 here refer to B6's material candidates. Each gets an immutable revision and its own status. No row inherits admission from a neighboring candidate.

| Candidate (B6 §9.4) | Proposed scoped content | Consumer and independent check |
|---|---|---|
| R1, standard pearlitic rail steel | **DESIGN** A documented rail-head specimen, compatible thermoelastic and mechanical properties, and supported fatigue-growth parameters where rights clear. Leads include FRA ORD-24/23 and ORD-88/13. | Paris integration on the supplied scope. Reproduce published fitted cases first. Compare with an independently measured compatible case before promoting the material claim. |
| R2, head-hardened rail steel | **DESIGN** Process-specific properties and a depth profile if the source supports it. Use a governed axis where needed. | Growth or pressure/shakedown consumer with appropriate scope. A closed-form Hertz result is a numerical control. Independent material evidence uses compatible specimen and process. |
| R3, bainitic rail steel | **OPEN** Source identity, rights, toughness and Paris-region data. B6's source lead is unconfirmed for delivery. | Paris integration if eligible. Only an R3-specific full passport admits R3. Retain an explicit deferred row if any stage remains open. |
| R4, hypereutectoid rail steel | **DESIGN** R335V coupon crack-growth parameters and scope from the Schotsman study, subject to row clearance and holdout viability. | `frr-fatigue` predicts growth rate or cycles on the sealed coupon support. Use an independently measured compatible specimen, or a whole coupon withheld from a new fit when source-level separation can be proved. |
| R5, rail thermoelastic data | **OPEN** Find rail-specific \(E(T)\) and \(\alpha(T)\) with specimen and provenance. | Linear foundation and thermal buckling controls exercise the consumer numerically. A generic structural-steel proxy cannot pass the rail-specific material gate. |
| B1, bridge fatigue details | **DESIGN** Scoped stress-life detail constants and thresholds where permitted. Record detail geometry, loading and observation type. | `RainflowMiner` and `SnCurve` pattern on a signed stress history. A handbook example is a numerical reproduction unless independent evidence supports a broader claim. (B6:580, `frankensim/crates/fs-material/src/fatigue.rs:66`, `frankensim/crates/fs-material/src/fatigue.rs:315`.) |
| I1, wheel–rail traction | **DESIGN** Dry, wet and third-body scoped data, including support and test conditions. | Check force by slip and measured conditions on a compatible independent setup before admitting transfer. |
| I2, wheel–rail wear | **DESIGN** Regime-specific coefficients and the pressure/slip boundaries needed by a consultant law. | Integrate pressure-weighted sliding and compare against a compatible independent wear measurement or track-test case. Measurement and field transfer stay separate claims. |
| W1, wheel steel | **OPEN** Find a source-supported wheel grade and state that can be identified at the needed grain. | Contact and wear consumer after row rights and usable experiment resolve. |
| T1, oak reference reuse | **DESIGN** Reuse admissible oak specimen references for a tie-bending proxy with explicit scope. | Ties' decay and renewal remain Tier C. Separate proxy strength from treated in-service tie behavior. (E024, B6:584.) |
| G1, ballast and subgrade | **OPEN** Source leads include LTPP resilient-modulus observations. A compatible railway-relevant constitutive consumer is required. | Keep soil fields as covariates until the stress-dependent consumer and independent reference exist. (B6 EV-008 and EV-017.) |

**DESIGN** Why. E030's physical delivery requirement is a claim about a consumer and reference. The four statuses distinguish reading a file, selecting rows, making physics run, and learning anything independent from the answer. This makes a small useful pack shippable while the rest remain explicitly open. (C-B6-03, B8 §4.5.)

### 19.5 Tier P, generators and response surfaces

```rust
pub struct ResponseSurface {
    pub id: ContentHash,
    pub phenomenon: PhenomenonId,
    pub axes: Vec<GridAxis>,
    pub outputs: Vec<QuantityId>,
    pub support: ValidityDomain,
    pub cells: Vec<SurfaceCell>,
    pub interpolation: InterpolationRule,
    pub error: SurfaceError,
    pub evidence: ClaimRef,
    pub receipt: GeneratorReceipt,
}

pub struct SurfaceError {
    pub numerical: NumericalErrorSpec,
    pub interpolation: InterpolationEvidence, // R2 review C item 13; round 1: `ErrorEnvelopeRef`
    pub input_uncertainty: UncertaintySpec,
    pub model_discrepancy: DiscrepancySpec,
}

pub enum InterpolationEvidence {
    // An empirical interpolation-error estimate: qualifies scoped predictions and rankings on its sampled support only.
    SampledError { envelope: ErrorEnvelopeRef, support: ValidityDomain, probes: ProbeSetRef },
    // A computed domain-wide bound over each covered cell: can qualify a bounded numerical use, including a hard comparison.
    CertifiedEnclosure { bound: EnclosureRef, method: EnclosureMethod, cells: Vec<CellId>, receipt: OracleReceiptRef },
}
pub enum EnclosureMethod {
    ResidualVariationBound, // a proven bound on residual variation plus the probe covering radius
    IntervalArithmetic,     // a validated interval evaluation of the law over the cell
    Registered(MethodId),   // another checked method, registered with its law and support
}

pub struct GeneratorReceipt {
    pub generator: GeneratorId,
    pub implementation: BuildIdentity,
    pub material_inputs: Vec<PackManifestRef>,
    pub resolved_rows: Vec<MaterialUsageRef>,
    pub geometry_and_loads: InputDeckRef,
    pub grid_spec: ContentHash,
    pub mode: DeterminismClass,
    pub budget: BudgetReceiptRef,
    pub numerical_checks: Vec<OracleReceiptRef>,
    pub reproduction: Option<ReproductionReceiptRef>,
    pub independent_checks: Vec<IndependentCheckRef>,
    pub output_hash: ContentHash,
}

pub trait PhysicsGenerator {
    fn generate(
        &self,
        spec: &GeneratorSpec,
        rows: &AdmittedMaterialInputs,
        cancel: &mut dyn FnMut() -> bool,
    ) -> Result<ResponseSurface, GeneratorRefusal>;
}

// Supporting declarations (DESIGN sketches; r5, CO4-I6-3 type lint).
pub enum PropertyValueSpec { Point(i64), Interval { lo: i64, hi: i64 }, Table(ContentHash), Law(ContentHash) }   // scaled integers
pub struct UncertaintySpec { pub form: u16 /* registered form */, pub scale: i64, pub coverage_milli: u16 }
pub struct SourceLocator { pub source: CatalogSourceId, pub locator: String /* table, figure or page */, pub digest: ContentHash }
pub enum CompiledPackFamily { BulkMaterial, Interface, Fatigue, Registered(u16) }
pub struct BuildIdentity { pub crate_name: String, pub version: String, pub code_rev: ContentHash, pub lockfile: ContentHash }
pub struct GridAxis { pub quantity: QuantityId, pub unit: ReportUnit, pub points: Vec<i64> }
pub struct SurfaceCell { pub id: CellId, pub at: Vec<i64>, pub outputs: Vec<i64> }
pub enum InterpolationRule { Multilinear, LogLinear { axes: Vec<u8> }, Nearest, Registered(MethodId) }
pub struct NumericalErrorSpec { pub rel_ppm: u32, pub abs: i64, pub receipt: OracleReceiptRef }
pub type DeterminismClass = Determinism;   // D9 §34's D0…D4
pub struct GeneratorSpec { pub generator: GeneratorId, pub grid: Vec<GridAxis>, pub geometry_and_loads: InputDeckRef,
                           pub budget: BudgetReceiptRef }
pub struct AdmittedMaterialInputs { pub subject: PackDeliverySubject, pub rows: Vec<MaterialRow> }
pub enum GeneratorRefusal { RowOutsideValidity(MaterialRowId), Unadmitted(PackManifestRef), BudgetExhausted, Cancelled }
```

**DESIGN** The receipt is bound to a canonical payload digest that excludes the receipt wrapper itself. Axis keys carry units, origin and supported interpolation semantics. Distinguish observed support, grid nodes, accepted cells and holes. Use predeclared interpolation only when the full query lies inside an admitted cell and the local error envelope preserves the intended comparison. Crossings of physical regimes or discontinuities use explicit subdomains. Make missing coefficients, insufficient specimen scope and out-of-domain conditions typed refusals. Do not fill unsupported nodes by nearest neighbor.

**DESIGN** Admission is per decision and table cell (R1 review C item 13). Sign and interpolation tests at the nodes can pass while an interior point is unsafe or the decision reverses under the joint uncertainty. So each admission binds the artifact, the intended decision, the consumer and the fallback identities. Off-node interior points and both sides of each regime face are checked against a pinned oracle. The supported joint input and discrepancy envelope is propagated into feasibility and decision regret. When admissible errors change feasibility or exceed the declared regret tolerance, refine the affected cell, use the pinned empirical card, or report the ordering as unresolved. Shared causes of uncertainty are preserved across alternative actions, so they are not counted as independent.

**DESIGN** (whole-cell evidence; R2 review C item 13). Finite probes can all pass while an unsampled interior point crosses a decision threshold, and an uncertainty set can touch a validity hole while its center and nominal path stay inside one admitted cell. A single empirical interpolation-error estimate cannot certify hard feasibility in either case. So a hard comparison over a cell requires a domain-wide enclosure of the relevant numerical error (`InterpolationEvidence::CertifiedEnclosure`) and explicit treatment of model discrepancy on the claimed support. A checked enclosure method appropriate to that law is accepted, such as a proven bound on residual variation plus the probe covering radius. Sampled error keeps its sampled support and can qualify scoped predictions or rankings under its own evidence rules. Check every cell intersected by the admitted joint input set, including regime faces and holes. Where the comparison intersects unsupported scope or cannot be separated from the hard threshold, apply the pinned fallback or a qualified decision-specific oracle for that query. This keeps the existing error decomposition and does not upgrade coupon-scale or manufactured results beyond their measured domain.

**DESIGN** Keep offline artifacts immutable. The runtime imports only admitted surface values, domains, errors and provenance through §18. A generator can change its grid or implementation offline without implicitly changing a running episode. Bind the §18 runtime card admission to the generated `ResponseSurface` digest, the compiled runtime card digest, the conversion and interpolation revisions, the pin for the fallback and the admitted post-conversion domain (r4). Preserve this binding in the world manifest or the accepted input stream. A changed surface or codec has its own identity and admission receipt.

**DESIGN (executable representation; r4).** Check the error and support of the representation the consumer executes, not only the offline surface. Section Gang compiles the admitted surface into an integer runtime card, so rounding a cell boundary inward can leave a hole where the generator had coverage, and rounding two nearby outputs to one value can erase a threshold crossing even under an exact generator enclosure; a pack-swap test and an offline surface test both pass in that case. So the whole-cell numerical enclosure includes output conversion, runtime interpolation arithmetic and rounding. A quantized input bin is eligible only when the entire preimage used for a hard decision lies in admitted support. Model discrepancy remains a separate term. A hard comparison whose composed enclosure crosses its threshold takes the declared fallback, refinement or unresolved disposition. The WP-45 card producer supplies the exact bytes and the transform receipt; the converter stays off the operational critical path. GATE-MAT-2's coupon-scale deliverable still uses the four-stage passport (§19.4) on its own support.

**Fixture (PO-MAT-6; r4).** Compile a surface whose high-precision enclosure separates the result from a threshold but whose runtime quantization interval straddles it. Also compile a supported nominal input with a bin touching a validity hole. An offline-only certificate must fail both. A well-separated fixture must pass through the actual `frr-degrade` reader, and a substituted card with an intact receipt for a different digest must fail before use.

| Generator | Physics and output | Guard |
|---|---|---|
| `frr-wheelrail`, Hertz | **DESIGN** Reimplement bounded Hertz baselines, with declared geometry, elastic moduli and wheel load. Supply contact pressure, patch dimensions and load distribution as supported. | Circular analytic control and supported elliptic cases. Check units, positive admissible elastic parameters and the limits of a Hertzian approximation. |
| `frr-wheelrail`, creep | **DESIGN** Build a small rolling creepage rung and larger qualified alternatives around linear Kalker, FASTSIM or Polach. Use contact geometry, curves, profiles, slip and friction state explicitly. | Check force at zero creepage, low-slip slope and traction saturation where applicable. Compare forces against a compatible independent reference before using the chosen regime. |
| `frr-wheelrail`, wear | **DESIGN** Reimplement Archard for declared local hardness and pressure-weighted sliding. Compute \(T\gamma\) as a traction/slip work driver with an explicit basis. | Prescribed slip-volume oracle, separate measurements for regime assignment and holdout. Carry uncertainty around wear coefficients and keep their inference distinct from geometry. |
| `frr-fatigue`, crack growth | **DESIGN** Lift eligible bounded Paris/Walker growth leaves and geometry support. Emit detectable-to-critical growth life in cycles, with a separately stated mapping to MGT. | Separate initiation, POD and failure consequence. Check full stress range, ratio, geometry factor and long-crack support. Refuse unsupported short-crack, mixed-mode and near-instability extensions. |
| `frr-fatigue`, shakedown and RCF | **DESIGN** New shakedown and surface/subsurface indicators conditioned on friction and material state. Use \(p_0/k\), with \(k\) the admitted shear-strength basis, as a regime covariate. | Qualify sign and rank, and test both signs of the net interaction with wear. A fatigue indicator itself conveys no population failure level. |
| `frr-fatigue`, bridge details | **DESIGN** Build a stress history from supported axle spectra and influence lines and apply eligible rainflow/Miner leaves with a scoped S–N input. The same influence lines, compiled as an `InfluenceCard` (below; r7, DR OP-03), give the load-effect evaluator for `RatingForm::InfluenceEnvelope`. | Keep reversals across windows and retain geometry and mean-stress conditions. An ordered crack-growth spectrum stays ordered. A fatigue sum and a rating check share influence lines but stay separate claims. |
| `frr-track`, support and settlement | **DESIGN** Build beam-on-foundation response with Winkler elasticity first, a Pasternak challenger where needed, and bounded settlement laws. | Compare deflection, moment and support response against manufactured or measured cases. Domain includes support, geometry and load assumptions. |
| `frr-track`, CWR | **DESIGN** Build a reduced energy-method buckling model with curvature, initial alignment, lateral resistance, thermal load and applicable vehicle uplift. Emit critical-temperature or margin surfaces. | Contrast a linear beam/spring control with nonlinear ORD-13/16 comparisons. The static linear check covers a subcase of the CWR consumer. |

**DESIGN** For crack growth, bind \(\Delta K=Y(a)\Delta\sigma\sqrt{\pi a}\) to the admitted geometry, full tensile stress range and length units. Advance \(a\) against a calibrated reference rate and exponent inside the fitted range. Preserve the source stress-ratio and temperature basis. Separate model geometry \(Y(a)\), a measured fracture-toughness input and the supported endpoint definition. Integrate ordered blocks using the admitted law and report each unsupported region instead of substituting an apparent threshold below the fit. (T-ASSET-4, checked crack-growth source.)

**DESIGN** For CWR, a fully restrained linear control uses \(P=EA\alpha(T_{\mathrm{rail}}-T_{\mathrm{neutral}})\) per rail and the infinite linear beam foundation probe uses \(P_\mathrm{cr}=2\sqrt{kEI}\), with foundation \(k\) on the declared distributed basis. The offline nonlinear margin adds support state and misalignment as inputs. Section Gang applies uncertainty over these variables and retains the post-work history. T-ASSET-5 (was B6 T-005) compares its nonlinear minimum buckling temperature at matched cases. (B6 A-002, A-003 and T-ASSET-5.) [FRA Track Buckling Prevention, ORD-13/16](https://rosap.ntl.bts.gov/view/dot/9808)

**DESIGN (influence-line evaluator for structure ratings; r7, DR OP-03).** A bridge's influence lines come from an authored synthetic structure, an admitted partner record or this generator. They compile to an `InfluenceCard` under the same rules as any surface, including the executable-representation enclosure and the fallback pin (above). `load_effect` is the reader: a pure integer function over the admitted card. No offline generator runs in the movement path. Given the ordered axle train of one consist revision (D5 §16.6's vehicle basis: each axle's offset from the head and its mass) and a speed, it returns for each effect a conservative interval: the maximum over train positions, plus the card's dynamic allowance, plus the composed numerical enclosure, with the governing position. An axle count, axle mass, axle spacing or speed outside the card's support returns `OutsideSupport`, which D5 records as a scoped insufficiency, never a pass. An interval that straddles a normal or maximum limit takes the stricter outcome. The fixture is §18.3's 25 m span case (PO-ASSET-10); its closed-form simple-span influence line is the numerical oracle.

```rust
// r7 (DR OP-03): the compiled influence lines of one structure, read at movement admission.
// Home (r7, operator ruling on CO7-I3-11): `InfluenceCard`, its parts and the pure integer `load_effect` reader live in
// `frr-assets::influence`, beside `StructureRating` and `InfluenceCardRef` (§18.3), so `frr-plan::check` and the kernel
// reach them through the registered `plan` → `assets` edge. `frr-fatigue` keeps only the offline card generator, which
// emits admitted cards and never runs in the movement path. Was: the card and reader homed in Rail Mill's generator
// (`frr-fatigue`), which the `plan` → `assets` edge did not reach.
pub struct InfluenceCard { pub id: ContentHash, pub structure: AssetId, pub lines: Vec<InfluenceLine>,
                           pub support: InfluenceSupport, pub dynamic: DynamicAllowance,
                           pub error: SurfaceError, pub receipt: GeneratorReceipt }
pub struct InfluenceLine { pub effect: LoadEffectKind, pub location_mm: u32,
                           pub ordinates: Vec<(u32 /* unit-load position, mm */, i64 /* scaled effect per kN */)> }
pub enum LoadEffectKind { Moment, Shear, Reaction, Registered(u16) }
pub struct InfluenceSupport { pub axles: (u16, u16), pub axle_kg: (u32, u32), pub spacing_mm: (u32, u32), pub speed_mm_s: (u32, u32) }
pub struct DynamicAllowance { pub form: u16 /* registered impact form */, pub max_milli: u16 }
pub struct AxleLoad { pub offset_mm: u64 /* from the consist head */, pub kg: u32 }
pub struct LoadEffectInterval { pub effect: LoadEffectKind, pub location_mm: u32, pub lo: i64, pub hi: i64, pub governing_axle: u16 }
pub enum LoadEffectRefusal { OutsideSupport { axis: u8 }, Unadmitted(ContentHash), MissingEffect(LoadEffectKind) }
pub fn load_effect(card: &InfluenceCard, axles: &[AxleLoad], speed_mm_s: u32) -> Result<Vec<LoadEffectInterval>, LoadEffectRefusal>;
```

**DESIGN** Why. A physics run can resolve sensitivity where material, contact geometry and load are known, while Section Gang still has to model population levels and observation. Requiring a supported response surface makes that boundary enforceable without erasing the option to compare better physics on a narrowed decision. (B6:93–109, 462–470.)

### 19.6 Scale checks and the early engineering deliverable

| Check | Inputs and arithmetic | Meaning |
|---|---|---|
| B6 A-001, checked in B7 §10 | **FACT** With the illustrative 286,000 lbf gross car weight shared by eight wheels, one wheel carries approximately \(1.59\times10^5\) N. With \(E^\ast\approx1.137\times10^{11}\) Pa and effective radius \(R_e\approx0.3408\) m, the circular Hertz calculation gives \(a=(3FR_e/(4E^\ast))^{1/3}\approx7.1\) mm and \(p_0=3F/(2\pi a^2)\approx1.51\) GPa. | **DESIGN** Use as a scale and unit check on a circular approximation to an elliptical patch, not as empirical rail-steel or field contact validation. |
| B6 A-004, checked in B7 §10 | **FACT** At the specified illustrative loading, a four-axle, 286,000 lb gross car has 35.75 short tons per axle. \(10^6/35.75\approx27{,}972\), about 28,000 axle passes per MGT. | **DESIGN** Use only for that load mix. Actual pass counts and metal stress cycles are different quantities. Keep the single-load illustration out of mixed-load default conversions. |
| B6 A-005 | **TARGET** Benchmark the illustrative 2 µs per asset-segment epoch card target with a declared corpus and worker configuration. B6's 216 s per one-core, 30-year replication is arithmetic under its assumed 300,000 segments and monthly evaluations. | **DESIGN** Measure offline generation, event-triggered extra evaluations and runtime separately. Pricing an occasional expensive offline run differs from adding it to every asset epoch. |

**DESIGN** B8 §4.5 deliverable. Start with R4 as the first candidate and R1 as the alternate where its rights and independent data clear earlier. The target result is a coupon-scale **crack-growth prediction** from the exact rail-specific pack through `frr-fatigue`, with a traceable numerator, denominator and reference. A public check that reaches only the reproduction status remains a useful experiment while the candidate stays open for full delivery.

**FACT** Schotsman et al., *Engineering Fracture Mechanics* 313, article 110657, reports compact-tension rail-head specimens, fatigue crack growth under stated load ratios, fitted Paris parameters and plotted growth data. Table 3 identifies test specimens and loading, and §3.2.5, Table 6 and Fig. 8 are the relevant growth references. The inspected article bears CC BY 4.0. (B6:578.) [Schotsman et al., article 110657](https://doi.org/10.1016/j.engfracmech.2024.110657)

1. **DESIGN** Clear the exact R335V specimen, process and conditions, and isolate the original measurement input and reference files. Keep a source extraction receipt with graph digitization error if applicable. If Table 6 is used as input, assign any curve derived from the same specimens and fit to numerical reproduction.
2. **DESIGN** For the independent check, freeze a compatible separately measured coupon or a demonstrably separate specimen trace and refit from the remaining specimens. Freeze the fit and evaluation read sets. The published plot alone cannot prove which coupon observations fed a published fit. If specimen traces cannot be separated, use an independent record or move to the alternate candidate without counting R4 as delivered.
   - **FACT (TU Delft author copy read 2026-11-27; R2 review C item 14).** The paper's Data availability statement reads "Data will be made available on request." Table 3 ("Loading conditions of the specimens in the fatigue crack growth tests") lists four R335V specimens: 1 at \(P_{max}=4.0\) kN and \(R=0.1\), 2 at 4.0 kN and \(R=0.5\), 3 at 3.5 kN and \(R=0.1\), and 4 at 6.0 kN and \(R=0.5\). The R350HT curves in Fig. 8 come from the cited reference [23], not from these specimens. The repository copy is the final published version under CC BY. This verified, in round 2, round 1's data-on-request HYPOTHESIS, whose paragraph was merged in r4 (the "Was (r1)" note below; pointer corrected r5, R4 fresh-eyes §6 #10). **FACT (r5, read 2026-11-28).** Table 2 gives the fatigue-crack-growth tests as ASTM E647 C(T) specimens with \(W = 40\) mm and \(B = 10\) mm, four tests. Section 2.2 says fatigue crack growth was monitored with a clip-on displacement transducer at the crack mouth, and "The d\(a\)/d\(n\) is the average over a fixed \(\Delta K\)-step size". The step size itself is not stated. [Schotsman et al., author copy](https://pure.tudelft.nl/ws/portalfiles/portal/231214858/1-s2.0-S0013794424008208-main.pdf)
   - **Parallel path (DESIGN; R2 review C item 14).** Continue the R4 reproduction and the R1 reference audit. Request whole identified coupon traces (specimens 1–4), geometry and acquisition or reduction metadata, together with a rights decision covering the specific fit, the sealed evaluation and the release artifacts. Start at one load ratio, where two identified traces make a cheap decisive test: preregister one same-ratio fit and its held-out coupon (for example fit specimen 1, hold out specimen 3 at \(R=0.1\)) before reading the evaluation trace. Score only the common supported \(\Delta K\) range and specimen conditions. Fit preprocessing, reference normalization, tolerances and supported-interval selection use training evidence or a protocol fixed before access.
   - **DESIGN.** The held-out result is a scoped, within-study physical check with a specimen denominator of one coupon in a narrow specimen domain. A second stress ratio requires its own receipt. Published fits and plotted comparisons remain reproduction evidence. Keep the independent stage open if trace identity, support, rights or the physical comparison fails. The data-on-request statement establishes an acquisition route only; trace availability, the rights grant, common measurement support and a passing physical check remain open (OPEN-MAT-7). Freeze specimen, lot, orientation, load ratio, fitted interval, transformations and disjoint evaluation read sets. A different steel in the same plot (the R350HT curves) is a different material and does not answer the same-material question. If a trace and its rights do not clear, advance the first candidate with a complete passport. Until the held-out trace passes, BD-0178's deliverable is a reproduction receipt (I6 hand-off: retitle it). **Reproduction tolerance (TARGET, drafter-chosen; r5, R4 fresh-eyes §6 #10).** The receipt passes when, at each of the five step-3 positions inside the published fit's own \(\Delta K\) range, \(|\log_{10}(\widehat{da/dN}_{\mathrm{pack}}/(da/dN)_{\mathrm{published\ fit}})| \le \max(\log_{10}1.01,\,u)\) on the published fit's own reference operator, where \(u\) is the extraction receipt's digitization term. This is a numerical reproduction tolerance. It is distinct from step 3's factor-of-two held-out tolerance, which BD-0178 cannot claim. Was: BD-0178 "reproduces the published fit within §19.6 step 3's tolerance", the held-out tolerance.
   - Was (r1): a parallel-path paragraph whose data-on-request HYPOTHESIS round 2 verified; its remaining content is merged into the two bullets above (r4; fresh-eyes §6 fix 9).
3. **DESIGN** Run the pack tool and the mapped query and refusal. Feed the resolved normalized rate, reference \(\Delta K\), exponent and domain into the real consumer. Check measured growth rate at predeclared supported points, or cumulative growth over a declared measured interval. The held-out material comparison gets a separate tolerance accounting for instrument and digitization limitations. Keep the closed-form integration test as its own numerical gate.
   - **Evaluation support (DESIGN; r4, fresh-eyes §1.2 #5; scored on measured intervals r5, R5 review C item 12).** Before opening the held-out rate values, freeze the five log-spaced \(\Delta K\) positions over the same-ratio common support with the first and last 10% of its log range excluded. Use training evidence and rate-blind holdout support metadata. Resolve each position to its uniquely covering measured interval under a pinned half-open convention. Keep only whole measured intervals inside the admitted comparison support, and deduplicate positions sharing an interval. The Schotsman growth rates are reported over fixed \(\Delta K\) steps (FACT above). Apply the documented reduction to both the prediction and the observation on the same interval. Fewer than three distinct eligible intervals, unresolved observation support, or unavailable reduction metadata leaves the independent check unresolved. Keep the published-fit reproduction on its own declared reference operator (step 2). Was (r4): five point predictions compared with the trace, with no rule mapping a point to an averaged observation, so two evaluators could score one observation several times.
   - **Comparison tolerance (TARGET, drafter-chosen; r4, fresh-eyes §1.2 #4; amended r5).** For each eligible interval the signed log-rate residual must have magnitude \(\le \log_{10}2 + u\), where \(u\) is the preregistered instrument and digitization term in log-rate units. The median signed residual must lie within \(\pm 0.15\) decades. A factor of two is ordinary Paris-region scatter. Freeze the threshold and reduction with the read sets; they can only be tightened after unsealing. Report the planned positions, distinct scored intervals and coupon count separately. GATE-ASSET-5 retains its ±30% growth-life target on its own cases. A fixture that maps five positions to two measured intervals must remain unresolved. A second fixture checks that a midpoint prediction cannot substitute for a different interval-average prediction. Both fixtures use authored data, so they run before any requested trace arrives.
   - **Closed-form Paris check (DESIGN; r4, fresh-eyes §1.2 #6–7).** For constant amplitude with a constant geometry factor \(Y\) and \(m \ne 2\), \(N = \dfrac{a_f^{1-m/2} - a_0^{1-m/2}}{C\,(Y\Delta\sigma\sqrt{\pi})^m\,(1-m/2)}\). The numerical integrator in `frr-fatigue` must match it within a relative error of \(10^{-6}\) (TARGET) for a centre-crack plate (\(Y = 1\)) at \(m \in \{2.5, 3, 3.5\}\), and must refuse \(m = 2\) on this branch in favour of the logarithmic form. **HYPOTHESIS.** The compact-tension geometry for the coupon case is the standard ASTM E647 form \(\Delta K = \frac{\Delta P}{B\sqrt{W}}\frac{2+\alpha}{(1-\alpha)^{3/2}}(0.886 + 4.64\alpha - 13.32\alpha^2 + 14.72\alpha^3 - 5.6\alpha^4)\), \(\alpha = a/W \ge 0.2\); it is not checked against the standard's text here. The specimen \(W = 40\) mm and \(B = 10\) mm are now FACT from Table 2 (step 2, r5); the notch, the \(\Delta K\)-step size and the reduction come from the metadata requested under step 2. Until the formula and those inputs are confirmed, the coupon geometry factor stays an input, and the closed-form gate uses the plate case only.
4. **DESIGN** Change an admitted material rate in a deliberately authored test pack and observe the predicted change in growth life. Refuse a ratio or \(\Delta K\) outside declared support. Carry accepted and refused outcomes in the same pack passport.
   - **DESIGN (R1 review C item 13).** Exercise the pinned compiled bytes through the actual lookup and consumer. Express the law as a normalized rate at a declared reference \(\Delta K\) and the dimensionless ratio to that reference, with a distinct exponent and its fitted domain. Round-trip the reported MPa√m basis to Pa√m. Plant a unit-scale error (Pa versus MPa), a substituted row from the other load ratio, and a disconnected read; each must fail. Keep a known-answer reproduction passing even while independent measurement remains open. This is the lowest-cost functional check, and it does not turn a coupon fit into a site-life forecast.
5. **DESIGN** Land the data, consumer and reference fixture in-repo in M1–M2 on a passing passport. Prepare a data-only contribution for a cleared upstream lane and the matching existing-leaf oracle separately. Support is the documented specimen and test regime. No North American fleet inference follows from a coupon alone.

**DESIGN** The first M1 synthetic maintenance desk can run from an empirical prior and a sealed default policy. This gives the engineering team time to complete rights review and the reference acquisition while the full-company trajectory stays testable. (B8 §§4.1 and 4.5.)

### 19.7 Upstream contribution map and dependency gate

**DESIGN** The mining posture transfers as Lift, Pattern, Oracle and optional Bridge. Add Tool for a pinned external validator with a byte and receipt interface. Lift only the eligible selected code regions. Each lift records source path, exact revision and license, original digest, differences, omitted dependencies and a golden or known-answer test. Audit drift before refreshing a lift. For Walker, distinguish the calibrated correction in the crack-growth leaf from the separate stress-life resolver path. Retain source resolution in the offline tool or through a stable in-repo adapter. (B6:634–646, mining §§13.9 and 27.1.)

**FACT** The inspected frankensim root license includes the OpenAI/Anthropic rider, and its selected leaf crates inherit the workspace license file. This is separate from data-source rights. (E047, `frankensim/LICENSE:12`, `frankensim/Cargo.toml:191`, `frankensim/crates/fs-material/Cargo.toml:5`.)

**DESIGN** A legal lift or tool execution uses the approved provider and permission lane under OD-01. Use an in-repo reimplementation from admissible documentation or the empirical fallback wherever the lift remains unavailable. Units and imperial conversions sit in §32 and the spine's `frr-core`, with no upstream quantity types at the authority boundary. R1 records the nightly liability in `fs-qty`, which remains present in its inspected source. (E029, `frankensim/crates/fs-qty/src/lib.rs:20`, mining §27.1.)

| Upstream ask | Content and earliest posture | In-repo fallback |
|---|---|---|
| FD-FSIM-RAIL-01 | **DESIGN** Data. Rail steels R1–R5 sent as individually admitted revisions. The early deliverable can be one passing row. R3 remains separately conditional. | Keep admitted sources and gated consumer fixtures in `packs/rail-v1`. |
| FD-FSIM-RAIL-02 | **DESIGN** Data. B1 stress-life detail pack with scoped geometry, stress ratio and threshold evidence, after its own rights and reference gate. | Keep the allowed bridge scenarios and fatigue consumer local. |
| FD-FSIM-RAIL-03 | **DESIGN** Interface data. I1 traction and I2 wear regime candidates, with explicit ordered surfaces, conditions and history. | Use local interface inputs and retain open consumer/reference status where needed. |
| FD-FSIM-RAIL-04 | **DESIGN** Oracles on existing leaves. Circular Hertz, Paris integral, prescribed sliding Archard, numerical beam/spring buckling and rainflow/Miner. | Run local known-answer checks and limit the claimed reference tier. |
| FD-FSIM-RAIL-05 | **DESIGN** Maturity and claims records for eligible fatigue and contact lanes. Propose a rail claims validator modeled on the kitchen registry. | Keep an in-repo claims registry and executable evidence checks. |
| FD-FSIM-RAIL-06 | **DESIGN** After Component freeze. Rolling contact creep law or bounded creepage rungs, reusable across systems. | `frr-wheelrail` owns offline creep generators. |
| FD-FSIM-RAIL-07 | **DESIGN** After freeze. Generic shakedown and RCF criteria, with admitted stress and interface states and an enumeration-ratchet check. | `frr-fatigue` keeps bounded indicators. |
| FD-FSIM-RAIL-08 | **DESIGN** After freeze. Beam on Winkler/Pasternak foundation as a distributed connection law, with a testable moving-load assembly. | `frr-track` uses reduced offline support response. |
| FD-FSIM-RAIL-09 | **DESIGN** After freeze. Stress-dependent resilient modulus and cumulative plastic strain. Add a rights-cleared soil or aggregate observation pack when the consumer works. | Use soil and drainage covariates and an empirical settlement card. |
| FD-FSIM-RAIL-10 | **DESIGN** Independent CWR snap-through oracle using a generic continuation owner after `GATE-FSIM-RECONV` for any linked integration. | Use the T-ASSET-5 reference and reduced-order tests offline. |
| FD-FSIM-RAIL-11 | **DESIGN** Low-priority upstream railroad unit parsing request, with unit tests and unambiguous units. | Use §32 normalization and provenance. |
| FD-FSIM-RAIL-12 | **DESIGN** Governed vocabulary and axes, such as rail-head depth. Treat cumulative gross tonnage as an exposure coordinate only where the property and use case require it. | Use existing lawful dimensions and record support gaps. |

**DESIGN** Upstream maintainers own landing and acceptance. The project prepares small data-only patches first and oracle patches on existing owners as supported. Later laws land as generic owners or connections with an assembly and independent oracle. Upstream schema and enumeration approvals are recorded explicitly. B6's anomaly about pre-freeze exceptions is open. The default in this plan waits for the Component freeze before proposing new law implementation upstream. (B6 AN-004, B8 §§1.6 and 5.)

**FACT** E021 was a dated dependency finding. The inspected `constellation.lock` names 0.5.0. The HEAD lock names 0.6.2 and the working lock also contains 0.7.0. `fs-exec` still has sibling path references and the upstream toolchain pin names `nightly-2026-07-06`. These facts come from source inspection, with committed and working locks distinguished. (`frankensim/constellation.lock:8`, `frankensim/Cargo.lock:117` at HEAD, `frankensim/Cargo.lock:169` in the working tree, `frankensim/crates/fs-exec/Cargo.toml:26`, `frankensim/rust-toolchain.toml:15`.)

**DESIGN** `GATE-FSIM-RECONV` requires the suite's exact compatible asupersync pin, a matching supported toolchain, a green build and focused oracle on the consumed feature closure, and one resolved asupersync package ID in the proposed combined consumer closure. Retain the dependency receipt from an isolated pinned build. A separate process running the pack compiler can keep its own pinned toolchain and dependency graph. It does not grant linked-use admission. Keep the broader `GATE-SUITE-ONEASUP` cross-reference in §34. (B6:561, E012, B8 §5, mining §27.1.)

### 19.8 Discriminating experiment and decision qualification

**DESIGN** The cheapest T-ASSET-6 experiment is one rights-checked candidate, one valid and one invalid query, one connected physical consumer and one sealed matched reference. The malformed manifest and disconnected-lookup mutations must fail. This can kill a representation or reveal a missing consumer before the larger pack queue is attempted. A second implementation of the same equation is a numerical oracle. Holding out an independent observation addresses material behavior. The campaign records which one it exercises. (C-B6-03.)

**DESIGN** Use T-ASSET-3 (was B6 T-003) for sign and rank (GATE-ASSET-3), T-ASSET-4 for scoped crack-growth life (GATE-ASSET-5, numeric part in GATE-MAT-3), and T-ASSET-5 for supported CWR comparison (GATE-ASSET-4); BD-0241 files the first and last from BD-0299's WP-53 runs (r5, CO4-I6-1). Label a model with the report's fitted inputs running against its own outputs as reproduced. An independent check must have distinct evidence for the intended output, with compatible applicability and rights. If support is inadequate, preserve the reproduction and narrow the claim.

**DESIGN (T-ASSET-4 life receipt, BD-0178; r6, R6 review C item 8).** Before scoring, register each source case with its detectable and critical crack endpoints, geometry, material and load history, cycles-to-MGT conversion, reference life, support and rights receipt. The first reproduction candidate is the nominal-contact 52.0 MGT result in ORD-88/13 Table 29, subject to reconstructing the stated inputs and to its rights receipt. Compare predicted and reference MGT under the same case, and label a run on the report's fitted inputs as reproduction. The §19.6 coupon-rate receipt and the closed-form Paris check remain separate numeric checks. A mutant that changes only the load-cycle-to-MGT mapping enough to exceed ±30% fails the life check even when both coupon checks pass. Why: T-ASSET-4 (B6 §8) asks for a detectable-to-critical life in MGT under a rail loading history, and a wrong cycles-to-MGT mapping passes both of BD-0178's earlier tests. **FACT** (Orringer, Tang, Gordon, Jeong, Morris and Perlman, *Crack Propagation Life of Detail Fractures in Rails*, DOT/FRA/ORD-88/13, October 1988; read 2026-11-28 from the UNT web-archive copy of the Volpe PDF, 199 pp., because rosap.ntl.bts.gov and the FRA copy returned HTTP 403 to a plain tool client and were not worked around): "safe crack growth life means the grosstonnage that would be required to cause a detail fracture to grow from a defined 'detectable' size to its critical size under nominal conditions", with the detectable size "taken to be 10 percent of the rail head area"; Table 29 (effect of wheel-rail center-of-contact location) gives 27.2 MGT outside, 52.0 MGT nominal and 90.0 MGT inside, and 52.0 MGT is the baseline life; §6: "The model has been calibrated to one field test data point". So the 52.0 MGT case is same-model reproduction evidence, never an independent comparison. [ORD-88/13 (UNT web archive)](https://webarchive.library.unt.edu/eot2008/20090510010542id_/http://www.volpe.dot.gov/sdd/docs/1988/crackpropagation.pdf) · [rosap record](https://rosap.ntl.bts.gov/view/dot/8796)

**HYPOTHESIS** A physics-informed policy yields lower out-of-regime decision cost than a competitive empirical policy under the same service, risk and legal requirements. A score improvement on a generator that uses the same equations and fitted parameters is insufficient evidence for that hypothesis. (T-ASSET-7 (was B6 T-007), C-B6-01.)

**DESIGN** Freeze the experiment manifest with Test Track and Yard Check before comparisons.

| Lane | Role in the evidence |
|---|---|
| B6 TF-A, physics-informed generator with noise | **DESIGN** In-family smoke and sensitivity. Detect implementation errors and report recovery on known assumptions. |
| B6 TF-B, empirical truth | **DESIGN** Negative control. Check whether the evaluation or controller spuriously rewards the physics link on a matched empirical plant. |
| B6 TF-C, literature-range challenger | **DESIGN** Test parameter sensitivity. Count for independent qualification only if the held-out mechanism, equations and fitted parameters are independent of the candidate. |
| Sealed independent mechanisms | **DESIGN** At least two genuinely distinct evaluative families for the out-of-regime target. For each claimed benefit include a family with no shared degradation equations or fitted parameters. Use independently implemented alternate intervention responses, including opposite signs for the wear and crack-growth interaction in the wear claim. |

**DESIGN** Freeze common observation clocks, data, fitting budgets, action space and policy compute budgets. Compare the strongest matched empirical baseline with the candidate, and carry fixed-cycle and regulatory-minimum foils. A Truth oracle is an evaluation ceiling. Share exogenous draws within each pair. Document the mechanism and parameter read sets before unsealing. A parameter sweep of the candidate alone counts as one model family.

**DESIGN** Register the scoring before seeing results (R1 review C item 13): the family weights, the comparator, the cost units, the matched eligible set, the denominator for the 5% target, and an absolute margin for a near-zero comparator cost. Use §28's paired confidence and stopping rules. Preserve family-level and opposite-sign results even if a pooled result passes. Keep eligibility failures and excess regime-specific regret in the admission decision. When the registered evidence cannot distinguish a pass from a failure, the tested link stays at its prior status under the existing §19.8 rule, and B8's demotion rule applies per link.

**DESIGN** In the sign-change test, hold the in-regime calibration and observed cost scale comparable. In one sealed world, removing surface material tends to remove active cracks. In an alternate world, changing friction and wear leaves cracks to grow or increases effective crack growth. Change the net intervention response without sharing the candidate's degradation equation. Compare both lubrication and grinding choices, selected inspection intervals, realized requirements and long-run paired outcomes. Use adhesion and congestion feedback where binding. (B6:757–776, C-B6-01.)

**TARGET** After M2, retain T-ASSET-7's threshold of at least 5% lower expected decision cost out of regime on the amended independent comparison across at least two eligible families, with comparable in-regime behavior and the same acceptance requirements. Report uncertainty, realized service and hazard, regret against the small oracle, worst alternate-mechanism regret and each sign case separately. Freeze scope, acceptance and measurement before scoring. `KILL-PHYS-GYM` fires for the tested link only on its §18.11 trigger, the BET-7 falsifier (its single registration; r5, CO4-I6-4 (a)). Missing this TARGET's other conditions (comparable in-regime behavior, the same acceptance requirements, the separate reports) fails the TARGET without firing the kill (r6, CO5-I6-3 (c), D10a §40.6 row 25; was "Failure of the independent battery triggers `KILL-PHYS-GYM` for the tested link", which read as a fourth trigger wording). Insufficient independent evidence holds the link at its current qualification and cannot establish the gain. A real-world policy claim requires its own independent measured evidence. (B8 §1.6, CF-05.)

**DESIGN (mechanism-discriminating study design, `StudyPlan`; first demonstration M4, gate M5; r7, DR OP-18).**
- **Purpose.** Choose the next evidence purchase by the decision it can change. Registered mechanisms can fit the current evidence equally well while ranking a consequential maintenance intervention differently. When they do, `StudyPlan` chooses among a laboratory study (specimen and material state, load ratio, stress or contact regime, acquisition resolution, repeats and observation operator), a field inspection, a conservative decision without new data and no further information. It picks the arm with the lowest expected decision regret net of study cost. It combines existing pieces into one designer: the §19.6 coupon checks, this section's sealed alternate mechanisms, GB-MAT-2's EVSI on feasible choices and §18.8's field arm. It adds no second qualification system. A chosen study's result enters through the §19.4 passport and this section's qualification like any other evidence.
- **Decision enabled.** Which experiment, inspection or conservative action to fund before committing to a maintenance program whose ranking depends on an unresolved mechanism. It also shows which physical mechanism matters to the railroad's cost.
- **Selection.** Train Order's EVSI on feasible choices (§24) evaluates each arm under the current posterior over the registered mechanisms.
  - Selection reads only `evidence_cut`.
  - The fit and evaluation read sets and the sealed outcomes are frozen and hashed before selection. The selection's committed key precedes every outcome key of a candidate arm.
  - The output names the expected discriminating observation (what each mechanism predicts the chosen study will show, with its noise) and the decision that would change. A generic uncertainty reduction is not an output.
  - A study that cannot separate the mechanisms beyond its observation noise has no discriminating value, and the designer then compares the conservative and no-information arms.
  - A real-world acquisition (a laboratory test or a field trial on real track) is only an authorized draft under the owner default (§18.1). The designer never takes a real action.
- **First demonstration (M4, synthetic; the review's first case).**
  - Setup. In two sealed worlds the wear/crack interaction has opposite signs in the intended friction-modifier regime (the sign-change test above). Both fit the current dry-regime wear and crack observations within the registered tolerance. Program A (friction management with a long grinding interval) is right in one world, program B (a short grinding interval) in the other, and each costs 100 regret units in the wrong world. A hedge program C costs 30 in either world.
  - Arms. With a 50/50 prior, acting now gives expected regret 30 (choose C). A twin-disc or rig test at the intended creepage and friction state reads the sign of net crack change with 90% accuracy and costs 10, for 10 + 10 = 20. The same-budget default, the next Paris coupon at the standard ratio, cannot discriminate because both worlds share the growth law, so it gives 30 + 10 = 40.
  - Required output. The designer must select the rig test and name the expected observation: net crack depth falls in one world and grows in the other. It must also name the decision that changes (A or B instead of C). Values are in synthetic units and were scratch-checked in r7.
  - The review's other two cases follow on the same contract: whether a new surface treatment changes initiation or propagation, and whether post-tamp restraint uncertainty outweighs another steel-property measurement (GB-MAT-2).
- **T-ASSET-9 (new r7), the discrimination battery.** Use at least two sealed families of alternative mechanisms with equal observational fit on the evidence cut but different intervention rankings, and no shared equations or fitted parameters with the designer's own models. Compare the designer's chosen study with the same-budget default experiment under §28's paired confidence and stopping rules. Score held-out decision regret net of study cost, never physics survival. A study that falsifies a physics link succeeds when it improves the decision. PO-MAT-9, GATE-MAT-5 and KILL-MAT-6 (§19.11) govern it.

```rust
// r7 (DR OP-18): mechanism-discriminating study design. Offline; never in the runtime path.
pub struct StudyPlan {
    pub id: StudyPlanId, pub decision: DecisionClassRef,
    pub mechanisms: Vec<MechanismHypothesisRef>,   // at least two registered alternatives, each with its fit receipt
    pub evidence_cut: ReadSetRef,                  // everything the selection may read
    pub frozen: FrozenStudyIdentities,
    pub arms: Vec<StudyArm>, pub budget: StudyBudget,
    pub selection: Option<StudySelection>,         // written before any outcome of a candidate arm is read
}
pub struct FrozenStudyIdentities { pub fit: ReadSetRef, pub evaluation: ReadSetRef, pub sealed: ContentHash }
pub enum StudyArm {
    Specimen(SpecimenDesign),                                          // coupon, twin-disc or rig test
    FieldInspection { method: InspectionMethod, scope: Vec<SpanRef>, work: WorkScopeRef },   // §18.8's field arm
    ConservativeDecision { action: ActionSpecRef },                    // act without new data
    NoFurtherInformation,
}
pub struct SpecimenDesign { pub material: MaterialStateRef, pub load_ratio_milli: Option<i32>, pub regime: StudyRegime,
                            pub acquisition: ObservationModelRef /* resolution and noise */, pub repeats: u16,
                            pub observation: ObservationOperatorRef }
pub enum StudyRegime { StressRange { delta_k: (i64, i64) }, Contact { p0_over_k_milli: u32, creepage_ppm: u32, friction: FrictionStateRef } }
pub struct StudySelection { pub arm: u16, pub value: EvsiReceiptRef /* §24, net of study cost */,
                            pub expected_observation: Vec<(MechanismHypothesisRef, ObservationPredictionRef)>,
                            pub decision_change: DecisionChangeRef, pub selected_at: EventKey }
pub struct StudyBudget { pub cost: StudyCostRef /* priced in §§22–24; Rail Mill states no money */, pub duration_ms: i64 }
```

### 19.9 Assumptions register

| ID | Assumption and test | What breaks if false |
|---|---|---|
| A-MAT-1 (from B6 A-001 and A-004) | **HYPOTHESIS** The declared geometry and homogeneous load approximations are adequate for the target screening case. Perturb shape, loads and spectrum against independent references. | Restrict to scale checks and refine the contact or load representation. |
| A-MAT-2 (from B6 A-002 and A-003) | **HYPOTHESIS** The linear support and thermal controls resolve the physics quantities needed for the selected case. Compare against matched nonlinear and observed cases. | Keep the controls as oracles, bound validity, and refuse unsupported field predictions. |
| A-MAT-3 (from B6 A-005) | **HYPOTHESIS** Offline grid support can preserve decision rankings within the runtime budget. Test near grid edges and intervention boundaries. | Split regimes, refine sensitive cells or use empirical fallbacks. |
| A-MAT-4 (amends B6 A-008) | **HYPOTHESIS** A minimal rail-specific subset with a real reference can be cleared for the intended release. Review the selected rows and their derived outputs. | Switch to a rights-cleared candidate or private work where allowed. Keep delivery incomplete when no candidate qualifies. |
| A-MAT-5 (from B6 A-007) | **HYPOTHESIS** The upstream Component menu and pack format remain usable on the timetable assumed by the collaboration lane. Recheck the pinned menu and tool contract before handoff. | Keep a pinned external validation path and local generators. Revisit contribution timing when evidence changes. |
| A-MAT-6 | **HYPOTHESIS** A matched independent specimen trace or compatible measurement is obtainable for the early candidate. Establish disjoint fit and evaluation read sets. | Report reproduction and move the delivery attempt to the alternate candidate. |
| A-MAT-7 (new r7; DR OP-18) | **HYPOTHESIS** Alternative mechanisms with equal observational fit and different intervention rankings can be authored and sealed without sharing the designer's equations or fitted parameters. Audit each T-ASSET-9 family's equations and read sets before unsealing (§19.8). | T-ASSET-9 cannot score the designer. `StudyPlan` stays a diagnostic and GATE-MAT-5 is filed as not run. |

### 19.10 Galaxy-brain cards

#### GB-MAT-1 — Find the wear rate at which a different intervention wins

**HYPOTHESIS** On a high-wear curve, friction management may extend rail life by changing wear regime. At lower wear, the governing mechanism can shift to surviving cracks and make grinding or inspection worth more. (Was B6 GB-B6-1.)

**DESIGN** A scoped Archard surface uses \(V=kFs/H\). Relate volume to cross-sectional area on a declared length and number of wheel passes. Compare candidate programs on relay timing, crack exposure, service and work cost. Treat intervention coverage, profile and fitted \(k\) as independent sensitivity inputs. Keep the supported gauge-face wear quantity distinct from surface crack depth.

**DESIGN** Cheapest test. Change the sign of the wear/crack interaction on the sealed curve battery and perturb modifier carry distance. A benefit restricted to the wear-only plant is a narrow explanation. It cannot support a general runtime advantage. This sealed pair is also the first `StudyPlan` demonstration (§19.8; r7, DR OP-18): before choosing a program, the designer prices a test that reads the sign of the interaction in the intended friction regime.

#### GB-MAT-2 — Buy a temperature measurement before buying a restriction program

**HYPOTHESIS** On a hot-day CWR case, a measurement of neutral temperature or post-tamp resistance can improve the decision more than refining nominal steel constants. (Was B6 GB-B6-2.)

**DESIGN** Compare a uniform heat slow-order draft with a margin-based alternative, an information purchase and a shifted tamping date. Simulate the measurement and its delay, the weather and track response, and the affected service. Use Train Order's expected value of sample information on feasible choices. No public segment-level control claim follows from the fixture.

**DESIGN** Cheapest test. Cross the local temperature and restraint uncertainty in a small paired replay. If the extra observations do not change feasible choices or reduce expected regret net of measurement cost, demote the sensing program.

**DESIGN (r7, DR OP-18).** This card is the third `StudyPlan` case (§19.8). The designer compares the neutral-temperature or post-tamp restraint measurement with the same-budget steel-property measurement (refined nominal constants), a conservative restriction program and no further information. It reports the observation that would separate the two explanations and the restriction or tamping decision that would change.

#### GB-MAT-3 — Make material sensitivity itself a receipt

**HYPOTHESIS** Material-substitution probes catch plausible but disconnected pack deliveries that numerical parity misses. Two packs can have compatible query syntax and produce identical output if the consumer accidentally uses a hard-coded value. (E030, C-B6-03.)

**DESIGN** Hold geometry and exposure fixed, vary one in-support measured or authored input, and predict the direction and magnitude bounds before running. Record the actual source row used by the consumer. Reject the probe as evidence of measured behavior when its input is an authored fixture.

**DESIGN** Cheapest test. Mutate the consumer to bypass its resolved rate or shear-strength input. The material-dependent receipt must reject that implementation while the numerical manufactured fixture still exercises the arithmetic.

### 19.11 Proof obligations, gates and kill criteria

| PO | Executable obligation and potency witness |
|---|---|
| PO-MAT-1 (extended by R3 review C item 13) | **DESIGN** Source, manifest, compiler and compiled bytes remain pinned, and the four stage receipts agree on one `PackDeliverySubject`: source envelope, compiled artifact, resolved rows, consumer and admitted domain (§19.4). Reject a mutated source literal under an old receipt, a substituted intact compiled artifact of the same source family, and a prior consumer's receipt. |
| PO-MAT-2 | **DESIGN** Query and consumer enforce domain, dimensions and specimen scope. A missing axis, dimension conflict, unlabeled minimum or unsupported extrapolated stress ratio must fail the relevant test. |
| PO-MAT-3 | **DESIGN** Rights status and read-set taint propagate to packs and surfaces. Reject a public export with a single private or uncleared contributing row. |
| PO-MAT-4 | **DESIGN** Evidence for an independent check has disjoint fitting support for the claimed outcome. Plant a reused fitted curve and a generic structural-steel proxy. Neither passes the rail-specific independent check. |
| PO-MAT-5 | **DESIGN** Query substitution changes outputs when the declared physical sensitivity requires it. A consumer that ignores the row receipt fails even if its manufactured result matches. |
| PO-MAT-6 (extended r1, r2, r4) | **DESIGN** A response surface carries validity holes, decomposed error and reproducible transforms. Test interpolation across a categorical or unsupported boundary. Each admission binds artifact, decision, consumer and fallback; off-node interior points and both sides of a regime face are checked against a pinned oracle, and an admissible error that changes feasibility or exceeds the regret tolerance refuses or refines the cell (§19.5). Potency extension (r2): plant an interior response excursion between all registered probes that crosses a hard threshold, and a joint uncertainty set that spans a hole while its nominal point is supported. A probe-only admission must fail both. A well-separated analytic control passes with a checked whole-cell bound. Record whether refusal, refinement or the fallback served the query. Runtime-card extension (r4): the §19.5 quantization-straddle and hole-touching-bin fixtures fail an offline-only certificate, a well-separated card passes through the actual `frr-degrade` reader, and a substituted card with an intact receipt for another digest fails before use. The harness keeps the offline witness and the §18 consumer read together. |
| PO-MAT-7 | **DESIGN** A target evidence upgrade cannot arise solely from numerical parity, canonical encoding or pack delivery. Mutate the claim to `Validated` after a same-model reproduction and reject the promotion. |
| PO-MAT-8 | **DESIGN** Early world build and replay pass with upstream tooling absent. A planted Cargo edge or runtime validator invocation breaks the independence witness. |
| PO-MAT-9 (new r7; DR OP-18) | **DESIGN** A `StudyPlan` selection reads only its evidence cut. Its fit and evaluation read sets are disjoint and frozen (hashed) before selection. The selection key precedes every outcome key of a candidate arm. A real-world arm is emitted only as an authorized draft. Green control: the §19.8 first demonstration selects the rig test (expected regret 20, against 30 for acting now and 40 for the same-budget default) and names the expected observation and the decision change. Mutants that must fail: `reads-evaluation` (the selection's read set intersects the evaluation set); `select-after-outcome` (the selection key follows an outcome key); `non-discriminating-evsi` (a study whose predicted observations overlap within noise is credited with discriminating value); and `real-acquisition-direct` (a real arm issued as an action rather than a draft). |

| Gate | Decision and fallback |
|---|---|
| GATE-MAT-1 (was B6 GATE-RAILV1-T1) | **DESIGN** Pass all four stages for each revision and use case before claiming it delivered or sending it in an admitted tranche. R1, R2, R4, R5 and B1 retain separate rows. R3 is included only on its own pass. Missing rows remain explicitly deferred. |
| GATE-MAT-2 | **TARGET** M1–M2 early substantive pack under B8 §4.5, with a real consumer and independent physical reference on documented support. Default operating milestones proceed independently. |
| GATE-MAT-3 (rescoped r5, CO4-I6-1) | **DESIGN** BD-0181 files the M2 numerical dispositions for the T-ASSET-4 life receipt (§19.8), B6's 1% Hertz and handbook rainflow controls (with mathematical and evidence claims distinguished), and §19.6 step 3's closed-form Paris target. The growth-life scope passes only on the life receipt required by `GATE-ASSET-5`. File an unsupported or failed growth-life scope explicitly and retain empirical priors there. The sign-and-rank and CWR comparisons are filed separately with `GATE-ASSET-3` and `GATE-ASSET-4` by BD-0241 (WP-53). Fail: ASSET gates cannot pass. (Held register text adopted r4, CO3-11. Was (r5): "T-ASSET-4's numeric and scope checks, which feed `GATE-ASSET-5`", with no life result (r6, R6 review C item 8). Was (r4): the row named all three T-ASSET comparison tests as feeding `GATE-ASSET-3…5`, two of which no bead in BD-0181's closure runs.) |
| GATE-MAT-4 | **DESIGN** The post-M2 sealed policy test satisfies the §19.8 threshold and alternate-mechanism checks before a physics advantage claim advances. |
| GATE-MAT-5 (new r7; DR OP-18) | **TARGET** M5. T-ASSET-9 (§19.8) passes and PO-MAT-9 is green. On at least two sealed families, the designer's chosen study lowers held-out decision regret net of study cost against the same-budget default experiment, with a paired lower confidence bound above zero under §28's rules. Each family's expected discriminating observation and decision change are reported. Fail or not run: `StudyPlan` stays a diagnostic with no decision-bearing selection, and Rail Mill keeps its pack queue order and GB-MAT-2's EVSI cards. A real acquisition draft may be proposed only after a pass. |
| GATE-FSIM-RECONV | **DESIGN** Condition: exact one-asupersync consumer closure, matching toolchain, green focused build and oracle receipts, before any Cargo dependency. Measurement: closure count [INT]. Pass: Cargo dependency allowed (lifts KILL-KERN-FSDEP). Fail: Lift, Pattern, Tool and Oracle postures only. Tool posture and upstream contributions are governed separately. **First evaluation, M0 week-4 spike (BD-0062):** same condition; expected result FAIL (two asupersync identities, E012), in which case KILL-KERN-FSDEP and KILL-MAT-2 stay in force. (Held register text for both rows adopted r4, CO3-11.) |

| Kill | Trigger and result |
|---|---|
| See KILL-PHYS-GYM in §18.11 (cross-reference only; not a registration) | **DESIGN** The trigger (the BET-7 falsifier), the result and the per-link consequence are stated in §18.11, which is the single registration (VALIDATION_round1 and VALIDATION_round2 multi-definition residual; round 1 repeated the full text here, and round 3 moves the ID out of this row's first cell so the register scan sees one definition). Rail Mill's part: the comparison is the independent qualification in §19.8, and a failed link keeps its physics in the explanation lane. |
| KILL-MAT-1 (was B6 KILL-GEOMAT-PACK) | **DESIGN** A proposed soil, ballast or subgrade pack has no applicable constitutive consumer. Keep the data lead and use eligible field covariates. |
| KILL-MAT-2 (was B6 KILL-UPSTREAM-CRITPATH) | **DESIGN** A proposed M0–M2 deliverable depends on upstream landing, the validator or a linked oracle. Restore the in-repo path and retain the dependency in its parallel engineering lane. |
| KILL-MAT-3 (was B6 KILL-MGT-IN-MATDB) | **DESIGN** A pack encodes population life, service-failure rate or maintenance policy as a material property. Move the model to a Tier C card and retain only admissible material or interface rows. |
| KILL-MAT-4 (was B6 KILL-RAILV1-LICENCE) | **DESIGN** A row asserts an ungranted redistribution right, or a rights-dependent result leaks from its lane. Hold the affected deliverable and produce a revised rights-cleared artifact before publication. |
| KILL-MAT-5 | **DESIGN** The proposed linked consumer fails reconvergence or adds a second asupersync package identity. Retain Lift, Pattern, Tool and Oracle postures as permitted and applicable. |
| KILL-MAT-6 (new r7; DR OP-18) | **DESIGN** Trigger: at M6, after GATE-MAT-5's registered battery and one registered re-attempt, the designer shows no held-out net regret gain over the same-budget default on any eligible family, or it gains only on families that share its own equations or fitted parameters. Result: remove `StudyPlan` from decision-bearing use. EVSI cards (GB-MAT-2), the §19.4 passport and the §19.8 qualification continue unchanged. |

### 19.12 OPEN items

| ID | Owner and decision rule | Default |
|---|---|---|
| OPEN-MAT-1 (was B6 OPEN-B6-01) | **OPEN** Platform owner. Recheck the Component contract and upstream accepted-work menu at the prospective handoff. Record a dated owner decision for any change of timing. | Data and existing-leaf oracles first. New implementation upstream after freeze. |
| OPEN-MAT-2 (was B6 OPEN-B6-02) | **OPEN** Rail Mill and Waybill. Acquire exact Paris, fracture and thermoelastic rows and confirm identity, use rights, support and independent comparisons. | Use declared priors or no-claim proxies, and leave each candidate at its evidenced status. |
| OPEN-MAT-3 (was B6 OPEN-B6-03) | **OPEN** Rail Mill and Yard Check. Locate a measured wear-rate source with supported curvature, friction state and load, and prove it was withheld from fitting. | Use research scenarios and empirical runtime wear cards. |
| OPEN-MAT-4 (was B6 OPEN-B6-04) | **OPEN** Rail Mill. Verify a public wheel-steel specimen or grade and applicable measurements against the intended consumer. | Use an explicit synthetic or proxy class. |
| OPEN-MAT-5 (was B6 OPEN-B6-10) | **OPEN** Owner and Waybill. Resolve if any AREMA/AAR corpus is available for sealed use and document the granted rights and intended outputs under OD-08. | No purchase and no public rows from the candidate corpus. |
| OPEN-MAT-6 (was B6 OPEN-B6-11) | **OPEN** Test Track and Yard Check. Freeze independent model forms, opposite-sign cases, budgets and read sets for the amended T-ASSET-7 battery. | In-family results support diagnosis only. |
| OPEN-MAT-7 (narrowed by R1 review C item 13 and R2 review C item 14) | **OPEN** Rail Mill and Waybill. The R4 source offers data on request (verified in round 2), and Table 3 identifies specimens 1 and 3 at \(R=0.1\) and 2 and 4 at \(R=0.5\). Resolve trace availability, same-ratio common support, specimen separation and rights under §19.6 step 2. Continue the compatible R1 reference audit, and run the pinned compiler and consumer in the admitted lane. | Use R4 as the first candidate, with R1 the alternate. Keep delivery statuses receipt-driven, and advance delivery only on the four scoped passport receipts (GATE-MAT-1). A reproduction receipt does not count as the independent check. |

<!-- DRAFTER NOTES
D6, 2026-11-27. The first line is the assigned heading. The source comment follows it so this Markdown can be inserted directly into Part III.
Round 1 (integrator I3, 2026-11-27): integrated planning/rounds/R1_review_C.md items 3 (§18.6 possession grant, PO-MOW-3), 10 (§18.4 passage deltas, §18.5 reducer steps 2, 3 and 5, PO-MOW-1) and 13 (§19.5 admission, §19.6 steps 2 and 4, §19.8 registration, PO-MAT-6, OPEN-MAT-7); MF-8 in §19.2; D10a §40.6 rows 5 (ID-40 wording), 25 (KILL-PHYS-GYM uses the BET-7 falsifier) and 29 (B6 tests re-keyed to T-ASSET-n); and the D10b H.2 note on the "agents prepare" owner-default label. Sources re-read: 49 CFR §213.237 (LII, https://www.law.cornell.edu/cfr/text/49/213.237; the eCFR link redirected); frankensim `crates/fs-geom/src/router.rs` (read-only). The Schotsman data-availability statement was not reachable (403) and is labelled HYPOTHESIS.
Round 2 (integrator I3, 2026-11-27): integrated planning/rounds/R2_review_C.md items 1 (`EventKey` now lives in frr-core::key, §18.4), 7 (§18.5 §213.237 FACT corrections, reducer steps 4 and 5, the §213.240 continuous-test branch, PO-MOW-1), 8 (§18.5 shared ledger with scoped Canadian and Mexican profiles, OPEN-MOW-3), 13 (§19.5 `InterpolationEvidence` and whole-cell admission, PO-MAT-6) and 14 (§19.6 step 2 Schotsman FACT, same-ratio holdout, OPEN-MAT-7). VALIDATION_round1 residual: KILL-PHYS-GYM's §19.11 row is now a cross-reference; the per-link consequence moved into the single §18.11 registration. No new IDs.
- Corrections of round 1: the two-consecutive-year §213.237 response is (d)(1), not (e); (e) is marking. The (a) relay exclusion applies to failures on rail later relayed, not to "rail replaced through relay" in general. (b) adds FRA's written determination and the owner's written notice to affected employees.
- Sources read in round 2: 49 CFR §213.237 and §213.240 (LII); TC Subpart F page (2022-2023; no effective date on the page; the 2023-05-31 date is the App. J registry entry); NOM-003-ARTF-2023 via SIDOF (the fetched text stopped before §4, so Table 9 and §4.2 stay HYPOTHESIS); the TU Delft author copy of Schotsman et al. (2025), extracted locally.
- Not adopted from review item 7: an annual §213.240 report, which was not verified in the text read; the draft says "any records or reports the pinned rule requires". (Superseded in round 3: (g) verified, below.)
Round 3 (integrator I3, 2026-11-28): integrated planning/rounds/R3_review_C.md items 7 (§18.5 Mexico: NOM-003-ARTF-2023 Table 9, §4 traversal, §4.1.1 and §4.2 now FACT from the full SIDOF text; OPEN-MOW-3), 8 (§18.5 §213.240(c) pre-test designation and (g) calendar-year report, continuous-test branch, PO-MOW-1), 9 (§18.4 persisted `LatentThreshold`, PO-ASSET-2), 10 (§18.6 work-attempt usage facts, PO-MOW-4, GATE-MOW-3) and 13 (§19.4 `PackDeliverySubject`, the catalog and `NormalizedPack::from_bytes_verified` FACT, PO-MAT-1). R2 carry-over CO-9: §213.240(g) verified in the official annual CFR (govinfo, 2025 and 2024 editions; eCFR redirected to an automated-access block and was not worked around), so D6 now agrees with D7 §26.9. VALIDATION_round2 residuals: the §19.11 KILL-PHYS-GYM cross-reference row no longer starts with the ID; GATE-MOW-3 and PO-MOW-4 use "reconcile" only for ledger bookkeeping (ID-40(b)), now stated in the rows. Sources read in round 3: govinfo CFR 49 §213.240 (2025, 2024) and §213.237 (2024); the SIDOF definitive NOM-003-ARTF-2023 HTML (extracted locally; §§1.2, 2.57, 4, 4.1.1, 4.2, 13.1); frankensim `xtask/src/matdb_pack/catalog.rs` and `crates/fs-matdb/src/pack.rs` (read-only, commit b21249bd88). New type names only (`LatentThreshold`, `PackDeliverySubject`); no new PO, GATE, KILL or OPEN IDs.
Round 4 (integrator I3, 2026-11-28): integrated planning/rounds/R4_review_C.md items 7 (§18.5 §213.237(f) FACT and joint-capability DESIGN; NOM-003 §4.3.6 turnout FACT, DESIGN and fixture; OPEN-MOW-3), 9 (§19.5 runtime-card binding and executable-representation enclosure; PO-MAT-6) and 11 (§18.7 quantity-only Paymaster row; PO-MOW-4 two-rate paragraph). CO3-op-5 and CO3-11 (3): FX-MOW-6 in §18.5 and GATE-MOW-1. CO3-11 (1): held register text adopted into GATE-MOW-1, GATE-MOW-3, GATE-ASSET-4, GATE-MAT-3 and both GATE-FSIM-RECONV rows. R3 fresh-eyes #1 and #7 (§18.6 program and work identities, `renewal_needs`, one `WindowValuation` owner, GATE-MOW-2 and PO-ASSET-9 tolerances, the MTB default), #9 (§19.6 superseded paragraph merged into a "was" note) and #10 (§19.6 evaluation points, comparison tolerance and closed-form Paris check). Sources: 49 CFR §213.237(f) (LII); the SIDOF NOM-003-ARTF-2023 text extracted in round 3 (§4.3.6). New type names only; no new PO, GATE, KILL or OPEN IDs. Log: planning/rounds/R4_integration_I3.md.
Round 5 (integrator I3, 2026-11-28): integrated planning/rounds/R5_review_C.md items 8 (§18.5 Canadian new-rail anchor at the qualifying inspection, §9 yard branches, §5.6 and §2.3; PO-MOW-1) and 12 (§19.6 step 3 interval-scored evaluation support and tolerance). R4 fresh-eyes §6 #10: the §19.6 "HYPOTHESIS below" pointer and BD-0178's own reproduction tolerance (TARGET). Carry-over: CO4-I1-1 (b) and CO5-I1-3 (b) (`AssetVersion`, `AssetVersionRef` in §18.3), CO5-I1-3 (a) (§18.1 cites D1 §0.4 item 2), CO4-I4-1 (a)–(d) (Paymaster row names the D5 §15.18 work `UsageEvent` variants; the `PropertyUnit` opening-register seed; `InterventionSource` citing `CapitalProjectRef` and consuming D7 §25.11's Out row; PO-ECON-13 in §18.6), CO4-I2-6 (b) (`gen:corridor-fallback/v1` in §18.8), CO4-I6-1 (T-ASSET-3 and T-ASSET-5 now name GATE-ASSET-3 and -4 under BD-0241; GATE-MAT-3 rescoped to the numeric checks BD-0181 files), CO4-I6-4 (a) (§19.8 KILL-PHYS-GYM pointer), and CO4-I6-3 (type lint 45 → 0 non-opaque: supporting declarations in §18.4, §18.5, §18.6 and §19.5; `DriverAxis.unit` and `MaterialRow.original_unit` become `ReportUnit`). Sources read in round 5: the TC Subpart F page (2026-11-28; "Date modified: 2025-10-06"), the Schotsman et al. author copy (Table 2 and the §2.2 method text). New type names only; no new PO, GATE, KILL or OPEN IDs. Log: planning/rounds/R5_integration_I3.md.
Round 6 (integrator I3, 2026-11-28): integrated planning/rounds/R6_review_C.md items 5 (§18.6 restriction projection by `SlowOrder` revision, movement selector and covered slices; the fixture lives in D5 §15.13), 6 (§18.5 `AnnualRateResult` on the designated track length, reducer step 4, the PO-MOW-1 25-mile control) and 8 (GATE-ASSET-5's life roster, the §19.8 T-ASSET-4 life receipt with the ORD-88/13 Table 29 52.0 MGT reproduction candidate, GATE-MAT-3's dispositions). Carry-over: CO5-I4-7 (d) (§18.5 cites D7 §26.9's Subpart F rows and `ca.subpart_f.category`) and CO5-I6-3 (c) (§19.8: only the §18.11 BET-7 trigger fires KILL-PHYS-GYM; D10a §40.6 row 25). Sources read in round 6: 49 CFR §213.237(a) (govinfo, 2025 annual edition); Orringer et al., DOT/FRA/ORD-88/13 (1988), §1 (definition), §5.3 (Table 29) and §6, from the UNT web-archive copy, because rosap.ntl.bts.gov and the FRA copy returned HTTP 403 to a plain tool client; no workaround and no spoofed headers. Round 6b (R6 fresh-eyes #3): OPEN-ASSET-1 and -2 name BD-0285 as the producer of the audit and the ledger, and GATE-ASSET-2 states its sensitivity pass rule with the candidate life curve named (BD-0102's default prior). No new PO, GATE, KILL or OPEN IDs. Log: planning/rounds/R6_integration_I3.md.
Round 7 (integrator I3, 2026-11-28): integrated the deep review (FRANKEN_RAILROADS_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md).
- OP-03: in §18.3, the 49 CFR §237.71(e)–(g) and UP allowable-gross-weight FACT, `StructureRating` as the rating input to D5 §16.6's `EquipmentRouteCompatibility`, and the 25 m span fixture. In §19.5, the `InfluenceCard` and `load_effect` reader.
- OP-06 and OP-07: in §18.4, `BrakeEquipmentCondition` and the DOT/FRA/ORD-24/18 FACT, read from a railwayage.com copy because railroads.dot.gov returned HTTP 403.
- OP-17: in §18.3, `CarConfigurationFact`, with conditioning kept apart from mechanical findings.
- OP-18: in §19.8, the `StudyPlan` designer and T-ASSET-9. §18.8 adds the field arm, GB-MAT-1 and -2 become designer cases, and §19.9 adds A-MAT-7.
- E04: the §18.6 `RenewalNeed` comment. No D6 text stated the Δhazard × consequence product.
- Sources read in round 7: eCFR 49 CFR §237.71 (current) and FR Doc. 2026-08254 on govinfo; the UP allowable-gross-weight page; DOT/FRA/ORD-24/18. No spoofed headers.
- New IDs: PO-ASSET-10, PO-MAT-9, GATE-MAT-5, KILL-MAT-6, T-ASSET-9 and A-MAT-7. Log: planning/rounds/R7_integration_I3.md.

Conflicts and resolutions
- B6 keys a maintenance segment by NARN arc and milepost, keys posting summaries by maintainer, and permits valuation through capacity duals. B8 CF-01, CF-06 and CF-08 supply the operative identity, Paymaster and paired-replay contracts.
- B6's general damage monotonicity, expected-hazard compliance shortcut, renewal inversion and T-ASSET-7 qualification are amended by C-B6-01 through C-B6-03. B6's "refuted" H-007 is OPEN under DR-6.
- B6 excludes signal assets from its investigation. The assigned taxonomy registers signals and PTC wayside with bounded evidence and explicit scenario defaults. It assigns the locomotive maintenance cycle to Section Gang and power assignment and energy to the service subsystems.
- B6 names data/matdb/rail-v1 internally, frr-asset, frr-units and a reader crate. The spine's packs/rail-v1, frr-assets and frr-core boundaries control. The inspected upstream catalog currently scans seed-v1, so the proposed validator workflow stages exact candidate bytes in an isolated checkout.
- R1/E026's partial-slip wording overstates the upstream physics. The inspected code is a Jenkins/Iwan return-mapping rung. The standalone upstream Walker stress-life resolver also has matdb and quantity dependencies. The lift proposal selects eligible law regions.
- T-ASSET-5 points to FD-FSIM-RAIL-05 for the spring oracle, whereas its upstream ask list places that test in -04. This draft uses -04 for the test and -05 for maturity. B6 T-001…008 were source-local IDs that collided with the Train Sheet T-001 benchmark. Round 1 re-keys them to T-ASSET-1…8 (D10a App B.5, ID-23; §40.6 #29), distinct from Train Sheet's T-KERN-1.
- B6's tranche gate omits R3 from a tranche whose proposed ask includes R3. Each candidate has its own gate. R4-first with R1 alternate is the drafting decision for the M1–M2 delivery slot, not a completed pack.

Unanchored or unverified
- Specific rail, wheel, wear, temperature, soil and regulated remedy parameter rows remain in the OPEN registers. No inferred timetable speed is offered as a certified track class.
- No pinned build, pack compilation, rights admission or independent consumer pass was executed in the read-only drafting session. The article is identified and inspected for method and reported results. Coupon-level holdout separability remains OPEN-MAT-7.
- Do not promote an upstream maturity count from the R1 snapshot or equate a schema inspection with build convergence. The source facts cited reflect the inspected checkout and dated source registers.

D10 registration
- PO-ASSET-1…10, PO-MOW-1…4, PO-MAT-1…9 (PO-ASSET-10 and PO-MAT-9 new in r7). Preserve inline crosswalks from B6 PO-DEG-1…8.
- GATE-ASSET-1…5, GATE-MOW-1…3, GATE-MAT-1…5 (GATE-MAT-5 new in r7), GATE-FSIM-RECONV. Cross-reference GATE-SUITE-ONEASUP in §34 and retain the inline B6 gate crosswalks.
- KILL-PHYS-GYM, KILL-ASSET-1, KILL-MOW-1, KILL-MAT-1…6 (KILL-MAT-6 new in r7). Register KILL-PHYS-GYM once with the C-B6-01 amendment.
- OPEN-ASSET-1…5, OPEN-MOW-1…3, OPEN-MAT-1…7. Preserve crosswalks from OPEN-B6-01…12.
- A-ASSET-1…5, A-MOW-1…4, A-MAT-1…7 (A-MAT-7 new in r7) and GB-MOW-1…3, GB-MAT-1…3. Preserve the inline B6 assumption and galaxy-brain anchors.
- T-ASSET-1…9 (T-ASSET-9, the `StudyPlan` discrimination battery, new in r7; §19.8).
- FD-FSIM-RAIL-01…12 in Appendix F. Use the spine's zero-padded sequence and the per-pack admission and Component-freeze rules above.
-->