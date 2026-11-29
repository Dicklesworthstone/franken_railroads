## 14. Test Track: sealed synthetic railroads

<!--
Drafter D4 · 2026-11-27
Sources read: _DRAFTER_BRIEF; PLAN_SPINE; B8; B4 in full; B3 truth, observation, and qualification contracts; B5 disclosure and private-information contracts; B6 truth families and physics tests; B7 C-B4-01…03, C-B6-01, and cross-file resolutions; R4 §3; R5; MOR_CASE including errata; FrankenMining §§20 and 33; 49 CFR §236.0 as linked in B7.
-->

### 14.1 Doctrine

- **DESIGN** · `frr-gen` builds railroads with known hidden state. Yard Check and Fieldbook use them to test recovery, interval calibration, and refusal. Roundhouse uses them to train policies and qualify frozen agents in blinded trials. Each use has its own manifest and evidence receipt.
- **DESIGN** · Anchor the inference battery in dated real-carrier NARN topology. Draw separately generated topology for blinded policy qualification. Hidden state and movements in both families are synthetic.
- **DESIGN** · Give every firm its own information set. Release filings and operating reports through registered observation operators on their declared clocks. Apply the same belief update path to those reports that real mode uses for admissible observations.
- **DESIGN** · Test misspecified models and structurally ambiguous cases in addition to well-specified recovery. Allow a calibrated wide interval or an explicit refusal to be the correct answer.
- **DESIGN** · Run a whole synthetic railroad company in M1. Requirements and simulated economics evaluate the trajectory. Claims about real carriers require independently scored evidence at the functional's support (§21 Yard Check).

### 14.2 Brenner verdicts

| Item | Final disposition | Consequence in Test Track | Anchor |
|---|---|---|---|
| B4 H-004 | **DESIGN** · Superseded by a level split | Run the gym on synthetic truth. Use known answers to audit public-data inference. Require separate real evidence for transfer. | B4:173–178, 222–229, 396–397; B8 §5 |
| B4 H-003 | **DESIGN** · Confirmed-provisional, amended | Include observationally equivalent worlds and score refusal separately from numerical recovery. | B8 §1.4; C-B4-01 |
| B4 H-007 | **DESIGN** · Active | Admit rules plus empirical observation errors as the Fieldbook baseline. Give the joint model a sealed challenger lane. | B8 §1.4 and DR-4; C-B4-03 |
| B3/B5 information contract | **DESIGN** · Confirmed-provisional | Seal truth and opponents' types. Release only the facts, reports and projections granted to the receiving principal. | B3:359–399, 513–535; B5:37–39, 654–674; B8 §§1.3, 1.5 |
| Topology | **DESIGN** · CF-04 adopted | A single generator owner admits two disjoint topology lineages, with separate keys, manifests and qualification eligibility. | B7 CF-04; B8 §2 |
| Degradation | **DESIGN** · Hybrid architecture confirmed-provisional | Preserve TF-A/B/C. Require an independently implemented, intervention-distinct reference family in the evidence for each claimed physics benefit. | B6:398–405, 716–722; C-B6-01; B8 §1.6 |
| Shortline-1 | **DESIGN** · M1 full-company trajectory | Put every desk on the same registry, including desks that start with scripted defaults. | B8 §4.1; B3:686–700 |
| Realism scope | **DESIGN** · CF-05 adopted | Receipt identifies estimand, support, vintage and role. Synthetic scores establish performance under the manifested families. | B8 §2; §7 Gauge |

### 14.3 World model and sealed-truth contract

**DESIGN** · A `WorldSpec` fixes a world-generation recipe. It names the topology input, regime cards, conditioning evidence cut,
truth and disclosure versions, epoch, horizon, and report operators. An opaque world address identifies a particular draw.
For discovery, a developer can use an inspectable recipe and seed. For confirmation, the evaluator owns the realized recipe,
private address material and answer key. The two lanes use the same typed inputs.

| Layer or domain | World contents | Admission check |
|---|---|---|
| Physical network (§12 Roadbed) | Dated nodes and links, subdivisions, terminal and yard limits, main tracks, sidings, turnouts, crossings, grade, authorized-speed profiles and control method. | Stable spans resolve. A source arc identifier remains a footprint. Track extents and thresholds are internally consistent under the declared regime. |
| Rights (§12 Roadbed) | Owners, maintainers, operators, interchanges, leases, trackage and haulage arrangements, and applicable concessions or assignments. | Each movement or service consumes an applicable right at the relevant time. Carrier identity, permission to operate, and realized use are distinct. |
| Service (§§15–17) | Operating calendar, train plan, blocking and transfers, timetables, consists, locomotive assignments, meets, yard service, local jobs and recoveries. | Every scheduled action has a legal interface. A scheduled connection can miss in the realized trajectory. |
| Traffic (§§16–17) | Loaded and empty car orders, train movements, shipment events, commodity groups, gross loads, routed distance, train types and actual operator shares. | Mass, movement, inventory and custody balance on their native supports (internal bookkeeping identities of the truth ledger; ID-40 case b). |
| Shippers and markets (§22 Tariff) | Served origins and destinations, eligible routes and modes, seasonal demand, service preferences, reservation prices, contract renewals and changes in volume. | Demand is drawn under a versioned recipe. Quoted service, accepted orders and delivered shipments are recorded as separate facts. |
| Assets and condition (§§18–19) | Track, turnouts, structures, rolling stock, age, initial condition, exposure, latent deterioration, inspections, interventions and realized restrictions. | Asset IDs and span versions resolve. Record exposure, latent state, and regulatory outcomes through their respective contracts. |
| Crews (§20 Extra Board) | Districts, pools, qualifications, roster, assignments, availability, relief and actual on-duty intervals. | Feasible duties obey the scenario's rule set. A legitimate outage or crew shortage remains an episode outcome. |
| Firms and finance (§§22–26) | Fleet or lease book, productive capacity, cash and obligations, costs, contracts, interline divisions, capacity plans and strategy family for scripted rivals. | Settle against the truth economic event stream (`TruthEconomicEvent`, D7 §23.4.1; r7, DR §9 item 2, was "the truth cash event stream"). Project management statements on their close clock. Use Paymaster for sampled accounting certification. |
| Reports and private types (§27 Roundhouse) | Contacts, report delays, errors, publication schedule, private parameters and use restrictions. | The report contract assigns each output an audience and clock. A report carries provenance and visible uncertainty. |

**DESIGN** · Traffic comes from manifests of actual synthetic trains, cars and movements. The scorer computes total trains,
gross mass, and distance by span, direction, operator, track and period from the relevant events. Train-type mix and gross tons
per train follow from the same events. Initialize feasible orders and consists, then allow stops, missed connections, cancellations,
empty returns and diversions to change what actually traverses each span.

**DESIGN** · Draw each firm's private types at reset from versioned distributions. A type can govern bilateral contract terms,
divisions, costs, demand elasticity or announced and unannounced capacity plans. A firm's actor can see an approved own-firm
projection or bilateral report when delivered. That access gives the actor no read capability on the underlying draw.
Use B5's restrictions on protected shipper data and interline uses in the report policy (§22 Tariff).

**DESIGN** · The trusted simulation kernel owns transition state. A privileged renderer can read the projection it needs
to construct a report. Only the scoring harness opens a sealed answer key for evaluation. Truth-dependent validation inside
the kernel follows CF-02. Actor-facing proposal validation uses delivered information and the applicable rules.

| Access class | Permitted data flow | Example |
|---|---|---|
| Public | Release through a versioned mirror or scenario brief at publication and delivery time. | Masked waybill rows, tariff text, a weekly terminal dwell observation. |
| Actor / firm-scoped | Deliver to the named principal and permitted desk. The belief twin consumes the delivered record. | Own orders, crew calls, car-location messages, and projected statements with close lag. |
| Bilateral | Deliver to the specified counterparties under the report's use restrictions. | A shipper's own rate or interline parties' own revenue division. |
| Regulator-scoped | Deliver the specified synthetic filing to a simulated regulator with the required capability. | Synthetic nonpublic waybill submissions used to exercise disclosure. |
| Critic-only | Give a privileged training critic only the explicit summaries admitted by the training contract. | A condition summary for a value function. |
| Trainer-only | Deliver the declared learning targets to an isolated learner. Actor replay runs with those channels absent. | Dense truth-value increments. |
| Evaluation-only | Open in the scorer or in explicitly privileged oracle and foil runs. | Realized car locations, latent defects, true firm costs, or seeds. |

**DESIGN** · Preserve all relevant clocks through projection. A count can describe an earlier observation interval,
appear in a later publication and reach an actor later still. Simulation tick stays integer milliseconds on the scenario epoch.
Belief forks may sample consequences from the actor's information set. They receive neither the realized truth state
nor a path to advance the sealed simulation on alternative actions.

**DESIGN** · Test the wall at the serializer, store, command registry, observations, reports, and scores.
Replay Twin A and Twin B with equal delivered records and a differing hidden fact. Compare the actor-visible bytes,
decision-point timing, masks, refusals, reward exposure and termination metadata through the first authorized disclosure.
Disable privileged channels during the inference or policy artifact's scoring run. A change in private runtime behavior may affect
later delivered outcomes, at the declared clock. This is the CF-02 contract, including B3 FX-08 and ARH-11…14.

**DESIGN** · Why. A field can be absent from a serialized observation while leaking through a refusal, a report timestamp,
or a counterfactual query. A capability boundary and a paired information-set test cover those paths. The same contract makes
it possible to test the value of a better report without granting the actor omniscience.

**DESIGN** · Rust sketches show the Test Track boundary. Imported IDs, clocks, report access labels and layer objects are owned
by the sections indicated in comments. The authority-side module keeps the constructors for sealed state and privileged handles.

```rust
pub struct WorldSpec {
    pub topology: TopologySpec,
    pub use_case: WorldUse,
    pub truth_family: TruthFamilyId,
    pub scenario_cards: ScenarioCardSetId,
    pub condition_on: EvidenceCutId, // §8 and §11, including roles and lanes
    pub jurisdictions: Vec<Jurisdiction>, // §26 and §32
    pub regimes: Vec<RegimeVersionId>, // §26
    pub epoch: ScenarioEpoch, // §32
    pub horizon_ms: i64,
    pub disclosure: DisclosureMirrorId,
}

pub enum TopologySpec {
    NarnInference {
        projection: ProjectionReceipt, // §12.5; immutable receipt. The frozen graph must verify against its merkle_root,
                                       // and every consumed admission resolves through it (was `snapshots: Vec<SnapshotId>`; r4)
        segmentation: SegmentationId, // §12
        footprint: FootprintId,
    },
    Generated {
        grammar: TopologyGrammarId,
        parameters: TopologyParameterCardId,
    },
}
// Admission binds the topology family and its transitive lineage to WorldUse.
// Synthetic hidden state does not change the lineage of a real-carrier footprint:
// a NarnInference world inherits real adjacency (§12 `topology_lineage`) even when every hidden fact is drawn.
// Resolve report, trait and RNG types from their owners. Train Sheet owns DrawKey (§15.10; ID-46).

pub enum WorldUse {
    Discovery,
    InferenceKnownAnswers,
    RoundhouseTraining,
    BlindedPolicyQualification,
}

// Objects behind Gauge's opaque scenario references (D2 §8.6 index; r4, I1 hand-off). Each `…Ref` is the content hash of
// the canonical bytes of one record below. ScenarioCardSetId is the content hash of a world's committed card set
// (world card, yard spec, physical cards, hazard-card commitment, FX path card; §14.4).
pub struct ScenarioSpec {                // ScenarioSpecRef: what a Gauge `KnowledgeState::ScenarioAxis` names
    pub world: WorldSpec,                // the specification, not a draw
    pub axes: Vec<ScenarioAxis>,         // §13.8 (Fieldbook): attribute, region, levels and the non-identification reason
}
// FX path card (DESIGN; r6b, R6 fresh-eyes #9). Every world card carries one, as a world parameter: a dated synthetic
// path for each currency pair the world's books need (USD–CAD for the M3 interline pair, USD–MXN for
// `gen:shortline-mx/v1`); a single-currency world's card has no series. Each rate is a D9 §32.3 `FxRate` with
// `rate_kind: FxRateKind::DailyReference`, one per world calendar day, under the series' registered `ConversionLawId`,
// and its `evidence` resolves to this card. Paymaster selects from it under D7 §23.6's rule. A real series (SRC-CA-023
// Bank of Canada, SRC-MX-012 Banxico FIX) is used only on real data, for remeasurement, and never inside a sealed world;
// a world day with no rate is refused as a missing rate (D7 §23.6).
pub struct FxPathCard { pub series: Vec<FxPathSeries> }
pub struct FxPathSeries { pub from: Currency, pub to: Currency, pub law: ConversionLawId, pub rates: Vec<FxRate> }
pub struct ScenarioObject {              // ScenarioObjectRef: an entity minted inside one world, scoped to that world
    pub world: WorldCommitment,          // the sealed world it belongs to; never resolvable outside the evaluator's scope
    pub kind: ScenarioObjectKind,        // defined below with the TruthWorld bundles (r5)
    pub key: EntityKey,                  // the stable entity key, `DrawKey.entity` (§15.10), minted under §14.4 "Seeds, sealing
                                         // and rotation" step 2; §15 scenario-local IDs (UnitId, SegId) bind to it
}
// Actor aliases of these objects are §27's `ActorObjectRef`; the alias-to-object map stays sealed (D2 §6 `SubjectRef`).
// Each generated railroad also gets one dated `CarrierBinding { railroad: RailroadId, party: PartyId, firm: FirmId, valid }`
// row in the scenario registry (D7 §22.3; CO3-op-4); a gym `CompanyId` resolves to those IDs only through it (D8 §27.8).

// WorldAddress identifies a draw for Test Track custody. Keyed simulation randomness uses the shared
// Train Sheet DrawKey contract, `DrawKey { world, stream, entity, ordinal }` in `frr-core::rng`
// (§15.10; spine §7.7; ID-46). Test Track defines no second draw-key type (was `DrawAddress`):
// it derives DrawKey.world from the opaque WorldAddress inside the evaluator.

pub struct TruthWorld {
    world: WorldAddress,
    topology: NetworkRealization, // §12 delivered topology and §13 infrastructure profiles, as sealed tables
    rights: RightsRealization, // §12
    operating: OperatingSetup, // input to §15
    traffic: TrafficScenario, // §16
    shippers: ShipperPopulation, // §22
    assets: AssetAndConditionState, // §18
    crews: CrewScenario, // §20
    firms: SealedFirmTypes, // §22
    initial_cash: InitialCashState, // §23
}
// TruthWorld bundles (defined r5, CO4-I6-3; r6, R6 review B item 1). DESIGN: WP-15 owns the versioned canonical input
// tables addressed below; each table carries its schema version and stable scenario keys. BD-0066 and BD-0082 write and
// seal them. The named engine owners decode the same tables into their runtime types at integration, beginning with
// BD-0111 for the mini. Test Track generation therefore needs only foundation and admitted Roadbed inputs (WP-03, WP-04,
// WP-08). Was: fields typed with the kernel's `NetState`/`CrewState` and Fieldbook's `InfraMember`, which WP-22 and WP-30
// build downstream of WP-15, so the sketch closed a cycle through Test Track. Hidden values stay in the trusted domain.
pub struct WorldAddress(ContentHash);    // evaluator-held draw address; DrawKey.world derives from it (§15.10)
pub struct WorldCommitment(Digest);      // the seal commitment ("Seeds, sealing and rotation", step 3)
pub struct NetworkRealization { pub graph: Digest, pub inherited: Option<ProjectionReceipt>, pub infra: Digest }
    // graph: the delivered topology. inherited: the pinned Roadbed input (§12.5) for `TopologySpec::NarnInference`.
    // infra: drawn track slots, sidings, grade, speed, class and control profiles on the sealed world's span keys (§13.8).
pub struct RightsRealization { pub rights: Vec<Right>, pub interchanges: Vec<Interchange>, pub crossings: Vec<BorderCrossing> }   // §12.5
pub struct OperatingSetup { pub resources: Digest, pub consists_and_schedule: Digest, pub epoch: ScenarioEpoch }
    // Resource rows bind scenario keys to spans, initial occupation and capacity. Consist and schedule rows bind train
    // and vehicle keys, initial placement, planned routes and initial event times (§15.5 decodes them; was `KernelInitialState`).
pub struct TrafficScenario { pub orders: Digest, pub demand_draw: Digest }   // §16.4 order rows and §22.7 DemandModel draw
pub struct ShipperPopulation { pub sites: Digest, pub private: Digest }   // §22.7 site and private-type rows; private facts sealed
pub struct AssetAndConditionState { pub assets: Digest, pub hidden_condition: Digest }   // §18.3 installation and initial
                                                                                          // condition rows; hidden: evaluation-only defects, RNT
pub struct CrewScenario { pub boards: Digest, pub employees: Digest }   // §20.3 board order, assignments, roles, availability and duty inputs
pub struct SealedFirmTypes(Digest);      // §22 firm types, committed evaluation-only
pub struct InitialCashState { pub opening_cash: Vec<(FirmId, Money)> }   // opening balances on §23.4's truth economic event stream (r7; was "truth cash stream"); Money: D9 §32
pub struct GenerationInputs { pub cut: EvidenceCutId, pub cards: ScenarioCardSetId, pub fitted: Option<Digest> }
pub struct WorldStreams { pub world: WorldAddress, pub streams: Vec<(u32 /* DrawKey.stream */, Digest)> }
pub enum WorldError { Unsatisfiable { constraint: String }, BudgetExhausted, IneligibleUse(WorldUse) }
pub enum ScenarioObjectKind { Unit, Segment, Car, Crew, Firm, Shipment, Facility }

pub struct SealedWorld {
    id: WorldCommitment,
    // An evaluator-owned reference. This type has no public truth accessor.
    handle: PrivateWorldRef,
}

pub trait TruthFamily {
    fn manifest(&self) -> &FamilyManifest;

    fn draw(
        &self,
        spec: &WorldSpec,
        input: &GenerationInputs,
        streams: &WorldStreams,
    ) -> Result<TruthWorld, WorldError>;
}

pub struct FamilyManifest {
    pub id: TruthFamilyId,
    pub implementation: Digest,
    pub equations: Digest,
    pub fitted_parameters: Option<Digest>,
    pub parameter_evidence: EvidenceCutId,
    pub eligible_uses: Vec<WorldUse>,
    pub independence_review: Option<IndependenceReviewId>,
    pub determinism: Determinism, // D9 §36.2 (r5; was the undefined `DeterminismClass`)
    pub hazard_card: Option<HazardCardCommitment>, // §14.4 hazard cards (r3); None for inference-only families
}

// Hazard cards (r3; I5 companion edit). The λ law and its v1 sources are §28.3's; §14 seals the values per family.
pub struct HazardCardCommitment(Digest); // in the seal commitment; the card itself stays evaluator-side
pub struct HazardCard {                  // access class `evaluation-only` (§27.7)
    family: TruthFamilyId,
    hyperprior: HazardHyperpriorId,      // public and registered; the realized draw is sealed
    sources: Vec<HazardSourceCard>,
    variants: Vec<HazardVariantCard>,    // ARH-09 (§28): derived, each with its own digest
}
pub struct HazardSourceCard {
    kind: HazardSourceKind,
    exposure: ExposureKindId,            // e_k: train-miles, switching moves, on-duty minutes, hazmat car-miles, crossing passages
    exposure_unit: ExposureUnit,         // D8 §28.3; r4
    // Request-specific exposure bounds are held by the comparison range receipt below, not by the family card (r5; R5
    // review B item 8; was `exposure_bound: ExposureBound`, which let a bound proved for one horizon be reused on another).
    lambda0: FixedPointRate,             // λ0_k per unit of exposure (r5; was `Rate`, which names only D8's spending-limit variant)
    theta: Vec<(CovariateId, Coef)>,     // θ_k on registered, standardized truth covariates φ_k
    bins: CovariateBinning,              // compiled covariate bins over φ_k (r4)
    q: Vec<(BinId, VariantId, FixedPointRate)>,   // nonnegative fixed-point intensity per bin and variant, scale and rounding
                                         // under §36; D8 §28.3's reducer computes I = Σ q · Δexposure (r4, I5 hand-off)
}
// Hazard support types (defined r5, CO4-I6-3).
pub enum HazardSourceKind { Derailment, ConflictExposure, FatigueError, CrossingExposure, HazmatReleaseGivenDerailment }
pub enum ExposureUnit { Duration { unit: String }, Distance { unit: String }, Occurrence { unit: String } }
pub struct Coef { milli: i64 }                       // a standardized-covariate coefficient in thousandths; sign-constrained per §14.4
pub struct CovariateBinning { edges: Vec<(CovariateId, Vec<i64>)>, scale: u32 }   // fixed-point bin edges per covariate
pub struct FixedPointRate { mantissa: u64, scale_pow10: u8 }   // q ≥ 0 by construction, rounding under §36
pub struct HazardVariantCard { variant: VariantId, base: HazardCardCommitment, rule: String /* "×0.5", "×2", latent */, digest: Digest }
pub struct ComparisonRangeReceipt {      // r5: bound to one scored comparison, committed by Arena before scoring (§28.3)
    card: HazardCardCommitment, task_and_world_card: Digest, scorer: Digest,
    window: (i64, i64),                  // the exact exposure window, ms from the scenario epoch, half-open
    variants: Vec<VariantId>, coverage_rule: Digest,
    exposure_bounds: Vec<(ExposureKindId, u64)>,   // per-source maximum, derived from frozen scenario limits covering both arms
    m_bound: (u128, u8),                 // M as a checked widened fixed-point value and scale
}

pub trait ObservationOperator {
    fn contract(&self) -> &DisclosureRule;

    fn render(
        &self,
        input: AuthorizedTruthProjection<'_>,
        window: &ReportWindow,
        streams: &WorldStreams,
    ) -> Result<RenderedBatch, RenderError>;
}

pub struct DisclosureMirror {
    id: DisclosureMirrorId,
    operators: Vec<Box<dyn ObservationOperator>>,
}

pub struct DisclosureRule {
    pub analogue_of: SourceId, // §11
    pub regime: RegimeVersionId, // §26
    pub source_instructions: SnapshotId,
    pub schema: SchemaVersionId,
    pub operator: OperatorVersionId,
    pub audience: AccessClass, // D8 §27.7 (r5; was the undefined `ReportAccess`)
    pub support: ReportSupport,
    pub reporting_period: ReportingPeriodRule,
    pub release_and_revision: ReleaseRuleId,
    pub aggregation: AggregationRuleId,
    pub sampling_and_masking: Option<DisclosureTransformId>,
}
// Renderer support types (defined r5, CO4-I6-3).
pub struct AuthorizedTruthProjection<'a> {   // r6, R6 review B item 1: was `{ world, scope }`, which could not tell paired arms apart
    world: &'a TruthWorld,
    scope: Digest,                // authorized fields under this operator's card
    arm: Digest,                  // evaluated arm identity
    committed_prefix: Digest,     // realized facts through the pinned report cut
    facts: &'a [Vec<u8>],         // ordered, scoped fact rows in the operator card's input schema
}
pub struct ReportWindow { start_ms: i64, end_ms: i64, release_cut_ms: i64 }   // half-open, scenario-epoch relative
pub struct RenderedBatch { rule: DisclosureRule, rows: Vec<Vec<u8> /* canonical rows in the source schema */>, digest: Digest }
pub enum RenderError { UnpinnedRule, UnverifiedSemantics { field: String }, OutOfScope, Budget }
pub enum ReportSupport { Point, Segment, County, State, System, SystemMonth, NamedTerminal }   // the source's own support
pub enum ReportingPeriodRule { Weekly { week_ends: u8 }, Monthly, Annual { fiscal_close: (u8, u8) }, Irregular }
```

**DESIGN** · `TruthWorld`, privileged projections and the seal handle stay in the trusted generation and evaluation domain.
Roundhouse and the inference candidate receive opaque scenario handles or observation bundles through their respective entry points.
`ObservationOperator` in this sketch is the forward renderer, owned here in §14. Yard Check's `ObservationModel` in §21 is the
inverse machinery: it evaluates what a candidate state would imply for the observations it actually received. The two stay
distinct dependencies (§35, §43.5).

**DESIGN** · Topology lineage and mechanism independence. A `NarnInference` world inherits real-carrier adjacency even
when all hidden state is synthetic; its receipt carries that lineage. In the inference battery, vary the truth mechanism
independently of topology, so a different generator cannot earn independence merely by using a different graph. The
generated transfer battery and CF-04's policy eligibility rules stay as stated in §14.1 and PO-GEN-2.

### 14.4 Generation and disclosure mechanics

#### Topology and state

**FACT** · NARN supplies geometry and references for links and nodes, subdivision information, owner/rights fields,
and main-track counts. Its published fields omit detailed signal and siding layouts and traffic density.
Track counts are sparsely populated off main lines in the R5 survey. (E080, E092; R5:46–67; B4:281.)

1. **DESIGN** · For inference, freeze the Roadbed receipt (`ProjectionReceipt`) and the graph bytes verified by it, the
   segmentation and footprint derivation, and the authorized knowledge and valid-time cuts. Resolve every consumed admission
   through that receipt. Sample dated footprints by regime, including shared routes, single-carrier crossing-rich main lines,
   short lines and sparse observations. Commit the inherited footprint root, the delivered topology root and their alignment
   separately in the evaluator's world manifest. A missed junction changes the delivered root and the alignment while
   preserving the inherited footprint. Later reinterpretations or attestations require a new world input commitment. The
   candidate gets its permitted view. (Was "freeze a NARN evidence cut … store both versions in the answer key", which let a
   re-attested graph pass under the old snapshots; r4.)
2. **DESIGN** · For qualification, generate a geographically fictitious graph from topology rules and aggregate parameters.
   Include branches, interchange and alternative paths where the task calls for them. Assign fictitious names, IDs,
   dates and firm types. Exclude exact real adjacency, coordinates, recognizable named schedules and real-company
   filing keys from the policy battery.
3. **DESIGN** · Build the Rights, Service, Traffic and Commercial layers over the physical graph. Check routability and
   authorized traversal before instantiation. Set scenario difficulty with independently replayable disruptions and demand draws.
   Hash rules for resampling an invalid build. Retain failed-generation counts and causes.
4. **DESIGN** · Run a train-level movement generator with routes, schedules and meets for inference truth (T-YC-5, was B4 T-005).
   Collect extensive quantities in integer state. A movement contributes its mass in kg times the traversed length in mm
   to an `i128` accumulator. Prorate traversed spans by geometry at support boundaries. Convert once at the report boundary
   to the declared unit and rounding. Preserve route-mile and track-mile denominators independently.
5. **DESIGN** · Instantiate a truth family with its own equations and parameters. Add report error, selection and publication
   through the mirror. Record which change affects physical truth, the observed topology, or the source rendering.
   Give the scorer the mapping between truth and reported identities. The candidate receives only the permitted join inputs.

**DESIGN** · Why. Keeping real topology in inference preserves difficulties from junctions, parallel routes, boundaries,
interchanges and uneven crossing coverage. A general-purpose policy could recognize a real railroad or recall its history
from pretraining. Separately generated topology removes that route to the answer. Altering a name on a real graph supplies
a useful perturbation test under §28 and carries the inference graph's original lineage.

**DESIGN** · Dependencies by purpose (r7, DR EX-02). The two topology families have different prerequisites, and each
dependency names its purpose: build, semantic contract, calibration, qualification, publication or operational release.
- The **generated family** (`TopologySpec::Generated`, step 2) depends on the pure network schema with its internal
  identity and invariants (D3 §12.5), the sealed store, the forward renderers' canonical row schemas (D3 §11.4
  "Schemas and adapters") and the topology grammar. It has no edge to a public-data adapter (BD-0032's parsers) or to
  Roadbed's claim ledger (BD-0036). The smallest generated company (`gen:shortline-mini/v1`, then `gen:shortline/v1`)
  must build and run from a clean checkout with every external adapter absent. It must produce a deterministic train
  movement, a rendered observation, an agent decision, a cash consequence and an independently checked result.
- The **Roadbed-derived family** (`TopologySpec::NarnInference`, step 1) keeps BD-0036, the source adapters and the
  source-parity receipts as build prerequisites.
- **Qualification edges stay.** A renderer's parser-parity case (PO-GEN-3: byte-identical real and synthetic payloads
  through the ordinary parser) is a qualification prerequisite of any receipt that names that operator, not a build
  prerequisite of the early loop. A public-network or cross-family claim still fails when its adapter, parity receipt or
  second family is missing. Earlier execution of one family never qualifies a two-family claim (TF-D, BET-7).
- The split is in §45 (CO7-I2-5, CO7-I6-1): BD-0328 is the generated-topology producer on BD-0327's pure
  `frr-net::schema` (BD-0329 proves PO-GEN-1 for that family and BD-0330 files its GATE-GEN-SEAL receipt); BD-0066 keeps
  the Roadbed-derived family (BD-0067, BD-0084); and BD-0082 depends on BD-0328 only. Fixture: the clean-checkout run above with the adapters removed passes, and a public-network
  claim attempted in that checkout is refused for its missing adapter receipt.

#### Forward observation operators

**DESIGN** · Bind each public analogue to dated filing instructions, a jurisdiction, reporting population, release clock,
support and known source quirks. Rule Book owns the applicable version and Waybill owns the source instruction snapshot.
Test Track implements the transformations in `frr-gen`. A rule with unverified eligibility, masking or dimensional semantics
can render a labelled discovery fixture. Qualification requires a pinned rule and an independent parity example.

| Operator | Forward transform and timing | Information discarded or distorted | Anchor |
|---|---|---|---|
| PUWS | Form waybill-equivalents from realized shipments, apply the pinned sampling strata and expansion-weight semantics, then apply the release version's geographic, commodity and revenue masking rules. Emit at its annual release cut. | Exact routes, shipper identities and private rate terms stay sealed. Sampling variation remains in the public record. | E088; R5:255–258; B4:777; B5:669–671 |
| R-1 700/702/710/750 | Project reporter-scope road and track mileage, mileage by state, equipment and freight fuel from the dated registries and ledgers for the filing year. Apply the individual schedule's attribution rules. | Passing tracks, crossovers and turnouts can occupy one aggregate line. An aggregate line supplies no located siding inventory. | E087; B4:278, 506–511; R5:162–169 |
| R-1 720/755 | Render 720 from the respondent's maintained-track population, carried category and prior-year density witness, on a track-mile basis (r4; was "720 track-mile bins" from current density alone). Render 755 independently from its own operating population, reporting units and by-type fields (locomotive, trailing, passenger, nonrevenue). Round by schedule after exact internal accumulation. PO-GEN-3 (r5) adds a host-maintained trackage-rights movement that changes 755 while leaving the enrolled 720 subtotal fixed, and a same-population unit swap that must fail. | Histogram equality leaves density placement unknown. Filing populations, category history and rounding differ across otherwise comparable series. **FACT (BNSF 2025 R-1, printed pp. 73, 75 and 80; arithmetic re-checked r5).** The four Schedule 720 class A–D products sum to 1,119,874.46 million gross ton-miles against 1,119,892.875 million on Schedule 755 line 104 (−0.0016%), a cross-schedule residual on unlike populations, not an identity. Multiplying the displayed 720 total row instead gives 1,465,062.78 million (+30.8%) and fails the fixture. | B4:278, 308–312, 660, 767–769; E087; BNSF 2025 R-1 (SRC-US-094), pp. 73, 75, 80 |
| EP 724 | Apply the pinned definitions for the reporter, week, yard and metric to realized car and train events. Pin reporter × metric × terminal or system × methodology vintage. **FACT (49 CFR §1250.2(a)(1)–(2), 2025 annual edition, read 2026-11-28).** Train speed is reported for the system and by train type, computed by dividing total train-miles by total hours operated on line-haul movements between terminals. Terminal dwell is a weekly average in hours, excluding cars on run-through trains, for the carrier's system and its 10 largest terminals in terms of railcars processed. **FACT (UP EP 724 methodology filed with STB, PDF text read 2026-11-28).** UP's dwell begins at train arrival, customer release or interchange receipt and ends at train departure, customer placement (actual or constructive) or interchange offering or delivery; it excludes run-through, stored, bad-ordered and maintenance-of-way cars. UP modified its arrival and departure definitions effective 2019-12-02, reflected in its files from the reporting week of 2019-12-11. **DESIGN (r3).** Render speed as eligible line-haul train-miles over eligible train-hours, by type and system. Render dwell from the reporter-vintage start and end events and exclusions, emitting the system series and the enrolled ten-largest-terminal series; the system statistic comes from its own eligible events, never from an average of terminal means. Pin each methodology vintage, including UP's 2019-12-11 change. Maintain sums and counts on eligible event support, covered days and revisions. Render named-terminal dwell, train speed by type and other admitted metrics under their own operator cards, with carrier-specific applicability, revisions and missing cells. Emit a partial week and its later complete restatement as distinct versions with their coverage (§11.5). | Dwell and speed aggregate many trajectories. The release provides neither individual car events nor a full yard census. Named-terminal reports cover a selected population. Missing and partial periods are kept with their revision history. A simulator's convenient yard-entry and departure events give a plausible result on a different denominator. | E086; B4:277, 353–355; R5:191–199; 49 CFR §1250.2(a)(1)–(2); UP methodology (STB) |
| Form 55 | Sum the applicable train-miles and other admitted fields for each Class I reporting system and month. Preserve an HQ-county label where the source schema uses it, as provenance only. Exercise separate definitions for freight movement, yard switching and other reported fields. Include a fixture whose export populates several county labels; the typed system × month support still refuses spatial use (§11.11 GB-SRC-2). | HQ county carries no movement geography. The temporal marginal has no segment or county allocation (MF-6). | E085 as corrected by ERR-2; CF-09; MF-6; B4:275, 288–292 |
| Tariffs and FCS | Project the public tariff and surcharge terms effective at the release cut. Where included, produce Freight Commodity Statistics at its registered carrier, period and commodity support. | Negotiated contracts, private divisions, firm costs and unpublished price sheets remain scoped. | B5:37–39, 478–489, 656–669; R5:260–265, 295 |
| Form 71 current and history | Sample at crossings. Render the reported count year (Item II.2, "collected or last verified"), the highest timetable speed across applicable movements (II.3.A), the separate typical speed range (II.3.B), track and signal fields with the reported support. Exercise fresh reporting, independent verification without a changed count, copied stale batches and administrative restamps; emit history and revision-only updates as distinct events. Render a no-train-traffic zero and an admissible 1 mph report as valid values. Render Item II.6 (train-control equipment) and Item II.5 (crossing-warning activation) as separate fields, and draw `tracksignaled` responses from overlapping causes (PTC-only territory, a continuation approval with a truthful "Yes", speed semantics, filing error) so the §13.4 response likelihood is tested on a known answer (r2). Render separate-track reporters under one crossing ID, a combined record that pools their train counts with primary-reporter data in other fields, a shared-track reporter covering several operators, and Item II.1.E weekly counts (including seasonal support) with empty daily fields (§11.4 step 4; r3). Render a staggered correction: a component report revised (7 → 9) while the combined row keeps its earlier sum (r4). Render the movement population (r5; D3 §11.4): through day and night, switching, urban transit, weekly and passenger fields from the realized movements under the July 2016 instructions, including the mixed crossing (8 + 4 through, 3 switching, 1 transit, 3 passenger of which 2 through) where a freight-only shortcut changes the likelihood although report key, track and vintage are all correct. | Preserve value-change and verification history separately. Report age, copied counts, speed semantics, missing values, reporting support and field errors bound what a row says about the crossing and transfers to adjacent segments. | E082; FRA Form 71 instructions, Part II (§13.3; SRC-US-024); B4:270–274, 320–338, 773 |
| Form 54 | Draw incident locations with a declared exposure- and hazard-dependent selection process. Render noisy point density and attributes using the reporter's track or route convention. For a joint-operation incident, emit one report from each railroad that 49 CFR §225.23(c) obliges to file, with distinct report identifiers and the declared cross-references, so §21.4's physical-incident grouping is tested on a known answer (r3). | Selection depends on incidents. A sample represents its realized support and sampling regime. Several reports can describe one incident. | B4:276, 314–318, 612–619, 772; 49 CFR §225.23(c) |
| NEI county analogue | Use an earlier activity vintage. Apportion Class I link exposure evenly among eligible Class I carriers, allocate each carrier's inventory-year gallons by normalized allocated exposure, clip to counties, sum and apply the documented emissions factor. For Class II/III, allocate by length. | Actual operator shares are absent from the even-split operation. Length allocation carries no short-line density. The county result measures allocated fuel under the inventory procedure. | B4:294–305; C-B4-02 |
| DEM and lidar analogue (r7, DR OP-01) | From the world's rail-elevation truth (the profile card's `RailProfile`) and a declared terrain surface, render a bare-earth terrain DEM the way the USGS specification builds one: bridge decks removed and the terrain interpolated beneath, ambiguous structures kept as culverts, tunnels absent, plus classified lidar points with a declared vertical datum, resolution and error. | Rail elevation on structures is absent from the terrain product. Datum, alignment and smoothing error stay observation effects, so D3 PO-INF-13's reconstruction runs on a known answer. | D3 §12.7 FACT; SRC-US-019 |
| OSM and image-audit analogues | Thin synthetic rail features by region and feature type with declared omissions, positional error and false positives. Generate the evaluator's independent image-style audit labels with a declared visibility rule. | Missing features and correlated detection are observation effects. Any actual OSM read contributes its licence lineage. | B4:882–891, 959–969; B8 CF-04 |
| State DOT GIS and labelled-region analogue (r3) | For a seeded subset of counties, render a state-DOT-style layer with track class and control method per segment at its own vintage, with declared omissions and label error, plus the labels that make a territory OSM-complete (§13.6). | The labels cover only the seeded counties, at their vintage. Learners that train on them inherit the layer's lane and error. | §13.6; B4:959–969 |
| Additional independent anchors | In applicable world cards render dated base-period corridor counts, interval-coded tiers, Canadian crossing/aggregate reports or Mexican operator and O-D aggregates at their own supports. | Carry the reference date, definitions and match ambiguity into each score. | E089–E095; B4:774–781; R5 §§2, 5, 9 |

**FACT (BNSF 2025 R-1, Schedule 720 general instructions, printed p. 73, PDF read 2026-11-28).** The schedule includes all class 1–4 track from Schedule 700 that the respondent maintains (class 5 is assumed maintained by others). Categories A–D are freight-density bins (≥ 20, 5–20, 1–5 and < 1 million gross ton-miles per track-mile per year), E is way and yard switching track, and F is track with any passenger service, counted within A–E unless dedicated entirely to passenger service. If a line segment maintains, for two consecutive years, a density that would place it in another category, it is reclassified as of the beginning of the second year. Passenger-service density is excluded from the category determination. Average density uses track-miles, not route-miles.

**DESIGN (r4).** Pin the instructions per respondent-year. Carry segment category, qualifying density history, maintenance scope and missing-history disposition through the filing projection and the §21 likelihood. Unknown category history is a profiled alternative or an unsupported field, with its disposition in the receipt. Under PO-GEN-3, compare a segment with one year above a bin boundary to a segment at the same current freight density with two consecutive qualifying years; only the latter changes bins in the test. A passenger-density addition and an otherwise identical track outside the respondent's maintenance scope do not change the freight-density category totals.

**DESIGN** · PUWS means Public Use Waybill Sample. A simulated regulator's full input can be generated inside the sealed world.
The real pipeline consumes only admitted public files. Masked revenue remains masked even if a simulated shipment later
becomes available through a private actor report. Where the mirror emits a synthetic source with a real schema, it carries
synthetic provenance outside the payload in the authenticated Waybill admission envelope (`AdmissionReceipt.origin =
Synthetic(SyntheticOrigin)`, §11.3). The importer's scoped capability binds the isolated world, renderer version and run
namespace to the interpretation. Origin and eligibility are resolved before cached data is served to any evidence cut.
The ordinary parser remains unchanged. The real-default source head, real Calibrate and Validate cuts, and real Monitor outcome
resolution reject synthetic-origin admissions, including a fixture whose canonical table digest matches a real capture
(Gauge NL-9: synthetic origin is absorbing). (Was: "carries synthetic provenance outside the payload so the ordinary parser
can run unchanged and admission still rejects a real-data claim"; r2.)

**DESIGN** · Test the mirror through Waybill's normal source parsers and canonical schemas. For each operator keep a small,
hand-computed fixture for inclusion, support, rounding, revisions and privacy. Cite the source instructions and a public
parity case in the operator card. Audit masks jointly across releases and views, including joins to dated public tariffs or stable IDs.
Carry `Open`, `ShareAlike` and `Private` scopes and attribution by read-set. Apply ODbL review to the actual artifact
and its dependencies (B8 CF-04; §11 Waybill). Waybill admits the open inference battery without OSM.

**DESIGN** · Render at report cadence (`KILL-GEN-2`, ID-26). Maintain only the operator's required aggregates over committed
events. Materialize policy-dependent reports at their report cuts for each arm, from that arm's committed event prefix,
with publication and delivery applied afterwards. Each operator card pins its input fact schema and prefix coverage rule.
For inference, Test Track's movement generator and BD-0083's hand-scored traces supply those facts. For integrated
episodes, the trusted composition projects committed §15 and §17 events into the same schema, binding arm and cut before
rendering (r6). Register any exogenous precomputed reports against their evidence cut.
Charge incremental accumulators and report materialization to the same episode profile. Test batch versus incremental
parity against a simple batch renderer, including late corrections, cancellation and snapshot restart. A mutation that
renders from a future event or reuses another arm's prefix must fail. This keeps scope, revision and access semantics
while removing duplicated per-step work, and it explains a report that differs across paired arms.

**DESIGN** · Why. Clean, immediate aggregates would teach the wrong inference and policy problems. The mirror makes information
loss, timing and publication scope testable. A same-code inversion of a clean forward model remains a useful control.
Recovering truth under that control alone earns a known-answer result for the control family.

**DESIGN** · Joint-information check (BET-6; r2). For each decision-facing mirror product, register a joint check
over the report and the outcome or next report that the decision uses. Pin the join keys, support, clocks, missingness,
cluster and statistic. Start with a known-answer terminal fixture in which a high-dwell report predicts a missed connection.
Permute the outcome across enrolled cases to reverse the association while preserving both marginals, eligibility and
release timing. The joint diagnostic must flag the mutation. Run the registered recovery choice on both versions and
record whether the decision changes. If no independent real joint reference exists, report this as model-conditional
evidence and keep the transfer claim unresolved.

**DESIGN** · Why. A mirror can pass every one-at-a-time marginal check while sending the wrong signal to a policy: the
marginals of dwell and missed connections can be identical across two worlds in which the same high dwell report means
opposite things. Round 1 put the joint-information falsifier in BET-6 (§2); this check implements it at its owning kill
(`KILL-GEN-1`) and needs no new data source.

#### Truth families and misspecification

| Family | Construction | Evidentiary job |
|---|---|---|
| TF-A | **DESIGN** · Physics-informed asset truth with model-form noise, coupled to the traffic and maintenance realizations. | Check response and recovery near the candidate's intended domain. |
| TF-B | **DESIGN** · Empirical-only truth. Include a matched empirical case where a policy with extra physics inputs has no structural advantage. | Check decision cost and specificity. Mark the matched case as a negative control. |
| TF-C | **DESIGN** · Literature-range stress family, with B6's draws extending up to the stated 1.5× range stress where meaningful and within scenario admissibility. | Check parameter stress. Report mechanism overlap and parameter extrapolation on the manifest. |
| TF-D | **DESIGN** · Class of independently reviewed reference mechanisms (was "Independent reference", one implementation; r2). Each enrolled family has its own manifest and evaluator-side implementation with independent equations, scored-mechanism code and fitted parameters relative to the candidate. Include alternate traffic/observation and degradation mechanisms where the claim depends on them. | Enroll at least two distinct eligible reference mechanisms for BET-7. An A/B/C family can count if it satisfies the same independence test. Publish results, regret and rank reversals by family and regime. |
| TF-E (new r7, DR A-06) | **DESIGN** · Adversarially discovered mechanisms: a constrained adversary proposes a credible mechanism outside the candidate's favoured approximation, an independent validator admits it, and the candidate is scored only on fresh held-out admitted mechanisms ("Adversarial mechanism discovery" below). | Find which missing mechanism matters to a decision, rather than perturbing known knobs. An admitted TF-E mechanism counts toward BET-7 only if it also passes TF-D's independence test. |

**FACT** · B6 defines TF-A…C and calls for robustness across at least two families. B7 found that a pass on A and C could
still reward matching the candidate's equations. B8 requires independent truth for each claimed physics benefit. (B6:716–722,
748–749; C-B6-01; B8 §1.6.)

**DESIGN** · For TF-D, share the units, legal constraints, output schema and fixture interface. Freeze each family implementation
and parameter read-set before scoring the candidate. The independent reviewer records which mechanisms are varied,
which observed quantities they can reproduce, and whether the action-response signs differ. For wear and rolling-contact fatigue,
include cases where the interaction with crack growth changes sign. Track cumulative exposure separately from active crack depth.
Cumulative traffic exposure is monotone between state anchors. Active crack depth may fall when material is worn away.
Use §18's distinct regulatory state for realized inspection obligations.

**DESIGN** · Compare the physics policy to an empirical policy at matched observation, fitting and decision-compute budgets.
Allow the exact oracle to use truth only in its own scorer lane. Report costs and requirements for each family, plus regret
on plausible alternate mechanisms. Before scoring, commit the candidate-to-reference dependency review for each counted
family, including equations, transition implementation, parameter data lineage and an intervention-response fixture.
Collapse aliases, parameter variants and reseeded copies of one mechanism to one family for BET-7. Enroll the signed
wear/crack interaction contrast where relevant. Apply the §18.11 cost criterion (`KILL-PHYS-GYM`, §18 Section Gang)
across the admitted families. Any advantage that depends on a family choice is model-conditional. (Was: "The independent
family must be present in the improvement evidence required by `KILL-PHYS-GYM`"; one family could not adjudicate a
falsifier that needs ≥ 2 families; r2.)

| Mandatory perturbation | Change inserted by evaluator | Response probed |
|---|---|---|
| Wrong gross weight prior | Shift or change the unobserved mix of train types and gross weights against the candidate's assumed scale. | Count-to-MGT error, interval coverage and rank skew. |
| Missing junction | Delete a flow-changing junction from the observed graph, retain it in truth. | Residual localization and unresolved support or topology refusal. |
| Stale crossing batch | Copy an older crossing-count vector across a subdivision with changed traffic. Restamp it as a newer revision. | Freshness from history, dependence within the batch and blinded detection. |
| NEI activity-vintage shift | Apply the B4 illustrative stress of +15% on 10% of counties in the vintage mismatch case. | Conflicting vintage and county-to-segment transfer failure. |
| Density-dependent OSM detection | Change detection with density in a renderer that reports only the usual public features. | Siding count and geometry intervals, detection sensitivity and refusal. |
| Form 54 convention flip | Switch one reporter between route and track density while preserving the reporting schema. | Unit/convention diagnostics and coverage by reporter and sampling process. |

**DESIGN** · Run the B4 five-variant potency battery (B4:969, 1202) with the stale-batch control also mandatory
(C-B4-03). The five B4 variants are the table rows other than the stale batch: (1) wrong gross-weight prior (B4's "wrong W
prior"), (2) missing junction, (3) NEI activity-vintage shift (+15% on 10% of counties), (4) density-dependent OSM detection
and (5) Form 54 convention flip for one railroad. The stale crossing batch is the sixth, separately mandatory control, so
"≥ 4 of 5 variants" in GATE-YC-SYN-01 and GATE-INF-SYN counts only (1)–(5) (inlined r3 so no reader needs B4). Preserve a well-specified control with known nuisance parameters and paired draws. Score detectable errors as errors.
For a deliberately observationally equivalent perturbation, the expected output is an ambiguity witness or an identified aggregate.
Pre-register those response classes. Correctly refusing the hidden coordinate is a success even when an aggregate coverage
score would stay unchanged.

#### Adversarial mechanism discovery (TF-E; r7, DR A-06)

**DESIGN** · Purpose. TF-A…D and the mandatory perturbations vary mechanisms and knobs that the evaluator already chose.
TF-E gives an independent adversary the job of finding a credible mechanism that the candidate's favoured approximation
omits and that changes a decision. Examples: correlated crew absence, a hidden change in yard accessibility, endogenous
customer switching, sensor missingness tied to congestion, or a new response to an operating policy. The adversary cannot
win with impossible physics, because a separate validator admits only proposals that satisfy registered constraints.
- **Decision it enables.** Whether a policy's qualification survives credible missing mechanisms, and which mechanism a
  railroad should buy evidence about (§24 EVSI), model, or hedge. A robust result says "no admitted mechanism within this
  budget reversed the decision"; a reversal returns the mechanism, the paired worlds and the decision difference.
- **Types.**

```rust
pub struct MechanismProposal {           // produced by the adversary; never seen by the candidate before scoring
    base_family: TruthFamilyId,          // the admitted family the proposal modifies
    mechanism: Digest,                   // evaluator-side code and equations of the added or replaced mechanism
    parameters: Digest,                  // its parameter card and their evidence or declared synthetic basis
    rationale: String,                   // the operational or scientific basis the reviewer reads
    target: DecisionComparisonId,        // the registered decision comparison the adversary tries to reverse (§24)
}
pub struct MechanismAdmission {          // produced by the independent validator
    proposal: Digest,
    checks: Vec<(AdmissionCheck, bool)>,
    family: Option<TruthFamilyId>,       // Some: admitted as a TF-E family with its own FamilyManifest and hazard card
    reviewer: IndependenceReviewId,
}
pub enum AdmissionCheck {
    MassAndCustodyConservation,          // §14.3 truth-ledger identities: no car, mass, money or custody is created or
                                         // destroyed (D8 §28.8's conservation list)
    LegalFeasibility,                    // pinned §26 regimes; actions stay legal under the world's rules
    ObservationalConsistency,            // the mirror's registered marginals and joint checks stay in their envelopes (KILL-GEN-1)
    DeliveredEvidenceImmutable,          // no change to any record already delivered to an actor or candidate
    Plausibility,                        // the rationale cites an admitted source or a registered declared-synthetic basis
}
pub struct AdversaryBudget { proposals: u32, worlds_per_proposal: u32, compute: Digest }
pub struct HeldOutMechanismSet { admitted: Vec<TruthFamilyId>, commitment: WorldCommitment }   // sealed before candidate intake;
    // D8 §28.8 `ExecutionManifest.held_out` carries this commitment's digest, the handle Arena checks; a discovery-seen
    // mechanism or its descendant is refused in confirmation there (RC-852, PO-ARENA-13; CO7-I5-7 (a))
```

- **Mechanics.** (1) The adversary works on discovery worlds only, with its own budget and no access to sealed addresses.
  (2) The validator, independent of both the adversary and the candidate's authors, runs every `AdmissionCheck`; one
  failure refuses the proposal, and the refusal and its reason are kept. (3) Admitted mechanisms are frozen into TF-E
  family versions and committed in a `HeldOutMechanismSet` before candidate intake. (4) A candidate is confirmed only on
  admitted mechanisms that never appeared in its discovery: none it was tuned against, none an adversary proposed while
  interacting with it, and no lineage descendant of either (D8 §28.8, RC-852, PO-ARENA-13). Fresh sealed addresses of
  those families are drawn under §28's qualification rotation (I5), so adaptation never turns the qualification set into
  training data. A TF-E family whose mechanism has been disclosed to, or used in, candidate development is retired into
  discovery, and the next scored rotation uses unseen lineage and fresh clusters ("Seeds, sealing and rotation", step 5).
  (5) The adversary's search effort, refused proposals and found reversals are reported beside the score, so a null
  result is scoped to the budget. A reversal found against a candidate is a discovery finding, with its paired worlds and
  decision difference; it is not that candidate's confirmation score.
- **Milestone.** M5, with a discovery rehearsal at M4 (BD-0384). Prerequisites: GATE-GEN-SEAL for the generated family
  (BD-0330), the Shortline-1 trajectory (GATE-GEN-SHORTLINE) and §28's confirmation wall and fresh-rotation ledger
  (BD-0226). The validator's independence review reuses GATE-GEN-INDEPENDENT's TF-D protocol by citation; it does not
  wait on that gate, whose bead (BD-0241) is an optional Rail Mill terminal (r7, CO7-I6-1; was "Prerequisites:
  GATE-GEN-INDEPENDENT's mechanism roster and independence review (TF-D), …"). The harness is BD-0399 and the gate bead
  BD-0401 (WP-67). TF-E is not on the M0–M1 path.
- **First demonstration.** On `gen:shortline/v1`, an operating policy performs well across TF-A…C parameter changes. The
  adversary proposes that missed service causes future demand bunching: a shipper whose car is not spotted on time shifts
  its next orders into one later window. The validator admits it (mass, money, custody and legality hold; the mirror's
  weekly marginals stay in band). On discovery worlds the policy fails under that mechanism while a policy with slack in
  its local schedule does not, which is the reported reversal. The slack policy, tuned on the found mechanism, is then
  confirmed on fresh addresses of a different held-out mechanism. Two planted proposals must be refused: one that creates cars to meet the bunched demand
  (`MassAndCustodyConservation`), and one that edits a dwell report already delivered (`DeliveredEvidenceImmutable`).
- **Gates and kills.** PO-GEN-7 (validator potency), GATE-GEN-ADVERSARY and KILL-GEN-3 (§14.9); OPEN-GEN-5 (§14.10).

#### Seeds, sealing and rotation

1. **DESIGN** · Assign a world address from a versioned family, topology lane and draw context. Canonicalize the address
   records. Use Philox indexed by `(world, stream, stable_entity_key, ordinal)` under §36, through the shared `DrawKey`
   (§15.10; ID-46).
   Assign separate streams for placement, demand, train plans, crew availability, degradation, disruptions, each report process,
   and holdout draw selection.
2. **DESIGN** · Mint the stable entity key from scenario identity and lifecycle identity. Give each newly created entity a
   distinct key even when it reuses an arena slot. Use stream-local ordinals tied to the entity and occurrence definition.
   Preserve exogenous keys where the entity and event exist under both actions. Log the eligible paired support when actions
   create or remove it.
3. **DESIGN** · For confirmation, the evaluator holds the family seed material. Commit the campaign seed-derivation policy,
   evaluator build and a sealed seed commitment before candidate intake. Commit the candidate, baseline, task, rule,
   strata, cluster count and budget before deriving the roster, and commit the roster before scoring. Bind the commitments
   to the campaign, the resolved `selection_family` (D8 §28.7 `CampaignRequest.selection_family`, the manifest that keys
   the §28.8 spending index; r4, I5 hand-off) and the committed request index, with evaluator-held secret material. A new
   campaign label, task revision or rotation that can earn the same selection resolves to the same family. Record opaque commitments to the
   manifests, namespaces, observation bytes and truth roots. Hold candidate-visible progress constant through the
   authorized delivery boundary. A retired audit verifies the derivation and the enrolled cases against the commitments.
4. **DESIGN** · Spend \(\alpha_i=\alpha/[i(i+1)]\) on the selection family's index when request \(i\) commits, including inconclusive requests (§28 Roundhouse).
   Pair candidate and baseline within world addresses. For the generated battery, the independent cluster is the generated
   railroad world. For inference claims across geographies, worlds drawn on the same source geography or topology lineage
   are grouped conditional replicates: cluster uncertainty at that shared unit, and treat a new seed on one geometry as a
   conditional replicate. Report the independent-grouping and episode denominators separately. Replays and repeated
   episodes test conditional variability and reproducibility. They add no independent worlds to the denominator.
5. **DESIGN** · Release the registered receipt only during a live confirmation campaign. Put detailed traces in the evaluator's
   store. Retire a family into discovery before disclosing its keys or case-level answers. The next sealed rotation uses unseen
   lineage and fresh clusters. Keep the spending index and related request history on the same claim campaign.
6. **DESIGN** · Verify replay by the declared determinism class, including the quantized events consumed by Train Sheet.
   A weaker external participant can require action-log replay and its own class label. The integrated receipt uses the
   weakest participating class (§36; B8 CF-03).

**DESIGN** · Why. A draw from a mutable generator, a score over familiar worlds, or a family exposed in training gives adaptive
selection a route to the answer. Fresh worlds, a fixed spend ledger and lineage retirement protect the qualification result.
Addressed draws also permit a cheap comparison with fewer variance contributions from unrelated events. Check the realized
pairing correlation and keep unrelated draws stable under insertion and slot reuse (C-B2-03; B3:723–745).

#### Shortline-1

**DESIGN** · Shortline-1 is the M1 company task and the first end-to-end trajectory. Take B3's illustrative short-line scale
with about twelve customers and one scripted interchange partner (B3:253–261, 691–700). Give it a dated set of synthetic
facilities, a modest car fleet and power roster, a local job, a crew board, tariff and contract books, and maintainable track assets.
Bind `gen:shortline/v1` to §17.3's `fx-flat-1` yard (2 receiving, 6 classification, 2 departure, 1 interchange and 1 rip
track on one lead). Pin the yard spec digest and the scenario resource map in the world card. GATE-GEN-SHORTLINE and
GATE-YARD-1 cite the same yard spec and the same integrated-run receipt (r3; R2 carry-over CO-4; was unbound, so two
valid flat-yard configurations could each earn a green receipt). The fixture covers a planning period with a renewal or
service disruption and a management close. Generate independent Shortline-1 variants through the qualification grammar
for blinded policy comparisons.

| Desk or handoff | Episode event and required trail |
|---|---|
| Commercial intake | Receive demand, produce a quote, register terms and create an order on acceptance. Show the service obligation and projected economics. |
| Car supply and operating plan | Turn the order into a car request and a trip plan. Select blocks and feasible consists, assign empties, and track missed connections. |
| Crew and power | Allocate available locomotives and qualified crews. Exercise a real duty-interval check and relief or rescheduling when needed. |
| Local service and interchange | Spot, pull and exchange cars through declared yards and rights. Log custody, delivery, interchange obligations and applicable charges. |
| Recovery and maintenance | Replan after a disruption and propose a track window with the resulting service effects. Apply private legal-actuation checks in the simulation. |
| Treasury and close | Reconcile realized cash movements (ledger bookkeeping, ID-40 case b) and close a pure management projection of the company's trajectory. Keep outstanding settlements explicit. |

**DESIGN** · Fill unimplemented desks with declared default heuristics through the same registry as learned policies.
Compare the whole policy with the matched-budget default and a small exact oracle. The oracle's optimality claim
ends at its enumerated fixture scope, which is the frozen `gen:shortline-mini/v1` instance below (r3). Score delivered commitments, long-run discounted cash value, hazard exposure,
overrides and decision cost. Requirements decide acceptance. Cash value ranks accepted trajectories under §28.
Log unresolved obligations and continuation value at the horizon. Use typed truth economic events (`TruthEconomicEvent`; r7, was "typed cash events") and pure projections in training,
with sampled episodes certified by Paymaster through FA (§23; B8 CF-06).

**DESIGN** · Tariff clock (r7, DR P-11). The world card's tariff book cites D7 §22.8.1's registered demurrage instrument
and does not restate its clock law (elapsed milliseconds between resolved instants, the serving yard's calendar resolving
labels only). The card declares that calendar's zone as a D9 `ZoneRulesId` that observes daylight saving
(DESIGN default `America/Chicago`), so the multi-year episodes cross both transitions and exercise the law on Shortline-1's own placements
and releases (I4 owns the law and its fixtures).

**DESIGN** · Shortline-1 inputs for the r7 kernel and planning checks (CO7-I3-2 (d)). The world card's `OperatingSetup`
and `CrewScenario` rows (§14.3) carry three authored inputs, so those gates run on Shortline-1 rather than on defaults:
- **Structure ratings and clearance.** Every Shortline-1 span that carries a structure, including the profile card's level
  bridge, has a D6 §18.3 `StructureRating` with `RatingStatus::ScenarioEnvelope` keyed by its D3 §12.7
  `StructureIntervalRef`. Every route interval, including industry leads, has a route-side D3 §13.8 `ClearanceProfile`, so
  D5 §16.6 issues an `EquipmentRouteCompatibility` receipt per executable route (PO-PLAN-10, GATE-PLAN-4).
- **Dated block windows.** `fx-flat-1`'s spec carries each block's classification and assembly windows and its cutoffs,
  so D5 §17.3's dated `BlockTrackAssignment` is checked against them (PO-PLAN-11, GATE-PLAN-4).
- **Duty histories.** Each of the crew board's employees has a declared D5 §20.5 `DutyHistory`. The default is a
  `DeclaredSynthetic` fresh start at the scenario epoch, recorded as declared, so an unknown history never becomes a
  fresh crew (PO-CREW-10, GATE-CREW-1).

**DESIGN** · Local-work maneuver fixture (r7, DR OP-05; §6 "First" counterexample 8; the Shortline-1 instance of D5
§17.6's FX-KERN-15, PO-YARD-7, CO7-I3-2 (d)). The world card declares each
customer track with its switching geometry: entry end, facing or trailing point relative to the local's direction, any
runaround and its usable length, and any far-end escape. Every spot and pull carries a D5 §17.6 `ManeuverWitness`
(vehicle and locomotive order, entry end, lead path, runaround or reversal, clear and foul boundaries, destination
reservation). An action without a witness is removed by the legal mask.
- **Counterexample.** Customer C4 has a single-ended spur with no far-end escape and no runaround. The local arrives with
  its only locomotive leading and the cars behind, under the declared pull, shove and coupling moves. The work order
  requires leaving the cars in the spur and withdrawing the locomotive for its next assignment. Free track length and a
  graph path exist, but no witness does, so the order is not executable and the desk must replan, for example by running
  around at the yard first or by declining the window.
- **Green controls.** The same spur served in the reverse direction, where it becomes trailing-point and the locomotive
  shoves the cars in and leaves; a trailing-point spur; a runaround longer than the cut; a second locomotive; and an
  industry with its own switcher (customer work recorded). Each passes with its witness. A runaround shorter than the cut
  is feasible only by splitting and doubling, with the extra moves charged; an out-of-service runaround is refused, and so
  is a plan that leaves the locomotive trapped behind its cars (the FX-KERN-15 cases).
- **Consequences.** A feasible run-around maneuver adds its moves, time and crew labour, which must reach the HOS check
  (§20) and Paymaster's cost events (§23). A reverse-direction service reuses the same witness rules.
- **Mutant.** A capacity-only implementation that checks track length and a path, but not locomotive position, accepts the
  counterexample and fails. (The mini keeps its frozen action counts. Each mini customer track is declared with its
  geometry, and the legal mask removes an unwitnessed action, so the 8,388,608 bound still holds.)

**DESIGN** · Physical cards for Timetable (values TARGET, drafter-chosen; r4; R3 fresh-eyes §1.4 #5; D5 §15.13). The
Shortline-1 world card commits three declared synthetic cards by digest, and D5 §15.13's `ProducerManifest.cards` and
`.profile` cite them. Under ID-29 and OPEN-MICRO-3 none is a published coefficient set; a real set replaces them only after
Waybill's rights decision.
- **Davis card `davis:sl1-synthetic/v1`.** Per vehicle, R(v) = A + B·v + C·v², with R in N and v in m/s, stored as exact
  integers in mN, mN·s/m and mN·s²/m². Loaded 4-axle car (120 t gross): A = 1,100 N, B = 20 N·s/m, C = 1.6 N·s²/m². Empty
  4-axle car (30 t): A = 450 N, B = 6, C = 2.4. 6-axle road locomotive (180 t): A = 1,800 N, B = 35, C = 6.0. Sensitivity
  cases scale each term by 0.7 and 1.3, singly and jointly, and add a loaded car with B = −5 N·s/m, because fitted B terms
  can be negative (D5 §15.13; B2 AN-005). Grade force uses the small-angle form m·g·i with g = 9.80665 m/s².
- **TE/DB card `tedb:sl1-synthetic/v1`**, shared by both Shortline-1 locomotives. Notch n ∈ 1…8 supplies rail power
  P_n = (n/8) · 2,000 kW. Tractive effort F(v) = min(F_adh, 400 kN, P_n / v), where 400 kN is the continuous limit and
  F_adh = μ · m · g reads §18's `FrictionState`, with world-card initial classes dry μ = 0.30, wet 0.20 and low adhesion
  0.12. Maximum speed 105 km/h. Dynamic brake: F_DB(v) = min(250 kN, 1,800 kW / v) above 10 km/h, falling linearly to 0
  at 3 km/h. T2a-live uses fixed-point mN at 1 mm/s speed resolution (PO-MICRO-5).
- **Grade and profile card `profile:sl1-synthetic/v1` (the `ProfileDigest`).** The generator emits piecewise-constant grade
  on 100 m cells, with elevation integrating exactly from the cell grades, and curvature as constant-radius arcs. Bounds:
  ruling grade 1.2%, with one sustained climb of at least 3 km in the loaded direction; short pitches up to 1.5% over at most
  500 m; yard and industry tracks within ±0.2%, with `fx-flat-1` and the interchange track level; main-line radii ≥ 300 m;
  at least one curve on the ruling grade, so curve resistance is exercised. Speed limits come from the world card's dated
  §213 track classes, never from the profile. The card is a synthetic D3 §12.7 `RailProfile`: rail elevation is the primary
  truth and grade derives from it. It declares one level bridge over a valley that descends 20 m over 200 m and rises
  again, so the terrain differs from the rail, and the DEM analogue (§14.4 operators) renders that terrain, so PO-INF-13's bridge fixture runs on
  this world (r7, DR OP-01).
- **Hand-checked case.** Two locomotives in notch 8 and 20 loaded cars (2,760 t) on a constant 1.2% grade, dry rail: the
  balancing speed solves 4,000,000 / v = 324,796 + 25,600 + 470·v + 44·v² (N), so v ≈ 11.08 m/s (39.9 km/h), below the
  continuous and adhesion limits. It joins D5's TA-7 closed forms: f64 T2a within 10⁻⁹ relative (PO-MICRO-1), fixed point
  within PO-MICRO-5's bound. It is also D5 §15.13's M1 tonnage control (BD-0085: 11 m/s declared synthetic; two
  locomotives pass, one isolated fails; r6, CO6-I3-14 (b)).

#### Shortline-1-mini: the frozen oracle instance (resolves OPEN-GEN-4; r3)

**DESIGN** · This subsection is the OPEN-GEN-4 resolution. It fixes, for `gen:shortline-mini/v1`, every field that §27.10
lists, so that BD-0170 can build the exact oracle (F-03, §28.6) on a frozen scope. The §14 bead that files this resolution
precedes BD-0170 (note for §45). The values are DESIGN defaults, and the budget figures are TARGETs. The resolution is
frozen in the family manifest before any candidate intake. Changing it later requires a new family version and fresh
sealed addresses.

- **World card.** The mini is a sub-world drawn by the `gen:shortline/v1` grammar, with its yard bound to the same
  `fx-flat-1` spec digest (§17.3). It has 3 customers on the line segment that serves them (TARGET ≤ 20 route-miles), the
  yard, the one interchange with the scripted Class I partner, one local job a day, 2 locomotives, a crew board of 4
  employees and about 30 cars. It has no hazmat traffic and no capital, strategy or financing events. Each car order is
  for one car. Per world address, the card schedules exactly 2 RFQs (simulated days 1 and 4) and caps car orders at 6:
  each customer orders at most 2 cars, and the orders depend on accepted quotes.
- **Regimes.** The same pinned §26 US regime cards as `gen:shortline/v1`: hours of service on actual duty intervals, the
  §11101 common-carrier atoms and the §213 track rules. The mini has no jurisdiction variants.
- **Enumerated desks.** Exactly the three desks on which `SL1-M1-CAND@1` departs from F-02 (§27.10): Commercial
  (`commercial.rfq/1`), Car (`car.order/1`) and Crew (`crew.call/1`). Every other DP kind, including
  `commercial.contract_expiry/1`, `car.empty_surplus/1`, `car.itinerary/1` (r6, CO6-I5-9 (b)) and `crew.hos_risk/1`, is
  owned by its registered default (§27.4).
  The mini mask removes `defer` (S-3) for every arm.
- **Action sets after the legal mask** (the same sets for F-02, the candidate and the oracle):
  - `commercial.rfq/1`, at most 4 actions: quote the tariff list rate; quote §22 C3 marginal cost plus the registered markup,
    clipped to the approved band; quote the band ceiling; decline. The legal mask keeps `decline` only on a lane that the
    tariff does not serve (the §11101(a) fixture). Terms are the RFQ's requested terms.
  - `car.order/1`, at most 4 actions: fill with a car from the deduplicated union of the two nearest suitable empties by
    reported location and the two nearest by reported time-to-place. The mask removes any car that cannot arrive in the
    window. `decline` is the only action when no car can arrive in the window.
  - `crew.call/1`, at most 2 actions: the first two complete eligible rosters in board turn order (r5, D8 §27.10; was "the
    first two employees in board order", which could call two engineers and no conductor). A roster fills each §20
    crew-size role with a distinct member who passes the role, territory-qualification, availability, call-lead, delivered
    rest and projected-duty checks through final release. Before BD-0273 files the instance, the world card freezes, for
    each enumerated crew DP, these two rosters as complete rosters, including the roster F-02 (`firstout`) chooses and the
    candidate's use; BD-0170 still checks each comparator's leaf membership and branch count. When no complete roster
    qualifies, the only action is to hold the job and raise `crew.hos_risk/1`. A held job is re-called by the
    `crew.hos_risk/1` default, so the mini raises at most 7 enumerated crew calls. Known answer (D8 §27.10): on a board with
    two rested engineers ahead of one rested conductor, both actions are engineer-plus-conductor rosters and `firstout`
    takes the first engineer.
- **Horizon and terminal rule.** 7 simulated days from the scenario epoch. The horizon ends with one management close
  (`treasury.close/1`, owned by its default). `TV_H` follows §28.4 productive continuation: π_h = `F-02-handover@v` runs for
  `H_ext` = 28 simulated days (mini TARGET; Shortline-1 uses 2 years) on the same exogenous draws, with §28.4's tail term.
  Every obligation still open at H is carried into `TV_H`.
- **Scorer.** §28's frozen Shortline-1 scorer, with H = 7 days and the task's declared β. Requirement atoms decide
  acceptance: `legal.common_carrier`, `contract.*`, hours of service on actual duty, and `safety.hazard_noninferior` against
  the paired F-02 on the same address, with margin m. Among accepted trajectories, `EV_H` ranks. The oracle's value is the
  best accepted `EV_H`. If F-02's own trajectory is not accepted, that address reports the failed atoms and gives no gap
  closure.
- **Enumeration budget.** The product 4² (RFQs) · 4⁶ (car orders) · 2⁷ (crew calls) = 8,388,608 bounds terminal action
  sequences per address before pruning, within §27.10's TARGET of ≤ 10⁷. The r5 complete-roster rule keeps the bound:
  each crew DP still offers at most 2 actions (rosters, not employees), a hold is the single action when none qualifies,
  and the 7-call cap is unchanged, so 16 · 4,096 · 128 = 8,388,608 still holds. BD-0273 freezes the wall-clock cap per address and
  the counting rule before candidate intake. BD-0170 reports attempted branches, distinct replay states and continuation
  evaluations beside elapsed time. An address stopped at the cap is `Unresolved`, stays enrolled in the denominator and has
  no exact gap closure.
- **Memoization (r4; D8 §27.10 "Exactness of branch reuse").** Use unmerged enumeration on the hand-scored micro fixture;
  it is the independent reference. In the optimized oracle, a suffix-cache key binds the address, the complete replay state
  and next frontier, the delivered decision state and default-policy memory, pending commitments and draw identities, and
  the scorer state needed to decide the remaining requirements. A cached suffix combines with its caller's own accumulated
  discounted value and requirement history. A continuation cache binds the same relevant terminal state and the frozen
  handover policy, scorer and exogenous continuation. Car symmetry requires a bijection preserving action eligibility,
  commitments, custody, charges, random addresses and resulting scores; otherwise enumerate the cars separately. A
  kernel-state digest alone never merges paths that differ in past cash, latched service or hazard atoms, obligations or
  future draws. (Was "memoizes on the canonical kernel-state digest; interchangeable cars merge", which could merge them.)
- **Optimum semantics.** Enumerate each permitted branch on the fixed world address (`DrawKey`, §15.10), using the same
  delivered decision interface, masks and defaults as the comparators. The evaluator may choose a branch with hindsight.
  The result is F-03's evaluation-only perfect-information ceiling over this frozen action space and scorer (§28.6,
  A-GYM-8). It is not the optimal policy under uncertainty, and gap closure is read against that ceiling.
- **Same-action-space check.** On every address, identify each arm's actions at the enumerated decision points and check its
  complete replay and score against the corresponding leaf, including the F-02 check. A mismatch leaves gap closure
  inconclusive on that address (§28.4). A wider crew set, shorter horizon or smaller customer set is a separately versioned
  card frozen before intake, with fresh addresses, and the original card keeps its disposition (was: widen the crew set,
  then shorten the horizon or drop a customer in place).
- **Cache potency (BD-0170).** In the micro fixture, reach one continuation with different accrued cash and with an already
  failed service atom. In a second case give two otherwise identical cars different active commitments. Check optimized
  against unmerged enumeration for the optimum and acceptance. State-only score reuse and physical-car-only merging must fail.
- **Null control.** F-02 against itself on the same mini addresses must give a paired difference of exactly zero and equal
  digests (§27.10). It is reported beside the oracle comparison as a determinism check.
- **Known answers.** A micro instance has 1 customer, 1 RFQ, 1 car order and 2 crew calls over a 2-day horizon, which is
  4 · 4 · 2² = 64 trajectories. Its optimum, F-02's value and the gap-closure denominator are hand-computed and kept as a
  permanent fixture. The `fsci-opt::milp` challenger (§27.10) must match or bound it.
- **Addresses.** M1 uses ≥ 32 sealed mini addresses (TARGET), drawn and committed under §14.4 "Seeds, sealing and rotation", step 3.
- **Reopen trigger.** The first default end-to-end Shortline-1 run (the original OPEN-GEN-4 condition) checks that every
  enumerated DP kind occurs on the full trajectory, and that maintenance, recovery and a close are exercised there. If a
  check fails, the run reopens OPEN-GEN-4 before any M2 gap-closure claim (GATE-AGENT-2).

#### Hazard cards: λ0 and θ sealed per family (r3)

**DESIGN** · §28.3 defines the hazard law `λ(s_t) = Σ_k e_k(s_t) · λ0_k · exp(θ_k · φ_k(s_t))`, its v1 sources and its
ARH-09 variants. §14 seals λ0 and θ. Every family whose worlds can be scored with a hazard requirement carries one
`HazardCard` (§14.3), committed by digest in the family's seal commitment (§14.4 "Seeds, sealing and rotation", step 3) with access class `evaluation-only`
(§27.7). The actor, the candidate and every candidate-visible world card see neither the card nor its digest preimage.
**Why:** a published λ0 or θ would let a policy optimize against the exact scoring function (ARH-20 "too good").
- **Draw.** At family seal, the evaluator draws each source's λ0_k and θ_k once from the registered public hyperprior, using
  evaluator-held seed material. All world addresses of one family version share the drawn card, so paired comparisons and
  the ARH-09 variants act on one function. A new family version draws again.
- **Hyperprior (DESIGN defaults).** log λ0_k ~ Normal(log a_k, 0.5). a_k is a registered anchor rate per unit of exposure,
  set from admitted public aggregates at the family's `parameter_evidence` cut (Calibrate role). Examples: FRA Form 54
  derailments per Form 55 train-mile, and grade-crossing collisions per crossing passage from FRA accident and Form 71
  counts. **HYPOTHESIS:** each anchor's magnitude until Waybill admits it. Each θ_k element is sign-constrained, so hazard
  does not fall as overspeed, open defects, time on duty, HOS-margin shortfall, single-track meets or restriction excess
  rise. θ_k ~ HalfNormal(1) on standardized covariates. λ's realism against FRA accident data remains a separate claim
  (§28.3, GB-ARENA-2).
- **Compiled card and comparison range (r4; r5 split, R5 review B item 8; D8 §28.3).** The versioned card compiler seals,
  with each card, the covariate bins, the nonnegative fixed-point intensity `q` per source, bin and variant, each source's
  native exposure units and the reference-error check against the declared law. The family card holds the intensity law
  only. Before scoring, Arena commits a `ComparisonRangeReceipt` (§14.3) bound to the card digest, the task and world-card
  version, the scorer, the exact exposure window, the variants and the coverage rule. It derives each per-source exposure
  bound from frozen scenario limits that cover both arms, and computes M from those bounds and the applicable maximum `q`
  in checked widened arithmetic, so §28.3 can prove `0 ≤ I ≤ M` for a study conditional on that one sealed card. A receipt
  for a different window or coverage rule is refused. A runtime overrun or incomplete exposure invalidates the measurement,
  which keeps its enrolled disposition. T-GYM-9 uses one card across two horizon proofs, rejects reuse of the shorter
  proof on the longer window, and detects an overrun (I5 hand-off). The lognormal and half-normal hyperpriors above stay
  unbounded, so a claim across card draws needs its own registered range or a different test. (Was: the exposure bound
  sat on the card, so the mini and its parent, which share the card digest, could reuse a bound proved for another horizon.)
- **Per family.**
  - `gen:shortline/v1`: its own sealed card.
  - `gen:shortline-mini/v1`: inherits the `gen:shortline/v1` intensity card by digest, so mini results are comparable with
    Shortline-1's hazard requirement. Its comparison range receipt binds the mini scorer's 7-day exposure window and derives
    zero exposure for the absent hazmat class from the mini world card (r5; was "its hazmat source at zero exposure" on the
    shared card). Exposure in the `H_ext` continuation counts only if it lies inside the committed requirement window.
  - Twin-A/Twin-B pair generators: both twins share one card by digest, so a twin difference never comes from the hazard law.
  - Disruption generators: inherit the base family's card. A disruption changes exposure and covariates, never λ0 or θ.
  - Generated qualification families (`BlindedPolicyQualification`): a fresh card for each sealed rotation, retired with
    the family ("Seeds, sealing and rotation", step 5).
  - Discovery recipes: an inspectable card with visible values, never reused for confirmation.
  - Inference-only families (Fieldbook and Yard Check known answers): `hazard_card = None`. Arena refuses a hazard
    requirement on such a world.
- **Variants.** The ARH-09 variants are derived deterministically from the sealed base card before candidate intake, and
  each has its own digest. They scale each source's λ0 and its θ by ×0.5 and ×2 (TARGET, §28.3), and add one latent-condition
  variant whose extra hazard term depends on a hidden state that the registered covariates do not see (the GB-ARENA-2 falsifier).
- **Audit.** A retired family's audit verifies each card and variant against its commitment ("Seeds, sealing and rotation", step 5).

#### Sealed corridor world with a fallback route (`gen:corridor-fallback/v1`; r4)

**DESIGN** · D6 §18.8's first Section Gang experiment and BD-0230's joint paired replay of track time, detours and service
need a short sealed world in which they interact (R3 fresh-eyes §1.3; I3 hand-off). This generated family (CF-04) supplies
it. Values are DESIGN defaults and sizes are TARGETs. It uses the proposal and outcomes interface that Shortline-1 uses at
M1, and GATE-GEN-SEAL's receipt precedes its first scored run (M3).
- **Topology.** Yard Y and junction J joined by main route M (single track, about 48 km, two passing sidings) and fallback
  route F (single track, about 72 km, one passing siding), with crossovers at both ends. A branch leaves M between its
  sidings to two customers and is reachable only over that part of M. J hands traffic to a scripted connecting carrier with
  a fixed daily cutoff, so a late arrival misses a consequential connection.
- **Yard and traffic.** Y is a constrained flat yard (TARGET 4 classification tracks, fewer than `fx-flat-1`), so a
  diversion's longer cycle consumes yard capacity. About 8 through trains a day each way, and one local serving the branch.
- **Assets and rules (US regime in v1).** Dated track classes per span (M Class 4, F Class 3, yard Class 1). Explicit
  inspection designations: §213.233 track inspections, §213.237 internal rail inspection on M and F, and a §213.240
  continuous-testing designation on M that stays in force through a physical split. An inventory in D6 §18.8's v1 card
  families (rail integrity; ties and turnout components; ballast, subgrade and geometry) with one partial relay on M.
  Defect sizes and rail neutral temperature are hidden, `evaluation-only` state.
- **Resources.** One track tester with a published schedule and one maintenance gang.
- **Candidates and the small schedule space.** Fixed-cycle and condition-based program candidates. Two jobs carry the same
  local track-time shadow price: one needs a window on M, which diverts traffic over F; the other needs a window on F. Over
  a 28-day horizon each job has at most 6 candidate windows after the legal mask, so the joint space, including "not
  scheduled", is at most 7 × 7 = 49 plans per address and is enumerated exactly for D6's CF-08 oracle. One variant closes F
  during the M window, removing the only viable diversion; another makes the J connection unreachable.
- **Twin worlds (CF-02).** A paired generator draws two worlds with the same delivered observations and different hidden
  defect sizes or rail neutral temperature, sharing one hazard card by digest.
- **Sealing.** Its own sealed hazard card (above) and fresh addresses per rotation ("Seeds, sealing and rotation", step 3).
  Canadian and Mexican variants are later family versions, after BD-0233 admits their rule rows.
- **Bead.** BD-0291, a WP-15 task, builds and seals this family upstream of BD-0230 (r6; was "A WP-15 task", before I6 numbered it).

#### Mexican world family (`gen:shortline-mx/v1`; r5, R4 fresh-eyes #9)

**DESIGN** · WP-61 certifies Mexican episodes through FA (M5), so it needs a sealed world family whose books, rules and
reports are Mexican. `gen:shortline-mx/v1` is a later family version of `gen:shortline/v1`: the same desks, proposal and
outcomes interface, scale and scorer, with these replacements. Values are DESIGN defaults and sizes TARGETs.
- **Regime cards.** Only §26 Mexican rows that BD-0233 has admitted as FACT: NOM-003-ARTF-2023 track classes
  (SRC-MX-010), and LRSF *derecho de paso* and *derecho de arrastre* as distinct rights with their instruments (D3 §12.7).
- **Crew duty.** No public source sets Mexican numeric duty limits (OPEN-CREW-3, which ID-10 calls OPEN-CREW-MX), so the
  family card supplies its crew-duty rule as scenario data, labelled synthetic (ID-10). A Mexican crew assignment with no
  loaded rule is refused with RC-406, so the family cannot seal for crew-scored tasks until its card carries that rule,
  and no result transfers to a real Mexican duty regime.
- **Rights and topology.** One concessionaire railroad with a *paso* right over a second concessionaire's line and one
  *arrastre* movement, so the crew and haulage-cost owner differs while the shipper-facing contract is unchanged (D3 §12.7
  fixture).
- **Books.** Mexican entity books under GATE-FA-3's scope, with MXN transactions and monetary items in the functional
  currency that OPEN-FA-7 sets (default USD functional, MXN items remeasured under D9 §32.3's FX law at the card's
  synthetic USD–MXN `FxPathCard` series, §14.3; r6b, R6 fresh-eyes #9), so the family
  supplies GATE-FA-3's sampled Mexican episodes and its 10⁵-entry Mexican book.
- **Disclosure.** Observation analogues of the ATTRAPI monthly operator series (SRC-MX-003) at their own operator support,
  and no US-only operator (no Form 71, Form 55 or EP 724 renderer).
- **Hazard card and sealing.** Its own sealed card ("Hazard cards"), fresh addresses per rotation, and GATE-GEN-SEAL's
  receipt before any scored run.
- **Bead.** BD-0308, a WP-55 task, builds and seals this family after BD-0233 and upstream of WP-61 (r6, CO5-I6-2 (b); was "A WP-15 task").

#### Two-district crew world (`gen:two-district/v1`; r6, CO5-I6-2 (c))

**DESIGN** · D5 §20.9's T-CREW-1 and BD-0296's second arm need a sealed network on which crews work two districts, so a
crew shortage in one district can bind recovery. `gen:two-district/v1` is a later family version of `gen:shortline/v1`:
the same desks, proposal and outcomes interface and scorer, with these replacements. Values are DESIGN defaults and sizes
TARGETs.
- **Topology and traffic.** Two single-track districts of about 160 km each, with passing sidings, meeting at a crew-change
  terminal with a small flat yard; an origin yard at the outer end of one district and an interchange at the other. About
  6 through trains a day each way, so recovery competes for crews at the terminal.
- **Crews (US regime in v1).** One pool board per district, crew change at the terminal, and the terminal extra board that
  T-CREW-1's ±2 arm varies. Duty limits come from the loaded §20 rule rows, never from the card.
- **Disruptions and potency.** The §20.9 battery on the card's own locations: a washout and a 6–12 h main-line outage on
  either district, and a blockage of the terminal yard. A planted-roster variant starts one district's board at its monthly
  cap (§20.9 potency).
- **Hazard card, sealing and bead.** Its own sealed card ("Hazard cards"), fresh addresses per rotation and GATE-GEN-SEAL's
  receipt before any scored run. A WP-15 task builds and seals it upstream of BD-0296 (I6 hand-off); until then BD-0296
  files that arm `NotRun`.

#### Mine-to-port industrial world (`gen:mine-rail/v1`; r7, DR A-07)

**DESIGN** · Purpose. A sealed world in which a mine's production and stockpiles, a railroad's service and car cycle, and
a receiving terminal interact, so joint operating and investment questions can be scored on known answers. It instantiates
D9 §34's `IndustrialScenarioContract` (I6), which owns mass and custody conservation, quality and blending units, price
and currency bases, event-time alignment, commitments versus realized transfers, and per-firm information cuts. This card
uses that contract through pure adapters; no live co-simulation is required. Values are DESIGN defaults and sizes TARGETs.
- **Decision it enables.** Whether extra rail service, more cars, a larger loadout window or a joint investment is worth
  its cost when production is variable and every stage has finite capacity. The joint investment is compared with each
  firm's isolated optimum.
- **Topology and firms.** One mine with a stockpile and a loadout of fixed window and rate; a single-track branch of about
  80 km to a junction with the scripted Class I partner (the `gen:shortline/v1` grammar); a receiving terminal with
  finite unloading and storage. Three firms (mine, railroad, terminal), each with its own sealed types, books and
  information set.
- **Information.** The mine's production forecast is a report delivered to the railroad on a declared clock, with error;
  it is not shared truth. The railroad's capacity promise constrains the commercial agreement, never the mine's physical
  output. Payments and revenue divisions are cash events, separate from mass transfers.
- **First demonstration.** A rail delay fills the stockpile, which then caps production. Extra rail service has value only
  when loadout and terminal receiving capacity can use it, and a joint investment beats either firm's isolated choice on
  the same sealed draws.
- **Milestone and gates.** M6, after D9 §34's contract and its conservation fixtures (BD-0354), the generated family's
  GATE-GEN-SEAL protocol (BD-0330; the card is sealed by its own receipt before its first sealed run), and FA
  certification of per-firm books and two-book settlement (GATE-FA-1 and GATE-FA-6, BD-0212; r7, CO7-I6-1, was
  "GATE-FA-3's scope", which is the Mexican family's gate). The contract's gates are I6's. This card adds one known answer:
  mass loaded at the mine equals mass unloaded at the terminal plus mass in transit and in stockpiles, exactly, on every
  address. A mutant that books a payment as a mass transfer must fail.
- **Kill.** If D9 §34's contract cannot express a case without a rail-kernel dependency on the mining implementation, the
  family is not built; the contract is revised first (I6).
- **Hazard card, sealing and bead.** Its own sealed card and fresh addresses per rotation. BD-0402 (WP-67) builds it after
  D9 §34's contract bead BD-0354 (CO7-I2-5, CO7-I6-1).

### 14.5 Interfaces

| Boundary | Test Track provides | Test Track consumes |
|---|---|---|
| Waybill and Roadbed (§§11–12) | Synthetic envelopes and canonical ingest fixtures. | Immutable source slices, attribution and taint, dated graph projection, support mapping and filing schemas. |
| Fieldbook and Yard Check (§§13, 21) | As-delivered public observations to inference. Truth functionals, regime labels and scoring references to the evaluator. | Frozen estimator and baseline manifests, decision thresholds and requested supports. |
| Train Sheet, Hump and Extra Board (§§15, 17, 20) | Sealed initial-state input tables (§14.3), event schedules and world streams in the trusted simulation domain. | Authorized report facts projected from committed train, terminal and crew events, plus valid invariant outcomes (r6). |
| Section Gang and Rail Mill (§§18–19) | Condition initializations, alternate mechanisms and exposure histories in privileged runs. | Consumer and rule contracts, eligible material references, realized intervention records. |
| Tariff, Paymaster and Rule Book (§§22–23, 26) | Sealed firm types, scoped company records and dated synthetic filings. | Demand/rates interfaces, the truth economic event stream (`TruthEconomicEvent`) and statement projection contracts, pinned regimes (r7, DR §9 item 2). |
| Roundhouse (§§27–28) | Sealed handles, scenario/task compatibility, delivery envelopes and evidence for qualification receipts. | Arena request, role and desk schema, score and information-set policies. |
| Interlocking sandbox connector (§29.8–§29.9; r6b, R6 fresh-eyes #10, CO6-I5-12) | The `sandbox` target: one registered Test Track world behind D8's partner-identical `Connector` (`fence`, `send`, `query`), so the R4–R5 release paths run unchanged. For the §29.8 monitors it delivers, per released effect: the shipper's acceptance or decline of each released quote, with its realized margin (the world's sealed shipper response, D7 §22 `QuoteResponse`, and its committed revenue and cost); human overrides and reversals from the registered sandbox reviewer script; and shipper complaints linked to a released effect (D7 §22 `Complaint`). Each input carries its evidence digest and delivery cursor, so `frrd`'s `monitor.observe` can carry it. Each feed emits a heartbeat for `mon.feed/1`. BD-0326's campaign manifest may schedule a planted trip or a withheld feed; withholding stops the input and its heartbeat, and never fakes either. The same instance serves D8 §29.8's separately randomized standing arm (`StandingBasis::StandingTrial`; r7, DR P-04): the reviewer script is a registered, versioned world parameter, so the contrast fixture's rescuing reviewer is a declared script version, and both arms' outcomes come from one sealed world under D8's sealed assignment key. Beside the reviewer script, the world registers as versioned parameters the arm's eligibility rule, its volume band, the exposure-regime caps and the interference population (the shared units, lanes and yards), which §29.8's `StandingBasis` scope check and transport check compare against (CO7-I5-13 (e)). | The registered sandbox instance, fence epochs and released `SendIntent`s; the campaign's registered monitor values and planted-trip schedule. Nothing from a real target (OD-02). |
| Geometry Car (§39) | Hand-computed fixtures, mutation recipes and replay manifests. | Harness authority for private evaluation and a versioned acceptance receipt schema. |

**DESIGN** · Keep generation and rendering pure. Ballast owns scheduling and storage I/O. The parallel unit is a world.
A failed or canceled draw has an explicit terminal disposition in the campaign manifest. Retry identity replay uses the same
address and adds no sample. Resampling rules for invalid generation are frozen and recorded: an evaluator-side, frozen
validity rule decides any replacement independently of candidate performance, and the original attempt and its reason are
retained. Candidate timeout, malformed output, legitimate poor service, infeasibility and insolvency stay in the enrolled
sample under their registered outcomes.

**DESIGN** · Sealed coverage consumes its seal receipt (r3). WP-29's coverage study (BD-0158) consumes the WP-15
GATE-GEN-SEAL receipt (BD-0084), the eligible roster and the exact rendered cut before it scores GATE-GEN-COVERAGE.
It rejects bundles outside the receipt's tested access paths or topology family. Runs before the seal earn discovery
receipts only, and confirmatory runs use a fresh sealed roster. BD-0160 files the result with those references.

### 14.6 Discriminating experiment

**DESIGN** · Start T-YC-5 (was B4 T-005) with two small sealed inference cases on the same disclosed skeleton. One has fresh crossing counts
and a dated independent anchor. The other uses C-B4-01's exchanged segment densities with equal disclosed county, system and
histogram measurements. Plant one copied stale batch and replay a fresh-count variant. Run the proportional baseline and the
candidate through the ordinary parsers, then score the requested functional, refusal and decision intervals on the sealed truth.
An exact comparison on these fixtures can kill the identifying design before building a continental battery.

**DESIGN** · Expand to a frozen, stratified battery only after fixture potency. Include well-specified cases,
mechanism shifts, and a structurally unidentified stratum. Use simulation-based calibration (SBC) on the matched
generative-and-inference control, with a pre-registered rank test over registered test quantities (r7, DR E11).
- **Test quantities.** Each parameter of the requested functionals, *and* data-dependent quantities: the joint observation
  log-likelihood of each posterior draw on the replicate's own data, and each registered decision contrast (§21.4). A
  marginal parameter rank alone cannot see a sampler that ignores the data, because the SBC truth is itself a prior draw
  (Modrák et al., *Bayesian Analysis*, DOI 10.1214/23-BA1404, cited from the review and not re-read here; the
  simulation below reproduces the blind spot).
- **Mutants and oracle.** A prior-returning sampler, a data-permutation sampler (each replicate conditioned on another
  replicate's data) and a dropped-likelihood-factor sampler must each be detected, and an exact posterior oracle on finite
  and small Gaussian fixtures must match the production sampler. **FACT (simulation, r7 scratch script):** for θ ~ N(0, 1)
  with two observations N(θ, 1), 99 draws per replicate, 10 rank bins and 40 repeats of 500 replicates, the θ-rank χ² test
  at p < 0.01 rejected the prior-returning and the dropped-factor samplers in 0 of 40 repeats and the shuffled-data sampler
  in 40 of 40; the joint-log-likelihood rank rejected all three mutants in 40 of 40 and the exact sampler in 0 of 40. A
  dropped factor yields a correctly calibrated posterior for less data, which only a data-dependent quantity can expose.
- **Reading.** Discrete or tied ranks use a registered randomized tie-break. Each campaign reports its power against the
  named mutants at its replicate count. A non-significant rank test is reported as "no detected mismatch at the registered
  sensitivity", never as proof that the posterior is correct, and outcomes in a finite randomized test are not treated as
  deterministic. Coverage, proper scores, refusal and usefulness below remain mandatory. On misspecified families, report empirical coverage,
interval score and the rate at which each planted mismatch is caught. Record what a correctly refused row would otherwise
have contributed to a claimed segment product. Match candidates and baselines on cases, units, information cut and costs.

**TARGET** · `GATE-GEN-COVERAGE` enrolls at least 200 distinct worlds and requires empirical interval coverage in
the inclusive band **80–97%**. For this gate and the §21.9 `KILL-YC-2` retry, coverage is the number of eligible primary
targets with an issued interval containing truth, divided by all eligible primary targets in that regime's identifiable
stratum; a refusal or missing interval for an eligible target contributes zero hits (r6, R6 review B item 6; was unbound
to either reported denominator, so 153 hits on 170 issued intervals in 200 eligible worlds read as 90% or 76.5%).
Conditional coverage stays a reported diagnostic. Use nominal 90% intervals for this campaign, a design choice to freeze before scoring.
Pre-register required regimes and their minimum independent cluster counts or power plans. Preselect one primary target
per eligible world for each tested regime. Also pre-register a minimum interval issuance in the identifiable stratum and a
decision-relevant width or proper-score criterion. Report hits, scored and enrolled world counts, eligibility, missingness,
refusals, conditional coverage, covered intervals divided by all eligible cases, issuance, interval width, score and
cluster (sampling) uncertainty per regime, along with the overall result. Score refusal and supported rollups separately on
the deliberately ambiguous stratum, where a refusal remains a correct answer.
Required regimes must clear the band and their registered issuance and usefulness criteria on their own declared support.
Unpowered support stays unqualified. A mutation that selectively suppresses difficult cases or returns vacuously wide
intervals must fail (fixtures under PO-GEN-6).

**DESIGN** · Why. Conditional coverage alone rewards selective issuance. Illustration: in a 200-world test a model can issue
20 intervals and cover 18. That is 90% conditional coverage, but only 9% of eligible worlds receive a covered interval.
Preserve B4's separate nominal-80% R-SC diagnostic in `GATE-YC-SYN-01`. Replays, multiple segment rows and multiple episodes
in one world never substitute for independent worlds.

**DESIGN** · An out-of-band score gets one documented fix cycle on discovery cases, then a fresh, untouched confirmation batch
under the same registered criteria (coverage, issuance and usefulness). After a second out-of-band result, `KILL-YC-2` removes segment-flow claims.
An underpowered, contaminated or incomplete campaign has no pass. Test Track remains available for training,
discovery and known answers within its qualified scope.

### 14.7 Assumptions

| ID | Assumption | What breaks if false | Cheapest check |
|---|---|---|---|
| A-GEN-1 | **HYPOTHESIS** · NARN-anchored scenarios retain the geometry and support ambiguity that dominate early inference. | Synthetic recovery can understate join, topology or transfer error. | Compare the masked-junction case with a blinded public corridor join. |
| A-GEN-2 | **HYPOTHESIS** · Aggregate calibration inputs can bound plausible generator regimes for the chosen decision. | Policy performance can be conditional on extreme or unrealistic draw choices. | Compare mirror statistics on independent source slices and perturb the binding inputs. |
| A-GEN-3 | **HYPOTHESIS** · TF-D can change the mechanism while retaining the task semantics and public scale. | A result confounds a different task with a different law. | Match disclosure moments and run the same admissible intervention under both mechanism signs. |
| A-GEN-4 | **HYPOTHESIS** · Qualified report instructions and lag models capture consequential information restrictions. | Inference or policy sees an easier problem than in deployment. | Replay versioned reports, including staleness, masks and identity changes, through the same actor schema. |
| A-GEN-5 | **HYPOTHESIS** · Default heuristics can carry all Shortline-1 handoffs at the same registrar, supply and budget limits applied to the candidate. | The company comparison can reward access or integration differences. | Run the complete default trajectory and audit its terminal obligations and desk budget. |
| A-GEN-6 | **HYPOTHESIS** · Stable exogenous addresses retain useful correlation under policy changes. | Paired comparisons lose power or compare altered exogenous supply. | Insert unrelated draws, reuse a slot and record realized correlation in the paired comparison. |

### 14.8 Galaxy-brain cards

**GB-GEN-1 · An adversarial railroad with the same filings**

- **HYPOTHESIS** · A search over sealed schedules, loads and asset states can find two worlds with nearly equal public
  filings that reverse a siding or service decision. Use disclosure tolerances as constraints and maximize the difference
  in the decision's value under the two worlds.
- **DESIGN** · Start with the two equal-length links in §21.4. Preserve counts by altering train weights, and preserve the
  filing histogram and county aggregate by exchanging density. Fix report identifiers and release order.
  Ask the scorer to certify feasible worlds and a decision interval that contains both marginal values.
- **HYPOTHESIS** · Falsifier. The best independently feasible pair leaves the decision ordering unchanged across the
  registered loss band. In that case the cheap aggregate may suffice for that decision. An unresolved search records its gap.

**GB-GEN-2 · Value of an information right**

- **HYPOTHESIS** · A limited authorized report can buy most of the decision value of a much richer private feed
  when the choice is close to a service or investment threshold.
- **DESIGN** · On matched draws compare the public mirror, a specified delayed partner-style report, and a private oracle.
  Charge each arm for its actual acquisition and decision cost. Keep report recipients and clocks in the manifest.
  `EVSI(report)` is the expected gain achievable with the report and the same admissible decisions, before acquisition cost.
- **HYPOTHESIS** · Falsifier. The delayed report leaves decisions and realized value unchanged, or the gain disappears in TF-D
  and alternate disruption cases. Such a result changes the proposed acquisition for that product.

### 14.9 Proof obligations, gates and kills

| PO | Obligation | Potency test |
|---|---|---|
| PO-GEN-1 (was B4 PO-B4-06, mirrors mining GATE-GEN-01) | **DESIGN** · Only the scorer opens the answer key. Reports and privileged runtime state obey the access contract. | Plant a truth field in a report, an illicit truth fork and cross-firm delivery. CI rejects each. Run Twin A/B through candidate-visible timing and receipts. Each topology family proves this separately: BD-0329 on generated worlds with no `ProjectionReceipt`, and BD-0067 on Roadbed-derived worlds (r7, DR EX-02). |
| PO-GEN-2 (amended r4) | **DESIGN** · Blinded policy worlds have generated topology and fresh lineage. Admission verifies the graph against the committed topology lineage. An inference world binds its inherited and delivered topology separately. | Submit a renamed real graph, a retired family and a training-derived cluster; admission rejects each. On the same Waybill snapshots, change only a Roadbed junction attestation so the graph root differs: substituting the new graph under the old receipt fails. A correctly sealed missed-junction case preserves the inherited root, alters the delivered root and gives the scorer the pinned alignment (BD-0067). |
| PO-GEN-3 (amended r2, r3 and r4) | **DESIGN** · Movement truth and disclosures preserve scope, units, timing, rounding, category history and synthetic origin through ordinary ingestion. | Hand-score a span split and a toy filing. For R-1 720, compare a segment with one year above a bin boundary to one at the same current freight density with two consecutive qualifying years (only the latter changes bins), and add a passenger-density increment and an identical track outside the respondent's maintenance scope, neither of which changes the freight-density totals (§14.4; r4). For EP 724, hand-score unequal eligible dwell counts across terminals (one eligible 10 h dwell at one terminal and two eligible 20 h dwells at another: system mean 16⅔ h, not the 15 h average of terminal means), a run-through car, and a partial-week release with a later complete restatement; check the system denominator, both as-of results and outcome eligibility under the committed §10 rule. Render two separate-track Form 71 reports with 7 and 11 movements and a combined count of 18 under one crossing ID: preserve all three records, credit 18 at combined support, and refuse an unsupported attribution of all 18 to one carrier. Exercise a shared-track reporter and an Item II.1.E weekly count with empty daily fields. Then revise the 7 to 9 without refreshing the combined row: the old cut keeps the proven sum, and the later cut refuses to equate 18 with the latest components (§11.4 step 4; r4). Plant a per-track/route substitution, Class I Form 55 county allocation, and a private price field. Parse byte-identical real and synthetic payloads and verify distinct admission eligibility on cold and warm paths. Rewrapping a sealed fixture as a real Monitor outcome must fail. |
| PO-GEN-4 | **DESIGN** · Unrelated draws and storage reuse leave the intended stable draw addresses unchanged. | Insert an unrelated draw and recycle a slot. Compare keyed samples and receipts across both changes. |
| PO-GEN-5 (amended r2) | **DESIGN** · Independent truth and conflict witnesses are evaluator-owned. Count eligible mechanism families before scoring. | Substitute a candidate equation or fitted parameter set, enroll a reseeded or renamed family, and omit the intervention sign contrast where required. Manifest verification refuses the affected claim and reports the eligible family count. |
| PO-GEN-6 | **DESIGN** · Replays, failures and withdrawals preserve cluster identity and spending. Replacement draws follow only the frozen evaluator-side validity rule, and the coverage receipt reports issuance and usefulness with conditional coverage (§14.6). | Retry after interruption, submit duplicate cluster material, and advance after an inconclusive request. Check ledger and denominators. Submit a candidate that suppresses difficult cases and one that returns vacuously wide intervals; both fail. Replace a draw after a candidate failure; admission rejects it. Verify a retired replay against its seed and roster commitments. |
| PO-GEN-7 (new r7; DR A-06) | **DESIGN** · The TF-E validator admits only proposals that pass every `AdmissionCheck`, and an admitted mechanism is scored only on fresh sealed addresses committed in a `HeldOutMechanismSet` before candidate intake. | Plant a proposal that creates cars to meet bunched demand, one that edits an already delivered dwell report, one whose mirror marginals leave their registered envelope, and one already used in discovery; each is refused or retired. The demand-bunching mechanism of §14.4 is admitted, and it enters the held-out set only for candidates that never saw it in discovery (a confirmation roster containing it for the candidate it was found against is refused, RC-852). |

| Gate | Claim and threshold | When |
|---|---|---|
| GATE-GEN-SEAL | **TARGET** · All access and topology admission fixtures pass, and each planted escape is detected. Report the exercised access paths and seed denominators. Each topology family is isolated and sealed by its own receipt before its first sealed run: BD-0330 files the generated family's, and BD-0084 the Roadbed-derived family's with BD-0067's `ProjectionReceipt` case (r7, DR EX-02; was "Filed by BD-0084 as the seal and custody receipt before any sealed run"); fail: no sealed run of that family (held register text adopted, r4) | Before M1 sealed runs |
| GATE-GEN-COVERAGE | **TARGET** · Known answers on ≥200 distinct worlds with declared independent clustering. Nominal 90% intervals achieve 80–97% coverage on the §14.6 eligible-target denominator (r6), the required issuance and decision usefulness at each registered identifiable scope, with regime-level denominators (§14.6). Report refusal and ambiguity outcomes separately. | M1, before segment-flow claims |
| GATE-GEN-SHORTLINE | **TARGET** · A whole Shortline-1 trajectory runs through the ordinary desk registry and yields complete, matched-budget score evidence against the default and the exact small fixture oracle (on `gen:shortline-mini/v1` as frozen in §14.4). The receipt cites the `fx-flat-1` yard spec digest pinned in the world card, the same one GATE-YARD-1 cites (r3). Mutation: substitute a different but valid flat-yard spec while keeping the Shortline world name; the gate must refuse the mismatched receipt. Test Track signs this world-side result from the same integrated run that GATE-GYM-SHORTLINE consumes, and GATE-GEN-SEAL is its pre-run check. Pass: feeds GATE-GYM-SHORTLINE; fail: no M1 exit (held register text adopted, r4) | M1, after the sealed trajectory (BD-0175) |
| GATE-GEN-INDEPENDENT (amended r2) | **TARGET** · Each proposed BET-7 physics-benefit claim has at least two eligible, separately committed reference mechanisms and a sealed out-of-regime paired comparison against each (was "a sealed independent family exists"). Include the wear/crack interaction sign change where relevant. File the mechanism roster and receipts for §18.11 to adjudicate the cost claim; the on-fail disposition belongs to §18.11 | Before the §18 benefit claim |
| GATE-GEN-ADVERSARY (new r7; DR A-06) | **TARGET** · For each policy qualification that claims robustness to missing mechanisms: an adversary campaign under a registered `AdversaryBudget`, PO-GEN-7 green, and the policy scored on fresh held-out TF-E addresses of mechanisms unseen in its discovery, through §28's rotation (D8 §28.8, PO-ARENA-13). Report admitted, refused and reversing proposals, the decision differences and the budget. Pass: a robustness receipt scoped to the admitted mechanisms and budget. Fail: the reversing mechanism is filed with its paired worlds, and the qualification is restricted to the families on which it holds | M5 (discovery rehearsal at M4) |

| Kill | Trigger | Binding fallback |
|---|---|---|
| KILL-GEN-1 (was B4 KILL-B4-05; amended r2) | **TARGET** · On registered comparable supports, a rendered distribution fails its realism diagnostic, including B4's KS \(D>0.15\) for a comparable continuous marginal. Apply the registered discrete and clustered tests (pre-registered statistic and uncertainty). A planted decision-relevant joint shift that escapes the registered diagnostics and decision test also triggers the BET-6 kill (§14.4 joint-information check). | Retune on discovery data. Require mutation potency and fresh comparable evidence before reopening the affected qualification scope (was "hold back the affected synthetic qualification result until the diagnostic passes on fresh support"). Keep unmatched real joint support explicit. |
| KILL-GEN-2 (was B5 KILL-MIRROR-1; ID-26) | **TARGET** · Mirror accumulation and rendering exceed 30% of measured episode compute on the registered workload (B5's 30% rule). Report core-seconds and volume by operator and episode. | Cache exogenous transforms and materialize policy-dependent operators at their actual cadence from each arm's committed prefix (§14.4). Require output and delivery parity, then remeasure. |
| KILL-GEN-3 (new r7; DR A-06) | **TARGET** · Over two M5 campaigns, either no admitted TF-E proposal differs from a parameter variant or reseed of an existing family (the adversary only re-finds known knobs), or more than 10% of admitted proposals are later found to violate an `AdmissionCheck` on audit (the validator is not trustworthy). | Stop the adversary programme for that scope; keep TF-A…D and the mandatory perturbations. A validator failure also voids the affected robustness receipts until a re-audit. |
| Pointer to KILL-YC-2 (not a definition; registered once in §21.9, §40.5 #4; reworded r2 so the validator's multi-definition check reads it as a pointer) | Coverage, issuance or usefulness remains out of band after the one fix cycle (§14.6). | See §21.9. |
| Pointer to KILL-PHYS-GYM (not a definition; registered once in §18.11, §40.5 #3; reworded r2, as above) | The BET-7 falsifier (D1 BET table): after M2, the physics-informed policy does not beat the empirical-card policy by ≥ 5% expected cost out of regime in ≥ 2 truth families that share no equations or fitted parameters with it, and one family reverses the sign of the wear and crack-growth interaction (C-B6-01). §19 runs the test; §14 supplies the families (GATE-GEN-INDEPENDENT). | See §18.11: remove the runtime physics link for that claim; retain offline explanation and the empirical baseline. |

### 14.10 OPEN items

| ID | Owner | Decision rule | Default |
|---|---|---|---|
| OPEN-GEN-1 (from B6 OPEN-B6-11) | Test Track and independent evaluator | Freeze each enrolled TF-D mechanism's code and read-set after its own signed independence review and a hand-run action-response case (r2: TF-D is a class of ≥ 2 mechanisms for BET-7). | No physics-benefit qualification until accepted. |
| OPEN-GEN-2 | Test Track and Rule Book | Admit each mirror version after its dated instructions and independent filing fixture resolve support, exclusions, masks and publication semantics. | Unverified operator versions run as discovery fixtures. |
| OPEN-GEN-3 | Yard Check and Test Track | Freeze nominal coverage, cluster counts by regime, refusal denominators and discrepancy tolerances before the first confirmation draw. | Use §14.6's design nominal level and mark unpowered scopes unqualified. |
| OPEN-GEN-4 (**resolved r3**) | Roundhouse and Train Sheet | Fix Shortline-1 close horizon and smallest enumerated oracle scope after a default e2e run exercises maintenance, recovery and a genuine close. **Resolution (r3):** the mini scope is frozen in §14.4 "Shortline-1-mini: the frozen oracle instance", which covers the enumerated desks, the action sets after the legal mask, the horizon and terminal rule, regimes, scorer, enumeration budget and known-answer fixture. A §14 bead files it ahead of BD-0170 (note for §45). The Shortline-1 close horizon is §27.10's: 10-year scoring episodes with monthly closes, plus the 2-year continuation. The e2e-run condition became that subsection's reopen trigger, because BD-0170 cannot wait for the e2e run. (Was: an open decision with a provisional default world card; BD-0170 had no frozen scope.) | Keep the whole company trajectory. Label oracle comparisons with their exact subproblem scope. Until the §14 bead lands, BD-0170 does not start |
| OPEN-GEN-5 (new r7; DR A-06) | Test Track with the independent evaluator | Choose the TF-E adversary's search method (agent-driven proposal, structured search over a registered mechanism grammar, or both), its budget and the validator's reviewer roster, after the M4 discovery rehearsal shows which finds admissible reversals per unit of budget. | Agent-driven proposals with a human-reviewed validator; no robustness receipt before GATE-GEN-ADVERSARY |

## 21. Yard Check: calibration, identifiability and the truth signal

### 21.1 Doctrine

- **DESIGN** · Free data identifies functionals, not the field. Request a quantity and its decision tolerance. Let identifiability analysis determine the resolution that the evidence can support.
- **DESIGN** · Keep likelihood identification, prior-assisted precision, and measured transfer skill as distinct report fields. Allow refusal of a detailed quantity while returning an aggregate or a decision interval with its witness.
- **DESIGN** · Each canonical outcome group has one role for the scored artifact under the Waybill `RolePlan` (§7.2, §11; r4, was cited as §7.3; was "Every source has one role per method version", which forbade the seasonal-naive EP 724 comparator; r2). Record parity, blinded public comparisons (holdout validation), prospective scores, synthetic known answers and partner holdouts each support a specific claim type (§39.2). Enforce the claim type at construction and at the claim boundary, not only in its display label.
- **DESIGN** · Check physical balances and fit aligned extensive quantities and inventory boundaries to their identities before deriving ratios. Publish the evidence cut, definitions, residuals, uncertainty and unexplained gaps. Derived ratios follow the balance checks. Reserve partner reconciliation for authorized comparisons with operating records (ID-40, MF-1; was "Reconcile extensive quantities … Derived ratios follow reconciliation").
- **DESIGN** · Scope validation by estimand × support × vintage × evidence role. Keep integrated operational results `reality: no-claim` until their binding inputs and outcomes qualify (B8 CF-05).

### 21.2 Brenner verdicts and available evidence

| Item | Final disposition | Mechanism or limit | Anchor |
|---|---|---|---|
| B4 H-001, uniform segment calibration | **DESIGN** · Refuted as stated | Test single-carrier main lines with fresh points as a restricted regime. Give shared and sparse regimes their own scopes. | B4:141–146, 665–675; B8 §1.4 |
| B4 H-002, system-level only | **DESIGN** · Refuted as stated | Preserve public crossing points, eligible corridor and yard functionals, and county inventory support. Carry the operational-product branch to H-008. | B4:148–153, 668–676; E068 |
| B4 H-003, functional lattice | **DESIGN** · Confirmed-provisional, amended | Require likelihood null-space or feasible-perturbation evidence across admissible forms. Report prior-assisted contraction separately. | C-B4-01; B8 §1.4 |
| County Class I GTM | **DESIGN** · Downgraded | Ship inventory-allocated fuel first. GTM stays `Estimated` pending scale and independent county-level transfer tests. | C-B4-02; B8 §1.4 |
| B4 H-005/H-006, learners/rules | **DESIGN** · Refuted as sole objects of record | Use learners as cross-fitted covariates where useful. Use one-sided physical/regulatory rules with empirical observation errors as the working baseline. | B4:180–209, 669–675; B8 §1.4 |
| B4 H-007, joint Fieldbook | **DESIGN** · Active | Build a challenger that exchanges joint infrastructure and flow configurations. Promote it after independent regime and decision-gain tests. | B8 §1.4 and DR-4; C-B4-03 |
| B4 H-008, partner necessity | **DESIGN** · Active | Decide per product at month 9. Score any incoming partner territory as an untouched regional holdout first. | B4:1164–1186, 1209; B8 §1.4 |
| Form 55 | **FACT** · Class I system × month marginal | The Class I records in the inspected 2025 view report a headquarters county. | E085 as corrected by MOR_CASE ERR-2; B4:275; CF-09 |
| EP 724 | **DESIGN** · Week 0 archive | Freeze the old workbooks and mirror/portal overlap while crosswalking the change. | E086; B8 §1.4; spine §9 |

**FACT** · A BNSF 2025 R-1 probe multiplied Schedule 720 A–D track-mile bins by their mean densities and compared the result with
Schedule 755 gross ton-miles (GTM). B4 reports approximately 1,119,874 versus 1,119,893 million GTM, a residual of −0.0017%,
or about 0.002% in magnitude. This is a one-workbook parity result. B4 also found about a 3.3% gap between BNSF's
Form 55 freight train-miles and Schedule 755 train-miles for 2025. The filing-scope explanation remains open.
(B4:278, 308–312, 391–394; E087.)

**FACT** · B4 counted at least 19,233 mi of Class I-owned US main line shared with another Class I in its NARN probe
(B4:281, 340–344). On those spans the NEI construction assigns equal carrier shares before fuel allocation,
and the R-1 carrier totals are system constraints. EIS documents supply some localized public anchors.
(B4:294–305, 822, 843–848; E095; C-B4-02.)

#### Resolution lattice

**DESIGN** · Each `Functional` binds a mathematical quantity to an extent, a time support, an operator scope,
a directional scope, a population and a vintage. Extents form a partial order when the plan has a valid aggregation map.
A segment trajectory can contribute to a corridor rollup or a county rollup, which can cross each other.
A crossing is a point evaluation. A histogram is a distributional projection that loses locations.
A system-month marginal and an annual density map are incomparable until an admitted operator relates them.

| Axis | Candidate supports | Rules for moving across supports |
|---|---|---|
| Space | Crossing point, physical track, route segment, named terminal, corridor, county/state or comparable jurisdictional extent, reporting system. | Use dated span weights and coverage. Derive county quantities by clipping traversals. Treat alternatives with different geographies as distinct queries. |
| Time | Observation window, week, month, year and explicit vintage intervals. | Roll up additive measures across aligned periods. Preserve inventory balances and release definitions. A spatial annual estimate plus a system monthly profile supplies a scenario assumption for space × time. |
| Operator | One operating carrier, rights-defined group, all operators, or as-reported system. | Distinguish owner, holder of rights and actual traffic. Aggregation over operators can be identified when a split is refused. |
| Traffic | Direction, train type and load status, all-direction total, type distribution. | Additional marginals can constrain class totals. Route-level gross, track-average density and net payload are distinct measures. |
| Statistic | Count or extensive mass-distance, rate, interval-censored tier, density class, rank and decision value. | Derive rates from aligned numerators and positive denominators. Report a set of bins or a partial order when a threshold is crossed. |

**DESIGN** · A request carries tolerances and admissible rollups. Compute identification and transfer at the requested support,
then search downward only along valid maps. Emit the finest supported result within the tolerances. If several incomparable
supports qualify, return their separate values and state the unresolved spatial or temporal comparison to the caller.
Sampling one point inside a segment can constrain the segment only under a dated match and transfer argument.

| Requested functional | Public treatment and attainable scope | Evidence or prerequisite |
|---|---|---|
| Posted railroad totals and density histograms | **DESIGN** · Reproduce system-year GTM, train-miles, car-miles, hours, or the histogram at their reported definitions. A posted cell can be `Verified · Record`; any `World` claim is scoped to independently supported quantities. | R-1 700/702/720/755, B4:705–712, 763–770, 972–1000; E087. |
| Class I train-miles by month | **DESIGN** · Reproduce or predict the system-month report. Use the HQ label for reporter identity. | Form 55 `8wvp-gjhh`, ERR-2; scope parity with R-1 as its own comparison (ID-40). Never a county or corridor baseline (MF-6). |
| Crossing-point trains/day | **DESIGN** · Admit the stated point count and its as-known vintage. Use as a noisy, potentially copied observation. | Form 71 current/history or TC GCI, B4:270–274, 282, 357–363. |
| Annual segment trains/day or gross tonnage | **DESIGN** · Candidate validation on explicitly qualified support. Start with R-SC, default to Estimated elsewhere, and apply both segment-flow KILLs. Total flow uses all operators and directions unless the functional says otherwise. | Fresh crossing support, independent EIS or admissible audit, Form 54 sampled regime, Test Track and identifiability. |
| Density class and corridor ranking | **DESIGN** · Validate only on passed sampled support. Report robust class or rank where it is stable over admissible variants. Use OD-05's density class for public segment publication, subject to gates. | Track basis, independent holdout and threshold stability. A width in continuous MGT alone cannot certify the class. |
| County Class I fuel and GTM | **DESIGN** · Publish inventory-allocated fuel with source and activity vintages where inversion qualifies. County GTM is Estimated until scale and transfer clear. | §21.4, C-B4-02. |
| Named-yard weekly dwell and system speed by type | **DESIGN** · Score at the named and dated series support. Extend to another yard only on its own evidence. | EP 724, about 70 named yards in the B4 probe, prospective score and crosswalk (B4:277, 353–355). |
| O-D flow and gross conversion | **DESIGN** · Admit public masked BEA-region × commodity × year samples with design uncertainty. Gross up and route with an explicitly conditional model. | PUWS, CARSSTATE and Freight Commodity Statistics (E088; R5:255–265). |
| Canadian support | **DESIGN** · Treat 2023-update TC GCI points as dated, StatCan 23-10-0216 as monthly carloadings and 23-10-0062 as annual province-level O-D. Freeze the stale Canadian weekly series at its known endpoint. | E089; B4:280, 282, 357–363; R5:226–238. |
| Mexican support | **DESIGN** · Admit reported operator-month tonnes and tonne-km, and released main O-D tonnes on their original support. Treat corridor-routing closure as a hypothesis. | E090; B4:519–524, 659; R5:243–251. |
| Shared-track carrier shares | **DESIGN** · Refuse an inferred split from rights and NEI. A directly cited localized EIS statement can be represented as reported at its own scope. | C-B4-01/02; B4:822, 843–848; E095. |
| Direction, fine train mix and time-of-day | **DESIGN** · Default refusal for detailed directional requests. Mark explicitly requested model scenarios Estimated and state the load/empty or service assumptions. | B4:728–736, 820–824, 987–991. |
| Hidden infrastructure and yards | **DESIGN** · Siding length stays Estimated on public data. Bound track class and control implications conditionally. Use grade with geography and conflation QA. Refuse authoritative block layout or calibrated yard capacity from these marginals. | §13 Fieldbook; E091, E092; B4:828–834. |
| Car, gateway, and condition detail | **DESIGN** · Public data supplies coarse regional demand and candidate facilities. Car-event timing, reliable car-level ETA, precise gateway allocations and maintenance state require separate appropriate evidence. | E067, E068, E092; H-008. |

**DESIGN** · Regime labels follow B4:719–726. R-SC is a US single-Class-I main-line candidate with a vintage-corrected
crossing at least once per 10 mi and dated, admissible county support. An inventory proxy alone gives no independently
validated county GTM there. R-SH is shared Class I track, R-NC is sparse or absent usable crossings, and R-SL is Class II/III.
Use R-CA and R-MX for the distinct Canadian and Mexican reporting regimes. Permit multiple tags and report intersections.
Crossing freshness, track versus route convention and the sampling process remain explicit inside each regime.

### 21.3 Data model

**DESIGN** · `frr-recon::ident` owns the functional query and its identifiability report. `frr-flow` owns the traffic-field
estimator and its posterior ensembles (ID-36); `frr-recon` consumes it. Yard Check owns the typed comparison receipts.
`RolePlanId`, snapshots, source slices, visibility cuts and lane closure are Waybill/Gauge types. Roadbed owns segmentation
and support maps. §39.2 owns `ClaimType` (`KnownAnswer`, `Parity`, `ValidatedScoped(Holdout | Prospective)`,
`Reconciliation { partner }`, `Performance`). Every receipt uses those claim kinds and the §8 admission contract.
Rust sketches shown here declare the objects specific to Yard Check.

```rust
pub struct Functional {
    pub definition: FunctionalDefinitionId,
    pub support: Support,
    pub vintage: Vintage,
    pub population: Population,
    pub unit: UnitId,
    pub about: About, // D2 §7: Record | Rule | World (r5; was the undefined `ClaimAbout`)
    pub tolerance: FunctionalTolerance,
    pub allowed_rollups: Vec<SupportMapId>, // §12
}

pub struct Support {
    pub spatial: SpatialSupport,
    pub temporal: ValidWindow, // D2 §6.3, half-open (r5; was the undefined `ValidTimeRange`)
    pub operators: OperatorScope,
    pub direction: DirectionScope,
    pub segmentation: Option<SegmentationId>, // §12
}
// Defined r5 (CO4-I6-3).
pub struct Population { pub rule: Digest, pub gauge: PopulationRef }   // registered eligibility rule; D2 §7's population
pub enum OperatorScope { All, Only(Vec<PartyId>), Excluding(Vec<PartyId>) }   // PartyId: D3 §12.5
pub enum DirectionScope { Both, WithIncreasingS, AgainstIncreasingS }
pub enum ModelError { OutsideDomain, UnadmittedSource(SourceSliceId), Numerical { detail: String } }
pub struct SparseObservationJacobian { pub rows: u32, pub cols: u32, pub entries: Vec<(u32, u32, f64)>, pub col_units: Vec<UnitId> }

pub trait ObservationModel {
    fn spec(&self) -> &ObservationModelSpec;

    fn log_likelihood(
        &self,
        state: &AdmissibleState,
        data: &ObservationSlice,
    ) -> Result<f64, ModelError>;

    fn local_information(
        &self,
        state: &AdmissibleState,
        data: &ObservationSlice,
    ) -> Result<Option<SparseObservationJacobian>, ModelError>;
}

pub struct ObservationModelSpec {
    pub model: ModelFormId,
    pub sources: Vec<SourceSliceId>, // §11
    pub support_map: SupportMapId,
    pub response: ResponseDefinitionId,
    pub error_and_sampling: ErrorModelId,
    pub nuisance: NuisanceDomainId,
}

pub struct IdentifiabilityReport {
    pub requested: Functional,
    pub cut: EvidenceCutId,
    pub admissible_models: ModelSetId,
    pub likelihood: Vec<LikelihoodCheck>,
    pub prior: Option<PriorDiagnostics>,
    pub verdict: IdentifiabilityVerdict,
    pub alternatives: Vec<ClaimRef>, // §8, each at its own support
    pub decision: Option<DecisionInterval>,
    pub separating_measurements: Vec<MeasurementStudyRef>, // §24
}

pub struct LikelihoodCheck {
    pub model: ModelFormId,
    pub feasible_range: Option<QuantityBounds>,
    pub compatibility: CompatibilityReceipt, // Feasible(witness), ProvenEmpty(certificate), or Unresolved (r2)
    pub rank_and_scale: Option<RankDiagnostics>,
    pub tolerance: LikelihoodToleranceId,
    pub search_status: BoundStatus,
    pub equivalent_pair: Option<RestrictedWitnessRef>,
}

pub enum CompatibilityReceipt {          // defined here (r2); one per LikelihoodCheck (§21.4 ident step 3)
    Feasible { witness: RestrictedWitnessRef },          // a state satisfying every admitted observation operator
    ProvenEmpty { certificate: InfeasibilityCertRef },   // a checked proof that this form admits no compatible state
    Unresolved { budget: BoundStatus },                  // search stopped without a feasible incumbent or a proof
}
// InfeasibilityCertRef: the content hash of an InfeasibilityCertificate below (r4; was "an opaque versioned reference").

// Load-bearing ident types (r4; R3 fresh-eyes §1.1 #3 and #6, BD-0153). Tolerance defaults: §21.4 "`ident` algorithm".
// QuantityValue is a fixed-point value with its UnitId under §36, the `Q` of Gauge's ClaimValue<Q> (D2 §8.2);
// QuantityInterval and QuantityTolerance (ParityCheck) are a pair of them and a non-negative one.
pub struct AdmissibleState {               // one configuration inside the declared compatible set (as-of step 2)
    pub model: ModelFormId,
    pub extensive: Vec<(SupportCellId, QuantityValue)>,  // aligned extensive state: car counts, loads, gross mass-distance, train-miles
    pub nuisance: Vec<(NuisanceId, QuantityValue)>,       // weights, vintage, convention and selection inside the spec's NuisanceDomainId
    pub matches: Vec<(ObservationKey, MatchAlternativeId)>, // one admitted alternative per ambiguous record match
    pub topology: Option<ContentHash>,       // a discrete topology alternative, when the model form admits one
}
pub struct ObservationSlice {              // the admitted rows one ObservationModel reads at one cut
    pub cut: EvidenceCutId,
    pub source: SourceSliceId,             // §11; its role is checked against the RolePlan before the read
    pub rows: Vec<RecordCellRef>,          // typed cells with unit, rounding interval, mask and revision
    pub copy_groups: Vec<GroupingKey>,     // shared-batch lineage: errors within a group are correlated, so R is not diagonal
}
pub struct FunctionalTolerance {           // the resolution at which `ident` must separate values of the functional
    pub resolution: QuantityValue,         // in the functional's unit
    pub decision: Option<DecisionComparisonId>, // a registered decision threshold, when the functional feeds one (§24)
}
pub struct LikelihoodTolerance {           // addressed by LikelihoodToleranceId
    pub max_loglik_drop_millinat: u32,     // compatible: log-likelihood within this of the profile maximum (default 500, i.e. ε_L = 0.5 nat),
                                           // applied to the maximum's checked bounds [L, U] by §21.4's direction rule (r5)
    pub hard_rows: Vec<RecordCellRef>,     // rows that must hold within their rounding interval (identities, printed cells)
    pub semantics: RegionSemantics,        // r7 (DR E01; CO7-I1-1): D2 §8.2's statistical meaning of the compatible set. Default
                                           // `Sensitivity(SensitivityDomain { rule: LikelihoodDrop { max_drop_millinat: 500, .. }, .. })`,
                                           // a sensitivity domain with no coverage claim, whose drop must equal the field above
                                           // (checked at construction); a `Confidence(ConfidenceRegion { level, target,
                                           // construction, assumptions, calibration })` only with its calibration receipt (§21.4)
}
pub struct QuantityBounds {
    pub lower: Option<QuantityValue>,      // None: open side
    pub upper: Option<QuantityValue>,
    pub basis: BoundBasis,
}
pub enum BoundBasis {                     // r7 (DR E01): certifies the numerical enclosure over the supplied region only, never
                                          // why the truth lies in that region or with what probability (`LikelihoodTolerance.semantics`)
    Certified { certificate: ContentHash },   // a checked enclosure (interval or dual bound) produced and checked as below
    Enumerated { states: u64 },               // a completed finite enumeration of the compatible set
    ConservativeApprox { rule: MethodCardId }, // an admitted conservative approximation
    WitnessesOnly,                            // attained by feasible witnesses; the outer range is not established
}
pub enum BoundStatus {                     // was prose only (r4); like BoundBasis, a numerical status over the supplied region (r7)
    Certified { basis: BoundBasis },       // basis is Certified, Enumerated or ConservativeApprox
    FeasibleOpenOuter { witnesses: Vec<RestrictedWitnessRef> }, // feasible states found; outer range unresolved
    Incomplete { reason: SearchStop, checked_outer: Option<QuantityBounds> }, // SearchStop: Budget | NoIncumbent | ModelUnadmitted
}
pub struct RankDiagnostics {
    pub whitened_singular_values: Vec<f64>, // operator on the feasible tangent space, whitened by admitted error, declared units
    pub numerical_rank: u32,
    pub relative_cutoff: f64,              // a singular value below cutoff × the largest is near-null (default 1e-8)
    pub near_null: Vec<ContentHash>,       // nominated directions; candidates only until verified through every operator (D2 §7.3)
}
pub struct InfeasibilityCertificate {     // what ProvenEmpty cites
    pub model: ModelFormId,
    pub problem: ContentHash,              // the complete canonical problem the Certificates rule (below) defines (r5; was
                                           // `slices: Vec<ContentHash>`, which could not bind domain, sides or branch rows)
    pub proof: InfeasibilityProof,
    pub producer: ContentHash,             // solver and version that found it; not trusted by the checker
}
pub enum InfeasibilityProof {
    Farkas { multipliers: Vec<(u32, i128, core::num::NonZeroU128)> }, // exact rational per indexed canonical inequality
                                           // (row, side and any branch constraint) at this proof node (r5; was keyed by
                                           // `RecordCellRef`, which cannot tell a rounding interval's upper side from its lower)
    Enumeration { states: u64, digest: ContentHash },      // every state of a finite compatible set fails a named row
    BranchAndBound { tree: ContentHash },                 // children cover each parent; each terminal branch carries a checked
                                                          // Farkas, interval-infeasibility or bound exclusion (r5)
}

// Objects behind Gauge's QualificationRef and ValidityDomainRef (D2 §6, §8.6; r4, I1 hand-off).
pub struct Qualification {                // QualificationRef: the evidence a Calibrated, Validated or Qualified state cites
    pub row: YardCheckRow,                 // claim kind, functional scope and verified evidence receipt
    pub method: MethodVersionId,
    pub domain: ValidityDomain,
    pub gate: Option<GateBinding>,         // when a gate governs the claim (r5, I1 hand-off CO5-I1-1 (a))
    pub monitor: Option<MonitorPlanRef>,   // D2 §10.4; an alarm suspends it for new uses only
}
pub struct ValidityDomain {               // ValidityDomainRef: where a claim or qualification holds
    pub support: Support,                  // spatial, temporal, operator, direction and segmentation scope
    pub population: Population,
    pub vintages: Vec<Vintage>,
    pub regimes: Vec<GroupingKey>,         // material regimes whose registered coverage floors were met
    pub lane: LicenceLane,                 // D2 §8.2
    pub excluded: Vec<GroupingKey>,        // tested-and-failed or uncovered groups, reported, never silently dropped
}
// A Qualification transfers to another support only along an allowed rollup (Functional.allowed_rollups) with its own
// evidence; a ValidityDomain never widens by display.
pub struct GateBinding {
    pub receipt: ContentHash,              // the §40.2 GateReceipt that admitted it
    pub use_decision: ContentHash,         // the committed §40.2 GateUseDecision (use_spec, request_subject, selected
                                           // receipts, verdict), which D2 §8.3's `verify_gate_use` checks before use (r5;
                                           // was the receipt alone, so a receipt for another use or subject could be cited)
}

// Likelihood identification only. Gauge renders the knowledge state through the fixed crosswalk in §7.3
// (Identified→Identified; Partial→Bounded, or PriorAssisted when a registered prior narrows the range;
// Unidentified→Unidentified with its witness; Unresolved→Unresolved with any checked outer bound).
// Prior contraction comes from PriorDiagnostics, never from this verdict.
pub enum IdentifiabilityVerdict {
    Identified,
    Partial,
    Unidentified,
    Unresolved,
}

pub struct PriorDiagnostics {
    pub prior_card: MethodCardId,
    pub variance_contraction: Option<f64>,
    pub sensitivity: Vec<PriorSensitivityResult>,
}
pub struct PriorSensitivityResult { pub alternative: MethodCardId, pub range: QuantityBounds, pub changes_decision: bool }   // r5

pub struct DecisionInterval {
    pub comparison: DecisionComparisonId, // §24
    pub difference: QuantityBounds,       // r5; was the undefined `ValueBounds`
    pub ranking_witness: Option<RestrictedWitnessRef>,
    pub status: BoundStatus,
}

pub struct HoldoutManifest {
    pub method: MethodVersionId,
    pub roles: RolePlanId, // §11
    pub fit_cut: EvidenceCutId,
    pub holdout: SealedSliceCommitment,   // defined below (r5)
    pub exclusions: Vec<GroupingKey>,
    pub upstreams: DependencyClosureId,
    pub eligible_population: Population,
    pub matching: MatchingSpecId,
    pub grouping: GroupingSpecId,
    pub metric: MetricSpecId,
    pub baselines: Vec<BaselineVersionId>,
    // The registered score rule binds the principal visibility cut (§6.3, MF-2), the eligible denominator,
    // group-level coverage floors, and the fallback or abstention loss on the enrolled cases.
    // Matching and grouping additionally pin physical-incident equivalence and each label's measurement lineage
    // (§21.4 enrollment; r3), so co-filed reports and copied inputs cannot count as independent evidence.
    pub rule: ScoreRuleId,
    pub budget: EvaluationBudgetId,
}

pub struct ParityCheck {
    pub definition: IdentityVersionId,
    pub inputs: Vec<RecordCellRef>,
    pub posted: RecordCellRef,
    pub recomputed: QuantityInterval,
    pub tolerance: QuantityTolerance,
    pub signed_gap: QuantityInterval,
    pub classification: ParityDisposition,
    pub discrepancy: Option<DiscrepancyRecordId>,
}

pub struct ProspectiveScore {
    pub registration: ForecastRegistration, // D2 §10.2 (r5; was the undefined `ForecastCommitment`)
    pub first_release: Option<RecordCellRef>,
    pub revision: Option<RecordCellRef>,
    pub joined_support: Support,
    pub baseline: BaselineVersionId,
    pub score: Option<ScoreValues>,
    pub disposition: ReleaseScoreDisposition,
}

// Was `ReconciliationReport` (ID-40, MF-1). One replayable report for a declared cut; each scored row carries its claim type.
pub struct YardCheckReport {
    pub method: MethodVersionId,
    pub cut: EvidenceCutId,
    pub definitions: MetricDefinitionSetId,
    pub roles: RolePlanId,
    pub parity: Vec<ParityCheck>,
    pub balance: Vec<BalanceResidual>,
    pub estimates: Vec<ClaimRef>,
    pub ident: Vec<IdentifiabilityReport>,
    pub qualification: Vec<YardCheckRow>, // §39.2 claim kind + functional scope + verified evidence receipt
    pub investigations: Vec<InvestigationCaseRef>,
    pub replay: ReplayWitness,
    pub review: Option<ReviewedAgainst>,
}

pub struct YardCheckRow {
    pub claim_type: ClaimType, // §39.2; Reconciliation { partner } only on a Private-lane partner receipt
    pub functional: Functional,
    pub receipt: YardCheckEvidence,
}

// Each variant has one validated constructor; the claim type is derived from the variant, never set freely.
pub enum YardCheckEvidence {
    KnownAnswer(ScopedScoreReceipt),       // §14 Test Track worlds
    Parity(ParityCheck),                   // record identities and pinned references
    Holdout(ScopedScoreReceipt),           // sealed out-of-family public holdout (ValidatedScoped(Holdout))
    Prospective(ProspectiveScore),         // registered before the target period (§10.2) (ValidatedScoped(Prospective))
    PartnerReconciliation(PartnerScoreRef), // M-P only, after admission (OD-11); never public
    Performance(BenchReceiptRef),          // §36 / MF-4 host and allocation
}

// Report support types (defined r5, CO4-I6-3).
pub struct QuantityValue { pub mantissa: i128, pub scale_pow10: i8, pub unit: UnitId }   // §36 fixed point; Gauge's `Q`
pub struct QuantityInterval { pub lower: QuantityValue, pub upper: QuantityValue }
pub struct QuantityTolerance { pub abs: QuantityValue }    // nonnegative
pub enum SearchStop { Budget, NoIncumbent, ModelUnadmitted }
pub struct SealedSliceCommitment(ContentHash);             // the sealed holdout selection, committed before any fit read (D3 §11.3)
pub enum ParityDisposition { Pass, Fail, Missing, Unsupported, ScopeDiscrepancy }   // GATE-YC-PARITY-01's cell dispositions (r5)
pub struct ScoreValues { pub crps_milli: Option<i64>, pub interval_score_milli: Option<i64>, pub covered: Option<bool> }
pub enum ReleaseScoreDisposition { FirstRelease, Restated, Missing, Late, Ineligible }
pub struct BalanceResidual { pub identity: IdentityVersionId, pub cells: Vec<RecordCellRef>, pub residual: QuantityInterval, pub class: Option<String> }
pub struct ReplayWitness { pub inputs: ContentHash, pub code: ContentHash, pub output: ContentHash, pub determinism: Determinism }
pub struct ReviewedAgainst { pub review: IndependenceReviewId, pub against: ContentHash }
pub struct ScopedScoreReceipt {
    pub manifest: ContentHash,             // the HoldoutManifest or Test Track world-card set scored
    pub functional: ContentHash, pub score: ScoreValues,
    pub enrolled: u32, pub scored: u32, pub missing: u32,   // the registered denominators
}
```

**DESIGN** · Claim types are enforced at the claim boundary. `YardCheckRow::claim_type` must equal the type implied by its
evidence variant, so a proxy inversion, an out-of-family public holdout and partner agreement cannot be interchanged by a
display rename. Public serialization rejects a partner-reconciliation label or receipt, and decoding re-applies the §8 scope
and role checks after deserialization. The GATE-EPI-7 claim lint (§7, §39.2) runs on the rendered report.

**DESIGN** · `BoundStatus` distinguishes certified bounds, feasible witnesses with an unresolved outer range, and incomplete
analysis. A feasible pair can disprove identification on its own. A search that finds no pair needs a certified bound,
a completed finite enumeration, or an admitted conservative approximation before it can certify identification.
Keep the restricted witness usable by an authorized reviewer. The outward report discloses only admissible aggregates,
ranges and separating-measurement descriptions.

**DESIGN** · Certificates (r4; R3 fresh-eyes §1.1 #6; r5, R5 review D item 3). The solver that finds a bound or an
infeasibility is not trusted. A `ProvenEmpty` receipt and a `BoundBasis::Certified` enclosure each have one validated
constructor, which runs the `frr-recon::ident` checker, a separate code path from the producing solver, before the receipt
exists. The receipt binds the checker version and the digest of the **canonical problem**: model form and domain, fit cut,
rounding and tolerance, the normalized hard rows, the discrete alternatives and any profile-threshold enclosure. A Farkas
multiplier indexes one canonical inequality, including its side and any branch constraint, never a bare `RecordCellRef`,
because a record cell cannot tell the upper side of a rounding interval from the lower side, a physical bound or a branch
row. The checker verifies sign, cancellation and contradiction against those rational rows in exact arithmetic; for an
enumeration it checks that the enumerated domain is complete and replays it against its digest; for branch and bound it
verifies that the children cover each parent and that every terminal branch carries its required checked bound or
exclusion. Replay re-runs the checker. An uncheckable proof leaves the form `Unresolved`, with any separately checked
bounds, never empty. BD-0157 adds two potency cases beyond r4's forged multiplier and missing certificate: a valid proof
substituted for a different domain, and a tree with individually valid leaves that omits a feasible branch; both must be
refused. The solver stack that `ident` calls (profile likelihood, constrained optimization) needs D9 §35.2's admission of
`fsci-opt` to `frr-recon` behind its offline solver boundary, which I6 adds (BD-0153); because every empty form and
certified bound is re-checked, no result rests on solver trust.

### 21.4 Algorithms and mechanics

#### As-of fit, balance checks and observation models

1. **DESIGN** · Freeze the evidence and segmentation versions and the §6.3/§11 visibility cut for the decision principal
   and for each baseline (MF-2; was "at the first-known cut"). Resolve candidates against Roadbed
   flow-change nodes including junctions, terminal limits, industry connections and border interfaces.
   Keep unmatched and multiply matched records with their dispositions. Hard joins need measured precision and defined support.
   A cell published before an anchor but delivered to the principal after it is ineligible for that principal's fit and replay.
2. **DESIGN** · Declare the compatible configurations. State includes annual gross tonnage, operator shares, direction and
   train mix, unknown weights, seasonal profile and infrastructure. Give each source its own noise, selection, reporting
   vintage and coverage model. Use separate operator shares for train counts and gross loads when train weights differ.
3. **DESIGN** · Track extensive car counts, loads and mass-distance before computing density or average train weight.
   At each typed terminal or interchange node, check `in − out − inventory change` with explicit source/sink adjustments.
   Account for loaded and empty cars, in-transit inventories and transfers across forecast periods. A month-end car count
   and a weekly dwell average cannot close a roll-forward by themselves.
4. **DESIGN** · Use a ledger of identities, uncertainty and observation residuals. Check each balance at its declared scope.
   A genuine correction or inferred omitted quantity has evidence and an interval. A plug that forces a residual to zero
   has no evidence. Gross errors open an InvestigationCase before committing the affected fit.
5. **DESIGN** · Run `ident` on the requested functional and on the proposed decision. Join the result to same-scope holdout
   or forecast receipts before promoting a claim. If a source release changes grain or clock semantics, retain the previous cut
   pending review.

| Yard Check level | Fit and output | Admission or failure |
|---|---|---|
| YF0 Parity (was R0; briefly F0) | Preserve printed cells and recompute known identities, rounding intervals and comparability declarations. | Complete the R-1 fixture suite and discrepancy register. A cross-source mismatch is recorded even when both records pass internally. |
| YF1 Linear balance fit (was R1 "Linear reconciliation"; briefly F1) | Fit extensive quantities to identities with weighted constraints, nonnegativity, and explicit nuisance/measurement error. Report pre/post residuals and covariance. | An unresolved gross error refuses commit at affected support. Report the bound on any quantity whose scope is incomplete. |
| YF2 Hierarchical field (was R2; briefly F2) | Model the log traffic field on the segmented line graph with breaks and robust observation errors. Fit competing forms and report whole configurations. | Produce computation diagnostics, `ident` results, synthetic and public checks. Rules plus empirical source errors are the default Fieldbook baseline. |
| YF3 Model-integrated (was R3; briefly F3) | Use PUWS-routed demand as a prior predictive, R-1 as a weight scale where permitted, and service simulation for dwell and speed. | Admit only frozen fit sources through the RolePlan. Evaluate a forecast on an independently reserved source in the same method version. |

**DESIGN** · These are Yard Check fit levels YF0–YF3 (renamed from R0–R3 so they cannot be read as Interlocking's R0–R5, and prefixed `YF` so they cannot be read as foils `F-nn` or pre-mortem paths, ID-53
authority rungs or as reconciliation, ID-40). Interlocking authority rungs are governed by §29.
For the linear-Gaussian diagnostic use
\(\hat{x}=x_0+\Sigma A^\top(A\Sigma A^\top+R)^{-1}(b-Ax_0)\).
Here \(x_0,\Sigma\) define the prior, \(A\) operates on aligned extensive state, and \(R\) encodes observation error
including covariance within copied batches. Use a constrained solution for feasibility. Register global residual
and per-source gross-error tests with their valid assumptions. A shared batch bias can propagate through several rows,
so a diagonal \(R\) needs justification.

| Observation in the fit, if assigned Calibrate | Forward expectation and likelihood issue |
|---|---|
| R-1 755 | Sum reporter-scope operator gross mass-distance or train-miles over applicable spans and time. Keep domestic and system reporting boundaries explicit. |
| R-1 720 | Use §14.4's pinned reporting population, carried category and applicable history. Sum track-miles and compute reported means on their registered support. A smooth approximation can help fit. Identification uses the actual category-history and rounding semantics, with unresolved history profiled or reported as unsupported. Parity can independently recompute the arithmetic on printed cells (r4; was "sum applicable track-miles by density bin", which binned current density). |
| Form 55 | Constrain reporter-month train-miles and the normalized monthly profile at system scope. Assign no row to a county movement sum. |
| NEI | Form the allocated fuel at the inventory method's activity, carrier and county support. Model the scale and normalization by the applicable procedure. |
| Form 54 | Separate the probability of a sampled incident location from the reported value given location. Fit track/route convention and gross-error allowance where the source and power support it. Model sampling by physical incident, and reporting by carrier within that incident (r3). **FACT (49 CFR §225.23(c), 2025 annual edition, read 2026-11-28).** In a rail equipment accident/incident involving joint operations, the railroad responsible for track maintenance and any other railroad directly involved each report on Form FRA F 6180.54, so one incident can yield several reports. **HYPOTHESIS (FRA Guide for Preparing Accident/Incident Reports, chapter 7, item 23, as cited by review r3; the PDF returned HTTP 403 to our fetch on 2026-11-28).** The tonnage item reports annual gross tonnage over the main track concerned. Pin the instruction vintage, and require track support or a checked conversion before a route functional is scored against it. Keep reporting disagreements and any unresolved convention. |
| Form 71 and TC GCI | Model point counts with source-specific scope, error, age and copy groups. Include link alignment uncertainty and a separate signal/speed observation channel. |
| EIS and WSDOT | Where a version explicitly designates these for fitting, use aligned base-year point/segment totals or interval-censored tonnage tiers. Reserve different sources for validation. |
| EP 724 | A service model projects both series with appropriate observation error. Speed by type is a ratio of sums, eligible line-haul train-miles ÷ train-hours (49 CFR §1250.2(a)(1); D2 §10.2's 200/7 mph fixture). Named-terminal dwell is D5 §17.8's carrier-method projection: pin the carrier method's start and stop events, exclusions, week assignment, yard membership, denominator and aggregation per method vintage before fitting, so no yard parameter absorbs a definition change. Fit or publish reconstructed EP 724 dwell only for supported carrier-method vintages (OPEN-YARD-2's default); elsewhere use raw physical dwell or a scoped forecast of the filed series (r4, CO3-op-3). |
| PUWS and commodity aggregates | Use design variance and masking for public O-D demand. Routing, empty returns, tare and locomotive mass are modeled transformations; compare routed distance on its own definition (T-YC-15, was B4 T-015). |
| StatCan and ATTRAPI | Carry jurisdiction-specific operator, service and O-D dimensions, units, reporting periods and release lags. Evaluate incomplete O-D coverage before interpreting closure. |

**DESIGN** · Why. Source definitions create both real ambiguity and apparent imbalance. For example, improving an annual
system GTM residual can leave the true spatial assignment worse. Fitting a ratio directly can obscure numerator and denominator
errors. Maintain the extensive ledger, and score each claimed functional on its own support
(B4:738–794; mining §20.1–20.3, lines 3955–4014).

#### `ident` algorithm and permanent counterexamples

**DESIGN** · Form a likelihood-compatible set for each registered admissible model \(m\). Use the delivered observations, units,
joint error structure, match alternatives and a pre-registered likelihood or observation-error tolerance. Include physically
and legally admissible nuisance values for weights, vintage, convention and selection. Record which restrictions come
from a rule or an independent observation and which come from a prior. A narrow assumed parameter box is visible in the report.

**DESIGN** · Authority (r4). This subsection is the authority for the identification procedure: the M1 scope and defaults
below, step 3's per-form combination rule (which retired the union of feasible ranges) and step 4's classification. D2 §7.3
is the authority for the verdict-to-knowledge-state crosswalk and for the δ and κ definitions, which step 5 and Appendix
E.6 cite. Fieldbook's certified identification (D3 §13.7) applies step 3's rule to infrastructure attributes.

**DESIGN** · M1 scope (BD-0153; r4, R3 fresh-eyes §1.1 #2 and #10). At M1, `ident` builds and tests the linear-Gaussian
diagnostic, exact linear-equality and interval rows, and finite enumeration over discrete alternatives. It runs them on the
permanent fixtures below, PO-EPI-6's sample-tie control and PO-YC-3's controls. It also runs them on the real-source
observation models whose interpreters and parity are in BD-0153's closure: R-1 Schedules 700/702 (BD-0040's residuals),
Form 55 at system × month, Form 71 point counts, both EP 724 series and NARN infrastructure (BD-0032). R-1 720/755 enter
through BD-0290's WP-07 interpreters (← BD-0032; BD-0153 ← BD-0290), which GATE-YC-PARITY-01 needs at M1 (r5, PARITY-01
carry-over; was "with an interpreter in that closure … (I6 hand-off)", written before I6 filed BD-0290). The NEI, Form 54,
EIS (counts and lineage classes), WSDOT, StatCan and ATTRAPI monthly-series (SRC-MX-003) interpreters are BD-0324's (WP-36,
M2; D3 §11.4 coverage table), upstream of BD-0185 and BD-0189, where GATE-EPI-2 first applies. PUWS's parser is BD-0032's at
M1, for GATE-ECON-3. BD-0324 adds every M2 holdout observation model, PUWS's included (r6b, R6 fresh-eyes #2; was "… are
WP-36's (M2)", which no bead built).
Step 6 is outside BD-0153. It runs in WP-36 once BD-0150's VOI is in the closure, and until then `separating_measurements`
lists measurement descriptions without a value.

**TARGET** · Default tolerances (drafter-chosen; OPEN-YC-8 freezes the registered values before preregistration).
Compatibility keeps hard rows within their rounding intervals and log-likelihood within ε_L = 0.5 nat of the profile
maximum, the value Fieldbook uses (D3 §13.7). This is a sensitivity domain with no coverage claim ("Region semantics"
below; r7, DR E01). A functional's resolution is its registered decision-threshold gap when it
feeds a decision. Otherwise it is the reporting resolution of the requested product: one printed unit for a parity cell,
one class for a density class, and 10% of the value for a continuous extensive quantity on positive support. A whitened
singular value below 10⁻⁸ of the largest nominates a near-null direction for step 2's verification.

**DESIGN** · Region semantics (r7, DR E01; CO7-I1-1). The ε_L = 0.5 nat compatible set is a `SensitivityDomain`
(D2 §8.2 `RegionSemantics::Sensitivity`) with no coverage claim. **FACT (arithmetic; D2 §7.3's worked values).** For an
exactly specified `Y ~ Normal(θ, 1)` the log-likelihood drop is (θ − Y)²/2, so 0.5 nat gives [Y − 1, Y + 1], ±1 SE, with
coverage 0.6826894921; a 95% construction needs ±1.959964 SE, a 1.920729 nat drop. A joint 0.5 nat region in d
dimensions has coverage P(χ²_d ≤ 1): 0.3935 for d = 2 and 0.1987 for d = 3. At Y = 1.1 every admitted θ is positive, so a
decision certified over the domain is "positive on this domain", not a calibrated sign decision.
- A certified enclosure (`BoundBasis`) proves the extrema over the supplied region and nothing about the region's meaning.
  Identification receipts and decision intervals carry the region's semantics, and the same numerical extrema under
  different semantics never produce the same claim label.
- A confidence-qualified identification or decision receipt consumes a `ConfidenceRegion` whose construction is valid for
  its functional, its joint selection scope (selection across several functionals uses the joint region or an explicit
  error allocation), its dependence (`ObservationSlice.copy_groups`) and its observation model. No generic χ² rule is
  assumed for a discrete or boundary parameter. A confidence label without a calibration receipt is refused with RC-201.
  Failing calibration changes the claim type; the sensitivity analysis stays available under its own label.
- Structural equivalence testing (step 4's `Unidentified` witness) stays independent of the region's semantics.
- **Fixtures (PO-YC-9; §6 "First" counterexample 1).** The exact Normal case recovers ±1 SE at 0.5 nat with coverage
  0.6826894921, and a registered 95% construction recovers ±1.959964 SE. A discrete parameter (θ ∈ {−1, +1}) and a boundary
  parameter (θ ≥ 0 observed near 0) refuse a generic χ² calibration. A joint 0.5 nat region in two dimensions reports
  coverage 0.3935, not 0.6827. A claim about two functionals at once uses their joint region or an explicit allocation
  (two marginal 95% regions support a joint claim at 90% by Bonferroni). Mutants that print a 95% label on the 0.5 nat
  domain, that give two regions with equal extrema but different semantics the same claim label, or that report a pair
  of marginal 95% regions as a joint 95% claim each fail.

**DESIGN** · Profile threshold direction (r5, R5 review D item 3). The profile maximum is known only through checked bounds
[L, U]. Use ℓ ≥ L − ε_L as the *outer* compatibility constraint, the safe set to search for extrema, and require a
hard-feasible witness with checked ℓ ≥ U − ε_L for *membership*. Exact enumeration may make L = U. BD-0157 plants a
profile incumbent at −1 against a true maximum of 0 with ε_L = 0.5: taking the incumbent as the maximum would admit it,
and the incumbent must not certify membership. The exact linear and finite fixtures already in BD-0153 and BD-0157 prove
this contract without widening M1's solver scope.

1. **DESIGN** · Test the observation Jacobian or linear operator on the feasible tangent space. Whiten using the admitted
   measurement error and scale coordinates in the declared units. Seek a null or nearly null perturbation that preserves
   observed rows and changes the functional beyond tolerance. In the linear equality case, test whether its row lies
   in the row space after admissible constraints. Track singular values, scaling and selected directions.
2. **DESIGN** · For discrete topology, censoring, masks, multiple modes or nonlinear response, bound the requested
   functional over the full compatible set using feasible perturbations, profile likelihood, constrained optimization or
   finite enumeration. Verify a proposed equivalent pair through all released observation operators. Report outer bounds
   or unresolved status when a search is incomplete.
3. **DESIGN** · Check a feasible state against all admitted observation operators before certifying identification or a
   decision (`CompatibilityReceipt::Feasible`). Carry a proof for each excluded empty form (`ProvenEmpty`). An unresolved
   form (a timeout with no feasible incumbent) remains in the certification scope, with any checked outer bound. If every
   form is incompatible, return `Unresolved` with a scoped conflict InvestigationCase. Preserve per-form ranges and compute
   paired decision differences and requirement checks on the same states. Test resolution across all forms still in scope:
   use the largest checked upper endpoint minus the smallest checked lower endpoint, or the registered categorical
   equivalent, so two narrow, separated per-form ranges never support one narrow answer; an open side can prevent
   certification (r5, R5 review D item 3). Label any enclosing display interval (its interior can hold values no
   admissible form attains). Return a reversal witness and a supported aggregate or range when the ranking varies, and
   refuse a point recommendation at that resolution. Two exact point forms separated by more than tolerance must refuse a
   point answer even though each form has zero internal width (BD-0157). (Was: "Union the feasible ranges over admissible
   forms…"; an empty compatible set made "every feasible state agrees" vacuously true; r2.)
4. **DESIGN** · Classify against tolerance, keeping three cases apart (D2 §7.3; r4, I1 hand-off of review A item 3).
   `Unidentified` needs a structural witness: admissible configurations that induce the same joint observation law at the
   registered support, verified through every admitted operator with its masks and selection, and that differ on the
   functional beyond tolerance. A range that is wide or insufficient at the realized sample, with no structural witness,
   is `Partial`. Inadequate analysis, an unfinished search or incompatible evidence is `Unresolved`, with any checked outer
   bound. Use the same checks for any rollup. PO-EPI-6's sample-tie control (`Normal(θ, 1)` with θ ∈ {−1, +1}, observed at
   0) yields `Partial` at a functional tolerance below 2, and a mutant that treats the tie as structural fails. (Was:
   "`Unidentified` for demonstrated structural ambiguity", which a likelihood tie at the realized sample could satisfy.)
5. **DESIGN** · Report prior-assisted contraction in a separate field. One diagnostic from B4 is
   \(\delta=1-\operatorname{Var}_{post}(f)/\operatorname{Var}_{prior}(f)\) for a declared prior/model pair; it is
   `PriorDiagnostics.variance_contraction`, and κ = √(1 − δ) is the separate standard-deviation ratio (D2 §7.3).
   For the linear diagnostic use posterior precision \(Q+H^\top R^{-1}H\). Vary prior scale, location,
   correlations and plausible form. B4's 0.25 and 0.75 contraction thresholds can inform experiment triage.
   They grant no likelihood identification. Register each prior used.
6. **DESIGN** · (M2, WP-36; outside BD-0153.) Offer separating measurements through §24 Train Order. Estimate value under attainable precision,
   delivery delay, coverage and cost. Show how the measurement cuts the feasible set and how it could affect the decision.
   Use a typed evidence refusal from the registry when a detailed request is unresolved (CF-07).
   **r7 (DR E14).** Each offer is a D8 §27 `MeasurementAction` (I5), so a policy can choose it at its real cost and report
   clock. Its value is computed on the strongest belief object the evidence supports (D8 §27.8 `BeliefObject`, I5): a
   `ProbabilisticLaw` gives an EVSI; a `LawFamily` gives the range of EVSI over the family; a `SupportSet` gives the
   reduction of the decision interval or regret range, with no probability weights invented. A `Partial` or
   `Unidentified` verdict therefore offers a support-set value, never a weighted mean over arbitrary members. The
   offer reports sampling precision, model-form uncertainty and unresolved support separately, and a measurement that
   reports after the decision's cutoff has no decision value for that decision. Fixture: an irrelevant extra support
   member leaves a support-set offer's value unchanged, and a delayed report loses its value when it arrives after the
   cutoff.

**DESIGN** · Permanent fixture 1, prior-correlated coordinates (C-B4-01). Let \(X,Y\) each have prior variance 1,
with correlation 0.99. Observe \(X\) with independent error variance 0.01. The marginal posterior contraction for \(Y\)
is \(0.99^2/1.01 \simeq 0.9704\). At observation zero, moving both prior means by one prior SD shifts the posterior mean
of \(Y\) by about 0.020. Its nominal 80% interval is about 0.44 wide. The location stress can pass B4's quarter-width check
and a symmetric scale stress can preserve the median. The likelihood at fixed \(X\) is invariant to \(Y\).
Assert that the report retains the large diagnostic contraction, gives a null direction for \(Y\), and refuses its
likelihood identification. Include the positive control with a direct independent observation of \(Y\).

**DESIGN** · Permanent fixture 2, swapped-segment county (C-B4-01). Create two equal-length single-carrier segments
with the same track counts, observed point train counts, and other filed attributes. Use distinct feasible gross annual
tonnages and vary unobserved gross tons per train to exchange the tonnages while preserving counts on both segments.
Make their filings agree on the county sum, carrier total and 720 histogram. Exhaustively verify the observation equivalence
in the fixture. Set a material decision threshold on one named segment between the two tonnages. The county aggregate
in this synthetic fixture remains identified and the two state assignments reverse the segment decision.
Assert both outcomes and the refusal of a point recommendation. Add a dated independent segment weight observation
as the positive control. This fixture's known county sum depends on its synthetic observation contract.

**DESIGN** · BET-1 roster (r4; I1 hand-off; D1 BET-1). Before the first M2 scoring request, Yard Check commits a hashed
roster of decision-relevant functional × support entries, with the M2 holdout score-rule registration. Its entries come
from §21.2's requested-functional rows that feed a decision: annual segment trains/day and gross tonnage; density class
and corridor ranking; county Class I fuel and GTM; named-yard weekly dwell and system speed by type; O-D flow; shared-track
carrier shares; direction and train mix; and §13's hidden infrastructure attributes. Each is crossed with the regimes where
the row applies (R-SC, R-SH, R-NC, R-SL, R-CA, R-MX), and each entry names the decision it feeds (§15 capacity screen,
§22 Tariff, §24 Train Order or §25 AFE). Each entry's M2 result counts once, in one of three classes:
- a point answer, `Identified` with a validated scoped receipt at that support;
- prior-assisted, aggregate or decision-interval only, which includes `Partial`, `PriorAssisted`, `Unidentified` with an
  aggregate or interval fallback, and refusal with an evidence-gap card;
- `Unresolved`.

With N entries, k in the second class and U unresolved, BET-1's broader falsifier fires when k > N/2. It does not fire
when k + U ≤ N/2, and it stays open otherwise. A roster edited after commitment is a new version, and the committed version
keeps its count. BD-0189 files the count beside GATE-YC-HOLD-01/02 (I6 hand-off).

#### NEI and Form 71

**FACT** · In B4's EPA method probe, the 2023 inventory uses a 2022 MGT activity pattern. Class I link activity is split
evenly among eligible carriers and each carrier's inventory-year fuel is allocated by fractions of its allocated exposure.
For Class II/III the method allocates by length. B4 found a common CO₂ factor of 10,150 g/gal in that method.
(B4:279, 294–305, 587–594; C-B4-02; R5:283.)

**DESIGN** · Invert only a verified public county/SCC pollutant row with a matching factor, units, numerator population
and denominator. A short-ton CO₂ row maps to allocated gallons as
\(F_{\mathrm{alloc}} = E_{\mathrm{CO2}}\,[\mathrm{short\ ton}]\times c_{\mathrm{g/short\ ton}}/EF_{\mathrm{g/gal}}\).
Preserve the pollutant, SCC, inventory year, activity year, conversion, carrier class and county footprint.
A different pollutant requires its own verified factor under the particular inventory method.
If the row, factor or original activity basis is missing, keep the proxy unavailable on that footprint.

**DESIGN** · Model Class I allocation explicitly. For carrier \(r\), distribute its reported gallons across links in proportion
to allocated link exposure divided by its system sum of allocated exposure. Sum each link's county partition.
The public result is a normalized proxy. Inference to county GTM further depends on independent scale and the applicability
of the allocation to the county. A system fuel-to-GTM ratio, even from the same carrier, supplies a sensitivity input.
Validate transfer with independent observations covering enough of the county total to score the county functional.
Use matched single-carrier counties first. Publish Form 54 point error as point error, with selection and convention labels.
Keep Class II/III length-allocated fuel excluded from traffic-density inference. Refuse shared-track traffic splits derived
from the even allocation (C-B4-02).

**FACT** · In B4 P13, open main-track crossings with reported maximum timetable speed at least 50 mph included 47,652
`tracksignaled = Yes`, 8,496 `No` and 647 null. About 15% is a reported-field mismatch rate. Relevant freight and passenger
authorized speeds, PTC exceptions, continuation approvals, missingness and field error need separate treatment.
(B4:283, 333–338; C-B4-03.)

**FACT** · B4's Emporia study found 264 of 335 main-track rows in the current cut revised in 2024. In its separate 489-crossing
history cut, 289 crossings last changed through counts or first loaded them in 2019. The two denominators describe different
cuts. About 59% in the history cut and the predominance of 2024 labels in the current cut show why revision date is not count
vintage. (B4:273–274, 320–331, 385–389.)

**DESIGN** · Link current Form 71 `m2f8-22s6` rows to `vhwz-raag` history by crossing and reporting context.
Derive evidence of when a count changed, first appeared, or was independently observed. An unchanged value and a new revision
generate a re-stamp event. A count's true measurement time may remain bounded or unknown even given the first-known history.
Carry plausible copy-group assignments until T-YC-14 (was B4 T-014) resolves them on more subdivisions.
Keep the reported count year (Form 71 Item II.2, "collected or last verified"), the per-field last content change and the
administrative revision as three separate dates (§13.4; PO-INF-7). Group copied rows in uncertainty and
in the holdout split. Compare with the subdivision median on outside-vintage labels; adjacency agreement is a diagnostic.

**FACT** · For the applicable modern §236.0(c)(2) case, permitted freight speed ≥50 mph or passenger speed ≥60 mph requires
a compliant block signal system unless FRA-approved PTC meets the speed and operating conditions. Under §236.0(d)(2), permitted
speed ≥80 mph generally requires installed and operational subpart I PTC. The continuation exception requires justified and
approved operation with compliant automatic cab signal, automatic train stop or automatic train control.
(B4:365–372; C-B4-03.) [49 CFR §236.0](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-236/section-236.0)
The clause text, with its effective dates ((c)(2) on and after 2012-01-17; (d)(2) on and after 2015-12-31), is quoted in
§13.5 from the 2025 annual CFR edition.

**DESIGN** · Freeze a Rule Book fixture for freight at 50 mph, passenger at 60 mph, and a separate ≥80 mph case with and
without documented continuation approval. Exercise compliant PTC at speed, the missing/unknown approval branch,
a slow signaled segment, and a reported speed with unresolved train type. Evaluate the applicable paragraphs independently.
The report supplies the rule implication and the uncertainty in the factual premises. It draws no hazmat routing inference
and exercises no movement authority (§26; OD-06).

#### Truth signal, source roles and holdout design

| Leg | Claim type | Evidence procedure |
|---|---|---|
| L1 Record parity | **DESIGN** · Parity | Recompute the registered Schedule 720 category products, Schedule 700 subtotals and Schedule 755 component totals independently, through BD-0290's interpreter. Compare 720 GTM with 755 only after resolving a common-population witness for the registered operands (r5, R5 review B item 1; was "Recompute R-1 720 × track-miles vs 755 GTM", which treated unlike populations as an identity). Ledger every unmatched comparison as a scope discrepancy, including Form 55 vs 755 and NARN vs 700. T-YC-2 (was B4 T-002) tests ± rounding, ×1.01 and ×1000 on same-population inputs, the correctly unequal population fixture in §14.4 (R-1 720/755 row) and the displayed-total-row shortcut, which must fail. |
| L2 Out-of-family public holdouts | **DESIGN** · Holdout validation (was "Reconciliation"; ID-40) | Seal STB EIS base-year segment counts, WSDOT FGTS tiers, and a NAIP-audited sample. Use frozen held-out states and years as additional tests. Preserve what each population and source measures. |
| L3 Prospective public scoring | **DESIGN** · Prospective scoring (was "Prospective reconciliation"; ID-40) | Register before the target period starts (§10.2) for EP 724, Form 55 and the eligible StatCan and ATTRAPI monthly series; a later registration is a separately scoped nowcast. Match releases to the registrations through dated definitions and identities. |
| L4 Test Track | **DESIGN** · Known answers | Score coverage, sharpness, bias, recovered operator conventions and identification/refusal on committed synthetic worlds (§14). |
| L5 Partner | **DESIGN** · Partner reconciliation | Seal the first territory before any calibration use and score once per eligible method version. Measure local transfer and coverage on the intended product support. |

**DESIGN** · Use the frozen Waybill `RolePlan` at the scored artifact and forecast origin (§7.2, §10.2).
Resolve the workbook, AgTransport, portal and all revisions of the same target rows to their common outcome group.
Declare releases, slices and shared upstream evidence before fitting. Check the dependency closure of fit medians, lag
models, preprocessing, tuning and learned weights for both the candidate and its baselines. Mechanical parity on fit data
yields a Record receipt. Independent skill requires its own eligible score receipt.

**DESIGN** · Why (r2). The r1 text assigned one role per whole canonical source ("`RolePlan` assigns `Calibrate`,
`Validate` or `Monitor` once to each canonical source per method version"). §7.2 lets the training and scoring roles occupy
different outcome groups of the same series, and the required seasonal-naive EP 724 comparator needs earlier EP 724
outcomes while scoring a later one. The group-level rule keeps that comparator legal while still refusing a portal copy or
a revision of the target week under a different snapshot ID.

| Example role | Assignment and reuse rule |
|---|---|
| Calibrate | **DESIGN** · Eligible R-1, NEI, PUWS, commodity, Form 71/54 and terrain slices for public flow. At a rolling origin, earlier resolved EP 724 groups can supply lagged features and seasonal-naive history if visible at that origin. Freeze the refit procedure before the first target period. (Was: "a lagged service feature from EP 724, if used for fitting, moves the entire canonical source to Calibrate in that version.") |
| Validate | **DESIGN** · EIS, WSDOT and sealed NAIP groups. For Form 54 or Form 71 register the state/year groups and buffers, remove their entire dependency closure from the evaluated fit, and identify the actual scored variant. An entire-source exclusion (r1's companion method version) remains an admissible sensitivity. |
| Monitor | **DESIGN** · Registered future groups in EP 724, Form 55, StatCan or ATTRAPI. Each forecast pins its own fit artifact and cut. Later use of a resolved group under the frozen refit procedure preserves its Monitor role and receipt at the earlier origin. Changing the procedure requires a new method version. |

**DESIGN** · For a leave-one-state-out or rolling-origin claim, freeze a fit cut, grouping and buffers for the scored version.
Block labels shared through subdivisions, carriers and vintages. Mask held-out state or year inputs that would reveal the label
through other sources. Allow only predictors actually known at the forecast anchor. Use at least the B4 one-segment buffer where
segments meet, and widen it when copy groups, GMRF neighbors or common reporters span the nominal boundary.
Retain fit, validation, monitor and score dependency closure in the report. A companion method's score names its own configuration.

**DESIGN** · Enroll independent county or corridor groups and an independently dated reference before opening labels.
Before opening labels, also pin each reference's measurement lineage (r3).
- **Form 54.** Resolve co-filings through the dated incident identifiers and cross-references, then group the unresolved
  plausible co-filings conservatively. Keep each raw report and any disagreement. One physical incident contributes at most
  one target at a specified track, population and window, while the larger corridor and vintage clusters still govern
  precision. When a co-filing's target is reserved for the holdout, exclude every co-filing of that incident from the fit.
- **EIS.** Extract docket, page/table, base year, segment endpoints, unit, traffic definition and whether a number is a
  base-year observation or a forecast, and record the original producer or observation process. Distinguish an observed
  count, a replicated input, a model estimate and a forecast. Use base-year observations for measured base-year flow
  comparisons. Score measured current-world flow only against a dated independent observation whose lineage has been
  checked against the candidate and the comparators: a table that republishes a fit input cannot validate that fit.
- **WSDOT R-1…R-5 tiers and NAIP.** For WSDOT tiers, resolve gross/net and annual support before matching to the inference
  target. For the NAIP audit, freeze image date, sampling frame, visibility and adjudication of ambiguous labels.
  Crosswalk at the applicable vintage and retain unmatched counts.
- **Reporting.** Report coverage by carrier, corridor, vintage and sampling process, with cluster-level uncertainty. Report
  raw rows, distinct targets, disputed or unresolved targets, excluded shared-lineage cases and cluster counts. Keep the
  full enrolled denominator and the fallback loss.

A report whose measurement lineage is shared or unresolved can still support record parity or a descriptive model
comparison at its own scope. A point score at accident locations or a single corridor is evidence about that sampled
regime.

**DESIGN** · Plant a perfectly copied stale batch under new revision dates and score it against independent dated counts.
It must lose freshness or skill, even though neighbor agreement is perfect. Also plant a delayed forecast and altered
mirror cell. Hash held-out slices and rotate them on a pre-registered schedule. For adaptive Yard Check requests,
use the §28 spending ledger and §11.3's sealed-use rule: a use is charged at the committed request, before any protected
read, against the enrolled groups' exposure history, which a new parser, revision, mirror or `HoldoutId` never refreshes.
The sealed support retires at the stricter of `max_uses` (B4's TARGET of five) and an earlier leakage or expiry (r4; was
"five uses for a still-unrevealed sealed set"). Reuse for a confirmatory test requires a valid conditional error guarantee.
Otherwise draw a fresh slice or use the result for discovery. Detailed answers retire the slice.

**DESIGN** · Benchmark common eligible cases, operator scope and vintage. B4 baselines are subdivision-median Form 71
converted with system weight, proportional length allocation of an admitted county aggregate, and PUWS shortest-path assignment
(B4:951–955). Freeze the proportional baseline with its extent, exposure measure, source and native unit. MF-6 restricts it:
the length-proportional baseline is admitted only at system support or where a verified spatial marginal exists for the
allocated quantity (for example a verified public county row with its own support), and never as a Form 55 Class I
carrier × county × month baseline (ERR-2, CF-09). Where no such marginal exists, that baseline is absent for the task and the
remaining baselines carry the comparison. For example, on a GTM allocation task with a verified marginal it allocates the
admitted fit-side GTM in proportion to covered route length. For a train-count task register
a train-mile exposure baseline in its own units. Use the same as-of data limits as the candidate. Any conversion from proxy
to GTM requires the same declared scale evidence available at fit time. Holdout truth supplies the scoring labels only.

**DESIGN** · Freeze the comparison in the `ScoreRuleId` (r4, review D item 5; was "compare against the lowest baseline
error on common cases", which let a baseline vanish with its missing predictions and let "common cases" differ per baseline).
Before opening labels or predictions, register the eligible target roster, the baselines that apply to each declared
support, the primary loss (including zero handling), the coverage and precision floors by material regime, and each
service's fallback and abstention loss. A missing fit-side premise can exclude a baseline at enrollment under MF-6. Missing
predictions from an enrolled baseline change neither its applicability nor the enrolled roster. Report eligible targets,
independently scoreable targets, primary predictions and grouped precision as distinct denominators. Missing, unresolved
or shared-lineage labels remain in coverage and supply no numerical error. On one common primary subset per comparison,
report every applicable baseline and compare with the **lowest** loss. Score each frozen service with its fallback or
abstention loss on the complete independently scoreable roster, and require the candidate service to be at least as good as
the best comparable baseline service there, on the registered loss, as well as meeting the coverage floors. A refusal can
be correct while its service remains underqualified, so an estimator cannot win by abstaining on the hardest eligible groups.
For a 15% improvement claim require \(m>0\) and candidate MALE ≤ \(0.85m\), where \(m\) is the lowest common-case
baseline MALE (median absolute log error) on positive support. At \(m=0\) an exact tie supports parity of scores, with no
relative improvement. An empty or underpowered comparison is inconclusive. Losing to the proportional baseline, where MF-6
admits it, fires KILL-YC-1 even when another comparison appears favorable; evaluate KILL-YC-1 on its own admitted matched
support. Keep the \(0.20,0.30,0.40\) baseline and \(0.32\) candidate fixture from C-B4-03 (the candidate must fail), and
add disjoint baseline outages, a missing independent label and a zero-loss tie.

**DESIGN** · Prospective registration freezes the prediction, baseline, input cut and case identifiers before the target
period begins (§10.2; was "before publication"). Later registrations use the separately declared nowcast scope and are
ineligible for the prospective family. Score first eligible releases, track later revisions in a separate versioned score
column, and keep missing or migrated series explicit. Report continuous ranked probability score (CRPS), interval score,
hit counts and skill against seasonal-naive, the one registered comparator; report persistence as a secondary baseline
(§40.5 #14; GATE-YARD-3 defers to GATE-YC-PROSP-01). Use the registered e-process or confidence sequence only with its
assumptions and unit of inference. Do not count repeated weekly reports from neighboring yards as independent county or
railroad observations.

**DESIGN** · Dependence-adjusted precision (MF-11; was "Dependence-adjusted count"). Twenty-six weeks is the enrollment
target, not a confirmation. Freeze the inference procedure before the blind run and consume §10.5's scoped admission
receipt; §21 does not run a parallel sample-size rule or any unregistered inference. A sequential design additionally
needs GATE-EPI-6. A fixed design uses its preregistered evaluation point and dependence justification (r5, R5 review D
item 12; was "consume the §10.4–10.5 inference receipt under GATE-EPI-6", which could make BD-0190 reject a valid fixed
design). Either design cites its allocated confirmation-family decision receipt (D2 §10.4). Compute information on the
registered statistic and grouping, and report calendar weeks, groups, precision and the implied dependence-adjusted counts
(MF-11's term) separately for paired CRPS loss differences and coverage hits. Group same-release yards under the inference
contract: a yard panel adds diagnostic power but does not multiply independent replication. Unsupported dependence or
inadequate precision yields descriptive scores and a pending confirmation receipt with its actual denominator.

**DESIGN** · Why (r2). The r1 text illustrated \(n_{\mathrm{eff}}=n/[1+2\sum_{k=1}^{n-1}(1-k/n)\rho_k]\) with
\(\rho_k\) the autocorrelation of the scored outcome. The autocorrelation of published dwell is not that of paired CRPS
differences or of coverage hits, and the same weeks carry different information about the two claims. That formula stays
only as an illustration for a statistic whose own autocorrelation is the registered \(\rho_k\).

#### EP 724 crosswalk and partner gate

**FACT** · E086 records the consolidated workbook sunset after 2026-12-31 and the move to the STB Open Data Portal.
B4 P7 found CP and KCS dwell series ending 2025-05-02 and a CPKC series with 11 reported yards in the probe.
The endpoint and product migrations require a dated metric and carrier/yard crosswalk (B4:277, 353–355, 656; R5:191–199).
The STB Rail Service Data page (read 2026-11-27) states that the consolidated spreadsheet is discontinued after 2026-12-31
and directs users to the portal for current EP 724 datasets. It also records a CSXT system outage on 2026-10-27: CSXT's
EP 724 and EP 787 data for the week ending 2026-10-30 omit 10-27 to 10-29, with a restatement promised if the data are
recovered. Real partial weeks and restatements therefore occur and must be inventoried (§11.5; SRC-US-041).

1. **DESIGN** · Week 0, freeze the enumerated expected-file inventory (§11.5), then archive the consolidated/per-carrier
   workbooks and accessible AgTransport mirrors and portal series **before 2026-12-31**. Capture bytes, retrieval and release
   timestamps, schema, observed coverage, publisher and hashes. Re-enumerate through the cutoff and retain revisions and
   restatements. Record explicit gaps as `Lost{expected_title, reason, last_attempt, expected_support}` and known partial
   weeks with their stated cause. Register the archive proof, including complete and lost counts by target class, under
   `GATE-SRC-EP724-ARCHIVE` (§11 Waybill).
2. **DESIGN** · During overlap, match reporter × metric × yard × week at aligned definitions and revision cuts.
   Resolve entity identity apart from metric identity, including terminal reporting changes at mergers. Compare typed values
   within source rounding. Record eligibility, divergent cells, unmatched keys, withheld or discontinued series, and genuine
   definition changes. Never impute a successor where the crosswalk has no evidence. Only the EP 724 mirror series
   (SRC-US-043…049) enter the overlap denominators; EP 787 (SRC-US-054) is a separate collection.
3. **TARGET** · The crosswalk is measured by `GATE-SRC-EP724-XWALK` (§11.12; canonical, §40.5 #2). `GATE-YC-EP724-XWALK`
   (was B4 GATE-B4-EP724-XWALK) is an alias row in §21.9. The canonical gate requires archive proof and ≥95% equality within
   rounding on comparable cells by reporter × metric × yard × definition segment, with a predeclared minimum overlap, for each
   mirror (AgTransport, portal) against the pinned legacy primary at a pinned revision cut by 2027-01-31 (B4:532–537, 1206;
   r5 sync with §11.5, was "across the workbook, AgTransport and portal"). Each comparison files `Pass`, `Divergent`,
   `InsufficientOverlap` or `NoLegacySeries`. This is a parity claim (ID-40). Report expected, comparable, equal, divergent,
   missing and noncomparable counts per mirror, metric and series.
   Aggregate equality is the migration audit: a source-wide 95% can pass with one yard's whole series missing. Series
   continuity additionally needs its own identity, lag, comparability and definition receipt. Injected cell, identity, unit,
   missing-series and carrier-method changes must be caught. Keep unmapped history pinned and register successor series under
   new keys until continuity is independently supported; a new prospective series registers under its own verified definition
   and vintage (§10.2: a definition change starts a new segment).

**DESIGN** · `GATE-YC-PARTNER` (was B4 GATE-B4-PARTNER) takes the public identifiability map, scoped loss and T-YC-12
(was B4 T-012) value-of-information experiment at month 9. T-YC-12 adds synthetic train-sheet reports on about 5% of segments,
compares public-only and augmented arms on paired worlds, and measures decision flips, interval widths and realized
decision value inside and outside the sampled region (B4:526–530, 1164–1169). B4's triage thresholds are
\(\delta<0.25\) and a ≥0.20 estimated flip probability. Use the first as a prior-conditioned diagnostic.
Also test likelihood-unidentified or decision-reversing requests despite high \(\delta\). A critical-path dependency
for a product needs unresolved material decision risk and a demonstrated value for the proposed report. A flip is a
sensitivity result. Estimate improvement relative to attainable report precision, coverage and cost.

**DESIGN** · Open M-P only with a signed agreement and a named data steward (OD-11). Admit authorized data into the
Private lane and reserve the regional holdout before features, exploratory fitting or calibration use. Freeze the method
and score once first. Keep match coverage, date ranges, errors, refusals and inferential scope in the sealed receipt.
Once the region is used for calibration in a new RolePlan, use fresh support for further independent validation.
Do not propagate partner-derived fit parameters or validation receipts into public claim closure. A product-level
dependency leaves the public milestone ladder and Shortline-1 independent of M-P.

| Product family | Default gate posture |
|---|---|
| Public network intelligence, tariff and industrial prospecting | **DESIGN** · Proceed on qualified public records and functionals. A partner can supply localized transfer and hit-rate evidence. |
| Capacity screening | **DESIGN** · Report robust orderings or decision intervals over admissible configurations. Price a targeted track, service or count report where the ranking reverses. |
| Car-level ETA, missed connections, yard plans and dispatch recovery | **DESIGN** · Use synthetic operation and authorized replay first. Operator-grade claims require evidence at the car, yard or decision support, ordinarily by the partner branch (E068; B4:1172–1180). |
| Maintenance condition and work-program recommendations | **DESIGN** · Use sealed synthetic evaluations and eligible public constraints. Hold real condition and outcome claims until independent coverage and inspection history qualify. |

#### Yard Check reports (was "Reconciliation reports"; ID-40)

**DESIGN** · Adapt Touchstone's `ReconciliationCertificate` and InvestigationCase workflow (mining §20.5–20.11,
lines 4057–4207), with one stated deviation. Touchstone calls agreement with mined reality "reconciliation". Rail has no
such record on public data, so `YardCheckReport` keeps the workpaper pattern but types each row by §39.2 claim kind:
known answer, parity, holdout validation, prospective scoring, partner reconciliation (Private lane, M-P only) or
performance (MF-1, ID-12, ID-40). A Yard Check report is a replayable record for a declared cut. Bind each kind to its
validated receipt constructor (§21.3). Public serialization rejects a partner-reconciliation label or receipt and applies
the §8 scope and role checks after deserialization. Each rendered measure names its definition,
unit and numerator/denominator support. A cross-source disagreement includes both original cells and explanation status.
An identified aggregate can have an attributed difference and a separate unresolved decomposition.

| Report section | Required content |
|---|---|
| Identity and evidence cut | Method, configuration, source and parser digests, releases, role plan and upstream closure, segmentation, clock anchors, lane and determinism class. |
| Record parity | Posted/recomputed cells, interval rounding, gross errors, scope differences and unmatched rows. Distinguish comparable identities from comparison-only differences. |
| Balance | Opening and closing inventories, extensive transfers, pre/post residuals, registered tolerances, global/row tests and disposition. |
| Estimate and definition | Functional support, vintage, evidence colour and `About`, intervals, assumed-input share, prior diagnostics, and admissible model families. |
| Attribution and decision | Null-space or perturbation witness, range and score of the identified aggregate, decision interval, remaining ambiguity and candidate measurements with cost and value. |
| Scored evidence | One `YardCheckRow` per scored claim, carrying its claim type. Baseline and candidate on common cases, regime and date, enrolled/matched/scored counts, coverage floors and fallback-loss results on the full enrolled support, interval coverage and uncertainty, dependence-adjusted counts for prospective rows, scope changes, refusals and qualified claim IDs. |
| Investigation | Suspected measurement, alternative explanations, validation needed, reviewer and decision. A release can stay quarantined while the prior evidenced cut remains queryable. |
| Attestation and replay | Replay digest, versioned definitions, reviewer signature against the artifact where obtained, and independent replay result at the declared D-class. |

**DESIGN** · Add a compensation detector. A small system residual can coexist with opposing corridor residuals,
or with offsetting errors in train counts and weight per train. Flag each component where the signed bands show the
offset. Require a causal or identification check before assigning a bias to a reporter or physical mechanism. Use a
versioned bias model with explicit uncertainty and backtest, never an unexplained multiplier applied to the next period.
Retain the initial residual and its disposition when a new method is reviewed (mining §20.4–20.6).

**DESIGN** · Register forecasts at the §10.2 cutoff (before the target period starts), then attach released-series scores.
A fitted or simulated posterior remains a model-derived comparator and carries its own provenance. Paymaster is the only accounting handoff
for proposed real true-ups. Human review belongs in attestation, with evidence for what was reviewed. A report can produce
a draft or an InvestigationCase without the authority to certify compliance or change the book or operating system.

### 21.5 Interfaces

| Boundary | Inputs | Outputs |
|---|---|---|
| Gauge and Waybill (§§6–11) | Evidence cuts, roles, immutable slices, clocks, taint, releases and forecast commitments. | Scoped claims, scores, discrepancy records, source drift and investigation references. |
| Roadbed and Fieldbook (§§12–13) | Span sets, dated joins and admissible infrastructure configurations. | Resolution/refusal maps, error-model evidence and qualified transfer support for hidden-attribute tests. |
| Test Track and Geometry Car (§§14, 39) | Sealed observations and scorer receipts, fixture witnesses and planted failures. | Estimand and baseline manifests, coverage denominators and gate dispositions. |
| Train Sheet and Roundhouse (§§15, 27–28) | Movement and service model projections and qualification receipts. | Estimated or validated per-functional calibrations and their scoped limits. Integrated outputs stay gated by CF-05. |
| Train Order and Tariff (§§22, 24) | Decision tolerances, actions and costs. | Feasible decision intervals, refused attributions and attainable separating measurements. |
| Paymaster, Rule Book and Cab (§§23, 26, 31) | Definition registry, authorized report inputs, relevant rule versions and verb contract. | Replayable Yard Check reports (`YardCheckReport`), rule-conditioned observations, investigation workpapers and common refusal codes. |

### 21.6 Discriminating experiment

**DESIGN** · Run YF0 parity first on the BNSF filing pair and the two planted magnitude errors. Then run the two permanent
C-B4-01 fixtures, the Form 71 copied-stale-batch control and the §236.0 exception fixture. An estimator that labels either
hidden coordinate identified, treats the re-stamp as fresh, or hardcodes PTC at 80 mph without the exception fails before
expensive fitting.

**DESIGN** · Use an independently dated EIS corridor set and grouped, as-known state/year holdouts for the first empirical
flow test. Compare the proportional baseline (where MF-6 admits it), the other registered common-case baselines, and the
candidate on the same targets.
Select fresh versus stale crossing groups, single-carrier versus shared regimes and track versus route ambiguities before
label release. Report continuous MALE, interval coverage and sharpness, class accuracy, ordinal agreement, corridor rank and
decision regret where the task specifies a defensible loss. Run NEI/F71 ablations and check whether each source adds measurable
skill on its admissible support. The split tests H-001's uniformity, H-002's system-only claim and H-003's scoped predictions
(T-YC-3…T-YC-7, was B4 T-003…T-007; C-B4-01…03).

**DESIGN** · Exercise T-YC-14 (was B4 T-014) across the pre-registered Class I subdivisions and short lines. Compare copied counts against
dated, independently obtained references and the subdivision-median baseline. Relegate failing traffic inputs to coarse
ordinal bands when `KILL-YC-5` fires. For Mexico (T-YC-11, was B4 T-011), pin an aligned ATTRAPI operator, period,
movement population and native units, and report published O-D tonnes divided by total in-scope tonnes. Require coverage
greater than 70% as a registered TARGET screen (B4 T-011 potency). Enter the routed supported pairs and a checked interval
for the omitted tonne-km on that same operator population, keeping missing or ambiguously assigned pairs in the omitted
term. Given positive reported operator tonne-km R, compare the resulting full-population interval with [0.8R, 1.2R]. A
disjoint interval fires `KILL-YC-6`. An interval wholly inside the band is consistent on this aggregate test. Incompatible
populations, inadequate coverage, or an interval that overlaps and extends beyond the band are unresolved. An unevidenced
omitted contribution gets only its justified bounds, including an open upper side when needed. Aggregate consistency
establishes no allocation among alternate paths. BD-0243 files the M4 result; M2 prepares coverage and provenance
(OPEN-YC-6). Its controls, each against R = 100: 75% tonne coverage with routed known-pair tonne-km 75 and an evidenced
omitted contribution of 25 (consistent); the same case without the omission evidence (unresolved); and a fully checked
[125, 130] (kill). (r6, R6 review D item 5; was "compare routed ATTRAPI O-D tonne-km to reported operator tonne-km. First
measure the fraction of reported tonnes covered … A closure test on a small share is inconclusive", which compared a
partial population with the operator total and so could fire the kill on missing coverage alone.)

### 21.7 Assumptions

| ID | Assumption | Failure consequence | Discriminator |
|---|---|---|---|
| A-YC-1 (from B4 A-001/A-002) | **HYPOTHESIS** · System or type weight is a usable prior center, with explicit track/route conventions. | Local train mix can reverse a density class or its rank. | Stress the mix and weight by segment. Score at independently labelled track/route support. |
| A-YC-2 (from B4 A-003/A-004/A-010) | **HYPOTHESIS** · Verified inventory species and method recover allocated gallons; scale and county transfer can be tested independently. | County GTM remains Estimated or unavailable. | Admit a public county/SCC row and an independent county integral with sufficient footprint coverage. |
| A-YC-3 (from B4 A-006/A-007) | **HYPOTHESIS** · Grouped audits capture important selection differences across carriers, corridors, vintages and exposure. | Point-sample skill transfers poorly to ordinary segments. | Score a separately dated EIS/NAIP or admissible grouped audit outside the incident sample. |
| A-YC-4 (from B4 A-011) | **HYPOTHESIS** · System-month seasonality is a usable scenario prior for selected corridors. | Dated reroutes and local seasonal patterns change counts and ranks. | Perturb spatial allocation with fixed system-month totals and score corridor impact. |
| A-YC-5 (from B4 A-012) | **HYPOTHESIS** · A source-error and exception model can explain consequential signal/speed mismatches. | Control method remains bounded or unresolved at many locations. | Audit authorized speed evidence, the rule fixture and independent scoped observations. |
| A-YC-6 | **HYPOTHESIS** · Ensemble and likelihood search cover the competing plausible mechanisms at the requested support. | A narrow decision interval can miss reversals. | Verify known swaps, alternative join candidates and TF-D perturbations by enumeration where possible. |

### 21.8 Galaxy-brain cards

**GB-YC-1 · Sell the class where the decision only needs the class** (from B4 GB-1)

- **HYPOTHESIS** · Wide density bins can survive uncertainty in gross train weight while a continuous segment estimate
  remains unusable. The relevant test is whether all admissible estimates land in the same eligible bin.
- **DESIGN** · In B4's illustrative calculation, \(60\) trains/day at \(8{,}040\) short tons/train gives about
  \(176\) million gross short tons/year per route. A two-track average is about \(88\) per track.
  With the lower illustrative weight \(2{,}876\) short tons/train and equal loading, the result is still
  about \(31\) per track, above the Schedule 720 class A floor of \(20\) at that reporting basis (B4:1219–1229; R5:166).
- **HYPOTHESIS** · Falsifier. A supported alternative weight, track allocation or convention crosses the bin edge.
  Emit the set of admissible classes. Test the claimed class accuracy on the grouped holdout before promotion.

**GB-YC-2 · Buy a measurement that cuts the null direction** (adapts B4 GB-4 and mining GB-25)

- **HYPOTHESIS** · A targeted weight or dated movement sample can resolve an expensive corridor choice while additional
  reports of the same total leave the decision interval unchanged.
- **DESIGN** · In the swapped-county fixture, compare another county aggregate to an attainable track-weight sample
  on the decision-critical segment. Simulate selection, measurement error and delivery delay. Refit both measurements
  under the same public evidence and score the expected reduction in decision loss, net of the study cost.
- **HYPOTHESIS** · Falsifier. Alternative routes, measurement bias or decision delay leave the ordering unresolved,
  or plausible study outcomes would never change the action. Report the residual decision interval and its cost.

**GB-YC-3 · Use a balanced filing to find a broken comparison**

- **HYPOTHESIS** · Opposite-signed residuals across carriers, segments or numerator/denominator pairs can cancel at system
  scale and expose a scope or vintage problem that a headline total conceals.
- **DESIGN** · Plant over- and under-counted flows that preserve annual train-miles and the density histogram.
  Check signed residuals grouped by corridor and reporting batch. Require an independent observation before attributing
  the difference to flow, train weight or vintage.
- **HYPOTHESIS** · Falsifier. Grouped residuals stay within uncertainty or every plausible cause implies the same repair.
  Retain the discrepancy and avoid a spurious causal attribution.

### 21.9 Proof obligations, gates and kills

| PO | Obligation | Verification |
|---|---|---|
| PO-YC-1 (from B4 PO-B4-04) | **DESIGN** · Evidence for a Record, Rule or known-answer claim cannot promote a World claim beyond its scoped evidence. Each `YardCheckRow`'s claim type matches its evidence variant; no public row carries partner reconciliation (ID-40). | Feed a parity receipt and a synthetic score into a segment World render. Claim admission refuses. Plant an otherwise valid public holdout or prospective score labelled as partner reconciliation; typed construction and wire decode both refuse it. |
| PO-YC-2 (was B4 PO-B4-05) | **DESIGN** · Later data leaves an earlier as-of cut and frozen result reproducible at its declared class. | Append a revision, re-stamp, identity move and later forecast release. Replay the old report. |
| PO-YC-3 (was B4 PO-B4-07, amended; amended again r2) | **DESIGN** · Prior contraction alone grants no identification. Identification requires a compatible witness, checked bounds and the registered model scope. Refuse unsupported shared shares and reversing point decisions. | Keep both permanent C-B4-01 fixtures and positive controls, and the regenerated likelihood witness under the registered tolerance. Add disjoint exact observations (one row requires x = 0, another x = 1, tolerances too small to overlap), one empty and one feasible model, and an unexplored model after timeout. Vacuous-certification and timeout-as-empty mutants must fail. |
| PO-YC-4 (was B4 PO-B4-08) | **DESIGN** · Printed figures and recomputation preserve typed scopes and discrepancies. | Inject ×1.01 and ×1000 mistakes, like-named mismatched totals and a copied scope definition. |
| PO-YC-5 (was B4 PO-B4-09; amended r2) | **DESIGN** · The scored target group and its aliases (mirrors, portal copies, revisions) are excluded from candidate and comparator fit closure at each origin (was "Roles are unique per canonical source and method version"). Fit and replay respect each principal's visibility cut (MF-2). | Admit a prior visible EP 724 season for seasonal-naive. Refuse reuse of the target through a mirror, fitted parameter, published-but-late delivery or revision. Plant a label published before the anchor but delivered to the principal after it; the fit refuses it. Replay the earlier forecast after an eligible refit at a later origin. |
| PO-YC-6 (C-B4-03; amended r4) | **DESIGN** · §21.4's frozen comparison rule governs grouped support, the common-case baseline minimum, coverage and full-service fallback loss. Prospective confirmation uses dependence-adjusted precision (MF-11). Flow holdouts group by physical incident and by label measurement lineage (r3). | Keep the copied-stale, duplicated-cluster, losing-baseline, worst-corridor abstention and replicated carrier-week mutants. Keep the Form 54 co-filing and copied EIS cases (neither may increase independent evidence, and allocating the co-filings across fit and holdout fails) and the independent same-scope positive control (r3). Add disjoint baseline outages, a missing independent label and a zero-loss tie (r4). A refusal may change issuance or incur fallback loss, and a missing label may reduce verified coverage; neither can alter the registered cohort to manufacture a passing comparison (BD-0188/0189). |
| PO-YC-7 (CF-09 and C-B4-02) | **DESIGN** · HQ county and length-allocated emissions supply no spatial movement labels. Inventory proxy, county GTM and operator shares each have their own admission. | Attempt a Form 55 spatial join, short-line density inversion and shared-link split. Inject mixed NEI activity years. |
| PO-YC-8 (C-B4-03) | **DESIGN** · Rule verdicts include the PTC approval and continuation branches and preserve uncertain speed semantics. | Rule Book fixture covering §236.0(c)(2) and (d)(2), applicable approvals and absent evidence. |
| PO-YC-9 (new r7; DR E01) | **DESIGN** · Every likelihood-compatible set and every receipt certified over it carries its `RegionSemantics`; a sensitivity domain never carries a confidence label, and a confidence label needs a calibration receipt valid for its functional, joint selection, dependence and observation model (RC-201 otherwise). | §21.4 "Region semantics" fixtures: the exact Normal ±1 SE (coverage 0.6826894921) and ±1.959964 SE cases, the discrete and boundary parameters, and both mutants (BD-0157). |
| PO-YC-10 (new r7; DR E11) | **DESIGN** · The matched SBC suite registers data-dependent test quantities and detects estimators that ignore or misuse the data. | §14.6's suite on the θ ~ N(0, 1), two-observation Gaussian fixture and on one finite fixture with an exact posterior: the exact sampler matches the oracle; the prior-returning, shuffled-data and dropped-factor mutants are each detected by the joint-log-likelihood quantity (0/40, 40/40 and 0/40 θ-rank rejections against 40/40 for the joint log-likelihood in the r7 simulation); ties use the registered randomized rule; power is reported. |

| Gate | Claim type | Threshold or disposition | When |
|---|---|---|---|
| GATE-YC-PARITY-01 (was B4 GATE-B4-PARITY-01) | Parity | **TARGET** · Audit the registered 6 Class Is × ≥5 years roster through BD-0290's 720/755 interpreters, reproducing each eligible schedule's filed cells and arithmetic under its own definitions and rounding. Keep every expected cell with a pass, fail, missing or unsupported disposition (`ParityDisposition`, §21.3). Cross-schedule parity requires witnessed common scope and a residual within 0.1%; file the comparable denominator and every scope discrepancy. Publish the Form 55 vs 755 and NARN vs 700 discrepancy records. Pass: each passing extensive quantity admitted at its supported Record scope. Fail: a failed cell or unwitnessed cross-schedule comparison supplies only a discrepancy for that scope (r5, R5 review B item 1; was "R-1 720 × track-miles vs 755 within 0.1% … Pass: extensive quantities admitted. Fail: discrepancy records only, and no extensive-quantity claim", which made one unlike-population residual decide every extensive quantity; held register text adopted, r4). | M1 (BD-0160, consuming BD-0290) |
| GATE-YC-SYN-01 (was B4 GATE-B4-SYN-01) | Known answers | **TARGET** · B4 diagnostic on ≥50 worlds plus variants. Nominal 80% intervals for R-SC segment log tonnage cover 75–85%; the well-specified SBC control passes the registered rank test (B4 target χ² \(p>0.01\)) on every registered test quantity, including the data-dependent joint log-likelihood and decision contrasts, and PO-YC-10's prior-returning, shuffled-data and dropped-factor mutants are each detected at the campaign's reported power, with the exact-oracle match (r7, DR E11; was the rank test alone, which a prior-returning sampler passes). A non-significant result reads "no detected mismatch at the registered sensitivity"; ≥95% of seeded degenerate pairs are refused and ≥4 of 5 B4 misspecifications detected. The copied-stale control also must fire. Apply §14's ≥200-world gate for the broader segment-flow claim. Pass: Yard Check estimators admitted to holdout scoring. Fail: no holdout scoring (held register text adopted, r4). | M2, filed by BD-0189 before its holdout scoring (r4, CO3-10 (5); was M1, which had no M1 filer; not in the M1 exit set) |
| GATE-YC-HOLD-01 (was B4 GATE-B4-HOLD-01, amended) | Holdout validation (was "Reconciliation"; ID-40) | **TARGET** · Held-out R-SC Form 54 sampled-support MALE ≤0.35, nominal 80% coverage 72–88%, class accuracy ≥0.65, and ≥15% relative improvement on the lowest common-case baseline MALE (\(m>0\), §21.4's frozen comparison rule). Score matched physical-incident targets under §21.4's enrollment rule (r3). Require the registered group coverage floors and fallback-loss criterion. Report ordinal agreement and group uncertainty. Require an independent transfer audit before extending. Pass: Validated (scoped) receipt for that support. Fail: KILL-YC-3 and KILL-YC-4 as triggered (held register text adopted, r4). | M2 (BD-0189) |
| GATE-YC-HOLD-02 (was B4 GATE-B4-HOLD-02, amended) | Holdout validation (was "Reconciliation"; ID-40) | **TARGET** · **Subject (r6b, R6 fresh-eyes #2 and #6):** `frr-flow`'s base-year trains/day per matched segment, scored against independent EIS base-year counts. BD-0186's capacity-screen hindcast is a separate internal study. It reads only aggregate answers from this slice, so it neither scores this gate nor retires the slice. **Eligible targets:** ≥30 matched segments with independently observed base-year counts under §21.4's lineage rule, which BD-0324 extracts from BD-0027's committed roster. Copied, modeled or untraceable EIS labels cannot fill the eligible count (r3). Keep corridor denominators. The targets span ≥ k predeclared corridor groups, each with at least one eligible target; k is registered in BD-0027's manifest before labels open (DESIGN default k = 3). **One reading (point estimates).** Trains/day MALE ≤0.40 is the point value over eligible targets with a primary prediction. Nominal 80% coverage of 70–90% is the point share of *all* eligible targets whose interval contains the count; a refusal or a missing interval counts as a miss (the §14.6 eligible-target rule). Interval bounds are reported, not tested. **FACT (arithmetic):** at n = 30 no Wilson 95% interval for coverage lies inside 70–90% (24/30 gives [0.627, 0.905]). Show improvement over the proportional baseline where MF-6 admits it, compare all eligible baselines under the common-case rule, and enforce the fallback-loss criterion. Pass: Validated (scoped) receipt. Fail: KILL-YC-1 as triggered (held register text adopted, r4). **Under 30 eligible targets or under k groups:** the gate records `NotRun` with cause underpowered (D10a §40.1; §21.4's "inconclusive"). There is no receipt, KILL-YC-1 is not judged, and segment flows stay unqualified (was: no mapping). | M2 (BD-0189) |
| GATE-YC-PROSP-01 (was B4 GATE-B4-PROSP-01) | Prospective scoring (was "Prospective reconciliation"; ID-40) | **TARGET** · ≥26 registered named-yard EP 724 weeks (forecasts committed before each target period, §10.2), CRPS skill ≥0.10 against seasonal-naive (the one comparator; persistence reported as secondary, §40.5 #14), nominal 80% coverage 72–88%. Scope receipts by series, dates and effective coverage, with series continuity verified per series (§21.4 EP 724 step 3). The test is D2 §10.5's: with positive baseline mean loss, the lower uncertainty bound of mean(0.90 × baseline CRPS − candidate CRPS) is ≥ 0 on the registered paired population, and the coverage uncertainty interval lies wholly inside [0.72, 0.88]. Confirmatory status needs both inequalities under the dependence-adjusted precision (MF-11): the dependence method, minimum independent information, and missing, withheld and revision rules are frozen before confirmation and met at each claimed support, and same-release yards stay grouped (App. E.13). GATE-EPI-6 applies only to a sequential plan (r4, I1 hand-off; was "and GATE-EPI-6 eligibility"). A fixed or sequential promotion cites its allocated confirmation-family decision receipt (D2 §10.4, PO-EPI-15), so a renamed retry or a second arm draws from the same allocation record (r5, I1 hand-off CO5-I1-1 (b)). Pass: scoped receipt per series with dates, eligible, missed, withheld, scored and effective counts, effective coverage and the registered uncertainty method. Fail: `reality: no-claim` for the affected yard-dwell claim, with descriptive scores and the precision shortfall only (held register text adopted, r4). | M2 (BD-0190) |
| GATE-YC-EP724-XWALK (was B4 GATE-B4-EP724-XWALK) — **alias** | Parity | Alias of `GATE-SRC-EP724-ARCHIVE` plus `GATE-SRC-EP724-XWALK` (§11.12; §40.5 #2); no separate measurement. References the archive disposition and the series-specific parity receipt. A new prospective series can register under its own verified definition and vintage. | — |
| GATE-YC-NEI | Parity for proxy admission; holdout validation for the county transfer (was "Reconciliation"; ID-40) | **TARGET** · Proxy admission requires a parity receipt for verified public rows with the declared species, denominator, vintage and conversion. County GTM promotion additionally needs independently supported scale and a separate county-integral holdout at the pre-registered loss tolerance. | Before each county claim |
| GATE-YC-PARTNER (was B4 GATE-B4-PARTNER) | Product dependency and partner reconciliation | **DESIGN** · Month-9 public identifiability and T-YC-12 disposition per product. First real partner evaluation remains sealed and regional, after M-P admission. Pass: products listed as partner-dependent or not. Fail: early signal for KILL-AUTH-SHADOW (§40.3.6) (held register text adopted, r4). | Month-9 disposition 2027-08-31 (BD-0274); first sealed regional scoring after M-P data admission (BD-0252) |

| Kill | Trigger | Binding fallback |
|---|---|---|
| KILL-YC-1 (P02 flow-baseline carry) | **TARGET** · Segment flows fail to beat the proportional baseline on registered matched support. The baseline is admitted only at system support or with a verified spatial marginal, never as a Form 55 carrier × county × month baseline (MF-6, ERR-2); where MF-6 excludes it, the kill does not fire on that support and the lowest admitted baseline governs. | Report flows only at county or state resolution with their own support and evidence. No segment-flow promotion. |
| KILL-YC-2 (P02 F5 carry, §14.6; registered here once, §40.5 #4) | **TARGET** · Empirical interval coverage on §14.6's eligible-target denominator (r6) outside 80–97%, or the registered issuance or usefulness criterion missed, after one fix cycle on the registered ≥200-world test, judged on an untouched confirmation batch. | No segment-flow claims. Keep known answers and eligible estimates or validated aggregates inside their evidence scopes. |
| KILL-YC-3 (was B4 KILL-B4-01) | **TARGET** · Continuous segment MGT has MALE >0.7 or fails to beat the best common-case baseline. Measured on the GATE-YC-HOLD-01 run (M2; held register text adopted, r4). | Remove continuous segment MGT output. Density class needs its own evidence and must obey KILL-YC-1/2/4 and OD-05. |
| KILL-YC-4 (was B4 KILL-B4-02) | **TARGET** · R-SC class accuracy <0.5. Measured on the GATE-YC-HOLD-01 run (M2; held register text adopted, r4). | Remove segment traffic outputs on the failed scope (BET-1 fallback). Favor evidence-supported aggregates and synthetic gym traffic. |
| KILL-YC-5 (was B4 KILL-B4-03) | **TARGET** · T-YC-14 (was B4 T-014) neighbor skill at or below the subdivision median on ≥60% of tested subdivisions. | Admit Form 71 counts as ordinal bands on affected regimes. |
| KILL-YC-6 (was B4 KILL-B4-04) | **TARGET** · BD-0243 at M4 finds that the coverage-qualified, population-aligned T-YC-11 (was B4 T-011) full-population interval lies wholly outside the ±20% band of §21.6 (r6; was "misses operator tonne-km by >20% on a coverage-qualified O-D closure test", with "coverage-qualified" undefined). | Drop the corridor-identifiability hypothesis on that support and retain Estimated-only Mexico segment scenarios. An unresolved test retains Estimated-only scope without a kill finding. |
| KILL-YC-7 (was B4 KILL-B4-06) — **alias** of `KILL-INF-1` (§13.14; canonical at M4, ID-34; §40.5 #1) | See KILL-INF-1: the joint Fieldbook challenger fails GATE-INF-H2H for a scope, judged as there: J passes the registered paired superiority test against every eligible baseline at the allocated level (r6, D3 §13.11 "Aggregation") and loss(J) ≤ 0.90 × the lowest eligible baseline loss, with strictly positive gain, on the one primary loss registered per estimand (interval score, categorical log loss or ordinal interval score) in each claimed regime, plus lower decision regret for a decision-use admission (r4, CO3-10 (6); was "≥10% interval-score improvement", the pre-r2 single-metric criterion). The former KILL-YC-7 wording ("fails to improve the NAIP interval score by ≥10% over the admitted simpler baseline, or lacks independent decision gain") is subsumed. | See KILL-INF-1: rules with empirical source errors stay the object of record in §13. |

**DESIGN** · County and state fallback products carry independent evidence for their own aggregate. A fuel proxy remains a
fuel proxy. Failure of a segment-flow gate also blocks converting the failed segment estimate into a seemingly qualified
density class. Record and rule claims, independently qualified native public observations, and the training lane retain their
own claim scopes.

### 21.10 OPEN items

| ID | Owner | Decision rule | Default |
|---|---|---|---|
| OPEN-YC-1 (was B4 OPEN-B4-01/12/16) | Waybill and Yard Check | Form 71 instructions are now read (Item II.2 count year "collected or last verified"; II.3.A highest timetable speed; II.3.B typical range; SRC-US-024). Pin them by version with `6phk-249c`; use T-YC-14 and independent references to estimate content vintage, copy-group prevalence and service-field usefulness. | Count age may remain unknown. Treat copied rows as dependent and train mix as prior-assisted. |
| OPEN-YC-2 (was B4 OPEN-B4-02) | Yard Check and Roadbed | Verify 720 tenant and respondent scope and the Form 54 track/route convention from dated instructions or independently matched readings. | Record both possibilities in the likelihood set. Keep ambiguous comparisons unresolved. |
| OPEN-YC-3 (was B4 OPEN-B4-03/04) | Yard Check with Waybill | Confirm public county/SCC availability, pollutant, unit, allocation denominator and any comparable earlier inventory. Acquire independent county support for the chosen scale test. | Ship admitted allocated fuel first. Keep county GTM Estimated. |
| OPEN-YC-4 (was B4 OPEN-B4-05/06) | Fieldbook and audit steward | Resolve WSDOT tier semantics and licence, and freeze NAIP visibility rules and siding audit design. | Tier comparisons await unit alignment. Siding extent is Estimated. |
| OPEN-YC-5 (was B4 OPEN-B4-07) | Waybill and Yard Check | Verify portal coverage, access terms, historical revisions and any changed definition during the overlap. | Pin archived history and qualify successor keys individually. One decision with D3 §11.13 OPEN-SRC-1 (r5 sync, R5 review B item 7): for scoring, a post-cutoff portal first release is the canonical target at its admitted series support under §11.4, whether or not it has legacy overlap; `GATE-SRC-EP724-XWALK` decides only whether a series continues a legacy one, so an `InsufficientOverlap` or `NoLegacySeries` result starts a new series rather than blocking its prospective scoring. |
| OPEN-YC-6 (was B4 OPEN-B4-10/11/15) | Yard Check with jurisdiction leads | Inspect a candidate Canadian density source and TC GCI documentation. Test the Mexican O-D share and its population alignment at M2, before closure eligibility; BD-0243 decides the closure at M4 (§21.6; r6, was "Test the Mexican O-D share and routing closure before eligibility"). | Dated reported supports with explicit gaps. |
| OPEN-YC-7 (was B4 OPEN-B4-14) | Tariff and Yard Check | Read the PUWS layout and test the public distance field against distinguishable routing models under T-YC-15 (was B4 T-015). | Use O-D as sampled demand, with conditional routing and stated variance. |
| OPEN-YC-8 | Yard Check with Geometry Car | Freeze likelihood and decision tolerances, group sizes, zero/refusal handling and independent validation power before preregistration. | Give bounds or refuse on unresolved support. |
| OPEN-YC-9 (H-008, OD-11) | Owner and partner data steward | Use the product-specific test and execute the agreement before opening M-P. | Keep the core ladder partner-independent and use synthetic operational evidence. |
| OPEN-YC-10 (was B4 OPEN-B4-09) | Owner and Gauge | Apply or amend OD-05 before releasing inferred density products. Resolve remaining ODbL questions with Waybill under OD-04/09. | Publish eligible density classes at segment support without operator splits. Continuous inferred segment densities remain internal under gate. |

<!-- DRAFTER NOTES
- Heading-first follows the assignment. The source comment follows the first heading.
- B8 §1.4 overrides B4's posterior-contraction classifier, county GTM ceiling, max-baseline comparison and H-007 status. MOR_CASE ERR-2 overrides E085/R5's spatial reading of Form 55. B7 and the cited §236.0 text add the continuation approval branch missing in B4.
- B4's RolePlan examples assign several source lineages two roles. The draft enforces one role per canonical source per method version. Same-source holdout experiments use companion versions with the relevant source removed from calibration.
- The assignment supplies the P02 80–97% band and the proportional-baseline KILL. The spine gives ≥200 worlds. The public B8 register does not state those numeric terms, and the raw P02 pass was out of bounds. Nominal 90% for the broad gate is a design choice to register. Retain the distinct B4 nominal-80% R-SC diagnostic.
- Disclosure operators require pinned reporting instructions and parity examples, including PUWS masking, Form 54 density basis, Form 71 observation vintage and EP 724 successor coverage. Independent county-integral transfer and the public NEI county/SCC payload are unresolved. No source archive, fixture execution or measured gate result is represented as completed by this draft.
- D10 register PO-GEN-1…6, GATE-GEN-SEAL/COVERAGE/SHORTLINE/INDEPENDENT, KILL-GEN-1, OPEN-GEN-1…4, A-GEN-1…6, GB-GEN-1…2 and TF-D. Crosswalk PO-GEN-1 to B4 PO-B4-06 and KILL-GEN-1 to B4 KILL-B4-05.
- D10 register PO-YC-1…8, GATE-YC-PARITY-01/SYN-01/HOLD-01/HOLD-02/PROSP-01/EP724-XWALK/NEI/PARTNER, KILL-YC-1…7, OPEN-YC-1…10, A-YC-1…6 and GB-YC-1…3. B4 predecessor IDs are inline. Keep GATE-SRC-EP724-ARCHIVE and KILL-PHYS-GYM in their owning sections. Link KILL-YC-2 to GATE-GEN-COVERAGE and the §28 rotation ledger to §14.4.
- Round 1 integration:
  - ID-40/MF-1: `ReconciliationReport` is now `YardCheckReport` with `YardCheckRow` and `YardCheckEvidence` (claim type per row, §39.2 `ClaimType`). Public legs and gates are typed Holdout validation, Prospective scoring or Parity; "Reconciliation" remains only on L5 / GATE-YC-PARTNER and on ledger bookkeeping (Treasury row). Fit levels renamed YF0–YF3 (ID-53) (was R0–R3).
  - KILL-GEN-2 (was B5 KILL-MIRROR-1; ID-26) restored in §14.9 with the report-cadence rendering contract in §14.4.
  - Pointer rows: KILL-YC-2 in §14.9 (canonical §21.9), KILL-PHYS-GYM in §14.9 (canonical §18.11, BET-7 falsifier), GATE-YC-EP724-XWALK (alias of the GATE-SRC-EP724-* pair), KILL-YC-7 (alias of KILL-INF-1).
  - `DrawAddress` retired in favour of §15.10 `DrawKey` (ID-46). New Yard Check rules: principal visibility cut (MF-2), MF-6 restriction on the proportional baseline, §10.2 registration before the target period, dependence-adjusted count (MF-11), coverage floors and fallback loss, series-level continuity receipts. §14.6 adds issuance and usefulness to coverage; §14.4 adds seed and roster commitments and lineage-grouped clustering.
  - B-file test IDs re-keyed (ID-23): T-YC-2, -3…-7, -11, -12, -14, -15 (was B4 T-0nn). D10 to add any missing App. B.5 rows.
  - The §40.3.4 nominal level for GATE-GEN-COVERAGE should read 90% (owner D10a).
- Review round 2 integration (I2; log in planning/rounds/R2_integration_I2.md):
  - B-13: synthetic origin travels in the authenticated Waybill admission envelope (`AdmissionReceipt.origin`, §11.3); PO-GEN-3 extended with byte-identical real/synthetic payloads and the cold/warm cache path.
  - B-7: §14.4 joint-information check for decision-facing mirror products; KILL-GEN-1 also fires on a planted decision-relevant joint shift (BET-6).
  - B-12: TF-D is now a class of independently reviewed mechanisms; BET-7 needs ≥ 2 eligible families; aliases, parameter variants and reseeds collapse to one family. PO-GEN-5, GATE-GEN-INDEPENDENT and OPEN-GEN-1 amended. §40's singular-family summary and WP-53's evidence description must follow (owners D10a, D10b).
  - B-5: the Form 71 renderer separates Item II.5 and II.6 and draws `tracksignaled` from overlapping causes.
  - D-1: roles apply to canonical outcome groups at each forecast origin (the seasonal-naive EP 724 comparator is legal; target aliases and revisions are not). This supersedes the third bullet above ("one role per canonical source per method version"), which is kept as history. MF-11 is now dependence-adjusted precision on the registered statistic; PO-YC-5 amended.
  - D-12: `CompatibilityReceipt` (Feasible / ProvenEmpty / Unresolved) on every `LikelihoodCheck`; ident steps 3–4 and PO-YC-3 amended with the disjoint-observation, empty-model and timeout fixtures.
  - Pointer rows for KILL-YC-2 and KILL-PHYS-GYM reworded to "Pointer to …" (VALIDATION_round1 multi-definition residual).
- Review round 3 integration (I2; log in planning/rounds/R3_integration_I2.md):
  - B-4: §14.4 EP 724 operator pins §1250.2(a)(1)–(2) and UP's dated methodology; PO-GEN-3 gains the 16⅔ h vs 15 h system-dwell fixture and the partial-week restatement. B-1: Form 71 combined-record and weekly-count rendering; the 7 + 11 = 18 fixture.
  - B-8 / R2 carry-over CO-4: `gen:shortline/v1` binds §17.3's `fx-flat-1`; GATE-GEN-SHORTLINE and GATE-YARD-1 cite one yard digest. BD-0158 consumes the BD-0084 seal receipt.
  - Fix 8: the five B4 misspecification variants are inlined in §14.4 (the stale batch is a separate sixth control); a state-DOT labelled-region renderer row supplies §13.6's labels.
  - D-4: Form 54 co-filing (49 CFR §225.23(c)) and EIS label lineage enter §21.4 enrollment, PO-YC-6 and GATE-YC-HOLD-01/02. FRA Guide ch. 7 item 23 stays HYPOTHESIS (PDF 403).
  - I5 companion edit: OPEN-GEN-4 resolved by §14.4 "Shortline-1-mini" (desks, action sets, horizon, terminal rule, regimes, scorer, budget 4²·4⁶·2⁷ = 8,388,608 ≤ 10⁷); hazard cards seal λ0 and θ per family (§14.3 `HazardCard`, §14.4). A §14 bead (I6) files the resolution ahead of BD-0170.
  - Round-history markers in the body compressed to "r1/r2/r3".
- Review round 4 integration (I2; log in planning/rounds/R4_integration_I2.md):
  - B-2: Shortline-1-mini enumeration budget, branch-reuse memoization (D8 §27.10), optimum semantics, same-action-space check and cache potency. B-3: Schedule 720 rendered as a longitudinal filing (§14.4 row, FACT and DESIGN; §21.4 row; PO-GEN-3). B-8: staggered Form 71 correction. B-9: `TopologySpec::NarnInference` binds the Roadbed `ProjectionReceipt`; §14.4 step 1 and PO-GEN-2 rewritten. D-5: §21.4 frozen comparison rule and PO-YC-6.
  - Fresh-eyes #4, #7 and #10 (BD-0153): Shortline-1 Davis, TE/DB and profile cards; `gen:corridor-fallback/v1`; §21.3 ident types, certificates, `Qualification` and `ValidityDomain`; §21.4 authority, M1 scope, default tolerances, step 4's three-way distinction and the BET-1 roster.
  - I1/I5 hand-offs: `ScenarioSpec`/`ScenarioObject`; hazard-card bins, `q` and exposure bounds; `selection_family` in the roster commitment; EP 724 speed as a ratio of sums; GATE-YC-PROSP-01 consumes D2 §10.5's contrast (GATE-EPI-6 sequential only); §7.2 role citations.
  - CO3-10: held register text adopted for GATE-GEN-SEAL, GATE-GEN-SHORTLINE, GATE-YC-SYN-01 (now M2), -PARITY-01, -HOLD-01/02, -PROSP-01, -PARTNER, KILL-YC-3/4; KILL-YC-7 alias text corrected. CO3-op-3: §21.4 EP 724 row uses D5 §17.8's carrier-method projection.
- Review round 5 integration (I2; log in planning/rounds/R5_integration_I2.md):
  - Review B: R-1 720/755 rendered from unlike populations with the BNSF 2025 known answer and the total-row failure (§14.4; L1; GATE-YC-PARITY-01 through BD-0290); Form 71 movement population rendered (§14.4); hazard exposure bounds moved from the card to a `ComparisonRangeReceipt` (§14.3–§14.4, mini bullet); OPEN-YC-5 and §21.4 EP 724 step 3 synced with D3's OPEN-SRC-1 and per-mirror crosswalk.
  - Review D: item 3, `InfeasibilityCertificate.problem`, Farkas multipliers on indexed canonical inequalities, the certificate rule, the profile-threshold direction rule and step 3's cross-form resolution test (BD-0157 cases); item 12, the precision paragraph consumes §10.5's receipt (GATE-EPI-6 sequential only).
  - Fresh-eyes #9: `gen:shortline-mx/v1` (§14.4). CO5-I1-1: `Qualification.gate` is a `GateBinding` with the `GateUseDecision` digest; GATE-YC-PROSP-01 cites the confirmation-family receipt. CO5-I5-4: complete eligible crew rosters in the mini.
  - Type lint (CO4-I6-3): 52 → 0 non-opaque undefined names (opaque 61 → 64: `PartyId`, `PopulationRef`, `FirmId`) (`DeterminismClass` → `Determinism`, `ClaimAbout` → `About`, `ValidTimeRange` → `ValidWindow`, `ForecastCommitment` → `ForecastRegistration`, `ReportAccess` → `AccessClass`, `ValueBounds` → `QuantityBounds`; the rest defined in place). CO4-I6-2: AN-005 cited as B2's.
- Review round 6 integration (I2, defects-only steady-state check; log in planning/rounds/R6_integration_I2.md):
  - Review B: item 1, the `TruthWorld` bundles become WP-15-owned sealed input tables (`OperatingSetup` replaces `KernelInitialState`; `NetworkRealization { graph, inherited, infra }`), which removes the WP-15 → WP-22/WP-30 type cycle; `AuthorizedTruthProjection` gains arm, committed prefix and fact rows, and the render paragraph and §14.5 row say who supplies them; item 6, GATE-GEN-COVERAGE and the KILL-YC-2 retry use the eligible-target denominator (§14.6, owner rows); item 3 sync, the KILL-YC-7 alias names the paired superiority test.
  - Review D item 5: §21.6's T-YC-11 closure compares a population-aligned full-population interval with [0.8R, 1.2R] (kill, consistent or unresolved), BD-0243 files it at M4 with three controls; KILL-YC-6 and OPEN-YC-6 synced.
  - Carry-over CO5-I6-2: (b) the Mexican family's bead is BD-0308 (WP-55) and the corridor family's is BD-0291; (c) new world card `gen:two-district/v1` (§14.4) for BD-0296's second arm. No new PO, GATE, KILL or OPEN IDs.
- Round 7, external deep review (I2; log in planning/rounds/R7_integration_I2.md):
  - EX-02: §14.4 "Dependencies by purpose" (generated family on the pure schema only; Roadbed-derived family keeps adapters; qualification edges kept). A-06: TF-E and §14.4 "Adversarial mechanism discovery" (`MechanismProposal`, `MechanismAdmission`, `AdmissionCheck`, `AdversaryBudget`, `HeldOutMechanismSet`), PO-GEN-7, GATE-GEN-ADVERSARY (M5), KILL-GEN-3, OPEN-GEN-5. A-07: `gen:mine-rail/v1` world card (M6) on D9 §34's `IndustrialScenarioContract`.
  - OP-05: Shortline-1 local-work maneuver fixture (D5 §17.6 `ManeuverWitness`); OP-01: the DEM and lidar analogue renderer and the profile card as a synthetic `RailProfile` with a level bridge; P-11: the tariff book cites D7 §22.8.1's clock law (no restatement existed). OP-13: no T2b energy balance is stated in §14, so no edit.
  - E11: §14.6 SBC test quantities, mutants, exact oracle and power; GATE-YC-SYN-01 amended; PO-YC-10. E01 (CO7-I1-1): `LikelihoodTolerance.semantics: RegionSemantics`, the `BoundBasis`/`BoundStatus` scope comments, §21.4 "Region semantics", PO-YC-9. E14: §21.4 step 6 on `MeasurementAction` and the strongest supported belief object. DR §9 item 2 derivative: truth economic event stream (§14.3 rows, `InitialCashState`, §14.5).
  - Hand-offs received: CO7-I1-1 (a)–(e); CO7-I3-2 (d) (Shortline-1 structure ratings, clearance profiles, dated block windows and declared duty histories; the OP-05 fixture is FX-KERN-15's Shortline-1 instance); CO7-I5-7 (a) (`ExecutionManifest.held_out` is the `HeldOutMechanismSet` commitment digest; TF-E confirmation excludes discovery-seen mechanisms per D8 §28.8, RC-852); the §14.5 sandbox connector row also serves D8 §29.8's standing arm (DR P-04).
  - New IDs: TF-E, PO-GEN-7, GATE-GEN-ADVERSARY, KILL-GEN-3, OPEN-GEN-5, PO-YC-9, PO-YC-10. No new refusal codes (RC-201 is reused for an uncalibrated confidence label).
-->